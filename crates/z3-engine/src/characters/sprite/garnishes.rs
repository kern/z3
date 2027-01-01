//! Small effects that characters leave behind.

use super::*;

impl<'a, 'h, H: SpriteHooks> Sprite<'a, 'h, H> {
    pub fn sprite_garnish_spawn_sparkle_limited(&mut self, slot: usize, x: u16, y: u16) {
        self.sprite_spawn_simple_sparkle_garnish_ex(slot, x, y, 14);
    }

    pub fn sprite_garnish_spawn_sparkle(&mut self, slot: usize, x: u16, y: u16) -> i32 {
        self.sprite_spawn_simple_sparkle_garnish_ex(slot, x, y, 29)
    }
    pub fn garnish_return_if_prep_fails(&mut self, slot: usize) -> Option<(u16, u16)> {
        let x = self
            .garnish_get_x(slot)
            .wrapping_sub(self.game.camera().back_x);
        let y = self
            .garnish_get_y(slot)
            .wrapping_sub(self.game.camera().back_y);
        if x >= 256 || y >= 256 {
            self.game.set_garnish_kind(slot, 0);
            None
        } else {
            Some((x, y.wrapping_sub(16)))
        }
    }

    pub fn garnish_check_player_collision(&mut self, slot: usize, x: u8, y: u8) {
        if ((slot as u8 ^ self.game.scene().frame) & 7) != 0
            || self.game.hero().blinks_for != 0
            || self.game.hero().untouchable != 0
        {
            return;
        }
        let link_x = self.game.hero().x.wrapping_sub(self.game.camera().back_x) as u8;
        let link_y = self.game.hero().y.wrapping_sub(self.game.camera().back_y) as u8;
        if link_x.wrapping_sub(x).wrapping_add(12) < 24
            && link_y.wrapping_sub(y).wrapping_add(22) < 28
        {
            self.game.hero_mut().recoil = 1;
            self.game.hero_mut().knocked_back_for = 16;
            self.game.hero_mut().damage = 16;
            self.game.hero_mut().speed_x = !self.game.hero().speed_x;
            self.game.hero_mut().speed_y = !self.game.hero().speed_y;
        }
    }
    pub fn garnish_get_x(&self, slot: usize) -> u16 {
        self.game.garnish(slot).x()
    }
    pub fn garnish_get_y(&self, slot: usize) -> u16 {
        self.game.garnish(slot).y()
    }
    pub(super) fn garnish_set_x(&mut self, slot: usize, value: u16) {
        self.game.garnish_mut(slot).set_x(value);
    }
    pub fn garnish_set_y(&mut self, slot: usize, value: u16) {
        self.game.garnish_mut(slot).set_y(value);
    }
    pub fn garnish_sparkle_common(&mut self, slot: usize, shift: u8) {
        const CHAR: [u8; 4] = [0x83, 0xc7, 0x80, 0xb7];
        let frame = self.game.garnish_countdown(slot) >> shift;
        let Some((x, y)) = self.garnish_return_if_prep_fails(slot) else {
            return;
        };
        let sprite = usize::from(self.game.garnish_source_sprite(slot));
        let flags = (self.game.sprite(sprite).cel_flags()
            | self.game.sprite(sprite).object_priority())
            & 0xf0
            | 4;
        self.set_cel_plain(
            self.current_cel_index(),
            x,
            y,
            CHAR[usize::from(frame)],
            flags,
            0,
        );
    }

    pub fn garnish_dust_common(&mut self, slot: usize, shift: u8) {
        const CHAR: [u8; 3] = [0xdf, 0xcf, 0xa9];
        let frame = self.game.garnish_countdown(slot) >> shift;
        self.game.cast_mut().counter = frame;
        let Some((x, y)) = self.garnish_return_if_prep_fails(slot) else {
            return;
        };
        self.set_cel_plain(
            self.current_cel_index(),
            x,
            y,
            CHAR[usize::from(frame)],
            0x24,
            0,
        );
    }

