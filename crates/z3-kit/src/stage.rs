//! What all adventures on a land have in common: how a game begins, what is
//! shown of the hero and characters, and enemies' simplest habits.

use std::ops::Range;
use std::sync::{Arc, LazyLock};

use z3_engine::characters::sprite::Sprite;
use z3_engine::characters::sprite_state::SpriteInitialProperties;
use z3_engine::content::{ContentPack, POINTER, POINTER_MESSAGES};
use z3_engine::drawing::artwork::{Depth, Image, Origin, Placed};
use z3_engine::drawing::cel::CelCursor;
use z3_engine::game::Game;
use z3_engine::game_state::GameState;
use z3_engine::overworld::decompress_enemy_damage_subclasses;
use z3_engine::overworld::land::{Arrival, TILE_SIZE, TilePlace, WidePlace};
use z3_engine::scenes::QuestScenes;
use z3_engine::sound::cues::Cue;
use z3_engine::state::numbers::Amount;
use z3_engine::turn::buttons::Buttons;
use z3_engine::turn::frame_support::main_show_text_message;
use z3_engine::turn::integration::{IntegratedGame, NativeGameServices};

use crate::art::{self, Color, Dot};
use crate::blank::plain_content;
use crate::games;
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
    pub const SONG: u64 = SAVE + 3;
    pub const SEEN_HEALTH: u64 = SAVE + 4;
    pub const SWINGING: u64 = SAVE + 5;
    pub const GREETED: u64 = SAVE + 6;
    /// The number of the game that is played, and the line of the cursor before.
    pub const SLOT: u64 = SAVE + 7;
    /// What the first screen is about to do with a game.
    pub const ERASING: u64 = SAVE + 8;
    /// Set when a game was erased, for the program to store that.
    pub const ERASED: u64 = SAVE + 9;
    /// Set to begin a new game beside the kept ones without asking.
    pub const ANEW: u64 = SAVE + 10;
    /// The turn in which the credits began.
    pub const CREDITS: u64 = SAVE + 11;
    /// Whether the large map is shown.
    pub const MAP: u64 = SAVE + 12;
    /// How many fell.
    pub const FELLED: u64 = SAVE + 13;
    /// A message to show next, and one more.
    pub const SAY: u64 = SAVE + 14;
    /// The song that plays.
    pub const PLAYED: u64 = SAVE + 15;
    /// The land of the turn before, and one more, and when the hero came to it.
    pub const LAND: u64 = SAVE + 16;
    pub const CAME: u64 = SAVE + 17;
    /// Where the hero came to this land, across and down.
    pub const ENTRY: [u64; 2] = [SAVE + 18, SAVE + 19];
    /// One more than the number of the region around the hero, and the turn
    /// since when they have been in another.
    pub const REGION: u64 = SAVE + 21;
    pub const ASTRAY: u64 = SAVE + 22;
    /// The seed of the world for a new game.
    pub const SEED: u64 = SAVE + 20;
    /// The button for a menu that was pressed just now.
    pub const MENU: u64 = SAVE + 23;
    /// Whether the hero looks into what they carry, and the buttons for that.
    pub const SATCHEL: u64 = SAVE + 24;
    pub const HELD: u64 = SAVE + 25;
    /// How many turns the hero slept away, and the turn in which they last lay
    /// down.
    pub const SLEPT: u64 = SAVE + 26;
    pub const LAY_DOWN: u64 = SAVE + 27;
    /// Whether the hero has a bed, its tile, and that where they get up.
    pub const HAS_BED: u64 = SAVE + 28;
    pub const BED: [u64; 4] = [SAVE + 29, SAVE + 30, SAVE + 31, SAVE + 32];
}

pub const HEART: i64 = 8;
pub const MESSAGE_MODULE: u8 = 14;
pub(crate) const LOAD_FILE: u8 = 5;
const FAINTING: u8 = 0x12;
pub(crate) const LAND: u8 = 9;
/// The engine's own rooms.
const INDOORS: u8 = 7;

