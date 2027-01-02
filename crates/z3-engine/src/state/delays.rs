//! Countdowns longer than the original's bytes can hold.
//!
//! Engine and character code reads a countdown as a byte and sees 255 for as
//! long as more than that is left. Whatever writes the byte sets the countdown
//! anew.

use std::collections::BTreeMap;

use crate::characters::sprite_state::layout;
use crate::fields::{self as at, Field};
use crate::game_state::GameState;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum CharacterDelay {
    Main,
    Aux1,
    Aux2,
    Aux3,
    Aux4,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Delay {
    /// Of the character in a slot. It goes where the character goes.
    Character(CharacterDelay, u8),
    /// How long nothing can hurt the hero.
    HeroUnhurt,
    /// Of a thrown or placed object, such as an arrow or a spell.
    Effect(u8),
}

pub(crate) type LargeDelays = BTreeMap<Delay, u64>;

const MOST_SHOWN: u8 = 0xff;

impl CharacterDelay {
    pub(crate) const ALL: [Self; 5] = [Self::Main, Self::Aux1, Self::Aux2, Self::Aux3, Self::Aux4];

    const fn table(self) -> Field {
        match self {
            Self::Main => layout::SPRITE_DELAY_MAIN,
            Self::Aux1 => layout::SPRITE_DELAY_AUX1,
            Self::Aux2 => layout::SPRITE_DELAY_AUX2,
            Self::Aux3 => layout::SPRITE_DELAY_AUX3,
            Self::Aux4 => layout::SPRITE_DELAY_AUX4,
        }
    }
}

impl Delay {
    fn place(self) -> Field {
        match self {
            Self::Character(which, slot) => which.table() + usize::from(slot),
            Self::HeroUnhurt => at::COUNTDOWN_FOR_BLINK,
            Self::Effect(slot) => at::ANCILLA_TIMER + usize::from(slot),
        }
    }

    pub(crate) const fn slot(self) -> Option<u8> {
        match self {
            Self::Character(_, slot) => Some(slot),
            _ => None,
        }
    }

    /// The groups of codes that are not of characters.
    const HERO: u8 = 0x10;
    const EFFECTS: u8 = 0x20;

    pub(crate) fn code(self) -> u16 {
        match self {
            Self::Character(which, slot) => u16::from_be_bytes([which as u8, slot]),
            Self::HeroUnhurt => u16::from_be_bytes([Self::HERO, 0]),
            Self::Effect(slot) => u16::from_be_bytes([Self::EFFECTS, slot]),
        }
    }

    pub(crate) fn from_code(code: u16) -> Option<Self> {
        let [group, slot] = code.to_be_bytes();
        match group {
            Self::HERO => Some(Self::HeroUnhurt),
            Self::EFFECTS => Some(Self::Effect(slot)),
            which => CharacterDelay::ALL
                .get(usize::from(which))
                .map(|&which| Self::Character(which, slot)),
        }
    }
}

impl GameState {
    /// Turns left of a countdown.
    #[must_use]
    pub fn delay(&self, delay: Delay) -> u64 {
        let shown = self.get_u8(delay.place());
        match self.large_delays.get(&delay) {
            Some(&large) if shown == MOST_SHOWN => large,
            _ => u64::from(shown),
        }
    }

    pub fn set_delay(&mut self, delay: Delay, turns: u64) {
        self.large_delays.remove(&delay);
        if turns > u64::from(MOST_SHOWN) {
            self.large_delays.insert(delay, turns);
        }
        self.set_u8(delay.place(), turns.min(u64::from(MOST_SHOWN)) as u8);
    }

    /// A character's byte was written.
    #[inline]
    pub(crate) fn forget_delay(&mut self, table: Field, slot: usize) {
        if self.large_delays.is_empty() {
            return;
        }
        let which = CharacterDelay::ALL.into_iter();
        for which in which.filter(|which| which.table() == table) {
            self.large_delays
                .remove(&Delay::Character(which, slot as u8));
        }
    }

    /// Notices that the byte of a long countdown went down by one.
    fn follow_delay(&mut self, delay: Delay) {
        let shown = self.get_u8(delay.place());
        match self.large_delays.get(&delay) {
            Some(&large) if shown == MOST_SHOWN - 1 => self.set_delay(delay, large - 1),
            Some(_) if shown != MOST_SHOWN => {
                self.large_delays.remove(&delay);
            }
            _ => {}
        }
    }

    /// Follows the countdowns of the character in a slot, which just ticked.
    #[inline]
    pub(crate) fn follow_character_delays(&mut self, slot: usize) {
        if !self.large_delays.is_empty() {
            for which in CharacterDelay::ALL {
                self.follow_delay(Delay::Character(which, slot as u8));
            }
        }
    }

    /// Follows all other countdowns after a turn.
    pub(crate) fn follow_other_delays(&mut self) {
        let others = self.large_delays.keys().copied();
        let others: Vec<_> = others.filter(|delay| delay.slot().is_none()).collect();
        for delay in others {
            self.follow_delay(delay);
        }
    }
}
