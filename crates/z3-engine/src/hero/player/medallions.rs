//! The three great spells, and the tablets that teach them.

use super::*;

impl<R: PlayerRuntime> Player<'_, '_, R> {
    pub(super) fn begin_medallion_cast(&mut self) -> bool {
        if self.game.hero().in_doorway != 0
            || self.game.menu().is_blocked != 0
            || self.game.room().progress & 0x8000 != 0
            || self.game.pack().sword.wrapping_add(1) & !1 == 0
            || (self.game.companion().was_left != 0
                && self.game.quest().bomb_follower(self.game.companion().kind))
        {
            self.runtime.ancilla_sfx2_near(self.game, 60);
            return false;
        }
        if self.game.ancilla(0).kind() | self.game.ancilla(1).kind() | self.game.ancilla(2).kind()
            != 0
        {
            return false;
        }
        self.link_check_magic_cost(1)
    }

    pub fn link_item_ether(&mut self) {
        if !self.check_y_button_press() {
            return;
        }
        self.game.hero_mut().tool_buttons &= !0x40;
        if !self.begin_medallion_cast() {
            return;
        }
        self.game.hero_mut().action = PlayerState::Ether as u8;
        self.game.hero_mut().keeps_facing |= 1;
        self.game.hero_mut().swing_delay = ETHER_ANIM_DELAYS[0];
        self.game.hero_mut().spell_frame = 0;
        self.game.hero_mut().spell_step = 0;
        self.game.hero_mut().medallion_runs = 0;
        self.runtime.ancilla_sfx3_near(self.game, 35)
    }

    pub fn link_state_using_ether(&mut self) {
        at::count(&mut self.game.cast_mut().are_paused);
        let delay = self.game.hero().swing_delay.wrapping_sub(1);
        self.game.hero_mut().swing_delay = delay;
        if (delay as i8) >= 0 {
            return;
        }
        let mut step = at::count(&mut self.game.hero_mut().spell_step);
        match step {
            4 => self.runtime.ancilla_sfx3_near(self.game, 35),
            9 => {
                self.runtime.ancilla_sfx2_near(self.game, 44);
            }
            12 => {
                step = 10;
                self.game.hero_mut().spell_step = step
            }
            _ => {}
        }
        let delays = if self.runtime.enhanced_features0() & 65536 != 0 {
            &ETHER_ANIM_DELAYS_NO_FLASH
        } else {
            &ETHER_ANIM_DELAYS
        };
        self.game.hero_mut().swing_delay = delays[usize::from(step)];
        self.game.hero_mut().spell_frame = ETHER_ANIM_STATES[usize::from(step)];
        if self.game.hero().medallion_runs == 0 && step == 10 {
            self.game.hero_mut().medallion_runs = 1;
            self.runtime.ancilla_add_ether_spell(self.game, 24, 0);
            self.game.hero_mut().recoil = 0;
            self.game.hero_mut().knocked_back_for = 0
        }
    }

    pub fn link_item_bombos(&mut self) {
        if !self.check_y_button_press() {
            return;
        }
        self.game.hero_mut().tool_buttons &= !0x40;
        if !self.begin_medallion_cast() {
            return;
        }
        self.game.hero_mut().action = PlayerState::Bombos as u8;
        self.game.hero_mut().keeps_facing |= 1;
        self.game.hero_mut().swing_delay = BOMBOS_ANIM_DELAYS[0];
        self.game.hero_mut().spell_frame = BOMBOS_ANIM_STATES[0];
        self.game.hero_mut().spell_step = 0;
        self.game.hero_mut().medallion_runs = 0;
        self.runtime.ancilla_sfx3_near(self.game, 35)
    }

    pub fn link_state_using_bombos(&mut self) {
        at::count(&mut self.game.cast_mut().are_paused);
        let delay = self.game.hero().swing_delay.wrapping_sub(1);
        self.game.hero_mut().swing_delay = delay;
        if (delay as i8) >= 0 {
            return;
        }
        let mut step = at::count(&mut self.game.hero_mut().spell_step);
        match step {
            4 => self.runtime.ancilla_sfx3_near(self.game, 35),
            10 => {
                self.runtime.ancilla_sfx2_near(self.game, 44);
            }
            20 => {
                step = 19;
                self.game.hero_mut().spell_step = step
            }
            _ => {}
        }
        self.game.hero_mut().swing_delay = BOMBOS_ANIM_DELAYS[usize::from(step)];
        self.game.hero_mut().spell_frame = BOMBOS_ANIM_STATES[usize::from(step)];
        if self.game.hero().medallion_runs == 0 && step == 19 {
            self.game.hero_mut().medallion_runs = 1;
            self.runtime.ancilla_add_bombos_spell(self.game, 25, 0);
            self.game.hero_mut().recoil = 0;
            self.game.hero_mut().knocked_back_for = 0
        }
    }

    pub fn link_item_quake(&mut self) {
        if !self.check_y_button_press() {
            return;
        }
        self.game.hero_mut().tool_buttons &= !0x40;
        if !self.begin_medallion_cast() {
            return;
        }
        self.game.hero_mut().action = PlayerState::Quake as u8;
        self.game.hero_mut().keeps_facing |= 1;
        self.game.hero_mut().swing_delay = QUAKE_ANIM_DELAYS[0];
        self.game.hero_mut().spell_frame = QUAKE_ANIM_STATES[0];
        self.game.hero_mut().spell_step = 0;
        self.game.hero_mut().medallion_runs = 0;
        self.game.hero_mut().jump_speed_z = 40;
        self.game.hero_mut().jump_speed_z_first = 40;
        self.game.hero_mut().set_jump_z_low(0);
        self.runtime.ancilla_sfx3_near(self.game, 35)
    }

