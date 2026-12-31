//! How characters stand in the way and which way they look.
//!
//! The original writes both out for each of its characters. A quest only says
//! who [is solid](crate::quest::Quest::is_solid) and gives a
//! [`Gait`](crate::quest::Quest::gait); the engine does the rest on every
//! [land](crate::land).

use std::collections::BTreeSet;
use std::ops::Range;

use crate::fields as at;
use crate::game::Game;
use crate::game_state::GameState;
use crate::land::{TILE_SIZE, TilePlace, WidePlace};

/// The way someone looks. The numbers are the ones the rules for shields use.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Facing {
    #[default]
    Right,
    Left,
    Down,
    Up,
}

impl Facing {
    /// The way of a movement, or none for standing still.
    #[must_use]
    pub const fn of((across, down): (i64, i64)) -> Option<Self> {
        if across == 0 && down == 0 {
            None
        } else if across.abs() > down.abs() {
            Some(if across > 0 { Self::Right } else { Self::Left })
        } else {
            Some(if down > 0 { Self::Down } else { Self::Up })
        }
    }

    /// One step that way: across and down.
    #[must_use]
    pub const fn step(self) -> (i64, i64) {
        match self {
            Self::Right => (1, 0),
            Self::Left => (-1, 0),
            Self::Down => (0, 1),
            Self::Up => (0, -1),
        }
    }

    #[must_use]
    pub const fn from_number(number: u8) -> Self {
        match number {
            1 => Self::Left,
            2 => Self::Down,
            3 => Self::Up,
            _ => Self::Right,
        }
    }
}

/// The numbers of someone's pictures for the two steps each way.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Gait {
    pub down: [u8; 2],
    pub up: [u8; 2],
    pub right: [u8; 2],
    pub left: [u8; 2],
    /// Pictures to the right or the left are the other ones turned around.
    pub turns: Option<Facing>,
    /// Turns that a step takes.
    pub pace: u8,
}

impl Gait {
    /// Two pictures down, two up, and two to the right for both sides.
    pub const LOOKS_RIGHT: Self = Self {
        down: [0, 1],
        up: [2, 3],
        right: [4, 5],
        left: [4, 5],
        turns: Some(Facing::Left),
        pace: 8,
    };
    /// Two pictures down, two up, and two to the left for both sides.
    pub const LOOKS_LEFT: Self = Self {
        turns: Some(Facing::Right),
        ..Self::LOOKS_RIGHT
    };
    /// Two pictures down, two up, one to the left and one to the right.
    pub const BOTH_SIDES: Self = Self {
        right: [5, 5],
        left: [4, 4],
        turns: None,
        ..Self::LOOKS_RIGHT
    };

    /// The picture of someone who goes some way, at a turn.
    #[must_use]
    pub const fn pose(&self, facing: Facing, turn: u8) -> u8 {
        let steps = match facing {
            Facing::Right => self.right,
            Facing::Left => self.left,
            Facing::Down => self.down,
            Facing::Up => self.up,
        };
        let pace = if self.pace == 0 { 1 } else { self.pace };
        steps[(turn / pace % 2) as usize]
    }
}

impl Game<'_> {
    /// Lets a character look and step the way they go, if their kind has a
    /// [`Gait`]. Someone who stands still goes on looking the same way.
    pub fn face_ahead(&mut self, slot: usize) {
        let sprite = self.sprite(slot);
        let Some(gait) = self.quest().gait(sprite.kind()) else {
            return;
        };
        let speed = |value: u8| i64::from(value.cast_signed());
        let way = (speed(sprite.velocity_x()), speed(sprite.velocity_y()));
        let Some(facing) = Facing::of(way) else {
            return;
        };
        let pose = gait.pose(facing, self.get_u8(at::FRAME_COUNTER));
        self.set_sprite_graphics(slot, pose);
        self.set_sprite_scratch_d(slot, facing as u8);
    }
}

