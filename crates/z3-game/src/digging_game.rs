//! The game in which the hero digs for prizes against the clock.

use crate::fields as at;
use crate::player::{Player, PlayerRuntime};

pub trait DiggingGame {
    fn digging_game_guy_attempt_prize_spawn(&mut self);
}

impl<R: PlayerRuntime> DiggingGame for Player<'_, '_, R> {
    fn digging_game_guy_attempt_prize_spawn(&mut self) {
        const X_VEL: [i8; 2] = [-16, 16];
        const X_OFF: [i8; 2] = [0, 19];
        const ITEMS: [u8; 4] = [0xdb, 0xda, 0xd9, 0xdf];
        self.game.set_u8(
            at::SCENE_TABLE + 0xff,
            self.game.get_u8(at::SCENE_TABLE + 0xff).wrapping_add(1),
        );
        if self.game.hero().y >= 0xb18 {
            return;
        }
        let roll = self.runtime.random_number(self.game) & 7;
        let item = if roll < 4 {
            ITEMS[usize::from(roll)]
        } else if roll == 4 {
            if self.game.get_u8(at::SCENE_TABLE + 0xff) < 25
                || self.game.get_u8(at::SCENE_TABLE + 0xfe) != 0
                || self.runtime.random_number(self.game) & 3 != 0
            {
                return;
            }
            self.game.set_u8(at::SCENE_TABLE + 0xfe, 0xeb);
            0xeb
        } else {
            return;
        };
        let Some(slot) = self.runtime.sprite_spawn_dynamically(self.game, 4, item) else {
            return;
        };
        let side = usize::from(self.game.hero().facing != 4);
        self.game.set_sprite_velocity_x(slot, X_VEL[side] as u8);
        self.game.set_sprite_velocity_y(slot, 0);
        self.game.set_sprite_velocity_z(slot, 24);
        self.game.set_sprite_stunned(slot, 255);
        self.game.set_sprite_aux4_delay(slot, 48);
        let x = self.game.hero().x.wrapping_add_signed(X_OFF[side].into()) & !0xf;
        let y = self.game.hero().y.wrapping_add(22) & !0xf;
        self.runtime.sprite_set_x(self.game, slot, x);
        self.runtime.sprite_set_y(self.game, slot, y);
        self.game.set_sprite_floor(slot, 0);
        self.runtime.sprite_sfx3_with_pan(self.game, slot, 0x30);
    }
}
