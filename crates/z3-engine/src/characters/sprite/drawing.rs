//! Draws characters and their shadows.

use super::*;

impl<'a, 'h, H: SpriteHooks> Sprite<'a, 'h, H> {
    pub fn sprite_get_16_bit_coords(&mut self, slot: usize) {
        self.game.cast_mut().x = self.sprite_get_x(slot);
        self.game.cast_mut().y = self.sprite_get_y(slot);
    }
    pub fn sprite_prep_cel_coord_or_double_ret(
        &mut self,
        slot: usize,
        result: &mut PrepCelCoordsRet,
    ) -> bool {
        self.game.set_sprite_pause(slot, 0);
        let x = self.game.cast().x.wrapping_sub(self.game.camera().back_x);
        let y = self.game.cast().y.wrapping_sub(self.game.camera().back_y);
        self.game.work_mut().first = x;
        self.game.work_mut().second = y.wrapping_sub(u16::from(self.game.sprite(slot).z()));
        result.flags =
            self.game.sprite(slot).cel_flags() ^ self.game.sprite(slot).object_priority();
        result.r4 = 0;
        let extension = self.game.side_reach(0x40);
        let (above, below) = (self.game.reach_above(), self.game.reach_below());
        let out_of_bounds = x.wrapping_add(0x40 + extension) >= 0x170 + extension * 2
            || y.wrapping_add(0x40 + above) >= 0x170 + above + below
                && self.game.sprite(slot).flags4() & 0x20 == 0;
        if out_of_bounds {
            self.game
                .set_sprite_pause(slot, self.game.sprite(slot).pause().wrapping_add(1));
            if self.game.sprite(slot).deflection_bits() & 0x80 == 0 {
                self.sprite_kill_self(slot);
            }
        }
        result.x = self.game.work().first;
        result.y = self.game.work().second;
        self.game.work_mut().drawn_at[0] = result.x as u8;
        self.game.work_mut().drawn_at[1] = result.y as u8;
        out_of_bounds
    }

    pub fn sprite_prep_cel_coord(&mut self, slot: usize, result: &mut PrepCelCoordsRet) {
        self.sprite_prep_cel_coord_or_double_ret(slot, result);
    }
    pub fn cel_get_buffer_position(&mut self, number: u8, region: u8) -> u8 {
        self.allocate_cel_bytes(number, cel::CelRegion::from_legacy_selector(region))
    }
    pub(super) fn allocate_cel_bytes(&mut self, number: u8, region: cel::CelRegion) -> u8 {
        cel::CelAllocator::new(&mut self.game)
            .allocate_bytes(region, number)
            .legacy_low_byte()
    }
    pub fn cel_allocate_from_region_a(&mut self, n: u8) -> u8 {
        self.allocate_cel_bytes(n, cel::CelRegion::A)
    }
    pub fn cel_allocate_from_region_b(&mut self, n: u8) -> u8 {
        self.allocate_cel_bytes(n, cel::CelRegion::B)
    }
    pub fn cel_allocate_from_region_c(&mut self, n: u8) -> u8 {
        self.allocate_cel_bytes(n, cel::CelRegion::C)
    }
    pub fn cel_allocate_from_region_d(&mut self, n: u8) -> u8 {
        self.allocate_cel_bytes(n, cel::CelRegion::D)
    }
    pub fn cel_allocate_from_region_e(&mut self, n: u8) -> u8 {
        self.allocate_cel_bytes(n, cel::CelRegion::E)
    }
    pub fn cel_allocate_from_region_f(&mut self, n: u8) -> u8 {
        self.allocate_cel_bytes(n, cel::CelRegion::F)
    }
    pub fn cel_reset_region_bases(&mut self) {
        cel::CelAllocator::new(&mut self.game).reset_region_bases();
    }

    pub fn sprite_draw_ripple_if_in_water(&mut self, slot: usize) {
        if !matches!(self.game.sprite(slot).scratch_i(), 8 | 9) {
            return;
        }
        if self.game.sprite(slot).flags3() & 0x20 != 0 {
            self.game.cast_mut().x = self.game.cast().x.wrapping_sub(4);
            if self.game.sprite(slot).kind() == props::SMALL_MAGIC {
                self.game.cast_mut().y = self.game.cast().y.wrapping_sub(7);
            }
        }
        self.hooks.sprite_draw_water_ripple(&mut self.game, slot);
        self.sprite_get_16_bit_coords(slot);
        self.cel_allocate_from_region_a(
            (self.game.sprite(slot).flags2() & 0x1f).wrapping_add(1) * 4,
        );
    }

