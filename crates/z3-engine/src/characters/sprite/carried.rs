//! Characters that are lifted, thrown and stunned.

use super::*;

impl<'a, 'h, H: SpriteHooks> Sprite<'a, 'h, H> {
    pub fn sprite_schedule_for_breakage(&mut self, slot: usize) {
        self.game.set_sprite_main_delay(slot, 31);
        self.game.set_sprite_state(slot, 6);
        self.game
            .set_sprite_flags2(slot, self.game.sprite(slot).flags2().wrapping_add(4));
    }

    pub fn throwable_scenery_transmute_to_debris(&mut self, slot: usize) {
        let graphics = self.game.sprite(slot).graphics();
        if graphics != 0 {
            at::put_low(graphics, &mut self.game.ground_mut().secret);
            self.sprite_spawn_secret(slot);
            at::put_low(0, &mut self.game.ground_mut().secret);
        }
        let kind = if self.game.scene().indoors != 0 {
            0
        } else {
            self.game.sprite(slot).scratch_c()
        };
        self.game.sounds_mut().effect_a = 0;
        self.hooks
            .sprite_sfx2_with_pan(&mut self.game, slot, SPRITE_FUNC21_SFX[usize::from(kind)]);
        self.sprite_schedule_for_breakage(slot);
    }

    pub fn throwable_scenery_transmute_if_valid(&mut self, slot: usize) {
        if self.game.sprite(slot).kind() == props::SCENERY {
            self.game.spark_mut().step = 0;
            self.throwable_scenery_transmute_to_debris(slot);
        }
    }

    pub fn sprite_stunned_main_func1(&mut self, slot: usize) {
        self.run_sprite_active_main(slot);
        if self.game.sprite(slot).unknown5() != 0 {
            if self.game.sprite(slot).main_delay() < 32 {
                self.game
                    .set_sprite_cel_flags(slot, self.game.sprite(slot).cel_flags() & 0xf1 | 4);
            }
            let timer = self.game.sprite(slot).main_delay();
            let t = (((slot as u8) << 4) ^ self.game.scene().frame) | self.game.scene().step;
            if t & SPRITE_STUNNED_MAIN_FUNC1_MASKS[usize::from(timer >> 4)] != 0 {
                return;
            }
            let x = SPARKLE_GARNISH_XY[usize::from(self.hooks.random_u8(&mut self.game) & 3)] as i16
                as u16;
            let y = SPARKLE_GARNISH_XY[usize::from(self.hooks.random_u8(&mut self.game) & 3)] as i16
                as u16;
            self.sprite_garnish_spawn_sparkle(slot, x, y);
        } else {
            if self.game.scene().frame & 1 != 0
                || self.game.scene().step != 0
                || self.game.cast().are_paused != 0
            {
                return;
            }
            let timer = self.game.sprite(slot).stunned();
            if timer != 0 {
                self.game.set_sprite_stunned(slot, timer.wrapping_sub(1));
                if timer < 0x38 {
                    self.game
                        .set_sprite_velocity_x(slot, if timer & 1 != 0 { 0xf8 } else { 8 });
                    self.sprite_move_x(slot);
                }
                return;
            }
            self.game.set_sprite_state(slot, 9);
            self.game.set_sprite_recoil_x(slot, 0);
            self.game.set_sprite_recoil_y(slot, 0);
        }
    }

