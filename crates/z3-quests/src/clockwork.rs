//! Clockwork Paths: plates call bridges for a while, and crystals remember
//! for good. The clocks run far longer than a byte of turns.

use std::sync::LazyLock;

use z3_engine::overworld::land::{Arrival, Ground, Inhabitant, TILE_SIZE, Tile, TilePlace};

use z3_kit::adventure::Adventure;
use z3_kit::cast::{Cast, Find, find};
use z3_kit::goals::{Bridge, Devices, Gate, Goal};
use z3_kit::grid::Grid;
use z3_kit::masonry::{Lip, Masonry};
use z3_kit::sheet::picture;
use z3_kit::sketch::Sketch;
use z3_kit::sounds;
use z3_kit::stage::{Beginning, standing_on};
use z3_kit::tale::{Tale, Told};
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

static CAST: Cast = Cast::new(&[find(b'*', "gear", 16, Find::Token)], 1);

static ADVENTURE: LazyLock<Adventure> = LazyLock::new(|| Adventure {
    words: words::ALL,
    goals: &[
        Goal::All {
            called: "Gears",
            of: gears,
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
/// great clock.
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
    for (column, row) in MAP.all(b'*') {
        grid.live_at(0, (column * TILE_SIZE, row * TILE_SIZE), false);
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
    let is_pit = |letter: u8| matches!(letter, b' ' | b'a'..=b'c');
    let tile = |(column, row): TilePlace| {
        let near = |(across, down): (i64, i64)| MAP.at((column + across, row + down));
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
    MAP.places().map(tile).collect()
}

pub type Scenes = Told<ClockworkPaths>;

#[derive(Debug)]
pub struct ClockworkPaths;

impl Tale for ClockworkPaths {
    fn adventure() -> &'static Adventure {
        &ADVENTURE
    }
}

fn gears() -> Vec<Inhabitant> {
    WORKS.grid.inhabitants.clone()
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
    Devices {
        gates: vec![Gate {
            places: MAP.all(b'D'),
            closed: tiles.door,
            open: tiles.floor,
            guards: gears().iter().map(|gear| gear.number).collect(),
            camp: None,
        }],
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
