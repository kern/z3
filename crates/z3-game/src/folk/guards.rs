//! Guards, soldiers and what they shoot.

use super::*;

impl<R: FolkRuntime> Folk<'_, '_, R> {
    pub fn chain_ball_trooper_draw(&mut self, slot: usize) {
        let Some(info) = self.runtime.prep_cel_coord_or_double_ret(self.game, slot) else {
            return;
        };
        self.sprite_draw_guard_head(slot, &info, 0x18 / 4);
        self.sprite_draw_bnc_body(slot, &info, 0x14 / 4);
        self.sprite_draw_bnc_flail(slot, &info);
        let Some(info) = self.runtime.prep_cel_coord_or_double_ret(self.game, slot) else {
            return;
        };
        if self.game.sprite(slot).flags3() & 0x10 != 0 {
            let shadow = SOLDIER_DRAW_SHADOW[usize::from(self.game.sprite(slot).scratch_d())];
            self.runtime
                .draw_shadow_custom(self.game, slot, &info, shadow);
        }
    }

    pub fn sprite_6b_cannon_trooper(&mut self, slot: usize) {
        assert_ne!(
            self.game.sprite(slot).scratch_c(),
            0,
            "Sprite_6B_CannonTrooper reached its asserted impossible variant"
        );
        self.runtime.sprite_cannonball(self.game, slot);
    }

    pub fn sprite_cannonball(&mut self, slot: usize) {
        self.body().sprite_draw_single_large(slot);
        if self.body().sprite_return_if_inactive(slot) {
            return;
        }
        self.body().sprite_move_xy(slot);
        let delay = self.game.sprite(slot).main_delay();
        if delay == 30 {
            self.sprite_spawn_poof_garnish(slot);
        } else if delay == 0 && self.body().sprite_check_tile_collision(slot) != 0 {
            self.game.set_sprite_state(slot, 0);
            self.game
                .set_sprite_x_low(slot, self.game.sprite(slot).x_low().wrapping_add(4));
            self.game
                .set_sprite_y_low(slot, self.game.sprite(slot).y_low().wrapping_add(4));
            self.body().sprite_place_rupulse_spark_2(slot);
            self.runtime.queue_sfx2_with_pan(self.game, slot, 5);
        }
        self.body().sprite_check_damage_to_and_from_link(slot);
    }

    pub fn sprite_6a_ball_n_chain(&mut self, slot: usize) {
        self.chain_ball_trooper_draw(slot);
        let state = usize::from(self.game.sprite(slot).ai_state());
        if state < 2 {
            self.game.work_mut().part_offset[1] = 0x80;
        }
        Mind::new(self.game, self.runtime).flail_guard(
            slot,
            &mut |mind, slot| Folk::of(mind).ball_n_chain_animate(slot),
            &mut |mind, slot, frame_matches| {
                Folk::of(mind).ball_n_chain_attack_common(slot, frame_matches)
            },
        );
    }

    pub(super) fn ball_n_chain_attack_common(&mut self, slot: usize, frame_matches: bool) {
        self.game
            .set_sprite_subtype2(slot, self.game.sprite(slot).subtype2().wrapping_add(1));
        self.ball_n_chain_animate(slot);
        if frame_matches {
            self.runtime.queue_sfx3_with_pan(self.game, slot, 6);
        }
    }

    pub fn ball_n_chain_animate(&mut self, slot: usize) {
        const GRAPHICS: [u8; 32] = [
            0x10, 0x11, 0x12, 0x13, 0x10, 0x11, 0x12, 0x13, 6, 7, 8, 9, 6, 7, 8, 9, 0, 1, 2, 3, 0,
            1, 4, 5, 0xa, 0xb, 0xc, 0xd, 0xa, 0xb, 0xe, 0xf,
        ];
        let phase = self.game.sprite(slot).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(slot, phase);
        let index =
            usize::from(self.game.sprite(slot).scratch_d()) * 8 + usize::from(phase >> 2 & 7);
        self.game.set_sprite_graphics(slot, GRAPHICS[index]);
    }

    pub fn sprite_draw_guard_head(
        &mut self,
        slot: usize,
        info: &PrepCelCoordsRet,
        sprite_offset: usize,
    ) {
        const CHARACTER: [u8; 4] = [2, 2, 0, 4];
        const FLAGS: [u8; 4] = [0x40, 0, 0, 0];
        let direction = usize::from(self.game.sprite(slot).head_direction());
        let cel = self.cel_current_index() + sprite_offset;
        crate::cel::set_helper0(
            self.game,
            cel,
            info.x,
            info.y.wrapping_sub(9),
            CHARACTER[direction],
            info.flags | FLAGS[direction],
            2,
        );
    }

    pub fn sprite_draw_bnc_body(
        &mut self,
        slot: usize,
        info: &PrepCelCoordsRet,
        mut sprite_offset: usize,
    ) {
        const X: [i8; 72] = [
            -4, 4, 12, -4, 4, 13, -4, 4, 13, -4, 4, 13, -4, 4, 13, -4, 4, 13, 0, 0, 4, 0, 0, 5, 0,
            0, 6, 0, 0, 4, -4, 4, -6, -4, 4, -5, -4, 4, -5, -4, 4, -6, -4, 4, -5, -4, 4, -6, 0, 0,
            4, 0, 0, 3, 0, 0, 2, 0, 0, 4, 0, 0, 0, 0, 0, 0, -4, 4, 4, -4, 4, 4,
        ];
        const Y: [i8; 72] = [
            0, 0, -4, 0, 0, -4, 0, 0, -3, 0, 0, -2, 0, 0, -3, 0, 0, -2, 0, 0, 1, 0, 0, 1, 0, 0, 2,
            0, 0, 2, 0, 0, -2, 0, 0, -2, 0, 0, -1, 0, 0, -1, 0, 0, -1, 0, 0, -1, 0, 0, 1, 0, 0, 1,
            0, 0, 2, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ];
        const CHARACTER: [u8; 72] = [
            0x46, 6, 0x2f, 0x46, 6, 0x2f, 0x48, 0xd, 0x2f, 0x48, 0xd, 0x2f, 0x49, 0xc, 0x2f, 0x49,
            0xc, 0x2f, 8, 8, 0x2f, 8, 8, 0x2f, 0x22, 0x22, 0x2f, 0x22, 0x22, 0x2f, 0xa, 0x64, 0x2f,
            0xa, 0x64, 0x2f, 0x2c, 0x67, 0x2f, 0x2c, 0x67, 0x2f, 0x2d, 0x66, 0x2f, 0x2d, 0x66,
            0x2f, 8, 8, 0x2f, 8, 8, 0x2f, 0x22, 0x22, 0x2f, 0x22, 0x22, 0x2f, 0x62, 0x62, 0x62,
            0x62, 0x62, 0x62, 0x46, 0x4b, 0x4b, 0x69, 0x64, 0x64,
        ];
        const FLAGS: [u8; 72] = [
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x40, 0x40, 0, 0x40, 0x40, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0x40, 0x40, 0, 0x40, 0x40, 0, 0, 0x40, 0, 0, 0x40, 0x40, 0x40, 0x40,
            0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40,
            0x40, 0x40, 0x40, 0x40, 0, 0, 0, 0, 0x40, 0x40, 0, 0x40, 0x40,
        ];
        const BIG: [u8; 72] = [
            2, 2, 0, 2, 2, 0, 2, 2, 0, 2, 2, 0, 2, 2, 0, 2, 2, 0, 2, 2, 0, 2, 2, 0, 2, 2, 0, 2, 2,
            0, 2, 2, 0, 2, 2, 0, 2, 2, 0, 2, 2, 0, 2, 2, 0, 2, 2, 0, 2, 2, 0, 2, 2, 0, 2, 2, 0, 2,
            2, 0, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2,
        ];
        const COUNT: [u8; 24] = [
            2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 1, 1, 1, 1,
        ];
        const OFFSET: [u8; 24] = [
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 8, 8, 8, 8,
        ];
        let graphics = usize::from(self.game.sprite(slot).graphics());
        sprite_offset += usize::from(OFFSET[graphics] >> 2);
        let first_cel = self.cel_current_index() + sprite_offset;
        let count = usize::from(COUNT[graphics]);
        for reverse in (0..=count).rev() {
            let table = graphics * 3 + reverse;
            let cel_delta = if count == 2 {
                match reverse {
                    2 => 0,
                    1 => 2,
                    _ => 3,
                }
            } else {
                count - reverse
            };
            crate::cel::set_helper0(
                self.game,
                first_cel + cel_delta,
                info.x.wrapping_add(X[table] as i16 as u16),
                info.y.wrapping_add(Y[table] as i16 as u16),
                CHARACTER[table],
                info.flags | FLAGS[table],
                BIG[table],
            );
        }
    }

