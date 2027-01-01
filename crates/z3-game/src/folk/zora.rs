//! The people of the water.

use super::*;

impl<R: FolkRuntime> Folk<'_, '_, R> {
    pub fn sprite_55_zora(&mut self, slot: usize) {
        if self.game.sprite(slot).scratch_e() != 0 {
            self.sprite_fireball(slot);
        } else {
            self.sprite_zora_main(slot);
        }
    }

    pub fn sprite_zora_main(&mut self, slot: usize) {
        if self.game.sprite(slot).ai_state() == 0 {
            self.runtime.prep_cel_coord(self.game, slot);
        } else {
            self.zora_draw(slot);
        }
        Mind::new(self.game, self.runtime).swimmer(slot, &mut |mind, slot| {
            FolkRuntime::sprite_spawn_fireball(mind.host, mind.game, slot)
        });
    }

    pub fn zora_draw(&mut self, slot: usize) {
        const X: [i8; 26] = [
            4, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, -4, 11, 0, 4, -8, 18, -8, 18,
        ];
        const Y: [i8; 26] = [
            4, 4, 0, 0, 0, 0, 0, -3, 0, -3, -3, -3, -3, -3, -3, -3, -6, -6, -8, -9, -3, 5, -10,
            -11, -10, -11,
        ];
        const CHARACTER: [u8; 26] = [
            0xa8, 0xa8, 0x88, 0x88, 0x88, 0x88, 0x88, 0xa4, 0x88, 0xa4, 0xa4, 0xa4, 0xa6, 0xa6,
            0xa4, 0xc0, 0x8a, 0x8a, 0xae, 0xaf, 0xa6, 0x8d, 0xcf, 0xcf, 0xdf, 0xdf,
        ];
        const FLAGS: [u8; 26] = [
            0x25, 0x25, 0x25, 0x25, 0xe5, 0xe5, 0x25, 0x20, 0xe5, 0x20, 0x20, 0x20, 0x20, 0x20,
            0x20, 0x24, 0x25, 0x25, 0x24, 0x64, 0x20, 0x26, 0x24, 0x64, 0x24, 0x64,
        ];
        const BIG: [u8; 26] = [
            0, 0, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 0, 0, 2, 0, 0, 0, 0, 0,
        ];
        let Some(info) = self.runtime.prep_cel_coord_or_double_ret(self.game, slot) else {
            return;
        };
        let first_cel = crate::cel::current_index(self.game);
        let base = usize::from(self.game.sprite(slot).graphics()) * 2;
        for (entry, piece) in (0..2).rev().enumerate() {
            let index = base + piece;
            let flags = FLAGS[index];
            crate::cel::set_helper0(
                self.game,
                first_cel + entry,
                info.x.wrapping_add(X[index] as i16 as u16),
                info.y.wrapping_add(Y[index] as i16 as u16),
                CHARACTER[index],
                flags | if flags & 0xf != 0 { 0 } else { info.flags },
                BIG[index],
            );
        }
    }

    pub fn sprite_52_king_zora(&mut self, slot: usize) {
        self.zora_king_draw(slot);
        self.mind().water_king(
            slot,
            FLIPPER_OFFER,
            0x143,
            0x146,
            &mut |mind, k| Folk::of(mind).sprite_spawn_big_splash(k),
            &mut |mind, k| mind.host.sprite_zora_regurgitate_flippers(mind.game, k),
        );
    }