/// How a quest begins.
#[derive(Clone, Copy, Debug)]
pub struct Beginning {
    pub arrival: Arrival,
    pub hearts: i64,
    pub song: u64,
    /// The message shown first.
    pub greeting: u16,
}

/// Names what a quest says: a constant for the number of each text, and `ALL`
/// for [`content`]. The numbers that questions need stay free.
///
/// A text may end with two answers, each after a `>`. [`crate::folk`] asks.
#[macro_export]
macro_rules! words {
    ($($name:ident = $text:expr;)*) => {
        #[allow(non_camel_case_types, clippy::upper_case_acronyms)]
        #[repr(u16)]
        enum Number { Nothing, PointerFirst, PointerSecond, $($name,)* }
        const _: () = assert!(
            Number::Nothing as usize == 0
                && Number::PointerFirst as usize == 1
                && Number::PointerSecond as usize == 2
        );
        $(pub const $name: u16 = Number::$name as u16;)*
        pub const ALL: &[&str] = &["", "", "", $($text,)*];
    };
}

/// Content with the quest's messages. The rest are pictures and lands, which
/// belong to the program.
#[must_use]
pub fn content(messages: &[&str]) -> Vec<u8> {
    const ENEMY_DAMAGE: usize = 56;
    let mut pack: ContentPack = plain_content();
    for (number, message) in messages.iter().enumerate() {
        pack.set_message(number, message);
    }
    if messages.iter().any(|message| message.contains(POINTER)) {
        let free = POINTER_MESSAGES.map(|number| messages[number].is_empty());
        assert_eq!(free, [true; 2], "questions need these numbers");
        pack.set_pointer_messages();
    }
    // Every blow hurts everyone; a quest says how much.
    const ONE_EACH: u8 = 0x11;
    const SIZE: usize = 0x800;
    pack.replace(ENEMY_DAMAGE, vec![ONE_EACH; SIZE]);
    pack.build()
}

/// The first module: lets the player choose between the kept [`games`], and
/// starts a new one or the one that was loaded. True when a new one began.
pub fn begin<S: QuestScenes>(
    runner: &mut IntegratedGame<'_, '_, Host<'_, S>>,
    game: &mut Game<'_>,
    beginning: &Beginning,
) -> bool {
    if !games::choose(game, runner.save_file) {
        return false;
    }
    runner.prepare_session(game);
    // The original does this on its title screen.
    decompress_enemy_damage_subclasses(game, runner.overworld_assets);
    let is_new = game.memory().current_land().is_none();
    if is_new {
        let state = game.bytes_mut();
        let slot = state.number(facts::SLOT);
        // This forgets every fact as well.
        state.clear_save_block();
        state.set_number(facts::SLOT, slot);
        game.set_amount(Amount::MaxHealth, beginning.hearts * HEART);
        game.pack_mut().sword = 1;
        game.bytes_mut().enter_land(beginning.arrival);
    }
    let full = game.amount(Amount::MaxHealth);
    game.set_amount(Amount::Health, full);
    let state = game.bytes_mut();
    state.set_number(facts::SONG, 0);
    state.set_number(facts::SEEN_HEALTH, full);
    state.scene_mut().module = LOAD_FILE;
    state.scene_mut().step = 0;
    is_new
}

/// Shows who made a quest, once, after it was won. The lines rise over the
/// land while the hero is free to go on.
pub fn show_credits(state: &mut GameState, lines: &[&str]) {
    const APART: i64 = 16;
    if lines.is_empty() || !state.flag(facts::WON) {
        return;
    }
    if state.number(facts::CREDITS) == 0 {
        if !is_playing(state) {
            return;
        }
        let now = turns(state).max(1);
        state.set_number(facts::CREDITS, now);
        state.set_flag(facts::SAVE, true);
    }
    let risen = (turns(state) - state.number(facts::CREDITS)) / 2;
    for (number, line) in lines.iter().enumerate() {
        let y = SCREEN.1 + number as i64 * APART - risen;
        if (-APART..SCREEN.1).contains(&y) {
            let left = (SCREEN.0 - line.len() as i64 * LETTER) / 2;
            write(state, line, left, y, LIGHT);
        }
    }
}

