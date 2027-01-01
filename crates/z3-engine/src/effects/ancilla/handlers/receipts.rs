//! New items held up, prizes that fall, and what brings the hero back to life.

use super::*;

impl<R: AncillaRuntime> Ancilla<'_, '_, R> {
    /// Exact port of `AncillaAdd_FallingPrize`.
    pub fn add_falling_prize(&mut self, kind: u8, prize_index: u8, limit: u8) -> Option<usize> {
        const G: [i8; 7] = [0x40, 0, 0, 0, 0, -1, 0];
        const X: [u16; 7] = [0x78, 0x78, 0x78, 0x78, 0x78, 0x80, 0x78];
        const Y: [u16; 7] = [0x48, 0x78, 0x78, 0x78, 0x78, 0x68, 0x78];
        const SPRITE_Z: [u8; 7] = [0x60, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80];
        let prize = usize::from(prize_index);
        self.game.hero_mut().received_item = prize_index;
        let k = self.add_ancilla(kind, limit)?;
        let item = self.game.quest().falling_item(prize_index);
        self.set_item_to_link(k, item);
        if falls_from_sky(item) {
            self.runtime
                .decode_animated_sprite_tile(self.game, RECEIVE_ITEM_GFX[usize::from(item)]);
        }
        self.set_z_velocity(k, (-48_i8) as u8);
        self.set_y_velocity(k, 0);
        self.set_x_velocity(k, 0);
        self.set_step(k, 0);
        self.set_height(k, SPRITE_Z[prize]);
        self.set_aux_timer(k, 9);
        self.set_arr3(k, 0);
        self.set_state_l(k, 0);
        self.set_state_g(k, G[prize] as u8);
        self.game.hero_mut().received_item = item;
        let (x, y) = if !matches!(prize_index, 0 | 5) {
            if self
                .game
                .quest()
                .prize_lands_mid_quadrant(self.game.room().dungeon.to_le_bytes()[0])
            {
                (
                    self.game.hero().x & 0xff00 | 0x100,
                    self.game.hero().y & 0xff00 | 0x100,
                )
            } else {
                (
                    X[prize].wrapping_add(self.game.camera().back_x),
                    Y[prize].wrapping_add(self.game.camera().back_y),
                )
            }
        } else {
            (
                self.game.hero().x,
                Y[prize].wrapping_add(self.game.camera().back_y),
            )
        };
        self.set_xy(k, x, y);
        Some(k)
    }

    pub(super) fn revival_fairy_dust(&mut self) {
        const POWDER_FRAME: [u8; 40] = [
            13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 10, 11, 12, 0, 1, 2, 3, 4, 5, 6, 16, 17, 18, 0, 1, 2,
            3, 4, 5, 6, 7, 8, 9, 0, 1, 2, 3, 4, 5, 6,
        ];
        let k = 2;
        if self.step(0) == 0 || self.step(k) == 2 {
            return;
        }
        let timer = self.arr3(k).wrapping_sub(1);
        self.set_arr3(k, timer);
        if (timer as i8) >= 0 {
            return;
        }
        self.set_arr3(k, 0);
        self.runtime.allocate_cel_region(
            self.game,
            if self.game.drawing().sorts == 0 {
                b'A'
            } else {
                b'D'
            },
            16,
        );
        let auxiliary = self.aux_timer(k).wrapping_sub(1);
        self.set_aux_timer(k, auxiliary);
        if (auxiliary as i8) < 0 {
            self.set_aux_timer(k, 3);
            if self.item_to_link(k) == 9 {
                self.set_arr3(k, 32);
                self.set_step(k, self.step(k).wrapping_add(1));
                self.set_item_to_link(k, 2);
                return;
            }
            let frame = self.item_to_link(k).wrapping_add(1);
            self.set_item_to_link(k, frame);
            self.set_arr25(k, POWDER_FRAME[30 + usize::from(frame)]);
        }
        self.magic_powder_draw(k);
    }

