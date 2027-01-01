//! Puzzles: what a room waits for, and what then happens.

use super::*;

impl<'a, 'h, H: DungeonHooks> Dungeon<'a, 'h, H> {
    pub fn room_tag_north_west_trigger(&mut self, slot: usize) {
        if self.game.hero().y & 0x100 == 0 && self.game.hero().x & 0x100 == 0 {
            self.room_tag_quadrant_trigger(slot);
        }
    }

    pub fn dung_tag_routine_0x2a(&mut self, slot: usize) {
        if self.game.hero().x & 0x100 != 0 && self.game.hero().y & 0x100 == 0 {
            self.room_tag_quadrant_trigger(slot);
        }
    }

    pub fn dung_tag_routine_0x2b(&mut self, slot: usize) {
        if self.game.hero().x & 0x100 == 0 && self.game.hero().y & 0x100 != 0 {
            self.room_tag_quadrant_trigger(slot);
        }
    }

    pub fn dung_tag_routine_0x2c(&mut self, slot: usize) {
        if self.game.hero().y & 0x100 != 0 && self.game.hero().x & 0x100 != 0 {
            self.room_tag_quadrant_trigger(slot);
        }
    }

    pub fn dung_tag_routine_0x2d(&mut self, slot: usize) {
        if self.game.hero().x & 0x100 == 0 {
            self.room_tag_quadrant_trigger(slot);
        }
    }

    pub fn dung_tag_routine_0x2e(&mut self, slot: usize) {
        if self.game.hero().x & 0x100 != 0 {
            self.room_tag_quadrant_trigger(slot);
        }
    }

    pub fn dung_tag_routine_0x2f(&mut self, slot: usize) {
        if self.game.hero().y & 0x100 == 0 {
            self.room_tag_quadrant_trigger(slot);
        }
    }

    pub fn dung_tag_routine_0x30(&mut self, slot: usize) {
        if self.game.hero().y & 0x100 != 0 {
            self.room_tag_quadrant_trigger(slot);
        }
    }

    pub fn room_tag_quadrant_trigger(&mut self, slot: usize) {
        let tag = self.game.room().tags[slot];
        if tag >= 0xb {
            if tag >= 0x29 {
                if self.hooks.sprite_check_if_screen_is_clear(&self.game) {
                    self.room_tag_operate_chest_reveal(slot);
                }
            } else {
                let down = self.game.movables().was_pushed ^ 1;
                if down != self.game.room().trapdoors_down.to_le_bytes()[0] {
                    at::put_low(down, &mut self.game.room_mut().trapdoors_down);
                    self.game.sounds_mut().effect_b = 37;
                    self.game.scene_mut().step = 5;
                    self.game.room_mut().door_position = 0;
                    self.game.room_mut().door_step = 0;
                }
            }
        } else if self.hooks.sprite_check_if_screen_is_clear(&self.game) {
            self.dung_tag_routine_trapdoors_up();
        }
    }

    pub fn dung_tag_routine_trapdoors_up(&mut self) {
        if self.game.room().trapdoors_down != 0 {
            self.game.room_mut().trapdoors_down = 0;
            self.game.room_mut().door_position = 0;
            self.game.room_mut().door_step = 0;
            self.game.sounds_mut().effect_b = 0x1b;
            self.game.scene_mut().step = 5;
        }
    }

    pub fn room_tag_room_trigger(&mut self, slot: usize) {
        if self.hooks.sprite_check_if_room_is_clear(&self.game) {
            if self.game.room().tags[slot] == 10 {
                self.dung_tag_routine_trapdoors_up();
            } else {
                self.room_tag_operate_chest_reveal(slot);
            }
        }
    }

    pub fn room_tag_rekillable_boss(&mut self, _slot: usize) {
        if self.hooks.sprite_check_if_room_is_clear(&self.game) {
            self.game.menu_mut().is_blocked = 0;
            self.game.room_mut().tags[0x1] = 0;
        }
    }

