//! Brings the characters of a room or an area in and out.

use super::*;

impl<'a, 'h, H: SpriteHooks> Sprite<'a, 'h, H> {
    pub fn sprite_initialize_slots(&mut self) {
        self.in_every_group(|sprites, _| {
            for slot in SpriteSlot::all().rev() {
                let slot = slot.index();
                let state = sprites.game.sprite(slot).state();
                let kind = sprites.game.sprite(slot).kind();
                if state == 10 && !matches!(kind, props::SCENERY | props::FISH) {
                    sprites.game.hero_mut().lift_state = 0;
                    sprites.game.hero_mut().carries = 0;
                    sprites.game.set_sprite_state(slot, 0);
                // C's state10 branch never falls through to room filtering, even
                // for its preserved EC/D2 kinds. Explicit original-C parity fix.
                } else if state != 10
                    && state != 0
                    && kind != props::PORTAL
                    && sprites.game.sprite(slot).room()
                        != sprites.game.area().region.to_le_bytes()[0]
                {
                    sprites.game.set_sprite_state(slot, 0);
                }
            }
        });
        for slot in (0..8).rev() {
            if self.game.controller_kind(slot) != 0
                && self.game.controller_spawned_area(slot)
                    != self.game.area().region.to_le_bytes()[0]
            {
                self.game.set_controller_kind(slot, 0);
            }
        }
    }
    pub fn sprite_initialize_mirror_portal(&mut self) {
        for slot in SpriteSlot::all().rev() {
            let slot = slot.index();
            if self.game.sprite(slot).state() != 0 && self.game.sprite(slot).kind() == props::PORTAL
            {
                self.game.set_sprite_state(slot, 0);
            }
        }
        let mut info = SpriteSpawnInfo::default();
        let spawned = self.sprite_spawn_dynamically(0xff, props::PORTAL, &mut info);
        let slot = if spawned < 0 { 0 } else { spawned as usize };
        let (x, y) = self.game.maps().mark(Maps::PORTAL);
        self.sprite_set_x(slot, x);
        self.sprite_set_y(slot, y.wrapping_add(8));
        self.game.set_sprite_floor(slot, 0);
        self.game.set_sprite_ignore_projectile(slot, 1);
    }
    pub fn sprite_disable_all(&mut self) {
        self.in_every_group(|sprites, _| {
            for slot in SpriteSlot::all().rev() {
                let slot = slot.index();
                if sprites.game.sprite(slot).state() != 0
                    && (sprites.game.scene().indoors != 0
                        || sprites.game.sprite(slot).kind() != props::PORTAL)
                {
                    sprites.game.set_sprite_state(slot, 0);
                }
            }
        });
        for slot in (0..10).rev() {
            self.game.set_ancilla_kind(slot, 0);
        }
        let room = self.game.room_mut();
        room.item_number = 0;
        room.trap_is_sprung = 0;
        let cast = self.game.cast_mut();
        cast.hit_streak = 0;
        cast.borrowed_arrows = 0;
        cast.next_garnish = 0;
        self.game.set_garnish_active_marker(0);
        let cast = self.game.cast_mut();
        cast.limited = 0;
        cast.bombs_fall = 0;
        cast.load_mark = 0;
        cast.boulders_fall = 0;
        for address in [
            at::FLAG_IS_ANCILLA_TO_PICK_UP,
            at::INTRO_TIMES_PAL_FLASH,
            at::FLAG_BLOCK_LINK_MENU,
            at::LOADED_PICTURE_THEME,
            at::IS_ARCHER_OR_SHOVEL_GAME,
        ] {
            self.game.set_u8(address, 0);
        }
        self.game.clear_controller_kinds_reverse();
        for slot in (0..30).rev() {
            self.game.set_garnish_kind(slot, 0);
        }
    }
    pub fn sprite_reset_all_no_disable(&mut self) {
        let cast = self.game.cast_mut();
        cast.boulders_fall = 0;
        cast.switch_was_pulled = 0;
        cast.limited = 0;
        for address in [
            at::ANIMALS_LEAVING,
            at::SPRITE_ALERT_FLAG,
            at::LOADED_PICTURE_THEME,
            at::SORT_SPRITES_SETTING,
        ] {
            self.game.set_u8(address, 0);
        }
        if !self.game.quest().bomb_follower(self.game.companion().kind) {
            self.game.companion_mut().bomb_seconds = 0xfe;
        }
        self.in_every_group(|sprites, _| {
            sprites.game.residents_mut().forget_places();
        });
        self.game.residents_mut().forget_who_is_here();
        self.game.history_mut().recent_rooms.fill(0xffff);
    }
    pub fn sprite_reset_all(&mut self) {
        self.sprite_disable_all();
        self.sprite_reset_all_no_disable();
    }
    pub fn sprite_manually_set_death_flag_uw(&mut self, slot: usize) {
        if self.game.scene().indoors == 0
            || self.game.sprite(slot).deflection_bits() & 1 != 0
            || (self.game.sprite(slot).scratch_n() as i8) < 0
        {
            return;
        }
        let room = self.game.room().shown;
        let defeated = 1u16 << self.game.sprite(slot).scratch_n();
        let residents = self.game.residents_mut();
        residents.set_defeated(room, residents.defeated(room) | defeated);
    }
    pub fn dungeon_load_single_sprite(&mut self, slot: usize, source: &[u8]) -> usize {
        let y = source[0];
        let x = source[1];
        let kind = source[2];
        if kind == props::KEY && matches!(y, 0xfe | 0xfd) {
            let previous = slot.wrapping_sub(1);
            self.game
                .set_sprite_death_action(previous, if y == 0xfe { 1 } else { 2 });
            return previous;
        }
        if kind != props::KEY && x >= 0xe0 {
            self.dungeon_load_single_overlord(source);
            return slot.wrapping_sub(1);
        }
        let room = self.game.room().shown;
        if self.game.quest().sprite_stats(kind).deflection_bits & 1 == 0
            && self.game.residents().defeated(room) & (1u16 << slot) != 0
        {
            return slot;
        }
        self.game.set_sprite_state(slot, 8);
        self.game.cast_mut().counter = y;
        self.game.set_sprite_floor(slot, y >> 7);
        self.sprite_set_y(
            slot,
            (u16::from(y) << 4 & 0x1ff).wrapping_add(u16::from(self.game.cast().room_y_high) << 8),
        );
        self.game.cast_mut().temporary = x;
        self.sprite_set_x(
            slot,
            (u16::from(x) << 4 & 0x1ff).wrapping_add(u16::from(self.game.cast().room_x_high) << 8),
        );
        self.game.set_sprite_kind(slot, kind);
        self.game.cast_mut().counter = (self.game.cast().counter & 0x60) >> 2;
        self.game.set_sprite_subtype(
            slot,
            self.game.cast().counter | self.game.cast().temporary >> 5,
        );
        self.game.set_sprite_scratch_n(slot, slot as u8);
        self.game.set_sprite_death_action(slot, 0);
        slot
    }

