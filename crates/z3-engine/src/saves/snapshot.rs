//! A game in the middle of a turn's result, to go on from there later.

use crate::fields::layout::SIZE;
use crate::fields::store::Memory;
use crate::game_state::GameState;

impl GameState {
    /// The game as it is, without the saved ones. None if it has something
    /// that a snapshot does not hold, such as the changes a quest made to a
    /// land of its own.
    #[must_use]
    pub fn snapshot(&self) -> Option<Vec<u8>> {
        let bytes = self.unowned().all(self.owners()).into_vec();
        let mut again = self.clone();
        (again.restore(&bytes) && again == *self).then_some(bytes)
    }

    /// Takes back [`Self::snapshot`]. The saved games stay as they are.
    /// Returns whether it was one.
    pub fn restore(&mut self, bytes: &[u8]) -> bool {
        if bytes.len() != SIZE {
            return false;
        }
        let mut state = Self::adopting(self.active_quest(), Memory::from_all(bytes));
        state.saves = std::mem::take(&mut self.saves);
        state.set_reach(self.reach());
        *self = state;
        true
    }
}
