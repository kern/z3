//! The witch, and the shop that sells what she brews.

use super::*;

impl<R: FolkRuntime> Folk<'_, '_, R> {
    pub fn sprite_prep_potion_shop(&mut self, slot: usize) {
        self.magic_shop_assistant_spawn_powder(slot);
        self.magic_shop_assistant_spawn_green_cauldron(slot);
        self.magic_shop_assistant_spawn_blue_cauldron(slot);
        self.magic_shop_assistant_spawn_red_cauldron(slot);
        self.game.set_sprite_ignore_projectile(
            slot,
            self.game.sprite(slot).ignore_projectile().wrapping_add(1),
        );
    }

    pub fn magic_shop_assistant_spawn_powder(&mut self, slot: usize) {
        if self.game.area().has_changed == 0
            || self.game.pack().mushroom == 2
            || self.game.history().rooms[0x109] & 0x80 == 0
        {
            return;
        }
        let Some((spawned, mut info)) =
            self.runtime.sprite_spawn_dynamically(self.game, slot, 0xe9)
        else {
            return;
        };
        info.r0_x = info.r0_x.wrapping_sub(16);
        self.set_spawned_coordinates(spawned, &info);
        self.finish_potion_shop_spawn(spawned, 1);
    }

    pub fn magic_shop_assistant_spawn_green_cauldron(&mut self, slot: usize) {
        self.spawn_potion_cauldron(slot, 2, -40, -72);
    }

    pub fn magic_shop_assistant_spawn_blue_cauldron(&mut self, slot: usize) {
        self.spawn_potion_cauldron(slot, 3, 8, -72);
    }

    pub fn magic_shop_assistant_spawn_red_cauldron(&mut self, slot: usize) {
        self.spawn_potion_cauldron(slot, 4, -88, -72);
    }

    pub(super) fn spawn_potion_cauldron(&mut self, slot: usize, subtype: u8, x: i16, y: i16) {
        let Some((spawned, mut info)) =
            self.runtime.sprite_spawn_dynamically(self.game, slot, 0xe9)
        else {
            return;
        };
        info.r0_x = info.r0_x.wrapping_add(x as u16);
        info.r2_y = info.r2_y.wrapping_add(y as u16);
        self.set_spawned_coordinates(spawned, &info);
        self.finish_potion_shop_spawn(spawned, subtype);
    }

    pub(super) fn finish_potion_shop_spawn(&mut self, spawned: usize, subtype: u8) {
        self.game.set_sprite_subtype2(spawned, subtype);
        self.game.set_sprite_flags4(spawned, 3);
        self.game.set_sprite_deflection_bits(
            spawned,
            self.game.sprite(spawned).deflection_bits() | 0x20,
        );
    }

    pub fn sprite_e9_potion_shop(&mut self, slot: usize) {
        match self.game.sprite(slot).subtype2() {
            0 => self.sprite_magic_shop_assistant_main(slot),
            1 => self.sprite_bag_of_powder(slot),
            2 => self.sprite_green_cauldron(slot),
            3 => self.sprite_blue_cauldron(slot),
            4 => self.sprite_red_cauldron(slot),
            _ => {}
        }
    }

    pub fn sprite_bag_of_powder(&mut self, slot: usize) {
        self.magic_powder_item_draw(slot);
        if self.body().sprite_return_if_inactive(slot) {
            return;
        }
        self.body().sprite_behave_as_barrier(slot);
        if !self.body().sprite_check_damage_to_link_same_layer(slot)
            || self.game.buttons().pressed_more & 0x80 == 0
        {
            return;
        }
        self.runtime.link_cancel_dash(self.game);
        self.game.hero_mut().receipt_method = 0;
        self.runtime.link_receive_item(self.game, 0x0d, 0);
        self.game.set_sprite_state(slot, 0);
    }

