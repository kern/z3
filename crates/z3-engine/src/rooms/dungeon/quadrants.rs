//! Which part of a room is in view.

use super::names::*;
use super::*;
use crate::words::{HALF_ROOM, ROOM_DOTS, TILE, ground, noise};

/// Ways through an edge, each with so many kinds of doors.
const DOORS: u8 = 5;

impl<'a, 'h, H: DungeonHooks> Dungeon<'a, 'h, H> {
    /// Moves the hero, the camera and the edges that it stops at to another room.
    fn move_land_x(&mut self, dots: u16) {
        self.game.hero_mut().x = self.game.hero().x.wrapping_add(dots);
        let camera = self.game.camera_mut();
        camera.back_x = camera.back_x.wrapping_add(dots);
        for edge in &mut camera.bounds_x {
            *edge = edge.wrapping_add(dots);
        }
    }

    fn move_land_y(&mut self, dots: u16) {
        self.game.hero_mut().y = self.game.hero().y.wrapping_add(dots);
        let camera = self.game.camera_mut();
        camera.back_y = camera.back_y.wrapping_add(dots);
        for edge in &mut camera.bounds_y {
            *edge = edge.wrapping_add(dots);
        }
    }

    pub fn dungeon_adjust_after_spiral_stairs(&mut self) {
        let across = ROOMS_ACROSS as i16;
        let (number, previous) = (self.game.room().number, self.game.room().previous);
        let dots = |rooms: i16| (rooms * ROOM_DOTS as i16) as u16;
        let column = |room: u16| room as i16 % across;
        let row = |room: u16| room as i16 / across % across;
        self.move_land_x(dots(column(number) - column(previous)));
        self.move_land_y(dots(row(number) - row(previous)));
    }

    pub fn dungeon_adjust_for_teleport_doors(&mut self, room: u8, flag: u8) {
        self.game.room_mut().shown = u16::from(room);
        self.game.room_mut().previous = u16::from(room);
        let halves = |rooms: u8| u16::from(rooms) * 2;
        let (x, y) = (self.game.hero().x, self.game.hero().y);
        let x_halves = halves(room % ROOMS_ACROSS)
            .wrapping_sub(x / HALF_ROOM)
            .wrapping_add(u16::from(flag));
        self.move_land_x(x_halves.wrapping_mul(HALF_ROOM));
        let y_halves = halves(room / ROOMS_ACROSS).wrapping_sub(y / HALF_ROOM);
        self.move_land_y(y_halves.wrapping_mul(HALF_ROOM));
        self.game.move_trail_to_hero_row();
    }

    /// A bit for each quarter of the room that the hero can see from where they are.
    fn quadrants_in_view(&self) -> u16 {
        let room = self.game.room();
        let index = (room.is_tall << 2)
            .wrapping_add(room.is_wide << 1)
            .wrapping_add(room.quadrant_y)
            .wrapping_add(room.quadrant_x);
        u16::from(QUADRANT_VISITING_FLAGS[usize::from(index)])
    }

    pub fn set_and_save_visited_quadrant_flags(&mut self) {
        let visited = self.game.room().quadrants_visited | self.quadrants_in_view();
        self.game.room_mut().quadrants_visited = visited;
        let room = usize::from(self.game.room().number);
        self.game.history_mut().add_to_room(room, visited);
    }

    pub fn save_quadrants_to_save_file(&mut self) {
        let room = usize::from(self.game.room().number);
        let seen = self.game.room().quadrants_visited;
        self.game.history_mut().add_to_room(room, seen);
    }

    pub fn dung_save_data_for_current_room(&mut self) {
        let room = usize::from(self.game.room().number);
        let value = (self.game.room().progress / PROGRESS_AT)
            | (self.game.room().open_doors & SAVED_DOORS)
            | self.game.room().quadrants_visited;
        self.game.history_mut().set_room(room, value);
    }

    pub fn dungeon_flag_room_data_quadrants(&mut self) {
        let seen = self.quadrants_in_view();
        self.game.room_mut().quadrants_visited |= seen;
        self.dung_save_data_for_current_room();
    }

    pub fn dungeon_adjust_quadrant(&mut self) {
        self.game.room_mut().layout_quadrant = self.game.room().layout.to_le_bytes()[0]
            | self.game.room().quadrant_y
            | self.game.room().quadrant_x;
    }

    pub fn dungeon_adjust_for_room_layout(&mut self) {
        self.dungeon_adjust_quadrant();
        let (full_x, full_y) = self.full_sizes();
        self.game.room_mut().is_wide = full_x;
        self.game.room_mut().is_tall = full_y;
        let room = self.game.room_mut();
        if room.is_wide_anyway != 0 {
            room.is_wide = room.is_wide_anyway;
        }
        if room.is_tall_anyway != 0 {
            room.is_tall = room.is_tall_anyway;
        }
    }

