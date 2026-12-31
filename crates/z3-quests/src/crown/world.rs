//! The isle above the dungeons: a village, roads, woods and the three places
//! that lead down. Thorns and a river keep the hero from two of them until
//! they have found the weapon for it.

use std::sync::{Arc, LazyLock};

use z3_engine::artwork::Image;
use z3_engine::game::Game;
use z3_engine::game_state::GameState;
use z3_engine::land::{Ground, Land as _, TILE_SIZE, Tile, TileLook, TilePlace};

use super::foes::{self, FOLK};
use super::hero::GEAR;
use super::{fact, hero, words};
use z3_kit::art::{self, scatter};
use z3_kit::folk;
use z3_kit::gear::{Field, Fuel};
use z3_kit::grid::Grid;
use z3_kit::sheet::{picture, pictures};
use z3_kit::shop::{self, Goods, Offer, Shop, Words};
use z3_kit::stage::{self, facts, hero_tile};
use z3_kit::terrain::{ALL, Piece, corners, over};

/// The size of a letter on the map, which is that of a large tree.
const CELL: (i64, i64) = (4, 5);
/// `~` sea, `T` a tree, `f` woods, `.` meadow, `s` sand, `V` village.
const MAP: [&str; 23] = [
    "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~",
    "~~~~TTTTTTT~~~~~~~TTTTTTTTTT~~~~",
    "~~TTTTTTTTTTT~~~~TTTTTTTTTTTTT~~",
    "~~TT......TTT~~~TTT........TTT~~",
    "~TT........TTTTTTT.........TTT~~",
    "~TT........TTTTTTT.........TTT~~",
    "~TT........TTTTTTT.........TTT~~",
    "~TTT......TTTTTTTTT.......TTTT~~",
    "~~TTTT..TTTTTTTTTTTTT...TTTTTT~~",
    "~~TTTT..TTTfffffTTTT~~~~~TTTT~~~",
    "~~TTff....fffffff..........TT~~~",
    "~TTff.....ffffff...........fTT~~",
    "~Tff.......ffff............ffT~~",
    "~T.........................ffT~~",
    "~s......VVVVVV............fffT~~",
    "~ss.....VVVVVV............ffTT~~",
    "~ss.....VVVVVV......ff...ffffT~~",
    "~~ss....VVVVVV.....ffff..TTTTT~~",
    "~~ss...............ff.......T~~~",
    "~~~ss......................T~~~~",
    "~~~~sss.........sss....fff.T~~~~",
    "~~~~~~sssssssssss~~~~~~TTTTT~~~~",
    "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~",
];
const SIZE: (i64, i64) = (32 * CELL.0, 23 * CELL.1);

/// The middle of the roads, from corner to corner.
const ROADS: [&[TilePlace]; 3] = [
    &[(44, 86), (44, 67), (30, 67), (30, 29)],
    &[(44, 86), (44, 98), (104, 98), (104, 95)],
    &[(44, 78), (62, 78), (62, 72), (90, 72), (90, 29)],
];

pub const START: TilePlace = (44, 85);

/// What stands at a fixed place: its picture, corner, and where it is solid.
const BUILDINGS: [(&str, TilePlace, &[&str]); 7] = [
    ("red-house", (33, 70), &["######"; 5]),
    ("blue-house", (47, 69), &["######"; 6]),
    ("hut", (34, 80), &["####"; 4]),
    ("red-house", (48, 82), &["######"; 5]),
    (
        "cave",
        (99, 90),
        &[
            "##......##",
            "##########",
            ".########.",
            ".########.",
            "..##..##..",
        ],
    ),
    (
        "chapel",
        (26, 22),
        &[
            "########", "########", "########", "########", "###..###", "###..###",
        ],
    ),
    (
        "temple",
        (82, 17),
        &[
            "###############",
            "###############",
            "###############",
            "#######.#######",
            "#######.#######",
            "#.....#.#.....#",
            "#.....#.#.....#",
            "......#.#......",
            "......#.#......",
            "...............",
            "...............",
        ],
    ),
];
/// The tiles that lead into each dungeon, and where the hero comes out.
const DOORS: [(&[TilePlace], TilePlace); 3] = [
    (&[(103, 94), (104, 94)], (103, 96)),
    (&[(29, 26), (30, 26)], (29, 29)),
    (&[(89, 21)], (89, 27)),
];
/// Thorns lie across these columns and rows.
const THORNS: [(i64, i64); 2] = [(24, 47), (31, 48)];
const SIGNS: [(TilePlace, u16); 2] = [
    ((46, 66), words::SIGN_EAST),
    ((42, 88), words::SIGN_VILLAGE),
];
const FENCES: [(TilePlace, i64); 4] = [((33, 76), 5), ((48, 75), 5), ((33, 87), 6), ((55, 82), 1)];
/// The village square, from corner to corner.
const SQUARE: [TilePlace; 2] = [(40, 76), (47, 81)];

