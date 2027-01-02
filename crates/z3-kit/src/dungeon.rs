//! Dungeons of rooms: what they are built from, and how their doors, chests,
//! braziers and plates work.
//!
//! A [`Dungeon`] is rooms as plans of letters, and the links between them. Most
//! are drawn by an [architect](crate::architect). [`build`] makes a land of it,
//! whose number is one more than the dungeon's; the land with number 0 is left
//! to the outdoors. [`run`] does the rest each turn. What happened to a tile is seen on the tile itself.
//!
//! In a plan `.` is floor, `#` wall, ` ` a pit, `~` water, `P` a pillar that
//! reaches into the tile below, `B` a cold brazier, `L` one that burns, `x` a
//! plate, `C` a chest and `c` one that appears once the room is solved. All
//! other letters are inhabitants.

use std::collections::HashMap;
use std::ops::Range;
use std::sync::{Arc, LazyLock};

use z3_engine::drawing::artwork::Image;
use z3_engine::game::Game;
use z3_engine::game_state::GameState;
use z3_engine::overworld::land::{
    Ground, Land as _, TILE_SIZE, Tile, TileLook, TilePlace, WidePlace,
};

use crate::art;
use crate::cast::Cast;
use crate::grid::Grid;
use crate::masonry::{Lip, Masonry};
use crate::sheet::{picture, pictures};
use crate::sounds;
use crate::stage::{self, TALK, facts, hero_tile, middle_of, presses, tile_ahead, tile_of};
use crate::terrain::over;
use crate::things::{self, What};
use crate::worlds;

/// A quarter of a screenful, more or less. Rooms are one or more of these.
pub const ROOM: (i64, i64) = (14, 10);
/// Walls between two cells are so thick.
pub const WALL: i64 = 4;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Treasure {
    Key,
    GreatKey,
    /// Shows all rooms, and where the ruler is.
    Map,
    /// One of the weapons, by its number.
    Weapon(u8),
    Heart,
    Coins(i64),
    Potion,
}

/// What is in the way between two rooms.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Way {
    Open,
    Locked,
    /// Opens once the room it leads out of is solved.
    Shutter,
    /// Needs the great key.
    Great,
    /// A wall that a blow can break.
    Cracked,
}

/// Column and row of one of the cells that rooms are made of.
pub type Cell = (i64, i64);

