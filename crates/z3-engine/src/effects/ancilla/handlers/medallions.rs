//! The three spells that shake the whole screen.

use super::*;

impl<R: AncillaRuntime> Ancilla<'_, '_, R> {
    pub fn bombos_spell_control_blasting(&mut self, k: usize) {
        self.control_bombos_blasting(k);
    }

    pub fn bombos_spell_control_fire_columns(&mut self, k: usize) {
        self.control_bombos_fire_columns(k);
    }

    pub fn bombos_spell_finish_fire_columns(&mut self, k: usize) {
        self.finish_bombos_fire_columns(k);
    }

    pub fn ether_spell_handle_lightning_stroke(&mut self, k: usize) {
        self.ether_lightning_stroke(k);
    }

    pub fn ether_spell_handle_orb_pulse(&mut self, k: usize) {
        self.ether_orb_pulse(k);
    }

    pub fn ether_spell_handle_radial_spin(&mut self, k: usize) {
        self.ether_radial_spin(k);
    }

    pub fn quake_spell_control_bolts(&mut self, k: usize) {
        self.quake_control_bolts(k);
    }

    pub fn quake_spell_shake_screen(&mut self, _k: usize) {
        self.quake_shake_screen();
    }

    pub fn quake_spell_spread_bolts(&mut self, k: usize) {
        self.quake_spread_bolts(k);
    }

    pub fn medallion_check_sprite_damage(&mut self, k: usize) {
        let kind = self.kind(k);
        self.game.cast_mut().counter = kind;
        for number in 0..self.game.group_count() {
            let group = self.game.enter_group(number);
            for sprite in (0..16).rev() {
                if self.game.sprite(sprite).state() >= 9
                    && (self.game.sprite(sprite).ignore_projectile()
                        | self.game.sprite(sprite).pause())
                        == 0
                {
                    self.check_damage_to_sprite_aggressive(sprite, kind);
                }
            }
            self.game.leave_group(group);
        }
    }

    pub fn add_ether_spell(&mut self, kind: u8, limit: u8) -> Option<usize> {
        let k = self.add_ancilla(kind, limit)?;
        self.set_item_to_link(k, 0);
        self.set_arr25(k, 0);
        self.set_step(k, 0);
        self.game.hero_mut().casts_spell = 1;
        self.set_aux_timer(k, 2);
        self.set_arr3(k, 3);
        self.set_y_velocity(k, 127);
        self.game.put(|ring: &mut Ring| &mut ring.radius, 40);
        self.game.look_mut().half_slot = 9;
        self.game
            .put(|lightning: &mut Lightning| &mut lightning.time, 0x40);
        let sound = SoundRequest::at_player(self.game, 0x26);
        SoundPort::EffectsB.overwrite(self.game, sound);
        for i in 0..8 {
            self.game
                .put(|ring: &mut Ring| &mut ring.angles[i], (i * 8) as u8);
        }
        let link_y = self.game.hero().y;
        let link_x = self.game.hero().x;
        self.game
            .put(|lightning: &mut Lightning| &mut lightning.y, link_y);
        let top = self.game.camera().back_y.wrapping_sub(16);
        self.game
            .put(|lightning: &mut Lightning| &mut lightning.row, top & 0x00f0);
        self.game
            .put(|lightning: &mut Lightning| &mut lightning.x, link_x);
        self.game
            .put(|ring: &mut Ring| &mut ring.center_x, link_x.wrapping_add(8));
        self.game.put(
            |lightning: &mut Lightning| &mut lightning.end_y,
            link_y.wrapping_sub(16),
        );
        self.game.put(
            |ring: &mut Ring| &mut ring.center_y,
            link_y.wrapping_sub(16).wrapping_add(0x24),
        );
        self.set_xy(k, link_x, top);
        Some(k)
    }

    pub fn add_quake_spell(&mut self, kind: u8, limit: u8) -> Option<usize> {
        let k = self.add_ancilla(kind, limit)?;
        self.set_step(k, 0);
        self.set_item_to_link(k, 0);
        self.game.look_mut().half_slot = 13;
        self.game.sounds_mut().effect_a = 0x35;
        for i in 0..5 {
            self.game
                .put(|earthquake: &mut Earthquake| &mut earthquake.frames[i], 0);
            self.game
                .put(|earthquake: &mut Earthquake| &mut earthquake.delays[i], 1);
        }
        self.game
            .put(|earthquake: &mut Earthquake| &mut earthquake.part, 0);
        self.game.hero_mut().casts_spell = 1;
        self.set_timer(k, 2);
        self.game.put(
            |earthquake: &mut Earthquake| &mut earthquake.y,
            self.game.hero().y.wrapping_add(26),
        );
        self.game.put(
            |earthquake: &mut Earthquake| &mut earthquake.x,
            self.game.hero().x.wrapping_add(8),
        );
        self.game
            .put(|earthquake: &mut Earthquake| &mut earthquake.shift, 3);
        Some(k)
    }

    pub fn radial_projection(angle: u8, radius: u8) -> super::super::AncillaRadialProjection {
        const COSINE: [u8; 64] = [
            255, 254, 251, 244, 236, 225, 212, 197, 181, 162, 142, 120, 97, 74, 49, 25, 0, 25, 49,
            74, 97, 120, 142, 162, 181, 197, 212, 225, 236, 244, 251, 254, 255, 254, 251, 244, 236,
            225, 212, 197, 181, 162, 142, 120, 97, 74, 49, 25, 0, 25, 49, 74, 97, 120, 142, 162,
            181, 197, 212, 225, 236, 244, 251, 254,
        ];
        const SINE: [u8; 64] = [
            0, 25, 49, 74, 97, 120, 142, 162, 181, 197, 212, 225, 236, 244, 251, 254, 255, 254,
            251, 244, 236, 225, 212, 197, 181, 162, 142, 120, 97, 74, 49, 25, 0, 25, 49, 74, 97,
            120, 142, 162, 181, 197, 212, 225, 236, 244, 251, 254, 255, 254, 251, 244, 236, 225,
            212, 197, 181, 162, 142, 120, 97, 74, 49, 25,
        ];
        let i = usize::from(angle);
        let cosine = u16::from(COSINE[i]) * u16::from(radius);
        let sine = u16::from(SINE[i]) * u16::from(radius);
        super::super::AncillaRadialProjection {
            r0: ((cosine >> 8) + ((cosine >> 7) & 1)) as u8,
            r2: u8::from(!(16..48).contains(&i)),
            r4: ((sine >> 8) + ((sine >> 7) & 1)) as u8,
            r6: u8::from(i >= 33),
        }
    }

