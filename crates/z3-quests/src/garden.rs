//! Slime Garden: three gardens full of slimes, and their queen, who has more
//! health than a byte can count.

use std::ops::Range;
use std::sync::LazyLock;

use z3_engine::overworld::land::{
    Arrival, Ground, Inhabitant, Land, TILE_SIZE, Tile, TileLook, TilePlace,
};

use z3_kit::adventure::Adventure;
use z3_kit::art::scatter;
use z3_kit::cast::{Act, Cast, Find, Kind, Rank, find, kind};
use z3_kit::goals::{Devices, Gate, Goal, everyone};
use z3_kit::meadow::{Meadow, Water};
use z3_kit::sheet::picture;
use z3_kit::sketch::Sketch;
use z3_kit::sounds;
use z3_kit::stage::{Beginning, standing_on};
use z3_kit::tale::{Tale, Told};
use z3_kit::terrain::{ALL, Looks, Piece, corners};

pub const QUEEN_HEALTH: i64 = 3000;
const BLOW: i64 = 100;

mod words {
    z3_kit::words! {
        GREETING = "Slimes are eating the\n\
    garden! Take your sword.\n\
    Drive out their queen.";
        DONE = "The queen is gone, and\n\
    the garden is yours.\n\
    Well fought!";
    }
}

static CAST: Cast = Cast::new(
    &[
        Kind {
            leaves: Some(b'+'),
            ..kind(b'1', "slime", 16, (2 * BLOW, 0), Act::Hop(48))
        },
        Kind {
            leaves: Some(b'+'),
            ..kind(b'2', "red-slime", 16, (3 * BLOW, 1), Act::Hop(64))
        },
        Kind {
            title: "Queen",
            rank: Rank::Known,
            sends: Some((b'1', 3)),
            ..kind(b'Q', "queen", 24, (QUEEN_HEALTH, 1), Act::Charge(12))
        },
        find(b'+', "heart", 12, Find::Heart),
        find(b'h', "big-heart", 15, Find::BigHeart),
    ],
    BLOW,
);

static ADVENTURE: LazyLock<Adventure> = LazyLock::new(|| {
    let start = MAP.all(b'@')[0];
    Adventure {
        words: words::ALL,
        goals: &[Goal::All {
            called: "",
            of: || everyone(&*GARDEN, &CAST, b"12Q"),
        }],
        devices: Some(|| &DEVICES),
        won: words::DONE,
        ..Adventure::on(
            "Slime Garden",
            || &*GARDEN,
            Beginning {
                arrival: Arrival {
                    land: 0,
                    place: standing_on(start),
                },
                hearts: 5,
                song: sounds::GARDEN_SONG,
                greeting: words::GREETING,
            },
            &CAST,
        )
    }
});

