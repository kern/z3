//! The three great spells, and the tablets that teach them.

use super::*;

/// Turns that the tablets take.
const ETHER_TURNS: u16 = 192;
const BOMBOS_TURNS: u16 = 224;
/// Steps of raising the sword after which it swirls.
const SWIRLS: u8 = 4;
/// Speed up of the leap that shakes the earth.
const LEAP: u8 = 40;
/// The turn, of those left, in which a tablet's spell is shown.
const SHOWS_SPELL: u16 = 160;

impl<R: PlayerRuntime> Player<'_, '_, R> {
    pub(super) fn begin_medallion_cast(&mut self) -> bool {
        if self.game.hero().in_doorway != 0
            || self.game.menu().is_blocked != 0
            || self.game.room().progress & RULER_GONE != 0
            || matches!(self.game.pack().sword, 0 | u8::MAX)
            || (self.game.companion().was_left != 0
                && self.game.quest().bomb_follower(self.game.companion().kind))
        {
            self.runtime.ancilla_sfx2_near(self.game, act::REFUSED);
            return false;
        }
        if self.game.ancilla(0).kind() | self.game.ancilla(1).kind() | self.game.ancilla(2).kind()
            != 0
        {
            return false;
        }
        self.link_check_magic_cost(magic::SPELL)
    }

    pub fn link_item_ether(&mut self) {
        if !self.check_y_button_press() {
            return;
        }
        self.game.hero_mut().tool_buttons &= !button::TOOL;
        if !self.begin_medallion_cast() {
            return;
        }
        self.game.hero_mut().action = doing::CASTS_ETHER;
        self.game.hero_mut().keeps_facing |= 1;
        self.game.hero_mut().swing_delay = ETHER_ANIM_DELAYS[0];
        self.game.hero_mut().spell_frame = 0;
        self.game.hero_mut().spell_step = 0;
        self.game.hero_mut().medallion_runs = 0;
        self.runtime.ancilla_sfx3_near(self.game, noise::SWIRLS)
    }

    pub fn link_state_using_ether(&mut self) {
        /// The thunder, the spell, and the end, from which the last two pictures go on.
        const THUNDER: u8 = 9;
        const CASTS: u8 = 10;
        const END: u8 = 12;
        at::count(&mut self.game.cast_mut().are_paused);
        let delay = self.game.hero().swing_delay.wrapping_sub(1);
        self.game.hero_mut().swing_delay = delay;
        if (delay as i8) >= 0 {
            return;
        }
        let mut step = at::count(&mut self.game.hero_mut().spell_step);
        match step {
            SWIRLS => self.runtime.ancilla_sfx3_near(self.game, noise::SWIRLS),
            THUNDER => {
                self.runtime.ancilla_sfx2_near(self.game, act::SPELL);
            }
            END => {
                step = CASTS;
                self.game.hero_mut().spell_step = step
            }
            _ => {}
        }
        let delays = if self.runtime.enhanced_features0() & FEATURE_DIM_FLASHES != 0 {
            &ETHER_ANIM_DELAYS_NO_FLASH
        } else {
            &ETHER_ANIM_DELAYS
        };
        self.game.hero_mut().swing_delay = delays[usize::from(step)];
        self.game.hero_mut().spell_frame = ETHER_ANIM_STATES[usize::from(step)];
        if self.game.hero().medallion_runs == 0 && step == CASTS {
            self.game.hero_mut().medallion_runs = 1;
            self.runtime
                .ancilla_add_ether_spell(self.game, effect::ETHER, 0);
            self.game.hero_mut().recoil = 0;
            self.game.hero_mut().knocked_back_for = 0
        }
    }