    pub(super) fn draw_ether_orb(&mut self, k: usize, mut index: usize) {
        const CHAR: [u8; 8] = [0x48, 0x48, 0x4a, 0x4a, 0x4c, 0x4c, 0x4e, 0x4e];
        const FLAGS: [u8; 8] = [0x3c, 0x7c, 0x3c, 0x7c, 0x3c, 0x7c, 0x3c, 0x7c];
        let mut y = self
            .game
            .shared::<Lightning>()
            .y
            .wrapping_sub(1)
            .wrapping_sub(self.game.camera().back_y);
        let mut x = self
            .game
            .shared::<Lightning>()
            .x
            .wrapping_sub(8)
            .wrapping_sub(self.game.camera().back_x);
        let frame = usize::from(self.item_to_link(k)) * 4;
        for i in 0..4 {
            self.set_cel(index, x, y, CHAR[frame + i], FLAGS[frame + i], 2);
            index = self.allocate_cel_from_custom_region(index + 1);
            x = x.wrapping_add(16);
            if i == 1 {
                x = x.wrapping_sub(32);
                y = y.wrapping_add(16);
            }
        }
    }

    pub(super) fn draw_ether_blitz(&mut self, k: usize) {
        const SEGMENT_CHAR: [u8; 4] = [0x40, 0x42, 0x44, 0x46];
        let (x, mut y) = self.prep_cel_coord(k);
        let mut index = self.current_cel_index();
        let frame = usize::from(self.item_to_link(k));
        let mut alternating = 0;
        let mut remaining = self.arr25(k);
        loop {
            self.set_cel(
                index,
                x,
                y,
                SEGMENT_CHAR[frame * 2 + alternating],
                0x3c | (self.game.drawing().priority >> 8) as u8,
                2,
            );
            y = y.wrapping_sub(16);
            index += 1;
            alternating ^= 1;
            if remaining == 0 {
                break;
            }
            remaining -= 1;
        }
        if self.step(k) == 1 {
            self.draw_ether_orb(k, index);
        }
    }

    pub(super) fn draw_ether_blitz_ball(
        &mut self,
        index: usize,
        radial: super::super::AncillaRadialProjection,
        frame: usize,
    ) -> usize {
        const CHAR: [u8; 2] = [0x68, 0x6a];
        let x_offset = if radial.r6 != 0 {
            -i16::from(radial.r4)
        } else {
            i16::from(radial.r4)
        };
        let y_offset = if radial.r2 != 0 {
            -i16::from(radial.r0)
        } else {
            i16::from(radial.r0)
        };
        let x = self
            .game
            .shared::<Ring>()
            .center_x
            .wrapping_add(x_offset as u16)
            .wrapping_sub(8)
            .wrapping_sub(self.game.camera().back_x);
        let y = self
            .game
            .shared::<Ring>()
            .center_y
            .wrapping_add(y_offset as u16)
            .wrapping_sub(8)
            .wrapping_sub(self.game.camera().back_y);
        self.set_cel(index, x, y, CHAR[frame], 0x3c, 2);
        self.allocate_cel_from_custom_region(index + 1)
    }

    pub(super) fn draw_ether_blitz_segment(
        &mut self,
        index: usize,
        radial: super::super::AncillaRadialProjection,
        frame: usize,
        spoke: usize,
    ) -> usize {
        const X: [i8; 16] = [
            -8, -16, -24, -16, -8, 0, 8, -16, -8, -16, -24, -16, -8, 0, 8, 0,
        ];
        const Y: [i8; 16] = [
            8, 0, -8, -16, -24, -16, -8, -16, 8, 0, -8, -16, -24, -16, -8, 0,
        ];
        const CHAR: [u8; 32] = [
            0x40, 0x42, 0x66, 0x64, 0x62, 0x60, 0x64, 0x66, 0x42, 0x40, 0x66, 0x64, 0x60, 0x62,
            0x64, 0x66, 0x68, 0x42, 0x68, 0x64, 0x68, 0x60, 0x68, 0x64, 0x68, 0x40, 0x68, 0x66,
            0x68, 0x62, 0x68, 0x64,
        ];
        const FLAGS: [u8; 32] = [
            0x3c, 0x3c, 0xfc, 0xfc, 0x3c, 0x3c, 0xbc, 0xbc, 0x3c, 0x3c, 0x3c, 0x3c, 0x3c, 0x3c,
            0x7c, 0x7c, 0x3c, 0x7c, 0x3c, 0x3c, 0x3c, 0xbc, 0x3c, 0x7c, 0x3c, 0x7c, 0x3c, 0xfc,
            0x3c, 0xbc, 0x3c, 0xbc,
        ];
        let x_offset = if radial.r6 != 0 {
            -i16::from(radial.r4)
        } else {
            i16::from(radial.r4)
        };
        let y_offset = if radial.r2 != 0 {
            -i16::from(radial.r0)
        } else {
            i16::from(radial.r0)
        };
        let base_x = self
            .game
            .shared::<Ring>()
            .center_x
            .wrapping_add(x_offset as u16)
            .wrapping_sub(self.game.camera().back_x);
        let base_y = self
            .game
            .shared::<Ring>()
            .center_y
            .wrapping_add(y_offset as u16)
            .wrapping_sub(self.game.camera().back_y);
        let t = frame * 8 + spoke;
        self.set_cel(
            index,
            base_x.wrapping_sub(8),
            base_y.wrapping_sub(8),
            CHAR[t * 2],
            FLAGS[t * 2],
            2,
        );
        self.set_cel(
            index + 1,
            base_x.wrapping_add(i16::from(X[t]) as u16),
            base_y.wrapping_add(i16::from(Y[t]) as u16),
            CHAR[t * 2 + 1],
            FLAGS[t * 2 + 1],
            2,
        );
        self.allocate_cel_from_custom_region(index + 2)
    }

