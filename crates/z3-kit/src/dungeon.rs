//! Dungeons of rooms: what they are built from, and how their doors, chests,
//! braziers and plates work.
//!
//! A quest writes a [`Dungeon`]: rooms as plans of letters, and the links
//! between them. [`build`] makes a land of it, whose number is one more than
//! the dungeon's; the land with number 0 is left to the outdoors. [`run`] does
//! the rest each turn. What happened to a tile is seen on the tile itself.
//!
//! In a plan `.` is floor, `#` wall, ` ` a pit, `~` water, `P` a pillar that
//! reaches into the tile below, `B` a cold brazier, `L` one that burns, `x` a
//! plate, `C` a chest and `c` one that appears once the room is solved. All
//! other letters are inhabitants.

use std::collections::HashMap;
use std::sync::{Arc, LazyLock};

use z3_engine::artwork::Image;
use z3_engine::game::Game;
use z3_engine::game_state::GameState;
use z3_engine::land::{Ground, Land as _, TILE_SIZE, Tile, TileLook, TilePlace, WidePlace};

use crate::art;
use crate::grid::Grid;
use crate::masonry::{Lip, Masonry};
use crate::sheet::{picture, pictures};
use crate::sounds;
use crate::stage::{self, TALK, facts, hero_tile, middle_of, presses, tile_ahead, tile_of};
use crate::terrain::over;
use crate::things::{self, What};

pub const ROOM: (i64, i64) = (14, 10);
/// Walls between two rooms are so thick.
pub const WALL: i64 = 4;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Treasure {
    Key,
    GreatKey,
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

#[derive(Clone, Copy, Debug)]
pub struct Room {
    /// Column and row among the rooms.
    pub at: (i64, i64),
    pub holds: Option<Treasure>,
    /// Dark until its braziers burn.
    pub dark: bool,
    /// The ways close behind the hero while someone is left here.
    pub traps: bool,
    pub plan: [&'static str; 10],
}

#[derive(Clone, Copy, Debug)]
pub struct Link {
    pub from: (i64, i64),
    pub to: (i64, i64),
    pub way: Way,
}

#[derive(Clone, Copy, Debug)]
pub struct Dungeon {
    pub name: &'static str,
    /// What the names of its pictures begin with.
    pub prefix: &'static str,
    pub size: (i64, i64),
    pub entrance: (i64, i64),
    pub rooms: &'static [Room],
    pub links: &'static [Link],
}

/// A room of a plan.
#[must_use]
pub const fn room(at: (i64, i64), holds: Option<Treasure>, plan: [&'static str; 10]) -> Room {
    Room {
        at,
        holds,
        dark: false,
        traps: false,
        plan,
    }
}

/// A room whose ways close behind the hero.
#[must_use]
pub const fn trap(at: (i64, i64), holds: Option<Treasure>, plan: [&'static str; 10]) -> Room {
    Room {
        traps: true,
        ..room(at, holds, plan)
    }
}

/// A room that is dark until its braziers burn.
#[must_use]
pub const fn dark(at: (i64, i64), holds: Option<Treasure>, plan: [&'static str; 10]) -> Room {
    Room {
        dark: true,
        ..room(at, holds, plan)
    }
}

/// A way between two rooms.
#[must_use]
pub const fn link(from: (i64, i64), to: (i64, i64), way: Way) -> Link {
    Link { from, to, way }
}

/// The numbers that a dungeon keeps. Small ones are left to the quest.
pub mod fact {
    const DUNGEON: u64 = 1000;
    /// Whether a link's door was opened.
    #[must_use]
    pub const fn door(dungeon: usize, link: usize) -> u64 {
        (dungeon as u64 + 1) * DUNGEON + link as u64
    }
    #[must_use]
    pub const fn keys(dungeon: usize) -> u64 {
        (dungeon as u64 + 1) * DUNGEON + 100
    }
    #[must_use]
    pub const fn great_key(dungeon: usize) -> u64 {
        (dungeon as u64 + 1) * DUNGEON + 101
    }
    /// Whether the ruler of a dungeon fell.
    #[must_use]
    pub const fn fell(dungeon: usize) -> u64 {
        (dungeon as u64 + 1) * DUNGEON + 102
    }
    /// Whether the hero was in a room.
    #[must_use]
    pub const fn seen(dungeon: usize, (column, row): (i64, i64)) -> u64 {
        (dungeon as u64 + 1) * DUNGEON + 200 + (row * 10 + column) as u64
    }
}

const PITCH: (i64, i64) = (ROOM.0 + WALL, ROOM.1 + WALL);
/// The ways between rooms are in the middle and two tiles wide.
const GAP: (i64, i64) = (ROOM.0 / 2 - 1, ROOM.1 / 2 - 1);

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
    /// The messages for a small key and a great key.
    pub key_messages: [u16; 2],
}

/// A dungeon as it is played.
#[derive(Debug)]
pub struct Works {
    pub plan: &'static Dungeon,
    pub grid: Grid,
    pub tiles: Tiles,
    pub customs: Customs,
}

/// All dungeons of a quest. The land of dungeon 0 is 1, and so on.
#[derive(Debug)]
pub struct Dungeons(pub &'static [LazyLock<Works>]);

impl Dungeons {
    /// The dungeon that is a land.
    #[must_use]
    pub fn land(&self, land: u64) -> Option<&'static Works> {
        let number = usize::try_from(land).ok()?.checked_sub(1)?;
        self.0.get(number).map(|works| &**works)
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
            own.zip(hero).is_some_and(|(own, hero)| own.at == hero.at)
        })
    }
}

/// The tile at the top left corner of a room's floor.
pub const fn corner(at: (i64, i64)) -> TilePlace {
    (WALL + at.0 * PITCH.0, WALL + at.1 * PITCH.1)
}

impl Dungeon {
    pub fn room_at(&self, (column, row): TilePlace) -> Option<&'static Room> {
        self.rooms.iter().find(|room| {
            let (left, top) = corner(room.at);
            (left..left + ROOM.0).contains(&column) && (top..top + ROOM.1).contains(&row)
        })
    }
    pub fn room(&self, at: (i64, i64)) -> &'static Room {
        let room = self.rooms.iter().find(|room| room.at == at);
        room.expect("links lead to rooms")
    }
    /// Where the hero comes in, and what the hero leaves through.
    pub const fn doorway(&self) -> TilePlace {
        let (left, top) = corner(self.entrance);
        (left + GAP.0, top + ROOM.1)
    }
}