const ELDER: u8 = FOLK;
const SMITH: u8 = FOLK + 1;
const MERCHANT: u8 = FOLK + 2;
const VILLAGER: u8 = FOLK + 3;
const HOODED: u8 = FOLK + 4;
const WANDERER: u8 = FOLK + 5;
pub const FOLKS: [(u8, &str, TilePlace); 6] = [
    (ELDER, "elder", (42, 77)),
    (SMITH, "smith", (39, 83)),
    (MERCHANT, "merchant", (51, 78)),
    (VILLAGER, "villager", (39, 75)),
    (HOODED, "hooded", (106, 96)),
    (WANDERER, "villager", (92, 56)),
];

const fn offer(goods: Goods, picture: &'static str, price: i64, place: TilePlace) -> Offer {
    Offer {
        goods,
        picture,
        price,
        place,
    }
}
static SHOP: Shop = Shop {
    gear: &GEAR,
    offers: &[
        offer(Goods::Potion(4), "potion-1", 15, (49, 80)),
        offer(Goods::Weapon(hero::GALE_DISC), "disc", 30, (51, 80)),
        offer(Goods::Heart(fact::HEART_SOLD), "big-heart", 60, (53, 80)),
    ],
    words: Words {
        potion: words::GOT_POTION,
        heart: words::GOT_HEART,
        poor: words::POOR,
        full: words::FULL,
    },
};
const EDGE_PRICE: i64 = 40;
const MOST_EDGE: i64 = 1;

/// The tiles that weapons work on.
#[derive(Debug)]
pub struct Tiles {
    pub water: Vec<Tile>,
    pub ice: Tile,
    pub thorn: Tile,
    pub bush: Tile,
    /// Where goods lie, and what is there once they are sold.
    pub counter: Tile,
    pub grass: Tile,
    pub burns: Vec<Fuel>,
}

#[derive(Debug)]
pub struct Island {
    pub grid: Grid,
    pub tiles: Tiles,
}

pub static ISLAND: LazyLock<Island> = LazyLock::new(build);

fn letter((column, row): TilePlace) -> u8 {
    let (across, down) = (column.div_euclid(CELL.0), row.div_euclid(CELL.1));
    let line = usize::try_from(down).ok().and_then(|down| MAP.get(down));
    let across = usize::try_from(across).ok();
    let letter = across.and_then(|across| line?.as_bytes().get(across));
    letter.copied().unwrap_or(b'~')
}

/// How far a place is from the next road, in tiles.
fn from_road((column, row): TilePlace) -> f64 {
    let point = (column as f64, row as f64);
    let parts = ROADS.iter().flat_map(|road| road.windows(2));
    let far = parts.map(|part| {
        let (from, to) = (part[0], part[1]);
        let from = (from.0 as f64, from.1 as f64);
        let way = (to.0 as f64 - from.0, to.1 as f64 - from.1);
        let along = (point.0 - from.0) * way.0 + (point.1 - from.1) * way.1;
        let along = (along / (way.0.powi(2) + way.1.powi(2))).clamp(0.0, 1.0);
        (point.0 - from.0 - way.0 * along).hypot(point.1 - from.1 - way.1 * along)
    });
    far.fold(f64::MAX, f64::min)
}

/// Whether a place is within some steps of something that was put there.
fn is_taken((column, row): TilePlace, margin: i64) -> bool {
    let within = |(left, top): TilePlace, (columns, rows): (i64, i64)| {
        (left - margin..left + columns + margin).contains(&column)
            && (top - margin..top + rows + margin).contains(&row)
    };
    BUILDINGS
        .iter()
        .any(|(_, corner, solid)| within(*corner, (solid[0].len() as i64, solid.len() as i64)))
        || FOLKS.iter().any(|(_, _, place)| within(*place, (1, 2)))
        || SHOP.offers.iter().any(|offer| within(offer.place, (1, 1)))
        || SIGNS.iter().any(|(place, _)| within(*place, (1, 1)))
        || FENCES.iter().any(|&(place, wide)| within(place, (wide, 1)))
        || within(
            SQUARE[0],
            (SQUARE[1].0 - SQUARE[0].0, SQUARE[1].1 - SQUARE[0].1),
        )
        || within(THORNS[0], (8, 2))
}