    pub fn mirror_bg1_bg2_offs(&mut self) {
        self.game.camera_mut().front_x = self.game.camera().back_x;
        self.game.camera_mut().front_y = self.game.camera().back_y;
    }

    pub fn dungeon_transition_adjust_camera_x(&mut self, argument: u8) {
        let index = usize::from(argument) * 2;
        self.game.camera_mut().targets[leaves::RIGHT as usize] = UP_DOWN_SCROLL_X[index];
        self.game.camera_mut().targets[leaves::LEFT as usize] = UP_DOWN_SCROLL_X[index + 1];
    }

    pub fn dungeon_transition_adjust_camera_y(&mut self, argument: u8) {
        let index = usize::from(argument);
        self.game.camera_mut().targets[0] = UP_DOWN_SCROLL_Y[index];
        self.game.camera_mut().targets[1] = UP_DOWN_SCROLL_Y[index + 1];
    }

    pub fn calculate_transition_landing(&mut self) -> u8 {
        /// The middle of the hero.
        const ASIDE: u16 = 8;
        const BELOW: u16 = 12;
        /// What says how far behind the edge a doorway ends, without what else it changes.
        const DOORWAYS: u8 = ground::LEADS_OUT;
        /// How far that is, for each pair of doorways.
        const ENDS: [u8; 5] = [1, 2, 3, 4, 3];
        let mut position = Self::tile_at(
            self.game.hero().x.wrapping_add(ASIDE),
            self.game.hero().y.wrapping_add(BELOW),
        );
        if self.game.hero().layer != 0 {
            position |= ON_FRONT;
        }
        let kind = self.collision_attribute(TileWordIndex::new(usize::from(position)));
        let result = if matches!(kind, ground::FLOOR | ground::SHALLOW_WATER) {
            0
        } else {
            (kind & DOORWAYS)
                .checked_sub(ground::DOORWAY)
                .and_then(|doorway| ENDS.get(usize::from(doorway / 2)))
                .copied()
                .unwrap_or(2)
        };
        self.game.hero_mut().door_edge = result;
        result
    }

    pub fn subtile_transition_calculate_landing(&mut self) {
        /// Doors whose far side is as far away as that of others here.
        const ENDS_LIKE: [u8; DOORS as usize] = [0, 1, 1, 3, 2];
        /// The hero comes out so far before it, and walks the rest.
        const WALKS: i8 = 8;
        let transition = self.game.area().transition.to_le_bytes()[0];
        let landing = ENDS_LIKE[usize::from(self.calculate_transition_landing())];
        let index = usize::from(landing.wrapping_add(transition.wrapping_mul(DOORS)));
        let mut value = STAIRCASE_TAB2[index];
        value = if value < 0 {
            value.wrapping_add(WALKS)
        } else {
            value.wrapping_sub(WALKS)
        };
        let place = self.game.hero_mut().place_mut(transition & 2 == 0);
        at::put_low(value as u8, place);
        self.game.hero_mut().hidden = 0;
    }

    pub fn dungeon_transition_move_link_out_door(&mut self) -> bool {
        let transition = self.game.area().transition.to_le_bytes()[0];
        let index = usize::from(
            self.game
                .hero()
                .door_edge
                .wrapping_add(transition.wrapping_mul(DOORS)),
        );
        let target = STAIRCASE_TAB2[index] as u8;
        let delta = if transition & 1 != 0 { -2 } else { 2 };
        let place = self.game.hero_mut().place_mut(transition & 2 == 0);
        *place = place.wrapping_add_signed(delta);
        *place as u8 / 2 * 2 == target
    }

    pub fn dungeon_play_blip_and_cache_quadrant_visits(&mut self) {
        at::put_low(1, &mut self.game.scene_mut().floor_sign_timer);
        self.game.sounds_mut().effect_b = noise::ARRIVES;
        self.set_and_save_visited_quadrant_flags();
    }

    #[must_use]
    pub fn manip_block_something(&self) -> (u16, u16) {
        let index = usize::from(self.game.room().objects_end >> 1);
        let place = self.game.movables().places[index] / 2 % Tiles::FRONT as u16;
        (
            (self.game.hero().x & ROOM_CORNER) | (place % DOWN as u16 * TILE),
            (self.game.hero().y & ROOM_CORNER) | (place / DOWN as u16 * TILE),
        )
    }
}