    pub fn link_item_bombos(&mut self) {
        if !self.check_y_button_press() {
            return;
        }
        self.game.hero_mut().tool_buttons &= !button::TOOL;
        if !self.begin_medallion_cast() {
            return;
        }
        self.game.hero_mut().action = doing::CASTS_BOMBOS;
        self.game.hero_mut().keeps_facing |= 1;
        self.game.hero_mut().swing_delay = BOMBOS_ANIM_DELAYS[0];
        self.game.hero_mut().spell_frame = BOMBOS_ANIM_STATES[0];
        self.game.hero_mut().spell_step = 0;
        self.game.hero_mut().medallion_runs = 0;
        self.runtime.ancilla_sfx3_near(self.game, noise::SWIRLS)
    }

    pub fn link_state_using_bombos(&mut self) {
        const THUNDER: u8 = 10;
        /// The spell, which is the last picture too.
        const CASTS: u8 = 19;
        const END: u8 = CASTS + 1;
        at::count(&mut self.game.cast_mut().are_paused);
        let delay = self.game.hero().swing_delay.wrapping_sub(1);
        self.game.hero_mut().swing_delay = delay;
        if (delay as i8) >= 0 {
            return;
        }
        let mut step = at::count(&mut self.game.hero_mut().spell_step);
        match step {
            SWIRLS => self.runtime.ancilla_sfx3_near(self.game, noise::SWIRLS),
            THUNDER => {
                self.runtime.ancilla_sfx2_near(self.game, act::SPELL);
            }
            END => {
                step = CASTS;
                self.game.hero_mut().spell_step = step
            }
            _ => {}
        }
        self.game.hero_mut().swing_delay = BOMBOS_ANIM_DELAYS[usize::from(step)];
        self.game.hero_mut().spell_frame = BOMBOS_ANIM_STATES[usize::from(step)];
        if self.game.hero().medallion_runs == 0 && step == CASTS {
            self.game.hero_mut().medallion_runs = 1;
            self.runtime
                .ancilla_add_bombos_spell(self.game, effect::BOMBOS, 0);
            self.game.hero_mut().recoil = 0;
            self.game.hero_mut().knocked_back_for = 0
        }
    }

    pub fn link_item_quake(&mut self) {
        if !self.check_y_button_press() {
            return;
        }
        self.game.hero_mut().tool_buttons &= !button::TOOL;
        if !self.begin_medallion_cast() {
            return;
        }
        self.game.hero_mut().action = doing::CASTS_QUAKE;
        self.game.hero_mut().keeps_facing |= 1;
        self.game.hero_mut().swing_delay = QUAKE_ANIM_DELAYS[0];
        self.game.hero_mut().spell_frame = QUAKE_ANIM_STATES[0];
        self.game.hero_mut().spell_step = 0;
        self.game.hero_mut().medallion_runs = 0;
        self.game.hero_mut().jump_speed_z = LEAP;
        self.game.hero_mut().jump_speed_z_first = LEAP;
        self.game.hero_mut().set_jump_z_low(0);
        self.runtime.ancilla_sfx3_near(self.game, noise::SWIRLS)
    }

    pub fn link_state_using_quake(&mut self) {
        const LEAPS: u8 = 10;
        /// The landing casts the spell, and is the last picture too.
        const CASTS: u8 = 11;
        const END: u8 = CASTS + 1;
        /// Pictures of the leap.
        const RISES: u8 = 20;
        const SINKS: u8 = 21;
        at::count(&mut self.game.cast_mut().are_paused);
        self.game.hero_mut().speed_x = 0;
        self.game.hero_mut().speed_y = 0;
        let mut step = self.game.hero().spell_step;
        if step == LEAPS {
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
                    SINKS
                } else {
                    RISES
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
            SWIRLS => self.runtime.ancilla_sfx3_near(self.game, noise::SWIRLS),
            LEAPS => {
                self.runtime.ancilla_sfx2_near(self.game, act::SPELL);
            }
            CASTS => {
                self.runtime.ancilla_sfx2_near(self.game, act::EARTH_SHAKES);
            }
            END => {
                step = CASTS;
                self.game.hero_mut().spell_step = step
            }
            _ => {}
        }
        self.game.hero_mut().swing_delay = QUAKE_ANIM_DELAYS[usize::from(step)];
        self.game.hero_mut().spell_frame = QUAKE_ANIM_STATES[usize::from(step)];
        if self.game.hero().medallion_runs == 0 && step == CASTS {
            self.game.hero_mut().medallion_runs = 1;
            self.runtime
                .ancilla_add_quake_spell(self.game, effect::QUAKE, 0);
            self.game.hero_mut().recoil = 0;
            self.game.hero_mut().knocked_back_for = 0
        }
    }

