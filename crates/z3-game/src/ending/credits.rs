//! Who made it, and the last words.

use super::*;

impl<R: EndingRuntime> Ending<'_, '_, R> {
    pub fn module1a_credits(&mut self) {
        self.game.drawing_mut().region_ends[0] = 0x30;
        self.game.drawing_mut().region_ends[1] = 0x1d0;
        self.game.drawing_mut().region_ends[2] = 0;
        match self.game.scene().step {
            0 | 4 | 6 | 8 | 10 | 12 | 14 | 16 | 18 | 24 | 26 | 28 | 30 => {
                self.credits_load_next_scene_overworld()
            }
            2 | 20 | 22 => self.credits_load_next_scene_dungeon(),
            1 | 5 | 7 | 9 | 11 | 13 | 15 | 17 | 19 | 25 | 27 | 29 | 31 => {
                self.credits_scroll_scene_overworld()
            }
            3 | 21 | 23 => self.credits_scroll_scene_dungeon(),
            32 => self.end_sequence_32(),
            33 => self.credits_brighten_triangles(),
            34 => self.credits_fade_color_and_begin_animating(),
            35 => self.credits_stop_credits_scroll(),
            36 => self.credits_fade_and_disperse_triangles(),
            37 => self.credits_fade_in_the_end(),
            38 => self.credits_hang_forever(),
            _ => {}
        }
    }

