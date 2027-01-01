//! People in houses and on the roads.

use super::*;

impl<R: FolkRuntime> Folk<'_, '_, R> {
    #[must_use]
    pub fn flute_boy_check_if_player_close(&self, slot: usize) -> bool {
        let sprite_x = self.sprite_x(slot);
        let sprite_y = self.sprite_y(slot).wrapping_sub(16);
        let x = self
            .game
            .hero()
            .x
            .wrapping_sub(sprite_x)
            .wrapping_sub(u16::from((sprite_y as i16) < 0));
        let y = self
            .game
            .hero()
            .y
            .wrapping_sub(sprite_y)
            .wrapping_sub(u16::from((x as i16) < 0));
        let x = if (x as i16) < 0 { !x } else { x };
        let y = if (y as i16) < 0 { !y } else { y };
        x < 48 && y < 48
    }

    pub fn fortune_teller_light_or_dark_world(&mut self, slot: usize, dark_world: bool) {
        const SAYS: Fortune = Fortune {
            poor: 0xf2,
            asks: 0xf3,
            no: 0xf5,
            names_price: 0xf4,
            prices: [10, 15, 20, 30],
        };
        self.mind()
            .fortune_teller(slot, &SAYS, dark_world, &mut |mind, k| {
                mind.host
                    .fortune_teller_perform_pseudo_science(mind.game, k);
            });
    }

    pub fn sprite_wish_pond3(&mut self, slot: usize) {
        const SAYS: WishSays = WishSays {
            asks: 0x14a,
            chooses: 0x8a,
            no: 0x14b,
            is_yours: 0x8b,
            is_sure: 0x8d,
            honest: 0x8e,
            about: [0x8f, 0x90, 0x92, 0x91, 0x93],
        };
        let is_light = self.game.world_state().world == 0;
        self.mind().wishing_water(
            slot,
            &SAYS,
            &|thing| match (is_light, thing) {
                (true, 12) => (Some(42), 0x8c, 1),
                (true, 4) => (Some(5), 0x8c, 2),
                (_, 22) => (Some(44), 0x8c, 3),
                (false, 58) => (Some(59), 0x14f, 4),
                (false, 2) => (Some(3), 0x8c, 5),
                _ => (None, 0x14d, 0),
            },
            &mut |mind, choice| {
                let item = mind.game.get_u8(at::LINK_ITEM_BOW + choice);
                mind.game.set_u8(at::LINK_ITEM_BOW + choice, 0);
                let variant = if choice == 3 || choice == 32 { 1 } else { item };
                let index = usize::from(WISH_POND_ITEM_OFFSETS[choice])
                    .wrapping_add(usize::from(variant))
                    .wrapping_sub(1);
                let picture = WISH_POND_ITEM_DATA[index];
                mind.host.add_tossed_pond_item(mind.game, picture);
                mind.host.hud_refresh_icon(mind.game);
                (item, picture)
            },
            &mut |mind, choice, count| {
                if choice == 3 {
                    mind.game.set_u8(at::LINK_ITEM_BOW + choice, count);
                }
            },
            &mut |mind, _, what| Folk::of(mind).wish_pond_does(what),
        );
    }

    /// What the original shows while the fairy comes and goes.
    pub(super) fn wish_pond_does(&mut self, what: Pond) {
        match what {
            Pond::Stills => self.runtime.link_reset_properties_a(self.game),
            Pond::Darkens => {
                self.runtime.palette_assert_translucency_swap(self.game);
                self.runtime.palette_filter_wish_ponds(self.game);
            }
            Pond::Fades => self.runtime.palette_filter_sp5f(self.game),
            Pond::Shows => {
                self.runtime.palette_revert_translucency_swap(self.game);
                self.wish_pond_blends(0, 0x20);
            }
            Pond::Dissolves => {
                self.runtime.palette_assert_translucency_swap(self.game);
                self.wish_pond_blends(2, 0x30);
            }
            Pond::Clears => {
                self.runtime.palette_filter_restore_sp5f(self.game);
                self.runtime.palette_revert_translucency_swap(self.game);
            }
        }
    }

