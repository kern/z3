//! How the picture follows the hero.

use super::*;

impl<R: PlayerRuntime> Player<'_, '_, R> {
    pub fn handle_indoor_camera_and_doors(&mut self) {
        if self.game.scene().indoors != 0 {
            if self.game.hero().in_doorway != 0 {
                self.handle_door_transitions()
            } else {
                self.apply_links_movement_to_camera()
            }
        }
    }

    pub fn handle_door_transitions(&mut self) {
        self.game.hero_mut().screen_step_x = 0;
        self.game.hero_mut().screen_step_y = 0;
        if self.runtime.enhanced_features0() & 4096 != 0
            && !(self.game.scene().module == 7 && self.game.scene().step == 0)
        {
            return;
        }

        let last_direction = self.game.hero().last_direction;
        if last_direction & 0xc != 0 && self.game.hero().in_doorway == 1 {
            if last_direction & 4 != 0 {
                let position = self.game.hero().y.wrapping_add(28);
                if position & 0xfc == 0 {
                    self.game.hero_mut().screen_step_y =
                        (position >> 8).wrapping_sub(u16::from(self.game.hero().safe_y_high)) as u8
                }
            } else {
                let position = self.game.hero().y.wrapping_sub(18);
                self.game.hero_mut().screen_step_y =
                    (position >> 8).wrapping_sub(u16::from(self.game.hero().safe_y_high)) as u8
            }
        }
        if last_direction & 3 != 0 && self.game.hero().in_doorway == 2 {
            if last_direction & 1 != 0 {
                let position = self.game.hero().x.wrapping_add(21);
                if position & 0xfc == 0 {
                    self.game.hero_mut().screen_step_x =
                        (position >> 8).wrapping_sub(u16::from(self.game.hero().safe_x_high)) as u8
                }
            } else {
                let position = self.game.hero().x.wrapping_sub(8);
                self.game.hero_mut().screen_step_x =
                    (position >> 8).wrapping_sub(u16::from(self.game.hero().safe_x_high)) as u8
            }
        }

        let (delta, negative_direction, positive_direction) = if self.game.hero().screen_step_x != 0
        {
            (self.game.hero().screen_step_x, 1, 0)
        } else if self.game.hero().screen_step_y != 0 {
            (self.game.hero().screen_step_y, 3, 2)
        } else {
            return;
        };
        self.game.hero_mut().tool_timer = 0;
        self.game.hero_mut().carries = 0;
        self.game.hero_mut().lift_state = 0;
        self.game.hero_mut().grabs_wall = 0;
        self.runtime.dungeon_start_inter_room_transition(
            self.game,
            if (delta as i8) < 0 {
                negative_direction
            } else {
                positive_direction
            },
        )
    }

    pub fn apply_links_movement_to_camera(&mut self) {
        self.applied_movement_to_camera = true;
        self.game.hero_mut().screen_step_y =
            (self.game.hero().y >> 8).wrapping_sub(u16::from(self.game.hero().safe_y_high)) as u8;
        self.game.hero_mut().screen_step_x =
            (self.game.hero().x >> 8).wrapping_sub(u16::from(self.game.hero().safe_x_high)) as u8;
        let x_delta = self.game.hero().screen_step_x;
        if x_delta != 0 {
            self.runtime
                .adjust_quadrant_and_camera(self.game, if (x_delta as i8) < 0 { 1 } else { 0 })
        }
        let y_delta = self.game.hero().screen_step_y;
        if y_delta != 0 {
            self.runtime
                .adjust_quadrant_and_camera(self.game, if (y_delta as i8) < 0 { 3 } else { 2 })
        }
    }

    pub fn link_check_for_edge_screen_transition(&mut self) -> bool {
        let state = self.game.hero().action;
        if matches!(state, 3 | 8 | 9 | 10) || self.game.hero().knocked_back_for == 0 {
            return false;
        }
        self.game.hero_mut().speed_x = 0;
        self.game.hero_mut().speed_y = 0;
        self.game.hero_mut().recoil_bounces = 3;
        self.game.hero_mut().x = self.game.hero().previous_x;
        self.game.hero_mut().y = self.game.hero().previous_y;
        true
    }

    pub fn cache_camera_properties_if_outdoors(&mut self) {
        if self.game.scene().indoors == 0 {
            self.cache_camera_properties()
        }
    }
}