    pub fn room_tag_room_trigger_block_door(&mut self, _slot: usize) {
        if self.game.room().water_puzzle != 0 && self.game.room().trapdoors_down != 0 {
            self.game.room_mut().trapdoors_down = 0;
            self.game.room_mut().door_position = 0;
            self.game.room_mut().door_step = 0;
            self.game.scene_mut().step = 5;
        }
    }

    pub fn room_tag_prize_trigger_door_door(&mut self, slot: usize) {
        let palace = usize::from(self.game.room().dungeon.to_le_bytes()[0] >> 1);
        if self
            .game
            .quest()
            .has_dungeon_prize(self.game.memory(), palace)
        {
            self.game.room_mut().trapdoors_down = 0;
            self.game.room_mut().door_position = 0;
            self.game.room_mut().door_step = 0;
            self.game.scene_mut().step = 5;
            self.game.room_mut().tags[slot] = 0;
        }
    }

    pub fn room_tag_kill_room_block(&mut self, slot: usize) {
        if self.game.hero().y & 0x100 != 0
            && self.game.hero().x & 0x100 != 0
            && self.hooks.sprite_check_if_screen_is_clear(&self.game)
        {
            self.game.sounds_mut().effect_b = 0x1b;
            self.game.room_mut().tags[slot] = 0;
        }
    }

    pub fn room_tag_get_heart_for_prize(&mut self, slot: usize) {
        if self.game.room().progress & 0x8000 == 0 {
            return;
        }
        let palace = usize::from(self.game.room().dungeon.to_le_bytes()[0] >> 1);
        if !self
            .game
            .quest()
            .has_dungeon_prize(self.game.memory(), palace)
        {
            let prize = self.game.quest().dungeon_prize(palace);
            self.game.room_mut().maiden_timer = 128;
            if self
                .hooks
                .ancilla_spawn_falling_prize(&mut self.game, prize)
                < 0
            {
                return;
            }
        }
        self.game.room_mut().tags[slot] = 0;
    }

    pub fn room_tag_push_block_for_chest(&mut self, slot: usize) {
        if self.game.display().pending_map_stripes == 0 && self.game.movables().was_pushed != 0 {
            self.room_tag_operate_chest_reveal(slot);
        }
    }

    pub fn room_tag_trigger_chest(&mut self, slot: usize) {
        if self.game.hero().blinks_for == 0 && self.room_tag_maybe_check_shutters().is_some() {
            self.room_tag_operate_chest_reveal(slot);
        }
    }

    pub fn room_tag_switch_trigger_toggle_door(&mut self, _slot: usize) {
        if self.game.room().door_switch_is_down.to_le_bytes()[0] == 0 {
            if let Some(attribute) = self.room_tag_maybe_check_shutters() {
                self.game.room_mut().door_position = 0;
                self.game.room_mut().door_step = 0;
                self.game.sounds_mut().effect_b = 0x25;
                self.push_pressure_plate(attribute);
                self.game.room_mut().trapdoors_down ^= 1;
                at::put_low(1, &mut self.game.room_mut().door_switch_is_down);
            }
        } else if self.room_tag_maybe_check_shutters().is_none() {
            at::put_low(0, &mut self.game.room_mut().door_switch_is_down);
        }
    }

    pub fn room_tag_switch_trigger_hold_door(&mut self, _slot: usize) {
        let count = usize::from(self.game.room().torches_start >> 1);
        let mut state = None;
        for index in 0..count {
            if self.game.movables().states[index] == 5 {
                let related = self.game.room().trapdoors_after_push;
                if related != 0xffff {
                    state = Some(related);
                }
                break;
            }
        }
        let state = state.unwrap_or_else(|| {
            u16::from(
                self.game.room().block_on_switch == 0
                    && self.game.room().water_puzzle == 0
                    && self.room_tag_check_for_pressed_switch().is_none(),
            )
        });
        if state != self.game.room().trapdoors_down {
            self.game.room_mut().trapdoors_down = state;
            self.game.room_mut().door_position = 0;
            self.game.room_mut().door_step = 0;
            if state == 0 {
                self.game.sounds_mut().effect_b = 0x25;
            }
            self.game.scene_mut().step = 5;
        }
    }

