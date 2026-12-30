//! What the example quests have in common.

use std::ops::Range;
use std::sync::{Arc, LazyLock};

use z3_engine::artwork::{Depth, Image, Origin, Placed};
use z3_engine::cel::CelCursor;
use z3_engine::content::ContentPack;
use z3_engine::cues::Cue;
use z3_engine::fields as at;
use z3_engine::frame_support::main_show_text_message;
use z3_engine::game::Game;
use z3_engine::game_state::GameState;
use z3_engine::integration::{IntegratedGame, NativeGameServices};
use z3_engine::land::{Arrival, WidePlace};
use z3_engine::numbers::Amount;
use z3_engine::overworld::decompress_enemy_damage_subclasses;
use z3_engine::scenes::QuestScenes;
use z3_engine::sprite::Sprite;
use z3_engine::sprite_state::SpriteInitialProperties;

use crate::art::{self, Color};
use crate::sheet::{self, FLASHES, Hero};
use crate::sounds;

pub type Host<'a, S> = NativeGameServices<'a, S>;

/// Numbers that every quest here keeps.
pub mod facts {
    /// Set when the game is worth saving. The program saves it and clears it.
    pub const SAVE: u64 = 1 << 63;
    pub const WON: u64 = SAVE + 1;
    /// Turns played.
    pub const TURNS: u64 = SAVE + 2;
    pub(crate) const SONG: u64 = SAVE + 3;
    pub(crate) const SEEN_HEALTH: u64 = SAVE + 4;
    pub(crate) const SWINGING: u64 = SAVE + 5;
    pub(crate) const GREETED: u64 = SAVE + 6;
}

pub const HEART: i64 = 8;
pub const MESSAGE_MODULE: u8 = 14;
const LOAD_FILE: u8 = 5;
const FAINTING: u8 = 0x12;
const LAND: u8 = 9;

/// How a quest begins.
#[derive(Clone, Copy, Debug)]
pub struct Beginning {
    pub arrival: Arrival,
    pub hearts: i64,
    pub song: u64,
    /// The message shown first.
    pub greeting: u16,
}

/// Content with the quest's messages. The rest are pictures and lands, which
/// belong to the program.
#[must_use]
pub fn content(messages: &[&str]) -> Vec<u8> {
    const ENEMY_DAMAGE: usize = 56;
    let mut pack: ContentPack = z3_demo::plain_content();
    for (number, message) in messages.iter().enumerate() {
        pack.set_message(number, message);
    }
    // Every blow hurts everyone; a quest says how much.
    pack.replace(ENEMY_DAMAGE, vec![0x11; 0x800]);
    pack.build()
}

/// The first module: starts a new game, or the one that was loaded.
pub fn begin<S: QuestScenes>(
    runner: &mut IntegratedGame<'_, '_, Host<'_, S>>,
    game: &mut Game<'_>,
    beginning: &Beginning,
) {
    runner.prepare_session(game);
    // The original does this on its title screen.
    decompress_enemy_damage_subclasses(game, runner.overworld_assets);
    if game.memory().current_land().is_none() {
        game.bytes_mut().clear_save_block();
        game.set_amount(Amount::MaxHealth, beginning.hearts * HEART);
        game.set_u8(at::LINK_SWORD_TYPE, 1);
        game.bytes_mut().enter_land(beginning.arrival);
    }
    let full = game.amount(Amount::MaxHealth);
    game.set_amount(Amount::Health, full);
    let state = game.bytes_mut();
    state.set_number(facts::SONG, 0);
    state.set_number(facts::SEEN_HEALTH, full);
    state.set_u8(at::MAIN_MODULE_INDEX, LOAD_FILE);
    state.set_u8(at::SUBMODULE_INDEX, 0);
}

pub fn play(state: &mut GameState, sound: u64) {
    state.cue(Cue::Play {
        sound,
        sides: [100; 2],
    });
}

pub fn show(state: &mut GameState, image: &Arc<Image>, (x, y): WidePlace, depth: Depth) {
    let (left, top) = state.wide_place(0, 0);
    state.place_artwork(Placed {
        image: image.clone(),
        origin: Origin::World,
        x: x - left,
        y: y - top,
        depth,
    });
}

