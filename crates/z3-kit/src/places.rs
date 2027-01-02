//! Places on an endless land that someone built: villages, shops, ruins, and
//! the ways into what is below.
//!
//! An endless land is divided into [plots](Plot), and each has room for one
//! place. A quest says in its [`Sites`] what there may be and how much of it;
//! where everything stands comes from the seed. Who is at home there, sells or
//! hides something is part of the place. [`Wilds`] puts
//! it on the ground, and [`run`] lets the hero do something with it.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::Arc;

use z3_engine::drawing::artwork::Image;
use z3_engine::game::Game;
use z3_engine::game_state::GameState;
use z3_engine::overworld::land::{Ground, Tile, TilePlace};

use crate::architect::Recipe;
use crate::art::Color;
use crate::blocks::{Block, BlockTiles};
use crate::caves::Cave;
use crate::dice::Dice;
use crate::dungeon::{Customs, Treasure, Works, build};
use crate::folk;
use crate::gear::Gear;
use crate::meadow::{near, places_in};
use crate::sheet::{picture, pictures};
use crate::shop::{self, Goods, Offer, Shop};
use crate::soils::dyed;
use crate::sounds;
use crate::stage::{self, facts};
use crate::terrain::{Looks, Piece, over};
use crate::wilds::Wilds;
use crate::worlds::Plot;

/// What is built on an endless land.
#[derive(Clone, Copy, Debug)]
pub struct Sites {
    /// How many tiles a plot has across and down. Each has room for one site.
    pub apart: i64,
    pub all: &'static [Site],
    /// The number of the one that the hero begins in the middle of, if any.
    pub first: Option<usize>,
}

/// A land without anything built.
pub const NO_SITES: Sites = Sites {
    apart: 1,
    all: &[],
    first: None,
};

/// A kind of place. No two of it are the same.
#[derive(Clone, Copy, Debug)]
pub struct Site {
    /// Each is called one of these.
    pub names: &'static [&'static str],
    /// Who comes here hears this, and reads the name.
    pub song: Option<u64>,
    /// The names of the biomes that it is in.
    pub biomes: &'static [&'static str],
    /// How often it is chosen, among all those that fit.
    pub often: i64,
    /// How many tiles from the start it is at least.
    pub from: u64,
    /// How many tiles it has across and down.
    pub size: (i64, i64),
    /// The ground in its middle is bare so far to all sides.
    pub square: i64,
    pub buildings: &'static [Building],
    pub walls: Option<Walls>,
    pub folk: &'static [Folk],
    /// Who sells something here, by their place in the cast.
    pub seller: Option<u8>,
    /// What they sell. Where it lies, and the number of a heart, are
    /// left to the place.
    pub wares: &'static [Offer],
    /// What is in its chests: each has one of these.
    pub chests: &'static [&'static [Treasure]],
    pub sign: Option<Sign>,
    /// What is behind the door of the building that has a way in.
    pub under: Option<Under>,
}

/// A site with nothing in it. Each of a quest's changes some of it.
pub const EMPTY: Site = Site {
    names: &[""],
    song: None,
    biomes: &[],
    often: 1,
    from: 0,
    size: (1, 1),
    square: 0,
    buildings: &[],
    walls: None,
    folk: &[],
    seller: None,
    wares: &[],
    chests: &[],
    sign: None,
    under: None,
};

/// Something that stands there.
#[derive(Clone, Copy, Debug)]
pub struct Building {
    /// The name of its picture.
    pub picture: &'static str,
    /// A letter for each of its tiles: `#` is in the way, and `v` leads below.
    pub plan: &'static [&'static str],
    /// A color laid over the picture.
    pub color: Option<Color>,
    /// The fewest and the most of it.
    pub count: [i64; 2],
    /// Whether a path leads to it.
    pub path: bool,
    /// Whether it stands above the middle, and not just somewhere.
    pub central: bool,
    /// How far its windows light up the night, in dots.
    pub light: i64,
}

