//! What the hero does with their hands: lifting, throwing, pulling, reading and opening.

use super::*;

impl<R: PlayerRuntime> Player<'_, '_, R> {
    pub fn link_perform_grab(&mut self) {
        if self.game.hero().tool_buttons & button::SWORD != 0
            && self.game.hero().sword_step >= HELD_OUT
        {
            return;
        }
        self.game.hero_mut().grabs_wall = 1;
        self.game.hero_mut().keeps_facing |= 1;
        let hero = self.game.hero_mut();
        hero.pose_step = 0;
        hero.item_step = 0;
        let hero = self.game.hero_mut();
        hero.tool_step = 0;
        hero.tool_timer = 0;
    }

    pub fn link_a_press_pull_object(&mut self) {
        self.game.hero_mut().direction &= !way::ALL;
        let index = usize::from(self.game.hero().facing >> 1);
        if self.game.buttons().held & GRAB_WALL_DIRS[index] == 0 {
            self.game.hero_mut().item_step = 0;
            self.set_grab_animation()
        } else {
            let timer = self.game.hero().tool_timer.wrapping_sub(1);
            self.game.hero_mut().tool_timer = timer;
            if (timer as i8) < 0 {
                let next = self.game.hero().item_step.wrapping_add(1);
                self.game.hero_mut().item_step = if next == PULL_STEPS { 1 } else { next };
                self.set_grab_animation()
            }
        }
        if self.game.buttons().held_more & button::ACT == 0 {
            self.game.hero_mut().item_step = 0;
            self.game.hero_mut().tool_step = 0;
            self.game.hero_mut().grabs_wall = 0;
            self.game.hero_mut().act_buttons = 0;
            self.game.hero_mut().keeps_facing &= !1
        }
    }

    pub(super) fn set_grab_animation(&mut self) {
        let index = usize::from(self.game.hero().item_step);
        self.game.hero_mut().tool_step = GRAB_WALL_ANIM_STEPS[index];
        self.game.hero_mut().tool_timer = GRAB_WALL_ANIM_TIMER[index]
    }

    pub fn link_perform_statue_drag(&mut self) {
        self.game.hero_mut().grabs_wall = 2;
        self.game.hero_mut().keeps_facing |= 1;
        self.game.hero_mut().pose_step = 0;
        self.game.hero_mut().tool_step = 0;
        self.game.hero_mut().tool_timer = GRAB_WALL_ANIM_TIMER[0];
        self.game.hero_mut().item_step = 0
    }

    pub fn link_a_press_statue_drag(&mut self) {
        self.game.hero_mut().gait = gait::DRAGS;
        let index = usize::from(self.game.hero().facing >> 1);
        let direction = self.game.buttons().held & GRAB_WALL_DIRS[index];
        let mut set_animation = true;
        if direction == 0 {
            self.game.hero_mut().direction = 0;
            self.game.hero_mut().step_x = 0;
            self.game.hero_mut().step_y = 0;
            self.game.hero_mut().pose_step = 0;
            self.game.hero_mut().item_step = 0
        } else {
            self.game.hero_mut().direction = direction;
            let timer = self.game.hero().tool_timer.wrapping_sub(1);
            self.game.hero_mut().tool_timer = timer;
            if (timer as i8) >= 0 {
                set_animation = false
            } else {
                let next = self.game.hero().item_step.wrapping_add(1);
                self.game.hero_mut().item_step = if next == PULL_STEPS { 1 } else { next }
            }
        }
        if set_animation {
            self.set_grab_animation()
        }
        if self.game.buttons().held_more & button::ACT == 0 {
            let hero = self.game.hero_mut();
            hero.gait = 0;
            hero.item_step = 0;
            hero.grabs_wall = 0;
            hero.act_buttons = 0;
            for address in [
                at::LINK_IS_NEAR_MOVEABLE_STATUE,
                at::SOME_ANIMATION_TIMER_STEPS,
            ] {
                self.game.set_u8(address, 0);
            }
            self.game.hero_mut().keeps_facing &= !1
        }
    }

    pub fn link_perform_rupee_pull(&mut self) {
        if self.game.hero().facing != 0 {
            return;
        }
        self.link_reset_properties_a();
        self.game.hero_mut().grabs_wall = 2;
        self.game.hero_mut().keeps_facing |= 2;
        self.game.hero_mut().pose_step = 0;
        self.game.hero_mut().tool_step = 0;
        self.game.hero_mut().tool_timer = GRAB_WALL_ANIM_TIMER[0];
        self.game.hero_mut().item_step = 0;
        self.game.hero_mut().action = doing::PULLS;
        self.game.hero_mut().speed_y = 0;
        self.game.hero_mut().speed_x = 0;
        self.game.hero_mut().tool_buttons = 0
    }

