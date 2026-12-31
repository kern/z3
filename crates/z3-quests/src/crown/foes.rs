//! Everyone in the way: who they are, how they look and what they do.

use std::collections::HashMap;
use std::sync::{Arc, LazyLock};

use z3_engine::artwork::{Depth, Image};
use z3_engine::bodies::Gait;
use z3_engine::characters::CharacterRules;
use z3_engine::fields as at;
use z3_engine::game::Game;
use z3_engine::game_state::GameState;
use z3_engine::land::{Ground, TILE_SIZE, WidePlace};
use z3_engine::numbers::Amount;
use z3_engine::sprite::Sprite;
use z3_engine::sprite_state::{SpriteField, SpriteInitialProperties};

use super::hero::GEAR;
use super::{Scenes, dungeon, fact};
use z3_kit::art;
use z3_kit::dungeon::{self as works, ROOM, Room, corner, fact as kept};
use z3_kit::gear;
use z3_kit::habits::{
    self, Area, Nature, STAGE, chance, fights, go, haunt_shows, haunts_now, set_speed, speed_of,
    throw,
};
use z3_kit::sheet::{FLASHES, flashing, picture};
use z3_kit::sounds;
use z3_kit::stage::{
    self, Body, Host, around, facts, middle_of_character as middle, tile_of, toward, turns,
};
use z3_kit::things::{self, What};

/// What someone does all day.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Act {
    /// Walks around and after the hero, and throws something when in line.
    Walk(Option<What>),
    /// Runs like a crab.
    Scuttle,
    Hop,
    Fly(Option<What>),
    /// Slides across the floor when in line.
    Slide,
    /// Shoots out of its corner when in line. Nothing hurts it.
    Trap,
    /// Comes and goes, and casts spells.
    Phantom,
    Cyclops,
    Bonelord,
    Moth,
    Eye,
    Beast,
    King,
}

struct Kind {
    letter: u8,
    pictures: &'static str,
    /// The bottom of the pictures, in dots below its place.
    bottom: i64,
    health: i64,
    /// How hard its touch is, a class of the engine's.
    touch: u8,
    speed: u8,
    /// From how close it comes after the hero.
    sees: i64,
    act: Act,
}

const fn kind(
    letter: u8,
    pictures: &'static str,
    bottom: i64,
    (health, touch): (i64, u8),
    (speed, sees): (u8, i64),
    act: Act,
) -> Kind {
    Kind {
        letter,
        pictures,
        bottom,
        health,
        touch,
        speed,
        sees,
        act,
    }
}

const KINDS: [Kind; 18] = [
    kind(
        b'r',
        "spitter",
        20,
        (4, 0),
        (12, 80),
        Act::Walk(Some(What::Rock)),
    ),
    kind(
        b'o',
        "boar",
        22,
        (8, 1),
        (14, 96),
        Act::Walk(Some(What::Rock)),
    ),
    kind(b'k', "skeleton", 19, (6, 1), (14, 110), Act::Walk(None)),
    kind(b'm', "mummy", 19, (14, 1), (11, 130), Act::Walk(None)),
    kind(b'g', "guard", 27, (12, 1), (18, 130), Act::Walk(None)),
    kind(b'e', "beetle", 20, (4, 0), (12, 0), Act::Scuttle),
    kind(b'h', "hopper", 16, (6, 0), (20, 100), Act::Hop),
    kind(b'b', "bat", 14, (2, 0), (20, 110), Act::Fly(None)),
    kind(
        b'f',
        "firebat",
        14,
        (4, 1),
        (22, 120),
        Act::Fly(Some(What::Fire)),
    ),
    kind(b'q', "penguin", 24, (8, 1), (10, 90), Act::Slide),
    kind(b't', "trap", 16, (1, 1), (40, 0), Act::Trap),
    kind(b'w', "wizard", 16, (6, 1), (0, 0), Act::Phantom),
    kind(b'Y', "cyclops", 22, (28, 1), (10, 200), Act::Cyclops),
    kind(b'O', "bonelord", 24, (32, 1), (12, 240), Act::Bonelord),
    kind(b'M', "moth", 28, (48, 1), (26, 0), Act::Moth),
    kind(b'I', "eye", 28, (72, 1), (22, 0), Act::Eye),
    kind(b'D', "beast", 44, (80, 2), (8, 0), Act::Beast),
    kind(b'K', "king", 26, (130, 2), (0, 0), Act::King),
];
const TRAP: usize = 10;
const CYCLOPS: usize = 12;
const BONELORD: usize = 13;
const MOTH: usize = 14;
const BEAST: usize = 16;
const KING: usize = 17;
/// Numbers of the kinds that belong to the village.
pub const FOLK: u8 = 32;

