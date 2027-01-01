//! Plays an [`Adventure`] from its [goals](crate::goals): goes to what is left
//! of the first that is not reached, over bridges that must be called first,
//! and fights whoever has to be beaten. [`guide`](crate::guide) plays those with
//! weapons and dungeons.

use std::collections::{HashMap, VecDeque};

use z3_engine::game_state::GameState;
use z3_engine::overworld::land::{TILE_SIZE, TilePlace, WidePlace};
use z3_engine::state::numbers::Amount;

use crate::adventure::Adventure;
use crate::cast::{Act, Find};
use crate::goals::{Bridge, Goal};
use crate::pilot::{self, WAYS};
use crate::stage::{hero_tile, middle_of_character, tile_of};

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
        for (across, down) in WAYS {
            let place = (here.place.0 + across, here.place.1 + down);
            let over = bridges
                .iter()
                .position(|bridge| bridge.places.contains(&place));
            let is_open = match over {
                Some(number) => clocks[number] > STEP,
                None => pilot::is_open(state, place),
            };
            if !is_open || occupied.contains(&place) {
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

/// Goes to the closest of some tiles. None if there is no way to any.
fn go(state: &GameState, adventure: &Adventure, goals: &[TilePlace], turn: u64) -> Option<u16> {
    if (adventure.land)().bounds().is_some() {
        let (_, next) = way_to(state, adventure, |place| goals.contains(&place))?;
        return Some(pilot::step_to(state, next, turn));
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
        .filter(|&slot| state.sprite(slot).state() == 9)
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
    go(state, adventure, &places, turn).unwrap_or(0)
}
