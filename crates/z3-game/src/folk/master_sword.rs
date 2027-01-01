//! The sword in its stone, its lights, and false ones.

use super::*;

impl<R: FolkRuntime> Folk<'_, '_, R> {
    pub const fn sprite_prep_fake_sword(_slot: usize) {}

    pub fn sprite_62_master_sword(&mut self, slot: usize) {
        match self.game.sprite(slot).subtype2() {
            0 => self.master_sword_main(slot),
            1 => self.sprite_master_sword_light_fountain(slot),
            2 => self.sprite_master_sword_light_beam(slot),
            3 => self.sprite_master_sword_prop(slot),
            4 => self.sprite_master_sword_light_well(slot),
            _ => {}
        }
    }

    pub fn master_sword_main(&mut self, slot: usize) {
        let screen = usize::from(self.game.area().number.to_le_bytes()[0]);
        if self.game.scene().module != 26 && self.game.history().prize_is_taken(screen) {
            self.game.set_sprite_state(slot, 0);
            return;
        }
        let state = self.game.sprite(slot).ai_state();
        if state != 5 {
            self.master_sword_draw(slot);
        }
        match state {
            0 => {
                if self.body().sprite_check_if_link_is_busy()
                    || !self.body().sprite_check_damage_to_link_same_layer(slot)
                    || self.game.hero().facing != 2
                    || self.game.buttons().pressed_more & 0x80 == 0
                    || self.game.pack().pendants & 7 != 7
                {
                    return;
                }
                self.game.sounds_mut().song = 10;
                self.game.hero_mut().untouchable = 1;
                self.master_sword_spawn_pendant_prop(slot, 9);
                self.master_sword_spawn_pendant_prop(slot, 11);
                self.master_sword_spawn_pendant_prop(slot, 15);
                self.master_sword_spawn_light_well(slot);
                self.game.set_sprite_ai_state(slot, 1);
                self.game.set_sprite_main_delay(slot, 240);
            }
            1 => {
                if self.game.sprite(slot).main_delay() == 0 {
                    self.master_sword_spawn_light_fountain(slot);
                    self.game.set_sprite_ai_state(slot, 2);
                    self.game.set_sprite_main_delay(slot, 192);
                }
                self.game.hero_mut().raised_sword_pose = 10;
                self.game.hero_mut().is_held = 1;
            }
            2 => {
                if self.game.sprite(slot).main_delay() == 0 {
                    self.master_sword_spawn_light_beam(slot, 0, 0xff);
                    self.game.set_sprite_ai_state(slot, 3);
                    self.game.set_sprite_main_delay(slot, 8);
                }
                self.game.hero_mut().raised_sword_pose = 10;
                self.game.hero_mut().is_held = 1;
            }
            3 => {
                if self.game.sprite(slot).main_delay() == 0 {
                    self.master_sword_spawn_light_beam(slot, 1, 0xff);
                    self.game.set_sprite_ai_state(slot, 4);
                    self.game.set_sprite_main_delay(slot, 16);
                }
                self.game.hero_mut().raised_sword_pose = 11;
                self.game.hero_mut().is_held = 1;
            }
            4 => {
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.history_mut().take_prize(screen);
                    self.game.hero_mut().receipt_method = 0;
                    self.runtime.link_receive_item(self.game, 1, 0);
                    self.game.story_mut().map_marker = 5;
                    self.game.hero_mut().raised_sword_pose = 0;
                    self.game.set_sprite_ai_state(slot, 5);
                }
            }
            5 => self.game.set_sprite_state(slot, 0),
            _ => {}
        }
    }

    pub fn sprite_master_sword_light_fountain(&mut self, slot: usize) {
        const GRAPHICS: [u8; 9] = [0, 1, 1, 2, 2, 2, 1, 1, 0];
        const NUM_LIGHT_BEAMS: [u8; 9] = [0, 0, 1, 1, 2, 2, 0, 0, 0];
        self.sprite_draw_light_fountain(slot);
        let clock = self.game.sprite(slot).scratch_a().wrapping_add(1);
        self.game.set_sprite_scratch_a(slot, clock);
        if clock == 0 {
            self.game
                .set_sprite_scratch_c(slot, self.game.sprite(slot).scratch_c().wrapping_add(1));
            self.game.set_sprite_state(slot, 0);
        }
        self.game.set_sprite_scratch_d(slot, clock >> 2 & 3);
        let frame = usize::from(clock >> 5 & 7);
        self.game.set_sprite_graphics(slot, GRAPHICS[frame]);
        if NUM_LIGHT_BEAMS[frame] != 0 {
            self.master_sword_spawn_light_beam(slot, clock >> 2 & 1, NUM_LIGHT_BEAMS[frame]);
        }
    }

    pub fn sprite_master_sword_light_well(&mut self, slot: usize) {
        self.sprite_draw_light_fountain(slot);
        let clock = self.game.sprite(slot).scratch_a().wrapping_add(1);
        self.game.set_sprite_scratch_a(slot, clock);
        if clock == 0 {
            self.game
                .set_sprite_scratch_c(slot, self.game.sprite(slot).scratch_c().wrapping_add(1));
            self.game.set_sprite_state(slot, 0);
        }
        self.game.set_sprite_scratch_d(slot, clock >> 2 & 3);
        self.game.set_sprite_graphics(slot, 0);
    }

    pub fn sprite_draw_light_fountain(&mut self, slot: usize) {
        const DATA: [DrawMultipleData; 12] = [
            DrawMultipleData {
                x: -6,
                y: 4,
                char_flags: 0x0082,
                ext: 2,
            },
            DrawMultipleData {
                x: -6,
                y: 4,
                char_flags: 0x4082,
                ext: 2,
            },
            DrawMultipleData {
                x: -6,
                y: 4,
                char_flags: 0xc082,
                ext: 2,
            },
            DrawMultipleData {
                x: -6,
                y: 4,
                char_flags: 0x8082,
                ext: 2,
            },
            DrawMultipleData {
                x: -6,
                y: 4,
                char_flags: 0x00a0,
                ext: 2,
            },
            DrawMultipleData {
                x: -6,
                y: 4,
                char_flags: 0x40a0,
                ext: 2,
            },
            DrawMultipleData {
                x: -6,
                y: 4,
                char_flags: 0xc0a0,
                ext: 2,
            },
            DrawMultipleData {
                x: -6,
                y: 4,
                char_flags: 0x80a0,
                ext: 2,
            },
            DrawMultipleData {
                x: -6,
                y: 4,
                char_flags: 0x0080,
                ext: 2,
            },
            DrawMultipleData {
                x: -6,
                y: 4,
                char_flags: 0x4080,
                ext: 2,
            },
            DrawMultipleData {
                x: -6,
                y: 4,
                char_flags: 0xc080,
                ext: 2,
            },
            DrawMultipleData {
                x: -6,
                y: 4,
                char_flags: 0x8080,
                ext: 2,
            },
        ];
        self.body().cel_allocate_from_region_c(4);
        let index = usize::from(self.game.sprite(slot).graphics()) * 4
            + usize::from(self.game.sprite(slot).scratch_d());
        self.runtime
            .draw_multiple(self.game, slot, &DATA[index..index + 1]);
    }

    pub fn master_sword_spawn_light_well(&mut self, slot: usize) {
        let (spawned, info) = self
            .runtime
            .sprite_spawn_dynamically(self.game, slot, 0x62)
            .expect("MasterSword_SpawnLightWell spawn must succeed");
        self.set_spawned_coordinates(spawned, &info);
        self.game.set_sprite_subtype2(spawned, 4);
        self.game.set_sprite_cel_flags(spawned, 5);
        self.game.set_sprite_flags2(spawned, 0);
    }

    pub fn master_sword_spawn_light_fountain(&mut self, slot: usize) {
        let (spawned, info) = self
            .runtime
            .sprite_spawn_dynamically(self.game, slot, 0x62)
            .expect("MasterSword_SpawnLightFountain spawn must succeed");
        self.set_spawned_coordinates(spawned, &info);
        self.game.set_sprite_subtype2(spawned, 1);
        self.game.set_sprite_cel_flags(spawned, 5);
        self.game.set_sprite_flags2(spawned, 0);
    }

    pub fn sprite_master_sword_light_beam(&mut self, slot: usize) {
        self.body().sprite_draw_single_large(slot);
        if self.game.sprite(slot).scratch_a() != 0 {
            self.body().sprite_move_xy(slot);
            if self.game.scene().frame & 3 != 0 {
                return;
            }
            self.master_sword_spawn_replacement_light_beam(slot);
        }
        let lifetime = self.game.sprite(slot).scratch_b().wrapping_sub(1);
        self.game.set_sprite_scratch_b(slot, lifetime);
        if lifetime == 0 {
            self.game.set_sprite_state(slot, 0);
        }
    }

    pub fn master_sword_spawn_replacement_light_beam(&mut self, slot: usize) {
        let Some((spawned, info)) = self.runtime.sprite_spawn_dynamically(self.game, slot, 0x62)
        else {
            return;
        };
        self.set_sprite_x(spawned, info.r0_x);
        self.set_sprite_y(spawned, info.r2_y);
        self.game.set_sprite_subtype2(spawned, 2);
        self.game.set_sprite_scratch_b(spawned, 3);
        self.game
            .set_sprite_graphics(spawned, self.game.sprite(slot).graphics());
        self.game
            .set_sprite_cel_flags(spawned, self.game.sprite(slot).cel_flags());
        self.game.set_sprite_flags2(spawned, 0);
    }

    pub fn master_sword_spawn_light_beam(&mut self, slot: usize, pattern: u8, lifetime: u8) {
        const X_VELOCITY: [[i8; 2]; 4] = [[0, -48], [0, 48], [-96, -48], [96, 48]];
        const Y_VELOCITY: [[i8; 2]; 4] = [[-96, -48], [96, 48], [0, 48], [0, -48]];
        const GRAPHICS: [[u8; 2]; 4] = [[1, 0], [1, 0], [3, 2], [3, 2]];
        const FLAGS: [[u8; 2]; 4] = [[5, 0x45], [5, 0x45], [5, 5], [5, 5]];
        let pattern = usize::from(pattern);
        for beam in 0..4 {
            let Some((spawned, info)) =
                self.runtime.sprite_spawn_dynamically(self.game, slot, 0x62)
            else {
                return;
            };
            self.set_sprite_x(spawned, info.r0_x.wrapping_sub(4));
            self.set_sprite_y(spawned, info.r2_y.wrapping_add(4));
            self.game.set_sprite_subtype2(spawned, 2);
            self.game.set_sprite_scratch_a(spawned, 2);
            self.game.set_sprite_flags2(spawned, 0);
            self.game.set_sprite_signed_field(
                spawned,
                SpriteField::VelocityX,
                X_VELOCITY[beam][pattern],
            );
            self.game.set_sprite_signed_field(
                spawned,
                SpriteField::VelocityY,
                Y_VELOCITY[beam][pattern],
            );
            self.game
                .set_sprite_graphics(spawned, GRAPHICS[beam][pattern]);
            self.game
                .set_sprite_cel_flags(spawned, FLAGS[beam][pattern]);
            self.game.set_sprite_scratch_b(spawned, lifetime);
        }
    }

    pub fn master_sword_spawn_pendant_prop(&mut self, slot: usize, cel_flags: u8) {
        const X_VELOCITY: [i8; 4] = [-4, 4, 0, 0];
        const Y_VELOCITY: [i8; 4] = [-2, -2, -4, -4];
        let Some((spawned, _)) = self.runtime.sprite_spawn_dynamically(self.game, slot, 0x62)
        else {
            return;
        };
        self.game.set_sprite_cel_flags(spawned, cel_flags);
        self.set_sprite_x(spawned, self.game.hero().x);
        self.set_sprite_y(spawned, self.game.hero().y.wrapping_add(8));
        self.game.set_sprite_graphics(spawned, 4);
        self.game.set_sprite_subtype2(spawned, 3);
        self.game.set_sprite_flags2(spawned, 64);
        self.game.set_sprite_main_delay(spawned, 228);
        let direction = usize::from(cel_flags >> 1 & 3);
        self.game
            .set_sprite_signed_field(spawned, SpriteField::VelocityX, X_VELOCITY[direction]);
        self.game
            .set_sprite_signed_field(spawned, SpriteField::VelocityY, Y_VELOCITY[direction]);
    }

    pub fn sprite_master_sword_prop(&mut self, slot: usize) {
        self.body().cel_allocate_from_region_b(4);
        self.body().sprite_draw_single_large(slot);
        match self.game.sprite(slot).ai_state() {
            0 => {
                self.body().sprite_move_xy(slot);
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.set_sprite_ai_state(slot, 1);
                    self.game.set_sprite_main_delay(slot, 208);
                    self.game
                        .set_sprite_scratch_a(slot, self.game.sprite(slot).cel_flags());
                }
            }
            1 => {
                self.game.set_sprite_cel_flags(
                    slot,
                    (self.game.sprite(slot).cel_flags() & !0xe)
                        | ((((slot << 1) as u8) ^ self.game.scene().frame) & 0xe),
                );
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.set_sprite_ai_state(slot, 2);
                    self.game
                        .set_sprite_cel_flags(slot, self.game.sprite(slot).scratch_a());
                }
            }
            2 => {
                self.body().sprite_move_xy(slot);
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.set_sprite_velocity_x(
                        slot,
                        self.game.sprite(slot).velocity_x().wrapping_shl(1),
                    );
                    self.game.set_sprite_velocity_y(
                        slot,
                        self.game.sprite(slot).velocity_y().wrapping_shl(1),
                    );
                    self.game.set_sprite_main_delay(slot, 6);
                }
                let lifetime = self.game.sprite(slot).scratch_e().wrapping_add(1);
                self.game.set_sprite_scratch_e(slot, lifetime);
                if lifetime == 0 {
                    self.game.set_sprite_state(slot, 0);
                }
            }
            _ => {}
        }
    }

    pub fn master_sword_draw(&mut self, slot: usize) {
        const X: [i8; 6] = [-8, 0, -8, 0, -8, 0];
        const Y: [i8; 6] = [-8, -8, 0, 0, 8, 8];
        const CHARACTER: [u8; 6] = [0xc3, 0xc4, 0xd3, 0xd4, 0xe0, 0xf0];
        let Some(info) = self.runtime.prep_cel_coord_or_double_ret(self.game, slot) else {
            return;
        };
        let first_cel = crate::cel::current_index(self.game);
        for (entry, piece) in (0..6).rev().enumerate() {
            crate::cel::write(
                self.game,
                first_cel + entry,
                z3_engine::drawing::cel::CelEnt {
                    x: info.x.wrapping_add(X[piece] as i16 as u16) as u8,
                    y: info.y.wrapping_add(Y[piece] as i16 as u16) as u8,
                    charnum: CHARACTER[piece],
                    flags: info.flags,
                },
            );
        }
        self.body().sprite_correct_cel_entries(slot, 5, 0);
    }

    pub fn sprite_e8_fake_sword(&mut self, slot: usize) {
        self.fake_sword_draw(slot);
        if self.body().sprite_return_if_paused(slot) {
            return;
        }
        if self.game.sprite(slot).unknown3() == 3 {
            if self.game.sprite(slot).scratch_c() == 0 {
                self.game.set_sprite_scratch_c(slot, 1);
                self.body().sprite_show_message_unconditional(0x6f);
            }
        } else {
            self.body().sprite_move_xy(slot);
            self.body().thrown_sprite_tile_and_sprite_interaction(slot);
        }
    }

    pub fn fake_sword_draw(&mut self, slot: usize) {
        const PIECES: [DrawMultipleData; 2] = [
            DrawMultipleData {
                x: 4,
                y: 0,
                char_flags: 0x00f4,
                ext: 0,
            },
            DrawMultipleData {
                x: 4,
                y: 8,
                char_flags: 0x00f5,
                ext: 0,
            },
        ];
        let _ = self
            .runtime
            .draw_multiple_player_deferred_slice(self.game, slot, &PIECES);
    }
}
