//! People in houses, and those who teach, play and gossip.

use super::*;

impl<R: CreaturesRuntime> Creatures<'_, '_, R> {
    pub fn sprite_book_of_mudora(&mut self, k: usize) {
        self.runtime.draw_single_large(self.game, k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        if self.body().sprite_check_damage_to_link_same_layer(k) {
            self.game.set_sprite_ai_state(k, 3);
        }
        self.body().sprite_move_xy(k);
        self.game
            .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(1));
        self.body().sprite_move_z(k);
        if (self.game.sprite(k).z() as i8) < 0 {
            self.game.set_sprite_velocity_y(k, 0);
            self.game.set_sprite_z(k, 0);
            let velocity = (0u8.wrapping_sub(self.game.sprite(k).velocity_z())) >> 2;
            self.game.set_sprite_velocity_z(k, velocity);
            if velocity & 254 != 0 {
                self.runtime.sfx2_with_pan(self.game, k, 0x21);
            }
        }
        match self.game.sprite(k).ai_state() {
            0 => {
                let x =
                    u16::from_le_bytes([self.game.sprite(k).x_low(), self.game.sprite(k).x_high()]);
                let y =
                    u16::from_le_bytes([self.game.sprite(k).y_low(), self.game.sprite(k).y_high()]);
                if self.game.hero().facing == 0
                    && x.wrapping_sub(self.game.hero().x).wrapping_add(39) < 47
                    && y.wrapping_sub(self.game.hero().y).wrapping_add(40) < 46
                    && self.game.camera().shake_x | self.game.camera().shake_y != 0
                {
                    self.game.set_sprite_ai_state(k, 1);
                }
            }
            1 => {
                self.game.set_sprite_velocity_z(k, 32);
                self.game.set_sprite_velocity_y(k, (-5i8) as u8);
                self.game.sounds_mut().effect_b = 27;
                self.game.set_sprite_ai_state(k, 2);
            }
            2 => {
                if self.game.sprite(k).z() == 0 {
                    self.game.set_sprite_floor(k, self.game.hero().layer);
                }
            }
            3 => {
                self.runtime.link_cancel_dash(self.game);
                self.game.hero_mut().receipt_method = 0;
                self.runtime.link_receive_item(self.game, 0x1d, 0);
                self.game.set_sprite_state(k, 0);
            }
            _ => {}
        }
    }

