//! Creatures and rulers that quests put into their [casts](crate::cast::Cast):
//! how they look, how strong they are and what they do. A quest may change any
//! part of one. Their letters are those of the rooms in
//! [`chambers`](crate::architect::chambers).

use crate::cast::{Act, Guard, Kind, Lift, Rank, Size, kind};
use crate::rulers::{ASLEEP, HEAP, Ruler};
use crate::things::What;

/// Stands like a rock, and its health is shown.
const fn strong(kind: Kind, title: &'static str) -> Kind {
    Kind {
        title,
        rank: Rank::Strong,
        size: Size::Large,
        ..kind
    }
}

/// Rules a dungeon, and hovers.
const fn ruler(kind: Kind, title: &'static str, (high, sway, pace): (i64, u8, i64)) -> Kind {
    Kind {
        rank: Rank::Ruler,
        size: Size::Huge,
        lift: Lift::Hover { high, sway, pace },
        ..strong(kind, title)
    }
}

/// Spits rocks.
pub const SPITTER: Kind = kind(b'r', "spitter", 20, (4, 0), Act::Spit(What::Rock));
/// Marches, and throws rocks.
pub const BOAR: Kind = kind(b'o', "boar", 22, (8, 1), Act::March(What::Rock));
/// Jumps away from the sword.
pub const SKELETON: Kind = kind(b'k', "skeleton", 19, (6, 1), Act::Dodge);
/// Slow, and hard to fell.
pub const MUMMY: Kind = kind(b'm', "mummy", 19, (14, 1), Act::Shamble);
/// Runs at the hero.
pub const GUARD: Kind = kind(b'g', "guard", 27, (12, 1), Act::Charge(18));
/// Runs about.
pub const BEETLE: Kind = kind(b'e', "beetle", 20, (4, 0), Act::Scuttle);
/// Leaps on long legs.
pub const HOPPER: Kind = kind(b'h', "hopper", 16, (6, 0), Act::Leap);
/// Flutters in circles once it is awake.
pub const BAT: Kind = kind(b'b', "bat", 14, (2, 0), Act::Flutter(None));
/// The same, and drops fire.
pub const FIREBAT: Kind = kind(b'f', "firebat", 14, (4, 1), Act::Flutter(Some(What::Fire)));
/// Slides into the hero.
pub const PENGUIN: Kind = kind(b'q', "penguin", 24, (8, 1), Act::Slide);
/// Shoots out of its corner.
pub const TRAP: Kind = kind(b't', "trap", 16, (1, 1), Act::Trap);
/// A tile of the floor that flies at the hero.
pub const LOOSE_TILE: Kind = kind(b'l', "loose-tile", 16, (1, 1), Act::Loose);
/// Comes and goes, and casts spells.
pub const WIZARD: Kind = kind(b'w', "wizard", 16, (6, 1), Act::Phantom);
/// Hard while it sleeps.
pub const WARDEN: Kind = Kind {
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
};
/// Falls to a heap of bones, and is bare then.
pub const CAPTAIN: Kind = Kind {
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
};
/// Rules with fire.
pub const MOTH: Kind = Kind {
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
};
/// Rules with stars of ice.
pub const EYE: Kind = Kind {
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
};
/// Only the hammer breaks its mask.
pub const BEAST: Kind = Kind {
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
};
/// Rules with fire, stars and spells. Nothing in it is left to freeze.
pub const KING: Kind = Kind {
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
};