    pub fn push_pressure_plate(&mut self, attribute: u8) {
        self.game.scene_mut().step = 5;
        let position = self.game.room().last_floor_tile;
        if attribute == 0x23 || position == 0 {
            return;
        }
        self.game.scene_mut().interrupted = 5;
        self.game.scene_mut().step = 23;
        self.game.scene_mut().substep = 32;
        self.game.hero_mut().y = self.game.hero().y.wrapping_add(2);
        let mut position = position;
        if self.collision_attribute_pair(TileWordIndex::new(usize::from(position))) & 0xfe00
            != 0x2400
        {
            position = position.wrapping_add(1);
            self.game.room_mut().last_floor_tile = position;
        }
        self.dungeon_update_tile_map_with_common_tile(
            (position & 0x3f) << 3,
            (position >> 3) & 0x1f8,
            0x10,
        );
    }

    pub fn room_tag_operate_chest_reveal(&mut self, slot: usize) {
        self.game.room_mut().tags[slot] = 0;
        self.game.edits_mut().set_length(0);
        self.game.set_u16(at::OVERWORLD_MAP_STATE, 0);
        let mut attribute = 0x5858;
        let count = usize::from(self.game.room().chests_end >> 1);
        for index in 0..count {
            let position = usize::from((self.game.room().chest_places[index] >> 1) & 0x1fff);
            self.write_attr2(position, attribute);
            self.write_attr2(position + xy(0, 1), attribute);
            attribute = attribute.wrapping_add(0x101);

            let tiles = self.object_data::<4>(0x149c);
            for (delta, tile) in [xy(0, 0), xy(0, 1), xy(1, 0), xy(1, 1)]
                .into_iter()
                .zip(tiles)
            {
                self.set_bg2(position + delta, tile);
            }
            let changes: [_; 4] = core::array::from_fn(|corner| {
                let offset = (TWO_BY_TWO[corner] * 2) as u16;
                let place = self.room_tag_build_chest_stripes(offset, (index * 2) as u16);
                (place.swap_bytes(), tiles[corner])
            });
            self.game.edits_mut().add_tiles(changes);
            self.game.set_u16(
                at::OVERWORLD_MAP_STATE,
                self.game.get_u16(at::OVERWORLD_MAP_STATE).wrapping_add(2),
            );
        }
        self.game.set_u16(at::OVERWORLD_MAP_STATE, 0);
        self.game.sounds_mut().effect_b = 26;
        self.game.display_mut().pending_map_stripes = 1;
    }

    pub fn room_tag_torch_puzzle_door(&mut self, _slot: usize) {
        let lit = (0..16)
            .filter(|&index| self.game.movables().places[index] & 0x8000 != 0)
            .count();
        let down = u16::from(lit < 4);
        if down != self.game.room().trapdoors_down {
            self.game.room_mut().trapdoors_down = down;
            self.game.room_mut().door_position = 0;
            self.game.room_mut().door_step = 0;
            self.game.sounds_mut().effect_b = 0x1b;
            self.game.scene_mut().step = 5;
        }
    }

    pub fn room_tag_switch_exploding_wall(&mut self, slot: usize) {
        if self.room_tag_maybe_check_shutters().is_some() {
            self.dung_tag_routine_blast_wall_stuff(slot);
        }
    }

    pub fn room_tag_pull_switch_exploding_wall(&mut self, slot: usize) {
        if self.game.room().water_puzzle != 0 {
            self.dung_tag_routine_blast_wall_stuff(slot);
        }
    }