/// What is left of some rooms.
#[derive(Clone, Copy, Debug)]
pub struct Walls {
    pub block: Block,
    /// The fewest and the most rooms, and tiles of each across and down.
    pub rooms: [i64; 2],
    pub columns: [i64; 2],
    pub rows: [i64; 2],
    /// So many of 100 tiles of the walls still stand.
    pub standing: i64,
}

/// Who is there.
#[derive(Clone, Copy, Debug)]
pub struct Folk {
    /// Each is one of these, by their places in the cast.
    pub kinds: &'static [u8],
    pub count: [i64; 2],
    /// Whether another one is there after they were beaten.
    pub returns: bool,
}

/// What a sign says.
#[derive(Clone, Copy, Debug)]
pub enum Sign {
    Says(u16),
    /// Where the closest place with something below it is that the hero has not
    /// been to: in the north, the northeast, and so on around.
    Points([u16; WINDS]),
}

/// The directions that a sign knows.
pub const WINDS: usize = 8;

/// What is below some site, by how far that is from the start.
#[derive(Clone, Copy, Debug)]
pub enum Under {
    Cave(&'static [Deep<Cave>]),
    Dungeon(&'static [Deep<Recipe>]),
}

/// From so many tiles on, it is one of these.
#[derive(Clone, Copy, Debug)]
pub struct Deep<T: 'static> {
    pub from: u64,
    pub all: &'static [T],
}

impl<T> Deep<T> {
    /// One of what is so far away.
    fn choose(deeps: &'static [Self], far: u64, dice: &mut Dice) -> Option<&'static T> {
        let deep = deeps.iter().rev().find(|deep| deep.from <= far);
        dice.pick(deep.or_else(|| deeps.first())?.all)
    }
}

/// The numbers that a place keeps.
mod fact {
    use crate::worlds::Plot;

    /// They are after those of the dungeons below.
    const PLACES: u64 = 1 << 51;
    const PLACE: u64 = 1 << 3;
    const SOLD: u64 = 0;
    const BEEN_BELOW: u64 = 1;

    /// Whether its heart was sold.
    pub const fn sold(plot: Plot) -> u64 {
        PLACES + plot.code() * PLACE + SOLD
    }

    /// Whether the hero was in what is below.
    pub const fn been_below(plot: Plot) -> u64 {
        PLACES + plot.code() * PLACE + BEEN_BELOW
    }
}

/// The tiles for places in one biome.
#[derive(Debug)]
pub(crate) struct Supplies {
    /// By the numbers of a site and of its building.
    pieces: BTreeMap<(usize, usize), Piece>,
    chest: Tile,
    open_chest: Tile,
    sign: Tile,
    /// Where goods lie, and where some did.
    counter: Tile,
    bare: Tile,
}

impl Supplies {
    pub(crate) fn new(looks: &mut Looks, sites: &Sites, biome: &str, ground: &Image) -> Self {
        let mut pieces = BTreeMap::new();
        for (number, site) in sites.all.iter().enumerate() {
            if !site.biomes.contains(&biome) {
                continue;
            }
            for (own, building) in site.buildings.iter().enumerate() {
                let images = pictures_of(building);
                let piece = looks.piece_of(building.picture, &images, ground, building.plan);
                pieces.insert((number, own), piece);
            }
        }
        let chests = pictures("chest");
        let mut still = |name: &str, solid: bool, image| {
            let ground = if solid { Ground::Wall } else { Ground::Open };
            let tile = looks.still(ground, image);
            looks.call(&format!("{name} in {biome}"), tile)
        };
        let plain = || over(&Arc::new(ground.clone()), ground);
        Self {
            pieces,
            chest: still("chest", true, over(&chests[0], ground)),
            open_chest: still("open chest", true, over(&chests[1], ground)),
            sign: still("sign", true, over(&picture("sign"), ground)),
            counter: still("counter", true, plain()),
            bare: still("bare counter", false, plain()),
        }
    }

