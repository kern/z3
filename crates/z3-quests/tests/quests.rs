//! Plays every quest to its end, and checks what lands promise.

use z3_engine::drawing::screen::Margins;
use z3_engine::overworld::land::{Arrival, Ground};
use z3_engine::sound::cues::Cue;
use z3_engine::state::delays::{CharacterDelay, Delay};
use z3_engine::state::numbers::Amount;
use z3_kit::art::scatter;
use z3_kit::pilot::{self, DOWN, RIGHT, UP, Ways};
use z3_kit::session::Session;
use z3_kit::stage::{facts, hero_tile, is_playing, standing_on};
use z3_quests::shelf::SHELF;
use z3_quests::{crown, garden, shores};

const WIDE: Margins = Margins {
    left: 72,
    right: 72,
    bottom: 0,
    top: 0,
};

fn session(name: &str) -> Session {
    let entry = SHELF.iter().find(|entry| entry.name == name);
    Session::new(*entry.expect("a quest on the shelf"), WIDE)
}

/// Lets the quest play itself for some turns or until it is won.
fn play(session: &mut Session, turns: u64) -> Option<u64> {
    let entry = session.entry;
    (0..turns).find(|&turn| {
        let buttons = (entry.autopilot)(&session.player.state, turn);
        session.turn(buttons);
        (entry.is_won)(&session.player.state)
    })
}

fn is_won_within(name: &str, turns: u64) {
    let mut session = session(name);
    let won = play(&mut session, turns);
    assert!(won.is_some(), "{name} was not won in {turns} turns");
    let picture = session.player.draw();
    assert_eq!(picture.dots.len() / picture.width, 224);
}

#[test]
fn far_shores_can_be_won() {
    is_won_within("shores", 8_000);
}

/// Every world can be won, and no two are the same.
#[test]
fn each_world_has_shores_of_its_own() {
    use z3_kit::worlds;
    let places: Vec<_> = std::thread::scope(|scope| {
        let worlds = [1, 2, 77, worlds::called("a green hill")];
        let played = worlds.map(|seed| {
            scope.spawn(move || {
                let mut session = session("shores");
                session.choose_world(seed);
                let won = play(&mut session, 10_000);
                assert!(won.is_some(), "world {seed} was not won");
                let state = &session.player.state;
                assert_eq!(worlds::seed_of(worlds::home(state)), seed);
                hero_tile(state)
            })
        });
        played.map(|one| one.join().expect("a world")).into()
    });
    let different: std::collections::BTreeSet<_> = places.iter().collect();
    assert_eq!(different.len(), places.len());
}

/// The whole adventure: three dungeons with all their doors, chests and rulers.
#[test]
fn the_hollow_crown_can_be_won() {
    let mut session = session("crown");
    let won = play(&mut session, 90_000);
    assert!(
        won.is_some(),
        "{:?}",
        crown::progress(&session.player.state)
    );
    let progress = crown::progress(&session.player.state);
    // The keep's ruler has no shard, but the crown.
    assert!(
        progress.shards >= 2 && progress.weapons >= 3,
        "{progress:?}"
    );
    assert!(progress.felled > 50 && progress.hearts > 6, "{progress:?}");
}

#[test]
fn a_saved_adventure_keeps_what_was_found() {
    let mut first = session("crown");
    let mut saved = None;
    for turn in 0..30_000 {
        let buttons = (first.entry.autopilot)(&first.player.state, turn);
        if let Some(file) = first.turn(buttons) {
            let progress = crown::progress(&first.player.state);
            saved = Some((progress, file));
            if progress.shards == 1 && progress.land == Some(0) {
                break;
            }
        }
    }
    let (before, file) = saved.expect("a saved game");
    assert_eq!((before.shards, before.land), (1, Some(0)));
    let mut second = session("crown");
    assert!(second.continue_from(&file));
    for _ in 0..60 {
        second.turn(0);
    }
    assert_eq!(crown::progress(&second.player.state), before);
}

