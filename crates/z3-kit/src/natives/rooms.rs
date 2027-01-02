//! Rooms and hills that work against the hero: things that fall, fly, open up
//! or appear.
//!
//! Each of them is one of the game's unseen controllers, `k`, that stands
//! somewhere and counts in its own fields. A quest says who appears. One that
//! is done sets its controller's kind to 0.

use z3_engine::characters::sprite::{Sprite, SpriteHooks, SpriteSpawnInfo};
use z3_engine::fields::{self as at, Field};
use z3_engine::game::Game;
use z3_engine::scenes::QuestScenes;
use z3_engine::state::position::SplitCoordinate;

use crate::stage::Host;

/// Where the one is who lets something appear.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SpawnInfo {
    pub overlord_x: u16,
    pub overlord_y: u16,
}

/// What the traps ask the game for.
pub trait RoomHooks {
    fn random_number(&mut self, game: &mut Game<'_>) -> u8;

    fn spawn_sprite(
        &mut self,
        game: &mut Game<'_>,
        source: usize,
        sprite_type: u8,
        highest_slot: usize,
    ) -> Option<(usize, SpawnInfo)>;

    fn tile_attribute(&mut self, game: &mut Game<'_>, floor: u8, x: &mut u16, y: u16) -> u8;
    fn garnish_alloc(&mut self, game: &mut Game<'_>) -> Option<usize>;
    fn calculate_sfx_pan(&mut self, game: &mut Game<'_>, x: u8) -> u8;
    fn queue_sfx2_with_pan(&mut self, game: &mut Game<'_>, sprite: usize, sfx: u8);
    fn queue_sfx3_with_pan(&mut self, game: &mut Game<'_>, sprite: usize, sfx: u8);
}

impl<S: QuestScenes> RoomHooks for Host<'_, S> {
    fn random_number(&mut self, game: &mut Game<'_>) -> u8 {
        z3_engine::turn::misc::get_random_number(game)
    }

    fn spawn_sprite(
        &mut self,
        game: &mut Game<'_>,
        source: usize,
        sprite_type: u8,
        highest_slot: usize,
    ) -> Option<(usize, SpawnInfo)> {
        let mut info = SpriteSpawnInfo::default();
        let slot = Sprite::new(game.bytes_mut(), self).sprite_spawn_dynamically_ex(
            source,
            sprite_type,
            &mut info,
            highest_slot as i32,
        );
        let place = SpawnInfo {
            overlord_x: info.r5_overlord_x,
            overlord_y: info.r7_overlord_y,
        };
        usize::try_from(slot).ok().map(|slot| (slot, place))
    }

    fn tile_attribute(&mut self, game: &mut Game<'_>, floor: u8, x: &mut u16, y: u16) -> u8 {
        Sprite::new(game.bytes_mut(), self).get_tile_attribute(floor, x, y)
    }

    fn garnish_alloc(&mut self, game: &mut Game<'_>) -> Option<usize> {
        game.garnishes().find_free_slot()
    }

    fn calculate_sfx_pan(&mut self, game: &mut Game<'_>, x: u8) -> u8 {
        z3_engine::turn::misc::calculate_sfx_pan_arbitrary(game, x)
    }

    fn queue_sfx2_with_pan(&mut self, game: &mut Game<'_>, sprite: usize, sfx: u8) {
        self.sprite_sfx2_with_pan(game, sprite, sfx);
    }

    fn queue_sfx3_with_pan(&mut self, game: &mut Game<'_>, sprite: usize, sfx: u8) {
        self.sprite_sfx3_with_pan(game, sprite, sfx);
    }
}

#[inline]
fn read_index(game: &Game<'_>, base: Field, index: usize) -> u8 {
    game.get_u8(base + index)
}

#[inline]
fn write_index(game: &mut Game<'_>, base: Field, index: usize, value: u8) {
    game.set_u8(base + index, value);
}

#[inline]
fn add_i8(value: u16, offset: i8) -> u16 {
    value.wrapping_add(offset as i16 as u16)
}

#[must_use]
pub fn get_x(game: &Game<'_>, k: usize) -> u16 {
    game.controller(k).x()
}

#[must_use]
pub fn get_y(game: &Game<'_>, k: usize) -> u16 {
    game.controller(k).y()
}

pub fn set_x(game: &mut Game<'_>, k: usize, value: u16) {
    game.controller_mut(k).set_x(value);
}

pub fn set_y(game: &mut Game<'_>, k: usize, value: u16) {
    game.controller_mut(k).set_y(value);
}

fn sprite_set_x(game: &mut Game<'_>, k: usize, value: u16) {
    SplitCoordinate::new(at::SPRITE_X_LO, at::SPRITE_X_HI).set_pixels(game, k, value);
}

fn sprite_set_y(game: &mut Game<'_>, k: usize, value: u16) {
    SplitCoordinate::new(at::SPRITE_Y_LO, at::SPRITE_Y_HI).set_pixels(game, k, value);
}

/// What is on the screen is no farther than this from its corner.
const ON_SCREEN: u16 = u8::MAX as u16;
/// All places for characters, and the highest that most traps use.
const SLOTS: usize = 16;
const HIGHEST: usize = SLOTS - 1;
const HIGHEST_OF_TRAPS: usize = 12;
/// More of a kind do not come.
const MOST: usize = 5;
/// A trap that is ready has this much time left, and then starts over.
const READY: u8 = 128;
const AGAIN: u8 = READY - 1;
const SOUND_OF_A_FALL: u8 = 0x20;

/// How many of a kind there are.
fn count_of(game: &Game<'_>, kind: u8) -> usize {
    let is_one = |slot: &usize| {
        read_index(game, at::SPRITE_STATE, *slot) != 0
            && read_index(game, at::SPRITE_TYPE, *slot) == kind
    };
    (0..SLOTS).filter(is_one).count()
}

/// Whether the hero is closer to a trap than so many dots.
fn is_hero_near(game: &Game<'_>, k: usize, reach: u16) -> bool {
    let near = |own: u16, hero: u16| own.wrapping_sub(hero).wrapping_add(reach) < reach * 2;
    near(get_x(game, k), game.hero().x) && near(get_y(game, k), game.hero().y)
}

/// Boulders come down a mountain from above, now and then.
pub fn boulders(game: &mut Game<'_>, hooks: &mut impl RoomHooks, kind: u8) {
    /// Turns from one to the next.
    const WAIT: u8 = 64;
    /// How far from the left of the screen one comes at least, and how many
    /// dots farther at most.
    const LEFT: u16 = 64;
    const WIDE: u8 = 128;
    const ABOVE: u16 = 0x30;
    if game.scene().indoors != 0
        || game.cast().boulders_fall == 0
        || game.scene().step | game.cast().are_paused != 0
    {
        return;
    }
    let counter = game.cast().boulder_delay.wrapping_add(1);
    game.cast_mut().boulder_delay = counter;
    if !counter.is_multiple_of(WAIT) {
        return;
    }
    let [_, screen] = game.camera().back_y.to_le_bytes();
    let [_, region] = game.cast().region_y.to_le_bytes();
    let vertical_delta = screen.wrapping_sub(region).wrapping_sub(2);
    if (vertical_delta as i8) < 0 {
        return;
    }
    if let Some((j, _)) = hooks.spawn_sprite(game, 0, kind, HIGHEST) {
        let x = game
            .camera()
            .back_x
            .wrapping_add(u16::from(hooks.random_number(game) % WIDE))
            .wrapping_add(LEFT);
        sprite_set_x(game, j, x);
        sprite_set_y(game, j, game.camera().back_y.wrapping_sub(ABOVE));
        write_index(game, at::SPRITE_FLOOR, j, 0);
        write_index(game, at::SPRITE_D, j, 0);
        write_index(game, at::SPRITE_Z, j, 0);
    }
}

const AMBUSH_X: [i8; 4] = [0, 0, -48, 48];
const AMBUSH_Y: [i8; 4] = [-40, 56, 8, 8];
const AMBUSH_DELAY: [u8; 4] = [0x30, 0x50, 0x70, 0x90];

/// Four come out of nowhere around a hero who steps here.
pub fn ambush(game: &mut Game<'_>, hooks: &mut impl RoomHooks, k: usize, kind: u8) {
    const NEAR: u16 = 24;
    const HARMLESS: u8 = 3;
    if !is_hero_near(game, k, NEAR) {
        return;
    }
    game.set_controller_kind(k, 0);
    game.cast_mut().counter = AMBUSH_X.len() as u8 - 1;
    loop {
        let i = usize::from(game.cast().counter);
        let Some((j, _)) = hooks.spawn_sprite(game, k, kind, HIGHEST_OF_TRAPS) else {
            return;
        };
        sprite_set_x(game, j, add_i8(game.hero().x, AMBUSH_X[i]));
        sprite_set_y(game, j, add_i8(game.hero().y, AMBUSH_Y[i]));
        write_index(game, at::SPRITE_DELAY_MAIN, j, AMBUSH_DELAY[i]);
        write_index(game, at::SPRITE_FLOOR, j, game.controller_floor(k));
        write_index(game, at::SPRITE_E, j, 1);
        write_index(game, at::SPRITE_FLAGS2, j, HARMLESS);
        write_index(game, at::SPRITE_D, j, 2);
        let next = (i as u8).wrapping_sub(1);
        game.cast_mut().counter = next;
        if (next as i8) < 0 {
            break;
        }
    }
}

/// Sets off the traps of a room, such as [`falls_in`], once the hero is near.
pub fn tripwire(game: &mut Game<'_>, k: usize) {
    const NEAR: u16 = 32;
    if is_hero_near(game, k, NEAR) {
        game.set_controller_kind(k, 0);
        game.room_mut().trap_is_sprung = game.room().trap_is_sprung.wrapping_add(1);
    }
}

const HOLE_X: [i8; 8] = [-4, -2, 0, 2, 4, 6, 8, 12];

/// Small ones stream out of a hole in the wall, once it is open.
pub fn cracks_open(game: &mut Game<'_>, hooks: &mut impl RoomHooks, k: usize, kind: u8) {
    /// From the corner to the middle of a tile.
    const MIDDLE: u8 = 8;
    /// The engine's number of a wall with a hole in it.
    const HOLE: u8 = 0x82;
    /// They come while so many turns are left, each so long after the last.
    const LASTS: u8 = 0x18;
    const APART: u8 = 4;
    const SPEED: u8 = 16;
    /// How the engine shows them, and how hard they hit.
    const PARTS: u8 = 32;
    const COLORS: u8 = 13;
    const WAIT: u8 = 48;
    const BLOW: u8 = 3;
    let timer = game.controller_timer(k).wrapping_sub(1);
    game.set_controller_timer(k, timer);
    let mut x = get_x(game, k).wrapping_add(MIDDLE.into());
    let y = get_y(game, k).wrapping_add(MIDDLE.into());
    if hooks.tile_attribute(game, game.controller_floor(k), &mut x, y) != HOLE
        || timer >= LASTS
        || !timer.is_multiple_of(APART)
    {
        return;
    }
    if let Some((j, info)) = hooks.spawn_sprite(game, k, kind, HIGHEST_OF_TRAPS) {
        let offset = HOLE_X[usize::from(hooks.random_number(game)) % HOLE_X.len()];
        sprite_set_x(
            game,
            j,
            add_i8(info.overlord_x, offset).wrapping_add(MIDDLE.into()),
        );
        let [low, high] = info.overlord_y.to_le_bytes();
        write_index(game, at::SPRITE_Y_LO, j, low.wrapping_add(MIDDLE));
        write_index(game, at::SPRITE_Y_HI, j, high);
        write_index(game, at::SPRITE_FLOOR, j, game.controller_floor(k));
        write_index(game, at::SPRITE_FLAGS4, j, 1);
        write_index(game, at::SPRITE_E, j, 1);
        write_index(game, at::SPRITE_IGNORE_PROJECTILE, j, 1);
        write_index(game, at::SPRITE_Y_VEL, j, SPEED);
        write_index(game, at::SPRITE_FLAGS2, j, PARTS);
        write_index(game, at::SPRITE_CEL_FLAGS, j, COLORS);
        let subtype = hooks.random_number(game);
        write_index(game, at::SPRITE_SUBTYPE2, j, subtype);
        write_index(game, at::SPRITE_DELAY_MAIN, j, WAIT);
        write_index(game, at::SPRITE_BUMP_DAMAGE, j, BLOW);
    }
}

const CASTERS_X: [i8; 4] = [48, -48, 0, 0];
const CASTERS_Y: [i8; 4] = [16, 16, 64, -32];
const CASTERS_DELAY: [u8; 4] = [0, 16, 32, 48];

/// Four appear around the hero one after the other, again and again.
pub fn casters(game: &mut Game<'_>, hooks: &mut impl RoomHooks, k: usize, kind: u8) {
    let timer = game.controller_timer(k);
    if timer != READY {
        if game.scene().frame & 1 != 0 {
            game.set_controller_timer(k, timer.wrapping_sub(1));
        }
        return;
    }
    game.set_controller_timer(k, AGAIN);
    for i in (0..CASTERS_X.len()).rev() {
        if let Some((j, _)) = hooks.spawn_sprite(game, k, kind, HIGHEST_OF_TRAPS) {
            sprite_set_x(game, j, add_i8(game.hero().x, CASTERS_X[i]));
            sprite_set_y(game, j, add_i8(game.hero().y, CASTERS_Y[i]));
            write_index(game, at::SPRITE_DELAY_MAIN, j, CASTERS_DELAY[i]);
            write_index(game, at::SPRITE_FLOOR, j, game.controller_floor(k));
            write_index(game, at::SPRITE_B, j, 1);
        }
    }
    game.cast_mut().counter = u8::MAX;
}

/// The next tile of a floor gets up.
pub fn flying_tile(
    game: &mut Game<'_>,
    hooks: &mut impl RoomHooks,
    k: usize,
    kind: u8,
    places: [&[u8]; 2],
) -> Option<usize> {
    const PARTS: u8 = 4;
    const BLOW: u8 = 4;
    /// What touches it breaks it.
    const BREAKS: u8 = 8;
    /// How much higher than its place it is shown.
    const UP: u8 = 8;
    let (j, _) = hooks.spawn_sprite(game, k, kind, HIGHEST)?;
    write_index(game, at::SPRITE_E, j, 1);
    let i = usize::from(game.controller_scratch_a(k));
    write_index(game, at::SPRITE_X_LO, j, places[0][i]);
    write_index(game, at::SPRITE_Y_LO, j, places[1][i].wrapping_sub(UP));
    write_index(game, at::SPRITE_Y_HI, j, game.controller_y_high(k));
    write_index(game, at::SPRITE_X_HI, j, game.controller_x_high(k));
    write_index(game, at::SPRITE_FLOOR, j, game.controller_floor(k));
    write_index(game, at::SPRITE_FLAGS5, j, 0);
    write_index(game, at::SPRITE_HEALTH, j, 0);
    game.set_sprite_deflection_bits(j, BREAKS);
    write_index(game, at::SPRITE_FLAGS2, j, PARTS);
    write_index(game, at::SPRITE_CEL_FLAGS, j, 1);
    write_index(game, at::SPRITE_BUMP_DAMAGE, j, BLOW);
    Some(j)
}

/// The tiles of a floor get up one by one and fly at the hero. Their places
/// are within the screen, across and down.
pub fn flying_tiles(
    game: &mut Game<'_>,
    hooks: &mut impl RoomHooks,
    k: usize,
    kind: u8,
    places: [&[u8]; 2],
) {
    /// Turns from one to the next.
    const WAIT: u8 = 96;
    let x = get_x(game, k).wrapping_sub(game.camera().back_x);
    let y = get_y(game, k).wrapping_sub(game.camera().back_y);
    if x.max(y) > ON_SCREEN {
        return;
    }
    let timer = game.controller_timer(k).wrapping_sub(1);
    game.set_controller_timer(k, timer);
    if timer != READY {
        return;
    }
    if flying_tile(game, hooks, k, kind, places).is_none() {
        game.set_controller_timer(k, READY + 1);
        return;
    }
    let count = game.controller_scratch_a(k).wrapping_add(1);
    game.set_controller_scratch_a(k, count);
    if usize::from(count) != places[0].len() {
        game.set_controller_timer(k, READY + WAIT);
    } else {
        game.set_controller_kind(k, 0);
    }
}

const DIVER_POSES: [u8; 4] = [2, 3, 0, 1];
const WORDS: usize = 3;

/// Someone shoots out of the wall now and then, towards `way`, unless there are
/// too many of `few` already.
pub fn out_of_the_wall(
    game: &mut Game<'_>,
    hooks: &mut impl RoomHooks,
    k: usize,
    [kind, few, way]: [u8; WORDS],
) {
    /// Turns from one to the next, and how many more at most.
    const WAIT: u8 = 96;
    const MORE: u8 = 32;
    const COMES: u8 = 32;
    let subtype = way;
    game.cast_mut().counter = subtype;
    let timer = game.controller_timer(k);
    if timer != READY {
        game.set_controller_timer(k, timer.wrapping_sub(1));
        return;
    }
    let delay = (hooks.random_number(game) % MORE).wrapping_add(WAIT);
    game.set_controller_timer(k, delay);
    if count_of(game, few) >= MOST {
        return;
    }
    if let Some((j, info)) = hooks.spawn_sprite(game, k, kind, HIGHEST_OF_TRAPS) {
        sprite_set_x(game, j, info.overlord_x);
        sprite_set_y(game, j, info.overlord_y);
        write_index(game, at::SPRITE_FLOOR, j, game.controller_floor(k));
        write_index(game, at::SPRITE_DELAY_MAIN, j, COMES);
        write_index(game, at::SPRITE_D, j, subtype);
        write_index(game, at::SPRITE_A, j, DIVER_POSES[usize::from(subtype)]);
    }
}

/// A tile of the floor falls down.
pub fn falling_tile(game: &mut Game<'_>, hooks: &mut impl RoomHooks, k: usize) {
    /// The engine's number of it, and its sound.
    const FALLING_TILE: u8 = 3;
    const SOUND: u8 = 0x1f;
    const LASTS: u8 = 31;
    const TILE: u16 = 16;
    let Some(j) = hooks.garnish_alloc(game) else {
        return;
    };
    game.set_garnish_kind(j, FALLING_TILE);
    game.set_garnish_x_high(j, game.controller_x_high(k));
    game.set_garnish_x_low(j, game.controller_x_low(k));
    let pan = hooks.calculate_sfx_pan(game, game.garnish_x_low(j));
    game.sounds_mut().effect_a = pan | SOUND;
    let [low, high] = get_y(game, k).wrapping_add(TILE).to_le_bytes();
    game.set_garnish_y_low(j, low);
    game.set_garnish_y_high(j, high);
    game.set_garnish_countdown(j, LASTS);
    game.set_garnish_active_marker(LASTS);
}

const STEP_X: [i8; 4] = [16, -16, 0, 0];
const STEP_Y: [i8; 4] = [0, 0, 16, -16];

/// The floor falls away along a path of so many steps: right, left, down and up.
pub fn crumbling_floor(
    game: &mut Game<'_>,
    hooks: &mut impl RoomHooks,
    k: usize,
    path: &[u8],
    length: u8,
) {
    /// Turns from one tile to the next.
    const WAIT: u8 = 16;
    /// The path ends with this. What the original adds then takes the place out
    /// of the room.
    const END: u8 = 0xff;
    const AWAY: (u16, u16) = (0x0c1a, 0xbb66);
    let timer = game.controller_timer(k);
    if timer != 0 {
        if game.controller_scratch_c(k) != 0 {
            game.set_controller_timer(k, timer.wrapping_sub(1));
            return;
        }
        let x = get_x(game, k).wrapping_sub(game.camera().back_x);
        let y = get_y(game, k).wrapping_sub(game.camera().back_y);
        if x.max(y) <= ON_SCREEN {
            let value = game.controller_scratch_c(k).wrapping_add(1);
            game.set_controller_scratch_c(k, value);
        }
        return;
    }

    game.set_controller_timer(k, WAIT);
    falling_tile(game, hooks, k);
    let step = game.controller_scratch_a(k);
    game.set_controller_scratch_a(k, step.wrapping_add(1));
    if step == length {
        game.set_controller_kind(k, 0);
    }
    let command = path[usize::from(step)];
    if command == END {
        set_x(game, k, get_x(game, k).wrapping_add(AWAY.0));
        set_y(game, k, get_y(game, k).wrapping_add(AWAY.1));
    } else {
        set_x(
            game,
            k,
            add_i8(get_x(game, k), STEP_X[usize::from(command)]),
        );
        set_y(
            game,
            k,
            add_i8(get_y(game, k), STEP_Y[usize::from(command)]),
        );
    }
}

/// Someone drops onto the hero, again and again.
pub fn from_above(game: &mut Game<'_>, hooks: &mut impl RoomHooks, k: usize, kind: u8) {
    const HEIGHT: u8 = 208;
    let timer = game.controller_timer(k);
    if timer != READY {
        if game.scene().frame & 1 == 0 {
            game.set_controller_timer(k, timer.wrapping_sub(1));
        }
        return;
    }
    game.set_controller_timer(k, AGAIN);
    let Some((j, _)) = hooks.spawn_sprite(game, k, kind, HIGHEST_OF_TRAPS) else {
        return;
    };
    sprite_set_x(game, j, game.hero().x);
    sprite_set_y(game, j, game.hero().y);
    write_index(game, at::SPRITE_Z, j, HEIGHT);
    hooks.queue_sfx2_with_pan(game, j, SOUND_OF_A_FALL);
    write_index(game, at::SPRITE_FLOOR, j, game.hero().layer);
}

const DRIP_X: [i8; 4] = [0, 0, -48, 48];
const DRIP_Y: [i8; 4] = [-40, 56, 8, 8];

/// Someone drips down in front of the hero, unless there are too many already.
pub fn drips(game: &mut Game<'_>, hooks: &mut impl RoomHooks, k: usize, kind: u8) {
    const WAIT: u8 = 0xa0;
    const HEIGHT: u8 = 192;
    /// The engine's numbers of the ways that they can go.
    const WAYS: u8 = 16;
    let timer = game.controller_timer(k);
    if timer != 0 {
        game.set_controller_timer(k, timer.wrapping_sub(1));
        return;
    }
    game.set_controller_timer(k, WAIT);
    if count_of(game, kind) >= MOST {
        return;
    }
    if let Some((j, _)) = hooks.spawn_sprite(game, k, kind, HIGHEST_OF_TRAPS) {
        let direction = usize::from(game.hero().facing >> 1);
        sprite_set_x(game, j, add_i8(game.hero().x, DRIP_X[direction]));
        sprite_set_y(game, j, add_i8(game.hero().y, DRIP_Y[direction]));
        write_index(game, at::SPRITE_Z, j, HEIGHT);
        write_index(game, at::SPRITE_FLOOR, j, game.hero().layer);
        write_index(game, at::SPRITE_AI_STATE, j, 2);
        write_index(game, at::SPRITE_E, j, 2);
        write_index(game, at::SPRITE_C, j, 2);
        let heading = WAYS + hooks.random_number(game) % WAYS;
        write_index(game, at::SPRITE_HEAD_DIR, j, heading);
    }
}

/// The floor moves now one way, now another, until the first one here is gone.
pub fn moving_floor(game: &mut Game<'_>, hooks: &mut impl RoomHooks, k: usize) {
    /// The engine's number of someone who is falling apart.
    const BEATEN: u8 = 4;
    /// It stands still for so long, and then moves at least so long, and up to
    /// so much longer.
    const RESTS: u8 = 32;
    const MOVES: u8 = 128;
    const MORE: u8 = 128;
    /// Only across, or also up and down.
    const ACROSS: u8 = 2;
    const ALL_WAYS: u8 = 4;
    if read_index(game, at::SPRITE_STATE, 0) == BEATEN {
        game.set_controller_kind(k, 0);
        at::put_low(1, &mut game.room_mut().floor_moves);
        return;
    }
    if game.controller_scratch_a(k) == 0 {
        let counter = game.controller_timer(k).wrapping_add(1);
        game.set_controller_timer(k, counter);
        if counter == RESTS {
            game.set_controller_timer(k, 0);
            let ways = if game.controller_x_low(k) != 0 {
                ALL_WAYS
            } else {
                ACROSS
            };
            let direction = (hooks.random_number(game) % ways) * 2;
            at::put_low(direction, &mut game.room_mut().floor_moves);
            let delay = (hooks.random_number(game) % MORE).wrapping_add(MOVES);
            game.set_controller_timer(k, delay);
            game.set_controller_scratch_a(k, 1);
        } else {
            at::put_low(1, &mut game.room_mut().floor_moves);
        }
    } else {
        let timer = game.controller_timer(k).wrapping_sub(1);
        game.set_controller_timer(k, timer);
        if timer == 0 {
            game.set_controller_scratch_a(k, 0);
        }
    }
}

const FALL_TURNS: [u8; 8] = [255, 224, 192, 160, 128, 96, 64, 32];

/// Someone falls in once the [`tripwire`] of the room is torn.
pub fn falls_in(game: &mut Game<'_>, hooks: &mut impl RoomHooks, k: usize, kind: u8) {
    const HEIGHT: u8 = 224;
    let x = get_x(game, k).wrapping_sub(game.camera().back_x);
    let y = get_y(game, k).wrapping_sub(game.camera().back_y);
    if x.max(y) > ON_SCREEN {
        return;
    }
    let state = game.controller_scratch_a(k);
    if state == 0 {
        if game.room().trap_is_sprung != 0 {
            game.set_controller_scratch_a(k, 1);
        }
        return;
    }
    game.set_controller_scratch_a(k, state.wrapping_add(1));
    if state != FALL_TURNS[k] {
        return;
    }
    game.set_controller_kind(k, 0);
    let Some((j, info)) = hooks.spawn_sprite(game, k, kind, HIGHEST_OF_TRAPS) else {
        return;
    };
    sprite_set_x(game, j, info.overlord_x);
    sprite_set_y(game, j, info.overlord_y);
    write_index(game, at::SPRITE_Z, j, HEIGHT);
    write_index(game, at::SPRITE_FLOOR, j, game.controller_floor(k));
    write_index(game, at::SPRITE_D, j, 0);
    hooks.queue_sfx2_with_pan(game, j, SOUND_OF_A_FALL);
}

const BALL_X_VEL: [i8; 4] = [24, -24, 0, 0];
const BALL_Y_VEL: [i8; 4] = [0, 0, 24, -24];

/// A ball flies out of the wall.
pub fn cannon_ball(
    game: &mut Game<'_>,
    hooks: &mut impl RoomHooks,
    k: usize,
    x_offset: i16,
    kind: u8,
) {
    const LOWER: u8 = 8;
    /// How the engine shows a large one, and its box.
    const PARTS: u8 = 3;
    const LARGE: u8 = 9;
    /// Turns until walls stop it.
    const FREE: u8 = 64;
    const SOUND: u8 = 7;
    let Some((j, info)) = hooks.spawn_sprite(game, k, kind, HIGHEST) else {
        return;
    };
    sprite_set_x(game, j, info.overlord_x.wrapping_add(x_offset as u16));
    sprite_set_y(game, j, info.overlord_y.wrapping_sub(1));
    let direction = usize::from(game.cast().counter);
    write_index(game, at::SPRITE_X_VEL, j, BALL_X_VEL[direction] as u8);
    write_index(game, at::SPRITE_Y_VEL, j, BALL_Y_VEL[direction] as u8);
    write_index(game, at::SPRITE_FLOOR, j, game.controller_floor(k));
    let special = game.cast().temporary;
    if special != 0 {
        write_index(game, at::SPRITE_AI_STATE, j, special);
        let y = read_index(game, at::SPRITE_Y_LO, j).wrapping_add(LOWER);
        write_index(game, at::SPRITE_Y_LO, j, y);
        write_index(game, at::SPRITE_FLAGS2, j, PARTS);
        write_index(game, at::SPRITE_FLAGS4, j, LARGE);
    }
    write_index(game, at::SPRITE_DELAY_AUX2, j, FREE);
    hooks.queue_sfx3_with_pan(game, j, SOUND);
}

const AROUND_IDX: [u8; 16] = [2, 2, 2, 2, 1, 1, 1, 1, 3, 3, 3, 3, 0, 0, 0, 0];
const AROUND_X: [u8; 16] = [
    64, 96, 144, 176, 240, 240, 240, 240, 176, 144, 96, 64, 0, 0, 0, 0,
];
const AROUND_Y: [u8; 16] = [
    16, 16, 16, 16, 64, 96, 160, 192, 240, 240, 240, 240, 192, 160, 96, 64,
];

/// Balls fly in from all walls.
pub fn cannons_all_around(game: &mut Game<'_>, hooks: &mut impl RoomHooks, k: usize, kind: u8) {
    /// Turns from one to the next.
    const APART: u8 = 16;
    let x = get_x(game, k).wrapping_sub(game.camera().back_x);
    let y = get_y(game, k).wrapping_sub(game.camera().back_y);
    if x.max(y) > ON_SCREEN || !game.scene().frame.is_multiple_of(APART) {
        return;
    }
    game.cast_mut().temporary = 0;
    let choice = usize::from(hooks.random_number(game)) % AROUND_IDX.len();
    game.cast_mut().counter = AROUND_IDX[choice];
    game.set_controller_x_low(k, AROUND_X[choice]);
    game.set_controller_x_high(k, game.cast().room_x_high);
    game.set_controller_y_low(k, AROUND_Y[choice]);
    game.set_controller_y_high(k, game.cast().room_y_high.wrapping_add(1));
    cannon_ball(game, hooks, k, 0, kind);
}

/// Balls roll down, and a large one at times.
pub fn cannons_above(game: &mut Game<'_>, hooks: &mut impl RoomHooks, k: usize, kind: u8) {
    /// No large one comes at once when the hero gets there.
    const LONG: u8 = u8::MAX;
    /// Turns from one to the next, and half the turns to a large one.
    const WAIT: u8 = 56;
    const WAIT_FOR_LARGE: u8 = 160;
    /// The engine's number of what a large one does.
    const LARGE: u8 = 160;
    /// Small ones come down on either side, and large ones between.
    const MIDDLE: i16 = 8;
    let x = get_x(game, k).wrapping_sub(game.camera().back_x);
    if x > ON_SCREEN {
        game.set_controller_timer(k, LONG);
        return;
    }
    let timer = game.controller_timer(k);
    if game.scene().frame & 1 == 0 && timer != 0 {
        game.set_controller_timer(k, timer - 1);
    }
    game.cast_mut().counter = 2;
    game.cast_mut().temporary = 0;
    let counter = game.controller_scratch_a(k).wrapping_sub(1);
    game.set_controller_scratch_a(k, counter);
    if counter as i8 >= 0 {
        return;
    }
    game.set_controller_scratch_a(k, WAIT);
    let x_offset = if game.controller_timer(k) == 0 {
        game.set_controller_timer(k, WAIT_FOR_LARGE);
        game.cast_mut().temporary = LARGE;
        MIDDLE
    } else {
        i16::from(hooks.random_number(game) & 2) * MIDDLE
    };
    cannon_ball(game, hooks, k, x_offset, kind);
}

const SWITCH_TURNS: [u8; 8] = [0x20, 0x30, 0x40, 0x50, 0x60, 0x70, 0x80, 0x90];

/// Someone falls down once the wrong switch is pulled. Returns who.
pub fn falls_on_switch(
    game: &mut Game<'_>,
    hooks: &mut impl RoomHooks,
    k: usize,
    kind: u8,
) -> Option<usize> {
    const HEIGHT: u8 = 192;
    /// It casts a shadow.
    const SHADOW: u8 = 0x10;
    let counter = game.controller_scratch_a(k);
    if counter == 0 {
        if game.cast().bombs_fall != 0 {
            game.set_controller_scratch_a(k, 1);
        }
        return None;
    }
    game.set_controller_scratch_a(k, counter.wrapping_add(1));
    if counter != SWITCH_TURNS[k] {
        return None;
    }
    let (j, info) = hooks.spawn_sprite(game, k, kind, HIGHEST)?;
    sprite_set_x(game, j, info.overlord_x);
    sprite_set_y(game, j, info.overlord_y);
    write_index(game, at::SPRITE_Z, j, HEIGHT);
    write_index(game, at::SPRITE_E, j, HEIGHT);
    let flags = read_index(game, at::SPRITE_FLAGS3, j) | SHADOW;
    write_index(game, at::SPRITE_FLAGS3, j, flags);
    write_index(game, at::SPRITE_FLOOR, j, game.controller_floor(k));
    hooks.queue_sfx2_with_pan(game, j, SOUND_OF_A_FALL);
    game.set_controller_kind(k, 0);
    Some(j)
}
