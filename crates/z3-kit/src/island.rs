//! An isle in the sea, from a small map of letters: the coast, roads, woods,
//! a village and those who live in the wild.
//!
//! In a [`Chart`] each letter covers [`CELL`] tiles: `~` sea, `T` a tree, `f`
//! woods, `.` meadow, `s` sand and `V` village. The coast winds along the
//! letters, and whatever stands at a fixed place gets dry ground and room.

use z3_engine::game::Game;
use z3_engine::overworld::land::{Ground, Land as _, TILE_SIZE, Tile, TilePlace};

use crate::art::{self, scatter};
use crate::cast::Cast;
use crate::folk;
use crate::gear::{Field, Fuel};
use crate::grid::Grid;
use crate::meadow::{BED, DRY, Level, Meadow, SHOAL, Water, has_bush, near, places_in, thorns};
use crate::sheet::picture;
use crate::shop::Shop;
use crate::terrain::{ALL, Piece, corners, over};

/// The tiles that a letter covers, across and down: those of a large tree.
pub const CELL: (i64, i64) = (4, 5);

/// A building: its picture, its corner, and where it is solid.
#[derive(Clone, Copy, Debug)]
pub struct Building {
    pub picture: &'static str,
    pub corner: TilePlace,
    pub solid: &'static [&'static str],
}

/// Who lives in the wild.
#[derive(Clone, Copy, Debug)]
pub struct Wild {
    pub cast: &'static Cast,
    /// The letters of those who may live at a place.
    pub at: fn(TilePlace) -> &'static [u8],
    /// Nobody lives so close to a place.
    pub not_near: (TilePlace, i64),
}

/// Everything that an isle is made from.
#[derive(Debug)]
pub struct Chart {
    pub map: &'static [&'static str],
    /// The middle of the roads, from corner to corner.
    pub roads: &'static [&'static [TilePlace]],
    pub buildings: &'static [Building],
    /// Bare ground in the village, from corner to corner.
    pub squares: &'static [[TilePlace; 2]],
    /// Thorns that bar a way, from corner to corner.
    pub thorns: &'static [[TilePlace; 2]],
    /// Signs, and what they say.
    pub signs: &'static [(TilePlace, u16)],
    /// Fences: where they begin, and how long they are.
    pub fences: &'static [(TilePlace, i64)],
    /// Who lives in the village: their letters in the cast, and where.
    pub folk: &'static [(u8, TilePlace)],
    pub shop: &'static Shop<'static>,
    pub wild: Wild,
}

#[derive(Debug)]
pub struct Island {
    pub chart: &'static Chart,
    pub grid: Grid,
    pub meadow: Meadow,
    pub thorn: Tile,
    water: Vec<Tile>,
    ice: Tile,
    burns: Vec<Fuel>,
    /// Where goods lie.
    counter: Tile,
}

/// Each shape that wanders has a seed of its own.
mod seeds {
    /// The coast, across and down.
    pub const ACROSS: f64 = 1.0;
    pub const DOWN: f64 = 4.0;
    pub const ROADS: f64 = 9.0;
    pub const SAND: f64 = 2.0;
    pub const TALL: f64 = 20.0;
}

/// A tile has so many.
const CORNERS: usize = 4;

/// A soft shape from -1 to 1 that wanders along the coast.
fn sway((column, row): TilePlace, seed: f64) -> f64 {
    /// Two waves that cross, as steep as this across and down.
    const ONE: (f64, f64) = (0.31, 0.17);
    const OTHER: (f64, f64) = (0.13, 0.37);
    let (x, y) = (column as f64, row as f64);
    let one = x * ONE.0 + y * ONE.1 + seed;
    let other = x * OTHER.0 - y * OTHER.1 + seed * 2.0;
    (one.sin() + other.sin()) / 2.0
}