    pub(super) fn revival_fairy_monitor_hp(&mut self) {
        let health = self.game.amount(Amount::Health);
        if (health == self.game.amount(Amount::MaxHealth) || health == 0x38)
            && self.game.menu().heart_is_filling == 0
        {
            if self.game.hero().in_deep_water != 0 {
                self.game.hero_mut().carried_direction = 4;
                self.game.hero_mut().action = 4;
            } else if self.game.hero().is_bunny != 0 {
                self.game.hero_mut().action = 23;
                self.game.hero_mut().looks_like_bunny = 1;
                let features = self.game.settings().features;
                if features & 4096 != 0 {
                    self.runtime.load_gear_palettes_bunny(self.game);
                }
            } else {
                self.game.hero_mut().action = 0;
            }
            self.game.hero_mut().recoil = 0;
            self.game.hero_mut().travels_by_map = 0;
            self.game.hero_mut().item_step = 0;
            self.game.hero_mut().tool_step = 0;
            self.game.hero_mut().set_z_low(0);
            self.game.hero_mut().knocked_back_for = 0;
            for k in 0..5 {
                self.clear(k);
            }
            return;
        }
        let k = 1;
        if self.step(k) == 0 {
            let timer = self.arr3(k).wrapping_sub(1);
            self.set_arr3(k, timer);
            if timer == 0 {
                self.set_arr3(k, timer.wrapping_add(1));
                self.set_z_velocity(k, 4);
                self.move_z(k);
                if self.height(k) >= 16 {
                    self.set_step(k, self.step(k).wrapping_add(1));
                    self.set_z_velocity(k, 2);
                }
            }
        } else {
            let timer = self.state_k(k).wrapping_sub(1);
            self.set_state_k(k, timer);
            if (timer as i8) < 0 {
                self.set_state_k(k, 32);
                self.set_z_velocity(k, self.z_velocity(k).wrapping_neg());
            }
            self.move_z(k);
        }
        let height = self.height(k);
        self.game.hero_mut().set_z_low(height);
    }

    pub fn revival_fairy_main(&mut self) {
        const DELAY: [u8; 2] = [0, 0x90];
        const CHAR: [u8; 5] = [0x4b, 0x4d, 0x49, 0x47, 0x49];
        let k = 0;
        let mut draw = true;
        match self.step(k) {
            0 => {
                let timer = self.arr3(k).wrapping_sub(1);
                self.set_arr3(k, timer);
                if timer == 0 {
                    let step = self.step(k).wrapping_add(1);
                    self.set_step(k, step);
                    self.set_arr3(k, DELAY[usize::from(step)]);
                    self.set_state_k(k, 0);
                    self.set_z_velocity(k, 0);
                } else {
                    self.move_z(k);
                }
            }
            1 => {
                let timer = self.arr3(k).wrapping_sub(1);
                self.set_arr3(k, timer);
                if timer == 0 {
                    self.set_step(k, self.step(k).wrapping_add(1));
                    self.set_z_velocity(k, 0);
                    self.set_x_velocity(k, 0);
                } else {
                    if matches!(timer, 0x4f | 0x8f) {
                        self.set_state_l(k, self.state_l(k).wrapping_add(1));
                        self.sfx2_pan(k, 0x31);
                    }
                    if self.state_l(k) != 0 {
                        let animation = self.state_g(k).wrapping_sub(1);
                        self.set_state_g(k, animation);
                        if (animation as i8) < 0 {
                            self.set_state_g(k, 5);
                            let frame = self.item_to_link(k).wrapping_add(1);
                            if frame == 3 {
                                self.set_item_to_link(k, 0);
                                self.set_state_l(k, 0);
                            } else {
                                self.set_item_to_link(k, frame);
                            }
                        }
                    }
                    self.set_z_velocity(
                        k,
                        if self.state_k(k) != 0 {
                            self.z_velocity(k).wrapping_add(1)
                        } else {
                            self.z_velocity(k).wrapping_sub(1)
                        },
                    );
                    if (self.z_velocity(k) as i8).unsigned_abs() == 8 {
                        self.set_state_k(k, self.state_k(k) ^ 1);
                    }
                    self.move_z(k);
                }
            }
            2 => {
                if self.z_velocity(k) < 24 {
                    self.set_z_velocity(k, self.z_velocity(k).wrapping_add(1));
                }
                if self.x_velocity(k) < 16 {
                    self.set_x_velocity(k, self.x_velocity(k).wrapping_add(1));
                }
                self.move_x(k);
                self.move_z(k);
            }
            3 => draw = false,
            _ => unreachable!(),
        }
        if draw {
            self.runtime.allocate_cel_region(self.game, b'C', 12);
            let (x, y) = self.prep_cel_coord(k);
            let mut frame = if self.step(k) == 1 && self.state_l(k) != 0 {
                self.item_to_link(k).wrapping_add(1)
            } else {
                0
            };
            if frame != 0 {
                frame = frame.wrapping_add(1);
            } else {
                frame = self.game.scene().frame >> 2 & 1;
            }
            let index = self.current_cel_index();
            self.set_cel(
                index,
                x,
                y.wrapping_sub(i16::from(self.height(k) as i8) as u16),
                CHAR[usize::from(frame)],
                0x74,
                2,
            );
            if cel::read(self.game, index).y == 0xf0 {
                self.set_step(k, 3);
                self.game.scene_mut().step = self.game.scene().step.wrapping_add(1);
                self.game.display_mut().visible_layers = self.game.returns().covered.visible_layers;
            }
        }
        self.revival_fairy_dust();
        self.revival_fairy_monitor_hp();
    }

