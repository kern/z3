//! The monkey who works for money.

use super::*;

impl<R: DwellersRuntime> Dwellers<'_, '_, R> {
    pub fn kiki_draw(&mut self, k: usize) -> bool {
        const TRANSFER: [u8; 32] = [
            0x20, 0xc0, 0x20, 0xc0, 0, 0xa0, 0, 0xa0, 0x40, 0x80, 0x40, 0x60, 0x40, 0x80, 0x40,
            0x60, 0, 0, 0xfa, 0xff, 0x20, 0, 0, 2, 0, 0, 0, 0, 0x22, 0, 0, 2,
        ];
        const A: [DrawPiece; 32] = [
            (0, -6, 0x0020, 2),
            (0, 0, 0x0022, 2),
            (0, -6, 0x0020, 2),
            (0, 0, 0x4022, 2),
            (0, -6, 0x0020, 2),
            (0, 0, 0x0022, 2),
            (0, -6, 0x0020, 2),
            (0, 0, 0x4022, 2),
            (-1, -6, 0x0020, 2),
            (0, 0, 0x0022, 2),
            (-1, -6, 0x0020, 2),
            (0, 0, 0x0022, 2),
            (1, -6, 0x4020, 2),
            (0, 0, 0x4022, 2),
            (1, -6, 0x4020, 2),
            (0, 0, 0x4022, 2),
            (0, -6, 0x01ce, 2),
            (0, 0, 0x01ee, 2),
            (0, -6, 0x01ce, 2),
            (0, 0, 0x01ee, 2),
            (0, -6, 0x41ce, 2),
            (0, 0, 0x41ee, 2),
            (0, -6, 0x41ce, 2),
            (0, 0, 0x41ee, 2),
            (-1, -6, 0x01ce, 2),
            (0, 0, 0x01ec, 2),
            (-1, -6, 0x41ce, 2),
            (0, 0, 0x01ec, 2),
            (1, -6, 0x41ce, 2),
            (0, 0, 0x41ec, 2),
            (1, -6, 0x01ce, 2),
            (0, 0, 0x41ec, 2),
        ];
        const B: [DrawPiece; 12] = [
            (0, -6, 0x01ca, 0),
            (8, -6, 0x41ca, 0),
            (0, 2, 0x01da, 0),
            (8, 2, 0x41da, 0),
            (0, 10, 0x01cb, 0),
            (8, 10, 0x41cb, 0),
            (0, -6, 0x01db, 0),
            (8, -6, 0x41db, 0),
            (0, 2, 0x01cc, 0),
            (8, 2, 0x41cc, 0),
            (0, 10, 0x01dc, 0),
            (8, 10, 0x41dd, 0),
        ];
        let d = self.game.sprite(k).scratch_d();
        if d < 8 {
            let j = d as usize * 2 + self.game.sprite(k).graphics() as usize;
            at::put_low(
                TRANSFER[j * 2],
                &mut self.game.motion_mut().companion_picture,
            );
            at::put_low(
                TRANSFER[j * 2 + 1],
                &mut self.game.motion_mut().companion_picture_below,
            );
            self.runtime
                .draw_multiple(self.game, k, &A[j * 2..j * 2 + 2]);
        } else {
            let i = self.game.sprite(k).graphics() as usize * 6;
            // Off the picture it can be in a pose that it does not have.
            let pose = B.get(i..i + 6).unwrap_or_default();
            self.runtime.draw_multiple(self.game, k, pose);
        }
        if self.game.sprite(k).pause() == 0 {
            self.runtime.draw_shadow(self.game, k);
        }
        let x = self.game.cast().x.wrapping_sub(self.game.camera().back_x);
        let y = self
            .game
            .cast()
            .y
            .wrapping_sub(self.game.camera().back_y)
            .wrapping_sub(u16::from(self.game.sprite(k).z()));
        (x | y) & 0xff00 != 0
    }