/// `#` hedge, `T` the corner of a large tree and `t` the rest of it, `P` and
/// `p` the same of a small one, `.` grass, `,` flowers, `:` bare ground, `o`
/// bush, `"` tall grass, `~` pond, `S` and `s` a statue, `G` gate, `@` hero,
/// `1` and `2` slimes, `h` big heart, `Q` queen.
const MAP: Sketch = Sketch {
    lines: &[
        "TtttTtttTtttTtttTtttTtttTtttTtttTttt",
        "tttttttttttttttttttttttttttttttttttt",
        "tttttttttttttttttttttttttttttttttttt",
        "tttttttttttttttttttttttttttttttttttt",
        "tttttttttttttttttttttttttttttttttttt",
        "Tttt############################Tttt",
        "tttt############################tttt",
        "tttt#..,,..................,,..#tttt",
        "tttt#..,Pp......::::......Pp,..#tttt",
        "tttt#...pp....::::::::....pp...#tttt",
        "Tttt#........::::::::::........#Tttt",
        "tttt#..Ss....:::::Q::::....Ss..#tttt",
        "tttt#..ss....::::::::::....ss..#tttt",
        "tttt#..ss.....::::::::.....ss..#tttt",
        "tttt#...........::::...........#tttt",
        "Tttt#..Pp........::........Pp..#Tttt",
        "tttt#..pp..,,....::....,,..pp..#tttt",
        "tttt#.,,.........::.........,,.#tttt",
        "tttt#############GG#############tttt",
        "tttt#############::#############tttt",
        "Tttt#..,,........::.........,,.#Tttt",
        "tttt#.oo....2....::....2....oo.#tttt",
        "tttt#.oh.........::.........ho.#tttt",
        "tttt#.oo...~~~~..::..~~~~...oo.#tttt",
        "tttt#.....~~~~~..::..~~~~~.....#tttt",
        "Tttt#..,,.~~~~~..::..~~~~~.,,..#Tttt",
        "tttt#...1..~~~...::...~~~..1...#tttt",
        "tttt#..........................#tttt",
        "tttt#.Pp....2....::....2....Pp.#tttt",
        "tttt#.pp.........::.........pp.#tttt",
        "Tttt#############GG#############Tttt",
        "tttt#############::#############tttt",
        "tttt#............::............#tttt",
        "tttt#.oo..\"\"\"....::....\"\"\"..oo.#tttt",
        "tttt#.oo..\"1\"....::....\"1\"..oo.#tttt",
        "Tttt#.....\"\"\"....::....\"\"\".....#Tttt",
        "tttt#...........oooo...........#tttt",
        "tttt#...1......oo..oo......1...#tttt",
        "tttt#..........oo..oo..........#tttt",
        "tttt#..,,.......oooo.......,,..#tttt",
        "Tttt#..,.........::.........,..#Tttt",
        "tttt#............::............#tttt",
        "tttt#.Pp........::::........Pp.#tttt",
        "tttt#.pp.......:::@::.......pp.#tttt",
        "tttt#...........::::...........#tttt",
        "Tttt#..,.........::.........,..#Tttt",
        "tttt#..,,..................,,..#tttt",
        "tttt############################tttt",
        "tttt############################tttt",
    ],
    outside: b't',
};

fn kind_of(letter: u8) -> u8 {
    CAST.named(letter).expect("someone in the cast")
}

/// The numbers of the tiles.
#[derive(Debug)]
struct Tiles {
    meadow: Meadow,
    hedge: [Tile; 11],
    gate: Tile,
    large: [(u8, u8, Piece); 3],
}

#[derive(Debug)]
struct Garden {
    looks: Looks,
    tiles: Tiles,
    inhabitants: Vec<Inhabitant>,
}

static GARDEN: LazyLock<Garden> = LazyLock::new(|| {
    let mut looks = Looks::default();
    let tiles = tiles(&mut looks);
    Garden {
        looks,
        tiles,
        inhabitants: inhabitants(),
    }
});

fn inhabitants() -> Vec<Inhabitant> {
    (0..)
        .zip(b"12hQ".iter().flat_map(|&letter| {
            let places = MAP.all(letter);
            places.into_iter().map(move |place| (letter, place))
        }))
        .map(|(number, (letter, (column, row)))| Inhabitant {
            number,
            kind: kind_of(letter),
            place: (column * TILE_SIZE, row * TILE_SIZE),
            returns: false,
        })
        .collect()
}

fn tiles(looks: &mut Looks) -> Tiles {
    let grass = picture("grass-1");
    // Nobody swims here, so all of the pond is in the way.
    let meadow = Meadow::new(looks, Water::Closed);
    looks.call("dirt", meadow.dirt[0]);
    Tiles {
        meadow,
        hedge: looks.each(Ground::Wall, "hedge"),
        gate: looks.still(Ground::Wall, picture("gate")),
        large: [
            (b'T', b't', looks.piece("big-tree", &grass, &["####"; 5])),
            (b'P', b'p', looks.piece("round-tree", &grass, &["##"; 2])),
            (b'S', b's', looks.piece("statue", &grass, &["##"; 3])),
        ],
    }
}

/// Which part of a hedge is at a place, in the order of the pictures. Hedges
/// along the rows are two tiles high, and those along the columns one wide.
fn hedge_part((column, row): TilePlace) -> usize {
    let is = |across: i64, down: i64| MAP.at((column + across, row + down)) == b'#';
    let level = |down: i64| is(0, down) && (is(-1, down) || is(1, down));
    let (left, right) = (is(-1, 0), is(1, 0));
    if !level(0) {
        return 8;
    }
    let upper = !level(-1);
    match (upper, left, right) {
        (true, false, _) => [0, 9][usize::from(is(0, -1))],
        (true, _, false) => [2, 10][usize::from(is(0, -1))],
        (true, ..) => 1,
        (false, false, _) => [3, 6][usize::from(is(0, 1))],
        (false, _, false) => [5, 7][usize::from(is(0, 1))],
        (false, ..) => 4,
    }
}

