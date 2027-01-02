//! Parts of what is shown on the screen above everything: bars, a frame
//! and darkness.

use std::sync::{Arc, LazyLock};

use z3_engine::drawing::artwork::Image;
use z3_engine::game_state::GameState;
use z3_engine::state::numbers::Amount;

use crate::art::{self, Color, Dot, shade};
use crate::cast::Cast;
use crate::chart;
use crate::darkness::{self, Light};
use crate::dungeon::{self, Way, Works, fact};
use crate::gear::Gear;
use crate::looks;
use crate::sheet::picture;
use crate::stage::{self, LIGHT, SCREEN, show_on_screen, write};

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
    /// What the frame takes of the width.
    const FRAME: i64 = 4;
    /// How light the first row is, and how much darker each is below it.
    const LIT: i32 = 40;
    const DARKER: i32 = 16;
    let last = width as i32 - 1;
    let full = (part.clamp(0, whole) * (width as i64 - FRAME) / whole.max(1)) as i32;
    let bar = art::paint(width, HEIGHT as usize, |x, y| {
        let edge = x.min(last - x).min(y).min(HEIGHT - 1 - y);
        let is_corner = (x == 0 || x == last) && (y == 0 || y == HEIGHT - 1);
        match edge {
            _ if is_corner => Dot::default(),
            0 => EDGE,
            1 => GOLD,
            _ if x <= full + 1 => shade(color, LIT - y * DARKER),
            _ => EMPTY,
        }
    });
    show_on_screen(state, &bar, left, top);
}

/// A line of text in the middle of the screen.
pub fn show_title(state: &mut GameState, text: &str) {
    /// It is a little left of the middle, so that it is not over the hero.
    const WIDTH: i64 = 7;
    const TOP: i64 = 60;
    let left = SCREEN.0 / 2 - text.len() as i64 * WIDTH / 2;
    write(state, text, left, TOP, LIGHT);
}

