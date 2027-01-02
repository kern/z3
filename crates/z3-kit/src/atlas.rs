//! The map of an endless land, which fills in where the hero goes.
//!
//! The land is known in squares. Each is one bit of the quest's numbers, so
//! saved games keep the map as they keep everything else.

use std::sync::{Arc, LazyLock};

use z3_engine::drawing::artwork::Image;
use z3_engine::game_state::GameState;
use z3_engine::overworld::land::TilePlace;

use crate::art::{self, Dot};
use crate::stage::{self, LIGHT, facts, show_on_screen, write};
use crate::wilds::Wilds;

/// Tiles along each side of a square.
pub(crate) const SQUARE: i64 = 16;
/// The map has one dot for so many tiles along each side.
pub(crate) const SCALE: i64 = 2;
/// Dots along each side of a square.
pub(crate) const DOTS: i64 = SQUARE / SCALE;

/// The number that keeps a square, and its bit.
fn bit_of((column, row): TilePlace) -> (u64, u32) {
    /// The numbers of maps begin here.
    const MAPS: u64 = 1 << 52;
    /// Each number keeps so many squares across and down.
    const SIDE: i64 = 8;
    let part = |at: i64| u64::from((at.div_euclid(SIDE) as i16).cast_unsigned());
    let number = MAPS + (part(row) << u16::BITS | part(column));
    let bit = row.rem_euclid(SIDE) * SIDE + column.rem_euclid(SIDE);
    (number, bit as u32)
}

fn square_of((column, row): TilePlace) -> TilePlace {
    (column.div_euclid(SQUARE), row.div_euclid(SQUARE))
}

/// Whether the hero has been close to a tile.
#[must_use]
pub fn is_known(state: &GameState, place: TilePlace) -> bool {
    is_square_known(state, square_of(place))
}

fn is_square_known(state: &GameState, square: TilePlace) -> bool {
    let (number, bit) = bit_of(square);
    state.number(number) >> bit & 1 != 0
}

/// Notes what the hero sees.
pub fn explore(state: &mut GameState) {
    /// Tiles that are seen to each side.
    const SEEN: (i64, i64) = (12, 7);
    let (column, row) = stage::hero_tile(state);
    let first = square_of((column - SEEN.0, row - SEEN.1));
    let last = square_of((column + SEEN.0, row + SEEN.1));
    for down in first.1..=last.1 {
        for across in first.0..=last.0 {
            if !is_square_known(state, (across, down)) {
                let (number, bit) = bit_of((across, down));
                let known = state.number(number) | 1 << bit;
                state.set_number(number, known);
            }
        }
    }
}

/// The map on the screen, in dots.
mod sheet {
    pub const WIDTH: i64 = 208;
    pub const HEIGHT: i64 = 168;
    pub const LEFT: i64 = 24;
    pub const TOP: i64 = 38;
    /// The width of its edge.
    pub const EDGE: i64 = 3;
    /// From the top of the sheet up to its title.
    pub const TITLE: i64 = 14;
}

const PAPER: Dot = [48, 42, 52, 236];
const FRAME: Dot = [214, 176, 96, 255];
const LINE: Dot = [24, 18, 34, 255];
const HERO: Dot = [130, 255, 150, 255];
const BED: Dot = [255, 255, 255, 255];
const VILLAGE: Dot = [255, 214, 92, 255];
const WAY_DOWN: Dot = [255, 72, 72, 255];
const WAS_THERE: Dot = [150, 96, 120, 255];

static EDGE: LazyLock<Arc<Image>> = LazyLock::new(|| {
    let (width, height) = (
        sheet::WIDTH + sheet::EDGE * 2,
        sheet::HEIGHT + sheet::EDGE * 2,
    );
    let (right, bottom) = (width as i32 - 1, height as i32 - 1);
    art::paint(width as usize, height as usize, |x, y| {
        match i64::from(x.min(right - x).min(y).min(bottom - y)) {
            0 => LINE,
            edge if edge < sheet::EDGE => FRAME,
            _ => PAPER,
        }
    })
});

