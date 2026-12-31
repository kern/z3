//! Land of any size, with 64-bit places and tile numbers.
//!
//! The original's outdoors is a grid of areas, a place has 16 bits, and a tile
//! is one of a few thousand numbered blocks. A [`Land`] has none of that. It
//! says which tile is where, however far away, and what each tile looks like
//! and does. It can make them up as it goes.
//!
//! The hero, characters and tools work on land with the engine's own rules.
//! Those rules count in 16 bits, so they see a window of the land around the
//! hero. The window moves along unnoticed. Quest code uses the wide places:
//! [`GameState::hero_place`], [`GameState::character_place`] and so on.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::ops::Range;
use std::sync::Arc;

use crate::artwork::Image;
use crate::fields::{self as at, Field};
use crate::game::Game;
use crate::game_state::GameState;
use crate::overworld::PreOverworldHooks;
use crate::tile_map::{OVERWORLD_MAP16, TileWordIndex};

/// Dots from the corner of the land, across and down. Below zero is fine.
pub type WidePlace = (i64, i64);
/// Tiles from the corner of the land, across and down.
pub type TilePlace = (i64, i64);
/// The number of a tile. What it means is up to the land.
pub type Tile = u64;

pub const TILE_SIZE: i64 = 16;

/// What a tile does to those who walk, swim or work on it.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Ground {
    #[default]
    Open,
    /// Open, and a shovel digs it up.
    Soft,
    Wall,
    DeepWater,
    ShallowWater,
    /// Slows nobody down; the sword cuts it.
    TallGrass,
    /// Blocks the way. It can be cut, lifted and thrown.
    Bush,
    /// It can be lifted with gloves.
    Stone,
    /// It can be lifted with the strongest gloves.
    HeavyStone,
    /// The hammer drives it into the ground.
    Peg,
    /// Hurts, and returns the hero to firm ground.
    Pit,
    /// One of the engine's kinds of ground, by its number.
    Kind(u8),
    /// Kinds of ground of the four quarters: top left, top right, bottom left
    /// and bottom right.
    Quarters([u8; 4]),
}

/// Marks a block that no tool changes.
const PLAIN: u16 = 0x8000;
const NOTHING_THERE: u16 = PLAIN;

/// What the engine's tools know a block by, and its kind of ground.
const WORKABLE: [(Ground, u16, u8); 6] = [
    (Ground::Soft, 0x34, 0x48),
    (Ground::TallGrass, 0x37e, 0x40),
    (Ground::Bush, 0x36, 0x50),
    (Ground::Stone, 0x20f, 0x52),
    (Ground::HeavyStone, 0x239, 0x53),
    (Ground::Peg, 0x21b, 0x27),
];

impl Ground {
    /// The kind of ground in a quarter of the tile.
    const fn kind(self, quarter: usize) -> u8 {
        match self {
            Self::Open => 0,
            Self::Wall => 1,
            Self::DeepWater => 8,
            Self::ShallowWater => 9,
            Self::Pit => 0x20,
            Self::Kind(kind) => kind,
            Self::Quarters(kinds) => kinds[quarter],
            Self::Soft => 0x48,
            Self::TallGrass => 0x40,
            Self::Bush => 0x50,
            Self::Stone => 0x52,
            Self::HeavyStone => 0x53,
            Self::Peg => 0x27,
        }
    }

    fn block(self) -> u16 {
        let workable = WORKABLE.iter().find(|(ground, ..)| *ground == self);
        workable.map_or(NOTHING_THERE, |&(_, block, _)| block)
    }

    const fn is_firm(self) -> bool {
        matches!(self, Self::Open | Self::Soft | Self::TallGrass)
    }
}

/// How a tile looks and acts.
#[derive(Clone, Debug, Default)]
pub struct TileLook {
    pub ground: Ground,
    /// Pictures of 16 by 16 dots, shown in turn. They lie under everyone.
    pub images: Vec<Arc<Image>>,
    /// A picture above everyone, such as a treetop.
    pub above: Option<Arc<Image>>,
    /// The tile left behind by a tool. Without it the tile stays.
    pub becomes: Option<Tile>,
    /// What comes out then. See
    /// [`Quest::hidden_find`](crate::quest::Quest::hidden_find).
    pub hides: u8,
}

/// Someone who lives on the land.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Inhabitant {
    /// Tells them apart from everyone else on the same land.
    pub number: u64,
    /// The kind of character.
    pub kind: u8,
    /// Where they are first met.
    pub place: WidePlace,
    /// Whether another one like them is there when the hero comes back.
    pub returns: bool,
}

pub trait Land: fmt::Debug + Sync {
    fn tile(&self, place: TilePlace) -> Tile;
    fn look(&self, tile: Tile) -> &TileLook;

    /// The name that saved games know a tile by. A tile's number may change
    /// when a quest gets new tiles; its name must not. Without one, saved
    /// games forget that a place turned into this tile.
    fn name(&self, tile: Tile) -> Option<u64> {
        Some(tile)
    }

