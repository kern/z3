//! Any number of worlds.
//!
//! A world has its own content: rooms, areas, characters, words and pictures.
//! It can also have its own [rules](crate::quest::Quest::in_world). What has
//! happened in a world stays there while the hero is in another. The hero's
//! belongings travel along.
//!
//! The original has one such world, whose two sides share their content.

use std::collections::BTreeMap;

use crate::fields::{self as at, DEFEATED_LISTS, Field, Place};
use crate::game_state::GameState;
use crate::numbers::{Amount, LargeAmounts};

/// What a saved game keeps for each world.
const REMEMBERED: [Place; 6] = [
    Place::new(at::SAVE_DUNG_INFO, ROOM_BYTES),
    Place::new(at::SAVE_OW_EVENT_INFO, 0x80),
    Place::new(at::LINK_COMPASS, 2),
    Place::new(at::LINK_BIGKEY, 2),
    Place::new(at::LINK_DUNGEON_MAP, 2),
    Place::new(at::LINK_KEYS_EARNED_PER_DUNGEON, DUNGEONS),
];
const ROOM_BYTES: usize = 0x280;
const DUNGEONS: usize = 14;
/// Module that enters a building.
const ENTER: u8 = 6;

/// Where to go: a world and one of its entrances.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Journey {
    pub world: u64,
    pub entrance: u8,
}

/// What happened in a world the hero is not in.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct Remembered {
    pub bytes: Vec<u8>,
    pub keys: LargeAmounts,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct Worlds {
    pub current: u64,
    pub others: BTreeMap<u64, Remembered>,
    pub journey: Option<Journey>,
}

pub(crate) fn remembered_bytes() -> usize {
    REMEMBERED.iter().map(|place| place.length).sum()
}

const fn is_kept_here(amount: Amount) -> bool {
    matches!(amount, Amount::DungeonKeys(_))
}

impl GameState {
    /// The world the hero is in. A new game begins in world 0.
    #[must_use]
    pub const fn current_world(&self) -> u64 {
        self.worlds.current
    }

    /// The worlds the hero has left, each of which remembers what happened.
    pub fn other_worlds(&self) -> impl Iterator<Item = u64> {
        self.worlds.others.keys().copied()
    }

    /// Asks for a journey. It begins before the next turn, when the host
    /// calls [`Self::begin_journey`].
    pub const fn travel(&mut self, journey: Journey) {
        self.worlds.journey = Some(journey);
    }

    /// Brings the hero to the world that was asked for, if any, and returns the
    /// current world. Its content is what the next turn needs.
    pub fn begin_journey(&mut self) -> u64 {
        if let Some(Journey { world, entrance }) = self.worlds.journey.take() {
            self.enter_world(world);
            self.lands.visit = None;
            self.fill_field(at::WHICH_ENTRANCE, 2, 0);
            self.set_u8(at::WHICH_ENTRANCE, entrance);
            self.set_u8(at::MAIN_MODULE_INDEX, ENTER);
            self.set_u8(at::SUBMODULE_INDEX, 0);
        }
        self.worlds.current
    }

    /// Exchanges what the current world and another one remember.
    pub(crate) fn enter_world(&mut self, world: u64) {
        if world == self.worlds.current {
            return;
        }
        let left = self.remember();
        let left_world = core::mem::replace(&mut self.worlds.current, world);
        let entered = self.worlds.others.remove(&world).unwrap_or_default();
        self.worlds.others.insert(left_world, left);
        self.recall(&entered);
        self.buffer_mut(DEFEATED_LISTS).fill(0);
        self.fill_field(at::DUNGEON_ROOM_HISTORY, 8, 0);
        self.choose_rules();
    }

    fn remembered_places() -> impl Iterator<Item = Field> {
        let places = REMEMBERED.into_iter();
        places.flat_map(|place| (0..place.length).map(move |offset| place.field + offset))
    }

    fn remember(&self) -> Remembered {
        let bytes = Self::remembered_places().map(|place| self.get_u8(place));
        let keys = self.large_amounts.iter();
        let keys = keys.filter(|(amount, _)| is_kept_here(**amount));
        Remembered {
            bytes: bytes.collect(),
            keys: keys.map(|(&amount, &value)| (amount, value)).collect(),
        }
    }

    fn recall(&mut self, remembered: &Remembered) {
        let bytes = remembered.bytes.iter().copied();
        let bytes = bytes.chain(core::iter::repeat(0));
        for (place, byte) in Self::remembered_places().zip(bytes) {
            self.set_u8(place, byte);
        }
        self.large_amounts
            .retain(|&amount, _| !is_kept_here(amount));
        self.large_amounts.extend(&remembered.keys);
    }
}