/// What a room is for.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Role {
    #[default]
    Common,
    Entrance,
    /// Someone strong guards the dungeon's weapon.
    Captain,
    Ruler,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Room {
    /// The room goes on across the walls between its cells.
    pub cells: Vec<Cell>,
    pub role: Role,
    pub holds: Option<Treasure>,
    /// Dark until its braziers burn.
    pub dark: bool,
    /// The ways close behind the hero while someone is left here.
    pub traps: bool,
    /// The letters of all tiles in the room's [bounds](Self::bounds), row by
    /// row. Where that is not the room, there is wall.
    pub plan: Vec<u8>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Link {
    /// The numbers of two rooms.
    pub from: usize,
    pub to: usize,
    pub way: Way,
    /// The neighbouring cells of both where the way is.
    pub cells: [Cell; 2],
    /// How many tiles from the left or upper end of their border.
    pub along: i64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Dungeon {
    pub name: &'static str,
    /// What the names of its pictures begin with.
    pub prefix: &'static str,
    /// How many cells there are across and down.
    pub size: (i64, i64),
    /// The cell above the way in, and how many tiles from its left that is.
    pub entrance: (Cell, i64),
    pub rooms: Vec<Room>,
    pub links: Vec<Link>,
}

/// The numbers that a dungeon keeps. Small ones are left to the quest.
pub mod fact {
    const DUNGEON: u64 = 1000;
    const KEYS: u64 = 100;
    const GREAT_KEY: u64 = 101;
    const FELL: u64 = 102;
    const MAP: u64 = 103;
    const EDITION: u64 = 104;
    const SEEN: u64 = 200;
    /// Dungeons of an endless land keep theirs from here on, one after the other.
    const ENDLESS: u64 = 1 << 50;

    /// The first number of a dungeon. A game has one world, so those of an
    /// endless land need not say which.
    const fn first(dungeon: usize) -> u64 {
        let land = super::land_of(dungeon);
        match crate::worlds::plot_of(land) {
            Some(plot) => ENDLESS + plot.code() * DUNGEON,
            None => land * DUNGEON,
        }
    }

    /// Whether a link's door was opened.
    #[must_use]
    pub const fn door(dungeon: usize, link: usize) -> u64 {
        first(dungeon) + link as u64
    }
    #[must_use]
    pub const fn keys(dungeon: usize) -> u64 {
        first(dungeon) + KEYS
    }
    #[must_use]
    pub const fn great_key(dungeon: usize) -> u64 {
        first(dungeon) + GREAT_KEY
    }
    /// Whether the ruler of a dungeon fell.
    #[must_use]
    pub const fn fell(dungeon: usize) -> u64 {
        first(dungeon) + FELL
    }
    /// Whether the hero found the map.
    #[must_use]
    pub const fn map(dungeon: usize) -> u64 {
        first(dungeon) + MAP
    }
    /// Which [plan](super::Dungeon::edition) all of this is about.
    #[must_use]
    pub const fn edition(dungeon: usize) -> u64 {
        first(dungeon) + EDITION
    }
    /// Whether the hero was in a room.
    #[must_use]
    pub const fn seen(dungeon: usize, room: usize) -> u64 {
        first(dungeon) + SEEN + room as u64
    }
    /// All that depends on the plan, besides its edition.
    pub(super) fn of_plan(dungeon: usize) -> impl Iterator<Item = u64> {
        let first = first(dungeon);
        let all = (0..DUNGEON).map(move |fact| first + fact);
        all.filter(move |&fact| fact != fell(dungeon) && fact != edition(dungeon))
    }
}

const PITCH: (i64, i64) = (ROOM.0 + WALL, ROOM.1 + WALL);

/// The tiles that things turn into.
#[derive(Debug)]
pub struct Tiles {
    pub chest: Tile,
    pub open_chest: Tile,
    pub cold: Tile,
    pub burning: Tile,
    pub plate: Tile,
    pub pressed: Tile,
    pub ice: Tile,
    pub locked: Tile,
    pub great: Tile,
    pub shutter: Tile,
    pub cracked: Tile,
    pub water: Vec<Tile>,
    pub light: Tile,
}

/// What a quest adds to its dungeons.
#[derive(Clone, Copy, Debug)]
pub struct Customs {
    /// The kind of character that a letter of a plan stands for.
    pub kind_of: fn(u8) -> Option<u8>,
    /// Whether a room is only solved once those of a kind are gone.
    pub counts: fn(u8) -> bool,
    /// Gives the hero what was in a chest, unless it is a key. Returns the
    /// message to show.
    pub give: fn(&mut GameState, Treasure) -> u16,
    /// The messages for a small key, a great key and a map.
    pub key_messages: [u16; 3],
}

/// A dungeon as it is played.
#[derive(Debug)]
pub struct Works {
    pub plan: Dungeon,
    /// What is where on the map, row by row.
    pub chart: Vec<Spot>,
    pub grid: Grid,
    pub tiles: Tiles,
    pub customs: Customs,
}

/// All dungeons of a quest. Each is a land of its own.
#[derive(Debug)]
pub enum Dungeons {
    /// The land of dungeon 0 is 1, and so on.
    Listed(&'static [LazyLock<Works>]),
    /// Those [below](crate::worlds::below) an endless land, which are made when
    /// the hero comes there.
    Endless(fn(u64) -> Option<&'static Works>),
}

/// The number of a dungeon's land.
#[must_use]
pub const fn land_of(number: usize) -> u64 {
    number as u64 + 1
}

impl Dungeons {
    /// The dungeon that is a land.
    #[must_use]
    pub fn land(&self, land: u64) -> Option<&'static Works> {
        match self {
            Self::Listed(all) => {
                let number = usize::try_from(land).ok()?.checked_sub(1)?;
                all.get(number).map(|works| &**works)
            }
            Self::Endless(make) => {
                worlds::plot_of(land)?;
                make(land)
            }
        }
    }

    /// The dungeon that the hero is in, and its number.
    #[must_use]
    pub fn current(&self, state: &GameState) -> Option<(usize, &'static Works)> {
        let land = state.current_land()?;
        Some((
            usize::try_from(land).ok()?.checked_sub(1)?,
            self.land(land)?,
        ))
    }

    /// Whether a place is in the same room as the hero. Outdoors all are.
    #[must_use]
    pub fn share_room(&self, state: &GameState, place: TilePlace) -> bool {
        self.current(state).is_none_or(|(_, works)| {
            let own = works.plan.room_at(place);
            let hero = works.plan.room_at(hero_tile(state));
            own.is_some() && own == hero
        })
    }
}

/// The tile at the top left corner of a cell.
#[must_use]
pub const fn corner(at: Cell) -> TilePlace {
    (WALL + at.0 * PITCH.0, WALL + at.1 * PITCH.1)
}

impl Room {
    /// The columns and rows from one end of the room to the other.
    #[must_use]
    pub fn bounds(&self) -> [Range<i64>; 2] {
        let range = |all: Vec<i64>, size: i64| {
            let first = all.iter().min().copied().unwrap_or(0);
            first..all.iter().max().map_or(0, |last| last + size)
        };
        let corners = || self.cells.iter().map(|cell| corner(*cell));
        [
            range(corners().map(|(left, _)| left).collect(), ROOM.0),
            range(corners().map(|(_, top)| top).collect(), ROOM.1),
        ]
    }

    /// Whether a place is in the room, be it floor or not.
    #[must_use]
    pub fn has(&self, (column, row): TilePlace) -> bool {
        let (column, row) = (column - WALL, row - WALL);
        let first = (column.div_euclid(PITCH.0), row.div_euclid(PITCH.1));
        // Between two cells, both have to be this room's.
        let across = i64::from(column.rem_euclid(PITCH.0) >= ROOM.0);
        let down = i64::from(row.rem_euclid(PITCH.1) >= ROOM.1);
        (0..=down).all(|down| {
            (0..=across).all(|across| self.cells.contains(&(first.0 + across, first.1 + down)))
        })
    }

    fn index(&self, (column, row): TilePlace) -> Option<usize> {
        let [columns, rows] = self.bounds();
        let inside = columns.contains(&column) && rows.contains(&row);
        let wide = columns.end - columns.start;
        inside.then(|| ((row - rows.start) * wide + column - columns.start) as usize)
    }

    /// What is at a place. Around the room there is wall.
    #[must_use]
    pub fn letter(&self, place: TilePlace) -> u8 {
        let index = self.index(place);
        index
            .and_then(|index| self.plan.get(index).copied())
            .unwrap_or(b'#')
    }

    pub fn set(&mut self, place: TilePlace, letter: u8) {
        if let Some(index) = self.index(place) {
            self.plan[index] = letter;
        }
    }

    /// Every place in the room, with its letter.
    pub fn places(&self) -> impl Iterator<Item = (TilePlace, u8)> {
        let [columns, rows] = self.bounds();
        let all = rows.flat_map(move |row| columns.clone().map(move |column| (column, row)));
        let all = all.zip(self.plan.iter().copied());
        all.filter(|(place, _)| self.has(*place))
    }

    #[must_use]
    pub fn chest(&self) -> Option<TilePlace> {
        let mut chests = self.places();
        let found = chests.find(|(_, letter)| matches!(letter, b'C' | b'c'));
        found.map(|(place, _)| place)
    }
}

/// What is on one tile of a map.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Spot {
    Rock,
    /// The wall around a room.
    Rim(usize),
    Floor(usize),
    Pit(usize),
    Water(usize),
    /// Some link.
    Way(usize),
}

impl Dungeon {
    /// The number of the room that a place is in.
    #[must_use]
    pub fn room_at(&self, place: TilePlace) -> Option<usize> {
        self.rooms.iter().position(|room| room.has(place))
    }

    /// Where the hero comes in, and what the hero leaves through.
    #[must_use]
    pub const fn doorway(&self) -> TilePlace {
        let (left, top) = corner(self.entrance.0);
        (left + self.entrance.1, top + ROOM.1)
    }

    /// How many tiles the dungeon has across and down.
    #[must_use]
    pub const fn tiles(&self) -> (i64, i64) {
        (WALL + self.size.0 * PITCH.0, WALL + self.size.1 * PITCH.1)
    }

    /// How many tiles there are across and down, and the letter of each.
    #[must_use]
    pub fn letters(&self) -> ((i64, i64), Vec<u8>) {
        let size = self.tiles();
        let mut letters = vec![b'#'; (size.0 * size.1) as usize];
        let mut set = |(column, row): TilePlace, letter: u8| {
            letters[(row * size.0 + column) as usize] = letter;
        };
        for (place, letter) in self.rooms.iter().flat_map(Room::places) {
            set(place, letter);
        }
        for place in self.links.iter().flat_map(Link::tiles) {
            set(place, b'.');
        }
        let (column, row) = self.doorway();
        for down in 0..WALL {
            set((column, row + down), b'.');
            set((column + 1, row + down), b'.');
        }
        (size, letters)
    }

    fn chart(&self) -> Vec<Spot> {
        let size = self.tiles();
        let mut chart = vec![Spot::Rock; (size.0 * size.1) as usize];
        let at = |(column, row): TilePlace| (row * size.0 + column) as usize;
        for (number, room) in self.rooms.iter().enumerate() {
            for (place, letter) in room.places() {
                chart[at(place)] = match letter {
                    b'#' => continue,
                    b' ' => Spot::Pit(number),
                    b'~' => Spot::Water(number),
                    _ => Spot::Floor(number),
                };
            }
            let inside = room.places().filter(|(_, letter)| *letter != b'#');
            for ((column, row), _) in inside {
                for near in (-1..=1).flat_map(|x| (-1..=1).map(move |y| (column + x, row + y))) {
                    let spot = &mut chart[at(near)];
                    if *spot == Spot::Rock {
                        *spot = Spot::Rim(number);
                    }
                }
            }
        }
        for (number, link) in self.links.iter().enumerate() {
            for place in link.tiles() {
                chart[at(place)] = Spot::Way(number);
            }
        }
        chart
    }

    /// A number that is another for every other plan. Where doors and chests
    /// are in a saved game depends on it.
    #[must_use]
    pub fn edition(&self) -> i64 {
        let links = self.links.iter().flat_map(|link| {
            let [from, to] = [link.from, link.to].map(|room| room as u8);
            [from, to, link.way as u8, link.along as u8]
        });
        let bytes = self.letters().1.into_iter().chain(links);
        // FNV-1a, which stays the same from one build to the next.
        let hash = bytes.fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3)
        });
        // 0 says that nothing was saved.
        (hash >> 2) as i64 + 1
    }
}