    pub(super) fn wish_pond_blends(&mut self, layers: u8, mode: u8) {
        self.game.display_mut().blend_layers = layers;
        self.game.display_mut().blend_mode = mode;
        let changed = self.game.display().colors_changed;
        self.game.display_mut().colors_changed = changed.wrapping_add(1);
    }

    pub fn bee_put_in_bottle(&mut self, slot: usize) {
        self.runtime.bee_handle_interactions(self.game, slot);
        if self.body().sprite_return_if_inactive(slot) {
            return;
        }
        if self.mind().hears_yes() {
            let bottle = self.runtime.sprite_find_empty_bottle(self.game);
            if bottle >= 0 {
                self.game.pack_mut().bottles[bottle as usize] =
                    7_u8.wrapping_add(self.game.sprite(slot).head_direction());
                self.runtime.hud_refresh_icon(self.game);
                self.game.set_sprite_state(slot, 0);
                return;
            }
            self.body().sprite_show_message_unconditional(0xca);
        }
        self.game.set_sprite_aux4_delay(slot, 64);
        self.game.set_sprite_ai_state(slot, 1);
    }

    pub fn kiki_lying_in_wait(&mut self, slot: usize) {
        self.runtime.prep_cel_coord(self.game, slot);
        if self.body().sprite_return_if_inactive(slot) {
            return;
        }
        if self.game.hero().looks_like_bunny
            | self.game.hero().untouchable
            | self.game.hero().blinks_for
            != 0
            || self.game.companion().kind == 10
        {
            return;
        }
        let screen = usize::from(self.game.area().number.to_le_bytes()[0]);
        if self.game.history().has_changed(screen) {
            return;
        }
        if self.body().sprite_check_damage_to_link_same_layer(slot) {
            if self.game.settings().features & 4096 != 0 {
                self.game.companion_mut().was_left = 0;
            }
            self.game.companion_mut().kind = 10;
            self.game.companion_mut().waits = 0;
            self.runtime.load_follower_graphics(self.game);
            self.runtime.follower_initialize(self.game);
        }
    }

    pub fn hobo_draw(&mut self, slot: usize) {
        let offset = usize::from(self.game.sprite(slot).graphics()) * 4;
        let pieces: &[DrawMultipleData; 4] = HOBO_DRAW_DATA[offset..offset + 4]
            .try_into()
            .expect("fixed four-piece hobo frame");
        self.runtime
            .draw_multiple_player_deferred(self.game, slot, pieces);
    }

    pub fn sprite_quarrel_bros(&mut self, slot: usize) {
        self.quarrel_bros_draw(slot);
        if self.body().sprite_return_if_inactive(slot) {
            return;
        }
        let _ = self.body().sprite_track_body_to_head(slot);
        let direction = self.body().sprite_direction_to_face_link(slot).0 ^ 3;
        self.game.set_sprite_head_direction(slot, direction);
        let message = if self.game.room().number & 1 == 0 {
            0x131
        } else if self.game.room().open_doors & 0xff00 == 0 {
            0x12f
        } else {
            0x130
        };
        let _ = self.body().sprite_show_solicited_message(slot, message);
        self.body().sprite_behave_as_barrier(slot);
    }

    pub fn quarrel_bros_draw(&mut self, slot: usize) {
        const PIECES: [DrawMultipleData; 16] = [
            DrawMultipleData {
                x: 0,
                y: -12,
                char_flags: 0x0004,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x000a,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: -11,
                char_flags: 0x0004,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 1,
                char_flags: 0x400a,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: -12,
                char_flags: 0x0004,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x000a,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: -11,
                char_flags: 0x0004,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 1,
                char_flags: 0x400a,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: -12,
                char_flags: 0x0008,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x000a,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: -11,
                char_flags: 0x0008,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 1,
                char_flags: 0x400a,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: -12,
                char_flags: 0x4008,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x000a,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: -11,
                char_flags: 0x4008,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 1,
                char_flags: 0x400a,
                ext: 2,
            },
        ];
        let start = usize::from(self.game.sprite(slot).graphics()) * 2
            + usize::from(self.game.sprite(slot).scratch_d()) * 4;
        let info = self.runtime.draw_multiple_player_deferred_slice(
            self.game,
            slot,
            &PIECES[start..start + 2],
        );
        self.runtime.sprite_draw_shadow(self.game, slot, &info);
    }

