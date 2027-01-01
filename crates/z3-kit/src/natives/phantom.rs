//! Someone's shape that rises from where they fell and flies away as a bat.

use super::Mind;
use z3_engine::fields as at;
use z3_engine::sprite::SpriteHooks;

impl<H: SpriteHooks> Mind<'_, '_, H> {
    /// Rises, and `changes` into a bat in a cloud.
    pub fn phantom_rises(&mut self, k: usize, changes: &mut impl FnMut(&mut Self, usize)) {
        if self.return_if_inactive(k) {
            return;
        }
        self.move_y(k);
        let s = self.game.sprite(k).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(k, s);
        if s & 31 == 0 {
            let yv = self.game.sprite(k).velocity_y().wrapping_sub(1);
            self.game.set_sprite_velocity_y(k, yv);
            if yv == 252 {
                changes(self, k);
            } else if yv == 251 {
                self.game.set_sprite_ai_state(k, 1);
                self.game.set_sprite_main_delay(k, 255);
                self.game.set_sprite_velocity_y(k, (-4i8) as u8);
            }
        }
    }

    /// Circles near the middle of the room for a while, and flies away.
    pub fn phantom_flies(&mut self, k: usize) {
        const GFX: [u8; 4] = [0, 1, 2, 1];
        const XV: [u8; 2] = [32, (-32i8) as u8];
        const YV: [u8; 2] = [16, (-16i8) as u8];
        if self.return_if_inactive(k) {
            return;
        }
        self.game.set_sprite_graphics(
            k,
            GFX[(self.game.get_u8(at::FRAME_COUNTER) >> 2 & 3) as usize],
        );
        if self.game.sprite(k).main_delay() != 0 {
            if self.game.sprite(k).main_delay() < 208 {
                let j = (self.game.sprite(k).head_direction() & 1) as usize;
                let y = self
                    .game
                    .sprite(k)
                    .velocity_y()
                    .wrapping_add(if j != 0 { 255 } else { 1 });
                self.game.set_sprite_velocity_y(k, y);
                if y == YV[j] {
                    self.game.set_sprite_head_direction(
                        k,
                        self.game.sprite(k).head_direction().wrapping_add(1),
                    );
                }
                let j = (self.game.sprite(k).scratch_d() & 1) as usize;
                let x = self
                    .game
                    .sprite(k)
                    .velocity_x()
                    .wrapping_add(if j != 0 { 255 } else { 1 });
                self.game.set_sprite_velocity_x(k, x);
                if x == XV[j] {
                    self.game
                        .set_sprite_scratch_d(k, self.game.sprite(k).scratch_d().wrapping_add(1));
                }
                if x == 0 {
                    self.sfx3(k, 0x1e);
                }
            }
            let x = self.game.get_u16(at::LINK_X_COORD) & 0xff00 | 0x78;
            let y = self.game.get_u16(at::LINK_Y_COORD) & 0xff00 | 0x50;
            let (ptx, pty) = self.aim_at(k, (x, y), 5);
            let xv = self.game.sprite(k).velocity_x();
            let yv = self.game.sprite(k).velocity_y();
            self.game.set_sprite_velocity_x(k, xv.wrapping_add(ptx));
            self.game.set_sprite_velocity_y(k, yv.wrapping_add(pty));
            self.move_xy(k);
            self.game.set_sprite_velocity_x(k, xv);
            self.game.set_sprite_velocity_y(k, yv);
        } else {
            self.move_xy(k);
            if self.game.sprite(k).velocity_x() != 64 {
                self.game
                    .set_sprite_velocity_x(k, self.game.sprite(k).velocity_x().wrapping_add(1));
                self.game
                    .set_sprite_velocity_y(k, self.game.sprite(k).velocity_y().wrapping_sub(1));
            }
        }
    }
}
