//! Palette effects used by scripted scenes of the original adventure.

use crate::fields as at;
use crate::load_gfx::*;
use crate::story_state::{Fade, StoryAccess};

pub trait PaletteScenes {
    fn agahnim_warp_shadow_filter(&mut self, index: usize);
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
    fn agahnim_warp_shadow_filter(&mut self, index: usize) {
        self.memory.look_mut().countdown = self.memory.look().apparitions[index];
        self.memory.look_mut().direction = self.memory.look().apparitions[index + 3];
        let start = usize::from(PALETTE_FILTER_APPARITION[index] >> 1);
        for _ in 0..2 {
            self.palette_filter_range(start, start + 8);
            let next = self.memory.look().countdown.wrapping_add(1);
            self.memory.look_mut().countdown = next;
            if next == 0x1f {
                self.memory.look_mut().countdown = 0;
                self.memory.look_mut().direction ^= 2;
                break;
            }
        }
        let look = self.memory.look_mut();
        look.apparitions[index] = look.countdown;
        look.apparitions[index + 3] = look.direction;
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
        if self.memory.story().red_fade.delay == 0 {
            for i in 0x41..0x48 {
                let target = self.memory.colors().goal[i] & 0x1f;
                let value = self.memory.colors().shown[i];
                let component = value & 0x1f;
                let next = if flash {
                    component + u16::from(component != 0x1f)
                } else {
                    component - u16::from(component != target)
                };
                self.memory.colors_mut().shown[i] = value & 0xffe0 | next;
            }
            at::count(&mut self.memory.display_mut().colors_changed);
            let fade = &mut self.memory.story_mut().red_fade;
            at::count(&mut fade.step);
            if fade.step >= 12 {
                *fade = Fade::default();
                return;
            }
            fade.delay = 3;
        }
        at::count_down(&mut self.memory.story_mut().red_fade.delay);
    }

    fn trinexx_flash_shell_palette_blue(&mut self) {
        self.trinexx_blue(true);
    }

    fn trinexx_unflash_shell_palette_blue(&mut self) {
        self.trinexx_blue(false);
    }

    fn trinexx_blue(&mut self, flash: bool) {
        if self.memory.story().blue_fade.delay == 0 {
            for i in 0x41..0x48 {
                let target = self.memory.colors().goal[i] & 0x7c00;
                let value = self.memory.colors().shown[i];
                let component = value & 0x7c00;
                let next = if flash {
                    component + (u16::from(component != 0x7c00) << 10)
                } else {
                    component - (u16::from(component != target) << 10)
                };
                self.memory.colors_mut().shown[i] = value & !0x7c00 | next;
            }
            at::count(&mut self.memory.display_mut().colors_changed);
            let fade = &mut self.memory.story_mut().blue_fade;
            at::count(&mut fade.step);
            if fade.step >= 12 {
                *fade = Fade::default();
                return;
            }
            fade.delay = 3;
        }
        at::count_down(&mut self.memory.story_mut().blue_fade.delay);
    }

    fn palette_filter_crystal(&mut self) {
        self.memory.display_mut().blend_layers = 1;
        self.palette_filter_wish_ponds_inner();
    }

    fn kholdstare_shell_palette_filtering(&mut self) {
        let features = self.memory.settings().features;
        let start = if features & 4096 != 0 { 0x50 } else { 0x40 };
        if self.memory.scene().substep == 0 {
            for i in start..start + 8 {
                self.memory.colors_mut().shown[i] = self.memory.colors().goal[i];
            }
            self.memory.look_mut().countdown = 0;
            self.memory.look_mut().direction = 0;
            at::count(&mut self.memory.display_mut().colors_changed);
            self.memory.scene_mut().substep = 1;
            return;
        }
        for _ in 0..2 {
            self.palette_filter_range(start, start + 8);
            self.palette_filter_incr_countdown();
            if self.memory.look().countdown == 0 {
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
        memory.colors_mut().shown[0x41] = 0x001e;
        let mut gfx = LoadGfx {
            memory: &mut memory,
            canvas: &mut canvas,
            assets: &assets,
            hooks: &mut hooks,
        };
        gfx.cpu().trinexx_flash_shell_palette_red();
        assert_eq!(gfx.cpu().memory.colors().shown[0x41], 0x001f);
        assert_eq!(gfx.cpu().memory.story().red_fade.delay, 2);
        gfx.cpu().trinexx_flash_shell_palette_red();
        assert_eq!(gfx.cpu().memory.colors().shown[0x41], 0x001f);
        assert_eq!(gfx.cpu().memory.story().red_fade.delay, 1);
    }
}