    pub(super) fn ether_radial_spin(&mut self, k: usize) {
        if self.step(k) == 4 {
            match self.game.scene().frame & 7 {
                0 => self.game.sounds_mut().effect_b = 0x2a,
                4 => self.game.sounds_mut().effect_b = 0xaa,
                7 => self.game.sounds_mut().effect_b = 0x6a,
                _ => {}
            }
        } else {
            self.set_x_low(k, self.game.shared::<Ring>().radius);
            self.set_x_high(k, 0);
            self.move_x(k);
            self.game
                .put(|ring: &mut Ring| &mut ring.radius, self.x_low(k));
            if self.game.shared::<Ring>().radius == 0x40 {
                self.set_step(k, 4);
            }
        }
        let step = self.step(k);
        let frame = usize::from(self.item_to_link(k));
        let mut index = self.current_cel_index();
        for spoke in (0..8).rev() {
            if step != 2 && step != 5 {
                self.game.put(
                    |ring: &mut Ring| &mut ring.angles[spoke],
                    self.game.shared::<Ring>().angles[spoke].wrapping_add(1) & 0x3f,
                );
            }
            let radial = Self::radial_projection(
                self.game.shared::<Ring>().angles[spoke],
                self.game.shared::<Ring>().radius,
            );
            index = if step != 2 {
                self.draw_ether_blitz_ball(index, radial, frame)
            } else {
                self.draw_ether_blitz_segment(index, radial, frame, spoke)
            };
        }
        if self.game.shared::<Ring>().radius < 0xf0
            && (0..8).any(|i| cel::read(self.game, self.current_cel_index() + i).y != 0xf0)
        {
            return;
        }
        self.clear(k);
        self.game.look_mut().half_slot = 1;
        self.game.hero_mut().medallion_runs = 0;
        self.game.hero_mut().spell_frame = 0;
        self.game.hero_mut().spell_step = 0;
        self.game.hero_mut().keeps_facing = 0;
        self.game.cast_mut().are_paused = 0;
        if let Some(entrance) = self
            .game
            .quest()
            .spell_opens_entrance(self.game.memory(), Spell::Ether)
        {
            self.game.area_mut().special_entrance = entrance;
            self.game.scene_mut().substep = 0;
            at::put_low(0, &mut self.game.sequence_mut().counter);
        }
        if self.game.hero().action != 25 {
            self.game.hero_mut().action = 0;
            self.game.hero_mut().swing_delay = 0;
            self.game.hero_mut().tool_buttons = if self.game.hero().sword_step != 0 {
                self.game.buttons().held & 0x80
            } else {
                0
            };
        }
        self.game.hero_mut().gait = 0;
        self.game.hero_mut().medallion_mark = 0;
        self.runtime.load_actual_gear_palettes(self.game);
        self.runtime.palette_restore_bg_and_hud(self.game);
    }

    pub(super) fn ether_orb_pulse(&mut self, k: usize) {
        if (self.arr25(k) as i8) >= 0 {
            let timer = self.arr3(k).wrapping_sub(1);
            self.set_arr3(k, timer);
            if (timer as i8) >= 0 {
                self.draw_ether_blitz(k);
                return;
            }
            self.set_arr3(k, 3);
            let segments = self.arr25(k).wrapping_sub(1);
            self.set_arr25(k, segments);
            if (segments as i8) >= 0 {
                self.draw_ether_blitz(k);
                return;
            }
            self.set_arr3(k, 9);
        }
        let timer = self.arr3(k).wrapping_sub(1);
        self.set_arr3(k, timer);
        if (timer as i8) < 0 {
            self.set_step(k, 2);
            self.set_y_velocity(k, 0);
            self.set_x_velocity(k, 16);
            self.set_item_to_link(k, 0);
            self.set_aux_timer(k, 2);
            if self.game.hero().spell_step != 0 {
                self.medallion_check_sprite_damage(k);
            }
        }
        self.draw_ether_orb(k, self.current_cel_index());
    }

    pub(super) fn ether_lightning_stroke(&mut self, k: usize) {
        self.move_y(k);
        let y = self.get_y(k);
        if (self.game.shared::<Lightning>().row as u8) != (y as u8 & 0xf0) {
            self.game.put(
                |lightning: &mut Lightning| &mut lightning.row,
                self.game.shared::<Lightning>().row & 0xff00 | u16::from(y as u8 & 0xf0),
            );
            self.set_arr25(k, self.arr25(k).wrapping_add(1));
        }
        if y < 0xe000
            && self.game.shared::<Lightning>().end_y < 0xe000
            && self.game.shared::<Lightning>().end_y <= y
        {
            self.set_step(k, 1);
        }
        self.draw_ether_blitz(k);
    }

