//! The map of a dungeon.

use super::*;

impl<R: MessagingRuntime> Messaging<'_, '_, '_, '_, R> {
    pub fn dungeon_map(&mut self) {
        let state = self.game.area().load_step;
        match state {
            0 => self.dungeon_map_backup(),
            1 => self.dungeon_map_draw(),
            2 => self.dungeon_map_lighten(),
            3 => self.dungeon_map_handle_input_and_sprites(),
            4 => self.dungeon_map_slide(),
            5 => self.dungeon_map_fade(),
            6 | 7 => self.runtime.dungeon_map_step(self.game, state),
            8 => self.dungeon_map_restore(),
            _ => {}
        }
    }
    pub(super) fn palace(&self) -> usize {
        usize::from(self.game.room().dungeon >> 1)
    }
    pub(super) fn dungeon_facts(&self) -> DungeonFacts {
        self.game.quest().dungeon_facts(self.palace())
    }
    pub fn dungeon_map_draw(&mut self) {
        match self.game.menu().map_step {
            0 => self.runtime.dungeon_map_prepare_graphics(self.game),
            1 => self.dungeon_map_draw_level(),
            2 => self.dungeon_map_draw_floors_backdrop(),
            3 => self.dungeon_map_draw_rooms(),
            4 => self.dungeon_map_draw_room_markers(),
            _ => {}
        }
    }

    pub(super) fn dungeon_map_draw_rooms(&mut self) {
        self.game.maps_mut().is_scrolling = 0;
        self.game.maps_mut().marker_row = 0;
        let lowest_floor = 0u8.wrapping_sub((self.dungeon_facts().floors & 0xf) as u8);
        let dungeon_floor = self.game.get_u16(at::DUNG_CUR_FLOOR.unbounded());
        if dungeon_floor != u16::from(lowest_floor) {
            self.game.menu_mut().map_floor = dungeon_floor & 0xff;
        } else {
            self.game.menu_mut().map_floor = dungeon_floor.wrapping_add(1);
            self.game.maps_mut().marker_row = 2;
        }
        self.dungeon_map_draw_floor_numbers(0, !0x1000);
        self.dungeon_map_draw_border(0, !0x1000);
        self.dungeon_map_draw_layout(0);
        at::put_low(
            self.game.menu().map_floor.to_le_bytes()[0].wrapping_sub(1),
            &mut self.game.menu_mut().map_floor,
        );
        self.dungeon_map_draw_floor_numbers(0x300, !0x1000);
        self.dungeon_map_draw_border(0x300, !0x1000);
        self.dungeon_map_draw_layout(0x300);
        self.game.menu_mut().map_floor = self.game.menu().map_floor.wrapping_add(1);
        self.game.work_mut().map_part = 0;
        self.game.work_mut().map_buttons = 0;
        self.game.display_mut().pending_picture_job = 8;
        at::put_low(0x22, &mut self.game.display_mut().picture_target);
        self.game.menu_mut().map_step = self.game.menu().map_step.wrapping_add(1);
    }

    pub(super) fn dungeon_map_draw_layout(&mut self, pd: u16) {
        for row in 0..5 {
            let offset = usize::from((292 + 128 * row as u16 + pd) & 0xfff) >> 1;
            self.dungeon_map_draw_row(row, offset);
        }
    }