    pub fn dungeon_load_single_overlord(&mut self, source: &[u8]) {
        let Some(slot) = self.alloc_overlord() else {
            return;
        };
        let y = source[0];
        let x = source[1];
        let kind = source[2];
        self.game.set_controller_kind(slot, kind);
        self.game.set_controller_floor(slot, y >> 7);
        let ypos =
            (u16::from(y) << 4 & 0x1ff).wrapping_add(u16::from(self.game.cast().room_y_high) << 8);
        self.game.set_controller_y_low(slot, ypos as u8);
        self.game.set_controller_y_high(slot, (ypos >> 8) as u8);
        let xpos =
            (u16::from(x) << 4 & 0x1ff).wrapping_add(u16::from(self.game.cast().room_x_high) << 8);
        self.game.set_controller_x_low(slot, xpos as u8);
        self.game.set_controller_x_high(slot, (xpos >> 8) as u8);
        self.game
            .set_controller_spawned_area(slot, self.game.area().region.to_le_bytes()[0]);
        self.game.set_controller_scratch_a(slot, 0);
        self.game.set_controller_scratch_c(slot, 0);
        let start = self.game.quest().overlord_start(kind);
        self.game.set_controller_timer(slot, start.timer);
        self.game.set_controller_x_low(
            slot,
            self.game
                .controller_x_low(slot)
                .wrapping_add_signed(start.indoor_x),
        );
    }