/// Shows someone, whatever size their picture is, with the middle of its
/// bottom edge at a place.
pub fn stand(state: &mut GameState, image: &Arc<Image>, (x, y): WidePlace) {
    let corner = (x - image.width() as i64 / 2, y - image.height() as i64);
    show(state, image, corner, Depth::Characters);
}

/// Someone's pictures, each in all the colors that they have when hit.
pub type Body = Vec<[Arc<Image>; FLASHES]>;

/// Shows a character on their shadow. Who is hit flashes.
pub fn stand_hit(
    game: &mut Game<'_>,
    slot: usize,
    pictures: &[Arc<Image>; FLASHES],
    (x, y): WidePlace,
) {
    let flash = usize::from(game.sprite(slot).object_priority() >> 1) % FLASHES;
    let state = game.bytes_mut();
    show(
        state,
        &sheet::picture("shadow"),
        (x - 8, y - 6),
        Depth::Characters,
    );
    stand(state, &pictures[flash], (x, y));
}

/// Shows a picture at a place on the screen.
pub fn show_on_screen(state: &mut GameState, image: &Arc<Image>, x: i64, y: i64) {
    state.place_artwork(Placed {
        image: image.clone(),
        origin: Origin::Screen,
        x,
        y,
        depth: Depth::Front,
    });
}

pub const LIGHT: Color = [250, 246, 226];

pub fn write(state: &mut GameState, text: &str, x: i64, y: i64, color: Color) {
    show_on_screen(state, &art::words(text, color), x, y);
}

/// Shows one of the quest's messages, once the hero can stop for it.
pub fn say(game: &mut Game<'_>, message: u16) {
    game.set_u16(at::DIALOGUE_MESSAGE_INDEX, message);
    main_show_text_message(game);
}

/// Whether the hero is out on the land, and not reading or falling.
#[must_use]
pub fn is_playing(state: &GameState) -> bool {
    state.get_u8(at::MAIN_MODULE_INDEX) == LAND
        && state.get_u8(at::SUBMODULE_INDEX) == 0
        && state.current_land().is_some()
}

/// What every quest does at the end of a turn: music, the hero, their hearts,
/// and waking up again after fainting.
pub fn end_turn(game: &mut Game<'_>, beginning: &Beginning) {
    if game.get_u8(at::MAIN_MODULE_INDEX) == FAINTING {
        wake_up(game);
    }
    if game.memory().current_land().is_none() {
        return;
    }
    let playing = is_playing(game.memory());
    let state = game.bytes_mut();
    if playing {
        state.add_number(facts::TURNS, 1);
        if !state.flag(facts::SONG) {
            state.set_flag(facts::SONG, true);
            state.cue(Cue::Song(Some(beginning.song)));
        }
    }
    let swinging = (1..9).contains(&state.get_u8(at::BUTTON_B_FRAMES));
    if swinging && !state.flag(facts::SWINGING) {
        play(state, sounds::SWORD);
    }
    state.set_flag(facts::SWINGING, swinging);
    let health = state.amount(Amount::Health);
    if health < state.number(facts::SEEN_HEALTH) {
        play(state, sounds::HURT);
    }
    state.set_number(facts::SEEN_HEALTH, health);
    let module = state.get_u8(at::MAIN_MODULE_INDEX);
    if module == LAND || module == MESSAGE_MODULE {
        show_hero(state);
        show_effects(state);
        show_hearts(state);
    }
    if module == MESSAGE_MODULE {
        show_panel(state);
    }
    if playing && !game.memory().flag(facts::GREETED) && game.get_u8(at::BRIGHTNESS) == 15 {
        game.bytes_mut().set_flag(facts::GREETED, true);
        game.bytes_mut().set_flag(facts::SAVE, true);
        say(game, beginning.greeting);
    }
}

fn wake_up(game: &mut Game<'_>) {
    let state = game.bytes_mut();
    play(state, sounds::FAINTED);
    let full = state.amount(Amount::MaxHealth);
    state.set_amount(Amount::Health, full);
    state.set_number(facts::SEEN_HEALTH, full);
    state.set_u8(at::MAIN_MODULE_INDEX, LAND);
    state.set_u8(at::SUBMODULE_INDEX, 0);
    state.return_to_land();
}

