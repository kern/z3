//! Where platforms go on a land: which ends a track has, and which of them a
//! hero waits at.

use std::collections::BTreeSet;

use z3_engine::game_state::GameState;
use z3_engine::overworld::land::{Ground, TilePlace};

use crate::natives::track;
use crate::pilot::WAYS;

fn ground(state: &GameState, place: TilePlace) -> Option<Ground> {
    state.land_look(place).map(|look| look.ground)
}

/// Whether there is a track on a tile.
#[must_use]
pub fn is_track(state: &GameState, place: TilePlace) -> bool {
    ground(state, place).is_some_and(track::is_track)
}

/// Whether the hero gets on or off on a tile.
#[must_use]
pub fn is_landing(state: &GameState, place: TilePlace) -> bool {
    ground(state, place).is_some_and(track::is_landing)
}

/// Every tile of the track that is on a tile, or none.
#[must_use]
pub fn track_at(state: &GameState, place: TilePlace) -> BTreeSet<TilePlace> {
    let mut all = BTreeSet::new();
    let mut waiting = vec![place];
    while let Some(place) = waiting.pop() {
        if is_track(state, place) && all.insert(place) {
            waiting.extend(WAYS.map(|(across, down)| (place.0 + across, place.1 + down)));
        }
    }
    all
}

/// The ends of the track that is on a tile.
#[must_use]
pub fn landings(state: &GameState, place: TilePlace) -> Vec<TilePlace> {
    let mut all = track_at(state, place);
    all.retain(|&place| is_landing(state, place));
    all.into_iter().collect()
}

/// Whether the hero waits at an end of a platform's track while the platform is
/// somewhere else.
#[must_use]
pub fn is_called(state: &GameState, platform: TilePlace, hero: TilePlace) -> bool {
    if is_track(state, hero) {
        return false;
    }
    let is_beside = |end: &TilePlace| (end.0 - hero.0).abs().max((end.1 - hero.1).abs()) <= 1;
    let ends = landings(state, platform);
    ends.iter().any(is_beside) && !ends.iter().any(|end| is_beside(end) && *end == platform)
}
