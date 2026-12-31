use super::Mind;
use z3_engine::fields as at;
use z3_engine::numbers::Amount;
use z3_engine::sprite::SpriteHooks;
use z3_engine::sprite_state::SpriteField;

impl<H: SpriteHooks> Mind<'_, '_, H> {
    /// Lies there, blinks and vanishes, or is taken.
    pub fn pickup(
        &mut self,
        k: usize,
        splashes: &mut impl FnMut(&mut Self, usize) -> Option<usize>,
    ) {
        if self.return_if_inactive(k) {
            return;
        }
        self.move_z(k);
        self.move_xy(k);
        if self.game.sprite(k).aux3_delay() == 0 {
            self.check_tile_collision2(k);
            self.bounce_off_wall(k);
        }
        self.game
            .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(2));
        if (self.game.sprite(k).z() as i8) < 0 {
            self.game.set_sprite_z(k, 0);
            self.game
                .set_sprite_velocity_x(k, ((self.game.sprite(k).velocity_x() as i8) >> 1) as u8);
            self.game
                .set_sprite_velocity_y(k, ((self.game.sprite(k).velocity_y() as i8) >> 1) as u8);
            let rebound = 0u8.wrapping_sub(self.game.sprite(k).velocity_z()) >> 1;
            if rebound < 9 {
                self.game.set_sprite_velocity_z(k, 0);
                self.game.set_sprite_velocity_x(k, 0);
                self.game.set_sprite_velocity_y(k, 0);
            } else {
                self.game.set_sprite_velocity_z(k, rebound);
                let tile = self.game.sprite(k).scratch_i();
                if tile == 8 || tile == 9 {
                    self.game.set_sprite_velocity_z(k, 0);
                    if let Some(j) = splashes(self, k)
                        && self.game.sprite(k).flags3() & 0x20 != 0
                    {
                        let x = u16::from_le_bytes([
                            self.game.sprite(j).x_low(),
                            self.game.sprite(j).x_high(),
                        ])
                        .wrapping_sub(4);
                        let y = u16::from_le_bytes([
                            self.game.sprite(j).y_low(),
                            self.game.sprite(j).y_high(),
                        ])
                        .wrapping_sub(4);
                        self.set_sprite_x(j, x);
                        self.set_sprite_y(j, y);
                    }
                } else if self.game.sprite(k).kind() >= 0xe4
                    && self.game.get_u8(at::PLAYER_IS_INDOORS) != 0
                {
                    self.sfx2(k, 5);
                }
            }
        }
        if self.handle_dragging_by_ancilla(k) {
            return;
        }
        self.check_absorption_by_player(k);
    }

    /// Bounces out of a tree and lies there for a while.
    pub fn apple(&mut self, k: usize) {
        let a = self.game.sprite(k).scratch_a();
        if self.return_if_inactive(k) {
            return;
        }
        if a == 0 {
            self.game.set_sprite_state(k, 0);
            return;
        }
        self.move_xyz(k);
        if self.check_damage_to_link(k) {
            self.sfx3(k, 0x0b);
            self.game.add_amount(Amount::HealthRefill, 8);
            self.game.set_sprite_state(k, 0);
            return;
        }
        if self.game.get_u8(at::FRAME_COUNTER) & 1 == 0 {
            self.game.set_sprite_scratch_a(k, a.wrapping_sub(1));
        }
        if self.game.sprite(k).z().wrapping_sub(1) as i8 >= 0 {
            self.game
                .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(1));
            return;
        }
        self.game.set_sprite_z(k, 0);
        let zv = self.game.sprite(k).signed_field(SpriteField::VelocityZ);
        let rebound = if zv < 0 {
            (zv.wrapping_neg() as u8) >> 1
        } else {
            0
        };
        self.game.set_sprite_velocity_z(k, rebound);
        self.game.sprite_mut(k).approach_velocity(0, 0);
    }
}