pub fn play(state: &mut GameState, sound: u64) {
    /// In hundredths.
    const LOUD: u16 = 100;
    state.cue(Cue::Play {
        sound,
        sides: [LOUD; 2],
    });
}

pub fn show(state: &mut GameState, image: &Arc<Image>, (x, y): WidePlace, depth: Depth) {
    let (left, top) = state.wide_place(0, 0);
    let depth = match depth {
        Depth::Standing(feet) => Depth::Standing(feet.saturating_sub(top)),
        depth => depth,
    };
    state.place_artwork(Placed {
        image: image.clone(),
        origin: Origin::World,
        x: x - left,
        y: y - top,
        depth,
    });
}

/// Shows someone, whatever size their picture is, with the middle of its
/// bottom edge at a place. Those further down are in front.
pub fn stand(state: &mut GameState, image: &Arc<Image>, place: WidePlace) {
    hover(state, image, place, 0);
}

/// Shows someone some dots above the place where they would stand.
pub fn hover(state: &mut GameState, image: &Arc<Image>, (x, y): WidePlace, up: i64) {
    let corner = (x - image.width() as i64 / 2, y - image.height() as i64 - up);
    let feet = Depth::Standing(y - rows_below_feet(image));
    show(state, image, corner, feet);
}

/// How far down in someone's tile their shadow begins.
pub const SHADOW_BELOW: i64 = 11;

/// Shows someone with their feet on their shadow, whatever is empty below the
/// feet in their picture.
pub fn stand_on_shadow(state: &mut GameState, image: &Arc<Image>, (x, y): WidePlace) {
    const FEET: i64 = 17;
    let shadow = sheet::picture("shadow");
    show(state, &shadow, (x, y + SHADOW_BELOW), Depth::SHADOW);
    let empty = rows_below_feet(image);
    stand(state, image, (x + TILE_SIZE / 2, y + FEET + empty));
}

