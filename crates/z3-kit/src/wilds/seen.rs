//! An endless land as maps and the night show it.

use std::sync::{Arc, PoisonError};

use z3_engine::game_state::GameState;
use z3_engine::overworld::land::TilePlace;

use super::{Plot, Wilds};
use crate::art::{Dot, shade};
use crate::atlas::{DOTS, SCALE, SQUARE};
use crate::darkness::Light;
use crate::places::Place;
use crate::stage;

/// What a square of the map looks like, row by row.
pub(crate) type Chart = Arc<Vec<Dot>>;

impl Wilds {
    /// How a square of the land looks on a map.
    pub(crate) fn chart_of(&self, (column, row): TilePlace) -> Chart {
        let lock = || self.charts.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(known) = lock().get(&(column, row)) {
            return known.clone();
        }
        let dots = (0..DOTS * DOTS).map(|dot| {
            self.chart_dot((
                column * SQUARE + dot % DOTS * SCALE,
                row * SQUARE + dot / DOTS * SCALE,
            ))
        });
        let chart = Arc::new(dots.collect());
        lock().insert((column, row), Arc::clone(&chart));
        chart
    }

    fn chart_dot(&self, place: TilePlace) -> Dot {
        /// Rocks and buildings are so much darker than the ground.
        const SOLID: i32 = -52;
        const ROOF: [u8; 3] = [176, 92, 72];
        let is_built = |own: Arc<Place>| own.tile(place).is_some();
        if self.place_at(place).is_some_and(is_built) {
            return shade(ROOF, 0);
        }
        let light = if self.is_crag(place) { SOLID } else { 0 };
        shade(self.soil(place).chart_color(), light)
    }

    /// The places that are at most so many tiles away, on plots of which some
    /// is known. Nothing is made up for the others.
    pub(crate) fn known_places(
        &self,
        (column, row): TilePlace,
        reach: i64,
        is_known: impl Fn(TilePlace) -> bool,
    ) -> Vec<Arc<Place>> {
        let first = self.plot_at((column - reach, row - reach));
        let last = self.plot_at((column + reach, row + reach));
        let Some((first, last)) = first.zip(last) else {
            return Vec::new();
        };
        let (start, apart) = (self.nature.start, self.nature.sites.apart);
        let corners = |plot: Plot| {
            let left = start.0 + i64::from(plot.column) * apart - apart / 2;
            let top = start.1 + i64::from(plot.row) * apart - apart / 2;
            let steps = (0..=apart).step_by(SQUARE as usize);
            steps
                .clone()
                .flat_map(move |down| steps.clone().map(move |across| (left + across, top + down)))
        };
        let plots = (first.row..=last.row)
            .flat_map(|row| (first.column..=last.column).map(move |column| Plot { column, row }));
        plots
            .filter(|&plot| corners(plot).any(&is_known))
            .filter_map(|plot| self.place_of(plot))
            .collect()
    }

    /// Everything in the picture that gives light at night.
    pub(crate) fn lights(&self, state: &GameState) -> Vec<Light> {
        /// Tiles to each side that are searched, as light reaches into the
        /// picture from outside.
        const SEEN: (i64, i64) = (16, 11);
        /// Those of places are found from farther away.
        const PLACES: i64 = 40;
        let (column, row) = stage::hero_tile(state);
        let tiles = (row - SEEN.1..=row + SEEN.1)
            .flat_map(|row| (column - SEEN.0..=column + SEEN.0).map(move |at| (at, row)));
        let built = tiles.filter_map(|place| Some((place, self.light_at(state, place)?)));
        let places = self.places_around((column, row), PLACES);
        let of_places = places.iter().flat_map(|place| place.lights());
        built
            .chain(of_places.copied())
            .map(|(place, reach)| Light {
                place: stage::middle_of(place),
                reach,
            })
            .collect()
    }

    /// Whether a light that the hero put up is close to a tile.
    pub(crate) fn is_lit(&self, state: &GameState, (column, row): TilePlace) -> bool {
        const CLOSE: i64 = 7;
        let mut around = (row - CLOSE..=row + CLOSE)
            .flat_map(|row| (column - CLOSE..=column + CLOSE).map(move |at| (at, row)));
        around.any(|place| self.light_at(state, place).is_some())
    }
}
