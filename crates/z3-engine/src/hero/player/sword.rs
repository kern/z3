//! The sword: swinging, spinning and poking.

use super::*;

impl<R: PlayerRuntime> Player<'_, '_, R> {
    pub fn handle_sword_sfx_and_beam(&mut self) {
        self.game.hero_mut().direction &= !0xf;
        self.game.hero_mut().sword_step = 0;
        self.game.hero_mut().spin_step = 0;
        let sword = self.game.pack().sword;
        let healthy_from = self.game.amount(Amount::MaxHealth) - 4;
        // Without any health the original's threshold wraps around.
        if healthy_from >= 0
            && healthy_from < self.game.amount(Amount::Health)
            && sword.wrapping_add(1) & 0xfe != 0
            && sword >= 2
            && !(0..5).rev().any(|i| self.game.ancilla(i).kind() == 0x31)
        {
            self.runtime.add_sword_beam(self.game, 0);
        }
        let index = sword.wrapping_sub(1);
        if !matches!(index, 0xfe | 0xff) {
            let pan = self.runtime.calculate_sfx_pan(self.game);
            self.game.sounds_mut().effect_a = FIRE_BEAM_SOUNDS[usize::from(index)] | pan;
        }
        self.game.hero_mut().swing_delay = 1;
    }

    pub fn link_handle_sword_cooldown(&mut self) {
        let delay = self.game.hero().sword_delay.wrapping_sub(1);
        self.game.hero_mut().sword_delay = delay;
        if (delay as i8) >= 0 {
            return;
        }
        self.game.hero_mut().sword_delay = 0;
        if self.game.hero().item_in_hand | self.game.hero().item_pose != 0 {
            return;
        }
        if self.game.hero().sword_step < 9 {
            if self.game.hero().is_running == 0 {
                self.link_check_for_sword_swing();
            }
        } else {
            self.handle_sword_controls();
        }
    }

    pub fn link_check_for_sword_swing(&mut self) {
        if self.game.hero().act_buttons & 0x10 != 0 {
            return;
        }
        if self.game.hero().tool_buttons & 0x80 == 0 {
            if self.game.buttons().pressed & 0x80 == 0 {
                return;
            }
            let doorway = self.game.hero().in_doorway;
            if doorway != 0 {
                self.runtime
                    .tile_detect_sword_swing_deep_in_door(self.game, doorway);
                if self.game.work().walls & 0x30 == 0x30 {
                    return;
                }
            }
            self.game.hero_mut().tool_buttons |= 0x80;
            self.handle_sword_sfx_and_beam();
            self.game.hero_mut().keeps_facing |= 1;
            self.game.hero_mut().pose_step = 0;
        }
        if self.game.buttons().held & 0x80 == 0 {
            self.game.hero_mut().tool_buttons |= 1;
        }
        self.halt_link_when_using_items();
        self.game.hero_mut().direction &= !0xf;
        let delay = self.game.hero().swing_delay.wrapping_sub(1);
        self.game.hero_mut().swing_delay = delay;
        if (delay as i8) < 0 {
            let frame = at::count(&mut self.game.hero_mut().sword_step);
            if frame >= 9 {
                self.handle_sword_controls();
                return;
            }
            self.game.hero_mut().swing_delay = SPIN_ATTACK_DELAYS[usize::from(frame)];
            if frame == 5 {
                let sword = self.game.pack().sword;
                if !matches!(sword, 0 | 1 | 0xff) {
                    self.runtime
                        .ancilla_add_sword_swing_sparkle(self.game, 0x26, 4);
                }
                if !matches!(sword, 0 | 0xff) {
                    self.tile_detect_main_handler(if sword == 1 { 1 } else { 6 });
                }
            } else if frame >= 4
                && self.game.hero().tool_buttons & 1 != 0
                && self.game.buttons().held & 0x80 != 0
            {
                self.game.hero_mut().tool_buttons &= !1;
                self.handle_sword_sfx_and_beam();
                return;
            }
        }
        self.runtime.calculate_sword_hit_box(self.game);
    }