fn own(kind: u8) -> Option<&'static Kind> {
    KINDS.get(usize::from(kind))
}

pub fn kind_of(letter: u8) -> Option<u8> {
    let found = KINDS.iter().position(|kind| kind.letter == letter);
    found.map(|kind| kind as u8)
}

/// Whether a room is not solved while they are there.
pub fn counts(kind: u8) -> bool {
    usize::from(kind) < KINDS.len() && usize::from(kind) != TRAP
}

/// Rulers of dungeons, whose health is shown.
pub fn is_boss(kind: u8) -> bool {
    (MOTH..KINDS.len()).contains(&usize::from(kind))
}

pub fn is_strong(kind: u8) -> bool {
    (CYCLOPS..KINDS.len()).contains(&usize::from(kind))
}

pub fn health(kind: u8) -> Option<i64> {
    own(kind).map(|kind| kind.health)
}

/// Half the size of the place where weapons hit someone.
pub fn size(kind: u8) -> i64 {
    match usize::from(kind) {
        BEAST => 30,
        MOTH.. => 22,
        CYCLOPS | BONELORD => 12,
        _ => 8,
    }
}

pub fn stats(kind: u8) -> SpriteInitialProperties {
    /// Numbers of the engine's boxes for hits: 32 by 40, 48 by 48 and 80 by
    /// 48 dots around someone's middle.
    const BOXES: [u8; 3] = [7, 13, 29];
    let Some(own) = own(kind) else {
        return stage::thing();
    };
    SpriteInitialProperties {
        flags4: match usize::from(kind) {
            BEAST => BOXES[2],
            MOTH.. => BOXES[1],
            CYCLOPS | BONELORD => BOXES[0],
            _ => 0,
        },
        ..stage::enemy(own.touch)
    }
}

pub fn rules(kind: u8) -> CharacterRules {
    CharacterRules {
        // The strong ones stand like a rock.
        knockback: if is_strong(kind) || usize::from(kind) == TRAP {
            0
        } else {
            CharacterRules::ORDINARY.knockback
        },
        ..CharacterRules::ORDINARY
    }
}

/// The pictures of those who walk about.
pub fn gait(kind: u8) -> Option<&'static Gait> {
    match own(kind)?.pictures {
        "spitter" | "boar" | "guard" => Some(&Gait::LOOKS_RIGHT),
        "penguin" => Some(&Gait::LOOKS_LEFT),
        "skeleton" | "mummy" | "cyclops" => Some(&Gait::BOTH_SIDES),
        _ => None,
    }
}

/// How many pictures a kind has.
#[cfg(test)]
pub fn pictures(kind: u8) -> usize {
    own(kind).map_or(0, |kind| CAST[kind.pictures][0].len())
}

/// What a hit takes, as worked out when it hit.
pub fn hit_strength(state: &GameState, slot: usize) -> i64 {
    i64::from(state.get_u8(at::SPRITE_HEAD_DIR + slot))
}

// What the fields of a character mean here. The engine leaves the first ones
// alone.
const POWER: SpriteField = SpriteField::HeadDirection;
/// Turns, in twos, that someone stays frozen.
const FROZEN: SpriteField = SpriteField::AnimationClock;
const FACING: SpriteField = SpriteField::ScratchD;
/// Cracks in a mask, and other things to count.
const COUNT: SpriteField = SpriteField::ScratchB;
/// The room where someone belongs, counted from 1.
const HOME: SpriteField = SpriteField::Unknown2;

/// Someone's pictures: as they are, turned around, and frozen.
type Forms = [Body; 3];

