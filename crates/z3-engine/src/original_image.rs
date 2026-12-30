//! Exchanging the state as the memory image that the C version holds.
//!
//! Compiled only for the parity layer and for tests that compare with C. Game
//! code must not use it.

#[cfg(any(test, feature = "test-support"))]
use core::ops::{Deref, DerefMut};

use z3_core::WRAM_SIZE;
use z3_mapping::memory::VacatedWrite;
use z3_mapping::{Field, Memory};

use crate::game_state::GameState;
use crate::quest::ActiveQuest;

impl GameState {
    #[must_use]
    pub fn from_image(image: &[u8; WRAM_SIZE]) -> Self {
        Self::from_image_for(ActiveQuest::default(), image)
    }

    /// [`Self::from_image`] with a chosen quest.
    #[must_use]
    pub fn from_image_for(quest: ActiveQuest, image: &[u8; WRAM_SIZE]) -> Self {
        Self::adopting(quest, Memory::from_image(image))
    }

    /// Replaces all state with a complete image.
    pub fn load_image(&mut self, image: &[u8; WRAM_SIZE]) {
        *self.unowned_mut() = Memory::from_image(image);
        self.hand_over();
    }

    /// Produces the complete image: the exact bytes C would hold.
    #[must_use]
    pub fn to_image(&self) -> Box<[u8; WRAM_SIZE]> {
        self.unowned().image(self.owners())
    }

    /// Copies part of the image out, including domain-owned bytes.
    pub fn copy_legacy_out(&self, address: usize, target: &mut [u8]) {
        for (offset, byte) in target.iter_mut().enumerate() {
            *byte = self.legacy_read(address + offset);
        }
    }

    /// Replaces part of the image, including domain-owned bytes.
    pub fn copy_legacy_in(&mut self, address: usize, source: &[u8]) {
        for (offset, &byte) in source.iter().enumerate() {
            self.legacy_write(address + offset, byte);
        }
    }

    /// Reports code that bypassed a domain by writing its old bytes.
    pub fn check_vacated(&self) -> Result<(), VacatedWrite> {
        self.unowned().check_vacated(self.owners())
    }

    /// Reads one address, wherever its authority lives now.
    #[must_use]
    pub fn legacy_read(&self, address: usize) -> u8 {
        self.stored_byte(Field::original(address))
    }

    pub fn legacy_write(&mut self, address: usize, value: u8) {
        self.set_stored_byte(Field::original(address), value);
    }
}

#[cfg(any(test, feature = "test-support"))]
impl GameState {
    /// The domain owning any of `length` bytes from `address`, if one does.
    #[must_use]
    pub fn owner_of(&self, address: usize, length: usize) -> Option<&'static str> {
        let wanted = z3_mapping::Place::new(Field::original(address), length);
        z3_mapping::memory::owner_of(self.owners(), wanted)
    }

    /// Puts everything back at its original address and stops mapping, so an
    /// unmodified frozen reference can run. Typed domains are unavailable:
    /// a reference that reached one would disagree with [`Self::to_image`].
    #[must_use]
    pub fn into_flat_reference(mut self) -> Self {
        *self.unowned_mut() = Memory::from_image(&self.to_image());
        self.set_flat();
        self
    }
}

#[cfg(any(test, feature = "test-support"))]
impl Deref for GameState {
    type Target = [u8; WRAM_SIZE];

    fn deref(&self) -> &Self::Target {
        self.unowned()
    }
}

#[cfg(any(test, feature = "test-support"))]
impl DerefMut for GameState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.unowned_mut()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use z3_mapping::Stored;

    fn addresses(domain: &dyn Stored) -> Vec<usize> {
        let places = domain.places().iter();
        places
            .flat_map(|place| (0..place.length).map(|i| place.field.address() + i))
            .collect()
    }

    fn patterned(seed: u8) -> Box<[u8; WRAM_SIZE]> {
        Box::new(std::array::from_fn(|i| {
            (i.wrapping_mul(37) ^ (i >> 8)) as u8 ^ seed
        }))
    }

    #[test]
    fn every_image_round_trips_exactly() {
        for seed in [0, 0x5a, 0xff] {
            let image = patterned(seed);
            let mut memory = GameState::from_image(&image);
            assert_eq!(memory.to_image(), image);
            assert_eq!(memory.check_vacated(), Ok(()));
            memory.load_image(&patterned(seed ^ 0x33));
            assert_eq!(memory.to_image(), patterned(seed ^ 0x33));
        }
    }

    #[test]
    fn every_owned_byte_keeps_all_values_and_changes_no_other_byte() {
        let image = patterned(0);
        let mut memory = GameState::from_image(&image);
        let owned: Vec<usize> = memory.owners().flat_map(addresses).collect();
        for &address in &owned {
            for value in 0..=u8::MAX {
                memory.legacy_write(address, value);
                assert_eq!(memory.legacy_read(address), value);
            }
            let mut expected = image.clone();
            expected[address] = u8::MAX;
            assert_eq!(memory.to_image(), expected, "address {address:#x}");
            memory.legacy_write(address, image[address]);
        }
    }

    #[test]
    fn domains_do_not_overlap() {
        let memory = GameState::default();
        let mut owned = vec![false; WRAM_SIZE];
        for domain in memory.owners() {
            for address in addresses(domain) {
                assert!(!owned[address], "{} overlaps {address:#x}", domain.name());
                owned[address] = true;
            }
        }
    }

    #[test]
    fn legacy_access_reaches_unmigrated_bytes_too() {
        let mut memory = GameState::default();
        memory.legacy_write(0x22, 7);
        assert_eq!((memory[0x22], memory.legacy_read(0x22)), (7, 7));
        assert_eq!(memory.owner_of(0x22, 2), None);
    }

    #[test]
    fn raw_write_to_an_owned_byte_is_reported() {
        let mut memory = GameState::default();
        assert_eq!(memory.owner_of(0x1f7ff, 1), None);
        assert_eq!(memory.owner_of(0x1f7ff, 2), Some("garnish"));
        memory[0x1f805] = 1;
        assert_eq!(
            memory.check_vacated(),
            Err(VacatedWrite {
                domain: "garnish",
                address: 0x1f805,
                value: 1
            })
        );
    }
}