    pub fn handle_sword_controls(&mut self) {
        if self.game.buttons().held & 0x80 != 0 {
            self.player_sword_spin_attack_jerks_hold_down();
        } else if self.game.hero().spin_step < 48 {
            self.link_reset_sword_and_item_usage();
        } else {
            self.link_reset_sword_and_item_usage();
            self.game.hero_mut().spin_step = 0;
            self.link_activate_spin_attack();
        }
    }

    pub fn link_activate_spin_attack(&mut self) {
        self.runtime
            .ancilla_add_spin_attack_init_spark(self.game, 42, 0);
        self.link_animate_victory_spin();
    }

    pub fn link_animate_victory_spin(&mut self) {
        self.game.hero_mut().action = PlayerState::SpinAttacking as u8;
        let offset = (self.game.hero().facing >> 1).wrapping_mul(12);
        self.game.hero_mut().spin_pose = offset;
        self.game.hero_mut().swing_delay = 3;
        self.game.hero_mut().spell_frame = LINK_SPIN_GRAPHICS_BY_DIR[usize::from(offset)];
        self.game.hero_mut().spell_step = 0;
        self.game.hero_mut().sword_step = 144;
        self.game.hero_mut().keeps_facing |= 1;
        self.game.hero_mut().tool_buttons = 0x80;
        self.link_state_spin_attack();
    }

    pub fn link_state_spin_attack(&mut self) {
        self.cache_camera_properties_if_outdoors();
        if self.game.hero().recoil != 0 {
            for i in (0..5).rev() {
                if matches!(self.game.ancilla(i).kind(), 0x2a | 0x2b) {
                    self.game.set_ancilla_kind(i, 0);
                }
            }
            self.game.hero_mut().z &= 0xff;
            self.game.hero_mut().keeps_facing &= !1;
            let hero = self.game.hero_mut();
            hero.swing_delay = 0;
            hero.sword_step = 0;
            hero.tool_buttons = 0;
            hero.act_buttons = 0;
            hero.gait = 0;
            let hero = self.game.hero_mut();
            hero.spell_frame = 0;
            hero.spell_step = 0;
            if self.game.hero().electrocuted != 0 {
                if self.game.hero().wears_cape != 0 {
                    self.link_force_unequip_cape_quietly();
                }
                self.link_reset_sword_and_item_usage();
                self.game.hero_mut().untouchable = 1;
                self.game.hero_mut().action_step = 0;
                self.game.hero_mut().swing_delay = 2;
                self.game.hero_mut().pose_step = 0;
                self.game.hero_mut().direction &= !0xf;
                self.runtime.ancilla_sfx3_near(self.game, 43);
                self.game.hero_mut().action = PlayerState::Electrocution as u8;
                self.link_state_zapped();
            } else {
                self.game.hero_mut().action = PlayerState::RecoilWall as u8;
                self.link_state_recoil();
            }
            return;
        }
        if self.game.hero().knocked_back_for != 0 {
            self.link_handle_recoil_and_timer(false);
        } else {
            self.game.hero_mut().direction = 0;
            self.link_handle_velocity();
            self.link_handle_cardinal_collision();
            self.game.hero_mut().action = PlayerState::SpinAttacking as u8;
            self.game.hero_mut().bumps = 0;
            self.handle_indoor_camera_and_doors();
        }
        let delay = self.game.hero().swing_delay.wrapping_sub(1);
        self.game.hero_mut().swing_delay = delay;
        if (delay as i8) >= 0 {
            return;
        }
        let step = at::count(&mut self.game.hero_mut().spell_step);
        if step == 2 {
            self.runtime.ancilla_sfx3_near(self.game, 35);
        }
        if step == 12 {
            self.game.hero_mut().keeps_facing &= !1;
            let hero = self.game.hero_mut();
            hero.swing_delay = 0;
            hero.sword_step = 0;
            let hero = self.game.hero_mut();
            hero.spell_frame = 0;
            hero.spell_step = 0;
            if self.game.hero().action != PlayerState::SpinAttackMotion as u8 {
                self.game.hero_mut().tool_buttons = 0;
            }
            self.game.hero_mut().action = PlayerState::Ground as u8;
        } else {
            let index = usize::from(step.wrapping_add(self.game.hero().spin_pose));
            self.game.hero_mut().spell_frame = LINK_SPIN_GRAPHICS_BY_DIR[index];
            self.game.hero_mut().swing_delay = LINK_SPIN_DELAYS[usize::from(step)];
            self.tile_detect_main_handler(8);
        }
    }