    /// The tile with a name, if there is still one.
    fn named(&self, name: u64) -> Option<Tile> {
        Some(name)
    }

    /// The tiles, across and down, that the camera stays on. Without it the
    /// land goes on in all directions.
    fn bounds(&self) -> Option<[Range<i64>; 2]> {
        None
    }

    /// Everyone who lives on some of the tiles, across and down.
    fn inhabitants(&self, _tiles: [Range<i64>; 2]) -> Vec<Inhabitant> {
        Vec::new()
    }
}

/// One of a quest's lands and a place on it.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Arrival {
    pub land: u64,
    pub place: WidePlace,
}

/// Tiles across and down that the engine's rules work on.
const WINDOW: i64 = 64;
/// The window moves when the hero's place in it leaves these bounds.
///
/// They lie below 0x8000, because the engine puts blows that hit nobody there.
const COMFORTABLE: Range<u16> = 0x1000..0x7000;
const MIDDLE: i64 = 0x4000;
/// It moves by a multiple of this, which leaves every tile's place in the
/// engine's list, and the low byte of everyone's place, as they are.
const MOVE: i64 = 0x400;
const PICTURE: [i64; 2] = [256, 224];
/// Inhabitants appear this far outside the picture, and leave a little later.
const NEAR: i64 = 48;
const FAR: i64 = 72;

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct Window {
    /// Its first tile, or none yet.
    first: Option<TilePlace>,
    tiles: Vec<Tile>,
    blocks: Vec<u16>,
}

/// An inhabitant who is about.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Present {
    group: usize,
    slot: usize,
    kind: u8,
    place: WidePlace,
    returns: bool,
}

/// Being on a land.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Visit {
    pub arrival: Arrival,
    arriving: bool,
    brightening: bool,
    /// The wide place where the engine's places start.
    origin: WidePlace,
    /// The hero's place when the turn began.
    before: WidePlace,
    window: Window,
    present: BTreeMap<u64, Present>,
    /// Those who fell asleep, where they did. Whoever returns anyway wakes up
    /// where they live instead.
    asleep: BTreeMap<u64, Inhabitant>,
}

impl Visit {
    pub(crate) fn new(arrival: Arrival) -> Self {
        // The hero starts in the middle of what 16 bits can say.
        let start = |place: i64| (place - MIDDLE).div_euclid(MOVE) * MOVE;
        Self {
            arrival,
            arriving: true,
            brightening: true,
            origin: (start(arrival.place.0), start(arrival.place.1)),
            before: arrival.place,
            window: Window {
                first: None,
                tiles: Vec::new(),
                blocks: Vec::new(),
            },
            present: BTreeMap::new(),
            asleep: BTreeMap::new(),
        }
    }
}

/// What happened on a land.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct Past {
    pub changes: BTreeMap<TilePlace, Tile>,
    pub gone: BTreeSet<u64>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct Lands {
    pub visit: Option<Visit>,
    /// Where to go before the next turn.
    pub next: Option<Arrival>,
    pub pasts: BTreeMap<u64, Past>,
}

const fn tile_of((x, y): WidePlace) -> TilePlace {
    (x.div_euclid(TILE_SIZE), y.div_euclid(TILE_SIZE))
}

const fn cell_of((column, row): TilePlace) -> usize {
    (row.rem_euclid(WINDOW) * WINDOW + column.rem_euclid(WINDOW)) as usize
}

/// High bytes of places in the world, with how many follow each other.
const HIGH_ACROSS: [(Field, usize); 21] = [
    (at::LINK_X_COORD.at(1), 1),
    (at::LINK_X_COORD_COPY.at(1), 1),
    (at::LINK_X_COORD_PREV.at(1), 1),
    (at::LINK_X_COORD_CACHED.at(1), 1),
    (at::LINK_X_COORD_SAFE_RETURN_HI, 1),
    (at::AREA_LINK_X.at(1), 1),
    (at::BOOMERANG_TEMP_X.at(1), 1),
    (at::BACK_SCROLL_X.at(1), 1),
    (at::BACK_SCROLL_X_SHOWN.at(1), 1),
    (at::BACK_SCROLL_X_CACHED.at(1), 1),
    (at::FRONT_SCROLL_X.at(1), 1),
    (at::FRONT_SCROLL_X_SHOWN.at(1), 1),
    (at::MAPBAK_BACK_SCROLL_X.at(1), 1),
    (at::MAPBAK_FRONT_SCROLL_X.at(1), 1),
    (at::CUR_SPRITE_X.at(1), 1),
    (at::ANCILLA_X_HI, 10),
    (at::SPRITE_X_HI, 16),
    (at::OVERLORD_X_HI, 8),
    (at::FOLLOWER_X_HI, 20),
    (at::GARNISH_X_HIGH, 30),
    (at::CAMERA_X_COORD_SCROLL_LOW.at(1), 1),
];
const HIGH_DOWN: [(Field, usize); 23] = [
    (at::LINK_Y_COORD.at(1), 1),
    (at::LINK_Y_COORD_ORIGINAL.at(1), 1),
    (at::LINK_Y_COORD_COPY.at(1), 1),
    (at::LINK_Y_COORD_PREV.at(1), 1),
    (at::LINK_Y_COORD_CACHED.at(1), 1),
    (at::LINK_Y_COORD_SAFE_RETURN_HI, 1),
    (at::AREA_LINK_Y.at(1), 1),
    (at::BOOMERANG_TEMP_Y.at(1), 1),
    (at::BACK_SCROLL_Y.at(1), 1),
    (at::BACK_SCROLL_Y_SHOWN.at(1), 1),
    (at::BACK_SCROLL_Y_CACHED.at(1), 1),
    (at::FRONT_SCROLL_Y.at(1), 1),
    (at::FRONT_SCROLL_Y_SHOWN.at(1), 1),
    (at::MAPBAK_BACK_SCROLL_Y.at(1), 1),
    (at::MAPBAK_FRONT_SCROLL_Y.at(1), 1),
    (at::CUR_SPRITE_Y.at(1), 1),
    (at::TILEDETECT_WHICH_Y_POS.at(1), 1),
    (at::ANCILLA_Y_HI, 10),
    (at::SPRITE_Y_HI, 16),
    (at::OVERLORD_Y_HI, 8),
    (at::FOLLOWER_Y_HI, 20),
    (at::GARNISH_Y_HIGH, 30),
    (at::CAMERA_Y_COORD_SCROLL_LOW.at(1), 1),
];

