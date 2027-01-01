//! Potions, prayers and the other screens in front of the game.

use super::*;

impl<R: MessagingRuntime> Messaging<'_, '_, '_, '_, R> {
    /// `SaveGameFile`: copy the live 0x500-byte save block to both save file banks
    /// and reproduce the game's subtractive checksum.
    pub fn save_game_file(&mut self) {
        let slot = u16::from_le_bytes([self.save_file[0x1ffe], self.save_file[0x1fff]]);
        let offset = usize::from((slot >> 1).wrapping_sub(1)) * 0x500;
        let block = self.game.memory().save_block();
        self.save_file[offset..offset + 0x500].copy_from_slice(&block);
        self.save_file[offset + 0xf00..offset + 0x1400].copy_from_slice(&block);
        let mut checksum = 0x5a5au16;
        for word in block[..0x4fe].as_chunks::<2>().0.iter() {
            checksum = checksum.wrapping_sub(u16::from_le_bytes([word[0], word[1]]));
        }
        self.game.history_mut().checksum = checksum;
        let bytes = checksum.to_le_bytes();
        self.save_file[offset + 0x4fe..offset + 0x500].copy_from_slice(&bytes);
        self.save_file[offset + 0x13fe..offset + 0x1400].copy_from_slice(&bytes);
        let block = self.save_file[offset..offset + 0x500].to_vec();
        self.game.bytes_mut().keep_save(&block, self.save_file);
    }

    pub fn copy_save_to_memory(&mut self, offset: usize) {
        self.game.maps_mut().forget_portal();
        self.game
            .bytes_mut()
            .load_saved_game(&self.save_file[offset..offset + 0x500]);
        self.game.motion_mut().tiles_delay = 7;
        self.game.motion_mut().trinket_delay = 7;
        self.game.motion_mut().tiles_offset = 0;
        self.game.motion_mut().trinket_step = 0;
        self.game.status_mut().target = 0x6040;
        self.game.status_mut().prepare_empty_menu();
        if self.runtime.misc_bugfixes_enabled() {
            self.game.display_mut().mosaic_level = 0;
        }
        self.game.status_mut().mark = 0x80;
        self.game.scene_mut().module = 5;
        self.game.scene_mut().step = 0;
        at::put_low(0, &mut self.game.area_mut().entrance);
        self.game.display_mut().hold_updates = 0;
        self.game.look_mut().hud_colors = 0;
    }

    pub fn red_potion(&mut self) {
        if self.runtime.hud_refill_health(self.game) {
            self.finish_potion()
        }
    }
    pub fn green_potion(&mut self) {
        if self.runtime.hud_refill_magic(self.game) {
            self.finish_potion()
        }
    }
    pub fn blue_potion(&mut self) {
        if self.runtime.hud_refill_health(self.game) {
            self.game.scene_mut().step = 8
        }
        if self.runtime.hud_refill_magic(self.game) {
            self.game.scene_mut().step = 4
        }
    }
    pub(super) fn finish_potion(&mut self) {
        self.game.hero_mut().tool_buttons &= !0x40;
        self.game.display_mut().hud_changed = self.game.display().hud_changed.wrapping_add(1);
        self.game.scene_mut().step = 0;
        self.game.scene_mut().module = self.game.scene().interrupted;
    }