/// Whether a place is in a rectangle or up to some steps around it.
fn is_within(
    (column, row): TilePlace,
    ((left, top), (columns, rows)): (TilePlace, (i64, i64)),
    margin: i64,
) -> bool {
    (left - margin..left + columns + margin).contains(&column)
        && (top - margin..top + rows + margin).contains(&row)
}

fn is_between((column, row): TilePlace, [from, to]: [TilePlace; 2]) -> bool {
    (from.0..=to.0).contains(&column) && (from.1..=to.1).contains(&row)
}

/// The four tiles around a corner.
fn around((column, row): TilePlace) -> [TilePlace; CORNERS] {
    [
        (column - 1, row - 1),
        (column, row - 1),
        (column - 1, row),
        (column, row),
    ]
}

impl Chart {
    /// Tiles across and down.
    #[must_use]
    pub const fn size(&self) -> (i64, i64) {
        (
            self.map[0].len() as i64 * CELL.0,
            self.map.len() as i64 * CELL.1,
        )
    }

    fn letter(&self, (column, row): TilePlace) -> u8 {
        let (across, down) = (column.div_euclid(CELL.0), row.div_euclid(CELL.1));
        let line = usize::try_from(down)
            .ok()
            .and_then(|down| self.map.get(down));
        let across = usize::try_from(across).ok();
        let letter = across.and_then(|across| line?.as_bytes().get(across));
        letter.copied().unwrap_or(b'~')
    }