impl Link {
    /// The tiles between the rooms: across first or down first, so that those
    /// of a door come one after the other.
    #[must_use]
    pub fn tiles(&self) -> Vec<TilePlace> {
        let [from, to] = self.cells;
        let upright = from.0 == to.0;
        let (left, top) = corner((from.0.max(to.0), from.1.max(to.1)));
        let part = |away: i64, side: i64| {
            if upright {
                (left + self.along + side, top - WALL + away)
            } else {
                (left - WALL + away, top + self.along + side)
            }
        };
        (0..WALL)
            .flat_map(|away| (0..2).map(move |side| (away, side)))
            .map(|(away, side)| part(away, side))
            .collect()
    }

    /// The tiles that the door is on.
    #[must_use]
    pub fn door(&self) -> Vec<TilePlace> {
        let tiles = self.tiles();
        if self.way == Way::Cracked {
            tiles
        } else {
            tiles[2..4].to_vec()
        }
    }
}

/// The letters of a plan that are not for who lives there.
const OWN_LETTERS: &[u8] = b".# ~PBLxCc";

/// Lays out the tiles of a plan.
///
/// # Panics
/// Panics if someone has a letter that means something else in a plan.
#[must_use]
pub fn build(plan: Dungeon, customs: Customs) -> Works {
    for &letter in OWN_LETTERS {
        let is_free = (customs.kind_of)(letter).is_none();
        assert!(is_free, "{:?} is not for the cast", char::from(letter));
    }
    let (size, letters) = plan.letters();
    let at = |(column, row): TilePlace| {
        // The way out goes on below the map.
        let row = row.min(size.1 - 1);
        let inside = (0..size.0).contains(&column) && (0..size.1).contains(&row);
        if inside {
            letters[(row * size.0 + column) as usize]
        } else {
            b'#'
        }
    };
    let own = |name: &str| format!("{}{name}", plan.prefix);
    let masonry = Masonry::new(plan.prefix);
    let floor = masonry.floor.clone();
    let mut grid = Grid {
        size,
        ..Grid::default()
    };
    grid.outside = grid.looks.still(Ground::Wall, masonry.top());
    let deep = [picture("deep")];
    let waters = pictures("ripples");
    let water: [&[Arc<Image>]; 2] = [&deep, &waters[..3]];
    let chests = pictures(&own("chest"));
    let on_floor = |name: &str| over(&picture(name), &floor);
    let burning = grid.looks.add(TileLook {
        ground: Ground::Wall,
        images: pictures("brazier")
            .iter()
            .map(|image| over(image, &floor))
            .collect(),
        ..TileLook::default()
    });
    grid.low.push(burning);
    let mut tiles = Tiles {
        chest: grid.low(over(&chests[0], &floor)),
        open_chest: grid.low(over(&chests[1], &floor)),
        cold: grid.low(on_floor("cold-brazier")),
        burning,
        plate: grid.looks.still(Ground::Open, on_floor(&own("plate"))),
        pressed: grid.looks.still(Ground::Open, on_floor("plate-down")),
        ice: grid.looks.still(Ground::Open, on_floor("ice")),
        locked: grid.looks.still(Ground::Wall, on_floor("door")),
        great: grid.looks.still(Ground::Wall, on_floor("great-door")),
        shutter: grid.looks.still(Ground::Wall, on_floor("shutter")),
        cracked: grid
            .looks
            .still(Ground::Wall, over(&picture("crack"), &masonry.face())),
        water: Vec::new(),
        light: grid.looks.still(Ground::Open, on_floor("clock")),
    };
    for (name, tile) in [
        ("chest", tiles.chest),
        ("open chest", tiles.open_chest),
        ("cold brazier", tiles.cold),
        ("burning brazier", tiles.burning),
        ("plate", tiles.plate),
        ("pressed plate", tiles.pressed),
        ("ice", tiles.ice),
        ("locked door", tiles.locked),
        ("great door", tiles.great),
        ("shutter", tiles.shutter),
        ("cracked wall", tiles.cracked),
        ("light", tiles.light),
    ] {
        grid.looks.call(name, tile);
    }
    let pillar = own("pillar");
    // Tiles with the same surroundings look the same.
    let mut known: HashMap<(u8, Vec<bool>), Tile> = HashMap::new();
    for row in 0..size.1 {
        for column in 0..size.0 {
            let place = (column, row);
            let own = at(place);
            let near = |(across, down): (i64, i64)| at((column + across, row + down));
            let is_wall = |away| near(away) == b'#';
            let is_below = near((0, -1)) == b'P';
            // What is around a tile and shows in its picture.
            let around = |reach: i64, letter: u8| {
                let sides = -reach..=reach;
                sides
                    .clone()
                    .flat_map(|down| sides.clone().map(move |across| (across, down)))
                    .map(|away| near(away) == letter)
                    .collect::<Vec<_>>()
            };
            let mut once = |form: u8, reach: i64, letter: u8, make: &mut dyn FnMut() -> Tile| {
                *known
                    .entry((form, around(reach, letter)))
                    .or_insert_with(make)
            };
            let looks = &mut grid.looks;
            let tile = match own {
                b'#' => once(b'#', 2, b'#', &mut || {
                    looks.still(Ground::Wall, masonry.wall(is_wall))
                }),
                b' ' => once(b' ', 1, b' ', &mut || {
                    let image =
                        masonry.sunken(&picture("pit"), Lip::PIT, |away| near(away) == b' ');
                    let tile = looks.still(Ground::Pit, image);
                    grid.low.push(tile);
                    tile
                }),
                b'~' => {
                    let moves = art::scatter(column, row).is_multiple_of(5);
                    let form = if moves { b'w' } else { b'~' };
                    once(form, 1, b'~', &mut || {
                        let images = water[usize::from(moves)].iter();
                        let images = images.map(|image| {
                            masonry.sunken(image, Lip::WATER, |away| near(away) == b'~')
                        });
                        let tile = looks.add(TileLook {
                            ground: Ground::Wall,
                            images: images.collect(),
                            ..TileLook::default()
                        });
                        grid.low.push(tile);
                        tiles.water.push(tile);
                        tile
                    })
                }
                b'B' => tiles.cold,
                b'L' => tiles.burning,
                b'x' => tiles.plate,
                b'C' => tiles.chest,
                _ if own == b'P' || is_below => {
                    let form = if own == b'P' { b'P' } else { b'p' };
                    once(form, 1, b'#', &mut || {
                        let ground = masonry.ground(is_wall);
                        let pillar = looks.piece(&pillar, &ground, &["#"; 2]);
                        pillar
                            .tile((0, i64::from(form == b'p')))
                            .expect("its two halves")
                    })
                }
                _ => once(b'.', 1, b'#', &mut || {
                    looks.still(Ground::Open, masonry.ground(is_wall))
                }),
            };
            grid.tiles.push(tile);
            if let Some(kind) = (customs.kind_of)(at(place)) {
                grid.live_at(kind, (column * TILE_SIZE, row * TILE_SIZE), false);
            }
        }
    }
    Works {
        chart: plan.chart(),
        plan,
        grid,
        tiles,
        customs,
    }
}

