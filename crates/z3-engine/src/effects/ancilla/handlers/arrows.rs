//! Arrows.

use super::*;

/// The bow has arrows that hurt more, as a bit of its number.
const HAS_BEST_ARROWS: u8 = 4;
/// An arrow that hit shakes for this many pictures, and is still for some time.
const STILL: u8 = 8;
/// An arrow's way, with the bit that it has once it flies.
const FLIES: u8 = towards::COUNT as u8;

impl<R: AncillaRuntime> Ancilla<'_, '_, R> {
    pub fn ancilla0a_arrow_in_the_wall(&mut self, k: usize) {
        self.arrow_in_wall(k);
    }

    /// Exact port of `AncillaAdd_ArrowFindSlot`.
    pub fn arrow_find_slot(&mut self, kind: u8, arrow_limit: u8) -> Option<usize> {
        let arrow_count = (0..effect::COUNT)
            .rev()
            .filter(|&k| self.kind(k) == effect::STUCK_ARROW)
            .count() as u8;
        let k = if arrow_count != arrow_limit.wrapping_add(1) {
            (0..effect::COUNT).rev().find(|&k| self.kind(k) == 0)?
        } else {
            loop {
                let mut rotate = self.game.cast().next_effect.wrapping_sub(1);
                if (rotate as i8) < 0 {
                    rotate = effect::ANY;
                }
                self.game.cast_mut().next_effect = rotate;
                let slot = usize::from(rotate);
                if self.kind(slot) == effect::STUCK_ARROW {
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
        /// Turns before it flies.
        const WAITS: u8 = 8;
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
        self.game.sounds_mut().effect_a =
            frame_support::link_calculate_sfx_pan(self.game) | act::SHOOTS_ARROW;
        self.set_state_h(k, 0);
        self.set_item_to_link(k, WAITS);
        let j = usize::from(direction >> 1);
        self.set_direction(k, j as u8 | FLIES);
        self.set_y_velocity(k, Y_VEL[j] as u8);
        self.set_x_velocity(k, X_VEL[j] as u8);
        self.set_xy(
            k,
            x.wrapping_add(i16::from(X[j]) as u16),
            y.wrapping_add(HALF_HERO)
                .wrapping_add(i16::from(Y[j]) as u16),
        );
        Some(k)
    }

    pub fn add_silver_arrow_sparkle_from(&mut self, source: usize) {
        self.add_silver_arrow_sparkle(source);
    }

    pub(super) fn add_silver_arrow_sparkle(&mut self, source: usize) {
        /// How far it is strewn, as two digits of a random number.
        const APART: u8 = 8;
        const OTHER: u8 = 16;
        const TURNS: u8 = 4;
        const X: [i8; 4] = [-4, -4, 0, 2];
        const Y: [i8; 4] = [0, 2, -4, -4];
        let Some(k) = self.alloc_high() else {
            return;
        };
        self.set_kind(k, effect::CHARGE_SPARKLE);
        self.set_item_to_link(k, 0);
        self.set_timer(k, TURNS);
        self.set_floor(k, self.game.hero().layer);
        let random = frame_support::get_random_number(self.game);
        let direction = usize::from(self.direction(source) % FLIES);
        self.set_xy(
            k,
            self.get_x(source)
                .wrapping_add(i16::from(X[direction]) as u16)
                .wrapping_add(u16::from(random / OTHER % APART)),
            self.get_y(source)
                .wrapping_add(i16::from(Y[direction]) as u16)
                .wrapping_add(u16::from(random % APART)),
        );
    }

    pub fn arrow_draw(&mut self, k: usize) {
        /// Each way it has one picture as it lies on the bow and one as it flies, and several
        /// as it shakes in what it hit: one is for when it is still again.
        const PICTURES: usize = (2 + SHAKES) * towards::COUNT;
        const SHAKES: usize = 4;
        const PARTS: usize = 2;
        const SILVER: u8 = shown::bits::colors(1);
        const WOOD: u8 = shown::bits::colors(2);
        const CHAR: [u8; PICTURES * PARTS] = [
            0x2b, 0x2a, 0x2a, 0x2b, 0x3d, 0x3a, 0x3a, 0x3d, 0x2b, 0xff, 0x2b, 0xff, 0x3d, 0xff,
            0x3d, 0xff, 0x3c, 0x2c, 0x3c, 0x2a, 0x3c, 0x2c, 0x3c, 0x2a, 0x2c, 0x3c, 0x2a, 0x3c,
            0x2c, 0x3c, 0x2a, 0x3c, 0x3b, 0x2d, 0x3b, 0x3a, 0x3b, 0x2d, 0x3b, 0x3a, 0x2d, 0x3b,
            0x3a, 0x3b, 0x2d, 0x3b, 0x3a, 0x3b,
        ];
        const FLAGS: [u8; PICTURES * PARTS] = [
            0xa4, 0xa4, 0x24, 0x24, 0x64, 0x64, 0x24, 0x24, 0xa4, 0xff, 0x24, 0xff, 0x64, 0xff,
            0x24, 0xff, 0xa4, 0xa4, 0xa4, 0xa4, 0xa4, 0xe4, 0xa4, 0xa4, 0x24, 0x24, 0x24, 0x24,
            0x64, 0x24, 0x24, 0x24, 0x64, 0x64, 0x64, 0xe4, 0x64, 0xe4, 0x64, 0xe4, 0x24, 0x24,
            0x24, 0xa4, 0xa4, 0x24, 0x24, 0xa4,
        ];
        const Y: [i8; PICTURES * PARTS] = [
            0, 8, 0, 8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 8, 0, 8, 0, 8, 0, 8, 0, 8, 0, 8, 0,
            8, 0, 8, -1, -1, 0, 0, 0, 1, 0, 0, -1, -1, 0, 0, 1, 0, 0, 0,
        ];
        const X: [i8; PICTURES * PARTS] = [
            0, 0, 0, 0, 0, 8, 0, 8, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, -1, -2, 0, 0, 1, 1, 0, 0,
            -2, -1, 0, 0, 0, 8, 0, 8, 0, 8, 0, 8, 0, 8, 0, 8, 0, 8, 0, 8,
        ];
        let (mut x, mut y) = self.prep_adjusted_cel_coord(k);
        if self.object_priority(k) != 0 {
            self.game.drawing_mut().priority = shown::LAYER;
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
        let mut frame = usize::from(self.direction(k) & !FLIES);
        if self.kind(k) == effect::STUCK_ARROW {
            frame = (2 * towards::COUNT + frame * SHAKES)
                + if animation & STILL != 0 {
                    1
                } else {
                    usize::from(animation) % SHAKES
                };
        } else if (animation as i8) >= 0 {
            frame |= usize::from(FLIES);
        }
        frame *= 2;
        let original = self.current_cel_index();
        let mut index = original;
        let palette = if self.game.pack().bow & HAS_BEST_ARROWS != 0 {
            SILVER
        } else {
            WOOD
        };
        for i in 0..2 {
            let t = frame + i;
            if CHAR[t] != NO_PICTURE {
                self.set_cel(
                    index,
                    x.wrapping_add(i16::from(X[t]) as u16),
                    y.wrapping_add(i16::from(Y[t]) as u16),
                    CHAR[t],
                    (FLAGS[t] & !(shown::bits::LAYER | shown::bits::COLORS))
                        | palette
                        | self.layer_bits(),
                    0,
                );
                index += 1;
            }
        }
        if cel::read(self.game, original).y == cel::GONE
            && cel::read(self.game, original + 1).y == cel::GONE
        {
            self.clear(k);
        }
    }

    pub fn arrow(&mut self, k: usize) {
        /// It is on its way this many turns before it is free of the bow.
        const LEAVES: u8 = 4;
        /// It hit no character.
        const NOBODY: u8 = u8::MAX;
        const Y: [i8; 4] = [-4, 2, 0, 0];
        const X: [i8; 4] = [0, 0, -4, 4];
        if self.game.scene().step != 0 {
            self.arrow_draw(k);
            return;
        }
        let animation = self.item_to_link(k).wrapping_sub(1);
        self.set_item_to_link(k, animation);
        if (animation as i8) >= 0 {
            if animation >= LEAVES {
                return;
            }
        } else {
            self.set_item_to_link(k, u8::MAX);
        }
        self.move_y(k);
        self.move_x(k);
        if self.game.pack().bow & HAS_BEST_ARROWS != 0 && self.game.scene().frame & 1 == 0 {
            self.add_silver_arrow_sparkle(k);
        }
        self.set_state_s(k, NOBODY);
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
            j = usize::from(self.direction(k) % FLIES);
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
            self.sfx2_pan(k, act::ARROW_HITS);
        }
        self.set_item_to_link(k, 0);
        self.set_kind(k, effect::STUCK_ARROW);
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
        const STILL_FOR: u8 = 0x80;
        let sprite = self.state_s(k);
        if (sprite as i8) >= 0 {
            let (number, sprite) = split_character(usize::from(sprite));
            let group = self.game.enter_group(number);
            if self.game.sprite(sprite).state() < IS_THERE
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
                if frame == STILL + 1 {
                    self.clear(k);
                    return;
                }
                if frame & STILL != 0 {
                    self.set_aux_timer(k, STILL_FOR);
                }
            }
        }
        self.arrow_draw(k);
    }
}
