//! Plays an [`Adventure`] from its [goals](crate::goals): goes to what is left
//! of the first that is not reached, over bridges that must be called first,
//! on platforms, pulls switches if nothing else is left to do, and fights
//! whoever has to be beaten. [`guide`](crate::guide) plays those with
//! weapons and dungeons.

use std::collections::{HashMap, VecDeque};

use z3_engine::game_state::GameState;
use z3_engine::overworld::land::{TILE_SIZE, TilePlace, WidePlace};
use z3_engine::state::numbers::Amount;

use crate::adventure::Adventure;
use crate::cast::{Act, Find};
use crate::goals::{self, Bridge, Goal};
use crate::pilot::{self, WAYS};
use crate::rides;
use crate::stage::{hero_tile, middle_of_character, tile_of};

/// The state of someone who is there.
const AWAKE: u8 = 9;
/// Turns that the hero takes for a tile, and a little more.
const STEP: u64 = 12;

/// A place on the way, and how long each bridge is still there.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
struct Spot {
    place: TilePlace,
    there: Vec<bool>,
}

/// The shortest way to one of some tiles, and the next step on it. None if
/// there is no way, or the land has no end.
fn way_to(
    state: &GameState,
    adventure: &Adventure,
    is_goal: impl Fn(TilePlace) -> bool,
) -> Option<(usize, TilePlace)> {
    let bounds = (adventure.land)().bounds()?;
    let bridges: &[Bridge] = adventure.devices.map_or(&[], |devices| &devices().bridges);
    let occupied = state.occupied_tiles(bounds);
    let from = hero_tile(state);
    let clocks: Vec<u64> = bridges
        .iter()
        .map(|bridge| state.clock(bridge.clock))
        .collect();
    let spot = |place, clocks: &[u64]| Spot {
        place,
        there: clocks.iter().map(|&clock| clock > 0).collect(),
    };
    let first = spot(from, &clocks);
    let mut before: HashMap<Spot, Option<Spot>> = HashMap::from([(first.clone(), None)]);
    let mut waiting = VecDeque::from([(first, clocks, 0)]);
    while let Some((here, clocks, far)) = waiting.pop_front() {
        if is_goal(here.place) {
            let mut next = here;
            while let Some(Some(last)) = before.get(&next) {
                if before[last].is_none() {
                    break;
                }
                next = last.clone();
            }
            return Some((far, next.place));
        }
        let beside = WAYS.map(|way| (here.place.0 + way.0, here.place.1 + way.1));
        let mut ends = rides::landings(state, here.place);
        ends.retain(|&end| end != here.place);
        for place in beside.into_iter().chain(ends) {
            let is_ride = rides::is_track(state, place);
            let over = bridges
                .iter()
                .position(|bridge| bridge.places.contains(&place));
            let is_open = match over {
                Some(number) => clocks[number] > STEP,
                None if is_ride => rides::is_landing(state, place),
                None => pilot::is_open(state, place),
            };
            if !is_open || !is_ride && occupied.contains(&place) {
                continue;
            }
            let mut clocks: Vec<u64> = clocks
                .iter()
                .map(|clock| clock.saturating_sub(STEP))
                .collect();
            for (clock, bridge) in clocks.iter_mut().zip(bridges) {
                if bridge.plates.contains(&place) {
                    *clock = bridge.turns;
                }
            }
            let next = spot(place, &clocks);
            if !before.contains_key(&next) {
                before.insert(next.clone(), Some(here.clone()));
                waiting.push_back((next, clocks, far + 1));
            }
        }
    }
    None
}

/// The buttons for the next step on a way, which may be a ride.
fn step(state: &GameState, adventure: &Adventure, next: TilePlace, turn: u64) -> u16 {
    const RIDING: u8 = 2;
    let here = hero_tile(state);
    let ride = rides::track_at(state, here);
    if state.hero().on_platform == RIDING {
        return 0;
    }
    if ride.contains(&next) && ride.contains(&here) {
        // Toward the track, which sets the platform in motion.
        let onward = WAYS.map(|way| (here.0 + way.0, here.1 + way.1));
        let onward = onward.into_iter().find(|place| ride.contains(place));
        return onward.map_or(0, |place| toward(here, place));
    }
    let is_there = || {
        (0..16).any(|slot| {
            let kind = adventure.cast.get(state.sprite(slot).kind());
            state.sprite(slot).state() == AWAKE
                && kind.is_some_and(|kind| matches!(kind.act, Act::Ride))
                && tile_of(state.character_place(slot)) == next
        })
    };
    if rides::is_track(state, next) && !is_there() {
        // It comes to whoever waits for it.
        return 0;
    }
    pilot::step_to(state, next, turn)
}

/// The button for the way from one tile to one beside it.
const fn toward(from: TilePlace, to: TilePlace) -> u16 {
    match (to.0 - from.0, to.1 - from.1) {
        (1.., _) => pilot::RIGHT,
        (..=-1, _) => pilot::LEFT,
        (_, 1..) => pilot::DOWN,
        _ => pilot::UP,
    }
}

