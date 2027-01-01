//! Things to find.

use super::*;

impl<R: FolkRuntime> Folk<'_, '_, R> {
    pub fn heart_upgrade_check_if_already_obtained(&mut self, slot: usize) {
        if self.game.scene().indoors == 0 {
            let screen = usize::from(self.game.area().number.to_le_bytes()[0]);
            if (screen == 0x3b && !self.game.history().has_changed(0x3b))
                || self.game.history().prize_is_taken(screen)
            {
                self.game.set_sprite_state(slot, 0);
            }
        } else {
            let dungeon_mask = if self.game.sprite(slot).x_high() & 1 != 0 {
                0x2000
            } else {
                0x4000
            };
            if self.game.room().progress & dungeon_mask != 0 {
                self.game.set_sprite_state(slot, 0);
            }
        }
    }

    pub fn sprite_prep_mushroom(&mut self, slot: usize) {
        if self.game.pack().mushroom >= 2 {
            self.game.set_sprite_state(slot, 0);
        } else {
            self.game.set_sprite_graphics(slot, 0);
            self.game
                .set_sprite_cel_flags(slot, self.game.sprite(slot).cel_flags() | 8);
            self.game.set_sprite_ignore_projectile(
                slot,
                self.game.sprite(slot).ignore_projectile().wrapping_add(1),
            );
        }
    }

    pub fn sprite_e7_mushroom(&mut self, slot: usize) {
        self.body().sprite_draw_single_large(slot);
        if self.body().sprite_check_if_link_is_busy() {
            return;
        }
        if self.game.settings().features & 4096 != 0 && self.game.scene().step != 0 {
            return;
        }
        if self.body().sprite_check_damage_to_link_same_layer(slot) {
            self.game.set_sprite_state(slot, 0);
            self.game.hero_mut().receipt_method = 0;
            self.runtime.link_receive_item(self.game, 0x29, 0);
        } else if self.game.scene().frame & 0x1f == 0 {
            self.game
                .set_sprite_cel_flags(slot, self.game.sprite(slot).cel_flags() ^ 0x40);
        }
    }

    pub fn sprite_prep_heart_container(&mut self, slot: usize) {
        self.heart_upgrade_check_if_already_obtained(slot);
    }

    pub fn sprite_heart_container(&mut self, slot: usize) {
        if self.game.room().dungeon.to_le_bytes()[0] == 26 {
            self.game.set_sprite_state(slot, 0);
            return;
        }
        self.game
            .set_sprite_ignore_projectile(slot, self.game.sprite(slot).scratch_g());
        if self.game.sprite(slot).scratch_g() == 0 {
            self.runtime
                .decode_animated_sprite_tile_variable(self.game, 3);
            self.body().sprite_get_16_bit_coords(slot);
            self.game.set_sprite_scratch_g(slot, 1);
        }
        if self.game.room().shown.to_le_bytes()[0] == 6 && self.game.sprite(slot).z() == 0 {
            self.runtime
                .sprite_draw_water_ripple_with_cel_adjust(self.game, slot);
        }
        self.body().sprite_draw_single_large(slot);
        if self.body().sprite_return_if_inactive(slot) {
            return;
        }
        self.game
            .set_sprite_velocity_z(slot, self.game.sprite(slot).velocity_z().wrapping_sub(2));
        self.body().sprite_move_z(slot);
        if self.game.sprite(slot).signed_field(SpriteField::Z) < 0 {
            self.game.set_sprite_z(slot, 0);
            self.game.set_sprite_velocity_z(
                slot,
                self.game.sprite(slot).velocity_z().wrapping_neg() >> 2,
            );
            if self.game.room().shown.to_le_bytes()[0] == 6 && self.game.sprite(slot).subtype() == 0
            {
                self.game
                    .set_sprite_flags2(slot, self.game.sprite(slot).flags2().wrapping_add(2));
                self.game.set_sprite_subtype(slot, 1);
                self.runtime.sprite_spawn_water_splash(self.game, slot);
            }
        }
        if self.body().sprite_check_if_link_is_busy()
            || !self.body().sprite_check_damage_to_link_same_layer(slot)
        {
            return;
        }
        self.game.set_sprite_state(slot, 0);
        if self.game.sprite(slot).scratch_a() != 0 {
            self.game.hero_mut().receipt_method = 2;
            self.runtime.link_receive_item(self.game, 0x3e, 2);
            self.game.room_mut().progress |= 0x8000;
            return;
        }
        self.runtime.link_cancel_dash(self.game);
        self.game.hero_mut().receipt_method = 0;
        self.runtime.link_receive_item(self.game, 0x26, 0);
        self.heart_upgrade_set_obtained_flag(slot);
    }