impl GameState {
    /// The land the hero is on, unless they are in a room or an area.
    #[must_use]
    pub fn current_land(&self) -> Option<u64> {
        Some(self.lands.visit.as_ref()?.arrival.land)
    }

    /// Whether the hero is on a land, or about to be.
    #[must_use]
    pub const fn has_lands(&self) -> bool {
        self.lands.visit.is_some() || self.lands.next.is_some()
    }

    fn land(&self) -> Option<&'static dyn Land> {
        self.quest().land(self.current_land()?)
    }

    /// Brings the hero to a land before the next turn. A game continued later
    /// begins there too.
    pub const fn enter_land(&mut self, arrival: Arrival) {
        self.lands.next = Some(arrival);
    }

    /// Brings the hero back to where their visit began, or to the place set
    /// with [`Self::set_return_place`].
    pub fn return_to_land(&mut self) {
        self.lands.next = self.lands.visit.as_ref().map(|visit| visit.arrival);
    }

    /// Makes this the place where the hero is after dying or loading a game.
    pub const fn set_return_place(&mut self, place: WidePlace) {
        if let Some(visit) = &mut self.lands.visit {
            visit.arrival.place = place;
        }
    }

    fn origin(&self) -> WidePlace {
        self.lands
            .visit
            .as_ref()
            .map_or((0, 0), |visit| visit.origin)
    }

    /// The wide form of a place the engine works with.
    #[must_use]
    pub fn wide_place(&self, x: u16, y: u16) -> WidePlace {
        let (left, top) = self.origin();
        (left + i64::from(x), top + i64::from(y))
    }

    /// The engine's form of a place, which has to be near the hero.
    #[must_use]
    pub fn near_place(&self, (x, y): WidePlace) -> Option<(u16, u16)> {
        let (left, top) = self.origin();
        Some((u16::try_from(x - left).ok()?, u16::try_from(y - top).ok()?))
    }

    /// Where the hero is, or will be once the land is ready. In rooms and areas
    /// it is the engine's own place.
    #[must_use]
    pub fn hero_place(&self) -> WidePlace {
        if let Some(visit) = self.lands.visit.as_ref().filter(|visit| visit.arriving) {
            return visit.arrival.place;
        }
        self.wide_place(
            self.get_u16(at::LINK_X_COORD),
            self.get_u16(at::LINK_Y_COORD),
        )
    }

    /// The place at the top left corner of the original's part of the picture.
    #[must_use]
    pub fn camera_place(&self) -> WidePlace {
        self.wide_place(
            self.get_u16(at::BACK_SCROLL_X),
            self.get_u16(at::BACK_SCROLL_Y),
        )
    }

    /// Where the character in a slot is.
    #[must_use]
    pub fn character_place(&self, slot: usize) -> WidePlace {
        let word = |low: Field, high: Field| {
            u16::from_le_bytes([self.get_u8(low + slot), self.get_u8(high + slot)])
        };
        self.wide_place(
            word(at::SPRITE_X_LO, at::SPRITE_X_HI),
            word(at::SPRITE_Y_LO, at::SPRITE_Y_HI),
        )
    }

    /// Moves a character. Returns false, and leaves them, if the place is too
    /// far from the hero for anyone to be awake there.
    pub fn place_character(&mut self, slot: usize, place: WidePlace) -> bool {
        let Some((x, y)) = self.near_place(place) else {
            return false;
        };
        for (low, high, value) in [
            (at::SPRITE_X_LO, at::SPRITE_X_HI, x),
            (at::SPRITE_Y_LO, at::SPRITE_Y_HI, y),
        ] {
            let [low_byte, high_byte] = value.to_le_bytes();
            self.set_u8(low + slot, low_byte);
            self.set_u8(high + slot, high_byte);
        }
        true
    }

    /// The tile at a place on the current land.
    #[must_use]
    pub fn land_tile(&self, place: TilePlace) -> Option<Tile> {
        self.tile_of_land(self.current_land()?, place)
    }

    /// The tile at a place on any of the quest's lands.
    #[must_use]
    pub fn tile_of_land(&self, land: u64, place: TilePlace) -> Option<Tile> {
        let past = self.lands.pasts.get(&land);
        let changed = past.and_then(|past| past.changes.get(&place).copied());
        changed.or_else(|| Some(self.quest().land(land)?.tile(place)))
    }

    /// The look of the tile at a place on the current land.
    #[must_use]
    pub fn land_look(&self, place: TilePlace) -> Option<&'static TileLook> {
        Some(self.land()?.look(self.land_tile(place)?))
    }

    /// Changes a tile for good, on any land.
    pub fn set_land_tile(&mut self, land: u64, place: TilePlace, tile: Tile) {
        let Some(rules) = self.quest().land(land) else {
            return;
        };
        let changes = &mut self.lands.pasts.entry(land).or_default().changes;
        debug_assert!(
            rules.tile(place) == tile || rules.name(tile).is_some(),
            "saved games would forget tile {tile} of land {land}"
        );
        if rules.tile(place) == tile {
            changes.remove(&place);
        } else {
            changes.insert(place, tile);
        }
        if self.current_land() != Some(land) {
            return;
        }
        let visit = self.lands.visit.as_mut().expect("the hero is on this land");
        let window = &mut visit.window;
        let within = window.first.is_some_and(|(column, row)| {
            (column..column + WINDOW).contains(&place.0) && (row..row + WINDOW).contains(&place.1)
        });
        if within {
            let (cell, block) = (cell_of(place), rules.look(tile).ground.block());
            window.tiles[cell] = tile;
            window.blocks[cell] = block;
            OVERWORLD_MAP16.write(&mut Game::new(self), TileWordIndex::new(cell), block);
        }
    }

    /// Which inhabitant the character in a slot is.
    #[must_use]
    pub fn inhabitant(&self, group: usize, slot: usize) -> Option<u64> {
        let present = self.lands.visit.as_ref()?.present.iter();
        let here = |present: &Present| (present.group, present.slot) == (group, slot);
        let found = present.into_iter().find(|(_, present)| here(present));
        found.map(|(&number, _)| number)
    }

    /// Where solid characters are: those who are about, and with some tiles,
    /// across and down, also those who live there.
    pub(crate) fn solid_characters(&self, tiles: Option<&[Range<i64>; 2]>) -> Vec<WidePlace> {
        let Some((land, visit)) = self.land().zip(self.lands.visit.as_ref()) else {
            return Vec::new();
        };
        let quest = self.quest();
        let about = visit
            .present
            .values()
            .filter(|one| quest.is_solid(one.kind));
        let mut places: Vec<_> = about.map(|one| one.place).collect();
        if let Some(tiles) = tiles {
            // One who fell asleep elsewhere is only there.
            let asleep = visit.asleep.values().copied();
            let mut away = land.inhabitants(tiles.clone());
            away.retain(|one| !visit.asleep.contains_key(&one.number));
            away.extend(asleep);
            away.retain(|one| {
                quest.is_solid(one.kind)
                    && !visit.present.contains_key(&one.number)
                    && !self.is_gone(visit.arrival.land, one.number)
            });
            places.extend(away.iter().map(|one| one.place));
        }
        places
    }

    /// Whether an inhabitant of a land is gone for good.
    #[must_use]
    pub fn is_gone(&self, land: u64, number: u64) -> bool {
        let past = self.lands.pasts.get(&land);
        past.is_some_and(|past| past.gone.contains(&number))
    }

    /// Lets an inhabitant who is gone live there again, or the other way round.
    pub fn set_gone(&mut self, land: u64, number: u64, gone: bool) {
        let past = self.lands.pasts.entry(land).or_default();
        if gone {
            past.gone.insert(number);
        } else {
            past.gone.remove(&number);
        }
    }

    /// The kind of ground at one of the engine's places. `column` counts in
    /// steps of eight dots, as the engine's own lookups do.
    #[inline]
    pub(crate) fn land_ground(&self, column: u16, y: u16) -> Option<u8> {
        self.lands.visit.as_ref()?;
        let place = tile_of(self.wide_place(column << 3, y));
        let quarter = usize::from(y >> 3 & 1) * 2 + usize::from(column & 1);
        Some(self.land_look(place)?.ground.kind(quarter))
    }

    /// The kind of ground of a block in the window.
    pub(crate) fn land_block_kind(&self, block: u16) -> Option<u8> {
        self.lands.visit.as_ref()?;
        let workable = WORKABLE.iter().find(|&&(_, number, _)| number == block);
        Some(workable.map_or(0, |&(.., kind)| kind))
    }

    /// What the tile at one of the engine's list positions hides.
    pub(crate) fn land_secret(&self, position: u16) -> Option<u8> {
        let visit = self.lands.visit.as_ref()?;
        let tile = visit.window.tiles.get(usize::from(position >> 1))?;
        Some(self.land()?.look(*tile).hides)
    }

    /// Moves the window by whole steps. The engine does so when it is needed;
    /// nothing of it can be seen or heard.
    pub fn move_land_window(&mut self, across: i64, down: i64) {
        let Some(visit) = &mut self.lands.visit else {
            return;
        };
        visit.origin.0 += across * MOVE;
        visit.origin.1 += down * MOVE;
        let step = |steps: i64| (steps * (MOVE >> 8)) as u8;
        for (places, step) in [(&HIGH_ACROSS[..], step(across)), (&HIGH_DOWN, step(down))] {
            for &(place, count) in places {
                for place in (0..count).map(|index| place.unbounded() + index) {
                    let value = self.get_u8(place).wrapping_sub(step);
                    self.set_u8(place, value);
                }
            }
        }
        for group in &mut self.groups {
            group.move_places(
                [at::SPRITE_X_HI, at::SPRITE_Y_HI],
                [step(across), step(down)],
            );
        }
    }
}