/// Goes to the closest switch that is not pulled, and pulls it. None if there
/// is none that the hero can get to.
fn pull(state: &GameState, adventure: &Adventure, turn: u64) -> Option<u16> {
    /// How long it takes to get close, and to hold on.
    const CLOSE: u64 = 40;
    const HELD: u64 = 60;
    const AROUND: u64 = 200;
    let land = (adventure.land)();
    land.bounds()?;
    let is_left = |letter: u8| match adventure.cast.named(letter) {
        Some(number) => adventure
            .cast
            .get(number)
            .is_some_and(|kind| match kind.act {
                Act::Pull(flag) => !state.flag(flag),
                _ => false,
            }),
        None => false,
    };
    let letters: Vec<u8> = (0..=u8::MAX).filter(|&letter| is_left(letter)).collect();
    let all = goals::everyone(land, adventure.cast, &letters);
    let below: Vec<TilePlace> = all
        .iter()
        .map(|one| (one.place.0 / TILE_SIZE, one.place.1 / TILE_SIZE + 1))
        .collect();
    let here = hero_tile(state);
    if !below.contains(&here) {
        return go(state, adventure, &below, turn);
    }
    Some(match turn % AROUND {
        ..CLOSE => pilot::step_to(state, here, turn) & (pilot::LEFT | pilot::RIGHT) | pilot::UP,
        CLOSE..HELD => pilot::A,
        _ => pilot::A | pilot::DOWN,
    })
}

/// Goes to the closest of some tiles. None if there is no way to any.
fn go(state: &GameState, adventure: &Adventure, goals: &[TilePlace], turn: u64) -> Option<u16> {
    if (adventure.land)().bounds().is_some() {
        let (_, next) = way_to(state, adventure, |place| goals.contains(&place))?;
        return Some(step(state, adventure, next, turn));
    }
    let here = hero_tile(state);
    let far = |place: &&TilePlace| place.0.abs_diff(here.0).max(place.1.abs_diff(here.1));
    let goal = goals.iter().min_by_key(far)?;
    Some(pilot::walk_to(state, *goal, turn))
}

/// The buttons to press now to win.
#[must_use]
pub fn buttons(adventure: &Adventure, state: &GameState, turn: u64) -> u16 {
    if let Some(buttons) = pilot::read_on(state, turn) {
        return buttons;
    }
    if adventure.goals.is_empty() {
        /// Dots to someone who has to be fought.
        const CLOSE: i64 = 40;
        let (x, y) = state.hero_place();
        let near = |place: &WidePlace| (place.0 - x).abs().max((place.1 - y).abs()) < CLOSE;
        let foes = (0..16).filter(|&slot| {
            let kind = adventure.cast.get(state.sprite(slot).kind());
            state.sprite(slot).state() == AWAKE && kind.is_some_and(|kind| kind.is_foe())
        });
        let foe = foes.map(|slot| state.character_place(slot)).find(near);
        return foe.map_or_else(
            || pilot::roam(state, turn),
            |place| pilot::fight(state, place, turn),
        );
    }
    let Some(goal) = adventure.goals.iter().find(|goal| !goal.is_done(state)) else {
        return 0;
    };
    let cast = adventure.cast;
    let left = goal.left(state);
    let fights = left
        .iter()
        .any(|one| cast.get(one.kind).is_some_and(|kind| kind.is_foe()));
    let (x, y) = state.hero_place();
    let far = |(other_x, other_y): WidePlace| (other_x - x).pow(2) + (other_y - y).pow(2);
    let low = state.amount(Amount::Health) * 2 < state.amount(Amount::MaxHealth);
    let mut present: Vec<_> = (0..16)
        .filter(|&slot| state.sprite(slot).state() == AWAKE)
        .filter_map(|slot| {
            let kind = cast.get(state.sprite(slot).kind())?;
            let place = state.character_place(slot);
            let tile = tile_of(middle_of_character(place));
            pilot::can_reach(state, tile).then_some((kind, place, tile))
        })
        .collect();
    present.sort_by_key(|&(_, place, _)| far(place));
    let helps = |act: Act| match act {
        Act::Find(Find::BigHeart) => true,
        Act::Find(Find::Heart) => low,
        _ => false,
    };
    if let Some(&(_, _, tile)) = present.iter().find(|(kind, ..)| helps(kind.act)) {
        return pilot::walk_to(state, tile, turn);
    }
    if fights && let Some(&(_, place, _)) = present.iter().find(|(kind, ..)| kind.is_foe()) {
        return pilot::fight(state, place, turn);
    }
    let places: Vec<TilePlace> = match goal {
        Goal::All { .. } => left
            .iter()
            .map(|one| (one.place.0 / TILE_SIZE, one.place.1 / TILE_SIZE))
            .collect(),
        Goal::Reach(places) => places()
            .iter()
            .flat_map(|place| WAYS.map(|way| (place.0 + way.0, place.1 + way.1)))
            .collect(),
    };
    go(state, adventure, &places, turn)
        .or_else(|| pull(state, adventure, turn))
        .unwrap_or(0)
}
