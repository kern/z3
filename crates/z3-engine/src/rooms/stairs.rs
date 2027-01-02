//! The stairs and ladders of a room.

use crate::fields::store::stored;
use crate::game::Game;

/// Where the stairs are. Ends count two for each, as places have two bytes.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Stairs {
    /// Where the places of each [`StairKind`] end. The next kind starts there.
    pub ends: [u16; StairKind::COUNT],
    /// Where the stairs to other rooms are, in the order of their kinds.
    pub places: [u16; Stairs::MOST],
    pub dry_end: u16,
    pub dry_ladders_end: u16,
    /// Where the stairs and ladders within the room are.
    pub(crate) inner_places: [u16; Stairs::MOST],
    /// Where the steps into water are.
    pub step_places: [u16; Stairs::STEPS],
    pub steps_end: u16,
    pub steps_down_end: u16,
}

stored! { Stairs, "stairs";
    DUNG_INTER_STARCASES: places, [u16; Stairs::MOST];
    DUNG_NUM_INTERPSEUDO_UPNORTH_STAIRS: dry_end, u16;
    DUNG_SOME_STAIRS_UNK4: dry_ladders_end, u16;
    DUNG_STAIRS_TABLE_1: inner_places, [u16; Stairs::MOST];
    DUNG_STAIRS_TABLE_2: step_places, [u16; Stairs::STEPS];
    DUNG_NUM_STAIRS_1: steps_end, u16;
    DUNG_NUM_STAIRS_2: steps_down_end, u16;
    DUNG_NUM_INTER_ROOM_UPNORTH_STAIRS: ends[StairKind::UpNorth as usize], u16;
    DUNG_NUM_WALL_UPNORTH_SPIRAL_STAIRS: ends[StairKind::UpSpiral as usize], u16;
    DUNG_NUM_WALL_UPNORTH_SPIRAL_STAIRS_2: ends[StairKind::UpSpiralInFront as usize], u16;
    DUNG_NUM_INTER_ROOM_UPNORTH_STRAIGHT_STAIRS: ends[StairKind::UpStraightNorth as usize], u16;
    DUNG_NUM_INTER_ROOM_UPSOUTH_STRAIGHT_STAIRS: ends[StairKind::UpStraightSouth as usize], u16;
    DUNG_NUM_INTER_ROOM_SOUTHDOWN_STAIRS: ends[StairKind::DownSouth as usize], u16;
    DUNG_NUM_WALL_DOWNNORTH_SPIRAL_STAIRS: ends[StairKind::DownSpiral as usize], u16;
    DUNG_NUM_WALL_DOWNNORTH_SPIRAL_STAIRS_2: ends[StairKind::DownSpiralInFront as usize], u16;
    DUNG_NUM_INTER_ROOM_DOWNNORTH_STRAIGHT_STAIRS: ends[StairKind::DownStraightNorth as usize], u16;
    DUNG_NUM_INTER_ROOM_DOWNSOUTH_STRAIGHT_STAIRS: ends[StairKind::DownStraightSouth as usize], u16;
}

/// Stairs to other rooms, in the order in which their places are listed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StairKind {
    /// On the floor, up.
    UpNorth,
    UpSpiral,
    UpSpiralInFront,
    UpStraightNorth,
    UpStraightSouth,
    /// On the floor, down.
    DownSouth,
    DownSpiral,
    DownSpiralInFront,
    DownStraightNorth,
    DownStraightSouth,
}

impl StairKind {
    const COUNT: usize = Self::DownStraightSouth as usize + 1;
}

impl Stairs {
    /// The most stairs that a room has of each sort, and the most steps into water.
    const MOST: usize = 4;
    const STEPS: usize = 10;

    #[must_use]
    pub fn end(&self, kind: StairKind) -> u16 {
        self.ends[kind as usize]
    }

    /// Adds stairs to a room. All kinds that follow start after them.
    pub fn record(&mut self, kind: StairKind, place: u16) {
        let end = self.end(kind);
        self.places[usize::from(end / 2)] = place;
        self.ends[kind as usize..].fill(end.wrapping_add(2));
    }
}

/// The list of stairs within a room has four places. The original's rooms have
/// up to five, and the fifth takes the place of the first floor switch.
impl Game<'_> {
    #[must_use]
    pub fn inner_place(&self, index: usize) -> u16 {
        let places = &self.stairs().inner_places;
        let after = || self.room().floor_toggles[index - places.len()];
        places.get(index).copied().unwrap_or_else(after)
    }

    pub fn set_inner_place(&mut self, index: usize, place: u16) {
        let places = &mut self.stairs_mut().inner_places;
        match index.checked_sub(places.len()) {
            None => places[index] = place,
            Some(after) => self.room_mut().floor_toggles[after] = place,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_state::GameState;

    #[test]
    fn a_fifth_staircase_takes_the_place_of_a_floor_switch() {
        let mut state = GameState::default();
        let mut game = Game::new(&mut state);
        for index in 0..5 {
            game.set_inner_place(index, 0x100 + index as u16);
        }
        assert_eq!(game.stairs().inner_places, [0x100, 0x101, 0x102, 0x103]);
        assert_eq!(game.room().floor_toggles[0], 0x104);
        assert_eq!(game.inner_place(4), 0x104);
    }

    #[test]
    fn stairs_of_later_kinds_follow_those_of_earlier_ones() {
        let mut stairs = Stairs::default();
        stairs.record(StairKind::UpNorth, 0x10);
        stairs.record(StairKind::DownSpiral, 0x20);
        assert_eq!(stairs.ends, [2, 2, 2, 2, 2, 2, 4, 4, 4, 4]);
        assert_eq!(stairs.places[..2], [0x10, 0x20]);
    }
}
