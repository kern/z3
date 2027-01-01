//! What lies there to be taken.

use crate::natives::Mind;
use z3_engine::characters::sprite::SpriteHooks;
use z3_engine::characters::sprite_state::SpriteField;
use z3_engine::state::numbers::Amount;

impl<H: SpriteHooks> Mind<'_, '_, H> {
    /// Lies there, blinks and vanishes, or is taken. Something that `clinks` is
    /// heard when it falls on a floor indoors.
    pub fn pickup(
        &mut self,
        k: usize,
        clinks: bool,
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
                } else if clinks && self.game.scene().indoors != 0 {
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
        if self.game.scene().frame & 1 == 0 {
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

    /// Floats down like a leaf, and lies there to be taken.
    pub fn falling_heart(&mut self, k: usize) {
        if self.return_if_inactive(k) {
            return;
        }
        self.check_absorption_by_player(k);
        if self.game.sprite(k).state() == 0 && self.misc_bug_fixes_enabled() {
            return;
        }
        if self.handle_dragging_by_ancilla(k) {
            return;
        }
        self.move_xy(k);
        self.move_z(k);
        if (self.game.sprite(k).z() as i8) < 0 {
            self.game.set_sprite_z(k, 0);
            self.game
                .set_sprite_ai_state(k, self.game.sprite(k).ai_state().wrapping_add(1));
            self.game.set_sprite_graphics(k, 0);
        }
        let mut flags = self.game.sprite(k).cel_flags() & !0x40;
        if (self.game.sprite(k).velocity_x() as i8) >= 0 {
            flags |= 0x40;
        }
        self.game.set_sprite_cel_flags(k, flags);
        match self.game.sprite(k).ai_state().min(3) {
            0 => {
                self.game.set_sprite_ai_state(k, 1);
                self.game.set_sprite_main_delay(k, 18);
                self.game.set_sprite_velocity_z(k, 20);
                self.game.set_sprite_graphics(k, 1);
                self.game.set_sprite_scratch_d(k, 0);
            }
            1 => {
                if self.game.sprite(k).main_delay() != 0 {
                    self.game
                        .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(1));
                } else {
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_sprite_velocity_z(k, 253);
                    self.game.set_sprite_velocity_x(k, 0);
                }
            }
            2 if self.game.sprite(k).main_delay() == 0 => {
                let d = self.game.sprite(k).scratch_d();
                let accel = [1u8, 0xff][usize::from(d & 1)];
                let xv = self.game.sprite(k).velocity_x().wrapping_add(accel);
                self.game.set_sprite_velocity_x(k, xv);
                if xv == [10u8, (-10i8) as u8][usize::from(d & 1)] {
                    self.game.set_sprite_scratch_d(k, d.wrapping_add(1));
                    self.game.set_sprite_main_delay(k, 8);
                }
            }
            3 => {
                self.game.set_sprite_velocity_z(k, 0);
                self.game.set_sprite_velocity_x(k, 0);
                self.game.set_sprite_velocity_y(k, 0);
            }
            _ => {}
        }
    }
}