/// Runs before each turn: goes where the hero is to be.
pub(crate) fn begin_turn(game: &mut Game<'_>) {
    const ENTER: u8 = 6;
    const ROOM: u8 = 7;
    const LEAVE: u8 = 8;
    const OUTDOORS: u8 = 9;
    let module = game.get_u8(at::MAIN_MODULE_INDEX);
    // While a game is being loaded, going anywhere has to wait.
    let ready = matches!(module, ROOM..=OUTDOORS);
    let mut next = game.bytes_mut().lands.next.take_if(|_| ready);
    if next.is_none() && module == LEAVE && game.memory().lands.visit.is_none() {
        let room = game.get_u16(at::DUNGEON_ROOM_INDEX);
        next = game.quest().land_outside(game.memory(), room);
    }
    if next.is_none() && matches!(module, ROOM | LEAVE) {
        // A game was loaded, or the hero woke up again.
        next = game
            .memory()
            .lands
            .visit
            .as_ref()
            .map(|visit| visit.arrival);
    }
    if let Some(arrival) = next {
        assert!(
            game.quest().land(arrival.land).is_some(),
            "the quest has no land {}",
            arrival.land
        );
        game.bytes_mut().lands.visit = Some(Visit::new(arrival));
        game.set_u8(at::MAIN_MODULE_INDEX, OUTDOORS);
        game.set_u8(at::SUBMODULE_INDEX, 0);
        game.set_u8(at::SUBSUBMODULE_INDEX, 0);
    } else if module == ENTER || game.memory().lands.visit.is_none() {
        return;
    }
    let Some(visit) = &game.memory().lands.visit else {
        return;
    };
    if visit.arriving || game.get_u8(at::MAIN_MODULE_INDEX) != OUTDOORS {
        return;
    }
    if visit.brightening {
        const FULL: u8 = 15;
        let brightness = (game.get_u8(at::BRIGHTNESS) & FULL) + 1;
        game.set_u8(at::BRIGHTNESS, brightness.min(FULL));
        if brightness >= FULL {
            let visit = game.bytes_mut().lands.visit.as_mut();
            visit.expect("still there").brightening = false;
        }
    }
    keep_window_near(game);
    let place = game.memory().hero_place();
    let visit = game.bytes_mut().lands.visit.as_mut();
    visit.expect("still there").before = place;
    fill_window(game);
    wake_inhabitants(game, false);
}

