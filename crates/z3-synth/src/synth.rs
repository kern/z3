//! A whole synthesizer: requests, sequencer and instruments.

use crate::dsp_layout::DSP_SAVE_BLOCK_LEN;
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

    /// Everything that decides what is heard from now on.
    #[must_use]
    pub fn snapshot(&self) -> Vec<u8> {
        let mut mixer = [0; DSP_SAVE_BLOCK_LEN];
        let written = self.player.dsp.write_save_block(&mut mixer);
        written.expect("a block of that length");
        let player = &self.player;
        // C's own saved states lack these.
        let mut bytes = vec![player.timer_cycles, player.last_written_edl];
        for lines in [
            player.input_ports,
            player.new_value_from_snes,
            player.last_value_from_snes,
            player.port_to_snes,
        ] {
            bytes.extend(lines);
        }
        bytes.extend(self.requests.to_bytes());
        bytes.extend(mixer);
        bytes.extend(self.player.mapped_ram_snapshot().iter());
        bytes
    }

    /// Takes back [`Self::snapshot`]. None if it is none.
    #[must_use]
    pub fn from_snapshot(bytes: &[u8]) -> Option<Self> {
        let (&[timer, echo_length], bytes) = bytes.split_first_chunk()?;
        let (lines, bytes) = bytes.split_first_chunk::<16>()?;
        let (requests, bytes) = bytes.split_first_chunk()?;
        let (mixer, memory) = bytes.split_at_checked(DSP_SAVE_BLOCK_LEN)?;
        let mut synth = Self::new();
        let player = &mut synth.player;
        *player.ram = memory.try_into().ok()?;
        player.copy_variables_from_ram();
        player.timer_cycles = timer;
        player.last_written_edl = echo_length;
        let [asked, new, last, answers] = *lines.as_chunks().0 else {
            return None;
        };
        player.input_ports = asked;
        player.new_value_from_snes = new;
        player.last_value_from_snes = last;
        player.port_to_snes = answers;
        player.dsp.read_save_block(mixer).ok()?;
        synth.requests = Requests::from_bytes(requests);
        Some(synth)
    }

    /// Plays the next sixtieth of a second, in as many moments as asked for.
    pub fn play(&mut self, output: &mut [i16], moments: usize, channels: usize) {
        self.requests.pop_into(&mut self.player.input_ports);
        self.player.generate_samples();
        self.player.dsp.get_samples(output, moments, channels);
    }
}
