//! People who stand around and talk, and signs.

use z3_engine::artwork::Depth;
use z3_engine::game::Game;
use z3_engine::land::TilePlace;
use z3_engine::scenes::QuestScenes;
use z3_engine::sprite::Sprite;

use crate::natives::Mind;
use crate::sheet::{picture, pictures};
use crate::stage::{self, Host};

/// How far around someone the hero can talk to them.
const REACH: u8 = 13;
const HARMLESS: u8 = 0x80;
/// Someone waits for an answer.
const ASKED: u8 = 1;

/// Shows someone who stands in a place. True once the hero talks to them.
pub fn stand<S: QuestScenes>(
    host: &mut Host<'_, S>,
    game: &mut Game<'_>,
    slot: usize,
    name: &str,
) -> bool {
    let state = game.bytes_mut();
    let (x, y) = state.character_place(slot);
    let bodies = pictures(name);
    let step = (stage::turns(state) / 40) as usize % bodies.len();
    stage::show(state, &picture("shadow"), (x, y + 11), Depth::Characters);
    stage::stand(state, &bodies[step], (x + 8, y + 17));
    is_asked(host, game, slot)
}

/// Whether the hero talks to someone who stands in a place now.
pub fn is_asked<S: QuestScenes>(host: &mut Host<'_, S>, game: &mut Game<'_>, slot: usize) -> bool {
    if !stage::is_playing(game.memory()) {
        return false;
    }
    game.set_sprite_flags2(slot, HARMLESS);
    game.set_sprite_flags4(slot, REACH);
    let is_asked = Sprite::new(game.bytes_mut(), host)
        .sprite_is_asked(slot)
        .is_some();
    if is_asked {
        // They do not start over with the button that ends their words.
        game.set_sprite_aux4_delay(slot, 64);
    }
    is_asked
}

/// Asks the hero something. The answer comes in a later turn.
pub fn ask(game: &mut Game<'_>, slot: usize, question: u16) {
    game.set_sprite_ai_state(slot, ASKED);
    stage::say(game, question);
}

/// What the hero answered to someone, once: true for the first answer.
pub fn answer<S: QuestScenes>(
    host: &mut Host<'_, S>,
    game: &mut Game<'_>,
    slot: usize,
) -> Option<bool> {
    if game.sprite(slot).ai_state() != ASKED || !stage::is_playing(game.memory()) {
        return None;
    }
    game.set_sprite_ai_state(slot, 0);
    // They do not start over with the button that chose.
    game.set_sprite_aux4_delay(slot, 64);
    Some(Mind::new(game, host).hears_yes())
}

/// Lets the hero read the sign in front of them. Returns whether they did.
pub fn read_signs(game: &mut Game<'_>, signs: &[(TilePlace, u16)]) -> bool {
    let state = game.memory();
    if !stage::presses(state, stage::TALK) {
        return false;
    }
    let ahead = stage::tile_ahead(state);
    let sign = signs.iter().find(|(place, _)| ahead == Some(*place));
    if let Some((_, said)) = sign {
        stage::say(game, *said);
    }
    sign.is_some()
}