/// In a picture wider than the original's, too, whoever comes into view walks
/// in from outside.
#[test]
fn nobody_appears_out_of_nowhere() {
    const TOO_FAR: i64 = 24;
    for name in ["crown", "shores"] {
        let mut session = session(name);
        let mut known = std::collections::BTreeSet::new();
        let mut before = None;
        let mut met = 0;
        for turn in 0..9_000 {
            let buttons = (session.entry.autopilot)(&session.player.state, turn);
            session.turn(buttons);
            let state = &session.player.state;
            let (left, top) = state.camera_place();
            let land = state.current_land();
            let awake = (0..16).filter_map(|slot| Some((state.inhabitant(0, slot)?, slot)));
            let awake: Vec<_> = awake.collect();
            let went_on = before.is_some_and(|(own, (x, y)): (_, (i64, i64))| {
                own == land && (x - left).abs() < TOO_FAR && (y - top).abs() < TOO_FAR
            });
            for (number, slot) in &awake {
                if known.contains(number) || !went_on {
                    continue;
                }
                let (x, y) = state.character_place(*slot);
                let (x, y) = (x - left, y - top);
                let seen = (-72 - 16..256 + 72).contains(&x) && (-16..224).contains(&y);
                assert!(
                    !seen,
                    "{name}: {number} appeared at {x}, {y} in turn {turn}"
                );
                met += 1;
            }
            known = awake.into_iter().map(|(number, _)| number).collect();
            before = Some((land, (left, top)));
        }
        assert!(met > 10, "{name}: {met}");
    }
}

/// Whoever falls into a pit climbs out where they stood, and keeps what
/// happened around them.
#[test]
fn a_fall_costs_half_a_heart_and_not_the_way() {
    let mut session = session("crown");
    play(&mut session, 200);
    // Beside a pit in the first dungeon, far from everyone.
    let land = session.entry.quest.rules().land(1).expect("a dungeon");
    let ground = |place| land.look(land.tile(place)).ground;
    let [columns, rows] = land.bounds().expect("a dungeon ends somewhere");
    let all = land.inhabitants([columns.clone(), rows.clone()]);
    let is_quiet = |(column, row): (i64, i64)| {
        let far = |x: i64, y: i64| (x / 16 - column).abs().max((y / 16 - row).abs());
        all.iter().all(|one| far(one.place.0, one.place.1) > 5)
    };
    let places = rows.flat_map(|row| columns.clone().map(move |column| (column, row)));
    let beside = places.into_iter().find(|&(column, row)| {
        let open =
            (-2..=0).all(|x| (-1..=1).all(|y| ground((column + x, row + y)) == Ground::Open));
        let pit = (1..=3).all(|x| (-1..=1).all(|y| ground((column + x, row + y)) == Ground::Pit));
        open && pit && is_quiet((column, row))
    });
    let beside = beside.expect("a pit to fall into");
    session.player.state.enter_land(Arrival {
        land: 1,
        place: standing_on(beside),
    });
    for _ in 0..40 {
        session.turn(0);
    }
    // Falling again at once, before finding firm ground, is no different.
    for _ in 0..4 {
        let health = session.player.state.amount(Amount::Health);
        let fell = (0..200).any(|_| {
            session.turn(RIGHT);
            session.player.state.amount(Amount::Health) < health
        });
        assert!(fell, "{:?}", hero_tile(&session.player.state));
        let climbed = (0..40).any(|_| {
            session.turn(RIGHT);
            is_playing(&session.player.state)
        });
        assert!(climbed);
        let state = &session.player.state;
        assert_eq!(state.amount(Amount::Health), health - 4);
        assert_eq!(state.current_land(), Some(1));
        let (column, row) = hero_tile(state);
        assert!(
            (column - beside.0).abs() <= 1 && row == beside.1,
            "{column}, {row}"
        );
    }
}

