//! The complete legacy game as an oracle. Requires `zelda3_assets.dat`.

use z3_game::assets::RuntimeAssets;
use z3_game::integration::{NativeGameServices, run_integrated_core_frame_observed};
use z3_game::messaging::MessagingAssets;
use z3_game::runtime::{NativeRuntime, StateRecorder};

use crate::lockstep::{Checkpoints, Oracle};

/// The production legacy runtime, observed at every phase boundary.
pub struct IntegratedOracle<'a> {
    native: Box<NativeRuntime>,
    services: NativeGameServices<'a>,
    assets: &'a RuntimeAssets<'a>,
    messaging: &'a MessagingAssets<'a>,
    /// Whether the last frame came from a replay tape.
    pub replaying: bool,
}

impl<'a> IntegratedOracle<'a> {
    /// A freshly powered-on game.
    #[must_use]
    pub fn new(assets: &'a RuntimeAssets<'a>, messaging: &'a MessagingAssets<'a>) -> Self {
        Self {
            native: Box::new(NativeRuntime::new()),
            services: NativeGameServices::new(assets),
            assets,
            messaging,
            replaying: false,
        }
    }

    /// A game positioned at the start of a recording (`saves/ref/*.sav`),
    /// replaying its inputs and patches.
    pub fn from_recording(
        assets: &'a RuntimeAssets<'a>,
        messaging: &'a MessagingAssets<'a>,
        recording: &[u8],
    ) -> Result<Self, String> {
        let (recorder, snapshot) = StateRecorder::decode_state_file(recording, true)
            .map_err(|error| format!("invalid recording: {error:?}"))?;
        let mut oracle = Self::new(assets, messaging);
        if snapshot.is_empty() {
            oracle.native.reset(false);
        } else {
            oracle
                .native
                .load_snes_state(&snapshot)
                .map_err(|error| format!("invalid recording snapshot: {error:?}"))?;
        }
        oracle.native.ppu.extra_left_right = 0;
        oracle.native.recorder = recorder;
        oracle.replaying = true;
        Ok(oracle)
    }
}

impl Oracle for IntegratedOracle<'_> {
    fn run_frame(&mut self, input: u16, checkpoints: &mut Checkpoints) -> Result<(), String> {
        self.replaying = run_integrated_core_frame_observed(
            &mut self.native,
            input,
            self.assets.nmi_assets(),
            self.assets.bytes(0),
            self.assets,
            self.messaging,
            &mut self.services,
            |_| None,
            checkpoints,
        )
        .map_err(|error| format!("{error:?}"))?;
        checkpoints.replayed = self.replaying;
        Ok(())
    }
}
