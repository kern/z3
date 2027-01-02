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
        /// Slower than this it does not bounce.
        const BOUNCES: u8 = 9;
        /// The engine's numbers of deep and shallow water.
        const WATER: [u8; 2] = [8, 9];
        /// What is small is not in the middle of its tile.
        const IS_SMALL: u8 = 0x20;
        const ASIDE: u16 = 4;
        const CLINKS: u8 = 5;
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
            if rebound < BOUNCES {
                self.game.set_sprite_velocity_z(k, 0);
                self.game.set_sprite_velocity_x(k, 0);
                self.game.set_sprite_velocity_y(k, 0);
            } else {
                self.game.set_sprite_velocity_z(k, rebound);
                let tile = self.game.sprite(k).scratch_i();
                if WATER.contains(&tile) {
                    self.game.set_sprite_velocity_z(k, 0);
                    if let Some(j) = splashes(self, k)
                        && self.game.sprite(k).flags3() & IS_SMALL != 0
                    {
                        let x = u16::from_le_bytes([
                            self.game.sprite(j).x_low(),
                            self.game.sprite(j).x_high(),
                        ])
                        .wrapping_sub(ASIDE);
                        let y = u16::from_le_bytes([
                            self.game.sprite(j).y_low(),
                            self.game.sprite(j).y_high(),
                        ])
                        .wrapping_sub(ASIDE);
                        self.set_sprite_x(j, x);
                        self.set_sprite_y(j, y);
                    }
                } else if clinks && self.game.scene().indoors != 0 {
                    self.sfx2(k, CLINKS);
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
        const HEALS_SOUND: u8 = 0x0b;
        /// A whole heart.
        const HEALS: i64 = 8;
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
            self.sfx3(k, HEALS_SOUND);
            self.game.add_amount(Amount::HealthRefill, HEALS);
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
        const BEGINS: u8 = 0;
        const RISES: u8 = 1;
        const FLOATS: u8 = 2;
        const LIES: u8 = 3;
        const RISING: u8 = 18;
        const UP: u8 = 20;
        const DOWN: i8 = -3;
        /// How it swings to each side: how much faster with each turn, and how
        /// fast at most. Then it waits a little.
        const FASTER: [i8; 2] = [1, -1];
        const FASTEST: [i8; 2] = [10, -10];
        const WAIT: u8 = 8;
        const TURNED: u8 = 0x40;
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
        let mut flags = self.game.sprite(k).cel_flags() & !TURNED;
        if (self.game.sprite(k).velocity_x() as i8) >= 0 {
            flags |= TURNED;
        }
        self.game.set_sprite_cel_flags(k, flags);
        match self.game.sprite(k).ai_state().min(LIES) {
            BEGINS => {
                self.game.set_sprite_ai_state(k, RISES);
                self.game.set_sprite_main_delay(k, RISING);
                self.game.set_sprite_velocity_z(k, UP);
                self.game.set_sprite_graphics(k, 1);
                self.game.set_sprite_scratch_d(k, 0);
            }
            RISES => {
                if self.game.sprite(k).main_delay() != 0 {
                    self.game
                        .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(1));
                } else {
                    self.game.set_sprite_ai_state(k, FLOATS);
                    self.game.set_sprite_velocity_z(k, DOWN.cast_unsigned());
                    self.game.set_sprite_velocity_x(k, 0);
                }
            }
            FLOATS if self.game.sprite(k).main_delay() == 0 => {
                let d = self.game.sprite(k).scratch_d();
                let side = usize::from(d & 1);
                let xv = self
                    .game
                    .sprite(k)
                    .velocity_x()
                    .wrapping_add_signed(FASTER[side]);
                self.game.set_sprite_velocity_x(k, xv);
                if xv.cast_signed() == FASTEST[side] {
                    self.game.set_sprite_scratch_d(k, d.wrapping_add(1));
                    self.game.set_sprite_main_delay(k, WAIT);
                }
            }
            LIES => {
                self.game.set_sprite_velocity_z(k, 0);
                self.game.set_sprite_velocity_x(k, 0);
                self.game.set_sprite_velocity_y(k, 0);
            }
            _ => {}
        }
    }
}