    pub fn ether_spell(&mut self, k: usize) {
        if self.game.scene().step != 0 {
            return;
        }
        if self.step(k) != 0 {
            let flash = if self.game.hero().spell_step == 0 {
                let value = self.arr4(k).wrapping_add(1);
                self.set_arr4(k, value);
                value & 4 == 0
            } else {
                self.game.hero().spell_step == 11
            };
            if flash {
                self.runtime.palette_electro_themed_gear(self.game);
                self.runtime.filter_majorly_whiten_bg(self.game);
            } else {
                self.runtime.load_actual_gear_palettes(self.game);
                self.runtime.palette_restore_bg_from_flash(self.game);
            }
        }
        if self.step(k) == 2 {
            let timer = self.aux_timer(k).wrapping_sub(1);
            self.set_aux_timer(k, timer);
            if (timer as i8) < 0 {
                self.set_aux_timer(k, 2);
                let frame = self.item_to_link(k).wrapping_add(1);
                self.set_item_to_link(k, frame);
                if frame == 2 {
                    self.set_item_to_link(k, frame - 1);
                    self.set_x_velocity(k, 16);
                    self.set_step(k, 3);
                }
            }
            self.set_x_velocity(k, self.x_velocity(k).wrapping_add(1));
            self.ether_radial_spin(k);
            return;
        }
        let timer = self.aux_timer(k).wrapping_sub(1);
        self.set_aux_timer(k, timer);
        if (timer as i8) < 0 {
            self.set_aux_timer(k, 2);
            self.set_item_to_link(k, self.item_to_link(k) ^ 1);
        }
        match self.step(k) {
            0 => self.ether_lightning_stroke(k),
            1 => self.ether_orb_pulse(k),
            3 => self.ether_radial_spin(k),
            4 => {
                let duration = self.game.shared::<Lightning>().time.wrapping_sub(1);
                self.game
                    .put(|lightning: &mut Lightning| &mut lightning.time, duration);
                if duration == 0 {
                    self.set_step(k, 5);
                }
                self.ether_radial_spin(k);
            }
            _ => {
                let velocity = self.x_velocity(k).wrapping_add(0x10);
                self.set_x_velocity(k, if (velocity as i8) < 0 { 0x7f } else { velocity });
                self.ether_radial_spin(k);
            }
        }
    }

    pub fn add_bombos_spell(&mut self, kind: u8, limit: u8) -> Option<usize> {
        let k = self.add_ancilla(kind, limit)?;
        for i in 0..10 {
            self.game.put(
                |firestorm: &mut Firestorm| &mut firestorm.column_frames[i],
                0,
            );
            self.game.put(
                |firestorm: &mut Firestorm| &mut firestorm.column_delays[i],
                3,
            );
        }
        for i in 0..8 {
            self.game.put(
                |firestorm: &mut Firestorm| &mut firestorm.blast_frames[i],
                0,
            );
            self.game.put(
                |firestorm: &mut Firestorm| &mut firestorm.blast_delays[i],
                3,
            );
        }
        self.game
            .put(|firestorm: &mut Firestorm| &mut firestorm.step, 0);
        self.game
            .put(|firestorm: &mut Firestorm| &mut firestorm.ends, 0);
        self.game
            .put(|firestorm: &mut Firestorm| &mut firestorm.time, 0x80);
        self.game
            .put(|firestorm: &mut Firestorm| &mut firestorm.angle, 0x10);
        self.game.look_mut().half_slot = 11;
        self.game.hero_mut().casts_spell = 1;
        self.set_step(k, 0);
        self.set_item_to_link(k, 0);
        frame_support::ancilla_sfx2_near(self.game, 0x2a);
        let mut generated = self
            .runtime
            .generated_bombos_position(self.game.scene().frame);
        if generated >= 0xe0 {
            generated &= 0x7f;
        }
        self.game.put(
            |firestorm: &mut Firestorm| &mut firestorm.blast_x[0],
            (self.game.hero().x & 0xff00) | u16::from(generated),
        );
        self.game.put(
            |firestorm: &mut Firestorm| &mut firestorm.blast_y[0],
            (self.game.hero().y & 0xff00) | u16::from(generated),
        );
        self.game.put(
            |firestorm: &mut Firestorm| &mut firestorm.center_x,
            self.game.hero().x.wrapping_sub(16),
        );
        self.game.put(
            |firestorm: &mut Firestorm| &mut firestorm.center_y,
            self.game.hero().y.wrapping_add(16),
        );
        self.game
            .put(|firestorm: &mut Firestorm| &mut firestorm.radius, 16);
        let radial = Self::radial_projection(self.game.shared::<Firestorm>().angle, 16);
        let x_offset = if radial.r6 != 0 {
            -i16::from(radial.r4)
        } else {
            i16::from(radial.r4)
        };
        let y_offset = if radial.r2 != 0 {
            -i16::from(radial.r0)
        } else {
            i16::from(radial.r0)
        };
        let x = self
            .game
            .shared::<Firestorm>()
            .center_x
            .wrapping_add(x_offset as u16);
        let y = self
            .game
            .shared::<Firestorm>()
            .center_y
            .wrapping_add(y_offset as u16);
        self.game
            .put(|firestorm: &mut Firestorm| &mut firestorm.x_low[0], x as u8);
        self.game.put(
            |firestorm: &mut Firestorm| &mut firestorm.x_high[0],
            (x >> 8) as u8,
        );
        self.game
            .put(|firestorm: &mut Firestorm| &mut firestorm.y_low[0], y as u8);
        self.game.put(
            |firestorm: &mut Firestorm| &mut firestorm.y_high[0],
            (y >> 8) as u8,
        );
        Some(k)
    }

