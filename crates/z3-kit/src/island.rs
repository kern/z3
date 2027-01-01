//! An isle in the sea, from a small map of letters: the coast, roads, woods,
//! a village and those who live in the wild.
//!
//! In a [`Chart`] each letter covers [`CELL`] tiles: `~` sea, `T` a tree, `f`
//! woods, `.` meadow, `s` sand and `V` village. The coast winds along the
//! letters, and whatever stands at a fixed place gets dry ground and room.

use z3_engine::game::Game;
use z3_engine::overworld::land::{Ground, Land as _, TILE_SIZE, Tile, TilePlace};
use z3_engine::scenes::QuestScenes;

use crate::art::{self, scatter};
use crate::foes::Foes;
use crate::folk;
use crate::gear::{Field, Fuel};
use crate::grid::Grid;
use crate::meadow::{BED, DRY, Level, Meadow, SHOAL, Water, has_bush, near, places_in, thorns};
use crate::sheet::picture;
use crate::shop::Shop;
use crate::stage::Host;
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

/// Someone of the village.
#[derive(Clone, Copy, Debug)]
pub struct Villager {
    pub kind: u8,
    pub picture: &'static str,
    pub place: TilePlace,
}

/// Who lives in the wild.
#[derive(Clone, Copy, Debug)]
pub struct Wild {
    pub foes: &'static Foes,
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
    pub folk: &'static [Villager],
    pub shop: &'static Shop,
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

/// A soft shape from -1 to 1 that wanders along the coast.
fn sway((column, row): TilePlace, seed: f64) -> f64 {
    let (x, y) = (column as f64, row as f64);
    ((x * 0.31 + y * 0.17 + seed).sin() + (x * 0.13 - y * 0.37 + seed * 2.0).sin()) / 2.0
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
fn around((column, row): TilePlace) -> [TilePlace; 4] {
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
        }) || self.folk.iter().any(|one| within(one.place, (1, 2)))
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
        let (column, row) = place;
        let own = self.letter(place);
        let by_road = own != b'~' && self.road_distance(place) < 5.0;
        if own == b'T' || by_road || self.is_taken(place, 3) {
            return false;
        }
        let moved = (
            column + (sway(place, 1.0) * 2.2) as i64,
            row + (sway(place, 4.0) * 2.2) as i64,
        );
        self.letter(moved) == b'~'
    }

    fn is_bare(&self, place: TilePlace) -> bool {
        let is_road = self.road_distance(place) + sway(place, 9.0) * 0.4 < 1.5;
        let by_trees = || {
            around(place)
                .iter()
                .any(|place| self.letter(*place) == b'T')
        };
        let is_beach = || self.letter(place) == b's' && sway(place, 2.0) > -0.7 && !by_trees();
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
        let (column, row) = place;
        let (across, down) = (column.div_euclid(CELL.0), row.div_euclid(CELL.1));
        let corner = (across * CELL.0, down * CELL.1);
        let chance = scatter(across + 300, down - 700);
        let own = chart.letter(place);
        if own == b'T' {
            return self.tree.tile((column - corner.0, row - corner.1));
        }
        let (piece, corner) = match (own, chance % 100) {
            (b'f', 0..62) => (&self.tree, corner),
            (b'f' | b'.', roll @ 62..84) => (
                &self.small[usize::from(roll >= 78)],
                (corner.0 + 1, corner.1 + 1),
            ),
            (b'.', 84..88) => (&self.small[2], (corner.0, corner.1 + 1)),
            _ => return None,
        };
        let tile = piece.tile((column - corner.0, row - corner.1))?;
        // It needs grass and some room all around.
        let room = places_in(corner, (piece.columns, piece.rows)).all(|place| {
            chart.road_distance(place) > 3.0 && !chart.is_taken(place, 2) && shapes.is_grass(place)
        });
        room.then_some(tile)
    }
}

impl Island {
    #[must_use]
    pub fn new(chart: &'static Chart) -> Self {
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
            tree: piece("big-tree", &["####"; 5]),
            small: vec![
                piece("round-tree", &["##"; 2]),
                piece("stone", &["##"; 2]),
                piece("boulder", &["####"; 3]),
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
            let often = if chart.letter(place) == b'V' { 0 } else { 8 };
            if let Some(tile) = meadow.earth_tile(bare, chance) {
                tile
            } else if let Some(tile) = growth.tile(place, chart, &shapes) {
                tile
            } else if !chart.is_taken(place, 1)
                && chart.road_distance(place) > 1.8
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
        for one in chart.folk {
            let (column, row) = one.place;
            grid.live_at(one.kind, (column * TILE_SIZE, row * TILE_SIZE), true);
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
            grid: &self.grid,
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

    /// Runs one of the village. Returns whether the hero talks to them.
    pub fn run_villager<S: QuestScenes>(
        &self,
        host: &mut Host<'_, S>,
        game: &mut Game<'_>,
        (slot, kind): (usize, u8),
    ) -> bool {
        let one = self.chart.folk.iter().find(|one| one.kind == kind);
        one.is_some_and(|one| folk::stand(host, game, slot, one.picture))
    }
}

fn has_tall(place: TilePlace, chart: &Chart, shapes: &Shapes) -> bool {
    chart.letter(place) == b'.'
        && sway(place, 20.0) > 0.62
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
    let post = art::paint(16, 16, |x, y| {
        let image = if x < 9 { &fence } else { &grass };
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
    let Wild {
        foes,
        at,
        not_near: (home, far),
    } = chart.wild;
    let cells = (chart.map[0].len() as i64, chart.map.len() as i64);
    for (across, down) in places_in((0, 0), cells) {
        let chance = scatter(across + 5_000, down + 9_000);
        let place = (across * CELL.0 + 2, down * CELL.1 + 2);
        let wild = matches!(chart.letter(place), b'.' | b'f');
        let away = (place.0 - home.0).abs().max((place.1 - home.1).abs());
        let is_open = |place| grid.look(grid.tile(place)).ground == Ground::Open;
        if !wild
            || chance % 100 >= LIVED_IN
            || away < far
            || chart.is_taken(place, 5)
            || !near(place, 1).all(is_open)
        {
            continue;
        }
        let letters = at(place);
        let letter = letters[(chance / 128 % letters.len() as u64) as usize];
        if let Some(kind) = foes.named(letter) {
            grid.live_at(kind, (place.0 * TILE_SIZE, place.1 * TILE_SIZE), true);
        }
    }
}
