//! The hero: where they are and how they move.

use crate::fields as at;
use crate::fields::Place;
use crate::fields::store::Stored;

/// Where the hero is and how they move.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Hero {
    pub x: u16,
    pub y: u16,
    /// Height above the ground, all bits set when on it.
    pub z: u16,
    /// Speeds, in sixteenths of a dot each turn.
    pub speed_x: i8,
    pub speed_y: i8,
    pub speed_z: i8,
    /// Parts of a dot, which add up until the hero moves by a whole one.
    pub fraction_x: u8,
    pub fraction_y: u8,
    pub fraction_z: u8,
    /// Dots moved in this turn.
    pub step_x: i8,
    pub step_y: i8,
    /// 0 up, 2 down, 4 left, 6 right.
    pub facing: u8,
}

/// One of the two ways along the ground: down (and up), or across.
impl Hero {
    #[must_use]
    pub const fn place(&self, down: bool) -> u16 {
        if down { self.y } else { self.x }
    }

    pub const fn place_mut(&mut self, down: bool) -> &mut u16 {
        if down { &mut self.y } else { &mut self.x }
    }

    pub const fn step_mut(&mut self, down: bool) -> &mut i8 {
        if down {
            &mut self.step_y
        } else {
            &mut self.step_x
        }
    }
}

macro_rules! halves {
    ($($whole:ident: $low:ident, $set_low:ident, $high:ident, $set_high:ident;)*) => {
        /// Rules that know places only within a screen of 256 dots.
        impl Hero {
            $(#[must_use]
            pub const fn $low(&self) -> u8 {
                self.$whole.to_le_bytes()[0]
            }

            #[must_use]
            pub const fn $high(&self) -> u8 {
                self.$whole.to_le_bytes()[1]
            }

            pub const fn $set_low(&mut self, value: u8) {
                self.$whole = u16::from_le_bytes([value, self.$high()]);
            }

            pub const fn $set_high(&mut self, value: u8) {
                self.$whole = u16::from_le_bytes([self.$low(), value]);
            })*
        }
    };
}

halves! {
    x: x_low, set_x_low, x_high, set_x_high;
    y: y_low, set_y_low, y_high, set_y_high;
    z: z_low, set_z_low, z_high, set_z_high;
}

const PLACES: [Place; 3] = [
    Place::new(at::LINK_Y_COORD, 6),
    Place::new(at::LINK_ACTUAL_VEL_Y, 6),
    Place::new(at::LINK_DIRECTION_FACING, 3),
];

/// For saved states and scenes. Some scenes without a hero keep other things here, a byte at a time.
impl Stored for Hero {
    fn name(&self) -> &'static str {
        "hero"
    }

    fn places(&self) -> &'static [Place] {
        &PLACES
    }

    fn byte(&self, place: usize, offset: usize) -> u8 {
        match (place, offset) {
            (0, _) => [self.y, self.x, self.z][offset / 2].to_le_bytes()[offset % 2],
            (1, 0) => self.speed_y.cast_unsigned(),
            (1, 1) => self.speed_x.cast_unsigned(),
            (1, 2) => self.speed_z.cast_unsigned(),
            (1, 3) => self.fraction_y,
            (1, 4) => self.fraction_x,
            (1, _) => self.fraction_z,
            (_, 0) => self.facing,
            (_, 1) => self.step_y.cast_unsigned(),
            _ => self.step_x.cast_unsigned(),
        }
    }

    fn set_byte(&mut self, place: usize, offset: usize, value: u8) {
        match (place, offset) {
            (0, _) => {
                let word = [&mut self.y, &mut self.x, &mut self.z]
                    .into_iter()
                    .nth(offset / 2)
                    .expect("one of three");
                let mut bytes = word.to_le_bytes();
                bytes[offset % 2] = value;
                *word = u16::from_le_bytes(bytes);
            }
            (1, 0) => self.speed_y = value.cast_signed(),
            (1, 1) => self.speed_x = value.cast_signed(),
            (1, 2) => self.speed_z = value.cast_signed(),
            (1, 3) => self.fraction_y = value,
            (1, 4) => self.fraction_x = value,
            (1, _) => self.fraction_z = value,
            (_, 0) => self.facing = value,
            (_, 1) => self.step_y = value.cast_signed(),
            _ => self.step_x = value.cast_signed(),
        }
    }
}

/// Names that the frozen references from before this struct use.
#[cfg(test)]
mod old_names {
    use crate::game::Game;
    use crate::player_state::PlayerRef;

    macro_rules! old_names {
        ($($get:ident, $set:ident: $field:ident, $kind:ty;)*) => {
            impl PlayerRef<'_> {
                $(pub fn $get(&self) -> $kind {
                    self.hero().$field as $kind
                })*
            }
            impl Game<'_> {
                $(pub fn $set(&mut self, value: $kind) {
                    self.hero_mut().$field = value as _;
                })*
            }
        };
    }

    old_names! {
        x, set_player_x: x, u16;
        y, set_player_y: y, u16;
        subpixel_x, set_player_subpixel_x: fraction_x, u8;
        subpixel_y, set_player_subpixel_y: fraction_y, u8;
        actual_velocity_x, set_player_actual_velocity_x: speed_x, u8;
        actual_velocity_y, set_player_actual_velocity_y: speed_y, u8;
        velocity_x, set_player_velocity_x: step_x, u8;
        velocity_y, set_player_velocity_y: step_y, u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_byte_comes_back_and_has_its_own_place() {
        let mut hero = Hero::default();
        let all = || {
            let places = PLACES.iter().enumerate();
            places.flat_map(|(place, of)| (0..of.length).map(move |offset| (place, offset)))
        };
        for (number, (place, offset)) in all().enumerate() {
            hero.set_byte(place, offset, (number as u8).wrapping_add(0xf5));
        }
        for (number, (place, offset)) in all().enumerate() {
            assert_eq!(hero.byte(place, offset), (number as u8).wrapping_add(0xf5));
        }
    }
}