/// Whoever strolled away from home and fell asleep wakes up where they were.
#[test]
fn sleepers_stay_where_they_fell_asleep() {
    let mut session = session("crown");
    play(&mut session, 200);
    let land = session.entry.quest.rules().land(1).expect("a dungeon");
    let [columns, rows] = land.bounds().expect("a dungeon ends somewhere");
    let size = (columns.end, rows.end);
    let ways = |session: &Session| {
        let state = &session.player.state;
        Ways::new(state, size, |place| {
            (state.land_look(place)?.ground == Ground::Open).then_some(1)
        })
    };
    let is_open = |place| land.look(land.tile(place)).ground == Ground::Open;
    let slot_of = |session: &Session, number| {
        let state = &session.player.state;
        (0..16).find(|&slot| state.inhabitant(0, slot) == Some(number))
    };
    let walk = |session: &mut Session, goal: (i64, i64), turn: u64| {
        let ways = ways(session);
        let buttons = pilot::step_to(&session.player.state, ways.first_step(goal), turn);
        session.player.state.hero_mut().blinks_for = 60;
        session.turn(buttons);
    };
    // Someone with a place to go to in their room, and the hero beside them
    // with a long way out. Some rooms let nobody out, so not everyone will do.
    let all = land.inhabitants([columns.clone(), rows.clone()]);
    let found = all.iter().find_map(|one| {
        let (column, row) = (one.place.0 / 16, one.place.1 / 16);
        let mut sides = [-1, 1].into_iter();
        let side = sides.find(|side| (0..=5).all(|away| is_open((column + side * away, row))))?;
        let mut beside = [-2, 2].into_iter().map(|down| (column, row + down));
        let back = beside.find(|place| is_open(*place))?;
        session.player.state.enter_land(Arrival {
            land: 1,
            place: standing_on(back),
        });
        for _ in 0..30 {
            session.player.state.hero_mut().blinks_for = 60;
            session.turn(0);
        }
        let ways = ways(&session);
        let places = rows
            .clone()
            .flat_map(|row| columns.clone().map(move |column| (column, row)));
        let away = |place: (i64, i64)| (place.0 - column).abs().max((place.1 - row).abs());
        let reached = places.filter(|place| ways.far(*place).is_some());
        let far = reached.max_by_key(|place| (away(*place), *place))?;
        // They flew into a corner of the room, and stay there.
        let corner = standing_on((column + side * 5, row));
        slot_of(&session, one.number)?;
        (0..1_500).find(|&turn| {
            let slot = slot_of(&session, one.number);
            if let Some(slot) = slot {
                session.player.state.place_character(slot, corner);
                walk(&mut session, far, turn);
            }
            slot.is_none()
        })?;
        Some((one, corner, back))
    });
    let (one, corner, back) = found.expect("someone falls asleep");
    let (number, lived) = (one.number, one.place);
    let state = &session.player.state;
    assert!(!state.is_gone(1, number));
    let woken = (0..1_500).find_map(|turn| {
        walk(&mut session, back, turn);
        let slot = slot_of(&session, number)?;
        Some(session.player.state.character_place(slot))
    });
    let woken = woken.expect("awake again");
    let away = |from: (i64, i64)| (woken.0 - from.0).abs().max((woken.1 - from.1).abs());
    assert!(away(corner) < 16, "{woken:?} is not near {corner:?}");
    assert!(away(lived) > 48, "{woken:?} is near where they lived");
}

/// Those whom the hero left far behind fall asleep, or there would be no room
/// left for whoever is ahead.
#[test]
fn nobody_far_away_stays_awake() {
    const FAR: u64 = 320;
    let mut session = session("shores");
    let mut met = 0;
    for turn in 0..3_000 {
        let buttons = (session.entry.autopilot)(&session.player.state, turn);
        session.turn(buttons);
        let state = &session.player.state;
        let hero = state.hero_place();
        for slot in (0..16).filter(|&slot| state.inhabitant(0, slot).is_some()) {
            let place = state.character_place(slot);
            let away = (place.0.abs_diff(hero.0)).max(place.1.abs_diff(hero.1));
            assert!(away < FAR, "{away} dots away in turn {turn}");
            met += 1;
        }
    }
    assert!(met > 1_000, "the hero met others: {met}");
}

#[test]
fn slime_garden_can_be_won() {
    let mut session = session("garden");
    let mut most = 0;
    let won = (0..60_000).any(|turn| {
        let buttons = (session.entry.autopilot)(&session.player.state, turn);
        session.turn(buttons);
        let state = &session.player.state;
        let healths = (0..16).map(|slot| state.amount(Amount::CharacterHealth(slot)));
        most = most.max(healths.max().expect("sixteen"));
        (session.entry.is_won)(state)
    });
    assert!(won);
    assert_eq!(most, garden::QUEEN_HEALTH);
}

