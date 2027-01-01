//! A whole synthesizer: requests, sequencer and instruments.

use crate::requests::Requests;
use crate::spc_player::{SpcPlayer, UploadError};

/// The four things that can be asked for at once.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Line {
    Song = 0,
    Ambient = 1,
    EffectsA = 2,
    EffectsB = 3,
}

/// Plays a game's songs and effects from their notes.
#[derive(Clone, Debug, Default)]
pub struct Synth {
    pub player: SpcPlayer,
    pub requests: Requests,
}

impl Synth {
    #[must_use]
    pub fn new() -> Self {
        let mut synth = Self::default();
        synth.player.initialize();
        synth
    }

    /// Takes songs, effects or instruments, over those that are there.
    ///
    /// # Errors
    /// Fails if the data is cut off. What came before the cut is taken.
    pub fn load(&mut self, songs: &[u8]) -> Result<(), UploadError> {
        self.player.upload(songs)
    }

    pub fn ask(&mut self, line: Line, number: u8) {
        self.requests.write(line as usize, number);
    }

    /// The turn is over: what was asked for until now belongs together.
    pub fn end_turn(&mut self) {
        self.requests.push();
    }

    /// What the line plays now, or 0.
    #[must_use]
    pub const fn heard(&self, line: Line) -> u8 {
        self.player.port_to_snes[line as usize]
    }

    /// Plays the next sixtieth of a second, in as many moments as asked for.
    pub fn play(&mut self, output: &mut [i16], moments: usize, channels: usize) {
        self.requests.pop_into(&mut self.player.input_ports);
        self.player.generate_samples();
        self.player.dsp.get_samples(output, moments, channels);
    }
}