    pub fn sprite_heart_piece(&mut self, slot: usize) {
        const MESSAGE: [u16; 4] = [0x158, 0x155, 0x156, 0x157];
        if self.game.sprite(slot).ai_state() == 0 {
            self.game
                .set_sprite_ai_state(slot, self.game.sprite(slot).ai_state().wrapping_add(1));
            self.heart_upgrade_check_if_already_obtained(slot);
            if self.game.sprite(slot).state() == 0 {
                return;
            }
        }
        self.body().sprite_draw_single_large(slot);
        if self.body().sprite_return_if_inactive(slot) || self.body().sprite_check_if_link_is_busy()
        {
            return;
        }
        if self.body().sprite_check_tile_collision(slot) & 3 != 0 {
            self.game
                .set_sprite_velocity_x(slot, self.game.sprite(slot).velocity_x().wrapping_neg());
        }
        self.game
            .set_sprite_velocity_z(slot, self.game.sprite(slot).velocity_z().wrapping_sub(1));
        self.body().sprite_move_z(slot);
        self.body().sprite_move_xy(slot);
        if self.game.sprite(slot).signed_field(SpriteField::Z) < 0 {
            self.game.set_sprite_z(slot, 0);
            self.game.set_sprite_velocity_z(
                slot,
                ((self.game.sprite(slot).velocity_z() ^ 255) & 248) >> 1,
            );
            self.game.set_sprite_signed_field(
                slot,
                SpriteField::VelocityX,
                self.game.sprite(slot).signed_field(SpriteField::VelocityX) >> 1,
            );
        }
        if self.game.sprite(slot).aux4_delay() != 0
            || !self.body().sprite_check_damage_to_link_same_layer(slot)
        {
            return;
        }
        let pieces = self.game.pack().heart_pieces.wrapping_add(1) & 3;
        self.game.pack_mut().heart_pieces = pieces;
        if pieces == 0 {
            self.runtime.link_cancel_dash(self.game);
            self.game.hero_mut().receipt_method = 0;
            self.runtime.link_receive_item(self.game, 0x26, 0);
        } else {
            self.runtime.queue_sfx3_with_pan(self.game, slot, 0x2d);
            self.body()
                .sprite_show_message_unconditional(MESSAGE[usize::from(pieces)]);
        }
        self.game.set_sprite_state(slot, 0);
        self.heart_upgrade_set_obtained_flag(slot);
    }

    pub fn heart_upgrade_set_obtained_flag(&mut self, slot: usize) {
        if self.game.scene().indoors == 0 {
            let screen = usize::from(self.game.area().number.to_le_bytes()[0]);
            self.game.history_mut().take_prize(screen);
        } else {
            let flag = if self.game.sprite(slot).x_high() & 1 != 0 {
                0x2000
            } else {
                0x4000
            };
            self.game.room_mut().progress |= flag;
        }
    }

    pub fn sprite_dash_item(&mut self, slot: usize) {
        match self.game.sprite(slot).graphics() {
            0 => self.runtime.sprite_book_of_mudora(self.game, slot),
            1 => self.sprite_bonk_key(slot),
            2 => self.runtime.sprite_lumberjack_tree(self.game, slot),
            _ => {}
        }
    }

    pub fn sprite_bonk_key(&mut self, slot: usize) {
        self.body().sprite_draw_thin_and_tall(slot);
        if self.body().sprite_return_if_inactive(slot) {
            return;
        }
        if self.body().sprite_check_damage_to_link_same_layer(slot) {
            self.game.set_sprite_ai_state(slot, 3);
        }
        self.body().sprite_move_xy(slot);
        self.game
            .set_sprite_velocity_z(slot, self.game.sprite(slot).velocity_z().wrapping_sub(1));
        self.body().sprite_move_z(slot);
        if self.game.sprite(slot).signed_field(SpriteField::Z) < 0 {
            self.game.set_sprite_velocity_y(slot, 0);
            self.game.set_sprite_z(slot, 0);
            self.game.set_sprite_velocity_z(
                slot,
                self.game.sprite(slot).velocity_z().wrapping_neg() >> 2,
            );
            if self.game.sprite(slot).velocity_z() & 254 != 0 {
                self.runtime.queue_sfx3_with_pan(self.game, slot, 0x14);
            }
        }
        match self.game.sprite(slot).ai_state() {
            0 => {
                if self
                    .game
                    .cast()
                    .x
                    .wrapping_sub(self.game.hero().x)
                    .wrapping_add(16)
                    < 33
                    && self
                        .game
                        .cast()
                        .y
                        .wrapping_sub(self.game.hero().y)
                        .wrapping_add(24)
                        < 41
                    && self.game.camera().shake_x | self.game.camera().shake_y != 0
                {
                    self.game.set_sprite_ai_state(slot, 1);
                }
            }
            1 => {
                self.game.set_sprite_velocity_z(slot, 32);
                self.game
                    .set_sprite_signed_field(slot, SpriteField::VelocityY, -5);
                self.game.sounds_mut().effect_b = 27;
                self.game.set_sprite_ai_state(slot, 2);
            }
            2 => {
                if self.game.sprite(slot).z() == 0 {
                    self.game.set_sprite_floor(slot, self.game.hero().layer);
                }
            }
            3 => {
                self.game.add_amount(Amount::Keys, 1);
                self.game.set_sprite_state(slot, 0);
                let flag = if self.game.sprite(slot).death_action() != 0 {
                    0x2000
                } else {
                    0x4000
                };
                self.game.room_mut().progress |= flag;
                self.runtime.queue_sfx3_with_pan(self.game, slot, 0x2f);
            }
            _ => {}
        }
    }
}
