//! Plays by itself: finds a way over the land and presses the buttons for it.
//! The tests play whole quests with it, and the program can show them.

use std::collections::{HashMap, VecDeque};

use z3_engine::game_state::GameState;
use z3_engine::overworld::land::{Ground, TILE_SIZE, TilePlace, WidePlace};

use crate::art::scatter;
use crate::natives::track;
use crate::stage::{MESSAGE_MODULE, hero_tile, standing_on, tile_of};

pub const B: u16 = 0x1;
pub const UP: u16 = 0x10;
pub const DOWN: u16 = 0x20;
pub const LEFT: u16 = 0x40;
pub const RIGHT: u16 = 0x80;
pub const A: u16 = 0x100;
pub const Y: u16 = 0x2;
pub const X: u16 = 0x200;
pub const L: u16 = 0x400;

/// Down, up, right and left.
pub const WAYS: [(i64, i64); 4] = [(0, 1), (0, -1), (1, 0), (-1, 0)];

/// Waits for the land to appear, and presses the buttons that close a message.
#[must_use]
pub fn read_on(state: &GameState, turn: u64) -> Option<u16> {
    /// The button is down for so many turns, and then up.
    const DOWN_FOR: u64 = 8;
    if state.current_land().is_none() {
        // The first game of the first screen, if there is one.
        return Some(if turn % (DOWN_FOR * 2) == DOWN_FOR {
            A
        } else {
            0
        });
    }
    let reading = state.scene().module == MESSAGE_MODULE;
    reading.then_some(if turn & DOWN_FOR != 0 { A } else { 0 })
}

/// The buttons to hold on the way to a tile. Bushes on the way are cut.
#[must_use]
pub fn walk_to(state: &GameState, goal: TilePlace, turn: u64) -> u16 {
    let here = hero_tile(state);
    let way = way_to(state, here, goal);
    let next = way.first().copied().unwrap_or(goal);
    if state.hero().in_deep_water != 0 {
        return swim(state, &way, turn);
    }
    step_to(state, next, turn)
}

/// The buttons to hold on the way to a tile next to the hero's, or to the
/// middle of their own.
#[must_use]
pub fn step_to(state: &GameState, next: TilePlace, turn: u64) -> u16 {
    let here = hero_tile(state);
    let bush = |place| {
        let look = state.land_look(place);
        look.is_some_and(|look| look.ground == Ground::Bush)
    };
    let (x, y) = state.hero_place();
    let wanted = standing_on(next);
    let toward = |from: i64, to: i64, less: u16, more: u16| match to - from {
        ..=-2 => less,
        2.. => more,
        _ => 0,
    };
    let across = toward(x, wanted.0, LEFT, RIGHT);
    let down = toward(y, wanted.1, UP, DOWN);
    // First to the middle of the way, then along it.
    let along = if next.0 == here.0 {
        if across == 0 { down } else { across }
    } else if down == 0 {
        across
    } else {
        down
    };
    /// From one blow at a bush to the next.
    const AGAIN: u64 = 24;
    let swing = bush(next) && turn % AGAIN < 2;
    along | if swing { B } else { 0 }
}

/// The buttons for someone who only looks around: on in one direction for a
/// while, then in another.
#[must_use]
pub fn roam(state: &GameState, turn: u64) -> u16 {
    const WHILE: u64 = 600;
    const FAR: i64 = 9;
    /// Turns in one direction when there is no way.
    const STRUGGLE: u64 = 40;
    /// A row of chances that nothing else uses.
    const ROAMING: i64 = 5;
    let here = hero_tile(state);
    let chance = scatter((turn / WHILE) as i64, ROAMING);
    // Ways around what is in front of them are found from the far side.
    let (across, down) = WAYS[chance as usize % WAYS.len()];
    let ahead = (1..=FAR)
        .rev()
        .map(|far| (here.0 + across * far, here.1 + down * far));
    let goal = ahead
        .into_iter()
        .find(|&place| is_open(state, place) && can_reach(state, place));
    match goal {
        Some(goal) => walk_to(state, goal, turn),
        None => {
            let buttons = [DOWN, UP, RIGHT, LEFT];
            buttons[(turn / STRUGGLE) as usize % buttons.len()]
        }
    }
}

