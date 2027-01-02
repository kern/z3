//! Platforms and switches of the original work on any land.

use std::sync::LazyLock;

use z3_engine::characters::bodies::Facing;
use z3_engine::drawing::screen::Margins;
use z3_engine::game_state::GameState;
use z3_engine::overworld::land::{Arrival, Ground, TILE_SIZE, TilePlace};
use z3_kit::adventure::Adventure;
use z3_kit::cast::{Act, Cast, Kind, person};
use z3_kit::grid::Grid;
use z3_kit::natives::track;
use z3_kit::pilot;
use z3_kit::session::{Entry, Session};
use z3_kit::sheet::picture;
use z3_kit::sketch::Sketch;
use z3_kit::stage::{Beginning, hero_tile, standing_on, tile_of};
use z3_kit::tale::Tale;

/// A track from `P` to `o` over a pit.
const MAP: Sketch = Sketch {
    lines: &[
        "##########################",
        "##########################",
        "##########################",
        "##############S###########",
        "#######...........########",
        "#######...........########",
        "#######...........########",
        "#######   o       ########",
        "#######   |       ########",
        "#######   L-----7 ########",
        "#######         | ########",
        "#######         | ########",
        "#######         P ########",
        "#######...........########",
        "#######...........########",
        "#######...........########",
        "##########################",
        "##########################",
        "##########################",
        "##########################",
    ],
    outside: b'#',
};
const PULLED: u64 = 5;

static KINDS: [Kind; 2] = [
    person(b'P', "platform", Act::Ride),
    person(b'S', "switch", Act::Pull(PULLED)),
];
static CAST: Cast = Cast::new(&KINDS, 1);

static LAND: LazyLock<Grid> = LazyLock::new(|| {
    let mut grid = Grid::default();
    let wall = grid.looks.still(Ground::Wall, picture("hedge-5"));
    let floor = grid.looks.still(Ground::Open, picture("grass-1"));
    let tracks = [
        (b'|', track::tile([true, true, false, false])),
        (b'-', track::tile([false, false, true, true])),
        (b'L', track::tile([true, false, false, true])),
        (b'7', track::tile([false, true, true, false])),
        (b'o', track::landing(Facing::Up)),
        (b'P', track::landing(Facing::Down)),
    ];
    let pit = grid.looks.still(Ground::Pit, picture("pit"));
    let tracks = tracks.map(|(letter, ground)| {
        let tile = grid.looks.still(ground, picture("pit"));
        (letter, tile)
    });
    grid.size = MAP.size();
    grid.outside = wall;
    let tile = |place: TilePlace| match MAP.at(place) {
        b'#' | b'S' => wall,
        b' ' => pit,
        letter => {
            let found = tracks.iter().find(|track| track.0 == letter);
            found.map_or(floor, |track| track.1)
        }
    };
    grid.tiles = MAP.places().map(tile).collect();
    for letter in *b"PS" {
        let (column, row) = MAP.all(letter)[0];
        let kind = CAST.named(letter).expect("one of the cast");
        grid.live_at(kind, (column * TILE_SIZE, row * TILE_SIZE), false);
    }
    grid
});

static ADVENTURE: Adventure = Adventure {
    words: &["", "", "", "Hm."],
    ..Adventure::on(
        "Rides",
        || &*LAND,
        Beginning {
            arrival: Arrival {
                land: 0,
                place: standing_on((16, 14)),
            },
            hearts: 3,
            song: 0,
            greeting: 3,
        },
        &CAST,
    )
};

#[derive(Debug)]
struct Rides;
impl Tale for Rides {
    fn adventure() -> &'static Adventure {
        &ADVENTURE
    }
}

/// Holds buttons until something is so. False if it never is.
fn hold(session: &mut Session, buttons: u16, is_so: impl Fn(&GameState) -> bool) -> bool {
    (0..900).any(|_| {
        session.turn(buttons);
        is_so(&session.player.state)
    })
}

#[test]
fn a_platform_carries_the_hero_to_a_switch() {
    let mut session = Session::new(Entry::of::<Rides>("rides", "", ""), Margins::default());
    for turn in 0..90 {
        let buttons = pilot::read_on(&session.player.state, turn);
        session.turn(buttons.unwrap_or(0));
    }
    let row = |state: &GameState| hero_tile(state).1;
    assert_eq!(row(&session.player.state), 14);
    assert!(
        hold(&mut session, pilot::UP, |state| row(state) < 6),
        "the hero is at {:?}",
        session.player.state.hero_place()
    );
    assert!(hold(&mut session, pilot::RIGHT, |state| {
        state.hero_place().0 >= 14 * TILE_SIZE
    }));
    for _ in 0..90 {
        session.turn(pilot::UP);
    }
    for _ in 0..30 {
        session.turn(pilot::A);
    }
    assert!(!session.player.state.flag(PULLED));
    let is_pulled = hold(&mut session, pilot::DOWN | pilot::A, |state| {
        state.flag(PULLED)
    });
    assert!(is_pulled, "hero at {:?}", session.player.state.hero_place());

    // It comes to whoever waits at the other end.
    let platform = |state: &GameState| {
        let slot =
            (0..16).find(|&slot| state.sprite(slot).state() == 9 && state.sprite(slot).kind() == 0);
        slot.map(|slot| tile_of(state.character_place(slot)))
    };
    assert_eq!(platform(&session.player.state), Some((10, 7)));
    let (x, y) = session.player.state.hero_place();
    let (wanted_x, wanted_y) = standing_on((16, 13));
    let hero = session.player.state.hero_mut();
    hero.x = hero.x.wrapping_add_signed((wanted_x - x) as i16);
    hero.y = hero.y.wrapping_add_signed((wanted_y - y) as i16);
    assert!(hold(&mut session, 0, |state| platform(state) == Some((16, 12))));
}