    pub fn player_sword_spin_attack_jerks_hold_down(&mut self) {
        if (self.game.hero().pushes & 0x80 != 0 || self.game.hero().pushes & 9 == 0)
            && self.game.hero().recoils_from_hit == 0
        {
            self.game.hero_mut().sword_step = 9;
            self.game.hero_mut().keeps_facing |= 1;
            self.game.hero_mut().swing_delay = 0;
            if !matches!(self.game.hero().gait, 4 | 16) {
                self.game.hero_mut().gait = 12;
                if self.game.pack().sword.wrapping_add(1) & !1 == 0 {
                    return;
                }
                if (0..5)
                    .rev()
                    .any(|i| matches!(self.game.ancilla(i).kind(), 0x30 | 0x31))
                {
                    return;
                }
                if self.game.hero().spin_step >= 6 && self.game.scene().frame & 3 == 0 {
                    self.runtime.ancilla_spawn_sword_charge_sparkle(self.game)
                }
                if self.game.hero().spin_step < 64
                    && at::count(&mut self.game.hero_mut().spin_step) == 48
                {
                    self.runtime.ancilla_sfx2_near(self.game, 55);
                    self.runtime
                        .ancilla_add_charged_spin_attack_sparkle(self.game)
                }
            } else {
                self.runtime.calculate_sword_hit_box(self.game)
            }
            return;
        } else if self.game.hero().recoils_from_hit == 1 {
            self.link_reset_sword_and_item_usage();
            return;
        }
        if self.game.hero().sword_step == 9 {
            self.game.hero_mut().sword_step = 10;
            self.game.hero_mut().swing_delay = SPIN_ATTACK_DELAYS[10]
        }
        let delay = self.game.hero().swing_delay.wrapping_sub(1);
        self.game.hero_mut().swing_delay = delay;
        if (delay as i8) < 0 {
            let mut frame = self.game.hero().sword_step.wrapping_add(1);
            if frame == 13 {
                if self.game.pack().sword.wrapping_add(1) & !1 != 0
                    && self.game.hero().pushes & 9 != 0
                {
                    self.runtime.ancilla_add_wall_tap_spark(self.game, 27, 1);
                    let sound = if self.game.hero().pushes & 8 != 0 {
                        6
                    } else {
                        5
                    };
                    self.runtime.ancilla_sfx2_near(self.game, sound);
                    self.tile_detect_main_handler(1)
                }
                frame = 10
            }
            self.game.hero_mut().sword_step = frame;
            self.game.hero_mut().swing_delay = SPIN_ATTACK_DELAYS[usize::from(frame)]
        }
        self.runtime.calculate_sword_hit_box(self.game)
    }

    pub(super) fn link_reset_sword_and_item_usage(&mut self) {
        self.game.hero_mut().gait = 0;
        self.game.hero_mut().pushes &= !9;
        self.game.hero_mut().swing_delay = 0;
        self.game.hero_mut().sword_step = 0;
        self.game.hero_mut().tool_buttons &= !0x81;
        self.game.hero_mut().keeps_facing = self.game.hero().keeps_facing & !1
    }
}
