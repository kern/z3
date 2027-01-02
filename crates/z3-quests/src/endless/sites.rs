//! What is built in a world: villages, shops, ruins, caves and dungeons.

use z3_kit::architect::Recipe;
use z3_kit::architect::chambers::{CLOISTERS, GUARDROOMS, HOLLOWS};
use z3_kit::blocks::{Block, Grain};
use z3_kit::caves::Cave;
use z3_kit::dungeon::Treasure;
use z3_kit::places::{Building, Deep, EMPTY, Folk, Sign, Site, Sites, Trade, Under, Walls};
use z3_kit::shop::{Goods, Offer, Words};
use z3_kit::sounds;
use z3_kit::things::What;

use super::biomes::{DESERT, MARSH, MOUNTAINS, PLAINS, SNOW, WOODS};
use super::cast::{self, FROST_STAR, GALE_DISC, GEAR, QUAKE_HAMMER, SUN_BOW};
use super::words;

pub const TRADE: Trade = Trade {
    gear: &GEAR,
    words: Words {
        potion: words::GOT_POTION,
        heart: words::GOT_HEART,
        poor: words::POOR,
        full: words::FULL,
    },
    give: cast::give,
};

/// How far the light from a door reaches at night, in dots.
const LAMPLIGHT: i64 = 60;

const fn building(
    picture: &'static str,
    plan: &'static [&'static str],
    count: [i64; 2],
) -> Building {
    Building {
        picture,
        plan,
        color: None,
        count,
        path: false,
        central: false,
        light: 0,
    }
}