    pub fn zora_king_draw(&mut self, slot: usize) {
        let Some(mut info) = self.runtime.prep_cel_coord_or_double_ret(self.game, slot) else {
            return;
        };
        if self.game.sprite(slot).ai_state() >= 2 {
            const X: [i8; 52] = [
                -8, 8, -8, 8, -8, 8, -8, 8, -8, 8, -8, 8, -8, 8, -8, 8, 0, 0, 0, 0, 0, 0, 0, 0, -8,
                8, -8, 8, -8, 8, -8, 8, -8, 8, -8, 8, -8, 8, -8, 8, -9, 9, -9, 9, -10, 10, -10, 10,
                -11, 11, -11, 11,
            ];
            const Y: [i8; 52] = [
                -18, -18, -2, -2, -18, -18, -2, -2, -18, -18, -2, -2, -12, -12, 4, 4, 0, 0, 0, 0,
                0, 0, 0, 0, -8, -8, 8, 8, -8, -8, 8, 8, -8, -8, 8, 8, -8, -8, 8, 8, -5, -5, 5, 5,
                -5, -5, 5, 5, -5, -5, 5, 5,
            ];
            const CHARACTER: [u8; 52] = [
                0xc0, 0xc0, 0xe0, 0xe0, 0xc2, 0xea, 0xe2, 0xe2, 0xea, 0xc2, 0xe2, 0xe2, 0xc0, 0xc0,
                0xe4, 0xe6, 0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0xc4, 0xc6, 0xe4, 0xe6,
                0xc6, 0xc4, 0xe6, 0xe4, 0xe6, 0xe4, 0xc6, 0xc4, 0xe4, 0xe6, 0xc4, 0xc6, 0x88, 0x88,
                0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0x88, 0x88,
            ];
            const FLAGS: [u8; 52] = [
                0, 0x40, 0, 0x40, 0, 0x40, 0, 0x40, 0, 0x40, 0, 0x40, 0, 0x40, 5, 5, 5, 5, 5, 5,
                0xc5, 0xc5, 0xc5, 0xc5, 5, 5, 5, 5, 0x45, 0x45, 0x45, 0x45, 0xc5, 0xc5, 0xc5, 0xc5,
                0x85, 0x85, 0x85, 0x85, 4, 0x44, 0x84, 0xc4, 4, 0x44, 0x84, 0xc4, 4, 0x44, 0x84,
                0xc4,
            ];
            let first_cel = crate::cel::current_index(self.game);
            let base = usize::from(self.game.sprite(slot).graphics()) * 4;
            for (entry, piece) in (0..4).rev().enumerate() {
                let index = base + piece;
                let flags = FLAGS[index];
                crate::cel::write(
                    self.game,
                    first_cel + entry,
                    z3_engine::drawing::cel::CelEnt {
                        x: info.x.wrapping_add(X[index] as i16 as u16) as u8,
                        y: info.y.wrapping_add(Y[index] as i16 as u16) as u8,
                        charnum: CHARACTER[index],
                        flags: (if flags & 0xf != 0 {
                            flags
                        } else {
                            flags | info.flags
                        }) | 0x20,
                    },
                );
            }
            self.body().sprite_correct_cel_entries(slot, 3, 2);
            let Some(next_info) = self.runtime.prep_cel_coord_or_double_ret(self.game, slot) else {
                return;
            };
            info = next_info;
        }
        let splash_timer = self.game.sprite(slot).aux2_delay();
        if splash_timer == 0 {
            return;
        }
        const X: [i8; 8] = [-23, 23, 23, 23, -20, -15, 13, 18];
        const Y: [i8; 8] = [-8, -8, -8, -8, -7, 0, 0, -7];
        const CHARACTER: [u8; 8] = [0xae, 0xae, 0xae, 0xae, 0xac, 0xac, 0xac, 0xac];
        const FLAGS: [u8; 8] = [0, 0x40, 0x40, 0x40, 0, 0, 0x40, 0x40];
        self.body().cel_allocate_from_region_c(0x10);
        let first_cel = crate::cel::current_index(self.game);
        let base = usize::from(splash_timer >> 1 & 4);
        for (entry, piece) in (0..4).rev().enumerate() {
            let index = base + piece;
            crate::cel::set_plain(
                self.game,
                first_cel + entry,
                info.x.wrapping_add(X[index] as i16 as u16) as u8,
                info.y.wrapping_add(Y[index] as i16 as u16) as u8,
                CHARACTER[index],
                FLAGS[index] | 0x24,
                2,
            );
        }
    }