    pub fn garnish12_sparkle(&mut self, slot: usize) {
        self.garnish_sparkle_common(slot, 2);
    }

    pub fn garnish_simple_sparkle(&mut self, slot: usize) {
        self.garnish_sparkle_common(slot, 3);
    }

    pub fn garnish14_dash_dust(&mut self, slot: usize) {
        self.garnish_dust_common(slot, 2);
    }

    pub fn garnish_water_trail(&mut self, slot: usize) {
        self.garnish_dust_common(slot, 3);
    }

    pub fn garnish01_fire_snake_tail(&mut self, slot: usize) {
        let Some((x, y)) = self.garnish_return_if_prep_fails(slot) else {
            return;
        };
        let sprite = usize::from(self.game.garnish_source_sprite(slot));
        self.set_cel_plain(
            self.current_cel_index(),
            x,
            y,
            0x28,
            self.game.sprite(sprite).cel_flags() | self.game.sprite(sprite).object_priority(),
            2,
        );
    }

    pub fn garnish04_laser_trail(&mut self, slot: usize) {
        const CHAR: [u8; 2] = [0xd2, 0xf3];
        let Some((x, y)) = self.garnish_return_if_prep_fails(slot) else {
            return;
        };
        self.set_cel_plain(
            self.current_cel_index(),
            x,
            y,
            CHAR[usize::from(self.game.garnish_cel_flags(slot))],
            0x25,
            0,
        );
    }

    pub fn garnish06_crawler_trail(&mut self, slot: usize) {
        let Some((x, y)) = self.garnish_return_if_prep_fails(slot) else {
            return;
        };
        let sprite = usize::from(self.game.garnish_source_sprite(slot));
        self.set_cel_plain(
            self.current_cel_index(),
            x,
            y,
            0x75,
            self.game.sprite(sprite).cel_flags() | self.game.sprite(sprite).object_priority(),
            0,
        );
    }

    pub fn garnish07_wall_flash(&mut self, slot: usize) {
        const CHAR: [u8; 4] = [0xa8, 0x8a, 0x86, 0x86];
        const FLAGS: [u8; 4] = [0x2d, 0x2c, 0x2c, 0x2c];
        let Some((x, y)) = self.garnish_return_if_prep_fails(slot) else {
            return;
        };
        let frame = usize::from(self.game.garnish_countdown(slot) >> 3);
        self.set_cel_plain(self.current_cel_index(), x, y, CHAR[frame], FLAGS[frame], 2);
    }

    pub fn garnish09_lightning_trail(&mut self, slot: usize) {
        const CHAR: [u8; 8] = [0xcc, 0xec, 0xce, 0xee, 0xcc, 0xec, 0xce, 0xee];
        const FLAGS: [u8; 8] = [0x31, 0x31, 0x31, 0x31, 0x71, 0x71, 0x71, 0x71];
        let Some((x, y)) = self.garnish_return_if_prep_fails(slot) else {
            return;
        };
        let frame = usize::from(self.game.garnish_source_sprite(slot));
        self.set_cel_plain(
            self.current_cel_index(),
            x,
            y,
            CHAR[frame].wrapping_sub(
                if self
                    .game
                    .quest()
                    .lightning_tiles_are_low(self.game.room().shown.to_le_bytes()[0])
                {
                    0x80
                } else {
                    0
                },
            ),
            self.game.scene().frame.wrapping_shl(1) & 0xe | FLAGS[frame],
            2,
        );
        self.garnish_check_player_collision(slot, x as u8, y as u8);
    }

    pub fn garnish0a_cannon_smoke(&mut self, slot: usize) {
        const CHAR: [u8; 2] = [0x8a, 0x86];
        const FLAGS: [u8; 4] = [0x20, 0x10, 0x30, 0x30];
        let Some((x, y)) = self.garnish_return_if_prep_fails(slot) else {
            return;
        };
        let sprite = usize::from(self.game.garnish_source_sprite(slot));
        self.set_cel_plain(
            self.current_cel_index(),
            x,
            y,
            CHAR[usize::from(self.game.garnish_countdown(slot) >> 3)],
            FLAGS[sprite] | 4,
            2,
        );
    }

