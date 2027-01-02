//! Who lives in the wilds and below them, and what the hero carries.

use z3_engine::game_state::GameState;
use z3_kit::adventure::Adventure;
use z3_kit::bestiary;
use z3_kit::cast::{Act, Cast, Kind, Lift, Talk, kind, person};
use z3_kit::dungeon::{Customs, Dungeons, Treasure};
use z3_kit::gear::{self, Gear, Numbers, Spoils, Weapon};
use z3_kit::natives::Native;
use z3_kit::places;
use z3_kit::stage;

use super::{BELOW, wilds, words};

/// The numbers that the quest keeps.
mod fact {
    pub const POTIONS: u64 = 1;
    pub const WEAPONS: u64 = 2;
    pub const CHOSEN: u64 = 3;
    pub const EDGE: u64 = 4;
    pub const KING_FELL: u64 = 5;
    /// The first of those for materials and tools.
    pub const CRAFTS: u64 = 100;
    /// A clock.
    pub const BUSY: u64 = 1;
}

pub const CRAFTS: u64 = fact::CRAFTS;
pub const KING_FELL: u64 = fact::KING_FELL;
/// The sword gets sharper up to so many times.
pub const MOST_EDGE: i64 = 4;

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
    find: |state, _| Adventure::say_next(state, words::GOT_HEART),
};

const SPOILS: Spoils = Spoils {
    heart: words::GOT_HEART,
    coins: words::GOT_COINS,
    potion: words::GOT_POTION,
    sharper: words::SHARPER,
    most_edge: MOST_EDGE,
    worth: 60,
};

/// Gives the hero what was in a chest.
pub fn give(state: &mut GameState, treasure: Treasure) -> u16 {
    GEAR.take(state, treasure, &SPOILS)
}

pub const CUSTOMS: Customs = Customs {
    kind_of: |letter| CAST.named(letter),
    counts: |kind| CAST.counts(kind),
    give,
    key_messages: [words::GOT_KEY, words::GOT_GREAT_KEY, words::GOT_MAP],
};

pub static DUNGEONS: Dungeons = Dungeons::Endless(|land| BELOW.get(land).as_ref());

static ELDER: Talk = Talk {
    says: |state| {
        let wilds = wilds(state);
        places::points(state, wilds, stage::hero_tile(state), words::WAYS)
    },
    asks: None,
};
static MERCHANT: Talk = says(|_| words::SHOP);
static VILLAGER: Talk = says(gossip);
static HOODED: Talk = says(|_| words::HOODED);

const fn says(says: fn(&GameState) -> u16) -> Talk {
    Talk { says, asks: None }
}

/// Everyone in a village says something else, and not always the same.
fn gossip(state: &GameState) -> u16 {
    const WHILE: i64 = 600;
    let (column, row) = stage::hero_tile(state);
    let now = stage::turns(state) / WHILE;
    let all = words::GOSSIP;
    all[(column / 3 + row / 3 + now).rem_euclid(all.len() as i64) as usize]
}

/// Their numbers are their places here.
pub static CAST: Cast = Cast::armed(
    &[
        kind(b'z', "crab", 16, (2, 1), Act::Scuttle),
        bestiary::BEETLE,
        bestiary::HOPPER,
        bestiary::BOAR,
        bestiary::BAT,
        Kind {
            letter: b'n',
            health: 10,
            act: Act::Like(Native::Sandman),
            ..bestiary::MUMMY
        },
        kind(b's', "slime", 16, (4, 1), Act::Hop(48)),
        bestiary::SPITTER,
        bestiary::PENGUIN,
        bestiary::GUARD,
        Kind {
            lift: Lift::Hover {
                high: 6,
                sway: 3,
                pace: 8,
            },
            ..bestiary::FIREBAT
        },
        bestiary::SKELETON,
        bestiary::WIZARD,
        person(b'1', "elder", Act::Talk(&ELDER)),
        person(b'2', "merchant", Act::Talk(&MERCHANT)),
        person(b'3', "villager", Act::Talk(&VILLAGER)),
        person(b'4', "hooded", Act::Talk(&HOODED)),
        bestiary::MUMMY,
        bestiary::TRAP,
        bestiary::LOOSE_TILE,
        bestiary::WARDEN,
        bestiary::CAPTAIN,
        bestiary::MOTH,
        bestiary::EYE,
        bestiary::BEAST,
        bestiary::KING,
        // Both only come at night.
        Kind {
            letter: b'G',
            health: 6,
            ..bestiary::SKELETON
        },
        Kind {
            letter: b'S',
            ..bestiary::WIZARD
        },
    ],
    &GEAR,
    Some(&DUNGEONS),
);

pub const GUARD: u8 = 9;
pub const SKELETON: u8 = 11;
pub const WIZARD: u8 = 12;
pub const WISE: u8 = 13;
pub const SELLER: u8 = 14;
pub const VILLAGERS: &[u8] = &[15];
pub const STRANGER: u8 = 16;
pub const GHOUL: u8 = 26;
pub const SHADE: u8 = 27;
pub const PROWLERS: &[u8] = &[GHOUL, SHADE];
