//! Parts of what is shown on the screen above everything: bars, a frame, the
//! map of a dungeon, and darkness.

use std::sync::{Arc, LazyLock};

use z3_engine::artwork::{Depth, Image, Origin, Placed};
use z3_engine::game_state::GameState;
use z3_engine::land::WidePlace;
use z3_engine::numbers::Amount;

use crate::art::{self, Color, shade};
use crate::dungeon::{self, Works, fact};
use crate::foes::Foes;
use crate::gear::Gear;
use crate::looks;
use crate::sheet::picture;
use crate::stage::{self, LIGHT, show_on_screen, write};
use crate::things::{self, What};

const EDGE: [u8; 4] = [24, 18, 34, 255];
const GOLD: [u8; 4] = [214, 176, 96, 255];
const EMPTY: [u8; 4] = [38, 30, 48, 255];

/// A bar that is full up to some part of a whole.
pub fn show_bar(
    state: &mut GameState,
    (left, top, width): (i64, i64, usize),
    (part, whole): (i64, i64),
    color: Color,
) {
    const HEIGHT: i32 = 7;
    let last = width as i32 - 1;
    let full = (part.clamp(0, whole) * (width as i64 - 4) / whole.max(1)) as i32;
    let bar = art::paint(width, HEIGHT as usize, |x, y| {
        let edge = x.min(last - x).min(y).min(HEIGHT - 1 - y);
        let is_corner = (x == 0 || x == last) && (y == 0 || y == HEIGHT - 1);
        match edge {
            _ if is_corner => [0; 4],
            0 => EDGE,
            1 => GOLD,
            _ if x <= full + 1 => shade(color, 40 - y * 16),
            _ => EMPTY,
        }
    });
    show_on_screen(state, &bar, left, top);
}

/// A line of text in the middle of the screen.
pub fn show_title(state: &mut GameState, text: &str) {
    let left = 128 - text.len() as i64 * 7 / 2;
    write(state, text, left, 60, LIGHT);
}

/// A needle that points to something so many tiles across and down, and how
/// far away it is.
pub fn show_needle(state: &mut GameState, (across, down): (i64, i64)) {
    const RADIUS: f32 = 10.0;
    let length = (across as f32).hypot(down as f32).max(1.0);
    let way = (across as f32 / length, down as f32 / length);
    let image = art::paint(24, 24, |x, y| {
        let (x, y) = (x as f32 - 11.5, y as f32 - 11.5);
        let along = x * way.0 + y * way.1;
        let beside = (y * way.0 - x * way.1).abs();
        let from_middle = x.hypot(y);
        if along.abs() < RADIUS && beside < (RADIUS - along.abs()) * 0.3 {
            if along > 0.0 {
                [236, 60, 60, 255]
            } else {
                [230, 230, 240, 255]
            }
        } else if from_middle < 11.5 {
            [24, 30, 60, if from_middle > 10.5 { 255 } else { 150 }]
        } else {
            [0; 4]
        }
    });
    show_on_screen(state, &image, 224, 6);
    write(state, &format!("{length:.0}"), 226, 32, LIGHT);
}

/// A frame for the picture of what the hero has in hand.
static FRAME: LazyLock<Arc<Image>> = LazyLock::new(|| {
    art::paint(26, 24, |x, y| {
        let edge = x.min(25 - x).min(y).min(23 - y);
        match edge {
            0 => [24, 18, 34, 255],
            1 => [214, 176, 96, 255],
            _ => [18, 20, 44, 190],
        }
    })
});

/// What the hero carries: magic, the chosen weapon, coins and potions.
pub fn show_gear(state: &mut GameState, gear: &Gear) {
    let below = (state.amount(Amount::MaxHealth) / stage::HEART - 1) / 12 * 8;
    let magic = (state.amount(Amount::Magic), gear.magic);
    show_bar(state, (8, 19 + below, 64), magic, [72, 200, 112]);
    show_on_screen(state, &FRAME, 222, 4);
    if let Some(weapon) = gear.chosen(state) {
        let image = looks::image(gear.weapons[usize::from(weapon)].picture);
        let (wide, high) = (image.width() as i64, image.height() as i64);
        show_on_screen(state, &image, 235 - wide / 2, 16 - high / 2);
    }
    let coins = state.amount(Amount::Money);
    show_on_screen(state, &picture("coin-1"), 206, 27);
    write(state, &coins.to_string(), 218, 30, LIGHT);
    let potions = state.number(gear.numbers.potions);
    if potions > 0 {
        show_on_screen(state, &picture("potion-1"), 158, 6);
        write(state, &potions.to_string(), 174, 12, LIGHT);
    }
}

/// The health of the strong one who fights the hero.
pub fn show_champion(state: &mut GameState, foes: &Foes) {
    if let Some((kind, health)) = foes.champion(state) {
        show_bar(state, (40, 206, 140), (health, kind.health), [214, 52, 60]);
        write(state, kind.title, 40, 194, LIGHT);
    }
}

