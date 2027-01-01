//! The isle above the dungeons: a village, roads, woods and the three places
//! that lead down. Thorns and a river keep the hero from two of them until
//! they have found the weapon for it.

use std::sync::LazyLock;

use z3_engine::characters::bodies::Gait;
use z3_engine::game::Game;
use z3_engine::game_state::GameState;
use z3_engine::overworld::land::TilePlace;
use z3_engine::scenes::QuestScenes;
use z3_engine::state::numbers::Amount;

use super::foes::{FOES, FOLK};
use super::hero::GEAR;
use super::{fact, hero, words};
use z3_kit::adventure::Door;
use z3_kit::folk;
use z3_kit::island::{Building, Chart, Island, Villager, Wild};
use z3_kit::partner::Partner;
use z3_kit::shop::{self, Errand, Goods, Offer, Shop, Words};
use z3_kit::stage::{self, Host, facts};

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

const ELDER: u8 = FOLK;
const SMITH: u8 = FOLK + 1;
const MERCHANT: u8 = FOLK + 2;
const VILLAGER: u8 = FOLK + 3;
const HOODED: u8 = FOLK + 4;
const WANDERER: u8 = FOLK + 5;
const STRAY: u8 = FOLK + 6;
const SMITHY: TilePlace = (39, 83);

const fn villager(kind: u8, picture: &'static str, place: TilePlace) -> Villager {
    Villager {
        kind,
        picture,
        place,
    }
}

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
        villager(ELDER, "elder", (42, 77)),
        villager(SMITH, "smith", SMITHY),
        villager(MERCHANT, "merchant", (51, 78)),
        villager(VILLAGER, "villager", (39, 75)),
        villager(HOODED, "hooded", (106, 96)),
        villager(WANDERER, "villager", (92, 56)),
        villager(STRAY, "penguin", (22, 82)),
    ],
    shop: &SHOP,
    wild: Wild {
        foes: &FOES,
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
static SHOP: Shop = Shop {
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
const EDGE_PRICE: i64 = 40;
const MOST_EDGE: i64 = 1;

/// A penguin far from home, in colors of its own.
pub static PIP: Partner = Partner::new(("penguin", 2), &Gait::LOOKS_LEFT, fact::PIP);

/// Runs one of the village.
pub fn run_folk<S: QuestScenes>(
    host: &mut Host<'_, S>,
    game: &mut Game<'_>,
    (slot, kind): (usize, u8),
) {
    if kind == STRAY {
        if PIP.waits(host, game, slot) {
            stage::say(game, words::PIP);
        }
    } else if let Some(agreed) = folk::answer(host, game, slot) {
        // Only the smith asks.
        let said = sharpen(game.bytes_mut(), agreed);
        stage::say(game, said);
    } else if ISLAND.run_villager(host, game, (slot, kind)) {
        if kind == SMITH && wants_edge(game.memory()) {
            folk::ask(game, slot, words::SMITH_ASKS);
            return;
        }
        let said = say(game.memory(), kind);
        stage::say(game, said);
    }
}

/// Whether the smith can do something for the hero now.
fn wants_edge(state: &GameState) -> bool {
    state.number(fact::EDGE) < MOST_EDGE && state.amount(Amount::Money) >= EDGE_PRICE
}

fn sharpen(state: &mut GameState, agreed: bool) -> u16 {
    if agreed && shop::pay(state, EDGE_PRICE) {
        state.add_number(fact::EDGE, 1);
        words::SMITH_DONE
    } else {
        words::SMITH_WAITS
    }
}

fn say(state: &GameState, kind: u8) -> u16 {
    match kind {
        ELDER => match state.number(fact::SHARDS) {
            0 => words::ELDER_FIRST,
            1 => words::ELDER_SECOND,
            _ if state.flag(facts::WON) => words::ELDER_DONE,
            _ => words::ELDER_THIRD,
        },
        SMITH => {
            if state.number(fact::EDGE) >= MOST_EDGE {
                words::SMITH_BEST
            } else {
                words::SMITH_OFFER
            }
        }
        MERCHANT => words::SHOP,
        VILLAGER => words::VILLAGER,
        HOODED => words::HOODED,
        _ => words::WANDERER,
    }
}

/// What the village offers the hero now.
pub fn errands(state: &GameState) -> Vec<Errand> {
    let edge = (state.number(fact::EDGE) < MOST_EDGE).then(|| Errand::below(SMITHY, EDGE_PRICE));
    edge.into_iter().chain(SHOP.errands(state)).collect()
}