fn show_hero(state: &mut GameState) {
    /// Where the sword points at first, in sixteenths of a turn clockwise
    /// from the right.
    const FIRST_ANGLE: [usize; 4] = [8, 0, 12, 12];
    const CLOCKWISE: [bool; 4] = [true, true, false, true];
    let (x, y) = state.hero_place();
    let facing = usize::from(state.get_u8(at::LINK_DIRECTION_FACING) >> 1) & 3;
    let swims = state.get_u8(at::LINK_IS_IN_DEEP_WATER) != 0;
    if let Some(hero) = &sheet::chosen().hero {
        show_posed_hero(state, hero);
        return;
    }
    let hurt = state.get_u8(at::COUNTDOWN_FOR_BLINK);
    if hurt & 4 != 0 {
        return;
    }
    let walking = state.get_u8(at::LINK_DIRECTION) & 15 != 0;
    let step = if walking {
        [0, 1, 0, 2][(state.number(facts::TURNS) / 6 % 4) as usize]
    } else {
        0
    };
    let height = i64::from(state.get_u16(at::LINK_Z_COORD).cast_signed().max(0));
    if !swims {
        show(state, &art::SHADOW, (x + 1, y + 18), Depth::Characters);
    }
    let frames = state.get_u8(at::BUTTON_B_FRAMES);
    let sword = (1..=9).contains(&frames).then(|| {
        let turned = usize::from(frames.min(8) - 1) * 4 / 7;
        let turned = if CLOCKWISE[facing] {
            turned
        } else {
            art::SWORD_ANGLES - turned
        };
        &art::SWORD[(FIRST_ANGLE[facing] + turned) % art::SWORD_ANGLES]
    });
    let middle = (x + 8 - 24, y + 14 - 24 - height);
    if let Some(sword) = sword.filter(|_| facing == 0) {
        show(state, sword, middle, Depth::Characters);
    }
    let image = &art::HERO[facing][step];
    let image = if swims {
        // Only the upper half is above the water.
        let rows = (0..12).flat_map(|row| image.row(row).iter().copied());
        &Arc::new(Image::new(image.width(), rows.collect()))
    } else {
        image
    };
    let sunk = if swims { 6 } else { 0 };
    show(state, image, (x, y + 1 + sunk - height), Depth::Characters);
    if let Some(sword) = sword.filter(|_| facing != 0) {
        show(state, sword, middle, Depth::Characters);
    }
}

/// Shows the hero of the chosen pictures, if they have one.
pub(crate) fn show_chosen_hero(state: &mut GameState) {
    if let Some(hero) = &sheet::chosen().hero
        && matches!(state.get_u8(at::MAIN_MODULE_INDEX), 7 | MESSAGE_MODULE)
    {
        show_posed_hero(state, hero);
    }
}

/// So many small pictures belong to the hero: their body, sword and shadow.
const HERO_PIECES: usize = 12;

fn first_hero_piece(state: &GameState) -> usize {
    usize::from(state.get_u16(at::SORT_SPRITES_OFFSET_INTO_CEL_BUFFER)) / 4
}

/// Shows what the engine's own rules made this turn: flying leaves, splashes,
/// sparks and the puff that someone defeated leaves behind.
fn show_effects(state: &mut GameState) {
    /// Before these are the hero's poses, and after them each quest's own.
    const OWN: Range<u16> = 0x20..0x100;
    const TILE: usize = 8;
    let hero = first_hero_piece(state);
    let hero = hero..hero + HERO_PIECES;
    let effects = sheet::picture("effects");
    let (left, top) = state.camera_place();
    let cels = state.drawn_cels().into_iter().rev();
    let cels = cels.filter(|cel| !hero.contains(&cel.index) && OWN.contains(&cel.number));
    // The first is in front, so it comes last.
    for cel in cels.collect::<Vec<_>>() {
        let size = if cel.large { 2 * TILE } else { TILE };
        let number = usize::from(cel.number);
        let corner = (number % 16 * TILE, number / 16 * TILE);
        let turned = |at: usize, turned: bool| if turned { size - 1 - at } else { at };
        let dots = (0..size * size).map(|dot| {
            let x = corner.0 + turned(dot % size, cel.flipped.0);
            let y = corner.1 + turned(dot / size, cel.flipped.1);
            // A large one at the edge goes on at the other side.
            effects.row(y % effects.height())[x % effects.width()]
        });
        let image = Arc::new(Image::new(size, dots.collect()));
        let place = (
            left + i64::from(cel.place.0),
            top + i64::from(cel.place.1) + 1,
        );
        show(state, &image, place, Depth::Characters);
    }
}

