//! The sound chip, which is the mixer of `z3-synth`.

pub use z3_synth::dsp::*;
pub use z3_synth::dsp_layout::*;

use crate::saveload::{SaveLoad, SaveLoadError};

impl From<WrongLength> for SaveLoadError {
    fn from(WrongLength { expected, actual }: WrongLength) -> Self {
        Self::WrongBlockSize { expected, actual }
    }
}

/// Saves the mixer or takes back what was saved.
///
/// # Errors
/// Fails if the saved state is cut off.
pub fn saveload(dsp: &mut Dsp, io: &mut impl SaveLoad) -> Result<(), SaveLoadError> {
    let mut block = [0; DSP_SAVE_BLOCK_LEN];
    if !io.is_loading() {
        dsp.write_save_block(&mut block)?;
    }
    io.transfer(&mut block)?;
    if io.is_loading() {
        dsp.read_save_block(&block)?;
    }
    Ok(())
}