    pub fn dung_tag_routine_blast_wall_stuff(&mut self, slot: usize) {
        self.game.room_mut().tags[slot] = 0;
        // The search goes on behind the list if the room has no such door.
        const BEHIND: usize = 0x8000;
        let Some(door) = (0..BEHIND).find(|&index| {
            self.game
                .get_u16(at::DOOR_TYPE_AND_SLOT.unbounded() + index * 2)
                & !1
                == 0x30
        }) else {
            return;
        };
        self.game.room_mut().blown_wall_width = (door * 2) as u16;
        let mut index = (((self.game.hero().y >> 8) & 1) + 1) * 2;
        if self
            .game
            .get_u16(at::DUNG_DOOR_DIRECTION.unbounded() + door * 2)
            & 2
            != 0
        {
            index = (self.game.hero().x >> 8) & 1;
        }
        self.game.put(
            |blast: &mut WallBlast| &mut blast.direction,
            u16::from(BLAST_WALL_TAB0[usize::from(index)]),
        );
        let position = self
            .game
            .get_u16(at::DUNG_DOOR_TILEMAP_ADDRESS.unbounded() + door * 2)
            .wrapping_add(BLAST_WALL_TAB1[usize::from(index)]);
        self.game.put(
            |blast: &mut WallBlast| &mut blast.center_x,
            (position & 0x7e)
                .wrapping_mul(4)
                .wrapping_add(self.game.room().corner_x),
        );
        self.game.put(
            |blast: &mut WallBlast| &mut blast.center_y,
            ((position & 0x1f80) >> 4).wrapping_add(self.game.room().corner_y),
        );
        self.game.sounds_mut().effect_b = 27;
        at::put_low(1, &mut self.game.room_mut().blown_wall_step);
        self.hooks.ancilla_add_blast_wall(&mut self.game);
    }

    pub fn room_tag_torch_puzzle_chest(&mut self, slot: usize) {
        let lit = (0..16)
            .filter(|&index| self.game.movables().places[index] & 0x8000 != 0)
            .count();
        if lit >= 4 {
            self.room_tag_operate_chest_reveal(slot);
        }
    }

    pub fn room_tag_moving_wall_shake_it_up(&mut self, slot: usize) {
        let horizontal = if self.game.scene().frame & 1 != 0 {
            0xffff
        } else {
            1
        };
        self.game.camera_mut().shake_x = horizontal;
        self.game.camera_mut().shake_y = (0u16).wrapping_sub(horizontal);
        if self.game.room().tags[slot] == 0 {
            self.game.camera_mut().shake_x = 0;
            self.game.camera_mut().shake_y = 0;
        }
    }

    pub fn room_tag_moving_wall_torches_check(&mut self, slot: usize) {
        if self.game.room().water_puzzle == 0 {
            let lit = (0..16)
                .filter(|&index| self.game.movables().places[index] & 0x8000 != 0)
                .count();
            if lit < 4 {
                return;
            }
        }
        self.game.room_mut().floor_moves = self.game.room().floor_moves.wrapping_add(1);
        self.game.set_u16(at::DUNG_FLAG_STATECHANGE_WATERPUZZLE, 0);
        self.game.room_mut().progress |= 0x1000 >> slot;
        self.game.sounds_mut().ambient = 7;
        self.game.hero_mut().is_held = 1;
        self.game.cast_mut().are_paused = 1;
    }

    pub fn room_tag_moving_wall_east(&mut self, slot: usize) {
        let velocity = if self.game.room().floor_moves == 0 {
            self.room_tag_moving_wall_torches_check(slot);
            0
        } else {
            self.game.cast_mut().are_paused = 1;
            self.room_tag_moving_wall_shake_it_up(slot);
            self.moving_wall_move_a_little()
        };
        self.game.room_mut().floor_speed_x = velocity;
        let offset = self.game.room().floor_x.wrapping_sub(velocity);
        self.game.room_mut().floor_x = offset;
        self.game.camera_mut().front_x = self.game.camera().back_x.wrapping_add(offset);
        if velocity != 0 {
            let first = MOVING_WALL_TAB1[usize::from(self.game.room().wall_size >> 1)] as u16;
            if offset < first
                && offset
                    < MOVING_WALL_TAB1[usize::from(self.room_tag_advance_gigantic_wall(slot) >> 1)]
                        as u16
            {
                self.finish_moving_wall(slot);
            }
            self.game.display_mut().pending_picture_job = 5;
            let displacement = (offset.wrapping_neg() & 0x1f8) >> 3;
            self.game.display_mut().picture_target =
                self.game.room().wall_target.wrapping_sub(displacement) & 0x141f;
        }
    }

