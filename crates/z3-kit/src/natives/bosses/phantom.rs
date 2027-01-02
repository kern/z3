//! Someone's shape that rises from where they fell and flies away as a bat.

use crate::natives::Mind;
use z3_engine::characters::sprite::SpriteHooks;

impl<H: SpriteHooks> Mind<'_, '_, H> {
    /// Rises, and `changes` into a bat in a cloud.
    pub fn phantom_rises(&mut self, k: usize, changes: &mut impl FnMut(&mut Self, usize)) {
        /// Turns until it is a little faster. At the first speed it changes, and
        /// at the next it flies.
        const FASTER: u8 = 32;
        const CHANGES: i8 = -4;
        const FLIES: i8 = -5;
        const CIRCLES: u8 = u8::MAX;
        if self.return_if_inactive(k) {
            return;
        }
        self.move_y(k);
        let s = self.game.sprite(k).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(k, s);
        if s.is_multiple_of(FASTER) {
            let yv = self.game.sprite(k).velocity_y().wrapping_sub(1);
            self.game.set_sprite_velocity_y(k, yv);
            if yv.cast_signed() == CHANGES {
                changes(self, k);
            } else if yv.cast_signed() == FLIES {
                self.game.set_sprite_ai_state(k, 1);
                self.game.set_sprite_main_delay(k, CIRCLES);
                self.game.set_sprite_velocity_y(k, CHANGES.cast_unsigned());
            }
        }
    }

    /// Circles near the middle of the room for a while, and flies away.
    pub fn phantom_flies(&mut self, k: usize) {
        const GFX: [u8; 4] = [0, 1, 2, 1];
        const XV: [u8; 2] = [32, (-32i8) as u8];
        const YV: [u8; 2] = [16, (-16i8) as u8];
        /// Turns that a picture stays, and that are left when it begins to circle.
        const STAYS: u8 = 4;
        const CIRCLES: u8 = 208;
        const FASTER: [i8; 2] = [1, -1];
        const FLAPS: u8 = 0x1e;
        /// The middle of its way, on the hero's screen, and how it is drawn there.
        const MIDDLE: (u8, u8) = (0x78, 0x50);
        const PULL: u8 = 5;
        const FASTEST: u8 = 64;
        if self.return_if_inactive(k) {
            return;
        }
        self.game.set_sprite_graphics(
            k,
            GFX[usize::from(self.game.scene().frame / STAYS) % GFX.len()],
        );
        if self.game.sprite(k).main_delay() != 0 {
            if self.game.sprite(k).main_delay() < CIRCLES {
                let j = (self.game.sprite(k).head_direction() & 1) as usize;
                let y = self
                    .game
                    .sprite(k)
                    .velocity_y()
                    .wrapping_add_signed(FASTER[j]);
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
                    .wrapping_add_signed(FASTER[j]);
                self.game.set_sprite_velocity_x(k, x);
                if x == XV[j] {
                    self.game
                        .set_sprite_scratch_d(k, self.game.sprite(k).scratch_d().wrapping_add(1));
                }
                if x == 0 {
                    self.sfx3(k, FLAPS);
                }
            }
            let [_, across] = self.game.hero().x.to_le_bytes();
            let [_, down] = self.game.hero().y.to_le_bytes();
            let x = u16::from_le_bytes([MIDDLE.0, across]);
            let y = u16::from_le_bytes([MIDDLE.1, down]);
            let (ptx, pty) = self.aim_at(k, (x, y), PULL);
            let xv = self.game.sprite(k).velocity_x();
            let yv = self.game.sprite(k).velocity_y();
            self.game.set_sprite_velocity_x(k, xv.wrapping_add(ptx));
            self.game.set_sprite_velocity_y(k, yv.wrapping_add(pty));
            self.move_xy(k);
            self.game.set_sprite_velocity_x(k, xv);
            self.game.set_sprite_velocity_y(k, yv);
        } else {
            self.move_xy(k);
            if self.game.sprite(k).velocity_x() != FASTEST {
                self.game
                    .set_sprite_velocity_x(k, self.game.sprite(k).velocity_x().wrapping_add(1));
                self.game
                    .set_sprite_velocity_y(k, self.game.sprite(k).velocity_y().wrapping_sub(1));
            }
        }
    }
}
