//! What has happened in the world.

use crate::fields::store::stored;

const ROOMS: usize = 320;
const SCREENS: usize = 192;
pub const DUNGEONS: usize = 14;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct History {
    /// What has happened in each room: the parts that were seen in the lowest
    /// four bits, then chests, prizes, the boss and doors.
    pub rooms: [u16; ROOMS],
    /// What has happened on each screen outdoors. See the constants.
    pub screens: [u8; SCREENS],
    /// How often the hero died before each dungeon was won.
    pub deaths: [u16; DUNGEONS],
    /// The same for a boss outside of any dungeon.
    pub deaths_elsewhere: u16,
    /// Deaths since the last dungeon was won.
    pub recent_deaths: u16,
    /// All deaths, once the quest is won. 0xffff before.
    pub all_deaths: u16,
    /// Of the last save.
    pub checksum: u16,
    /// Which pots of each room are broken, until the hero leaves the building.
    pub pots: [u16; ROOMS],
    /// The last four rooms, where defeated enemies stay away.
    pub recent_rooms: [u16; History::ROOMS_KEPT],
}

impl History {
    /// How many rooms back enemies stay away.
    pub const ROOMS_KEPT: usize = 4;
    /// A bombed entrance on a screen is open.
    pub const WALL_BOMBED: u8 = 2;
    /// A screen has changed for good: an entrance has appeared, water is gone.
    pub const SCREEN_CHANGED: u8 = 0x20;
    /// The prize that lay on a screen was taken.
    pub const PRIZE_TAKEN: u8 = 0x40;
    /// The special area with number 0x80, the first after the two worlds.
    pub const FIRST_SPECIAL_AREA: usize = 0x80;

    /// What has happened in a room. The rooms 0x180 and up are the special
    /// areas outdoors, which have their flags with the screens.
    #[must_use]
    pub fn room(&self, room: usize) -> u16 {
        match room.checked_sub(ROOMS) {
            Some(area) => u16::from_le_bytes([self.screens[area * 2], self.screens[area * 2 + 1]]),
            None => self.rooms[room],
        }
    }

    pub fn set_room(&mut self, room: usize, flags: u16) {
        match room.checked_sub(ROOMS) {
            Some(area) => self.screens[area * 2..][..2].copy_from_slice(&flags.to_le_bytes()),
            None => self.rooms[room] = flags,
        }
    }

    /// Notes the deaths of a dungeon that was just won.
    pub fn keep_deaths(&mut self, dungeon: usize) {
        let recent = self.recent_deaths;
        *self
            .deaths
            .get_mut(dungeon)
            .unwrap_or(&mut self.deaths_elsewhere) = recent;
    }

    pub fn add_to_room(&mut self, room: usize, flags: u16) {
        self.set_room(room, self.room(room) | flags);
    }

    /// Whether a screen has changed for good.
    #[must_use]
    pub fn has_changed(&self, screen: usize) -> bool {
        self.screens[screen] & Self::SCREEN_CHANGED != 0
    }

    pub fn change(&mut self, screen: usize) {
        self.screens[screen] |= Self::SCREEN_CHANGED;
    }

    pub fn change_back(&mut self, screen: usize) {
        self.screens[screen] &= !Self::SCREEN_CHANGED;
    }

    #[must_use]
    pub fn prize_is_taken(&self, screen: usize) -> bool {
        self.screens[screen] & Self::PRIZE_TAKEN != 0
    }

    pub fn take_prize(&mut self, screen: usize) {
        self.screens[screen] |= Self::PRIZE_TAKEN;
    }
}

impl Default for History {
    fn default() -> Self {
        Self {
            rooms: [0; ROOMS],
            screens: [0; SCREENS],
            deaths: [0; DUNGEONS],
            deaths_elsewhere: 0,
            recent_deaths: 0,
            all_deaths: 0,
            checksum: 0,
            pots: [0; ROOMS],
            recent_rooms: [0; Self::ROOMS_KEPT],
        }
    }
}

stored! { History, "history";
    SAVE_DUNG_INFO: rooms, [u16; ROOMS];
    SAVE_OW_EVENT_INFO: screens, [u8; SCREENS];
    DEATHS_PER_PALACE: deaths, [u16; DUNGEONS];
    DEATH_VAR2 + 224: deaths_elsewhere, u16;
    DEATH_SAVE_COUNTER: recent_deaths, u16;
    DEATH_VAR2: all_deaths, u16;
    SAVE_CHECKSUM: checksum, u16;
    POTS_REVEALED_IN_ROOM: pots, [u16; ROOMS];
    DUNGEON_ROOM_HISTORY: recent_rooms, [u16; History::ROOMS_KEPT];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_boss_outside_of_any_dungeon_has_its_own_count() {
        let mut history = History {
            recent_deaths: 5,
            ..History::default()
        };
        history.keep_deaths(2);
        assert_eq!((history.deaths[2], history.deaths_elsewhere), (5, 0));
        history.keep_deaths(0xff >> 1);
        assert_eq!(history.deaths_elsewhere, 5);
    }

    #[test]
    fn special_areas_keep_their_flags_with_the_screens() {
        let mut history = History::default();
        history.add_to_room(3, 0x100);
        history.add_to_room(3, 0x0f);
        assert_eq!(history.rooms[3], 0x10f);
        history.set_room(0x180, 0x1240);
        assert!(history.prize_is_taken(History::FIRST_SPECIAL_AREA));
        assert_eq!(history.room(0x180), 0x1240);
    }
}
