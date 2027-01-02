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
        /// How far past a doorway's end the hero gets before the next room comes.
        const BELOW: u16 = 28;
        const ABOVE: u16 = 18;
        const RIGHT: u16 = 21;
        const LEFT: u16 = 8;
        /// None of these are set in the first dots of a screen.
        const AT_EDGE: u16 = 0xfc;
        self.game.hero_mut().screen_step_x = 0;
        self.game.hero_mut().screen_step_y = 0;
        if self.runtime.enhanced_features0() & FEATURE_MISC_BUG_FIXES != 0
            && !(self.game.scene().module == scene::INDOORS && self.game.scene().step == 0)
        {
            return;
        }

        let last_direction = self.game.hero().last_direction;
        if last_direction & way::DOWN_OR_UP != 0 && self.game.hero().in_doorway == 1 {
            if last_direction & way::DOWN != 0 {
                let position = self.game.hero().y.wrapping_add(BELOW);
                if position & AT_EDGE == 0 {
                    self.game.hero_mut().screen_step_y = (position / HALF_ROOM)
                        .wrapping_sub(u16::from(self.game.hero().safe_y_high))
                        as u8
                }
            } else {
                let position = self.game.hero().y.wrapping_sub(ABOVE);
                self.game.hero_mut().screen_step_y = (position / HALF_ROOM)
                    .wrapping_sub(u16::from(self.game.hero().safe_y_high))
                    as u8
            }
        }
        if last_direction & way::ACROSS != 0 && self.game.hero().in_doorway == 2 {
            if last_direction & way::RIGHT != 0 {
                let position = self.game.hero().x.wrapping_add(RIGHT);
                if position & AT_EDGE == 0 {
                    self.game.hero_mut().screen_step_x = (position / HALF_ROOM)
                        .wrapping_sub(u16::from(self.game.hero().safe_x_high))
                        as u8
                }
            } else {
                let position = self.game.hero().x.wrapping_sub(LEFT);
                self.game.hero_mut().screen_step_x = (position / HALF_ROOM)
                    .wrapping_sub(u16::from(self.game.hero().safe_x_high))
                    as u8
            }
        }

        let (delta, negative_direction, positive_direction) = if self.game.hero().screen_step_x != 0
        {
            (self.game.hero().screen_step_x, edge::LEFT, edge::RIGHT)
        } else if self.game.hero().screen_step_y != 0 {
            (self.game.hero().screen_step_y, edge::UP, edge::DOWN)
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
        self.game.hero_mut().screen_step_y = (self.game.hero().y / HALF_ROOM)
            .wrapping_sub(u16::from(self.game.hero().safe_y_high))
            as u8;
        self.game.hero_mut().screen_step_x = (self.game.hero().x / HALF_ROOM)
            .wrapping_sub(u16::from(self.game.hero().safe_x_high))
            as u8;
        let x_delta = self.game.hero().screen_step_x;
        if x_delta != 0 {
            self.runtime.adjust_quadrant_and_camera(
                self.game,
                if (x_delta as i8) < 0 {
                    edge::LEFT
                } else {
                    edge::RIGHT
                },
            )
        }
        let y_delta = self.game.hero().screen_step_y;
        if y_delta != 0 {
            self.runtime.adjust_quadrant_and_camera(
                self.game,
                if (y_delta as i8) < 0 {
                    edge::UP
                } else {
                    edge::DOWN
                },
            )
        }
    }

    pub fn link_check_for_edge_screen_transition(&mut self) -> bool {
        let state = self.game.hero().action;
        if matches!(
            state,
            doing::SPINS | doing::CASTS_ETHER..=doing::CASTS_QUAKE
        ) || self.game.hero().knocked_back_for == 0
        {
            return false;
        }
        self.game.hero_mut().speed_x = 0;
        self.game.hero_mut().speed_y = 0;
        self.game.hero_mut().recoil_bounces = LAST_BOUNCE;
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