    pub fn sprite_young_snitch_lady(&mut self, slot: usize) {
        self.sprite_old_snitch_lady(slot);
    }

    pub fn young_snitch_lady_draw(&mut self, slot: usize) {
        const PIECES: [DrawMultipleData; 16] = [
            DrawMultipleData {
                x: 0,
                y: -8,
                char_flags: 0x0026,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x00e8,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: -7,
                char_flags: 0x0026,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 1,
                char_flags: 0x40e8,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: -8,
                char_flags: 0x0024,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x00c2,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: -7,
                char_flags: 0x0024,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 1,
                char_flags: 0x40c2,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: -8,
                char_flags: 0x0028,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x00e4,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: -7,
                char_flags: 0x0028,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 1,
                char_flags: 0x00e6,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: -8,
                char_flags: 0x4028,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x40e4,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: -7,
                char_flags: 0x4028,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 1,
                char_flags: 0x40e6,
                ext: 2,
            },
        ];
        let start = usize::from(self.game.sprite(slot).graphics()) * 2
            + usize::from(self.game.sprite(slot).scratch_d()) * 4;
        let info = self.runtime.draw_multiple_player_deferred_slice(
            self.game,
            slot,
            &PIECES[start..start + 2],
        );
        self.runtime.sprite_draw_shadow(self.game, slot, &info);
    }

    pub fn sprite_prep_snitches(&mut self, slot: usize) {
        self.game.set_sprite_scratch_d(slot, 2);
        self.game.set_sprite_head_direction(slot, 2);
        self.game.set_sprite_ignore_projectile(
            slot,
            self.game.sprite(slot).ignore_projectile().wrapping_add(1),
        );
        self.game
            .set_sprite_scratch_a(slot, self.game.sprite(slot).x_low());
        self.game
            .set_sprite_scratch_b(slot, self.game.sprite(slot).x_high());
        self.game
            .set_sprite_signed_field(slot, SpriteField::VelocityX, -9);
    }