    pub fn sprite_draw_bnc_flail(&mut self, slot: usize, info: &PrepCelCoordsRet) {
        const SCALE: [u8; 4] = [0x33, 0x66, 0x99, 0xcc];
        const LENGTH: [u8; 32] = [
            0x10, 0x12, 0x14, 0x16, 0x18, 0x1a, 0x1c, 0x1e, 0x20, 0x22, 0x24, 0x26, 0x28, 0x2a,
            0x2c, 0x2e, 0x30, 0x2e, 0x2c, 0x2a, 0x28, 0x26, 0x24, 0x22, 0x20, 0x1e, 0x1c, 0x1a,
            0x18, 0x16, 0x14, 0x12,
        ];
        const X_OFFSET: [i8; 4] = [4, 4, 12, -5];
        const Y_OFFSET: [i8; 4] = [-2, -2, -6, -4];
        let first_cel = self.cel_current_index();
        self.game.work_mut().drawn_at[0] = info.x as u8;
        self.game.work_mut().drawn_at[1] = info.y as u8;
        let angle = u16::from(self.game.sprite(slot).scratch_a())
            | (u16::from(self.game.sprite(slot).scratch_b()) << 8);
        let length = if self.game.sprite(slot).ai_state() < 2 {
            0
        } else {
            LENGTH[usize::from(self.game.sprite(slot).aux2_delay())]
        };
        let direction = usize::from(self.game.sprite(slot).scratch_d());
        let x_offset = X_OFFSET[direction] as u8;
        let y_offset = Y_OFFSET[direction] as u8;
        let perpendicular = angle.wrapping_add(0x80) & 0x1ff;
        let magnitude = |angle: u16| orbit::part(orbit::SINE[usize::from(angle & 0xff)], length);
        let (x_magnitude, y_magnitude) = (magnitude(angle), magnitude(perpendicular));
        let x_delta = orbit::swing(angle, length) as u8;
        let y_delta = orbit::swing(perpendicular, length) as u8;
        let ball_x = x_delta.wrapping_sub(4).wrapping_add(x_offset);
        let ball_y = y_delta.wrapping_sub(4).wrapping_add(y_offset);
        self.game.work_mut().part_offset[1] = ball_x;
        self.game.work_mut().part_offset[0] = ball_y;
        crate::cel::set_plain(
            self.game,
            first_cel,
            ball_x.wrapping_add(info.x as u8),
            ball_y.wrapping_add(info.y as u8),
            0x2a,
            0x2d,
            2,
        );
        for (entry, scale) in SCALE.iter().enumerate().rev() {
            let mut dx = ((u16::from(*scale) * u16::from(x_magnitude)) >> 8) as u8;
            if x_delta & 0x80 != 0 {
                dx = dx.wrapping_neg();
            }
            let mut dy = ((u16::from(*scale) * u16::from(y_magnitude)) >> 8) as u8;
            if y_delta & 0x80 != 0 {
                dy = dy.wrapping_neg();
            }
            crate::cel::set_plain(
                self.game,
                first_cel + 4 - entry,
                dx.wrapping_add(info.x as u8).wrapping_add(x_offset),
                dy.wrapping_add(info.y as u8).wrapping_add(y_offset),
                0x3f,
                0x2d,
                0,
            );
        }
        self.body().sprite_correct_cel_entries(slot, 4, 0xff);
    }

    pub fn sprite_50_cannonball(&mut self, slot: usize) {
        if self.game.sprite(slot).ai_state() == 0 {
            self.body().sprite_draw_single_large(slot);
        } else {
            self.sprite_draw_big_cannonball(slot);
        }
        Mind::new(self.game, self.runtime).cannonball(slot);
    }

    pub fn sprite_draw_big_cannonball(&mut self, slot: usize) {
        const X: [i8; 4] = [-8, 8, -8, 8];
        const Y: [i8; 4] = [-8, -8, 8, 8];
        const CHARACTER: [u8; 8] = [0x84, 0x88, 0x88, 0x88, 0x86, 0x88, 0x88, 0x88];
        const FLAGS: [u8; 4] = [0, 0, 0xc0, 0x80];
        let Some(info) = self.runtime.prep_cel_coord_or_double_ret(self.game, slot) else {
            return;
        };
        let first_cel = self.cel_current_index();
        let graphics = usize::from(self.game.sprite(slot).graphics());
        for (entry, piece) in (0..4).rev().enumerate() {
            crate::cel::set_helper0(
                self.game,
                first_cel + entry,
                info.x.wrapping_add(X[piece] as i16 as u16),
                info.y.wrapping_add(Y[piece] as i16 as u16),
                CHARACTER[graphics * 4 + piece],
                FLAGS[piece] | info.flags,
                2,
            );
        }
    }

    pub fn sprite_4b_green_knife_guard(&mut self, slot: usize) {
        const GRAPHICS: [u8; 8] = [0, 2, 4, 6, 1, 3, 5, 7];
        let direction = usize::from(self.game.sprite(slot).scratch_d());
        let animation = usize::from(self.game.sprite(slot).subtype2() >> 1 & 4);
        self.game
            .set_sprite_graphics(slot, GRAPHICS[direction + animation]);
        self.recruit_draw(slot);
        Mind::new(self.game, self.runtime).knife_guard(slot, &mut |mind, k| {
            Folk::of(mind).green_knife_guard_moving(k);
        });
    }

    pub fn green_knife_guard_moving(&mut self, slot: usize) {
        const HEAD_DIRECTION: [u8; 8] = [2, 3, 2, 3, 0, 1, 0, 1];
        let mut delay = 0x10;
        let should_stop = if self.game.sprite(slot).wall_collision() == 0 {
            if self.game.sprite(slot).main_delay() != 0 {
                false
            } else {
                delay = 0x30;
                true
            }
        } else {
            true
        };
        if should_stop {
            self.game.set_sprite_main_delay(slot, delay);
            self.game.set_sprite_velocity_x(slot, 0);
            self.game.set_sprite_velocity_y(slot, 0);
            let index = (usize::from(self.game.sprite(slot).scratch_d()) * 2)
                | usize::from(crate::misc::get_random_number(self.game) & 1);
            self.game
                .set_sprite_head_direction(slot, HEAD_DIRECTION[index]);
            self.game.set_sprite_ai_state(slot, 0);
        }
        let increment = if self.game.sprite(slot).aux1_delay() != 0 {
            2
        } else {
            1
        };
        self.game.set_sprite_subtype2(
            slot,
            self.game.sprite(slot).subtype2().wrapping_add(increment),
        );
    }

    pub fn recruit_draw(&mut self, slot: usize) {
        const HEAD_CHARACTER: [u8; 4] = [0x42, 0x42, 0x40, 0x44];
        const HEAD_FLAGS: [u8; 4] = [0x40, 0, 0, 0];
        const BODY_X: [i16; 8] = [2, 2, -2, -2, 0, 0, 0, 0];
        const BODY_CHARACTER: [u8; 8] = [0x8a, 0x8c, 0x8a, 0x8c, 0x86, 0x88, 0x8e, 0xa0];
        const BODY_FLAGS: [u8; 8] = [0x40, 0x40, 0, 0, 0, 0, 0, 0];
        let Some(info) = self.runtime.prep_cel_coord_or_double_ret(self.game, slot) else {
            return;
        };
        let first_cel = self.cel_current_index();
        let head = usize::from(self.game.sprite(slot).head_direction());
        crate::cel::set_helper0(
            self.game,
            first_cel,
            info.x,
            info.y.wrapping_sub(11),
            HEAD_CHARACTER[head],
            HEAD_FLAGS[head] | info.flags,
            2,
        );
        let graphics = usize::from(self.game.sprite(slot).graphics());
        crate::cel::set_helper0(
            self.game,
            first_cel + 1,
            info.x.wrapping_add(BODY_X[graphics] as u16),
            info.y,
            BODY_CHARACTER[graphics],
            BODY_FLAGS[graphics] | info.flags,
            2,
        );
        self.runtime.sprite_draw_shadow(self.game, slot, &info);
    }