pub fn letter(room: &Room, (column, row): (i64, i64)) -> u8 {
    room.plan[row as usize].as_bytes()[column as usize]
}

/// Every place in a room, with its letter.
pub fn places(room: &'static Room) -> impl Iterator<Item = (TilePlace, u8)> {
    let (left, top) = corner(room.at);
    (0..ROOM.1).flat_map(move |row| {
        (0..ROOM.0).map(move |column| ((left + column, top + row), letter(room, (column, row))))
    })
}

impl Link {
    /// The tiles between the rooms: across first or down first, so that those
    /// of a door come one after the other.
    fn tiles(&self) -> Vec<TilePlace> {
        let upright = self.from.0 == self.to.0;
        let first = (self.from.0.max(self.to.0), self.from.1.max(self.to.1));
        let (left, top) = corner(first);
        let part = |away: i64, side: i64| {
            if upright {
                (left + GAP.0 + side, top - WALL + away)
            } else {
                (left - WALL + away, top + GAP.1 + side)
            }
        };
        (0..WALL)
            .flat_map(|away| (0..2).map(move |side| (away, side)))
            .map(|(away, side)| part(away, side))
            .collect()
    }

    /// The tiles that the door is on.
    pub fn door(&self) -> Vec<TilePlace> {
        let tiles = self.tiles();
        if self.way == Way::Cracked {
            tiles
        } else {
            tiles[2..4].to_vec()
        }
    }
}