/// Shows the hero in the pose that the engine chose this turn, put together
/// from the tiles it wants.
fn show_posed_hero(state: &mut GameState, hero: &Hero) {
    /// The hero is never larger, with the sword and all.
    const SIZE: i64 = 64;
    const TILE: i64 = 8;
    let (x, y) = state.hero_place();
    let (left, top) = state.camera_place();
    let corner = (x + 8 - SIZE / 2, y + 12 - SIZE / 2);
    let mut dots = vec![[0; 4]; (SIZE * SIZE) as usize];
    let first = first_hero_piece(state);
    let effects = sheet::picture("effects");
    let game = Game::new(state);
    // The first piece is in front.
    for index in (first..first + HERO_PIECES).rev() {
        let piece = CelCursor::from_index(index).read(&game);
        let beyond = game.get_u8(at::BYTEWISE_EXTENDED_CEL + index);
        if piece.y >= 0xf0 {
            continue;
        }
        let place = (
            left + i64::from(piece.x) - i64::from(beyond & 1) * 256 - corner.0,
            top + i64::from(piece.y) + 1 - corner.1,
        );
        let (across, down) = (piece.flags & 0x40 != 0, piece.flags & 0x80 != 0);
        let parts: i64 = if beyond & 2 != 0 { 2 } else { 1 };
        for (part_x, part_y) in (0..parts).flat_map(|y| (0..parts).map(move |x| (x, y))) {
            let number = i64::from(piece.charnum) + part_x + part_y * 16;
            let Some((sheet, tile_x, tile_y)) = hero_tile_source(&game, (hero, &effects), number)
            else {
                continue;
            };
            let turned = |part: i64, turned: bool| {
                if turned { parts - 1 - part } else { part }
            };
            let part = (turned(part_x, across), turned(part_y, down));
            for (dot_x, dot_y) in (0..TILE).flat_map(|y| (0..TILE).map(move |x| (x, y))) {
                let from = |dot: i64, turned: bool| if turned { TILE - 1 - dot } else { dot };
                let row = sheet.row(tile_y * 8 + from(dot_y, down) as usize);
                let dot = row[tile_x * 8 + from(dot_x, across) as usize];
                let x = place.0 + part.0 * TILE + dot_x;
                let y = place.1 + part.1 * TILE + dot_y;
                if dot[3] != 0 && (0..SIZE).contains(&x) && (0..SIZE).contains(&y) {
                    dots[(y * SIZE + x) as usize] = dot;
                }
            }
        }
    }
    let image = Arc::new(Image::new(SIZE as usize, dots));
    show(state, &image, corner, Depth::Characters);
}