/// How many of a room's braziers burn, and how many it has.
pub fn braziers(state: &GameState, land: u64, works: &Works, room: usize) -> (i64, i64) {
    let all = works.plan.rooms[room].places();
    let all = all.filter(|(_, letter)| *letter == b'B');
    all.fold((0, 0), |(lit, all), (place, _)| {
        let burns = state.tile_of_land(land, place) == Some(works.tiles.burning);
        (lit + i64::from(burns), all + 1)
    })
}

/// Whether someone to fight is left in a room.
pub fn has_foes(state: &GameState, land: u64, works: &Works, room: usize) -> bool {
    let room = &works.plan.rooms[room];
    works.grid.inhabitants.iter().any(|someone| {
        room.has(tile_of(someone.place))
            && (works.customs.counts)(someone.kind)
            && !state.is_gone(land, someone.number)
    })
}

pub fn is_solved(state: &GameState, land: u64, works: &Works, room: usize) -> bool {
    let (lit, all) = braziers(state, land, works, room);
    let plates = works.plan.rooms[room].places();
    let mut plates = plates.filter(|(_, letter)| *letter == b'x');
    lit == all
        && plates.all(|(place, _)| state.tile_of_land(land, place) == Some(works.tiles.pressed))
        && !has_foes(state, land, works, room)
}

