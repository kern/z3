//! Arrows.

use super::*;

impl<R: AncillaRuntime> Ancilla<'_, '_, R> {
    pub fn ancilla0a_arrow_in_the_wall(&mut self, k: usize) {
        self.arrow_in_wall(k);
    }

    /// Exact port of `AncillaAdd_ArrowFindSlot`.
    pub fn arrow_find_slot(&mut self, kind: u8, arrow_limit: u8) -> Option<usize> {
        let arrow_count = (0..=4).rev().filter(|&k| self.kind(k) == 10).count() as u8;
        let k = if arrow_count != arrow_limit.wrapping_add(1) {
            (0..=4).rev().find(|&k| self.kind(k) == 0)?
        } else {
            loop {
                let mut rotate = self.game.cast().next_effect.wrapping_sub(1);
                if (rotate as i8) < 0 {
                    rotate = 4;
                }
                self.game.cast_mut().next_effect = rotate;
                let slot = usize::from(rotate);
                if self.kind(slot) == 10 {
                    break slot;
                }
            }
        };
        self.set_kind(k, kind);
        self.set_floor(k, self.game.hero().layer);
        self.set_floor2(k, self.game.hero().collision_layer);
        self.set_y_velocity(k, 0);
        self.set_x_velocity(k, 0);
        self.set_object_priority(k, 0);
        self.set_state_u(k, 0);
        self.set_sprite_count(k, PFLAGS[usize::from(kind)]);
        Some(k)
    }

    /// Exact port of `AncillaAdd_Arrow`.
    pub fn add_arrow(
        &mut self,
        kind: u8,
        direction: u8,
        arrow_limit: u8,
        x: u16,
        y: u16,
    ) -> Option<usize> {
        const X: [i8; 4] = [4, 4, 0, 4];
        const Y: [i8; 4] = [-4, 3, 4, 4];
        const X_VEL: [i8; 4] = [0, 0, -48, 48];
        const Y_VEL: [i8; 4] = [-48, 48, 0, 0];

        self.game.work_mut().looked_at[0] = y;
        self.game.work_mut().looked_at[1] = x;
        at::put_low(direction, &mut self.game.ground_mut().number);
        if self.check_for_presence(kind) {
            return None;
        }
        let k = self.arrow_find_slot(kind, arrow_limit)?;
        self.game.sounds_mut().effect_a = frame_support::link_calculate_sfx_pan(self.game) | 7;
        self.set_state_h(k, 0);
        self.set_item_to_link(k, 8);
        let j = usize::from(direction >> 1);
        self.set_direction(k, j as u8 | 4);
        self.set_y_velocity(k, Y_VEL[j] as u8);
        self.set_x_velocity(k, X_VEL[j] as u8);
        self.set_xy(
            k,
            x.wrapping_add(i16::from(X[j]) as u16),
            y.wrapping_add(8).wrapping_add(i16::from(Y[j]) as u16),
        );
        Some(k)
    }

    pub fn add_silver_arrow_sparkle_from(&mut self, source: usize) {
        self.add_silver_arrow_sparkle(source);
    }

    pub(super) fn add_silver_arrow_sparkle(&mut self, source: usize) {
        const X: [i8; 4] = [-4, -4, 0, 2];
        const Y: [i8; 4] = [0, 2, -4, -4];
        let Some(k) = self.alloc_high() else {
            return;
        };
        self.set_kind(k, 0x3c);
        self.set_item_to_link(k, 0);
        self.set_timer(k, 4);
        self.set_floor(k, self.game.hero().layer);
        let random = frame_support::get_random_number(self.game);
        let direction = usize::from(self.direction(source) & 3);
        self.set_xy(
            k,
            self.get_x(source)
                .wrapping_add(i16::from(X[direction]) as u16)
                .wrapping_add(u16::from(random >> 4 & 7)),
            self.get_y(source)
                .wrapping_add(i16::from(Y[direction]) as u16)
                .wrapping_add(u16::from(random & 7)),
        );
    }