    pub fn magic_powder_item_draw(&mut self, slot: usize) {
        const PIECES: [DrawMultipleData; 2] = [
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x04e6,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x04e6,
                ext: 2,
            },
        ];
        let _ = self
            .runtime
            .draw_multiple_player_deferred_slice(self.game, slot, &PIECES);
    }

    pub fn sprite_green_cauldron(&mut self, slot: usize) {
        self.green_potion_item_draw(slot);
        self.potion_cauldron_main(slot, 60, 0x2f);
    }

    pub fn green_potion_item_draw(&mut self, slot: usize) {
        const PIECES: [DrawMultipleData; 3] = [
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x08c0,
                ext: 2,
            },
            DrawMultipleData {
                x: 8,
                y: 18,
                char_flags: 0x0a30,
                ext: 0,
            },
            DrawMultipleData {
                x: -1,
                y: 18,
                char_flags: 0x0a22,
                ext: 0,
            },
        ];
        let _ = self
            .runtime
            .draw_multiple_player_deferred_slice(self.game, slot, &PIECES);
    }

    pub fn sprite_blue_cauldron(&mut self, slot: usize) {
        self.blue_potion_item_draw(slot);
        self.potion_cauldron_main(slot, 160, 0x30);
    }

    pub fn blue_potion_item_draw(&mut self, slot: usize) {
        const PIECES: [DrawMultipleData; 4] = [
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x04c0,
                ext: 2,
            },
            DrawMultipleData {
                x: 13,
                y: 18,
                char_flags: 0x0a30,
                ext: 0,
            },
            DrawMultipleData {
                x: 5,
                y: 18,
                char_flags: 0x0a22,
                ext: 0,
            },
            DrawMultipleData {
                x: -3,
                y: 18,
                char_flags: 0x0a31,
                ext: 0,
            },
        ];
        let _ = self
            .runtime
            .draw_multiple_player_deferred_slice(self.game, slot, &PIECES);
    }

    pub fn sprite_red_cauldron(&mut self, slot: usize) {
        self.red_potion_item_draw(slot);
        self.potion_cauldron_main(slot, 120, 0x2e);
    }

    pub(super) fn potion_cauldron_main(&mut self, slot: usize, price: u16, item: u8) {
        if self.body().sprite_return_if_inactive(slot) {
            return;
        }
        self.body().sprite_behave_as_barrier(slot);
        if self.game.sprite(slot).main_delay() != 0 {
            return;
        }
        if !self.potion_cauldron_check_bottles() {
            if self.body().sprite_show_message_on_contact(slot, 0x4f) & 0x100 != 0 {
                self.potion_cauldron_go_beep(slot);
            }
            return;
        }
        if !self.body().sprite_check_damage_to_link_same_layer(slot)
            || self.game.buttons().pressed_more & 0x80 == 0
        {
            return;
        }
        if self.game.amount(Amount::Money) < i64::from(price) {
            self.body().sprite_show_message_unconditional(0x17c);
            self.potion_cauldron_go_beep(slot);
            return;
        }
        if self.runtime.sprite_find_empty_bottle(self.game) < 0 {
            self.body().sprite_show_message_unconditional(0x50);
            self.potion_cauldron_go_beep(slot);
            return;
        }
        self.runtime.queue_sfx3_with_pan(self.game, slot, 0x1d);
        self.game.set_sprite_main_delay(slot, 64);
        self.game.add_amount(Amount::Money, -i64::from(price));
        self.game.hero_mut().receipt_method = 0;
        self.runtime.link_receive_item(self.game, item, 0);
    }

    pub fn potion_cauldron_go_beep(&mut self, slot: usize) {
        self.runtime.queue_sfx2_with_pan(self.game, slot, 0x3c);
    }

    pub fn red_potion_item_draw(&mut self, slot: usize) {
        const PIECES: [DrawMultipleData; 4] = [
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x02c0,
                ext: 2,
            },
            DrawMultipleData {
                x: 13,
                y: 18,
                char_flags: 0x0a30,
                ext: 0,
            },
            DrawMultipleData {
                x: 5,
                y: 18,
                char_flags: 0x0a02,
                ext: 0,
            },
            DrawMultipleData {
                x: -3,
                y: 18,
                char_flags: 0x0a31,
                ext: 0,
            },
        ];
        let _ = self
            .runtime
            .draw_multiple_player_deferred_slice(self.game, slot, &PIECES);
    }

    pub fn potion_cauldron_check_bottles(&self) -> bool {
        (self.game.pack().bottles[0]
            | self.game.pack().bottles[1]
            | self.game.pack().bottles[2]
            | self.game.pack().bottles[3])
            >= 2
    }

    pub fn sprite_magic_shop_assistant_main(&mut self, slot: usize) {
        self.shopkeeper_draw(slot);
        if self.body().sprite_return_if_inactive(slot) {
            return;
        }
        self.body().sprite_behave_as_barrier(slot);
        if self.body().sprite_check_if_link_is_busy() {
            return;
        }
        if self.game.sprite(slot).ai_state() != 0 {
            self.game.set_amount(Amount::HealthRefill, 160);
            self.game.set_sprite_ai_state(slot, 0);
        }
        self.game
            .set_sprite_graphics(slot, self.game.scene().frame >> 5 & 1);
        let has_filled_bottle = (0..4).any(|i| self.game.pack().bottles[i] >= 2);
        let message = if has_filled_bottle || self.game.area().has_changed == 0 {
            0x4e
        } else {
            0x4d
        };
        if self.body().sprite_show_solicited_message(slot, message) & 0x100 != 0 {
            self.game.set_sprite_ai_state(slot, 1);
        }
    }

    pub fn shopkeeper_draw(&mut self, slot: usize) {
        const PIECES: [DrawMultipleData; 4] = [
            DrawMultipleData {
                x: 0,
                y: -8,
                char_flags: 0x0c00,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x0c10,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: -8,
                char_flags: 0x0c00,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x4c10,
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

    pub fn sprite_witch(&mut self, slot: usize) {
        self.witch_draw(slot);
        if self.body().sprite_return_if_inactive(slot) {
            return;
        }
        let says = match self.game.pack().mushroom {
            0 if self.game.history().rooms[0x109] & 0x80 != 0 => Some(0x4b),
            1 => (self.game.buttons().held & 0x40 == 0).then_some(0x4c),
            _ => Some(0x4a),
        };
        self.mind().brewer(slot, says, 0x18, &mut |mind, k| {
            if mind.game.menu().item == 5 {
                Folk::of(mind).witch_accept_shroom(k);
            }
        });
    }

    pub fn witch_accept_shroom(&mut self, slot: usize) {
        self.game.pack_mut().mushroom = 0;
        self.game.history_mut().rooms[0x109] = self.game.history().rooms[0x109] | 0x80;
        self.game.sounds_mut().effect_a = 0;
        self.runtime.hud_refresh_icon(self.game);
        self.body().sprite_show_message_unconditional(0x4b);
        self.runtime.queue_sfx1_with_pan(self.game, slot, 0xd);
        self.game.area_mut().has_changed = 0;
    }

    pub fn witch_draw(&mut self, slot: usize) {
        const BODY: [(i8, i8, u8); 16] = [
            (-3, 8, 0xae),
            (-3, 16, 0xbe),
            (-2, 8, 0xae),
            (-2, 16, 0xbe),
            (-1, 8, 0xaf),
            (-1, 16, 0xbf),
            (0, 9, 0xaf),
            (0, 17, 0xbf),
            (1, 10, 0xaf),
            (1, 18, 0xbf),
            (0, 11, 0xaf),
            (0, 18, 0xbf),
            (-1, 10, 0xae),
            (-1, 18, 0xbe),
            (-3, 9, 0xae),
            (-3, 17, 0xbe),
        ];
        const FIXED: [(i8, i8, u8, u8); 3] =
            [(0, -4, 0x80, 0), (-11, 15, 0x86, 4), (-3, 15, 0x86, 0x44)];
        const CAULDRON: [(i8, i8, u8); 2] = [(0, 4, 0x84), (0, 4, 0x82)];
        let Some(info) = self.runtime.prep_cel_coord_or_double_ret(self.game, slot) else {
            return;
        };
        self.body().cel_allocate_defer_to_player(slot);
        let first_cel = self.cel_current_index();
        let graphics = usize::from(self.game.sprite(slot).graphics()) * 2;
        let x = self.game.work().drawn_at[0];
        let y = self.game.work().drawn_at[1];
        for piece in 0..2 {
            let data = BODY[graphics + piece];
            crate::cel::set_plain(
                self.game,
                first_cel + piece,
                x.wrapping_add(data.0 as u8),
                y.wrapping_add(data.1 as u8),
                info.r4 | data.2,
                info.flags,
                0,
            );
        }
        for (piece, data) in FIXED.iter().enumerate() {
            crate::cel::set_plain(
                self.game,
                first_cel + piece + 2,
                x.wrapping_add(data.0 as u8),
                y.wrapping_add(data.1 as u8),
                info.r4 ^ data.2,
                info.flags ^ data.3,
                2,
            );
        }
        let cauldron = usize::from((graphics as u16).wrapping_sub(6) < 6);
        let data = CAULDRON[cauldron];
        crate::cel::set_plain(
            self.game,
            first_cel + 5,
            x.wrapping_add(data.0 as u8),
            y.wrapping_add(data.1 as u8),
            info.r4 | data.2,
            info.flags,
            2,
        );
        self.body().sprite_correct_cel_entries(slot, 5, 0xff);
    }
}