    pub fn ether_tablet_start_cutscene(&mut self) {
        self.game.hero_mut().set_medal_timer(ETHER_TURNS);
        self.game.hero_mut().action = doing::LEARNS_ETHER;
        self.game.hero_mut().untouchable = 1;
        self.game.menu_mut().is_blocked = 1
    }

    pub fn link_state_receiving_ether(&mut self) {
        /// The middle of what the spell is shown over.
        const X: u16 = 0x6b0;
        const Y: u16 = 0x37;
        /// The medal.
        const MEDAL: u8 = 0;
        self.game.hero_mut().recoil = 0;
        self.game.hero_mut().knocked_back_for = 0;
        self.game.hero_mut().damage = 0;
        let timer = self.game.hero().medal_timer().wrapping_sub(1);
        self.game.hero_mut().set_medal_timer(timer);
        if (timer as i16) < 0 {
            self.game.hero_mut().sword_step = 0;
            self.game.hero_mut().swing_delay = 0
        } else if timer == ETHER_TURNS - 1 {
            self.game.hero_mut().holds_sword_up = 1
        } else if timer == SHOWS_SPELL {
            let x = self.game.hero().x;
            let y = self.game.hero().y;
            self.game.hero_mut().x = X;
            self.game.hero_mut().y = Y;
            self.runtime
                .ancilla_add_ether_spell(self.game, effect::ETHER, 0);
            self.game.hero_mut().x = x;
            self.game.hero_mut().y = y
        } else if timer == 0 {
            self.runtime
                .ancilla_add_falling_prize(self.game, effect::PRIZE, MEDAL, effect::ANY);
            self.game.hero_mut().is_held = 1;
            self.game.menu_mut().is_blocked = 0
        }
    }

    pub fn bombos_tablet_start_cutscene(&mut self) {
        self.game.hero_mut().set_medal_timer(BOMBOS_TURNS);
        self.game.hero_mut().action = doing::LEARNS_BOMBOS;
        self.game.hero_mut().untouchable = 1;
        self.game.hero_mut().casts_spell = 1
    }

    pub fn link_state_receiving_bombos(&mut self) {
        /// The middle of what the spell is shown over.
        const X: u16 = 0x378;
        const Y: u16 = 0xeb0;
        const MEDAL: u8 = 5;
        self.game.hero_mut().recoil = 0;
        self.game.hero_mut().knocked_back_for = 0;
        self.game.hero_mut().damage = 0;
        let timer = self.game.hero().medal_timer().wrapping_sub(1);
        self.game.hero_mut().set_medal_timer(timer);
        if (timer as i16) < 0 {
            self.game.hero_mut().sword_step = 0;
            self.game.hero_mut().swing_delay = 0
        } else if timer == BOMBOS_TURNS - 1 {
            self.game.hero_mut().holds_sword_up = 1
        } else if timer == SHOWS_SPELL {
            let x = self.game.hero().x;
            let y = self.game.hero().y;
            self.game.hero_mut().x = X;
            self.game.hero_mut().y = Y;
            self.runtime
                .ancilla_add_bombos_spell(self.game, effect::BOMBOS, 0);
            self.game.hero_mut().x = x;
            self.game.hero_mut().y = y
        } else if timer == 0 {
            self.runtime
                .ancilla_add_falling_prize(self.game, effect::PRIZE, MEDAL, effect::ANY);
            self.game.hero_mut().is_held = 1
        }
    }
}