    pub fn sprite_old_snitch_lady(&mut self, slot: usize) {
        const X_OFFSET: [i8; 2] = [-32, 32];
        const X_VELOCITY: [i8; 4] = [0, 0, -9, 9];
        const Y_VELOCITY: [i8; 4] = [-9, 9, 0, 0];
        if self.game.sprite(slot).kind() == 0x34 {
            if self.game.sprite(slot).ai_state() < 2 {
                self.young_snitch_lady_draw(slot);
            }
        } else {
            if self.game.sprite(slot).subtype() != 0 {
                self.runtime.sprite_chicken_lady(self.game, slot);
                return;
            }
            if self.game.sprite(slot).ai_state() < 3 {
                self.runtime.lady_draw(self.game, slot);
            }
        }
        if self.body().sprite_return_if_inactive(slot) {
            return;
        }
        if self.game.sprite(slot).ai_state() < 3 {
            if self.game.scene().indoors != 0 {
                let _ = self.body().sprite_track_body_to_head(slot);
                let direction = self.body().sprite_direction_to_face_link(slot).0 ^ 3;
                self.game.set_sprite_head_direction(slot, direction);
                let _ = self.body().sprite_show_solicited_message(slot, 0xad);
                return;
            }
            if self.game.sprite(slot).ai_state() == 0
                && self.body().sprite_check_damage_to_link_same_layer(slot)
            {
                let direction = self.body().sprite_direction_to_face_link(slot).0 ^ 3;
                self.game.set_sprite_scratch_d(slot, direction);
                self.game.set_sprite_main_delay(slot, 1);
            } else if self.body().sprite_track_body_to_head(slot) {
                self.body().sprite_move_xy(slot);
            } else {
                self.game.set_sprite_main_delay(slot, 1);
            }
        }
        match self.game.sprite(slot).ai_state() {
            0 => {
                if self.game.sprite(slot).main_delay() == 0 {
                    let home = u16::from(self.game.sprite(slot).scratch_a())
                        | (u16::from(self.game.sprite(slot).scratch_b()) << 8);
                    let side = usize::from(self.game.sprite(slot).scratch_c());
                    if home.wrapping_add(X_OFFSET[side] as i16 as u16) == self.sprite_x(slot) {
                        let direction = usize::from(self.game.sprite(slot).scratch_d() ^ 1);
                        self.game.set_sprite_head_direction(slot, direction as u8);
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
                        self.game.set_sprite_scratch_c(slot, side as u8 ^ 1);
                    }
                }
                self.game
                    .set_sprite_graphics(slot, ((slot as u8) ^ self.game.scene().frame) >> 4 & 1);
                let saved_flags = self.game.sprite(slot).flags4();
                self.game.set_sprite_flags4(slot, 3);
                let message = self.body().sprite_show_message_on_contact(slot, 0x2f);
                self.game.set_sprite_flags4(slot, saved_flags);
                if message & 0x100 != 0 {
                    self.game.set_sprite_scratch_d(slot, message as u8);
                    self.runtime.snitch_spawn_guard(self.game, slot);
                    self.game.set_sprite_ai_state(slot, 1);
                }
            }
            1 => {
                let overlord = usize::from(self.game.cast().controller);
                let x = u16::from(self.game.controller_x_low(overlord))
                    | (u16::from(self.game.controller_x_high(overlord)) << 8);
                let y = u16::from(self.game.controller_y_low(overlord))
                    | (u16::from(self.game.controller_y_high(overlord)) << 8);
                if y >= self.sprite_y(slot) {
                    self.game.set_sprite_ai_state(slot, 2);
                    self.game.set_sprite_velocity_x(slot, 0);
                    self.game.set_sprite_velocity_y(slot, 0);
                    self.game.set_sprite_flags4(slot, 2);
                    let position =
                        y.wrapping_sub(self.game.area().base_y) & self.game.area().mask_y;
                    let position = position.wrapping_mul(8).wrapping_add(
                        (x >> 3).wrapping_sub(self.game.area().base_x) & self.game.area().mask_x,
                    );
                    self.runtime
                        .overworld_draw_wooden_door(self.game, position, false);
                    self.game.set_sprite_main_delay(slot, 16);
                } else {
                    self.game.hero_mut().is_held = 1;
                    let speed = self
                        .body()
                        .sprite_project_speed_towards_location(slot, x, y, 64);
                    self.game.set_sprite_velocity_x(slot, speed.x);
                    self.game.set_sprite_velocity_y(slot, speed.y);
                    self.game.set_sprite_scratch_d(slot, 0);
                    self.game.set_sprite_head_direction(slot, 0);
                    self.game.set_sprite_graphics(
                        slot,
                        ((slot as u8) ^ self.game.scene().frame) >> 3 & 1,
                    );
                }
            }
            2 => {
                if self.game.sprite(slot).main_delay() == 0 {
                    let overlord = usize::from(self.game.cast().controller);
                    let x = u16::from(self.game.controller_x_low(overlord))
                        | (u16::from(self.game.controller_x_high(overlord)) << 8);
                    let y = u16::from(self.game.controller_y_low(overlord))
                        | (u16::from(self.game.controller_y_high(overlord)) << 8);
                    self.set_sprite_x(slot, x);
                    self.set_sprite_y(slot, y);
                    let position =
                        y.wrapping_sub(self.game.area().base_y) & self.game.area().mask_y;
                    let position = position.wrapping_mul(8).wrapping_add(
                        (x >> 3).wrapping_sub(self.game.area().base_x) & self.game.area().mask_x,
                    );
                    self.runtime
                        .overworld_draw_wooden_door(self.game, position, true);
                    self.game.set_sprite_ai_state(slot, 3);
                }
                self.body().sprite_move_xy(slot);
            }
            3 => {
                self.game.set_sprite_state(slot, 0);
                self.game.hero_mut().is_held = 0;
            }
            _ => {}
        }
    }

