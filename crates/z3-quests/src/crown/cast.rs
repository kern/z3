//! Everyone on the isle and below it: who they are, how strong, and what they do.

use z3_engine::characters::bodies::Gait;
use z3_engine::game_state::GameState;
use z3_engine::overworld::land::WidePlace;
use z3_kit::adventure::Adventure;
use z3_kit::cast::{Act, Cast, Guard, Kind, Lift, Rank, Size, kind, person};
use z3_kit::dungeon::{fact as kept, show_way_out};
use z3_kit::partner::Partner;
use z3_kit::rulers::{ASLEEP, HEAP, Ruler};
use z3_kit::stage::tile_of;
use z3_kit::things::{self, What};

use super::dungeon::DUNGEONS;
use super::hero::GEAR;
use super::{fact, talk, words};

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
        guard: Guard::HardIn(ASLEEP),
        ..strong(
            kind(
                b'Y',
                "cyclops",
                22,
                (28, 1),
                Act::Rule(Ruler::Warden(What::Spell)),
            ),
            "One-Eyed Warden",
        )
    },
    Kind {
        guard: Guard::BareIn(HEAP),
        ..strong(
            kind(
                b'O',
                "bonelord",
                24,
                (32, 1),
                Act::Rule(Ruler::Captain(What::Star)),
            ),
            "Bone Captain",
        )
    },
    Kind {
        lift: Lift::Ground,
        ..ruler(
            kind(
                b'M',
                "moth",
                28,
                (48, 1),
                Act::Rule(Ruler::Moth(What::Fire, [5, 8])),
            ),
            "Ember Moth",
            (0, 0, 0),
        )
    },
    Kind {
        guard: Guard::Hard,
        chill: 60,
        ..ruler(
            kind(
                b'I',
                "eye",
                28,
                (72, 1),
                Act::Rule(Ruler::Eye(What::Star, [(3, 120), (6, 90)])),
            ),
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
            kind(
                b'D',
                "beast",
                44,
                (80, 2),
                Act::Rule(Ruler::Beast(What::Fire)),
            ),
            "Masked Guardian",
            (0, 0, 0),
        )
    },
    // Nothing in the king is left to freeze.
    Kind {
        chill: 0,
        ..ruler(
            kind(
                b'K',
                "king",
                26,
                (130, 2),
                Act::Rule(Ruler::King([What::Fire, What::Star], What::Spell)),
            ),
            "The Hollow King",
            (4, 3, 6),
        )
    },
    person(ELDER, "elder", Act::Talk(&talk::ELDER)),
    person(SMITH, "smith", Act::Talk(&talk::SMITH)),
    person(MERCHANT, "merchant", Act::Talk(&talk::MERCHANT)),
    person(VILLAGER, "villager", Act::Talk(&talk::VILLAGER)),
    person(HOODED, "hooded", Act::Talk(&talk::HOODED)),
    person(WANDERER, "villager", Act::Talk(&talk::WANDERER)),
    person(STRAY, "penguin", Act::Join(&PIP, words::PIP)),
];

/// The letters of the village, which no plan of a dungeon has.
pub const ELDER: u8 = b'1';
pub const SMITH: u8 = b'2';
pub const MERCHANT: u8 = b'3';
pub const VILLAGER: u8 = b'4';
pub const HOODED: u8 = b'5';
pub const WANDERER: u8 = b'6';
pub const STRAY: u8 = b'7';

/// A penguin far from home, in colors of its own.
pub static PIP: Partner = Partner::new(("penguin", 2), &Gait::LOOKS_LEFT, fact::PIP);

pub static CAST: Cast = Cast::armed(KINDS, &GEAR, Some(&DUNGEONS));

/// A ruler fell, and leaves what the story needs.
pub fn on_ruler_fallen(state: &mut GameState, ruler: &Kind, place: WidePlace) {
    if ruler.pictures == "king" {
        state.set_flag(fact::KING_FELL, true);
        return;
    }
    let Some((dungeon, works)) = DUNGEONS.current(state) else {
        return;
    };
    // Not into a wall, and apart from each other.
    let beside = |state: &_, away: i64| CAST.floor_near(state, (place.0 + away, place.1));
    state.set_flag(kept::fell(dungeon), true);
    if ruler.pictures == "beast" {
        Adventure::say_next(state, words::BEAST_FELL);
        let heart = beside(state, 0);
        things::add(state, What::BigHeart, heart, (0, 0));
        return;
    }
    let (heart, shard) = (beside(state, -14), beside(state, 14));
    things::add(state, What::BigHeart, heart, (0, 0));
    things::add(state, What::Shard, shard, (0, 0));
    if let Some(room) = works.plan.room_at(tile_of(place)) {
        show_way_out(state, dungeon, works, room);
    }
}