    /// Ground with nothing on it.
    pub(crate) const fn bare(&self) -> Tile {
        self.bare
    }

    /// What stops walkers but not what flies.
    pub(crate) fn low(&self) -> impl Iterator<Item = Tile> + use<> {
        let all = [self.chest, self.open_chest, self.sign, self.counter];
        all.into_iter()
    }
}

fn pictures_of(building: &Building) -> Vec<Arc<Image>> {
    let mut images = pictures(building.picture);
    if images.is_empty() {
        images.push(picture(building.picture));
    }
    match building.color {
        Some(color) => images.iter().map(|image| dyed(image, color)).collect(),
        None => images,
    }
}

/// Saved games know walls by the names of their blocks, so each is made once.
pub(crate) fn walls_of(looks: &mut Looks, sites: &Sites) -> BTreeMap<&'static str, BlockTiles> {
    let blocks = sites.all.iter().filter_map(|site| site.walls);
    let blocks: BTreeMap<_, _> = blocks
        .map(|walls| (walls.block.name, walls.block))
        .collect();
    let tiles = blocks.into_iter();
    tiles
        .map(|(name, block)| (name, block.tiles(looks)))
        .collect()
}

/// A place as it is on the land.
#[derive(Debug)]
pub struct Place {
    pub site: &'static Site,
    pub plot: Plot,
    pub name: &'static str,
    /// Its corner and its middle.
    pub corner: TilePlace,
    pub middle: TilePlace,
    tiles: BTreeMap<TilePlace, Tile>,
    /// Nothing grows here.
    clear: BTreeSet<TilePlace>,
    /// Corners of tiles where the ground is bare.
    bare: BTreeSet<TilePlace>,
    folk: Vec<(TilePlace, u8, bool)>,
    offers: Vec<Offer>,
    lights: Vec<(TilePlace, i64)>,
    chests: Vec<(TilePlace, Treasure)>,
    signs: Vec<TilePlace>,
    /// What leads below, and where the hero comes out again.
    doors: Vec<TilePlace>,
    outside: TilePlace,
}

impl Place {
    /// Whether a tile, or a corner of one, belongs to it.
    #[must_use]
    pub const fn has(&self, (column, row): TilePlace) -> bool {
        let (across, down) = (column - self.corner.0, row - self.corner.1);
        0 <= across && across < self.site.size.0 && 0 <= down && down < self.site.size.1
    }

    /// What was built on a tile.
    #[must_use]
    pub fn tile(&self, place: TilePlace) -> Option<Tile> {
        self.tiles.get(&place).copied()
    }

    #[must_use]
    pub fn is_clear(&self, place: TilePlace) -> bool {
        self.clear.contains(&place)
    }

    /// Whether the ground is bare at a corner of a tile.
    #[must_use]
    pub fn is_bare(&self, corner: TilePlace) -> bool {
        self.bare.contains(&corner)
    }

    /// What lights up the night there, and how far.
    pub(crate) fn lights(&self) -> &[(TilePlace, i64)] {
        &self.lights
    }

    /// Whether someone sells something there.
    #[must_use]
    pub const fn sells(&self) -> bool {
        self.site.seller.is_some()
    }

    /// Who is there, and whether they return.
    #[must_use]
    pub fn folk(&self) -> &[(TilePlace, u8, bool)] {
        &self.folk
    }

    /// Whether a tile leads to what is below.
    #[must_use]
    pub fn leads_down(&self, place: TilePlace) -> bool {
        self.doors.contains(&place)
    }

    /// What the hero goes through to get below.
    #[must_use]
    pub fn door(&self) -> Option<TilePlace> {
        self.doors.first().copied()
    }

    /// Where the hero comes out of what is below, if something is.
    #[must_use]
    pub fn outside(&self) -> Option<TilePlace> {
        (self.site.under.is_some() && !self.doors.is_empty()).then_some(self.outside)
    }