    pub fn sprite_prep_running_man(&mut self, slot: usize) {
        self.game.set_sprite_head_direction(slot, 2);
        self.game.set_sprite_scratch_d(slot, 2);
        self.game.set_sprite_ignore_projectile(
            slot,
            self.game.sprite(slot).ignore_projectile().wrapping_add(1),
        );
    }

    pub fn sprite_running_man(&mut self, slot: usize) {
        const START_X_VELOCITY: [i8; 2] = [-24, 24];
        const X_VELOCITY: [i8; 4] = [0, 0, -54, 54];
        const Y_VELOCITY: [i8; 4] = [-54, 54, 0, 0];
        const DIRECTIONS: [i8; 4] = [3, 1, 3, -1];
        const DELAYS: [u8; 4] = [120, 24, 128, 3];
        self.running_man_draw(slot);
        if self.body().sprite_return_if_inactive(slot) {
            return;
        }
        let _ = self.body().sprite_track_body_to_head(slot);
        self.body().sprite_behave_as_barrier(slot);
        self.game.set_sprite_subtype(slot, 255);
        let _ = self.body().sprite_check_tile_collision(slot);
        let saved_flags = self.game.sprite(slot).flags4();
        self.game.set_sprite_flags4(slot, 7);
        if self.body().sprite_check_damage_to_link_same_layer(slot) {
            self.game
                .set_sprite_scratch_c(slot, self.game.sprite(slot).ai_state());
            self.game.set_sprite_ai_state(slot, 3);
        }
        self.game.set_sprite_flags4(slot, saved_flags);
        match self.game.sprite(slot).ai_state() {
            0 => {
                let _ = self.body().sprite_track_body_to_head(slot);
                let face = self.body().sprite_direction_to_face_link(slot).0;
                self.game.set_sprite_head_direction(slot, face ^ 3);
                if self.body().sprite_check_damage_to_link_same_layer(slot) {
                    self.runtime.link_cancel_dash(self.game);
                    self.game.set_sprite_scratch_d(slot, face ^ 3);
                    self.game.set_sprite_head_direction(slot, face | 2);
                    self.game.set_sprite_ai_state(slot, (face & 1) + 1);
                    self.game.set_sprite_signed_field(
                        slot,
                        SpriteField::VelocityX,
                        START_X_VELOCITY[usize::from(face & 1)],
                    );
                    self.game.set_sprite_main_delay(slot, 32);
                } else {
                    self.game.set_sprite_velocity_x(slot, 0);
                    self.game.set_sprite_velocity_y(slot, 0);
                }
            }
            1 | 2 => {
                if self.game.sprite(slot).main_delay() != 0 {
                    self.game
                        .set_sprite_graphics(slot, self.game.scene().frame >> 3 & 1);
                    self.body().sprite_move_xy(slot);
                } else {
                    self.runtime.running_boy_spawn_dust_garnish(self.game, slot);
                    self.game
                        .set_sprite_graphics(slot, self.game.scene().frame >> 2 & 1);
                    let direction = usize::from(self.game.sprite(slot).head_direction());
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
                    self.body().sprite_move_xy(slot);
                    let remaining = self.game.sprite(slot).scratch_a();
                    if remaining != 0 {
                        self.game.set_sprite_scratch_a(slot, remaining - 1);
                        return;
                    }
                    if self.game.sprite(slot).ai_state() == 1 {
                        self.game.set_sprite_scratch_a(slot, 255);
                        self.game.set_sprite_head_direction(slot, 2);
                    } else {
                        let phase = usize::from(self.game.sprite(slot).scratch_b());
                        self.game.set_sprite_scratch_b(slot, phase as u8 + 1);
                        self.game.set_sprite_scratch_a(slot, DELAYS[phase]);
                        if DIRECTIONS[phase] < 0 {
                            self.game.set_sprite_ai_state(slot, 0);
                            self.game.set_sprite_subtype2(slot, 0);
                        } else {
                            self.game
                                .set_sprite_head_direction(slot, DIRECTIONS[phase] as u8);
                        }
                    }
                }
            }
            3 => {
                self.body().sprite_show_message_unconditional(0xa6);
                let handler = self.game.hero().action;
                if handler >= 2 {
                    self.game.set_sprite_scratch_d(slot, handler);
                }
                self.game
                    .set_sprite_ai_state(slot, self.game.sprite(slot).scratch_c());
            }
            _ => {}
        }
    }