    pub fn sprite_4a_bomb_guard(&mut self, slot: usize) {
        let variant = self.game.sprite(slot).scratch_c();
        if variant == 0 {
            self.bomb_guard(slot);
            return;
        }
        if variant < 2 {
            self.sprite_bomb_explosion_incoming(slot);
            return;
        }
        if variant == 2 {
            for other in (0..16).rev() {
                if other != usize::from(self.game.cast().slot)
                    && self.game.sprite(other).state() >= 9
                    && ((((self.game.scene().frame ^ other as u8) & 7)
                        | self.game.sprite(other).hit_timer())
                        == 0)
                {
                    self.sprite_bomb_check_damage_to_sprite(slot, other);
                }
            }
            let _ = self.body().sprite_check_damage_to_link(slot);
        }
        self.sprite_draw_sprite_bomb_explosion(slot);
        if self.game.sprite(slot).aux1_delay() == 0 {
            self.game.set_sprite_state(slot, 0);
        }
    }

    pub fn sprite_bomb_check_damage_to_sprite(&mut self, slot: usize, target: usize) {
        let x = self.sprite_x(slot).wrapping_sub(16);
        let y = self.sprite_y(slot).wrapping_sub(16);
        if !self
            .runtime
            .sprite_bomb_hitbox_overlaps(self.game, target, x, y, 48)
            || self.game.sprite(target).kind() == 0x11
        {
            return;
        }
        self.body().ancilla_check_damage_to_sprite_preset(target, 8);
        let target_y = self
            .sprite_y(target)
            .wrapping_sub(u16::from(self.game.sprite(target).z()));
        let target_x = self.sprite_x(target);
        let velocity = self
            .body()
            .sprite_project_speed_towards_location(slot, target_x, target_y, 32);
        self.game.set_sprite_recoil_y(target, velocity.y);
        self.game.set_sprite_recoil_x(target, velocity.x);
    }

    pub fn sprite_bomb_explosion_incoming(&mut self, slot: usize) {
        if self.game.sprite(slot).scratch_e() != 0 {
            self.game
                .set_sprite_object_priority(slot, self.game.sprite(slot).object_priority() | 48);
        }
        self.body().sprite_draw_single_large(slot);
        if self.game.sprite(slot).hit_timer() != 0 || self.game.sprite(slot).aux1_delay() == 1 {
            self.game.set_sprite_hit_timer(slot, 0);
            if self.game.sprite(slot).state() == 10 {
                self.game.hero_mut().carries = 0;
                self.game.hero_mut().lift_state = 0;
            }
            self.runtime.queue_sfx2_with_pan(self.game, slot, 0xc);
            self.game
                .set_sprite_scratch_c(slot, self.game.sprite(slot).scratch_c().wrapping_add(1));
            self.game.set_sprite_flags4(slot, 9);
            self.game.set_sprite_cel_flags(slot, 2);
            self.game.set_sprite_aux1_delay(slot, 31);
            self.game.set_sprite_state(slot, 6);
            self.game.set_sprite_flags2(slot, 3);
            return;
        }
        let delay = self.game.sprite(slot).aux1_delay();
        if delay < 64 {
            self.game.set_sprite_cel_flags(
                slot,
                (self.game.sprite(slot).cel_flags() & !0xe) | (delay >> 1 & 0xe),
            );
        }
        if self.body().sprite_return_if_inactive(slot) {
            return;
        }
        if self.game.sprite(slot).aux3_delay() == 0 {
            self.body().sprite_check_damage_from_link(slot);
        }
        self.body().sprite_move_xy(slot);
        if self.game.scene().indoors != 0 {
            let _ = self.body().sprite_check_tile_collision(slot);
        }
        self.body().thrown_sprite_tile_and_sprite_interaction(slot);
    }

    pub fn bomb_guard(&mut self, slot: usize) {
        self.bomb_trooper_draw(slot);
        Mind::new(self.game, self.runtime).bomb_guard(slot, &mut |mind, k| {
            Folk::of(mind).bomb_guard_create_bomb(k);
        });
    }

    pub fn bomb_guard_create_bomb(&mut self, slot: usize) {
        const X: [i8; 4] = [0, 1, 9, -8];
        const Y: [i8; 4] = [-12, -12, -15, -13];
        const Z_VELOCITY: [u8; 16] = [
            32, 40, 48, 56, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64,
        ];
        let Some((spawned, info)) = self.runtime.sprite_spawn_dynamically(self.game, slot, 0x4a)
        else {
            return;
        };
        let direction = usize::from(self.game.sprite(slot).scratch_d());
        self.set_sprite_x(spawned, info.r0_x.wrapping_add(X[direction] as i16 as u16));
        self.set_sprite_y(spawned, info.r2_y.wrapping_add(Y[direction] as i16 as u16));
        self.body().sprite_apply_speed_towards_link(spawned, 16);
        self.game.set_sprite_scratch_c(spawned, 1);
        let (_, x_difference, y_difference) =
            self.runtime.sprite_direction_and_deltas(self.game, spawned);
        let absolute_x = if x_difference & 0x80 != 0 {
            x_difference.wrapping_neg()
        } else {
            x_difference
        };
        let absolute_y = if y_difference & 0x80 != 0 {
            y_difference.wrapping_neg()
        } else {
            y_difference
        };
        self.game.set_sprite_velocity_z(
            spawned,
            Z_VELOCITY[usize::from((absolute_y | absolute_x) >> 4)],
        );
        self.game
            .set_sprite_flags3(spawned, (self.game.sprite(slot).flags3() & 0xee) | 0x18);
        self.game.set_sprite_cel_flags(spawned, 8);
        self.game.set_sprite_aux1_delay(spawned, 255);
        self.game.set_sprite_health(spawned, 0);
        self.runtime.queue_sfx3_with_pan(self.game, spawned, 0x13);
    }

    pub fn bomb_trooper_draw(&mut self, slot: usize) {
        let Some(info) = self.runtime.prep_cel_coord_or_double_ret(self.game, slot) else {
            return;
        };
        self.sprite_draw_guard_head(slot, &info, 2);
        self.sprite_draw_bnc_body(slot, &info, 1);
        if self.game.sprite(slot).graphics() < 20 {
            self.sprite_draw_bomb_guard_arm(slot, &info);
        }
        self.runtime.draw_shadow_custom(self.game, slot, &info, 10);
    }

    pub fn sprite_draw_bomb_guard_arm(&mut self, slot: usize, info: &PrepCelCoordsRet) {
        const X: [i8; 8] = [-1, 1, 2, 0, 9, 9, -8, -8];
        const Y: [i8; 8] = [-12, -12, -12, -12, -16, -14, -12, -14];
        let table = usize::from(
            (self.game.sprite(slot).scratch_d() * 2) | self.game.sprite(slot).subtype2(),
        );
        crate::cel::set_helper0(
            self.game,
            self.cel_current_index(),
            info.x.wrapping_add(X[table] as i16 as u16),
            info.y.wrapping_add(Y[table] as i16 as u16),
            0x6e,
            (info.flags & 0x30) | 8,
            2,
        );
    }