/// The buttons to hold on a way of any length: to where the goal is closest
/// that can be seen to have a way, and then on from there.
#[must_use]
pub fn travel(state: &GameState, goal: TilePlace, turn: u64) -> u16 {
    /// So many tiles to each side are looked at.
    const SEEN: i64 = 44;
    let here = hero_tile(state);
    let away = |place: TilePlace| (place.0 - goal.0).pow(2) + (place.1 - goal.1).pow(2);
    let around = |place: i64| place - SEEN..place + SEEN + 1;
    let occupied = state.occupied_tiles([around(here.0), around(here.1)]);
    let mut before = HashMap::from([(here, here)]);
    let mut waiting = VecDeque::from([here]);
    let mut best = here;
    while let Some(place) = waiting.pop_front() {
        if away(place) < away(best) {
            best = place;
        }
        for (across, down) in WAYS {
            let next = (place.0 + across, place.1 + down);
            let is_seen = (next.0 - here.0).abs().max((next.1 - here.1).abs()) <= SEEN;
            if is_seen
                && !before.contains_key(&next)
                && !occupied.contains(&next)
                && is_open(state, next)
            {
                before.insert(next, place);
                waiting.push_back(next);
            }
        }
    }
    walk_to(state, best, turn)
}

/// Whether there is a way to a tile.
#[must_use]
pub fn can_reach(state: &GameState, goal: TilePlace) -> bool {
    let here = hero_tile(state);
    here == goal || !way_to(state, here, goal).is_empty()
}

/// Swimmers glide on, so they aim at a place farther ahead.
fn swim(state: &GameState, way: &[TilePlace], turn: u64) -> u16 {
    /// So many steps ahead. Now and then they aim at the next one, in case a
    /// slanted bank holds them.
    const AHEAD: usize = 3;
    const NOW: u64 = 40;
    const AND_THEN: u64 = 128;
    /// So close is there, as they cannot stop.
    const CLOSE: i64 = 6;
    const BEFORE: i64 = -CLOSE;
    let ahead = if turn % AND_THEN < NOW { 1 } else { AHEAD };
    let Some(&next) = way.get(..way.len().min(ahead)).and_then(<[_]>::last) else {
        return 0;
    };
    let (x, y) = state.hero_place();
    let wanted = standing_on(next);
    let toward = |from: i64, to: i64, less: u16, more: u16| match to - from {
        ..=BEFORE => less,
        CLOSE.. => more,
        _ => 0,
    };
    toward(x, wanted.0, LEFT, RIGHT) | toward(y, wanted.1, UP, DOWN)
}

/// Goes after someone and strikes when they are near.
#[must_use]
pub fn fight(state: &GameState, (x, y): WidePlace, turn: u64) -> u16 {
    /// From here on they look only at each other.
    const NEAR: i64 = 44;
    const HALF: i64 = TILE_SIZE / 2;
    let (own_x, own_y) = state.hero_place();
    let (across, down) = (x - own_x, y - (own_y + HALF));
    if across.abs().max(down.abs()) > NEAR {
        return walk_to(state, tile_of((x + HALF, y + HALF)), turn);
    }
    const BESIDE: i64 = 9;
    const REACH: i64 = 34;
    /// From one blow to the next.
    const AGAIN: u64 = 14;
    const FACES: [u16; 4] = [UP, DOWN, LEFT, RIGHT];
    let level = across.abs() > down.abs();
    let toward = |distance: i64, less: u16, more: u16| if distance < 0 { less } else { more };
    let (sideways, upright) = (toward(across, LEFT, RIGHT), toward(down, UP, DOWN));
    let (along, aside, (far, beside)) = if level {
        (sideways, upright, (across.abs(), down.abs()))
    } else {
        (upright, sideways, (down.abs(), across.abs()))
    };
    let faced = FACES[usize::from(state.hero().facing >> 1) % FACES.len()];
    if far > REACH {
        along
    } else if beside > BESIDE && far > TILE_SIZE {
        aside
    } else if faced != along {
        along
    } else if turn % AGAIN < 2 {
        B
    } else {
        0
    }
}

