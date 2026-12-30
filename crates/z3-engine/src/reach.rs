//! Pictures larger than the original can show.
//!
//! The original stores a character's place on the screen in nine bits across
//! and eight bits down. That is enough up to [`ORIGINAL_MOST`]. A player that
//! shows more says so with [`GameState::set_reach`]; from then on characters
//! stay awake as far as the picture goes, and the exact place of each of their
//! pictures is kept beside the original's bytes.

use crate::cel::CEL_ENTRY_COUNT;
use crate::fields::{self as at, Field};
use crate::game::Game;
use crate::game_state::GameState;
use crate::screen::Margins;

/// The largest picture the original's numbers are enough for.
pub const ORIGINAL_MOST: Margins = Margins::new(96, 96, 16);

/// Dots shown beyond the original's picture.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Reach {
    pub side: u16,
    pub above: u16,
    pub below: u16,
}

/// A place on the screen. The original's picture starts at its origin.
pub type Spot = (i32, i32);

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum Place {
    #[default]
    Unknown,
    /// The bytes name the place nearest to this one.
    Near(Spot),
    Exact(Spot),
}

/// Where the pictures of one list are.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct Places(Vec<Place>);

impl Places {
    fn set(&mut self, index: usize, place: Place) {
        self.0.resize(CEL_ENTRY_COUNT, Place::Unknown);
        if let Some(entry) = self.0.get_mut(index) {
            *entry = place;
        }
    }

    pub(crate) fn clear(&mut self) {
        self.0.clear();
    }

    /// The places of a list, given in the picture chip's words. `None` means
    /// that the words tell the place, or that the picture is hidden.
    pub(crate) fn spots(&self, words: &[u16; 0x110]) -> Vec<Option<Spot>> {
        let places = 0..self.0.len();
        places
            .map(|index| {
                let low = words[index * 2];
                let ninth = words[0x100 + index / 8] >> (index % 8 * 2) & 1;
                self.spot(index, (low & 0xff | ninth << 8, low >> 8))
            })
            .collect()
    }

    fn spot(&self, index: usize, (x, y): (u16, u16)) -> Option<Spot> {
        match *self.0.get(index)? {
            Place::Exact(spot) => Some(spot),
            Place::Near((near_x, near_y)) if y != HIDDEN => Some((
                nearest(i32::from(x), near_x, 0x200),
                nearest(i32::from(y), near_y, 0x100),
            )),
            _ => None,
        }
    }
}

/// A character's row on the screen that means it is not shown.
const HIDDEN: u16 = 0xf0;

/// One small picture that the engine's own rules drew: part of the hero, of a
/// splash, of flying leaves and so on.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DrawnCel {
    /// Its number this turn. The hero's follow each other.
    pub index: usize,
    /// Which picture it is, from the original's 512 for characters.
    pub number: u16,
    /// Which of the eight rows of colors it is shown with.
    pub colors: u8,
    /// Turned around, across and down.
    pub flipped: (bool, bool),
    /// 16 by 16 dots instead of 8 by 8.
    pub large: bool,
    /// On the screen.
    pub place: Spot,
}

/// The number nearest to `near` that differs from `value` by whole `steps`.
const fn nearest(value: i32, near: i32, steps: i32) -> i32 {
    let distance = (value - near).rem_euclid(steps);
    if distance >= steps / 2 {
        near + distance - steps
    } else {
        near + distance
    }
}

fn spot(x: u16, y: u16) -> Spot {
    (i32::from(x.cast_signed()), i32::from(y.cast_signed()))
}

impl GameState {
    /// Lets characters act and appear this far beyond the original's picture.
    /// `None` keeps to what the original does.
    pub const fn set_reach(&mut self, reach: Option<Reach>) {
        self.reach = reach;
    }

    #[must_use]
    pub const fn reach(&self) -> Option<Reach> {
        self.reach
    }

    /// What the engine's own rules drew this turn, the nearest first. Quests
    /// with pictures of their own show it with those.
    #[must_use]
    pub fn drawn_cels(&self) -> Vec<DrawnCel> {
        const MOST_RIGHT: i32 = 0x100 + ORIGINAL_MOST.right as i32;
        let own = (
            self.bytes_at(at::CEL_BUF, CEL_ENTRY_COUNT * 4),
            self.bytes_at(at::BYTEWISE_EXTENDED_CEL, CEL_ENTRY_COUNT),
        );
        let groups = self.other_groups().iter();
        let groups = groups.map(|group| (group.cel_bytes(), group.places()));
        let lists = std::iter::once((own, &self.cel_places)).chain(groups);
        let entries = lists.flat_map(|((entries, more), places)| {
            let entries = entries.as_chunks::<4>().0.iter().zip(more);
            entries
                .enumerate()
                .map(move |(entry, cel)| (places, entry, cel))
        });
        type Listed<'a> = (&'a Places, usize, (&'a [u8; 4], &'a u8));
        let cel = |(index, listed): (usize, Listed<'_>)| {
            let (places, entry, (&[x, y, number, flags], &more)) = listed;
            let x = u16::from(x) | u16::from(more & 1) << 8;
            let place = places.spot(entry, (x, u16::from(y)));
            if place.is_none() && u16::from(y) == HIDDEN {
                return None;
            }
            let place = place.unwrap_or_else(|| {
                let (x, y) = (i32::from(x), i32::from(y));
                let left = i32::from(x >= MOST_RIGHT) * 0x200;
                (x - left, y - i32::from(y > i32::from(HIDDEN)) * 0x100)
            });
            Some(DrawnCel {
                index,
                number: u16::from(number) | u16::from(flags & 1) << 8,
                colors: flags >> 1 & 7,
                flipped: (flags & 0x40 != 0, flags & 0x80 != 0),
                large: more & 2 != 0,
                place,
            })
        };
        entries.enumerate().filter_map(cel).collect()
    }

    /// The places of all characters' pictures, a list for each list of cels.
    #[must_use]
    pub(crate) fn cel_spots(&self, first: &[u16; 0x110]) -> Vec<Vec<Option<Spot>>> {
        let mut spots = vec![self.cel_places.spots(first)];
        let groups = self.other_groups().iter();
        spots.extend(groups.map(|group| group.places().spots(&group.picture_words())));
        spots
    }
}