    pub fn sprite_draw_sprite_bomb_explosion(&mut self, slot: usize) {
        const X: [i8; 16] = [-12, 12, -12, 12, -8, 8, -8, 8, -8, 8, -8, 8, 0, 0, 0, 0];
        const Y: [i8; 16] = [-12, -12, 12, 12, -8, -8, 8, 8, -8, -8, 8, 8, 0, 0, 0, 0];
        const CHARACTER: [u8; 16] = [
            0x88, 0x88, 0x88, 0x88, 0x8a, 0x8a, 0x8a, 0x8a, 0x84, 0x84, 0x84, 0x84, 0x86, 0x86,
            0x86, 0x86,
        ];
        const FLAGS: [u8; 16] = [
            0, 0x40, 0x80, 0xc0, 0, 0x40, 0x80, 0xc0, 0, 0x40, 0x80, 0xc0, 0, 0, 0, 0,
        ];
        let Some(info) = self.runtime.prep_cel_coord_or_double_ret(self.game, slot) else {
            return;
        };
        let first_cel = self.cel_current_index();
        let base = usize::from(self.game.sprite(slot).aux1_delay() >> 1 & 0xc);
        for (entry, piece) in (0..4).rev().enumerate() {
            let table = base + piece;
            crate::cel::write(
                self.game,
                first_cel + entry,
                z3_engine::drawing::cel::CelEnt {
                    x: info.x.wrapping_add(X[table] as i16 as u16) as u8,
                    y: info.y.wrapping_add(Y[table] as i16 as u16) as u8,
                    charnum: CHARACTER[table],
                    flags: FLAGS[table] | info.flags,
                },
            );
        }
        self.body().sprite_correct_cel_entries(slot, 3, 2);
    }

    pub fn sprite_41_blue_guard(&mut self, slot: usize) {
        if self.game.sprite(slot).scratch_c() != 0 {
            self.probe(slot);
        } else {
            self.guard_main(slot);
        }
    }

    pub fn probe(&mut self, slot: usize) {
        let part = |field| i16::from(self.game.sprite(slot).signed_field(field));
        let (x, y) = (part(SpriteField::VelocityX), part(SpriteField::VelocityY));
        self.body().sprite_add_xy(slot, x, y);
        let parent = usize::from(self.game.sprite(slot).scratch_c().wrapping_sub(1));
        let is_close = if self.game.sprite(parent).kind() == 0xce {
            let x = self
                .game
                .cast()
                .x
                .wrapping_sub(self.game.hero().x)
                .wrapping_add(16);
            let y = self
                .game
                .hero()
                .y
                .wrapping_sub(self.game.cast().y)
                .wrapping_add(24);
            x < 32 && y < 32
        } else {
            if (self.runtime.probe_check_tile_solidity(self.game, slot)
                && self.game.cast().tile_kind != 9)
                || self.game.hero().wears_cape != 0
            {
                self.game.set_sprite_state(slot, 0);
                return;
            }
            let x = self.game.cast().x.wrapping_sub(self.game.hero().x);
            let y = self.game.cast().y.wrapping_sub(self.game.hero().y);
            x < 16 && y < 16 && self.game.sprite(slot).floor() == self.game.hero().layer
        };
        if is_close {
            if self.game.sprite(parent).ai_state() != 3 {
                self.game.set_sprite_ai_state(parent, 3);
                if self.game.sprite(parent).kind() != 0xce {
                    self.game.set_sprite_main_delay(parent, 16);
                    self.game.set_sprite_subtype2(parent, 0);
                }
            }
            self.game.set_sprite_state(slot, 0);
        } else {
            let Some(cel) = self.runtime.prep_cel_coord_or_double_ret(self.game, slot) else {
                return;
            };
            if cel.x | cel.y >= 256 {
                self.game.set_sprite_state(slot, 0);
            }
        }
    }

    pub fn guard_main(&mut self, slot: usize) {
        const DIRECTION_LOCK: [u8; 4] = [3, 2, 0, 1];
        const LOCKED_GRAPHICS: [u8; 4] = [8, 0, 12, 5];
        let saved_graphics = self.game.sprite(slot).graphics();
        let saved_direction = self.game.sprite(slot).scratch_d();
        if self.game.sprite(slot).aux1_delay() != 0 {
            self.game
                .set_sprite_scratch_d(slot, DIRECTION_LOCK[usize::from(saved_direction)]);
            self.game
                .set_sprite_graphics(slot, LOCKED_GRAPHICS[usize::from(saved_direction)]);
        }
        self.guard_handle_all_animation(slot);
        self.game.set_sprite_scratch_d(slot, saved_direction);
        self.game.set_sprite_graphics(slot, saved_graphics);
        Mind::new(self.game, self.runtime).guard(slot, &mut |mind, slot, angle| {
            Folk::of(mind).sprite_spawn_probe_always(slot, angle);
        });
    }

    pub fn guard_tick_and_update_body(&mut self, slot: usize) {
        Mind::new(self.game, self.runtime).guard_steps(slot);
    }

    pub fn guard_set_glance_to12(&mut self, slot: usize) {
        self.game.set_sprite_aux1_delay(slot, 12);
    }

    pub fn soldier_func12(&mut self, slot: usize) {
        Mind::new(self.game, self.runtime).guard_chases(slot);
    }

    pub fn guard_apply_speed_in_direction(&mut self, slot: usize) {
        Mind::new(self.game, self.runtime).guard_goes_around(slot);
    }

    pub fn sprite_guard_send_out_probe(&mut self, slot: usize) {
        Mind::new(self.game, self.runtime).guard_looks(slot, &mut |mind, slot, angle| {
            Folk::of(mind).sprite_spawn_probe_always(slot, angle);
        });
    }

    pub fn sprite_spawn_probe_always(&mut self, slot: usize, angle: u8) {
        const X_VELOCITY: [i8; 64] = [
            -16, -16, -16, -16, -16, -16, -16, -16, -16, -14, -12, -10, -8, -6, -4, -2, 0, 2, 4, 6,
            8, 10, 12, 14, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 14, 12,
            10, 8, 6, 4, 2, 0, -2, -4, -6, -8, -10, -12, -14, -16, -16, -16, -16, -16, -16, -16,
            -16, -16,
        ];
        const Y_VELOCITY: [i8; 64] = [
            0, 2, 4, 6, 8, 10, 12, 14, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16,
            16, 14, 12, 10, 8, 6, 4, 2, 0, -2, -4, -6, -8, -10, -12, -14, -16, -16, -16, -16, -16,
            -16, -16, -16, -16, -16, -16, -16, -16, -16, -16, -16, -16, -14, -12, -10, -8, -6, -4,
            -2, 0,
        ];
        let Some((spawned, info)) = self
            .runtime
            .sprite_spawn_dynamically_ex(self.game, slot, 0x41, 10)
        else {
            return;
        };
        self.set_sprite_x(spawned, info.r0_x.wrapping_add(8));
        self.set_sprite_y(spawned, info.r2_y.wrapping_add(4));
        self.game.set_sprite_scratch_d(spawned, angle);
        self.game.set_sprite_signed_field(
            spawned,
            SpriteField::VelocityX,
            X_VELOCITY[usize::from(angle)],
        );
        self.game.set_sprite_signed_field(
            spawned,
            SpriteField::VelocityY,
            Y_VELOCITY[usize::from(angle)],
        );
        self.game
            .set_sprite_flags2(spawned, (self.game.sprite(spawned).flags2() & 0xf0) | 0xa0);
        self.game.set_sprite_scratch_c(spawned, slot as u8 + 1);
        self.game
            .set_sprite_ignore_projectile(spawned, slot as u8 + 1);
        self.game.set_sprite_flags4(spawned, 0x40);
        self.game.set_sprite_flags3(spawned, 0x40);
        self.game.set_sprite_deflection_bits(spawned, 2);
    }

    pub fn guard_handle_all_animation(&mut self, slot: usize) {
        let Some(info) = self.runtime.prep_cel_coord_or_double_ret(self.game, slot) else {
            return;
        };
        self.guard_animate_head(slot, 0, &info);
        let direction = usize::from(self.game.sprite(slot).scratch_d());
        self.guard_animate_body(
            slot,
            usize::from(SOLDIER_DRAW2_CEL_INDEX[direction] >> 2),
            &info,
        );
        self.guard_animate_weapon(slot, &info);
        if self.game.sprite(slot).flags3() & 0x10 != 0 {
            self.runtime
                .draw_shadow_custom(self.game, slot, &info, SOLDIER_DRAW_SHADOW[direction]);
        }
    }