    pub fn game_over_text_draw(&mut self) {
        const CHAR: [u8; 16] = [
            0x40, 0x50, 0x41, 0x51, 0x42, 0x52, 0x43, 0x53, 0x44, 0x54, 0x45, 0x55, 0x43, 0x53,
            0x46, 0x56,
        ];
        cel::CelPointers::for_cursor(cel::CelCursor::from_index(0)).publish_entry_first(self.game);
        let mut index = self.current_cel_index();
        let mut k = self.game.hero().boomerang_is_out as i8;
        loop {
            let slot = k as usize;
            self.set_cel(index, self.get_x(slot), 0x57, CHAR[slot * 2], 0x3c, 0);
            self.set_cel(
                index + 1,
                self.get_x(slot),
                0x5f,
                CHAR[slot * 2 + 1],
                0x3c,
                0,
            );
            index += 2;
            k -= 1;
            if k < 0 {
                break;
            }
        }
    }

    pub fn configure_revival_ancillae(&mut self) {
        const POWDER_FRAME: [u8; 40] = [
            13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 10, 11, 12, 0, 1, 2, 3, 4, 5, 6, 16, 17, 18, 0, 1, 2,
            3, 4, 5, 6, 7, 8, 9, 0, 1, 2, 3, 4, 5, 6,
        ];
        self.game.drawing_mut().item_picture = 80;
        self.set_arr3(0, 64);
        self.set_step(0, 0);
        self.set_z_velocity(0, 8);
        self.set_state_l(0, 0);
        self.set_state_g(0, 5);
        self.set_item_to_link(0, 0);
        self.set_state_k(0, 0);
        self.set_xy(0, self.game.hero().x, self.game.hero().y);
        self.set_height(0, 0);

        self.set_height(1, 0);
        self.set_arr3(1, 240);
        self.set_step(1, 0);
        self.set_state_k(1, 0);

        self.set_item_to_link(2, 2);
        self.set_aux_timer(2, 3);
        self.set_arr3(2, 8);
        self.set_step(2, 0);
        self.set_direction(2, 3);
        self.set_arr25(2, POWDER_FRAME[32]);
        self.set_xy(
            2,
            self.game.hero().x.wrapping_add(20),
            self.game.hero().y.wrapping_add(2),
        );
    }

    pub fn add_rupees(&mut self, k: usize) -> bool {
        self.item_receipt_add_rupees(k)
    }

    pub fn receive_item_draw(&mut self, k: usize, x: u16, y: u16) -> usize {
        let item = self.item_to_link(k);
        let (mut flags, size) = match crate::hero::inventory_receipt::new_item(self.game, item) {
            Some(item) => (item.palette, if item.wide { 2 } else { 0 }),
            None => (
                RECEIVE_ITEM_FLAGS[usize::from(item)],
                RECEIVE_ITEM_SIZE[usize::from(item)],
            ),
        };
        if (flags as i8) < 0 {
            flags = self.arr4(k);
        }
        let mut index = self.current_cel_index();
        self.set_cel(index, x, y, 0x24, flags.wrapping_mul(2) | 0x30, size);
        index += 1;
        if size == 0 {
            self.set_cel(
                index,
                x,
                y.wrapping_add(8),
                0x34,
                flags.wrapping_mul(2) | 0x30,
                0,
            );
            index += 1;
        }
        index
    }

    pub(super) fn item_receipt_add_rupees(&mut self, k: usize) -> bool {
        const VALUE: [u16; 5] = [1, 5, 20, 100, 50];
        let item = self.item_to_link(k);
        let amount = if (0x34..=0x36).contains(&item) {
            VALUE[usize::from(item - 0x34)]
        } else if matches!(item, 0x40 | 0x41) {
            VALUE[usize::from(item - 0x40 + 3)]
        } else if item == 0x46 {
            300
        } else if item == 0x47 {
            20
        } else {
            return false;
        };
        self.game.add_amount(Amount::Money, i64::from(amount));
        true
    }