/// A house with a path to it.
const fn house(picture: &'static str, plan: &'static [&'static str], count: [i64; 2]) -> Building {
    Building {
        path: true,
        light: LAMPLIGHT,
        ..building(picture, plan, count)
    }
}

/// The one building of a place, with a way in.
const fn gate(picture: &'static str, plan: &'static [&'static str]) -> Building {
    Building {
        central: true,
        ..house(picture, plan, [1, 1])
    }
}

const fn ware(goods: Goods, picture: &'static str, price: i64) -> Offer {
    Offer {
        goods,
        picture,
        price,
        place: (0, 0),
    }
}

const fn folk(kinds: &'static [u8], count: [i64; 2]) -> Folk {
    Folk {
        kinds,
        count,
        returns: true,
    }
}

/// Those who guard something do not come back.
const fn guards(kinds: &'static [u8], count: [i64; 2]) -> Folk {
    Folk {
        returns: false,
        ..folk(kinds, count)
    }
}

const POTION: Offer = ware(Goods::Potion(4), "potion-1", 15);
const DISC: Offer = ware(Goods::Weapon(GALE_DISC), "disc", 40);
/// Each place has one.
const HEART: Offer = ware(Goods::Heart(0), "big-heart", 80);
const SIGN: Option<Sign> = Some(Sign::Points(words::WAYS));

const VILLAGE: Site = Site {
    names: &[
        "Alderbrook",
        "Bramblewick",
        "Copperfold",
        "Dunmere",
        "Elmsworth",
        "Fernhollow",
        "Greywater",
        "Hartsfield",
        "Ivybridge",
        "Juniper Green",
        "Kettleby",
        "Larkspur",
        "Mossgate",
        "Nettlecombe",
        "Oakhurst",
        "Pinewick",
        "Quillstead",
        "Ravensford",
        "Saltmarket",
        "Thistledown",
        "Underhill",
        "Willowmere",
        "Yarrow",
        "Zephyr Hill",
    ],
    song: Some(sounds::GARDEN_SONG),
    biomes: &[PLAINS, WOODS, DESERT, SNOW],
    often: 14,
    size: (30, 28),
    square: 2,
    buildings: &[
        house("blue-house", &["######"; 6], [0, 2]),
        house("red-house", &["######"; 5], [1, 3]),
        house("hut", &["####"; 4], [1, 2]),
        building("statue", &["##"; 3], [0, 1]),
        building("round-tree", &["##"; 2], [0, 3]),
    ],
    folk: &[folk(&[cast::WISE], [1, 1]), folk(cast::VILLAGERS, [1, 3])],
    seller: Some(cast::SELLER),
    wares: &[POTION, HEART],
    sign: SIGN,
    ..EMPTY
};

/// A hut in the wilderness, with someone who sells more than those at home.
const TRADER: Site = Site {
    names: &["Trading Post"],
    song: Some(sounds::GARDEN_SONG),
    biomes: &[PLAINS, WOODS, DESERT, SNOW, MARSH, MOUNTAINS],
    often: 3,
    size: (20, 18),
    square: 1,
    buildings: &[house("hut", &["####"; 4], [1, 1])],
    folk: &[folk(&[cast::STRANGER], [0, 1])],
    seller: Some(cast::SELLER),
    wares: &[POTION, DISC, HEART],
    sign: SIGN,
    ..EMPTY
};

const COMMON: &[Treasure] = &[Treasure::Coins(20), Treasure::Coins(30), Treasure::Potion];
const RARE: &[Treasure] = &[Treasure::Heart, Treasure::Coins(60), Treasure::Potion];

const RUINS: Site = Site {
    biomes: &[PLAINS, WOODS, DESERT, SNOW, MARSH, MOUNTAINS],
    often: 5,
    size: (26, 24),
    buildings: &[
        building("pillar", &["#"; 2], [1, 5]),
        building("statue", &["##"; 3], [0, 1]),
        building("bones", &["."], [0, 3]),
    ],
    walls: Some(Walls {
        block: Block {
            name: "ruin",
            top: [150, 146, 158],
            front: [112, 106, 124],
            grain: Grain::Bricks,
        },
        rooms: [1, 3],
        columns: [7, 11],
        rows: [6, 9],
        standing: 72,
    }),
    folk: &[guards(&[cast::SKELETON, cast::GUARD, cast::WIZARD], [1, 4])],
    chests: &[COMMON],
    ..EMPTY
};

/// Far from home they hold more, and more live there.
const OLD_RUINS: Site = Site {
    from: 300,
    often: 3,
    folk: &[guards(&[cast::GUARD, cast::WIZARD], [3, 6])],
    chests: &[COMMON, RARE],
    ..RUINS
};

const CAVE_MOUTH: &[&str] = &[
    "##########",
    "##########",
    ".########.",
    ".########.",
    "..##vv##..",
];
const CHAPEL: &[&str] = &[
    "########", "########", "########", "########", "###vv###", "###..###",
];
const TEMPLE: &[&str] = &[
    "###############",
    "###############",
    "###############",
    "#######.#######",
    "#######v#######",
    "#.....#.#.....#",
    "#.....#.#.....#",
    "......#.#......",
    "......#.#......",
    "...............",
    "...............",
];

const fn cave(prefix: &'static str, cells: [i64; 2], groups: &'static [&'static str]) -> Cave {
    Cave {
        prefix,
        cells,
        groups,
        prizes: COMMON,
        sunken: Some(b' '),
        dark: 30,
    }
}

const CAVE: Site = Site {
    names: &[
        "Dripping Cave",
        "Bat Hole",
        "Old Den",
        "Echo Cave",
        "Narrow Hollow",
        "Crooked Burrow",
    ],
    biomes: &[PLAINS, WOODS],
    often: 4,
    size: (16, 18),
    square: 1,
    buildings: &[gate("cave", CAVE_MOUTH)],
    under: Some(Under::Cave(&[
        Deep {
            from: 0,
            all: &[
                cave("root-", [1, 2], &["bb", "ee", "k"]),
                Cave {
                    sunken: Some(b'~'),
                    ..cave("tide-", [1, 2], &["bb", "hh", "e"])
                },
            ],
        },
        Deep {
            from: 250,
            all: &[
                cave("root-", [2, 4], &["kkb", "eeh", "bbb"]),
                Cave {
                    sunken: Some(b'~'),
                    ..cave("tide-", [2, 4], &["qq", "hhb", "mb"])
                },
                cave("keep-", [2, 3], &["gk", "wb", "kk"]),
            ],
        },
        Deep {
            from: 700,
            all: &[
                Cave {
                    prizes: RARE,
                    ..cave("root-", [3, 6], &["kkkk", "ffbb", "ookk"])
                },
                Cave {
                    prizes: RARE,
                    ..cave("keep-", [3, 6], &["ggw", "wwf", "ggkk"])
                },
            ],
        },
    ])),
    ..EMPTY
};

/// The same in rock, where there is no grass around it.
const ROCKY_CAVE: Site = Site {
    biomes: &[DESERT, SNOW, MARSH, MOUNTAINS],
    buildings: &[Building {
        color: Some([138, 122, 116]),
        ..gate("cave", CAVE_MOUTH)
    }],
    ..CAVE
};

const PRIZES: &[Treasure] = &[Treasure::Heart, Treasure::Potion, Treasure::Coins(40)];

/// A dungeon close to the start. The weapon that it needs is always in it, so
/// that the hero may begin with any.
const HOLLOW: Recipe = Recipe {
    name: "",
    prefix: "root-",
    seed: 0,
    size: (4, 3),
    rooms: 6,
    weapon: (SUN_BOW, What::Bolt),
    had: &[],
    secret: None,
    sunken: b' ',
    groups: &["kk", "ee", "bb", "ek", "hh"],
    captains: "O",
    rulers: "M",
    prizes: PRIZES,
    chambers: HOLLOWS,
};
const CLOISTER: Recipe = Recipe {
    prefix: "tide-",
    weapon: (FROST_STAR, What::Frost),
    sunken: b'~',
    groups: &["qq", "hh", "m", "hb", "eh"],
    rulers: "I",
    chambers: CLOISTERS,
    ..HOLLOW
};
const KEEP: Recipe = Recipe {
    prefix: "keep-",
    weapon: (QUAKE_HAMMER, What::Quake),
    groups: &["g", "kk", "w", "kb", "ek"],
    rulers: "M",
    chambers: GUARDROOMS,
    ..HOLLOW
};

const NEAR: u64 = 0;
const FAR: u64 = 350;
const FARTHER: u64 = 900;
const FARTHEST: u64 = 2000;

/// From the first to the last, dungeons have more rooms and worse foes, and
/// other rulers once they are far away.
macro_rules! depths {
    ($first:expr, $($groups:expr),* ; $ruler:expr, $last:expr) => {{
        const GROUPS: [&[&str]; 3] = [$($groups),*];
        Some(Under::Dungeon(&[
            Deep {
                from: NEAR,
                all: &[$first],
            },
            Deep {
                from: FAR,
                all: &[Recipe { size: (4, 4), rooms: 8, groups: GROUPS[0], ..$first }],
            },
            Deep {
                from: FARTHER,
                all: &[Recipe { captains: "Y", size: (5, 4), rooms: 10, groups: GROUPS[1], rulers: $ruler, ..$first }],
            },
            Deep {
                from: FARTHEST,
                all: &[Recipe { captains: "YO", size: (6, 5), rooms: 14, groups: GROUPS[2], rulers: $last, ..$first }],
            },
        ]))
    }};
}

const HOLLOW_GATE: Site = Site {
    names: &[
        "Root Hollow",
        "Rotten Deep",
        "Tangled Halls",
        "Moth Nest",
        "Worm Cellar",
        "Burrow of Embers",
    ],
    biomes: &[PLAINS, WOODS],
    often: 4,
    size: (18, 20),
    square: 1,
    buildings: &[gate("cave", CAVE_MOUTH), building("bones", &["."], [1, 3])],
    sign: None,
    under: depths!(
        HOLLOW,
        &["kkk", "ehe", "kbb", "hhh", "ook"],
        &["kkkb", "ooo", "ffk", "ehhe", "rrk"],
        &["okok", "fffk", "gkk", "oogf", "wkkw"];
        "M", "MK"
    ),
    ..EMPTY
};

const CLOISTER_GATE: Site = Site {
    names: &[
        "Drowned Chapel",
        "Winter Cloister",
        "Hall of Tides",
        "Silent Abbey",
        "Frozen Choir",
        "Well of Eyes",
    ],
    biomes: &[MARSH, SNOW],
    often: 6,
    size: (18, 22),
    square: 1,
    buildings: &[
        gate("chapel", CHAPEL),
        building("pillar", &["#"; 2], [1, 3]),
    ],
    under: depths!(
        CLOISTER,
        &["qq", "hw", "mm", "whh", "qb"],
        &["qqq", "mw", "qf", "wwh", "mmh"],
        &["qqqq", "mmw", "wwf", "qqmm", "wfwf"];
        "I", "IK"
    ),
    ..EMPTY
};

const KEEP_GATE: Site = Site {
    names: &[
        "Hollow Keep",
        "Tomb of Masks",
        "Broken Crown",
        "Sunken Throne",
        "Hall of Guards",
        "Dust Palace",
    ],
    biomes: &[DESERT, MOUNTAINS],
    often: 6,
    size: (23, 32),
    square: 1,
    buildings: &[
        gate("temple", TEMPLE),
        building("pillar", &["#"; 2], [0, 4]),
    ],
    under: depths!(
        KEEP,
        &["gg", "kkk", "ww", "gk", "gb"],
        &["ggk", "gf", "www", "kgk", "gwf"],
        &["ggg", "gwgw", "kkkk", "ffgg", "wwwg"];
        "D", "DK"
    ),
    ..EMPTY
};

static ALL: [Site; 9] = [
    VILLAGE,
    TRADER,
    RUINS,
    OLD_RUINS,
    CAVE,
    ROCKY_CAVE,
    HOLLOW_GATE,
    CLOISTER_GATE,
    KEEP_GATE,
];

pub const SITES: Sites = Sites {
    apart: 56,
    all: &ALL,
    first: Some(0),
};
