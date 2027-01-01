//! What the village says, and the smith's work.

use z3_engine::game_state::GameState;
use z3_engine::state::numbers::Amount;
use z3_kit::cast::{Ask, Talk};
use z3_kit::shop;
use z3_kit::stage::facts;

use super::{fact, words};

pub const EDGE_PRICE: i64 = 40;
const MOST_EDGE: i64 = 1;

const fn talk(says: fn(&GameState) -> u16) -> Talk {
    Talk { says, asks: None }
}

pub static ELDER: Talk = talk(|state| match state.number(fact::SHARDS) {
    0 => words::ELDER_FIRST,
    1 => words::ELDER_SECOND,
    _ if state.flag(facts::WON) => words::ELDER_DONE,
    _ => words::ELDER_THIRD,
});
pub static MERCHANT: Talk = talk(|_| words::SHOP);
pub static VILLAGER: Talk = talk(|_| words::VILLAGER);
pub static HOODED: Talk = talk(|_| words::HOODED);
pub static WANDERER: Talk = talk(|_| words::WANDERER);
pub static SMITH: Talk = Talk {
    says: |state| {
        if wants_edge(state) {
            words::SMITH_OFFER
        } else {
            words::SMITH_BEST
        }
    },
    asks: Some(Ask {
        now: |state| wants_edge(state) && state.amount(Amount::Money) >= EDGE_PRICE,
        question: words::SMITH_ASKS,
        answer: |state, agreed| {
            if agreed && shop::pay(state, EDGE_PRICE) {
                state.add_number(fact::EDGE, 1);
                words::SMITH_DONE
            } else {
                words::SMITH_WAITS
            }
        },
    }),
};

/// Whether the smith can still make the sword sharper.
pub fn wants_edge(state: &GameState) -> bool {
    state.number(fact::EDGE) < MOST_EDGE
}
