//! Whether the way through the adventure is always there, and closed where it
//! should be.

use std::collections::BTreeSet;

use z3_engine::characters::bodies::Facing;
use z3_engine::drawing::artwork::Depth;
use z3_engine::drawing::screen::Margins;
use z3_engine::game::Game;
use z3_engine::game_state::GameState;
use z3_engine::overworld::land::{Arrival, Ground, Land as _, TilePlace};

use super::cast::{self, CAST, PIP};
use super::dungeon::DUNGEONS;
use super::maps::DUNGEONS as DUNGEON_RECIPES;
use super::world::{self, ISLAND};
use super::{ADVENTURE, fact, hero, words};
use crate::shelf::SHELF;
use z3_engine::fields as at;
use z3_engine::state::numbers::Amount;
use z3_kit::cast::Act;
use z3_kit::dungeon as works;
use z3_kit::dungeon::{Role, Room, fact as kept};
use z3_kit::guide::Guide;
use z3_kit::natives::companion;
use z3_kit::pilot;
use z3_kit::proof::{Pack, prove};
use z3_kit::session::Session;
use z3_kit::sheet::pictures;
use z3_kit::stage;
use z3_kit::stage::{hero_tile, standing_on};
use z3_kit::things::{self, What};

/// Where someone of the village stands.
fn home_of(letter: u8) -> TilePlace {
    let mut folk = ISLAND.chart.folk.iter();
    folk.find(|one| one.0 == letter).expect("someone").1
}

/// In whatever order the keys are used, everything can be had in the end: all
/// but the secret of the first dungeon, until the hero comes back with the
/// hammer.
#[test]
fn no_key_can_be_wasted() {
    for (works, recipe) in DUNGEONS.0.iter().zip(DUNGEON_RECIPES) {
        let (weapon, sends) = recipe.weapon;
        let teaches = |found| (found == weapon).then_some(sends);
        let left = |had: &[What]| prove(&works.plan, Pack::with(had), teaches);
        let first = left(recipe.had).expect(recipe.name);
        assert_eq!(first.len(), usize::from(recipe.secret.is_some()));
        let all = [What::Bolt, What::Frost, What::Quake];
        assert_eq!(left(&all), Ok(BTreeSet::new()), "{}", recipe.name);
        // And nobody gets to the ruler without the weapon from here.
        let without = prove(&works.plan, Pack::with(recipe.had), |_| None);
        let rooms = works.plan.rooms.iter();
        let ruler = rooms.clone().position(|room| room.role == Role::Ruler);
        assert!(
            without
                .expect(recipe.name)
                .contains(&ruler.expect("a ruler"))
        );
    }
}

/// A game saved with other dungeons goes on in front of the one it was in,
/// with everything that the hero carries.
#[test]
fn a_game_with_old_dungeons_goes_on() {
    let mut session = begun();
    go_to(&mut session, 2, DUNGEONS.0[1].plan.doorway());
    let state = &mut session.player.state;
    state.set_flag(kept::fell(0), true);
    for dungeon in 0..3 {
        // As if there had been another plan, or none.
        state.set_number(kept::edition(dungeon), 7 * dungeon as i64);
        state.set_number(kept::keys(dungeon), 2);
    }
    state.set_number(fact::WEAPONS, 1);
    state.set_flag(stage::facts::SAVE, true);
    let file = (0..60).find_map(|_| session.turn(0)).expect("a saved game");
    let mut later = Session::new(session.entry, Margins::default());
    assert!(later.continue_from(&file));
    for _ in 0..60 {
        later.turn(0);
    }
    let state = &later.player.state;
    assert_eq!(state.current_land(), Some(0));
    // In the middle of the way, which is two tiles wide.
    let (column, row) = world::DOORS[1].outside;
    assert_eq!(stage::middle(state).0, column * 16 + 16);
    assert_eq!(hero_tile(state).1, row);
    assert_eq!(state.number(fact::WEAPONS), 1);
    assert!(state.flag(kept::fell(0)));
    for (dungeon, works) in DUNGEONS.0.iter().enumerate() {
        assert_eq!(state.number(kept::keys(dungeon)), 0);
        let edition = state.number(kept::edition(dungeon));
        assert_eq!(edition, works.plan.edition());
    }
    // The ruler stays away, and only that one.
    let ruler = |dungeon: usize| {
        let works = &DUNGEONS.0[dungeon];
        let mut rooms = works.plan.rooms.iter();
        let room = rooms.position(|room| room.role == Role::Ruler);
        let land = dungeon as u64 + 1;
        works::has_foes(state, land, works, room.expect("a ruler"))
    };
    assert_eq!([0, 1, 2].map(ruler), [false, true, true]);
}