    pub fn garnish03_falling_tile(&mut self, slot: usize) {
        const XY: [u8; 5] = [4, 0, 0, 0, 0];
        const CHAR: [u8; 5] = [0x80, 0xcc, 0xcc, 0xea, 0xca];
        const FLAGS: [u8; 5] = [0x30, 0x31, 0x31, 0x31, 0x31];
        const EXT: [u8; 5] = [0, 2, 2, 2, 2];
        let countdown = self.game.garnish_countdown(slot);
        let mut value = countdown;
        if countdown == 0x1e {
            value = self.game.scene().step | self.game.cast().are_paused;
            if value == 0 {
                let x = self.garnish_get_x(slot);
                let y = self.garnish_get_y(slot).wrapping_sub(16);
                self.hooks
                    .dungeon_update_tilemap_with_common_tile(&mut self.game, x, y, 4);
            }
        }
        let frame = usize::from(value >> 3);
        let x = self
            .garnish_get_x(slot)
            .wrapping_add(u16::from(XY[frame]))
            .wrapping_sub(self.game.camera().back_x);
        let y = self
            .garnish_get_y(slot)
            .wrapping_add(u16::from(XY[frame]))
            .wrapping_sub(self.game.camera().back_y);
        if x < 256 && y < 256 {
            self.set_cel_plain(
                self.current_cel_index(),
                x,
                y.wrapping_sub(16),
                CHAR[frame],
                FLAGS[frame],
                EXT[frame],
            );
        }
    }

    pub fn garnish_execute_upper_slots(&mut self) {
        self.hooks.handle_screen_flash(&mut self.game);
        if self.game.garnish_active_marker() != 0 {
            for slot in (15..30).rev() {
                self.garnish_execute_single(slot);
            }
            self.game.stop_drawing_near();
        }
    }

    pub fn garnish_execute_lower_slots(&mut self) {
        if self.game.garnish_active_marker() != 0 {
            for slot in (0..15).rev() {
                self.garnish_execute_single(slot);
            }
            self.game.stop_drawing_near();
        }
    }

    pub fn garnish_execute_single(&mut self, slot: usize) {
        self.game.cast_mut().slot = slot as u8;
        let kind = self.game.garnish_kind(slot);
        if kind == 0 {
            return;
        }
        if (kind == 5 || self.game.scene().step | self.game.cast().are_paused == 0)
            && self.game.garnish_mut(slot).tick_lifetime()
        {
            return;
        }
        let bytes = GARNISH_CEL_MEM_SIZE[usize::from(self.game.garnish_kind(slot))];
        if self.game.drawing().sorts != 0 {
            if self.game.garnish_floor(slot) != 0 {
                self.cel_allocate_from_region_f(bytes);
            } else {
                self.cel_allocate_from_region_d(bytes);
            }
        } else {
            self.cel_allocate_from_region_a(bytes);
        }
        let x = [
            self.game.garnish_x_low(slot),
            self.game.garnish_x_high(slot),
        ];
        let y = [
            self.game.garnish_y_low(slot),
            self.game.garnish_y_high(slot),
        ];
        self.game
            .draw_near(u16::from_le_bytes(x), u16::from_le_bytes(y));
        match GARNISH_FUNCS[usize::from(self.game.garnish_kind(slot) - 1)] {
            1 => self.garnish01_fire_snake_tail(slot),
            3 => self.garnish03_falling_tile(slot),
            4 => self.garnish04_laser_trail(slot),
            5 => self.garnish_simple_sparkle(slot),
            6 => self.garnish06_crawler_trail(slot),
            7 => self.garnish07_wall_flash(slot),
            9 => self.garnish09_lightning_trail(slot),
            10 => self.garnish0a_cannon_smoke(slot),
            11 => self.garnish_water_trail(slot),
            0 => {}
            18 => self.garnish12_sparkle(slot),
            effect @ (2 | 8 | 12 | 14..=17 | 19 | 21) => {
                self.hooks.run_scene_garnish(&mut self.game, slot, effect);
            }
            20 => self.garnish14_dash_dust(slot),
            22 => self.garnish16_thrown_item_debris(slot),
            _ => unreachable!(),
        }
    }