    pub fn link_perform_read(&mut self) {
        let message = if self.game.scene().indoors != 0 {
            let room = self.game.room().number;
            self.runtime.dungeon_get_tele_msg(self.game, room)
        } else if self.game.quest().is_raining(self.game.memory()) {
            self.game.quest().system_message(SystemMessage::WetSign)
        } else {
            let screen = self.game.area().number;
            self.runtime.overworld_get_sign_text(self.game, screen)
        };
        self.game.dialogue_mut().number = message;
        self.runtime.main_show_text_message(self.game);
        self.game.hero_mut().act_buttons = 0
    }

    pub fn link_handle_liftables(&mut self) -> u8 {
        /// Where the middle of the hero stands.
        const DOWN: u16 = 20;
        const ACROSS: u16 = TILE;
        const REQUIRED_GLOVES: [u8; 7] = [0, 1, 0, 0, 2, 1, 2];
        const TILE_KIND: [u8; 7] = [2, 3, 1, 4, 0, 5, 6];
        self.game.set_u16(at::TILEDETECT_PIT_TILE, 0);
        self.runtime.tile_detect_reset_state(self.game);
        let direction = usize::from(self.game.hero().facing >> 1);
        let (x_offset, y_offset) = self.runtime.liftable_probe_offset(direction);
        let mask = self.game.room().tile_mask;
        let y0 = add_i8(self.game.hero().y, y_offset) & mask;
        let y1 = self.game.hero().y.wrapping_add(DOWN) & mask;
        let x0 = (add_i8(self.game.hero().x, x_offset) & mask) / TILE;
        let x1 = (self.game.hero().x.wrapping_add(ACROSS) & mask) / TILE;
        self.runtime.tile_detection_execute(self.game, x0, y0, 1);
        self.runtime.tile_detection_execute(self.game, x1, y1, 2);
        let mut action =
            if (self.game.work().walls | u16::from(self.game.ground().ledge_across)) & 1 != 0 {
                acts::GRABS
            } else {
                acts::RUNS
            };
        if self.game.scene().indoors != 0 {
            let tile = self.runtime.dungeon_check_for_liftable_tile(self.game);
            if tile != NONE {
                self.game.hero_mut().lift_kind = TILE_KIND[usize::from(tile & ground::WHICH)];
            } else {
                if self.game.ground().readable & 1 != 0
                    && self.game.hero().facing == 0
                    && self.game.hero().found_lift_kind == 0
                {
                    action = acts::READS;
                }
                if self.game.ground().chest & 1 != 0 {
                    action = acts::OPENS;
                }
                return action;
            }
        } else {
            if self.game.ground().readable & 1 == 0 {
                if self.game.ground().chest & 1 != 0 {
                    action = acts::OPENS;
                }
                return action;
            }
            if self.game.hero().facing == 0 && self.game.hero().found_lift_kind == 0 {
                action = acts::READS;
                if self.game.ground().chest & 1 != 0 {
                    action = acts::OPENS;
                }
                return action;
            }
            self.game.hero_mut().lift_kind = self.game.hero().found_lift_kind >> 1;
        }
        let kind = usize::from(self.game.hero().lift_kind);
        if REQUIRED_GLOVES[kind] <= self.game.pack().gloves {
            action = acts::LIFTS;
        }
        if self.game.ground().chest & 1 != 0 {
            action = acts::OPENS;
        }
        action
    }

    pub fn link_perform_open_chest(&mut self) {
        /// What a chest gives instead to one who has the first thing already.
        const INSTEAD: [(u8, u8); 3] = [(12, 68), (18, 53), (42, 70)];
        if self.game.hero().facing != 0
            || self.game.hero().receipt_method != 0
            || self.game.hero().recoil != 0
        {
            return;
        }
        self.game.hero_mut().act_buttons = 0;
        let tile = self.game.ground().number.to_le_bytes()[0];
        let Some((mut item, chest_position)) = self.runtime.open_chest(self.game, tile) else {
            self.game.hero_mut().receipt_method = 0;
            return;
        };
        self.game.hero_mut().receipt_method = receipt::FROM_CHEST;
        if let Some(&(_, instead)) = INSTEAD.iter().find(|&&(first, _)| first == item)
            && self.runtime.receipt_item_present(self.game, item)
        {
            item = instead;
        }
        self.link_receive_item(item, chest_position)
    }

