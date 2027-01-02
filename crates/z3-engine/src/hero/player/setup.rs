//! How the hero starts out.

use super::*;

impl<R: PlayerRuntime> Player<'_, '_, R> {
    pub fn reset_some_things_after_death(&mut self, speed: u8) {
        let hero = self.game.hero_mut();
        hero.speed_y = 0;
        hero.speed_x = 0;
        hero.speed_z = 0;
        hero.set_z_low(0);
        let hero = self.game.hero_mut();
        hero.in_deep_water = 0;
        hero.on_conveyor_belt = 0;
        hero.is_held = 0;
        hero.damage = 0;
        hero.blinks_for = 0;
        hero.action = doing::STANDS;
        hero.hidden = 0;
        let hero = self.game.hero_mut();
        hero.move_checks = 0;
        hero.wades_in = 0;
        hero.travels_by_map = 0;
        hero.gait = speed;
        self.game.look_mut().is_swapped = 0;
        self.game.ground_mut().nearby = 0;
        self.runtime
            .ancilla_terminate_select_interactives(self.game, 0);
        self.link_reset_properties_a()
    }

    pub fn link_initialize(&mut self) {
        self.game.hero_mut().facing = 2;
        let hero = self.game.hero_mut();
        hero.last_direction = 0;
        hero.item_in_hand = 0;
        hero.item_pose = 0;
        hero.item_step = 0;
        hero.item_picture = 0;
        hero.is_transforming = 0;
        hero.act_buttons = 0;
        hero.carries = 0;
        hero.lift_state = 0;
        hero.grabs_wall = 0;
        let hero = self.game.hero_mut();
        hero.tool_mark = 0;
        hero.rod_is_out = 0;
        self.game.set_u8(at::SOME_ANIMATION_TIMER_STEPS, 0);
        self.game.hero_mut().tool_buttons &= !button::TOOL;
        self.link_reset_swimming_state();
        self.game.hero_mut().keeps_facing &= !1;
        self.game.hero_mut().set_z_high(0);
        let hero = self.game.hero_mut();
        hero.recoil = 0;
        hero.knocked_back_for = 0;
        hero.blinks_for = 0;
        hero.electrocuted = 0;
        hero.receive_pose = 0;
        hero.wears_cape = 0;
        self.link_force_unequip_cape_quietly();
        self.link_reset_sword_and_item_usage();
        self.game.hero_mut().untouchable = 0;
        self.game.hero_mut().action_step = 0;
        self.game.hero_mut().direction &= !way::ALL;
        self.game.hero_mut().on_platform = 0;
        self.game.hero_mut().spin_step = 0;

        if self.runtime.enhanced_features0() & FEATURE_MISC_BUG_FIXES != 0 {
            self.game.hero_mut().changes_layer = 0;
            self.game.hero_mut().near_statue = 0;
            self.game.hero_mut().on_conveyor_belt = 0;
            self.game.hero_mut().on_ice = 0;
            self.game.camera_mut().shake_y = 0;
            self.game.camera_mut().shake_x = 0;
            if !self.game.hero_keeps_shape() && self.game.world_state().world != 0 {
                self.game.hero_mut().action = doing::IS_BUNNY;
                self.game.hero_mut().is_bunny = 1;
                self.game.hero_mut().looks_like_bunny = 1;
                self.runtime.load_gear_palettes_bunny(self.game)
            }
        }
    }

    pub fn link_reset_properties_a(&mut self) {
        self.game.hero_mut().last_direction = 0;
        self.game.hero_mut().direction = 0;
        self.game.hero_mut().on_ice = 0;
        self.link_reset_swimming_state();
        let hero = self.game.hero_mut();
        hero.is_transforming = 0;
        hero.blinks_for = 0;
        hero.is_bunny = 0;
        hero.looks_like_bunny = 0;
        // As in the original, a long spell goes on by what is left above 255.
        at::put_low(0, &mut hero.bunny_for);
        hero.wants_poof = 0;
        hero.damage = 0;
        let hero = self.game.hero_mut();
        hero.plays_game = 0;
        hero.pulls_character = 0;
        hero.spin_pose = 0;
        hero.dash_makes_noise = 0;
        hero.caught_by_whirlpool = 0;
        hero.moves_grave = 0;
        hero.receipt_method = 0;
        at::put_low(0, &mut hero.is_left_of_screen);
        self.game.companion_mut().said = 0;
        for address in [at::ANCILLA_ARR24, at::TILEDETECT_TILE_TYPE] {
            self.game.set_u8(address, 0);
        }
        self.link_reset_properties_b()
    }

    pub fn link_reset_properties_b(&mut self) {
        let hero = self.game.hero_mut();
        hero.on_platform = 0;
        hero.spin_step = 0;
        hero.pushes = 0;
        hero.fall_step = 0;
        hero.pit_state = 0;
        let hero = self.game.hero_mut();
        hero.bumps = 0;
        hero.lifted_character = 0;
        self.link_reset_properties_c()
    }

    pub fn link_reset_properties_c(&mut self) {
        if self.runtime.enhanced_features0() & FEATURE_MISC_BUG_FIXES != 0 {
            self.game.hero_mut().casts_spell = 0
        }
        let hero = self.game.hero_mut();
        hero.holds_sword_up = 0;
        hero.sword_delay = 0;
        hero.item_in_hand = 0;
        hero.item_pose = 0;
        hero.item_step = 0;
        hero.item_picture = 0;
        hero.act_buttons = 0;
        hero.tool_buttons = 0;
        hero.sword_step = 0;
        hero.carries = 0;
        hero.lift_state = 0;
        hero.grabs_wall = 0;
        hero.keeps_facing = 0;
        hero.recoil = 0;
        hero.knocked_back_for = 0;
        hero.electrocuted = 0;
        hero.receive_pose = 0;
        hero.wears_cape = 0;
        let hero = self.game.hero_mut();
        hero.spell_frame = 0;
        hero.spell_step = 0;
        hero.tile_layers = 0;
        hero.tool_step = 0;
        let hero = self.game.hero_mut();
        hero.tool_mark = 0;
        hero.rod_is_out = 0;
        self.game.set_u8(at::TILE_ACTION_INDEX, 0);
        self.game.ground_mut().misc = 0;
        self.link_reset_sword_and_item_usage();
        let hero = self.game.hero_mut();
        hero.untouchable = 0;
        hero.action_step = 0;
        let hero = self.game.hero_mut();
        hero.is_on_hookshot = 0;
        hero.near_effect = 0;
        hero.near_character = 0;
        let hero = self.game.hero_mut();
        hero.pulls_character = 0;
        hero.near_statue = 0;
    }
}