    pub fn run_submodule(&mut self) {
        match self.game.scene().step {
            1 => self.runtime.run_hud_module(self.game),
            2 => self.render_text(),
            3 => self.dungeon_map(),
            4 => self.red_potion(),
            5 => self.module0e_05_prayer(),
            7 => self.overworld_map(),
            8 => self.green_potion(),
            9 => self.blue_potion(),
            10 => self.flute_menu(),
            11 => self.module0e_0b_save_menu(),
            _ => {}
        }
    }
    pub fn module_messaging_6(&self) {
        panic!("Module_Messaging_6 is an unreachable C assertion")
    }
    pub fn module0e_interface(&mut self) {
        let indoors = self.game.scene().indoors != 0;
        let submodule = self.game.scene().step;
        let map_state = self.game.area().load_step;
        let skip_world = if indoors {
            submodule == 3 && map_state != 0 && map_state != 7
        } else {
            matches!(submodule, 7 | 10) && map_state != 0
        };
        self.runtime.interface_gameplay_step(self.game, !skip_world);
        self.run_interface();
        let x = self.game.camera().shake_x;
        let y = self.game.camera().shake_y;
        self.game.camera_mut().shown_back_x = self.game.camera().back_x.wrapping_add(x);
        self.game.camera_mut().shown_back_y = self.game.camera().back_y.wrapping_add(y);
        self.game.camera_mut().shown_front_x = self.game.camera().front_x.wrapping_add(x);
        self.game.camera_mut().shown_front_y = self.game.camera().front_y.wrapping_add(y);
    }
    pub fn module_messaging_0(&self) {
        panic!("Module_Messaging_0 is an unreachable C assertion")
    }
    pub fn run_interface(&mut self) {
        self.run_submodule();
    }
    pub fn module0e_05_prayer(&mut self) {
        match self.game.scene().substep {
            0 => self
                .runtime
                .reset_transition_props_and_advance_reset_interface(self.game),
            1 => self.runtime.apply_palette_filter_bounce(self.game),
            2 => {
                self.prayer_initialize_iris_raster();
                at::put_low(
                    self.game.look().target.wrapping_sub(1),
                    &mut self.game.look_mut().countdown,
                );
                self.game.look_mut().target = 0;
                at::put_low(2, &mut self.game.look_mut().direction);
            }
            3 => {
                self.runtime.apply_palette_filter_bounce(self.game);
                self.prayer_build_iris_raster_table();
            }
            4 => self.prayer_build_iris_raster_table(),
            _ => {}
        }
    }
    pub fn module0e_04_red_potion(&mut self) {
        self.red_potion();
    }
    pub fn module0e_08_green_potion(&mut self) {
        self.green_potion();
    }
    pub fn module0e_09_blue_potion(&mut self) {
        self.blue_potion();
    }
    pub fn module0e_0b_save_menu(&mut self) {
        self.render_text();
        self.game.display_mut().hud_changed = 0;
        self.game.display_mut().hold_updates = 0;
        let ss = self.game.scene().substep;
        if ss < 3 {
            self.game.scene_mut().substep = ss + 1;
        } else {
            self.game.display_mut().pending_map_stripes = 0;
        }
        if self.game.scene().step == 0 {
            self.game.scene_mut().substep = 0;
            self.game.display_mut().pending_map_stripes = 1;
            if self.game.dialogue().choice != 0 {
                self.game.sounds_mut().ambient = 15;
                self.game.scene_mut().module = 23;
                self.game.scene_mut().step = 1;
                self.game.movables_mut().held = [0; 2];
            } else {
                self.game.dialogue_mut().choice = self.game.dialogue().choice_before;
            }
        }
    }
    pub fn module1b_spawn_select(&mut self) {
        self.render_text();
        if self.game.scene().step == 0 {
            self.game.display_mut().pending_map_stripes = 0;
            self.game.scene_mut().substep = 0;
            self.runtime.display_select_menu(self.game);
        }
    }
    pub fn clean_up_and_prep_prayer_raster(&mut self) {
        self.runtime.prayer_setup_raster(self.game);
        self.game.display_mut().scenery_window = 0x33;
        self.game.display_mut().text_window = 3;
        self.game.display_mut().sprite_window = 0x33;
        self.game.display_mut().windowed_visible_layers = self.game.display().visible_layers;
        self.game.display_mut().windowed_blend_layers = self.game.get_u8(at::VISIBLE_LAYERS + 1);
        self.game.display_mut().raster_effects = 0x80;
        self.game.display_mut().lines.0.fill(0);
    }
    pub fn prayer_initialize_iris_raster(&mut self) {
        self.clean_up_and_prep_prayer_raster();
        self.game.window_mut().radius = 0x26;
        at::put_low(0, &mut self.game.window_mut().phase);
        self.prayer_build_iris_raster_table();
        self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
    }
    pub fn prayer_calculate_iris_shape_line(&self) -> (u8, u16) {
        let radius = self.game.window().radius.to_le_bytes()[0];
        if radius == 0 {
            return (0, 0);
        }
        let dy = self.game.window().row.to_le_bytes()[0];
        let q = usize::from((((u16::from(dy) << 8) / u16::from(radius)) >> 1) as u8);
        let expanded = self.game.window().phase.to_le_bytes()[0] != 0;
        let curve = if expanded {
            PRAYING_SCENE_TAB1[q]
        } else {
            PRAYING_SCENE_TAB0[q]
        };
        let width = (u16::from(curve) * u16::from(radius)) >> 8;
        (curve, if expanded { width << 1 } else { width })
    }
    pub fn prayer_build_iris_raster_table(&mut self) {
        let r14 = self
            .game
            .hero()
            .y
            .wrapping_sub(self.game.camera().back_y)
            .wrapping_add(12);
        let radius = self.game.window().radius;
        let mut lower = r14.wrapping_sub(radius);
        let upper = lower.wrapping_add(radius.wrapping_mul(2));
        self.game.window_mut().top = lower;
        self.game.window_mut().bottom = upper;
        self.game.window_mut().x = self
            .game
            .hero()
            .x
            .wrapping_sub(self.game.camera().back_x)
            .wrapping_add(8);
        let mut shape_line = 1u16;
        let mut r4 = if lower as i16 >= 0 { 0 } else { lower };
        loop {
            let mut left = 0x100u16;
            let mut right = 0x100u16;
            let inside = (lower as i16) < 0 || (r4 >= lower && r4 < upper);
            let k = if !inside {
                r4.wrapping_sub(1)
            } else if radius < shape_line {
                shape_line = 1;
                lower = 0;
                self.game.window_mut().top = 0;
                r4 = upper;
                if r4 >= 225 {
                    break;
                }
                r4.wrapping_sub(1)
            } else {
                self.game.window_mut().row = shape_line;
                let (curve, half_width) = self.prayer_calculate_iris_shape_line();
                if curve == 0 {
                    lower = 0;
                    self.game.window_mut().top = 0;
                } else {
                    let center = self.game.window().x;
                    right = center.wrapping_add(half_width);
                    left = center.wrapping_sub(half_width);
                }
                r14.wrapping_sub(shape_line as u8 as u16).wrapping_sub(1)
            };
            let low = if left < 256 {
                left as u8
            } else if left < 512 {
                255
            } else {
                0
            };
            let high = if right < 256 { right as u8 } else { 255 };
            let packed = u16::from(high) << 8 | u16::from(low);
            let packed = if packed == 0xffff { 0xff } else { packed };
            self.game.display_mut().set_line(k, packed);
            if (lower as i16) < 0 || (r4 >= lower && r4 < upper) {
                // C promotes BYTE(spotlight_var4) to int before subtracting 2.
                // At the first line, 1 - 2 is -1, not u8::MAX.
                let mirror = r14
                    .wrapping_add(u16::from(shape_line as u8))
                    .wrapping_sub(2);
                self.game.display_mut().set_line(mirror, packed);
                shape_line = shape_line.wrapping_add(1);
            }
            r4 = r4.wrapping_add(1);
            if r4 as i16 >= 0 && r4 >= 225 {
                break;
            }
        }
        self.game.window_mut().row = shape_line;

        if self.game.scene().substep != 4 {
            return;
        }
        let mut expanding = self.game.window().phase.to_le_bytes()[0];
        if expanding != 1
            && (self.game.buttons().pressed | self.game.buttons().pressed_more) & 0xc0 != 0
        {
            expanding = 1;
            at::put_low(1, &mut self.game.window_mut().phase);
            at::put_low(
                self.game.window().radius.to_le_bytes()[0] >> 1,
                &mut self.game.window_mut().radius,
            );
        }
        if expanding != 0 {
            let next = self.game.window().radius.to_le_bytes()[0].wrapping_add(8);
            at::put_low(next, &mut self.game.window_mut().radius);
            if next >= 0xc0 {
                self.game.cast_mut().switch_was_pulled ^= 1;
                self.game.sounds_mut().song = 0xf3;
                self.game.sounds_mut().ambient = 0;
                self.game.cast_mut().are_paused = 0;
                self.game.hero_mut().tool_step = 0;
                self.game.hero_mut().tool_buttons = 0;
                self.game.hero_mut().carries = 0;
                self.game.hero_mut().keeps_facing &= !1;
                self.game.scene_mut().substep = 0;
                self.game.scene_mut().step = 0;
                self.game.scene_mut().module = self.game.scene().interrupted;
                let display = self.game.display_mut();
                display.windowed_visible_layers = 0;
                display.windowed_blend_layers = 0;
                display.scenery_window = 0;
                display.text_window = 0;
                display.sprite_window = 0;
                self.runtime.iris_spotlight_reset_table(self.game);
                return;
            }
        }
        const DELAYS: [u8; 5] = [22, 22, 22, 64, 1];
        let delay = self.game.hero().swing_delay.wrapping_sub(1);
        self.game.hero_mut().swing_delay = delay;
        if delay & 0x80 != 0 {
            let frame = usize::from(self.game.hero().tool_step.wrapping_add(1));
            if frame != 4 {
                self.game.hero_mut().tool_step = frame as u8;
            }
            self.game.hero_mut().swing_delay = DELAYS[frame];
        }
    }
}
