//! What the hero carries: four weapons besides the sword, magic and potions.

use z3_engine::game_state::GameState;
use z3_kit::adventure::Adventure;
use z3_kit::gear::{self, Gear, Numbers, Weapon};
use z3_kit::things::What;

use super::{fact, words};

pub const SUN_BOW: u8 = 0;
pub const FROST_STAR: u8 = 1;
pub const QUAKE_HAMMER: u8 = 2;
pub const GALE_DISC: u8 = 3;

pub static GEAR: Gear = Gear {
    weapons: &[
        Weapon {
            found: words::SUN_BOW,
            ..gear::BOW
        },
        Weapon {
            found: words::FROST_STAR,
            ..gear::STAR
        },
        Weapon {
            found: words::QUAKE_HAMMER,
            ..gear::HAMMER
        },
        Weapon {
            found: words::GALE_DISC,
            ..gear::DISC
        },
    ],
    numbers: Numbers {
        weapons: fact::WEAPONS,
        chosen: fact::CHOSEN,
        edge: fact::EDGE,
        potions: fact::POTIONS,
        busy: fact::BUSY,
    },
    magic: 64,
    find,
};

fn find(state: &mut GameState, what: What) {
    if what == What::Shard {
        state.add_number(fact::SHARDS, 1);
        Adventure::say_next(state, words::GOT_SHARD);
    } else {
        Adventure::say_next(state, words::GOT_HEART);
    }
}
