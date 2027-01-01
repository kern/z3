//! Everyone in the way: who they are, how strong, and what they do.

use z3_engine::game::Game;
use z3_kit::dungeon::{fact as kept, show_way_out};
use z3_kit::foes::{Act, Foes, Guard, Kind, Lift, Rank, Size, kind};
use z3_kit::stage::tile_of;
use z3_kit::things::{self, What};

use super::dungeon::DUNGEONS;
use super::hero::GEAR;
use super::{ADVENTURE, fact, rulers, words};

const fn strong(kind: Kind, title: &'static str) -> Kind {
    Kind {
        title,
        rank: Rank::Strong,
        size: Size::Large,
        ..kind
    }
}

const fn ruler(kind: Kind, title: &'static str, (high, sway, pace): (i64, u8, i64)) -> Kind {
    Kind {
        rank: Rank::Ruler,
        size: Size::Huge,
        lift: Lift::Hover { high, sway, pace },
        ..strong(kind, title)
    }
}

const KINDS: &[Kind] = &[
    kind(b'r', "spitter", 20, (4, 0), Act::Spit(What::Rock)),
    kind(b'o', "boar", 22, (8, 1), Act::March(What::Rock)),
    kind(b'k', "skeleton", 19, (6, 1), Act::Dodge),
    kind(b'm', "mummy", 19, (14, 1), Act::Shamble),
    kind(b'g', "guard", 27, (12, 1), Act::Charge(18)),
    kind(b'e', "beetle", 20, (4, 0), Act::Scuttle),
    kind(b'h', "hopper", 16, (6, 0), Act::Leap),
    kind(b'b', "bat", 14, (2, 0), Act::Flutter(None)),
    kind(b'f', "firebat", 14, (4, 1), Act::Flutter(Some(What::Fire))),
    kind(b'q', "penguin", 24, (8, 1), Act::Slide),
    kind(b't', "trap", 16, (1, 1), Act::Trap),
    kind(b'l', "loose-tile", 16, (1, 1), Act::Loose),
    kind(b'w', "wizard", 16, (6, 1), Act::Phantom),
    Kind {
        guard: Guard::HardIn(rulers::ASLEEP),
        ..strong(
            kind(b'Y', "cyclops", 22, (28, 1), Act::Own),
            "One-Eyed Warden",
        )
    },
    Kind {
        guard: Guard::BareIn(rulers::HEAP),
        ..strong(
            kind(b'O', "bonelord", 24, (32, 1), Act::Own),
            "Bone Captain",
        )
    },
    Kind {
        lift: Lift::Ground,
        ..ruler(
            kind(b'M', "moth", 28, (48, 1), Act::Own),
            "Ember Moth",
            (0, 0, 0),
        )
    },
    Kind {
        guard: Guard::Hard,
        chill: 60,
        ..ruler(
            kind(b'I', "eye", 28, (72, 1), Act::Own),
            "Winter Eye",
            (6, 4, 9),
        )
    },
    Kind {
        size: Size::Vast,
        lift: Lift::Ground,
        shadow: false,
        guard: Guard::Mask(3),
        chill: 20,
        ..ruler(
            kind(b'D', "beast", 44, (80, 2), Act::Own),
            "Masked Guardian",
            (0, 0, 0),
        )
    },
    // Nothing in the king is left to freeze.
    Kind {
        chill: 0,
        ..ruler(
            kind(b'K', "king", 26, (130, 2), Act::Own),
            "The Hollow King",
            (4, 3, 6),
        )
    },
];

/// Numbers of the kinds that belong to the village.
pub const FOLK: u8 = 32;

pub static FOES: Foes = Foes::new(KINDS, &GEAR, &DUNGEONS, fact::FELLED);

/// Someone fell. Rulers leave what the story needs.
pub fn fall(game: &mut Game<'_>, slot: usize, number: u8) {
    let Some((dungeon, place)) = FOES.fall(game, slot, number) else {
        return;
    };
    let state = game.bytes_mut();
    // Not into a wall, and apart from each other.
    let beside = |state: &_, away: i64| FOES.floor_near(state, (place.0 + away, place.1));
    match KINDS[usize::from(number)].pictures {
        "king" => state.set_flag(fact::KING_FELL, true),
        "beast" => {
            state.set_flag(kept::fell(dungeon), true);
            ADVENTURE.say_next(state, words::BEAST_FELL);
            let heart = beside(state, 0);
            things::add(state, What::BigHeart, heart, (0, 0));
        }
        _ => {
            state.set_flag(kept::fell(dungeon), true);
            let (heart, shard) = (beside(state, -14), beside(state, 14));
            things::add(state, What::BigHeart, heart, (0, 0));
            things::add(state, What::Shard, shard, (0, 0));
            let works = &DUNGEONS.0[dungeon];
            if let Some(room) = works.plan.room_at(tile_of(place)) {
                show_way_out(state, dungeon, works, room);
            }
        }
    }
}