    pub fn room_tag_moving_wall_west(&mut self, slot: usize) {
        let velocity = if self.game.room().floor_moves == 0 {
            self.room_tag_moving_wall_torches_check(slot);
            0
        } else {
            self.game.cast_mut().are_paused = 1;
            self.room_tag_moving_wall_shake_it_up(slot);
            self.moving_wall_move_a_little()
        };
        self.game.room_mut().floor_speed_x = velocity;
        let offset = self.game.room().floor_x.wrapping_add(velocity);
        self.game.room_mut().floor_x = offset;
        self.game.camera_mut().front_x = self.game.camera().back_x.wrapping_add(offset);
        if velocity != 0 {
            let first = MOVING_WALL_TAB0[usize::from(self.game.room().wall_size >> 1)];
            if offset >= first
                && offset
                    >= MOVING_WALL_TAB0[usize::from(self.room_tag_advance_gigantic_wall(slot) >> 1)]
            {
                self.finish_moving_wall(slot);
            }
            self.game.display_mut().pending_picture_job = 5;
            let mut target = self
                .game
                .room()
                .wall_target
                .wrapping_add((offset & 0x1f8) >> 3);
            if target & 0x1020 != 0 {
                target = (target & 0x1020) ^ 0x420;
            }
            self.game.display_mut().picture_target = target;
        }
    }

    pub(super) fn finish_moving_wall(&mut self, slot: usize) {
        self.game.sounds_mut().effect_b = 0x1b;
        self.game.sounds_mut().ambient = 5;
        self.game.room_mut().tags[slot] = 0;
        self.game.hero_mut().is_held = 0;
        self.game.cast_mut().are_paused = 0;
        self.game.camera_mut().shake_x = 0;
        self.game.camera_mut().shake_y = 0;
    }

    pub fn moving_wall_move_a_little(&mut self) -> u16 {
        let accumulated = u16::from(self.game.room().floor_fraction[0x1]) + 0x22;
        self.game.room_mut().floor_fraction[0x1] = accumulated as u8;
        accumulated >> 8
    }

    pub fn room_tag_advance_gigantic_wall(&mut self, slot: usize) -> u8 {
        let mut index = self.game.room().wall_size;
        if self.game.room().tags[slot] < 0x20 {
            self.game.room_mut().collision = 0;
            self.game.display_mut().visible_layers = 0x16;
            index = index.wrapping_add(8);
        }
        index
    }

    pub fn room_tag_water_on(&mut self, _slot: usize) {
        if self.game.room().water_puzzle != 0 {
            self.game.sounds_mut().effect_b = 0x1b;
            self.game.sounds_mut().effect_a = 0x2f;
            self.game.scene_mut().step = 12;
            self.game.scene_mut().substep = 0;
            at::put_low(1, &mut self.game.room_mut().floor_y);
            self.game.room_mut().tags[0x1] = 0;
            self.game.room_mut().progress |= 0x800;
            self.game.room_mut().water_puzzle = 0;
            self.game.room_mut().quadrant_to_draw = 0;
        }
    }

    pub fn room_tag_water_off(&mut self, _slot: usize) {
        if self.game.room().water_puzzle == 0 {
            return;
        }
        self.game.display_mut().scenery_window = 3;
        self.game.display_mut().text_window = 0;
        self.game.display_mut().sprite_window = 0;
        self.game.display_mut().windowed_visible_layers = 22;
        self.game.display_mut().windowed_blend_layers = 1;
        at::put_low(1, &mut self.game.room_mut().floor_y);
        self.hooks.adjust_water_raster_window(&mut self.game);
        self.game.scene_mut().step = 11;
        self.game.look_mut().countdown = 0;
        self.game.look_mut().direction = 0;
        self.game.look_mut().target = 31;
        self.game.display_mut().colors_changed = self.game.display().colors_changed.wrapping_add(1);
        self.game.room_mut().tags[0x1] = 0;
        self.game.room_mut().progress |= 0x800;
        self.game.room_mut().water_puzzle = 0;
        let destination = ((self.game.window().pool_y & 0x1ff).wrapping_sub(0x10) << 3)
            | ((self.game.window().pool_x & 0x1ff).wrapping_sub(0x10) >> 3);
        let source = self.object_data::<16>(0x1438);
        self.draw_water_thing(usize::from(destination), &source);
        self.hooks.dungeon_prep_overlay_transfer_next(
            &mut self.game,
            0,
            destination.wrapping_mul(2),
        );
        self.game.sounds_mut().effect_b = 0x1b;
        self.game.sounds_mut().effect_a = 0x2e;
        self.game.display_mut().pending_tile_edits = 1;
    }