    pub fn arrow_draw(&mut self, k: usize) {
        const CHAR: [u8; 48] = [
            0x2b, 0x2a, 0x2a, 0x2b, 0x3d, 0x3a, 0x3a, 0x3d, 0x2b, 0xff, 0x2b, 0xff, 0x3d, 0xff,
            0x3d, 0xff, 0x3c, 0x2c, 0x3c, 0x2a, 0x3c, 0x2c, 0x3c, 0x2a, 0x2c, 0x3c, 0x2a, 0x3c,
            0x2c, 0x3c, 0x2a, 0x3c, 0x3b, 0x2d, 0x3b, 0x3a, 0x3b, 0x2d, 0x3b, 0x3a, 0x2d, 0x3b,
            0x3a, 0x3b, 0x2d, 0x3b, 0x3a, 0x3b,
        ];
        const FLAGS: [u8; 48] = [
            0xa4, 0xa4, 0x24, 0x24, 0x64, 0x64, 0x24, 0x24, 0xa4, 0xff, 0x24, 0xff, 0x64, 0xff,
            0x24, 0xff, 0xa4, 0xa4, 0xa4, 0xa4, 0xa4, 0xe4, 0xa4, 0xa4, 0x24, 0x24, 0x24, 0x24,
            0x64, 0x24, 0x24, 0x24, 0x64, 0x64, 0x64, 0xe4, 0x64, 0xe4, 0x64, 0xe4, 0x24, 0x24,
            0x24, 0xa4, 0xa4, 0x24, 0x24, 0xa4,
        ];
        const Y: [i8; 48] = [
            0, 8, 0, 8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 8, 0, 8, 0, 8, 0, 8, 0, 8, 0, 8, 0,
            8, 0, 8, -1, -1, 0, 0, 0, 1, 0, 0, -1, -1, 0, 0, 1, 0, 0, 0,
        ];
        const X: [i8; 48] = [
            0, 0, 0, 0, 0, 8, 0, 8, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, -1, -2, 0, 0, 1, 1, 0, 0,
            -2, -1, 0, 0, 0, 8, 0, 8, 0, 8, 0, 8, 0, 8, 0, 8, 0, 8, 0, 8,
        ];
        let (mut x, mut y) = self.prep_adjusted_cel_coord(k);
        if self.object_priority(k) != 0 {
            self.game.drawing_mut().priority = 0x3000;
        }
        if self.state_h(k) != 0 {
            x = x.wrapping_add(
                self.game
                    .camera()
                    .back_y
                    .wrapping_sub(self.game.camera().front_y),
            );
            y = y.wrapping_add(
                self.game
                    .camera()
                    .back_x
                    .wrapping_sub(self.game.camera().front_x),
            );
        }
        let animation = self.item_to_link(k);
        let mut frame = usize::from(self.direction(k) & !4);
        if self.kind(k) == 0x0a {
            frame = frame * 4 + 8 + usize::from(if animation & 8 != 0 { 1 } else { animation & 3 });
        } else if (animation as i8) >= 0 {
            frame |= 4;
        }
        frame *= 2;
        let original = self.current_cel_index();
        let mut index = original;
        let palette = if self.game.pack().bow & 4 != 0 { 2 } else { 4 };
        for i in 0..2 {
            let t = frame + i;
            if CHAR[t] != 0xff {
                self.set_cel(
                    index,
                    x.wrapping_add(i16::from(X[t]) as u16),
                    y.wrapping_add(i16::from(Y[t]) as u16),
                    CHAR[t],
                    (FLAGS[t] & !0x3e) | palette | (self.game.drawing().priority >> 8) as u8,
                    0,
                );
                index += 1;
            }
        }
        if cel::read(self.game, original).y == 0xf0 && cel::read(self.game, original + 1).y == 0xf0
        {
            self.clear(k);
        }
    }

