//! Palette effects used by scripted scenes of the original adventure.

use crate::fields::{self as at, Field};
use crate::load_gfx::*;

pub trait PaletteScenes {
    fn agahnim_warp_shadow_filter(&mut self, index: usize, settings_addr: Field);
    fn palette_filter_blinding_white_triforce(&mut self);
    fn trinexx_flash_shell_palette_red(&mut self);
    fn trinexx_unflash_shell_palette_red(&mut self);
    fn trinexx_red(&mut self, flash: bool);
    fn trinexx_flash_shell_palette_blue(&mut self);
    fn trinexx_unflash_shell_palette_blue(&mut self);
    fn trinexx_blue(&mut self, flash: bool);
    fn palette_filter_crystal(&mut self);
    fn kholdstare_shell_palette_filtering(&mut self);
}

impl<A: GfxAssets, H: LoadGfxHooks> PaletteScenes for GraphicsCpu<'_, A, H> {
    fn agahnim_warp_shadow_filter(&mut self, index: usize, settings_addr: Field) {
        self.memory.set_u16(
            at::PALETTE_FILTER_COUNTDOWN,
            self.memory.get_u16(settings_addr + index * 2),
        );
        self.memory.set_u16(
            at::DARKENING_OR_LIGHTENING_SCREEN,
            self.memory.get_u16(settings_addr + (index + 3) * 2),
        );
        let start = usize::from(PALETTE_FILTER_APPARITION[index] >> 1);
        for _ in 0..2 {
            self.palette_filter_range(start, start + 8);
            let next = self
                .memory
                .get_u16(at::PALETTE_FILTER_COUNTDOWN)
                .wrapping_add(1);
            self.memory.set_u16(at::PALETTE_FILTER_COUNTDOWN, next);
            if next == 0x1f {
                self.memory.set_u16(at::PALETTE_FILTER_COUNTDOWN, 0);
                self.memory.set_u16(
                    at::DARKENING_OR_LIGHTENING_SCREEN,
                    self.memory.get_u16(at::DARKENING_OR_LIGHTENING_SCREEN) ^ 2,
                );
                break;
            }
        }
        self.memory.set_u16(
            settings_addr + index * 2,
            self.memory.get_u16(at::PALETTE_FILTER_COUNTDOWN),
        );
        self.memory.set_u16(
            settings_addr + (index + 3) * 2,
            self.memory.get_u16(at::DARKENING_OR_LIGHTENING_SCREEN),
        );
        at::count(&mut self.memory.display_mut().colors_changed);
    }

    fn palette_filter_blinding_white_triforce(&mut self) {
        self.palette_filter_restore_additive(0x40, 0x200);
        self.palette_filter_start_blinding_white();
    }

    fn trinexx_flash_shell_palette_red(&mut self) {
        self.trinexx_red(true);
    }

    fn trinexx_unflash_shell_palette_red(&mut self) {
        self.trinexx_red(false);
    }

    fn trinexx_red(&mut self, flash: bool) {
        if self.memory.get_u8(at::WARP_FADE_DELAY_A) == 0 {
            for i in 0x41..0x48 {
                let target = self.palette(at::AUX_PALETTE_BUFFER, i) & 0x1f;
                let value = self.palette(at::MAIN_PALETTE_BUFFER, i);
                let component = value & 0x1f;
                let next = if flash {
                    component + u16::from(component != 0x1f)
                } else {
                    component - u16::from(component != target)
                };
                self.set_palette(at::MAIN_PALETTE_BUFFER, i, value & 0xffe0 | next);
            }
            at::count(&mut self.memory.display_mut().colors_changed);
            let count = self.memory.get_u8(at::WARP_FADE_STEP_A).wrapping_add(1);
            self.memory.set_u8(at::WARP_FADE_STEP_A, count);
            if count >= 12 {
                self.memory.set_u8(at::WARP_FADE_STEP_A, 0);
                self.memory.set_u8(at::WARP_FADE_DELAY_A, 0);
                return;
            }
            self.memory.set_u8(at::WARP_FADE_DELAY_A, 3);
        }
        self.memory.set_u8(
            at::WARP_FADE_DELAY_A,
            self.memory.get_u8(at::WARP_FADE_DELAY_A).wrapping_sub(1),
        );
    }

    fn trinexx_flash_shell_palette_blue(&mut self) {
        self.trinexx_blue(true);
    }

    fn trinexx_unflash_shell_palette_blue(&mut self) {
        self.trinexx_blue(false);
    }

    fn trinexx_blue(&mut self, flash: bool) {
        if self.memory.get_u8(at::WARP_FADE_DELAY_B) == 0 {
            for i in 0x41..0x48 {
                let target = self.palette(at::AUX_PALETTE_BUFFER, i) & 0x7c00;
                let value = self.palette(at::MAIN_PALETTE_BUFFER, i);
                let component = value & 0x7c00;
                let next = if flash {
                    component + (u16::from(component != 0x7c00) << 10)
                } else {
                    component - (u16::from(component != target) << 10)
                };
                self.set_palette(at::MAIN_PALETTE_BUFFER, i, value & !0x7c00 | next);
            }
            at::count(&mut self.memory.display_mut().colors_changed);
            let count = self.memory.get_u8(at::WARP_FADE_STEP_B).wrapping_add(1);
            self.memory.set_u8(at::WARP_FADE_STEP_B, count);
            if count >= 12 {
                self.memory.set_u8(at::WARP_FADE_STEP_B, 0);
                self.memory.set_u8(at::WARP_FADE_DELAY_B, 0);
                return;
            }
            self.memory.set_u8(at::WARP_FADE_DELAY_B, 3);
        }
        self.memory.set_u8(
            at::WARP_FADE_DELAY_B,
            self.memory.get_u8(at::WARP_FADE_DELAY_B).wrapping_sub(1),
        );
    }

    fn palette_filter_crystal(&mut self) {
        self.memory.display_mut().blend_layers = 1;
        self.palette_filter_wish_ponds_inner();
    }

    fn kholdstare_shell_palette_filtering(&mut self) {
        let features = self.memory.get_u32(at::ENHANCED_FEATURES);
        let start = if features & 4096 != 0 { 0x50 } else { 0x40 };
        if self.memory.scene().substep == 0 {
            for i in start..start + 8 {
                self.set_palette(
                    at::MAIN_PALETTE_BUFFER,
                    i,
                    self.palette(at::AUX_PALETTE_BUFFER, i),
                );
            }
            self.memory.set_u16(at::PALETTE_FILTER_COUNTDOWN, 0);
            self.memory.set_u16(at::DARKENING_OR_LIGHTENING_SCREEN, 0);
            at::count(&mut self.memory.display_mut().colors_changed);
            self.memory.scene_mut().substep = 1;
            return;
        }
        for _ in 0..2 {
            self.palette_filter_range(start, start + 8);
            self.palette_filter_incr_countdown();
            if self.memory.get_u16(at::PALETTE_FILTER_COUNTDOWN) == 0 {
                self.memory.display_mut().blend_layers = 0;
                break;
            }
        }
    }
}