    pub fn room_tag_water_gate(&mut self, _slot: usize) {
        if self.game.room().progress & 0x800 != 0 || self.game.room().water_puzzle == 0 {
            return;
        }
        self.game.scene_mut().step = 13;
        self.game.scene_mut().substep = 0;
        self.game.room_mut().tags[0x1] = 0;
        self.game.room_mut().progress |= 0x800;
        self.game.room_mut().water_puzzle = 0;
        at::put_low(0, &mut self.game.window_mut().pool_half_height);
        at::put_low(0, &mut self.game.window_mut().row);
        self.game.display_mut().scenery_window = 3;
        self.game.display_mut().text_window = 0;
        self.game.display_mut().sprite_window = 0;
        self.game.display_mut().windowed_visible_layers = 0x16;
        self.game.display_mut().windowed_blend_layers = 1;
        self.game.display_mut().blend_control = 2;
        self.game.display_mut().blend_mode = 0x62;
        let quest = self.game.quest();
        quest.on_dam_opened(self.game.bytes_mut());
        self.room_tag_operate_water_flooring();

        let position = self.game.room().water_gate;
        let horizontal = ((position & 0x7e) << 2).wrapping_add(
            self.game
                .room()
                .object_width
                .wrapping_mul(16)
                .wrapping_add(self.game.room().corner_x)
                .wrapping_add(40),
        );
        let upper = (position & 0x1f80) >> 4;
        self.game.window_mut().pool_x = horizontal;
        self.game.window_mut().flood_rows = upper;
        self.game.window_mut().bottom = upper;
        self.game.window_mut().pool_y = upper.wrapping_add(self.game.room().corner_y);
        self.game.window_mut().pool_half_width = 0;
        self.game.sounds_mut().effect_b = 0x1b;
        self.game.sounds_mut().effect_a = 0x2f;
    }

    pub fn dung_tag_routine_0x00(&mut self, _slot: usize) {}

    pub fn dung_tag_routine_0x22_0x3b(&mut self, slot: usize, overlay: u8) {
        if self.game.room().progress & 0x100 != 0 {
            self.game.room_mut().tags[slot] = 0;
            self.game.room_mut().overlay = overlay;
            self.game.room_mut().read_at = 0;
            self.game.scene_mut().substep = 0;
            self.game.sounds_mut().effect_b = 0x1b;
            self.game.scene_mut().step = 3;
        }
    }

    pub fn dung_tag_routine_0x1b(&mut self, _slot: usize) {}

    #[must_use]
    pub fn room_tag_get_tilemap_coords(&self) -> usize {
        usize::from(
            ((self.game.hero().x.wrapping_sub(1) & 0x1f8) >> 3)
                | ((self.game.hero().y.wrapping_add(14) & 0x1f8) << 3)
                | if self.game.hero().layer != 0 {
                    0x1000
                } else {
                    0
                },
        )
    }

    #[must_use]
    pub fn room_tag_maybe_check_shutters(&mut self) -> Option<u8> {
        self.game.room_mut().last_floor_tile = 0;
        if self.game.hero().is_held != 0 || self.game.hero().recoil != 0 {
            return None;
        }
        let origin = self.room_tag_get_tilemap_coords();
        for position in [origin, origin + 64, origin + 1, origin + 65] {
            let attribute = self.collision_attribute_pair(TileWordIndex::new(position));
            if attribute == 0x2323 || attribute == 0x2424 {
                if attribute == self.collision_attribute_pair(TileWordIndex::new(position + 64)) {
                    self.game.room_mut().last_floor_tile = position as u16;
                    return Some(attribute as u8);
                }
                return None;
            }
        }
        None
    }