    pub(super) fn draw_bombos_fire_column(&mut self, slot: usize) {
        const X: [i8; 39] = [
            0, -1, -1, 0, 0, -1, 0, 0, -1, 0, 0, -1, 0, 0, -1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, -1, 1, -1, -1, 2, -1, -1,
        ];
        const Y: [i8; 39] = [
            0, -1, -1, 0, -4, -1, 0, -8, -1, 0, -12, -1, 0, -16, -1, 0, -4, -20, 0, -8, -24, 0,
            -12, -28, 0, -16, -32, 0, -16, -32, -18, -34, -1, -35, -1, -1, -36, -1, -1,
        ];
        const FLAGS: [u8; 39] = [
            0x3c, 0xff, 0xff, 0x3c, 0x3c, 0xff, 0x3c, 0x3c, 0xff, 0x7c, 0x7c, 0xff, 0x3c, 0x7c,
            0xff, 0x3c, 0x3c, 0x3c, 0xbc, 0x3c, 0x3c, 0x7c, 0x3c, 0x3c, 0x3c, 0x3c, 0x7c, 0x3c,
            0x3c, 0x3c, 0x3c, 0x3c, 0xff, 0x3c, 0xff, 0xff, 0x3c, 0xff, 0xff,
        ];
        const CHAR: [u8; 39] = [
            0x40, 0xff, 0xff, 0x42, 0x44, 0xff, 0x42, 0x44, 0xff, 0x42, 0x44, 0xff, 0x42, 0x44,
            0xff, 0x40, 0x46, 0x44, 0x4a, 0x4a, 0x48, 0x4c, 0x4c, 0x4a, 0x4e, 0x4c, 0x4a, 0x4e,
            0x6a, 0x4c, 0x4e, 0x68, 0xff, 0x6a, 0xff, 0xff, 0x4e, 0xff, 0xff,
        ];
        self.allocate_cel_from_region_a_d_f(slot, 0x10);
        let state = self.game.shared::<Firestorm>().column_frames[slot];
        if state == 13 {
            return;
        }
        let mut frame = usize::from(state) * 3 + 2;
        let mut index = self.current_cel_index();
        for _ in 0..3 {
            if CHAR[frame] != 0xff {
                let x = u16::from_le_bytes([
                    self.game.shared::<Firestorm>().x_low[slot],
                    self.game.shared::<Firestorm>().x_high[slot],
                ])
                .wrapping_add(i16::from(X[frame]) as u16)
                .wrapping_sub(self.game.camera().back_x);
                let y = u16::from_le_bytes([
                    self.game.shared::<Firestorm>().y_low[slot],
                    self.game.shared::<Firestorm>().y_high[slot],
                ])
                .wrapping_add(i16::from(Y[frame]) as u16)
                .wrapping_sub(self.game.camera().back_y);
                self.set_cel(index, x, y, CHAR[frame], FLAGS[frame], 2);
                index += 1;
            }
            index = self.allocate_cel_from_custom_region(index);
            frame -= 1;
        }
    }

    pub(super) fn control_bombos_fire_columns(&mut self, k: usize) {
        const SFX_PAN: [u8; 8] = [0x80, 0x80, 0x80, 0, 0, 0x40, 0x40, 0x40];
        let suppress_spawn = self.item_to_link(k) != 0;
        let mut last = usize::from(self.step(k));
        let mut slot = last;
        loop {
            let mut skip_draw = self.game.shared::<Firestorm>().column_frames[slot] == 13;
            if !skip_draw {
                let delay = self.game.shared::<Firestorm>().column_delays[slot].wrapping_sub(1);
                self.game.put(
                    |firestorm: &mut Firestorm| &mut firestorm.column_delays[slot],
                    delay,
                );
                if (delay as i8) < 0 {
                    self.game.put(
                        |firestorm: &mut Firestorm| &mut firestorm.column_delays[slot],
                        3,
                    );
                    let state = self.game.shared::<Firestorm>().column_frames[slot].wrapping_add(1);
                    self.game.put(
                        |firestorm: &mut Firestorm| &mut firestorm.column_frames[slot],
                        state,
                    );
                    if state == 13 || state == 2 && suppress_spawn {
                        skip_draw = true;
                    } else if state == 2 {
                        let new_slot = if last == 9 {
                            let found = (0..=9)
                                .rev()
                                .find(|&i| self.game.shared::<Firestorm>().column_frames[i] == 13);
                            if let Some(found) = found {
                                self.game.put(
                                    |firestorm: &mut Firestorm| &mut firestorm.column_frames[found],
                                    0,
                                );
                                found
                            } else {
                                9
                            }
                        } else {
                            last += 1;
                            last
                        };
                        let radius = self
                            .game
                            .shared::<Firestorm>()
                            .radius
                            .saturating_add(3)
                            .min(207);
                        self.game
                            .put(|firestorm: &mut Firestorm| &mut firestorm.radius, radius);
                        self.game.put(
                            |firestorm: &mut Firestorm| &mut firestorm.angle,
                            self.game.shared::<Firestorm>().angle.wrapping_add(6),
                        );
                        let radial = Self::radial_projection(
                            self.game.shared::<Firestorm>().angle & 0x3f,
                            radius,
                        );
                        let x_offset = if radial.r6 != 0 {
                            -i16::from(radial.r4)
                        } else {
                            i16::from(radial.r4)
                        };
                        let y_offset = if radial.r2 != 0 {
                            -i16::from(radial.r0)
                        } else {
                            i16::from(radial.r0)
                        };
                        let x = self
                            .game
                            .shared::<Firestorm>()
                            .center_x
                            .wrapping_add(x_offset as u16);
                        let y = self
                            .game
                            .shared::<Firestorm>()
                            .center_y
                            .wrapping_add(y_offset as u16);
                        self.game.put(
                            |firestorm: &mut Firestorm| &mut firestorm.x_low[new_slot],
                            x as u8,
                        );
                        self.game.put(
                            |firestorm: &mut Firestorm| &mut firestorm.x_high[new_slot],
                            (x >> 8) as u8,
                        );
                        self.game.put(
                            |firestorm: &mut Firestorm| &mut firestorm.y_low[new_slot],
                            y as u8,
                        );
                        self.game.put(
                            |firestorm: &mut Firestorm| &mut firestorm.y_high[new_slot],
                            (y >> 8) as u8,
                        );
                        let screen_x = x.wrapping_sub(self.game.camera().back_x).wrapping_add(8);
                        if screen_x < 256 {
                            self.game.sounds_mut().effect_a =
                                SFX_PAN[usize::from(screen_x >> 5)] | 0x2a;
                        }
                    }
                }
                if !skip_draw {
                    self.draw_bombos_fire_column(slot);
                }
            }
            if slot == 0 {
                break;
            }
            slot -= 1;
        }
        if self.game.shared::<Firestorm>().angle >= 0x80 {
            self.game
                .put(|firestorm: &mut Firestorm| &mut firestorm.step, 1);
        }
        self.set_step(k, last as u8);
    }

