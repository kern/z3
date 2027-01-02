//! The camera in a room, and how it follows through an edge.

use super::names::*;
use super::*;
use crate::words::{HALF_ROOM, NOWHERE, ROOM_DOTS, TILE, ground::to, scene, way};

/// A room that is as large as it can get this way, in steps of a screen.
const FULL: u8 = 2;
/// Half of a dot, for what moves half as fast.
const HALF_A_DOT: u16 = 0x8000;
/// Where the camera stops. It stops at this place or at the next two.
const STOPS_WITHIN: u16 = 2;

impl<'a, 'h, H: DungeonHooks> Dungeon<'a, 'h, H> {
    pub fn adjust_quadrant_and_camera_right(&mut self) {
        self.game.room_mut().quadrant_x ^= 1;
        self.dungeon_adjust_quadrant();
        Camera::move_sides(&mut self.game.camera_mut().bounds_x, 0, HALF_ROOM);
        self.set_and_save_visited_quadrant_flags();
    }

    pub fn adjust_quadrant_and_camera_left(&mut self) {
        self.game.room_mut().quadrant_x ^= 1;
        self.dungeon_adjust_quadrant();
        Camera::move_sides(
            &mut self.game.camera_mut().bounds_x,
            0,
            HALF_ROOM.wrapping_neg(),
        );
        self.set_and_save_visited_quadrant_flags();
    }

    pub fn adjust_quadrant_and_camera_down(&mut self) {
        self.game.room_mut().quadrant_y ^= 2;
        self.dungeon_adjust_quadrant();
        Camera::move_sides(&mut self.game.camera_mut().bounds_y, 0, HALF_ROOM);
        self.set_and_save_visited_quadrant_flags();
    }

    pub fn adjust_quadrant_and_camera_up(&mut self) {
        self.game.room_mut().quadrant_y ^= 2;
        self.dungeon_adjust_quadrant();
        Camera::move_sides(
            &mut self.game.camera_mut().bounds_y,
            0,
            HALF_ROOM.wrapping_neg(),
        );
        self.set_and_save_visited_quadrant_flags();
    }

    pub(super) fn finish_room_edge_plane_change(&mut self) {
        if self.game.room().turns_around & to::LAYER != 0 {
            self.game.hero_mut().layer ^= 1;
            self.game.hero_mut().collision_layer = self.game.hero().layer;
        }
        if self.game.room().turns_around & to::PALACE != 0 {
            self.game.room_mut().dungeon ^= 2;
        }
    }

    /// Whether the part of the room that the hero is in goes on to the side, and up or
    /// down.
    pub(super) fn full_sizes(&self) -> (u8, u8) {
        /// A bit for each side that the part has an edge at.
        const LEFT: u8 = 1;
        const RIGHT: u8 = 2;
        const TOP: u8 = 4;
        const BOTTOM: u8 = 8;
        let room = self.game.room();
        let edges = LAYOUT_QUADRANT_FLAGS[usize::from(room.layout_quadrant)];
        let across = if room.quadrant_x != 0 { RIGHT } else { LEFT };
        let down = if room.quadrant_y != 0 { BOTTOM } else { TOP };
        let size = |is_blown: bool, side: u8| {
            if is_blown || edges & side == 0 {
                FULL
            } else {
                0
            }
        };
        (
            size(room.blown_wall_x != 0, across),
            size(room.blown_wall_y != 0, down),
        )
    }

    pub(super) fn update_fullsize_x(&mut self) {
        self.game.room_mut().is_wide = self.full_sizes().0;
    }

    pub(super) fn update_fullsize_y(&mut self) {
        self.game.room_mut().is_tall = self.full_sizes().1;
    }

    pub fn handle_edge_transition_movement_east_right_by8(&mut self) {
        self.game.hero_mut().x = self.game.hero().x.wrapping_add(TILE);
        self.dungeon_start_inter_room_trans_right();
    }

    pub fn handle_edge_transition_movement_south_down_by16(&mut self) {
        self.game.hero_mut().y = self.game.hero().y.wrapping_add(TILE * 2);
        self.dungeon_start_inter_room_trans_down();
    }