/// Whether the hero can go over a tile on foot, or cut what grows there.
#[must_use]
pub fn is_open(state: &GameState, place: TilePlace) -> bool {
    state.land_look(place).is_some_and(|look| {
        !matches!(
            look.ground,
            Ground::Wall | Ground::Pit | Ground::Stone | Ground::HeavyStone | Ground::Peg
        ) && !track::is_track(look.ground)
    })
}

/// The next steps of the shortest way, or none if there is no way.
fn way_to(state: &GameState, from: TilePlace, goal: TilePlace) -> Vec<TilePlace> {
    const STEPS: usize = 4;
    const FAR: i64 = 60;
    let around = |place: i64| place - FAR..place + FAR + 1;
    let occupied = state.occupied_tiles([around(from.0), around(from.1)]);
    let mut before = HashMap::from([(goal, goal)]);
    let mut waiting = VecDeque::from([goal]);
    // From the goal back to here, so that the last step is the first.
    while let Some(place) = waiting.pop_front() {
        if place == from {
            let steps = std::iter::successors(Some(before[&place]), |place| Some(before[place]));
            return steps.take(STEPS).collect();
        }
        for (across, down) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
            let next = (place.0 + across, place.1 + down);
            if (next.0 - from.0).abs().max((next.1 - from.1).abs()) > FAR
                || before.contains_key(&next)
                || next != from && occupied.contains(&next)
            {
                continue;
            }
            if is_open(state, next) || next == from {
                before.insert(next, place);
                waiting.push_back(next);
            }
        }
    }
    Vec::new()
}

/// Every tile that the hero can come to, and the one before it.
#[derive(Debug)]
pub struct Ways {
    /// Where the hero is.
    pub from: TilePlace,
    size: (i64, i64),
    before: Vec<Option<(TilePlace, i64)>>,
}

impl Ways {
    /// `cost` says how long a step onto a tile takes, if it is possible.
    #[must_use]
    pub fn new(
        state: &GameState,
        size: (i64, i64),
        cost: impl Fn(TilePlace) -> Option<i64>,
    ) -> Self {
        let from = hero_tile(state);
        let mut ways = Self {
            from,
            size,
            before: vec![None; (size.0 * size.1) as usize],
        };
        let Some(start) = ways.cell(from) else {
            return ways;
        };
        ways.before[start] = Some((from, 0));
        let mut steps = vec![None; ways.before.len()];
        for place in state.occupied_tiles([0..size.0, 0..size.1]) {
            if let Some(cell) = ways.cell(place) {
                steps[cell] = Some(None);
            }
        }
        // Ways over what has to be opened first are longer.
        let mut waiting = VecDeque::from([from]);
        while let Some(place) = waiting.pop_front() {
            let far = ways.far(place).expect("it was found before");
            for (across, down) in WAYS {
                let next = (place.0 + across, place.1 + down);
                let Some(cell) = ways.cell(next) else {
                    continue;
                };
                let step = *steps[cell].get_or_insert_with(|| cost(next));
                let Some(step) = step else {
                    continue;
                };
                let far = far + step;
                if ways.before[cell].is_none_or(|(_, known)| far < known) {
                    ways.before[cell] = Some((place, far));
                    waiting.push_back(next);
                }
            }
        }
        ways
    }
    fn cell(&self, (column, row): TilePlace) -> Option<usize> {
        let inside = (0..self.size.0).contains(&column) && (0..self.size.1).contains(&row);
        inside.then_some((row * self.size.0 + column) as usize)
    }
    /// How long the way to a tile is, if there is one.
    #[must_use]
    pub fn far(&self, goal: TilePlace) -> Option<i64> {
        self.before[self.cell(goal)?].map(|(_, far)| far)
    }
    /// The first tile on the way to another.
    #[must_use]
    pub fn first_step(&self, goal: TilePlace) -> TilePlace {
        let mut place = goal;
        while let Some((before, _)) = self.cell(place).and_then(|cell| self.before[cell]) {
            if before == self.from {
                break;
            }
            place = before;
        }
        place
    }
}