/// A soft shape from -1 to 1 that wanders along the coast.
fn sway((column, row): TilePlace, seed: f64) -> f64 {
    let (x, y) = (column as f64, row as f64);
    ((x * 0.31 + y * 0.17 + seed).sin() + (x * 0.13 - y * 0.37 + seed * 2.0).sin()) / 2.0
}

fn is_sea(place: TilePlace) -> bool {
    let (column, row) = place;
    let own = letter(place);
    if own == b'T' || is_taken(place, 3) || own != b'~' && from_road(place) < 5.0 {
        return false;
    }
    let moved = (
        column + (sway(place, 1.0) * 2.2) as i64,
        row + (sway(place, 4.0) * 2.2) as i64,
    );
    letter(moved) == b'~'
}

/// Corners of tiles: under water, a shoal, or dry.
const BED: u8 = 0;
const SHOAL: u8 = 1;
const DRY: u8 = 2;

struct Shapes {
    levels: Vec<u8>,
    dirt: Vec<bool>,
}

/// So many corners beyond the edge are known too.
const RIM: i64 = 4;

const fn cell((column, row): TilePlace) -> usize {
    ((row + RIM) * (SIZE.0 + 2 * RIM) + column + RIM) as usize
}

fn all_corners() -> impl Iterator<Item = TilePlace> {
    (-RIM..SIZE.1 + RIM).flat_map(|row| (-RIM..SIZE.0 + RIM).map(move |column| (column, row)))
}

fn near((column, row): TilePlace, reach: i64) -> impl Iterator<Item = TilePlace> {
    (-reach..=reach)
        .flat_map(move |down| (-reach..=reach).map(move |across| (column + across, row + down)))
}

impl Shapes {
    fn new() -> Self {
        let sea: Vec<bool> = all_corners().map(is_sea).collect();
        let is_known = |(column, row): TilePlace| {
            (-RIM..SIZE.0 + RIM).contains(&column) && (-RIM..SIZE.1 + RIM).contains(&row)
        };
        let is_sea = |place: TilePlace| !is_known(place) || sea[cell(place)];
        // A corner is dry unless all four tiles around it are sea.
        let is_dry = |(column, row): TilePlace| {
            let around = [(-1, -1), (0, -1), (-1, 0), (0, 0)];
            around
                .iter()
                .any(|(across, down)| !is_sea((column + across, row + down)))
        };
        let level = |place: TilePlace| {
            if is_dry(place) {
                DRY
            } else if near(place, 2).any(is_dry) {
                SHOAL
            } else {
                BED
            }
        };
        let levels: Vec<u8> = all_corners().map(level).collect();
        let is_firm = |place: TilePlace| {
            near(place, 1).all(|near| is_known(near) && levels[cell(near)] == DRY)
        };
        let is_dirt = |place: TilePlace| {
            let road = from_road(place) + sway(place, 9.0) * 0.4 < 1.5;
            let mut around = [(-1, -1), (0, -1), (-1, 0), (0, 0)].into_iter();
            let by_trees =
                around.any(|(across, down)| letter((place.0 + across, place.1 + down)) == b'T');
            let beach = letter(place) == b's' && sway(place, 2.0) > -0.7 && !by_trees;
            let (left, top) = SQUARE[0];
            let square =
                (left..=SQUARE[1].0).contains(&place.0) && (top..=SQUARE[1].1).contains(&place.1);
            (road || beach || square) && is_firm(place)
        };
        let dirt = all_corners().map(is_dirt).collect();
        Self { levels, dirt }
    }
    fn level(&self, place: TilePlace) -> u8 {
        self.levels[cell(place)]
    }
    fn is_dirt(&self, place: TilePlace) -> bool {
        self.dirt[cell(place)]
    }
    fn is_grass(&self, place: TilePlace) -> bool {
        corners(place, |corner| self.level(corner) == DRY) == ALL
            && corners(place, |corner| self.is_dirt(corner)) == 0
    }
}

