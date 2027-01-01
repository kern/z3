//! The wizard's scenes.

use super::*;

impl<R: RulersRuntime> Rulers<'_, '_, R> {
    pub fn cutscene_agahnim_spawn_zelda_on_altar(&mut self, k: usize) {
        self.game
            .set_sprite_x_low(k, self.game.sprite(k).x_low().wrapping_add(8));
        self.game
            .set_sprite_y_low(k, self.game.sprite(k).y_low().wrapping_add(6));
        if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0xc1) {
            self.game.set_sprite_scratch_a(j, 1);
            self.game.set_sprite_ignore_projectile(j, 1);
            self.runtime.set_spawned_coordinates(self.game, j);
            self.game
                .set_sprite_y_low(j, self.game.sprite(j).y_low().wrapping_add(40));
            self.game.set_sprite_flags2(j, 0);
            self.game.set_sprite_cel_flags(j, 12);
        }
    }

    pub fn sprite_cutscene_agahnim_zelda(&mut self, k: usize) {
        const D: [DrawPiece; 4] = [
            (-4, 0, 0x0103, 2),
            (4, 0, 0x0104, 2),
            (-4, 0, 0x0100, 2),
            (4, 0, 0x0101, 2),
        ];
        let j = self.game.sprite(k).main_delay();
        if j != 0 {
            self.sprite_draw_altar_zelda_warp(k);
            if j == 1 {
                self.game.set_sprite_state(k, 0);
            }
            if j < 12 {
                return;
            }
        }
        self.runtime.cel_allocate_region_a(self.game, 8);
        let i = self.game.sprite(k).graphics() as usize * 2;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 2]);
        let info = self.runtime.last_draw_info();
        self.altar_zelda_draw_body(k, &info);
    }

    pub fn altar_zelda_draw_body(&mut self, k: usize, info: &PrepCelCoordsRet) {
        const XO: [u8; 16] = [4, 4, 3, 3, 2, 2, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0];
        self.runtime.cel_allocate_region_a(self.game, 8);
        let z = self.game.sprite(k).z().min(31);
        let x = XO[(z >> 1) as usize];
        let y = self.sprite_y(k).wrapping_sub(self.game.camera().back_y);
        let entry = crate::cel::current_index(self.game);
        crate::cel::set_helper0(
            self.game,
            entry,
            info.x.wrapping_add(x as u16),
            y.wrapping_add(7),
            0x6c,
            0x24,
            2,
        );
        crate::cel::set_helper0(
            self.game,
            entry + 1,
            info.x.wrapping_sub(x as u16),
            y.wrapping_add(7),
            0x6c,
            0x24,
            2,
        );
    }

    pub fn sprite_draw_altar_zelda_warp(&mut self, k: usize) {
        const D: [DrawPiece; 10] = [
            (4, 4, 0x0480, 0),
            (4, 4, 0x0480, 0),
            (4, 4, 0x04b7, 0),
            (4, 4, 0x04b7, 0),
            (-6, 0, 0x0524, 2),
            (6, 0, 0x4524, 2),
            (-8, 0, 0x0524, 2),
            (8, 0, 0x4524, 2),
            (0, 0, 0x05c6, 2),
            (0, 0, 0x05c6, 2),
        ];
        self.runtime.cel_allocate_region_a(self.game, 8);
        let i = (self.game.sprite(k).main_delay() >> 2) as usize * 2;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 2]);
    }
    pub fn sprite_c1_cutscene_agahnim(&mut self, k: usize) {
        match self.game.sprite(k).scratch_a() {
            0 => self.cutscene_agahnim_agahnim(k),
            1 => self.sprite_cutscene_agahnim_zelda(k),
            _ => {}
        }
    }
    pub fn cutscene_agahnim_agahnim(&mut self, k: usize) {
        const G: [u8; 4] = [2, 0, 3, 0];
        let mut info = PrepCelCoordsRet {
            x: self.game.cast().x,
            y: self.game.cast().y,
            r4: 0,
            flags: self.game.sprite(k).cel_flags(),
        };
        if self.game.sprite(k).scratch_c() != 0 {
            if self.game.sprite(k).main_delay() == 0 {
                self.game.set_sprite_state(k, 0);
            }
            if self.game.sprite(k).main_delay() & 1 == 0 {
                self.chatty_agahnim_draw(k, &mut info);
            }
            return;
        }
        self.chatty_agahnim_draw(k, &mut info);
        self.sprite_draw_cutscene_agahnim_spell(k, &info);
        if self.game.sprite(k).pause() != 0 {
            self.game.set_sprite_ai_state(k, 0);
            self.game.set_sprite_scratch_b(k, 0);
            self.game.set_sprite_graphics(k, 0);
            self.game.set_sprite_main_delay(k, 64);
        }
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        match self.game.sprite(k).ai_state() {
            0 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.hero_mut().is_held = 1;
                    self.game.dialogue_mut().number = 0x13d;
                    self.body().sprite_show_message_minimal();
                    self.game.set_sprite_ai_state(k, 1);
                }
            }
            1 => {
                let j = self.game.sprite(k).scratch_b().wrapping_add(1);
                self.game.set_sprite_scratch_b(k, j);
                self.game.set_sprite_graphics(
                    k,
                    if self.game.sprite(15).z() < 16 {
                        G[(j >> 5 & 3) as usize]
                    } else {
                        1
                    },
                );
                if j & 15 == 0 {
                    self.game.set_sprite_graphics(15, 1);
                    let z = self.game.sprite(15).z().wrapping_add(1);
                    self.game.set_sprite_z(15, z);
                    if z == 22 {
                        self.game.sounds_mut().effect_b = 0x27;
                        self.game.set_sprite_ai_state(k, 2);
                        self.game.set_sprite_main_delay(k, 255);
                        self.game.set_sprite_subtype2(k, 2);
                        self.game.set_sprite_subtype(k, 255);
                    }
                }
            }
            2 => {
                let d = self.game.sprite(k).main_delay();
                if d == 0 {
                    self.game.set_sprite_ai_state(k, 3);
                    self.game.set_sprite_main_delay(k, 80);
                } else if d == 120 {
                    self.game.look_mut().flashes = 120;
                } else if d < 128 && d & 3 == 0 {
                    self.game.sounds_mut().effect_b = 0x2b;
                    if self.game.sprite(k).subtype2() != 14 {
                        self.game
                            .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(4));
                    }
                }
            }
            3 => {
                let d = self.game.sprite(k).main_delay();
                if d != 0 {
                    if d & 3 == 0 && self.game.sprite(k).subtype() != 9 {
                        self.game
                            .set_sprite_subtype(k, self.game.sprite(k).subtype().wrapping_add(2));
                    }
                } else {
                    self.game.set_sprite_main_delay(15, 19);
                    self.game.set_sprite_ai_state(k, 4);
                    self.game.set_sprite_main_delay(k, 80);
                    self.game.set_sprite_subtype2(k, 0);
                    self.game.sounds_mut().effect_a = 0x33;
                }
            }
            4 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.dialogue_mut().number = 0x13e;
                    self.body().sprite_show_message_minimal();
                    self.game.set_sprite_ai_state(k, 5);
                    self.game.set_sprite_main_delay(k, 2);
                }
            }
            5 => {
                if self.game.sprite(k).main_delay() == 1 {
                    self.game.sounds_mut().effect_b = 0x28;
                }
                self.game.set_sprite_velocity_y(k, (-32i8) as u8);
                self.body().sprite_move_y(k);
                if self.game.sprite(k).y_low() < 48 {
                    self.game.set_sprite_aux4_delay(k, 66);
                    self.game.set_sprite_ai_state(k, 6);
                }
                self.sprite_agahnim_apply_motion_blur(k);
            }
            6 if self.game.sprite(k).aux4_delay() == 0 => {
                self.game.hero_mut().is_held = 0;
                self.game.set_sprite_state(k, 0);
                self.body().sprite_manually_set_death_flag_uw(k);
                self.game.room_mut().progress |= 0x4000;
            }
            _ => {}
        }
    }
    pub fn sprite_agahnim_apply_motion_blur(&mut self, k: usize) -> i32 {
        if self.game.scene().frame & 3 != 0 {
            return -1;
        }
        if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0xc1) {
            self.runtime.set_spawned_coordinates(self.game, j);
            self.game
                .set_sprite_graphics(j, self.game.sprite(k).graphics());
            self.game.set_sprite_main_delay(j, 32);
            self.game.set_sprite_ignore_projectile(j, 32);
            self.game.set_sprite_scratch_c(j, 32);
            j as i32
        } else {
            -1
        }
    }
    pub fn chatty_agahnim_draw(&mut self, k: usize, info: &mut PrepCelCoordsRet) {
        const D: [DrawPiece; 16] = [
            (-8, -8, 0x0b82, 2),
            (8, -8, 0x4b82, 2),
            (-8, 8, 0x0ba2, 2),
            (8, 8, 0x4ba2, 2),
            (-8, -8, 0x0b80, 2),
            (8, -8, 0x4b80, 2),
            (-8, 8, 0x0ba0, 2),
            (8, 8, 0x4ba0, 2),
            (-8, -8, 0x0b80, 2),
            (8, -8, 0x4b82, 2),
            (-8, 8, 0x0ba0, 2),
            (8, 8, 0x4ba2, 2),
            (-8, -8, 0x0b82, 2),
            (8, -8, 0x4b80, 2),
            (-8, 8, 0x0ba2, 2),
            (8, 8, 0x4ba0, 2),
        ];
        if self.game.sprite(k).aux4_delay() & 1 != 0 {
            return;
        }
        if self.game.sprite(k).scratch_c() == 0 {
            self.game.drawing_mut().cursor = 0x900;
            self.game.drawing_mut().size_cursor = 0xa60;
        }
        let i = self.game.sprite(k).graphics() as usize * 4;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 4]);
        self.runtime.draw_shadow_custom(self.game, k, 18);
        *info = self.runtime.last_draw_info();
    }
    pub fn sprite_draw_cutscene_agahnim_spell(&mut self, k: usize, info: &PrepCelCoordsRet) {
        const D: [(i8, i8, u8, u8); 28] = [
            (-10, -16, 0xce, 0x06),
            (18, -16, 0xce, 0x06),
            (20, -13, 0x26, 0x06),
            (20, -5, 0x36, 0x06),
            (-12, -13, 0x26, 0x46),
            (-12, -5, 0x36, 0x46),
            (18, 0, 0x26, 0x06),
            (18, 8, 0x36, 0x06),
            (-10, 0, 0x26, 0x46),
            (-10, 8, 0x36, 0x46),
            (-8, 0, 0x22, 0x06),
            (8, 0, 0x22, 0x46),
            (-8, 16, 0x22, 0x86),
            (8, 16, 0x22, 0xc6),
            (-10, -16, 0xce, 0x04),
            (18, -16, 0xce, 0x04),
            (20, -13, 0x26, 0x44),
            (20, -5, 0x36, 0x44),
            (-12, -13, 0x26, 0x04),
            (-12, -5, 0x36, 0x04),
            (18, 0, 0x26, 0x44),
            (18, 8, 0x36, 0x44),
            (-10, 0, 0x26, 0x04),
            (-10, 8, 0x36, 0x04),
            (-8, 0, 0x20, 0x04),
            (8, 0, 0x20, 0x44),
            (-8, 16, 0x20, 0x84),
            (8, 16, 0x20, 0xc4),
        ];
        const B: [u8; 14] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 2, 2, 2];
        self.runtime.cel_allocate_region_a(self.game, 0x38);
        let base = if self.game.scene().frame & 2 == 0 {
            14
        } else {
            0
        };
        let sub = self.game.sprite(k).subtype2();
        if sub == 0 {
            return;
        }
        let mut kn = sub.wrapping_sub(1);
        let end = self.game.sprite(k).subtype();
        let mut t = end.wrapping_add(1) as usize;
        let cel_entry = crate::cel::current_index(self.game);
        loop {
            let d = D[base + t];
            crate::cel::set_plain(
                self.game,
                cel_entry + t,
                info.x.wrapping_add_signed(d.0 as i16) as u8,
                info.y.wrapping_add_signed(d.1 as i16).wrapping_sub(8) as u8,
                d.2,
                d.3 | 0x31,
                B[t],
            );
            kn = kn.wrapping_sub(1);
            if kn == end {
                break;
            }
            t += 1;
        }
    }
}