pub fn letters(plan: &'static Dungeon) -> ((i64, i64), Vec<u8>) {
    let size = (WALL + plan.size.0 * PITCH.0, WALL + plan.size.1 * PITCH.1);
    let mut letters = vec![b'#'; (size.0 * size.1) as usize];
    let mut set = |(column, row): TilePlace, letter: u8| {
        letters[(row * size.0 + column) as usize] = letter;
    };
    for room in plan.rooms {
        for (place, letter) in places(room) {
            set(place, letter);
        }
    }
    for place in plan.links.iter().flat_map(Link::tiles) {
        set(place, b'.');
    }
    let (column, row) = plan.doorway();
    for down in 0..WALL {
        set((column, row + down), b'.');
        set((column + 1, row + down), b'.');
    }
    (size, letters)
}

/// Lays out the tiles of a plan.
#[must_use]
pub fn build(plan: &'static Dungeon, customs: Customs) -> Works {
    let (size, letters) = letters(plan);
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
        plan,
        grid,
        tiles,
        customs,
    }
}

/// How many of a room's braziers burn, and how many it has.
pub fn braziers(state: &GameState, land: u64, works: &Works, room: &'static Room) -> (i64, i64) {
    let all = places(room).filter(|(_, letter)| *letter == b'B');
    all.fold((0, 0), |(lit, all), (place, _)| {
        let burns = state.tile_of_land(land, place) == Some(works.tiles.burning);
        (lit + i64::from(burns), all + 1)
    })
}

/// Whether someone to fight is left in a room.
pub fn has_foes(state: &GameState, land: u64, works: &Works, room: &Room) -> bool {
    works.grid.inhabitants.iter().any(|someone| {
        let place = tile_of(someone.place);
        works
            .plan
            .room_at(place)
            .is_some_and(|own| own.at == room.at)
            && (works.customs.counts)(someone.kind)
            && !state.is_gone(land, someone.number)
    })
}

pub fn is_solved(state: &GameState, land: u64, works: &Works, room: &'static Room) -> bool {
    let (lit, all) = braziers(state, land, works, room);
    let mut plates = places(room).filter(|(_, letter)| *letter == b'x');
    lit == all
        && plates.all(|(place, _)| state.tile_of_land(land, place) == Some(works.tiles.pressed))
        && !has_foes(state, land, works, room)
}

pub fn chest_of(room: &'static Room) -> Option<TilePlace> {
    let mut chests = places(room).filter(|(_, letter)| matches!(letter, b'C' | b'c'));
    chests.next().map(|(place, _)| place)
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
    let land = number as u64 + 1;
    let place = hero_tile(game.memory());
    let ahead = tile_ahead(game.memory());
    let here = works.plan.room_at(place);
    let inside = here.is_some_and(|room| {
        let (left, top) = corner(room.at);
        (1..ROOM.0 - 1).contains(&(place.0 - left)) && (1..ROOM.1 - 1).contains(&(place.1 - top))
    });
    if let Some(room) = here {
        game.bytes_mut().set_flag(fact::seen(number, room.at), true);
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
                Way::Shutter => is_solved(state, land, works, works.plan.room(link.from)),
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
            room.traps
                && inside
                && (room.at == link.from || room.at == link.to)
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

fn run_chest(game: &mut Game<'_>, (number, works): (usize, &'static Works), room: &'static Room) {
    let land = number as u64 + 1;
    let Some((place, treasure)) = chest_of(room).zip(room.holds) else {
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
    let [small, great] = works.customs.key_messages;
    match treasure {
        Treasure::Key => {
            state.add_number(fact::keys(number), 1);
            small
        }
        Treasure::GreatKey => {
            state.set_flag(fact::great_key(number), true);
            great
        }
        _ => (works.customs.give)(state, treasure),
    }
}

/// The way out appears in the middle of a room whose ruler fell.
pub fn show_way_out(state: &mut GameState, number: usize, works: &Works, room: (i64, i64)) {
    let (left, top) = corner(room);
    let place = (left + ROOM.0 / 2, top + 1);
    state.set_land_tile(number as u64 + 1, place, works.tiles.light);
}

/// Whether the hero is leaving: through the doorway or by the light.
pub fn leaves(state: &GameState, works: &Works) -> bool {
    let place = hero_tile(state);
    let (_, row) = works.plan.doorway();
    place.1 >= row + 2
        || works.grid.is_inside(place) && state.land_tile(place) == Some(works.tiles.light)
}
