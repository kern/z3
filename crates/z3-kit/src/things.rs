//! Small things that fly, lie around or only show for a moment. Each is a few
//! of the quest's numbers, so they are saved with everything else. A quest says
//! what they do; this module keeps them and [`looks`](crate::looks) shows them.

use z3_engine::game_state::GameState;
use z3_engine::overworld::land::WidePlace;

/// The numbers from here on are for things.
const FIRST: u64 = 1 << 20;
const NUMBERS: u64 = 6;
const MOST: u64 = 64;
/// Parts of a dot that places and speeds are counted in.
pub const FINE: i64 = 16;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum What {
    // From the hero.
    Bolt,
    Frost,
    Quake,
    Disc,
    // From those who are after the hero.
    Rock,
    Fire,
    Spell,
    Star,
    // To pick up.
    Coin,
    RedCoin,
    Heart,
    Jar,
    BigHeart,
    Shard,
    // Only to see.
    Flame,
    Puff,
    Chill,
    Spark,
}

const ALL: [What; 18] = [
    What::Bolt,
    What::Frost,
    What::Quake,
    What::Disc,
    What::Rock,
    What::Fire,
    What::Spell,
    What::Star,
    What::Coin,
    What::RedCoin,
    What::Heart,
    What::Jar,
    What::BigHeart,
    What::Shard,
    What::Flame,
    What::Puff,
    What::Chill,
    What::Spark,
];

impl What {
    #[must_use]
    pub const fn hurts_hero(self) -> bool {
        matches!(self, Self::Rock | Self::Fire | Self::Spell | Self::Star)
    }
    #[must_use]
    pub const fn is_find(self) -> bool {
        matches!(
            self,
            Self::Coin | Self::RedCoin | Self::Heart | Self::Jar | Self::BigHeart | Self::Shard
        )
    }
    /// How many turns it stays, if not for good.
    #[must_use]
    pub const fn lasts(self) -> Option<i64> {
        const SHOT: i64 = 150;
        const FROST: i64 = 44;
        const QUAKE: i64 = 24;
        const DISC: i64 = 120;
        const FIND: i64 = 720;
        const FLAME: i64 = 28;
        const PUFF: i64 = 20;
        const SPARK: i64 = 14;
        Some(match self {
            Self::Bolt | Self::Rock | Self::Fire | Self::Spell | Self::Star => SHOT,
            Self::Frost => FROST,
            Self::Quake => QUAKE,
            Self::Disc => DISC,
            Self::Coin | Self::RedCoin | Self::Heart | Self::Jar => FIND,
            Self::BigHeart | Self::Shard => return None,
            Self::Flame => FLAME,
            Self::Puff | Self::Chill => PUFF,
            Self::Spark => SPARK,
        })
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Thing {
    pub what: What,
    pub age: i64,
    /// The middle, in parts of a dot.
    pub place: (i64, i64),
    pub speed: (i64, i64),
}

impl Thing {
    #[must_use]
    pub const fn dot(&self) -> WidePlace {
        (self.place.0.div_euclid(FINE), self.place.1.div_euclid(FINE))
    }
    #[must_use]
    pub fn is_near(&self, (x, y): WidePlace, reach: i64) -> bool {
        let own = self.dot();
        (own.0 - x).pow(2) + (own.1 - y).pow(2) < reach * reach
    }
}

#[must_use]
pub fn get(state: &GameState, number: u64) -> Option<Thing> {
    let parts: [i64; NUMBERS as usize] =
        std::array::from_fn(|part| state.number(FIRST + number * NUMBERS + part as u64));
    let [what, age, x, y, across, down] = parts;
    let what = usize::try_from(what).ok()?.checked_sub(1)?;
    Some(Thing {
        what: *ALL.get(what)?,
        age,
        place: (x, y),
        speed: (across, down),
    })
}

/// Changes something or, with none, takes it away.
pub fn set(state: &mut GameState, number: u64, thing: Option<Thing>) {
    let parts = thing.map_or([0; NUMBERS as usize], |thing| {
        let what = ALL.iter().position(|what| *what == thing.what);
        [
            what.expect("a thing of the list") as i64 + 1,
            thing.age,
            thing.place.0,
            thing.place.1,
            thing.speed.0,
            thing.speed.1,
        ]
    });
    for (part, value) in (0..).zip(parts) {
        state.set_number(FIRST + number * NUMBERS + part, value);
    }
}

#[must_use]
pub fn all(state: &GameState) -> Vec<(u64, Thing)> {
    (0..MOST)
        .filter_map(|number| Some((number, get(state, number)?)))
        .collect()
}

pub fn clear(state: &mut GameState) {
    for number in 0..MOST {
        set(state, number, None);
    }
}

/// Adds something with its middle at a dot. The speed is in parts of a dot.
pub fn add(state: &mut GameState, what: What, (x, y): WidePlace, speed: (i64, i64)) {
    let free = (0..MOST).find(|&number| get(state, number).is_none());
    // With no room left, what is only to see makes room.
    let free = free.or_else(|| {
        all(state)
            .into_iter()
            .find(|(_, thing)| !thing.what.is_find())
            .map(|(number, _)| number)
    });
    if let Some(number) = free {
        let thing = Thing {
            what,
            age: 0,
            place: (x * FINE, y * FINE),
            speed,
        };
        set(state, number, Some(thing));
    }
}

/// How far the shock of the hammer has come.
#[must_use]
pub const fn quake_reach(age: i64) -> i64 {
    const FIRST: i64 = 8;
    FIRST + age * 2
}
