//! Whether the way through the adventure is always there, and closed where it
//! should be.

use std::collections::BTreeSet;

use z3_engine::artwork::Depth;
use z3_engine::bodies::Facing;
use z3_engine::game::Game;
use z3_engine::game_state::GameState;
use z3_engine::land::{Arrival, Ground, Land as _, TilePlace};
use z3_engine::screen::Margins;

use super::dungeon::DUNGEONS;
use super::foes::FOES;
use super::world::{self, ISLAND};
use super::{GUIDE, fact, hero, words};
use crate::shelf::{SHELF, Session};
use z3_engine::fields as at;
use z3_engine::numbers::Amount;
use z3_kit::dungeon as works;
use z3_kit::dungeon::{Dungeon, Link, Treasure, Way, chest_of};
use z3_kit::foes::Act;
use z3_kit::natives::companion;
use z3_kit::pilot;
use z3_kit::sheet::pictures;
use z3_kit::stage;
use z3_kit::stage::{hero_tile, standing_on};
use z3_kit::things::{self, What};

/// How many tiles across and down, and the letter of each.
type Letters = ((i64, i64), Vec<u8>);

/// What the hero has while looking for a way through a dungeon.
#[derive(Clone, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
struct Pack {
    weapons: BTreeSet<u8>,
    keys: usize,
    great_key: bool,
    /// The rooms whose chests were opened, and the locked doors.
    chests: BTreeSet<(i64, i64)>,
    doors: BTreeSet<usize>,
}

/// Every place the hero can come to without opening another locked door. Takes
/// what is in the chests on the way.
fn explore(plan: &'static Dungeon, pack: &mut Pack) -> BTreeSet<TilePlace> {
    let letters = works::letters(plan);
    loop {
        let before = pack.clone();
        let mut found = BTreeSet::new();
        let mut waiting = vec![plan.doorway()];
        while let Some(place) = waiting.pop() {
            let inside = (0..letters.0.0).contains(&place.0) && (0..letters.0.1).contains(&place.1);
            if !inside || found.contains(&place) || !is_free(plan, pack, &letters, place) {
                continue;
            }
            found.insert(place);
            for (across, down) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                waiting.push((place.0 + across, place.1 + down));
            }
        }
        for room in plan.rooms {
            let Some((chest, treasure)) = chest_of(room).zip(room.holds) else {
                continue;
            };
            // Cold braziers need the bow.
            let cold = works::places(room).any(|(_, letter)| letter == b'B');
            let hidden = works::places(room).any(|(_, letter)| letter == b'c');
            let shown = !hidden || !cold || pack.weapons.contains(&hero::SUN_BOW);
            let beside = [(1, 0), (-1, 0), (0, 1), (0, -1)];
            let near = beside
                .iter()
                .any(|(across, down)| found.contains(&(chest.0 + across, chest.1 + down)));
            if !shown || !near || !pack.chests.insert(room.at) {
                continue;
            }
            match treasure {
                Treasure::Key => pack.keys += 1,
                Treasure::GreatKey => pack.great_key = true,
                Treasure::Weapon(weapon) => {
                    pack.weapons.insert(weapon);
                }
                _ => {}
            }
        }
        if *pack == before {
            return found;
        }
    }
}

fn is_free(plan: &Dungeon, pack: &Pack, (size, letters): &Letters, place: TilePlace) -> bool {
    let is_shut = |(number, link): (usize, &Link)| {
        let opened = match link.way {
            Way::Open | Way::Shutter => true,
            Way::Locked => pack.doors.contains(&number),
            Way::Great => pack.great_key,
            Way::Cracked => pack.weapons.contains(&hero::QUAKE_HAMMER),
        };
        !opened && link.door().contains(&place)
    };
    if plan.links.iter().enumerate().any(is_shut) {
        return false;
    }
    match letters[(place.1 * size.0 + place.0) as usize] {
        b'#' | b' ' | b'P' | b'B' | b'L' | b'C' => false,
        b'~' => pack.weapons.contains(&hero::FROST_STAR),
        _ => true,
    }
}