    /// What is below, so many tiles from the start.
    #[must_use]
    pub fn dig(&self, far: u64, seed: u64, customs: Customs) -> Option<Works> {
        let mut dice = Dice::new(seed);
        let plan = match self.site.under? {
            Under::Cave(deeps) => Deep::choose(deeps, far, &mut dice)?.dig(self.name, seed),
            Under::Dungeon(deeps) => {
                let recipe = Deep::choose(deeps, far, &mut dice)?;
                let name = self.name;
                Recipe {
                    name,
                    seed,
                    ..*recipe
                }
                .draw()
            }
        };
        Some(build(plan, customs))
    }
}

/// A place that is being laid out.
struct Yard<'a> {
    place: Place,
    supplies: &'a Supplies,
    dice: Dice,
    /// What something already stands on, or close to.
    taken: BTreeSet<TilePlace>,
}

/// Lays out a site. None if not everything fits.
pub(crate) fn lay_out(
    (number, site): (usize, &'static Site),
    (plot, corner): (Plot, TilePlace),
    supplies: &Supplies,
    walls: &BTreeMap<&'static str, BlockTiles>,
    mut dice: Dice,
) -> Option<Place> {
    let middle = (corner.0 + site.size.0 / 2, corner.1 + site.size.1 / 2);
    let place = Place {
        site,
        plot,
        name: dice.pick(site.names)?,
        corner,
        middle,
        tiles: BTreeMap::new(),
        clear: BTreeSet::new(),
        bare: BTreeSet::new(),
        folk: Vec::new(),
        offers: Vec::new(),
        lights: Vec::new(),
        chests: Vec::new(),
        signs: Vec::new(),
        doors: Vec::new(),
        outside: middle,
    };
    let mut yard = Yard {
        place,
        supplies,
        dice,
        taken: BTreeSet::new(),
    };
    if site.square > 0 {
        for tile in near(middle, site.square) {
            yard.pave(tile);
            yard.taken.insert(tile);
        }
    }
    let mut fronts = Vec::new();
    for (own, building) in site.buildings.iter().enumerate() {
        fronts.extend(yard.raise(building, supplies.pieces[&(number, own)])?);
    }
    let rooms = match site.walls {
        Some(own) => yard.wall(&own, &walls[own.block.name])?,
        None => Vec::new(),
    };
    for front in fronts {
        yard.lead_to(front)?;
    }
    yard.sell()?;
    yard.hide(&rooms)?;
    if site.sign.is_some() {
        let sign = yard.beside_the_square()?;
        yard.place.signs.push(sign);
        yard.put(sign, supplies.sign);
    }
    for folk in site.folk {
        let [fewest, most] = folk.count;
        for _ in 0..yard.dice.between(fewest, most) {
            let kind = *yard.dice.pick(folk.kinds)?;
            let spot = yard.free((1, 1), 0)?;
            yard.take(spot, (1, 1), 1);
            yard.place.folk.push((spot, kind, folk.returns));
        }
    }
    Some(yard.place)
}

impl Yard<'_> {
    fn put(&mut self, place: TilePlace, tile: Tile) {
        self.place.tiles.insert(place, tile);
        self.take(place, (1, 1), 0);
    }

    /// Nothing else is to be on some tiles, and so far around them.
    fn take(&mut self, (left, top): TilePlace, size: (i64, i64), margin: i64) {
        let corner = (left - margin, top - margin);
        for place in places_in(corner, (size.0 + 2 * margin, size.1 + 2 * margin)) {
            self.taken.insert(place);
            self.place.clear.insert(place);
        }
    }

    /// Makes the ground of a tile bare.
    fn pave(&mut self, (column, row): TilePlace) {
        self.place.clear.insert((column, row));
        self.place.bare.extend(places_in((column, row), (2, 2)));
    }

    /// Somewhere that a rectangle fits, with so much room around it.
    fn free(&mut self, size: (i64, i64), margin: i64) -> Option<TilePlace> {
        const TRIES: usize = 60;
        let (corner, whole) = (self.place.corner, self.place.site.size);
        // The ground at the very edge belongs to what is around.
        let edge = margin + 1;
        let most = (whole.0 - size.0 - edge, whole.1 - size.1 - edge);
        if most.0 < edge || most.1 < edge {
            return None;
        }
        (0..TRIES).find_map(|_| {
            let across = self.dice.between(edge, most.0);
            let spot = (
                corner.0 + across,
                corner.1 + self.dice.between(edge, most.1),
            );
            self.is_free(spot, size, margin).then_some(spot)
        })
    }

    fn is_free(&self, (left, top): TilePlace, size: (i64, i64), margin: i64) -> bool {
        let corner = (left - margin, top - margin);
        let mut all = places_in(corner, (size.0 + 2 * margin, size.1 + 2 * margin));
        all.all(|place| !self.taken.contains(&place))
    }

    /// Puts up a building as often as it should be, and returns where the paths
    /// to them end.
    fn raise(&mut self, building: &Building, piece: Piece) -> Option<Vec<TilePlace>> {
        /// Room below it, for whoever comes out.
        const YARD: i64 = 2;
        let mut fronts = Vec::new();
        let [fewest, most] = building.count;
        for number in 0..self.dice.between(fewest, most) {
            let size = (piece.columns, piece.rows + YARD);
            let spot = if building.central {
                let (middle, square) = (self.place.middle, self.place.site.square);
                Some((middle.0 - piece.columns / 2, middle.1 - square - piece.rows))
            } else {
                self.free(size, 1)
            };
            let Some((left, top)) = spot else {
                if number < fewest {
                    return None;
                }
                break;
            };
            self.take((left, top), (piece.columns, piece.rows), 1);
            self.take((left, top), size, 0);
            let mut doors = Vec::new();
            for (row, line) in (0..).zip(building.plan) {
                for (column, letter) in (0..).zip(line.bytes()) {
                    let place = (left + column, top + row);
                    let tile = piece.tile((column, row))?;
                    self.place.tiles.insert(place, tile);
                    if letter == b'v' {
                        doors.push(place);
                    }
                }
            }
            let door = doors
                .first()
                .map_or(left + (piece.columns - 1) / 2, |door| door.0);
            let front = (door, top + piece.rows);
            if !doors.is_empty() {
                self.place.doors = doors;
                self.place.outside = front;
            }
            if building.path {
                fronts.push(front);
            }
            if building.light > 0 {
                self.place
                    .lights
                    .push(((front.0, front.1 - 1), building.light));
            }
        }
        Some(fronts)
    }

    /// What is left of the walls of some rooms. Returns what is inside.
    fn wall(&mut self, walls: &Walls, tiles: &BlockTiles) -> Option<Vec<TilePlace>> {
        const PERCENT: i64 = 100;
        let mut standing = BTreeSet::new();
        let mut inside = Vec::new();
        let [fewest, most] = walls.rooms;
        for number in 0..self.dice.between(fewest, most) {
            let between = |dice: &mut Dice, [least, most]: [i64; 2]| dice.between(least, most);
            let size = (
                between(&mut self.dice, walls.columns),
                between(&mut self.dice, walls.rows),
            );
            let Some((left, top)) = self.free(size, 0) else {
                if number < fewest {
                    return None;
                }
                break;
            };
            self.take((left, top), size, 1);
            let (right, bottom) = (left + size.0 - 1, top + size.1 - 1);
            let middle = i64::midpoint(left, right);
            for place in places_in((left, top), size) {
                let (column, row) = place;
                let is_wall = column == left || column == right || row == top || row == bottom;
                // There was a door.
                let is_door = row == bottom && (column == middle || column == middle + 1);
                if !is_wall {
                    inside.push(place);
                } else if !is_door && self.dice.comes_true(walls.standing, PERCENT) {
                    standing.insert(place);
                }
            }
        }
        for &place in &standing {
            let tile = tiles.tile(place, |beside| standing.contains(&beside));
            self.place.tiles.insert(place, tile);
        }
        Some(inside)
    }

    /// A path from a building to the middle, around everything that stands.
    fn lead_to(&mut self, front: TilePlace) -> Option<()> {
        const WAYS: [TilePlace; 4] = [(0, 1), (1, 0), (-1, 0), (0, -1)];
        let middle = self.place.middle;
        let mut before = BTreeMap::from([(front, front)]);
        let mut waiting = VecDeque::from([front]);
        while let Some(here) = waiting.pop_front() {
            if here == middle {
                break;
            }
            for (across, down) in WAYS {
                let next = (here.0 + across, here.1 + down);
                // A path is two tiles wide, and keeps away from walls.
                let is_open = self.place.has((next.0 + 2, next.1 + 1))
                    && self.place.has((next.0 - 1, next.1 - 1))
                    && !self.place.tiles.contains_key(&next)
                    && !self.place.tiles.contains_key(&(next.0 + 1, next.1));
                if is_open && !before.contains_key(&next) {
                    before.insert(next, here);
                    waiting.push_back(next);
                }
            }
        }
        let mut here = *before.get_key_value(&middle)?.0;
        while here != front {
            self.pave_path(here);
            here = before[&here];
        }
        self.pave_path(front);
        Some(())
    }

    fn pave_path(&mut self, (column, row): TilePlace) {
        for place in [(column, row), (column + 1, row)] {
            self.pave(place);
            self.taken.insert(place);
        }
    }

    /// Lays out the goods in a row, and whoever sells them stands behind it.
    fn sell(&mut self) -> Option<()> {
        /// Rows for the seller, the goods and the hero.
        const ROWS: i64 = 4;
        /// Columns from one to the next.
        const APART: i64 = 2;
        let wares = self.place.site.wares;
        if wares.is_empty() {
            return Some(());
        }
        let size = (wares.len() as i64 * APART + 1, ROWS);
        let (left, top) = self.free(size, 0)?;
        self.take((left, top), size, 0);
        if let Some(seller) = self.place.site.seller {
            let behind = (left + size.0 / 2, top);
            self.place.folk.push((behind, seller, true));
        }
        for (number, ware) in (0..).zip(wares) {
            let place = (left + number * APART + 1, top + 2);
            self.place.tiles.insert(place, self.supplies.counter);
            let goods = match ware.goods {
                Goods::Heart(_) => Goods::Heart(fact::sold(self.place.plot)),
                other => other,
            };
            self.place.offers.push(Offer {
                goods,
                place,
                ..*ware
            });
        }
        Some(())
    }

    /// Chests stand in the ruins of rooms, or just somewhere.
    fn hide(&mut self, rooms: &[TilePlace]) -> Option<()> {
        let mut rooms = rooms.to_vec();
        self.dice.shuffle(&mut rooms);
        for treasures in self.place.site.chests {
            let spot = match rooms.pop() {
                Some(spot) => spot,
                None => self.free((1, 1), 1)?,
            };
            rooms.retain(|other| other.0.abs_diff(spot.0).max(other.1.abs_diff(spot.1)) > 1);
            let treasure = *self.dice.pick(treasures)?;
            self.place.chests.push((spot, treasure));
            self.put(spot, self.supplies.chest);
            self.take(spot, (1, 1), 1);
        }
        Some(())
    }

    /// A free tile as close to the middle as there is.
    fn beside_the_square(&self) -> Option<TilePlace> {
        let (middle, size) = (self.place.middle, self.place.site.size);
        let all = (1..size.0.min(size.1) / 2 - 1).flat_map(|reach| near(middle, reach));
        let mut free = all.filter(|place| !self.taken.contains(place));
        free.next()
    }
}

