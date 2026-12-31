//! What is shown on the screen above everything: what the hero carries, the
//! dungeon, the names of places and a ruler's health.

use z3_engine::fields as at;
use z3_engine::game_state::GameState;
use z3_engine::numbers::Amount;

use super::hero::GEAR;
use super::{dungeon, fact, foes};
use z3_kit::panel::{show_bar, show_dungeon, show_gear, show_title};
use z3_kit::stage::{self, LIGHT, write};

/// The slot, kind and health of a ruler who fights now.
pub fn boss(state: &GameState) -> Option<(usize, u8, i64)> {
    let (_, works) = dungeon::current(state)?;
    let here = works.plan.room_at(stage::hero_tile(state))?;
    (0..16).find_map(|slot| {
        let kind = state.get_u8(at::SPRITE_TYPE + slot);
        let awake = state.get_u8(at::SPRITE_STATE + slot) == 9;
        if !awake || !foes::is_strong(kind) {
            return None;
        }
        let (x, y) = state.character_place(slot);
        let room = works.plan.room_at(stage::tile_of((x + 8, y + 8)))?;
        let health = state.amount(Amount::CharacterHealth(slot as u8));
        (room.at == here.at).then_some((slot, kind, health))
    })
}

pub fn show(state: &mut GameState) {
    if let Some((number, works)) = dungeon::current(state) {
        show_dungeon(state, number, works);
    }
    show_gear(state, &GEAR);
    show_boss(state);
    show_name(state);
}

/// The name of a place that the hero just came to.
fn show_name(state: &mut GameState) {
    const TURNS: i64 = 150;
    let came = state.number(fact::CAME);
    if came == 0 || state.number(stage::facts::TURNS) - came > TURNS {
        return;
    }
    let name = dungeon::current(state).map_or("Hearthome Isle", |(_, works)| works.plan.name);
    show_title(state, name);
}

fn show_boss(state: &mut GameState) {
    let Some((_, kind, health)) = boss(state) else {
        return;
    };
    let all = foes::health(kind).unwrap_or(1);
    show_bar(state, (40, 206, 140), (health, all), [214, 52, 60]);
    write(state, foes::title(kind), 40, 194, LIGHT);
}