    pub fn credits_prep_and_load_sprites(&mut self) {
        for k in (0..16).rev() {
            self.runtime.sprite_reset(self.game, k);
            self.game.set_sprite_state(k, 0);
            self.game.set_sprite_flags5(k, 0);
            self.game.set_sprite_deflection_bits(k, 0)
        }
        let scene = (self.game.scene().step >> 1) as usize;
        let idx = ENDING_SPRITES_IDX[scene] as usize;
        let num = ENDING_SPRITES_IDX[scene + 1] as usize - idx;
        let dungeon = matches!(scene, 1 | 10 | 11);
        if dungeon {
            let ri = self.game.room().shown;
            self.game.cast_mut().room_y_high = (ri >> 3 & 254) as u8;
            self.game.cast_mut().room_x_high = ((ri & 15) << 1) as u8;
        }
        for k in (0..num).rev() {
            let (x, y) = if dungeon {
                let ri = self.game.room().shown;
                (
                    ((ri & 15) << 9).wrapping_add(ENDING_SPRITES_X[idx + k]),
                    ((ri >> 3 & 254) << 8).wrapping_add(ENDING_SPRITES_Y[idx + k]),
                )
            } else {
                let a = self.game.area().region;
                (
                    ((a << 1).swap_bytes() & 0xf00).wrapping_add(ENDING_SPRITES_X[idx + k]),
                    ((a >> 2).swap_bytes() & 0xe00).wrapping_add(ENDING_SPRITES_Y[idx + k]),
                )
            };
            self.runtime.sprite_set_x(self.game, k, x);
            self.runtime.sprite_set_y(self.game, k, y)
        }
        match scene {
            2 => self
                .game
                .sprite_mut(6)
                .set_signed_field(SpriteField::VelocityY, -16),
            3 => {
                self.game.set_sprite_scratch_a(5, 22);
                self.game
                    .sprite_mut(0)
                    .set_signed_field(SpriteField::VelocityY, -16);
                self.game
                    .sprite_mut(1)
                    .set_signed_field(SpriteField::VelocityY, 16);
                self.game.set_sprite_head_direction(1, 1);
                for j in 0..3 {
                    self.game.set_sprite_kind(2 + j, 0x57);
                    self.game.set_sprite_cel_flags(2 + j, 0x31)
                }
            }
            6 => {
                for k in 0..3 {
                    self.game.set_sprite_main_delay(k, 255)
                }
            }
            7 => self.game.set_sprite_main_delay(1, 255),
            9 => {
                for j in 0..5 {
                    self.game.set_sprite_main_delay(j, (j * 19) as u8);
                    self.game.set_sprite_state(j, 0)
                }
                self.game.set_sprite_kind(5, 0x2e);
                for j in 0..2 {
                    self.game.set_sprite_kind(7 + j, 0x9f);
                    self.game.set_sprite_kind(9 + j, 0xa0);
                    self.game.set_sprite_flags2(7 + j, 1);
                    self.game.set_sprite_flags2(9 + j, 2);
                    self.game.set_sprite_flags3(7 + j, 0x10);
                    self.game.set_sprite_flags3(9 + j, 0x10)
                }
            }
            10 => {
                self.game.set_sprite_main_delay(1, 0x10);
                self.game.set_sprite_main_delay(2, 0x20);
                self.game.set_sprite_cel_flags(3, 8);
                self.game.set_sprite_cel_flags(4, 8)
            }
            11 => {
                self.game.set_sprite_cel_flags(4, 0x79);
                self.game.set_sprite_cel_flags(5, 0x39);
                self.game.set_sprite_scratch_d(1, 1);
                self.game.set_sprite_scratch_a(1, 4)
            }
            12 => {
                for j in 0..2 {
                    self.game.set_sprite_cel_flags(3 + j, 0x39);
                    self.game.set_sprite_kind(3 + j, 0xb);
                    self.game.set_sprite_flags3(3 + j, 0x10);
                    self.game.set_sprite_flags2(3 + j, 1)
                }
                self.game.set_sprite_kind(5, 0x2a);
                self.game.set_sprite_kind(6, 0x79);
                self.game.set_sprite_ai_state(6, 1);
                self.game.set_sprite_z(6, 5)
            }
            14 => {
                self.game
                    .sprite_mut(5)
                    .set_signed_field(SpriteField::VelocityY, -16);
                self.game
                    .sprite_mut(6)
                    .set_signed_field(SpriteField::VelocityY, 16);
                self.game.set_sprite_head_direction(6, 1);
                self.game.set_sprite_scratch_a(0, 8);
                for j in 0..4 {
                    self.game.set_sprite_velocity_y(1 + j, 4)
                }
            }
            15 => {
                self.game.set_sprite_scratch_c(4, 2);
                self.game.set_sprite_velocity_y(5, 8);
                self.game.set_sprite_main_delay(1, 0x13);
                self.game.set_sprite_main_delay(4, 0x40)
            }
            _ => {}
        }
    }
    pub fn credits_operate_scrolling_and_tile_map(&mut self) {
        self.credits_handle_camera_scroll_control();
        if self.game.area().scrolls_towards.to_le_bytes()[0] != 0 {
            self.external(EndingCall::OverworldHandleMapScroll)
        }
    }
    pub fn credits_fade_color_and_begin_animating(&mut self) {
        self.credits_fade_out_fixed_col();
        self.game.display_mut().hold_updates = 1;
        self.credits_animate_the_triangles();
        if self.game.scene().frame & 3 == 0 {
            let x = self.game.camera().back_x.wrapping_add(1);
            self.game.camera_mut().back_x = x;
            if x == 0xc00 {
                self.runtime
                    .set_layer_map(Layer::Back, LayerMap::large(0x1000));
            }
            let a1 = x >> 1;
            let a0 = a1.wrapping_add(x);
            self.game.camera_mut().bounds_y[2] = a1;
            self.game.camera_mut().bounds_y[0] = a0;
            self.game.camera_mut().bounds_y[1] = a0 >> 1;
            self.game.camera_mut().bounds_y[3] = a1 >> 1;
            let y = self.game.camera().text_y;
            if y == 3288 {
                self.game.sequence_mut().counter = 0x80;
                at::count(&mut self.game.scene_mut().step);
            } else {
                let y = y.wrapping_add(1);
                self.game.camera_mut().text_y = y;
                if y & 7 == 0 {
                    self.game.sequence_mut().timer = y >> 3;
                    self.credits_add_next_attribution();
                }
            }
        }
        self.copy_scroll();
    }
    pub fn credits_add_next_attribution(&mut self) {
        const ALL: usize = 15;
        const DUNGEON: [usize; 14] = [1, 0, 2, 3, 10, 6, 5, 8, 11, 9, 7, 12, 13, ALL];
        const SCROLL: [u16; 14] = [
            0x290, 0x298, 0x2a0, 0x2a8, 0x2b0, 0x2ba, 0x2c2, 0x2ca, 0x2d2, 0x2da, 0x2e2, 0x2ea,
            0x2f2, 0x310,
        ];
        let map = self.runtime.ending_map_data().to_vec();
        let text = self.runtime.ending_credits_text().to_vec();
        let offs = self.runtime.ending_credits_offsets().to_vec();
        if map.len() <= 159 {
            return;
        }
        let mut d = usize::from(self.game.edits().length());
        let r16 = self.game.sequence().counter;
        let r18 = self.game.sequence().timer as usize;
        self.game.edits_mut().set_word(d, r16.swap_bytes());
        self.game.edits_mut().set_word(d + 2, 0x3e40);
        self.game.edits_mut().set_word(d + 4, map[159]);
        d += 6;
        if r18 < 394 && r18 < offs.len() {
            let mut s = offs[r18] as usize;
            if s < text.len() && text[s] != 0xff {
                self.game
                    .edits_mut()
                    .set_word(d, r16.wrapping_add(text[s] as u16).swap_bytes());
                s += 1;
                let n = text[s] as usize;
                self.game
                    .edits_mut()
                    .set_word(d + 2, (n as u16).swap_bytes());
                s += 1;
                d += 4;
                for _ in 0..((n + 1) >> 1) {
                    self.game.edits_mut().set_word(d, map[text[s] as usize]);
                    d += 2;
                    s += 1;
                }
            }
            let which = self.game.shared::<DeathList>().palace as usize;
            if which & 1 != 0 || which / 2 < SCROLL.len() && r18 as u16 * 2 == SCROLL[which / 2] {
                let t = [0x3ce6, 0x3cf6][which & 1];
                self.game.change(|data: &mut DeathList| data.deaths = t);
                self.game
                    .edits_mut()
                    .set_word(d, r16.wrapping_add(0x19).swap_bytes());
                self.game.edits_mut().set_word(d + 2, 0x500);
                let history = self.game.history();
                let deaths = match DUNGEON[which / 2] {
                    ALL => history.all_deaths,
                    dungeon => history.deaths[dungeon],
                };
                let mut deaths = deaths.min(999);
                self.game.edits_mut().set_word(d + 8, t + deaths % 10);
                deaths /= 10;
                self.game.edits_mut().set_word(d + 6, t + deaths % 10);
                deaths /= 10;
                self.game.edits_mut().set_word(d + 4, t + deaths);
                d += 10;
                self.game
                    .change(|data: &mut DeathList| data.palace = (which + 1) as u16);
            }
        }
        let mut next = r16.wrapping_add(0x20);
        if next & 0x3ff == 0 {
            next = (next & 0x6800) ^ 0x800
        }
        self.game.sequence_mut().counter = next;
        self.game.edits_mut().set_length(d as u16);
        self.game.edits_mut().queue_mut()[d] = 0xff;
        self.game.display_mut().pending_map_stripes = 1;
    }
    pub fn credits_add_ending_sequence_text(&mut self) {
        let map = self.runtime.ending_map_data().to_vec();
        let text = self.runtime.ending_scene_text().to_vec();
        let offs = self.runtime.ending_scene_offsets().to_vec();
        let scene = (self.game.scene().step >> 1) as usize;
        if map.len() <= 159 || scene + 1 >= offs.len() {
            return;
        }
        let mut d = 0;
        self.game.edits_mut().set_word(d, 0x60);
        self.game.edits_mut().set_word(d + 2, 0xfe47);
        self.game.edits_mut().set_word(d + 4, map[159]);
        d += 6;
        let mut s = offs[scene] as usize;
        let end = offs[scene + 1] as usize;
        while s < end {
            self.game
                .edits_mut()
                .set_word(d, u16::from_le_bytes([text[s], text[s + 1]]));
            self.game
                .edits_mut()
                .set_word(d + 2, u16::from_le_bytes([text[s + 2], text[s + 3]]));
            let n = ((self.game.edits().word(d + 2) >> 9) & 0x7f) as usize + 1;
            d += 4;
            s += 4;
            for _ in 0..n {
                self.game.edits_mut().set_word(d, map[text[s] as usize]);
                d += 2;
                s += 1;
            }
        }
        self.game.edits_mut().set_length(d as u16);
        self.game.edits_mut().queue_mut()[d] = 0xff;
        self.game.display_mut().pending_map_stripes = 1;
    }
    pub fn credits_fade_out_fixed_col(&mut self) {
        if at::count_down(&mut self.game.scene_mut().substep) == 0 {
            self.game.scene_mut().substep = 16;
            for (i, target) in [32, 64, 128].iter().enumerate() {
                if self.game.get_u8(at::TINT_RED + i) != *target {
                    self.dec8(at::TINT_RED + i);
                    break;
                }
            }
        }
    }
    pub fn credits_stop_credits_scroll(&mut self) {
        if at::count_low_down(&mut self.game.sequence_mut().counter) == 0 {
            self.game.look_mut().direction = 0;
            self.game.look_mut().countdown = 0;
            self.game.set_u16(at::MOSAIC_TARGET_LEVEL, 0x1f);
            at::count(&mut self.game.scene_mut().step);
            self.game.sequence_mut().counter = 0xc0;
            self.game.sequence_mut().timer = 0
        }
        self.credits_animate_the_triangles()
    }
    pub fn credits_fade_in_the_end(&mut self) {
        if self.game.scene().frame & 7 == 0 {
            self.external(EndingCall::PaletteFilterSp5F);
            if self.game.look().countdown.to_le_bytes()[0] == 0 {
                at::count(&mut self.game.scene_mut().step);
            }
        }
        self.credits_hang_forever()
    }
    pub fn credits_hang_forever(&mut self) {
        for (i, &c) in [0, 2, 4, 6].iter().enumerate() {
            cel::set_plain(
                self.game,
                i,
                (-96i8).wrapping_add((i * 16) as i8) as u8,
                -72i8 as u8,
                c,
                0x3b,
                2,
            )
        }
    }
}