    pub fn dungeon_cache_trans_sprites(&mut self) {
        if self.game.scene().indoors == 0 {
            return;
        }
        self.game.cast_mut().shows_last_screen = self.game.scene().indoors;
        self.in_every_group(|sprites, _| {
            for slot in SpriteSlot::all().rev() {
                sprites.game.cache_sprite_for_transition(slot.index());
            }
        });
    }

    pub fn dungeon_load_sprites(&mut self) {
        let room = self.game.room().shown;
        self.game.cast_mut().room_y_high = ((room >> 3) as u8) & 0xfe;
        self.game.cast_mut().room_x_high = ((room as u8) & 0x0f) << 1;
        let source = self.hooks.dungeon_sprite_data(room).to_vec();
        if source.is_empty() {
            return;
        }
        self.game.drawing_mut().sorts = source[0];
        let mut slot = 0usize;
        let last = self.game.group_count() - 1;
        let mut group = self.game.enter_group(0);
        let mut number = 0;
        for entry in source[1..].as_chunks::<3>().0.iter() {
            if entry[0] == 0xff {
                break;
            }
            // Marks what the character before it carries.
            let is_note = entry[2] == 0xe4 && matches!(entry[0], 0xfe | 0xfd);
            let room = if number < last { FILLED_SLOTS } else { 16 };
            if last > 0 && slot == room && !is_note {
                if number == last {
                    break;
                }
                self.game.leave_group(group);
                number += 1;
                group = self.game.enter_group(number);
                slot = 0;
            }
            slot = self.dungeon_load_single_sprite(slot, entry).wrapping_add(1);
        }
        self.game.leave_group(group);
    }

    pub fn dungeon_reset_sprites(&mut self) {
        self.dungeon_cache_trans_sprites();
        self.game.hero_mut().lift_state = 0;
        self.game.hero_mut().carries = 0;
        self.sprite_disable_all();
        self.game.cast_mut().region_width = 0xffff;
        self.game.cast_mut().region_height = 0xffff;
        let room = self.game.room().shown;
        let found = self.game.history().recent_rooms.contains(&room);
        if !found {
            let rooms = &mut self.game.history_mut().recent_rooms;
            let evicted = rooms[3];
            rooms.rotate_right(1);
            rooms[0] = room;
            if evicted != 0xffff {
                self.in_every_group(|sprites, _| {
                    sprites.game.residents_mut().set_defeated(evicted, 0);
                });
            }
        }
        self.dungeon_load_sprites();
    }

    pub fn overworld_substitute_alternate_secret(&mut self) {
        const SECRET_VALUES: [u8; 16] = [1, 1, 1, 1, 15, 1, 1, 18, 16, 1, 1, 1, 17, 1, 1, 3];
        const SLOT_MASKS: [u8; 16] = [0, 0, 0, 0, 2, 0, 0, 8, 16, 0, 0, 0, 1, 0, 0, 0];
        if self.hooks.random_u8(&mut self.game) & 1 != 0 {
            return;
        }
        let active = (0..16)
            .filter(|&slot| {
                self.game.sprite(slot).state() != 0
                    && self.game.sprite(slot).kind() != props::PORTAL
            })
            .count();
        if active >= 4 || self.game.quest().is_raining(self.game.memory()) {
            return;
        }
        let counter = self.game.cast().next_secret;
        self.game.cast_mut().next_secret = counter.wrapping_add(1);
        let index = usize::from(
            (counter & 7)
                + if self.game.cast().in_second_world != 0 {
                    8
                } else {
                    0
                },
        );
        if self
            .game
            .quest()
            .ordinary_secrets(self.game.area().region.to_le_bytes()[0] & 0x3f)
            & SLOT_MASKS[index]
            == 0
        {
            at::put_low(SECRET_VALUES[index], &mut self.game.ground_mut().secret);
        }
    }