impl Game<'_> {
    /// How far the picture goes to each side. `extended` is the original's
    /// own number for its extended picture.
    pub(crate) fn side_reach(&self, extended: u16) -> u16 {
        const EXTENDED: u32 = 1;
        let original = if self.get_u32(at::ENHANCED_FEATURES) & EXTENDED != 0 {
            extended
        } else {
            0
        };
        self.memory()
            .reach()
            .map_or(original, |reach| reach.side.max(original))
    }

    pub(crate) fn reach_above(&self) -> u16 {
        self.memory().reach().map_or(0, |reach| reach.above)
    }

    pub(crate) fn reach_below(&self) -> u16 {
        self.memory().reach().map_or(0, |reach| reach.below)
    }

    /// Everything drawn next belongs near this place in the world. Ends with
    /// [`Self::stop_drawing_near`].
    pub(crate) fn draw_near(&mut self, x: u16, y: u16) {
        if self.memory().reach().is_some() {
            let x = x.wrapping_sub(self.get_u16(at::BACK_SCROLL_X));
            let y = y.wrapping_sub(self.get_u16(at::BACK_SCROLL_Y));
            self.bytes_mut().drawing_near = Some(spot(x, y));
        }
    }

    /// [`Self::draw_near`] with the coordinates in tables of low and high bytes.
    pub(crate) fn draw_near_slot(&mut self, [x_low, x_high, y_low, y_high]: [Field; 4]) {
        if self.memory().reach().is_some() {
            let word = |low, high| u16::from_le_bytes([self.get_u8(low), self.get_u8(high)]);
            let (x, y) = (word(x_low, x_high), word(y_low, y_high));
            self.draw_near(x, y);
        }
    }

    pub(crate) fn stop_drawing_near(&mut self) {
        self.bytes_mut().drawing_near = None;
    }

    /// Notes that a picture was drawn with the original's bytes.
    #[inline]
    pub(crate) fn note_cel(&mut self, index: usize) {
        if self.memory().reach().is_some() {
            let near = self.memory().drawing_near;
            let place = near.map_or(Place::Unknown, Place::Near);
            self.bytes_mut().cel_places.set(index, place);
        }
    }

    /// Notes the exact place of a picture just drawn.
    #[inline]
    pub(crate) fn note_exact_cel(&mut self, index: usize, x: u16, y: u16) {
        if let Some(reach) = self.memory().reach() {
            const PICTURE: i32 = 16;
            let (x, y) = spot(x, y);
            let side = i32::from(reach.side);
            let across = -side - PICTURE..0x100 + side;
            let down = -i32::from(reach.above) - PICTURE..0xf0 + i32::from(reach.below);
            let seen = across.contains(&x) && down.contains(&y);
            let place = if seen {
                Place::Exact((x, y))
            } else {
                Place::Unknown
            };
            self.bytes_mut().cel_places.set(index, place);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cel;

    #[test]
    fn places_far_away_are_told_apart() {
        assert_eq!(nearest(44, 300, 0x100), 300);
        assert_eq!(nearest(40, 300, 0x100), 296);
        assert_eq!(nearest(0x1f8, 3, 0x200), -8);
        let mut state = GameState::filled(0);
        state.set_reach(Some(Reach {
            side: 500,
            above: 200,
            below: 300,
        }));
        let mut game = Game::new(&mut state);
        game.draw_near(700, 400);
        cel::set_plain(&mut game, 0, 188, 140, 0, 0, 0);
        cel::set_helper0(&mut game, 1, 700, 400, 0, 0, 0);
        cel::set_helper0(&mut game, 2, 900, 400, 0, 0, 0);
        game.stop_drawing_near();
        cel::set_plain(&mut game, 3, 8, 8, 0, 0, 0);
        let mut words = [0; 0x110];
        words[0] = 140 << 8 | 188;
        // The second is at 0xf0 in the bytes, where the original hides things.
        words[2] = 0xf0 << 8;
        let spots = game.memory().cel_spots(&words);
        assert_eq!(spots[0][0], Some((700, 396)));
        assert_eq!(spots[0][1], Some((700, 400)));
        assert_eq!(spots[0][2], None);
        assert_eq!(spots[0][3], None);
    }

    #[test]
    fn nothing_is_noted_for_the_originals_picture() {
        let mut state = GameState::filled(0);
        let mut game = Game::new(&mut state);
        game.draw_near(700, 400);
        cel::set_helper0(&mut game, 1, 700, 400, 0, 0, 0);
        assert_eq!(game.side_reach(0x40), 0);
        assert!(state.cel_places.0.is_empty());
        assert_eq!(state.drawing_near, None);
    }
}