#[test]
fn clockwork_paths_can_be_won() {
    is_won_within("clockwork", 4_000);
}

#[test]
fn the_lamp_keeper_can_be_won() {
    is_won_within("lamp", 1_200);
}

/// The engine sees 16 bits around the hero. Where exactly those lie must not
/// show in any picture, sound or place.
#[test]
fn nobody_notices_the_window_moving() {
    for name in ["crown", "shores", "garden", "clockwork", "wilds"] {
        let mut still = session(name);
        let mut moving = session(name);
        for turn in 0..2_500u64 {
            let buttons = (still.entry.autopilot)(&still.player.state, turn);
            if turn > 10 && turn % 37 == 0 {
                let steps = |seed: u64| (turn / 37 * seed % 9) as i64 - 4;
                let state = &mut moving.player.state;
                state.move_land_window(steps(5), steps(7));
            }
            still.turn(buttons);
            moving.turn(buttons);
            let (one, other) = (&still.player.state, &moving.player.state);
            assert_eq!(one.hero_place(), other.hero_place(), "{name}, turn {turn}");
            assert_eq!(one.cues(), other.cues(), "{name}, turn {turn}");
            if turn % 7 == 0 {
                let same = still.player.draw() == moving.player.draw();
                assert!(same, "{name}: the picture of turn {turn}");
            }
        }
    }
}

#[test]
fn a_saved_game_goes_on_where_it_was() {
    let mut first = session("shores");
    let mut saved = Vec::new();
    for turn in 0..2_000 {
        let buttons = (first.entry.autopilot)(&first.player.state, turn);
        saved = first.turn(buttons).unwrap_or(saved);
    }
    let found = shores::pearls_found(&first.player.state);
    assert!(found >= 2);
    let mut second = session("shores");
    assert!(second.continue_from(&saved));
    for _ in 0..60 {
        second.turn(0);
    }
    let state = &second.player.state;
    assert_eq!(shores::pearls_found(state), found);
    let (column, row) = hero_tile(state);
    assert!((column - shores::START.0).abs() < 200 && (row - shores::START.1).abs() < 200);
    assert_ne!((column, row), shores::START, "back at the last pearl");
    assert!(!session("shores").continue_from(&saved[..100]));
    assert!(play(&mut second, 8_000).is_some());
}

/// Presses buttons one after the other on the first screen, and returns what
/// was stored.
fn press(session: &mut Session, buttons: &[u16]) -> Option<Vec<u8>> {
    let mut stored = None;
    for button in buttons {
        for turn in 0..4 {
            stored = session.turn(if turn < 2 { *button } else { 0 }).or(stored);
        }
    }
    stored
}

/// Three games that are as good as alike keep apart, and one can be erased.
#[test]
fn three_games_are_kept_apart() {
    use z3_kit::games::GAMES;
    use z3_kit::pilot::A;
    use z3_kit::stage::facts;
    const NOTE: u64 = 1 << 40;
    let mut file: Vec<u8> = Vec::new();
    for number in 0..GAMES {
        let mut game = session("crown");
        if number > 0 {
            assert!(game.open(&file, number == 2));
        }
        if number == 1 {
            // Down to the second, which is new.
            press(&mut game, &[0, DOWN, A]);
        }
        for _ in 0..60 {
            game.turn(0);
        }
        let state = &mut game.player.state;
        assert_eq!(state.number(facts::SLOT), number as i64);
        state.set_number(NOTE, number as i64 + 7);
        state.set_flag(facts::SAVE, true);
        let turns = 0..600;
        file = turns
            .into_iter()
            .find_map(|turn| game.turn(if turn % 16 == 8 { A } else { 0 }))
            .expect("a saved game");
    }
    let note = |file: &[u8], buttons: &[u16]| {
        let mut game = session("crown");
        assert!(game.open(file, false));
        press(&mut game, buttons);
        for _ in 0..60 {
            game.turn(0);
        }
        assert!(game.player.state.current_land().is_some());
        game.player.state.number(NOTE)
    };
    let mut game = session("crown");
    assert!(game.open(&file, false));
    press(&mut game, &[0]);
    let first = game.player.draw().dots.clone();
    assert!(first.iter().any(|dot| dot[0] > 200), "the screen is dark");
    press(&mut game, &[DOWN]);
    assert_ne!(game.player.draw().dots, first, "the cursor moves");
    assert_eq!(note(&file, &[0, A]), 7);
    assert_eq!(note(&file, &[0, DOWN, A]), 8);
    // Up from the first goes round to the last line.
    assert_eq!(note(&file, &[0, UP, UP, A]), 9);
    // Erases the second: the last line, the game, and once more.
    let mut game = session("crown");
    assert!(game.open(&file, false));
    assert!(press(&mut game, &[0, UP, A, UP, UP, A]).is_none());
    let file = press(&mut game, &[A]).expect("without the second");
    assert_eq!(note(&file, &[0, A]), 7);
    assert_eq!(note(&file, &[0, DOWN, A]), 0);
    assert_eq!(note(&file, &[0, UP, UP, A]), 9);
}

