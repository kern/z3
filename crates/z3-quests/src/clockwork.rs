//! Clockwork Paths: plates call bridges for a while, and crystals remember
//! for good. The clocks run far longer than a byte of turns.

use std::sync::LazyLock;

use z3_engine::characters::bodies::Facing;
use z3_engine::overworld::land::{Arrival, Ground, Inhabitant, TILE_SIZE, Tile, TilePlace};

use z3_kit::adventure::Adventure;
use z3_kit::art::railed;
use z3_kit::cast::{Act, Cast, Find, find, person};
use z3_kit::goals::{Bridge, Devices, Gate, Goal, everyone};
use z3_kit::grid::Grid;
use z3_kit::masonry::{Lip, Masonry};
use z3_kit::natives::track;
use z3_kit::sheet::picture;
use z3_kit::sketch::Sketch;
use z3_kit::sounds;
use z3_kit::stage::{Beginning, standing_on};
use z3_kit::tale::Tale;
use z3_kit::terrain::Looks;

mod words {
    z3_kit::words! {
        GREETING = "Step on a plate and its\n\
    bridge appears - but only\n\
    until its clock runs out!";
        DONE = "The great clock runs\n\
    again, and every bridge\n\
    is here to stay.";
    }
}

/// Set once the switch is pulled.
const PULLED: u64 = 1;

static CAST: Cast = Cast::new(
    &[
        find(b'*', "gear", 16, Find::Token),
        person(b'R', "platform", Act::Ride),
        person(b'S', "switch", Act::Pull(PULLED)),
    ],
    1,
);

/// The track over the pit, and where it goes on: up, down, left or right.
const TRACK: [(u8, Ground, [bool; 4]); 5] = {
    const ACROSS: [bool; 4] = [false, false, true, true];
    const UP_RIGHT: [bool; 4] = [true, false, false, true];
    const DOWN_LEFT: [bool; 4] = [false, true, true, false];
    const UP: [bool; 4] = [true, false, false, false];
    const DOWN: [bool; 4] = [false, true, false, false];
    [
        (b'o', track::landing(Facing::Up), DOWN),
        (b'R', track::landing(Facing::Down), UP),
        (b'-', track::tile(ACROSS), ACROSS),
        (b'L', track::tile(UP_RIGHT), UP_RIGHT),
        (b'7', track::tile(DOWN_LEFT), DOWN_LEFT),
    ]
};

static ADVENTURE: LazyLock<Adventure> = LazyLock::new(|| Adventure {
    words: words::ALL,
    goals: &[
        Goal::All {
            called: "Gears",
            of: |_| gears(),
        },
        Goal::Reach(|| MAP.all(b'E')),
    ],
    devices: Some(|| &DEVICES),
    won: words::DONE,
    ..Adventure::on(
        "Clockwork Paths",
        || &WORKS.grid,
        Beginning {
            arrival: Arrival {
                land: 0,
                place: standing_on(MAP.all(b'@')[0]),
            },
            hearts: 5,
            song: sounds::CLOCKWORK_SONG,
            greeting: words::GREETING,
        },
        &CAST,
    )
});

/// `#` wall, `.` floor, ` ` pit, `@` hero, `1` to `3` plates, `a` to `c`
/// their bridges, `*` gears, `P` pillars that reach into the tile below, `D` the door that three gears open, `E` the
/// great clock, `R` the platform and its track to `o`, `S` the switch that
/// opens the gate `G`.
const MAP: Sketch = Sketch {
    lines: &[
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
        "############..####S#######",
        "##        ##aa## ...    ##",
        "##        ##aa## ...    ##",
        "##        ##aa##  o     ##",
        "##        ##aa##  L--7  ##",
        "##        ##aa##     R  ##",
        "############GG######...###",
        "##P....................P##",
        "##......................##",
        "##...1..............*...##",
        "##......................##",
        "##.........@............##",
        "##......................##",
        "##########################",
        "##########################",
    ],
    outside: b'#',
};
/// Turns that each bridge stays.
const TIMES: [u64; 3] = [480, 540, 540];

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
    grid: Grid,
    tiles: Tiles,
}

static WORKS: LazyLock<Works> = LazyLock::new(|| {
    let mut looks = Looks::default();
    let tiles = tiles(&mut looks);
    let map = lay(&mut looks, &tiles);
    let mut grid = Grid {
        size: MAP.size(),
        outside: looks.still(Ground::Wall, Masonry::new("").top()),
        looks,
        tiles: map,
        ..Grid::default()
    };
    for letter in *b"*RS" {
        let kind = CAST.named(letter).expect("one of the cast");
        for (column, row) in MAP.all(letter) {
            grid.live_at(kind, (column * TILE_SIZE, row * TILE_SIZE), false);
        }
    }
    Works { grid, tiles }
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
    let on_track = |letter: u8| TRACK.iter().find(|track| track.0 == letter);
    let is_pit = |letter: u8| matches!(letter, b' ' | b'a'..=b'c') || on_track(letter).is_some();
    let tile = |(column, row): TilePlace| {
        let near = |(across, down): (i64, i64)| MAP.at((column + across, row + down));
        let is_wall = |away| matches!(near(away), b'#' | b'S');
        match near((0, 0)) {
            b'#' | b'S' => looks.still(Ground::Wall, masonry.wall(is_wall)),
            own if is_pit(own) => {
                let image = masonry.sunken(&picture("pit"), Lip::PIT, |away| is_pit(near(away)));
                match on_track(own) {
                    Some(&(_, ground, ways)) => looks.still(ground, railed(&image, ways)),
                    None => looks.still(Ground::Pit, image),
                }
            }
            b'D' | b'G' => tiles.door,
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
    MAP.places().map(tile).collect()
}

#[derive(Debug)]
pub struct ClockworkPaths;

impl Tale for ClockworkPaths {
    fn adventure() -> &'static Adventure {
        &ADVENTURE
    }
}

fn gears() -> Vec<Inhabitant> {
    everyone(&WORKS.grid, &CAST, b"*")
}

static DEVICES: LazyLock<Devices> = LazyLock::new(|| {
    let tiles = &WORKS.tiles;
    let bridges = (0..).zip(TIMES).map(|(number, turns)| Bridge {
        clock: u64::from(number),
        turns,
        plates: MAP.all(b'1' + number),
        plate: [tiles.plate, tiles.plate_down],
        places: MAP.all(b'a' + number),
        over: tiles.bridge,
    });
    let door = Gate {
        places: MAP.all(b'D'),
        closed: tiles.door,
        open: tiles.floor,
        guards: gears().iter().map(|gear| gear.number).collect(),
        flag: None,
        camp: None,
    };
    let gate = Gate {
        places: MAP.all(b'G'),
        closed: tiles.door,
        open: tiles.floor,
        guards: Vec::new(),
        flag: Some(PULLED),
        camp: None,
    };
    Devices {
        gates: vec![door, gate],
        bridges: bridges.collect(),
    }
});

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_large_is_cut_off() {
        let cuts = WORKS
            .grid
            .looks
            .cuts(&WORKS.grid, [0..MAP.size().0, 0..MAP.size().1]);
        assert!(cuts.is_empty(), "{cuts:?}");
    }
}