/// The map shows more with every room, and all of it once it was found.
#[test]
fn the_map_grows() {
    let mut session = begun();
    let works = &DUNGEONS.0[0];
    let (column, row) = works.plan.doorway();
    go_to(&mut session, 1, (column, row - 1));
    let count = |session: &mut Session| {
        session.turn(0);
        let size = works.plan.tiles();
        let size = (size.0 as usize * 2, size.1 as usize * 2);
        let shown = session.player.state.artwork().iter();
        let mut maps = shown.filter(|one| (one.image.width(), one.image.height()) == size);
        let map = maps.next()?.image.clone();
        let rows = (0..size.1).flat_map(|row| map.row(row).to_vec());
        Some(rows.filter(|dot| dot[3] != 0).count())
    };
    assert_eq!(count(&mut session), None);
    session.turn(1 << 2);
    let first = count(&mut session).expect("the large map");
    session.player.state.set_flag(kept::seen(0, 1), true);
    let second = count(&mut session).expect("the large map");
    session.player.state.set_flag(kept::map(0), true);
    let all = count(&mut session).expect("the large map");
    assert!(
        0 < first && first < second && second < all,
        "{first}, {second}, {all}"
    );
    session.turn(1 << 2);
    assert_eq!(count(&mut session), None);
}

/// Each weapon opens the way to the next dungeon, and nothing else does.
#[test]
fn the_isle_opens_step_by_step() {
    let entry = SHELF.iter().find(|entry| entry.name == "crown");
    let mut session = Session::new(*entry.expect("on the shelf"), Margins::default());
    for _ in 0..60 {
        session.turn(0);
    }
    let state = &mut session.player.state;
    state.enter_land(Arrival {
        land: 0,
        place: standing_on(world::START),
    });
    for (weapons, open) in [
        (0, [true, false, false]),
        (1 << hero::GALE_DISC, [true, false, false]),
        (1 << hero::SUN_BOW, [true, true, false]),
        (1 << hero::SUN_BOW | 1 << hero::FROST_STAR, [true; 3]),
    ] {
        state.set_number(fact::WEAPONS, weapons);
        let ways = Guide {
            adventure: &ADVENTURE,
        }
        .ways(state);
        let found = [0, 1, 2].map(|number| ways.far(world::DOORS[number].tiles[0]).is_some());
        assert_eq!(found, open, "with weapons {weapons:b}");
        for errand in world::errands(state) {
            let place = errand.place;
            assert!(ways.far(place).is_some(), "the village: {place:?}");
        }
    }
}

/// People, signs and goods are in the way, and nobody stands in a wall.
/// From every side where there is room to come from.
#[test]
fn nobody_walks_through_the_villagers() {
    let entry = SHELF.iter().find(|entry| entry.name == "crown");
    let mut session = Session::new(*entry.expect("the quest"), Margins::default());
    for turn in 0..200 {
        let buttons = (session.entry.autopilot)(&session.player.state, turn);
        session.turn(buttons);
    }
    let mut sides = 0;
    for one in ISLAND.chart.folk {
        let &(letter, (column, row)) = one;
        let name = char::from(letter);
        for ((across, down), button) in [
            ((-1, 0), pilot::RIGHT),
            ((1, 0), pilot::LEFT),
            ((0, -1), pilot::DOWN),
            ((0, 1), pilot::UP),
        ] {
            let from = (column + across * 2, row + down * 2);
            let on_the_way = [from, (column + across, row + down)];
            let state = &mut session.player.state;
            let is_open = |place| {
                state
                    .land_look(place)
                    .is_some_and(|look| look.ground == Ground::Open)
            };
            if !on_the_way.into_iter().all(is_open) {
                continue;
            }
            state.enter_land(Arrival {
                land: 0,
                place: standing_on(from),
            });
            for _ in 0..40 {
                session.turn(0);
            }
            assert_eq!(hero_tile(&session.player.state), from, "{name}");
            for _ in 0..60 {
                session.turn(button);
                assert_ne!(hero_tile(&session.player.state), (column, row), "{name}");
            }
            let came = hero_tile(&session.player.state);
            assert_eq!(came, (column + across, row + down), "{name}");
            sides += 1;
        }
    }
    assert!(
        sides >= ISLAND.chart.folk.len(),
        "only {sides} sides are open"
    );
}

#[test]
fn whoever_walks_has_all_the_pictures_for_it() {
    let mut walkers = 0;
    for kind in CAST.kinds {
        if let Some(gait) = kind.gait() {
            let steps = [gait.down, gait.up, gait.left, gait.right].concat();
            let last = steps.into_iter().max().map(usize::from);
            assert!(last < Some(CAST.poses(kind)), "{kind:?}");
            walkers += 1;
        }
    }
    assert_eq!(walkers, 7);
}

