//! Shops, and games of chests.

use super::*;

impl<R: DwellersRuntime> Dwellers<'_, '_, R> {
    pub fn bomb_shop_entity_draw(&mut self, k: usize) {
        const D: [DrawPiece; 6] = [
            (0, 0, 0x0a48, 2),
            (0, 0, 0x0a4c, 2),
            (0, 0, 0x04c2, 2),
            (0, 0, 0x04c2, 2),
            (0, 0, 0x084e, 2),
            (0, 0, 0x084e, 2),
        ];
        let i =
            self.game.sprite(k).subtype2() as usize * 2 + self.game.sprite(k).graphics() as usize;
        self.runtime
            .draw_multiple_player_deferred_with_shadow(self.game, k, &D[i..i + 1]);
    }

    pub fn sprite_bomb_shop_clerk(&mut self, k: usize) {
        const GFX: [u8; 8] = [0, 1, 0, 1, 0, 1, 0, 1];
        const DELAY: [u8; 8] = [255, 32, 255, 24, 15, 24, 255, 15];
        self.bomb_shop_entity_draw(k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        if self.game.sprite(k).main_delay() == 0 {
            let j = self.game.sprite(k).scratch_e() as usize;
            self.game
                .set_sprite_scratch_e(k, (j as u8).wrapping_add(1) & 7);
            self.game.set_sprite_main_delay(k, DELAY[j]);
            self.game.set_sprite_graphics(k, GFX[j]);
            if GFX[j] == 0 {
                self.runtime.queue_sfx3(self.game, k, 0x11);
                self.bomb_shop_clerk_exhalation(k);
            } else {
                self.runtime.queue_sfx3(self.game, k, 0x12);
            }
        }
        let flag = self.game.pack().crystals & 5 == 5 && self.game.story().side_events & 32 != 0;
        self.body()
            .sprite_show_solicited_message(k, if flag { 0x118 } else { 0x117 });
        self.body().sprite_behave_as_barrier(k);
    }

    pub fn shopkeeper_standard_clerk(&mut self, k: usize) {
        let dark = self.game.cast().in_second_world != 0;
        if dark {
            self.body().cel_allocate_defer_to_player(k);
            self.runtime.draw_single_large(self.game, k);
            if self.body().sprite_return_if_inactive(k) {
                return;
            }
            let f = self.game.sprite(k).cel_flags() & 63 | (self.game.scene().frame << 3 & 64);
            self.game.set_sprite_cel_flags(k, f);
        } else {
            self.game.set_sprite_cel_flags(k, 7);
            self.runtime.shopkeeper_draw(self.game, k);
            if self.body().sprite_return_if_inactive(k) {
                return;
            }
            self.game
                .set_sprite_graphics(k, self.game.scene().frame >> 4 & 1);
        }
        self.body().sprite_behave_as_barrier(k);
        let msg = if dark { 0x15f } else { 0x165 };
        self.body().sprite_show_solicited_message(k, msg);
        if self.game.sprite(k).ai_state() == 0
            && self.game.cast().y.wrapping_add(0x60) >= self.game.hero().y
        {
            self.runtime.show_message(self.game, msg);
            self.game.set_sprite_ai_state(k, 1);
        }
    }

    pub fn nice_thief_with_gift(&mut self, k: usize) {
        self.nice_thief_animate(k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        self.mind().gives_once(k, 0x176, &mut |mind, k| {
            let bits = mind.game.room().progress;
            let is_left = bits & 0x4000 == 0;
            if is_left {
                mind.game.room_mut().progress = bits | 0x4000;
                Dwellers::of(mind).shop_item_handle_receipt(k, 0x46);
            }
            is_left
        });
    }

    pub fn chest_game_guy(&mut self, k: usize) {
        self.body().cel_allocate_defer_to_player(k);
        self.runtime.draw_single_large(self.game, k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        self.body().sprite_behave_as_barrier(k);
        let f = self.game.sprite(k).cel_flags() & 63 | (self.game.scene().frame << 3 & 64);
        self.game.set_sprite_cel_flags(k, f);
        self.mind().chest_host(
            k,
            ChestGame {
                asks: 0x160,
                price: 30,
                begins: 0x164,
                no: 0x161,
                goes_on: 0x17f,
                over: 0x163,
            },
            2,
        );
    }
    pub fn mini_chest_game_guy(&mut self, k: usize) {
        let d = self.body().sprite_direction_to_face_link(k).0 ^ 3;
        self.game.set_sprite_scratch_d(k, d);
        self.game.set_sprite_graphics(k, 0);
        self.runtime.maze_game_guy_draw(self.game, k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        self.body().sprite_behave_as_barrier(k);
        self.mind().chest_host(
            k,
            ChestGame {
                asks: 0x17e,
                price: 20,
                begins: 0x17f,
                no: 0x180,
                goes_on: 0x17f,
                over: 0x163,
            },
            1,
        );
    }
    pub fn lost_woods_chest_game_guy(&mut self, k: usize) {
        self.nice_thief_animate(k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        self.body().sprite_behave_as_barrier(k);
        self.mind().chest_host(
            k,
            ChestGame {
                asks: 0x181,
                price: 100,
                begins: 0x17f,
                no: 0x180,
                goes_on: 0x17f,
                over: 0x163,
            },
            1,
        );
    }
    pub fn sprite_b5_bomb_shop(&mut self, k: usize) {
        match self.game.sprite(k).subtype2() {
            0 => self.sprite_bomb_shop_clerk(k),
            1 => self.sprite_bomb_shop_bomb(k),
            2 => self.sprite_bomb_shop_super_bomb(k),
            3 => self.sprite_bomb_shop_huff(k),
            _ => {}
        }
    }
    pub fn nice_thief_animate(&mut self, k: usize) {
        if self.game.scene().frame & 3 == 0 {
            self.game.set_sprite_graphics(k, 2);
            let d = self.body().sprite_direction_to_face_link(k).0;
            self.game
                .set_sprite_head_direction(k, if d == 3 { 2 } else { d });
        }
        self.body().cel_allocate_defer_to_player(k);
        self.runtime.thief_draw(self.game, k);
    }
    pub fn nice_thief_under_rock(&mut self, k: usize) {
        self.nice_thief_animate(k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        self.body().sprite_behave_as_barrier(k);
        let message = if self.game.sprite(k).subtype2() == 5 {
            0x177
        } else {
            0x178
        };
        self.body().sprite_show_solicited_message(k, message);
    }
    pub fn sprite_bc_drunkard(&mut self, k: usize) {
        self.runtime.drinking_guy_draw(self.game, k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        self.body().sprite_behave_as_barrier(k);
        if self.runtime.random(self.game) == 0 {
            self.game.set_sprite_main_delay(k, 32);
        }
        self.game
            .set_sprite_graphics(k, u8::from(self.game.sprite(k).main_delay() != 0));
        if self.body().sprite_show_solicited_message(k, 0x175) & 0x100 != 0 {
            self.game.set_sprite_graphics(k, 0);
        }
    }

    pub fn shop_item_handle_cost(&mut self, amount: u16) -> bool {
        self.game.pay(amount)
    }

    pub fn sprite_find_empty_bottle(&self) -> i32 {
        (0..4)
            .find(|&i| self.game.pack().bottles[i] == 2)
            .map_or(-1, |i| i as i32)
    }

    pub fn sprite_bomb_shop_huff(&mut self, k: usize) {
        const FLAGS: [u8; 4] = [4, 0x44, 0xc4, 0x84];
        self.body().cel_allocate_from_region_c(4);
        self.runtime.draw_single_small(self.game, k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        let flags = self.game.sprite(k).cel_flags() & 0x30
            | FLAGS[(self.game.scene().frame >> 2 & 3) as usize];
        self.game.set_sprite_cel_flags(k, flags);
        self.game
            .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_add(1));
        self.body().sprite_move_z(k);
        let delay = self.game.sprite(k).main_delay();
        if delay == 0 {
            self.game.set_sprite_state(k, 0);
        }
        self.game.set_sprite_graphics(k, delay >> 3 & 3);
    }
    pub fn bomb_shop_clerk_exhalation(&mut self, k: usize) {
        if let Some((j, x, y, _)) = self.runtime.spawn_dynamic(self.game, k, 0xb5) {
            self.set_sprite_x(j, x.wrapping_add(4));
            self.set_sprite_y(j, y.wrapping_add(16));
            self.game.set_sprite_subtype2(j, 3);
            self.game.set_sprite_ignore_projectile(j, 3);
            self.game.set_sprite_z(j, 4);
            self.game
                .set_sprite_signed_field(j, SpriteField::VelocityZ, -12);
            self.game.set_sprite_main_delay(j, 23);
            self.game
                .set_sprite_flags3(j, self.game.sprite(j).flags3() & !0x11);
        }
    }
    pub fn shop_keeper_spawn_shop_item(&mut self, k: usize, pos: usize, what: u8) {
        const X: [i8; 3] = [-44, 8, 60];
        let Some((j, x, y, _)) = self.runtime.spawn_dynamic(self.game, k, 0xbb) else {
            panic!("Sprite_SpawnDynamicallyEx invariant")
        };
        self.game.set_sprite_ignore_projectile(j, what);
        self.game.set_sprite_subtype2(j, what);
        self.set_sprite_x(j, x.wrapping_add_signed(X[pos] as i16));
        self.set_sprite_y(j, y.wrapping_add(0x27));
        self.game
            .set_sprite_flags2(j, self.game.sprite(j).flags2() | 4);
    }
    pub fn sprite_bomb_shop_bomb(&mut self, k: usize) {
        self.bomb_shop_entity_draw(k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        self.body().sprite_behave_as_barrier(k);
        if !self.shop_item_check_for_a_press(k) {
            return;
        }
        let has_room = self.game.amount(Amount::Bombs) != self.game.bomb_limit();
        self.sells(k, (100, has_room), Refusal::Says(0x16e), |this| {
            this.game.set_amount(Amount::BombRefill, 27);
            this.game.set_sprite_state(k, 0);
            this.runtime.show_message(this.game, 0x119);
            this.shop_item_handle_receipt(k, 0x28);
        });
    }
    pub fn sprite_bomb_shop_super_bomb(&mut self, k: usize) {
        self.bomb_shop_entity_draw(k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        self.body().sprite_behave_as_barrier(k);
        if self.shop_item_check_for_a_press(k) {
            self.sells(k, (100, true), Refusal::Beeps, |this| {
                this.game.companion_mut().kind = 13;
                this.runtime.load_follower_graphics(this.game);
                this.runtime.become_follower(this.game, k);
                this.game.set_sprite_state(k, 0);
                this.runtime.show_message(this.game, 0x11a);
            });
        }
    }

    pub fn shop_item_check_for_a_press(&mut self, k: usize) -> bool {
        self.game.buttons().pressed_more & 0x80 != 0
            && self.body().sprite_check_damage_to_link_same_layer(k)
    }

    pub fn shop_item_play_beep(&mut self, k: usize) {
        self.runtime.queue_sfx2(self.game, k, 0x3c);
    }

    pub fn shop_item_handle_receipt(&mut self, k: usize, item: u8) {
        const MESSAGES: [u16; 7] = [0x168, 0x167, 0x167, 0x16c, 0x169, 0x16a, 0x16b];
        self.runtime.link_receive_item_same_way(self.game, item);
        let j = self.game.sprite(k).subtype2();
        if j >= 7 {
            self.runtime
                .show_message(self.game, MESSAGES[(j - 7) as usize]);
            self.runtime.rapid_terminate_receive_item(self.game);
        }
    }

    pub fn sprite_bb_shopkeeper(&mut self, k: usize) {
        match self.game.sprite(k).subtype2() {
            0 => self.shopkeeper_standard_clerk(k),
            1 => self.chest_game_guy(k),
            2 => self.nice_thief_with_gift(k),
            3 => self.mini_chest_game_guy(k),
            4 => self.lost_woods_chest_game_guy(k),
            5 | 6 => self.nice_thief_under_rock(k),
            7 => self.shop_item(k, Ware::Potion),
            8 => self.shop_item(k, Ware::FighterShield),
            9 => self.shop_item(k, Ware::FireShield),
            10 => self.shop_item(k, Ware::Heart),
            11 => self.shop_item(k, Ware::Arrows),
            12 => self.shop_item(k, Ware::Bombs),
            13 => self.shop_item(k, Ware::Bee),
            _ => {}
        }
    }

    pub fn shop_item_make_shields_deflect(&mut self, k: usize) {
        self.game.set_sprite_ignore_projectile(k, 0);
        self.game.set_sprite_flags(k, 8);
        self.game.set_sprite_deflection_bits(k, 4);
        self.game.set_sprite_flags4(k, 0x1c);
        self.body().sprite_check_damage_from_link(k);
        self.game.set_sprite_flags4(k, 0x0a);
    }

    pub fn sprite_draw_shop_item(&mut self, k: usize) {
        const D: [DrawPiece; 35] = [
            (-4, 16, 0x0231, 0),
            (4, 16, 0x0213, 0),
            (12, 16, 0x0230, 0),
            (0, 0, 0x02c0, 2),
            (0, 11, 0x036c, 2),
            (0, 16, 0x0213, 0),
            (0, 16, 0x0213, 0),
            (8, 16, 0x0230, 0),
            (0, 0, 0x04ce, 2),
            (4, 12, 0x0338, 0),
            (-4, 16, 0x0213, 0),
            (4, 16, 0x0230, 0),
            (12, 16, 0x0230, 0),
            (0, 0, 0x08cc, 2),
            (4, 12, 0x0338, 0),
            (0, 16, 0x0231, 0),
            (0, 16, 0x0231, 0),
            (8, 16, 0x0230, 0),
            (4, 8, 0x0329, 0),
            (4, 11, 0x0338, 0),
            (-4, 16, 0x0203, 0),
            (-4, 16, 0x0203, 0),
            (4, 16, 0x0230, 0),
            (0, 0, 0x04c4, 2),
            (0, 11, 0x0338, 0),
            (0, 16, 0x0213, 0),
            (0, 16, 0x0213, 0),
            (8, 16, 0x0230, 0),
            (0, 0, 0x04e8, 2),
            (0, 11, 0x036c, 2),
            (0, 16, 0x0231, 0),
            (0, 16, 0x0231, 0),
            (8, 16, 0x0230, 0),
            (4, 8, 0x0ff4, 0),
            (4, 11, 0x0338, 0),
        ];
        let i = self.game.sprite(k).subtype2().wrapping_sub(7) as usize * 5;
        self.body().cel_allocate_defer_to_player(k);
        self.runtime.draw_multiple(self.game, k, &D[i..i + 5]);
    }

    pub(super) fn refuse(&mut self, k: usize, refusal: Refusal) {
        match refusal {
            Refusal::Says(message) => self.runtime.show_message(self.game, message),
            Refusal::Answers(message) => {
                self.body().sprite_show_solicited_message(k, message);
            }
            Refusal::Beeps => {}
        }
        self.shop_item_play_beep(k);
    }

    /// Sells something to the hero who asks for it. Returns whether they were
    /// refused.
    pub(super) fn sells(
        &mut self,
        k: usize,
        (price, has_room): (u16, bool),
        full: Refusal,
        gives: impl FnOnce(&mut Self),
    ) -> bool {
        const POOR: Refusal = Refusal::Says(0x17c);
        match deal(self.game.bytes_mut(), price, has_room) {
            Deal::Sold => gives(self),
            Deal::Poor => self.refuse(k, POOR),
            Deal::Full => self.refuse(k, full),
        }
        self.game.sprite(k).state() != 0
    }

    /// Something that lies in a shop.
    pub(super) fn shop_item(&mut self, k: usize, ware: Ware) {
        use Refusal::{Answers, Beeps, Says};
        self.sprite_draw_shop_item(k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        self.body().sprite_behave_as_barrier(k);
        let is_shield = matches!(ware, Ware::FighterShield | Ware::FireShield);
        if is_shield {
            self.shop_item_make_shields_deflect(k);
        }
        if self.shop_item_check_for_a_press(k) {
            let game = &*self.game;
            let amount = |amount| game.amount(amount);
            let shield = game.pack().shield;
            let has_bottle = self.sprite_find_empty_bottle() >= 0;
            let (price, receipt, has_room, full) = match ware {
                Ware::Potion => (150, 0x2e, has_bottle, Says(0x16d)),
                Ware::FighterShield => (50, 4, shield == 0, Says(0x166)),
                Ware::FireShield => (500, 5, shield < 2, Says(0x166)),
                Ware::Heart => (
                    10,
                    0x42,
                    amount(Amount::Health) != amount(Amount::MaxHealth),
                    Beeps,
                ),
                Ware::Arrows => (
                    30,
                    0x44,
                    amount(Amount::Arrows) != game.arrow_limit(),
                    Answers(0x16e),
                ),
                Ware::Bombs => (
                    50,
                    0x31,
                    amount(Amount::Bombs) != game.bomb_limit(),
                    Answers(0x16e),
                ),
                Ware::Bee => (10, 0x0e, has_bottle, Answers(0x16d)),
            };
            let refused = self.sells(k, (price, has_room), full, |this| {
                this.game.set_sprite_state(k, 0);
                this.shop_item_handle_receipt(k, receipt);
            });
            if refused {
                return;
            }
        }
        if is_shield {
            self.game.set_sprite_flags4(k, 0x1c);
        }
    }
}