    pub fn guard_animate_head(&mut self, slot: usize, cel_offset: usize, info: &PrepCelCoordsRet) {
        let direction = usize::from(self.game.sprite(slot).head_direction());
        let graphics = usize::from(self.game.sprite(slot).graphics());
        crate::cel::set_helper0(
            self.game,
            self.cel_current_index() + cel_offset,
            info.x,
            info.y.wrapping_sub(SOLDIER_DRAW1_Y[graphics] as u16),
            SOLDIER_DRAW1_CHAR[direction],
            SOLDIER_DRAW1_FLAGS[direction] | info.flags,
            2,
        );
    }

    pub fn guard_animate_body(&mut self, slot: usize, cel_offset: usize, info: &PrepCelCoordsRet) {
        let graphics = usize::from(self.game.sprite(slot).graphics()) * 4;
        let sprite_type = self.game.sprite(slot).kind();
        let mut cel = self.cel_current_index() + cel_offset;
        for piece in (0..4).rev() {
            let table = graphics + piece;
            if sprite_type >= 0x46
                && (SOLDIER_DRAW2_BIG[table] == 0
                    || (piece == 3 && SOLDIER_DRAW2_CHARACTER[table] == 0x20))
            {
                continue;
            }
            let mut flags = SOLDIER_DRAW2_FLAGS[table] | info.flags;
            if SOLDIER_DRAW2_CHARACTER[table] == 0x20 {
                flags = (flags & 0xf1) | 2;
            } else if SOLDIER_DRAW2_BIG[table] == 0 {
                flags = (flags & 0xf1) | 8;
            }
            crate::cel::set_helper0(
                self.game,
                cel,
                info.x.wrapping_add(SOLDIER_DRAW2_X[table] as i16 as u16),
                info.y.wrapping_add(SOLDIER_DRAW2_Y[table] as i16 as u16),
                SOLDIER_DRAW2_CHARACTER[table],
                flags,
                SOLDIER_DRAW2_BIG[table],
            );
            if SOLDIER_DRAW2_CHARACTER[table] == 0x20 && sprite_type == 0x46 {
                let mut entry = crate::cel::read(self.game, cel);
                entry.y = 0xf0;
                crate::cel::write(self.game, cel, entry);
            }
            cel += 1;
        }
    }

    pub fn guard_animate_weapon(&mut self, slot: usize, info: &PrepCelCoordsRet) {
        let direction = usize::from(self.game.sprite(slot).scratch_d());
        let first_cel =
            self.cel_current_index() + usize::from(SOLDIER_DRAW3_CEL_INDEX[direction] >> 2);
        let graphics = usize::from(self.game.sprite(slot).graphics()) * 2;
        let sprite_type = self.game.sprite(slot).kind();
        for (entry, piece) in (0..2).rev().enumerate() {
            let table = graphics + piece;
            self.game.work_mut().part_offset = u16::to_le_bytes(
                (u16::from(SOLDIER_DRAW3_X[table] as u8) << 8)
                    | u16::from(SOLDIER_DRAW3_Y[table] as u8),
            );
            crate::cel::set_helper0(
                self.game,
                first_cel + entry,
                info.x.wrapping_add(SOLDIER_DRAW3_X[table] as i16 as u16),
                info.y.wrapping_add(SOLDIER_DRAW3_Y[table] as i16 as u16),
                SOLDIER_DRAW3_CHARACTER[table] + u8::from(sprite_type < 0x43) * 3,
                SOLDIER_DRAW3_FLAGS[table] | info.flags,
                0,
            );
        }
    }

    pub fn sprite_45_hog_spear_man(&mut self, slot: usize) {
        self.guard_handle_all_animation(slot);
        if self.body().sprite_return_if_inactive(slot) {
            return;
        }
        self.bolt_guard_trigger_chase_theme(slot);
        self.body().guard_parry_sword_attacks(slot);
        if self.body().sprite_return_if_recoiling(slot) {
            return;
        }
        if self.game.sprite(slot).wall_collision() == 0 {
            self.body().sprite_move_xy(slot);
        }
        let _ = self.body().sprite_check_tile_collision(slot);
        let _ = self.body().sprite_check_damage_to_link(slot);
        if (((slot as u8) ^ self.game.scene().frame) & 15) == 0 {
            let direction = self.body().sprite_direction_to_face_link(slot).0;
            self.game.set_sprite_head_direction(slot, direction);
            self.game.set_sprite_scratch_d(slot, direction);
            self.body().sprite_apply_speed_towards_link(slot, 18);
            self.guard_apply_speed_in_direction(slot);
        }
        self.game
            .set_sprite_subtype2(slot, self.game.sprite(slot).subtype2().wrapping_add(1));
        self.guard_tick_and_update_body(slot);
    }

    pub fn bolt_guard_trigger_chase_theme(&mut self, slot: usize) {
        let counter = self.game.sprite(slot).scratch_g();
        if counter != 16 {
            self.game
                .set_sprite_scratch_g(slot, counter.wrapping_add(1));
            if counter == 15 {
                self.runtime.queue_sfx3_with_pan(self.game, slot, 4);
                if self.game.story().progress == 2 && self.game.area().region.to_le_bytes()[0] == 24
                {
                    self.game.sounds_mut().song = 12;
                }
            }
        }
    }

    pub fn sprite_44_bluesain_bolt(&mut self, slot: usize) {
        self.psycho_trooper_draw(slot);
        Mind::new(self.game, self.runtime).sword_guard(
            slot,
            &mut |mind, slot| Folk::of(mind).bolt_guard_trigger_chase_theme(slot),
            &mut |mind, slot| Folk::of(mind).guard_apply_speed_in_direction(slot),
        );
    }

    pub fn psycho_trooper_draw(&mut self, slot: usize) {
        let Some(info) = self.runtime.prep_cel_coord_or_double_ret(self.game, slot) else {
            return;
        };
        self.sprite_draw_guard_head(slot, &info, 3);
        self.sprite_draw_bnc_body(slot, &info, 2);
        self.sprite_draw_guard_spear(slot, &info, 0);
        if self.game.sprite(slot).flags3() & 0x10 != 0 {
            let direction = usize::from(self.game.sprite(slot).scratch_d());
            self.runtime
                .draw_shadow_custom(self.game, slot, &info, SOLDIER_DRAW_SHADOW[direction]);
        }
    }

    pub fn sprite_draw_guard_spear(
        &mut self,
        slot: usize,
        info: &PrepCelCoordsRet,
        sprite_offset: usize,
    ) {
        const X: [i8; 16] = [15, 7, 17, 9, -8, 0, -10, -2, 13, 13, 13, 13, -4, -4, -4, -4];
        const Y: [i8; 16] = [
            -2, -2, -2, -2, -2, -2, -2, -2, 8, 0, 10, 2, -14, -6, -16, -8,
        ];
        const CHARACTER: [u8; 16] = [
            0x6f, 0x7f, 0x6f, 0x7f, 0x6f, 0x7f, 0x6f, 0x7f, 0x6e, 0x7e, 0x6e, 0x7e, 0x6e, 0x7e,
            0x6e, 0x7e,
        ];
        const FLAGS: [u8; 16] = [
            0x40, 0x40, 0x40, 0x40, 0, 0, 0, 0, 0x80, 0x80, 0x80, 0x80, 0, 0, 0, 0,
        ];
        let first_cel = self.cel_current_index() + sprite_offset;
        let base = usize::from(
            self.game.sprite(slot).scratch_d() * 4
                + (((self.game.sprite(slot).scratch_a() ^ 1) << 1) & 2),
        );
        for (entry, piece) in (0..2).rev().enumerate() {
            let table = base + piece;
            self.game.work_mut().part_offset[1] = X[table] as u8;
            self.game.work_mut().part_offset[0] = Y[table] as u8;
            crate::cel::set_helper0(
                self.game,
                first_cel + entry,
                info.x.wrapping_add(X[table] as i16 as u16),
                info.y.wrapping_add(Y[table] as i16 as u16),
                CHARACTER[table].wrapping_sub(u8::from(self.game.sprite(slot).kind() >= 0x48) * 3),
                ((FLAGS[table] | info.flags) & 0xf1) | 8,
                0,
            );
        }
    }