    /// How far a place is from the next road, in tiles.
    fn road_distance(&self, (column, row): TilePlace) -> f64 {
        let point = (column as f64, row as f64);
        let parts = self.roads.iter().flat_map(|road| road.windows(2));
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
    fn is_taken(&self, place: TilePlace, margin: i64) -> bool {
        let within = |corner: TilePlace, size: (i64, i64)| is_within(place, (corner, size), margin);
        let spans = |[from, to]: [TilePlace; 2]| (from, (to.0 - from.0, to.1 - from.1));
        self.buildings.iter().any(|building| {
            let solid = building.solid;
            within(building.corner, (solid[0].len() as i64, solid.len() as i64))
        }) || self.folk.iter().any(|one| within(one.1, (1, 2)))
            || self.shop.offers.iter().any(|one| within(one.place, (1, 1)))
            || self.signs.iter().any(|(sign, _)| within(*sign, (1, 1)))
            || self
                .fences
                .iter()
                .any(|&(fence, wide)| within(fence, (wide, 1)))
            || self.squares.iter().any(|square| {
                let (corner, size) = spans(*square);
                within(corner, size)
            })
            || self.thorns.iter().any(|thorns| {
                let (corner, size) = spans(*thorns);
                within(corner, (size.0 + 1, size.1 + 1))
            })
    }

    fn has_thorns(&self, place: TilePlace) -> bool {
        self.thorns.iter().any(|thorns| is_between(place, *thorns))
    }

    fn is_sea(&self, place: TilePlace) -> bool {
        /// The sea stays so far from roads and from what people built.
        const FROM_ROADS: f64 = 5.0;
        const FROM_HOUSES: i64 = 3;
        /// So many tiles the coast wanders.
        const WANDERS: f64 = 2.2;
        let (column, row) = place;
        let own = self.letter(place);
        let by_road = own != b'~' && self.road_distance(place) < FROM_ROADS;
        if own == b'T' || by_road || self.is_taken(place, FROM_HOUSES) {
            return false;
        }
        let moved = (
            column + (sway(place, seeds::ACROSS) * WANDERS) as i64,
            row + (sway(place, seeds::DOWN) * WANDERS) as i64,
        );
        self.letter(moved) == b'~'
    }

    fn is_bare(&self, place: TilePlace) -> bool {
        /// Half the width of a road, and how much its edges wander.
        const ROAD: f64 = 1.5;
        const WANDERS: f64 = 0.4;
        /// More than this of a beach is sand.
        const SAND: f64 = -0.7;
        let wanders = sway(place, seeds::ROADS) * WANDERS;
        let is_road = self.road_distance(place) + wanders < ROAD;
        let by_trees = || {
            around(place)
                .iter()
                .any(|place| self.letter(*place) == b'T')
        };
        let is_beach =
            || self.letter(place) == b's' && sway(place, seeds::SAND) > SAND && !by_trees();
        let mut squares = self.squares.iter();
        is_road || is_beach() || squares.any(|square| is_between(place, *square))
    }
}

/// How high each corner of a tile lies, and where the earth is bare.
struct Shapes {
    size: (i64, i64),
    levels: Vec<Level>,
    bare: Vec<bool>,
}

/// So many corners beyond the edge are known too.
const RIM: i64 = 4;

const fn cell(size: (i64, i64), (column, row): TilePlace) -> usize {
    ((row + RIM) * (size.0 + 2 * RIM) + column + RIM) as usize
}

impl Shapes {
    fn new(chart: &Chart) -> Self {
        let size = chart.size();
        let known = ((-RIM, -RIM), (size.0 + 2 * RIM, size.1 + 2 * RIM));
        let all = || places_in(known.0, known.1);
        let sea: Vec<bool> = all().map(|place| chart.is_sea(place)).collect();
        let is_sea = |place: TilePlace| !is_within(place, known, 0) || sea[cell(size, place)];
        // A corner is dry unless all four tiles around it are sea.
        let is_dry = |corner: TilePlace| !around(corner).into_iter().all(is_sea);
        let level = |corner: TilePlace| {
            if is_dry(corner) {
                DRY
            } else if near(corner, 2).any(is_dry) {
                SHOAL
            } else {
                BED
            }
        };
        let levels: Vec<Level> = all().map(level).collect();
        let is_firm = |corner: TilePlace| {
            near(corner, 1).all(|near| is_within(near, known, 0) && levels[cell(size, near)] == DRY)
        };
        let bare = all().map(|corner| chart.is_bare(corner) && is_firm(corner));
        let bare = bare.collect();
        Self { size, levels, bare }
    }
    fn level(&self, corner: TilePlace) -> Level {
        self.levels[cell(self.size, corner)]
    }
    fn is_bare(&self, corner: TilePlace) -> bool {
        self.bare[cell(self.size, corner)]
    }
    fn is_grass(&self, place: TilePlace) -> bool {
        corners(place, |corner| self.level(corner) == DRY) == ALL
            && corners(place, |corner| self.is_bare(corner)) == 0
    }
}

/// What grows and lies on grass.
struct Growth {
    tree: Piece,
    small: Vec<Piece>,
}

impl Growth {
    /// The tile of a tree or a stone, if one is here.
    fn tile(&self, place: TilePlace, chart: &Chart, shapes: &Shapes) -> Option<Tile> {
        /// A row of chances that nothing else uses.
        const ROW: (i64, i64) = (300, -700);
        /// Of a hundred cells, those below the first number have a tree in a
        /// wood. Then come round trees, stones and, in the open, boulders.
        const HUNDRED: u64 = 100;
        const TREES: u64 = 62;
        const ROUND: u64 = 78;
        const STONES: u64 = 84;
        const BOULDERS: u64 = 88;
        const FROM_ROADS: f64 = 3.0;
        let (column, row) = place;
        let (across, down) = (column.div_euclid(CELL.0), row.div_euclid(CELL.1));
        let corner = (across * CELL.0, down * CELL.1);
        let chance = scatter(across + ROW.0, down + ROW.1);
        let own = chart.letter(place);
        if own == b'T' {
            return self.tree.tile((column - corner.0, row - corner.1));
        }
        let (piece, corner) = match (own, chance % HUNDRED) {
            (b'f', 0..TREES) => (&self.tree, corner),
            (b'f' | b'.', roll @ TREES..STONES) => (
                &self.small[usize::from(roll >= ROUND)],
                (corner.0 + 1, corner.1 + 1),
            ),
            (b'.', STONES..BOULDERS) => (&self.small[2], (corner.0, corner.1 + 1)),
            _ => return None,
        };
        let tile = piece.tile((column - corner.0, row - corner.1))?;
        // It needs grass and some room all around.
        let room = places_in(corner, (piece.columns, piece.rows)).all(|place| {
            chart.road_distance(place) > FROM_ROADS
                && !chart.is_taken(place, 2)
                && shapes.is_grass(place)
        });
        room.then_some(tile)
    }
}

impl Island {
    #[must_use]
    pub fn new(chart: &'static Chart) -> Self {
        const TREE_ROWS: usize = 5;
        const BOULDER_ROWS: usize = 3;
        /// Bushes of a hundred places, and how far they are from a road.
        const BUSHES: u64 = 8;
        const FROM_ROADS: f64 = 1.8;
        let size = chart.size();
        let shapes = Shapes::new(chart);
        let mut grid = Grid {
            size,
            ..Grid::default()
        };
        let grass = picture("grass-1");
        let looks = &mut grid.looks;
        // Nobody swims here, so water is in the way until it freezes.
        let meadow = Meadow::new(looks, Water::Closed);
        looks.call("grass", meadow.grass[0]);
        let ice = looks.still(Ground::Open, picture("ice"));
        looks.call("ice", ice);
        let thorn = looks.still(Ground::Wall, thorns(&picture("bush"), &grass));
        let water = meadow.water();
        grid.low.extend(&water);
        grid.outside = meadow.deep;
        let looks = &mut grid.looks;
        let mut piece = |name: &str, solid: &[&str]| looks.piece(name, &grass, solid);
        let growth = Growth {
            tree: piece("big-tree", &["####"; TREE_ROWS]),
            small: vec![
                piece("round-tree", &["##"; 2]),
                piece("stone", &["##"; 2]),
                piece("boulder", &["####"; BOULDER_ROWS]),
            ],
        };
        let buildings: Vec<_> = chart
            .buildings
            .iter()
            .map(|one| (one.corner, piece(one.picture, one.solid)))
            .collect();
        let tile = |place: TilePlace| {
            let (column, row) = place;
            let chance = scatter(row, column);
            let mut built = buildings.iter();
            let built = built
                .find_map(|((left, top), piece)| piece.tile((column - left, row - top)))
                .or_else(|| meadow.water_tile(place, chance, |corner| shapes.level(corner)));
            if let Some(tile) = built {
                return tile;
            }
            if chart.has_thorns(place) {
                return thorn;
            }
            let bare = corners(place, |corner| shapes.is_bare(corner));
            let often = if chart.letter(place) == b'V' {
                0
            } else {
                BUSHES
            };
            if let Some(tile) = meadow.earth_tile(bare, chance) {
                tile
            } else if let Some(tile) = growth.tile(place, chart, &shapes) {
                tile
            } else if !chart.is_taken(place, 1)
                && chart.road_distance(place) > FROM_ROADS
                && has_bush(place, often)
            {
                meadow.bush
            } else if has_tall(place, chart, &shapes) {
                meadow.tall
            } else {
                meadow.lawn(place, chance, None)
            }
        };
        grid.tiles = places_in((0, 0), size).map(tile).collect();
        let counter = furnish(&mut grid, chart);
        for &(letter, (column, row)) in chart.folk {
            let kind = chart.wild.cast.named(letter).expect("someone in the cast");
            grid.live_at(kind, (column * TILE_SIZE, row * TILE_SIZE), true);
        }
        settle(&mut grid, chart);
        let burns = [(thorn, true), (meadow.bush, false)].map(|(tile, spreads)| Fuel {
            tile,
            spreads,
            ash: meadow.stubble,
        });
        Self {
            chart,
            grid,
            thorn,
            water,
            ice,
            burns: burns.to_vec(),
            counter,
            meadow,
        }
    }