fn thorn_picture(bush: &Image, grass: &Image) -> Arc<Image> {
    art::paint(16, 16, |x, y| {
        let [red, green, blue, _] = bush.row(y as usize)[x as usize];
        let light = (u16::from(red) + u16::from(green) + u16::from(blue)) / 3;
        let spike = (x * 5 + y * 3) % 8 == 0 && (x + y) % 3 != 0;
        if bush.row(y as usize)[x as usize] == grass.row(y as usize)[x as usize] {
            grass.row(y as usize)[x as usize]
        } else if spike {
            [236, 214, 190, 255]
        } else {
            [
                (light + 50).min(255) as u8,
                (light / 2) as u8,
                (light * 2 / 3) as u8,
                255,
            ]
        }
    })
}

fn build() -> Island {
    let shapes = Shapes::new();
    let mut grid = Grid {
        size: SIZE,
        ..Grid::default()
    };
    let grass_image = picture("grass-1");
    let looks = &mut grid.looks;
    let grass: [Tile; 4] = looks.each(Ground::Open, "grass");
    let flowers: [Tile; 4] = looks.each(Ground::Open, "flowers");
    let dirt: [Tile; 4] = looks.each(Ground::Open, "sand");
    let path = looks.border("path", 0, [0; 2]);
    let stubble = looks.still(Ground::Open, picture("stubble"));
    looks.call("stubble", stubble);
    let mown = looks.still(Ground::Open, picture("mown"));
    looks.call("mown", mown);
    let cut = |ground: Ground, name: &str, becomes: Tile| TileLook {
        ground,
        images: vec![picture(name)],
        becomes: Some(becomes),
        ..TileLook::default()
    };
    let bush = looks.add(cut(Ground::Bush, "bush", stubble));
    let tall = looks.add(cut(Ground::TallGrass, "tall", mown));
    let ice = looks.still(Ground::Open, picture("ice"));
    looks.call("ice", ice);
    looks.call("grass", grass[0]);
    let thorn = looks.still(Ground::Wall, thorn_picture(&picture("bush"), &grass_image));
    // Nobody swims here, so water is in the way until it freezes.
    let shallow: [Tile; 4] = looks.each(Ground::Wall, "shallow");
    let bank = looks.border("bank", 0, [1; 2]);
    let shoal = looks.border("shoal", 0, [1; 2]);
    let deep = looks.still(Ground::Wall, picture("deep"));
    let ripples = [0, 3].map(|first| {
        looks.add(TileLook {
            ground: Ground::Wall,
            images: pictures("ripples")[first..first + 3].to_vec(),
            ..TileLook::default()
        })
    });
    let mut water = vec![deep];
    water.extend(shallow);
    water.extend(ripples);
    water.extend(bank.iter().chain(&shoal).filter(|tile| **tile != Tile::MAX));
    grid.low.extend(&water);
    let on_grass = |name: &str| over(&picture(name), &grass_image);
    let sign = grid.low(on_grass("sign"));
    let fence = on_grass("fence");
    // The last post has no rail behind it.
    let post = art::paint(16, 16, |x, y| {
        let image = if x < 9 { &fence } else { &grass_image };
        image.row(y as usize)[x as usize]
    });
    let [fence, post] = [fence, post].map(|image| grid.low(image));
    let counter = grid.low(grass_image.clone());
    let looks = &mut grid.looks;
    let tree = looks.piece("big-tree", &grass_image, &["####"; 5]);
    let small: Vec<Piece> = [
        ("round-tree", &["##"; 2][..]),
        ("stone", &["##"; 2]),
        ("boulder", &["####"; 3]),
    ]
    .map(|(name, solid)| looks.piece(name, &grass_image, solid))
    .to_vec();
    let buildings: Vec<_> = BUILDINGS
        .iter()
        .map(|(name, corner, solid)| (*corner, looks.piece(name, &grass_image, solid)))
        .collect();
    let mut tiles = Vec::new();
    for (column, row) in (0..SIZE.1).flat_map(|row| (0..SIZE.0).map(move |at| (at, row))) {
        let place = (column, row);
        let chance = scatter(row, column);
        let detail = (chance / 128 % 4) as usize;
        let dry = corners(place, |corner| shapes.level(corner) == DRY);
        let wet = corners(place, |corner| shapes.level(corner) > BED);
        let built = buildings
            .iter()
            .find_map(|((left, top), piece)| piece.tile((column - left, row - top)));
        let tile = if let Some(tile) = built {
            tile
        } else if dry != ALL {
            match (dry, wet) {
                (0, 0) => match chance % 100 {
                    wave @ 0..8 => ripples[usize::from(wave < 3)],
                    _ => deep,
                },
                (0, ALL) => shallow[if chance.is_multiple_of(5) { detail } else { 0 }],
                (0, _) => shoal[wet],
                _ => bank[ALL - dry],
            }
        } else {
            match corners(place, |corner| shapes.is_dirt(corner)) {
                0 => {
                    let large = large_thing(place, &shapes, &tree, &small);
                    let in_thorns = (THORNS[0].0..=THORNS[1].0).contains(&column)
                        && (THORNS[0].1..=THORNS[1].1).contains(&row);
                    match large {
                        _ if in_thorns => thorn,
                        Some(tile) => tile,
                        None if has_bush(place) => bush,
                        None if has_tall(place, &shapes) => tall,
                        None => {
                            let bed = scatter(column.div_euclid(4), row.div_euclid(3) + 90_000)
                                .is_multiple_of(6);
                            match chance % 100 {
                                0..45 if bed => flowers[detail],
                                0..12 => grass[detail],
                                _ => grass[0],
                            }
                        }
                    }
                }
                _ if (THORNS[0].1..=THORNS[1].1).contains(&row)
                    && (THORNS[0].0..=THORNS[1].0).contains(&column) =>
                {
                    thorn
                }
                ALL => dirt[if chance.is_multiple_of(3) { detail } else { 0 }],
                mixed => path[mixed],
            }
        };
        tiles.push(tile);
    }
    let at = |(column, row): TilePlace| (row * SIZE.0 + column) as usize;
    for (place, _) in SIGNS {
        tiles[at(place)] = sign;
    }
    for (place, wide) in FENCES {
        for across in 0..wide {
            tiles[at((place.0 + across, place.1))] = fence;
        }
        tiles[at((place.0 + wide, place.1))] = post;
    }
    grid.tiles = tiles;
    grid.outside = deep;
    for offer in SHOP.offers {
        grid.tiles[at(offer.place)] = counter;
    }
    for (kind, _, place) in FOLKS {
        grid.live_at(kind, (place.0 * TILE_SIZE, place.1 * TILE_SIZE), true);
    }
    settle(&mut grid);
    Island {
        grid,
        tiles: Tiles {
            water,
            ice,
            thorn,
            bush,
            counter,
            grass: grass[0],
            burns: [(thorn, true), (bush, false)]
                .map(|(tile, spreads)| Fuel {
                    tile,
                    spreads,
                    ash: stubble,
                })
                .to_vec(),
        },
    }
}