    pub fn dungeon_handle_edge_transition_movement(&mut self, direction: u8) {
        let across = matches!(direction, edge::RIGHT | edge::LEFT);
        self.game.hero_mut().direction &= if across { way::ACROSS } else { way::DOWN_OR_UP };
        match direction {
            edge::RIGHT => self.dungeon_start_inter_room_trans_right(),
            edge::LEFT => self.dungeon_start_inter_room_trans_left(),
            edge::DOWN => self.dungeon_start_inter_room_trans_down(),
            edge::UP => self.dungeon_start_inter_room_trans_up(),
            _ => panic!("invalid edge-transition direction"),
        }
    }

    pub fn dungeon_try_screen_edge_transition(&mut self) {
        /// How near to each edge of a room the hero leaves it.
        const TOP: u16 = 4;
        const BOTTOM: u16 = 476;
        const LEFT: u16 = 8;
        const RIGHT: u16 = 489;
        let direction = if self.game.hero().step_y != 0 {
            let y = self.game.hero().y % ROOM_DOTS;
            if y < TOP {
                Some(edge::UP)
            } else if y >= BOTTOM {
                Some(edge::DOWN)
            } else {
                None
            }
        } else {
            None
        }
        .or_else(|| {
            if self.game.hero().step_x == 0 {
                return None;
            }
            let x = self.game.hero().x % ROOM_DOTS;
            if x < LEFT {
                Some(edge::LEFT)
            } else if x >= RIGHT {
                Some(edge::RIGHT)
            } else {
                None
            }
        });
        if let Some(direction) = direction
            && !self
                .hooks
                .link_check_for_edge_screen_transition(&mut self.game)
            && self.game.scene().module == scene::INDOORS
        {
            self.dungeon_handle_edge_transition_movement(direction);
            if self.game.scene().module == scene::INDOORS {
                self.game.scene_mut().step = busy::CHANGES_ROOMS;
            }
        }
    }

    pub fn handle_edge_transition_adjust_camera_boundaries(&mut self, transition: u8) {
        at::put_low(transition, &mut self.game.area_mut().transition);
        let direction = self.game.hero().direction;
        if direction & way::ACROSS != 0 {
            let mut index = if direction & way::RIGHT != 0 { 0 } else { 2 };
            if self.game.room().quadrant_x != 0 {
                index += 1;
            }
            let low = CAMERA_BOUNDS_X[index];
            self.game.camera_mut().follow_x_low = low;
            self.game.camera_mut().follow_x_high = low + STOPS_WITHIN;
        } else {
            let mut index = if direction & way::DOWN != 0 { 0 } else { 2 };
            if self.game.room().quadrant_y != 0 {
                index += 1;
            }
            let low = CAMERA_BOUNDS_Y[index];
            self.game.camera_mut().follow_y_low = low;
            self.game.camera_mut().follow_y_high = low + STOPS_WITHIN;
        }
    }