    pub fn link_perform_throw(&mut self) {
        /// Turns of the first picture.
        const BENDS: u8 = 6;
        if self.game.hero().near_character | self.game.hero().near_effect == 0 {
            self.link_reset_sword_and_item_usage();
            self.game.hero_mut().act_buttons = 0;
            if !(0..16).rev().any(|i| self.game.sprite(i).state() == 0) {
                return;
            }
            if LARGE_STONES.contains(&self.game.hero().lift_kind) {
                self.game.hero_mut().action_step = 1
            } else {
                let indoors = self.game.scene().indoors != 0;
                let (attribute, x, y) = self.runtime.lift_and_replace_tile(self.game, indoors);
                let Some(kind) = ground::LIFTABLE.iter().rposition(|&v| v == attribute) else {
                    return;
                };
                self.game.hero_mut().near_character = 1;
                self.runtime
                    .sprite_spawn_throwable_terrain(self.game, kind, x, y);
                self.game.buttons_mut().pressed_more &= !button::ACT;
                self.game.hero_mut().action_step = 0
            }
        } else {
            self.game.hero_mut().action_step = 0
        }
        self.game.hero_mut().tool_buttons = 0;
        self.game.hero_mut().tool_timer = BENDS;
        self.game.hero_mut().lift_state = 1;
        self.game.hero_mut().carries = OVERHEAD;
        self.game.hero_mut().tool_step = 0;
        self.game.hero_mut().gait = gait::SLOWED;
        self.game.hero_mut().pose_step = 0;
        self.game.hero_mut().direction &= !way::ALL;
        self.game.hero_mut().keeps_facing = self.game.hero().keeps_facing | 1
    }

    pub fn link_a_press_perform_basic(&mut self, action_x2: u8) {
        match action_x2 / 2 {
            acts::PRAYS => self.link_perform_prayer(),
            acts::LIFTS => self.link_perform_throw(),
            acts::RUNS => self.link_perform_dash(),
            acts::GRABS => self.link_perform_grab(),
            acts::READS => self.link_perform_read(),
            acts::OPENS => self.link_perform_open_chest(),
            acts::DRAGS => self.link_perform_statue_drag(),
            acts::PULLS => self.link_perform_rupee_pull(),
            _ => panic!("invalid A-button action"),
        }
    }

    pub fn link_a_press_lift_carry_throw(&mut self) {
        /// Turns of the last picture of a throw.
        const THROWN: u8 = 5;
        /// The stone is up, and all is done.
        const STONE_UP: u8 = 6;
        const STONE_DONE: u8 = 9;
        /// Steps until a smaller thing is up.
        const UP: u8 = 3;
        const TIMER: [u8; 10] = [8, 24, 8, 24, 8, 32, 6, 8, 13, 13];
        const POSE: [u8; 10] = [0, 1, 0, 1, 0, 1, 0, 1, 2, 3];
        const CARRY_TIMER: [u8; 29] = [
            6, 7, 7, 5, 10, 0, 23, 0, 18, 0, 18, 0, 8, 0, 8, 0, 254, 255, 17, 0, 0x54, 0x52, 0x50,
            0xff, 0x51, 0x53, 0x55, 0x56, 0x57,
        ];
        if self.game.hero().carries == 0 {
            return;
        }
        if self.game.hero().lift_state & 2 != 0 && self.game.hero().tool_timer >= THROWN {
            self.game.hero_mut().tool_timer = THROWN;
        }
        if self.game.hero().lift_state != 0 {
            self.halt_link_when_using_items();
        }
        if self.game.hero().lift_state & 1 != 0 {
            self.game.hero_mut().pose_step = 0;
            self.game.hero_mut().pose_delay = 0;
            self.game.hero_mut().direction &= !way::ALL;
        }
        let timer = self.game.hero().tool_timer.wrapping_sub(1);
        self.game.hero_mut().tool_timer = timer;
        if timer != 0 {
            return;
        }
        if self.game.hero().lift_state & 2 != 0 {
            self.game.hero_mut().carries = 0;
            self.game.hero_mut().pushes = 0;
            self.game.hero_mut().gait = 0;
            if self.game.hero().action == doing::LIFTS_ROCK {
                self.game.hero_mut().action = doing::STANDS;
            }
        } else if self.game.hero().action_step != 0 {
            let phase = self.game.hero().action_step;
            if phase.wrapping_add(1) != STONE_DONE {
                let phase = phase.wrapping_add(1);
                self.game.hero_mut().action_step = phase;
                self.game.hero_mut().tool_timer = TIMER[usize::from(phase)];
                self.game.hero_mut().tool_step = POSE[usize::from(phase)];
                if phase == STONE_UP {
                    at::put_low(0, &mut self.game.ground_mut().secret);
                    let indoors = self.game.scene().indoors != 0;
                    let (kind, x, y) = self.runtime.lift_and_replace_tile(self.game, indoors);
                    self.game.hero_mut().action = doing::LIFTS_ROCK;
                    self.game.hero_mut().near_character = 1;
                    self.runtime.sprite_spawn_throwable_terrain(
                        self.game,
                        usize::from((kind & ground::WHICH) + 1),
                        x,
                        y,
                    );
                    self.game.buttons_mut().pressed_more &= !button::ACT;
                }
                return;
            }
        } else {
            let step = self.game.hero().tool_step;
            if usize::from(step) >= CARRY_TIMER.len() - 1 {
                return;
            }
            let next = step.wrapping_add(1);
            self.game.hero_mut().tool_step = next;
            self.game.hero_mut().tool_timer = CARRY_TIMER[usize::from(next)];
            if next != UP {
                return;
            }
        }
        self.game.hero_mut().lift_state = 0;
        self.game.hero_mut().keeps_facing &= !1;
    }