/// The tile of a tree or a stone, if one is here.
fn large_thing(place: TilePlace, shapes: &Shapes, tree: &Piece, small: &[Piece]) -> Option<Tile> {
    let (column, row) = place;
    let (across, down) = (column.div_euclid(CELL.0), row.div_euclid(CELL.1));
    let corner = (across * CELL.0, down * CELL.1);
    let chance = scatter(across + 300, down - 700);
    let own = letter(place);
    if own == b'T' {
        return tree.tile((column - corner.0, row - corner.1));
    }
    let (piece, corner) = match (own, chance % 100) {
        (b'f', 0..62) => (tree, corner),
        (b'f' | b'.', roll @ 62..84) => (
            &small[usize::from(roll >= 78)],
            (corner.0 + 1, corner.1 + 1),
        ),
        (b'.', 84..88) => (&small[2], (corner.0, corner.1 + 1)),
        _ => return None,
    };
    let tile = piece.tile((column - corner.0, row - corner.1))?;
    // It needs grass and some room all around.
    let room = near_rect(corner, (piece.columns, piece.rows))
        .all(|place| from_road(place) > 3.0 && !is_taken(place, 2) && shapes.is_grass(place));
    room.then_some(tile)
}

fn near_rect(
    (left, top): TilePlace,
    (columns, rows): (i64, i64),
) -> impl Iterator<Item = TilePlace> {
    (0..rows).flat_map(move |row| (0..columns).map(move |column| (left + column, top + row)))
}

/// Bushes grow in twos and threes.
fn has_bush((column, row): TilePlace) -> bool {
    let chance = scatter(column.div_euclid(3), row.div_euclid(2) + 40_000) % 100;
    let single = scatter(column, row + 70_000) % 100;
    let wild = letter((column, row)) != b'V';
    !is_taken((column, row), 1)
        && from_road((column, row)) > 1.8
        && (wild && chance < 8 && single < 75 || single < 2)
}

