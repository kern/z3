//! A state as the memory image that the C version holds.

use std::sync::LazyLock;

use z3_core::WRAM_SIZE;
use z3_engine::fields::Field;
use z3_engine::fields::layout::areas;
use z3_engine::game_state::GameState;
use z3_engine::quest::ActiveQuest;

use super::places::PAIRS;

pub type Image = [u8; WRAM_SIZE];

/// A stretch that both sides keep in the same order.
#[derive(Clone, Copy, Debug)]
struct Stretch {
    position: usize,
    address: usize,
    length: usize,
}

/// One stretch for each of the engine's areas.
static STRETCHES: LazyLock<Vec<Stretch>> = LazyLock::new(|| {
    let areas = areas().into_iter();
    areas
        .map(|area| {
            let inside = |pair: &&super::Pair| area.contains(&pair.field.position());
            let pair = PAIRS.iter().find(inside).expect("a named field");
            Stretch {
                position: area.start,
                address: pair.address - (pair.field.position() - area.start),
                length: area.len(),
            }
        })
        .collect()
});

/// The field at an address, or nothing for a byte that only C has.
#[must_use]
pub fn field_at(address: usize) -> Option<Field> {
    let mut stretches = STRETCHES.iter();
    let stretch = stretches.find(|s| (s.address..s.address + s.length).contains(&address))?;
    Some(Field::at_position(
        stretch.position + address - stretch.address,
    ))
}

/// Where the original keeps a position.
#[must_use]
pub fn address_of(field: Field) -> usize {
    let position = field.position();
    let mut stretches = STRETCHES.iter();
    let stretch = stretches
        .find(|s| (s.position..s.position + s.length).contains(&position))
        .expect("inside the layout");
    stretch.address + position - stretch.position
}

/// Sets the bytes that only C has to 0, as a state's own image has them.
pub fn forget_the_rest(image: &mut Image) {
    for (address, byte) in image.iter_mut().enumerate() {
        if field_at(address).is_none() {
            *byte = 0;
        }
    }
}

/// Lets the engine's bytes take their original places. The rest stays.
fn scatter(bytes: &[u8], image: &mut Image) {
    for s in STRETCHES.iter() {
        image[s.address..][..s.length].copy_from_slice(&bytes[s.position..][..s.length]);
    }
}

fn gather(image: &Image) -> Vec<u8> {
    let stretches = STRETCHES.iter();
    stretches
        .flat_map(|s| &image[s.address..][..s.length])
        .copied()
        .collect()
}

fn blank() -> Box<Image> {
    let bytes = vec![0; WRAM_SIZE].into_boxed_slice();
    bytes.try_into().expect("exactly one image")
}

/// Exchanging a state as an image.
pub trait OriginalImage: Sized {
    #[must_use]
    fn from_image(image: &Image) -> Self {
        Self::from_image_for(ActiveQuest::default(), image)
    }
    /// [`Self::from_image`] with a chosen quest.
    #[must_use]
    fn from_image_for(quest: ActiveQuest, image: &Image) -> Self;
    /// Replaces all state with a complete image.
    fn load_image(&mut self, image: &Image);
    /// Replaces what the state has in an image. Bytes that only C has stay, so
    /// a comparison still sees whether C changed one.
    fn write_image(&self, image: &mut Image);
    /// The bytes C would hold. Those that only C has are 0.
    #[must_use]
    fn to_image(&self) -> Box<Image> {
        let mut image = blank();
        self.write_image(&mut image);
        image
    }
    /// Reads one address, whoever owns it. A byte that only C has is 0.
    #[must_use]
    fn legacy_read(&self, address: usize) -> u8;
    fn legacy_write(&mut self, address: usize, value: u8);

    /// Copies part of the image out.
    fn copy_legacy_out(&self, address: usize, target: &mut [u8]) {
        for (offset, byte) in target.iter_mut().enumerate() {
            *byte = self.legacy_read(address + offset);
        }
    }

    /// A copy of part of the image.
    #[must_use]
    fn legacy_bytes(&self, addresses: core::ops::Range<usize>) -> Vec<u8> {
        addresses.map(|address| self.legacy_read(address)).collect()
    }

    /// Replaces part of the image.
    fn copy_legacy_in(&mut self, address: usize, source: &[u8]) {
        for (offset, &byte) in source.iter().enumerate() {
            self.legacy_write(address + offset, byte);
        }
    }
}

impl OriginalImage for GameState {
    fn from_image_for(quest: ActiveQuest, image: &Image) -> Self {
        Self::from_stored_bytes_for(quest, &gather(image))
    }

    fn load_image(&mut self, image: &Image) {
        self.load_stored_bytes(&gather(image));
    }

    fn write_image(&self, image: &mut Image) {
        scatter(&self.stored_bytes(), image);
    }

    fn legacy_read(&self, address: usize) -> u8 {
        field_at(address).map_or(0, |field| self.stored_byte(field))
    }

    fn legacy_write(&mut self, address: usize, value: u8) {
        if let Some(field) = field_at(address) {
            self.set_stored_byte(field, value);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two fields that share bytes in C share them here, and a list that is read
    /// past its end meets the same neighbour.
    #[test]
    fn every_field_is_where_its_area_says() {
        for pair in PAIRS {
            assert_eq!(address_of(pair.field), pair.address, "{}", pair.name);
            let last = pair.field + (pair.length - 1);
            assert_eq!(
                address_of(last),
                pair.address + pair.length - 1,
                "{}",
                pair.name
            );
            pair.field.check(pair.length);
            assert_eq!(
                field_at(pair.address).unwrap().position(),
                pair.field.position()
            );
        }
    }

    #[test]
    fn every_image_round_trips() {
        let mut image: Box<Image> = Box::new(std::array::from_fn(|i| {
            (i.wrapping_mul(37) ^ (i >> 8)) as u8
        }));
        forget_the_rest(&mut image);
        let state = GameState::from_image(&image);
        assert_eq!(state.to_image(), image);
        assert_eq!(state.check_vacated(), Ok(()));
        for address in (0..WRAM_SIZE).step_by(7) {
            assert_eq!(state.legacy_read(address), image[address]);
        }
    }

    #[test]
    fn stretches_do_not_overlap() {
        let mut all: Vec<_> = STRETCHES.iter().map(|s| (s.address, s.length)).collect();
        all.sort_unstable();
        for pair in all.windows(2) {
            assert!(pair[0].0 + pair[0].1 <= pair[1].0);
        }
    }
}
