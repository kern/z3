//! Messages: their letters, frames and choices.

use super::*;

impl<R: MessagingRuntime> Messaging<'_, '_, '_, '_, R> {
    pub fn render_text(&mut self) {
        match self.game.dialogue().step {
            0 => self.initialize(),
            1 => self.text_render(),
            2 => self.post_death_save_options(),
            _ => {}
        }
    }
    pub fn text_render(&mut self) {
        match self.game.dialogue().render_step {
            0 => self.draw_border(),
            1 => self.draw_border_incremental(),
            2 => {
                self.build_character_tilemap();
                self.game.dialogue_mut().render_step = 3
            }
            3 => self.draw_message_characters(),
            4 => self.draw_finish(),
            _ => {}
        }
    }
    pub fn draw_border(&mut self) {
        self.draw_border_initialize();
        let mut d = self.draw_border_row(0, 0);
        for _ in 0..6 {
            d = self.draw_border_row(d, 6)
        }
        self.draw_border_row(d, 12);
        self.game.display_mut().pending_map_stripes = 1;
        self.game.dialogue_mut().render_step = 2;
    }
    pub fn draw_border_incremental(&mut self) {
        self.game.display_mut().pending_map_stripes = 1;
        let s = self.game.dialogue().border_step;
        let a = if s == 0 {
            0
        } else if s < 7 {
            1
        } else {
            2
        };
        match a {
            0 => {
                self.draw_border_initialize();
                self.draw_border_row(0, 0);
            }
            1 => {
                self.draw_border_row(0, 6);
            }
            _ => {
                self.game.dialogue_mut().render_step = 2;
                self.draw_border_row(0, 12);
            }
        }
        self.game.dialogue_mut().border_step = s.wrapping_add(1);
    }
    pub fn draw_finish(&mut self) {
        self.draw_border_initialize();
        let row = self.game.dialogue().box_row;
        self.game.edits_mut().set_word(0, row.swap_bytes());
        self.game.edits_mut().set_word(2, 0x2e42);
        self.game.edits_mut().set_word(4, 0x387f);
        self.game.edits_mut().set_word(6, 0xffff);
        self.game.display_mut().pending_map_stripes = 1;
        self.game.dialogue_mut().step = 0;
        self.game.scene_mut().step = 0;
        self.game.scene_mut().module = self.game.scene().interrupted;
    }
    pub(super) fn command_done(&mut self, c: DecodedCommand) {
        self.game.dialogue_mut().read_position = self
            .game
            .dialogue()
            .read_position
            .wrapping_add(1 + u16::from(c.multibyte()));
    }
    pub fn draw_message_characters(&mut self) {
        let mut diagnostic_iterations = 0usize;
        loop {
            diagnostic_iterations += 1;
            if diagnostic_iterations > 10_000 {
                panic!(
                    "message parser loop: module={:02x} sub={:02x} state={:02x} pos={:04x} byte={:02x}",
                    self.game.scene().module,
                    self.game.scene().step,
                    self.game.dialogue().render_step,
                    self.game.dialogue().read_position,
                    self.game.picture_store().text()
                        [usize::from(self.game.dialogue().read_position)]
                );
            }
            let p = usize::from(self.game.dialogue().read_position);
            let a = self.game.picture_store().text()[p];
            let c = decode_command(
                self.assets.dialogue_flags,
                a,
                self.game.picture_store().text()[p + 1],
            );
            let mut restart = false;
            match c.command() {
                CMD_LETTER => {
                    if self.game.dialogue().speed_left >= 2 {
                        self.game.dialogue_mut().speed_left = self.game.dialogue().speed_left - 1
                    } else {
                        self.vwf_render_single(c.param());
                        self.command_done(c);
                        restart = self.game.dialogue().speed_left == 0;
                    }
                }
                CMD_NEXT_PIC => {
                    if self.game.scene().module != 20 {
                        self.command_done(c)
                    } else {
                        self.runtime.palette_filter_history(self.game);
                        if self.game.look().countdown.to_le_bytes()[0] == 0 {
                            self.command_done(c)
                        }
                    }
                }
                CMD_ITEM => self.choose_item(),
                CMD_SCROLL_SPEED => {
                    self.game.dialogue_mut().scroll_speed = c.param();
                    self.command_done(c)
                }
                CMD_LINE1 | CMD_LINE2 | CMD_LINE3 => {
                    self.game.dialogue_mut().line =
                        ROW_POSITIONS[usize::from(c.command() - CMD_LINE1)];
                    self.game.dialogue_mut().starts_line = 1;
                    self.command_done(c)
                }
                CMD_WAIT => {
                    let n = if self.game.buttons().held_more & 0x80 != 0 {
                        1
                    } else {
                        self.game.dialogue().wait
                    };
                    if n == 0 {
                        self.game.dialogue_mut().wait = WAIT_DURATIONS[usize::from(c.param())] - 1
                    } else if n == 1 {
                        at::put_low(0, &mut self.game.dialogue_mut().wait);
                        self.command_done(c)
                    } else {
                        self.game.dialogue_mut().wait = n - 1
                    }
                }
                CMD_SOUND => {
                    self.game.sounds_mut().effect_b = c.param();
                    self.command_done(c)
                }
                CMD_SPEED => {
                    self.game.dialogue_mut().speed = c.param();
                    self.game.dialogue_mut().speed_left = c.param();
                    self.command_done(c)
                }
                CMD_CHOOSE3 => self.choose_three(),
                CMD_CHOOSE => self.choose_two(1),
                CMD_SELECTION_CHANGE => self.choose_two(11),
                CMD_CHOOSE2 => self.choose_one_or_two(),
                CMD_SCROLL => {
                    if self.draw_scroll() {
                        self.command_done(c)
                    }
                }
                CMD_END => {
                    if self.accept_after_delay(false) {
                        self.game.dialogue_mut().render_step = 4
                    }
                }
                CMD_WAIT_KEY => {
                    if self.accept_after_delay(true) {
                        self.command_done(c)
                    }
                }
                _ => {}
            }
            self.game.display_mut().pending_picture_job = 2;
            self.game.display_mut().hold_updates = 2;
            if !restart {
                break;
            }
        }
    }
    pub(super) fn accept_after_delay(&mut self, masked: bool) -> bool {
        let n = self.game.dialogue().line_wait;
        if n != 0 {
            let v = n - 1;
            self.game.dialogue_mut().line_wait = v;
            if v == 1 {
                self.game.sounds_mut().effect_b = 36
            }
            false
        } else {
            let y = self.game.buttons().pressed | self.game.buttons().pressed_more;
            if (if masked { y & 0xc0 } else { y }) != 0 {
                self.game.dialogue_mut().line_wait = 28;
                true
            } else {
                false
            }
        }
    }
    pub fn choose_two(&mut self, message_base: u16) {
        let delay = self.game.dialogue().line_wait;
        if delay != 0 {
            let delay = delay - 1;
            self.game.dialogue_mut().line_wait = delay;
            if delay == 1 {
                self.game.sounds_mut().effect_b = 36
            }
            return;
        }
        if (self.game.buttons().pressed | self.game.buttons().pressed_more) & 0xc0 != 0 {
            self.game.sounds_mut().effect_a = 43;
            self.game.dialogue_mut().render_step = 4;
            return;
        }
        let y = self.game.buttons().pressed;
        if y & 12 != 0 {
            let t = if y & 8 != 0 { 0 } else { 1 };
            if self.game.dialogue().choice != t {
                self.game.dialogue_mut().choice = t;
                self.game.sounds_mut().effect_b = 32;
                self.game.dialogue_mut().number = message_base + u16::from(t);
                self.load_character_buffer();
                self.init_vwf_state();
            }
        }
    }
    pub(super) fn choose_one_or_two(&mut self) {
        let delay = self.game.dialogue().line_wait;
        if delay != 0 {
            let delay = delay - 1;
            self.game.dialogue_mut().line_wait = delay;
            if delay == 1 {
                self.game.sounds_mut().effect_b = 36;
            }
            return;
        }
        let input = self.game.buttons().pressed | (self.game.buttons().pressed_more & 0xc0);
        if input & 0xd0 != 0 {
            self.game.sounds_mut().effect_a = 43;
            self.game.dialogue_mut().render_step = 4;
        } else if input & 12 != 0 {
            let choice = u8::from(input & 8 == 0);
            if self.game.dialogue().choice != choice {
                self.game.dialogue_mut().choice = choice;
                self.game.sounds_mut().effect_b = 32;
                self.game.dialogue_mut().number = 9 + u16::from(choice);
                self.load_character_buffer();
                self.init_vwf_state();
            }
        }
    }
    pub fn choose_item(&mut self) {
        let delay = self.game.dialogue().line_wait;
        if delay != 0 {
            let delay = delay.wrapping_sub(1);
            self.game.dialogue_mut().line_wait = delay;
            if delay == 1 {
                self.find_y_item_next()
            }
            return;
        }
        if (self.game.buttons().pressed | self.game.buttons().pressed_more) & 0xc0 != 0 {
            self.game.dialogue_mut().render_step = 4;
            return;
        }
        let input = self.game.buttons().pressed;
        if input & 5 != 0 {
            self.game.dialogue_mut().choice = self.game.dialogue().choice.wrapping_add(1);
            self.find_y_item_next();
        } else if input & 10 != 0 {
            self.game.dialogue_mut().choice = self.game.dialogue().choice.wrapping_sub(1);
            self.find_y_item_previous();
        } else {
            self.find_y_item_next();
        }
        self.refresh();
    }
    pub(super) fn item_is_selectable(&self, item: u8) -> bool {
        item != 15
            && (self.game.get_u8(at::LINK_ITEM_BOW + usize::from(item)) != 0
                || item == 32 && self.game.get_u8(at::LINK_ITEM_BOW + 33) != 0)
    }
    pub fn find_y_item_previous(&mut self) {
        loop {
            let mut item = self.game.dialogue().choice;
            if item & 0x80 != 0 {
                item = 31;
                self.game.dialogue_mut().choice = item
            }
            if self.item_is_selectable(item) {
                break;
            }
            self.game.dialogue_mut().choice = item.wrapping_sub(1);
        }
        let item = self.game.dialogue().choice;
        self.runtime.draw_selected_item(self.game, item);
    }
    pub fn find_y_item_next(&mut self) {
        loop {
            let mut item = self.game.dialogue().choice;
            if item >= 32 {
                item = 0;
                self.game.dialogue_mut().choice = item
            }
            if self.item_is_selectable(item) {
                break;
            }
            self.game.dialogue_mut().choice = item.wrapping_add(1);
        }
        let item = self.game.dialogue().choice;
        self.runtime.draw_selected_item(self.game, item);
    }
    pub fn draw_scroll(&mut self) -> bool {
        let mut r = self.game.dialogue().scroll_speed;
        loop {
            for i in (0..0x7e0).step_by(16) {
                for j in 0..7 {
                    let v = self.game.picture_store().tile(i + (j + 1) * 2);
                    self.game.picture_store_mut().set_tile(i + j * 2, v)
                }
                let v = self.game.picture_store().tile(i + 168 * 2);
                self.game.picture_store_mut().set_tile(i + 14, v)
            }
            for i in (0x34f..=0x3ef).step_by(8) {
                self.game.picture_store_mut().set_tile(i * 2, 0)
            }
            let v = self.game.dialogue().scrolled.wrapping_add(1);
            self.game.dialogue_mut().scrolled = v;
            if v & 15 == 0 {
                self.game.dialogue_mut().line = 4;
                self.game.dialogue_mut().starts_line = 1;
                return true;
            }
            if r == 0 {
                return false;
            }
            r = r.wrapping_sub(1)
        }
    }
    pub fn vwf_render_single(&mut self, c: u8) {
        if c != 0x59 {
            self.game.sounds_mut().effect_b = 12
        }
        self.game.dialogue_mut().speed_left = self.game.dialogue().speed;
        if self.game.dialogue().starts_line != 0 {
            let i = usize::from(self.game.dialogue().line >> 1);
            self.game.dialogue_mut().line_start = [0, 0x2a0, 0x540][i];
            self.game.dialogue_mut().letter = [0, 0x40, 0x80][i];
            self.game.dialogue_mut().starts_line = 0
        }
        let i = usize::from(self.game.dialogue().letter);
        let width = self
            .assets
            .font_widths
            .get(usize::from(c))
            .copied()
            .unwrap_or(0);
        assert!(width <= 8, "VWF glyph width exceeds one tile");
        let a = self.game.dialogue().letter_ends[i];
        self.game.dialogue_mut().letter_ends[i + 1] = a.wrapping_add(width);
        let glyph = usize::from((c & 0x70) * 2 + (c & 0xf));
        let bit_pos = usize::from(a) * 2;
        self.composite_glyph_half(
            glyph * 16,
            bit_pos,
            usize::from(self.game.dialogue().line_start),
            width,
        );
        self.composite_glyph_half(
            (glyph + 16) * 16,
            bit_pos,
            usize::from(self.game.dialogue().line_start) + 0x150,
            width,
        );
        self.game.dialogue_mut().letter = (i + 1) as u16;
    }