    pub fn sprite_56_walking_zora(&mut self, slot: usize) {
        const SURFACING_GRAPHICS: [u8; 16] = [4, 3, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 0, 0];
        const RECRUIT_GRAPHICS: [u8; 8] = [0, 2, 4, 6, 1, 3, 5, 7];
        if self.game.sprite(slot).scratch_f() != 0 {
            self.game.set_sprite_scratch_f(slot, 0);
            self.game.set_sprite_scratch_b(slot, 3);
            self.game.set_sprite_scratch_g(slot, 192);
            self.game.set_sprite_signed_field(
                slot,
                SpriteField::VelocityX,
                self.game.sprite(slot).signed_field(SpriteField::RecoilX) >> 1,
            );
            self.game.set_sprite_signed_field(
                slot,
                SpriteField::VelocityY,
                self.game.sprite(slot).signed_field(SpriteField::RecoilY) >> 1,
            );
        }
        match self.game.sprite(slot).scratch_b() {
            0 => {
                self.runtime.prep_cel_coord(self.game, slot);
                if self.body().sprite_return_if_inactive(slot) {
                    return;
                }
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.set_sprite_main_delay(slot, 127);
                    self.game.set_sprite_scratch_b(
                        slot,
                        self.game.sprite(slot).scratch_b().wrapping_add(1),
                    );
                    self.game
                        .set_sprite_flags3(slot, self.game.sprite(slot).flags3() | 0x40);
                }
            }
            1 => {
                self.zora_draw(slot);
                if self.body().sprite_return_if_inactive(slot) {
                    return;
                }
                let delay = self.game.sprite(slot).main_delay();
                self.game.set_sprite_ignore_projectile(slot, delay);
                if delay == 0 {
                    self.game
                        .set_sprite_flags3(slot, self.game.sprite(slot).flags3() & !0x40);
                    self.runtime.queue_sfx2_with_pan(self.game, slot, 0x28);
                    self.game.set_sprite_scratch_b(
                        slot,
                        self.game.sprite(slot).scratch_b().wrapping_add(1),
                    );
                    self.game.set_sprite_velocity_z(slot, 48);
                    let direction = self.body().sprite_direction_to_face_link(slot).0;
                    self.game.set_sprite_head_direction(slot, direction);
                    self.game.set_sprite_scratch_d(slot, direction);
                } else {
                    self.game
                        .set_sprite_graphics(slot, SURFACING_GRAPHICS[usize::from(delay >> 3)]);
                }
            }
            2 => {
                let graphics_index = usize::from(self.game.sprite(slot).subtype2() >> 1 & 4)
                    + usize::from(self.game.sprite(slot).scratch_d());
                self.game
                    .set_sprite_graphics(slot, RECRUIT_GRAPHICS[graphics_index]);
                self.walking_zora_draw(slot);
                if self.body().sprite_return_if_inactive(slot) {
                    return;
                }
                self.body().sprite_check_damage_to_and_from_link(slot);
                self.body().sprite_move_z(slot);
                self.game.set_sprite_velocity_z(
                    slot,
                    self.game.sprite(slot).velocity_z().wrapping_sub(2),
                );
                if (self.game.sprite(slot).z().wrapping_sub(1) as i8) < 0 {
                    if (self.game.sprite(slot).velocity_z().wrapping_add(16) as i8) < 0 {
                        self.game.set_sprite_velocity_x(slot, 0);
                        self.game.set_sprite_velocity_y(slot, 0);
                    }
                    self.game.set_sprite_z(slot, 0);
                    self.game.set_sprite_velocity_z(slot, 0);
                    if ((slot as u8) ^ self.game.scene().frame) & 15 == 0 {
                        let direction = self.body().sprite_direction_to_face_link(slot).0;
                        self.game.set_sprite_head_direction(slot, direction);
                        if ((slot as u8) ^ self.game.scene().frame) & 31 == 0 {
                            self.game.set_sprite_scratch_d(slot, direction);
                            self.body().sprite_apply_speed_towards_link(slot, 8);
                        }
                    }
                }
                self.body().sprite_move_xy(slot);
                let _ = self.body().sprite_check_tile_collision(slot);
                if (self.game.sprite(slot).z().wrapping_sub(1) as i8) < 0 {
                    self.walking_zora_adjust_shadow(slot);
                    if self.game.cast().tile_kind == 8 {
                        self.body().sprite_kill_self(slot);
                        self.runtime.queue_sfx2_with_pan(self.game, slot, 0x28);
                        self.game.set_sprite_state(slot, 3);
                        self.game.set_sprite_main_delay(slot, 15);
                        self.game.set_sprite_ai_state(slot, 0);
                        self.game.set_sprite_flags2(slot, 3);
                    }
                }
                self.game
                    .set_sprite_subtype2(slot, self.game.sprite(slot).subtype2().wrapping_add(1));
            }
            3 => {
                self.body().sprite_check_damage_from_link(slot);
                if self.game.scene().frame & 3 == 0 {
                    let timer = self.game.sprite(slot).scratch_g().wrapping_sub(1);
                    self.game.set_sprite_scratch_g(slot, timer);
                    if timer == 0 {
                        self.game.set_sprite_scratch_b(slot, 2);
                        if self.game.sprite(slot).state() == 10 {
                            self.game.hero_mut().carries = 0;
                            self.game.hero_mut().lift_state = 0;
                        }
                        self.game.set_sprite_state(slot, 9);
                    }
                }
                if self.game.sprite(slot).scratch_g() < 48 && self.game.scene().frame & 1 == 0 {
                    let offset: i16 = if self.game.scene().frame & 2 != 0 {
                        -1
                    } else {
                        1
                    };
                    self.set_sprite_x(slot, self.sprite_x(slot).wrapping_add(offset as u16));
                }
                self.game.set_sprite_graphics(slot, 0);
                self.game.set_sprite_wall_collision(slot, 0);
                self.walking_zora_draw_water_ripples(slot);
                self.game
                    .set_sprite_flags2(slot, self.game.sprite(slot).flags2().wrapping_sub(2));
                self.body().sprite_draw_single_large(slot);
                self.game
                    .set_sprite_flags2(slot, self.game.sprite(slot).flags2().wrapping_add(2));
                self.game.set_sprite_animation_clock(slot, 0);
                if self.body().sprite_return_if_inactive(slot)
                    || self.body().sprite_return_if_recoiling(slot)
                {
                    return;
                }
                self.body().sprite_move_xy(slot);
                self.body().thrown_sprite_tile_and_sprite_interaction(slot);
                self.walking_zora_adjust_shadow(slot);
            }
            _ => {}
        }
    }

    pub fn walking_zora_adjust_shadow(&mut self, slot: usize) {
        self.game.set_sprite_animation_clock(
            slot,
            u8::from(self.game.sprite(slot).z() == 0 && self.game.cast().tile_kind == 9),
        );
    }

    pub fn walking_zora_draw(&mut self, slot: usize) {
        const CHARACTER: [u8; 4] = [0xce, 0xce, 0xa4, 0xee];
        const FLAGS: [u8; 4] = [0x40, 0, 0, 0];
        const CHARACTER_2: [u8; 8] = [0xcc, 0xec, 0xcc, 0xec, 0xe8, 0xe8, 0xca, 0xca];
        const FLAGS_2: [u8; 8] = [0x40, 0x40, 0, 0, 0, 0x40, 0, 0x40];
        self.walking_zora_draw_water_ripples(slot);
        let Some(mut info) = self.runtime.prep_cel_coord_or_double_ret(self.game, slot) else {
            return;
        };
        let graphics = usize::from(self.game.sprite(slot).graphics());
        if graphics == 0 || graphics == 2 {
            info.y = info.y.wrapping_sub(1);
        }
        let direction = usize::from(self.game.sprite(slot).head_direction());
        let first_cel = crate::cel::current_index(self.game);
        crate::cel::set_helper0(
            self.game,
            first_cel,
            info.x,
            info.y.wrapping_sub(6),
            CHARACTER[direction],
            info.flags | FLAGS[direction],
            2,
        );
        crate::cel::set_helper0(
            self.game,
            first_cel + 1,
            info.x,
            info.y.wrapping_add(2),
            CHARACTER_2[graphics],
            info.flags | FLAGS_2[graphics],
            2,
        );
        if self.game.sprite(slot).animation_clock() == 0 {
            self.runtime.sprite_draw_shadow(self.game, slot, &info);
        }
    }

    pub fn walking_zora_draw_water_ripples(&mut self, slot: usize) {
        if self.game.sprite(slot).animation_clock() != 0 {
            self.sprite_draw_water_ripple_with_cel_adjust(slot);
        }
    }
}
