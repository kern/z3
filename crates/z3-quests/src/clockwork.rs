//! Clockwork Paths: plates call bridges for a while, and crystals remember
//! for good. The clocks run far longer than a byte of turns.

use std::ops::Range;
use std::sync::{Arc, LazyLock};

use z3_engine::artwork::Image;
use z3_engine::fields as at;
use z3_engine::game::Game;
use z3_engine::game_state::GameState;
use z3_engine::integration::IntegratedGame;
use z3_engine::land::{Arrival, Ground, Inhabitant, Land, TILE_SIZE, Tile, TileLook, TilePlace};
use z3_engine::quest::{ActiveQuest, Quest};
use z3_engine::scenes::QuestScenes;
use z3_engine::sprite_state::SpriteInitialProperties;

use crate::kit::{self, Beginning, Host, facts, standing_on};
use crate::sheet::{picture, pictures};
use crate::{pilot, sounds};

pub const QUEST: ActiveQuest = ActiveQuest::new(&ClockworkPaths);

const GREETING: &str = "Step on a plate and its\n\
bridge appears - but only\n\
until its clock runs out!";
const DONE: &str = "The great clock runs\n\
again, and every bridge\n\
is here to stay.";

const GEAR: u8 = 0;

/// `#` wall, `.` floor, ` ` pit, `@` hero, `1` to `3` plates, `a` to `c`
/// their bridges, `*` gears, `D` the door that three gears open, `E` the
/// great clock.
const MAP: [&str; 34] = [
    "##########################",
    "##########################",
    "###########....###########",
    "###########.E..###########",
    "###########....###########",
    "############DD############",
    "##....................2.##",
    "##.*....................##",
    "##      bb              ##",
    "##      bb        ..*.  ##",
    "##      bb        3...  ##",
    "##      bb         cc   ##",
    "##      bb         cc   ##",
    "##      bb         cc   ##",
    "##      bb         cc   ##",
    "##......................##",
    "##......................##",
    "##.3.................2..##",
    "##.............1........##",
    "############..############",
    "##        ##aa##        ##",
    "##        ##aa##        ##",
    "##        ##aa##        ##",
    "##        ##aa##        ##",
    "##        ##aa##        ##",
    "############..############",
    "##......................##",
    "##......................##",
    "##...1..............*...##",
    "##......................##",
    "##.........@............##",
    "##......................##",
    "##########################",
    "##########################",
];
const GEARS: i64 = 3;
/// Turns that each bridge stays.
const TIMES: [u64; 3] = [480, 540, 540];

const WALL: Tile = 0;
const FLOOR: Tile = 1;
const PIT: Tile = 2;
const BRIDGE: Tile = 3;
const DOOR: Tile = 4;
const CLOCK: Tile = 5;
const PLATE: Tile = 6;
const PLATE_DOWN: Tile = 7;

#[must_use]
pub fn content() -> Vec<u8> {
    kit::content(&[GREETING, DONE])
}

fn letter((column, row): TilePlace) -> u8 {
    let line = usize::try_from(row).ok().and_then(|row| MAP.get(row));
    let column = usize::try_from(column).ok();
    let letter = column.and_then(|column| line?.as_bytes().get(column));
    letter.copied().unwrap_or(b'#')
}

fn find(wanted: u8) -> Vec<TilePlace> {
    let size = (0..MAP.len() as i64).flat_map(|row| (0..26).map(move |column| (column, row)));
    size.filter(|&place| letter(place) == wanted).collect()
}

#[derive(Debug)]
struct Works {
    looks: Vec<TileLook>,
    gears: Vec<Inhabitant>,
}

static WORKS: LazyLock<Works> = LazyLock::new(|| Works {
    looks: (WALL..=PLATE_DOWN).map(look).collect(),
    gears: (0..)
        .zip(find(b'*'))
        .map(|(number, (column, row))| Inhabitant {
            number,
            kind: GEAR,
            place: (column * TILE_SIZE, row * TILE_SIZE),
            returns: false,
        })
        .collect(),
});

fn look(tile: Tile) -> TileLook {
    let name = match tile {
        WALL => "wall",
        PIT => "pit",
        BRIDGE => "bridge",
        DOOR => "door",
        CLOCK => "clock",
        PLATE => "plate",
        PLATE_DOWN => "plate-down",
        _ => "floor",
    };
    TileLook {
        ground: match tile {
            WALL | DOOR | CLOCK => Ground::Wall,
            PIT => Ground::Pit,
            _ => Ground::Open,
        },
        images: vec![picture(name)],
        ..TileLook::default()
    }
}

impl Land for Works {
    fn tile(&self, place: TilePlace) -> Tile {
        match letter(place) {
            b'#' => WALL,
            b' ' | b'a'..=b'c' => PIT,
            b'D' => DOOR,
            b'E' => CLOCK,
            b'1'..=b'3' => PLATE,
            _ => FLOOR,
        }
    }
    fn look(&self, tile: Tile) -> &TileLook {
        &self.looks[tile as usize]
    }
    fn bounds(&self) -> Option<[Range<i64>; 2]> {
        Some([0..26, 0..MAP.len() as i64])
    }
    fn inhabitants(&self, _tiles: [Range<i64>; 2]) -> Vec<Inhabitant> {
        self.gears.clone()
    }
}

#[derive(Debug)]
struct ClockworkPaths;

impl Quest for ClockworkPaths {
    fn name(&self) -> &'static str {
        "Clockwork Paths"
    }
    fn land(&self, land: u64) -> Option<&'static dyn Land> {
        (land == 0).then(|| &*WORKS as &dyn Land)
    }
    fn room_is_lit(&self, _memory: &GameState, _room: u16) -> bool {
        true
    }
    fn sprite_stats(&self, _kind: u8) -> SpriteInitialProperties {
        kit::thing()
    }
}