    pub(super) fn composite_glyph_half(
        &mut self,
        source: usize,
        bit_pos: usize,
        line: usize,
        width: u8,
    ) {
        if width == 0 {
            return;
        }
        for row in (0..16).step_by(2) {
            let Some(bytes) = self.assets.font_tiles.get(source + row..source + row + 2) else {
                return;
            };
            let mut bits = u16::from_le_bytes([bytes[0], bytes[1]]);
            let y0 = bit_pos + line;
            let mut x = (y0 & 0xff0) + row;
            let mut y = (y0 >> 1) & 7;
            let mut left = width;
            loop {
                let mask = VWF_MASKS[y];
                let p0 = self.game.picture_store().prepared[x];
                let p1 = self.game.picture_store().prepared[x + 1];
                self.game.picture_store_mut().prepared[x] = if bits & 0x0080 != 0 {
                    p0 ^ mask
                } else {
                    p0 & !mask
                };
                self.game.picture_store_mut().prepared[x + 1] = if bits & 0x8000 != 0 {
                    p1 ^ mask
                } else {
                    p1 & !mask
                };
                bits = (bits & !0x8080) << 1;
                left -= 1;
                y += 1;
                if left == 0 || y == 8 {
                    break;
                }
            }
            x += 16;
            if bits != 0 {
                self.game.picture_store_mut().set_tile(x, bits)
            }
        }
    }
    pub fn init_vwf_state(&mut self) {
        let dialogue = self.game.dialogue_mut();
        dialogue.line = 0;
        dialogue.starts_line = 0;
        dialogue.letter = 0;
        dialogue.line_start = 0;
    }
    pub fn set_default_window_position(&mut self) {
        let y = self.game.hero().y.wrapping_sub(self.game.camera().back_y);
        self.game.dialogue_mut().box_corner = TEXT_POSITIONS[usize::from(y < 0x78)];
    }
    pub fn initialize_state_loop(&mut self) {
        for (index, &value) in TEXT_INITIALIZATION.iter().enumerate() {
            self.game
                .set_u8(at::TEXT_MSGBOX_TOPLEFT_COPY + index, value);
        }
        self.init_vwf_state();
        self.set_default_window_position();
        self.game.dialogue_mut().tile = 0x3980;
        self.load_character_buffer();
        self.game.picture_store_mut().prepared[..0x7e0].fill(0);
        self.game.display_mut().pending_picture_job = 2;
        self.game.display_mut().hold_updates = 2;
    }
    pub fn initialize(&mut self) {
        if self.game.quest().is_prologue(self.game.scene().module) {
            self.runtime.reset_hud_palettes_4_and_5(self.game)
        }
        self.runtime.decompress_story_gfx(self.game);
        self.initialize_state_loop();
    }
    pub fn filter_player_name_character(mut a: u8) -> u8 {
        if a >= 0x5f {
            if a >= 0x76 {
                a = a.wrapping_sub(0x42)
            } else if a == 0x5f {
                a = 8
            } else if a == 0x60 {
                a = 0x22
            } else if a == 0x61 {
                a = 0x3e
            }
        }
        a
    }
    pub(super) fn write_player_name(&mut self, dst: &mut Vec<u8>) {
        let slot = u16::from_le_bytes([self.save_file[0x1ffe], self.save_file[0x1fff]]);
        let offs = ((slot >> 1).wrapping_sub(1) as usize) * 0x500;
        let start = dst.len();
        for i in 0..6 {
            let p = 0x3d9 + offs + i * 2;
            let a = u16::from_le_bytes([self.save_file[p], self.save_file[p + 1]]);
            let character =
                Self::filter_player_name_character((a as u8 & 15) | ((a >> 1) as u8 & 0xf0));
            // C writes all six name bytes into memory before rewinding the
            // destination pointer past trailing padding characters.
            self.game.picture_store_mut().text_mut()[start + i] = character;
            dst.push(character);
        }
        while dst.last() == Some(&0x59) {
            dst.pop();
        }
    }
    pub fn load_character_buffer(&mut self) {
        let msg = self.assets.messages[usize::from(self.game.dialogue().number)];
        let mut out = Vec::with_capacity(256);
        let mut i = 0;
        while i < msg.len() {
            let c = msg[i];
            i += 1;
            if c >= TEXT_DICTIONARY_BASE {
                out.extend_from_slice(
                    self.assets.dictionary[usize::from(c - TEXT_DICTIONARY_BASE)],
                );
                continue;
            }
            let next = msg.get(i).copied().unwrap_or(0);
            let cmd = decode_command(self.assets.dialogue_flags, c, next);
            match cmd.command() {
                CMD_NAME => self.write_player_name(&mut out),
                CMD_WINDOW => self.game.dialogue_mut().render_step = cmd.param(),
                CMD_NUMBER => {
                    let t = cmd.param();
                    let v = self.game.dialogue().digits[usize::from(t >> 1)];
                    out.push(0x34 + if t & 1 != 0 { v >> 4 } else { v & 15 });
                }
                CMD_POSITION => {
                    self.game.dialogue_mut().box_corner = TEXT_POSITIONS[usize::from(cmd.param())]
                }
                CMD_COLOR => {
                    self.game.dialogue_mut().tile =
                        (0x387f & 0xe300) | 0x180 | (u16::from(cmd.param()) << 10) & 0x3c00
                }
                _ => {
                    out.push(c);
                    if cmd.multibyte() {
                        out.push(next)
                    }
                }
            }
            i += usize::from(cmd.multibyte());
        }
        out.push(0x7f);
        self.game.picture_store_mut().text_mut()[..out.len()].copy_from_slice(&out);
        self.game.dialogue_mut().read_position = 0;
    }
    pub fn draw_border_initialize(&mut self) {
        self.game.dialogue_mut().box_row = self.game.dialogue().box_corner;
    }
    pub fn draw_border_row(&mut self, word_offset: usize, y: usize) -> usize {
        let y = y >> 1;
        let row = self.game.dialogue().box_row;
        self.game
            .edits_mut()
            .set_word(word_offset * 2, row.swap_bytes());
        self.game.dialogue_mut().box_row = self.game.dialogue().box_row.wrapping_add(0x20);
        self.game
            .edits_mut()
            .set_word((word_offset + 1) * 2, 0x2f00);
        self.game
            .edits_mut()
            .set_word((word_offset + 2) * 2, BORDER_TILES[y]);
        for i in 0..22 {
            self.game
                .edits_mut()
                .set_word((word_offset + 3 + i) * 2, BORDER_TILES[y + 1]);
        }
        self.game
            .edits_mut()
            .set_word((word_offset + 25) * 2, BORDER_TILES[y + 2]);
        self.game
            .edits_mut()
            .set_word((word_offset + 26) * 2, 0xffff);
        word_offset + 26
    }
    pub fn build_character_tilemap(&mut self) {
        let mut t = self.game.dialogue().tile;
        for i in 0..126 {
            self.game.edits_mut().set_strip_word(0x200 + i * 2, t);
            t = t.wrapping_add(1);
        }
        self.game.dialogue_mut().tile = t;
        self.refresh();
    }
    pub fn refresh(&mut self) {
        self.draw_border_initialize();
        self.game.dialogue_mut().box_row = self.game.dialogue().box_row.wrapping_add(0x21);
        let mut d = 0usize;
        let mut s = 0usize;
        for _ in 0..6 {
            let row = self.game.dialogue().box_row;
            self.game.edits_mut().set_word(d * 2, row.swap_bytes());
            self.game.dialogue_mut().box_row = self.game.dialogue().box_row.wrapping_add(0x20);
            self.game.edits_mut().set_word((d + 1) * 2, 0x2900);
            for i in 0..21 {
                let edits = self.game.edits_mut();
                edits.set_word((d + 2 + i) * 2, edits.strip_word(0x200 + (s + i) * 2));
            }
            d += 23;
            s += 21;
        }
        self.game.edits_mut().set_word(d * 2, 0xffff);
        self.game.display_mut().pending_map_stripes = 1;
    }
    pub fn choose_three(&mut self) {
        if self.game.dialogue().line_wait != 0 {
            let n = self.game.dialogue().line_wait.wrapping_sub(1);
            self.game.dialogue_mut().line_wait = n;
            if n == 1 {
                self.game.sounds_mut().effect_b = 36
            }
            return;
        }
        let y = (self.game.buttons().pressed_more & 0xc0) | self.game.buttons().pressed;
        if y & 0xd0 != 0 {
            self.game.sounds_mut().effect_a = 43;
            self.game.dialogue_mut().render_step = 4
        } else if y & 12 != 0 {
            let old = self.game.dialogue().choice;
            let choice = if y & 8 != 0 {
                if old == 0 { 2 } else { old - 1 }
            } else if old == 2 {
                0
            } else {
                old + 1
            };
            self.game.dialogue_mut().choice = choice;
            self.game.sounds_mut().effect_b = 32;
            self.game.dialogue_mut().number = u16::from(choice) + 6;
            self.load_character_buffer();
            self.init_vwf_state();
        }
    }
    pub fn text_initialize(&mut self) {
        self.initialize();
    }
    pub fn text_initialize_init_module_state_loop(&mut self) {
        self.initialize_state_loop();
    }
    pub fn text_init_vwf_state(&mut self) {
        self.init_vwf_state();
    }
    #[must_use]
    pub fn text_decode_cmd(&self, a: u8, next: u8) -> DecodedCommand {
        decode_command(self.assets.dialogue_flags, a, next)
    }
    pub fn text_load_character_buffer(&mut self) {
        self.load_character_buffer();
    }
    pub fn text_write_player_name(&mut self, output: &mut Vec<u8>) {
        self.write_player_name(output);
    }
    #[must_use]
    pub fn text_filter_player_name_characters(a: u8) -> u8 {
        Self::filter_player_name_character(a)
    }
    pub fn render_text_draw_border(&mut self) {
        self.draw_border();
    }
    pub fn render_text_draw_border_incremental(&mut self) {
        self.draw_border_incremental();
    }
    pub fn render_text_draw_character_tilemap(&mut self) {
        self.build_character_tilemap();
    }
    pub fn render_text_draw_message_characters(&mut self) {
        self.draw_message_characters();
    }
    pub fn render_text_draw_finish(&mut self) {
        self.draw_finish();
    }
    pub fn render_text_draw_choose2_low_or3(&mut self) {
        self.choose_two(0);
    }
    pub fn render_text_draw_choose_item(&mut self) {
        self.choose_item();
    }
    pub fn render_text_find_y_item_previous(&mut self) {
        self.find_y_item_previous();
    }
    pub fn render_text_find_y_item_next(&mut self) {
        self.find_y_item_next();
    }
    pub fn render_text_draw_selected_y_item(&mut self) {
        self.runtime
            .draw_selected_item(self.game, self.game.dialogue().choice);
    }
    pub fn render_text_draw_choose2_hi_or3(&mut self) {
        self.choose_two(2);
    }
    pub fn render_text_draw_choose3(&mut self) {
        self.choose_three();
    }
    pub fn render_text_draw_choose1_or2(&mut self) {
        self.choose_two(1);
    }
    pub fn render_text_draw_scroll(&mut self) -> bool {
        self.draw_scroll()
    }
    pub fn render_text_set_default_window_position(&mut self) {
        self.set_default_window_position();
    }
    pub fn render_text_draw_border_initialize(&mut self) {
        self.draw_border_initialize();
    }
    pub fn render_text_draw_border_row(&mut self, offset: usize, y: usize) -> usize {
        self.draw_border_row(offset, y)
    }
    pub fn text_build_character_tilemap(&mut self) {
        self.build_character_tilemap();
    }
    pub fn render_text_refresh(&mut self) {
        self.refresh();
    }
    pub fn text_generate_message_pointers(&mut self) {
        let mut pointer = 0x1c8000u32;
        for index in 0..398usize {
            if index == 359 {
                pointer = 0x0edf40;
            }
            let [low, high, bank, _] = pointer.to_le_bytes();
            self.game.dialogue_mut().places[index] = [low, high, bank];
            pointer = pointer.wrapping_add(
                self.assets
                    .messages
                    .get(index)
                    .map_or(1, |message| message.len() as u32 + 1),
            );
        }
    }
}