/// Whether a link's door was opened for good.
pub fn is_opened(state: &GameState, number: usize, link: usize) -> bool {
    state.flag(fact::door(number, link))
}

fn open(state: &mut GameState, number: usize, link: usize) {
    state.set_flag(fact::door(number, link), true);
    state.set_flag(facts::SAVE, true);
    stage::play(state, sounds::OPENED);
}

/// Whether this was another tile before.
fn change(state: &mut GameState, land: u64, place: TilePlace, tile: Tile) -> bool {
    if state.tile_of_land(land, place) == Some(tile) {
        return false;
    }
    state.set_land_tile(land, place, tile);
    true
}

/// Lights a brazier.
pub fn kindle(state: &mut GameState, works: &Works, place: TilePlace) {
    let Some(land) = state.current_land() else {
        return;
    };
    if state.land_tile(place) == Some(works.tiles.cold) {
        state.set_land_tile(land, place, works.tiles.burning);
        stage::play(state, sounds::KINDLED);
        things::add(state, What::Flame, middle_of(place), (0, 0));
    }
}

/// A heavy blow at a place breaks the cracked walls around it.
pub fn shake(
    state: &mut GameState,
    (number, works): (usize, &Works),
    center: WidePlace,
    reach: i64,
) {
    for (link, found) in works.plan.links.iter().enumerate() {
        if found.way != Way::Cracked || is_opened(state, number, link) {
            continue;
        }
        let near = |place: &TilePlace| {
            let (x, y) = middle_of(*place);
            (x - center.0).pow(2) + (y - center.1).pow(2) < reach * reach
        };
        if found.door().iter().any(near) {
            open(state, number, link);
            for place in found.door() {
                things::add(state, What::Puff, middle_of(place), (0, 0));
            }
        }
    }
}

