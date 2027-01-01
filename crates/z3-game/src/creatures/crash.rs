//! The crash into the pyramid.

use super::*;

impl<R: CreaturesRuntime> Creatures<'_, '_, R> {
    pub fn sprite_bat_crash(&mut self, k: usize) {
        const XP: [u16; 4] = [0x7dc, 0x7f0, 0x820, 0x818];
        const YP: [u16; 4] = [0x62e, 0x636, 0x630, 0x5e0];
        const DELAY: [u8; 5] = [4, 3, 4, 6, 0];
        self.retreat_bat_draw(k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        self.body().sprite_move_xy(k);
        self.bat_crash_draw_hardcoded_garbage(k);
        self.game.camera_mut().shake_y = 0;
        let shake = self.game.sprite(k).aux3_delay();
        if shake != 0 {
            if shake == 1 {
                self.game.sounds_mut().ambient = 5;
            }
            self.game.camera_mut().shake_y = if shake & 1 != 0 { 1 } else { u16::MAX };
        }
        if self.game.sprite(k).main_delay() == 0 {
            let gfx = self.game.sprite(k).graphics().wrapping_add(1) & 3;
            self.game.set_sprite_graphics(k, gfx);
            if gfx == 0 && self.game.sprite(k).ai_state() < 2 {
                self.runtime.sfx2_with_pan(self.game, k, 3);
            }
            let d = usize::from(self.game.sprite(k).scratch_d());
            self.game.set_sprite_main_delay(k, DELAY[d]);
        }
        match self.game.sprite(k).ai_state() {
            0 | 1 => {
                let mut j = usize::from(self.game.sprite(k).scratch_a());
                if self.game.sprite(k).ai_state() == 0 {
                    let x = self.game.cast().x;
                    if XP[j] < x {
                        if j >= 2 {
                            self.game.set_sprite_ai_state(k, 1);
                            self.game.set_sprite_aux1_delay(k, 208);
                        }
                        self.game.set_sprite_scratch_a(k, (j + 1) as u8);
                        self.game.set_sprite_scratch_d(
                            k,
                            self.game.sprite(k).scratch_d().wrapping_add(1),
                        );
                    }
                } else if self.game.sprite(k).aux1_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 2);
                    self.runtime.sfx3_with_pan(self.game, k, 0x26);
                    self.game
                        .set_sprite_scratch_d(k, self.game.sprite(k).scratch_d().wrapping_add(1));
                    self.set_sprite_x(k, 0x7e8);
                    self.set_sprite_y(k, 0x5e0);
                    self.game.set_sprite_velocity_x(k, 0);
                    self.game.set_sprite_velocity_y(k, 64);
                    self.game.set_sprite_aux1_delay(k, 45);
                    return;
                } else {
                    if self.game.scene().frame & 3 == 0 {
                        self.game.set_sprite_velocity_x(
                            k,
                            self.game.sprite(k).velocity_x().wrapping_sub(1),
                        );
                    }
                    j = usize::from(self.game.sprite(k).scratch_a());
                }
                if self.game.scene().frame & 7 == 0 {
                    let yv = if YP[j] >= self.game.cast().y {
                        1
                    } else {
                        u8::MAX
                    };
                    self.game.set_sprite_velocity_y(
                        k,
                        self.game.sprite(k).velocity_y().wrapping_add(yv),
                    );
                }
                if self.game.scene().frame & 15 == 0 {
                    self.game
                        .set_sprite_velocity_x(k, self.game.sprite(k).velocity_x().wrapping_add(1));
                }
            }
            2 => {
                let delay = self.game.sprite(k).aux1_delay();
                if delay == 0 {
                    self.game.set_sprite_velocity_y(k, 0);
                    self.game.set_sprite_aux1_delay(k, 96);
                    self.game.set_sprite_ai_state(k, 3);
                }
                if delay == 9 {
                    self.bat_crash_spawn_debris(k);
                    self.runtime.create_pyramid_hole(self.game);
                }
            }
            3 if self.game.sprite(k).aux1_delay() == 0 => {
                self.game.set_sprite_state(k, 0);
                self.game.area_mut().load_step = self.game.area().load_step.wrapping_add(1);
            }
            _ => {}
        }
    }

    pub fn sprite_spawn_bat_crash_cutscene(&mut self) {
        if let Some(j) = self.runtime.spawn_dynamic(self.game, 0, 0x37) {
            self.game.set_sprite_velocity_y(j, 0);
            self.game.set_sprite_scratch_b(j, 0);
            self.game.set_sprite_scratch_d(j, 0);
            self.game.set_sprite_floor(j, 0);
            self.game.set_sprite_subtype2(j, 1);
            self.game.set_sprite_flags2(j, 1);
            self.game.set_sprite_flags3(j, 1);
            self.game.set_sprite_cel_flags(j, 1);
            self.set_sprite_x(j, 0x7cc);
            self.set_sprite_y(j, 0x632);
            self.game.set_sprite_deflection_bits(j, 0x80);
        }
    }

    pub fn bat_crash_draw_hardcoded_garbage(&mut self, _k: usize) {
        const O: [(i8, i8, u8, u8, u8); 8] = [
            (104, -105, 0x57, 1, 2),
            (120, -105, 0x57, 1, 2),
            (-120, -105, 0x57, 1, 2),
            (104, -89, 0x57, 1, 2),
            (120, -89, 0x57, 1, 2),
            (-120, -89, 0x57, 1, 2),
            (101, -112, 0x57, 1, 2),
            (-117, -112, 0x57, 1, 2),
        ];
        for (i, &(x, y, character, flags, _)) in O.iter().enumerate() {
            self.game.cels_mut().entries.0[76 + i] = CelEnt {
                x: x as u8,
                y: y as u8,
                charnum: character,
                flags,
            };
        }
        // C writes nine bytewise-extended entries, but only eight base entries.
        self.game.cels_mut().sizes.0[76..85].fill(2);
    }

    pub fn bat_crash_spawn_debris(&mut self, k: usize) {
        const X: [i8; 30] = [
            -8, 0, 8, 16, 24, 32, -8, 0, 8, 16, 24, 32, -8, 0, 8, 16, 24, 32, -8, 0, 8, 16, 24, 32,
            -8, 0, 8, 16, 24, 32,
        ];
        const Y: [i8; 30] = [
            48, 48, 48, 48, 48, 48, 40, 40, 40, 40, 40, 40, 32, 32, 32, 32, 32, 32, 24, 24, 24, 24,
            24, 24, 16, 16, 16, 16, 16, 16,
        ];
        const XV: [i8; 30] = [
            -30, -25, -8, 8, 25, 30, -50, -45, -20, 20, 45, 50, -50, -35, -25, 25, 35, 50, -45,
            -50, -60, 60, 50, 45, -30, -35, -40, 40, 35, 30,
        ];
        const YV: [i8; 30] = [
            2, 5, 10, 10, 5, 2, 5, 20, 30, 30, 20, 5, 10, 30, 40, 40, 30, 10, -20, -40, -60, -60,
            -40, -20, -10, -20, -40, -40, -20, -10,
        ];
        for i in (0..30).rev() {
            self.runtime
                .garnish_spawn_pyramid_debris(self.game, X[i], Y[i], XV[i], YV[i]);
        }
        self.game.set_sprite_aux3_delay(k, 32);
    }

    pub fn retreat_bat_draw(&mut self, k: usize) {
        const D: [(i8, i8, u16, u8); 18] = [
            (0, 0, 0x044b, 0),
            (5, -4, 0x045b, 0),
            (-2, -4, 0x0464, 2),
            (-2, -4, 0x0449, 2),
            (-8, -9, 0x046c, 2),
            (8, -9, 0x446c, 2),
            (-8, -7, 0x044c, 2),
            (8, -7, 0x444c, 2),
            (-8, -9, 0x0444, 2),
            (8, -9, 0x4444, 2),
            (-8, -8, 0x0462, 2),
            (8, -8, 0x4462, 2),
            (-8, -7, 0x0460, 2),
            (8, -7, 0x4460, 2),
            (0, 0, 0x044e, 2),
            (16, 0, 0x444e, 2),
            (0, 16, 0x046e, 2),
            (16, 16, 0x446e, 2),
        ];
        const OFF: [usize; 20] = [
            0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 6, 6, 8, 10, 12, 10, 14, 14, 14, 14,
        ];
        const COUNT: [usize; 20] = [1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 4, 4, 4, 4];
        self.game.drawing_mut().cursor = 0x960;
        self.game.drawing_mut().size_cursor = 0xa78;
        let j = usize::from(self.game.sprite(k).scratch_d()) * 4
            + usize::from(self.game.sprite(k).graphics());
        self.runtime
            .draw_multiple(self.game, k, &D[OFF[j]..OFF[j] + COUNT[j]]);
    }

    pub fn garnish_spawn_pyramid_debris(&mut self, x: i8, y: i8, xv: i8, yv: i8) {
        let k = self.runtime.garnish_alloc_force(self.game);
        self.game.sounds_mut().effect_b = 3;
        self.game.sounds_mut().effect_a = 31;
        self.game.sounds_mut().ambient = 5;
        self.game.set_garnish_kind(k, 19);
        self.game.set_garnish_active_marker(19);
        self.game.set_garnish_x_low(k, 232u8.wrapping_add(x as u8));
        self.game.set_garnish_y_low(k, 96u8.wrapping_add(y as u8));
        self.game.set_garnish_x_velocity(k, xv as u8);
        self.game.set_garnish_y_velocity(k, yv as u8);
        let delay = (self.runtime.random_number(self.game) & 31).wrapping_add(48);
        self.game.set_garnish_countdown(k, delay);
    }
}