impl Land for Garden {
    fn tile(&self, place: TilePlace) -> Tile {
        let tiles = &self.tiles;
        let meadow = &tiles.meadow;
        let (column, row) = place;
        let own = MAP.at(place);
        let chance = scatter(column, row);
        let detail = (chance / 128 % 4) as usize;
        for (corner, rest, piece) in tiles.large {
            if own != corner && own != rest {
                continue;
            }
            // Beyond the map, trees go on in the same rows.
            let (across, down) = (column.rem_euclid(piece.columns), row.rem_euclid(piece.rows));
            if corner == b'T' {
                return piece.tile((across, down)).unwrap_or(meadow.grass[0]);
            }
            let parts = (0..piece.rows)
                .flat_map(|down| (0..piece.columns).map(move |across| (across, down)));
            let mut parts = parts.filter(|part| MAP.at((column - part.0, row - part.1)) == corner);
            let part = parts.next().and_then(|part| piece.tile(part));
            return part.unwrap_or(meadow.grass[0]);
        }
        // The pond's bank is inside its tiles, and that of bare ground around.
        let around = |(column, row): TilePlace| {
            [(-1, -1), (0, -1), (-1, 0), (0, 0)]
                .map(|(across, down)| MAP.at((column + across, row + down)))
        };
        let water = corners(place, |corner| around(corner) == [b'~'; 4]);
        let dirt = corners(place, |corner| around(corner).contains(&b':'));
        let in_tall = own == b'"' || own == b'1' && MAP.at((column - 1, row)) == b'"';
        match own {
            b'#' => tiles.hedge[hedge_part(place)],
            b'G' => tiles.gate,
            b'o' => meadow.bush,
            _ if in_tall => meadow.tall,
            b',' => meadow.flowers[detail],
            b'~' if water == ALL => meadow.shallow[detail],
            b'~' => meadow.bank[water],
            _ => match meadow.earth_tile(dirt, chance) {
                Some(tile) => tile,
                None if chance % 100 < 14 => meadow.grass[detail],
                None => meadow.grass[0],
            },
        }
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
        Some([0..MAP.size().0, 0..MAP.size().1])
    }
    fn inhabitants(&self, [columns, rows]: [Range<i64>; 2]) -> Vec<Inhabitant> {
        let all = self.inhabitants.iter().copied();
        all.filter(|someone| {
            let (x, y) = someone.place;
            columns.contains(&(x / TILE_SIZE)) && rows.contains(&(y / TILE_SIZE))
        })
        .collect()
    }
}

pub type Scenes = Told<SlimeGarden>;

#[derive(Debug)]
pub struct SlimeGarden;

impl Tale for SlimeGarden {
    fn adventure() -> &'static Adventure {
        &ADVENTURE
    }
}

/// The gate above each garden opens once everyone below it is gone.
static DEVICES: LazyLock<Devices> = LazyLock::new(|| {
    let rows = MAP.size().1;
    let gates = (0..rows).filter_map(|row| {
        let mut places = MAP.all(b'G');
        places.retain(|place| place.1 == row);
        let &(column, _) = places.first()?;
        let slimes = everyone(&*GARDEN, &CAST, b"12");
        let below = slimes.iter().filter(|one| one.place.1 > row * TILE_SIZE);
        Some(Gate {
            places,
            closed: GARDEN.tiles.gate,
            open: GARDEN.tiles.meadow.dirt[0],
            guards: below.map(|one| one.number).collect(),
            camp: Some(standing_on((column, row + 2))),
        })
    });
    Devices {
        gates: gates.collect(),
        bridges: Vec::new(),
    }
});

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_large_is_cut_off() {
        let cuts = GARDEN
            .looks
            .cuts(&*GARDEN, [0..MAP.size().0, 0..MAP.size().1]);
        assert!(cuts.is_empty(), "{cuts:?}");
    }
}