    pub fn sprite_fall_draw(&mut self, slot: usize, info: &PrepCelCoordsRet) {
        const CHAR: [u8; 8] = [0x83, 0x83, 0x83, 0x80, 0x80, 0x80, 0xb7, 0xb7];
        let index = self.current_cel_index();
        let charnum = CHAR[usize::from(self.game.sprite(slot).main_delay() >> 2)];
        cel::write(
            &mut self.game,
            index,
            crate::drawing::cel::CelEnt {
                x: info.x.wrapping_add(4) as u8,
                y: info.y.wrapping_add(4) as u8,
                charnum,
                flags: info.flags & 0x30 | 4,
            },
        );
        self.sprite_correct_cel_entries(slot, 0, 0);
    }

    pub(super) fn draw_near_character(&mut self, slot: usize) {
        let place = [
            at::SPRITE_X_LO,
            at::SPRITE_X_HI,
            at::SPRITE_Y_LO,
            at::SPRITE_Y_HI,
        ];
        self.game.draw_near_slot(place.map(|table| table + slot));
    }

    pub fn sprite_draw_multiple(
        &mut self,
        slot: usize,
        source: &[DrawMultipleData],
        result: Option<&mut PrepCelCoordsRet>,
    ) {
        let mut local = PrepCelCoordsRet::default();
        let info = result.unwrap_or(&mut local);
        if self.sprite_prep_cel_coord_or_double_ret(slot, info) {
            return;
        }
        self.game.cast_mut().recolor = 0;
        let mut state = self.game.sprite(slot).state();
        if state == 10 {
            state = self.game.sprite(slot).unknown4();
        }
        if state == 11 {
            at::put_low(
                self.game.sprite(slot).unknown5(),
                &mut self.game.cast_mut().recolor,
            );
        }
        let first = self.current_cel_index();
        for (offset, entry) in source.iter().enumerate() {
            let mut data = entry.char_flags ^ (u16::from(info.flags) << 8 | u16::from(info.r4));
            if self.game.cast().recolor >= 1 {
                data = data & !0x0e00 | 0x0400;
            }
            cel::set_helper0(
                &mut self.game,
                first + offset,
                info.x.wrapping_add(entry.x as i16 as u16),
                info.y.wrapping_add(entry.y as i16 as u16),
                data as u8,
                (data >> 8) as u8,
                entry.ext,
            );
        }
    }

    pub fn sprite_draw_multiple_player_deferred(
        &mut self,
        slot: usize,
        source: &[DrawMultipleData],
        result: Option<&mut PrepCelCoordsRet>,
    ) {
        self.cel_allocate_defer_to_player(slot);
        self.sprite_draw_multiple(slot, source, result);
    }

    pub fn sprite_prep_and_draw_single_large_no_prep(
        &mut self,
        slot: usize,
        info: &PrepCelCoordsRet,
    ) {
        let index = self.current_cel_index();
        let mut entry = cel::read(&self.game, index);
        entry.x = info.x as u8;
        if info.y.wrapping_add(0x10) < 0x100 {
            entry.y = info.y as u8;
            let table_index = usize::from(
                SPRITE_PREP_AND_DRAW_SINGLE_LARGE_TAB1
                    .get(usize::from(self.game.sprite(slot).kind()))
                    .copied()
                    .unwrap_or_else(|| {
                        SPRITE_PREP_AND_DRAW_SINGLE_LARGE_TAB2[usize::from(
                            self.game.sprite(slot).kind(),
                        )
                            - SPRITE_PREP_AND_DRAW_SINGLE_LARGE_TAB1.len()]
                    })
                    .wrapping_add(self.game.sprite(slot).graphics()),
            );
            entry.charnum = SPRITE_PREP_AND_DRAW_SINGLE_LARGE_TAB2[table_index];
            entry.flags = info.flags;
        }
        cel::write(&mut self.game, index, entry);
        cel::set_size(&mut self.game, index, 2 | u8::from(info.x >= 256));
        if self.game.sprite(slot).flags3() & 0x10 != 0 {
            let mut shadow_info = *info;
            self.sprite_draw_shadow(slot, &mut shadow_info);
        }
    }

    pub fn sprite_draw_single_large(&mut self, slot: usize) {
        let mut info = PrepCelCoordsRet::default();
        if !self.sprite_prep_cel_coord_or_double_ret(slot, &mut info) {
            self.sprite_prep_and_draw_single_large_no_prep(slot, &info);
        }
    }