    #[must_use]
    pub fn room_tag_check_for_pressed_switch(&mut self) -> Option<u8> {
        self.game.room_mut().last_floor_tile = 0;
        if self.game.hero().is_held != 0 || self.game.hero().recoil != 0 {
            return None;
        }
        let origin = self.room_tag_get_tilemap_coords();
        for position in [origin, origin + 64, origin + 1, origin + 65] {
            let attribute = self.collision_attribute_pair(TileWordIndex::new(position));
            if matches!(attribute, 0x2323 | 0x3a3a | 0x3b3b) {
                if attribute == self.collision_attribute_pair(TileWordIndex::new(position + 64)) {
                    self.game.room_mut().last_floor_tile = position as u16;
                    return Some(u8::from(attribute == 0x3b3b));
                }
                return None;
            }
        }
        None
    }

    pub fn dung_tag_routine_func2(&mut self, mut overlay: u8) {
        if self.game.room().overlay == 0 {
            self.game.room_mut().overlay = overlay;
        }
        if let Some(switch_offset) = self.room_tag_check_for_pressed_switch() {
            overlay = overlay.wrapping_add(switch_offset);
            if overlay != self.game.room().overlay {
                self.game.room_mut().overlay = overlay;
                self.game.room_mut().read_at = 0;
                self.game.scene_mut().substep = 0;
                self.game.sounds_mut().effect_b = 27;
                self.game.scene_mut().step = 3;
                self.game.room_mut().floor_is_swapped ^= 1;
                self.hooks.dungeon_restore_star_tile_chr(&mut self.game);
            }
        }
    }

    pub fn room_tag_holes0(&mut self, _slot: usize) {
        self.dung_tag_routine_func2(1);
    }

    pub fn dung_tag_routine_0x23(&mut self, _slot: usize) {
        self.dung_tag_routine_func2(3);
    }

    pub fn dung_tag_routine_0x34(&mut self, _slot: usize) {
        self.dung_tag_routine_func2(6);
    }

    pub fn dung_tag_routine_0x35(&mut self, _slot: usize) {
        self.dung_tag_routine_func2(8);
    }

    pub fn dung_tag_routine_0x36(&mut self, _slot: usize) {
        self.dung_tag_routine_func2(10);
    }

    pub fn dung_tag_routine_0x37(&mut self, _slot: usize) {
        self.dung_tag_routine_func2(12);
    }

    pub fn dung_tag_routine_0x39(&mut self, _slot: usize) {
        self.dung_tag_routine_func2(14);
    }

    pub fn dung_tag_routine_0x3a(&mut self, _slot: usize) {
        self.dung_tag_routine_func2(16);
    }

    pub fn room_tag_chest_holes0(&mut self, slot: usize) {
        self.dung_tag_routine_0x22_0x3b(slot, 0);
    }

    pub fn dung_tag_routine_0x3b(&mut self, slot: usize) {
        self.dung_tag_routine_0x22_0x3b(slot, 0x12);
    }

    pub fn room_tag_holes2(&mut self, slot: usize) {
        if self.room_tag_check_for_pressed_switch().is_some() {
            self.game.room_mut().tags[slot] = 0;
            self.game.room_mut().overlay = 5;
            self.game.room_mut().read_at = 0;
            self.game.scene_mut().substep = 0;
            self.game.sounds_mut().effect_b = 0x1b;
            self.game.scene_mut().step = 3;
        }
    }

    pub fn room_tag_operate_water_flooring(&mut self) {
        self.game.room_mut().read_at = 0;
        let source = self.object_data::<8>(0x110);
        let mut layout_offset = 0usize;
        loop {
            self.game.room_mut().object_width = 0;
            self.game.room_mut().object_height = 0;
            let encoded = u16::from(WATERGATE_LAYOUT[layout_offset])
                | (u16::from(WATERGATE_LAYOUT[layout_offset + 1]) << 8);
            if encoded == 0xffff {
                break;
            }
            let width = usize::from((encoded & 3) + 1);
            let height = usize::from(((encoded >> 8) & 3) + 1);
            self.game.room_mut().object_width = width as u16;
            self.game.room_mut().object_height = height as u16;
            self.game.room_mut().read_at = self.game.room().read_at.wrapping_add(3);
            layout_offset += 3;
            let origin = usize::from((encoded & 0xfc) >> 2 | (encoded >> 10) << 6);
            for block_row in 0..height {
                for block_column in 0..width {
                    let destination = origin + xy(block_column * 4, block_row * 4);
                    for row in 0..4 {
                        for column in 0..4 {
                            self.set_bg1(
                                destination + xy(column, row),
                                source[(row & 1) * 4 + column],
                            );
                        }
                    }
                }
            }
            self.game.room_mut().object_height = 0;
        }
    }