/// Prepares everything for a hero who comes to a land.
pub(crate) fn arrive(game: &mut Game<'_>, hooks: &mut impl PreOverworldHooks) {
    let Some(visit) = &mut game.bytes_mut().lands.visit else {
        return;
    };
    if !core::mem::take(&mut visit.arriving) {
        return;
    }
    let place = visit.arrival.place;
    for flag in [
        at::PLAYER_IS_INDOORS,
        at::HDR_DUNGEON_DARK_WITH_LANTERN,
        at::OVERWORLD_FIXED_COLOR_PLUSMINUS,
        at::BLEND_CONTROL,
        at::BLEND_LAYERS,
        at::WINDOWED_VISIBLE_LAYERS,
        at::WINDOWED_BLEND_LAYERS,
        at::MOSAIC,
        at::MOSAIC_LEVEL,
        at::DUNG_UNK6,
        at::DUNG_WANT_LIGHTS_OUT,
        at::DUNG_HDR_COLLISION,
        at::IS_STANDING_IN_DOORWAY,
        at::BUTTON_MASK_B_Y,
        at::BUTTON_B_FRAMES,
        at::LINK_CANT_CHANGE_DIRECTION,
        at::LINK_SPEED_SETTING,
        at::LINK_SPEED_MODIFIER,
        at::LINK_IS_ON_LOWER_LEVEL,
        at::LINK_IS_ON_LOWER_LEVEL_MIRROR,
        at::LINK_VISIBILITY_STATUS,
        at::DRAW_WATER_RIPPLES_OR_GRASS,
        at::FLAG_IS_LINK_IMMOBILIZED,
        at::LINK_DISABLE_SPRITE_DAMAGE,
        at::DEATH_VAR4,
        at::DEATH_VAR5,
    ] {
        game.set_u8(flag, 0);
    }
    for word in [
        at::OVERWORLD_SCREEN_INDEX,
        at::OVERWORLD_AREA_INDEX,
        at::DUNGEON_ROOM_INDEX,
        at::DUNG_SAVEGAME_STATE_BITS,
        at::NUM_MEMORIZED_TILES,
        at::OVERWORLD_OFFSET_BASE_X,
        at::OVERWORLD_OFFSET_BASE_Y,
        at::BG1_X_OFFSET,
        at::BG1_Y_OFFSET,
        at::LINK_Z_COORD,
    ] {
        game.set_u16(word, 0);
    }
    game.set_u16(at::CUR_PALACE_INDEX_X2, 0xff);
    game.set_u8(at::LINK_NUM_KEYS, 0xff);
    hooks.initialize_tilesets(game);
    hooks.initialize_follower(game);
    hooks.reload_overworld_sprites(game);
    hooks.reset_torch_background_and_player(game);
    // The quest's land says who lives there, not the list of area 0.
    game.bytes_at_mut(at::SPRITE_WHERE_IN_ROOM, 0x1000).fill(0);
    game.set_u16(at::SPRCOLL_X_BASE, 0);
    game.set_u16(at::SPRCOLL_Y_BASE, 0);
    game.set_u16(at::SPRCOLL_X_SIZE, 0xffff);
    game.set_u16(at::SPRCOLL_Y_SIZE, 0xffff);
    const EIGHTS: u16 = !7;
    let mask = ((WINDOW - 1) * TILE_SIZE) as u16;
    game.set_u16(at::TILEMAP_LOCATION_CALC_MASK, EIGHTS);
    game.set_u16(at::OVERWORLD_OFFSET_MASK_Y, mask);
    game.set_u16(at::OVERWORLD_OFFSET_MASK_X, mask >> 3);
    // Text and characters; the land lies behind them.
    const SHOWN: u8 = 0x14;
    game.set_u8(at::VISIBLE_LAYERS, SHOWN);
    game.set_u8(at::BLEND_MODE, 0x20);
    game.set_u8(at::LAYER_MODE, 9);
    game.set_u8(at::SAVED_MODULE_FOR_MENU, 9);
    game.set_u8(at::BRIGHTNESS, 0);
    let (x, y) = game.memory().near_place(place).expect("the window is here");
    for (across, down) in [
        (at::LINK_X_COORD, at::LINK_Y_COORD),
        (at::LINK_X_COORD_CACHED, at::LINK_Y_COORD_CACHED),
        (at::LINK_X_COORD_PREV, at::LINK_Y_COORD_PREV),
    ] {
        game.set_u16(across, x);
        game.set_u16(down, y);
    }
    move_camera(game);
    fill_window(game);
    wake_inhabitants(game, true);
}