    pub fn sprite_module_carried(&mut self, slot: usize) {
        self.game
            .set_sprite_room(slot, self.game.area().region as u8);
        if self.game.sprite(slot).unknown3() != 3 {
            if self.game.sprite(slot).main_delay() == 0 {
                self.game.set_sprite_main_delay(
                    slot,
                    if self.game.sprite(slot).scratch_c() == 6 {
                        8
                    } else {
                        4
                    },
                );
                self.game
                    .set_sprite_unknown3(slot, self.game.sprite(slot).unknown3().wrapping_add(1));
            }
        } else {
            self.game
                .set_sprite_flags3(slot, self.game.sprite(slot).flags3() & !0x10);
        }
        let timer = self.game.sprite(slot).aux4_delay().wrapping_sub(1);
        let shake = u8::from(timer < 63 && timer & 2 != 0);
        let index = usize::from(self.game.hero().facing) * 2
            + usize::from(self.game.sprite(slot).unknown3());
        let offset = SPRITE_HELD_X[index] as u8;
        let t0 = u16::from(self.game.hero().x as u8) + u16::from(offset);
        let t1 = u16::from(t0 as u8) + ((t0 >> 8) & 1) + u16::from(shake);
        let t2 = u16::from((self.game.hero().x >> 8) as u8)
            + ((t1 >> 8) & 1)
            + ((t0 >> 8) & 1)
            + u16::from((i16::from(SPRITE_HELD_X[index]) >> 8) as u8);
        self.game.set_sprite_x_low(slot, t1 as u8);
        self.game.set_sprite_x_high(slot, t2 as u8);
        self.game.set_sprite_z(slot, SPRITE_HELD_Z[index]);
        let animation = usize::from(if self.game.hero().pose_step < 6 {
            self.game.hero().pose_step
        } else {
            0
        });
        let z = self
            .game
            .hero()
            .z
            .wrapping_add(1)
            .wrapping_add(u16::from(SPRITE_HELD_Z_FOR_FRAME[animation]));
        self.sprite_set_y(slot, self.game.hero().y.wrapping_add(8).wrapping_sub(z));
        self.game.set_sprite_floor(slot, self.game.hero().layer & 1);
        self.carried_sprite_check_for_throw(slot);
        self.sprite_get_16_bit_coords(slot);
        if self.game.sprite(slot).unknown4() != 11 {
            self.run_sprite_active_main(slot);
            if self.game.sprite(slot).aux4_delay() == 1 {
                self.game.set_sprite_state(slot, 9);
                self.game.set_sprite_scratch_b(slot, 0);
                self.game.set_sprite_aux4_delay(slot, 96);
                self.game.set_sprite_velocity_z(slot, 32);
                self.game
                    .set_sprite_flags3(slot, self.game.sprite(slot).flags3() | 0x10);
                self.game.hero_mut().lift_state = 2;
            }
        } else {
            self.sprite_stunned_main_func1(slot);
        }
    }

    pub fn carried_sprite_check_for_throw(&mut self, slot: usize) {
        if self.game.scene().module == 14 {
            return;
        }
        if self.game.hero().pit_state != 2 {
            let busy = (self.game.hero().recoil & 1)
                | self.game.hero().in_deep_water
                | self.game.hero().looks_like_bunny
                | self.game.hero().receive_pose
                | if self.game.hero().untouchable != 0 {
                    0
                } else {
                    self.game.hero().knocked_back_for
                };
            if busy == 0 {
                if self.game.sprite(slot).unknown3() != 3
                    || (self.game.buttons().pressed | self.game.buttons().pressed_more) & 0x80 == 0
                {
                    return;
                }
                self.game.buttons_mut().pressed_more &= 0x7f;
            }
        }
        self.hooks.sprite_sfx3_with_pan(&mut self.game, slot, 0x13);
        self.game.hero_mut().lift_state = 2;
        self.game
            .set_sprite_state(slot, self.game.sprite(slot).unknown4());
        self.game.set_sprite_velocity_z(slot, 0);
        self.game.set_sprite_unknown3(slot, 0);
        let stats = self
            .game
            .quest()
            .sprite_stats(self.game.sprite(slot).kind());
        self.game.set_sprite_flags3(
            slot,
            (self.game.sprite(slot).flags3() & !0x10) | (stats.flags3 & 0x10),
        );
        let direction = usize::from(self.game.hero().facing >> 1);
        self.game
            .set_sprite_velocity_x(slot, SPRITE_HELD_THROW_X_VEL[direction] as u8);
        self.game
            .set_sprite_velocity_y(slot, SPRITE_HELD_THROW_Y_VEL[direction] as u8);
        self.game
            .set_sprite_velocity_z(slot, SPRITE_HELD_THROW_Z_VEL[direction]);
        self.game.set_sprite_aux4_delay(slot, 0);
    }