#[test]
fn places_reach_as_far_as_64_bits() {
    let mut session = session("shores");
    play(&mut session, 60);
    // Near the end of what the numbers of dots can say.
    let far = (i64::MAX / 16 - 100_000, i64::MIN / 16 + 100_000);
    let land = |(column, row): (i64, i64)| {
        let state = &session.player.state;
        state.land_look((column, row)).expect("land").ground
    };
    let open = (0..200)
        .find(|&step| (0..4).all(|ahead| land((far.0 + step + ahead, far.1)) == Ground::Open));
    let start = (far.0 + open.expect("some open land"), far.1);
    session.player.state.enter_land(Arrival {
        land: 0,
        place: standing_on(start),
    });
    for _ in 0..30 {
        session.turn(0);
    }
    assert_eq!(hero_tile(&session.player.state), start);
    for _ in 0..30 {
        session.turn(RIGHT);
    }
    assert!(session.player.state.hero_place().0 > standing_on(start).0 + 16);
    let picture = session.player.draw();
    assert!(picture.dots.iter().any(|dot| *dot != picture.dots[0]));
}

#[test]
fn long_countdowns_and_changed_tiles_last() {
    let mut session = session("garden");
    play(&mut session, 60);
    let state = &mut session.player.state;
    let slot = (0..16)
        .find(|&slot| state.sprite(slot).state() == 9)
        .expect("a slime is near");
    let delay = Delay::Character(CharacterDelay::Aux2, slot as u8);
    state.set_delay(delay, 100_000);
    state.set_delay(Delay::HeroUnhurt, 1_000);
    for _ in 0..500 {
        session.turn(0);
    }
    let state = &mut session.player.state;
    assert_eq!(state.delay(delay), 99_500);
    assert_eq!(state.delay(Delay::HeroUnhurt), 500);
    assert_eq!(state.amount(Amount::Health), 40, "nothing hurt the hero");
    // A write of the byte by engine code sets the countdown anew.
    let mut game = z3_engine::game::Game::new(state);
    game.set_sprite_aux2_delay(slot, 9);
    assert_eq!(state.delay(delay), 9);

    // Tiles far from the hero can change as well.
    let far = (14, 5);
    let before = state.land_tile(far);
    // Mown grass.
    state.set_land_tile(0, far, 1);
    assert_ne!(state.land_tile(far), before);
    let copy = state.export_beyond();
    let mut restored = z3_engine::game_state::GameState::filled_for(
        z3_kit::tale::Told::<garden::SlimeGarden>::QUEST,
        0,
    );
    restored.import_beyond(&copy);
    assert_eq!(restored.land_tile(far), Some(1));
}

#[test]
fn fainting_brings_the_hero_back_healthy() {
    let mut session = session("garden");
    play(&mut session, 120);
    let start = hero_tile(&session.player.state);
    let state = &mut session.player.state;
    state.set_return_place(standing_on((12, 45)));
    state.set_amount(Amount::Health, 4);
    state.set_amount(Amount::HeroDamage, 8);
    let mut heard = false;
    for _ in 0..120 {
        session.turn(0);
        heard |= session.player.state.cues().contains(&Cue::Play {
            sound: z3_kit::sounds::FAINTED,
            sides: [100; 2],
        });
    }
    let state = &session.player.state;
    assert!(heard);
    assert_ne!(hero_tile(state), start);
    assert_eq!(hero_tile(state), (12, 45));
    assert!(state.amount(Amount::Health) > 24);
    assert!(!state.flag(facts::WON));
}

