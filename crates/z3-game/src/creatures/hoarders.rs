//! Hoarders, and things that are thrown and broken.

use super::*;

impl<R: CreaturesRuntime> Creatures<'_, '_, R> {
    pub fn sprite_17_hoarder(&mut self, k: usize) {
        if self.game.sprite(k).ai_state() != 0 {
            self.sprite_hoarder_frantic(k);
        } else {
            self.sprite_hoarder_covered(k);
        }
    }

    pub fn sprite_hoarder_covered(&mut self, k: usize) {
        self.covered_rupee_crab_draw(k);
        let kind = self.game.sprite(k).kind();
        let cover = Cover {
            is_heavy: kind == 0x3e,
            breaks_as: if kind == 0x17 { 2 } else { 1 },
            thrown: 0xec,
        };
        Mind::new(self.game, self.runtime).hoarder_hidden(
            k,
            cover,
            &mut |mind, k| {
                CreaturesRuntime::direction_to_face_link_with_differences(mind.host, mind.game, k)
            },
            &mut |mind, source| CreaturesRuntime::spawn_dynamic(mind.host, mind.game, source, 0x3e),
            &mut |mind, slot| CreaturesRuntime::set_spawned_coordinates(mind.host, mind.game, slot),
        );
    }

    pub fn sprite_hoarder_frantic(&mut self, k: usize) {
        self.runtime.draw_single_large(self.game, k);
        Mind::new(self.game, self.runtime).hoarder(
            k,
            [0xd9, 0xdb],
            &mut |mind, source, kind, slot| {
                CreaturesRuntime::spawn_dynamic_ex(mind.host, mind.game, source, kind, slot)
            },
            &mut |mind, slot| CreaturesRuntime::set_spawned_coordinates(mind.host, mind.game, slot),
        );
    }

    pub fn covered_rupee_crab_draw(&mut self, k: usize) {
        const Y: [i8; 12] = [0, 0, 0, -3, 0, -5, 0, -6, 0, -6, 0, -6];
        const CHARACTER: [u8; 12] = [
            0x44, 0x44, 0xe8, 0x44, 0xe8, 0x44, 0xe6, 0x44, 0xe8, 0x44, 0xe6, 0x44,
        ];
        const FLAGS: [u8; 12] = [0, 0xc, 3, 0xc, 3, 0xc, 3, 0xc, 3, 0xc, 0x43, 0xc];
        let Some((x, y, base_flags)) = self.runtime.prep_cel_with_flags_wide(self.game, k) else {
            return;
        };
        if self.game.look().loaded_characters >= 3 {
            return;
        }
        let character_offset = if self.game.sprite(k).kind() == 0x17 {
            2
        } else {
            0
        };
        let graphics_offset = usize::from(self.game.sprite(k).graphics()) * 2;
        let cel_base = crate::cel::current_index(self.game);
        for (piece, i) in (0..=1).rev().enumerate() {
            let index = i + graphics_offset;
            let character = CHARACTER[index];
            crate::cel::set_helper0(
                self.game,
                cel_base + piece,
                x,
                y.wrapping_add(Y[index] as u16),
                character.wrapping_add(if character == 0x44 {
                    character_offset
                } else {
                    0
                }),
                (base_flags & !1) | FLAGS[index],
                2,
            );
        }
    }

    pub fn sprite_ec_thrown_item(&mut self, k: usize) {
        const CHARACTER: [u8; 12] = [
            0x42, 0x44, 0x46, 0, 0x46, 0x44, 0x42, 0x44, 0x44, 0, 0x46, 0x44,
        ];
        const FLAGS: [u8; 9] = [0x0c, 0x0c, 0x0c, 0, 0, 0, 0xb0, 0x08, 0xb4];
        if self.game.look().loaded_characters < 3 {
            if self.game.drawing().sorts != 0 && self.game.sprite(k).floor() != 0 {
                let slot = 0x2c + (k & 3);
                self.game.drawing_mut().cursor = (0x0800 + slot * 4) as u16;
                self.game.drawing_mut().size_cursor = (0x0a20 + slot) as u16;
            }
            let state = self.game.sprite(k).state();
            self.game.set_sprite_ignore_projectile(k, state);
            let scenery = usize::from(self.game.sprite(k).scratch_c());
            if scenery >= 6 {
                self.sprite_draw_thrown_item_gigantic(k);
            } else {
                self.runtime.draw_single_large(self.game, k);
                let world = u8::from(self.game.scene().indoors != 0)
                    + u8::from(self.game.cast().in_second_world != 0);
                let character = CHARACTER[scenery + if world >= 2 { 6 } else { 0 }];
                self.runtime.set_cel_piece_character_and_low_flags(
                    self.game,
                    0,
                    character,
                    FLAGS[scenery],
                    0x0f,
                );
                self.game.set_sprite_cel_flags(
                    k,
                    (self.game.sprite(k).cel_flags() & 0xc0) | (FLAGS[scenery] & 0x0f),
                );
            }
        }
        Mind::new(self.game, self.runtime).thrown(k);
    }