    pub fn sprite_draw_shadow_custom(
        &mut self,
        slot: usize,
        info: &mut PrepCelCoordsRet,
        amount: u8,
    ) {
        let world_y = self.sprite_get_y(slot).wrapping_add(u16::from(amount));
        info.y = world_y;
        if self.game.sprite(slot).pause() != 0
            || self.game.sprite(slot).state() == 10 && self.game.sprite(slot).unknown3() == 3
        {
            return;
        }
        let y = world_y.wrapping_sub(self.game.camera().back_y);
        info.y = y;
        if y.wrapping_add(0x10) >= 0x100 {
            return;
        }
        let index = self.current_cel_index() + usize::from(self.game.sprite(slot).flags2() & 0x1f);
        if self.game.sprite(slot).flags3() & 0x20 != 0 {
            cel::set_helper1(
                &mut self.game,
                index,
                info.x,
                y.wrapping_add(1) as u8,
                0x38,
                info.flags & 0x30 | 8,
                0,
            );
        } else {
            cel::set_helper1(
                &mut self.game,
                index,
                info.x,
                y as u8,
                0x6c,
                info.flags & 0x30 | 8,
                2,
            );
        }
    }

    pub fn sprite_draw_shadow(&mut self, slot: usize, info: &mut PrepCelCoordsRet) {
        self.sprite_draw_shadow_custom(slot, info, 10);
    }

    pub fn sprite_draw_single_small(&mut self, slot: usize) {
        let mut info = PrepCelCoordsRet::default();
        if self.sprite_prep_cel_coord_or_double_ret(slot, &mut info) {
            return;
        }
        let index = self.current_cel_index();
        let mut entry = cel::read(&self.game, index);
        entry.x = info.x as u8;
        if info.y.wrapping_add(0x10) < 0x100 {
            entry.y = info.y as u8;
            let table_index = usize::from(
                SPRITE_PREP_AND_DRAW_SINGLE_LARGE_TAB1
                    .get(usize::from(self.game.sprite(slot).kind()))
                    .copied()
                    .unwrap_or_else(|| {
                        SPRITE_PREP_AND_DRAW_SINGLE_LARGE_TAB2[usize::from(
                            self.game.sprite(slot).kind(),
                        )
                            - SPRITE_PREP_AND_DRAW_SINGLE_LARGE_TAB1.len()]
                    })
                    .wrapping_add(self.game.sprite(slot).graphics()),
            );
            entry.charnum = SPRITE_PREP_AND_DRAW_SINGLE_LARGE_TAB2[table_index];
            entry.flags = info.flags;
        }
        cel::write(&mut self.game, index, entry);
        cel::set_size(&mut self.game, index, u8::from(info.x >= 256));
        if self.game.sprite(slot).flags3() & 0x10 != 0 {
            self.sprite_draw_shadow_custom(slot, &mut info, 2);
        }
    }

    pub fn sprite_draw_thin_and_tall(&mut self, slot: usize) {
        let mut info = PrepCelCoordsRet::default();
        if self.sprite_prep_cel_coord_or_double_ret(slot, &mut info) {
            return;
        }
        let table_index = usize::from(
            SPRITE_PREP_AND_DRAW_SINGLE_LARGE_TAB1
                .get(usize::from(self.game.sprite(slot).kind()))
                .copied()
                .unwrap_or_else(|| {
                    SPRITE_PREP_AND_DRAW_SINGLE_LARGE_TAB2[usize::from(
                        self.game.sprite(slot).kind(),
                    )
                        - SPRITE_PREP_AND_DRAW_SINGLE_LARGE_TAB1.len()]
                })
                .wrapping_add(self.game.sprite(slot).graphics()),
        );
        let charnum = SPRITE_PREP_AND_DRAW_SINGLE_LARGE_TAB2[table_index];
        let index = self.current_cel_index();
        cel::set_helper0(
            &mut self.game,
            index,
            info.x,
            info.y,
            charnum,
            info.flags,
            0,
        );
        cel::set_helper0(
            &mut self.game,
            index + 1,
            info.x,
            info.y.wrapping_add(8),
            charnum.wrapping_add(0x10),
            info.flags,
            0,
        );
        if self.game.sprite(slot).flags3() & 0x10 != 0 {
            self.sprite_draw_shadow(slot, &mut info);
        }
    }

    pub fn sprite_draw_distress_custom(&mut self, x: u16, y: u16, time: u8) {
        self.cel_allocate_from_region_a(0x10);
        if time & 0x18 == 0 {
            return;
        }
        let first = self.current_cel_index();
        for output in 0..4 {
            let frame = 3 - output;
            cel::set_helper0(
                &mut self.game,
                first + output,
                x.wrapping_add(SPRITE_DISTRESS_X[frame] as i16 as u16),
                y.wrapping_add(SPRITE_DISTRESS_Y[frame] as i16 as u16),
                0x83,
                0x22,
                0,
            );
        }
    }