    pub(super) fn run_room_tag(&mut self, tag: u8, slot: usize) {
        match tag {
            0 => self.dung_tag_routine_0x00(slot),
            1 | 11 | 41 => self.room_tag_north_west_trigger(slot),
            2 | 12 | 42 => self.dung_tag_routine_0x2a(slot),
            3 | 13 | 43 => self.dung_tag_routine_0x2b(slot),
            4 | 14 | 44 => self.dung_tag_routine_0x2c(slot),
            5 | 15 | 45 => self.dung_tag_routine_0x2d(slot),
            6 | 16 | 46 => self.dung_tag_routine_0x2e(slot),
            7 | 17 | 47 => self.dung_tag_routine_0x2f(slot),
            8 | 18 | 48 => self.dung_tag_routine_0x30(slot),
            9 | 19 | 49 => self.room_tag_quadrant_trigger(slot),
            10 | 50 => self.room_tag_room_trigger(slot),
            20 => self.room_tag_room_trigger_block_door(slot),
            21 => self.room_tag_prize_trigger_door_door(slot),
            22 => self.room_tag_switch_trigger_hold_door(slot),
            23 => self.room_tag_switch_trigger_toggle_door(slot),
            24 => self.room_tag_water_off(slot),
            25 => self.room_tag_water_on(slot),
            26 => self.room_tag_water_gate(slot),
            27 => self.dung_tag_routine_0x1b(slot),
            28 => self.room_tag_moving_wall_east(slot),
            29 => self.room_tag_moving_wall_west(slot),
            30 | 31 => self.room_tag_moving_wall_torches_check(slot),
            32 => self.room_tag_switch_exploding_wall(slot),
            33 => self.room_tag_holes0(slot),
            34 => self.room_tag_chest_holes0(slot),
            35 => self.dung_tag_routine_0x23(slot),
            36 => self.room_tag_holes2(slot),
            37 => self.room_tag_get_heart_for_prize(slot),
            38 => self.room_tag_kill_room_block(slot),
            39 => self.room_tag_trigger_chest(slot),
            40 => self.room_tag_pull_switch_exploding_wall(slot),
            51 => self.room_tag_torch_puzzle_door(slot),
            52 => self.dung_tag_routine_0x34(slot),
            53 => self.dung_tag_routine_0x35(slot),
            54 => self.dung_tag_routine_0x36(slot),
            55 => self.dung_tag_routine_0x37(slot),
            57 => self.dung_tag_routine_0x39(slot),
            58 => self.dung_tag_routine_0x3a(slot),
            59 => self.dung_tag_routine_0x3b(slot),
            60 => self.room_tag_push_block_for_chest(slot),
            56 | 61 => self.hooks.run_scene_room_tag(&mut self.game, tag, slot),
            62 => self.room_tag_torch_puzzle_chest(slot),
            63 => self.room_tag_rekillable_boss(slot),
            _ => panic!("invalid dungeon room tag"),
        }
    }

    pub fn dungeon_handle_room_tags(&mut self) {
        if self.game.room().skips_tags == 0 {
            self.dungeon_detect_staircase();
            if self.hooks.misc_bug_fixes_enabled() && self.game.scene().step != 0 {
                return;
            }
            for slot in 0..2 {
                at::put_low(slot as u8, &mut self.game.work_mut().walls);
                self.run_room_tag(self.game.room().tags[slot], slot);
            }
        }
        self.game.room_mut().skips_tags = 0;
    }
}