/// Everything about the dungeon that the hero is in: darkness, the map and
/// the keys.
pub fn show_dungeon(state: &mut GameState, number: usize, works: &Works) {
    let glows = glows(state);
    show_darkness(state, number, works, &glows);
    show_map(state, number, works);
    let keys = state.number(fact::keys(number));
    show_on_screen(state, &picture("key"), 185, 24);
    write(state, &keys.to_string(), 194, 30, LIGHT);
    if state.flag(fact::great_key(number)) {
        write(state, "Great key", 194, 42, [250, 200, 90]);
    }
}

/// What flies and glows, and how far its light reaches.
fn glows(state: &GameState) -> Vec<(WidePlace, i64)> {
    let all = things::all(state).into_iter();
    all.filter_map(|(_, thing)| {
        let reach = match thing.what {
            What::Bolt | What::Flame => 44,
            What::Fire | What::Frost | What::Spell => 26,
            _ => return None,
        };
        Some((thing.dot(), reach))
    })
    .collect()
}

/// The rooms that the hero has seen, and where they are.
fn show_map(state: &mut GameState, number: usize, works: &Works) {
    const ROOM: (i64, i64) = (11, 9);
    let hero = works
        .plan
        .room_at(stage::hero_tile(state))
        .map(|room| room.at);
    let seen: Vec<_> = works
        .plan
        .rooms
        .iter()
        .map(|room| {
            let solved = dungeon::is_solved(state, number as u64 + 1, works, room);
            (room.at, state.flag(fact::seen(number, room.at)), solved)
        })
        .collect();
    let blinks = state.number(stage::facts::TURNS) / 16 % 2 == 0;
    let size = (
        works.plan.size.0 * ROOM.0 + 3,
        works.plan.size.1 * ROOM.1 + 3,
    );
    let map = art::paint(size.0 as usize, size.1 as usize, |x, y| {
        let (x, y) = (i64::from(x) - 2, i64::from(y) - 2);
        let at = (x.div_euclid(ROOM.0), y.div_euclid(ROOM.1));
        let (x, y) = (x.rem_euclid(ROOM.0), y.rem_euclid(ROOM.1));
        let inside = x < ROOM.0 - 1 && y < ROOM.1 - 1;
        let known = seen.iter().find(|(room, ..)| *room == at);
        match known {
            Some((_, true, solved)) if inside => {
                let here = hero == Some(at) && (3..7).contains(&x) && (2..6).contains(&y);
                if here && blinks {
                    [120, 255, 150, 255]
                } else if *solved {
                    [104, 128, 190, 230]
                } else {
                    [176, 120, 120, 230]
                }
            }
            Some((_, false, _)) if inside => [44, 44, 74, 200],
            _ => [14, 14, 30, 160],
        }
    });
    show_on_screen(state, &map, 248 - size.0, 216 - size.1);
}

/// Darkness over a room whose braziers do not all burn. There is light around
/// the hero, everything that burns and `glows`, with how far each reaches.
fn show_darkness(state: &mut GameState, number: usize, works: &Works, glows: &[(WidePlace, i64)]) {
    const SIZE: (i64, i64) = (512, 320);
    const CORNER: (i64, i64) = (-128, -48);
    const DARKEST: i64 = 226;
    let Some(room) = works.plan.room_at(stage::hero_tile(state)) else {
        return;
    };
    if !room.dark {
        return;
    }
    let (lit, all) = dungeon::braziers(state, number as u64 + 1, works, room);
    let dark = if all == 0 {
        DARKEST * 3 / 4
    } else {
        DARKEST * (all - lit) / all
    };
    if dark == 0 {
        return;
    }
    let mut lights: Vec<(WidePlace, i64)> = vec![(stage::middle(state), 62)];
    for (place, letter) in dungeon::places(room) {
        let burns = letter == b'B' && state.land_tile(place) == Some(works.tiles.burning);
        if burns || letter == b'L' {
            lights.push(((place.0 * 16 + 8, place.1 * 16 + 8), 58));
        }
    }
    lights.extend(glows);
    let (left, top) = state.camera_place();
    let mut shades = vec![dark; (SIZE.0 * SIZE.1) as usize];
    let flicker = state.number(stage::facts::TURNS) / 5 % 3;
    for ((x, y), reach) in lights {
        let (x, y) = (x - left - CORNER.0, y - top - CORNER.1);
        let reach = reach + flicker;
        for row in (y - reach).max(0)..(y + reach).min(SIZE.1) {
            for column in (x - reach).max(0)..(x + reach).min(SIZE.0) {
                let far = (column - x).pow(2) + (row - y).pow(2);
                let part = (far * 256 / (reach * reach)).min(256);
                let shade = &mut shades[(row * SIZE.0 + column) as usize];
                // Light adds up where two meet.
                *shade = *shade * part * part / 65536;
            }
        }
    }
    let dots = shades.into_iter().map(|shade| [6, 4, 18, shade as u8]);
    state.place_artwork(Placed {
        image: Arc::new(Image::new(SIZE.0 as usize, dots.collect())),
        origin: Origin::Screen,
        x: CORNER.0,
        y: CORNER.1,
        depth: Depth::Characters,
    });
}