#[test]
fn every_text_fits_its_panel() {
    for text in words::ALL {
        for line in stage::lines(text).lines() {
            assert!(line.len() <= 22, "{line}");
        }
    }
}

#[test]
fn nothing_large_is_cut_off() {
    let grids = DUNGEONS.0.iter().map(|works| &works.grid);
    for (land, grid) in grids.chain([&ISLAND.grid]).enumerate() {
        let cuts = grid.looks.cuts(grid, [0..grid.size.0, 0..grid.size.1]);
        assert!(cuts.is_empty(), "{land}: {cuts:?}");
    }
}

#[test]
fn saved_tiles_outlast_new_numbers() {
    let new_state = || GameState::filled_for(z3_kit::tale::Told::<super::HollowCrown>::QUEST, 0);
    let island = &*ISLAND;
    let thorn = (0..island.grid.size.1)
        .flat_map(|row| (0..island.grid.size.0).map(move |column| (column, row)))
        .find(|place| island.grid.tile(*place) == island.thorn)
        .expect("thorns");
    let mut state = new_state();
    let ash = island.meadow.stubble;
    state.set_land_tile(0, thorn, ash);
    let works = &*DUNGEONS.0[0];
    let chest = works
        .plan
        .rooms
        .iter()
        .find_map(Room::chest)
        .expect("a chest");
    state.set_land_tile(1, chest, works.tiles.open_chest);

    let mut copy = state.export_beyond();
    let mut restored = new_state();
    restored.import_beyond(&copy);
    assert_eq!(restored.tile_of_land(0, thorn), Some(ash));
    let opened = Some(works.tiles.open_chest);
    assert_eq!(restored.tile_of_land(1, chest), opened);

    // Games were saved with bare numbers once. What those meant is not known
    // any more, so the place is as it was in the beginning.
    let name = island.grid.name(ash).expect("a name").to_le_bytes();
    let at = copy.windows(8).position(|bytes| bytes == name);
    let at = at.expect("the name is saved");
    copy[at..at + 8].copy_from_slice(&40_u64.to_le_bytes());
    let mut restored = new_state();
    restored.import_beyond(&copy);
    assert_eq!(restored.tile_of_land(0, thorn), Some(island.thorn));
    assert_eq!(restored.tile_of_land(1, chest), opened);
}

/// A game on the shelf that has begun.
fn begun() -> Session {
    let entry = SHELF.iter().find(|entry| entry.name == "crown");
    let mut session = Session::new(*entry.expect("the quest"), Margins::default());
    for turn in 0..200 {
        let buttons = (session.entry.autopilot)(&session.player.state, turn);
        session.turn(buttons);
    }
    session
}

fn go_to(session: &mut Session, land: u64, place: TilePlace) {
    let place = standing_on(place);
    let arrival = Arrival { land, place };
    session.player.state.enter_land(arrival);
    for _ in 0..40 {
        session.turn(0);
    }
}

/// The penguin comes along, stays behind the hero and picks up a coin that it
/// walks over. One that lies apart stays where it is.
#[test]
fn a_penguin_goes_with_the_hero() {
    let mut session = begun();
    let (column, row) = home_of(cast::STRAY);
    go_to(&mut session, 0, (column, row + 1));
    assert!(!PIP.is_along(&session.player.state));
    for turn in 0..200 {
        let talk = if turn % 20 < 2 { pilot::A } else { 0 };
        session.turn(if turn < 10 { pilot::UP } else { talk });
    }
    assert!(PIP.is_along(&session.player.state));
    let ways = [
        (pilot::DOWN, Facing::Down),
        (pilot::LEFT, Facing::Left),
        (pilot::UP, Facing::Up),
        (pilot::RIGHT, Facing::Right),
    ];
    for (button, way) in ways {
        for _ in 0..40 {
            session.turn(button);
        }
        let game = Game::new(&mut session.player.state);
        assert_eq!(companion::step(&game).facing(), way);
    }
    for _ in 0..50 {
        session.turn(pilot::RIGHT);
    }
    let state = &mut session.player.state;
    let (x, y) = stage::middle(state);
    let coins = state.amount(Amount::Money);
    // Too far away for both.
    let apart = (x - 20, y - 34);
    things::add(state, What::RedCoin, apart, (0, 0));
    for _ in 0..90 {
        session.turn(0);
    }
    let state = &mut session.player.state;
    assert_eq!(state.amount(Amount::Money), coins);
    let places = things::all(state).into_iter().map(|(_, thing)| thing.dot());
    assert_eq!(places.collect::<Vec<_>>(), [apart]);
    // Too far away for the hero, and in the penguin's way.
    let step = companion::step(&Game::new(state));
    let step = state.wide_place(step.x, step.y);
    let step = stage::middle_of_character(step);
    assert!((x - step.0).abs() > 13, "the penguin is behind");
    things::add(state, What::RedCoin, step, (0, 0));
    for _ in 0..60 {
        session.turn(0);
    }
    let state = &session.player.state;
    assert_eq!(state.amount(Amount::Money), coins + 5);
    // And everywhere else.
    go_to(&mut session, 1, DUNGEONS.0[0].plan.doorway());
    assert!(PIP.is_along(&session.player.state));
}

