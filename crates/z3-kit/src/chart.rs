//! The map of a dungeon: the real form of every room that the hero was in,
//! with what is sunken in it, its doors and its chest. A small one is always
//! in the corner, and a large one lies over the picture when asked for.

use std::sync::Arc;

use z3_engine::drawing::artwork::Image;
use z3_engine::game_state::GameState;
use z3_engine::overworld::land::TilePlace;

use crate::art;
use crate::dungeon::{self, Role, Spot, Way, Works, fact};
use crate::stage::{self, LIGHT, facts, show_on_screen, write};

type Dot = [u8; 4];

const NOTHING: Dot = [0; 4];
const RIM: Dot = [206, 196, 226, 255];
const DIM_RIM: Dot = [92, 92, 140, 230];
const UNKNOWN: Dot = [48, 50, 96, 210];
const BUSY: Dot = [178, 116, 112, 230];
const DONE: Dot = [104, 126, 186, 230];
const PIT: Dot = [20, 16, 34, 230];
const LOCKED: Dot = [240, 176, 64, 255];
const GREAT: Dot = [240, 84, 84, 255];
const SHUTTER: Dot = [150, 150, 160, 255];
const WATER: Dot = [58, 108, 196, 230];
const SPOTS: [Dot; 3] = [
    // The hero, a chest and a ruler.
    [130, 255, 150, 255],
    [255, 206, 84, 255],
    [255, 72, 72, 255],
];

/// Turns the large map on or off.
pub fn toggle(state: &mut GameState) {
    let shown = state.flag(facts::MAP);
    state.set_flag(facts::MAP, !shown);
}

/// What the hero knows of a room.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Known {
    Nothing,
    /// Only from the map that lay in a chest.
    Form,
    Seen,
    Solved,
}

struct Chart<'a> {
    works: &'a Works,
    rooms: Vec<Known>,
    opened: Vec<bool>,
    hero: TilePlace,
    /// The middle of what is marked, and how.
    marks: Vec<(TilePlace, Dot)>,
}

impl<'a> Chart<'a> {
    fn new(state: &GameState, number: usize, works: &'a Works) -> Self {
        let land = dungeon::land_of(number);
        let has_map = state.flag(fact::map(number));
        let count = works.plan.rooms.len();
        let know = |room: usize| match state.flag(fact::seen(number, room)) {
            true if dungeon::is_solved(state, land, works, room) => Known::Solved,
            true => Known::Seen,
            false if has_map => Known::Form,
            false => Known::Nothing,
        };
        let rooms: Vec<_> = (0..count).map(know).collect();
        let mut marks = Vec::new();
        for (room, known) in works.plan.rooms.iter().zip(&rooms) {
            // A hidden chest stays a secret, unless the map tells of it.
            if let Some(chest) = room.chest() {
                let tile = state.tile_of_land(land, chest);
                let shows = has_map || *known != Known::Nothing && tile == Some(works.tiles.chest);
                if shows && tile != Some(works.tiles.open_chest) {
                    marks.push((chest, SPOTS[1]));
                }
            }
            if room.role == Role::Ruler && *known != Known::Nothing && *known != Known::Solved {
                let [across, down] = room.bounds();
                let middle = (
                    i64::midpoint(across.start, across.end),
                    i64::midpoint(down.start, down.end),
                );
                marks.push((middle, SPOTS[2]));
            }
        }
        let links = 0..works.plan.links.len();
        Self {
            works,
            opened: links
                .map(|link| dungeon::is_opened(state, number, link))
                .collect(),
            rooms,
            hero: stage::hero_tile(state),
            marks,
        }
    }

    fn dot(&self, (column, row): TilePlace) -> Dot {
        let (wide, high) = self.works.plan.tiles();
        if !(0..wide).contains(&column) || !(0..high).contains(&row) {
            return NOTHING;
        }
        let of_room = |room: usize, seen: Dot| match self.rooms[room] {
            Known::Nothing => NOTHING,
            Known::Form => UNKNOWN,
            Known::Seen | Known::Solved => seen,
        };
        match self.works.chart[(row * wide + column) as usize] {
            Spot::Rock => NOTHING,
            Spot::Rim(room) => match self.rooms[room] {
                Known::Nothing => NOTHING,
                Known::Form => DIM_RIM,
                _ => RIM,
            },
            Spot::Floor(room) if self.rooms[room] == Known::Solved => DONE,
            Spot::Floor(room) => of_room(room, BUSY),
            Spot::Pit(room) => of_room(room, PIT),
            Spot::Water(room) => of_room(room, WATER),
            Spot::Way(link) => self.way(link),
        }
    }

