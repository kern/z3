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

use z3_kit::masonry::{Lip, Masonry};
use z3_kit::sheet::{picture, pictures};
use z3_kit::stage::{self, Beginning, Host, facts, standing_on};
use z3_kit::terrain::Looks;
use z3_kit::{pilot, sounds};

pub const QUEST: ActiveQuest = ActiveQuest::new(&ClockworkPaths);

const GREETING: &str = "Step on a plate and its\n\
bridge appears - but only\n\
until its clock runs out!";
const DONE: &str = "The great clock runs\n\
again, and every bridge\n\
is here to stay.";

const GEAR: u8 = 0;

/// `#` wall, `.` floor, ` ` pit, `@` hero, `1` to `3` plates, `a` to `c`
/// their bridges, `*` gears, `P` pillars that reach into the tile below, `D` the door that three gears open, `E` the
/// great clock.
const MAP: [&str; 34] = [
    "##########################",
    "##########################",
    "###########P..P###########",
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
    "##P......P....P......P..##",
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
    "##P....................P##",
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

#[must_use]
pub fn content() -> Vec<u8> {
    stage::content(&[GREETING, DONE])
}

/// Columns of the map.
const WIDE: i64 = 26;

fn letter((column, row): TilePlace) -> u8 {
    let line = usize::try_from(row).ok().and_then(|row| MAP.get(row));
    let column = usize::try_from(column).ok();
    let letter = column.and_then(|column| line?.as_bytes().get(column));
    letter.copied().unwrap_or(b'#')
}

fn find(wanted: u8) -> Vec<TilePlace> {
    let size = (0..MAP.len() as i64).flat_map(|row| (0..WIDE).map(move |column| (column, row)));
    size.filter(|&place| letter(place) == wanted).collect()
}

/// The numbers of the tiles.
#[derive(Debug)]
struct Tiles {
    floor: Tile,
    bridge: Tile,
    door: Tile,
    clock: Tile,
    plate: Tile,
    plate_down: Tile,
}

#[derive(Debug)]
struct Works {
    looks: Looks,
    tiles: Tiles,
    /// The tiles of the map, row by row, and the one around it.
    map: Vec<Tile>,
    outside: Tile,
    gears: Vec<Inhabitant>,
}

static WORKS: LazyLock<Works> = LazyLock::new(|| {
    let mut looks = Looks::default();
    let tiles = tiles(&mut looks);
    let map = lay(&mut looks, &tiles);
    let outside = looks.still(Ground::Wall, Masonry::new("").top());
    let gears = (0..).zip(find(b'*'));
    let gears = gears.map(|(number, (column, row))| Inhabitant {
        number,
        kind: GEAR,
        place: (column * TILE_SIZE, row * TILE_SIZE),
        returns: false,
    });
    Works {
        looks,
        tiles,
        map,
        outside,
        gears: gears.collect(),
    }
});

fn tiles(looks: &mut Looks) -> Tiles {
    let mut tile = |ground: Ground, name: &str| {
        let tile = looks.still(ground, picture(name));
        looks.call(name, tile)
    };
    Tiles {
        floor: tile(Ground::Open, "floor"),
        bridge: tile(Ground::Open, "bridge"),
        door: tile(Ground::Wall, "door"),
        clock: tile(Ground::Wall, "clock"),
        plate: tile(Ground::Open, "plate"),
        plate_down: tile(Ground::Open, "plate-down"),
    }
}

/// Works out every tile of the map.
fn lay(looks: &mut Looks, tiles: &Tiles) -> Vec<Tile> {
    let masonry = Masonry::new("");
    let is_pit = |letter: u8| matches!(letter, b' ' | b'a'..=b'c');
    let tile = |(column, row): TilePlace| {
        let near = |(across, down): (i64, i64)| letter((column + across, row + down));
        let is_wall = |away| near(away) == b'#';
        match near((0, 0)) {
            b'#' => looks.still(Ground::Wall, masonry.wall(is_wall)),
            own if is_pit(own) => {
                let image = masonry.sunken(&picture("pit"), Lip::PIT, |away| is_pit(near(away)));
                looks.still(Ground::Pit, image)
            }
            b'D' => tiles.door,
            b'E' => tiles.clock,
            b'1'..=b'3' => tiles.plate,
            own if own == b'P' || near((0, -1)) == b'P' => {
                let pillar = looks.piece("pillar", &masonry.ground(is_wall), &["#"; 2]);
                let half = pillar.tile((0, i64::from(own != b'P')));
                half.expect("its two halves")
            }
            _ => looks.still(Ground::Open, masonry.ground(is_wall)),
        }
    };
    let places = (0..MAP.len() as i64).flat_map(|row| (0..WIDE).map(move |column| (column, row)));
    places.map(tile).collect()
}

impl Land for Works {
    fn tile(&self, place: TilePlace) -> Tile {
        let (column, row) = place;
        if !(0..WIDE).contains(&column) || !(0..MAP.len() as i64).contains(&row) {
            return self.outside;
        }
        self.map[(row * WIDE + column) as usize]
    }
    fn look(&self, tile: Tile) -> &TileLook {
        self.looks.get(tile)
    }
    fn name(&self, tile: Tile) -> Option<u64> {
        self.looks.name(tile)
    }
    fn named(&self, name: u64) -> Option<Tile> {
        self.looks.named(name)
    }
    fn bounds(&self) -> Option<[Range<i64>; 2]> {
        Some([0..WIDE, 0..MAP.len() as i64])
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
        stage::thing()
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
        stage::begin(runner, game, &beginning());
    }

    fn run_sprite(host: &mut Host<'_, Self>, game: &mut Game<'_>, slot: usize, _kind: u8) {
        let (x, y) = game.memory().character_place(slot);
        let image = &GEAR_PICTURES[usize::from(game.get_u8(at::FRAME_COUNTER) / 10 % 2)];
        stage::stand(game.bytes_mut(), image, (x + 8, y + 16));
        if stage::is_taken(host, game, slot) {
            let state = game.bytes_mut();
            state.set_flag(facts::SAVE, true);
        }
    }

    fn end_turn(_host: &mut Host<'_, Self>, game: &mut Game<'_>) {
        stage::end_turn(game, &beginning());
        if stage::is_playing(game.memory()) {
            run_plates(game.bytes_mut());
            run_door(game);
        }
        let state = game.bytes_mut();
        if state.current_land().is_none() {
            return;
        }
        let found = gears_found(state);
        stage::write(
            state,
            &format!("Gears {found}/{GEARS}"),
            8,
            20,
            stage::LIGHT,
        );
        let clocks = (0..TIMES.len() as u64).map(|number| state.clock(number));
        if let Some(turns) = clocks.filter(|&turns| turns > 0).min() {
            let color = if turns < 180 {
                [250, 100, 90]
            } else {
                stage::LIGHT
            };
            let text = format!("{}.{}", turns / 60, turns % 60 / 6);
            stage::write(state, &text, 222, 8, color);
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
    let tiles = &WORKS.tiles;
    let here = stage::hero_tile(state);
    for (number, turns) in (0..).zip(TIMES) {
        let plates = find(b'1' + number as u8);
        let left = state.clock(number);
        if plates.contains(&here) {
            if left == 0 {
                stage::play(state, sounds::OPENED);
            }
            state.set_clock(number, turns);
        } else if left % 60 == 1 && left > 1 {
            stage::play(state, sounds::TICK);
        }
        let open = state.clock(number) > 0 || state.flag(facts::WON);
        for plate in plates {
            let pressed = if here == plate {
                tiles.plate_down
            } else {
                tiles.plate
            };
            state.set_land_tile(0, plate, pressed);
        }
        for place in find(b'a' + number as u8) {
            let shown = if open {
                tiles.bridge
            } else {
                WORKS.tile(place)
            };
            state.set_land_tile(0, place, shown);
        }
    }
}

fn run_door(game: &mut Game<'_>) {
    let state = game.bytes_mut();
    if gears_found(state) == GEARS {
        for place in find(b'D') {
            if state.land_tile(place) == Some(WORKS.tiles.door) {
                state.set_land_tile(0, place, WORKS.tiles.floor);
                stage::play(state, sounds::OPENED);
            }
        }
    }
    let (clock, here) = (find(b'E')[0], stage::hero_tile(state));
    let near = (clock.0 - here.0).abs() + (clock.1 - here.1).abs() <= 1;
    if near && !state.flag(facts::WON) {
        state.set_flag(facts::WON, true);
        state.set_flag(facts::SAVE, true);
        stage::play(state, sounds::WON);
        stage::say(game, 1);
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
    let (column, row) = stage::hero_tile(state);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_large_is_cut_off() {
        let cuts = WORKS.looks.cuts(&*WORKS, [0..WIDE, 0..MAP.len() as i64]);
        assert!(cuts.is_empty(), "{cuts:?}");
    }
}