fn has_tall(place: TilePlace, shapes: &Shapes) -> bool {
    letter(place) == b'.'
        && sway(place, 20.0) > 0.62
        && !is_taken(place, 2)
        && near(place, 1).all(|near| shapes.is_grass(near) && matches!(letter(near), b'.'))
}

/// Puts foes into the wild, others in each region.
fn settle(grid: &mut Grid) {
    const FAR_FROM_VILLAGE: i64 = 22;
    for down in 0..MAP.len() as i64 {
        for across in 0..MAP[0].len() as i64 {
            let chance = scatter(across + 5_000, down + 9_000);
            let place = (across * CELL.0 + 2, down * CELL.1 + 2);
            let wild = matches!(letter(place), b'.' | b'f');
            let village = (place.0 - 44).abs().max((place.1 - 80).abs());
            let open =
                near(place, 1).all(|place| grid.look(grid.tile(place)).ground == Ground::Open);
            if !wild
                || !open
                || village < FAR_FROM_VILLAGE
                || is_taken(place, 5)
                || chance % 100 >= 34
            {
                continue;
            }
            let letters: &[u8] = match place {
                (_, ..45) if place.0 < 60 => b"kkmb",
                (_, ..55) => b"gogw",
                (70.., _) => b"rhbo",
                _ => b"rehb",
            };
            let letter = letters[(chance / 128 % letters.len() as u64) as usize];
            if let Some(kind) = foes::kind_of(letter) {
                grid.live_at(kind, (place.0 * TILE_SIZE, place.1 * TILE_SIZE), true);
            }
        }
    }
}

/// Which dungeon the hero just went into.
pub fn enters(state: &GameState) -> Option<usize> {
    let place = hero_tile(state);
    DOORS.iter().position(|(tiles, _)| tiles.contains(&place))
}

/// Where the hero comes out of a dungeon.
pub const fn outside(number: usize) -> TilePlace {
    DOORS[number].1
}

/// A place from which the hero goes into a dungeon.
pub const fn door(number: usize) -> TilePlace {
    DOORS[number].0[0]
}

/// The isle as weapons see it.
pub fn field() -> Field<'static> {
    let Island { grid, tiles } = &*ISLAND;
    Field {
        grid,
        water: &tiles.water,
        ice: tiles.ice,
        burns: &tiles.burns,
        dungeon: None,
    }
}

/// Runs one of the village.
pub fn run_folk(game: &mut Game<'_>, slot: usize, kind: u8) {
    let folk = FOLKS.iter().find(|(own, ..)| *own == kind);
    let state = game.bytes_mut();
    if folk.is_some_and(|(_, name, _)| folk::stand(state, slot, name)) {
        let said = say(state, kind);
        stage::say(game, said);
    }
}

fn say(state: &mut GameState, kind: u8) -> u16 {
    match kind {
        ELDER => match state.number(fact::SHARDS) {
            0 => words::ELDER_FIRST,
            1 => words::ELDER_SECOND,
            _ if state.flag(facts::WON) => words::ELDER_DONE,
            _ => words::ELDER_THIRD,
        },
        SMITH => {
            if state.number(fact::EDGE) >= MOST_EDGE {
                words::SMITH_BEST
            } else if shop::pay(state, EDGE_PRICE) {
                state.add_number(fact::EDGE, 1);
                words::SMITH_DONE
            } else {
                words::SMITH_OFFER
            }
        }
        MERCHANT => words::SHOP,
        VILLAGER => words::VILLAGER,
        HOODED => words::HOODED,
        _ => words::WANDERER,
    }
}

/// Signs and the shop.
pub fn run(game: &mut Game<'_>) {
    let tiles = &ISLAND.tiles;
    if !folk::read_signs(game, &SIGNS) {
        SHOP.run(game, [tiles.counter, tiles.grass]);
    }
}

/// What the village offers the hero now: its price, where to stand and which
/// way to look.
pub fn errands(state: &GameState) -> Vec<(i64, TilePlace, (i64, i64))> {
    let mut all = Vec::new();
    if state.number(fact::EDGE) < MOST_EDGE {
        let (column, row) = FOLKS[usize::from(SMITH - FOLK)].2;
        all.push((EDGE_PRICE, (column, row + 1), (0, -1)));
    }
    for offer in SHOP.left(state) {
        let potion = matches!(offer.goods, Goods::Potion(_));
        if !potion || state.number(fact::POTIONS) < 2 {
            let (column, row) = offer.place;
            all.push((offer.price, (column, row + 1), (0, -1)));
        }
    }
    all
}
