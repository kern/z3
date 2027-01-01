//! Switches to pull.

use super::*;

impl<R: FolkRuntime> Folk<'_, '_, R> {
    pub fn pull_switch_bounce(&mut self, slot: usize) {
        match self.game.sprite(slot).kind() {
            5 | 7 => self.pull_switch_facing_up(slot),
            _ => self.pull_switch_facing_down(slot),
        }
    }

    pub fn pull_switch_facing_up(&mut self, slot: usize) {
        const DELAY: [u8; 10] = [8, 24, 4, 4, 4, 4, 4, 4, 2, 10];
        const LINK_FRAME: [u8; 10] = [6, 7, 8, 8, 8, 8, 8, 9, 9, 9];
        self.pull_switch_handle_up_pulling(slot);
        let mut graphics = self.game.sprite(slot).graphics();
        if graphics != 0 && graphics != 11 {
            self.game.hero_mut().raised_sword_pose = LINK_FRAME[usize::from(graphics - 1)];
            self.game.hero_mut().y = self.sprite_y(slot).wrapping_sub(19);
            self.game.hero_mut().x = self.sprite_x(slot);
            if self.game.sprite(slot).main_delay() == 0 {
                graphics = graphics.wrapping_add(1);
                self.game.set_sprite_graphics(slot, graphics);
                if graphics == 11 {
                    self.game.sounds_mut().effect_b = 0x1b;
                    self.game.room_mut().water_puzzle = 1;
                }
                self.game
                    .set_sprite_main_delay(slot, DELAY[usize::from(graphics - 2)]);
            }
        }
        if self.game.sprite(slot).kind() != 7 {
            self.bad_pull_down_switch_draw(slot);
        } else {
            self.bad_pull_up_switch_draw(slot);
        }
    }

    pub fn pull_switch_handle_up_pulling(&mut self, slot: usize) {
        if !self.body().sprite_check_damage_to_link_same_layer(slot) {
            return;
        }
        self.game.hero_mut().speed_y = 0;
        self.game.hero_mut().speed_x = 0;
        self.runtime.sprite_repel_dash(self.game);
        self.game.hero_mut().pushes = 0;
        let y = (self.game.hero().y as u8).wrapping_sub(self.game.sprite(slot).y_low());
        if y.wrapping_sub(2) as i8 >= 0 {
            self.game.hero_mut().y = self.sprite_y(slot).wrapping_add(9);
        } else if (y.wrapping_sub(244) as i8) < 0 {
            self.game.hero_mut().cannot_lift = self.game.hero().cannot_lift.wrapping_add(1);
            if self.game.buttons().held_more & 0x80 != 0
                && self.game.buttons().held & 3 == 0
                && self.game.sprite(slot).graphics() == 0
            {
                self.game.set_sprite_graphics(slot, 1);
                self.game.set_sprite_main_delay(slot, 8);
                self.runtime.queue_sfx2_with_pan(self.game, slot, 0x22);
            }
            self.game.hero_mut().y = self.sprite_y(slot).wrapping_sub(21);
        } else if ((self.game.hero().x as u8).wrapping_sub(self.game.sprite(slot).x_low()) as i8)
            < 0
        {
            self.game.hero_mut().x = self.sprite_x(slot).wrapping_sub(16);
        } else {
            self.game.hero_mut().x = self.sprite_x(slot).wrapping_add(14);
        }
    }

    pub fn bad_pull_down_switch_draw(&mut self, slot: usize) {
        const X: [i8; 5] = [-4, 12, 0, -4, 4];
        const Y: [i8; 5] = [-3, -3, 0, 5, 5];
        const CHARACTER: [u8; 5] = [0xd2, 0xd2, 0xc4, 0xe4, 0xe4];
        const FLAGS: [u8; 5] = [0x40, 0, 0, 0x40, 0];
        const BIG: [u8; 5] = [0, 0, 2, 2, 2];
        const MAP: [u8; 12] = [0, 0, 1, 1, 2, 2, 3, 3, 4, 5, 5, 5];
        const OFFSET: [u8; 6] = [0, 1, 2, 3, 4, 5];
        let Some(info) = self.runtime.prep_cel_coord_or_double_ret(self.game, slot) else {
            return;
        };
        self.body().cel_allocate_defer_to_player(slot);
        let first_cel = self.cel_current_index();
        let y_offset = OFFSET[usize::from(MAP[usize::from(self.game.sprite(slot).graphics())])];
        for (entry, piece) in (0..5).rev().enumerate() {
            crate::cel::set_plain(
                self.game,
                first_cel + entry,
                info.x.wrapping_add(X[piece] as i16 as u16) as u8,
                info.y
                    .wrapping_add(Y[piece] as i16 as u16)
                    .wrapping_sub(if piece == 2 { u16::from(y_offset) } else { 0 })
                    as u8,
                CHARACTER[piece],
                FLAGS[piece] | 0x21,
                BIG[piece],
            );
        }
        self.body().sprite_correct_cel_entries(slot, 4, 0xff);
    }

