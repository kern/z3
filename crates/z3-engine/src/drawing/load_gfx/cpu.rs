//! memory graphics scripts and callbacks; this context cannot borrow canvas.

mod filters;
mod palettes;
mod pictures;
mod windows;

use super::*;
use crate::drawing::picture_store::PACK;
use crate::fields::{self as at, Field};
use crate::game_state::GameState;

/// CPU-side graphics work, including callbacks that can re-enter gameplay.
pub struct GraphicsCpu<'a, A: GfxAssets, H: LoadGfxHooks> {
    pub memory: &'a mut GameState,
    pub assets: &'a A,
    pub hooks: &'a mut H,
}

impl<A: GfxAssets, H: LoadGfxHooks> GraphicsCpu<'_, A, H> {
    pub fn read8(&self, address: Field) -> u8 {
        self.memory.get_u8(address)
    }

    pub fn write8(&mut self, address: Field, value: u8) {
        self.memory.set_u8(address, value);
    }

    pub fn read16(&self, address: Field) -> u16 {
        self.memory.get_u16(address)
    }

    pub fn write16(&mut self, address: Field, value: u16) {
        self.memory.set_u16(address, value);
    }

    pub fn increment8(&mut self, address: Field) {
        self.memory
            .set_u8(address, self.memory.get_u8(address).wrapping_add(1));
    }

    fn asset_words(&self, asset: usize, offset: usize, count: usize) -> Vec<u16> {
        self.assets.raw(asset)[offset * 2..(offset + count) * 2]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|x| u16::from_le_bytes([x[0], x[1]]))
            .collect()
    }

    pub fn original_divide(dividend: u16, divisor: u8) -> u16 {
        if divisor == 0 {
            0xffff
        } else {
            dividend / u16::from(divisor)
        }
    }

    pub fn enable_force_blank(&mut self) {
        self.memory.display_mut().brightness = 0x80;
        self.memory.display_mut().raster_effects = 0;
    }
}