    pub fn sprite_48_red_javelin_guard(&mut self, slot: usize) {
        const DIRECTION_LOCK: [u8; 4] = [3, 2, 0, 1];
        const LOCKED_GRAPHICS: [u8; 4] = [12, 0, 18, 8];
        let saved_graphics = self.game.sprite(slot).graphics();
        let saved_direction = self.game.sprite(slot).scratch_d();
        if self.game.sprite(slot).aux1_delay() != 0 {
            self.game
                .set_sprite_scratch_d(slot, DIRECTION_LOCK[usize::from(saved_direction)]);
            self.game
                .set_sprite_graphics(slot, LOCKED_GRAPHICS[usize::from(saved_direction)]);
        }
        self.javelin_trooper_draw(slot);
        self.game.set_sprite_scratch_d(slot, saved_direction);
        self.game.set_sprite_graphics(slot, saved_graphics);
        self.soldier_throwing_common(slot);
    }

    pub fn sprite_46_blue_archer(&mut self, slot: usize) {
        const DIRECTION_LOCK: [u8; 4] = [3, 2, 0, 1];
        const LOCKED_GRAPHICS: [u8; 4] = [8, 0, 12, 5];
        let saved_graphics = self.game.sprite(slot).graphics();
        let saved_direction = self.game.sprite(slot).scratch_d();
        if self.game.sprite(slot).aux1_delay() != 0 {
            self.game
                .set_sprite_scratch_d(slot, DIRECTION_LOCK[usize::from(saved_direction)]);
            self.game
                .set_sprite_graphics(slot, LOCKED_GRAPHICS[usize::from(saved_direction)]);
        }
        self.archer_soldier_draw(slot);
        self.game.set_sprite_scratch_d(slot, saved_direction);
        self.game.set_sprite_graphics(slot, saved_graphics);
        self.soldier_throwing_common(slot);
    }

