//! People who stand around and talk, and signs.

use z3_engine::artwork::Depth;
use z3_engine::game::Game;
use z3_engine::game_state::GameState;
use z3_engine::land::TilePlace;

use crate::sheet::{picture, pictures};
use crate::stage;

/// Shows someone who stands in a place, and whether the hero talks to them.
pub fn stand(state: &mut GameState, slot: usize, name: &str) -> bool {
    let (x, y) = state.character_place(slot);
    let bodies = pictures(name);
    let step = (stage::turns(state) / 40) as usize % bodies.len();
    stage::show(state, &picture("shadow"), (x, y + 11), Depth::Characters);
    stage::stand(state, &bodies[step], (x + 8, y + 17));
    let hero = stage::middle(state);
    let near = (hero.0 - x - 8).abs() < 22 && (hero.1 - y - 8).abs() < 26;
    near && stage::is_playing(state) && stage::presses(state, stage::TALK)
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