/// Runs everything in the dungeon that is not alive.
pub fn run(game: &mut Game<'_>, number: usize, works: &'static Works) {
    let land = land_of(number);
    let place = hero_tile(game.memory());
    let ahead = tile_ahead(game.memory());
    let here = works.plan.room_at(place);
    let inside = here.is_some_and(|room| {
        let room = &works.plan.rooms[room];
        let around = (-1..=1).flat_map(|down| (-1..=1).map(move |across| (across, down)));
        around
            .map(|(across, down)| (place.0 + across, place.1 + down))
            .all(|place| room.has(place))
    });
    if let Some(room) = here {
        game.bytes_mut().set_flag(fact::seen(number, room), true);
    }
    let state = game.bytes_mut();
    if state.land_tile(place) == Some(works.tiles.plate) {
        state.set_land_tile(land, place, works.tiles.pressed);
        stage::play(state, sounds::TICK);
    }
    for (index, link) in works.plan.links.iter().enumerate() {
        let door = link.door();
        let pushes = ahead.is_some_and(|ahead| door.contains(&ahead));
        let mut opened = is_opened(state, number, index);
        let opens = !opened
            && match link.way {
                Way::Open | Way::Cracked => false,
                Way::Locked => pushes && state.number(fact::keys(number)) > 0,
                Way::Great => pushes && state.flag(fact::great_key(number)),
                Way::Shutter => is_solved(state, land, works, link.from),
            };
        if opens {
            if link.way == Way::Locked {
                state.add_number(fact::keys(number), -1);
            }
            open(state, number, index);
            opened = true;
        }
        // A trap closes once the hero is well inside.
        let trapped = here.is_some_and(|room| {
            works.plan.rooms[room].traps
                && inside
                && (room == link.from || room == link.to)
                && has_foes(state, land, works, room)
        });
        let tile = match link.way {
            _ if trapped => Some(works.tiles.shutter),
            _ if opened => None,
            Way::Open => None,
            Way::Locked => Some(works.tiles.locked),
            Way::Great => Some(works.tiles.great),
            Way::Shutter => Some(works.tiles.shutter),
            Way::Cracked => Some(works.tiles.cracked),
        };
        let mut changed = false;
        for &place in &door {
            let tile = tile.unwrap_or_else(|| works.grid.tile(place));
            changed |= change(state, land, place, tile);
        }
        if changed && trapped {
            stage::play(state, sounds::SHUT);
        }
    }
    if let Some(room) = here {
        run_chest(game, (number, works), room);
    }
}

