//! Everyone whom a list can name lives: they get around, stay on their land
//! and throw what they have.

use std::sync::LazyLock;

use z3_engine::drawing::screen::Margins;
use z3_engine::game_state::GameState;
use z3_engine::overworld::land::{Arrival, Ground, TILE_SIZE, TilePlace};
use z3_engine::state::numbers::Amount;
use z3_kit::adventure::Adventure;
use z3_kit::art::scatter;
use z3_kit::cast::{Act, Cast, Kind, kind};
use z3_kit::gear::{Field, Gear, Numbers};
use z3_kit::grid::Grid;
use z3_kit::natives::{Native, Thrower};
use z3_kit::pilot;
use z3_kit::session::{Entry, Session, run};
use z3_kit::sheet::picture;
use z3_kit::stage::{Beginning, standing_on};
use z3_kit::tale::{Tale, Told};
use z3_kit::things::{self, What};
use z3_quests::shelf::SHELF;

/// Tiles from one to the next, and how many rows there are.
const APART: i64 = 40;
const ROWS: i64 = 24;

static KINDS: LazyLock<Vec<Kind>> = LazyLock::new(|| {
    let common = |act| kind(0, "beetle", 16, (40, 1), act);
    let natives = Native::ALL.map(|native| common(Act::Like(native)));
    let throwers = Thrower::ALL.map(|one| common(Act::Throws(one, What::Rock)));
    natives.into_iter().chain(throwers).collect()
});
static GEAR: Gear = Gear {
    weapons: &[],
    numbers: Numbers {
        weapons: 1,
        chosen: 2,
        edge: 3,
        potions: 4,
        busy: 1,
    },
    magic: 0,
    find: |_, _| {},
};
static CAST: LazyLock<Cast> = LazyLock::new(|| Cast::armed(&KINDS, &GEAR, None));

/// A piece of wall near someone who runs along walls.
fn is_wall_of_spark((column, row): TilePlace) -> bool {
    KINDS.iter().enumerate().any(|(number, kind)| {
        let (home, middle) = home(number);
        matches!(kind.act, Act::Like(Native::Spark))
            && (column - home).abs() < 3
            && (row - middle - 2).abs() < 1
    })
}

fn home(number: usize) -> TilePlace {
    (number as i64 * APART + APART / 2, ROWS / 2)
}

static FIELD: LazyLock<Grid> = LazyLock::new(|| {
    let mut grid = Grid::default();
    let wall = grid.looks.still(Ground::Wall, picture("hedge-5"));
    let grass = grid.looks.still(Ground::Open, picture("grass-1"));
    grid.size = (KINDS.len() as i64 * APART, ROWS);
    grid.outside = wall;
    let (columns, rows) = grid.size;
    let places = (0..rows).flat_map(|row| (0..columns).map(move |column| (column, row)));
    let is_wall = |(column, row): TilePlace| {
        row < 2 || row >= rows - 2 || column % APART < 6 || column % APART >= APART - 6
    };
    grid.tiles = places
        .map(|place| {
            if is_wall(place) || is_wall_of_spark(place) {
                wall
            } else {
                grass
            }
        })
        .collect();
    for number in 0..KINDS.len() {
        let (column, row) = home(number);
        grid.live_at(number as u8, (column * TILE_SIZE, row * TILE_SIZE), false);
    }
    grid
});

static ADVENTURE: LazyLock<Adventure> = LazyLock::new(|| Adventure {
    words: &["", "", "", "Hm."],
    field: Some(|_| Field {
        land: &*FIELD,
        low: &[],
        water: &[],
        ice: FIELD.outside,
        burns: &[],
        dungeon: None,
    }),
    ..Adventure::on(
        "Everyone",
        || &*FIELD,
        Beginning {
            arrival: Arrival {
                land: 0,
                place: standing_on((8, 4)),
            },
            hearts: 20,
            song: 0,
            greeting: 3,
        },
        &CAST,
    )
});

#[derive(Debug)]
struct Everyone;
impl Tale for Everyone {
    fn adventure() -> &'static Adventure {
        &ADVENTURE
    }
}

fn awake(state: &GameState) -> Option<usize> {
    (0..16).find(|&slot| state.sprite(slot).state() == 9)
}

#[test]
fn everyone_who_can_be_named_lives() {
    let mut entry = SHELF[0];
    entry.quest = Told::<Everyone>::QUEST;
    entry.content = Told::<Everyone>::content;
    entry.run = run::<Told<Everyone>>;
    // Each has a game of their own, and they are played at the same time.
    std::thread::scope(|scope| {
        for (number, kind) in KINDS.iter().enumerate() {
            scope.spawn(move || lives(entry, number, kind));
        }
    });
}

/// Plays near one of them for a while.
fn lives(entry: Entry, number: usize, kind: &Kind) {
    let mut session = Session::new(entry, Margins::default());
    for turn in 0..90 {
        let buttons = pilot::read_on(&session.player.state, turn);
        session.turn(buttons.unwrap_or(0));
    }
    let (column, row) = home(number);
    session.player.state.enter_land(Arrival {
        land: 0,
        place: standing_on((column - 5, row)),
    });
    let (mut far, mut thrown) = (0, false);
    for turn in 0..2_400_i64 {
        // The hero wanders or walks up to them, and does not fight.
        let chance = scatter(turn / 40, number as i64) >> 9;
        let way = [pilot::UP, pilot::DOWN, pilot::LEFT, pilot::RIGHT][chance as usize % 4];
        let state = &session.player.state;
        let buttons = match (turn / 40 % 3, awake(state)) {
            (0, _) => 0,
            (1, Some(slot)) => {
                let (x, y) = state.character_place(slot);
                pilot::walk_to(state, (x / TILE_SIZE, y / TILE_SIZE), turn as u64)
            }
            _ => way,
        };
        session.turn(buttons);
        let state = &mut session.player.state;
        let full = state.amount(Amount::MaxHealth);
        state.set_amount(Amount::Health, full);
        thrown |= things::all(state)
            .iter()
            .any(|(_, thing)| thing.what == What::Rock);
        let Some(slot) = awake(state) else {
            continue;
        };
        let (x, y) = state.character_place(slot);
        let away = (x - column * TILE_SIZE, y - row * TILE_SIZE);
        far = far.max(away.0.abs().max(away.1.abs()));
        // Some fly over the walls, but nobody is gone for good.
        assert!(
            away.0.abs() < APART * TILE_SIZE && away.1.abs() < ROWS * TILE_SIZE,
            "{:?} left: {away:?}",
            kind.act
        );
    }
    let stays = matches!(kind.act, Act::Throws(Thrower::SandDweller, _));
    assert!(stays || far > 32, "{:?} went only {far}", kind.act);
    let throws = matches!(kind.act, Act::Throws(..));
    assert_eq!(thrown, throws, "{:?}", kind.act);
}