/// How many rows at the bottom of a picture show nothing.
fn rows_below_feet(image: &Image) -> i64 {
    let is_empty = |row: &usize| image.row(*row).iter().all(|[.., alpha]| *alpha == 0);
    (0..image.height()).rev().take_while(is_empty).count() as i64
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
    /// From the feet to the top left corner of the shadow.
    const SHADOW: (i64, i64) = (-8, -6);
    let flash = usize::from(game.sprite(slot).object_priority() >> 1) % FLASHES;
    let state = game.bytes_mut();
    show(
        state,
        &sheet::picture("shadow"),
        (x + SHADOW.0, y + SHADOW.1),
        Depth::SHADOW,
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
/// The screen in dots, without what is beside the original's.
pub const SCREEN: (i64, i64) = (256, 224);
/// How wide a letter is.
pub const LETTER: i64 = 6;

pub fn write(state: &mut GameState, text: &str, x: i64, y: i64, color: Color) {
    show_on_screen(state, &art::words(text, color), x, y);
}

/// Shows one of the quest's messages, once the hero can stop for it.
pub fn say(game: &mut Game<'_>, message: u16) {
    game.dialogue_mut().number = message;
    main_show_text_message(game);
}

/// The quest is won: saves the game and says so, once.
pub fn win(game: &mut Game<'_>, message: u16) {
    let state = game.bytes_mut();
    if state.flag(facts::WON) || !is_playing(state) {
        return;
    }
    state.set_flag(facts::WON, true);
    state.set_flag(facts::SAVE, true);
    play(state, sounds::WON);
    say(game, message);
}

/// Whether the hero is out on the land, and not reading or falling.
#[must_use]
pub fn is_playing(state: &GameState) -> bool {
    state.scene().module == LAND && state.scene().step == 0 && state.current_land().is_some()
}

/// What every quest does at the end of a turn: music, the hero, their hearts,
/// and waking up again after fainting.
pub fn end_turn(game: &mut Game<'_>, beginning: &Beginning) {
    if game.scene().module == FAINTING {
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
    let swinging = (1..9).contains(&state.hero().sword_step);
    if swinging && !state.flag(facts::SWINGING) {
        play(state, sounds::SWORD);
    }
    state.set_flag(facts::SWINGING, swinging);
    let health = state.amount(Amount::Health);
    if health < state.number(facts::SEEN_HEALTH) {
        play(state, sounds::HURT);
    }
    state.set_number(facts::SEEN_HEALTH, health);
    let module = state.scene().module;
    if module == LAND || module == MESSAGE_MODULE {
        show_hero(state);
        show_effects(state);
        show_hearts(state);
    }
    if module == MESSAGE_MODULE {
        show_panel(state);
    }
    /// The land is all there, and no longer dark.
    const BRIGHT: u8 = 15;
    if playing && !game.memory().flag(facts::GREETED) && game.display().brightness == BRIGHT {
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
    state.scene_mut().module = LAND;
    state.scene_mut().step = 0;
    // The last blow does not push the hero any more.
    let hero = state.hero_mut();
    hero.knocked_back_for = 0;
    hero.recoil = 0;
    (hero.speed_x, hero.speed_y) = (0, 0);
    state.return_to_land();
}

fn show_hero(state: &mut GameState) {
    /// Where the sword points at first, in sixteenths of a turn clockwise
    /// from the right.
    const FIRST_ANGLE: [usize; 4] = [8, 0, 12, 12];
    const CLOCKWISE: [bool; 4] = [true, true, false, true];
    /// The hero is shown for so many turns, and then not.
    const BLINK: u8 = 4;
    const ANY_WAY: u8 = 0xf;
    const STEPS: [usize; 4] = [0, 1, 0, 2];
    const STAYS: i64 = 6;
    const SHADOW: (i64, i64) = (1, 18);
    /// The sword is out for so many turns. Before the last it has come as far
    /// as it gets, which is so much of a turn.
    const SWINGS: u8 = 9;
    const TURNED: usize = 4;
    /// From the hero to the top left corner of the sword's picture.
    const SWORD: (i64, i64) = (-16, -10);
    /// What is seen of a swimmer, and how much deeper they are.
    const ABOVE_WATER: usize = 12;
    const SINKS: i64 = 6;
    let (x, y) = state.hero_place();
    let facing = usize::from(state.hero().facing >> 1) % FIRST_ANGLE.len();
    let swims = state.hero().in_deep_water != 0;
    if let Some(hero) = &sheet::chosen().hero {
        show_posed_hero(state, hero);
        return;
    }
    let feet = hero_depth(state);
    let hurt = state.hero().blinks_for;
    if hurt & BLINK != 0 {
        return;
    }
    let walking = state.hero().direction & ANY_WAY != 0;
    let step = if walking {
        STEPS[(turns(state) / STAYS) as usize % STEPS.len()]
    } else {
        0
    };
    let height = i64::from(state.hero().z.cast_signed().max(0));
    if !swims {
        show(
            state,
            &art::SHADOW,
            (x + SHADOW.0, y + SHADOW.1),
            Depth::SHADOW,
        );
    }
    let frames = state.hero().sword_step;
    let sword = (1..=SWINGS).contains(&frames).then(|| {
        const LAST: u8 = SWINGS - 2;
        let turned = usize::from((frames - 1).min(LAST)) * TURNED / usize::from(LAST);
        let turned = if CLOCKWISE[facing] {
            turned
        } else {
            art::SWORD_ANGLES - turned
        };
        &art::SWORD[(FIRST_ANGLE[facing] + turned) % art::SWORD_ANGLES]
    });
    let middle = (x + SWORD.0, y + SWORD.1 - height);
    if let Some(sword) = sword.filter(|_| facing == 0) {
        show(state, sword, middle, feet);
    }
    let image = &art::HERO[facing][step];
    let image = if swims {
        // Only the upper half is above the water.
        let rows = (0..ABOVE_WATER).flat_map(|row| image.row(row).iter().copied());
        &Arc::new(Image::new(image.width(), rows.collect()))
    } else {
        image
    };
    let sunk = if swims { SINKS } else { 0 };
    show(state, image, (x, y + 1 + sunk - height), feet);
    if let Some(sword) = sword.filter(|_| facing != 0) {
        show(state, sword, middle, feet);
    }
}

/// The hero covers those who stand further up, and nobody further down.
fn hero_depth(state: &GameState) -> Depth {
    const FEET: i64 = 23;
    Depth::Standing(state.hero_place().1 + FEET)
}

/// Shows the hero of the chosen pictures, if they have one.
pub fn show_chosen_hero(state: &mut GameState) {
    if let Some(hero) = &sheet::chosen().hero
        && matches!(state.scene().module, INDOORS | MESSAGE_MODULE)
    {
        show_posed_hero(state, hero);
    }
}

/// So many small pictures belong to the hero: their body, sword and shadow.
const HERO_PIECES: usize = 12;

fn first_hero_piece(state: &GameState) -> usize {
    /// Each takes so many bytes of the engine's list.
    const BYTES: usize = 4;
    usize::from(state.drawing().hero_start) / BYTES
}

/// Dots across a small picture, and how many of them a row of a sheet has.
const SMALL: usize = 8;
const IN_ROW: usize = 16;

/// Shows what the engine's own rules made this turn: flying leaves, splashes,
/// sparks and the puff that someone defeated leaves behind.
fn show_effects(state: &mut GameState) {
    /// Before these are the hero's poses, and after them each quest's own.
    const OWN: Range<u16> = 0x20..0x100;
    const TILE: usize = SMALL;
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
        let corner = (number % IN_ROW * TILE, number / IN_ROW * TILE);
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
    const TILE: i64 = SMALL as i64;
    /// Where the middle of it is, from the hero's place.
    const MIDDLE: (i64, i64) = (8, 12);
    /// What is this far down is not shown.
    const BELOW: u8 = 0xf0;
    /// How far those are that begin beyond the left edge.
    const AROUND: i64 = 256;
    const FLIPPED_ACROSS: u8 = 0x40;
    const FLIPPED_DOWN: u8 = 0x80;
    let (x, y) = state.hero_place();
    let (left, top) = state.camera_place();
    let corner = (x + MIDDLE.0 - SIZE / 2, y + MIDDLE.1 - SIZE / 2);
    let mut dots = vec![Dot::default(); (SIZE * SIZE) as usize];
    let first = first_hero_piece(state);
    let effects = sheet::picture("effects");
    let game = Game::new(state);
    // The first piece is in front.
    for index in (first..first + HERO_PIECES).rev() {
        let piece = CelCursor::from_index(index).read(&game);
        let beyond = z3_engine::drawing::cel::size(&game, index);
        if piece.y >= BELOW {
            continue;
        }
        let place = (
            left + i64::from(piece.x) - i64::from(beyond & 1) * AROUND - corner.0,
            top + i64::from(piece.y) + 1 - corner.1,
        );
        let (across, down) = (
            piece.flags & FLIPPED_ACROSS != 0,
            piece.flags & FLIPPED_DOWN != 0,
        );
        let parts: i64 = if beyond & 2 != 0 { 2 } else { 1 };
        for (part_x, part_y) in (0..parts).flat_map(|y| (0..parts).map(move |x| (x, y))) {
            let number = i64::from(piece.charnum) + part_x + part_y * IN_ROW as i64;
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
                let row = sheet.row(tile_y * SMALL + from(dot_y, down) as usize);
                let dot = row[tile_x * SMALL + from(dot_x, across) as usize];
                let x = place.0 + part.0 * TILE + dot_x;
                let y = place.1 + part.1 * TILE + dot_y;
                let [.., alpha] = dot;
                if alpha != 0 && (0..SIZE).contains(&x) && (0..SIZE).contains(&y) {
                    dots[(y * SIZE + x) as usize] = dot;
                }
            }
        }
    }
    let image = Arc::new(Image::new(SIZE as usize, dots));
    let feet = hero_depth(state);
    show(state, &image, corner, feet);
}

/// Where on the hero's sheet, or the sword's, a tile is that the engine shows
/// under a number: the column and the row.
fn hero_tile_source<'a>(
    game: &Game<'_>,
    (hero, effects): (&'a Hero, &'a Image),
    number: i64,
) -> Option<(&'a Image, usize, usize)> {
    /// Bytes of a tile on the original's sheets, and where those begin.
    const TILE: usize = 32;
    const POSES: u16 = 0x8000;
    const SWORDS: u16 = 0x9000;
    /// The columns of each part of the hero. Their upper half is in the first
    /// row, and the lower half in the second.
    const HEAD: usize = 0;
    const BODY: usize = 2;
    const HANDS: usize = 4;
    const SWORD: usize = 5;
    const AFTER: usize = 7;
    let number = usize::try_from(number).ok()?;
    let (column, row) = (number % IN_ROW, number / IN_ROW);
    let motion = game.motion();
    if row > 1 {
        // Shadows, ripples and grass around the feet.
        return (row * SMALL < effects.height()).then_some((effects, column, row));
    }
    let (source, start, bank, sheet) = match column {
        HEAD..BODY => (motion.head[row], HEAD, POSES, &hero.poses),
        BODY..HANDS => (motion.body[row], BODY, POSES, &hero.poses),
        HANDS => (motion.hands[row], HANDS, POSES, &hero.poses),
        SWORD..AFTER => (motion.sword[row], SWORD, SWORDS, &hero.sword),
        _ => return None,
    };
    let source = usize::from(source.checked_sub(bank)?);
    let tile = source / TILE + column - start;
    let columns = sheet.width() / SMALL;
    let (column, row) = (tile % columns, tile / columns);
    (row * SMALL < sheet.height()).then_some((sheet, column, row))
}

/// A dark panel behind a message, in front of everyone.
fn show_panel(state: &mut GameState) {
    /// The text layer's cells: 32 to a row, and rows of eight dots.
    const CELLS: u16 = 32;
    const CELL: u16 = SMALL as u16;
    const ALL_CELLS: u16 = CELLS * CELLS;
    const SIZE: (i32, i32) = (188, 62);
    const FRAME: Dot = [214, 176, 96, 255];
    const INSIDE: Dot = [18, 20, 44, 225];
    static PANEL: LazyLock<Arc<Image>> = LazyLock::new(|| {
        art::paint(SIZE.0 as usize, SIZE.1 as usize, |x, y| {
            let edge = x == 0 || y == 0 || x == SIZE.0 - 1 || y == SIZE.1 - 1;
            if edge { FRAME } else { INSIDE }
        })
    });
    let cell = state.dialogue().box_corner % ALL_CELLS;
    state.place_artwork(Placed {
        image: PANEL.clone(),
        origin: Origin::Screen,
        x: i64::from(cell % CELLS * CELL),
        y: i64::from(cell / CELLS * CELL) + 2,
        depth: Depth::Characters,
    });
}

fn show_hearts(state: &mut GameState) {
    const IN_LINE: i64 = 12;
    const WIDE: i64 = 8;
    /// Where the first is, across and down.
    const FIRST: i64 = 8;
    let hearts = |amount: i64| (amount + HEART - 1) / HEART;
    let full = hearts(state.amount(Amount::Health));
    let images = [sheet::picture("no-heart"), sheet::picture("heart")];
    for heart in 0..hearts(state.amount(Amount::MaxHealth)) {
        let image = &images[usize::from(heart < full)];
        let (across, down) = (heart % IN_LINE, heart / IN_LINE);
        let (x, y) = (FIRST + across * WIDE, FIRST + down * WIDE);
        show_on_screen(state, image, x, y);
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
    const HARMLESS: u8 = 0x80;
    const NEVER_HURT: u8 = 0x40;
    SpriteInitialProperties {
        flags2: HARMLESS,
        flags3: NEVER_HURT,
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

/// Whether the hero's feet stand on a tile.
#[must_use]
pub fn hero_tile(state: &GameState) -> (i64, i64) {
    let (x, y) = state.hero_place();
    tile_of((x + TILE_SIZE / 2, y + TILE_SIZE))
}

/// The top left dot of a tile.
#[must_use]
pub const fn corner_of((column, row): TilePlace) -> WidePlace {
    (column * TILE_SIZE, row * TILE_SIZE)
}

/// The hero's place when their feet are in the middle of a tile.
#[must_use]
pub const fn standing_on((column, row): (i64, i64)) -> WidePlace {
    (column * TILE_SIZE, row * TILE_SIZE - TILE_SIZE / 2)
}

/// The buttons, as the engine tells which were pressed just now.
#[derive(Clone, Copy, Debug)]
pub struct Button(fn(&Buttons) -> u8, u8);
pub const USE: Button = Button(|buttons| buttons.pressed, 0x40);
pub const TALK: Button = Button(|buttons| buttons.pressed_more, 0x80);
pub const NEXT: Button = Button(|buttons| buttons.pressed_more, 0x40);
pub const DRINK: Button = Button(|buttons| buttons.pressed_more, 0x20);
pub const BACK: Button = Button(|buttons| buttons.pressed_more, 0x10);

/// The buttons of a controller that open menus, as numbers of their own.
pub const START: i64 = 8;
pub const SELECT: i64 = 4;

#[must_use]
pub fn presses(state: &GameState, Button(group, bit): Button) -> bool {
    group(state.buttons()) & bit != 0
}

/// Gives the hero one more heart, and fills all.
pub fn grow(state: &mut GameState) {
    state.add_amount(Amount::MaxHealth, HEART);
    heal(state, i64::MAX / 2);
}

/// Gives coins to the hero.
pub fn earn(state: &mut GameState, coins: i64) {
    state.add_amount(Amount::Money, coins);
}

/// The middle of the hero.
#[must_use]
pub fn middle(state: &GameState) -> WidePlace {
    const DOWN: i64 = 14;
    let (x, y) = state.hero_place();
    (x + TILE_SIZE / 2, y + DOWN)
}

/// The way that the hero faces, a tile across or down.
#[must_use]
pub fn facing(state: &GameState) -> (i64, i64) {
    const WAYS: [(i64, i64); 4] = [(0, -1), (0, 1), (-1, 0), (1, 0)];
    WAYS[usize::from(state.hero().facing >> 1) % WAYS.len()]
}

/// Moves the hero back into the middle of their own tile, along the way that
/// they face. So nothing is ever put on top of them.
pub fn stand_back(state: &mut GameState) {
    let (x, y) = state.hero_place();
    let (own_x, own_y) = standing_on(hero_tile(state));
    let (across, down) = facing(state);
    let back = |own: i64, now: i64, way: i64| if (now - own) * way > 0 { own - now } else { 0 };
    let hero = state.hero_mut();
    hero.x = hero.x.wrapping_add_signed(back(own_x, x, across) as i16);
    hero.y = hero.y.wrapping_add_signed(back(own_y, y, down) as i16);
}

/// The tile that the hero faces, if they stand close to it.
#[must_use]
pub fn tile_ahead(state: &GameState) -> Option<TilePlace> {
    /// From their middle to the middle of the tile.
    const CLOSE: i64 = 24;
    let (column, row) = hero_tile(state);
    let (across, down) = facing(state);
    let ahead = (column + across, row + down);
    let (x, y) = middle(state);
    let far = if across == 0 {
        (ahead.1 * TILE_SIZE + TILE_SIZE / 2 - y).abs()
    } else {
        (ahead.0 * TILE_SIZE + TILE_SIZE / 2 - x).abs()
    };
    (far < CLOSE).then_some(ahead)
}

#[must_use]
pub fn is_swinging(state: &GameState) -> bool {
    (1..9).contains(&state.hero().sword_step)
}

/// Takes health from the hero and throws them back.
pub fn hurt(state: &mut GameState, from: WidePlace, damage: u8) {
    if state.hero().blinks_for | state.hero().untouchable != 0 {
        return;
    }
    const SPEED: i64 = 24;
    const TURNS: u8 = 14;
    let (across, down) = toward(from, middle(state), SPEED);
    state.hero_mut().knocked_back_for = TURNS;
    state.hero_mut().speed_x = (across as i8 as u8).cast_signed();
    state.hero_mut().speed_y = (down as i8 as u8).cast_signed();
    state.hero_mut().recoil = 1;
    state.hero_mut().damage = damage;
}

/// The tile that a dot is on.
#[must_use]
pub const fn tile_of((x, y): WidePlace) -> TilePlace {
    (x.div_euclid(TILE_SIZE), y.div_euclid(TILE_SIZE))
}

/// The middle of a character at a place.
#[must_use]
pub const fn middle_of_character((x, y): WidePlace) -> WidePlace {
    (x + TILE_SIZE / 2, y + TILE_SIZE / 2)
}

/// The dot in the middle of a tile.
#[must_use]
pub const fn middle_of((column, row): TilePlace) -> WidePlace {
    (
        column * TILE_SIZE + TILE_SIZE / 2,
        row * TILE_SIZE + TILE_SIZE / 2,
    )
}

/// The speed from one place to another.
#[must_use]
pub fn toward(from: WidePlace, to: WidePlace, speed: i64) -> (i64, i64) {
    let (across, down) = ((to.0 - from.0) as f64, (to.1 - from.1) as f64);
    let far = across.hypot(down).max(1.0);
    let part = |way: f64| (way / far * speed as f64).round() as i64;
    (part(across), part(down))
}

/// A speed in one of so many directions around.
#[must_use]
pub fn around(number: i64, count: i64, speed: i64) -> (i64, i64) {
    let turn = std::f64::consts::TAU * number as f64 / count as f64;
    let (down, across) = turn.sin_cos();
    let part = |way: f64| (way * speed as f64).round() as i64;
    (part(across), part(down))
}

/// How many turns were played.
#[must_use]
pub fn turns(state: &GameState) -> i64 {
    state.number(facts::TURNS)
}

/// Breaks a text into lines, unless it has some already. After three of them
/// the panel waits for a button.
#[must_use]
pub fn lines(text: &str) -> String {
    if text.contains('\n') {
        return text.to_owned();
    }
    let (asked, answers) = text.split_at(text.find(POINTER).unwrap_or(text.len()));
    let answers = answers.split(POINTER).skip(1).map(str::trim);
    let answers = answers.map(|answer| format!("\n{POINTER} {answer}"));
    wrapped(asked) + &answers.collect::<String>()
}

fn wrapped(text: &str) -> String {
    const LETTERS: usize = 22;
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        match lines.last_mut() {
            Some(line) if line.len() + 1 + word.len() <= LETTERS => {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.push(word.to_owned()),
        }
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nobody_floats_on_the_empty_rows_of_their_picture() {
        let image = |empty: usize| {
            let dot = |row| {
                if row < 20 - empty {
                    [9, 9, 9, 255]
                } else {
                    [0; 4]
                }
            };
            Arc::new(Image::new(16, (0..320).map(|at| dot(at / 16)).collect()))
        };
        for empty in [0, 3, 7] {
            let mut state = GameState::default();
            stand_on_shadow(&mut state, &image(empty), (100, 100));
            let [shadow, body] = state.artwork() else {
                panic!("a shadow and a body");
            };
            let feet = body.y + 20 - empty as i64;
            assert_eq!((shadow.y, feet), (111, 117));
        }
    }
}
