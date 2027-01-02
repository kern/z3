//! Chance that comes out the same each time it starts from the same seed.

use crate::art::scatter;

/// From 0 to 1 with a soft beginning and end.
#[must_use]
pub fn smooth(part: f64) -> f64 {
    // The smallest curve that is level at both ends.
    const SQUARE: f64 = 3.0;
    const CUBE: f64 = 2.0;
    part * part * (SQUARE - CUBE * part)
}

/// A number for each place of a land that goes on forever, in any order.
#[derive(Clone, Copy, Debug, Default)]
pub struct Chance {
    /// How far away another seed looks. The seed 0 looks at the place itself.
    aside: (i64, i64),
}

impl Chance {
    #[must_use]
    pub fn new(seed: u64) -> Self {
        let mut dice = Dice::new(seed);
        let mut far = || {
            if seed == 0 {
                0
            } else {
                dice.roll().cast_signed()
            }
        };
        Self {
            aside: (far(), far()),
        }
    }

    /// A number that nobody can guess.
    #[must_use]
    pub const fn at(self, x: i64, y: i64) -> u64 {
        scatter(x.wrapping_add(self.aside.0), y.wrapping_add(self.aside.1))
    }

    /// Smooth hills and valleys from 0 to 1, as wide as `size` tiles. Each
    /// `layer` has others.
    #[must_use]
    pub fn hills(self, (column, row): (i64, i64), size: i64, layer: i64) -> f64 {
        /// How many heights a hill can have.
        const STEPS: u64 = 1000;
        let corner = |across: i64, down: i64| {
            let (x, y) = (
                column.div_euclid(size) + across,
                row.div_euclid(size) + down,
            );
            (self.at(x + layer, y - layer) % STEPS) as f64 / (STEPS - 1) as f64
        };
        let part = |place: i64| {
            let part = place.rem_euclid(size) as f64 / size as f64;
            smooth(part)
        };
        let (x, y) = (part(column), part(row));
        let above = corner(0, 0) * (1.0 - x) + corner(1, 0) * x;
        let below = corner(0, 1) * (1.0 - x) + corner(1, 1) * x;
        above * (1.0 - y) + below * y
    }
}

/// A number for some bytes, which stays the same from one build to the next.
#[must_use]
pub fn hash(bytes: impl IntoIterator<Item = u8>) -> u64 {
    // FNV-1a, with the numbers that it was published with.
    const FIRST: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x100_0000_01b3;
    let mix = |hash: u64, byte: u8| (hash ^ u64::from(byte)).wrapping_mul(PRIME);
    bytes.into_iter().fold(FIRST, mix)
}

#[derive(Clone, Debug)]
pub struct Dice(u64);

impl Dice {
    #[must_use]
    pub const fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn roll(&mut self) -> u64 {
        // SplitMix64, with the numbers that it was published with.
        const STEP: u64 = 0x9e37_79b9_7f4a_7c15;
        const FIRST: (u32, u64) = (30, 0xbf58_476d_1ce4_e5b9);
        const SECOND: (u32, u64) = (27, 0x94d0_49bb_1331_11eb);
        const LAST: u32 = 31;
        self.0 = self.0.wrapping_add(STEP);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> FIRST.0)).wrapping_mul(FIRST.1);
        mixed = (mixed ^ (mixed >> SECOND.0)).wrapping_mul(SECOND.1);
        mixed ^ (mixed >> LAST)
    }

    /// One of the numbers from `first` to `last`, both included.
    pub fn between(&mut self, first: i64, last: i64) -> i64 {
        debug_assert!(first <= last);
        first + (self.roll() % (last - first + 1) as u64) as i64
    }

    /// Whether something comes true that does so `times` out of `of`.
    pub fn comes_true(&mut self, times: i64, of: i64) -> bool {
        self.between(1, of) <= times
    }

    pub fn pick<'a, T>(&mut self, all: &'a [T]) -> Option<&'a T> {
        let last = all.len().checked_sub(1)?;
        all.get(self.between(0, last as i64) as usize)
    }

    /// One of some things, each as often as its number says.
    pub fn weigh<'a, T>(&mut self, all: &'a [(T, i64)]) -> Option<&'a T> {
        let whole = all.iter().map(|(_, weight)| weight).sum::<i64>();
        if whole == 0 {
            return None;
        }
        let mut left = self.between(1, whole);
        let found = all.iter().find(|(_, weight)| {
            left -= weight;
            left <= 0
        });
        found.map(|(thing, _)| thing)
    }

    pub fn shuffle<T>(&mut self, all: &mut [T]) {
        for last in (1..all.len()).rev() {
            all.swap(last, self.between(0, last as i64) as usize);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Dice;

    #[test]
    fn every_side_comes_up_and_always_in_the_same_order() {
        let throw = || {
            let mut dice = Dice::new(7);
            (0..600).map(|_| dice.between(1, 6)).collect::<Vec<_>>()
        };
        let all = throw();
        assert_eq!(all, throw());
        for side in 1..=6 {
            let times = all.iter().filter(|one| **one == side).count();
            assert!((60..150).contains(&times), "{side}: {times}");
        }
        assert_eq!(Dice::new(1).weigh(&[('a', 0), ('b', 3)]), Some(&'b'));
        assert_eq!(Dice::new(1).pick::<u8>(&[]), None);
    }
}