    /// The isle as weapons see it.
    #[must_use]
    pub fn field(&self) -> Field<'_> {
        Field {
            land: &self.grid,
            low: &self.grid.low,
            water: &self.water,
            ice: self.ice,
            burns: &self.burns,
            dungeon: None,
        }
    }

    /// Lets the hero read signs and buy.
    pub fn run(&self, game: &mut Game<'_>) {
        if !folk::read_signs(game, self.chart.signs) {
            let bare = self.meadow.grass[0];
            self.chart.shop.run(game, [self.counter, bare]);
        }
    }
}

fn has_tall(place: TilePlace, chart: &Chart, shapes: &Shapes) -> bool {
    /// The higher, the less of it grows.
    const TALL: f64 = 0.62;
    chart.letter(place) == b'.'
        && sway(place, seeds::TALL) > TALL
        && !chart.is_taken(place, 2)
        && near(place, 1).all(|near| shapes.is_grass(near) && chart.letter(near) == b'.')
}

/// Puts up signs, fences and the shop. Returns the tile where goods lie.
fn furnish(grid: &mut Grid, chart: &Chart) -> Tile {
    let grass = picture("grass-1");
    let on_grass = |name: &str| over(&picture(name), &grass);
    let sign = grid.low(on_grass("sign"));
    let fence = on_grass("fence");
    // The last post has no rail behind it.
    const POST: i32 = 9;
    let post = art::paint(TILE_SIZE as usize, TILE_SIZE as usize, |x, y| {
        let image = if x < POST { &fence } else { &grass };
        image.row(y as usize)[x as usize]
    });
    let [fence, post] = [fence, post].map(|image| grid.low(image));
    // Nobody walks over the goods.
    let counter = grid.low(grass.clone());
    let wide = grid.size.0;
    let mut put =
        |(column, row): TilePlace, tile: Tile| grid.tiles[(row * wide + column) as usize] = tile;
    for (place, _) in chart.signs {
        put(*place, sign);
    }
    for &((left, row), long) in chart.fences {
        for column in left..left + long {
            put((column, row), fence);
        }
        put((left + long, row), post);
    }
    for offer in chart.shop.offers {
        put(offer.place, counter);
    }
    counter
}