/// In whatever order the keys are used, everything can be had in the end.
#[test]
fn no_key_can_be_wasted() {
    /// What the hero has on coming in, and the rooms to come back to later.
    type Case = (&'static [u8], &'static [(i64, i64)]);
    let cases: [Case; 3] = [
        (&[], &[(0, 0)]),
        (&[hero::SUN_BOW], &[]),
        (&[hero::SUN_BOW, hero::FROST_STAR], &[]),
    ];
    for (works, (weapons, later)) in DUNGEONS.0.iter().zip(cases) {
        let plan = works.plan;
        let mut waiting = vec![Pack {
            weapons: weapons.iter().copied().collect(),
            ..Pack::default()
        }];
        let mut known = BTreeSet::new();
        let mut ends = 0;
        while let Some(mut pack) = waiting.pop() {
            let found = explore(plan, &mut pack);
            if !known.insert(pack.clone()) {
                continue;
            }
            let next: Vec<_> = plan
                .links
                .iter()
                .enumerate()
                .filter(|(number, link)| {
                    let beside = link.door().iter().any(|(column, row)| {
                        [(1, 0), (-1, 0), (0, 1), (0, -1)]
                            .iter()
                            .any(|(across, down)| found.contains(&(column + across, row + down)))
                    });
                    link.way == Way::Locked && !pack.doors.contains(number) && beside
                })
                .map(|(number, _)| number)
                .collect();
            if pack.keys > 0 && !next.is_empty() {
                for number in next {
                    let mut with = pack.clone();
                    with.keys -= 1;
                    with.doors.insert(number);
                    waiting.push(with);
                }
                continue;
            }
            ends += 1;
            for room in plan.rooms {
                let (left, top) = works::corner(room.at);
                let entered = found.iter().any(|(column, row)| {
                    (left..left + 14).contains(column) && (top..top + 10).contains(row)
                });
                let ready = !later.contains(&room.at);
                assert_eq!(entered, ready, "{}: {:?}, {pack:?}", plan.name, room.at);
                if ready && room.holds.is_some() {
                    assert!(
                        pack.chests.contains(&room.at),
                        "{}: {:?}",
                        plan.name,
                        room.at
                    );
                }
            }
        }
        assert!(ends > 0, "{}", plan.name);
    }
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
        let ways = GUIDE.ways(state);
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
        let (name, (column, row)) = (one.picture, one.place);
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
    for kind in FOES.kinds {
        if let Some(gait) = kind.gait() {
            let steps = [gait.down, gait.up, gait.left, gait.right].concat();
            let last = steps.into_iter().max().map(usize::from);
            assert!(last < Some(FOES.poses(kind)), "{kind:?}");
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
    let new_state = || GameState::filled_for(super::QUEST, 0);
    let island = &*ISLAND;
    let thorn = (0..island.grid.size.1)
        .flat_map(|row| (0..island.grid.size.0).map(move |column| (column, row)))
        .find(|place| island.grid.tile(*place) == island.thorn)
        .expect("thorns");
    let mut state = new_state();
    let ash = island.meadow.stubble;
    state.set_land_tile(0, thorn, ash);
    let works = &*DUNGEONS.0[0];
    let chest = works.plan.rooms.iter().find_map(chest_of).expect("a chest");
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
    let stray = ISLAND
        .chart
        .folk
        .iter()
        .find(|one| one.picture == "penguin");
    let (column, row) = stray.expect("a penguin").place;
    go_to(&mut session, 0, (column, row + 1));
    assert!(!world::PIP.is_along(&session.player.state));
    for turn in 0..200 {
        let talk = if turn % 20 < 2 { pilot::A } else { 0 };
        session.turn(if turn < 10 { pilot::UP } else { talk });
    }
    assert!(world::PIP.is_along(&session.player.state));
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
    assert!(world::PIP.is_along(&session.player.state));
}

/// Whoever stands further down covers the other.
#[test]
fn the_hero_stands_behind_and_in_front_of_people() {
    let mut session = begun();
    let elder = ISLAND.chart.folk.iter().find(|one| one.picture == "elder");
    let (column, row) = elder.expect("an elder").place;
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
    let smith = ISLAND.chart.folk.iter().find(|one| one.picture == "smith");
    let (column, row) = smith.expect("a smith").place;
    let coins = |session: &Session| session.player.state.amount(Amount::Money);
    for (choice, edge, price) in [(pilot::DOWN, 0, 0), (0, 1, 40)] {
        go_to(&mut session, 0, (column, row + 1));
        session.player.state.set_amount(Amount::Money, 50);
        let read_on = |session: &mut Session, turns| {
            for turn in 0..turns {
                let is_told = !stage::is_playing(&session.player.state);
                let talks = is_told && turn % 20 < 2;
                session.turn(if talks { pilot::A } else { 0 });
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
    let room = works.plan.room((0, 3));
    let (left, top) = works::corner(room.at);
    go_to(&mut session, 3, (left + 7, top + 5));
    let mut most = 0;
    let mut solved = None;
    for turn in 0..2400 {
        let state = &mut session.player.state;
        state.set_amount(Amount::Health, state.amount(Amount::MaxHealth));
        let rising = |slot: &usize| {
            state.get_u8(at::SPRITE_STATE + *slot) == 9
                && FOES
                    .get(state.get_u8(at::SPRITE_TYPE + *slot))
                    .is_some_and(|kind| kind.act == Act::Loose)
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