    pub fn kiki_flee(&mut self, k: usize) {
        let mut flag = self.kiki_draw(k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        if self.game.sprite(k).z() == 0
            && self.game.cast().x.wrapping_sub(0xc98) < 0xd0
            && self.game.cast().y.wrapping_sub(0x6a5) < 0xd0
        {
            flag = true;
        }
        if flag {
            self.game.set_sprite_state(k, 0);
        }
        self.game.set_sprite_signed_field(
            k,
            SpriteField::VelocityZ,
            self.game
                .sprite(k)
                .signed_field(SpriteField::VelocityZ)
                .wrapping_sub(2),
        );
        self.body().sprite_move_xyz(k);
        if self.game.sprite(k).signed_field(SpriteField::Z) < 0 {
            self.game.set_sprite_z(k, 0);
            let z = self.runtime.random(self.game) & 15 | 16;
            self.game.set_sprite_velocity_z(k, z);
        }
        let (yv, xv) = self.runtime.project_speed(self.game, k, 0xcf5, 0x6fe, 16);
        let xx = xv.wrapping_mul(2);
        let yy = yv.wrapping_mul(2);
        self.game
            .set_sprite_signed_field(k, SpriteField::VelocityX, xx);
        self.game
            .set_sprite_signed_field(k, SpriteField::VelocityY, yy);
        self.game.companion_mut().said &= !3;
        let ax = xv.unsigned_abs();
        let ay = yv.unsigned_abs();
        self.game.set_sprite_scratch_d(
            k,
            if ax >= ay {
                ((xx as u8) >> 7) ^ 3
            } else {
                ((yy as u8) >> 7) ^ 1
            },
        );
        self.game
            .set_sprite_graphics(k, self.game.scene().frame >> 3 & 1);
    }

    pub fn kiki_offer_initial_service(&mut self, k: usize) {
        if self.game.sprite(k).ai_state().wrapping_sub(2) < 0x80 {
            self.kiki_draw(k);
        }
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        self.body().sprite_move_xyz(k);
        self.game.set_sprite_signed_field(
            k,
            SpriteField::VelocityZ,
            self.game
                .sprite(k)
                .signed_field(SpriteField::VelocityZ)
                .wrapping_sub(1),
        );
        if self.game.sprite(k).signed_field(SpriteField::Z) < 0 {
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityZ, 0);
            self.game.set_sprite_z(k, 0);
        }
        self.game
            .set_sprite_graphics(k, self.game.scene().frame >> 3 & 1);
        match self.game.sprite(k).ai_state() {
            0 => {
                self.runtime.show_message(self.game, 0x11e);
                self.game.set_sprite_ai_state(k, 1);
            }
            1 => {
                if self.mind().hears_yes() && self.shop_item_handle_cost(10) {
                    self.runtime.show_message(self.game, 0x11f);
                    self.game.companion_mut().said |= 3;
                    self.game.set_sprite_state(k, 0);
                } else {
                    self.runtime.show_message(self.game, 0x120);
                    self.game.companion_mut().said &= !3;
                    self.game.companion_mut().kind = 0;
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.hero_mut().is_held = self.game.hero().is_held.wrapping_add(1);
                }
            }
            2 => {
                self.game.set_sprite_ai_state(k, 3);
                let (y, x) = self.runtime.project_speed(self.game, k, 0xc45, 0x6fe, 9);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityY, y);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityX, x);
                self.game.set_sprite_scratch_d(k, ((x as u8) >> 7) ^ 3);
                self.game.set_sprite_main_delay(k, 32);
            }
            3 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 4);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityZ, 16);
                    self.game.set_sprite_main_delay(k, 16);
                }
            }
            4 if self.game.sprite(k).main_delay() == 0 && self.game.sprite(k).z() == 0 => {
                self.game.set_sprite_state(k, 0);
                self.game.hero_mut().is_held = 0;
            }
            _ => {}
        }
    }

    pub fn kiki_offer_entrance_service(&mut self, k: usize) {
        self.kiki_draw(k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        self.body().sprite_move_xyz(k);
        self.game.set_sprite_signed_field(
            k,
            SpriteField::VelocityZ,
            self.game
                .sprite(k)
                .signed_field(SpriteField::VelocityZ)
                .wrapping_sub(1),
        );
        if self.game.sprite(k).signed_field(SpriteField::Z) < 0 {
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityZ, 0);
            self.game.set_sprite_z(k, 0);
        }
        let state = self.game.sprite(k).ai_state();
        match state {
            0 => {
                self.runtime.show_message(self.game, 0x11b);
                self.game.set_sprite_ai_state(k, 1);
            }
            1 => {
                if !self.mind().hears_yes() || !self.shop_item_handle_cost(100) {
                    self.runtime.show_message(self.game, 0x11c);
                    self.game.set_sprite_subtype2(k, 3);
                } else {
                    self.runtime.show_message(self.game, 0x11d);
                    self.game.hero_mut().is_held = self.game.hero().is_held.wrapping_add(1);
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_sprite_scratch_d(k, 0);
                }
            }
            2 | 4 | 6 => {
                const X: [u16; 3] = [0xf4f, 0xf70, 0xf5d];
                const Y: [u16; 3] = [0x661, 0x64c, 0x624];
                self.game
                    .set_sprite_graphics(k, self.game.scene().frame >> 3 & 1);
                let j = (state as usize / 2) - 1;
                if (X[j]
                    .wrapping_sub(self.game.sprite(k).x_low() as u16)
                    .wrapping_add(2) as u8)
                    < 4
                    && (Y[j]
                        .wrapping_sub(self.game.sprite(k).y_low() as u16)
                        .wrapping_add(2) as u8)
                        < 4
                {
                    self.game.set_sprite_ai_state(k, state + 1);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, 0);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, 0);
                    self.game.set_sprite_aux1_delay(k, 32);
                    self.runtime.queue_sfx2(self.game, k, 0x21);
                } else {
                    let (y, x) = self.runtime.project_speed(self.game, k, X[j], Y[j], 9);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, x);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, y);
                }
            }
            3 | 5 => {
                if self.game.sprite(k).aux1_delay() == 0 {
                    let z = [32, 28][((state >> 1) & 1) as usize];
                    self.game.set_sprite_velocity_z(k, z);
                    self.game.set_sprite_ai_state(k, state + 1);
                    self.runtime.queue_sfx2(self.game, k, 0x20);
                    self.game
                        .set_sprite_scratch_d(k, ((state + 1) >> 1 & 1) | 4);
                } else {
                    self.game.set_sprite_scratch_d(k, (state >> 1 & 1) | 6);
                    self.game
                        .set_sprite_graphics(k, self.game.scene().frame >> 3 & 1);
                }
            }
            7 => {
                self.game
                    .set_sprite_graphics(k, self.game.scene().frame >> 3 & 1);
                if self.game.sprite(k).z() != 0 || self.game.sprite(k).main_delay() != 0 {
                    return;
                }
                let j = self.game.sprite(k).scratch_a() as usize;
                self.game.set_sprite_scratch_a(k, (j as u8).wrapping_add(1));
                let t = [2u8, 1, 0xff][j];
                if t as i8 >= 0 {
                    self.game.set_sprite_scratch_d(k, t);
                    self.game.set_sprite_main_delay(k, [82, 0][j]);
                    self.game.set_sprite_signed_field(
                        k,
                        SpriteField::VelocityX,
                        [0, 0, -9, 9][t as usize],
                    );
                    self.game.set_sprite_signed_field(
                        k,
                        SpriteField::VelocityY,
                        [-9, 9, 0, 0][t as usize],
                    );
                } else {
                    self.game.set_sprite_ai_state(k, 8);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, 0);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, 0);
                    self.game.area_mut().special_entrance = 1;
                    self.game.scene_mut().substep = 0;
                    at::put_low(0, &mut self.game.sequence_mut().counter);
                    self.game.set_sprite_scratch_d(k, 0);
                    self.game.hero_mut().is_held = 0;
                }
            }
            8 => {
                self.game.set_sprite_scratch_d(k, 8);
                self.game.set_sprite_graphics(k, 0);
                let z = (self.runtime.random(self.game) & 15) + 16;
                self.game.set_sprite_velocity_z(k, z);
                self.game.set_sprite_ai_state(k, 9);
            }
            9 if self.game.sprite(k).signed_field(SpriteField::VelocityZ) < 0
                && self.game.sprite(k).z() == 0 =>
            {
                self.game.set_sprite_ai_state(k, 10);
                self.runtime.queue_sfx3(self.game, k, 0x25);
            }
            _ => {}
        }
    }
    pub fn sprite_b6_kiki(&mut self, k: usize) {
        match self.game.sprite(k).subtype2() {
            0 => self.runtime.kiki_lying_in_wait(self.game, k),
            1 => self.kiki_offer_entrance_service(k),
            2 => self.kiki_offer_initial_service(k),
            3 => self.kiki_flee(k),
            _ => {}
        }
    }
}