    pub fn link_state_using_quake(&mut self) {
        at::count(&mut self.game.cast_mut().are_paused);
        self.game.hero_mut().speed_x = 0;
        self.game.hero_mut().speed_y = 0;
        let mut step = self.game.hero().spell_step;
        if step == 10 {
            self.game.hero_mut().speed_z = self.game.hero().jump_speed_z.cast_signed();
            self.game.hero_mut().recoil_speed_z = self.game.hero().jump_speed_z_first;
            let height = self.game.hero().jump_z_low();
            self.game.hero_mut().set_z_low(height);
            self.game.hero_mut().recoil = 2;
            self.player_change_z(2);
            self.link_move_position();
            self.game.hero_mut().jump_speed_z = self.game.hero().speed_z.cast_unsigned();
            self.game.hero_mut().jump_speed_z_first = self.game.hero().recoil_speed_z;
            let height = self.game.hero().z_low();
            self.game.hero_mut().set_jump_z_low(height);
            if (self.game.hero().z_low() as i8) >= 0 {
                self.game.hero_mut().spell_frame = if (self.game.hero().speed_z) < 0 {
                    21
                } else {
                    20
                };
                return;
            }
        } else {
            let delay = self.game.hero().swing_delay.wrapping_sub(1);
            self.game.hero_mut().swing_delay = delay;
            if (delay as i8) >= 0 {
                return;
            }
        }
        step = at::count(&mut self.game.hero_mut().spell_step);
        match step {
            4 => self.runtime.ancilla_sfx3_near(self.game, 35),
            10 => {
                self.runtime.ancilla_sfx2_near(self.game, 44);
            }
            11 => {
                self.runtime.ancilla_sfx2_near(self.game, 12);
            }
            12 => {
                step = 11;
                self.game.hero_mut().spell_step = step
            }
            _ => {}
        }
        self.game.hero_mut().swing_delay = QUAKE_ANIM_DELAYS[usize::from(step)];
        self.game.hero_mut().spell_frame = QUAKE_ANIM_STATES[usize::from(step)];
        if self.game.hero().medallion_runs == 0 && step == 11 {
            self.game.hero_mut().medallion_runs = 1;
            self.runtime.ancilla_add_quake_spell(self.game, 28, 0);
            self.game.hero_mut().recoil = 0;
            self.game.hero_mut().knocked_back_for = 0
        }
    }

    pub fn ether_tablet_start_cutscene(&mut self) {
        self.game.hero_mut().sword_step = 0xc0;
        self.game.hero_mut().swing_delay = 0;
        self.game.hero_mut().action = PlayerState::ReceivingEther as u8;
        self.game.hero_mut().untouchable = 1;
        self.game.menu_mut().is_blocked = 1
    }

    pub fn link_state_receiving_ether(&mut self) {
        self.game.hero_mut().recoil = 0;
        self.game.hero_mut().knocked_back_for = 0;
        self.game.hero_mut().damage = 0;
        let timer = self.game.hero().medal_timer().wrapping_sub(1);
        self.game.hero_mut().set_medal_timer(timer);
        if (timer as i16) < 0 {
            self.game.hero_mut().sword_step = 0;
            self.game.hero_mut().swing_delay = 0
        } else if timer == 0xbf {
            self.game.hero_mut().holds_sword_up = 1
        } else if timer == 160 {
            let x = self.game.hero().x;
            let y = self.game.hero().y;
            self.game.hero_mut().x = 0x6b0;
            self.game.hero_mut().y = 0x37;
            self.runtime.ancilla_add_ether_spell(self.game, 0x18, 0);
            self.game.hero_mut().x = x;
            self.game.hero_mut().y = y
        } else if timer == 0 {
            self.runtime
                .ancilla_add_falling_prize(self.game, 0x29, 0, 4);
            self.game.hero_mut().is_held = 1;
            self.game.menu_mut().is_blocked = 0
        }
    }

    pub fn bombos_tablet_start_cutscene(&mut self) {
        self.game.hero_mut().sword_step = 0xe0;
        self.game.hero_mut().swing_delay = 0;
        self.game.hero_mut().action = PlayerState::ReceivingBombos as u8;
        self.game.hero_mut().untouchable = 1;
        self.game.hero_mut().casts_spell = 1
    }

    pub fn link_state_receiving_bombos(&mut self) {
        self.game.hero_mut().recoil = 0;
        self.game.hero_mut().knocked_back_for = 0;
        self.game.hero_mut().damage = 0;
        let timer = self.game.hero().medal_timer().wrapping_sub(1);
        self.game.hero_mut().set_medal_timer(timer);
        if (timer as i16) < 0 {
            self.game.hero_mut().sword_step = 0;
            self.game.hero_mut().swing_delay = 0
        } else if timer == 223 {
            self.game.hero_mut().holds_sword_up = 1
        } else if timer == 160 {
            let x = self.game.hero().x;
            let y = self.game.hero().y;
            self.game.hero_mut().x = 0x378;
            self.game.hero_mut().y = 0xeb0;
            self.runtime.ancilla_add_bombos_spell(self.game, 0x19, 0);
            self.game.hero_mut().x = x;
            self.game.hero_mut().y = y
        } else if timer == 0 {
            self.runtime
                .ancilla_add_falling_prize(self.game, 0x29, 5, 4);
            self.game.hero_mut().is_held = 1
        }
    }
}