    pub fn sprite_overworld_proximity_motivated_load(&mut self, x: u16, y: u16) {
        let x_relative = x.wrapping_sub(self.game.cast().region_x);
        let y_relative = y.wrapping_sub(self.game.cast().region_y);
        if x_relative >= self.game.cast().region_width
            || y_relative >= self.game.cast().region_height
        {
            return;
        }
        let page = (((y_relative >> 8) as u8) * 4) | (x_relative >> 8) as u8;
        let cell = (y as u8 & 0xf0) | ((x >> 4) as u8 & 0x0f);
        self.overworld_load_proxima_sprite_if_alive(u16::from(page) << 8 | u16::from(cell));
    }

    pub fn overworld_load_proxima_sprite_if_alive(&mut self, block: u16) {
        let sprite_to_spawn = self.game.residents().living_at(block);
        if sprite_to_spawn == 0 {
            return;
        }
        if self.game.is_here(block) {
            return;
        }
        if sprite_to_spawn >= 0xf4 {
            let Some(slot) = self.alloc_overlord() else {
                return;
            };
            self.game.set_is_here(block, true);
            self.game.set_controller_source_position(slot, block);
            let kind = sprite_to_spawn.wrapping_sub(0xf3);
            self.game.set_controller_kind(slot, kind);
            let outdoor_x = self.game.quest().overlord_start(kind).outdoor_x;
            self.game
                .set_controller_x_low(slot, ((block << 4) as u8).wrapping_add_signed(outdoor_x));
            self.game.set_controller_y_low(slot, block as u8 & 0xf0);
            self.game.set_controller_x_high(
                slot,
                ((block >> 8) as u8 & 3).wrapping_add((self.game.cast().region_x >> 8) as u8),
            );
            self.game.set_controller_y_high(
                slot,
                ((block >> 10) as u8).wrapping_add((self.game.cast().region_y >> 8) as u8),
            );
            self.game.set_controller_floor(slot, 0);
            self.game
                .set_controller_spawned_area(slot, self.game.area().region.to_le_bytes()[0]);
            self.game.set_controller_scratch_a(slot, 0);
            self.game.set_controller_timer(slot, 0);
            self.game.set_controller_scratch_c(slot, 0);
        } else {
            for number in 0..self.game.group_count() {
                let group = self.game.enter_group(number);
                let free = self.overworld_alloc_sprite(sprite_to_spawn.wrapping_sub(1));
                if let Some(slot) = free {
                    self.place_outdoor_sprite(slot, block, sprite_to_spawn);
                }
                self.game.leave_group(group);
                if free.is_some() {
                    break;
                }
            }
        }
    }

    pub(super) fn place_outdoor_sprite(&mut self, slot: usize, block: u16, sprite_to_spawn: u8) {
        self.game.set_is_here(block, true);
        self.game.set_sprite_scratch_n_word(slot, block);
        self.game
            .set_sprite_kind(slot, sprite_to_spawn.wrapping_sub(1));
        self.game.set_sprite_state(slot, 8);
        self.game.set_sprite_x_low(slot, (block << 4) as u8 & 0xf0);
        self.game.set_sprite_y_low(slot, block as u8 & 0xf0);
        self.game.set_sprite_x_high(
            slot,
            ((block >> 8) as u8 & 3).wrapping_add((self.game.cast().region_x >> 8) as u8),
        );
        self.game.set_sprite_y_high(
            slot,
            ((block >> 10) as u8).wrapping_add((self.game.cast().region_y >> 8) as u8),
        );
        self.game.set_sprite_floor(slot, 0);
        self.game.set_sprite_subtype(slot, 0);
        self.game.set_sprite_death_action(slot, 0);
    }

    pub fn sprite_activate_when_proximal(&mut self) {
        let direction = self.game.camera().last_step[0x1];
        if direction == 0 {
            return;
        }
        let extension = self.game.side_reach(0x40);
        let x = self
            .game
            .camera()
            .back_x
            .wrapping_add(if (direction as i8) < 0 {
                0u16.wrapping_sub(0x10 + extension)
            } else {
                0x110 + extension
            });
        let (above, below) = (self.game.reach_above(), self.game.reach_below());
        let top = self.game.camera().back_y;
        let mut y = top.wrapping_sub(0x30 + above);
        for _ in 0..22 + (above + below).div_ceil(16) {
            self.sprite_overworld_proximity_motivated_load(x, y);
            y = y.wrapping_add(16);
        }
    }

