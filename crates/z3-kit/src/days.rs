//! Day and night on an endless land: it gets dark, others come out, and the
//! hero can sleep in a bed until the morning.

use z3_engine::game_state::GameState;
use z3_engine::overworld::land::{Inhabitant, WidePlace};

use crate::adventure::Adventure;
use crate::art::Color;
use crate::darkness::{self, Light};
use crate::stage::{self, facts};
use crate::wilds::Wilds;

/// How the days of a quest go. All times are in turns.
#[derive(Debug)]
pub struct Days {
    /// From one morning to the next.
    pub length: i64,
    /// When it begins to get dark, when it is night, and when it begins to get
    /// light again. It is light at the end of the day.
    pub dusk: i64,
    pub night: i64,
    pub dawn: i64,
    /// The color of the night, and how much of it there is, up to 255.
    pub color: Color,
    pub dark: i64,
    /// How far the hero sees then, in dots.
    pub sight: i64,
    /// The places in the cast of those who only come at night, and not near a
    /// light.
    pub prowlers: &'static [u8],
    /// The messages for a bed by day, and for the morning after.
    pub rests: u16,
    pub wakes: u16,
}

/// The picture is black for so many turns after the hero lies down, and then
/// gets bright for as many.
const ASLEEP: i64 = 40;

impl Days {
    /// Turns since the morning.
    #[must_use]
    pub fn time(&self, state: &GameState) -> i64 {
        (stage::turns(state) + state.number(facts::SLEPT)).rem_euclid(self.length)
    }

    /// The number of the day, from 1 on.
    #[must_use]
    pub fn day(&self, state: &GameState) -> i64 {
        (stage::turns(state) + state.number(facts::SLEPT)) / self.length + 1
    }

    #[must_use]
    pub fn is_night(&self, state: &GameState) -> bool {
        (self.night..self.dawn).contains(&self.time(state))
    }

    /// How dark it is.
    fn darkness(&self, state: &GameState) -> i64 {
        let part = |since: i64, from: i64, to: i64| self.dark * (since - from) / (to - from);
        match self.time(state) {
            time if time < self.dusk => 0,
            time if time < self.night => part(time, self.dusk, self.night),
            time if time < self.dawn => self.dark,
            time => self.dark - part(time, self.dawn, self.length),
        }
    }

    /// Whether someone would be out now.
    #[must_use]
    pub fn is_about(&self, state: &GameState, wilds: &Wilds, one: &Inhabitant) -> bool {
        !self.prowlers.contains(&one.kind)
            || self.is_night(state) && !wilds.is_lit(state, stage::tile_of(one.place))
    }

    /// Whether someone has to go, as the night is over.
    #[must_use]
    pub fn leaves(&self, state: &GameState, kind: u8) -> bool {
        self.prowlers.contains(&kind) && !self.is_night(state)
    }

    /// Lets the hero use a bed. They wake up beside it from then on.
    pub fn run(&self, state: &mut GameState, wilds: &Wilds) {
        let bed = stage::tile_ahead(state).filter(|ahead| wilds.is_bed(state, *ahead));
        let Some(bed) = bed.filter(|_| stage::presses(state, stage::TALK)) else {
            return;
        };
        let here = stage::hero_tile(state);
        let places = facts::BED.into_iter().zip([bed.0, bed.1, here.0, here.1]);
        for (fact, value) in places {
            state.set_number(fact, value);
        }
        state.set_flag(facts::HAS_BED, true);
        let is_late = self.time(state) >= self.dusk;
        if is_late {
            let left = self.length - self.time(state);
            state.add_number(facts::SLEPT, left);
            state.set_number(facts::LAY_DOWN, stage::turns(state).max(1));
            stage::heal(state, i64::MAX / 2);
        }
        state.set_flag(facts::SAVE, true);
        Adventure::say_next(state, if is_late { self.wakes } else { self.rests });
    }

    /// Shows how dark it is, and the lights.
    pub fn show(&self, state: &mut GameState, wilds: &Wilds) {
        const BLACK: Color = [0, 0, 0];
        let down = state.number(facts::LAY_DOWN);
        let since = stage::turns(state) - down;
        if down != 0 && (0..ASLEEP * 2).contains(&since) {
            let whole = i64::from(u8::MAX);
            let dark = whole * (ASLEEP * 2 - since) / ASLEEP;
            darkness::show(state, BLACK, dark.min(whole), &[]);
            return;
        }
        let dark = self.darkness(state);
        if dark == 0 {
            return;
        }
        let mut lights = darkness::glows(state);
        lights.push(Light {
            place: stage::middle(state),
            reach: self.sight,
        });
        lights.extend(wilds.lights(state));
        darkness::show(state, self.color, dark, &lights);
    }
}

/// Where the hero wakes up after fainting, if they have a bed that is still
/// there.
#[must_use]
pub fn bedside(state: &GameState, wilds: &Wilds) -> Option<WidePlace> {
    let [column, row, own_column, own_row] = facts::BED.map(|fact| state.number(fact));
    let has_bed = state.flag(facts::HAS_BED) && wilds.is_bed(state, (column, row));
    has_bed.then(|| stage::standing_on((own_column, own_row)))
}