/// A needle that points to something so many tiles across and down, and how
/// far away it is.
pub fn show_needle(state: &mut GameState, (across, down): (i64, i64)) {
    const RADIUS: f32 = 10.0;
    /// How wide the needle is in the middle, in parts of its length.
    const WIDE: f32 = 0.3;
    const SIZE: usize = 24;
    const MIDDLE: f32 = (SIZE as f32 - 1.0) / 2.0;
    const RIM: f32 = MIDDLE - 1.0;
    const NORTH: Dot = [236, 60, 60, 255];
    const SOUTH: Dot = [230, 230, 240, 255];
    const EDGE: Dot = [24, 30, 60, 255];
    const GLASS: Dot = [24, 30, 60, 150];
    const PLACE: (i64, i64) = (224, 6);
    const WORDS: (i64, i64) = (226, 32);
    let length = (across as f32).hypot(down as f32).max(1.0);
    let way = (across as f32 / length, down as f32 / length);
    let image = art::paint(SIZE, SIZE, |x, y| {
        let (x, y) = (x as f32 - MIDDLE, y as f32 - MIDDLE);
        let along = x * way.0 + y * way.1;
        let beside = (y * way.0 - x * way.1).abs();
        let from_middle = x.hypot(y);
        if along.abs() < RADIUS && beside < (RADIUS - along.abs()) * WIDE {
            if along > 0.0 { NORTH } else { SOUTH }
        } else if from_middle < MIDDLE {
            if from_middle > RIM { EDGE } else { GLASS }
        } else {
            Dot::default()
        }
    });
    show_on_screen(state, &image, PLACE.0, PLACE.1);
    write(state, &format!("{length:.0}"), WORDS.0, WORDS.1, LIGHT);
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
///
/// `held` is shown in place of a weapon.
pub fn show_gear(state: &mut GameState, gear: &Gear, held: Option<Arc<Image>>) {
    /// The bar is below the hearts, of which each line has so many.
    const HEARTS: i64 = 12;
    const HIGH: i64 = 8;
    const MAGIC: (i64, i64, usize) = (8, 19, 64);
    const GREEN: Color = [72, 200, 112];
    /// The frame, and the middle of what is in it.
    const FRAMED: (i64, i64) = (222, 4);
    const MIDDLE: (i64, i64) = (235, 16);
    const COIN: (i64, i64) = (206, 27);
    const COINS: (i64, i64) = (218, 30);
    const POTION: (i64, i64) = (158, 6);
    const POTIONS: (i64, i64) = (174, 12);
    let below = (state.amount(Amount::MaxHealth) / stage::HEART - 1) / HEARTS * HIGH;
    let magic = (state.amount(Amount::Magic), gear.magic);
    let (left, top, width) = MAGIC;
    show_bar(state, (left, top + below, width), magic, GREEN);
    show_on_screen(state, &FRAME, FRAMED.0, FRAMED.1);
    let weapon = gear.chosen(state);
    let weapon = weapon.map(|weapon| gear.weapons[usize::from(weapon)].picture);
    if let Some(image) = held.or_else(|| weapon.map(looks::image)) {
        let (wide, high) = (image.width() as i64, image.height() as i64);
        show_on_screen(state, &image, MIDDLE.0 - wide / 2, MIDDLE.1 - high / 2);
    }
    let coins = state.amount(Amount::Money);
    show_on_screen(state, &picture("coin-1"), COIN.0, COIN.1);
    write(state, &coins.to_string(), COINS.0, COINS.1, LIGHT);
    let potions = state.number(gear.numbers.potions);
    if potions > 0 {
        show_on_screen(state, &picture("potion-1"), POTION.0, POTION.1);
        write(state, &potions.to_string(), POTIONS.0, POTIONS.1, LIGHT);
    }
}

/// The health of the strong one who fights the hero.
pub fn show_champion(state: &mut GameState, cast: &Cast) {
    if let Some((kind, health)) = cast.champion(state) {
        const BAR: (i64, i64, usize) = (40, 206, 140);
        const TITLE: (i64, i64) = (40, 194);
        const RED: Color = [214, 52, 60];
        show_bar(state, BAR, (health, kind.health), RED);
        write(state, kind.title, TITLE.0, TITLE.1, LIGHT);
    }
}

/// Everything about the dungeon that the hero is in: darkness, the map and
/// the keys.
pub fn show_dungeon(state: &mut GameState, number: usize, works: &Works) {
    const KEY: (i64, i64) = (185, 24);
    const KEYS: (i64, i64) = (194, 30);
    const GREAT: (i64, i64) = (194, 42);
    const YELLOW: Color = [250, 200, 90];
    show_darkness(state, number, works);
    chart::show(state, number, works);
    if works.plan.links.iter().all(|link| link.way != Way::Locked) {
        return;
    }
    let keys = state.number(fact::keys(number));
    show_on_screen(state, &picture("key"), KEY.0, KEY.1);
    write(state, &keys.to_string(), KEYS.0, KEYS.1, LIGHT);
    if state.flag(fact::great_key(number)) {
        write(state, "Great key", GREAT.0, GREAT.1, YELLOW);
    }
}

/// Darkness over a room whose braziers do not all burn. There is light around
/// the hero and everything that burns or glows.
fn show_darkness(state: &mut GameState, number: usize, works: &Works) {
    const COLOR: Color = [6, 4, 18];
    const DARKEST: i64 = 226;
    /// Nobody can light a room that has none.
    const WITHOUT_FIRES: i64 = DARKEST * 3 / 4;
    /// How far the hero sees, and how far fires light the room.
    const SIGHT: i64 = 62;
    const FIRE: i64 = 58;
    let Some(room) = works.plan.room_at(stage::hero_tile(state)) else {
        return;
    };
    let plan = &works.plan.rooms[room];
    if !plan.dark {
        return;
    }
    let (lit, all) = dungeon::braziers(state, dungeon::land_of(number), works, room);
    let dark = if all == 0 {
        WITHOUT_FIRES
    } else {
        DARKEST * (all - lit) / all
    };
    let mut lights = vec![Light {
        place: stage::middle(state),
        reach: SIGHT,
    }];
    for (place, letter) in plan.places() {
        let burns = letter == b'B' && state.land_tile(place) == Some(works.tiles.burning);
        if burns || letter == b'L' {
            lights.push(Light {
                place: stage::middle_of(place),
                reach: FIRE,
            });
        }
    }
    lights.extend(darkness::glows(state));
    darkness::show(state, COLOR, dark, &lights);
}