/// A mark with a dark line around it.
fn mark(color: Dot) -> Arc<Image> {
    const SIZE: usize = 5;
    const LAST: i32 = SIZE as i32 - 1;
    art::paint(SIZE, SIZE, |x, y| {
        let is_edge = x == 0 || y == 0 || x == LAST || y == LAST;
        if is_edge { LINE } else { color }
    })
}

/// Shows the map with the hero in its middle.
pub fn show(state: &mut GameState, wilds: &Wilds, title: &str) {
    /// The hero blinks: so many turns on, and as many off.
    const BLINK: i64 = 16;
    let here = stage::hero_tile(state);
    // The first tile of the map, at the corner of a dot.
    let corner = (
        (here.0.div_euclid(SCALE) - sheet::WIDTH / 2) * SCALE,
        (here.1.div_euclid(SCALE) - sheet::HEIGHT / 2) * SCALE,
    );
    let mut dots = vec![Dot::default(); (sheet::WIDTH * sheet::HEIGHT) as usize];
    let first = square_of(corner);
    let last = square_of((
        corner.0 + sheet::WIDTH * SCALE,
        corner.1 + sheet::HEIGHT * SCALE,
    ));
    for down in first.1..=last.1 {
        for across in first.0..=last.0 {
            if !is_square_known(state, (across, down)) {
                continue;
            }
            let square = wilds.chart_of((across, down));
            let left = (across * SQUARE - corner.0) / SCALE;
            let top = (down * SQUARE - corner.1) / SCALE;
            for (number, dot) in (0..).zip(square.iter()) {
                let (x, y) = (left + number % DOTS, top + number / DOTS);
                if (0..sheet::WIDTH).contains(&x) && (0..sheet::HEIGHT).contains(&y) {
                    dots[(y * sheet::WIDTH + x) as usize] = *dot;
                }
            }
        }
    }
    let map = Arc::new(Image::new(sheet::WIDTH as usize, dots));
    let edge = (sheet::LEFT - sheet::EDGE, sheet::TOP - sheet::EDGE);
    show_on_screen(state, &EDGE, edge.0, edge.1);
    show_on_screen(state, &map, sheet::LEFT, sheet::TOP);
    for (place, color) in marks(state, wilds, here) {
        let (x, y) = ((place.0 - corner.0) / SCALE, (place.1 - corner.1) / SCALE);
        let image = mark(color);
        let half = image.width() as i64 / 2;
        let is_inside =
            (half..sheet::WIDTH - half).contains(&x) && (half..sheet::HEIGHT - half).contains(&y);
        let is_shown = color != HERO || stage::turns(state) / BLINK % 2 == 0;
        if is_inside && is_shown {
            let (left, top) = (sheet::LEFT + x - half, sheet::TOP + y - half);
            show_on_screen(state, &image, left, top);
        }
    }
    write(state, title, sheet::LEFT, sheet::TOP - sheet::TITLE, LIGHT);
}

/// What is marked, and the color of each. The hero is the last.
fn marks(state: &GameState, wilds: &Wilds, here: TilePlace) -> Vec<(TilePlace, Dot)> {
    let reach = sheet::WIDTH.max(sheet::HEIGHT) * SCALE / 2;
    let mut marks = Vec::new();
    for place in wilds.known_places(here, reach, |tile| is_known(state, tile)) {
        let way_down = place.outside();
        let spot = way_down.unwrap_or(place.middle);
        if !is_known(state, spot) {
            continue;
        }
        if way_down.is_some() {
            let was_there = crate::places::was_below(state, place.plot);
            marks.push((spot, if was_there { WAS_THERE } else { WAY_DOWN }));
        } else if place.sells() {
            marks.push((spot, VILLAGE));
        }
    }
    if state.flag(facts::HAS_BED) {
        let [column, row, ..] = facts::BED.map(|fact| state.number(fact));
        marks.push(((column, row), BED));
    }
    marks.push((here, HERO));
    marks
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn every_square_has_a_bit_of_its_own() {
        const FAR: i64 = 20;
        let squares = (-FAR..FAR).flat_map(|row| (-FAR..FAR).map(move |column| (column, row)));
        let all: BTreeSet<_> = squares.map(bit_of).collect();
        assert_eq!(all.len() as i64, FAR * FAR * 4);
    }
}
