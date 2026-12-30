//! Plays every quest to its end, and checks what lands promise.

use z3_engine::cues::Cue;
use z3_engine::delays::{CharacterDelay, Delay};
use z3_engine::fields as at;
use z3_engine::land::{Arrival, Ground};
use z3_engine::numbers::Amount;
use z3_engine::screen::Margins;
use z3_quests::art::scatter;
use z3_quests::kit::{facts, hero_tile, standing_on};
use z3_quests::pilot::RIGHT;
use z3_quests::shelf::{SHELF, Session};
use z3_quests::{garden, shores};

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
    for name in ["shores", "garden", "clockwork"] {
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
    for turn in 0..1_500 {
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
        .find(|&slot| state.get_u8(at::SPRITE_STATE + slot) == 9)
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
    state.set_land_tile(0, far, 3);
    assert_ne!(state.land_tile(far), before);
    let copy = state.export_beyond();
    let mut restored = z3_engine::game_state::GameState::filled_for(garden::QUEST, 0);
    restored.import_beyond(&copy);
    assert_eq!(restored.land_tile(far), Some(3));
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
            sound: z3_quests::sounds::FAINTED,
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