static GEAR_PICTURES: LazyLock<Vec<Arc<Image>>> = LazyLock::new(|| pictures("gear"));

#[derive(Debug, Default)]
pub struct Scenes;

impl QuestScenes for Scenes {
    type Action = core::convert::Infallible;

    fn run_module(
        runner: &mut IntegratedGame<'_, '_, Host<'_, Self>>,
        game: &mut Game<'_>,
        _module: u8,
    ) {
        kit::begin(runner, game, &beginning());
    }

    fn run_sprite(host: &mut Host<'_, Self>, game: &mut Game<'_>, slot: usize, _kind: u8) {
        let (x, y) = game.memory().character_place(slot);
        let image = &GEAR_PICTURES[usize::from(game.get_u8(at::FRAME_COUNTER) / 10 % 2)];
        kit::stand(game.bytes_mut(), image, (x + 8, y + 16));
        if kit::is_taken(host, game, slot) {
            let state = game.bytes_mut();
            state.set_flag(facts::SAVE, true);
        }
    }

    fn end_turn(_host: &mut Host<'_, Self>, game: &mut Game<'_>) {
        kit::end_turn(game, &beginning());
        if kit::is_playing(game.memory()) {
            run_plates(game.bytes_mut());
            run_door(game);
        }
        let state = game.bytes_mut();
        if state.current_land().is_none() {
            return;
        }
        let found = gears_found(state);
        kit::write(state, &format!("Gears {found}/{GEARS}"), 8, 20, kit::LIGHT);
        let clocks = (0..TIMES.len() as u64).map(|number| state.clock(number));
        if let Some(turns) = clocks.filter(|&turns| turns > 0).min() {
            let color = if turns < 180 {
                [250, 100, 90]
            } else {
                kit::LIGHT
            };
            let text = format!("{}.{}", turns / 60, turns % 60 / 6);
            kit::write(state, &text, 222, 8, color);
        }
    }
}

fn beginning() -> Beginning {
    Beginning {
        arrival: Arrival {
            land: 0,
            place: standing_on(find(b'@')[0]),
        },
        hearts: 5,
        song: sounds::CLOCKWORK_SONG,
        greeting: 0,
    }
}

fn run_plates(state: &mut GameState) {
    let here = kit::hero_tile(state);
    for (number, turns) in (0..).zip(TIMES) {
        let plates = find(b'1' + number as u8);
        let left = state.clock(number);
        if plates.contains(&here) {
            if left == 0 {
                kit::play(state, sounds::OPENED);
            }
            state.set_clock(number, turns);
        } else if left % 60 == 1 && left > 1 {
            kit::play(state, sounds::TICK);
        }
        let open = state.clock(number) > 0 || state.flag(facts::WON);
        for plate in plates {
            let pressed = if here == plate { PLATE_DOWN } else { PLATE };
            state.set_land_tile(0, plate, pressed);
        }
        for place in find(b'a' + number as u8) {
            state.set_land_tile(0, place, if open { BRIDGE } else { PIT });
        }
    }
}

fn run_door(game: &mut Game<'_>) {
    let state = game.bytes_mut();
    if gears_found(state) == GEARS {
        for place in find(b'D') {
            if state.land_tile(place) == Some(DOOR) {
                state.set_land_tile(0, place, FLOOR);
                kit::play(state, sounds::OPENED);
            }
        }
    }
    let (clock, here) = (find(b'E')[0], kit::hero_tile(state));
    let near = (clock.0 - here.0).abs() + (clock.1 - here.1).abs() <= 1;
    if near && !state.flag(facts::WON) {
        state.set_flag(facts::WON, true);
        state.set_flag(facts::SAVE, true);
        kit::play(state, sounds::WON);
        kit::say(game, 1);
    }
}

#[must_use]
pub fn gears_found(state: &GameState) -> i64 {
    let gone = WORKS.gears.iter().map(|gear| state.is_gone(0, gear.number));
    gone.map(i64::from).sum()
}

/// The buttons to press now to start the great clock.
#[must_use]
pub fn autopilot(state: &GameState, turn: u64) -> u16 {
    if let Some(buttons) = pilot::read_on(state, turn) {
        return buttons;
    }
    const HALL: TilePlace = (12, 18);
    let (column, row) = kit::hero_tile(state);
    let gear = |rows: Range<i64>| {
        let mut left = WORKS
            .gears
            .iter()
            .filter(|gear| !state.is_gone(0, gear.number));
        let tile = |place: (i64, i64)| (place.0 / TILE_SIZE, place.1 / TILE_SIZE);
        left.find(|gear| rows.contains(&tile(gear.place).1))
            .map(|gear| tile(gear.place))
    };
    let clock = find(b'E')[0];
    let north = gear(6..8).unwrap_or((clock.0, clock.1 + 1));
    let across = |bridge: u64, plate: TilePlace, goal: TilePlace| {
        if state.clock(bridge) == 0 {
            plate
        } else {
            goal
        }
    };
    let on_island = (8..15).contains(&row) && column > 12;
    let goal = match (row, gear(26..34), gear(8..11)) {
        (25.., Some(gear), _) => gear,
        (25.., None, _) => across(0, (5, 28), HALL),
        (19..25, ..) => HALL,
        (15..19, _, Some(gear)) => across(2, (3, 17), gear),
        (_, _, Some(gear)) if on_island => gear,
        _ if on_island => across(2, (18, 10), (19, 16)),
        (15..19, ..) => across(1, (21, 17), north),
        _ => north,
    };
    pilot::walk_to(state, goal, turn)
}