    pub fn bad_pull_up_switch_draw(&mut self, slot: usize) {
        const CHARACTER: [u8; 2] = [0xa2, 0xa4];
        const MAP: [u8; 12] = [0, 0, 1, 1, 2, 2, 3, 3, 4, 5, 5, 5];
        const OFFSET: [u8; 6] = [0, 1, 2, 3, 4, 5];
        let Some(info) = self.runtime.prep_cel_coord_or_double_ret(self.game, slot) else {
            return;
        };
        self.body().cel_allocate_defer_to_player(slot);
        let first_cel = self.cel_current_index();
        let y_offset = OFFSET[usize::from(MAP[usize::from(self.game.sprite(slot).graphics())])];
        for (entry, piece) in (0..2).rev().enumerate() {
            crate::cel::set_helper0(
                self.game,
                first_cel + entry,
                info.x,
                info.y
                    .wrapping_sub(if piece == 0 { u16::from(y_offset) } else { 0 }),
                CHARACTER[piece],
                info.flags,
                2,
            );
        }
    }

    pub fn pull_switch_facing_down(&mut self, slot: usize) {
        const DELAY: [u8; 12] = [5; 12];
        const LINK_FRAME: [u8; 12] = [1, 1, 2, 2, 3, 3, 1, 1, 4, 4, 5, 5];
        const Y_OFFSET: [u8; 12] = [9, 9, 10, 10, 11, 11, 12, 12, 13, 13, 14, 14];
        self.pull_switch_handle_down_pulling(slot);
        let mut graphics = self.game.sprite(slot).graphics();
        if graphics != 0 && graphics != 13 {
            let index = usize::from(graphics - 1);
            self.game.hero_mut().raised_sword_pose = LINK_FRAME[index];
            self.game.hero_mut().y = self.sprite_y(slot).wrapping_add(u16::from(Y_OFFSET[index]));
            self.game.hero_mut().x = self.sprite_x(slot);
            if self.game.sprite(slot).main_delay() == 0 {
                graphics = graphics.wrapping_add(1);
                self.game.set_sprite_graphics(slot, graphics);
                if graphics == 13 {
                    if self.game.sprite(slot).kind() == 6 {
                        self.game.cast_mut().bombs_fall = 1;
                        self.game.sounds_mut().effect_a = 0x3c;
                    } else {
                        self.game.room_mut().water_puzzle = 1;
                        self.game.sounds_mut().effect_b = 0x1b;
                    }
                }
                self.game
                    .set_sprite_main_delay(slot, DELAY[usize::from(graphics - 2)]);
            }
        }
        self.good_pull_switch_draw(slot);
        if self.game.sprite(slot).pause() != 0 {
            self.game.set_sprite_graphics(slot, 0);
        }
    }

    pub fn good_pull_switch_draw(&mut self, slot: usize) {
        const OFFSET: [u8; 14] = [1, 1, 2, 3, 2, 3, 4, 5, 6, 7, 6, 7, 7, 7];
        let Some(info) = self.runtime.prep_cel_coord_or_double_ret(self.game, slot) else {
            return;
        };
        self.body().cel_allocate_defer_to_player(slot);
        let first_cel = self.cel_current_index();
        let offset = OFFSET[usize::from(self.game.sprite(slot).graphics())];
        crate::cel::write(
            self.game,
            first_cel,
            z3_engine::drawing::cel::CelEnt {
                x: info.x as u8,
                y: info.y.wrapping_sub(1) as u8,
                charnum: 0xee,
                flags: info.flags,
            },
        );
        crate::cel::write(
            self.game,
            first_cel + 1,
            z3_engine::drawing::cel::CelEnt {
                x: info.x as u8,
                y: info.y.wrapping_sub(1).wrapping_add(u16::from(offset)) as u8,
                charnum: 0xce,
                flags: info.flags,
            },
        );
        self.body().sprite_correct_cel_entries(slot, 1, 2);
    }

    pub fn pull_switch_handle_down_pulling(&mut self, slot: usize) {
        if !self.body().sprite_check_damage_to_link_same_layer(slot) {
            return;
        }
        self.game.hero_mut().speed_y = 0;
        self.game.hero_mut().speed_x = 0;
        self.runtime.sprite_repel_dash(self.game);
        self.game.hero_mut().pushes = 0;
        let y = (self.game.hero().y as u8).wrapping_sub(self.game.sprite(slot).y_low());
        if y.wrapping_sub(2) as i8 >= 0 {
            self.game.hero_mut().cannot_lift = self.game.hero().cannot_lift.wrapping_add(1);
            if self.game.buttons().held_more & 0x80 != 0 && self.game.buttons().held & 3 == 0 {
                self.game.hero_mut().raised_sword_pose =
                    self.game.hero().raised_sword_pose.wrapping_add(1);
                if self.game.buttons().held & 4 != 0 && self.game.sprite(slot).graphics() == 0 {
                    self.game.set_sprite_graphics(slot, 1);
                    self.game.set_sprite_main_delay(slot, 12);
                    self.runtime.queue_sfx2_with_pan(self.game, slot, 0x22);
                }
            }
            self.game.hero_mut().y = self.sprite_y(slot).wrapping_add(9);
        } else if (y.wrapping_sub(244) as i8) < 0 {
            self.game.hero_mut().y = self.sprite_y(slot).wrapping_sub(21);
        } else if ((self.game.hero().x as u8).wrapping_sub(self.game.sprite(slot).x_low()) as i8)
            < 0
        {
            self.game.hero_mut().x = self.sprite_x(slot).wrapping_sub(16);
        } else {
            self.game.hero_mut().x = self.sprite_x(slot).wrapping_add(14);
        }
    }
}