/// Presses anything at any time, as people do, with every button there is.
#[test]
fn no_buttons_break_a_quest() {
    let mash = |name: &'static str, seed: i64| {
        let mut session = session(name);
        let mut buttons = 0;
        for turn in 0..12_000 {
            // Hold some buttons for a while, or let the quest go on by itself.
            let chance = scatter(turn / 7, seed);
            if turn % 7 == 0 {
                buttons = (chance >> 8) as u16 & (chance >> 24) as u16 & 0xfff;
            }
            let state = &session.player.state;
            let sensible = (session.entry.autopilot)(state, turn.cast_unsigned());
            let mixed = turn / 600 % 2 == 0;
            session.turn(if mixed { sensible | buttons } else { buttons });
            if turn % 50 == 0 {
                session.player.draw();
            }
        }
    };
    std::thread::scope(|scope| {
        for entry in SHELF {
            for seed in 1..=3 {
                let name = format!("{} {seed}", entry.name);
                let thread = std::thread::Builder::new().name(name);
                let run = move || mash(entry.name, seed);
                thread.spawn_scoped(scope, run).expect("a thread");
            }
        }
    });
}

/// From the village to a cave and a dungeon, to their ends and out again. A
/// game that was saved down there goes on there.
#[test]
fn what_is_below_the_endless_wilds_can_be_won() {
    use z3_kit::worlds;
    const WORLD: u64 = 13;
    const TURNS: u64 = 30_000;
    let mut first = session("wilds");
    first.choose_world(WORLD);
    let mut below = None;
    let mut ends = 0;
    let mut before = None;
    for turn in 0..TURNS {
        let buttons = (first.entry.autopilot)(&first.player.state, turn);
        let saved = first.turn(buttons);
        let land = first.player.state.current_land();
        let is_below = land.and_then(worlds::plot_of).is_some();
        if let Some(saved) = saved.filter(|_| is_below) {
            below = Some((land, saved));
        }
        if before == Some(true) && !is_below {
            ends += 1;
        }
        before = Some(is_below);
        if ends > 1 && first.player.state.number(facts::FELLED) > 9 {
            break;
        }
    }
    assert!(ends > 1, "the hero came out of {ends} places only");
    let (land, saved) = below.expect("a game saved below");
    let mut second = session("wilds");
    assert!(second.continue_from(&saved));
    for _ in 0..60 {
        second.turn(0);
    }
    assert_eq!(second.player.state.current_land(), land);
}