    fn way(&self, number: usize) -> Dot {
        let link = &self.works.plan.links[number];
        let known = self.rooms[link.from].max(self.rooms[link.to]);
        match (known, link.way) {
            (Known::Nothing, _) => NOTHING,
            // Nobody sees a crack on a map.
            (_, Way::Cracked) if !self.opened[number] => NOTHING,
            (Known::Form, _) => UNKNOWN,
            (_, Way::Locked) if !self.opened[number] => LOCKED,
            (_, Way::Great) if !self.opened[number] => GREAT,
            (_, Way::Shutter) if !self.opened[number] => SHUTTER,
            _ => DONE,
        }
    }

    /// The map with one dot for `tiles` tiles, or `dots` for each.
    fn paint(&self, tiles: i64, dots: i64, blinks: bool) -> Arc<Image> {
        let (wide, high) = self.works.plan.tiles();
        let size = (wide * dots / tiles, high * dots / tiles);
        // Marks are two dots wide on the small map, and four on the large.
        let half = dots;
        let at = |(x, y): TilePlace| {
            (
                (x * 2 + 1) * dots / tiles / 2,
                (y * 2 + 1) * dots / tiles / 2,
            )
        };
        let hero = (blinks.then_some(self.hero), SPOTS[0]);
        let marks = self.marks.iter().map(|(place, dot)| (*place, *dot));
        let marks = marks.chain(hero.0.map(|place| (place, hero.1)));
        let marks: Vec<_> = marks.map(|(place, dot)| (at(place), dot)).collect();
        art::paint(size.0 as usize, size.1 as usize, |x, y| {
            let (x, y) = (i64::from(x), i64::from(y));
            let near = |middle: TilePlace| {
                (middle.0 - half..middle.0 + half).contains(&x)
                    && (middle.1 - half..middle.1 + half).contains(&y)
            };
            // The hero is the last, and on top of everything.
            let mark = marks.iter().rev().find(|(middle, _)| near(*middle));
            mark.map_or_else(
                || self.dot((x * tiles / dots, y * tiles / dots)),
                |(_, dot)| *dot,
            )
        })
    }
}

impl Known {
    fn max(self, other: Self) -> Self {
        if self as u8 >= other as u8 {
            self
        } else {
            other
        }
    }
}

/// Shows the map of the dungeon that the hero is in.
pub fn show(state: &mut GameState, number: usize, works: &Works) {
    /// The hero is shown for so many turns, and then not.
    const BLINK: i64 = 16;
    let blinks = stage::turns(state) / BLINK % 2 == 0;
    let chart = Chart::new(state, number, works);
    if !state.flag(facts::MAP) {
        let map = chart.paint(2, 1, blinks);
        let (wide, high) = (map.width() as i64, map.height() as i64);
        /// Where its bottom right corner is.
        const CORNER: (i64, i64) = (250, 218);
        show_on_screen(state, &map, CORNER.0 - wide, CORNER.1 - high);
        return;
    }
    const PAPER: Dot = [12, 12, 28, 190];
    const EDGE: i64 = 4;
    const MIDDLE: (i64, i64) = (128, 118);
    const TITLE: i64 = 14;
    let map = chart.paint(1, 2, blinks);
    let (wide, high) = (map.width() as i64, map.height() as i64);
    let paper = art::paint(
        (wide + EDGE * 2) as usize,
        (high + EDGE * 2) as usize,
        |_, _| PAPER,
    );
    let (left, top) = (MIDDLE.0 - wide / 2, MIDDLE.1 - high / 2);
    show_on_screen(state, &paper, left - EDGE, top - EDGE);
    show_on_screen(state, &map, left, top);
    write(state, works.plan.name, left, top - TITLE, LIGHT);
}