/// Runs once the hero has moved: solid characters stop them, and the camera
/// comes along.
pub(crate) fn follow_hero(game: &mut Game<'_>) {
    // Being brought back out of water or a pit is no walk.
    if game.get_u8(at::SUBMODULE_INDEX) == 0 {
        stop_at_solids(game);
    }
    move_camera(game);
}

fn stop_at_solids(game: &mut Game<'_>) {
    let state = game.memory();
    let solids = state.solid_characters(None);
    let Some(visit) = state.lands.visit.as_ref().filter(|_| !solids.is_empty()) else {
        return;
    };
    let now = state.hero_place();
    let place = crate::bodies::stop_at(&solids, visit.before, now);
    if place != now {
        let (x, y) = state.near_place(place).expect("the hero was just there");
        game.set_u16(at::LINK_X_COORD, x);
        game.set_u16(at::LINK_Y_COORD, y);
    }
}

/// Moves the camera to the hero, but not beyond the land's bounds.
fn move_camera(game: &mut Game<'_>) {
    const HERO: [i64; 2] = [8, 12];
    let (x, y) = game.memory().hero_place();
    let bounds = game.memory().land().and_then(Land::bounds);
    let reach = [
        [i64::from(game.side_reach(0)); 2],
        [game.reach_above(), game.reach_below()].map(i64::from),
    ];
    let start = |axis: usize, place: i64| {
        let wanted = place + HERO[axis] - PICTURE[axis] / 2;
        let Some(bounds) = &bounds else {
            return wanted;
        };
        let first = bounds[axis].start * TILE_SIZE + reach[axis][0];
        let last = bounds[axis].end * TILE_SIZE - PICTURE[axis] - reach[axis][1];
        if first > last {
            (first + last) / 2
        } else {
            wanted.clamp(first, last)
        }
    };
    let (left, top) = game.memory().origin();
    let (x, y) = ((start(0, x) - left) as u16, (start(1, y) - top) as u16);
    for place in [
        at::BACK_SCROLL_X,
        at::BACK_SCROLL_X_SHOWN,
        at::FRONT_SCROLL_X,
    ] {
        game.set_u16(place, x);
    }
    for place in [
        at::BACK_SCROLL_Y,
        at::BACK_SCROLL_Y_SHOWN,
        at::FRONT_SCROLL_Y,
    ] {
        game.set_u16(place, y);
    }
}