impl GameState {
    /// The way a character looks.
    #[must_use]
    pub fn facing(&self, slot: usize) -> Facing {
        Facing::from_number(self.get_u8(at::SPRITE_D + slot))
    }

    /// Whether a character's picture has to be shown turned around.
    #[must_use]
    pub fn is_turned(&self, slot: usize) -> bool {
        let kind = self.get_u8(at::SPRITE_TYPE + slot);
        let turned = self.quest().gait(kind).map(|gait| gait.turns);
        turned.unwrap_or(Some(Facing::Left)) == Some(self.facing(slot))
    }

    /// The tiles, among some across and down, that solid characters stand on.
    #[must_use]
    pub fn occupied_tiles(&self, area: [Range<i64>; 2]) -> BTreeSet<TilePlace> {
        let first = |place: i64| place.div_euclid(TILE_SIZE);
        let last = |place: i64| (place + TILE_SIZE - 1).div_euclid(TILE_SIZE);
        let everyone = self.solid_characters(Some(&area)).into_iter();
        let tiles = everyone.flat_map(|(x, y)| {
            (first(y)..=last(y)).flat_map(move |row| (first(x)..=last(x)).map(move |at| (at, row)))
        });
        tiles
            .filter(|(column, row)| area[0].contains(column) && area[1].contains(row))
            .collect()
    }
}

/// How deep the hero's feet are inside someone who stands at a place.
fn depth((x, y): WidePlace, (left, top): WidePlace) -> i64 {
    /// The part of the hero that meets walls: its start and end.
    const ACROSS: Range<i64> = 1..15;
    const DOWN: Range<i64> = 9..23;
    let across = (x + ACROSS.end).min(left + TILE_SIZE) - (x + ACROSS.start).max(left);
    let down = (y + DOWN.end).min(top + TILE_SIZE) - (y + DOWN.start).max(top);
    across.min(down).max(0)
}

/// Where the hero comes to on the way from one place to the next when there
/// are solid characters. Whoever is inside one already can get out.
pub(crate) fn stop_at(solids: &[WidePlace], before: WidePlace, now: WidePlace) -> WidePlace {
    let is_free = |place: WidePlace| {
        let mut solids = solids.iter();
        solids.all(|&solid| depth(place, solid) == 0 || depth(place, solid) < depth(before, solid))
    };
    // Along someone, if not into them.
    [now, (now.0, before.1), (before.0, now.1)]
        .into_iter()
        .find(|&place| is_free(place))
        .unwrap_or(before)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nobody_walks_into_someone_solid() {
        let solids = [(160, 160)];
        // From the left: the feet end 15 dots right of the hero's place.
        let (mut place, mut turns) = ((120, 150), 0);
        while turns < 100 {
            place = stop_at(&solids, place, (place.0 + 2, place.1));
            turns += 1;
        }
        assert_eq!(place, (144, 150));
        // Aslant, they slide along.
        assert_eq!(stop_at(&solids, place, (146, 152)), (144, 152));
        assert_eq!(stop_at(&solids, (160, 137), (160, 139)), (160, 137));
    }

    #[test]
    fn whoever_is_inside_someone_gets_out() {
        let solids = [(160, 160)];
        let mut place = (156, 150);
        for _ in 0..20 {
            let next = stop_at(&solids, place, (place.0 - 1, place.1));
            assert_ne!(next, place);
            place = next;
        }
    }

    #[test]
    fn everyone_looks_where_they_go() {
        assert_eq!(Facing::of((3, -2)), Some(Facing::Right));
        assert_eq!(Facing::of((-3, 2)), Some(Facing::Left));
        assert_eq!(Facing::of((2, -3)), Some(Facing::Up));
        assert_eq!(Facing::of((2, 3)), Some(Facing::Down));
        assert_eq!(Facing::of((0, 0)), None);
        for facing in [Facing::Right, Facing::Left, Facing::Down, Facing::Up] {
            assert_eq!(Facing::from_number(facing as u8), facing);
        }
    }
}