    pub fn sprite_module_stunned(&mut self, slot: usize) {
        self.sprite_stunned_main_ex(slot, false);
    }

    pub fn thrown_sprite_tile_and_sprite_interaction(&mut self, slot: usize) {
        self.sprite_stunned_main_ex(slot, true);
    }

    pub fn throwable_scenery_interact_with_sprites_and_tiles(&mut self, slot: usize) {
        self.sprite_move_xy(slot);
        if self.game.sprite(slot).scratch_e() == 0 {
            self.sprite_check_tile_collision(slot);
        }
        self.thrown_sprite_tile_and_sprite_interaction(slot);
    }

    pub fn thrown_sprite_check_damage_to_sprites(&mut self, slot: usize) {
        if self.game.sprite(slot).aux4_delay() != 0
            || self.game.sprite(slot).velocity_x() | self.game.sprite(slot).velocity_y() == 0
        {
            return;
        }
        for other in (0..16).rev() {
            if other != self.game.cast().slot as usize
                && self.game.sprite(slot).kind() != props::FISH
                && self.game.sprite(other).state() >= 9
                && (((other as u8 ^ self.game.scene().frame) & 3)
                    | self.game.sprite(other).ignore_projectile()
                    | self.game.sprite(other).hit_timer())
                    == 0
                && self.game.sprite(slot).floor() == self.game.sprite(other).floor()
            {
                self.thrown_sprite_check_damage_to_single_sprite(slot, other);
            }
        }
    }

    /// Lets something thrown hit characters of the other groups. It takes the
    /// place of one of theirs for a moment, then of another so that the first
    /// can be hit as well.
    pub fn thrown_sprite_check_other_groups(&mut self, slot: usize) {
        let current = self.game.cast().slot;
        for number in 1..self.game.group_count() {
            for place in [slot, (slot + 1) % 16] {
                let group = self.game.enter_group(number);
                self.game.exchange_with_group(place, number, slot);
                self.game.cast_mut().slot = place as u8;
                self.thrown_sprite_check_damage_to_sprites(place);
                self.game.exchange_with_group(place, number, slot);
                self.game.leave_group(group);
            }
        }
        self.game.cast_mut().slot = current;
    }

    pub fn thrown_sprite_check_damage_to_single_sprite(&mut self, slot: usize, other: usize) {
        let mut hitbox = SpriteHitBox {
            r0_xlo: self.game.sprite(slot).x_low(),
            r8_xhi: self.game.sprite(slot).x_high(),
            r2: 15,
            ..SpriteHitBox::default()
        };
        let y = i16::from(self.game.sprite(slot).y_low()) - i16::from(self.game.sprite(slot).z());
        let adjusted = u16::from(y as u8) + 8;
        hitbox.r1_ylo = adjusted as u8;
        hitbox.r9_yhi = self
            .game
            .sprite(slot)
            .y_high()
            .wrapping_add((adjusted >> 8) as u8)
            .wrapping_sub(u8::from(y < 0));
        hitbox.r3 = 8;
        self.sprite_setup_hit_box(other, &mut hitbox);
        if !Self::check_if_hit_boxes_overlap(&hitbox) {
            return;
        }
        if self.game.character_rules(other).deflects_throws {
            self.sprite_place_weapon_tink(slot);
        } else {
            let damage = if self.game.sprite(slot).kind() == props::SCENERY
                && self.game.sprite(slot).scratch_c() == 2
                && self.game.scene().indoors == 0
            {
                1
            } else {
                3
            };
            self.ancilla_check_damage_to_sprite_preset(other, damage);
            self.game
                .set_sprite_recoil_x(other, self.game.sprite(slot).velocity_x().wrapping_mul(2));
            self.game
                .set_sprite_recoil_y(other, self.game.sprite(slot).velocity_y().wrapping_mul(2));
            self.game.set_sprite_aux4_delay(slot, 16);
        }
        self.sprite_apply_ricochet(slot);
    }