    pub fn link_handle_a_press(&mut self) {
        /// The bits that the hero must have for each of `acts`.
        const ABILITY: [u8; 8] = [0xe0, 0x40, 4, 0xe0, 0xe0, 0xe0, 0xe0, 0xe0];
        self.game.hero_mut().lifted_character = 0;
        if self.game.hero().item_in_hand != 0
            || self.game.hero().item_pose & stance::ANY != 0
            || self.game.hero().cannot_lift != 0
        {
            return;
        }
        if self.game.hero().sword_step < HELD_OUT
            && self.game.hero().tool_buttons & button::SWORD != 0
        {
            return;
        }
        if self.game.hero().carries | self.game.hero().grabs_wall == 0 {
            let action;
            if !self.link_check_new_a_press() {
                self.game.hero_mut().act_buttons = 0;
                return;
            }
            if self.game.hero().pulls_character != 0 && self.game.hero().facing == 0 {
                action = acts::PULLS;
            } else if self.game.hero().near_statue != 0 {
                action = acts::DRAGS;
            } else {
                if self.game.hero().near_effect == 0 {
                    if self.game.hero().near_character == 0 {
                        action = self.link_handle_liftables();
                    } else {
                        self.game.hero_mut().lifted_character = self.game.hero().near_character;
                        action = acts::LIFTS;
                    }
                } else {
                    action = acts::LIFTS;
                }
                if action == acts::LIFTS {
                    if self.game.hero().sword_step != 0 {
                        self.link_reset_sword_and_item_usage();
                    }
                    if self.game.hero().item_in_hand | self.game.hero().item_pose != 0 {
                        self.game.hero_mut().item_in_hand = 0;
                        self.game.hero_mut().item_pose = 0;
                        self.link_reset_boomerang_y_stuff();
                        self.game.hero_mut().boomerang_is_out = 0;
                        if self.game.ancilla(0).kind() == effect::BOOMERANG {
                            self.game.set_ancilla_kind(0, 0);
                        }
                    }
                }
            }
            if ABILITY[usize::from(action)] & self.game.pack().abilities == 0 {
                self.game.hero_mut().act_buttons = 0;
                return;
            }
            self.game.hero_mut().tile_action = action;
            self.link_a_press_perform_basic(action.wrapping_mul(2));
        }
        self.game.hero_mut().last_tile_action = self.game.hero().tile_action;
        match self.game.hero().tile_action {
            acts::LIFTS => self.link_a_press_lift_carry_throw(),
            acts::GRABS => self.link_a_press_pull_object(),
            acts::DRAGS => self.link_a_press_statue_drag(),
            _ => {}
        }
    }

