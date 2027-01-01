//! Lines of the picture: spotlights, water and zaps.

use super::*;

impl<A: GfxAssets, H: LoadGfxHooks> GraphicsCpu<'_, A, H> {
    pub fn iris_spotlight_calculate_circle_value(&self, radius: u8) -> u16 {
        let spotlight_radius = self.memory.window().radius as u8;
        let index = (Self::original_divide(u16::from(radius) << 8, spotlight_radius) >> 1) as u8;
        let curve = SPOTLIGHT_CIRCLE[usize::from(index)];
        let scaled = ((u16::from(curve) * u16::from(spotlight_radius)) >> 8) as u8;
        let spread = 2 * u16::from(scaled);
        if curve == 0 {
            return 0xff;
        }
        let center = self.memory.window().x;
        let left = center.wrapping_sub(spread);
        let left = if (left as i16) < 0 { 0 } else { left.min(255) };
        let right = center.wrapping_add(spread).min(255);
        let value = left | right << 8;
        if value == 0xffff { 0xff } else { value }
    }

    pub fn iris_spotlight_reset_table(&mut self) {
        self.memory.display_mut().lines.0.fill(0xff00);
    }

    pub fn iris_spotlight_close(&mut self) {
        self.spotlight_internal(0x7e, 0);
    }

    pub fn spotlight_open(&mut self) {
        self.spotlight_internal(0, 2);
    }

    pub fn spotlight_internal(&mut self, radius: u8, mode: u8) {
        self.memory.window_mut().radius = u16::from(radius);
        self.memory.window_mut().phase = u16::from(mode);
        self.hooks.reset_text_pictures();
        self.hooks.use_iris();
        self.memory.display_mut().scenery_window = 0x33;
        self.memory.display_mut().text_window = 3;
        self.memory.display_mut().sprite_window = 0x33;
        self.memory.display_mut().windowed_visible_layers = self.memory.display().visible_layers;
        self.memory.display_mut().windowed_blend_layers = self.memory.display().blend_layers;
        if self.memory.scene().indoors == 0 {
            self.set_backdrop_color_black();
        }
        self.iris_spotlight_configure_table();
        self.memory.display_mut().raster_effects = 0x80;
        self.memory.display_mut().brightness = 0xf;
    }

    pub fn iris_spotlight_configure_table(&mut self) {
        let center_y = self
            .memory
            .hero()
            .y
            .wrapping_sub(self.memory.camera().back_y)
            .wrapping_add(12);
        let radius = self.memory.window().radius;
        self.memory.window_mut().top = center_y.wrapping_sub(radius);
        self.memory.window_mut().bottom = center_y.wrapping_add(radius);
        self.memory.window_mut().x = self
            .memory
            .hero()
            .x
            .wrapping_sub(self.memory.camera().back_x)
            .wrapping_add(8);
        self.memory.window_mut().row = radius;
        let mut lower = center_y.wrapping_mul(2);
        if lower < 224 {
            lower = 224;
        }
        let mut upper = center_y.wrapping_mul(2).wrapping_sub(lower);
        loop {
            let mut value = 0xff;
            if lower < self.memory.window().bottom {
                let r = self.memory.window().row.to_le_bytes()[0];
                if self.memory.window().row != 0 {
                    self.memory.window_mut().row = self.memory.window().row.wrapping_sub(1);
                }
                value = self.iris_spotlight_calculate_circle_value(r);
            }
            self.memory.display_mut().set_line(upper, value);
            self.memory.display_mut().set_line(lower, value);
            if upper == center_y {
                break;
            }
            upper = upper.wrapping_add(1);
            lower = lower.wrapping_sub(1);
        }
        let display = self.memory.display_mut();
        display.lines.0[224..].fill(0);
        display
            .lines_before
            .0
            .copy_from_slice(&display.lines.0[..224]);
        let mode = usize::from(self.memory.window().phase.to_le_bytes()[0] >> 1);
        self.memory.window_mut().radius = self
            .memory
            .window()
            .radius
            .wrapping_add_signed(i16::from(SPOTLIGHT_DELTA_SIZE[mode]));
        if self.memory.window().radius != u16::from(SPOTLIGHT_GOAL[mode]) {
            return;
        }
        if self.memory.window().phase == 0 {
            self.memory.display_mut().brightness = 0x80;
        } else {
            self.iris_spotlight_reset_table();
        }
        self.memory.scene_mut().substep = 0;
        self.memory.scene_mut().step = 0;
        if matches!(self.memory.scene().module, 7 | 16) {
            if self.memory.scene().indoors == 0 {
                self.memory.sounds_mut().ambient = self.memory.outdoors().music
                    [usize::from(self.memory.area().number.to_le_bytes()[0])]
                    >> 4;
            }
            if self.memory.sounds().next_song != 0xff {
                self.memory.sounds_mut().song = self.memory.sounds().next_song;
            }
        }
        self.memory.scene_mut().module = self.memory.scene().interrupted;
        if self.memory.scene().module == 6 {
            self.hooks.sprite_reset_all(self.memory);
        }
    }

    pub fn adjust_water_raster_window(&mut self) {
        let center = self
            .memory
            .window()
            .pool_y
            .wrapping_sub(self.memory.camera().back_y);
        self.memory.window_mut().top = center.wrapping_sub(self.memory.window().pool_half_height);
        self.memory.window_mut().bottom =
            center.wrapping_add(self.memory.window().pool_half_height);
        self.adjust_water_raster_window_x(center);
    }

    pub fn adjust_water_raster_window_x(&mut self, center_y: u16) {
        let center_x = self
            .memory
            .window()
            .pool_x
            .wrapping_sub(self.memory.camera().back_x);
        self.memory.window_mut().x = center_x;
        let spread = self.memory.window().pool_half_width.saturating_sub(1);
        let left = center_x.wrapping_sub(spread).min(255);
        let right = center_x.wrapping_add(spread).min(255);
        let window = left | right << 8;
        let mut lower = center_y.wrapping_mul(2);
        if lower < 0xe0 {
            lower = 0xe0;
        }
        let mut upper = center_y.wrapping_mul(2).wrapping_sub(lower);
        loop {
            if upper as i16 >= 0 {
                let value =
                    if self.memory.window().top as i16 >= 0 && upper < self.memory.window().top {
                        0xff
                    } else {
                        window
                    };
                let value = if value == 0xffff { 0xff } else { value };
                self.memory.display_mut().set_line(upper, value);
            }
            let value = if lower >= self.memory.window().bottom {
                0xff
            } else {
                if lower >= 225 && self.memory.window().flood_rows != 0 {
                    self.memory.window_mut().flood_rows = self.memory.window().flood_rows - 1;
                }
                window
            };
            let value = if value == 0xffff { 0xff } else { value };
            self.memory.display_mut().set_line(lower, value);
            let done = center_y == upper;
            lower = lower.wrapping_sub(1);
            upper = upper.wrapping_add(1);
            if done {
                break;
            }
        }
    }

    /// The pool can reach below the last line. The original then changes the
    /// colors kept for the return, which follow.
    pub(super) fn set_line_or_beyond(&mut self, line: usize, value: u16) {
        match self.memory.display_mut().lines.get_mut(line) {
            Some(place) => *place = value,
            None => {
                let beyond = at::RASTER_LINES.unbounded() + line * 2;
                self.memory.set_u16(beyond, value);
            }
        }
    }

    pub fn flood_dam_prep_flood_raster(&mut self) {
        self.memory.window_mut().top = self
            .memory
            .window()
            .pool_y
            .wrapping_sub(self.memory.camera().back_y);
        let center_x = self
            .memory
            .window()
            .pool_x
            .wrapping_sub(self.memory.camera().back_x);
        self.memory.window_mut().x = center_x;
        let radius = self.memory.window().pool_half_width ^ 1;
        let mut line = 0usize;
        let upper = usize::from(self.memory.window().bottom);
        loop {
            self.set_line_or_beyond(line, 0xff00);
            line += 1;
            if line == upper {
                break;
            }
        }
        let spread = radius.wrapping_add(1);
        let window =
            center_x.wrapping_add(spread) << 8 | u16::from(center_x.wrapping_sub(spread) as u8);
        let end = self
            .memory
            .window()
            .bottom
            .wrapping_add(self.memory.window().pool_half_height)
            ^ 1;
        loop {
            if line >= usize::from(end) {
                self.set_line_or_beyond(line, 0xff);
            } else {
                let mut mapped = (line as u16).wrapping_mul(2);
                while mapped >= 480 {
                    mapped = mapped.wrapping_mul(2);
                }
                let window = if window == 0xffff { 0xff } else { window };
                self.memory.display_mut().set_line(mapped >> 1, window);
            }
            line += 1;
            if line >= 225 {
                break;
            }
        }
    }

    pub fn link_zap_handle_mosaic(&mut self) {
        let mut level = self.memory.display().mosaic_level;
        if self.memory.display().mosaic_falls == 0 {
            level = level.wrapping_add(0x10);
            if level == 0xc0 {
                self.memory.display_mut().mosaic_falls = 1;
            }
        } else {
            level = level.wrapping_sub(0x10);
            if level == 0 {
                self.memory.display_mut().mosaic_falls = 0;
            }
        }
        self.memory.display_mut().mosaic_level = level;
        self.memory.display_mut().mosaic = level >> 1 | 3;
        self.memory.display_mut().layer_mode = 9;
    }

    pub fn player_set_custom_mosaic_level(&mut self, value: u8) {
        self.memory.display_mut().mosaic_falls = 0;
        self.memory.display_mut().mosaic_level = value;
        self.memory.display_mut().mosaic = value >> 1 | 3;
        self.memory.display_mut().layer_mode = 9;
    }
}