    pub fn sprite_stunned_main_ex(&mut self, slot: usize, second_entry: bool) {
        let mut bounces = second_entry;
        if !second_entry {
            self.sprite_draw_ripple_if_in_water(slot);
            self.sprite_stunned_main_func1(slot);
            if self.sprite_return_if_paused(slot) {
                return;
            }
            if self.game.sprite(slot).scratch_f() != 0 {
                if (self.game.sprite(slot).scratch_f() as i8) < 0 {
                    self.game.set_sprite_scratch_f(slot, 0);
                }
                self.sprite_zero_velocity_xy(slot);
            }
            if self.game.sprite(slot).main_delay() < 0x20 {
                self.sprite_check_damage_from_link(slot);
            }
            if self.sprite_return_if_recoiling(slot) {
                return;
            }
            self.sprite_move_xy(slot);
            if self.game.sprite(slot).scratch_e() == 0 {
                self.sprite_check_tile_collision(slot);
                if self.game.sprite(slot).state() == 0 {
                    return;
                }
                bounces = true;
            }
        }
        if bounces && self.game.sprite(slot).wall_collision() & 0x0f != 0 {
            self.sprite_apply_ricochet(slot);
            if self.game.sprite(slot).state() == 11 {
                self.hooks.sprite_sfx2_with_pan(&mut self.game, slot, 5);
            }
        }
        self.sprite_check_tile_property(slot, 0x68);
        let stats = self
            .game
            .quest()
            .sprite_stats(self.game.sprite(slot).kind());
        if stats.flags3 & 0x10 != 0 {
            self.game
                .set_sprite_flags3(slot, self.game.sprite(slot).flags3() | 0x10);
            if self.game.cast().tile_kind == 32 {
                self.game
                    .set_sprite_flags3(slot, self.game.sprite(slot).flags3() & !0x10);
            }
        }
        self.sprite_move_z(slot);
        self.game
            .set_sprite_velocity_z(slot, self.game.sprite(slot).velocity_z().wrapping_sub(2));
        let z_test = self.game.sprite(slot).z().wrapping_sub(1);
        if z_test >= 0xf0 {
            self.game.set_sprite_z(slot, 0);
            if self.game.character_rules(slot).breaks_when_dropped
                && (self.game.sprite(slot).velocity_z().wrapping_sub(0xe8) as i8) < 0
            {
                self.game.set_sprite_state(slot, 6);
                self.game.set_sprite_main_delay(slot, 8);
                self.game.set_sprite_flags2(slot, 3);
                return;
            }
            self.throwable_scenery_transmute_if_valid(slot);
            let mut tile = self.game.cast().tile_kind;
            if tile == 32 {
                tile = self.game.sprite(slot).flags() >> 1;
                if self.game.sprite(slot).flags() & 1 == 0 {
                    self.sprite_func8(slot);
                    return;
                }
            }
            if tile == 9 {
                let velocity = self.game.sprite(slot).velocity_z();
                self.game.set_sprite_velocity_z(slot, 0);
                if (velocity.wrapping_sub(0xf0) as i8) < 0 {
                    let mut info = SpriteSpawnInfo::default();
                    let spawned = self.sprite_spawn_dynamically(slot, props::SCENERY, &mut info);
                    if spawned >= 0 {
                        let spawned = spawned as usize;
                        self.sprite_set_spawned_coordinates(spawned, info);
                        self.sprite_func22(spawned);
                    }
                }
            } else if tile == 8 {
                if self.game.sprite(slot).kind() == props::FISH
                    || self.hooks.random_u8(&mut self.game) & 1 != 0
                {
                    self.sprite_spawn_leaping_fish(slot);
                }
                self.sprite_func22(slot);
                return;
            }
            let velocity = self.game.sprite(slot).velocity_z();
            if (velocity as i8) < 0 {
                let bounce = (0u8).wrapping_sub(velocity) >> 1;
                self.game
                    .set_sprite_velocity_z(slot, if bounce < 9 { 0 } else { bounce });
            }
            for field in [SpriteField::VelocityX, SpriteField::VelocityY] {
                let velocity = VelocityByte::from_bits(self.game.sprite(slot).field(field))
                    .arithmetic_half()
                    .bits();
                self.game.set_sprite_field(
                    slot,
                    field,
                    if velocity == 0xff { 0 } else { velocity },
                );
            }
        }
        if (self.game.sprite(slot).state() != 11 || self.game.sprite(slot).unknown5() != 0)
            && !self.sprite_return_if_lifted(slot)
            && self.game.sprite(slot).kind() != props::BOMB
        {
            self.thrown_sprite_check_damage_to_sprites(slot);
            self.thrown_sprite_check_other_groups(slot);
        }
    }