pub trait BackdropScenes {
    fn erase_tile_maps_triforce(&mut self);
}

impl<A: GfxAssets, H: LoadGfxHooks> BackdropScenes for LoadGfx<'_, A, H> {
    fn erase_tile_maps_triforce(&mut self) {
        self.erase_tile_maps(0xa9, 0x7f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use z3_mapping::{OriginalImage, OriginalPlace};

    struct NoHooks;
    impl LoadGfxHooks for NoHooks {}

    struct FixtureAssets;
    impl GfxAssets for FixtureAssets {
        fn sprite(&self, _: usize) -> &[u8] {
            &[]
        }
        fn background(&self, _: usize) -> &[u8] {
            &[]
        }
        fn raw(&self, _: usize) -> &[u8] {
            &[]
        }
        fn dialogue_font(&self) -> &[u8] {
            &[]
        }
    }

    #[test]
    fn trinexx_flash_uses_four_frame_cadence_and_saturates_component() {
        let mut memory = crate::new_memory();
        let mut canvas = vec![0u16; 0x8000];
        let assets = FixtureAssets;
        let mut hooks = NoHooks;
        memory.copy_legacy_in(
            (at::MAIN_PALETTE_BUFFER + 0x41 * 2).address(),
            &0x001eu16.to_le_bytes(),
        );
        let mut gfx = LoadGfx {
            memory: &mut memory,
            canvas: &mut canvas,
            assets: &assets,
            hooks: &mut hooks,
        };
        gfx.cpu().trinexx_flash_shell_palette_red();
        assert_eq!(gfx.cpu().palette(at::MAIN_PALETTE_BUFFER, 0x41), 0x001f);
        assert_eq!(gfx.cpu().memory.get_u8(at::WARP_FADE_DELAY_A), 2);
        gfx.cpu().trinexx_flash_shell_palette_red();
        assert_eq!(gfx.cpu().palette(at::MAIN_PALETTE_BUFFER, 0x41), 0x001f);
        assert_eq!(gfx.cpu().memory.get_u8(at::WARP_FADE_DELAY_A), 1);
    }
}