/// Whoever stands further down covers the other.
#[test]
fn the_hero_stands_behind_and_in_front_of_people() {
    let mut session = begun();
    let (column, row) = home_of(cast::ELDER);
    let look = pictures("elder");
    let mut is_covered = |place| {
        go_to(&mut session, 0, place);
        session.turn(0);
        let state = &session.player.state;
        let feet = |depth| match depth {
            Depth::Standing(feet) => feet,
            _ => panic!("nobody stands"),
        };
        let shown = state.artwork();
        let one = shown.iter().find(|shown| look.contains(&shown.image));
        // Nothing that stands is shown after the hero.
        let hero = shown
            .iter()
            .rfind(|shown| matches!(shown.depth, Depth::Standing(_)));
        feet(one.expect("the elder").depth) > feet(hero.expect("the hero").depth)
    };
    assert!(is_covered((column, row - 2)));
    assert!(!is_covered((column, row + 1)));
}

/// The smith asks first, and works only for a yes.
#[test]
fn the_smith_asks_first() {
    let mut session = begun();
    let (column, row) = home_of(cast::SMITH);
    let coins = |session: &Session| session.player.state.amount(Amount::Money);
    let looks = pictures("smith");
    for (choice, edge, price) in [(pilot::DOWN, 0, 0), (0, 1, 40)] {
        go_to(&mut session, 0, (column, row + 1));
        session.player.state.set_amount(Amount::Money, 50);
        let read_on = |session: &mut Session, turns| {
            for turn in 0..turns {
                let is_told = !stage::is_playing(&session.player.state);
                let talks = is_told && turn % 20 < 2;
                session.turn(if talks { pilot::A } else { 0 });
                let shown = session.player.state.artwork();
                let is_there = shown.iter().any(|shown| looks.contains(&shown.image));
                assert!(is_there, "the smith is not to be seen in turn {turn}");
            }
        };
        for turn in 0..14 {
            session.turn(if turn < 10 { pilot::UP } else { pilot::A });
        }
        assert!(!stage::is_playing(&session.player.state), "the question");
        // Until both answers are there, which the first press brings up.
        for turn in 0..500 {
            session.turn(if turn == 300 { pilot::A } else { 0 });
        }
        session.turn(choice);
        for _ in 0..20 {
            session.turn(0);
        }
        assert_eq!(coins(&session), 50, "nothing is paid before the answer");
        read_on(&mut session, 600);
        assert!(stage::is_playing(&session.player.state), "all is said");
        assert_eq!(session.player.state.number(fact::EDGE), edge);
        assert_eq!(coins(&session), 50 - price);
    }
}

/// The tiles get up one at a time, and the chest appears after the last.
#[test]
fn a_floor_gets_up() {
    let mut session = begun();
    let works = &DUNGEONS.0[2];
    let has_loose = |room: &Room| room.places().any(|(_, letter)| letter == b'l');
    let room = works.plan.rooms.iter().position(has_loose);
    let room = room.expect("a room with a loose floor");
    let (left, top) = works::corner(works.plan.rooms[room].cells[0]);
    go_to(&mut session, 3, (left + 7, top + 5));
    let mut most = 0;
    let mut solved = None;
    for turn in 0..2400 {
        let state = &mut session.player.state;
        state.set_amount(Amount::Health, state.amount(Amount::MaxHealth));
        let rising = |slot: &usize| {
            state.get_u8(at::SPRITE_STATE + *slot) == 9
                && CAST
                    .get(state.get_u8(at::SPRITE_TYPE + *slot))
                    .is_some_and(|kind| matches!(kind.act, Act::Loose))
                && state.get_u8(at::SPRITE_AI_STATE + *slot) == 1
        };
        most = most.max((0..16).filter(rising).count());
        if solved.is_none() && works::is_solved(state, 3, works, room) {
            solved = Some(turn);
        }
        session.turn(0);
    }
    assert_eq!(most, 1);
    assert!(solved.is_some_and(|turn| turn > 700), "{solved:?}");
}