    pub fn sprite_handle_dragging_by_ancilla(&mut self, slot: usize) -> bool {
        let encoded = self.game.sprite(slot).scratch_b();
        if encoded == 0 {
            return false;
        }
        let ancilla = usize::from(encoded - 1);
        if self.game.ancilla(ancilla).kind() == 0 {
            self.sprite_handle_absorption_by_player(slot);
        } else {
            self.game
                .set_sprite_x_low(slot, self.game.ancilla(ancilla).x_low());
            self.game
                .set_sprite_x_high(slot, self.game.ancilla(ancilla).x_high());
            self.game
                .set_sprite_y_low(slot, self.game.ancilla(ancilla).y_low());
            self.game
                .set_sprite_y_high(slot, self.game.ancilla(ancilla).y_high());
            self.game.set_sprite_z(slot, 0);
        }
        true
    }

    pub fn sprite_return_if_lifted_permissive(&mut self, slot: usize) -> bool {
        if self.game.hero().is_running != 0 {
            return false;
        }
        if self.game.hero().lifted_character.wrapping_sub(1) != self.game.cast().slot {
            let mut hitbox = SpriteHitBox::default();
            self.link_setup_hit_box_conditional(&mut hitbox);
            self.sprite_setup_hit_box(slot, &mut hitbox);
            if Self::check_if_hit_boxes_overlap(&hitbox) {
                let value = (slot as u8).wrapping_add(1);
                self.game.hero_mut().touched_character = value;
                self.game.hero_mut().near_character = value;
            }
            false
        } else {
            self.game.buttons_mut().pressed_more = 0;
            self.game.set_sprite_scratch_e(slot, 0);
            self.hooks.sprite_sfx2_with_pan(&mut self.game, slot, 0x1d);
            self.game
                .set_sprite_unknown4(slot, self.game.sprite(slot).state());
            self.game.set_sprite_state(slot, 10);
            self.game.set_sprite_main_delay(slot, 16);
            self.game.set_sprite_unknown3(slot, 0);
            self.game.set_sprite_scratch_i(slot, 0);
            let direction = usize::from(self.sprite_direction_to_face_link(slot).0);
            self.game.hero_mut().facing = SPRITE_RETURN_IF_LIFTED_DIRS[direction];
            true
        }
    }

    pub fn sprite_return_if_lifted(&mut self, slot: usize) -> bool {
        if self.game.scene().step | self.game.hero().sword_step | self.game.cast().are_paused != 0
            || self.game.sprite(slot).floor() != self.game.hero().layer
        {
            return false;
        }
        if (0..16)
            .rev()
            .any(|other| self.game.sprite(other).state() == 10)
            || self
                .game
                .any_in_other_groups(|group, other| group.state(other) == 10)
        {
            return false;
        }
        if self.game.sprite(slot).kind() != props::BOMB
            && !self.game.character_rules(slot).lifted_while_moving
            && self.game.sprite(slot).velocity_x() | self.game.sprite(slot).velocity_y() != 0
        {
            return false;
        }
        if self.game.hero().is_running != 0 {
            return false;
        }
        self.sprite_return_if_lifted_permissive(slot)
    }

    pub fn sprite_check_if_lifted_permissive(&mut self, slot: usize) {
        self.sprite_return_if_lifted_permissive(slot);
    }
}