/// What the hero finds and buys in a quest's places.
#[derive(Clone, Copy, Debug)]
pub struct Trade {
    pub gear: &'static Gear,
    pub words: shop::Words,
    /// Gives the hero what was in a chest. Returns the message to show.
    pub give: fn(&mut GameState, Treasure) -> u16,
}

/// Lets the hero read, buy and open what is in the places around them.
pub fn run(game: &mut Game<'_>, wilds: &Wilds, trade: &Trade) {
    /// Goods are seen from so far.
    const SEEN: i64 = 16;
    let here = stage::hero_tile(game.memory());
    for place in wilds.places_around(here, SEEN) {
        let supplies = wilds.supplies_of(&place);
        let Some(supplies) = supplies else {
            continue;
        };
        let shop = Shop {
            gear: trade.gear,
            offers: &place.offers,
            words: trade.words,
        };
        let said = shop.run(game, [supplies.counter, supplies.bare])
            || read(game, wilds, &place)
            || open(game, &place, supplies, trade);
        if said {
            return;
        }
    }
}

fn read(game: &mut Game<'_>, wilds: &Wilds, place: &Place) -> bool {
    let Some(sign) = place.site.sign else {
        return false;
    };
    let ahead = stage::tile_ahead(game.memory());
    let is_near = ahead.is_some_and(|ahead| place.signs.contains(&ahead));
    if !is_near || !stage::presses(game.memory(), stage::TALK) {
        return false;
    }
    let message = match sign {
        Sign::Says(message) => message,
        Sign::Points(winds) => points(game.memory(), wilds, place.middle, winds),
    };
    let signs: Vec<_> = place.signs.iter().map(|sign| (*sign, message)).collect();
    folk::read_signs(game, &signs)
}