    pub fn garnish16_thrown_item_debris(&mut self, slot: usize) {
        let Some((x, y)) = self.garnish_return_if_prep_fails(slot) else {
            return;
        };
        let cel_flags = self.game.garnish_cel_flags(slot);
        if self.game.look().loaded_characters >= 3 {
            return;
        }
        let debris = self.game.garnish_source_sprite(slot);
        if debris == 3 {
            self.scatter_debris_draw(slot, x, y);
            return;
        }
        // The C renderer reuses this memory scratch byte for the debris kind.
        self.game.cast_mut().counter = debris;
        let mut base = usize::from(((self.game.garnish_countdown(slot) >> 2) ^ 7) << 2);
        if debris == 4 || debris == 2 && self.game.scene().indoors == 0 {
            base += 0x20;
        }
        let cel = self.current_cel_index();
        for i in (0..=3).rev() {
            let j = base + i;
            let character = if debris == 0 {
                0x4e
            } else if debris >= 0x80 {
                0xf2
            } else {
                SCATTER_DEBRIS_DRAW_CHAR[j]
            };
            cel::set_helper1(
                &mut self.game,
                cel + (3 - i),
                x.wrapping_add_signed(SCATTER_DEBRIS_DRAW_X[j]),
                y.wrapping_add_signed(i16::from(SCATTER_DEBRIS_DRAW_Y[j])) as u8,
                character,
                SCATTER_DEBRIS_DRAW_FLAGS[j] | cel_flags,
                0,
            );
        }
    }

    pub fn scatter_debris_draw(&mut self, slot: usize, x: u16, y: u16) {
        if self.game.garnish_countdown(slot) == 16 {
            self.game.set_garnish_kind(slot, 0);
        }
        let base = usize::from((self.game.garnish_countdown(slot) & 0x0f) >> 2) * 3;
        let cel = self.current_cel_index();
        for i in (0..=2).rev() {
            let j = base + i;
            cel::set_helper1(
                &mut self.game,
                cel + (2 - i),
                x.wrapping_add_signed(i16::from(SCATTER_DEBRIS_DRAW_X2[j])),
                y.wrapping_add_signed(i16::from(SCATTER_DEBRIS_DRAW_Y2[j])) as u8,
                SCATTER_DEBRIS_DRAW_CHAR2[j],
                SCATTER_DEBRIS_DRAW_FLAGS2[j] | 0x22,
                0,
            );
        }
    }
    pub fn sprite_spawn_simple_sparkle_garnish_ex(
        &mut self,
        slot: usize,
        x: u16,
        y: u16,
        limit: usize,
    ) -> i32 {
        let Some(garnish) = self.hooks.garnish_alloc_limit(&mut self.game, limit) else {
            at::put_high(0xff, &mut self.game.work_mut().walls);
            return -1;
        };
        self.game.set_garnish_kind(garnish, 5);
        self.game.set_garnish_active_marker(5);
        self.garnish_set_x(garnish, self.sprite_get_x(slot).wrapping_add(x));
        self.garnish_set_y(
            garnish,
            self.sprite_get_y(slot)
                .wrapping_add(y)
                .wrapping_sub(u16::from(self.game.sprite(slot).z()))
                .wrapping_add(16),
        );
        self.game.set_garnish_countdown(garnish, 31);
        self.game.set_garnish_source_sprite(garnish, slot as u8);
        self.game
            .set_garnish_floor(garnish, self.game.sprite(slot).floor());
        at::put_high(garnish as u8, &mut self.game.work_mut().walls);
        garnish as i32
    }
}