    pub fn running_man_draw(&mut self, slot: usize) {
        const PIECES: [DrawMultipleData; 16] = [
            DrawMultipleData {
                x: 0,
                y: -8,
                char_flags: 0x002c,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x08ee,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: -7,
                char_flags: 0x002c,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 1,
                char_flags: 0x48ee,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: -8,
                char_flags: 0x002a,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x08ca,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: -7,
                char_flags: 0x002a,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 1,
                char_flags: 0x48ca,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: -8,
                char_flags: 0x002e,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x08cc,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: -7,
                char_flags: 0x002e,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 1,
                char_flags: 0x08ce,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: -8,
                char_flags: 0x402e,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x48cc,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: -7,
                char_flags: 0x402e,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 1,
                char_flags: 0x48ce,
                ext: 2,
            },
        ];
        let start = (usize::from(self.game.sprite(slot).scratch_d()) * 4
            + usize::from(self.game.sprite(slot).graphics()) * 2)
            & 0xf;
        let info = self.runtime.draw_multiple_player_deferred_slice(
            self.game,
            slot,
            &PIECES[start..start + 2],
        );
        self.runtime.sprite_draw_shadow(self.game, slot, &info);
    }

    pub fn sprite_bottle_vendor(&mut self, slot: usize) {
        let visible = self.bottle_vendor_draw(slot);
        self.game.set_sprite_scratch_a(slot, visible);
        if self.body().sprite_return_if_inactive(slot) {
            return;
        }
        self.runtime.bottle_merchant_detect_fish(self.game, slot);
        let sold = (self.game.story().side_events & 2 != 0).then_some(0xd4);
        self.mind()
            .vendor(slot, BOTTLE_OFFER, sold, &CATCHES, &mut |mind, _| {
                mind.gives(0x16);
                mind.game.story_mut().side_events |= 2;
            });
    }

    pub fn bottle_vendor_draw(&mut self, slot: usize) -> u8 {
        const PIECES: [DrawMultipleData; 4] = [
            DrawMultipleData {
                x: 0,
                y: -7,
                char_flags: 0x00ac,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x0088,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: -6,
                char_flags: 0x00ac,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x00a2,
                ext: 2,
            },
        ];
        let start = usize::from(self.game.sprite(slot).graphics()) * 2;
        let info = self.runtime.draw_multiple_player_deferred_slice(
            self.game,
            slot,
            &PIECES[start..start + 2],
        );
        let mut info = info;
        self.body().sprite_draw_shadow(slot, &mut info);
        ((info.x | info.y) >> 8) as u8
    }

    pub fn sprite_aginah(&mut self, slot: usize) {
        let message = if self.game.story().events & 0x20 == 0 {
            self.game.story_mut().events = self.game.story().events | 0x20;
            0x125
        } else if self.game.pack().sword >= 2 {
            0x128
        } else if self.game.pack().pendants & 7 == 7 {
            0x126
        } else if self.game.pack().pendants & 2 != 0 {
            0x129
        } else if self.game.pack().book != 0 {
            0x127
        } else {
            self.game.story_mut().events = self.game.story().events | 0x20;
            0x125
        };
        let _ = self.body().sprite_show_solicited_message(slot, message);
        self.game
            .set_sprite_graphics(slot, self.game.scene().frame >> 5 & 1);
    }

