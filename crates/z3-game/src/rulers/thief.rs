//! The thief who takes what you carry.

use super::*;

impl<R: RulersRuntime> Rulers<'_, '_, R> {
    pub fn thief_scan_for_booty(&mut self, k: usize) -> Option<usize> {
        for j in (0..16).rev() {
            let t = self.game.sprite(j).kind();
            if self.game.sprite(j).state() != 0 && (t == 0xdc || t == 0xe1 || t == 0xd9) {
                self.thief_target_booty(k, j);
                return Some(j);
            }
        }
        self.game.set_sprite_ai_state(k, 0);
        self.game.set_sprite_main_delay(k, 64);
        None
    }
    pub fn thief_target_booty(&mut self, k: usize, target: usize) {
        if ((k as u8) ^ self.game.scene().frame) & 3 == 0 {
            let (x, y) = self.runtime.project_speed_towards_location(
                self.game,
                k,
                self.sprite_x(target),
                self.sprite_y(target),
                19,
            );
            self.game.set_sprite_velocity_x(k, x);
            self.game.set_sprite_velocity_y(k, y);
        }
        for j in (0..16).rev() {
            let t = self.game.sprite(j).kind();
            if (((j as u8) ^ self.game.scene().frame) & 3 | self.game.sprite(j).aux4_delay()) == 0
                && self.game.sprite(j).state() != 0
                && (t == 0xdc || t == 0xe1 || t == 0xd9)
            {
                self.thief_grab_booty(k, j);
            }
        }
    }
    pub fn thief_grab_booty(&mut self, k: usize, j: usize) {
        if self
            .sprite_x(j)
            .wrapping_sub(self.game.cast().x)
            .wrapping_add(8)
            < 16
            && self
                .sprite_y(j)
                .wrapping_sub(self.game.cast().y)
                .wrapping_add(12)
                < 24
        {
            self.game.set_sprite_state(j, 0);
            const S: [u8; 15] = [
                0xb, 0xa, 0xa, 0xa, 0xb, 0xb, 0xb, 0xb, 0xb, 0xb, 0xb, 0xb, 0x2f, 0x2f, 0xb,
            ];
            let t = self.game.sprite(j).kind().wrapping_sub(0xd8) as usize;
            self.runtime.sfx3_with_pan(self.game, t, S[t]);
            self.game.set_sprite_main_delay(k, 14);
        }
    }
    pub fn thief_check_collision_with_link(&mut self, k: usize) {
        if self.body().sprite_check_damage_to_link_same_layer(k) {
            let (x, y) = self.runtime.project_speed_towards_link(self.game, k, 32);
            self.game.hero_mut().speed_y = y.cast_signed();
            self.game.set_sprite_recoil_y(k, y ^ 255);
            self.game.hero_mut().speed_x = x.cast_signed();
            self.game.set_sprite_recoil_x(k, x ^ 255);
            self.game.hero_mut().knocked_back_for = 4;
            self.game.set_sprite_scratch_f(k, 12);
            self.runtime.sfx2_with_pan(self.game, k, 0xb);
        }
    }
    pub fn thief_spill_items(&mut self, k: usize) {
        const TY: [u8; 4] = [0xd9, 0xe1, 0xdc, 0xd9];
        const X: [i8; 6] = [0, 24, 24, 0, -24, -24];
        const Y: [i8; 6] = [-32, -16, 16, 32, 16, -16];
        self.game.cast_mut().counter = 5;
        loop {
            let kind = self.runtime.random_number(self.game) & 3;
            self.game.cast_mut().temporary = kind;
            let available = match kind {
                1 => self.game.amount(Amount::Arrows),
                2 => self.game.amount(Amount::Bombs),
                _ => self.game.amount(Amount::Money),
            };
            if available == 0 {
                return;
            }
            let Some(j) = self
                .runtime
                .spawn_dynamic_ex(self.game, k, TY[kind as usize], 7)
            else {
                return;
            };
            match kind {
                1 => self.game.add_amount(Amount::Arrows, -1),
                2 => self.game.add_amount(Amount::Bombs, -1),
                _ => self.game.add_amount(Amount::Money, -1),
            }
            self.set_sprite_x(j, self.game.hero().x);
            self.set_sprite_y(j, self.game.hero().y);
            let i = self.game.cast().counter as usize;
            self.game.set_sprite_velocity_z(j, 24);
            self.game.set_sprite_velocity_x(j, X[i] as u8);
            self.game.set_sprite_velocity_y(j, Y[i] as u8);
            self.game.set_sprite_aux4_delay(j, 32);
            self.game.set_sprite_head_direction(j, 1);
            self.game.set_sprite_stunned(j, 255);
            let t = (i as u8).wrapping_sub(1);
            self.game.cast_mut().counter = t;
            if (t as i8) < 0 {
                break;
            }
        }
    }

    pub fn thief_draw(&mut self, k: usize) {
        const D: [DrawPiece; 24] = [
            (0, -6, 0x0000, 2),
            (0, 0, 0x0006, 2),
            (0, -6, 0x0000, 2),
            (0, 0, 0x4006, 2),
            (0, -6, 0x0000, 2),
            (0, 0, 0x0020, 2),
            (0, -7, 0x0004, 2),
            (0, 0, 0x0022, 2),
            (0, -7, 0x0004, 2),
            (0, 0, 0x4022, 2),
            (0, -7, 0x0004, 2),
            (0, 0, 0x0024, 2),
            (0, -8, 0x0002, 2),
            (0, 0, 0x000a, 2),
            (0, -7, 0x0002, 2),
            (0, 0, 0x000e, 2),
            (0, -7, 0x0002, 2),
            (0, 0, 0x000a, 2),
            (0, -8, 0x4002, 2),
            (0, 0, 0x400a, 2),
            (0, -7, 0x4002, 2),
            (0, 0, 0x400e, 2),
            (0, -7, 0x4002, 2),
            (0, 0, 0x400a, 2),
        ];
        let i = self.game.sprite(k).graphics() as usize * 2;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 2]);
        if self.game.sprite(k).pause() == 0 {
            let j = self.game.sprite(k).head_direction() as usize;
            const CH: [u8; 4] = [2, 2, 0, 4];
            const FL: [u8; 4] = [0x40, 0, 0, 0];
            self.runtime
                .set_current_cel_char_flags(self.game, CH[j], FL[j]);
            self.runtime.draw_shadow(self.game, k);
        }
    }

    pub fn sprite_c4_thief(&mut self, k: usize) {
        self.thief_draw(k);
        Mind::new(self.game, self.runtime).thief(
            k,
            &mut |mind, k| Rulers::of(mind).thief_check_collision_with_link(k),
            &mut |mind, k| Rulers::of(mind).thief_spill_items(k),
            &mut |mind, k| Rulers::of(mind).thief_scan_for_booty(k),
        );
    }
}
