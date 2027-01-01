//! The whole state as bytes, in the order of the engine's layout.
//!
//! Compiled only for whoever maps the layout to something else, and for tests.

use crate::fields::Field;
#[cfg(any(test, feature = "test-support"))]
use crate::fields::Place;
use crate::fields::store::{Memory, VacatedWrite, owner_of};
use crate::game_state::GameState;
use crate::quest::ActiveQuest;

impl GameState {
    #[must_use]
    pub fn from_stored_bytes(bytes: &[u8]) -> Self {
        Self::from_stored_bytes_for(ActiveQuest::default(), bytes)
    }

    /// [`Self::from_stored_bytes`] with a chosen quest.
    #[must_use]
    pub fn from_stored_bytes_for(quest: ActiveQuest, bytes: &[u8]) -> Self {
        Self::adopting(quest, Memory::from_all(bytes))
    }

    /// Replaces everything stored.
    pub fn load_stored_bytes(&mut self, bytes: &[u8]) {
        *self.unowned_mut() = Memory::from_all(bytes);
        self.hand_over();
    }

    /// Everything stored, whoever owns it.
    #[must_use]
    pub fn stored_bytes(&self) -> Box<[u8]> {
        self.unowned().all(self.owners())
    }

    /// Reports code that bypassed a domain by writing its old bytes.
    pub fn check_vacated(&self) -> Result<(), VacatedWrite> {
        self.unowned().check_vacated(self.owners())
    }

    /// Rejects raw access to state that has moved out of the common store.
    #[inline]
    #[track_caller]
    fn check_raw(&self, field: Field) {
        // An owned byte holds the marker unless a bypassing write replaced it.
        if cfg!(debug_assertions)
            && self.unowned().raw_byte(field) == crate::fields::store::VACATED
            && let Some(owner) = owner_of(self.owners(), crate::fields::Place::new(field, 1))
        {
            panic!("raw access to {field:?}, which is owned by the {owner} state");
        }
    }

    /// A byte of the common store.
    #[must_use]
    #[track_caller]
    pub fn raw_byte(&self, field: Field) -> u8 {
        self.check_raw(field);
        self.unowned().raw_byte(field)
    }

    #[track_caller]
    pub fn set_raw_byte(&mut self, field: Field, value: u8) {
        self.check_raw(field);
        self.unowned_mut().set_raw_byte(field, value);
    }
}

#[cfg(any(test, feature = "test-support"))]
impl GameState {
    /// The domain owning any of `length` bytes from here, if one does.
    #[must_use]
    pub fn owner_of(&self, field: Field, length: usize) -> Option<&'static str> {
        owner_of(self.owners(), Place::new(field, length))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fields::store::Stored;
    use crate::fields::{self as at, layout::SIZE};

    fn positions(domain: &dyn Stored) -> Vec<usize> {
        let places = domain.places().iter();
        places
            .flat_map(|place| (0..place.length).map(|i| place.field.position() + i))
            .collect()
    }

    fn patterned(seed: u8) -> Box<[u8]> {
        (0..SIZE)
            .map(|i| (i.wrapping_mul(37) ^ (i >> 8)) as u8 ^ seed)
            .collect()
    }

    #[test]
    fn nothing_has_two_owners() {
        let state = GameState::default();
        let mut owned = Vec::new();
        for owner in state.owners() {
            for place in owner.places() {
                owned.push((place.field.position(), place.length, owner.name()));
            }
        }
        owned.sort_unstable();
        let shared: Vec<_> = owned
            .windows(2)
            .filter(|pair| pair[0].0 + pair[0].1 > pair[1].0)
            .collect();
        assert!(shared.is_empty(), "{shared:x?}");
    }

    #[test]
    fn everything_stored_round_trips_exactly() {
        for seed in [0, 0x5a, 0xff] {
            let bytes = patterned(seed);
            let mut memory = GameState::from_stored_bytes(&bytes);
            assert_eq!(memory.stored_bytes(), bytes);
            assert_eq!(memory.check_vacated(), Ok(()));
            memory.load_stored_bytes(&patterned(seed ^ 0x33));
            assert_eq!(memory.stored_bytes(), patterned(seed ^ 0x33));
        }
    }

    #[test]
    fn every_owned_byte_keeps_all_values_and_changes_no_other_byte() {
        let bytes = patterned(0);
        let mut memory = GameState::from_stored_bytes(&bytes);
        let owned: Vec<usize> = memory.owners().flat_map(positions).collect();
        for &position in &owned {
            let field = Field::at_position(position);
            for value in 0..=u8::MAX {
                memory.set_stored_byte(field, value);
                assert_eq!(memory.stored_byte(field), value);
            }
            let mut expected = bytes.clone();
            expected[position] = u8::MAX;
            assert_eq!(memory.stored_bytes(), expected, "position {position:#x}");
            memory.set_stored_byte(field, bytes[position]);
        }
    }

    #[test]
    fn domains_do_not_overlap() {
        let memory = GameState::default();
        let mut owned = vec![false; SIZE];
        for domain in memory.owners() {
            for position in positions(domain) {
                assert!(!owned[position], "{} overlaps {position:#x}", domain.name());
                owned[position] = true;
            }
        }
    }

    #[test]
    fn raw_write_to_an_owned_byte_is_reported() {
        let mut memory = GameState::default();
        assert_eq!(memory.owner_of(at::GARNISH_KIND, 1), Some("garnish"));
        assert_eq!(memory.owner_of(at::LINK_X_COORD, 2), Some("hero"));
        assert_eq!(memory.owner_of(at::STORY_PROGRESS, 1), None);
        memory.unowned_mut().set_raw_byte(at::GARNISH_KIND + 5, 1);
        assert_eq!(
            memory.check_vacated(),
            Err(VacatedWrite {
                domain: "garnish",
                position: at::GARNISH_KIND.position() + 5,
                value: 1
            })
        );
    }
}