fn run_chest(game: &mut Game<'_>, (number, works): (usize, &Works), room: usize) {
    let land = land_of(number);
    let plan = &works.plan.rooms[room];
    let Some((place, treasure)) = plan.chest().zip(plan.holds) else {
        return;
    };
    let state = game.bytes_mut();
    let tile = state.land_tile(place);
    if tile == Some(works.tiles.open_chest) {
        return;
    }
    if tile != Some(works.tiles.chest) {
        let stands_there = hero_tile(state) == place;
        if !stands_there && is_solved(state, land, works, room) {
            state.set_land_tile(land, place, works.tiles.chest);
            things::add(state, What::Puff, middle_of(place), (0, 0));
            stage::play(state, sounds::SECRET);
        }
        return;
    }
    if tile_ahead(state) != Some(place) || !presses(state, TALK) {
        return;
    }
    state.set_land_tile(land, place, works.tiles.open_chest);
    let said = take(state, (number, works), treasure);
    state.set_flag(facts::SAVE, true);
    stage::play(state, sounds::WON);
    stage::say(game, said);
}

fn take(state: &mut GameState, (number, works): (usize, &Works), treasure: Treasure) -> u16 {
    let [small, great, map] = works.customs.key_messages;
    match treasure {
        Treasure::Key => {
            state.add_number(fact::keys(number), 1);
            small
        }
        Treasure::GreatKey => {
            state.set_flag(fact::great_key(number), true);
            great
        }
        Treasure::Map => {
            state.set_flag(fact::map(number), true);
            map
        }
        _ => (works.customs.give)(state, treasure),
    }
}