    pub(super) fn dungeon_map_draw_row(&mut self, row: usize, mut offset: usize) {
        let palace = self.palace();
        let t5 = self.dungeon_facts().floors;
        let mask = UPPER_BITMASKS[palace];
        let floor =
            usize::from(self.game.menu().map_floor.to_le_bytes()[0].wrapping_add((t5 & 0xf) as u8));
        let layout = crate::content::asset_file::packed_array_entry(
            self.assets.dungeon_map_floor_layout,
            palace,
        )
        .expect("dungeon map floor layout");
        for column in 0..5 {
            let room = layout[floor * 25 + row * 5 + column];
            let (room_flags, info) = if room == 0xf {
                (0, 0x51)
            } else {
                let flags = self.game.history().rooms[usize::from(room)] as u8 & 0xf;
                let mut count = 0usize;
                let mut index = 0usize;
                while layout[index] != room {
                    count += usize::from(layout[index] != 0xf);
                    index += 1;
                }
                (
                    flags,
                    usize::from(
                        self.get_other_dungmap_info(count)
                            .expect("dungeon map tile info"),
                    ),
                )
            };
            let tiles = Self::dungeon_room_quadrants(
                info as u8,
                room_flags,
                self.game.pack().maps & mask != 0,
            );
            let address = offset * 2;
            self.game.picture_store_mut().set_tile(address, tiles[0]);
            self.game
                .picture_store_mut()
                .set_tile(address + 2, tiles[1]);
            self.game
                .picture_store_mut()
                .set_tile(address + 0x40, tiles[2]);
            self.game
                .picture_store_mut()
                .set_tile(address + 0x42, tiles[3]);
            offset += 2;
        }
    }
    pub fn dungeon_map_draw_level(&mut self) {
        let i = self.dungeon_facts().name_icon;
        if i >= 0 {
            let i = i as usize;
            self.game.edits_mut().queue_mut()[32] = 0xff;
            self.game.edits_mut().set_word(14, DUNG_TAB1[i]);
            self.game.edits_mut().set_word(30, DUNG_TAB2[i]);
            for j in (0..14).rev() {
                self.game.edits_mut().queue_mut()[j] = DUNG_TAB3[j];
                self.game.edits_mut().queue_mut()[j + 16] = DUNG_TAB4[j];
            }
            self.game.display_mut().pending_map_stripes = 1;
        }
        self.game.menu_mut().map_step = self.game.menu().map_step.wrapping_add(1);
    }
    pub fn dungeon_map_draw_floors_backdrop(&mut self) {
        let t5 = self.dungeon_facts().floors;
        let mut offs = 0usize;
        if t5 & 0x100 != 0 {
            for value in DUNG_TAB6 {
                self.game.edits_mut().set_word(offs * 2, value);
                offs += 1;
            }
            let mut address = 0x1123u16;
            for _ in 0..16 {
                self.game
                    .edits_mut()
                    .set_word(offs * 2, address.swap_bytes());
                self.game.edits_mut().set_word((offs + 1) * 2, 0xe40);
                self.game.edits_mut().set_word((offs + 2) * 2, 0x1b2e);
                address = address.wrapping_add(0x20);
                offs += 3;
            }
        }
        let low = t5 as u8;
        let ix = if low >= 0x50 {
            usize::from((low >> 4) - 4)
        } else if t5 & 0xf >= 5 {
            usize::from(t5 & 0xf)
        } else {
            0
        };
        let org = DUNG_TAB7[ix];
        let mut address = org;
        let mut j = 0usize;
        loop {
            self.game
                .edits_mut()
                .set_word(offs * 2, address.swap_bytes());
            self.game.edits_mut().set_word((offs + 1) * 2, 0xe40);
            self.game.edits_mut().set_word(
                (offs + 2) * 2,
                DUNG_TAB8[j] + if t5 & 0x200 != 0 { 0x400 } else { 0 },
            );
            offs += 3;
            if j != 6 {
                j += 1
            }
            address = address.wrapping_add(0x20);
            if address >= 0x1360 {
                break;
            }
        }
        self.game.edits_mut().set_length((offs * 2) as u16);
        offs = self.dungeon_map_build_floor_boxes(t5 as u8, org, offs);
        self.game.edits_mut().queue_mut()[offs * 2] = 0xff;
        self.game.menu_mut().map_step = self.game.menu().map_step.wrapping_add(1);
        self.game.display_mut().pending_map_stripes = 1;
    }
    pub(super) fn dungeon_map_build_floor_boxes(
        &mut self,
        t5: u8,
        mut address: u16,
        mut offs: usize,
    ) -> usize {
        let n = usize::from((t5 & 0xf) + (t5 >> 4));
        address = address
            .wrapping_sub(0x3e)
            .wrapping_add(u16::from(t5 & 0xf) * 0x40);
        for _ in 0..n {
            for half in 0..2 {
                self.game
                    .edits_mut()
                    .set_word(offs * 2, address.swap_bytes());
                self.game.edits_mut().set_word((offs + 1) * 2, 0x700);
                offs += 2;
                for &tile in DUNG_TAB9.iter().skip(half * 4).take(4) {
                    self.game.edits_mut().set_word(offs * 2, tile);
                    offs += 1;
                }
                if half == 0 {
                    address = address.wrapping_add(0x20)
                }
            }
            address = address.wrapping_sub(0x60);
        }
        self.game.edits_mut().set_length((offs * 2) as u16);
        offs
    }
    pub fn dungeon_map_draw_border(&mut self, pd: u16, mask: u16) {
        for i in 0..4 {
            let p = usize::from((DUNG_TAB10[i] + pd) & 0xfff);
            self.game
                .picture_store_mut()
                .set_tile(p, DUNG_TAB11[i] & mask);
        }
        for i in 0..2 {
            for j in (0..20).step_by(2) {
                let p = usize::from((DUNG_TAB12[i] + pd + j) & 0xfff);
                self.game
                    .picture_store_mut()
                    .set_tile(p, DUNG_TAB13[i] & mask);
            }
        }
        for i in 0..2 {
            for j in (0..0x280).step_by(0x40) {
                let p = usize::from((DUNG_TAB14[i] + pd + j) & 0xfff);
                self.game
                    .picture_store_mut()
                    .set_tile(p, DUNG_TAB15[i] & mask);
            }
        }
    }
    pub fn dungeon_map_draw_floor_numbers(&mut self, pd: u16, mask: u16) {
        let mut p = 0xdeu16;
        loop {
            let q = usize::from((p + pd) & 0xfff);
            self.game.picture_store_mut().set_tile(q, 0xf00);
            self.game.picture_store_mut().set_tile(q + 2, 0xf00);
            p += 0x40;
            if p == 0x39e {
                break;
            }
        }
        let q = usize::from((0x35e + pd) & 0xfff);
        let floor = self.game.menu().map_floor.to_le_bytes()[0];
        let a = if floor & 0x80 != 0 {
            0x1f1c
        } else {
            DUNG_TAB16[usize::from(floor & 0xf)]
        };
        let b = if floor & 0x80 != 0 {
            DUNG_TAB16[usize::from(!floor & 0xf)]
        } else {
            0x1f1d
        };
        self.game.picture_store_mut().set_tile(q, a & mask);
        self.game.picture_store_mut().set_tile(q + 2, b & mask);
    }
    #[must_use]
    pub fn dungeon_room_quadrants(yv: u8, room_flags: u8, has_map: bool) -> [u16; 4] {
        let mut out = [0; 4];
        for quadrant in 0..4 {
            let original = DUNG_TAB23[usize::from(yv) * 4 + quadrant];
            let door_bit = 8 >> quadrant;
            let modifier = if original != 0xb00 && room_flags & door_bit == 0 {
                if original & 0x1000 == 0 {
                    0x400
                } else if has_map {
                    out[quadrant] = (original & !0x1c00) | 0xc00;
                    continue;
                } else {
                    0
                }
            } else {
                0
            };
            out[quadrant] = if has_map || room_flags & door_bit != 0 {
                original.wrapping_add(modifier)
            } else {
                0xb00
            };
        }
        out
    }
    pub fn dungeon_map_backup(&mut self) {
        let a = self.game.display().brightness.wrapping_sub(1);
        self.game.display_mut().brightness = a;
        if a != 0 {
            return;
        }
        self.game.display_mut().mosaic = 3;
        self.game.returns_mut().covered.raster_effects = self.game.display().raster_effects;
        self.game.display_mut().brightness = 0x80;
        self.game.display_mut().raster_effects = 0;
        self.game.area_mut().load_step = 1;
        self.game.menu_mut().map_step = 0;
        self.game.display_mut().tint_red = 0x20;
        self.game.display_mut().tint_green = 0x40;
        self.game.display_mut().tint_blue = 0x80;
        self.game.drawing_mut().hero_picture = 0x250;
        let colors = self.game.colors_mut();
        colors.kept = colors.shown;
        self.game.returns_mut().covered.shake_x = self.game.camera().shake_x;
        self.game.returns_mut().covered.shake_y = self.game.camera().shake_y;
        self.game.camera_mut().shake_x = 0;
        self.game.camera_mut().shake_y = 0;
        self.game.cover_view();
        self.game.returns_mut().covered.blend = self.game.get_u16(at::BLEND_CONTROL);
        self.game.display_mut().blend_control = 2;
        self.game.display_mut().blend_mode = 0x20;
        for i in 0..2048 {
            self.game.picture_store_mut().set_tile(i * 2, 0x300);
        }
        self.game.sounds_mut().effect_b = 16;
        self.game.sounds_mut().song = 0xf2;
    }
    pub fn dungeon_map_lighten(&mut self) {
        let a = self.game.display().brightness.wrapping_add(1);
        self.game.display_mut().brightness = a;
        if a == 15 {
            self.game.area_mut().load_step = 3
        }
    }
    pub fn dungeon_map_handle_input(&mut self) {
        if self.did_press_button_for_map() {
            self.game.area_mut().load_step = self.game.area().load_step.wrapping_add(2);
            self.game.menu_mut().map_step = 0;
            return;
        }
        self.dungeon_map_floor_select();
        if self.game.maps().is_scrolling != 0 {
            self.dungeon_map_scroll_floors()
        }
    }
    pub fn dungeon_map_floor_select(&mut self) {
        let t5 = self.dungeon_facts().floors;
        let up = (t5 >> 4) as u8 & 15;
        let down = t5 as u8 & 15;
        if up.wrapping_add(down) < 3
            || self.game.maps().is_scrolling != 0
            || self.game.buttons().held & 12 == 0
        {
            return;
        }
        let input = self.game.buttons().held;
        let mut floor = u16::from(self.game.menu().map_floor.to_le_bytes()[0]);
        self.game.menu_mut().map_floor = floor;
        let mut r6 = self.game.work().map_part;
        if input & 8 != 0 {
            // Without floors above, nothing stops the way up.
            if up.checked_sub(1).map(u16::from) == Some(floor) {
                return;
            }
            floor = floor.wrapping_add(1);
            r6 = r6.wrapping_sub(0x300) & 0xfff;
        } else {
            if u16::from(1u8.wrapping_sub(down)) == floor {
                return;
            }
            floor = floor.wrapping_sub(2);
            r6 = r6.wrapping_add(0x600) & 0xfff;
        }
        self.game.menu_mut().map_floor = floor;
        self.dungeon_map_draw_floor_numbers(r6, !0x1000);
        self.dungeon_map_draw_border(r6, !0x1000);
        self.dungeon_map_draw_layout(r6);
        self.game.maps_mut().is_scrolling = self.game.maps().is_scrolling.wrapping_add(1);
        self.game.work_mut().map_buttons = u16::from(input);
        let x = usize::from((input >> 3) & 1);
        self.game.maps_mut().scrolls_to =
            self.game.camera().back_y.wrapping_add([0x60u16, 0xffa0][x]);
        if x == 0 {
            r6 = r6.wrapping_sub(0x300) & 0xfff;
            self.game.menu_mut().map_floor = floor.wrapping_add(1);
        }
        self.game.work_mut().map_part = r6;
        self.game.display_mut().pending_picture_job = 8;
    }
    pub fn dungeon_map_scroll_floors(&mut self) {
        let x = usize::from((self.game.work().map_buttons >> 3) & 1);
        let delta = [-4i16, 4][x];
        let scroll = [4i16, -4][x];
        self.game.maps_mut().hero_y =
            (self.game.maps().hero_y.cast_signed().wrapping_add(delta)).cast_unsigned();
        self.game.work_mut().part_offset =
            i16::to_le_bytes(i16::from_le_bytes(self.game.work().part_offset).wrapping_add(delta));
        self.game.camera_mut().back_y =
            (self.game.camera().back_y.cast_signed().wrapping_add(scroll)).cast_unsigned();
        if self.game.camera().back_y == self.game.maps().scrolls_to {
            self.game.maps_mut().is_scrolling = 0
        }
    }
    pub fn dungeon_map_slide(&mut self) {
        let d = self.game.maps().scrolls_to;
        self.game.camera_mut().back_y = self.game.camera().back_y.wrapping_add(d);
        self.game.maps_mut().hero_y = self.game.maps().hero_y.wrapping_sub(d);
        let n = self.game.menu().bottle_row.wrapping_sub(1);
        self.game.menu_mut().bottle_row = n;
        if n == 0 {
            self.game.area_mut().load_step = self.game.area().load_step.wrapping_sub(1)
        }
    }
    pub fn dungeon_map_fade(&mut self) {
        let a = self.game.display().brightness.wrapping_sub(1);
        self.game.display_mut().brightness = a;
        if a != 0 {
            return;
        }
        self.game.display_mut().brightness = 0x80;
        self.game.display_mut().raster_effects = 0;
        self.game.area_mut().load_step = self.game.area().load_step.wrapping_add(1);
        self.game
            .set_u16(at::BLEND_CONTROL, self.game.returns().covered.blend);
        self.game.uncover_view();
        self.game.camera_mut().shake_x = self.game.returns().covered.shake_x;
        self.game.camera_mut().shake_y = self.game.returns().covered.shake_y;
        self.game.display_mut().colors_changed = self.game.display().colors_changed.wrapping_add(1);
    }
    pub fn dungeon_map_restore(&mut self) {
        let a = self.game.display().brightness.wrapping_add(1);
        self.game.display_mut().brightness = a;
        if a != 15 {
            return;
        }
        self.game.scene_mut().module = self.game.scene().interrupted;
        self.game.scene_mut().step = 0;
        self.game.area_mut().load_step = 0;
        self.game.scene_mut().substep = 0;
        self.game.display_mut().raster_effects = self.game.returns().covered.raster_effects;
    }
    pub fn dungeon_map_draw_floor_number_objects(&mut self, mut sprite: usize) -> usize {
        let t5 = self.dungeon_facts().floors;
        let mut above = (t5 >> 4) as u8 & 15;
        let below = t5 as u8 & 15;
        let mut row = 7usize;
        if above.wrapping_add(below) != 8 && above < 4 {
            row = 6;
            let mut i = 3u8;
            while i != 0 && i != above {
                row -= 1;
                i -= 1
            }
            if below >= 5 {
                let mut i = 5u8;
                while i != below && below != 8 {
                    row += 1;
                    i += 1
                }
            }
        }
        let mut y = DUNG_TAB33[row].wrapping_add(1);
        above = above.wrapping_sub(1);
        let end = 0u8.wrapping_sub(below);
        loop {
            let (left, right) = if above & 0x80 != 0 {
                (0x1c, DUNG_TAB34[usize::from(above ^ 0xff)])
            } else {
                (DUNG_TAB34[usize::from(above)], 0x1d)
            };
            crate::drawing::cel::set_plain(self.game, sprite, 0x30, y, left, 0x3d, 0);
            crate::drawing::cel::set_plain(self.game, sprite + 1, 0x38, y, right, 0x3d, 0);
            sprite += 2;
            y = y.wrapping_add(16);
            let old = above;
            above = above.wrapping_sub(1);
            if old == end {
                break;
            }
        }
        sprite
    }

