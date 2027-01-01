//! Colors that fade, flash and turn.

use super::*;

impl<A: GfxAssets, H: LoadGfxHooks> GraphicsCpu<'_, A, H> {
    pub fn apply_palette_filter_bounce(&mut self) {
        let countdown = self.memory.look().countdown;
        let table_offset = usize::from(countdown >= 0x10);
        let mask = 0x8000u16 >> (countdown & 15);
        let lighten = self.memory.look().direction != 0;
        let delta = if lighten { 1u16 } else { u16::MAX };
        let mut j = 0usize;
        loop {
            let a = self.memory.colors().goal[j];
            let mut c = self.memory.colors().shown[j];
            if PALETTE_FILTERING_BITS[table_offset + usize::from((a & 0x1f) * 2)] & mask == 0 {
                c = c.wrapping_add(delta);
            }
            if PALETTE_FILTERING_BITS[table_offset + usize::from((a & 0x3e0) >> 4)] & mask == 0 {
                c = c.wrapping_add(delta << 5);
            }
            if PALETTE_FILTERING_BITS[table_offset + usize::from((a & 0x7c00) >> 9)] & mask == 0 {
                c = c.wrapping_add(delta << 10);
            }
            self.memory.colors_mut().shown[j] = c;
            j += 1;
            j = match j {
                1 => 0x20,
                0xd8 => 0xe0,
                _ => j,
            };
            if j == 0xf0 {
                break;
            }
        }
        at::count(&mut self.memory.display_mut().colors_changed);
        let target = u16::from(self.memory.look().target);
        let reached = if !lighten {
            let next = countdown.wrapping_add(1);
            self.memory.look_mut().countdown = next;
            next == target
        } else {
            self.memory.look_mut().countdown = countdown.wrapping_sub(1);
            countdown == target
        };
        if !reached {
            return;
        }
        self.memory.look_mut().direction ^= 2;
        self.memory.look_mut().countdown = 0;
        at::count(&mut self.memory.scene_mut().substep);
    }

    pub fn palette_filter_range(&mut self, from: usize, to: usize) {
        let countdown = self.memory.look().countdown;
        let table_offset = usize::from(countdown >= 0x10);
        let mask = 0x8000u16 >> (countdown & 15);
        let delta = if self.memory.look().direction != 0 {
            1u16
        } else {
            u16::MAX
        };
        for j in from..to {
            let a = self.memory.colors().goal[j];
            let mut c = self.memory.colors().shown[j];
            if PALETTE_FILTERING_BITS[table_offset + usize::from((a & 0x1f) * 2)] & mask == 0 {
                c = c.wrapping_add(delta);
            }
            if PALETTE_FILTERING_BITS[table_offset + usize::from((a & 0x3e0) >> 4)] & mask == 0 {
                c = c.wrapping_add(delta << 5);
            }
            if PALETTE_FILTERING_BITS[table_offset + usize::from((a & 0x7c00) >> 9)] & mask == 0 {
                c = c.wrapping_add(delta << 10);
            }
            self.memory.colors_mut().shown[j] = c;
        }
    }

    pub fn palette_filter_incr_countdown(&mut self) {
        let next = self.memory.look().countdown.wrapping_add(1);
        self.memory.look_mut().countdown = next;
        if next == 0x1f {
            self.memory.look_mut().countdown = 0;
            let mode = self.memory.look().direction ^ 2;
            self.memory.look_mut().direction = mode;
            // A slip of the original: both speeds are counted up as if one number.
            if mode != 0 {
                let hero = self.memory.hero_mut();
                let (speed, carry) = hero.speed_y.cast_unsigned().overflowing_add(1);
                hero.speed_y = speed.cast_signed();
                hero.speed_x = hero.speed_x.wrapping_add(i8::from(carry));
            }
        }
        at::count(&mut self.memory.display_mut().colors_changed);
    }

    pub fn palette_filter_restore_additive(&mut self, from: usize, to: usize) {
        for i in from / 2..to / 2 {
            let c = self.memory.colors().shown[i];
            let d = self.memory.colors().goal[i];
            let mut out = c;
            if c & 0x1f != d & 0x1f {
                out = out.wrapping_add(1);
            }
            if c & 0x3e0 != d & 0x3e0 {
                out = out.wrapping_add(0x20);
            }
            if c & 0x7c00 != d & 0x7c00 {
                out = out.wrapping_add(0x400);
            }
            self.memory.colors_mut().shown[i] = out;
        }
    }

    pub fn palette_filter_restore_subtractive(&mut self, from: usize, to: usize) {
        for i in from / 2..to / 2 {
            let c = self.memory.colors().shown[i];
            let d = self.memory.colors().goal[i];
            let mut out = c;
            if c & 0x1f != d & 0x1f {
                out = out.wrapping_sub(1);
            }
            if c & 0x3e0 != d & 0x3e0 {
                out = out.wrapping_sub(0x20);
            }
            if c & 0x7c00 != d & 0x7c00 {
                out = out.wrapping_sub(0x400);
            }
            self.memory.colors_mut().shown[i] = out;
        }
    }

    pub fn reset_hud_palettes_4_and_5(&mut self) {
        for i in 16..24 {
            self.memory.colors_mut().shown[i] = 0;
        }
        self.memory.look_mut().countdown = 0;
        self.memory.look_mut().direction = 2;
        at::count(&mut self.memory.display_mut().colors_changed);
    }

    pub fn palette_filter_history(&mut self) {
        self.palette_filter_range(0x10, 0x18);
        self.palette_filter_incr_countdown();
    }

    pub fn palette_filter_wish_ponds(&mut self) {
        self.memory.display_mut().blend_layers = 2;
        self.memory.display_mut().blend_mode = 0x30;
        self.palette_filter_wish_ponds_inner();
    }

    pub fn palette_filter_wish_ponds_inner(&mut self) {
        for i in 0xd0..0xd8 {
            self.memory.colors_mut().shown[i] = 0;
        }
        self.memory.look_mut().countdown = 0;
        self.memory.look_mut().direction = 2;
        at::count(&mut self.memory.display_mut().colors_changed);
    }

    pub fn palette_filter_restore_sp5f(&mut self) {
        for i in 208..216 {
            self.memory.colors_mut().shown[i] = self.memory.colors().goal[i];
        }
        self.memory.display_mut().blend_layers = 0;
        self.memory.display_mut().blend_mode = 32;
        at::count(&mut self.memory.display_mut().colors_changed);
    }

    pub fn palette_filter_sp5f(&mut self) {
        for _ in 0..2 {
            self.palette_filter_range(208, 216);
            self.palette_filter_incr_countdown();
            if self.memory.look().countdown == 0 {
                break;
            }
        }
    }

    pub fn palette_fade_intro_one_step(&mut self) {
        self.palette_filter_restore_additive(0x100, 0x1a0);
        self.palette_filter_restore_additive(0xc0, 0x100);
        at::put_low(
            self.memory.look().countdown.to_le_bytes()[0].wrapping_sub(1),
            &mut self.memory.look_mut().countdown,
        );
        at::count(&mut self.memory.display_mut().colors_changed);
    }

    pub fn palette_fade_intro_2(&mut self) {
        self.palette_filter_restore_additive(0x40, 0xc0);
        self.palette_filter_restore_additive(0x40, 0xc0);
        at::put_low(
            self.memory.look().countdown.to_le_bytes()[0].wrapping_sub(1),
            &mut self.memory.look_mut().countdown,
        );
        at::count(&mut self.memory.display_mut().colors_changed);
    }

    pub fn palette_filter_initialize_white_filter(&mut self) {
        for i in 0..256 {
            self.memory.colors_mut().goal[i] = 0x7fff;
        }
        self.memory.colors_mut().shown[32] = self.memory.colors().shown[0];
        self.memory.look_mut().countdown = 0;
        self.memory.look_mut().direction = 2;
        if self
            .memory
            .quest()
            .white_fade_clears_backdrop(self.memory.area().number)
        {
            for i in [0, 32] {
                self.memory.colors_mut().goal[i] = 0;
                self.memory.colors_mut().shown[i] = 0;
            }
        }
        self.memory.set_u8(at::DUNG_STAIRS_TABLE_1 + 0x3, 8); // mirror_vars.ctr
        self.memory.set_u8(at::DUNG_STAIRS_TABLE_1 + 0x2, 0); // mirror_vars.ctr2
    }

    pub fn mirror_warp_run_animation_submodules(&mut self) {
        let counter = self
            .memory
            .get_u8(at::DUNG_STAIRS_TABLE_1 + 0x3)
            .wrapping_sub(1);
        self.memory.set_u8(at::DUNG_STAIRS_TABLE_1 + 0x3, counter);
        if counter != 0 {
            self.animate_mirror_warp();
            return;
        }
        self.memory.set_u8(at::DUNG_STAIRS_TABLE_1 + 0x3, 2);
        self.palette_filter_blinding_white();
    }

    pub fn palette_filter_blinding_white(&mut self) {
        if self.memory.look().direction == 0xff {
            return;
        }
        if self.memory.look().direction == 2 {
            self.palette_filter_restore_additive(0x40, 0x1b0);
            self.palette_filter_restore_additive(0x1c0, 0x1e0);
        } else {
            self.palette_filter_restore_subtractive(0x40, 0x1b0);
            self.palette_filter_restore_subtractive(0x1c0, 0x1e0);
        }
        self.palette_filter_start_blinding_white();
    }

    pub fn palette_filter_start_blinding_white(&mut self) {
        self.memory.colors_mut().shown[0] = self.memory.colors().shown[32];
        let next = self.memory.look().countdown.wrapping_add(1);
        self.memory.look_mut().countdown = next;
        if self.memory.look().direction == 0 {
            if next == 66 {
                self.memory.look_mut().direction = 0xff;
                self.memory.set_u8(at::DUNG_STAIRS_TABLE_1 + 0x3, 32);
            }
        } else if next == 31 {
            self.memory.look_mut().direction ^= 2;
            if self.memory.scene().module != 21 {
                return;
            }
            self.hooks.reset_text_pictures();
            self.memory.display_mut().raster_effects = 0;
            self.memory.display_mut().lines.0.fill(0x778);
            self.memory.display_mut().raster_effects = 0xc0;
        }
        at::count(&mut self.memory.display_mut().colors_changed);
    }

    pub fn palette_filter_restore_bg_subtractive_strict(&mut self) {
        if self.memory.look().direction == 255 {
            return;
        }
        self.palette_filter_restore_subtractive(0x40, 0x100);
        let next = self.memory.look().countdown.wrapping_add(1);
        self.memory.look_mut().countdown = next;
        if next == 0x20 {
            self.memory.look_mut().direction = 255;
            self.memory.set_u16(at::BLEND_LAYERS, 0);
        }
        at::count(&mut self.memory.display_mut().colors_changed);
    }

    pub fn palette_filter_restore_bg_additive_strict(&mut self) {
        self.palette_filter_restore_additive(0x40, 0x100);
        self.memory.look_mut().countdown = self.memory.look().countdown.wrapping_add(1);
        at::count(&mut self.memory.display_mut().colors_changed);
    }

    pub fn filter_majorly_whiten_color(&self, color: u16) -> u16 {
        let features = self.memory.settings().features;
        let amount = if features & 65_536 != 0 { 3 } else { 14 };
        let red = (usize::from(color & 0x1f) + amount).min(0x1f) as u16;
        let green = (usize::from(color & 0x3e0) + (amount << 5)).min(0x3e0) as u16;
        let blue = (usize::from(color & 0x7c00) + (amount << 10)).min(0x7c00) as u16;
        red | green | blue
    }

    pub fn filter_majorly_whiten_bg(&mut self) {
        for i in 32..128 {
            let color = self.filter_majorly_whiten_color(self.memory.colors().goal[i]);
            self.memory.colors_mut().shown[i] = color;
        }
        let backdrop = if self.memory.colors().goal[0] != 0 {
            self.memory.colors().shown[32]
        } else {
            0
        };
        self.memory.colors_mut().shown[0] = backdrop;
    }

    pub fn dungeon_handle_translucency_and_palette(&mut self) {
        if self.memory.look().is_swapped != 0 {
            self.palette_revert_translucency_swap();
        }
        self.memory.display_mut().blend_control = 2;
        self.memory.display_mut().blend_mode = 0xb3;
        let mut torch = self.memory.room().lit_torches;
        if self.memory.room().is_dark == 0 {
            let property = self.memory.room().back_layer;
            let mut color_math = match property {
                7 => 0x32,
                4 => 0x62,
                _ => 0x20,
            };
            if property == 2 {
                self.palette_assert_translucency_swap();
                let palettes = self
                    .memory
                    .quest()
                    .apparition_palettes(self.memory.room().number);
                if !palettes.is_empty() {
                    self.memory.look_mut().apparitions = [0; 6];
                    for palette in palettes {
                        self.load_asset_arbitrary(
                            ASSET_PAL_SPR_AUX1,
                            palette.source * 7,
                            palette.destination,
                            6,
                        );
                    }
                    at::count(&mut self.memory.display_mut().colors_changed);
                }
                color_math = 0x70;
            }
            self.memory.display_mut().blend_mode = color_math;
            torch = 3;
        }
        self.memory.look_mut().tint_change = LIT_TORCHES_COLOR_PLUS[usize::from(torch)];
        self.memory.look_mut().countdown = 31;
        self.memory.look_mut().target = 0;
        self.memory.look_mut().direction = 2;
        self.memory.look_mut().palette_target = 0;
        self.palette_load_dungeon_set();
        self.palette_load_sp0l();
        self.palette_load_sp5l();
        self.palette_load_sp6l();
        at::count(&mut self.memory.scene_mut().substep);
    }

    pub fn handle_screen_flash(&mut self) {
        let count = self.memory.look().flashes;
        if count == 0 || self.memory.scene().step != 0 {
            return;
        }
        self.memory.look_mut().flashes = count - 1;
        if count == 1 {
            self.palette_restore_bg_and_hud();
            return;
        }
        if count & 1 != 0 {
            self.filter_majorly_whiten_bg();
        } else {
            self.palette_restore_bg_from_flash();
        }
        at::count(&mut self.memory.display_mut().colors_changed);
    }

    pub fn palette_filter_whirlpool_blue(&mut self) {
        if self.memory.scene().frame & 1 != 0 {
            for i in 0x20..0x100 {
                let mut color = self.memory.colors().shown[i];
                if color & 0x7c00 != 0x7c00 {
                    color = color.wrapping_add(0x400);
                }
                self.memory.colors_mut().shown[i] = color;
            }
            self.memory.colors_mut().shown[0] = self.memory.colors().shown[32];
            let countdown = self.memory.look().countdown;
            if countdown & 1 == 0 {
                self.memory.display_mut().mosaic_level =
                    self.memory.display().mosaic_level.wrapping_add(16);
            }
            self.memory.look_mut().countdown = countdown.wrapping_add(1);
            if countdown.wrapping_add(1) == 31 {
                self.memory.look_mut().countdown = 0;
                at::count(&mut self.memory.scene_mut().substep);
                self.memory.display_mut().mosaic_level = 0xf0;
            }
        }
        self.memory.display_mut().layer_mode = 9;
        self.memory.display_mut().mosaic = self.memory.display().mosaic_level | 3;
        at::count(&mut self.memory.display_mut().colors_changed);
    }

    pub fn palette_filter_isolate_whirlpool_blue(&mut self) {
        for i in 0x20..0x100 {
            let mut color = self.memory.colors().shown[i];
            if color & 0x3e0 != 0 {
                color = color.wrapping_sub(0x20);
            }
            if color & 0x1f != 0 {
                color = color.wrapping_sub(1);
            }
            self.memory.colors_mut().shown[i] = color;
        }
        self.memory.colors_mut().shown[0] = self.memory.colors().shown[32];
        let countdown = self.memory.look().countdown.wrapping_add(1);
        self.memory.look_mut().countdown = countdown;
        if countdown == 31 {
            self.memory.look_mut().countdown = 0;
            at::count(&mut self.memory.scene_mut().substep);
            self.memory.display_mut().mosaic_level = 0xf0;
        }
        self.memory.display_mut().layer_mode = 9;
        self.memory.display_mut().mosaic = self.memory.display().mosaic_level | 3;
        at::count(&mut self.memory.display_mut().colors_changed);
    }

    pub fn palette_filter_whirlpool_restore_blue(&mut self) {
        if self.memory.scene().frame & 1 != 0 {
            for i in 0x20..0x100 {
                let target = self.memory.colors().goal[i] & 0x7c00;
                let mut color = self.memory.colors().shown[i];
                if color & 0x7c00 != target {
                    color = color.wrapping_sub(0x400);
                }
                self.memory.colors_mut().shown[i] = color;
            }
            self.memory.colors_mut().shown[0] = self.memory.colors().shown[32];
            let countdown = self.memory.look().countdown;
            if countdown & 1 == 0 {
                self.memory.display_mut().mosaic_level =
                    self.memory.display().mosaic_level.wrapping_sub(16);
            }
            self.memory.look_mut().countdown = countdown.wrapping_add(1);
            if countdown.wrapping_add(1) == 31 {
                self.memory.look_mut().countdown = 0;
                at::count(&mut self.memory.scene_mut().substep);
                self.memory.display_mut().mosaic_level = 0;
            }
        }
        self.memory.display_mut().layer_mode = 9;
        self.memory.display_mut().mosaic = self.memory.display().mosaic_level | 3;
        at::count(&mut self.memory.display_mut().colors_changed);
    }

    pub fn palette_filter_whirlpool_restore_red_green(&mut self) {
        for i in 0x20..0x100 {
            let target = self.memory.colors().goal[i];
            let mut color = self.memory.colors().shown[i];
            if color & 0x3e0 != target & 0x3e0 {
                color = color.wrapping_add(0x20);
            }
            if color & 0x1f != target & 0x1f {
                color = color.wrapping_add(1);
            }
            self.memory.colors_mut().shown[i] = color;
        }
        self.memory.colors_mut().shown[0] = self.memory.colors().shown[32];
        let countdown = self.memory.look().countdown.wrapping_add(1);
        self.memory.look_mut().countdown = countdown;
        if countdown == 31 {
            self.memory.look_mut().countdown = 0;
            at::count(&mut self.memory.scene_mut().substep);
        }
        at::count(&mut self.memory.display_mut().colors_changed);
    }
}
