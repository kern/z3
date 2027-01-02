//! What a quest asks of the hero, and the gates and bridges on the way.
//!
//! A quest lists its [`Goal`]s in the order in which they can be reached. It is
//! won when all are, and [`seeker`](crate::seeker) can play it from the list.

use z3_engine::game_state::GameState;
use z3_engine::overworld::land::{Inhabitant, Land, Tile, TilePlace, WidePlace};

use crate::art::Color;
use crate::cast::Cast;
use crate::sounds;
use crate::stage::{self, facts};
use crate::worlds;

/// So many turns take a second.
const SECOND: u64 = 60;

/// Something to do on the land outdoors.
#[derive(Clone, Copy, Debug)]
pub enum Goal {
    /// Everyone of some must be gone: found, or beaten. With a name, the count
    /// is shown.
    All {
        called: &'static str,
        of: fn(&GameState) -> Vec<Inhabitant>,
    },
    /// The hero must stand beside one of some tiles.
    Reach(fn() -> Vec<TilePlace>),
}

impl Goal {
    /// Those who are not gone yet.
    #[must_use]
    pub fn left(&self, state: &GameState) -> Vec<Inhabitant> {
        match self {
            Self::All { of, .. } => {
                let home = worlds::home(state);
                let mut all = of(state);
                all.retain(|one| !state.is_gone(home, one.number));
                all
            }
            Self::Reach(_) => Vec::new(),
        }
    }

    #[must_use]
    pub fn is_done(&self, state: &GameState) -> bool {
        match self {
            Self::All { .. } => self.left(state).is_empty(),
            Self::Reach(places) => {
                let here = stage::hero_tile(state);
                places()
                    .iter()
                    .any(|place| place.0.abs_diff(here.0) + place.1.abs_diff(here.1) <= 1)
            }
        }
    }
}

/// Everyone on a land whose letter in the cast is one of some.
#[must_use]
pub fn everyone(land: &dyn Land, cast: &Cast, letters: &[u8]) -> Vec<Inhabitant> {
    let mut all = land.inhabitants(land.bounds().expect("a land that ends somewhere"));
    all.retain(|one| {
        cast.get(one.kind)
            .is_some_and(|kind| letters.contains(&kind.letter))
    });
    all
}

/// Shows how many of each are gone.
pub(crate) fn show_counts(state: &mut GameState, goals: &[Goal]) {
    let counted = goals.iter().filter_map(|goal| match goal {
        Goal::All { called, of } if !called.is_empty() => {
            let all = of(state).len();
            Some(format!("{called} {}/{all}", all - goal.left(state).len()))
        }
        _ => None,
    });
    const LEFT: i64 = 8;
    const TOP: i64 = 20;
    const APART: i64 = 10;
    let counted: Vec<_> = counted.collect();
    for (line, text) in (0..).zip(counted) {
        stage::write(state, &text, LEFT, TOP + line * APART, stage::LIGHT);
    }
}

/// A gate that opens for good once its guards are gone, or a switch is
/// pulled.
#[derive(Debug)]
pub struct Gate {
    pub places: Vec<TilePlace>,
    pub closed: Tile,
    pub open: Tile,
    /// The numbers of those who guard it, or of what opens it.
    pub guards: Vec<u64>,
    /// What must be so besides, such as that a switch was pulled.
    pub flag: Option<u64>,
    /// Where the hero wakes up from then on.
    pub camp: Option<WidePlace>,
}

/// A bridge that is there for a while after the hero stepped on a plate.
#[derive(Debug)]
pub struct Bridge {
    /// The quest's clock for it.
    pub clock: u64,
    /// Turns that it stays.
    pub turns: u64,
    pub plates: Vec<TilePlace>,
    /// A plate as it is, and pressed.
    pub plate: [Tile; 2],
    pub places: Vec<TilePlace>,
    pub over: Tile,
}

/// Everything on a land that opens and closes.
#[derive(Debug, Default)]
pub struct Devices {
    pub gates: Vec<Gate>,
    pub bridges: Vec<Bridge>,
}

impl Devices {
    pub(crate) fn run(&self, state: &mut GameState, land: &dyn Land) {
        for gate in &self.gates {
            gate.run(state);
        }
        for bridge in &self.bridges {
            bridge.run(state, land);
        }
    }

    /// Shows how long the next bridge to go is still there.
    pub(crate) fn show_clock(&self, state: &mut GameState) {
        const SOON: u64 = 3 * SECOND;
        const ALARM: Color = [250, 100, 90];
        const TENTH: u64 = SECOND / 10;
        const PLACE: (i64, i64) = (222, 8);
        let clocks = self.bridges.iter().map(|bridge| state.clock(bridge.clock));
        let Some(turns) = clocks.filter(|&turns| turns > 0).min() else {
            return;
        };
        let color = if turns < SOON { ALARM } else { stage::LIGHT };
        let text = format!("{}.{}", turns / SECOND, turns % SECOND / TENTH);
        stage::write(state, &text, PLACE.0, PLACE.1, color);
    }
}

impl Gate {
    fn run(&self, state: &mut GameState) {
        let is_closed = |place: &&TilePlace| state.land_tile(**place) == Some(self.closed);
        if !self.places.iter().any(|place| is_closed(&place))
            || !self.guards.iter().all(|&guard| state.is_gone(0, guard))
            || self.flag.is_some_and(|flag| !state.flag(flag))
        {
            return;
        }
        for &place in &self.places {
            state.set_land_tile(0, place, self.open);
        }
        stage::play(state, sounds::OPENED);
        if let Some(camp) = self.camp {
            state.set_return_place(camp);
        }
        state.set_flag(facts::SAVE, true);
    }
}

impl Bridge {
    /// Whether it is there now. After the quest was won it stays.
    fn is_there(&self, state: &GameState) -> bool {
        state.clock(self.clock) > 0 || state.flag(facts::WON)
    }

    fn run(&self, state: &mut GameState, land: &dyn Land) {
        let here = stage::hero_tile(state);
        let left = state.clock(self.clock);
        if self.plates.contains(&here) {
            if left == 0 {
                stage::play(state, sounds::OPENED);
            }
            state.set_clock(self.clock, self.turns);
        } else if left % SECOND == 1 && left > 1 {
            stage::play(state, sounds::TICK);
        }
        for &place in &self.plates {
            state.set_land_tile(0, place, self.plate[usize::from(here == place)]);
        }
        let is_there = self.is_there(state);
        for &place in &self.places {
            let tile = if is_there {
                self.over
            } else {
                land.tile(place)
            };
            state.set_land_tile(0, place, tile);
        }
    }
}
