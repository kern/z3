//! Small effects, and splashes.

use super::*;

impl<R: FolkRuntime> Folk<'_, '_, R> {
    #[must_use]
    pub fn garnish_alloc_force(&self) -> usize {
        self.game.garnish_find_free_force()
    }

    #[must_use]
    pub fn garnish_alloc(&self) -> i32 {
        self.garnish_alloc_limit(29)
    }

    #[must_use]
    pub fn garnish_alloc_low(&self) -> i32 {
        self.garnish_alloc_limit(14)
    }

    #[must_use]
    pub fn garnish_alloc_limit(&self, limit: i32) -> i32 {
        self.game.garnish_find_free(limit)
    }

    pub fn garnish_alloc_overwrite_old_low(&mut self) -> usize {
        let slot = self.garnish_alloc_low();
        if slot >= 0 {
            slot as usize
        } else {
            self.advance_garnish_overwrite_cursor(14)
        }
    }

    pub fn garnish_alloc_overwrite_old(&mut self) -> usize {
        let slot = self.garnish_alloc();
        if slot >= 0 {
            slot as usize
        } else {
            self.advance_garnish_overwrite_cursor(29)
        }
    }

    pub(super) fn advance_garnish_overwrite_cursor(&mut self, reset: u8) -> usize {
        self.game.garnish_advance_overwrite_cursor(reset)
    }

    pub fn garnish_set_x(&mut self, slot: usize, x: u16) {
        self.game.garnish_mut(slot).set_x(x);
    }

    pub fn garnish_set_y(&mut self, slot: usize, y: u16) {
        self.game.garnish_mut(slot).set_y(y);
    }

    pub fn sprite_spawn_small_splash(&mut self, slot: usize) -> i32 {
        let Some((spawned, info)) = self
            .runtime
            .sprite_spawn_dynamically_ex(self.game, slot, 0xec, 14)
        else {
            return -1;
        };
        self.set_sprite_x(spawned, info.r0_x);
        self.set_sprite_y(spawned, info.r2_y);
        self.game.set_sprite_z(spawned, info.r4_z);
        self.game.sounds_mut().effect_a = 0;
        self.runtime.queue_sfx2_with_pan(self.game, slot, 0x28);
        self.game.set_sprite_state(spawned, 3);
        self.game.set_sprite_main_delay(spawned, 15);
        self.game.set_sprite_ai_state(spawned, 0);
        self.game.set_sprite_flags2(spawned, 3);
        spawned as i32
    }

    pub fn sprite_draw_large_water_turbulence(&mut self, slot: usize) {
        let saved_cel_flags = self.game.sprite(slot).cel_flags();
        let flags = if self.game.sprite(slot).subtype2() >> 1 & 1 != 0 {
            0x44
        } else {
            4
        };
        self.game.set_sprite_cel_flags(slot, flags);
        let priority = self.game.sprite(slot).object_priority() & !0xf;
        self.game.set_sprite_object_priority(slot, priority);
        self.body().cel_allocate_from_region_c(priority);
        self.runtime
            .draw_multiple(self.game, slot, &WATER_TURBULENCE_DRAW_DATA);
        self.game.set_sprite_cel_flags(slot, saved_cel_flags);
    }

    pub fn sprite_spawn_sparkle_garnish(&mut self, slot: usize) {
        const COORDINATE: [i8; 4] = [-4, 0, 4, 8];
        if self.game.scene().frame & 3 != 0 {
            return;
        }
        let garnish = self.garnish_alloc_force();
        self.game.set_garnish_kind(garnish, 0x12);
        self.game.set_garnish_active_marker(0x12);
        let x_offset = COORDINATE[usize::from(crate::misc::get_random_number(self.game) & 3)];
        let x = self.sprite_x(slot).wrapping_add(x_offset as i16 as u16);
        let y_offset = COORDINATE[usize::from(crate::misc::get_random_number(self.game) & 3)];
        let y = self.sprite_y(slot).wrapping_add(y_offset as i16 as u16);
        self.garnish_set_x(garnish, x);
        self.garnish_set_y(garnish, y);
        self.game.set_garnish_source_sprite(garnish, slot as u8);
        self.game.set_garnish_countdown(garnish, 15);
    }

    pub fn sprite_spawn_big_splash(&mut self, slot: usize) {
        const X: [i8; 8] = [-8, -5, 4, 13, 16, 13, 4, -5];
        const Y: [i8; 8] = [4, -5, -8, -5, 4, 13, 16, 13];
        const X_VELOCITY: [i8; 8] = [-8, -6, 0, 6, 8, 6, 0, -6];
        const Y_VELOCITY: [i8; 8] = [0, -6, -8, -6, 0, 6, 8, 6];
        self.runtime.queue_sfx2_with_pan(self.game, slot, 0x24);
        for index in (0..8).rev() {
            if let Some((spawned, info)) = self.runtime.sprite_spawn_dynamically(self.game, slot, 8)
            {
                self.game.set_sprite_state(spawned, 3);
                self.set_sprite_x(
                    spawned,
                    info.r0_x
                        .wrapping_add(X[index] as i16 as u16)
                        .wrapping_sub(4),
                );
                self.set_sprite_y(
                    spawned,
                    info.r2_y
                        .wrapping_add(Y[index] as i16 as u16)
                        .wrapping_sub(4),
                );
                self.game.set_sprite_signed_field(
                    spawned,
                    SpriteField::VelocityX,
                    X_VELOCITY[index],
                );
                self.game.set_sprite_signed_field(
                    spawned,
                    SpriteField::VelocityY,
                    Y_VELOCITY[index],
                );
                self.game.set_sprite_scratch_a(spawned, index as u8);
                let z_velocity = (crate::misc::get_random_number(self.game) & 15).wrapping_add(24);
                self.game.set_sprite_velocity_z(spawned, z_velocity);
                self.game.set_sprite_ai_state(spawned, 1);
                self.game.set_sprite_z(spawned, 0);
                self.game
                    .set_sprite_flags3(spawned, self.game.sprite(spawned).flags3() | 0x40);
                self.game
                    .set_sprite_ignore_projectile(spawned, self.game.sprite(spawned).flags3());
            }
        }
    }