/// Where on the hero's sheet, or the sword's, a tile is that the engine shows
/// under a number: the column and the row.
fn hero_tile_source<'a>(
    game: &Game<'_>,
    (hero, effects): (&'a Hero, &'a Image),
    number: i64,
) -> Option<(&'a Image, usize, usize)> {
    const TILE: usize = 32;
    let (source, start, sheet) = match number {
        0x00..=0x01 => (at::TRANSFER_SOURCE_ADDR_3, 0x00, &hero.poses),
        0x02..=0x03 => (at::TRANSFER_SOURCE_ADDR_4, 0x02, &hero.poses),
        0x04 => (at::TRANSFER_SOURCE_ADDR_5, 0x04, &hero.poses),
        0x10..=0x11 => (at::TRANSFER_SOURCE_ADDR_0, 0x10, &hero.poses),
        0x12..=0x13 => (at::TRANSFER_SOURCE_ADDR_1, 0x12, &hero.poses),
        0x14 => (at::TRANSFER_SOURCE_ADDR_2, 0x14, &hero.poses),
        0x05..=0x06 => (at::TRANSFER_SOURCE_ADDR_6, 0x05, &hero.sword),
        0x15..=0x16 => (at::TRANSFER_SOURCE_ADDR_11, 0x15, &hero.sword),
        // Shadows, ripples and grass around the feet.
        0x20.. => {
            let number = number as usize;
            let (column, row) = (number % 16, number / 16);
            return (row * 8 < effects.height()).then_some((effects, column, row));
        }
        _ => return None,
    };
    let bank = if start & 15 == 5 { 0x9000 } else { 0x8000 };
    let source = usize::from(game.get_u16(source).checked_sub(bank)?);
    let tile = source / TILE + (number - start) as usize;
    let columns = sheet.width() / 8;
    let (column, row) = (tile % columns, tile / columns);
    (row * 8 < sheet.height()).then_some((sheet, column, row))
}

/// A dark panel behind a message, in front of everyone.
fn show_panel(state: &mut GameState) {
    /// The text layer's cells: 32 to a row, and rows of eight dots.
    const CELLS: u16 = 32;
    static PANEL: LazyLock<Arc<Image>> = LazyLock::new(|| {
        art::paint(188, 62, |x, y| {
            let edge = x == 0 || y == 0 || x == 187 || y == 61;
            if edge {
                [214, 176, 96, 255]
            } else {
                [18, 20, 44, 225]
            }
        })
    });
    let cell = state.get_u16(at::TEXT_MSGBOX_TOPLEFT) & 0x3ff;
    state.place_artwork(Placed {
        image: PANEL.clone(),
        origin: Origin::Screen,
        x: i64::from(cell % CELLS * 8),
        y: i64::from(cell / CELLS * 8) + 2,
        depth: Depth::Characters,
    });
}

fn show_hearts(state: &mut GameState) {
    let hearts = |amount: i64| (amount + HEART - 1) / HEART;
    let full = hearts(state.amount(Amount::Health));
    let images = [sheet::picture("no-heart"), sheet::picture("heart")];
    for heart in 0..hearts(state.amount(Amount::MaxHealth)) {
        let image = &images[usize::from(heart < full)];
        let (across, down) = (heart % 12, heart / 12);
        show_on_screen(state, image, 8 + across * 8, 8 + down * 8);
    }
}

pub fn heal(state: &mut GameState, amount: i64) {
    let full = state.amount(Amount::MaxHealth);
    let health = (state.amount(Amount::Health) + amount).min(full);
    state.set_amount(Amount::Health, health);
    state.set_number(facts::SEEN_HEALTH, health);
}

/// Properties of something the hero picks up by touching it.
#[must_use]
pub fn thing() -> SpriteInitialProperties {
    SpriteInitialProperties {
        flags2: 0x80,
        flags3: 0x40,
        ..SpriteInitialProperties::default()
    }
}

/// Properties of someone who hurts the hero by a blow of some class.
#[must_use]
pub fn enemy(damage: u8) -> SpriteInitialProperties {
    SpriteInitialProperties {
        health: 1,
        bump_damage: damage,
        ..SpriteInitialProperties::default()
    }
}

/// Runs something to pick up. True once the hero has it.
pub fn is_taken<S: QuestScenes>(host: &mut Host<'_, S>, game: &mut Game<'_>, slot: usize) -> bool {
    let mut thing = Sprite::new(game.bytes_mut(), host);
    if thing.sprite_return_if_inactive(slot) || !thing.sprite_check_damage_to_player_1(slot) {
        return false;
    }
    game.set_sprite_state(slot, 0);
    play(game.bytes_mut(), sounds::FOUND);
    true
}