    pub fn sprite_draw_falling_helma_beetle(&mut self, slot: usize) {
        const DATA: [DrawMultipleData; 12] = [
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x0146,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x0148,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x014a,
                ext: 2,
            },
            DrawMultipleData {
                x: 4,
                y: 4,
                char_flags: 0x014c,
                ext: 0,
            },
            DrawMultipleData {
                x: 4,
                y: 4,
                char_flags: 0x00b7,
                ext: 0,
            },
            DrawMultipleData {
                x: 4,
                y: 4,
                char_flags: 0x0080,
                ext: 0,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x016c,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x016e,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x014e,
                ext: 2,
            },
            DrawMultipleData {
                x: 4,
                y: 4,
                char_flags: 0x015c,
                ext: 0,
            },
            DrawMultipleData {
                x: 4,
                y: 4,
                char_flags: 0x00b7,
                ext: 0,
            },
            DrawMultipleData {
                x: 4,
                y: 4,
                char_flags: 0x0080,
                ext: 0,
            },
        ];
        let mut index = usize::from(self.game.sprite(slot).graphics());
        index += self.game.character_rules(slot).fall_pictures.unwrap_or(0);
        let mut info = PrepCelCoordsRet::default();
        self.sprite_draw_multiple(slot, &DATA[index..index + 1], Some(&mut info));
    }

    pub fn sprite_draw_falling_humanoid(&mut self, slot: usize) {
        let mut info = PrepCelCoordsRet::default();
        if self.sprite_prep_cel_coord_or_double_ret(slot, &mut info) {
            return;
        }
        let graphics = usize::from(self.game.sprite(slot).graphics());
        let count = if graphics < 12 && graphics & 3 == 0 {
            4
        } else {
            1
        };
        let first = self.current_cel_index();
        for output in 0..count {
            let part = count - 1 - output;
            let frame = graphics * 4 + part;
            self.set_cel_plain(
                first + output,
                info.x
                    .wrapping_add(SPRITE_DRAW_FALL1_X[frame] as i16 as u16),
                info.y
                    .wrapping_add(SPRITE_DRAW_FALL1_Y[frame] as i16 as u16),
                SPRITE_DRAW_FALL1_CHAR[frame],
                info.flags ^ SPRITE_DRAW_FALL1_FLAGS[frame],
                SPRITE_DRAW_FALL1_EXT[frame],
            );
        }
        self.sprite_correct_cel_entries(slot, count - 1, 0xff);
    }

    pub fn sprite_correct_cel_entries(&mut self, slot: usize, count: usize, is_large: u8) {
        let first = self.current_cel_index();
        let first_ext = cel::current_size_index(&self.game);
        let sprite_x = self.sprite_get_x(slot);
        let sprite_y = self.sprite_get_y(slot);
        let scroll_x = sprite_x.wrapping_sub(self.game.camera().back_x) as u8;
        let scroll_y = sprite_y.wrapping_sub(self.game.camera().back_y) as u8;
        for offset in 0..=count {
            let index = first + offset;
            let mut entry = cel::read(&self.game, index);
            let x = sprite_x.wrapping_add((entry.x.wrapping_sub(scroll_x) as i8) as i16 as u16);
            let y = sprite_y.wrapping_add((entry.y.wrapping_sub(scroll_y) as i8) as i16 as u16);
            let size_index = first_ext + offset;
            let ext = if (is_large as i8) < 0 {
                cel::size(&self.game, size_index) & 2
            } else {
                is_large
            };
            let size =
                ext.wrapping_add(u8::from(x.wrapping_sub(self.game.camera().back_x) >= 0x100));
            cel::set_size(&mut self.game, size_index, size);
            if y.wrapping_add(0x10).wrapping_sub(self.game.camera().back_y) >= 0x100 {
                entry.y = 0xf0;
                cel::write(&mut self.game, index, entry);
            }
        }
    }

    pub fn cel_allocate_defer_to_player(&mut self, slot: usize) {
        if self.game.sprite(slot).floor() != self.game.hero().layer {
            return;
        }
        let right = self.sprite_is_right_of_link(slot);
        if right.b.wrapping_add(0x10) >= 0x20 {
            return;
        }
        let below = self.sprite_is_below_link(slot);
        if below.b.wrapping_add(0x20) >= 0x48 {
            return;
        }
        let bytes = (self.game.sprite(slot).flags2() & 0x1f).wrapping_add(1) << 2;
        if below.a != 0 {
            self.cel_allocate_from_region_c(bytes);
        } else {
            self.cel_allocate_from_region_b(bytes);
        }
    }
}