/// The way out appears in the middle of a room whose ruler fell.
pub fn show_way_out(state: &mut GameState, number: usize, works: &Works, room: usize) {
    let [columns, rows] = works.plan.rooms[room].bounds();
    let place = (i64::midpoint(columns.start, columns.end), rows.start + 1);
    state.set_land_tile(land_of(number), place, works.tiles.light);
}

/// The ruler of a dungeon fell in a place: it leaves some finds, apart from
/// each other, and the way out appears.
pub fn fall(
    state: &mut GameState,
    cast: &Cast,
    (number, works): (usize, &Works),
    place: WidePlace,
    finds: &[What],
) {
    /// Dots from one to the next.
    const APART: i64 = 28;
    state.set_flag(fact::fell(number), true);
    let left = -APART * (finds.len() as i64 - 1) / 2;
    for (find, away) in finds.iter().zip((0..).map(|find| left + find * APART)) {
        // Not into a wall.
        let place = cast.floor_near(state, (place.0 + away, place.1));
        things::add(state, *find, place, (0, 0));
    }
    if let Some(room) = works.plan.room_at(tile_of(place)) {
        show_way_out(state, number, works, room);
    }
}

/// Whether the hero is leaving: through the doorway or by the light.
pub fn leaves(state: &GameState, works: &Works) -> bool {
    let place = hero_tile(state);
    let (_, row) = works.plan.doorway();
    place.1 >= row + 2
        || works.grid.is_inside(place) && state.land_tile(place) == Some(works.tiles.light)
}

/// Makes a game fit the plan that its dungeon has now. One that was saved with
/// another plan forgets what happened to rooms that are not there any more:
/// who fell stays fallen, and the rest is as in the beginning. Returns whether
/// that was so.
pub fn settle(state: &mut GameState, number: usize, works: &Works) -> bool {
    let (land, edition) = (land_of(number), works.plan.edition());
    let before = state.number(fact::edition(number));
    if before == edition {
        return false;
    }
    let mut knows = before != 0 || state.flag(fact::fell(number));
    for fact in fact::of_plan(number) {
        knows |= state.flag(fact);
        state.set_number(fact, 0);
    }
    state.forget_land(land);
    state.set_number(fact::edition(number), edition);
    if state.flag(fact::fell(number)) {
        let mut rulers = works.plan.rooms.iter();
        if let Some(ruler) = rulers.find(|room| room.role == Role::Ruler) {
            let all = works.grid.inhabitants.iter();
            for one in all.filter(|one| ruler.has(tile_of(one.place))) {
                state.set_gone(land, one.number, true);
            }
        }
    }
    knows
}
