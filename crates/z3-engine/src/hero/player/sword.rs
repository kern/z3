//! The sword: swinging, spinning and poking.

use super::*;

/// The button was let go, so that it can be pressed again.
const SWINGS_ON: u8 = 1;
/// Steps of a swing: when a second press begins another, and when it cuts.
const SWINGS_AGAIN: u8 = 4;
const CUTS: u8 = 5;
/// Taps at a wall: from the first to the one that sounds.
const TAPS: u8 = 10;
const TAP_SOUNDS: u8 = 13;
/// Turns after which the sword sparkles, is charged, and is as charged as it gets.
const SPARKLES: u8 = 6;
const CHARGED: u8 = 48;
const CHARGED_FULLY: u8 = 64;

/// The swords that are none: without one, and with one that is at the smith's.
const fn is_sword(sword: u8) -> bool {
    !matches!(sword, 0 | u8::MAX)
}

impl<R: PlayerRuntime> Player<'_, '_, R> {
    pub fn handle_sword_sfx_and_beam(&mut self) {
        /// Half a heart less than all lets the sword shoot.
        const MISSING: i64 = 4;
        self.game.hero_mut().direction &= !way::ALL;
        self.game.hero_mut().sword_step = 0;
        self.game.hero_mut().spin_step = 0;
        let sword = self.game.pack().sword;
        let healthy_from = self.game.amount(Amount::MaxHealth) - MISSING;
        // Without any health the original's threshold wraps around.
        if healthy_from >= 0
            && healthy_from < self.game.amount(Amount::Health)
            && is_sword(sword)
            && sword >= 2
            && !(0..effect::COUNT)
                .rev()
                .any(|i| self.game.ancilla(i).kind() == effect::CANE_SPARKS)
        {
            self.runtime.add_sword_beam(self.game, 0);
        }
        let index = sword.wrapping_sub(1);
        if is_sword(sword) {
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
        if self.game.hero().sword_step < HELD_OUT {
            if self.game.hero().is_running == 0 {
                self.link_check_for_sword_swing();
            }
        } else {
            self.handle_sword_controls();
        }
    }

    pub fn link_check_for_sword_swing(&mut self) {
        /// Nobody sets this bit.
        const BUSY: u8 = 0x10;
        if self.game.hero().act_buttons & BUSY != 0 {
            return;
        }
        if self.game.hero().tool_buttons & button::SWORD == 0 {
            if self.game.buttons().pressed & button::SWORD == 0 {
                return;
            }
            let doorway = self.game.hero().in_doorway;
            if doorway != 0 {
                self.runtime
                    .tile_detect_sword_swing_deep_in_door(self.game, doorway);
                if points::second(self.game.work().walls) & points::PAIR == points::PAIR {
                    return;
                }
            }
            self.game.hero_mut().tool_buttons |= button::SWORD;
            self.handle_sword_sfx_and_beam();
            self.game.hero_mut().keeps_facing |= 1;
            self.game.hero_mut().pose_step = 0;
        }
        if self.game.buttons().held & button::SWORD == 0 {
            self.game.hero_mut().tool_buttons |= SWINGS_ON;
        }
        self.halt_link_when_using_items();
        self.game.hero_mut().direction &= !way::ALL;
        let delay = self.game.hero().swing_delay.wrapping_sub(1);
        self.game.hero_mut().swing_delay = delay;
        if (delay as i8) < 0 {
            let frame = at::count(&mut self.game.hero_mut().sword_step);
            if frame >= HELD_OUT {
                self.handle_sword_controls();
                return;
            }
            self.game.hero_mut().swing_delay = SPIN_ATTACK_DELAYS[usize::from(frame)];
            if frame == CUTS {
                let sword = self.game.pack().sword;
                if is_sword(sword) && sword != 1 {
                    self.runtime.ancilla_add_sword_swing_sparkle(
                        self.game,
                        effect::SWING_SPARKLE,
                        effect::ANY,
                    );
                }
                if is_sword(sword) {
                    self.tile_detect_main_handler(if sword == 1 {
                        looks::TOOL
                    } else {
                        looks::SWORD
                    });
                }
            } else if frame >= SWINGS_AGAIN
                && self.game.hero().tool_buttons & SWINGS_ON != 0
                && self.game.buttons().held & button::SWORD != 0
            {
                self.game.hero_mut().tool_buttons &= !SWINGS_ON;
                self.handle_sword_sfx_and_beam();
                return;
            }
        }
        self.runtime.calculate_sword_hit_box(self.game);
    }

    pub fn handle_sword_controls(&mut self) {
        if self.game.buttons().held & button::SWORD != 0 {
            self.player_sword_spin_attack_jerks_hold_down();
        } else if self.game.hero().spin_step < CHARGED {
            self.link_reset_sword_and_item_usage();
        } else {
            self.link_reset_sword_and_item_usage();
            self.game.hero_mut().spin_step = 0;
            self.link_activate_spin_attack();
        }
    }

    pub fn link_activate_spin_attack(&mut self) {
        self.runtime
            .ancilla_add_spin_attack_init_spark(self.game, effect::SPIN_SPARKS, 0);
        self.link_animate_victory_spin();
    }

    pub fn link_animate_victory_spin(&mut self) {
        const PICTURES: u8 = LINK_SPIN_DELAYS.len() as u8;
        const TURNS: u8 = 3;
        /// The sword is out, in no step of a swing.
        const SPINS: u8 = 0x90;
        self.game.hero_mut().action = doing::SPINS;
        let offset = (self.game.hero().facing >> 1).wrapping_mul(PICTURES);
        self.game.hero_mut().spin_pose = offset;
        self.game.hero_mut().swing_delay = TURNS;
        self.game.hero_mut().spell_frame = LINK_SPIN_GRAPHICS_BY_DIR[usize::from(offset)];
        self.game.hero_mut().spell_step = 0;
        self.game.hero_mut().sword_step = SPINS;
        self.game.hero_mut().keeps_facing |= 1;
        self.game.hero_mut().tool_buttons = button::SWORD;
        self.link_state_spin_attack();
    }

    pub fn link_state_spin_attack(&mut self) {
        self.cache_camera_properties_if_outdoors();
        if self.game.hero().recoil != 0 {
            for i in (0..effect::COUNT).rev() {
                if matches!(
                    self.game.ancilla(i).kind(),
                    effect::SPIN_SPARKS | effect::SPIN_SPARKS_TOO
                ) {
                    self.game.set_ancilla_kind(i, 0);
                }
            }
            self.game.hero_mut().set_z_high(0);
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
        if self.game.hero().knocked_back_for != 0 {
            self.link_handle_recoil_and_timer(false);
        } else {
            self.game.hero_mut().direction = 0;
            self.link_handle_velocity();
            self.link_handle_cardinal_collision();
            self.game.hero_mut().action = doing::SPINS;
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
            self.runtime.ancilla_sfx3_near(self.game, noise::SWIRLS);
        }
        if usize::from(step) == LINK_SPIN_DELAYS.len() {
            self.game.hero_mut().keeps_facing &= !1;
            let hero = self.game.hero_mut();
            hero.swing_delay = 0;
            hero.sword_step = 0;
            let hero = self.game.hero_mut();
            hero.spell_frame = 0;
            hero.spell_step = 0;
            if self.game.hero().action != doing::SPINS_FOR_JOY {
                self.game.hero_mut().tool_buttons = 0;
            }
            self.game.hero_mut().action = doing::STANDS;
        } else {
            let index = usize::from(step.wrapping_add(self.game.hero().spin_pose));
            self.game.hero_mut().spell_frame = LINK_SPIN_GRAPHICS_BY_DIR[index];
            self.game.hero_mut().swing_delay = LINK_SPIN_DELAYS[usize::from(step)];
            self.tile_detect_main_handler(looks::SPINS);
        }
    }

    pub fn player_sword_spin_attack_jerks_hold_down(&mut self) {
        const SPARKLES_EVERY: u8 = 4;
        if (self.game.hero().pushes & push::BLOCK != 0
            || self.game.hero().pushes & push::WALLS == 0)
            && self.game.hero().recoils_from_hit == 0
        {
            self.game.hero_mut().sword_step = HELD_OUT;
            self.game.hero_mut().keeps_facing |= 1;
            self.game.hero_mut().swing_delay = 0;
            if !matches!(self.game.hero().gait, gait::AT_PIT | gait::RUNS) {
                self.game.hero_mut().gait = gait::SLOWED;
                if !is_sword(self.game.pack().sword) {
                    return;
                }
                if (0..5).rev().any(|i| {
                    matches!(
                        self.game.ancilla(i).kind(),
                        effect::CANE_WAKES | effect::CANE_SPARKS
                    )
                }) {
                    return;
                }
                if self.game.hero().spin_step >= SPARKLES
                    && self.game.scene().frame.is_multiple_of(SPARKLES_EVERY)
                {
                    self.runtime.ancilla_spawn_sword_charge_sparkle(self.game)
                }
                if self.game.hero().spin_step < CHARGED_FULLY
                    && at::count(&mut self.game.hero_mut().spin_step) == CHARGED
                {
                    self.runtime.ancilla_sfx2_near(self.game, act::CHARGED);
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
        if self.game.hero().sword_step == HELD_OUT {
            self.game.hero_mut().sword_step = TAPS;
            self.game.hero_mut().swing_delay = SPIN_ATTACK_DELAYS[usize::from(TAPS)]
        }
        let delay = self.game.hero().swing_delay.wrapping_sub(1);
        self.game.hero_mut().swing_delay = delay;
        if (delay as i8) < 0 {
            let mut frame = self.game.hero().sword_step.wrapping_add(1);
            if frame == TAP_SOUNDS {
                if is_sword(self.game.pack().sword) && self.game.hero().pushes & push::WALLS != 0 {
                    self.runtime
                        .ancilla_add_wall_tap_spark(self.game, effect::WALL_SPARK, 1);
                    let sound = if self.game.hero().pushes & push::HOLLOW != 0 {
                        act::TAPS_HOLLOW
                    } else {
                        act::TAPS
                    };
                    self.runtime.ancilla_sfx2_near(self.game, sound);
                    self.tile_detect_main_handler(looks::TOOL)
                }
                frame = TAPS
            }
            self.game.hero_mut().sword_step = frame;
            self.game.hero_mut().swing_delay = SPIN_ATTACK_DELAYS[usize::from(frame)]
        }
        self.runtime.calculate_sword_hit_box(self.game)
    }

    pub(super) fn link_reset_sword_and_item_usage(&mut self) {
        self.game.hero_mut().gait = 0;
        self.game.hero_mut().pushes &= !push::WALLS;
        self.game.hero_mut().swing_delay = 0;
        self.game.hero_mut().sword_step = 0;
        self.game.hero_mut().tool_buttons &= !(button::SWORD | SWINGS_ON);
        self.game.hero_mut().keeps_facing = self.game.hero().keeps_facing & !1
    }
}