    pub(super) fn finish_bombos_fire_columns(&mut self, k: usize) {
        let mut slot = usize::from(self.step(k));
        loop {
            let delay = self.game.shared::<Firestorm>().column_delays[slot].wrapping_sub(1);
            self.game.put(
                |firestorm: &mut Firestorm| &mut firestorm.column_delays[slot],
                delay,
            );
            if (delay as i8) < 0 {
                self.game.put(
                    |firestorm: &mut Firestorm| &mut firestorm.column_delays[slot],
                    3,
                );
                self.game.put(
                    |firestorm: &mut Firestorm| &mut firestorm.column_frames[slot],
                    self.game.shared::<Firestorm>().column_frames[slot]
                        .wrapping_add(1)
                        .min(13),
                );
            }
            self.draw_bombos_fire_column(slot);
            if slot == 0 {
                break;
            }
            slot -= 1;
        }
        if (0..10).any(|i| self.game.shared::<Firestorm>().column_frames[i] != 13) {
            return;
        }
        self.game
            .put(|firestorm: &mut Firestorm| &mut firestorm.step, 2);
        self.medallion_check_sprite_damage(k);
        self.set_step(k, 0);
    }

    pub(super) fn draw_bombos_blast(&mut self, k: usize) {
        const X: [i8; 32] = [
            -8, -1, -1, -1, -12, -4, -12, -4, -16, 0, -16, 0, -16, 0, -16, 0, -17, 1, -17, 1, -19,
            3, -19, 3, -19, 3, -19, 3, -19, 3, -19, 3,
        ];
        const Y: [i8; 32] = [
            -8, -1, -1, -1, -12, -12, -4, -4, -16, -16, 0, 0, -16, -16, 0, 0, -17, -17, 1, 1, -19,
            -19, 3, 3, -19, -19, 3, 3, -19, -19, 3, 3,
        ];
        const FLAGS: [u8; 32] = [
            0x3c, 0xff, 0xff, 0xff, 0x3c, 0x7c, 0xbc, 0xfc, 0x3c, 0x7c, 0xbc, 0xfc, 0x3c, 0x7c,
            0xbc, 0xfc, 0x3c, 0x7c, 0xbc, 0xfc, 0x3c, 0x7c, 0xbc, 0xfc, 0x3c, 0x7c, 0xbc, 0xfc,
            0x3c, 0x7c, 0xbc, 0xfc,
        ];
        const CHAR: [u8; 32] = [
            0x60, 0xff, 0xff, 0xff, 0x62, 0x62, 0x62, 0x62, 0x64, 0x64, 0x64, 0x64, 0x66, 0x66,
            0x66, 0x66, 0x68, 0x68, 0x68, 0x68, 0x68, 0x68, 0x68, 0x68, 0x6a, 0x6a, 0x6a, 0x6a,
            0x4e, 0x4e, 0x4e, 0x4e,
        ];
        let state = self.game.shared::<Firestorm>().blast_frames[k];
        if state == 8 {
            return;
        }
        self.allocate_cel_from_region_a_d_f(k, 0x10);
        let x0 = self.game.shared::<Firestorm>().blast_x[k];
        let y0 = self.game.shared::<Firestorm>().blast_y[k];
        let mut frame = usize::from(state) * 4 + 3;
        let mut index = self.current_cel_index();
        for _ in 0..4 {
            if CHAR[frame] != 0xff {
                self.set_cel(
                    index,
                    x0.wrapping_add(i16::from(X[frame]) as u16)
                        .wrapping_sub(self.game.camera().back_x),
                    y0.wrapping_add(i16::from(Y[frame]) as u16)
                        .wrapping_sub(self.game.camera().back_y),
                    CHAR[frame],
                    FLAGS[frame],
                    2,
                );
                index += 1;
            }
            index = self.allocate_cel_from_custom_region(index);
            frame -= 1;
        }
    }

