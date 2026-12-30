//! Songs and sounds beyond the original's 255 of each kind.
//!
//! A quest numbers its own recordings as it likes and asks for them with
//! [`GameState::cue`]. A machine without them, like the original console,
//! leaves them out.

use crate::game_state::GameState;

/// Loudness on the left and the right, in percent.
pub type Sides = [u16; 2];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Cue {
    /// Starts a sound beside all others.
    Play { sound: u64, sides: Sides },
    /// Ends every playing of a sound.
    Stop { sound: u64 },
    /// Changes to a song, or to silence.
    Song(Option<u64>),
}

impl GameState {
    pub fn cue(&mut self, cue: Cue) {
        self.cues.push(cue);
    }

    /// What was asked for in this turn.
    #[must_use]
    pub fn cues(&self) -> &[Cue] {
        &self.cues
    }
}