static CAST: LazyLock<HashMap<&'static str, Forms>> = LazyLock::new(|| {
    let forms = |kind: &Kind| {
        let body = flashing(kind.pictures);
        let change = |change: fn(&Image) -> Arc<Image>| -> Body {
            body.iter()
                .map(|pose| std::array::from_fn(|flash: usize| change(&pose[flash])))
                .collect()
        };
        let (turned, frozen) = (change(art::turned), change(art::frozen));
        (kind.pictures, [body, turned, frozen])
    };
    KINDS.iter().map(forms).collect()
});

/// Whether the hero is in the same room as someone. Outdoors all are.
fn is_met(game: &Game<'_>, slot: usize) -> bool {
    let state = game.memory();
    dungeon::current(state).is_none_or(|(_, works)| {
        let hero = works.plan.room_at(stage::hero_tile(state));
        home(game, slot)
            .zip(hero)
            .is_some_and(|(own, hero)| own.at == hero.at)
    })
}

/// Rulers wait in the middle of their room, where nobody runs into them at the
/// door.
fn go_home(game: &mut Game<'_>, slot: usize) {
    let Some(room) = home(game, slot) else {
        return;
    };
    let middle = middle_of(room);
    let (x, y) = game.memory().character_place(slot);
    let step = |from: i64, to: i64| from + (to - from).signum();
    let next = (step(x, middle.0), step(y, middle.1));
    game.bytes_mut().place_character(slot, next);
}

