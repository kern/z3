//! The hookshot.

use super::*;

impl<R: AncillaRuntime> Ancilla<'_, '_, R> {
    #[must_use]
    pub fn hookshot_should_i_even_bother_with_tiles(&mut self, k: usize) -> bool {
        self.hookshot_should_bother_with_tiles(k)
    }

    pub fn add_hookshot_wall_clink_from(&mut self, source: usize) {
        self.add_hookshot_wall_clink(source);
    }

    pub(super) fn hookshot_should_bother_with_tiles(&mut self, k: usize) -> bool {
        let x = self.get_x(k);
        let y = self.get_y(k);
        if self.game.scene().indoors == 0 {
            let area = self.game.area().under_hero.to_le_bytes()[0] >> 1;
            let (base_x, base_y) = self.runtime.overworld_offset_base(self.game, area);
            if self.direction(k) & 2 == 0 {
                let offset = y.wrapping_sub(base_y);
                return offset < 4 || offset >= self.game.area().size;
            }
            let offset = x.wrapping_sub(base_x);
            return offset < 6 || offset >= self.game.area().size;
        }
        if self.direction(k) & 2 == 0 {
            let offset = y & 0x1ff;
            !(4..0x1e8).contains(&offset) || y & 0x200 != self.game.hero().y & 0x200
        } else {
            let offset = x & 0x1ff;
            !(4..0x1f0).contains(&offset) || x & 0x200 != self.game.hero().x & 0x200
        }
    }

    pub(super) fn hookshot_check_proximity_to_link(&self, x: u16, y: u16) -> bool {
        self.game
            .hero()
            .y
            .wrapping_sub(self.game.camera().back_y)
            .wrapping_add(8)
            .wrapping_sub(y)
            .cast_signed()
            .unsigned_abs()
            < 12
            && self
                .game
                .hero()
                .x
                .wrapping_sub(self.game.camera().back_x)
                .wrapping_add(4)
                .wrapping_sub(x)
                .cast_signed()
                .unsigned_abs()
                < 12
    }

    pub(super) fn add_hookshot_wall_clink(&mut self, source: usize) {
        const X: [i8; 8] = [8, 8, 0, 10, 12, 8, 4, 0];
        const Y: [i8; 8] = [0, 8, 8, 8, 4, 8, 12, 8];
        let Some(k) = self.add_ancilla(6, 1) else {
            return;
        };
        self.set_item_to_link(k, 0);
        self.set_arr3(k, 1);
        let direction = usize::from(self.direction(source));
        self.set_xy(
            k,
            self.get_x(source)
                .wrapping_add(i16::from(X[direction]) as u16),
            self.get_y(source)
                .wrapping_add(i16::from(Y[direction]) as u16),
        );
    }

    pub(super) fn hookshot_draw(&mut self, k: usize) {
        const MOVE_X: [i8; 4] = [0, 0, 8, -8];
        const MOVE_Y: [i8; 4] = [8, -9, 0, 0];
        const FLAGS: [u8; 12] = [0, 0, 0xff, 0x80, 0x80, 0xff, 0x40, 0xff, 0x40, 0, 0xff, 0];
        const CHAR: [u8; 12] = [9, 0x0a, 0xff, 9, 0x0a, 0xff, 9, 0xff, 0x0a, 9, 0xff, 0x0a];
        let (x0, y0) = self.prep_cel_coord(k);
        if self.state_l(k) != 0 {
            self.game.drawing_mut().priority = 0x3000;
        }
        let mut index = self.current_cel_index();
        let direction = usize::from(self.direction(k));
        let mut frame = direction * 3;
        let mut x = x0;
        let mut y = y0;
        for i in (0..3).rev() {
            if CHAR[frame] != 0xff {
                self.set_cel(
                    index,
                    x,
                    y,
                    CHAR[frame],
                    FLAGS[frame] | 2 | (self.game.drawing().priority >> 8) as u8,
                    0,
                );
                index += 1;
            }
            if i == 1 {
                x = x.wrapping_sub(8);
                y = y.wrapping_add(8);
            } else {
                x = x.wrapping_add(8);
            }
            frame += 1;
        }
        let mut remainder = 0_i16;
        let mut count = usize::from(self.item_to_link(k) >> 1);
        if count >= 7 {
            remainder = (count - 7) as i16;
            count = 6;
        }
        if count == 0 {
            return;
        }
        if self.direction(k) & 1 != 0 {
            remainder = -remainder;
        }
        x = x0;
        y = y0;
        if MOVE_Y[direction] == 0 {
            y = y.wrapping_add(4);
        }
        if MOVE_X[direction] == 0 {
            x = x.wrapping_add(4);
        }
        loop {
            if MOVE_Y[direction] != 0 {
                y = y.wrapping_add((i16::from(MOVE_Y[direction]) + remainder) as u16);
            }
            if MOVE_X[direction] != 0 {
                x = x.wrapping_add((i16::from(MOVE_X[direction]) + remainder) as u16);
            }
            if !self.hookshot_check_proximity_to_link(x, y) {
                self.set_cel(
                    index,
                    x,
                    y,
                    0x19,
                    (self.game.scene().frame & 2) << 6
                        | 2
                        | (self.game.drawing().priority >> 8) as u8,
                    0,
                );
                index += 1;
            }
            if count == 0 {
                break;
            }
            count -= 1;
        }
    }