    pub fn sprite_draw_thrown_item_gigantic(&mut self, k: usize) {
        const X: [i8; 4] = [-8, 8, -8, 8];
        const Y: [i8; 4] = [-14, -14, 2, 2];
        const FLAGS: [u8; 4] = [0, 0x40, 0x80, 0xc0];
        const X2: [i8; 3] = [-6, 0, 6];
        const CEL_FLAGS: [u8; 2] = [0x0c, 0];
        let scenery = usize::from(self.game.sprite(k).scratch_c() - 6);
        self.game.set_sprite_cel_flags(k, CEL_FLAGS[scenery]);
        let Some((x, y, base_flags)) = self.runtime.prep_cel_with_flags_wide(self.game, k) else {
            return;
        };
        let cel_base = crate::cel::current_index(self.game);
        for i in (0..4).rev() {
            crate::cel::set_helper0(
                self.game,
                cel_base + (3 - i),
                x.wrapping_add_signed(i16::from(X[i])),
                y.wrapping_add_signed(i16::from(Y[i])),
                0x4a,
                FLAGS[i] | base_flags,
                2,
            );
        }
        self.body().cel_allocate_from_region_b(12);
        let world_y =
            u16::from_le_bytes([self.game.sprite(k).y_low(), self.game.sprite(k).y_high()]);
        let screen_y = world_y.wrapping_sub(self.game.camera().back_y);
        let cel_base = crate::cel::current_index(self.game);
        for i in (0..3).rev() {
            crate::cel::set_helper0(
                self.game,
                cel_base + (2 - i),
                x.wrapping_add_signed(i16::from(X2[i])),
                screen_y.wrapping_add(12),
                0x6c,
                0x24,
                2,
            );
        }
    }

    pub fn throwable_scenery_scatter_into_debris(&mut self, k: usize) {
        const X: [i8; 4] = [-8, 8, -8, 8];
        const Y: [i8; 4] = [-8, -8, 8, 8];
        let scenery = self.game.sprite(k).scratch_c();
        if (scenery as i8) >= 0 && scenery >= 6 {
            for i in (0..4).rev() {
                let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0xec) else {
                    continue;
                };
                self.runtime.set_spawned_coordinates(self.game, j);
                self.game.set_sprite_z(j, self.game.sprite(k).z());
                let x =
                    u16::from_le_bytes([self.game.sprite(j).x_low(), self.game.sprite(j).x_high()])
                        .wrapping_add(X[i] as u16);
                let y =
                    u16::from_le_bytes([self.game.sprite(j).y_low(), self.game.sprite(j).y_high()])
                        .wrapping_add(Y[i] as u16);
                self.set_sprite_x(j, x);
                self.set_sprite_y(j, y);
                self.game.set_sprite_scratch_c(j, 1);
                self.body().sprite_schedule_for_breakage(j);
                self.game
                    .set_sprite_cel_flags(j, if scenery < 7 { 12 } else { 0 });
            }
            self.game.set_sprite_state(k, 0);
            return;
        }
        self.game.set_sprite_state(k, 0);
        let Some((_, _, flags)) = self.runtime.prep_cel_with_flags(self.game, k) else {
            return;
        };
        let garnish = self.game.garnish_find_free_force();
        self.game.set_garnish_kind(garnish, 22);
        self.game.set_garnish_active_marker(22);
        self.game
            .set_garnish_x_low(garnish, self.game.sprite(k).x_low());
        self.game
            .set_garnish_x_high(garnish, self.game.sprite(k).x_high());
        let y = u16::from_le_bytes([self.game.sprite(k).y_low(), self.game.sprite(k).y_high()])
            .wrapping_sub(u16::from(self.game.sprite(k).z()))
            .wrapping_add(0x10);
        let [ylo, yhi] = y.to_le_bytes();
        self.game.set_garnish_y_low(garnish, ylo);
        self.game.set_garnish_y_high(garnish, yhi);
        self.game.set_garnish_cel_flags(garnish, flags);
        self.game
            .set_garnish_floor(garnish, self.game.sprite(k).floor());
        self.game.set_garnish_countdown(garnish, 31);
        self.game.set_garnish_source_sprite(garnish, scenery);
    }
}
