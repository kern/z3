//! The first screen of a quest: three games to go on with, begin or erase. As
//! in the original, a direction goes round and the cursor starts at the first.

use z3_engine::game::Game;
use z3_engine::game_state::GameState;
use z3_engine::state::numbers::Amount;

use crate::art::{self, Color, Dot};
use crate::sheet::picture;
use crate::sounds;
use crate::stage::{self, HEART, LETTER, LIGHT, SCREEN, facts, show_on_screen, write};
use crate::worlds;

/// How many games are kept.
pub const GAMES: usize = 3;
/// The line below the games.
const ERASE: i64 = GAMES as i64;
const DARK: u8 = 0;
const BRIGHT: u8 = 15;
const DIM: Color = [142, 140, 160];
const ALARM: Color = [240, 120, 110];

/// What pressing a button on a game does.
#[derive(Clone, Copy, Eq, PartialEq)]
enum Purpose {
    Play,
    Erase,
    /// The same once more, to be sure.
    EraseForSure,
}

impl Purpose {
    fn now(state: &GameState) -> Self {
        match state.number(facts::ERASING) {
            0 => Self::Play,
            1 => Self::Erase,
            _ => Self::EraseForSure,
        }
    }
}

/// Runs a turn of the screen. True once a game was chosen, which is then loaded
/// if it was kept. Without any kept game there is nothing to choose.
pub fn choose(game: &mut Game<'_>, save_file: &mut [u8]) -> bool {
    const UP: u8 = 8;
    const DOWN: u8 = 4;
    /// A, B, Y and Start.
    const AGREES: u8 = 0xd0;
    let state = game.bytes_mut();
    if state.current_land().is_some() {
        return true;
    }
    let kept: Vec<_> = (0..GAMES)
        .map(|number| state.kept_game(number, save_file))
        .collect();
    let free = kept.iter().position(Option::is_none);
    let is_new = state.flag(facts::ANEW) && free.is_some();
    if is_new || kept.iter().all(Option::is_none) {
        state.set_number(facts::SLOT, free.unwrap_or(0) as i64);
        return true;
    }
    let pressed = state.buttons().pressed;
    let agrees = (pressed | state.buttons().pressed_more) & AGREES != 0;
    let line = state.number(facts::SLOT);
    let purpose = Purpose::now(state);
    let mut chosen = false;
    if pressed & (UP | DOWN) != 0 {
        let step = if pressed & UP != 0 { ERASE } else { 1 };
        state.set_number(facts::SLOT, (line + step) % (ERASE + 1));
        if purpose == Purpose::EraseForSure {
            state.set_number(facts::ERASING, 1);
        }
        stage::play(state, sounds::TICK);
    } else if agrees {
        chosen = agree(state, save_file, &kept, line, purpose);
    }
    if chosen {
        // The game itself comes up from the dark.
        state.display_mut().brightness = DARK;
    } else {
        state.display_mut().brightness = BRIGHT;
        show(state, &kept);
    }
    chosen
}

fn agree(
    state: &mut GameState,
    save_file: &mut [u8],
    kept: &[Option<GameState>],
    line: i64,
    purpose: Purpose,
) -> bool {
    stage::play(state, sounds::TICK);
    if line == ERASE {
        state.set_number(facts::ERASING, i64::from(purpose == Purpose::Play));
        return false;
    }
    let number = line as usize;
    match purpose {
        Purpose::Play => {
            state.continue_game(number, save_file);
            state.set_number(facts::SLOT, line);
            return true;
        }
        Purpose::Erase if kept[number].is_some() => state.set_number(facts::ERASING, 2),
        Purpose::Erase => {}
        Purpose::EraseForSure => {
            state.erase_game(number, save_file);
            state.set_number(facts::ERASING, 0);
            state.set_flag(facts::ERASED, true);
        }
    }
    false
}

fn show(state: &mut GameState, kept: &[Option<GameState>]) {
    const TOP: i64 = 64;
    const APART: i64 = 32;
    const LEFT: i64 = 60;
    /// The window is so far from the edges of the screen.
    const WINDOW: (i32, i32) = (32, 48);
    const WINDOW_BELOW: i32 = 24;
    const FRAME: Dot = [214, 176, 96, 255];
    const INSIDE: Dot = [24, 26, 52, 255];
    const TITLE: i64 = 28;
    /// Down to a single line, and to the second of two.
    const SINGLE: i64 = 4;
    const SECOND: i64 = 11;
    /// Where the time ends, and the left edge of the cursor.
    const TIME: i64 = 212;
    const CURSOR: i64 = 42;
    /// Minutes in an hour. A minute is as many seconds, and each as many turns.
    const SIXTY: i64 = 60;
    let purpose = Purpose::now(state);
    let line = state.number(facts::SLOT);
    let night = art::paint(SCREEN.0 as usize, SCREEN.1 as usize, |x, y| {
        let (right, bottom) = (SCREEN.0 as i32 - 1 - x, SCREEN.1 as i32 - 1 - y);
        let edge = x.min(right) - WINDOW.0;
        match edge.min(y - WINDOW.1).min(bottom - WINDOW_BELOW) {
            0 | 1 => FRAME,
            2.. => INSIDE,
            _ => Dot::default(),
        }
    });
    show_on_screen(state, &night, 0, 0);
    let title = match purpose {
        Purpose::Play => "Whose journey goes on?",
        _ => "Which one is over?",
    };
    let middle = |text: &str| (SCREEN.0 - text.len() as i64 * LETTER) / 2;
    write(state, title, middle(title), TITLE, LIGHT);
    for (number, game) in kept.iter().enumerate() {
        let y = TOP + number as i64 * APART;
        let Some(game) = game else {
            write(state, "A new journey", LEFT, y + SINGLE, DIM);
            continue;
        };
        if purpose == Purpose::EraseForSure && line == number as i64 {
            write(state, "Really? Press again.", LEFT, y + SINGLE, ALARM);
            continue;
        }
        let hearts = game.amount(Amount::MaxHealth) / HEART;
        let coins = game.amount(Amount::Money);
        let minutes = stage::turns(game) / (SIXTY * SIXTY);
        let won = if game.flag(facts::WON) { ", won" } else { "" };
        let place = format!("Journey {}{won}", number + 1);
        write(state, &place, LEFT, y, LIGHT);
        let world = match worlds::seed_of(worlds::home(game)) {
            0 => String::new(),
            seed => format!(", world {seed}"),
        };
        let has = format!("{hearts} hearts, {coins} coins{world}");
        write(state, &has, LEFT, y + SECOND, DIM);
        let time = format!("{}:{:02}", minutes / SIXTY, minutes % SIXTY);
        write(state, &time, TIME - time.len() as i64 * LETTER, y, DIM);
    }
    let last = match purpose {
        Purpose::Play => "Erase one",
        _ => "Go back",
    };
    let y = TOP + ERASE * APART;
    write(state, last, LEFT, y + SINGLE, LIGHT);
    show_on_screen(state, &picture("coin-1"), CURSOR, TOP + line * APART);
}