    pub fn sprite_sahasrahla(&mut self, slot: usize) {
        match self.game.sprite(slot).ai_state() {
            0 => self.sasha_idle(slot),
            1 => {
                self.body().sprite_show_message_unconditional(0x33);
                self.game.set_sprite_ai_state(slot, 0);
                self.game.story_mut().map_marker = 3;
            }
            2 => {
                self.game.hero_mut().receipt_method = 0;
                self.runtime.link_receive_item(self.game, 0x4b, 0);
                self.game.set_sprite_ai_state(slot, 3);
                self.game.story_mut().map_marker = 3;
            }
            3 => {
                self.body().sprite_show_message_unconditional(0x37);
                self.game.set_sprite_ai_state(slot, 0);
            }
            _ => {}
        }
    }

    pub fn sasha_idle(&mut self, slot: usize) {
        let pendants = self.game.pack().pendants;
        if pendants & 4 == 0 {
            self.mind().asks(slot, 0x32);
        } else if self.game.pack().boots == 0 {
            let message = if self.game.story().map_marker >= 3 {
                0x38
            } else {
                0x39
            };
            if self.body().sprite_show_solicited_message(slot, message) & 0x100 != 0 {
                self.game.set_sprite_ai_state(slot, 2);
            }
        } else {
            let message = if self.game.pack().ice_rod == 0 {
                0x37
            } else if pendants & 7 != 7 {
                0x34
            } else if self.game.pack().sword < 2 {
                0x30
            } else {
                0x31
            };
            let _ = self.body().sprite_show_solicited_message(slot, message);
        }
        self.game
            .set_sprite_graphics(slot, self.game.scene().frame >> 5 & 1);
    }

    pub fn elder_draw(&mut self, slot: usize) {
        const PIECES: [DrawMultipleData; 4] = [
            DrawMultipleData {
                x: 0,
                y: -9,
                char_flags: 0x00a0,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x00a2,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: -8,
                char_flags: 0x00a0,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x40a4,
                ext: 2,
            },
        ];
        let start = usize::from(self.game.sprite(slot).graphics()) * 2;
        let info = self.runtime.draw_multiple_player_deferred_slice(
            self.game,
            slot,
            &PIECES[start..start + 2],
        );
        self.runtime.sprite_draw_shadow(self.game, slot, &info);
    }

    pub fn elder_wife_draw(&mut self, slot: usize) {
        const PIECES: [DrawMultipleData; 4] = [
            DrawMultipleData {
                x: 0,
                y: -5,
                char_flags: 0x008e,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 5,
                char_flags: 0x0028,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: -4,
                char_flags: 0x008e,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 5,
                char_flags: 0x4028,
                ext: 2,
            },
        ];
        let start = usize::from(self.game.sprite(slot).graphics()) * 2;
        let _ = self.runtime.draw_multiple_player_deferred_slice(
            self.game,
            slot,
            &PIECES[start..start + 2],
        );
    }

    pub fn sprite_inn_keeper(&mut self, slot: usize) {
        self.inn_keeper_draw(slot);
        if self.body().sprite_return_if_inactive(slot) {
            return;
        }
        self.body().sprite_behave_as_barrier(slot);
        let message = if self.game.pack().flippers != 0 {
            0x183
        } else {
            0x182
        };
        let _ = self.body().sprite_show_solicited_message(slot, message);
    }

    pub fn inn_keeper_draw(&mut self, slot: usize) {
        const PIECES: [DrawMultipleData; 2] = [
            DrawMultipleData {
                x: 0,
                y: -8,
                char_flags: 0x00c4,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x00ca,
                ext: 2,
            },
        ];
        let info = self
            .runtime
            .draw_multiple_player_deferred_slice(self.game, slot, &PIECES);
        self.runtime.sprite_draw_shadow(self.game, slot, &info);
    }
}
