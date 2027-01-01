//! Chance that comes out the same each time it starts from the same seed.

#[derive(Clone, Debug)]
pub struct Dice(u64);

impl Dice {
    #[must_use]
    pub const fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn roll(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        mixed ^ (mixed >> 31)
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
