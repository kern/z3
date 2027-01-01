//! What the hero carries: four weapons besides the sword, magic and potions.

use z3_engine::game_state::GameState;
use z3_kit::adventure::Adventure;
use z3_kit::gear::{Gear, Numbers, Weapon};
use z3_kit::things::What;

use super::{fact, words};

pub const SUN_BOW: u8 = 0;
pub const FROST_STAR: u8 = 1;
pub const QUAKE_HAMMER: u8 = 2;
pub const GALE_DISC: u8 = 3;

pub static GEAR: Gear = Gear {
    weapons: &[
        Weapon {
            what: What::Bolt,
            picture: "bow",
            cost: 3,
            wait: 16,
            damage: 4,
            found: words::SUN_BOW,
        },
        Weapon {
            what: What::Frost,
            picture: "frost",
            cost: 3,
            wait: 20,
            damage: 2,
            found: words::FROST_STAR,
        },
        Weapon {
            what: What::Quake,
            picture: "hammer",
            cost: 8,
            wait: 34,
            damage: 8,
            found: words::QUAKE_HAMMER,
        },
        Weapon {
            what: What::Disc,
            picture: "disc",
            cost: 0,
            wait: 12,
            damage: 1,
            found: words::GALE_DISC,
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
