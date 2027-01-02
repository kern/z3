//! What the three dungeons are like. The [architect](z3_kit::architect) draws
//! them from this, always the same ones.
//!
//! The letters of inhabitants are those of the [cast](super::cast), all others those
//! of [`z3_kit::dungeon`].

use super::hero;
use z3_kit::architect::Recipe;
use z3_kit::architect::chambers::{CLOISTERS, GUARDROOMS, HOLLOWS};
use z3_kit::dungeon::Treasure;
use z3_kit::things::What;

pub const DUNGEONS: [Recipe; 3] = [
    Recipe {
        name: "Root Hollow",
        prefix: "root-",
        seed: 1,
        size: (4, 3),
        rooms: 8,
        weapon: (hero::SUN_BOW, What::Bolt),
        had: &[],
        // To come back for with the hammer.
        secret: Some(Treasure::Heart),
        sunken: b' ',
        groups: &["kk", "ee", "bb", "ehe", "kbb", "hh"],
        captains: "O",
        rulers: "M",
        prizes: &[Treasure::Coins(20), Treasure::Potion],
        chambers: HOLLOWS,
    },
    Recipe {
        name: "Drowned Chapel",
        prefix: "tide-",
        seed: 1,
        size: (4, 4),
        rooms: 9,
        weapon: (hero::FROST_STAR, What::Frost),
        had: &[What::Bolt],
        secret: None,
        sunken: b'~',
        groups: &["qq", "hw", "mm", "qf", "whh", "mw"],
        captains: "Y",
        rulers: "I",
        prizes: &[Treasure::Heart, Treasure::Potion, Treasure::Coins(20)],
        chambers: CLOISTERS,
    },
    Recipe {
        name: "Hollow Keep",
        prefix: "keep-",
        seed: 1,
        size: (5, 4),
        rooms: 10,
        weapon: (hero::QUAKE_HAMMER, What::Quake),
        had: &[What::Bolt, What::Frost],
        secret: None,
        sunken: b' ',
        groups: &["gg", "gf", "kkk", "www", "gwf", "kgk"],
        captains: "YY",
        rulers: "DK",
        prizes: &[Treasure::Heart, Treasure::Potion, Treasure::Coins(20)],
        chambers: GUARDROOMS,
    },
];