fn keep_window_near(game: &mut Game<'_>) {
    let steps = |place: Field| {
        let place = game.get_u16(place);
        if COMFORTABLE.contains(&place) {
            0
        } else {
            (i64::from(place) - MIDDLE).div_euclid(MOVE)
        }
    };
    let (across, down) = (steps(at::LINK_X_COORD), steps(at::LINK_Y_COORD));
    if (across, down) != (0, 0) {
        game.bytes_mut().move_land_window(across, down);
    }
}

/// Gives the engine's tools the tiles around the hero.
fn fill_window(game: &mut Game<'_>) {
    let state = game.memory();
    let Some((land, visit)) = state.land().zip(state.lands.visit.as_ref()) else {
        return;
    };
    let (column, row) = tile_of(state.hero_place());
    let first = (column - WINDOW / 2, row - WINDOW / 2);
    if visit.window.first == Some(first) {
        return;
    }
    let mut tiles = vec![0; (WINDOW * WINDOW) as usize];
    for row in first.1..first.1 + WINDOW {
        for column in first.0..first.0 + WINDOW {
            tiles[cell_of((column, row))] = land.tile((column, row));
        }
    }
    if let Some(past) = state.lands.pasts.get(&visit.arrival.land) {
        for column in first.0..first.0 + WINDOW {
            let rows = (column, first.1)..(column, first.1 + WINDOW);
            for (&place, &tile) in past.changes.range(rows) {
                tiles[cell_of(place)] = tile;
            }
        }
    }
    let blocks: Vec<_> = tiles
        .iter()
        .map(|&tile| land.look(tile).ground.block())
        .collect();
    for (cell, &block) in blocks.iter().enumerate() {
        OVERWORLD_MAP16.write(game, TileWordIndex::new(cell), block);
    }
    let visit = game.bytes_mut().lands.visit.as_mut();
    visit.expect("still there").window = Window {
        first: Some(first),
        tiles,
        blocks,
    };
}

/// The part of the land in the picture, with a margin, in dots.
fn picture_area(game: &Game<'_>, margin: i64) -> [Range<i64>; 2] {
    let (x, y) = game.memory().camera_place();
    let side = i64::from(game.side_reach(0)) + margin;
    let above = i64::from(game.reach_above()) + margin;
    let below = i64::from(game.reach_below()) + margin;
    [
        x - side..x + PICTURE[0] + side,
        y - above..y + PICTURE[1] + below,
    ]
}

fn contains(area: &[Range<i64>; 2], (x, y): WidePlace) -> bool {
    area[0].contains(&x) && area[1].contains(&y)
}

/// Whoever lives just outside the picture appears there, and on arrival also
/// whoever lives in it.
fn wake_inhabitants(game: &mut Game<'_>, all: bool) {
    const FALLEN_ASLEEP: u16 = 0xffff;
    const NEW: u8 = 8;
    let Some((land, id)) = game.memory().land().zip(game.memory().current_land()) else {
        return;
    };
    let near = picture_area(game, NEAR);
    let seen = picture_area(game, TILE_SIZE);
    let tiles = near
        .clone()
        .map(|dots| dots.start.div_euclid(TILE_SIZE)..(dots.end - 1).div_euclid(TILE_SIZE) + 1);
    let visit = game.memory().lands.visit.as_ref();
    let asleep = &visit.expect("the hero is on land").asleep;
    let mut waking = land.inhabitants(tiles);
    waking.retain(|inhabitant| !asleep.contains_key(&inhabitant.number));
    waking.extend(asleep.values());
    for inhabitant in waking {
        let state = game.memory();
        let visit = state.lands.visit.as_ref().expect("the hero is on land");
        if !contains(&near, inhabitant.place)
            || !all && contains(&seen, inhabitant.place)
            || visit.present.contains_key(&inhabitant.number)
            || state.is_gone(id, inhabitant.number)
        {
            continue;
        }
        for number in 0..game.group_count() {
            let group = game.enter_group(number);
            // Leave room for what appears later: prizes, thrown things.
            let free =
                (0..crate::groups::FILLED_SLOTS).find(|&slot| game.sprite(slot).state() == 0);
            if let Some(slot) = free {
                game.sprite_mut(slot).set_scratch_n_word(FALLEN_ASLEEP);
                game.set_sprite_kind(slot, inhabitant.kind);
                game.set_sprite_state(slot, NEW);
                game.set_sprite_floor(slot, 0);
                game.set_sprite_subtype(slot, 0);
                game.set_sprite_death_action(slot, 0);
                game.bytes_mut().place_character(slot, inhabitant.place);
            }
            game.leave_group(group);
            if let Some(slot) = free {
                let present = Present {
                    group: number,
                    slot,
                    kind: inhabitant.kind,
                    place: inhabitant.place,
                    returns: inhabitant.returns,
                };
                let visit = game.bytes_mut().lands.visit.as_mut();
                let visit = visit.expect("still there");
                visit.present.insert(inhabitant.number, present);
                visit.asleep.remove(&inhabitant.number);
                break;
            }
        }
    }
}