    pub fn link_state_holding_big_rock(&mut self) {
        if self.game.hero().recoil != 0 {
            let hero = self.game.hero_mut();
            hero.item_in_hand = 0;
            hero.item_pose = 0;
            hero.item_step = 0;
            hero.item_picture = 0;
            hero.act_buttons = 0;
            hero.carries = 0;
            hero.lift_state = 0;
            hero.grabs_wall = 0;
            hero.pushes = 0;
            let hero = self.game.hero_mut();
            hero.tool_mark = 0;
            hero.rod_is_out = 0;
            self.game.set_u8(at::SOME_ANIMATION_TIMER_STEPS, 0);
            self.game.hero_mut().keeps_facing &= !1;
            self.game.hero_mut().set_z_low(0);
            if self.game.hero().electrocuted != 0 {
                self.link_reset_sword_and_item_usage();
                self.game.hero_mut().untouchable = 1;
                self.game.hero_mut().action_step = 0;
                self.game.hero_mut().swing_delay = 2;
                self.game.hero_mut().pose_step = 0;
                self.game.hero_mut().direction &= !way::ALL;
                self.runtime.ancilla_sfx3_near(self.game, noise::SHOCK);
                self.game.hero_mut().action = doing::SHOCKED;
                self.link_state_zapped();
            } else {
                self.game.hero_mut().action = doing::RECOILS;
                self.link_state_recoil();
            }
            return;
        }
        self.game.hero_mut().z = Hero::ON_GROUND;
        self.game.hero_mut().speed_z = -1;
        self.game.hero_mut().recoil_bounces = 0;
        if self.game.hero().knocked_back_for != 0 {
            let hero = self.game.hero_mut();
            hero.item_step = 0;
            hero.item_picture = 0;
            hero.act_buttons = 0;
            hero.carries = 0;
            hero.lift_state = 0;
            hero.grabs_wall = 0;
            self.game.hero_mut().tool_step = 0;
            if self.game.hero().tool_buttons & button::SWORD == 0 {
                self.game.hero_mut().keeps_facing &= !1;
            }
            self.link_handle_recoil_and_timer(false);
            return;
        }
        self.link_handle_a_press();
        let direction = self.game.buttons().held & way::ALL;
        if direction == 0 {
            let hero = self.game.hero_mut();
            hero.step_y = 0;
            hero.step_x = 0;
            let hero = self.game.hero_mut();
            hero.direction = 0;
            hero.last_direction = 0;
            hero.pose_step = 0;
            self.game.hero_mut().pushes &= !push::WALLS;
            self.game.hero_mut().push_delay = PUSHES_FOR;
            self.game.hero_mut().ledge_delay = LEDGE_FOR;
        } else {
            self.game.hero_mut().direction = direction;
            if direction != self.game.hero().last_direction {
                self.game.hero_mut().last_direction = direction;
                let hero = self.game.hero_mut();
                hero.fraction_x = 0;
                hero.fraction_y = 0;
                let hero = self.game.hero_mut();
                hero.slides_along = 0;
                hero.pushes = 0;
                self.game.hero_mut().push_delay = PUSHES_FOR;
                self.game.hero_mut().ledge_delay = LEDGE_FOR;
            }
        }
        self.link_handle_moving_animation_full_long_entry();
        self.game.hero_mut().bumps = 0;
        self.handle_indoor_camera_and_doors();
    }