    pub fn hookshot(&mut self, k: usize) {
        if self.game.scene().step != 0 {
            self.hookshot_draw(k);
            return;
        }
        if self.timer(k) == 0 {
            self.set_timer(k, 7);
            self.sfx2_pan(k, 0x0a);
        }
        if self.game.hero().is_on_hookshot != 0 {
            self.hookshot_draw(k);
            return;
        }
        self.move_y(k);
        self.move_x(k);
        if self.step(k) != 0 {
            let length = self.item_to_link(k).wrapping_sub(1);
            self.set_item_to_link(k, length);
            if (length as i8) < 0 {
                self.clear(k);
                return;
            }
            self.hookshot_draw(k);
            return;
        }
        let length = self.item_to_link(k).wrapping_add(1);
        self.set_item_to_link(k, length);
        if length == 32 {
            self.set_step(k, 1);
            self.set_x_velocity(k, self.x_velocity(k).wrapping_neg());
            self.set_y_velocity(k, self.y_velocity(k).wrapping_neg());
        }
        if self.hookshot_should_bother_with_tiles(k) {
            self.hookshot_draw(k);
            return;
        }
        if self.state_l(k) == 0
            && self.step(k) == 0
            && self.check_sprite_collision(k).is_some()
            && self.step(k) == 0
        {
            self.set_step(k, 1);
            self.set_y_velocity(k, self.y_velocity(k).wrapping_neg());
            self.set_x_velocity(k, self.x_velocity(k).wrapping_neg());
        }
        self.runtime.hookshot_check_tile_collision(self.game, k);
        let ledge = if self.game.scene().indoors != 0 {
            if self.direction(k) & 2 == 0 {
                (self.game.ground().ledge_across | (self.game.ground().ledge_across >> 4)) & 3
            } else {
                self.game.ground().ledge_up & 3
            }
        } else {
            0
        };
        let detected = if self.game.scene().indoors != 0 {
            ledge != 0
        } else {
            ((self.game.ground().ledge_up & 3
                | self.game.ground().ledge_across
                | self.game.ground().ledge_corner)
                & 0x33)
                != 0
        };
        if detected {
            let delay = self.state_g(k).wrapping_sub(1);
            self.set_state_g(k, delay);
            if (delay as i8) < 0 {
                if self.state_k(k) != 0
                    && (ledge & 3 != 0
                        || self.state_k(k) != self.game.ground().number.to_le_bytes()[0])
                {
                    self.set_state_g(k, 2);
                    let l = self.state_l(k).wrapping_sub(1);
                    self.set_state_l(k, l);
                    if (l as i8) < 0 {
                        self.set_state_l(k, 0);
                    }
                } else {
                    self.set_state_l(k, self.state_l(k).wrapping_add(1));
                    self.set_state_k(k, self.game.ground().number.to_le_bytes()[0]);
                    self.set_state_g(k, 1);
                }
            }
        }
        if self.state_l(k) != 0 {
            self.hookshot_draw(k);
            return;
        }
        if (self.state_g(k) as i8) >= 0 {
            self.set_state_g(k, self.state_g(k).wrapping_sub(1));
            self.hookshot_draw(k);
            return;
        }
        let obstacle = ((self.game.work().walls >> 4)
            | self.game.work().walls
            | u16::from(self.game.ground().stairs)
            | self.game.work().slopes)
            & 3
            != 0;
        if obstacle && self.step(k) == 0 {
            self.set_step(k, 1);
            self.set_y_velocity(k, self.y_velocity(k).wrapping_neg());
            self.set_x_velocity(k, self.x_velocity(k).wrapping_neg());
            if self.game.ground().misc & 3 == 0 {
                self.add_hookshot_wall_clink(k);
                self.sfx2_pan(
                    k,
                    if self.game.ground().misc & 0x30 != 0 {
                        6
                    } else {
                        5
                    },
                );
            }
        }
        if self.game.ground().misc & 3 != 0 {
            if self.item_to_link(k) < 4 {
                self.clear(k);
                return;
            }
            self.game.hero_mut().is_on_hookshot = 1;
            self.game.hero_mut().hookshot_effect = k as u8;
        }
        self.hookshot_draw(k);
    }
}