    pub(super) fn control_bombos_blasting(&mut self, k: usize) {
        const RANDOM: [u8; 72] = [
            0xb6, 0x5d, 0xa1, 0x30, 0x69, 0xb5, 0xa3, 0x24, 0x96, 0xac, 0x73, 0x5f, 0x92, 0x48,
            0x52, 0x81, 0x39, 0x95, 0x7f, 0x20, 0x88, 0x5d, 0x34, 0x98, 0xbc, 0xd2, 0x51, 0x77,
            0xa2, 0x47, 0x94, 0xb2, 0x34, 0xda, 0x30, 0x62, 0x9f, 0x76, 0x51, 0x46, 0x98, 0x5c,
            0x9b, 0x61, 0x58, 0x95, 0x4c, 0xba, 0x7e, 0xcb, 0x12, 0xd0, 0x70, 0xa6, 0x46, 0xbf,
            0x40, 0x50, 0x7e, 0x8c, 0x2d, 0x61, 0xac, 0x88, 0x20, 0x6a, 0x72, 0x5f, 0xd2, 0x28,
            0x52, 0x80,
        ];
        const SFX_PAN: [u8; 8] = [0x80, 0x80, 0x80, 0, 0, 0x40, 0x40, 0x40];
        let mut last = usize::from(self.step(k));
        for slot in (0..=last).rev() {
            if self.game.shared::<Firestorm>().blast_frames[slot] != 8 {
                let delay = self.game.shared::<Firestorm>().blast_delays[slot].wrapping_sub(1);
                self.game.put(
                    |firestorm: &mut Firestorm| &mut firestorm.blast_delays[slot],
                    delay,
                );
                if (delay as i8) < 0 {
                    self.game.put(
                        |firestorm: &mut Firestorm| &mut firestorm.blast_delays[slot],
                        3,
                    );
                    let state = self.game.shared::<Firestorm>().blast_frames[slot].wrapping_add(1);
                    self.game.put(
                        |firestorm: &mut Firestorm| &mut firestorm.blast_frames[slot],
                        state,
                    );
                    if state == 1 && self.game.shared::<Firestorm>().ends == 0 {
                        let new_slot = if last != 15 {
                            last += 1;
                            last
                        } else {
                            (0..=15)
                                .rev()
                                .find(|&i| self.game.shared::<Firestorm>().blast_frames[i] == 8)
                                .unwrap_or(0)
                        };
                        self.game.put(
                            |firestorm: &mut Firestorm| &mut firestorm.blast_frames[new_slot],
                            0,
                        );
                        self.game.put(
                            |firestorm: &mut Firestorm| &mut firestorm.blast_delays[new_slot],
                            3,
                        );
                        let frame = usize::from(self.game.scene().frame & 0x3f);
                        self.game.put(
                            |firestorm: &mut Firestorm| &mut firestorm.blast_y[new_slot],
                            u16::from(RANDOM[frame]).wrapping_add(self.game.camera().back_y),
                        );
                        self.game.put(
                            |firestorm: &mut Firestorm| &mut firestorm.blast_x[new_slot],
                            u16::from(RANDOM[frame + 3]).wrapping_add(self.game.camera().back_x),
                        );
                        self.game.sounds_mut().effect_a = 0x0c
                            | SFX_PAN[usize::from(
                                self.game.shared::<Firestorm>().blast_x[new_slot] >> 5 & 7,
                            )];
                    }
                }
            }
            self.draw_bombos_blast(slot);
        }
        if (0..16).any(|slot| self.game.shared::<Firestorm>().blast_frames[slot] != 8) {
            self.set_step(k, last as u8);
        } else {
            self.clear(k);
            self.game.look_mut().half_slot = 1;
            self.game.hero_mut().medallion_runs = 0;
            self.game.hero_mut().spell_frame = 0;
            self.game.hero_mut().spell_step = 0;
            self.game.hero_mut().keeps_facing = 0;
            self.game.cast_mut().are_paused = 0;
            if self.game.hero().action != 26 {
                self.game.hero_mut().action = 0;
                self.game.hero_mut().swing_delay = 0;
                self.game.hero_mut().tool_buttons = if self.game.hero().sword_step != 0 {
                    self.game.buttons().held & 0x80
                } else {
                    0
                };
            }
            self.game.hero_mut().gait = 0;
            self.game.hero_mut().medallion_mark = 0;
        }
        let timer = self.game.shared::<Firestorm>().time.wrapping_sub(1);
        self.game
            .put(|firestorm: &mut Firestorm| &mut firestorm.time, timer);
        if timer == 0 {
            self.game
                .put(|firestorm: &mut Firestorm| &mut firestorm.time, 1);
            self.game
                .put(|firestorm: &mut Firestorm| &mut firestorm.ends, 1);
        }
    }

    pub fn bombos_spell(&mut self, k: usize) {
        match self.game.shared::<Firestorm>().step {
            0 => {
                if self.game.scene().step == 0 {
                    self.control_bombos_fire_columns(k);
                } else {
                    for slot in (0..10).rev() {
                        self.draw_bombos_fire_column(slot);
                    }
                }
            }
            2 => {
                if self.game.scene().step == 0 {
                    self.control_bombos_blasting(k);
                } else {
                    let mut slot = usize::from(self.step(k));
                    loop {
                        self.draw_bombos_blast(slot);
                        if slot == 0 {
                            break;
                        }
                        slot -= 1;
                    }
                }
            }
            _ => {
                if self.game.scene().step == 0 {
                    self.finish_bombos_fire_columns(k);
                } else {
                    for slot in (0..10).rev() {
                        self.draw_bombos_fire_column(slot);
                    }
                }
            }
        }
    }

    /// Compatibility entry point for `AncillaDraw_QuakeInitialBolts`.
    pub fn draw_quake_initial_bolts(&mut self, k: usize) {
        const OFFSET: [usize; 5] = [0, 0x18, 0, 0x18, 0x2f];
        const CHAR: [u8; 15] = [
            0x40, 0x42, 0x44, 0x46, 0x48, 0x4a, 0x4c, 0x4e, 0x60, 0x62, 0x64, 0x66, 0x68, 0x6a,
            0x63,
        ];
        let table = usize::from(self.game.shared::<Earthquake>().frames[k]) + OFFSET[k];
        let start = usize::from(QUAKE_ITEM_POS[table]);
        let end = usize::from(QUAKE_ITEM_POS[table + 1]);
        let mut cursor = cel::CelPointers::current_cursor(self.game);
        for &(x_offset, y_offset, flags) in &QUAKE_ITEMS[start..end] {
            let x = self
                .game
                .shared::<Earthquake>()
                .x
                .wrapping_add(i16::from(x_offset) as u16)
                .wrapping_sub(self.game.camera().back_x);
            let y = self
                .game
                .shared::<Earthquake>()
                .y
                .wrapping_add(i16::from(y_offset) as u16)
                .wrapping_sub(self.game.camera().back_y);
            let old_x = cursor.read(self.game).x;
            let mut visible_x = old_x;
            let mut visible_y = 0xf0;
            if x < 256 && y < 256 {
                visible_x = x as u8;
                if y < 0xf0 {
                    visible_y = y as u8;
                }
            }
            cel::set_plain(
                self.game,
                cursor.index(),
                visible_x,
                visible_y,
                CHAR[usize::from(flags & 0x0f)],
                flags & 0xc0 | 0x3c,
                2,
            );
            cursor.advance();
            cel::CelPointers::advance_entries(self.game, 1);
        }
    }