/// Runs after each turn: keeps what the turn did to the land.
pub(crate) fn end_turn(game: &mut Game<'_>) {
    let Some(visit) = &game.memory().lands.visit else {
        return;
    };
    if visit.arriving || visit.window.first.is_none() {
        return;
    }
    keep_changed_tiles(game);
    keep_missing_inhabitants(game);
    remember_firm_ground(game);
}

fn keep_changed_tiles(game: &mut Game<'_>) {
    let state = game.memory();
    let visit = state.lands.visit.as_ref().expect("the hero is on land");
    let window = &visit.window;
    let (id, first) = (visit.arrival.land, window.first.expect("a full window"));
    let changed: Vec<_> = window
        .blocks
        .iter()
        .enumerate()
        .filter(|&(cell, &block)| OVERWORLD_MAP16.read(game, TileWordIndex::new(cell)) != block)
        .map(|(cell, _)| cell)
        .collect();
    for cell in changed {
        let (column, row) = (cell as i64 % WINDOW, cell as i64 / WINDOW);
        let place = (
            first.0 + (column - first.0).rem_euclid(WINDOW),
            first.1 + (row - first.1).rem_euclid(WINDOW),
        );
        let state = game.bytes_mut();
        let Some((tile, look)) = state.land_tile(place).zip(state.land_look(place)) else {
            continue;
        };
        let after = look.becomes.unwrap_or(tile);
        // This also puts back the block of a tile that stays.
        state.set_land_tile(id, place, after);
        if after != tile {
            let quest = state.quest();
            quest.on_tile_worked(state, Arrival { land: id, place }, tile);
        }
    }
}

/// Whether an inhabitant is still in their slot of the entered group.
fn character_is(game: &Game<'_>, present: &Present) -> bool {
    let character = game.sprite(present.slot);
    character.state() != 0 && character.kind() == present.kind
}

fn keep_missing_inhabitants(game: &mut Game<'_>) {
    let awake = picture_area(game, FAR);
    let visit = game.memory().lands.visit.as_ref();
    let present: Vec<_> = visit
        .expect("the hero is on land")
        .present
        .iter()
        .map(|(&number, &present)| (number, present))
        .collect();
    let id = game.memory().current_land().expect("a land");
    for (number, mut present) in present {
        let group = game.enter_group(present.group);
        let here = character_is(game, &present);
        if here {
            present.place = game.memory().character_place(present.slot);
        }
        // Whoever is left far behind makes room for those ahead.
        let here = here && contains(&awake, present.place);
        if !here && character_is(game, &present) {
            game.set_sprite_state(present.slot, 0);
        }
        game.leave_group(group);
        let state = game.bytes_mut();
        let visit = state.lands.visit.as_mut().expect("the hero is on land");
        if here {
            visit.present.insert(number, present);
            continue;
        }
        visit.present.remove(&number);
        if present.returns {
            continue;
        }
        if contains(&awake, present.place) {
            state.set_gone(id, number, true);
            continue;
        }
        // One who was out of sight only fell asleep.
        let sleeper = Inhabitant {
            number,
            kind: present.kind,
            place: present.place,
            returns: false,
        };
        visit.asleep.insert(number, sleeper);
    }
}

/// The hero comes back here after falling into a pit.
fn remember_firm_ground(game: &mut Game<'_>) {
    const FEET: [(i64, i64); 4] = [(1, 9), (14, 9), (1, 22), (14, 22)];
    if game.get_u8(at::SUBMODULE_INDEX) != 0
        || game.get_u8(at::LINK_PLAYER_HANDLER_STATE) != 0
        || game.get_u8(at::MAIN_MODULE_INDEX) != 9
    {
        return;
    }
    let state = game.memory();
    let (x, y) = state.hero_place();
    let firm = FEET.iter().all(|(across, down)| {
        let look = state.land_look(tile_of((x + across, y + down)));
        look.is_some_and(|look| look.ground.is_firm())
    });
    if firm {
        for (from, to) in [
            (at::LINK_X_COORD, at::LINK_X_COORD_CACHED),
            (at::LINK_Y_COORD, at::LINK_Y_COORD_CACHED),
        ] {
            let place = game.get_u16(from);
            game.set_u16(to, place);
        }
        let facing = game.get_u8(at::LINK_DIRECTION_FACING);
        game.set_u8(at::LINK_DIRECTION_FACING_CACHED, facing);
        game.bytes_mut()
            .fill_field(at::LINK_DIRECTION_FACING_CACHED + 1, 4, 0);
    }
}