    pub fn link_state_tree_pull(&mut self) {
        /// The speed of one who falls on their back, and the steps of it.
        const SLIDES: i8 = 48;
        const SLIDE_STEPS: u8 = 9;
        const STEPS2: [u8; 10] = [0, 1, 2, 3, 4, 0, 1, 2, 3, 0x20];
        self.cache_camera_properties_if_outdoors();
        if self.game.hero().recoil != 0 {
            self.handle_link_from_1d();
            return;
        }
        if self.game.hero().grabs_wall != 0 {
            if self.game.hero().tool_buttons == 0 {
                if self.game.buttons().held_more & button::ACT == 0 {
                    self.game.hero_mut().grabs_wall = 0;
                    self.game.hero_mut().item_step = 0;
                    self.game.hero_mut().tool_timer = 2;
                    self.game.hero_mut().tool_step = 0;
                    self.game.hero_mut().keeps_facing = 0;
                    self.game.hero_mut().action = doing::STANDS;
                    self.link_state_default();
                    return;
                }
                if self.game.buttons().held & way::DOWN != 0 {
                    self.game.hero_mut().tool_buttons = way::DOWN;
                    self.runtime.ancilla_sfx2_near(self.game, act::PUSHES);
                } else {
                    self.link_move_position();
                    self.link_handle_cardinal_collision();
                    self.handle_indoor_camera_and_doors();
                    return;
                }
            }
            if self.game.hero().tool_buttons != 0 {
                let timer = self.game.hero().tool_timer.wrapping_sub(1);
                self.game.hero_mut().tool_timer = timer;
                if (timer as i8) < 0 {
                    let step = at::count(&mut self.game.hero_mut().item_step);
                    self.game.hero_mut().tool_step = if step == PULL_STEPS {
                        GRAB_WALL_ANIM_TIMER[0]
                    } else {
                        GRAB_WALL_ANIM_STEPS[usize::from(step)]
                    };
                    self.game.hero_mut().tool_timer = if step == PULL_STEPS {
                        CAPE_DEPLETION_TIMERS[0]
                    } else {
                        GRAB_WALL_ANIM_TIMER[usize::from(step)]
                    };
                    if step == PULL_STEPS {
                        self.game.hero_mut().grabs_wall = 0;
                        self.game.hero_mut().item_step = 0;
                        self.game.hero_mut().tool_timer = 2;
                        self.game.hero_mut().tool_step = 0;
                        self.game.hero_mut().carries = 1;
                        self.game.hero_mut().lift_state = 0;
                    } else {
                        self.link_move_position();
                        self.link_handle_cardinal_collision();
                        self.handle_indoor_camera_and_doors();
                        return;
                    }
                } else {
                    self.link_move_position();
                    self.link_handle_cardinal_collision();
                    self.handle_indoor_camera_and_doors();
                    return;
                }
            }
        }
        if self.game.hero().pushes & push::WALLS != 0 {
            self.game.hero_mut().facing = 0;
            self.game.hero_mut().carries = 0;
            self.game.hero_mut().keeps_facing = 0;
            self.game.hero_mut().action = doing::STANDS;
            return;
        }
        if self.game.hero().item_step == SLIDE_STEPS {
            if self.game.buttons().pressed & way::ALL != 0 {
                self.game.hero_mut().action = doing::STANDS;
                self.link_state_default();
                return;
            }
        } else {
            self.runtime
                .ancilla_add_dash_dust(self.game, true, effect::DUST, 0);
            let timer = self.game.hero().tool_timer.wrapping_sub(1);
            self.game.hero_mut().tool_timer = timer;
            if (timer as i8) < 0 {
                let step = at::count(&mut self.game.hero_mut().item_step);
                self.game.hero_mut().tool_step = STEPS2[usize::from(step)];
                self.game.hero_mut().tool_timer = 2;
                self.game.hero_mut().speed_y = SLIDES;
                if step == SLIDE_STEPS {
                    self.game.hero_mut().facing = 0;
                    self.game.hero_mut().carries = 0;
                    self.game.hero_mut().keeps_facing = 0;
                    self.game.hero_mut().action = doing::STANDS;
                    return;
                }
            }
            self.flag67_with_directions();
            if self.game.hero().direction & way::ACROSS == 0 {
                self.game.hero_mut().speed_x = 0;
            }
            if self.game.hero().direction & way::DOWN_OR_UP == 0 {
                self.game.hero_mut().speed_y = 0;
            }
            self.link_move_position();
        }
        self.link_handle_cardinal_collision();
        self.handle_indoor_camera_and_doors();
    }

    pub fn link_check_new_a_press(&mut self) -> bool {
        if self.game.hero().act_buttons & button::ACT != 0
            || self.game.hero().knocked_back_for != 0
            || self.game.buttons().pressed_more & button::ACT == 0
        {
            false
        } else {
            self.game.hero_mut().act_buttons = self.game.hero().act_buttons | button::ACT;
            true
        }
    }

    pub fn link_handle_toss(&mut self) -> bool {
        if self.game.hero().act_buttons & button::ACT == 0
            || self.game.buttons().pressed_more & button::ACT == 0
            || self.game.hero().lift_state & 1 != 0
        {
            return false;
        }
        self.game.hero_mut().item_step = 0;
        self.game.hero_mut().item_picture = 0;
        self.game.hero_mut().tool_step = 0;
        self.game.hero_mut().act_buttons = 0;
        self.game.hero_mut().keeps_facing &= !1;
        true
    }
}