    pub fn dungeon_handle_camera(&mut self) {
        /// What the camera looks at is so far below and to the right of the hero.
        const BELOW: u16 = 12;
        const ASIDE: u16 = 8;
        /// What the front layer does in these rooms: scrolls half as fast, or not at all.
        const MOVES_ON_ITS_OWN: [u8; 2] = [1, 5];
        let y_velocity = self.game.hero().step_y;
        if y_velocity != 0 {
            let z = if self.game.camera().follows_height != 0 && self.game.hero().z != NOWHERE {
                self.game.hero().z
            } else {
                0
            };
            let y = self.game.hero().y.wrapping_sub(z) % ROOM_DOTS;
            let y = y.wrapping_add(BELOW);
            let scroll = if y_velocity < 0 { -1i16 } else { 1i16 };
            for _ in 0..y_velocity.unsigned_abs() {
                let mut quadrant = usize::from(self.game.room().is_tall >> 1);
                let reached = if y_velocity < 0 {
                    y <= self.game.camera().follow_y_low
                } else {
                    quadrant += 2;
                    y >= self.game.camera().follow_y_high
                };
                if !reached || self.game.camera().back_y == self.game.camera().bounds_y[quadrant] {
                    continue;
                }
                self.game.camera_mut().back_y =
                    self.game.camera().back_y.wrapping_add_signed(scroll);
                if self.game.room().number == NOWHERE {
                    continue;
                }
                self.game.camera_mut().front_y_fraction =
                    self.game.camera().front_y_fraction.wrapping_add(HALF_A_DOT);
                let half = (scroll >> 1)
                    + i16::from(self.game.camera().front_y_fraction & HALF_A_DOT == 0);
                self.game.camera_mut().front_y =
                    self.game.camera().front_y.wrapping_add_signed(half);
                self.game.camera_mut().follow_y_low =
                    self.game.camera().follow_y_low.wrapping_add_signed(scroll);
                self.game.camera_mut().follow_y_high =
                    self.game.camera().follow_y_low.wrapping_add(STOPS_WITHIN);
            }
        }
        let x_velocity = self.game.hero().step_x;
        if x_velocity != 0 {
            let x = (self.game.hero().x % ROOM_DOTS).wrapping_add(ASIDE);
            let scroll = if x_velocity < 0 { -1i16 } else { 1i16 };
            for _ in 0..x_velocity.unsigned_abs() {
                let mut quadrant = usize::from(self.game.room().is_wide >> 1);
                let reached = if x_velocity < 0 {
                    x <= self.game.camera().follow_x_low
                } else {
                    quadrant += 2;
                    x >= self.game.camera().follow_x_high
                };
                if !reached || self.game.camera().back_x == self.game.camera().bounds_x[quadrant] {
                    continue;
                }
                self.game.camera_mut().back_x =
                    self.game.camera().back_x.wrapping_add_signed(scroll);
                if self.game.room().number == NOWHERE {
                    continue;
                }
                self.game.camera_mut().front_x_fraction =
                    self.game.camera().front_x_fraction.wrapping_add(HALF_A_DOT);
                let half = (scroll >> 1)
                    + i16::from(self.game.camera().front_x_fraction & HALF_A_DOT == 0);
                self.game.camera_mut().front_x =
                    self.game.camera().front_x.wrapping_add_signed(half);
                self.game.camera_mut().follow_x_low =
                    self.game.camera().follow_x_low.wrapping_add_signed(scroll);
                self.game.camera_mut().follow_x_high =
                    self.game.camera().follow_x_low.wrapping_add(STOPS_WITHIN);
            }
        }
        if self.game.room().number != NOWHERE
            && !MOVES_ON_ITS_OWN.contains(&self.game.room().back_layer)
        {
            self.game.camera_mut().front_x = self.game.camera().back_x;
            self.game.camera_mut().front_y = self.game.camera().back_y;
        }
    }

    pub fn dungeon_transition_scroll_room(&mut self) {
        /// Targets are for groups of so many dots.
        const DOTS: u16 = 4;
        let counter = self.game.room().transition_step.wrapping_add(1);
        self.game.room_mut().transition_step = counter;
        let direction = usize::from(self.game.area().transition.to_le_bytes()[0]);
        self.game.camera_mut().shake_x = 0;
        self.game.camera_mut().shake_y = 0;
        let delta = STAIRCASE_TAB3[direction] as u16;
        let value = if direction >= 2 {
            let value = self.game.camera().back_x.wrapping_add(delta) & !1;
            self.game.camera_mut().front_x = value;
            self.game.camera_mut().back_x = value;
            if counter >= STAIRCASE_TAB4[direction] as u8 {
                self.game.hero_mut().x = self.game.hero().x.wrapping_add(delta);
            }
            value
        } else {
            let value = self.game.camera().back_y.wrapping_add(delta) & !1;
            self.game.camera_mut().front_y = value;
            self.game.camera_mut().back_y = value;
            if counter >= STAIRCASE_TAB4[direction] as u8 {
                self.game.hero_mut().y = self.game.hero().y.wrapping_add(delta);
            }
            value
        };
        if value % ROOM_DOTS / DOTS * DOTS == self.game.camera().targets[direction] {
            self.set_and_save_visited_quadrant_flags();
            self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
            self.game.room_mut().transition_step = 0;
            if self.game.scene().step == busy::CHANGES_ROOMS {
                self.water_flood_build_one_quadrant_for_canvas();
            }
        }
    }
}
