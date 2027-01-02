//! The isle above the dungeons: a village, roads, woods and the three places
//! that lead down. Thorns and a river keep the hero from two of them until
//! they have found the weapon for it.

use std::sync::LazyLock;

use z3_engine::game_state::GameState;
use z3_engine::overworld::land::TilePlace;

use super::cast::{self, CAST};
use super::hero::GEAR;
use super::{fact, hero, talk, words};
use z3_kit::adventure::Door;
use z3_kit::island::{Building, Chart, Island, Wild};
use z3_kit::shop::{Errand, Goods, Offer, Shop, Words};

/// `~` sea, `T` a tree, `f` woods, `.` meadow, `s` sand, `V` village.
const MAP: &[&str] = &[
    "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~",
    "~~~~TTTTTTT~~~~~~~TTTTTTTTTT~~~~",
    "~~TTTTTTTTTTT~~~~TTTTTTTTTTTTT~~",
    "~~TT......TTT~~~TTT........TTT~~",
    "~TT........TTTTTTT.........TTT~~",
    "~TT........TTTTTTT.........TTT~~",
    "~TT........TTTTTTT.........TTT~~",
    "~TTT......TTTTTTTTT.......TTTT~~",
    "~~TTTT..TTTTTTTTTTTTT...TTTTTT~~",
    "~~TTTT..TTTfffffTTTT~~~~~TTTT~~~",
    "~~TTff....fffffff..........TT~~~",
    "~TTff.....ffffff...........fTT~~",
    "~Tff.......ffff............ffT~~",
    "~T.........................ffT~~",
    "~s......VVVVVV............fffT~~",
    "~ss.....VVVVVV............ffTT~~",
    "~ss.....VVVVVV......ff...ffffT~~",
    "~~ss....VVVVVV.....ffff..TTTTT~~",
    "~~ss...............ff.......T~~~",
    "~~~ss......................T~~~~",
    "~~~~sss.........sss....fff.T~~~~",
    "~~~~~~sssssssssss~~~~~~TTTTT~~~~",
    "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~",
];

pub const START: TilePlace = (44, 85);

const fn building(
    picture: &'static str,
    corner: TilePlace,
    solid: &'static [&'static str],
) -> Building {
    Building {
        picture,
        corner,
        solid,
    }
}
const BUILDINGS: &[Building] = &[
    building("red-house", (33, 70), &["######"; 5]),
    building("blue-house", (47, 69), &["######"; 6]),
    building("hut", (34, 80), &["####"; 4]),
    building("red-house", (48, 82), &["######"; 5]),
    building(
        "cave",
        (99, 90),
        &[
            "##......##",
            "##########",
            ".########.",
            ".########.",
            "..##..##..",
        ],
    ),
    building(
        "chapel",
        (26, 22),
        &[
            "########", "########", "########", "########", "###..###", "###..###",
        ],
    ),
    building(
        "temple",
        (82, 17),
        &[
            "###############",
            "###############",
            "###############",
            "#######.#######",
            "#######.#######",
            "#.....#.#.....#",
            "#.....#.#.....#",
            "......#.#......",
            "......#.#......",
            "...............",
            "...............",
        ],
    ),
];
/// The ways into the dungeons.
pub const DOORS: &[Door] = &[
    Door {
        tiles: &[(103, 94), (104, 94)],
        outside: (103, 96),
    },
    Door {
        tiles: &[(29, 26), (30, 26)],
        outside: (29, 29),
    },
    Door {
        tiles: &[(89, 21)],
        outside: (89, 27),
    },
];

const SMITHY: TilePlace = (39, 83);

static CHART: Chart = Chart {
    map: MAP,
    roads: &[
        &[(44, 86), (44, 67), (30, 67), (30, 29)],
        &[(44, 86), (44, 98), (104, 98), (104, 95)],
        &[(44, 78), (62, 78), (62, 72), (90, 72), (90, 29)],
    ],
    buildings: BUILDINGS,
    squares: &[[(40, 76), (47, 81)]],
    thorns: &[[(24, 47), (31, 48)]],
    signs: &[
        ((46, 66), words::SIGN_EAST),
        ((42, 88), words::SIGN_VILLAGE),
    ],
    fences: &[((33, 76), 5), ((48, 75), 5), ((33, 87), 6), ((55, 82), 1)],
    folk: &[
        (cast::ELDER, (42, 77)),
        (cast::SMITH, SMITHY),
        (cast::MERCHANT, (51, 78)),
        (cast::VILLAGER, (39, 75)),
        (cast::HOODED, (106, 96)),
        (cast::WANDERER, (92, 56)),
        (cast::STRAY, (22, 82)),
    ],
    shop: &SHOP,
    wild: Wild {
        cast: &CAST,
        at: |place| match place {
            (_, ..45) if place.0 < 60 => b"kkmb",
            (_, ..55) => b"gogw",
            (70.., _) => b"rhbo",
            _ => b"rehb",
        },
        not_near: ((44, 80), 22),
    },
};

pub static ISLAND: LazyLock<Island> = LazyLock::new(|| Island::new(&CHART));

const fn offer(goods: Goods, picture: &'static str, price: i64, place: TilePlace) -> Offer {
    Offer {
        goods,
        picture,
        price,
        place,
    }
}
static SHOP: Shop<'_> = Shop {
    gear: &GEAR,
    offers: &[
        offer(Goods::Potion(4), "potion-1", 15, (49, 80)),
        offer(Goods::Weapon(hero::GALE_DISC), "disc", 30, (51, 80)),
        offer(Goods::Heart(fact::HEART_SOLD), "big-heart", 60, (53, 80)),
    ],
    words: Words {
        potion: words::GOT_POTION,
        heart: words::GOT_HEART,
        poor: words::POOR,
        full: words::FULL,
    },
};

/// What the village offers the hero now.
pub fn errands(state: &GameState) -> Vec<Errand> {
    let edge = talk::wants_edge(state).then(|| Errand::below(SMITHY, talk::EDGE_PRICE));
    edge.into_iter().chain(SHOP.errands(state)).collect()
}