/// The room where someone belongs.
fn home(game: &Game<'_>, slot: usize) -> Option<&'static Room> {
    let (_, works) = dungeon::current(game.memory())?;
    let number = usize::from(game.sprite(slot).field(HOME)).checked_sub(1)?;
    works.plan.rooms.get(number)
}

/// Clears what the one before in this slot left.
pub fn prepare(game: &mut Game<'_>, slot: usize) {
    for field in [POWER, FROZEN, HOME, FACING, STAGE, COUNT] {
        game.set_sprite_field(slot, field, 0);
    }
    game.set_sprite_graphics(slot, 0);
    let state = game.memory();
    let tile = tile_of(middle(state.character_place(slot)));
    let room = dungeon::current(state).and_then(|(_, works)| {
        let own = works.plan.room_at(tile)?;
        works.plan.rooms.iter().position(|room| room.at == own.at)
    });
    game.set_sprite_field(slot, HOME, room.map_or(0, |room| room as u8 + 1));
    let first = 40 + (chance(game.memory(), slot) % 50) as u8;
    game.set_sprite_main_delay(slot, first);
}

/// Runs someone for a turn.
pub fn run(host: &mut Host<'_, Scenes>, game: &mut Game<'_>, slot: usize, number: u8) {
    let Some(kind) = own(number) else {
        return;
    };
    let place = game.memory().character_place(slot);
    draw(game, slot, kind, place);
    if Sprite::new(game.bytes_mut(), host).sprite_return_if_inactive(slot) {
        return;
    }
    if !is_met(game, slot) {
        game.set_sprite_main_delay(slot, 50);
        if is_strong(number) {
            go_home(game, slot);
        }
        return;
    }
    take_blows(host, game, slot, number);
    let cold = game.sprite(slot).field(FROZEN);
    if cold > 0 {
        if turns(game.memory()) % 2 == 0 {
            game.set_sprite_field(slot, FROZEN, cold - 1);
        }
        let mut body = Sprite::new(game.bytes_mut(), host);
        if !body.sprite_return_if_recoiling(slot) {
            body.sprite_check_damage_from_link(slot);
        }
        return;
    }
    let nature = Nature {
        speed: kind.speed,
        sees: kind.sees,
    };
    let area = home(game, slot).map(area_of);
    let area = area.as_ref();
    match kind.act {
        Act::Walk(throws) => {
            habits::prowl(host, game, slot, nature);
            if let Some(what) = throws {
                throw(game, slot, what, 100);
            }
        }
        Act::Scuttle => {
            habits::scuttle(host, game, slot);
            let step = (turns(game.memory()) / 6 % 2) as u8;
            game.set_sprite_graphics(slot, step);
        }
        Act::Hop => habits::hop(host, game, slot, nature),
        Act::Fly(throws) => {
            if fights(host, game, slot) {
                habits::fly(host, game, slot, (nature, area));
                if let Some(what) = throws {
                    throw(game, slot, what, 170);
                }
            }
        }
        Act::Slide => habits::slide(host, game, slot, nature),
        Act::Trap => habits::dart(host, game, slot, (nature, area)),
        Act::Phantom => habits::haunt(host, game, slot, is_free),
        Act::Cyclops => cyclops(host, game, slot, kind),
        Act::Bonelord => bonelord(host, game, slot, kind),
        Act::Moth => moth(host, game, slot),
        Act::Eye => eye(host, game, slot, kind),
        Act::Beast => beast(host, game, slot, kind),
        Act::King => king(host, game, slot),
    }
    // Nobody follows the hero out of their room.
    stay_in_room(game, slot, 0);
}

/// How high above its shadow someone is.
fn lift(game: &Game<'_>, slot: usize, act: Act) -> i64 {
    let turn = turns(game.memory()) + slot as i64 * 9;
    let wave = |high: f64, long: f64| ((turn as f64 / long).sin() * high) as i64;
    match act {
        Act::Fly(_) => 10 + wave(3.0, 7.0),
        Act::Moth => 8 + wave(4.0, 11.0),
        Act::Eye => 6 + wave(4.0, 9.0),
        Act::King => 4 + wave(3.0, 13.0),
        Act::Hop | Act::Bonelord => {
            let left = f64::from(game.sprite(slot).aux2_delay());
            let (long, high) = if act == Act::Hop {
                (32.0, 14.0)
            } else {
                (40.0, 34.0)
            };
            ((left / long * std::f64::consts::PI).sin() * high).max(0.0) as i64
        }
        _ => 0,
    }
}

fn draw(game: &mut Game<'_>, slot: usize, kind: &Kind, (x, y): WidePlace) {
    let is_hidden = kind.act == Act::Phantom && !haunt_shows(game, slot);
    if is_hidden {
        return;
    }
    let sprite = game.sprite(slot);
    let forms = &CAST[kind.pictures];
    let form = match sprite.field(FROZEN) {
        1.. => 2,
        0 => usize::from(game.memory().is_turned(slot)),
    };
    let body = &forms[form];
    let pose = usize::from(sprite.graphics()) % body.len();
    let flash = usize::from(sprite.object_priority() >> 1) % FLASHES;
    let up = lift(game, slot, kind.act);
    let state = game.bytes_mut();
    if !matches!(kind.act, Act::Trap | Act::Beast) {
        stage::show(state, &picture("shadow"), (x, y + 11), Depth::Characters);
    }
    let image = &body[pose][flash];
    stage::stand(state, image, (x + 8, y + kind.bottom - up));
}

/// Lets weapons hit, and works out how much each hit takes.
fn take_blows(host: &mut Host<'_, Scenes>, game: &mut Game<'_>, slot: usize, number: u8) {
    let kind = &KINDS[usize::from(number)];
    let sprite = game.sprite(slot);
    if sprite.hit_timer() != 0 || kind.act == Act::Trap {
        return;
    }
    if kind.act == Act::Phantom && !haunts_now(game, slot) {
        return;
    }
    let cold = sprite.field(FROZEN) > 0;
    let place = middle(game.memory().character_place(slot));
    let up = lift(game, slot, kind.act);
    let edge = GEAR.sword(game.memory());
    let power = |damage: i64| soften(game, slot, kind.act, damage, cold).clamp(0, 250) as u8;
    let sword = power(edge);
    game.set_sprite_field(slot, POWER, sword);
    let place = (place.0, place.1 - up / 2);
    let Some(blow) = GEAR.blow_at(game.bytes_mut(), place, size(number)) else {
        return;
    };
    if kind.act == Act::Beast && blow.what == What::Quake {
        let cracks = game.sprite(slot).field(COUNT);
        if cracks < CRACKS {
            game.set_sprite_field(slot, COUNT, cracks + 1);
            things::add(game.bytes_mut(), What::Puff, place, (0, 0));
        }
    }
    let damage = soften(game, slot, kind.act, blow.damage, cold);
    // Whoever is strong does not stay frozen for long.
    let chills = match (blow.what, kind.act) {
        // Nothing in the king is left to freeze.
        (What::Frost, Act::King) => 0,
        (What::Frost, Act::Beast) => 20,
        (What::Frost, Act::Eye) => 60,
        (What::Frost, _) => 80,
        _ => 0,
    };
    if chills > 0 && !cold {
        game.set_sprite_field(slot, FROZEN, chills);
        game.set_sprite_velocity_x(slot, 0);
        game.set_sprite_velocity_y(slot, 0);
    }
    game.set_sprite_field(slot, POWER, damage.clamp(0, 250) as u8);
    let back = toward(blow.from, place, 32);
    let mut body = Sprite::new(game.bytes_mut(), host);
    body.sprite_give_damage(slot, 1, 0x20);
    if chills == 0 {
        game.set_sprite_recoil_x(slot, back.0 as i8 as u8);
        game.set_sprite_recoil_y(slot, back.1 as i8 as u8);
    }
    stage::play(game.bytes_mut(), sounds::HIT);
}

/// So many blows of the hammer break the beast's mask.
const CRACKS: u8 = 3;

/// What a blow does to someone who is protected, or frozen.
fn soften(game: &Game<'_>, slot: usize, act: Act, damage: i64, cold: bool) -> i64 {
    let sprite = game.sprite(slot);
    match act {
        Act::Eye if !cold => damage / 2,
        Act::Beast if sprite.field(COUNT) < CRACKS => 0,
        Act::Cyclops if sprite.field(STAGE) == 0 && !cold => damage / 2,
        Act::Bonelord if sprite.field(STAGE) == 2 => damage * 2,
        _ if cold => damage * 2,
        _ => damage,
    }
}

/// Whether someone can stand on a tile in the hero's room.
fn is_free(state: &GameState, place: (i64, i64)) -> bool {
    let open = state
        .land_look(place)
        .is_some_and(|look| look.ground == Ground::Open);
    let same = dungeon::current(state).is_none_or(|(_, works)| {
        let room = works.plan.room_at(place);
        let hero = works.plan.room_at(stage::hero_tile(state));
        room.zip(hero)
            .is_some_and(|(room, hero)| room.at == hero.at)
    });
    open && same
}

fn cyclops(host: &mut Host<'_, Scenes>, game: &mut Game<'_>, slot: usize, kind: &Kind) {
    const CLOSED: u8 = 6;
    const STARE: u8 = 90;
    if game.sprite(slot).field(STAGE) == 0 {
        habits::prowl(
            host,
            game,
            slot,
            Nature {
                speed: kind.speed,
                sees: kind.sees,
            },
        );
        if game.sprite(slot).main_delay() == 0 {
            game.set_sprite_field(slot, STAGE, 1);
            game.set_sprite_main_delay(slot, STARE);
        }
        return;
    }
    fights(host, game, slot);
    let left = game.sprite(slot).main_delay();
    let pose = match left {
        70.. | 0..8 => CLOSED,
        60.. | 8..16 => CLOSED + 1,
        _ => CLOSED + 2,
    };
    game.set_sprite_graphics(slot, pose);
    if left == 50 || left == 30 {
        let state = game.memory();
        let place = middle(state.character_place(slot));
        let speed = toward(place, stage::middle(state), 36);
        things::add(game.bytes_mut(), What::Spell, place, speed);
        stage::play(game.bytes_mut(), sounds::THROWN);
    }
    if left == 0 {
        game.set_sprite_field(slot, STAGE, 0);
        game.set_sprite_main_delay(slot, 110);
    }
}

/// The part of its health that someone still has, in hundredths.
fn left_of(game: &Game<'_>, slot: usize) -> i64 {
    let all = health(game.sprite(slot).kind()).unwrap_or(1);
    game.memory().amount(Amount::CharacterHealth(slot as u8)) * 100 / all
}

fn bonelord(host: &mut Host<'_, Scenes>, game: &mut Game<'_>, slot: usize, kind: &Kind) {
    const HEAP: u8 = 2;
    // Falls into a heap with every third of its health.
    let falls = ((99 - left_of(game, slot)).max(0) / 34) as u8;
    let stage = game.sprite(slot).field(STAGE);
    if stage != HEAP && falls > game.sprite(slot).field(COUNT) {
        game.set_sprite_field(slot, COUNT, falls);
        game.set_sprite_field(slot, STAGE, HEAP);
        game.set_sprite_main_delay(slot, 110);
        game.set_sprite_aux2_delay(slot, 0);
        game.set_sprite_graphics(slot, 2);
        stage::play(game.bytes_mut(), sounds::SHUT);
        return;
    }
    let left = game.sprite(slot).main_delay();
    if stage == HEAP {
        let mut body = Sprite::new(game.bytes_mut(), host);
        body.sprite_check_damage_from_link(slot);
        if left == 0 {
            game.set_sprite_field(slot, STAGE, 0);
            game.set_sprite_main_delay(slot, 60);
        }
        return;
    }
    if stage == 0 {
        habits::prowl(
            host,
            game,
            slot,
            Nature {
                speed: kind.speed,
                sees: kind.sees,
            },
        );
        let step = (turns(game.memory()) / 10 % 2) as u8;
        game.set_sprite_graphics(slot, step);
        if left == 0 {
            let state = game.memory();
            let own = middle(state.character_place(slot));
            let speed = toward(own, stage::middle(state), 30);
            set_speed(game, slot, speed);
            game.set_sprite_field(slot, STAGE, 1);
            game.set_sprite_aux2_delay(slot, 40);
        }
        return;
    }
    // In the air.
    go(host, game, slot);
    stay_in_room(game, slot, 4);
    if game.sprite(slot).aux2_delay() == 0 {
        fights(host, game, slot);
        let place = middle(game.memory().character_place(slot));
        for number in 0..4 {
            things::add(game.bytes_mut(), What::Star, place, around(number, 4, 30));
        }
        stage::play(game.bytes_mut(), sounds::QUAKE);
        game.set_sprite_field(slot, STAGE, 0);
        game.set_sprite_main_delay(slot, 130);
    }
}

/// The middle of the room that the hero is in.
/// The floor of a room.
fn area_of(room: &'static Room) -> Area {
    let (left, top) = corner(room.at);
    [(left, ROOM.0), (top, ROOM.1)]
        .map(|(first, tiles)| first * TILE_SIZE..(first + tiles) * TILE_SIZE)
}

/// Keeps someone inside their room.
fn stay_in_room(game: &mut Game<'_>, slot: usize, edge: i64) -> bool {
    let area = home(game, slot).map(area_of);
    area.is_some_and(|area| habits::stay_in(game, slot, &area, edge))
}

/// Where someone in the middle of a room is.
fn middle_of(room: &Room) -> WidePlace {
    let (left, top) = corner(room.at);
    (
        (left * 2 + ROOM.0) * TILE_SIZE / 2 - 8,
        (top * 2 + ROOM.1) * TILE_SIZE / 2 - 8,
    )
}

fn room_middle(state: &GameState) -> Option<WidePlace> {
    let (_, works) = dungeon::current(state)?;
    let room = works.plan.room_at(stage::hero_tile(state))?;
    Some(middle_of(room))
}

fn moth(host: &mut Host<'_, Scenes>, game: &mut Game<'_>, slot: usize) {
    fights(host, game, slot);
    let turn = turns(game.memory());
    let hurry = if left_of(game, slot) < 50 { 1.4 } else { 1.0 };
    let Some(center) = room_middle(game.memory()) else {
        return;
    };
    let time = turn as f64 / 60.0 * hurry;
    let goal = (
        center.0 + (time.sin() * 78.0) as i64,
        center.1 + ((time * 2.0).sin() * 44.0) as i64,
    );
    let own = game.memory().character_place(slot);
    set_speed(
        game,
        slot,
        toward(
            own,
            goal,
            26.min((goal.0 - own.0).abs().max((goal.1 - own.1).abs()) * 4),
        ),
    );
    go(host, game, slot);
    stay_in_room(game, slot, 8);
    let pose = [0, 1, 2, 1][(turn / 6 % 4) as usize];
    game.set_sprite_graphics(slot, pose);
    if game.sprite(slot).main_delay() == 0 {
        let count = if hurry > 1.0 { 8 } else { 5 };
        spray(game, slot, What::Fire, count, 26);
        game.set_sprite_main_delay(slot, if hurry > 1.0 { 100 } else { 130 });
    }
}

/// Throws so many of something in all directions, one of them at the hero.
fn spray(game: &mut Game<'_>, slot: usize, what: What, count: i64, speed: i64) {
    let state = game.memory();
    let place = middle(state.character_place(slot));
    let hero = stage::middle(state);
    let first = ((hero.1 - place.1) as f64).atan2((hero.0 - place.0) as f64);
    for number in 0..count {
        let turn = first + std::f64::consts::TAU * number as f64 / count as f64;
        let part = |way: f64| (way * speed as f64).round() as i64;
        things::add(
            game.bytes_mut(),
            what,
            place,
            (part(turn.cos()), part(turn.sin())),
        );
    }
    stage::play(game.bytes_mut(), sounds::THROWN);
}

fn eye(host: &mut Host<'_, Scenes>, game: &mut Game<'_>, slot: usize, kind: &Kind) {
    fights(host, game, slot);
    let speed = i64::from(kind.speed) + if left_of(game, slot) < 50 { 12 } else { 0 };
    let (across, down) = speed_of(game, slot);
    let sign = |speed: i64| if speed < 0 { -1 } else { 1 };
    set_speed(
        game,
        slot,
        (sign(across) * speed, sign(down) * speed * 3 / 4),
    );
    go(host, game, slot);
    stay_in_room(game, slot, 14);
    let state = game.memory();
    let (own, hero) = (middle(state.character_place(slot)), stage::middle(state));
    // It always looks at the hero.
    let (across, down) = (hero.0 - own.0, hero.1 - own.1);
    let side = across.abs() > down.abs();
    let pose = match (side, turns(state) / 16 % 3) {
        (true, _) => 3,
        (false, step) => step as u8,
    };
    game.set_sprite_graphics(slot, pose);
    game.set_sprite_field(slot, FACING, u8::from(side && across < 0));
    if game.sprite(slot).main_delay() == 0 {
        let low = left_of(game, slot) < 50;
        spray(game, slot, What::Star, if low { 6 } else { 3 }, 30);
        game.set_sprite_main_delay(slot, 110);
    }
}

fn beast(host: &mut Host<'_, Scenes>, game: &mut Game<'_>, slot: usize, kind: &Kind) {
    fights(host, game, slot);
    let bare = game.sprite(slot).field(COUNT) >= CRACKS;
    let turn = turns(game.memory());
    let state = game.memory();
    let (own, hero) = (state.character_place(slot), stage::middle(state));
    let Some(center) = room_middle(state) else {
        return;
    };
    // It keeps to the upper half and comes down now and then.
    let comes = turn / 200 % 3 == 2;
    let goal = (hero.0 - 8, center.1 + if comes { 34 } else { -26 });
    let speed = i64::from(kind.speed) * if bare { 2 } else { 1 };
    let part = |from: i64, to: i64| (to - from).clamp(-1, 1) * speed;
    set_speed(game, slot, (part(own.0, goal.0), part(own.1, goal.1)));
    go(host, game, slot);
    stay_in_room(game, slot, 22);
    let pose = if bare { 2 } else { (turn / 14 % 2) as u8 };
    game.set_sprite_graphics(slot, pose);
    if game.sprite(slot).main_delay() == 0 {
        let place = middle(own);
        let first = toward((place.0, place.1 + 20), hero, 30);
        for side in [-10, 0, 10] {
            let speed = (first.0 + side, first.1);
            things::add(game.bytes_mut(), What::Fire, (place.0, place.1 + 20), speed);
        }
        stage::play(game.bytes_mut(), sounds::ROAR);
        game.set_sprite_main_delay(slot, if bare { 90 } else { 140 });
    }
}

fn king(host: &mut Host<'_, Scenes>, game: &mut Game<'_>, slot: usize) {
    fights(host, game, slot);
    let left = left_of(game, slot);
    let anger = match left {
        60.. => 0,
        30..60 => 1,
        _ => 2,
    };
    let time = game.sprite(slot).main_delay();
    let turn = turns(game.memory());
    let pose = if time > 40 {
        0
    } else {
        1 + (turn / 8 % 2) as u8
    };
    game.set_sprite_graphics(slot, pose);
    let state = game.memory();
    let (own, hero) = (state.character_place(slot), stage::middle(state));
    set_speed(game, slot, toward(middle(own), hero, 6 + 4 * anger));
    go(host, game, slot);
    stay_in_room(game, slot, 14);
    if time == 60 {
        let what = if turn / 100 % 2 == 0 {
            What::Fire
        } else {
            What::Star
        };
        spray(game, slot, what, 6 + 2 * anger, 26 + 3 * anger);
    }
    if anger > 0 && matches!(time, 36 | 26) {
        spray(game, slot, What::Spell, 1, 40);
    }
    if time != 0 {
        return;
    }
    // Somewhere else, not too close to the hero.
    let place = middle(own);
    let chance = chance(game.memory(), slot);
    let Some(center) = room_middle(game.memory()) else {
        return;
    };
    let spot = around((chance % 12) as i64, 12, 1000);
    let spot = (center.0 + spot.0 * 72 / 1000, center.1 + spot.1 * 42 / 1000);
    if (spot.0 - hero.0).abs().max((spot.1 - hero.1).abs()) < 40 {
        game.set_sprite_main_delay(slot, 1);
        return;
    }
    let state = game.bytes_mut();
    things::add(state, What::Puff, place, (0, 0));
    state.place_character(slot, spot);
    things::add(state, What::Puff, middle(spot), (0, 0));
    stage::play(state, sounds::DISC);
    game.set_sprite_main_delay(slot, 130 - 25 * anger as u8);
}

/// Someone fell.
pub fn fall(game: &mut Game<'_>, slot: usize, kind: u8) {
    let state = game.bytes_mut();
    let place = middle(state.character_place(slot));
    state.add_number(fact::FELLED, 1);
    if !is_boss(kind) {
        if is_strong(kind) {
            things::add(state, What::RedCoin, place, (0, 0));
            things::add(state, What::Heart, (place.0 + 16, place.1), (0, 0));
        } else {
            let chance = chance(state, slot);
            gear::drop_prize(state, place, chance);
        }
        return;
    }
    let Some((number, works)) = dungeon::current(state) else {
        return;
    };
    for (across, down) in [(0, 0), (-20, -12), (20, -12), (-14, 14), (14, 14)] {
        things::add(
            state,
            What::Puff,
            (place.0 + across, place.1 + down),
            (0, 0),
        );
    }
    // Nothing that was thrown before hurts any more.
    for (index, thing) in things::all(state) {
        if thing.what.hurts_hero() {
            things::set(state, index, None);
        }
    }
    stage::play(state, sounds::ROAR);
    let room = works.plan.room_at(tile_of(place));
    match usize::from(kind) {
        BEAST => {
            state.set_flag(kept::fell(number), true);
            super::say_next(state, super::words::BEAST_FELL);
            things::add(state, What::BigHeart, place, (0, 0));
        }
        KING => state.set_flag(fact::KING_FELL, true),
        _ => {
            state.set_flag(kept::fell(number), true);
            things::add(state, What::BigHeart, (place.0 - 14, place.1), (0, 0));
            things::add(state, What::Shard, (place.0 + 14, place.1), (0, 0));
            if let Some(room) = room {
                works::show_way_out(state, number, works, room.at);
            }
        }
    }
    state.set_flag(facts::SAVE, true);
}

/// A name for whoever has a bar for their health.
pub fn title(kind: u8) -> &'static str {
    match usize::from(kind) {
        CYCLOPS => "One-Eyed Warden",
        BONELORD => "Bone Captain",
        MOTH => "Ember Moth",
        BEAST => "Masked Guardian",
        KING => "The Hollow King",
        _ => "Winter Eye",
    }
}

/// Whether a mask still protects someone.
pub fn is_masked(state: &GameState, slot: usize, kind: u8) -> bool {
    usize::from(kind) == BEAST && state.get_u8(at::SPRITE_B + slot) < CRACKS
}

pub fn is_frozen(state: &GameState, slot: usize) -> bool {
    state.get_u8(at::SPRITE_ANIM_CLOCK + slot) > 0
}