/// Trees become wood, wood becomes an axe, walls and bridges, and a saved game
/// keeps all of it.
#[test]
fn the_endless_wilds_can_be_taken_apart_and_built_on() {
    use z3_engine::overworld::land::{Arrival, Ground, Land, TilePlace};
    use z3_kit::{stage, worlds};
    use z3_quests::endless::{self, crafts::CRAFTS};
    const WORLD: u64 = 1;
    const REACH: i64 = 120;
    const WOOD: usize = 0;
    const SWORD: u16 = 1;
    const USE: u16 = 2;
    const START: u16 = 8;
    const UP: u16 = 0x10;
    const TAKE: u16 = 0x100;
    let land = endless::world(WORLD);
    let mut game = session("wilds");
    game.choose_world(WORLD);
    for turn in 0..200 {
        let buttons = (game.entry.autopilot)(&game.player.state, turn);
        game.turn(if turn < 120 { buttons } else { 0 });
    }
    let ground = |place| land.look(land.tile(place)).ground;
    let find = |is_it: &dyn Fn(TilePlace) -> bool| -> TilePlace {
        let all = (-REACH..REACH).flat_map(|row| (-REACH..REACH).map(move |at| (at, row)));
        let fits = all.filter(|&(column, row)| {
            // Someone can stand right below it, if only on a shore.
            let below = ground((column, row + 1));
            let free = matches!(below, Ground::Open | Ground::Quarters(_));
            free && land.place_at((column, row)).is_none() && is_it((column, row))
        });
        let far = |place: &TilePlace| place.0.pow(2) + place.1.pow(2);
        fits.min_by_key(far).expect("it is not far away")
    };
    let press = |game: &mut z3_kit::session::Session, buttons: u16, wait: u32| {
        let mut saved = game.turn(buttons);
        for _ in 0..wait {
            saved = game.turn(0).or(saved);
        }
        saved
    };
    // Stands right below something and looks up.
    let stand_below = |game: &mut z3_kit::session::Session, (column, row): TilePlace| {
        game.player.state.enter_land(Arrival {
            land: worlds::outdoors(WORLD),
            place: stage::standing_on((column, row + 1)),
        });
        press(game, 0, 60);
        press(game, UP, 2);
        press(game, UP, 2);
    };

    // A tree falls, all of it at once.
    let state = &game.player.state;
    let tree = find(&|place| {
        let source = land.source_at(state, place);
        ground(place) == Ground::Wall && source.is_some_and(|one| one.name == "round-tree")
    });
    let whole = land.source_at(&game.player.state, tree).expect("a tree");
    stand_below(&mut game, tree);
    for _ in 0..8 {
        press(&mut game, SWORD, 24);
    }
    let state = &mut game.player.state;
    assert!(CRAFTS.has(state, WOOD) >= 3);
    for &place in &whole.tiles {
        assert_eq!(state.land_look(place).expect("land").ground, Ground::Open);
    }

    // The first line of the satchel is the axe.
    for material in 0..CRAFTS.materials.len() {
        CRAFTS.add(state, (material, 10));
    }
    let wood = CRAFTS.has(state, WOOD);
    let here = stage::hero_tile(state);
    press(&mut game, START, 2);
    press(&mut game, UP | TAKE, 2);
    press(&mut game, START, 2);
    assert_eq!(stage::hero_tile(&game.player.state), here);
    assert!(CRAFTS.has_tool(&game.player.state, 0));
    assert!(CRAFTS.has(&game.player.state, WOOD) < wood);

    // Each build goes where it belongs, and comes off again at no loss.
    for (number, build) in endless::crafts::BUILDS.iter().enumerate() {
        let state = &game.player.state;
        let place = find(&|place| {
            let is_whole = !matches!(ground(place), Ground::Quarters(_));
            is_whole && land.has_room(state, place, number)
        });
        let before = state.land_tile(place);
        let stock = CRAFTS.has(state, WOOD);
        stand_below(&mut game, place);
        CRAFTS.take_in_hand(&mut game.player.state, number);
        let saved = press(&mut game, USE, 4).expect("it is saved");
        let state = &game.player.state;
        assert_eq!(land.build_at(state, place), Some(number), "{build:?}");
        let mut later = session("wilds");
        assert!(later.continue_from(&saved));
        press(&mut later, 0, 30);
        assert_eq!(land.build_at(&later.player.state, place), Some(number));
        for _ in 0..2 {
            press(&mut game, SWORD, 24);
        }
        let state = &game.player.state;
        assert_eq!(state.land_tile(place), before);
        assert_eq!(CRAFTS.has(state, WOOD), stock);
    }
}

