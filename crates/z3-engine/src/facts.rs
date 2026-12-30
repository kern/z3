//! What a quest remembers beyond the original's flags and countdowns.
//!
//! The original has a fixed number of flags and counts down in bytes. A quest
//! can keep any number of flags, numbers and clocks instead, each under a
//! 64-bit name of its own choice. They are part of the saved game.

use std::collections::BTreeMap;

use crate::fields as at;
use crate::game_state::GameState;

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct Facts {
    pub numbers: BTreeMap<u64, i64>,
    pub clocks: BTreeMap<u64, u64>,
}

impl GameState {
    /// A number the quest keeps. One never set is 0.
    #[must_use]
    pub fn number(&self, name: u64) -> i64 {
        self.facts.numbers.get(&name).copied().unwrap_or(0)
    }

    pub fn set_number(&mut self, name: u64, value: i64) {
        if value == 0 {
            self.facts.numbers.remove(&name);
        } else {
            self.facts.numbers.insert(name, value);
        }
    }

    pub fn add_number(&mut self, name: u64, change: i64) {
        self.set_number(name, self.number(name).saturating_add(change));
    }

    /// A flag is a number other than 0.
    #[must_use]
    pub fn flag(&self, name: u64) -> bool {
        self.number(name) != 0
    }

    pub fn set_flag(&mut self, name: u64, value: bool) {
        self.set_number(name, i64::from(value));
    }

    /// Turns left on a clock, of which there are sixty in a second. One that
    /// has run out or was never set shows 0.
    #[must_use]
    pub fn clock(&self, name: u64) -> u64 {
        self.facts.clocks.get(&name).copied().unwrap_or(0)
    }

    /// Clocks run while the hero can act, not in menus or messages.
    pub fn set_clock(&mut self, name: u64, turns: u64) {
        if turns == 0 {
            self.facts.clocks.remove(&name);
        } else {
            self.facts.clocks.insert(name, turns);
        }
    }

    pub(crate) fn run_clocks(&mut self) {
        const HERO_ACTS: [u8; 3] = [7, 9, 11];
        if self.facts.clocks.is_empty()
            || !HERO_ACTS.contains(&self.get_u8(at::MAIN_MODULE_INDEX))
            || self.get_u8(at::SUBMODULE_INDEX) != 0
        {
            return;
        }
        self.facts.clocks.retain(|_, turns| {
            *turns -= 1;
            *turns > 0
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_numbers_and_clocks_have_64_bits() {
        let mut state = GameState::filled(0);
        for name in (0..1000).map(|name| u64::MAX - name * 977) {
            assert!(!state.flag(name));
            state.set_flag(name, true);
        }
        state.set_number(1, i64::MAX - 1);
        state.add_number(1, 5);
        assert_eq!(state.number(1), i64::MAX);
        state.set_flag(1, false);
        assert_eq!(state.facts.numbers.len(), 1000);

        state.set_clock(7, 1 << 40);
        state.set_clock(8, 2);
        state.run_clocks();
        assert_eq!(state.clock(7), 1 << 40, "nobody is playing yet");
        state.set_u8(at::MAIN_MODULE_INDEX, 9);
        state.run_clocks();
        state.run_clocks();
        state.run_clocks();
        assert_eq!(state.clock(7), (1 << 40) - 3);
        assert_eq!(state.clock(8), 0);
    }
}