    pub fn arrow(&mut self, k: usize) {
        const Y: [i8; 4] = [-4, 2, 0, 0];
        const X: [i8; 4] = [0, 0, -4, 4];
        if self.game.scene().step != 0 {
            self.arrow_draw(k);
            return;
        }
        let animation = self.item_to_link(k).wrapping_sub(1);
        self.set_item_to_link(k, animation);
        if (animation as i8) >= 0 {
            if animation >= 4 {
                return;
            }
        } else {
            self.set_item_to_link(k, 0xff);
        }
        self.move_y(k);
        self.move_x(k);
        if self.game.pack().bow & 4 != 0 && self.game.scene().frame & 1 == 0 {
            self.add_silver_arrow_sparkle(k);
        }
        self.set_state_s(k, 0xff);
        let mut j;
        let hit = self.check_sprite_collision(k);
        let (number, sprite) = split_character(hit.unwrap_or(0));
        let group = self.game.enter_group(number);
        if let Some(character) = hit {
            self.set_x_velocity(
                k,
                self.x_low(k).wrapping_sub(self.game.sprite(sprite).x_low()),
            );
            self.set_y_velocity(
                k,
                self.y_low(k)
                    .wrapping_sub(self.game.sprite(sprite).y_low())
                    .wrapping_add(self.game.sprite(sprite).z()),
            );
            self.set_state_s(k, character as u8);
            self.runtime.arrow_landed(self.game, Some(sprite));
            j = sprite;
        } else {
            let collision = self.check_tile_collision(k);
            if collision == 0 {
                self.arrow_draw(k);
                return;
            }
            self.set_state_h(k, collision >> 1);
            j = usize::from(self.direction(k) & 3);
            self.set_xy(
                k,
                self.get_x(k).wrapping_add(i16::from(X[j]) as u16),
                self.get_y(k).wrapping_add(i16::from(Y[j]) as u16),
            );
            self.runtime.arrow_landed(self.game, None);
            j = usize::from(collision);
        }
        let quiet = self.game.sprite(j).kind() == props::STUCK_ARROW;
        self.game.leave_group(group);
        if !quiet {
            self.sfx2_pan(k, 8);
        }
        self.set_item_to_link(k, 0);
        self.set_kind(k, 10);
        self.set_aux_timer(k, 1);
        if self.state_h(k) != 0 {
            self.set_x_low(
                k,
                self.x_low(k).wrapping_add(
                    self.game.camera().front_x.to_le_bytes()[0]
                        .wrapping_sub(self.game.camera().back_x.to_le_bytes()[0]),
                ),
            );
            self.set_y_low(
                k,
                self.y_low(k).wrapping_add(
                    self.game.camera().front_y.to_le_bytes()[0]
                        .wrapping_sub(self.game.camera().back_y.to_le_bytes()[0]),
                ),
            );
        }
        self.arrow_draw(k);
    }

    pub fn arrow_in_wall(&mut self, k: usize) {
        let sprite = self.state_s(k);
        if (sprite as i8) >= 0 {
            let (number, sprite) = split_character(usize::from(sprite));
            let group = self.game.enter_group(number);
            if self.game.sprite(sprite).state() < 9
                || (self.game.sprite(sprite).z() as i8) < 0
                || self.game.sprite(sprite).ignore_projectile() != 0
                || self.game.sprite(sprite).deflection_bits() & 2 != 0
            {
                self.game.leave_group(group);
                self.clear(k);
                return;
            }
            let sprite_x = u16::from_le_bytes([
                self.game.sprite(sprite).x_low(),
                self.game.sprite(sprite).x_high(),
            ]);
            let sprite_y = u16::from_le_bytes([
                self.game.sprite(sprite).y_low(),
                self.game.sprite(sprite).y_high(),
            ]);
            self.set_xy(
                k,
                sprite_x.wrapping_add(i16::from(self.x_velocity(k) as i8) as u16),
                sprite_y
                    .wrapping_add(i16::from(self.y_velocity(k) as i8) as u16)
                    .wrapping_sub(u16::from(self.game.sprite(sprite).z())),
            );
            self.game.leave_group(group);
        }
        if self.game.scene().step == 0 {
            let countdown = self.aux_timer(k).wrapping_sub(1);
            self.set_aux_timer(k, countdown);
            if countdown == 0 {
                self.set_aux_timer(k, 2);
                let frame = self.item_to_link(k).wrapping_add(1);
                self.set_item_to_link(k, frame);
                if frame == 9 {
                    self.clear(k);
                    return;
                }
                if frame & 8 != 0 {
                    self.set_aux_timer(k, 0x80);
                }
            }
        }
        self.arrow_draw(k);
    }
}
