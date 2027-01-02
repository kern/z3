//! Darkness over the picture, with light around some things in it.

use std::sync::Arc;

use z3_engine::drawing::artwork::{Depth, Image, Origin, Placed};
use z3_engine::game_state::GameState;
use z3_engine::overworld::land::WidePlace;

use crate::art::Color;
use crate::stage;
use crate::things::{self, What};

/// Something that gives light: where its middle is, and how far it reaches.
#[derive(Clone, Copy, Debug)]
pub struct Light {
    pub place: WidePlace,
    pub reach: i64,
}

/// What flies and glows.
#[must_use]
pub fn glows(state: &GameState) -> Vec<Light> {
    const FIRE: i64 = 44;
    const SPELL: i64 = 26;
    let all = things::all(state).into_iter();
    all.filter_map(|(_, thing)| {
        let reach = match thing.what {
            What::Bolt | What::Flame => FIRE,
            What::Fire | What::Frost | What::Spell => SPELL,
            _ => return None,
        };
        let place = thing.dot();
        Some(Light { place, reach })
    })
    .collect()
}

/// Lays a color over the picture. `dark` says how much, up to 255, where no
/// light reaches.
pub fn show(state: &mut GameState, [red, green, blue]: Color, dark: i64, lights: &[Light]) {
    const SIZE: (i64, i64) = (512, 320);
    const CORNER: (i64, i64) = (-128, -48);
    /// Parts that the way from a light to its edge is counted in.
    const WHOLE: i64 = 256;
    /// Lights flicker: they have so many sizes, each for so many turns.
    const SIZES: i64 = 3;
    const TURNS: i64 = 5;
    if dark == 0 {
        return;
    }
    let (left, top) = state.camera_place();
    let mut shades = vec![dark; (SIZE.0 * SIZE.1) as usize];
    let flicker = stage::turns(state) / TURNS % SIZES;
    for &Light { place, reach } in lights {
        let (x, y) = (place.0 - left - CORNER.0, place.1 - top - CORNER.1);
        let reach = reach + flicker;
        for row in (y - reach).max(0)..(y + reach).min(SIZE.1) {
            for column in (x - reach).max(0)..(x + reach).min(SIZE.0) {
                let far = (column - x).pow(2) + (row - y).pow(2);
                let part = (far * WHOLE / (reach * reach)).min(WHOLE);
                let shade = &mut shades[(row * SIZE.0 + column) as usize];
                // Light adds up where two meet.
                *shade = *shade * part * part / (WHOLE * WHOLE);
            }
        }
    }
    let dots = shades.into_iter();
    let dots = dots.map(|shade| [red, green, blue, shade as u8]);
    state.place_artwork(Placed {
        image: Arc::new(Image::new(SIZE.0 as usize, dots.collect())),
        origin: Origin::Screen,
        x: CORNER.0,
        y: CORNER.1,
        depth: Depth::Characters,
    });
}