    pub(super) fn item_receipt_finish(&mut self, k: usize, reset_player: bool) {
        let item = self.item_to_link(k);
        if reset_player {
            if self.step(k) == 0
                && let Some(after) = self.game.quest().after_receipt(item)
            {
                self.game.sounds_mut().ambient = after.ambience;
                self.game.sounds_mut().song = after.song;
            }
            self.game.hero_mut().action = if self.game.hero().in_deep_water != 0 {
                4
            } else {
                0
            };
            self.game.hero_mut().received_item = 0;
            self.game.hero_mut().receive_pose = 0;
            self.game.hero_mut().untouchable = 0;
            self.item_receipt_add_rupees(k);
        }
        self.game.hero_mut().receipt_method = 0;
        if item == 0x17 && self.game.pack().heart_pieces == 0 {
            self.runtime.receive_item(self.game, 0x26);
            self.clear(k);
            self.game.cast_mut().are_paused = 0;
            return;
        }
        if matches!(item, 0x26 | 0x3f) {
            if self.game.amount(Amount::MaxHealth) != self.game.health_limit() {
                self.game.add_amount(Amount::MaxHealth, 8);
                let missing =
                    self.game.amount(Amount::MaxHealth) - self.game.amount(Amount::Health);
                self.game.add_amount(Amount::HealthRefill, missing);
                frame_support::ancilla_sfx3_near(self.game, 0x0d);
            }
        } else if item == 0x3e {
            self.game.hero_mut().is_held = 0;
            if self.game.amount(Amount::MaxHealth) != self.game.health_limit() {
                self.game.add_amount(Amount::MaxHealth, 8);
                self.game.add_amount(Amount::HealthRefill, 8);
                frame_support::ancilla_sfx3_near(self.game, 0x0d);
            }
        } else if item == 0x42 {
            self.game.add_amount(Amount::HealthRefill, 8);
        } else if item == 0x45 {
            self.game.add_amount(Amount::MagicRefill, 16);
        } else if matches!(item, 0x22 | 0x23) {
            self.runtime.palette_load_link_armor_and_gloves(self.game);
        }
        self.clear(k);
        self.game.cast_mut().are_paused = 0;
        if self.step(k) == 3 && self.game.quest().prize_ends_dungeon(item) {
            self.runtime.prepare_dungeon_exit_from_boss_fight(self.game);
        }
        if self.step(k) != 2 {
            self.game.hero_mut().is_held = 0;
        }
    }

    pub(super) fn item_receipt_show_message(&mut self, k: usize) {
        let quest = self.game.quest();
        let Some(message) =
            quest.receipt_message(self.game.memory(), self.item_to_link(k), self.step(k))
        else {
            return;
        };
        self.game.dialogue_mut().number = message.text;
        if let Some(sound) = message.sound {
            self.game.sounds_mut().ambient = sound;
        }
        self.runtime.main_show_text_message(self.game);
    }

    pub fn item_receipt(&mut self, k: usize) {
        enum Flow {
            Draw,
            Move,
            Message,
            Finish(bool),
        }
        let mut flow = Flow::Draw;
        if self.game.hero().is_held != 2 {
            let submodule = self.game.scene().step;
            if submodule != 0 && !matches!(submodule, 43 | 9) {
                if submodule == 2 {
                    self.set_timer(k, 16);
                }
            } else {
                self.game.cast_mut().are_paused = self.game.cast().are_paused.wrapping_add(1);
                if self.step(k) != 0 && self.step(k) != 3 {
                    let timer = self.aux_timer(k).wrapping_sub(1);
                    self.set_aux_timer(k, timer);
                    if (timer as i8) < 0 {
                        flow = Flow::Finish(false);
                    } else if timer == 0 {
                        flow = Flow::Message;
                    } else {
                        if timer == 40
                            && self.step(k) != 2
                            && (self.item_receipt_add_rupees(k) || self.item_to_link(k) != 0x17)
                        {
                            frame_support::ancilla_sfx3_near(self.game, 0x0f);
                        }
                        flow = Flow::Move;
                    }
                } else if self.game.quest().receipt_is_scene(self.item_to_link(k))
                    && self.step(k) != 2
                {
                    let timer = self.timer(k);
                    if timer == 0 {
                        flow = Flow::Finish(true);
                    } else if timer == 17
                        && let Some(voice) = self.game.quest().voice_after_sword()
                    {
                        self.game.companion_mut().speaks_in = 0xdf3;
                        self.game.companion_mut().kind = voice;
                        flow = Flow::Message;
                    }
                } else {
                    let timer = self.aux_timer(k).wrapping_sub(1);
                    self.set_aux_timer(k, timer);
                    if timer == 0 {
                        flow = Flow::Finish(true);
                    } else if timer == 1 {
                        if self.game.quest().celebration(self.item_to_link(k)) == Celebration::Prize
                            && self.runtime.audio_port0() != 0
                        {
                            self.set_aux_timer(k, timer.wrapping_add(1));
                        } else {
                            flow = Flow::Message;
                        }
                    }
                }
            }
        }
        match flow {
            Flow::Finish(reset) => {
                self.item_receipt_finish(k, reset);
                return;
            }
            Flow::Message => self.item_receipt_show_message(k),
            Flow::Move => {
                if self.aux_timer(k) >= 24 {
                    let velocity = self.y_velocity(k).wrapping_sub(1);
                    if velocity >= 248 {
                        self.set_y_velocity(k, velocity);
                    }
                    self.move_y(k);
                }
            }
            Flow::Draw => {}
        }
        let item = self.item_to_link(k);
        if self.runtime.animate_receipt(self.game, k, item) {
            return;
        }
        let (x, y) = self.prep_adjusted_cel_coord(k);
        self.receive_item_draw(k, x, y);
    }

