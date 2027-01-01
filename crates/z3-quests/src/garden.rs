//! Slime Garden: three gardens full of slimes, and their queen, who has more
//! health than a byte can count.

use std::ops::Range;
use std::sync::LazyLock;

use z3_engine::game::Game;
use z3_engine::game_state::GameState;
use z3_engine::overworld::land::{
    Arrival, Ground, Inhabitant, Land, TILE_SIZE, Tile, TileLook, TilePlace,
};
use z3_engine::state::numbers::Amount;

use z3_kit::adventure::Adventure;
use z3_kit::art::scatter;
use z3_kit::cast::{Act, Cast, Find, Kind, Rank, find, kind};
use z3_kit::meadow::{Meadow, Water};
use z3_kit::sheet::picture;
use z3_kit::stage::{self, Beginning, facts, standing_on};
use z3_kit::tale::{Tale, Told};
use z3_kit::terrain::{ALL, Looks, Piece, corners};
use z3_kit::{pilot, sounds};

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
    let (_, start) = spots("@")[0];
    Adventure {
        words: words::ALL,
        is_won: queen_is_gone,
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
const MAP: [&str; 49] = [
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
];

fn spots(letters: &str) -> Vec<(char, TilePlace)> {
    let rows = (0..).zip(MAP);
    rows.flat_map(|(row, line)| {
        (0..)
            .zip(line.chars())
            .map(move |(at, letter)| (letter, (at, row)))
    })
    .filter(|(letter, _)| letters.contains(*letter))
    .collect()
}

fn kind_of(letter: u8) -> u8 {
    CAST.named(letter).expect("someone in the cast")
}

fn is_foe(kind: u8) -> bool {
    CAST.get(kind).is_some_and(Kind::is_foe)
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
        .zip(spots("12hQ"))
        .map(|(number, (letter, (column, row)))| Inhabitant {
            number,
            kind: kind_of(letter as u8),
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

fn letter((column, row): TilePlace) -> u8 {
    let line = usize::try_from(row).ok().and_then(|row| MAP.get(row));
    let column = usize::try_from(column).ok();
    let letter = column.and_then(|column| line?.as_bytes().get(column));
    letter.copied().unwrap_or(b't')
}

/// Which part of a hedge is at a place, in the order of the pictures. Hedges
/// along the rows are two tiles high, and those along the columns one wide.
fn hedge_part((column, row): TilePlace) -> usize {
    let is = |across: i64, down: i64| letter((column + across, row + down)) == b'#';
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
        let own = letter(place);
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
            let mut parts = parts.filter(|part| letter((column - part.0, row - part.1)) == corner);
            let part = parts.next().and_then(|part| piece.tile(part));
            return part.unwrap_or(meadow.grass[0]);
        }
        // The pond's bank is inside its tiles, and that of bare ground around.
        let around = |(column, row): TilePlace| {
            [(-1, -1), (0, -1), (-1, 0), (0, 0)]
                .map(|(across, down)| letter((column + across, row + down)))
        };
        let water = corners(place, |corner| around(corner) == [b'~'; 4]);
        let dirt = corners(place, |corner| around(corner).contains(&b':'));
        let in_tall = own == b'"' || own == b'1' && letter((column - 1, row)) == b'"';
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
        Some([0..MAP[0].len() as i64, 0..MAP.len() as i64])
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
    fn run(game: &mut Game<'_>) {
        open_gates(game.bytes_mut());
    }
}

/// The gate below each row opens once everyone below it is gone.
fn open_gates(state: &mut GameState) {
    for (_, place) in spots("G") {
        if state.land_tile(place) != Some(GARDEN.tiles.gate) {
            continue;
        }
        let mut below = GARDEN
            .inhabitants
            .iter()
            .filter(|someone| is_foe(someone.kind) && someone.place.1 > place.1 * TILE_SIZE);
        if below.all(|someone| state.is_gone(0, someone.number)) {
            state.set_land_tile(0, place, GARDEN.tiles.meadow.dirt[0]);
            stage::play(state, sounds::OPENED);
            state.set_return_place(standing_on((place.0, place.1 + 2)));
            state.set_flag(facts::SAVE, true);
        }
    }
}

/// Which of the three gardens a place is in, from the top.
fn garden_of((_, y): (i64, i64)) -> usize {
    let mut gates: Vec<_> = spots("G").into_iter().map(|(_, (_, row))| row).collect();
    gates.dedup();
    gates
        .into_iter()
        .filter(|gate| y > gate * TILE_SIZE)
        .count()
}

#[must_use]
pub fn queen_is_gone(state: &GameState) -> bool {
    let queen = GARDEN
        .inhabitants
        .iter()
        .find(|someone| someone.kind == kind_of(b'Q'));
    queen.is_some_and(|queen| state.is_gone(0, queen.number))
}

/// The buttons to press now to win.
#[must_use]
pub fn autopilot(state: &GameState, turn: u64) -> u16 {
    if let Some(buttons) = pilot::read_on(state, turn) {
        return buttons;
    }
    let (x, y) = state.hero_place();
    let far = |(other_x, other_y): (i64, i64)| (other_x - x).pow(2) + (other_y - y).pow(2);
    let low = state.amount(Amount::Health) * 2 < state.amount(Amount::MaxHealth);
    let present = (0..16).filter(|&slot| state.sprite(slot).state() == 9);
    let mut present: Vec<_> = present
        .map(|slot| (state.sprite(slot).kind(), state.character_place(slot)))
        .collect();
    present.retain(|&(_, (x, y))| pilot::can_reach(state, ((x + 8) / 16, (y + 8) / 16)));
    present.sort_by_key(|&(_, place)| far(place));
    let things = |kind: &u8| *kind == kind_of(b'h') || low && *kind == kind_of(b'+');
    if let Some((_, (x, y))) = present.iter().find(|(kind, _)| things(kind)) {
        return pilot::walk_to(state, ((x + 8) / 16, (y + 8) / 16), turn);
    }
    let foe = |kind: &u8| is_foe(*kind);
    if let Some(&(_, place)) = present.iter().find(|(kind, _)| foe(kind)) {
        return pilot::fight(state, place, turn);
    }
    // Lowest garden first.
    let left = GARDEN
        .inhabitants
        .iter()
        .filter(|someone| foe(&someone.kind) && !state.is_gone(0, someone.number));
    let next = left.max_by_key(|someone| (garden_of(someone.place), -far(someone.place)));
    next.map_or(0, |someone| {
        let (x, y) = someone.place;
        pilot::walk_to(state, (x / 16, y / 16), turn)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_large_is_cut_off() {
        let cuts = GARDEN
            .looks
            .cuts(&*GARDEN, [0..MAP[0].len() as i64, 0..MAP.len() as i64]);
        assert!(cuts.is_empty(), "{cuts:?}");
    }
}