    pub fn sprite_activate_when_proximal_big(&mut self) {
        let direction = self.game.camera().last_step[0];
        if direction == 0 {
            return;
        }
        let extension = self.game.side_reach(0x40);
        let mut x = self.game.camera().back_x.wrapping_sub(0x30 + extension);
        let y = self
            .game
            .camera()
            .back_y
            .wrapping_add(if (direction as i8) < 0 {
                0xfff0 - self.game.reach_above()
            } else {
                0x110 + self.game.reach_below()
            });
        for _ in 0..=(21 + (extension >> 3)) {
            self.sprite_overworld_proximity_motivated_load(x, y);
            x = x.wrapping_add(16);
        }
    }

    pub fn sprite_proximity_activation(&mut self) {
        if self.game.scene().step != 0 {
            self.sprite_activate_when_proximal();
            self.sprite_activate_when_proximal_big();
        } else {
            if self.game.cast().looks_down_list & 1 == 0 {
                self.sprite_activate_when_proximal();
            } else {
                self.sprite_activate_when_proximal_big();
            }
            self.game.cast_mut().looks_down_list = self.game.cast().looks_down_list.wrapping_add(1);
        }
    }

    pub fn sprite_activate_all_proxima(&mut self) {
        let saved_scroll = self.game.camera().back_x;
        let saved_direction = self.game.camera().last_step[0x1];
        self.game.camera_mut().last_step[0x1] = 0xff;
        let extension = self.game.side_reach(0x40);
        self.game.camera_mut().back_x = saved_scroll.wrapping_sub(extension);
        for _ in 0..=(21 + (extension >> 3)) {
            self.sprite_activate_when_proximal();
            self.game.camera_mut().back_x = self.game.camera().back_x.wrapping_add(16);
        }
        self.game.camera_mut().last_step[0x1] = saved_direction;
        self.game.camera_mut().back_x = saved_scroll;
    }

    pub fn overworld_load_sprites(&mut self) {
        let area = self.game.area().region;
        self.game.cast_mut().region_x = (area & 7) << 9;
        self.game.cast_mut().region_y = ((area & 0x3f) >> 2 & 0x0e) << 8;
        let size =
            u16::from(self.game.quest().world_layout().sprite_sizes[usize::from(area as u8)]) << 8;
        self.game.cast_mut().region_width = size;
        self.game.cast_mut().region_height = size;
        let source = self.hooks.overworld_sprite_data(&self.game, area).to_vec();
        for entry in source.as_chunks::<3>().0.iter() {
            if entry[0] == 0xff {
                break;
            }
            if entry[2] == 0xf4 {
                self.game.cast_mut().boulders_fall = self.game.cast().boulders_fall.wrapping_add(1);
                continue;
            }
            let page_y = (entry[0] >> 4) << 2;
            let page = (entry[1] >> 4).wrapping_add(page_y);
            let cell = (entry[1] & 0x0f) | entry[0] << 4;
            let block = u16::from_le_bytes([cell, page]);
            let number = entry[2].wrapping_add(1);
            self.game.residents_mut().set_living_at(block, number);
        }
    }

    pub fn sprite_overworld_reload_all_just_load(&mut self) {
        self.sprite_reset_all_no_disable();
        self.overworld_load_sprites();
        self.sprite_activate_all_proxima();
    }

    pub fn sprite_reload_all_overworld(&mut self) {
        self.sprite_disable_all();
        self.sprite_overworld_reload_all_just_load();
    }
    pub(super) fn alloc_overlord(&self) -> Option<usize> {
        self.game.controllers().find_free()
    }
    pub(super) fn overworld_alloc_sprite(&self, kind: u8) -> Option<usize> {
        let top = self.game.quest().character_rules(kind).last_outdoor_slot;
        (0..=top).rev().find(|&i| {
            self.game.sprite(i).state() == 0
                || self.game.character_rules(i).yields_slot && self.game.sprite(i).scratch_c() != 0
        })
    }
}