/// Which of the messages says where the closest place is that the hero was not
/// below yet.
#[must_use]
pub fn points(state: &GameState, wilds: &Wilds, from: TilePlace, winds: [u16; WINDS]) -> u16 {
    let unknown = |place: &Place| !state.flag(fact::been_below(place.plot));
    let goal = wilds.nearest_below(from, unknown);
    let goal = goal.and_then(|place| place.outside());
    winds[wind(from, goal.unwrap_or(from))]
}

/// Notes that the hero was below a plot.
pub fn note_visit(state: &mut GameState, plot: Plot) {
    state.set_flag(fact::been_below(plot), true);
}

/// Whether the hero was below a plot.
#[must_use]
pub fn was_below(state: &GameState, plot: Plot) -> bool {
    state.flag(fact::been_below(plot))
}

/// The number of the direction from one place to another: 0 is north, and then
/// on clockwise.
fn wind(from: TilePlace, to: TilePlace) -> usize {
    let (east, south) = ((to.0 - from.0) as f64, (to.1 - from.1) as f64);
    let turn = east.atan2(-south) / std::f64::consts::TAU;
    (turn * WINDS as f64).round().rem_euclid(WINDS as f64) as usize
}

fn open(game: &mut Game<'_>, place: &Place, supplies: &Supplies, trade: &Trade) -> bool {
    let state = game.bytes_mut();
    let ahead = stage::tile_ahead(state);
    let chest = place.chests.iter().find(|(chest, _)| ahead == Some(*chest));
    let Some(&(chest, treasure)) = chest else {
        return false;
    };
    let is_closed = state.land_tile(chest) == Some(supplies.chest);
    let Some(land) = state.current_land() else {
        return false;
    };
    if !is_closed || !stage::presses(state, stage::TALK) {
        return false;
    }
    state.set_land_tile(land, chest, supplies.open_chest);
    let said = (trade.give)(state, treasure);
    state.set_flag(facts::SAVE, true);
    stage::play(state, sounds::WON);
    stage::say(game, said);
    true
}

#[cfg(test)]
mod tests {
    use super::wind;

    #[test]
    fn signs_know_all_directions() {
        let around = [
            (0, -9),
            (9, -9),
            (9, 0),
            (9, 9),
            (0, 9),
            (-9, 9),
            (-9, 0),
            (-9, -9),
        ];
        for (number, to) in around.into_iter().enumerate() {
            assert_eq!(wind((5, 5), (5 + to.0, 5 + to.1)), number);
        }
    }
}