    pub fn sprite_trough_boy(&mut self, k: usize) {
        self.trough_boy_draw(k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        self.body().sprite_behave_as_barrier(k);
        self.body().sprite_track_body_to_head(k);
        let head_direction = self.body().sprite_direction_to_face_link(k).0 ^ 3;
        self.game.set_sprite_head_direction(k, head_direction);
        if self.game.story().map_marker < 3 {
            if self.body().sprite_show_solicited_message(k, 0x147) & 0x100 != 0 {
                self.game.story_mut().map_marker = 2;
            }
        } else {
            self.body().sprite_show_solicited_message(k, 0x148);
        }
    }
    pub fn trough_boy_draw(&mut self, k: usize) {
        let start = usize::from(self.game.sprite(k).scratch_d()) * 2;
        self.runtime.draw_multiple_player_deferred(
            self.game,
            k,
            &TROUGH_BOY_DRAW[start..start + 2],
        );
        self.runtime.draw_shadow(self.game, k);
    }
    pub fn bottle_merchant_detect_fish(&mut self, k: usize) {
        for i in (0..16).rev() {
            if self.game.sprite(i).state() != 0 && self.game.sprite(i).kind() == 0xd2 {
                if self.runtime.fish_overlaps_merchant(self.game, k, i) {
                    self.game.set_sprite_scratch_e(k, 0x80 | i as u8);
                }
                return;
            }
        }
    }
    pub fn bottle_merchant_buy_fish(&mut self, k: usize) {
        self.mind()
            .throws_five(k, &BOTTLE_VENDOR_FISH_REWARD_TYPE, false);
    }

    pub fn sprite_28_dark_world_hint_npc(&mut self, k: usize) {
        self.storyteller_1_draw(k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        self.body().sprite_behave_as_barrier(k);
        if self.game.sprite(k).main_delay() == 0 {
            self.game
                .set_sprite_graphics(k, (self.game.scene().frame >> 4) & 1);
        }
        let subtype = self.game.sprite(k).subtype2();
        if subtype <= 2 {
            self.dark_world_hint_npc_dialogue(k, [0xff, 0x101, 0x102][usize::from(subtype)]);
        } else if subtype == 3 {
            if self.game.sprite(k).main_delay() == 0 {
                if self.game.scene().frame & 0x3f == 0 {
                    self.game
                        .set_sprite_cel_flags(k, self.game.sprite(k).cel_flags() ^ 0x40);
                }
                if self.runtime.random_number(self.game) == 0 {
                    self.game.set_sprite_main_delay(k, 32);
                }
            }
            self.body().sprite_show_solicited_message(k, 0x149);
        } else if subtype == 4 {
            self.game
                .set_sprite_graphics(k, (self.game.scene().frame >> 1) & 1);
            self.body().sprite_move_z(k);
            if (self.game.sprite(k).z() as i8) < 0 {
                self.game.set_sprite_z(k, 0);
            }
            let step = if self.game.sprite(k).z() >= 4 {
                0xff
            } else {
                1
            };
            self.game
                .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_add(step));
            self.dark_world_hint_npc_dialogue(k, 0x103);
        }
    }

    pub(super) fn dark_world_hint_npc_dialogue(&mut self, k: usize, success_message: u16) {
        self.mind().sells_words(
            k,
            Offer {
                asks: 0xfe,
                price: 20,
                yes: success_message,
                no: 0x100,
            },
        );
    }

    pub fn storyteller_1_draw(&mut self, k: usize) {
        const PIECES: [(i8, i8, u16, u8); 10] = [
            (0, 0, 0x0a4a, 2),
            (0, 0, 0x4a6e, 2),
            (0, 0, 0x0a24, 2),
            (0, 0, 0x4a24, 2),
            (0, 0, 0x0804, 2),
            (0, 0, 0x4804, 2),
            (0, 0, 0x0a6a, 2),
            (0, 0, 0x0a6c, 2),
            (0, 0, 0x0a0e, 2),
            (0, 0, 0x0a2e, 2),
        ];
        let index =
            usize::from(self.game.sprite(k).subtype2() * 2 + self.game.sprite(k).graphics());
        self.runtime
            .draw_multiple_player_deferred(self.game, k, &PIECES[index..index + 1]);
        self.runtime.draw_shadow(self.game, k);
    }

    pub fn sprite_1f_sick_kid(&mut self, k: usize) {
        self.bug_net_kid_draw(k);
        let has_bottle = (0..4).fold(0, |all, i| all | self.game.pack().bottles[i]) >= 2;
        self.mind()
            .sick_one(k, [0x104, 0x105, 0x106], has_bottle, 0x21);
    }

    pub fn bug_net_kid_draw(&mut self, k: usize) {
        const P: [(i8, i8, u16, u8); 18] = [
            (4, 0, 0x0027, 0),
            (0, -5, 0x000e, 2),
            (-8, 6, 0x040a, 2),
            (8, 6, 0x440a, 2),
            (-8, 14, 0x840a, 2),
            (8, 14, 0xc40a, 2),
            (0, -5, 0x000e, 2),
            (0, -5, 0x000e, 2),
            (-8, 6, 0x040a, 2),
            (8, 6, 0x440a, 2),
            (-8, 14, 0x840a, 2),
            (8, 14, 0xc40a, 2),
            (0, -5, 0x002e, 2),
            (0, -5, 0x002e, 2),
            (-8, 7, 0x040a, 2),
            (8, 7, 0x440a, 2),
            (-8, 14, 0x840a, 2),
            (8, 14, 0xc40a, 2),
        ];
        let start = usize::from(self.game.sprite(k).graphics()) * 6;
        self.runtime
            .draw_multiple_player_deferred(self.game, k, &P[start..start + 6]);
    }

    pub fn sprite_78_mrs_sahasrahla(&mut self, k: usize) {
        self.runtime.elder_wife_draw(self.game, k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        self.body().sprite_behave_as_barrier(k);
        match self.game.sprite(k).ai_state() {
            0 => {
                if self.game.pack().sword < 2 {
                    self.mind().asks(k, 0x2b);
                } else {
                    self.body().sprite_show_solicited_message(k, 0x2e);
                }
                self.game
                    .set_sprite_graphics(k, (self.game.scene().frame >> 4) & 1);
            }
            1 => {
                self.body().sprite_show_message_unconditional(0x2c);
                self.game.set_sprite_ai_state(k, 2);
            }
            2 => {
                if self.mind().hears_yes() {
                    self.game.set_sprite_ai_state(k, 3);
                    self.body().sprite_show_message_unconditional(0x2d);
                } else {
                    self.body().sprite_show_message_unconditional(0x2c);
                }
            }
            3 => {
                self.body().sprite_show_solicited_message(k, 0x2d);
                self.game
                    .set_sprite_graphics(k, (self.game.scene().frame >> 4) & 1);
            }
            _ => {}
        }
    }

    pub fn sprite_16_elder_bounce(&mut self, k: usize) {
        self.runtime.elder_draw(self.game, k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        self.body().sprite_behave_as_barrier(k);
        match self.game.sprite(k).subtype2() {
            0 => self.runtime.sprite_sahasrahla(self.game, k),
            1 => self.runtime.sprite_aginah(self.game, k),
            _ => {}
        }
    }

    pub fn sprite_2d_telepathic_tile(&mut self, _k: usize) {
        panic!("unreachable Sprite_2D_TelepathicTile, matching C assert(0)");
    }

    pub fn snitch_spawn_guard(&mut self, k: usize) {
        const X: [u16; 3] = [0x120, 0x340, 0x2e0];
        const Y: [u16; 3] = [0x100, 0x3b0, 0x160];
        let Some(j) = self.runtime.spawn_dynamic_ex(self.game, k, 0x45, 0) else {
            return;
        };
        let i = if self.game.sprite(k).kind() == 0x3d {
            0
        } else if self.game.sprite(k).kind() == 0x35 {
            1
        } else {
            2
        };
        self.set_sprite_x(j, X[i] + (self.game.cast().region_x & 0xff00));
        self.set_sprite_y(j, Y[i] + (self.game.cast().region_y & 0xff00));
        self.game.set_sprite_floor(j, 0);
        self.game.set_sprite_health(j, 4);
        self.game.set_sprite_deflection_bits(j, 0x80);
        self.game.set_sprite_flags5(j, 0x90);
        self.game.set_sprite_cel_flags(j, 0x0b);
    }

    pub fn bottle_merchant_buy_bee(&mut self, k: usize) {
        self.mind().throws_five(k, &[0xdb; 5], true);
    }

    pub fn lady_draw(&mut self, k: usize) {
        const P: [(i8, i8, u16, u8); 16] = [
            (0, -8, 0x00e0, 2),
            (0, 0, 0x00e8, 2),
            (0, -7, 0x00e0, 2),
            (0, 1, 0x40e8, 2),
            (0, -8, 0x00c0, 2),
            (0, 0, 0x00c2, 2),
            (0, -7, 0x00c0, 2),
            (0, 1, 0x40c2, 2),
            (0, -8, 0x00e2, 2),
            (0, 0, 0x00e4, 2),
            (0, -7, 0x00e2, 2),
            (0, 1, 0x00e6, 2),
            (0, -8, 0x40e2, 2),
            (0, 0, 0x40e4, 2),
            (0, -7, 0x40e2, 2),
            (0, 1, 0x40e6, 2),
        ];
        let start = usize::from(self.game.sprite(k).graphics()) * 2
            + usize::from(self.game.sprite(k).scratch_d()) * 4;
        self.runtime
            .draw_multiple_player_deferred(self.game, k, &P[start..start + 2]);
        self.runtime.draw_shadow(self.game, k);
    }

    pub fn dust_cloud_draw(&mut self, k: usize) {
        const D: [(i8, i8, u16, u8); 24] = [
            (0, -3, 0x008b, 0),
            (3, 0, 0x009b, 0),
            (-3, 0, 0xc08b, 0),
            (0, 3, 0xc09b, 0),
            (0, -5, 0x008a, 2),
            (5, 0, 0x008a, 2),
            (-5, 0, 0x008a, 2),
            (0, 5, 0x008a, 2),
            (0, -7, 0x0086, 2),
            (7, 0, 0x0086, 2),
            (-7, 0, 0x0086, 2),
            (0, 7, 0x0086, 2),
            (0, -9, 0x8086, 2),
            (9, 0, 0x8086, 2),
            (-9, 0, 0x8086, 2),
            (0, 9, 0x8086, 2),
            (0, -9, 0xc086, 2),
            (9, 0, 0xc086, 2),
            (-9, 0, 0xc086, 2),
            (0, 9, 0xc086, 2),
            (0, -7, 0x4086, 2),
            (7, 0, 0x4086, 2),
            (-7, 0, 0x4086, 2),
            (0, 7, 0x4086, 2),
        ];
        self.game.set_sprite_cel_flags(k, 0x14);
        let g = usize::from(self.game.sprite(k).graphics()) * 4;
        self.runtime.draw_multiple(self.game, k, &D[g..g + 4]);
    }

    pub fn medallion_tablet_draw(&mut self, k: usize) {
        const D: [(i8, i8, u16, u8); 20] = [
            (-8, -16, 0x008c, 2),
            (8, -16, 0x408c, 2),
            (-8, 0, 0x00ac, 2),
            (8, 0, 0x40ac, 2),
            (-8, -13, 0x008a, 2),
            (8, -13, 0x408a, 2),
            (-8, 0, 0x00ac, 2),
            (8, 0, 0x40ac, 2),
            (-8, -8, 0x008a, 2),
            (8, -8, 0x408a, 2),
            (-8, 0, 0x00ac, 2),
            (8, 0, 0x40ac, 2),
            (-8, -4, 0x008a, 2),
            (8, -4, 0x408a, 2),
            (-8, 0, 0x00aa, 2),
            (8, 0, 0x40aa, 2),
            (-8, 0, 0x00aa, 2),
            (8, 0, 0x40aa, 2),
            (-8, 0, 0x00aa, 2),
            (8, 0, 0x40aa, 2),
        ];
        let g = usize::from(self.game.sprite(k).graphics()) * 4;
        self.runtime
            .draw_multiple_player_deferred(self.game, k, &D[g..g + 4]);
    }

    pub fn uncle_draw(&mut self, k: usize) {
        const D: [(i8, i8, u16, u8); 48] = [
            (0, -10, 0x0e00, 2),
            (0, 0, 0x0c06, 2),
            (0, -10, 0x0e00, 2),
            (0, 0, 0x0c06, 2),
            (0, -10, 0x0e00, 2),
            (0, 0, 0x0c06, 2),
            (0, -10, 0x0e02, 2),
            (0, 0, 0x0c06, 2),
            (0, -10, 0x0e02, 2),
            (0, 0, 0x0c06, 2),
            (0, -10, 0x0e02, 2),
            (0, 0, 0x0c06, 2),
            (-7, 2, 0x0d07, 2),
            (-7, 2, 0x0d07, 2),
            (10, 12, 0x8d05, 0),
            (10, 4, 0x8d15, 0),
            (0, -10, 0x0e00, 2),
            (0, 0, 0x0c04, 2),
            (-7, 1, 0x0d07, 2),
            (-7, 1, 0x0d07, 2),
            (10, 13, 0x8d05, 0),
            (10, 5, 0x8d15, 0),
            (0, -9, 0x0e00, 2),
            (0, 1, 0x4c04, 2),
            (-7, 8, 0x8d05, 0),
            (1, 8, 0x8d06, 0),
            (0, -10, 0x0e02, 2),
            (-6, -1, 0x4d07, 2),
            (0, 0, 0x0c23, 2),
            (0, 0, 0x0c23, 2),
            (-9, 7, 0x8d05, 0),
            (-1, 7, 0x8d06, 0),
            (0, -9, 0x0e02, 2),
            (-6, 0, 0x4d07, 2),
            (0, 1, 0x0c25, 2),
            (0, 1, 0x0c25, 2),
            (-10, -17, 0x0d07, 2),
            (15, -12, 0x8d15, 0),
            (15, -4, 0x8d05, 0),
            (0, -28, 0x0e08, 2),
            (-8, -19, 0x0c20, 2),
            (8, -19, 0x4c20, 2),
            (0, -28, 0x0e08, 2),
            (0, -28, 0x0e08, 2),
            (-8, -19, 0x0c20, 2),
            (8, -19, 0x4c20, 2),
            (-8, -19, 0x0c20, 2),
            (8, -19, 0x4c20, 2),
        ];
        const UPPER: [u8; 8] = [8, 8, 0, 0, 6, 6, 0, 0];
        const LOWER: [u8; 8] = [0, 0, 0, 0, 4, 4, 0, 0x8b];
        self.body().cel_allocate_from_region_b(0x18);
        let d = usize::from(self.game.sprite(k).scratch_d());
        let g = usize::from(self.game.sprite(k).graphics());
        let j = d * 2 + g;
        self.game.drawing_mut().sword_picture = UPPER[j];
        self.game.drawing_mut().shield_picture = LOWER[j];
        let s = d * 12 + g * 6;
        self.runtime.draw_multiple(self.game, k, &D[s..s + 6]);
        if d != 0 && d != 3 {
            self.runtime.draw_shadow(self.game, k);
        }
    }

    pub fn sprite_human_multi_1(&mut self, k: usize) {
        match self.game.sprite(k).subtype2() {
            0 => self.sprite_flute_dad(k),
            1 => self.sprite_thief_hideout_guy(k),
            2 => self.sprite_blinds_hut_guy(k),
            _ => {}
        }
    }

    pub fn sprite_blinds_hut_guy(&mut self, k: usize) {
        self.blind_hideout_guy_draw(k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        self.body().sprite_behave_as_barrier(k);
        self.body().sprite_track_body_to_head(k);
        self.game.set_sprite_head_direction(k, 0);
        let j = self.body().sprite_show_solicited_message(k, 0x172);
        if j & 0x100 != 0 {
            self.game.set_sprite_scratch_d(k, j as u8);
            self.game.set_sprite_head_direction(k, j as u8);
        }
    }

    pub fn sprite_thief_hideout_guy(&mut self, k: usize) {
        if self.game.scene().frame & 3 == 0 {
            self.game.set_sprite_graphics(k, 2);
            let d = self.body().sprite_direction_to_face_link(k).0;
            self.game
                .set_sprite_head_direction(k, if d == 3 { 2 } else { d });
        }
        self.game.set_sprite_cel_flags(k, 15);
        self.body().cel_allocate_defer_to_player(k);
        self.runtime.thief_draw(self.game, k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        self.body().sprite_behave_as_barrier(k);
        self.body().sprite_show_solicited_message(k, 0x171);
        self.game.set_sprite_graphics(k, 2);
    }

    pub fn blind_hideout_guy_draw(&mut self, k: usize) {
        const P: [(i8, i8, u16, u8); 16] = [
            (0, -8, 0x000c, 2),
            (0, 0, 0x00ca, 2),
            (0, -8, 0x000c, 2),
            (0, 0, 0x40ca, 2),
            (0, -8, 0x000c, 2),
            (0, 0, 0x00ca, 2),
            (0, -8, 0x000c, 2),
            (0, 0, 0x40ca, 2),
            (0, -8, 0x000e, 2),
            (0, 0, 0x00ca, 2),
            (0, -8, 0x000e, 2),
            (0, 0, 0x40ca, 2),
            (0, -8, 0x400e, 2),
            (0, 0, 0x00ca, 2),
            (0, -8, 0x400e, 2),
            (0, 0, 0x40ca, 2),
        ];
        let s = usize::from(self.game.sprite(k).graphics()) * 2
            + usize::from(self.game.sprite(k).scratch_d()) * 4;
        self.runtime
            .draw_multiple_player_deferred(self.game, k, &P[s..s + 2]);
        self.runtime.draw_shadow(self.game, k);
    }

    pub fn sprite_sweeping_lady(&mut self, k: usize) {
        self.sweeping_lady_draw(k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        self.body().sprite_show_solicited_message(k, 0xa5);
        self.body().sprite_behave_as_barrier(k);
        self.game
            .set_sprite_graphics(k, (self.game.scene().frame >> 4) & 1);
    }

    pub fn sweeping_lady_draw(&mut self, k: usize) {
        const P: [(i8, i8, u16, u8); 4] = [
            (0, -7, 0x008e, 2),
            (0, 5, 0x008a, 2),
            (0, -8, 0x008e, 2),
            (0, 4, 0x008c, 2),
        ];
        let s = usize::from(self.game.sprite(k).graphics()) * 2;
        self.runtime
            .draw_multiple_player_deferred(self.game, k, &P[s..s + 2]);
        self.runtime.draw_shadow(self.game, k);
    }

    pub fn sprite_lumberjacks(&mut self, k: usize) {
        const MSG: [u16; 4] = [0x12c, 0x12d, 0x12e, 0x12d];
        self.lumberjacks_draw(k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        if self.lumberjack_check_proximity(k, 0) {
            self.body().sprite_nullify_hookshot_drag();
            self.game.hero_mut().gait = 0;
            self.runtime.link_cancel_dash(self.game);
        }
        if !self.body().sprite_check_if_link_is_busy()
            && self.lumberjack_check_proximity(k, 1)
            && self.game.buttons().pressed_more & 0x80 != 0
        {
            let i = usize::from(self.game.hero().x_low() >= self.game.sprite(k).x_low())
                + usize::from(self.game.pack().sword >= 2) * 2;
            self.body().sprite_show_message_unconditional(MSG[i]);
        }
        self.game
            .set_sprite_graphics(k, (self.game.scene().frame >> 5) & 1);
    }

    pub fn lumberjack_check_proximity(&self, _k: usize, j: usize) -> bool {
        const X: [u16; 2] = [48, 52];
        const Y: [u16; 2] = [19, 20];
        const W: [u16; 2] = [98, 106];
        const H: [u16; 2] = [37, 40];
        let sx = self.game.cast().x;
        let sy = self.game.cast().y;
        sx.wrapping_sub(self.game.hero().x).wrapping_add(X[j]) < W[j]
            && sy.wrapping_sub(self.game.hero().y).wrapping_add(Y[j]) < H[j]
    }

    pub fn lumberjacks_draw(&mut self, k: usize) {
        const P: [(i8, i8, u16, u8); 33] = [
            (-23, 5, 0x02be, 0),
            (-15, 5, 0x02bf, 0),
            (-7, 5, 0x02bf, 0),
            (1, 5, 0x02bf, 0),
            (9, 5, 0x02bf, 0),
            (17, 5, 0x02bf, 0),
            (25, 5, 0x42be, 0),
            (-32, -8, 0x40a8, 2),
            (-32, 4, 0x40a6, 2),
            (30, -8, 0x00a8, 2),
            (31, 4, 0x00a4, 2),
            (-19, 5, 0x02be, 0),
            (-11, 5, 0x02bf, 0),
            (-3, 5, 0x02bf, 0),
            (5, 5, 0x02bf, 0),
            (13, 5, 0x02bf, 0),
            (21, 5, 0x02bf, 0),
            (29, 5, 0x42be, 0),
            (-31, -8, 0x40a8, 2),
            (-32, 4, 0x40a4, 2),
            (31, -8, 0x00a8, 2),
            (31, 4, 0x00a6, 2),
            (-19, 5, 0x02be, 0),
            (-11, 5, 0x02bf, 0),
            (-3, 5, 0x02bf, 0),
            (5, 5, 0x02bf, 0),
            (13, 5, 0x02bf, 0),
            (21, 5, 0x02bf, 0),
            (29, 5, 0x42be, 0),
            (-32, -8, 0x400e, 2),
            (-32, 4, 0x40a4, 2),
            (32, -8, 0x000e, 2),
            (31, 4, 0x00a6, 2),
        ];
        let s = usize::from(self.game.sprite(k).graphics()) * 11;
        self.runtime.draw_multiple(self.game, k, &P[s..s + 11]);
    }

    pub fn sprite_fortune_teller(&mut self, k: usize) {
        match self.game.sprite(k).subtype2() {
            0 => {
                self.fortune_teller_draw(k);
                if self.body().sprite_return_if_inactive(k) {
                    return;
                }
                let dark = (self.game.world_state().world >> 6) & 1 != 0;
                self.runtime
                    .fortune_teller_light_or_dark_world(self.game, k, dark);
            }
            1 => {
                if self.body().sprite_return_if_inactive(k) {
                    return;
                }
                if self.body().sprite_check_damage_to_link_same_layer(k) {
                    self.body().sprite_nullify_hookshot_drag();
                    self.game.hero_mut().gait = 0;
                    self.runtime.link_cancel_dash(self.game);
                }
            }
            _ => {}
        }
    }

    pub fn fortune_teller_perform_pseudo_science(&mut self, k: usize) {
        const READINGS: [u16; 16] = [
            0xea, 0xeb, 0xec, 0xed, 0xee, 0xef, 0xf0, 0xf1, 0xf6, 0xf7, 0xf8, 0xf9, 0xfa, 0xfb,
            0xfc, 0xfd,
        ];
        self.game.set_sprite_graphics(k, 0);
        self.game
            .set_sprite_ai_state(k, self.game.sprite(k).ai_state().wrapping_add(1));
        let mut slots = [0usize; 2];
        let mut n = 0usize;
        if self.game.story().map_marker >= 3 {
            let checks = [
                (self.game.pack().book == 0, 2),
                (self.game.pack().pendants & 2 == 0, 1),
                (self.game.pack().mushroom < 2, 3),
                (self.game.pack().flippers == 0, 4),
                (self.game.pack().moon_pearl == 0, 5),
                (self.game.story().progress < 3, 6),
                (self.game.pack().magic_savings == 0, 7),
                (self.game.pack().bombos == 0, 8),
                (self.game.story().side_events & 0x10 == 0, 9),
                (self.game.story().side_events & 0x20 == 0, 10),
                (self.game.pack().cape == 0, 11),
                (
                    self.game.history().screens[0x5b] & crate::history::History::WALL_BOMBED == 0,
                    12,
                ),
                (self.game.pack().sword < 4, 13),
                (true, 14),
                (true, 15),
            ];
            for (condition, message) in checks {
                if condition {
                    slots[n] = message;
                    n += 1;
                    if n == 2 {
                        break;
                    }
                }
            }
        }
        let flags = self.game.story().events ^ 0x40;
        self.game.story_mut().events = flags;
        self.body()
            .sprite_show_message_unconditional(READINGS[slots[usize::from(flags & 0x40 != 0)]]);
    }

    pub fn fortune_teller_draw(&mut self, k: usize) {
        const P: [(i8, i8, u16, u8); 12] = [
            (0, -48, 0x000c, 2),
            (0, -32, 0x002c, 0),
            (8, -32, 0x402c, 0),
            (0, -48, 0x000a, 2),
            (0, -32, 0x002a, 0),
            (8, -32, 0x402a, 0),
            (-4, -40, 0x0066, 2),
            (4, -40, 0x4066, 2),
            (-4, -40, 0x0066, 2),
            (-4, -40, 0x0068, 2),
            (4, -40, 0x4068, 2),
            (-4, -40, 0x0068, 2),
        ];
        let j = usize::from(
            (self.game.world_state().world >> 6 & 1) * 2 + self.game.sprite(k).graphics(),
        );
        self.runtime
            .draw_multiple(self.game, k, &P[j * 3..j * 3 + 3]);
    }

    pub fn sprite_73_uncle_and_priest(&mut self, k: usize) {
        match self.game.sprite(k).scratch_e() {
            0 => self.runtime.sprite_uncle(self.game, k),
            1 => self.runtime.sprite_priest(self.game, k),
            2 => self.runtime.sprite_sanctuary_mantle(self.game, k),
            _ => {}
        }
    }

    pub fn sprite_tutorial_guard_or_barrier(&mut self, k: usize) {
        if self.game.sprite(k).kind() == 0x40 {
            self.runtime.sprite_evil_barrier(self.game, k);
            return;
        }
        const LOCK: [u8; 4] = [3, 2, 0, 1];
        const GFX: [u8; 4] = [2, 1, 0, 3];
        let old = self.game.sprite(k).scratch_d();
        if self.game.sprite(k).aux1_delay() != 0 {
            self.game.set_sprite_scratch_d(k, LOCK[usize::from(old)]);
        }
        self.game
            .set_sprite_graphics(k, GFX[usize::from(self.game.sprite(k).scratch_d())]);
        self.runtime.tutorial_soldier_draw(self.game, k);
        self.game.set_sprite_scratch_d(k, old);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        self.body().sprite_check_damage_from_link(k);
        let y = self.game.sprite(k).y_low();
        if self.game.area().region.to_le_bytes()[0] == 0x1b && (y == 0x50 || y == 0x90) {
            self.body().sprite_tutorial_guard_show_message_on_contact(
                k,
                if y == 0x50 { 0xb2 } else { 0xb3 },
            );
        } else {
            let v = self.game.cast().maiden_step;
            if self
                .body()
                .sprite_tutorial_guard_show_message_on_contact(k, u16::from(v) + 0xf)
            {
                self.game.cast_mut().maiden_step = if v != 6 { v + 1 } else { 0 };
            }
        }
        self.body().sprite_check_damage_to_and_from_link(k);
        if (k as u8 ^ self.game.scene().frame) & 0x1f == 0 {
            let d = self.body().sprite_direction_to_face_link(k).0;
            self.game.set_sprite_scratch_d(k, d);
            if d != old && (d ^ old) & 2 == 0 {
                self.game.set_sprite_aux1_delay(k, 12);
            }
        }
    }

    pub fn sprite_f2_medallion_tablet(&mut self, k: usize) {
        match self.game.sprite(k).subtype2() {
            0 => self.runtime.medallion_tablet_main(self.game, k),
            1 => self.runtime.sprite_dust_cloud(self.game, k),
            _ => {}
        }
    }

    pub fn sprite_14_thieves_town_grate(&mut self, k: usize) {
        let _ = self.runtime.prep_cel(self.game, k);
        if self.body().sprite_return_if_inactive(k) || self.body().sprite_check_if_link_is_busy() {
            return;
        }
        if self.body().sprite_check_damage_to_link_same_layer(k) {
            self.game.hero_mut().pulls_character = 1;
            self.game.set_sprite_scratch_a(k, 1);
            return;
        }
        if self.game.sprite(k).scratch_a() == 0 {
            return;
        }
        self.game.hero_mut().pulls_character = 0;
        if self.game.hero().carries & 1 == 0 {
            return;
        }
        self.runtime.sfx2_with_pan(self.game, k, 0x1f);
        self.runtime.open_gargoyles_domain(self.game);
        if let Some(j) = self.runtime.spawn_dust_cloud(self.game, k) {
            let x = u16::from_le_bytes([self.game.sprite(k).x_low(), self.game.sprite(k).x_high()]);
            let y = u16::from_le_bytes([self.game.sprite(k).y_low(), self.game.sprite(k).y_high()]);
            self.set_sprite_x(j, x);
            self.set_sprite_y(j, y);
        }
        self.game.set_sprite_state(k, 0);
    }

    pub fn running_boy_spawn_dust_garnish(&mut self, k: usize) {
        let counter = self.game.sprite(k).death_action().wrapping_add(1);
        self.game.set_sprite_death_action(k, counter);
        if counter & 0x0f != 0 {
            return;
        }
        let j = self.runtime.garnish_alloc_force(self.game);
        self.game.set_garnish_kind(j, 20);
        self.game.set_garnish_active_marker(20);
        let x = u16::from_le_bytes([self.game.sprite(k).x_low(), self.game.sprite(k).x_high()])
            .wrapping_add(4);
        let y = u16::from_le_bytes([self.game.sprite(k).y_low(), self.game.sprite(k).y_high()])
            .wrapping_add(28);
        self.game.set_garnish_x_low(j, x as u8);
        self.game.set_garnish_x_high(j, (x >> 8) as u8);
        self.game.set_garnish_y_low(j, y as u8);
        self.game.set_garnish_y_high(j, (y >> 8) as u8);
        self.game.set_garnish_countdown(j, 10);
    }

    pub fn sprite_maze_game_lady(&mut self, k: usize) {
        self.lady_draw(k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        self.mind().race_start(k, [0xcc, 0xd0]);
    }

    pub fn sprite_maze_game_guy(&mut self, k: usize) {
        self.maze_game_guy_draw(k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        let screen = usize::from(self.game.area().number.to_le_bytes()[0]);
        let has_prize = self.game.history().prize_is_taken(screen);
        self.mind()
            .race_goal(k, [0xd0, 0xcb, 0xcd, 0xce, 0xcf], 16, has_prize);
    }

    pub fn maze_game_guy_draw(&mut self, k: usize) {
        const D: [(i8, i8, u16, u8); 16] = [
            (0, -10, 0x0000, 2),
            (0, 0, 0x0020, 2),
            (0, -10, 0x0000, 2),
            (0, 0, 0x0020, 2),
            (0, -10, 0x0000, 2),
            (0, 0, 0x0020, 2),
            (0, -10, 0x0000, 2),
            (0, 0, 0x0020, 2),
            (0, -10, 0x4002, 2),
            (0, 0, 0x0020, 2),
            (0, -10, 0x4002, 2),
            (0, 0, 0x0020, 2),
            (0, -10, 0x0002, 2),
            (0, 0, 0x0020, 2),
            (0, -10, 0x0002, 2),
            (0, 0, 0x0020, 2),
        ];
        let start = usize::from(self.game.sprite(k).graphics()) * 2
            + usize::from(self.game.sprite(k).scratch_d()) * 4;
        self.runtime
            .draw_multiple_player_deferred(self.game, k, &D[start..start + 2]);
        self.runtime.draw_shadow(self.game, k);
    }

    pub fn middle_aged_man_draw(&mut self, k: usize) {
        const P: [(i8, i8, u16, u8); 2] = [(0, -8, 0x00ea, 2), (0, 0, 0x00ec, 2)];
        self.runtime.draw_multiple_player_deferred(self.game, k, &P);
        self.runtime.draw_shadow(self.game, k);
    }

    pub fn sprite_2b_hobo(&mut self, k: usize) {
        match self.game.sprite(k).subtype2() {
            0 => self.sprite_hobo_bum(k),
            1 => self.sprite_hobo_bubble(k),
            2 => self.sprite_hobo_fire(k),
            3 => self.sprite_hobo_smoke(k),
            _ => {}
        }
    }

    pub fn sprite_hobo_bum(&mut self, k: usize) {
        self.runtime.hobo_draw(self.game, k);
        self.mind().sleeper(k, 0xd7, &mut |mind, _| {
            let screen = usize::from(mind.game.area().number.to_le_bytes()[0]);
            mind.game.history_mut().change(screen);
            mind.gives(0x16);
            mind.game.story_mut().side_events |= 1;
        });
    }

    pub fn sprite_hobo_bubble(&mut self, k: usize) {
        self.body().cel_allocate_from_region_c(4);
        self.runtime.draw_single_small(self.game, k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        self.game
            .set_sprite_graphics(k, ((self.game.scene().frame >> 4) & 1) + 2);
        if self.game.sprite(k).aux1_delay() == 0 {
            self.game
                .set_sprite_graphics(k, self.game.sprite(k).graphics().wrapping_add(1));
            self.body().sprite_move_z(k);
            if self.game.sprite(k).main_delay() == 0 {
                self.game.set_sprite_state(k, 0);
            }
        }
        if self.game.sprite(k).main_delay() < 4 {
            self.game.set_sprite_graphics(k, 3);
        }
    }

    pub fn sprite_hobo_fire(&mut self, k: usize) {
        self.runtime.draw_single_small(self.game, k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        self.game
            .set_sprite_graphics(k, (self.game.scene().frame >> 3) & 1);
        self.game
            .set_sprite_cel_flags(k, self.game.sprite(k).cel_flags() & !0x40);
        if self.game.sprite(k).main_delay() == 0 {
            self.hobo_spawn_smoke(k);
            self.game.set_sprite_main_delay(k, 47);
        }
    }

    pub fn sprite_hobo_smoke(&mut self, k: usize) {
        const FLAGS: [u8; 4] = [0, 64, 128, 192];
        self.game.set_sprite_graphics(k, 6);
        self.runtime.draw_single_small(self.game, k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        self.body().sprite_move_xy(k);
        self.body().sprite_move_z(k);
        let flag = FLAGS[usize::from((self.game.scene().frame >> 4) & 3)];
        self.game
            .set_sprite_cel_flags(k, (self.game.sprite(k).cel_flags() & 0x3f) | flag);
        if self.game.sprite(k).main_delay() == 0 {
            self.game.set_sprite_state(k, 0);
        }
    }

    pub fn hobo_spawn_smoke(&mut self, k: usize) {
        let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0x2b) else {
            return;
        };
        self.runtime.set_spawned_coordinates(self.game, j);
        let y = u16::from_le_bytes([self.game.sprite(j).y_low(), self.game.sprite(j).y_high()])
            .wrapping_sub(4);
        self.set_sprite_y(j, y);
        self.game.set_sprite_subtype2(j, 3);
        self.game.set_sprite_velocity_z(j, 7);
        self.game.set_sprite_main_delay(j, 96);
        self.game.set_sprite_ignore_projectile(j, 96);
        self.game.set_sprite_flags2(j, 0);
    }
}