/// Lets someone move at some speed, turn at walls, fight and be thrown back.
/// `chase` says from how close they come after the hero.
pub fn prowl<S: QuestScenes>(
    host: &mut Host<'_, S>,
    game: &mut Game<'_>,
    slot: usize,
    (speed, chase): (u8, i64),
) {
    const THINK: u8 = 48;
    let hit = game.sprite(slot).hit_timer();
    let mut body = Sprite::new(game.bytes_mut(), host);
    if body.sprite_return_if_inactive(slot) || body.sprite_return_if_recoiling(slot) {
        return;
    }
    if body.sprite_check_damage_from_link(slot) != 0 && hit == 0 {
        play(game.bytes_mut(), sounds::HIT);
    }
    let mut body = Sprite::new(game.bytes_mut(), host);
    body.sprite_check_damage_to_link(slot);
    let blocked = body.sprite_check_tile_collision(slot) != 0;
    if game.sprite(slot).aux1_delay() == 0 || blocked {
        let (own, hero) = (
            game.memory().character_place(slot),
            game.memory().hero_place(),
        );
        let near = (own.0 - hero.0).abs().max((own.1 - hero.1).abs()) < chase;
        if near && !blocked {
            let mut body = Sprite::new(game.bytes_mut(), host);
            body.sprite_apply_speed_towards_link(slot, speed);
            game.set_sprite_aux1_delay(slot, THINK / 3);
        } else {
            use z3_engine::sprite::SpriteHooks as _;
            let way = host.random_u8(game);
            let (ahead, back) = (speed / 2, (speed / 2).wrapping_neg());
            let (x, y) = [(ahead, 0), (back, 0), (0, ahead), (0, back)][usize::from(way & 3)];
            game.set_sprite_velocity_x(slot, x);
            game.set_sprite_velocity_y(slot, y);
            game.set_sprite_aux1_delay(slot, THINK + (way >> 3));
        }
        if blocked {
            return;
        }
    }
    Sprite::new(game.bytes_mut(), host).sprite_move_xy(slot);
}

/// Lets someone run like the original's crabs: fast to the sides, slowly up
/// and down, and another way at every wall.
pub fn scuttle<S: QuestScenes>(host: &mut Host<'_, S>, game: &mut Game<'_>, slot: usize) {
    use z3_engine::sprite::SpriteHooks as _;
    use z3_engine::sprite_state::SpriteField;
    const ACROSS: [i8; 4] = [28, -28, 0, 0];
    const DOWN: [i8; 4] = [0, 0, 12, -12];
    let hit = game.sprite(slot).hit_timer();
    let mut body = Sprite::new(game.bytes_mut(), host);
    if body.sprite_return_if_inactive(slot) || body.sprite_return_if_recoiling(slot) {
        return;
    }
    if body.sprite_check_damage_from_link(slot) != 0 && hit == 0 {
        play(game.bytes_mut(), sounds::HIT);
    }
    let mut body = Sprite::new(game.bytes_mut(), host);
    body.sprite_check_damage_to_link(slot);
    body.sprite_move_xy(slot);
    let blocked = body.sprite_check_tile_collision(slot) != 0;
    if blocked || game.sprite(slot).main_delay() == 0 {
        let delay = (host.random_u8(game) & 63) + 32;
        game.set_sprite_main_delay(slot, delay);
        game.set_sprite_scratch_d(slot, delay & 3);
    }
    let way = usize::from(game.sprite(slot).scratch_d() & 3);
    game.set_sprite_signed_field(slot, SpriteField::VelocityX, ACROSS[way]);
    game.set_sprite_signed_field(slot, SpriteField::VelocityY, DOWN[way]);
    let step = game.sprite(slot).subtype2().wrapping_add(1);
    game.set_sprite_subtype2(slot, step);
    game.set_sprite_graphics(slot, step >> if way < 2 { 1 } else { 3 } & 1);
}

/// Whether the hero's feet stand on a tile.
#[must_use]
pub fn hero_tile(state: &GameState) -> (i64, i64) {
    let (x, y) = state.hero_place();
    ((x + 8).div_euclid(16), (y + 16).div_euclid(16))
}

/// The hero's place when their feet are in the middle of a tile.
#[must_use]
pub const fn standing_on((column, row): (i64, i64)) -> WidePlace {
    (column * 16, row * 16 - 8)
}