    pub fn milestone_item_receipt(&mut self, k: usize) {
        let item = self.item_to_link(k);
        let is_grand = self.game.quest().celebration(item) == Celebration::GrandPrize;
        if !falls_from_sky(item) {
            let room_state = self.game.room().progress;
            if room_state & 0x4000 != 0 {
                self.clear(k);
                return;
            }
            if room_state & 0x8000 == 0 {
                return;
            }
            let decode_timer = self.game.room().maiden_timer;
            if decode_timer != 0 {
                if decode_timer == 1 {
                    if is_grand {
                        self.game.sounds_mut().ambient = 0x0f;
                    }
                    let picture = self.game.quest().prize_picture(item);
                    self.runtime
                        .decode_animated_sprite_tile_variable(self.game, picture);
                }
                self.game.room_mut().maiden_timer = decode_timer - 1;
                return;
            }
            if self.arr3(k) == 0 && is_grand {
                self.set_arr3(k, 1);
                self.game.look_mut().character_colors_6_indoors = 4;
                self.game.look_mut().palette_target = 0x200;
                self.runtime
                    .palette_load_sprite_environment_dungeon(self.game);
                self.game.display_mut().colors_changed =
                    self.game.display().colors_changed.wrapping_add(1);
            }
        } else if self.state_g(k) != 0 {
            self.set_state_g(k, self.state_g(k) - 1);
            return;
        }
        if is_grand {
            self.add_occasional_sparkle(k);
        }
        if self.game.scene().step == 0 {
            if self.height(k) < 24
                && self.check_link_collision(k, 2).is_some()
                && self.game.hero().is_on_hookshot == 0
                && self.game.hero().recoil == 0
            {
                self.clear(k);
                if matches!(self.game.hero().action, 25 | 26) {
                    self.game.hero_mut().casts_spell = 0;
                    self.game.hero_mut().holds_sword_up = 0;
                    self.game.hero_mut().action = 0;
                }
                self.game.hero_mut().receipt_method = 3;
                self.runtime.receive_item(self.game, item);
                return;
            }
            if self.step(k) != 2 {
                if self.step(k) != 0 {
                    self.set_z_velocity(k, self.z_velocity(k).wrapping_sub(1));
                }
                self.move_z(k);
                if self.height(k) >= 0xf8 {
                    self.set_step(k, self.step(k).wrapping_add(1));
                    self.set_z_velocity(k, 0x18);
                    self.set_height(k, 0);
                }
            }
        }
        let (x, y) = self.prep_adjusted_cel_coord(k);
        let index = self.receive_item_draw(k, x, y.wrapping_sub(u16::from(self.height(k))));
        let timer = self.aux_timer(k).wrapping_sub(1);
        self.set_aux_timer(k, timer);
        if (timer as i8) < 0 {
            self.set_aux_timer(k, 9);
            let frame = self.state_l(k).wrapping_add(1);
            self.set_state_l(k, if frame == 3 { 0 } else { frame });
        }
        let shadow = if self.height(k) == 0 {
            if self.game.quest().prize_floats(self.game.room().number) {
                usize::from(self.state_l(k)) + 4
            } else {
                0
            }
        } else if self.height(k) < 0x20 {
            1
        } else {
            2
        };
        self.draw_shadow(index, shadow, x, y.wrapping_add(12), 0x20);
    }
}