    pub fn soldier_throwing_common(&mut self, slot: usize) {
        const DIRECTION_FLAGS: [u8; 4] = [3, 3, 12, 12];
        const TARGET_X: [i8; 8] = [-80, 80, 0, -8, -80, 80, -8, 8];
        const TARGET_Y: [i8; 8] = [8, 8, -80, 80, 8, 8, -80, 80];
        const X_VELOCITY: [i8; 4] = [8, -8, 0, 0];
        const Y_VELOCITY: [i8; 4] = [0, 0, 8, -8];
        const HEAD_DIRECTIONS: [u8; 32] = [
            0, 2, 2, 2, 0, 3, 3, 3, 1, 3, 3, 3, 1, 2, 2, 2, 2, 0, 0, 0, 2, 1, 1, 1, 3, 1, 1, 1, 3,
            0, 0, 0,
        ];
        const ANIMATION_CLOCK: [u8; 4] = [13, 13, 12, 12];
        const ATTACK_GRAPHICS: [u8; 64] = [
            25, 25, 24, 24, 23, 23, 23, 23, 19, 19, 18, 18, 17, 17, 17, 17, 16, 16, 15, 15, 14, 14,
            14, 14, 22, 22, 21, 21, 20, 20, 20, 20, 20, 20, 18, 18, 18, 16, 16, 16, 21, 21, 8, 8,
            8, 6, 6, 6, 22, 22, 4, 4, 4, 3, 3, 3, 23, 23, 15, 15, 15, 11, 11, 11,
        ];
        if self.body().sprite_return_if_inactive(slot) {
            return;
        }
        if (self.body().sprite_check_damage_to_and_from_link(slot)
            || self.game.cast().are_alert != 0)
            && self.game.sprite(slot).ai_state() < 3
        {
            self.game.set_sprite_ai_state(slot, 3);
            self.game.set_sprite_main_delay(slot, 32);
        }
        if self.game.sprite(slot).scratch_f() >= 4 {
            self.game.set_sprite_ai_state(slot, 4);
            self.game.set_sprite_main_delay(slot, 60);
            self.game.set_sprite_subtype2(slot, 0);
        }
        if self.body().sprite_return_if_recoiling(slot) {
            return;
        }
        if self.game.sprite(slot).wall_collision() == 0 {
            self.body().sprite_move_xy(slot);
        }
        let _ = self.body().sprite_check_tile_collision(slot);
        match self.game.sprite(slot).ai_state() {
            0 => {
                self.game.set_sprite_velocity_x(slot, 0);
                self.game.set_sprite_velocity_y(slot, 0);
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.set_sprite_ai_state(
                        slot,
                        self.game.sprite(slot).ai_state().wrapping_add(1),
                    );
                    let delay =
                        0x50_u8.wrapping_add(crate::misc::get_random_number(self.game) & 0x7f);
                    self.game.set_sprite_main_delay(slot, delay);
                    let old = self.game.sprite(slot).scratch_d();
                    let new_direction = crate::misc::get_random_number(self.game) & 3;
                    self.game.set_sprite_scratch_d(slot, new_direction);
                    if new_direction != old && (new_direction ^ old) & 2 == 0 {
                        self.game.set_sprite_aux1_delay(slot, 12);
                    }
                }
            }
            1 => {
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.set_sprite_ai_state(slot, 2);
                    self.game.set_sprite_main_delay(slot, 160);
                    return;
                }
                self.sprite_guard_send_out_probe(slot);
                if self.game.sprite(slot).wall_collision() & 0xf != 0 {
                    self.game
                        .set_sprite_scratch_d(slot, self.game.sprite(slot).scratch_d() ^ 1);
                    self.guard_set_glance_to12(slot);
                }
                let direction = usize::from(self.game.sprite(slot).scratch_d());
                self.game.set_sprite_signed_field(
                    slot,
                    SpriteField::VelocityX,
                    X_VELOCITY[direction],
                );
                self.game.set_sprite_signed_field(
                    slot,
                    SpriteField::VelocityY,
                    Y_VELOCITY[direction],
                );
                self.game.set_sprite_head_direction(slot, direction as u8);
                self.soldier_throwing_animate(slot);
            }
            2 => {
                self.game.set_sprite_velocity_x(slot, 0);
                self.game.set_sprite_velocity_y(slot, 0);
                self.sprite_guard_send_out_probe(slot);
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_main_delay(slot, 32);
                    self.game.set_sprite_ai_state(slot, 0);
                } else if delay < 0x80 {
                    let index =
                        usize::from((self.game.sprite(slot).scratch_d() * 8) | (delay >> 3 & 7));
                    self.game
                        .set_sprite_head_direction(slot, HEAD_DIRECTIONS[index]);
                }
            }
            3 => {
                self.game.set_sprite_velocity_x(slot, 0);
                self.game.set_sprite_velocity_y(slot, 0);
                let direction = self.body().sprite_direction_to_face_link(slot).0;
                self.game.set_sprite_head_direction(slot, direction);
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.set_sprite_ai_state(slot, 4);
                    self.game.set_sprite_main_delay(slot, 60);
                    self.game.set_sprite_subtype2(slot, 0);
                }
            }
            4 => {
                let mut direction = usize::from(self.game.sprite(slot).scratch_d());
                if self.game.sprite(slot).wall_collision() & DIRECTION_FLAGS[direction] != 0
                    || self.game.sprite(slot).main_delay() == 0
                {
                    self.game.set_sprite_ai_state(
                        slot,
                        self.game.sprite(slot).ai_state().wrapping_add(1),
                    );
                    self.game.set_sprite_main_delay(slot, 24);
                    return;
                }
                if (self.game.scene().frame ^ slot as u8) & 7 == 0 {
                    let face = self.body().sprite_direction_to_face_link(slot).0;
                    self.game.set_sprite_scratch_d(slot, face);
                    self.game.set_sprite_head_direction(slot, face);
                    direction = usize::from(face);
                    if self.game.sprite(slot).kind() == 0x48 {
                        direction += 4;
                    }
                    let target_x = self
                        .game
                        .hero()
                        .x
                        .wrapping_add(TARGET_X[direction] as i16 as u16);
                    let target_y = self
                        .game
                        .hero()
                        .y
                        .wrapping_add(TARGET_Y[direction] as i16 as u16);
                    let speed = self
                        .body()
                        .sprite_project_speed_towards_location(slot, target_x, target_y, 24);
                    self.game.set_sprite_velocity_x(slot, speed.x);
                    self.game.set_sprite_velocity_y(slot, speed.y);
                    if speed.xdiff.wrapping_add(6) < 12 && speed.ydiff.wrapping_add(6) < 12 {
                        self.game.set_sprite_ai_state(
                            slot,
                            self.game.sprite(slot).ai_state().wrapping_add(1),
                        );
                        self.game.set_sprite_main_delay(slot, 24);
                        return;
                    }
                }
                self.game
                    .set_sprite_subtype2(slot, self.game.sprite(slot).subtype2().wrapping_add(1));
                self.soldier_throwing_animate(slot);
            }
            5 => {
                let direction = usize::from(self.game.sprite(slot).scratch_d());
                self.game
                    .set_sprite_animation_clock(slot, ANIMATION_CLOCK[direction]);
                self.game.set_sprite_velocity_x(slot, 0);
                self.game.set_sprite_velocity_y(slot, 0);
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(slot, 2);
                    self.game.set_sprite_main_delay(slot, 160);
                    return;
                }
                self.game
                    .set_sprite_subtype2(slot, if delay >= 40 { 255 } else { 0 });
                if delay == 12 {
                    self.guard_launch_projectile(slot);
                }
                let table = direction * 8
                    + usize::from(delay >> 3)
                    + if self.game.sprite(slot).kind() == 0x48 {
                        32
                    } else {
                        0
                    };
                self.game.set_sprite_graphics(slot, ATTACK_GRAPHICS[table]);
            }
            _ => {}
        }
    }

    pub(super) fn soldier_throwing_animate(&mut self, slot: usize) {
        const GRAPHICS: [u8; 32] = [
            11, 12, 13, 12, 4, 5, 6, 5, 0, 1, 2, 3, 7, 8, 9, 10, 17, 18, 17, 18, 7, 8, 7, 8, 3, 4,
            3, 4, 13, 14, 13, 14,
        ];
        let phase = self.game.sprite(slot).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(slot, phase);
        if phase & 0xf == 0 {
            let frame = self.game.sprite(slot).scratch_a().wrapping_add(1);
            self.game
                .set_sprite_scratch_a(slot, if frame == 2 { 0 } else { frame });
        }
        let table = usize::from(self.game.sprite(slot).scratch_d()) * 4
            + usize::from(self.game.sprite(slot).scratch_a())
            + if self.game.sprite(slot).kind() == 0x48 {
                16
            } else {
                0
            };
        self.game.set_sprite_graphics(slot, GRAPHICS[table]);
    }

    pub fn guard_launch_projectile(&mut self, slot: usize) {
        const X: [i8; 8] = [16, -8, 3, 11, 12, -4, 12, -4];
        const Y: [i8; 8] = [2, 2, 16, -8, -2, -2, 2, -8];
        const X_VELOCITY: [i8; 8] = [48, -48, 0, 0, 32, -32, 0, 0];
        const Y_VELOCITY: [i8; 8] = [0, 0, 48, -48, 0, 0, 32, -32];
        const FLAGS4: [u8; 4] = [5, 5, 6, 6];
        let Some((spawned, info)) = self.runtime.sprite_spawn_dynamically(self.game, slot, 0x1b)
        else {
            return;
        };
        self.runtime.queue_sfx3_with_pan(self.game, slot, 5);
        let mut direction = usize::from(self.game.sprite(slot).scratch_d());
        if self.game.sprite(slot).kind() >= 0x48 {
            direction += 4;
        }
        self.set_sprite_x(spawned, info.r0_x.wrapping_add(X[direction] as i16 as u16));
        self.set_sprite_y(spawned, info.r2_y.wrapping_add(Y[direction] as i16 as u16));
        self.game
            .set_sprite_signed_field(spawned, SpriteField::VelocityX, X_VELOCITY[direction]);
        self.game
            .set_sprite_signed_field(spawned, SpriteField::VelocityY, Y_VELOCITY[direction]);
        direction &= 3;
        self.game.set_sprite_scratch_d(spawned, direction as u8);
        self.game.set_sprite_flags4(spawned, FLAGS4[direction]);
        self.game.set_sprite_z(spawned, 0);
        let is_arrow = u8::from(self.game.sprite(slot).kind() >= 0x48);
        self.game.set_sprite_scratch_a(spawned, is_arrow);
        if is_arrow != 0 && self.game.pack().shield == 0 {
            self.game
                .set_sprite_flags5(spawned, self.game.sprite(spawned).flags5() & !0x20);
        }
    }

    pub fn bush_javelin_soldier_draw(&mut self, slot: usize) {
        let saved_graphics = self.game.sprite(slot).graphics();
        self.game.set_sprite_graphics(slot, 0);
        let saved_flags = self.game.sprite(slot).cel_flags();
        self.game
            .set_sprite_cel_flags(slot, (saved_flags & 0xf1) | 2);
        let saved_y = self.game.cast().y;
        self.game.cast_mut().y = saved_y.wrapping_add(8);
        self.body().sprite_draw_single_large(slot);
        self.game.cast_mut().y = saved_y;
        self.game.set_sprite_cel_flags(slot, saved_flags);
        self.game.set_sprite_graphics(slot, saved_graphics);
        let Some(info) = self.runtime.prep_cel_coord_or_double_ret(self.game, slot) else {
            return;
        };
        self.guard_animate_head(slot, 4, &info);
        self.sprite_draw_bnc_body(slot, &info, 3);
        if self.game.sprite(slot).graphics() < 20 {
            self.sprite_draw_guard_spear(slot, &info, 1);
        }
        if self.game.sprite(slot).flags3() & 0x10 != 0 {
            let direction = usize::from(self.game.sprite(slot).scratch_d());
            self.runtime
                .draw_shadow_custom(self.game, slot, &info, SOLDIER_DRAW_SHADOW[direction]);
        }
    }

    pub fn javelin_trooper_draw(&mut self, slot: usize) {
        let Some(info) = self.runtime.prep_cel_coord_or_double_ret(self.game, slot) else {
            return;
        };
        self.sprite_draw_guard_head(slot, &info, 3);
        self.sprite_draw_bnc_body(slot, &info, 2);
        if self.game.sprite(slot).graphics() < 20 {
            self.sprite_draw_guard_spear(slot, &info, 0);
        }
        if self.game.sprite(slot).flags3() & 0x10 != 0 {
            let direction = usize::from(self.game.sprite(slot).scratch_d());
            self.runtime
                .draw_shadow_custom(self.game, slot, &info, SOLDIER_DRAW_SHADOW[direction]);
        }
    }

    pub fn sprite_49_red_bush_guard(&mut self, slot: usize) {
        let state = self.game.sprite(slot).ai_state();
        if state != 0 {
            if state == 2 {
                self.bush_javelin_soldier_draw(slot);
            } else {
                self.bush_soldier_common_draw(slot);
            }
        }
        self.sprite_bush_guard_main(slot);
    }

    pub fn sprite_47_green_bush_guard(&mut self, slot: usize) {
        if self.game.sprite(slot).ai_state() != 0 {
            if self.game.sprite(slot).graphics() >= 14 {
                self.archer_soldier_draw(slot);
            } else {
                self.bush_soldier_common_draw(slot);
            }
        }
        self.sprite_bush_guard_main(slot);
    }

    pub fn sprite_bush_guard_main(&mut self, slot: usize) {
        let row = if self.game.sprite(slot).kind() == 0x49 {
            32
        } else {
            0
        };
        Mind::new(self.game, self.runtime).bush_guard(
            slot,
            row,
            &mut |mind, slot| Folk::of(mind).bush_guard_spawn_foliage(slot),
            &mut |mind, slot, graphics| Folk::of(mind).bush_guard_retreat(slot, graphics),
            &mut |mind, slot| Folk::of(mind).guard_launch_projectile(slot),
        );
    }

    pub(super) fn bush_guard_retreat(&mut self, slot: usize, graphics: &[u8; 16]) {
        self.body().sprite_check_damage_to_and_from_link(slot);
        let delay = self.game.sprite(slot).main_delay();
        if delay == 0 {
            self.game.set_sprite_ai_state(slot, 0);
            self.game.set_sprite_main_delay(slot, 64);
        } else {
            self.game
                .set_sprite_graphics(slot, graphics[usize::from(delay >> 2)]);
        }
    }

    pub fn bush_guard_spawn_foliage(&mut self, slot: usize) {
        let Some((spawned, info)) = self.runtime.sprite_spawn_dynamically(self.game, slot, 0xec)
        else {
            return;
        };
        self.set_spawned_coordinates(spawned, &info);
        self.game.set_sprite_state(spawned, 6);
        self.game.set_sprite_main_delay(spawned, 32);
        self.game
            .set_sprite_flags2(spawned, self.game.sprite(spawned).flags2().wrapping_add(3));
        self.game.set_sprite_scratch_c(spawned, 2);
    }

    pub fn bush_soldier_common_draw(&mut self, slot: usize) {
        const Y: [i8; 14] = [8, 8, 8, 8, 2, 8, 0, 8, -3, 8, -3, 8, -3, 8];
        const CHARACTER: [u8; 14] = [
            0x20, 0x20, 0x20, 0x20, 0x40, 0x20, 0x40, 0x20, 0x40, 0x20, 0x42, 0x20, 0x42, 0x20,
        ];
        const FLAGS: [u8; 14] = [9, 3, 0x49, 0x43, 9, 3, 0x49, 0x43, 9, 3, 0x49, 0x43, 9, 3];
        let Some(info) = self.runtime.prep_cel_coord_or_double_ret(self.game, slot) else {
            return;
        };
        let first_cel = self.cel_current_index();
        let base = usize::from(self.game.sprite(slot).graphics()) * 2;
        for (entry, piece) in (0..2).rev().enumerate() {
            let table = base + piece;
            let mut flags = FLAGS[table] | 0x20;
            if piece == 0 {
                flags = (flags & !0xe) | info.flags;
            }
            crate::cel::set_helper0(
                self.game,
                first_cel + entry,
                info.x,
                info.y.wrapping_add(Y[table] as i16 as u16),
                CHARACTER[table],
                flags,
                2,
            );
        }
    }

    pub fn archer_soldier_draw(&mut self, slot: usize) {
        const WEAPON_OFFSET: [u8; 4] = [0, 0, 0, 16];
        const HEAD_OFFSET: [u8; 4] = [16, 16, 16, 0];
        const BODY_OFFSET: [u8; 4] = [20, 20, 20, 4];
        let Some(info) = self.runtime.prep_cel_coord_or_double_ret(self.game, slot) else {
            return;
        };
        let direction = usize::from(self.game.sprite(slot).scratch_d());
        self.guard_animate_head(slot, usize::from(HEAD_OFFSET[direction] >> 2), &info);
        self.guard_animate_body(slot, usize::from(BODY_OFFSET[direction] >> 2), &info);
        self.sprite_draw_archer_weapon(slot, usize::from(WEAPON_OFFSET[direction] >> 2), &info);
        if self.game.sprite(slot).flags3() & 0x10 != 0 {
            self.runtime
                .draw_shadow_custom(self.game, slot, &info, SOLDIER_DRAW_SHADOW[direction]);
        }
    }

    pub fn sprite_draw_archer_weapon(
        &mut self,
        slot: usize,
        sprite_offset: usize,
        info: &PrepCelCoordsRet,
    ) {
        const DEFAULT_FRAME: [u8; 4] = [9, 3, 0, 6];
        const X: [i8; 48] = [
            -1, 7, 3, 3, -1, 7, 3, 3, -1, 7, 7, 7, -5, -5, -10, -2, -4, -4, -6, 2, -5, -5, -5, -5,
            6, 14, 11, 11, 6, 14, 11, 11, 6, 14, 14, 14, 11, 11, 18, 10, 12, 12, 14, 6, 11, 11, 11,
            11,
        ];
        const Y: [i8; 48] = [
            7, 7, 3, 11, 6, 6, 1, 9, 7, 7, 7, 7, -2, 6, 2, 2, -2, 6, 2, 2, -2, 6, 6, 6, -6, -6,
            -12, -4, -6, -6, -9, -1, -6, -6, -6, -6, -2, 6, 2, 2, -2, 6, 2, 2, -2, 6, 6, 6,
        ];
        const CHARACTER: [u8; 48] = [
            0xa, 0xa, 0x2a, 0x2b, 0x1a, 0x1a, 0x2a, 0x2b, 0xa, 0xa, 0xa, 0xa, 0xb, 0xb, 0x3d, 0x3a,
            0x1b, 0x1b, 0x3d, 0x3a, 0xb, 0xb, 0xb, 0xb, 0xa, 0xa, 0x2b, 0x2a, 0xa, 0xa, 0x2b, 0x2a,
            0xa, 0xa, 0xa, 0xa, 0xb, 0xb, 0x3d, 0x3a, 0x1b, 0x1b, 0x3d, 0x3a, 0xb, 0xb, 0xb, 0xb,
        ];
        const FLAGS: [u8; 48] = [
            0xd, 0x4d, 8, 8, 0xd, 0x4d, 8, 8, 0xd, 0x4d, 0x4d, 0x4d, 0xd, 0x8d, 0x48, 0x48, 0xd,
            0x8d, 0x48, 0x48, 0xd, 0x8d, 0x8d, 0x8d, 0x8d, 0xcd, 0x88, 0x88, 0x8d, 0xcd, 0x88,
            0x88, 0x8d, 0xcd, 0xcd, 0xcd, 0x4d, 0xcd, 8, 8, 0x4d, 0xcd, 8, 8, 0x4d, 0xcd, 0xcd,
            0xcd,
        ];
        let mut base = i16::from(self.game.sprite(slot).graphics()) - 14;
        if base < 0 {
            base = i16::from(DEFAULT_FRAME[usize::from(self.game.sprite(slot).scratch_d())]);
        }
        let first_cel = self.cel_current_index() + sprite_offset;
        for (entry, piece) in (0..4).rev().enumerate() {
            let table = base as usize * 4 + piece;
            crate::cel::set_helper0(
                self.game,
                first_cel + entry,
                info.x.wrapping_add(X[table] as i16 as u16),
                info.y.wrapping_add(Y[table] as i16 as u16),
                CHARACTER[table],
                FLAGS[table] | 0x20,
                0,
            );
        }
    }

    pub fn tutorial_soldier_draw(&mut self, slot: usize) {
        const X: [i16; 20] = [
            4, 0, -6, -6, 2, 0, 0, -7, -7, -7, 0, 0, 15, 15, 15, 6, 14, -4, 4, 0,
        ];
        const Y: [i16; 20] = [
            0, -10, -4, 12, 12, 0, -9, -11, -3, 5, 0, -9, -11, -3, 5, -11, 5, 0, 0, -9,
        ];
        const CHARACTER: [u8; 20] = [
            0x46, 0x40, 0, 0x28, 0x29, 0x4e, 0x42, 0x39, 0x2a, 0x3a, 0x4e, 0x42, 0x39, 0x2a, 0x3a,
            0x26, 0x38, 0x64, 0x64, 0x44,
        ];
        const FLAGS: [u8; 20] = [
            0x40, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x40, 0x40, 0x40, 0x40, 0x40, 0, 0x40, 0, 0x40, 0,
        ];
        const BIG: [u8; 20] = [2, 2, 2, 0, 0, 2, 2, 0, 0, 0, 2, 2, 0, 0, 0, 2, 0, 2, 2, 2];
        let Some(info) = self.runtime.prep_cel_coord_or_double_ret(self.game, slot) else {
            return;
        };
        let first_cel = self.cel_current_index();
        let base = usize::from(self.game.sprite(slot).graphics()) * 5;
        for (entry, piece) in (0..5).rev().enumerate() {
            let table = base + piece;
            let mut flags = FLAGS[table] | info.flags;
            if CHARACTER[table] < 0x40 {
                flags = (flags & 0xf1) | 8;
            }
            crate::cel::set_helper0(
                self.game,
                first_cel + entry,
                info.x.wrapping_add(X[table] as u16),
                info.y.wrapping_add(Y[table] as u16),
                CHARACTER[table],
                flags,
                BIG[table],
            );
        }
        self.runtime.draw_shadow_custom(self.game, slot, &info, 12);
    }
}