    pub(super) fn quake_shake_screen(&mut self) {
        let offset = self.game.shared::<Earthquake>().shift;
        self.game.camera_mut().shake_y = offset;
        self.game.put(
            |earthquake: &mut Earthquake| &mut earthquake.shift,
            offset.wrapping_neg(),
        );
        self.game.hero_mut().step_y = (self
            .game
            .hero()
            .step_y
            .cast_unsigned()
            .wrapping_add(offset as u8))
        .cast_signed();
    }

    pub(super) fn quake_control_bolts(&mut self, k: usize) {
        const LIMIT: [u8; 5] = [0x17, 0x16, 0x17, 0x16, 0x10];
        let mut next_step = self.step(k);
        self.game.put(
            |earthquake: &mut Earthquake| &mut earthquake.next_step,
            next_step,
        );
        let mut slot = usize::from(self.game.shared::<Earthquake>().part);
        loop {
            if self.game.shared::<Earthquake>().frames[slot] != LIMIT[slot] {
                let delay = self.game.shared::<Earthquake>().delays[slot].wrapping_sub(1);
                self.game.put(
                    |earthquake: &mut Earthquake| &mut earthquake.delays[slot],
                    delay,
                );
                let mut skip_draw = false;
                if (delay as i8) < 0 {
                    self.game.put(
                        |earthquake: &mut Earthquake| &mut earthquake.delays[slot],
                        1,
                    );
                    let state = self.game.shared::<Earthquake>().frames[slot].wrapping_add(1);
                    self.game.put(
                        |earthquake: &mut Earthquake| &mut earthquake.frames[slot],
                        state,
                    );
                    if state == LIMIT[slot] {
                        skip_draw = true;
                    } else if slot == 0 && state == 2 {
                        frame_support::ancilla_sfx2_near(self.game, 0x0c);
                        self.game
                            .put(|earthquake: &mut Earthquake| &mut earthquake.part, 1);
                    } else if slot == 1 && state == 2 {
                        self.game
                            .put(|earthquake: &mut Earthquake| &mut earthquake.part, 4);
                    } else if slot == 4 && state == 7 {
                        next_step = 1;
                        self.game.put(
                            |earthquake: &mut Earthquake| &mut earthquake.next_step,
                            next_step,
                        );
                    }
                }
                if !skip_draw {
                    self.draw_quake_initial_bolts(slot);
                }
            }
            if slot == 0 {
                break;
            }
            slot -= 1;
        }
        self.set_step(k, next_step);
    }

    pub(super) fn quake_spread_bolts(&mut self, k: usize) {
        const CHAR: [u8; 15] = [
            0x40, 0x42, 0x44, 0x46, 0x48, 0x4a, 0x4c, 0x4e, 0x60, 0x62, 0x64, 0x66, 0x68, 0x6a,
            0x63,
        ];
        if self.step(k) != 1 {
            return;
        }
        if self.timer(k) == 0 {
            self.set_timer(k, 2);
            let frame = self.item_to_link(k).wrapping_add(1);
            self.set_item_to_link(k, frame);
            if frame == 55 {
                self.set_step(k, 2);
                return;
            }
        }
        let frame = usize::from(self.item_to_link(k));
        let start = usize::from(QUAKE_ITEM_POS2[frame]);
        let end = usize::from(QUAKE_ITEM_POS2[frame + 1]);
        let mut cursor = cel::CelPointers::current_cursor(self.game);
        for &(x, y, flags) in &QUAKE_ITEMS2[start..end] {
            cel::set_plain(
                self.game,
                cursor.index(),
                x as u8,
                y as u8,
                CHAR[usize::from(flags & 0x0f)],
                flags & 0xc0 | 0x3c,
                flags >> 4 & 3,
            );
            cel::CelPointers::advance_entries(self.game, 1);
            cursor = self.wrap_custom_cel_cursor(cursor.next());
        }
    }

    pub fn quake_spell(&mut self, k: usize) {
        const LIMIT: [u8; 5] = [0x17, 0x16, 0x17, 0x16, 0x10];
        if self.game.scene().step != 0 {
            if self.game.shared::<Earthquake>().frames[4] != LIMIT[4] {
                self.draw_quake_initial_bolts(k);
            }
            return;
        }
        if self.step(k) != 2 {
            self.quake_shake_screen();
            self.quake_control_bolts(k);
            self.quake_spread_bolts(k);
            return;
        }
        self.medallion_check_sprite_damage(k);
        self.runtime.prepare_apply_rumble_to_sprites(self.game);
        self.clear(k);
        self.game.hero_mut().action = 0;
        self.game.look_mut().half_slot = 1;
        self.game.hero_mut().medallion_runs = 0;
        self.game.hero_mut().spell_frame = 0;
        self.game.hero_mut().spell_step = 0;
        self.game.hero_mut().keeps_facing = 0;
        self.game.hero_mut().swing_delay = 0;
        self.game.cast_mut().are_paused = 0;
        self.game.camera_mut().shake_x = 0;
        self.game.camera_mut().shake_y = 0;
        if let Some(entrance) = self
            .game
            .quest()
            .spell_opens_entrance(self.game.memory(), Spell::Quake)
        {
            self.game.area_mut().special_entrance = entrance;
            self.game.scene_mut().substep = 0;
            at::put_low(0, &mut self.game.sequence_mut().counter);
        }
        self.game.hero_mut().tool_buttons = if self.game.hero().sword_step != 0 {
            self.game.buttons().held & 0x80
        } else {
            0
        };
        self.game.hero_mut().gait = 0;
        self.game.hero_mut().medallion_mark = 0;
    }
}