    pub fn sprite_draw_water_ripple_with_cel_adjust(&mut self, slot: usize) {
        self.sprite_draw_water_ripple(slot);
        self.game.drawing_mut().cursor = self.game.drawing().cursor.wrapping_add(8);
        self.game.drawing_mut().size_cursor = self.game.drawing().size_cursor.wrapping_add(2);
    }

    pub fn sprite_draw_water_ripple(&mut self, slot: usize) {
        const DATA: [DrawMultipleData; 6] = [
            DrawMultipleData {
                x: 0,
                y: 10,
                char_flags: 0x01d8,
                ext: 0,
            },
            DrawMultipleData {
                x: 8,
                y: 10,
                char_flags: 0x41d8,
                ext: 0,
            },
            DrawMultipleData {
                x: 0,
                y: 10,
                char_flags: 0x01d9,
                ext: 0,
            },
            DrawMultipleData {
                x: 8,
                y: 10,
                char_flags: 0x41d9,
                ext: 0,
            },
            DrawMultipleData {
                x: 0,
                y: 10,
                char_flags: 0x01da,
                ext: 0,
            },
            DrawMultipleData {
                x: 8,
                y: 10,
                char_flags: 0x41da,
                ext: 0,
            },
        ];
        const INDEX: [usize; 4] = [0, 1, 2, 1];
        let frame = INDEX[usize::from(self.game.scene().frame >> 2 & 3)] * 2;
        self.runtime
            .draw_multiple(self.game, slot, &DATA[frame..frame + 2]);
        let first_cel = crate::cel::current_index(self.game);
        let flags = (crate::cel::read(self.game, first_cel).flags & 0x30) | 4;
        let mut first = crate::cel::read(self.game, first_cel);
        first.flags = flags;
        crate::cel::write(self.game, first_cel, first);
        let mut second = crate::cel::read(self.game, first_cel + 1);
        second.flags = flags | 0x40;
        crate::cel::write(self.game, first_cel + 1, second);
    }

    pub fn sprite_spawn_poof_garnish(&mut self, sprite: usize) {
        let garnish = self.garnish_alloc_force();
        self.game.set_garnish_kind(garnish, 10);
        self.game.set_garnish_active_marker(10);
        self.game
            .set_garnish_x_low(garnish, self.game.sprite(sprite).x_low());
        self.game
            .set_garnish_x_high(garnish, self.game.sprite(sprite).x_high());
        self.garnish_set_y(garnish, self.sprite_y(sprite).wrapping_add(16));
        self.game
            .set_garnish_source_sprite(garnish, self.game.sprite(sprite).floor());
        self.game.set_garnish_countdown(garnish, 15);
    }

    pub fn sprite_6c_mirror_portal(&mut self, slot: usize) {
        const FLAGS: [u8; 4] = [0, 0x40, 0xc0, 0x80];
        if self.game.world_state().world != 0 {
            self.game.set_sprite_state(slot, 0);
        } else {
            if self.game.area().number.to_le_bytes()[0] >= 0x80 {
                return;
            }
            if self.game.scene().step != 0x23 && self.game.look().loaded_characters < 3 {
                self.body().sprite_draw_single_large(slot);
            }
            if self.body().sprite_return_if_inactive(slot) {
                return;
            }
            let frame = usize::from(self.game.scene().frame >> 2 & 3);
            self.game.set_sprite_cel_flags(
                slot,
                (self.game.sprite(slot).cel_flags() & 0x3f) | FLAGS[frame],
            );
            if self.body().sprite_check_if_link_is_busy() {
                return;
            }
            if self.body().sprite_check_damage_to_link_same_layer(slot) {
                if self.game.sprite(slot).scratch_a() != 0
                    && self.game.hero().untouchable | self.game.hero().blinks_for == 0
                    && self.game.hero().is_held == 0
                {
                    self.game.scene_mut().step = 0x23;
                    self.game.hero_mut().caught_by_whirlpool = 1;
                    self.game.scene_mut().substep = 0;
                    self.game.hero_mut().speed_y = 0;
                    self.game.hero_mut().speed_x = 0;
                    self.game.hero_mut().action = 20;
                    self.game.area_mut().last_world =
                        self.game.area().number.to_le_bytes()[0] & 0x40;
                    self.game.set_sprite_state(slot, 0);
                }
            } else {
                self.game.set_sprite_scratch_a(slot, 1);
            }
        }
        let timer = self.game.sprite(slot).scratch_b().wrapping_add(1);
        self.game.set_sprite_scratch_b(slot, timer);
        if timer == 0 {
            self.game.set_sprite_scratch_a(slot, 1);
        }
        let (x, y) = self.game.maps().mark(Maps::PORTAL);
        self.set_sprite_x(slot, x);
        self.set_sprite_y(slot, y.wrapping_add(8));
    }
}