/// Others come out at night, but not near a torch, and are gone in the morning.
/// Who sleeps in a bed wakes up beside it after fainting, in a saved game too.
#[test]
fn nights_in_the_endless_wilds_end_in_the_morning() {
    use z3_engine::overworld::land::{Arrival, Ground, Inhabitant, Land, TilePlace};
    use z3_engine::state::numbers::Amount;
    use z3_kit::wilds::Build;
    use z3_kit::{atlas, stage, worlds};
    use z3_quests::endless::{self, DAYS, crafts::BUILDS};
    const WORLD: u64 = 3;
    const REACH: i64 = 80;
    const UP: u16 = 0x10;
    const TALK: u16 = 0x100;
    let land = endless::world(WORLD);
    let mut game = session("wilds");
    game.choose_world(WORLD);
    for turn in 0..200 {
        let buttons = (game.entry.autopilot)(&game.player.state, turn);
        game.turn(if turn < 120 { buttons } else { 0 });
    }
    let wait = |game: &mut z3_kit::session::Session, buttons: u16, turns: u32| {
        let mut saved = None;
        for _ in 0..turns {
            saved = game.turn(buttons).or(saved);
        }
        saved
    };
    // Lets the time of the day be what it should be.
    let set_time = |game: &mut z3_kit::session::Session, time: i64| {
        let state = &mut game.player.state;
        let now = DAYS.time(state);
        state.add_number(facts::SLEPT, (time - now).rem_euclid(DAYS.length));
        assert_eq!(DAYS.time(state), time);
    };
    let free = |place: TilePlace| {
        land.look(land.tile(place)).ground == Ground::Open && land.place_at(place).is_none()
    };
    let all = (-REACH..REACH).flat_map(|row| (-REACH..REACH).map(move |at| (at, row)));
    let camp = all.filter(|&(column, row)| {
        let mut around = (-2..=2).flat_map(|down| (-2..=2).map(move |across| (across, down)));
        around.all(|(across, down)| free((column + across, row + down)))
    });
    let far = |place: &TilePlace| place.0.pow(2) + place.1.pow(2);
    let camp = camp.min_by_key(far).expect("some open ground");
    let build = |is_it: fn(&Build) -> bool| BUILDS.iter().position(is_it).expect("in the list");
    let bed = build(|build| matches!(build, Build::Bed(_)));
    let torch = build(|build| matches!(build, Build::Light(..)));

    // Who would come, and where.
    let prowler = Inhabitant {
        number: 1,
        kind: DAYS.prowlers[0],
        place: stage::standing_on((camp.0 + 2, camp.1)),
        returns: true,
    };
    let is_about = |game: &z3_kit::session::Session| {
        let state = &game.player.state;
        DAYS.is_about(state, land, &prowler)
    };
    set_time(&mut game, DAYS.dusk);
    assert!(!is_about(&game));
    set_time(&mut game, DAYS.night);
    assert!(is_about(&game));
    let state = &mut game.player.state;
    land.build(state, (camp.0 + 1, camp.1 - 2), torch);
    assert!(!is_about(&game));

    let state = &mut game.player.state;
    land.build(state, (camp.0, camp.1 - 1), bed);
    state.enter_land(Arrival {
        land: worlds::outdoors(WORLD),
        place: stage::standing_on(camp),
    });
    wait(&mut game, 0, 60);
    assert!(atlas::is_known(&game.player.state, camp));
    assert!(!atlas::is_known(&game.player.state, (camp.0 + 400, camp.1)));
    wait(&mut game, UP, 3);
    wait(&mut game, 0, 2);
    let here = stage::hero_tile(&game.player.state);
    let day = DAYS.day(&game.player.state);
    // It is saved once the message was read.
    let mut saved = None;
    for turn in 0..60 {
        let buttons = if turn % 2 == 0 { TALK } else { 0 };
        saved = saved.or(wait(&mut game, buttons, 6));
    }
    let saved = saved.expect("a night is worth saving");
    let state = &game.player.state;
    assert_eq!(DAYS.day(state), day + 1);
    assert!(DAYS.time(state) < DAYS.dusk);

    let mut later = session("wilds");
    assert!(later.continue_from(&saved));
    wait(&mut later, 0, 30);
    assert_eq!(DAYS.day(&later.player.state), day + 1);
    // Away from the bed, the hero faints.
    later.player.state.enter_land(Arrival {
        land: worlds::outdoors(WORLD),
        place: stage::standing_on((0, 4)),
    });
    wait(&mut later, 0, 60);
    for turn in 0..40 {
        // A message may still wait to be read.
        wait(&mut later, if turn % 2 == 0 { TALK } else { 0 }, 6);
    }
    assert_ne!(stage::hero_tile(&later.player.state), here);
    let state = &mut later.player.state;
    state.set_amount(Amount::Health, 1);
    let (x, y) = stage::middle(state);
    stage::hurt(state, (x + 4, y), 8);
    wait(&mut later, 0, 400);
    assert_eq!(stage::hero_tile(&later.player.state), here);
}
