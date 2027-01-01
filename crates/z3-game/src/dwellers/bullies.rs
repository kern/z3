//! The bully and his friend.

use super::*;

impl<R: DwellersRuntime> Dwellers<'_, '_, R> {
    pub fn pink_ball_distress(&mut self, k: usize) {
        self.runtime.draw_distress(self.game, k);
    }

    pub fn sprite_pink_ball(&mut self, k: usize) {
        self.body().cel_allocate_defer_to_player(k);
        self.runtime.draw_single_large(self.game, k);
        Mind::new(self.game, self.runtime).ball(
            k,
            &mut |mind, k| Dwellers::of(mind).pink_ball_handle_message(k),
            &mut |mind, k| Dwellers::of(mind).pink_ball_distress(k),
        );
    }

    pub fn bully_draw(&mut self, k: usize) {
        const D: [DrawPiece; 8] = [
            (0, -7, 0x46e0, 2),
            (0, 0, 0x46e2, 2),
            (0, -7, 0x46e0, 2),
            (0, 0, 0x46c4, 2),
            (0, -7, 0x06e0, 2),
            (0, 0, 0x06e2, 2),
            (0, -7, 0x06e0, 2),
            (0, 0, 0x06c4, 2),
        ];
        let i = self.game.sprite(k).scratch_d() as usize * 4
            + self.game.sprite(k).graphics() as usize * 2;
        self.body().cel_allocate_defer_to_player(k);
        self.runtime.draw_multiple(self.game, k, &D[i..i + 2]);
        self.runtime.draw_shadow(self.game, k);
    }

    pub fn sprite_bully(&mut self, k: usize) {
        self.bully_draw(k);
        Mind::new(self.game, self.runtime).bully(
            k,
            &mut |mind, k| Dwellers::of(mind).bully_handle_message(k),
            &mut |mind, k| Dwellers::of(mind).ball_guy_play_bounce_noise(k),
        );
    }
    pub fn sprite_b9_bully_and_pink_ball(&mut self, k: usize) {
        match self.game.sprite(k).subtype2() {
            0 => self.sprite_pink_ball(k),
            1 => self.pink_ball_distress(k),
            2 => self.sprite_bully(k),
            _ => {}
        }
    }
    pub fn spawn_bully(&mut self, k: usize) {
        if let Some((j, x, y, z)) = self.runtime.spawn_dynamic(self.game, k, 0xb9) {
            self.set_sprite_x(j, x);
            self.set_sprite_y(j, y);
            self.game.set_sprite_z(j, z);
            self.game.set_sprite_subtype2(j, 2);
            self.game.set_sprite_head_direction(j, k as u8);
            self.game.set_sprite_ignore_projectile(j, 1);
        }
    }
    pub(super) fn ball_message(&mut self, k: usize, normal: u16, pearl: u16, bounce: bool) {
        if self.game.sprite(k).aux4_delay() != 0 {
            return;
        }
        let msg = if self.game.pack().moon_pearl & 1 != 0 {
            pearl
        } else {
            normal
        };
        if self.body().sprite_show_message_on_contact(k, msg) & 0x100 != 0 {
            self.game
                .set_sprite_velocity_x(k, self.game.sprite(k).velocity_x() ^ 255);
            self.game
                .set_sprite_velocity_y(k, self.game.sprite(k).velocity_y() ^ 255);
            if bounce && self.game.sprite(k).scratch_e() != 0 {
                self.ball_guy_play_bounce_noise(k)
            }
            self.game.set_sprite_aux4_delay(k, 64);
        }
    }
    pub fn pink_ball_handle_message(&mut self, k: usize) {
        self.ball_message(k, 0x15b, 0x15c, true)
    }
    pub fn bully_handle_message(&mut self, k: usize) {
        self.ball_message(k, 0x15d, 0x15e, false)
    }

    pub fn pink_ball_handle_deceleration(&mut self, k: usize) {
        Mind::new(self.game, self.runtime).ball_slows(k);
    }

    pub fn ball_guy_play_bounce_noise(&mut self, k: usize) {
        Mind::new(self.game, self.runtime).ball_sounds(k);
    }
}