/// Puts foes into the wild.
fn settle(grid: &mut Grid, chart: &Chart) {
    /// Of a hundred letters that have room for someone.
    const LIVED_IN: u64 = 34;
    const HUNDRED: u64 = 100;
    /// A row of chances that nothing else uses, and how many of its lowest bits
    /// say whether someone is there.
    const ROW: (i64, i64) = (5_000, 9_000);
    const USED: u32 = 7;
    const FROM_HOUSES: i64 = 5;
    let Wild {
        cast,
        at,
        not_near: (home, far),
    } = chart.wild;
    let cells = (chart.map[0].len() as i64, chart.map.len() as i64);
    for (across, down) in places_in((0, 0), cells) {
        let chance = scatter(across + ROW.0, down + ROW.1);
        let place = (across * CELL.0 + 2, down * CELL.1 + 2);
        let wild = matches!(chart.letter(place), b'.' | b'f');
        let away = (place.0 - home.0).abs().max((place.1 - home.1).abs());
        let is_open = |place| grid.look(grid.tile(place)).ground == Ground::Open;
        if !wild
            || chance % HUNDRED >= LIVED_IN
            || away < far
            || chart.is_taken(place, FROM_HOUSES)
            || !near(place, 1).all(is_open)
        {
            continue;
        }
        let letters = at(place);
        let letter = letters[((chance >> USED) % letters.len() as u64) as usize];
        if let Some(kind) = cast.named(letter) {
            grid.live_at(kind, (place.0 * TILE_SIZE, place.1 * TILE_SIZE), true);
        }
    }
}