    // C entry-point spellings.  Keeping these small forwarding methods is
    // useful for differential traces: a C symbol has one unambiguous Rust
    // landing point even when the idiomatic implementation above has a
    // shorter name.
    pub fn get_dungmap_floor_layout(&self) -> Option<&[u8]> {
        crate::content::asset_file::packed_array_entry(
            self.assets.dungeon_map_floor_layout,
            self.palace(),
        )
    }
    pub fn get_other_dungmap_info(&self, count: usize) -> Option<u8> {
        crate::content::asset_file::packed_array_entry(self.assets.dungeon_map_info, self.palace())?
            .get(count)
            .copied()
    }
    pub fn dung_map_4(&mut self) {
        self.dungeon_map_slide();
    }

    pub fn module0e_03_dungeon_map(&mut self) {
        self.dungeon_map();
    }
    pub fn module0e_03_01_draw_map(&mut self) {
        self.dungeon_map_draw();
    }
    pub fn module0e_03_01_00_prep_map_graphics(&mut self) {
        self.runtime.dungeon_map_prepare_graphics(self.game);
    }
    pub fn module0e_03_01_01_draw_level(&mut self) {
        self.dungeon_map_draw_level();
    }
    pub fn module0e_03_01_02_draw_floors_backdrop(&mut self) {
        self.dungeon_map_draw_floors_backdrop();
    }
    pub fn dungeon_map_build_floor_list_boxes(
        &mut self,
        t5: u8,
        address: u16,
        offset: usize,
    ) -> usize {
        self.dungeon_map_build_floor_boxes(t5, address, offset)
    }
    pub fn module0e_03_01_03_draw_rooms(&mut self) {
        self.dungeon_map_draw_rooms();
    }
    pub fn dungeon_map_draw_border_for_rooms(&mut self, pd: u16, mask: u16) {
        self.dungeon_map_draw_border(pd, mask);
    }
    pub fn dungeon_map_draw_floor_numbers_by_room(&mut self, pd: u16, mask: u16) {
        self.dungeon_map_draw_floor_numbers(pd, mask);
    }
    pub fn dungeon_map_draw_dungeon_layout(&mut self, pd: u16) {
        self.dungeon_map_draw_layout(pd);
    }
    pub fn dungeon_map_draw_single_row_of_rooms(&mut self, row: usize, offset: usize) {
        self.dungeon_map_draw_row(row, offset);
    }
    pub fn dungeon_map_draw_room_markers(&mut self) {
        let palace = self.palace();
        let low_floors = (self.dungeon_facts().floors & 0xf) as u8;
        let floor = usize::from(low_floors.wrapping_add(self.game.room().floor));
        let mut room = self.game.room().number;
        room = self.game.quest().room_on_map(room);
        let layout = crate::content::asset_file::packed_array_entry(
            self.assets.dungeon_map_floor_layout,
            palace,
        )
        .expect("dungeon map floor layout");
        let current_floor = &layout[floor * 25..floor * 25 + 25];
        let position = current_floor
            .iter()
            .position(|&value| value == room as u8)
            .unwrap_or(25);
        let x = ((position % 5) * 16) as u8;
        let y = ((position / 5) * 16) as u8;
        let marker_x = x
            .wrapping_add(0x90)
            .wrapping_add(((self.game.hero().x & 0x1e0) >> 5) as u8);
        self.game.maps_mut().hero_x = u16::from(marker_x);
        self.game.maps_mut().hero_floor_y = u16::from(y);
        let marker_y = y
            .wrapping_add(DUNG_TAB24[usize::from(self.game.maps().marker_row >> 1)] as u8)
            .wrapping_add(((self.game.hero().y & 0x1e0) >> 5) as u8);
        self.game.maps_mut().hero_y = u16::from(marker_y);

        let boss_floor =
            usize::from(low_floors.wrapping_add(self.dungeon_facts().boss_floor as u8));
        let boss_layout = &layout[boss_floor * 25..boss_floor * 25 + 25];
        let boss_room = self.dungeon_facts().boss_room as u8;
        let boss_position = boss_layout
            .iter()
            .rposition(|&value| value != 0xf && value == boss_room);
        // Without a boss room the marker ends up one row above the first.
        let (boss_x, boss_y) = boss_position.map_or((0x40, 0xf0), |position| {
            ((position % 5 * 16) as u16, (position / 5 * 16) as u16)
        });
        self.game.work_mut().drawn_at = u16::to_le_bytes(boss_x);
        self.game.work_mut().part_offset = u16::to_le_bytes(
            boss_y
                .wrapping_add_signed(
                    i16::from(
                        self.game.menu().map_floor.to_le_bytes()[0]
                            .wrapping_sub(self.dungeon_facts().boss_floor as u8)
                            as i8,
                    ) * 0x60,
                )
                .wrapping_add(DUNG_TAB24[0]),
        );
        self.game.area_mut().load_step = self.game.area().load_step.wrapping_add(1);
        self.game.display_mut().brightness = 0;
        self.game.menu_mut().map_step = 0;
    }
    pub fn dungeon_map_handle_input_and_sprites(&mut self) {
        self.dungeon_map_handle_input();
        self.dungeon_map_draw_sprites();
    }
    pub fn want_exit_dungeon_map(&self) -> bool {
        self.did_press_button_for_map()
    }
    pub fn dungeon_map_handle_movement_input(&mut self) {
        self.dungeon_map_floor_select();
        if self.game.maps().is_scrolling != 0 {
            self.dungeon_map_scroll_floors();
        }
    }
    pub fn dungeon_map_handle_floor_select(&mut self) {
        self.dungeon_map_floor_select();
    }
    pub fn dungeon_map_draw_sprites(&mut self) {
        let low_floors = (self.dungeon_facts().floors & 0xf) as u8;
        let floor = low_floors.wrapping_add(self.game.room().floor);
        let mut sprite = 0;
        self.dungeon_map_draw_link_pointing(sprite, low_floors, floor);
        sprite += 1;
        let mut marker = 0;
        loop {
            sprite = self.dungeon_map_draw_location_marker(sprite, marker);
            marker += 1;
            if sprite == 9 {
                break;
            }
        }
        sprite = self.dungeon_map_draw_blinking_indicator(sprite);
        sprite = self.dungeon_map_draw_boss_icon(sprite);
        let _ = self.dungeon_map_draw_floor_number_objects(sprite);
        self.dungeon_map_draw_floor_blinker();
    }
    pub fn dungeon_map_draw_link_pointing(&mut self, sprite: usize, r2: u8, mut r3: u8) {
        let t5 = self.dungeon_facts().floors as u8;
        if 4u8.wrapping_sub(r2) < 0x80 {
            r3 = r3.wrapping_add(4u8.wrapping_sub(r2));
            let excess = (t5 >> 4).wrapping_sub(4);
            if excess < 0x80 {
                r3 = r3.wrapping_sub(excess);
            }
        }
        crate::drawing::cel::set_plain(
            self.game,
            sprite,
            0x19,
            DUNG_TAB33[usize::from(r3)].wrapping_sub(4),
            0,
            if self.game.look().is_swapped != 0 {
                0x30
            } else {
                0x3e
            },
            2,
        );
    }
    pub fn dungeon_map_draw_blinking_indicator(&mut self, sprite: usize) -> usize {
        let y = if self.game.maps().hero_y < 256 {
            self.game.maps().hero_y.to_le_bytes()[0]
        } else {
            0xf0
        };
        crate::drawing::cel::set_plain(
            self.game,
            sprite,
            self.game.maps().hero_x.to_le_bytes()[0].wrapping_sub(3),
            y.wrapping_sub(3),
            0x34,
            DUNG_TAB38[usize::from((self.game.scene().frame >> 2) & 3)],
            0,
        );
        sprite + 1
    }
    pub fn dungeon_map_draw_location_marker(&mut self, sprite: usize, marker: u16) -> usize {
        let base_x = self.game.maps().hero_x.to_le_bytes()[0] & 0xf0;
        let base_y = self.game.maps().hero_floor_y.to_le_bytes()[0]
            .wrapping_add(DUNG_TAB24[marker as usize] as u8);
        for i in (0..4).rev() {
            let mut frame = usize::from((self.game.scene().frame >> 2) & 1);
            if self.game.maps().hero_y.to_le_bytes()[0].wrapping_add(1) & 0xf0
                == base_y.wrapping_add(1)
                && self.game.maps().hero_y < 256
            {
                frame += 2;
            }
            crate::drawing::cel::set_plain(
                self.game,
                sprite + (3 - i),
                base_x.wrapping_add_signed(DUNG_TAB29[i]),
                base_y.wrapping_add_signed(DUNG_TAB30[i]),
                0,
                DUNG_TAB32[frame] | DUNG_TAB31[i],
                2,
            );
        }
        sprite + 4
    }
    pub fn dungeon_map_draw_floor_blinker(&mut self) {
        let mut floor = self.game.menu().map_floor.to_le_bytes()[0];
        let t5 = self.dungeon_facts().floors as u8;
        let mut flag = usize::from(((t5 >> 4) & 0xf).wrapping_add(t5 & 0xf) != 1);
        floor = floor.wrapping_sub(flag as u8);
        let mut row;
        let mut count = flag;
        loop {
            row = floor.wrapping_add(t5 & 0xf);
            let below = 4u8.wrapping_sub(t5 & 0xf);
            if below < 0x80 {
                row = row.wrapping_add(below);
                let above = (t5 >> 4).wrapping_sub(4);
                if above < 0x80 {
                    row = row.wrapping_sub(above);
                }
            }
            floor = floor.wrapping_add(1);
            if count == 0 {
                break;
            }
            count -= 1;
        }
        if self.game.scene().frame & 0x10 == 0 {
            return;
        }
        let y = DUNG_TAB33[usize::from(row)].wrapping_sub(4);
        loop {
            let mut x = 40u8;
            let sprite = 0x40 + DUNG_TAB35[flag];
            for i in (0..4).rev() {
                let flags = 0x3d | if i == 0 { 0x40 } else { 0 };
                crate::drawing::cel::set_plain(
                    self.game,
                    sprite + (3 - i),
                    x,
                    y.wrapping_add((flag * 16) as u8),
                    DUNG_TAB36[i],
                    flags,
                    0,
                );
                crate::drawing::cel::set_plain(
                    self.game,
                    sprite + (3 - i) + 4,
                    x,
                    y.wrapping_add((flag * 16 + 8) as u8),
                    DUNG_TAB36[i],
                    flags | 0x80,
                    0,
                );
                x = x.wrapping_add(8);
            }
            if flag == 0 {
                break;
            }
            flag -= 1;
        }
    }
    pub fn dungeon_map_draw_boss_icon(&mut self, sprite: usize) -> usize {
        let palace = self.palace();
        if self.game.history().rooms[usize::from(self.dungeon_facts().boss_room)] & 0x800 != 0
            || self.game.pack().compasses & UPPER_BITMASKS[palace] == 0
            || self.dungeon_facts().boss_floor < 0
        {
            return sprite;
        }
        let sprite = self.dungeon_map_draw_boss_icon_by_floor(sprite);
        if self.game.scene().frame & 0xf >= 10 {
            return sprite;
        }
        let xy = self.dungeon_facts().boss_offset as u16;
        crate::drawing::cel::set_plain(
            self.game,
            sprite,
            (xy >> 8)
                .wrapping_add(u16::from_le_bytes(self.game.work().drawn_at))
                .wrapping_add(0x90) as u8,
            if u16::from_le_bytes(self.game.work().part_offset) < 256 {
                (xy as u8).wrapping_add(self.game.work().part_offset[0])
            } else {
                0xf0
            },
            0x31,
            0x33,
            0,
        );
        sprite + 1
    }
    pub fn dungeon_map_draw_boss_icon_by_floor(&mut self, sprite: usize) -> usize {
        let t5 = self.dungeon_facts().floors as u8;
        let low_floors = t5 & 0xf;
        let mut row = low_floors.wrapping_add(self.dungeon_facts().boss_floor as u8);
        let below = 4u8.wrapping_sub(low_floors);
        if below < 0x80 {
            row = row.wrapping_add(below);
            let above = (t5 >> 4).wrapping_sub(4);
            if above < 0x80 {
                row = row.wrapping_sub(above);
            }
        }
        if self.game.scene().frame & 0xf >= 10 {
            return sprite;
        }
        crate::drawing::cel::set_plain(
            self.game,
            sprite,
            0x4c,
            DUNG_TAB33[usize::from(row)],
            0x31,
            0x33,
            0,
        );
        sprite + 1
    }
    pub fn dungeon_map_recover_gfx(&mut self) {
        self.runtime.dungeon_map_recover_graphics(self.game);
    }
    pub fn toggle_star_tiles_and_advance(&mut self) {
        self.runtime.dungeon_map_step(self.game, 0x1b);
    }
    pub fn dung_map_lighten_up_map(&mut self) {
        self.dungeon_map_lighten();
    }
    pub fn dung_map_backup(&mut self) {
        self.dungeon_map_backup();
    }
    pub fn dung_map_fade_map_to_black(&mut self) {
        self.dungeon_map_fade();
    }
    pub fn dung_map_restore_old(&mut self) {
        self.dungeon_map_restore();
    }
}
