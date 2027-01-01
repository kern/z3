//! Draws the objects that a room is made of.

use super::*;

impl<'a, 'h, H: DungeonHooks> Dungeon<'a, 'h, H> {
    pub fn object_fill_nx1(&mut self, count: usize, tile: u16, dst: usize) {
        for i in 0..count {
            self.set_tile(dst + i, tile);
        }
    }

    pub fn object_draw_5x4(&mut self, src: &[u16], dst: usize) {
        assert!(src.len() >= 20);
        for row in 0..5 {
            for column in 0..4 {
                self.set_tile(dst + xy(column, row), src[row * 4 + column]);
            }
        }
    }

    pub fn object_draw_4x2_both_bgs(&mut self, src: &[u16], destination: usize) {
        assert!(src.len() >= 8);
        for row in 0..2 {
            for column in 0..4 {
                let value = src[row * 4 + column];
                let offset = destination + xy(column, row);
                self.set_bg1(offset, value);
                self.set_bg2(offset, value);
            }
        }
    }

    pub fn object_chest_platform_helper(&mut self, src: &[u16], mut destination: usize) {
        assert!(src.len() >= 19);
        self.set_bg2(destination, src[0]);
        let width = usize::from(self.game.room().object_width.to_le_bytes()[0]);
        for _ in 0..width {
            self.set_bg2(destination + 1, src[3]);
            destination += 1;
        }
        self.set_bg2(destination + 1, src[6]);
        for offset in 2..=5 {
            self.set_bg2(destination + offset, src[9]);
        }
        self.set_bg2(destination + 6, src[12]);
        for _ in 0..width {
            self.set_bg2(destination + 7, src[15]);
            destination += 1;
        }
        self.set_bg2(destination + 7, src[18]);
    }

    pub fn object_hole(&mut self, src: &[u16], destination: usize) {
        self.object_size_a_to_a_plus15(4);
        let width = usize::from(self.game.room().object_width);
        assert!(!src.is_empty());
        for row in 0..width {
            self.object_fill_nx1(width, src[0], destination + xy(0, row));
        }

        let top_bottom = self.hooks.dungeon_object_data(0x63c / 2);
        assert!(top_bottom.len() >= 6);
        let edge = [
            top_bottom[0],
            top_bottom[1],
            top_bottom[2],
            top_bottom[3],
            top_bottom[4],
            top_bottom[5],
        ];
        self.set_tile(destination, edge[0]);
        self.object_fill_nx1(width - 2, edge[1], destination + 1);
        self.set_tile(destination + width - 1, edge[2]);
        let bottom = destination + xy(0, width - 1);
        self.set_tile(bottom, edge[3]);
        self.object_fill_nx1(width - 2, edge[4], bottom + 1);
        self.set_tile(bottom + width - 1, edge[5]);

        let sides = self.hooks.dungeon_object_data(0x648 / 2);
        assert!(sides.len() >= 2);
        let sides = [sides[0], sides[1]];
        for row in 1..width - 1 {
            self.set_tile(destination + xy(0, row), sides[0]);
            self.set_tile(destination + xy(width - 1, row), sides[1]);
        }
    }

    pub fn room_draw_a_many_32x32_blocks(&mut self, count: usize, src: &[u16], dst: usize) {
        assert!(src.len() >= 8);
        for block in 0..count {
            for row in 0..4 {
                for column in 0..4 {
                    self.set_tile(
                        dst + xy(block * 4 + column, row),
                        src[(row & 1) * 4 + column],
                    );
                }
            }
        }
    }

    pub fn room_draw_1x3_rightwards(&mut self, count: usize, src: &[u16], dst: usize) {
        assert!(src.len() >= count * 3);
        for column in 0..count {
            for row in 0..3 {
                self.set_tile(dst + xy(column, row), src[column * 3 + row]);
            }
        }
    }

    pub fn object_table_helper(&mut self, src: &[u16], mut dst: usize) {
        assert!(src.len() >= 4);
        let width = usize::from(self.game.room().object_width.to_le_bytes()[0]);
        self.set_tile(dst, src[0]);
        for _ in 0..width {
            self.set_tile(dst + 1, src[1]);
            self.set_tile(dst + 2, src[2]);
            dst += 2;
        }
        self.set_tile(dst + 1, src[3]);
    }

    pub fn draw_water_thing(&mut self, dst: usize, src: &[u16]) {
        assert!(src.len() >= 16);
        for row in 0..4 {
            for column in 0..4 {
                self.set_tile(dst + xy(column, row), src[row * 4 + column]);
            }
        }
    }

    pub fn room_draw_4x4(&mut self, src: &[u16], dst: usize) {
        self.room_draw_object_nx4(4, src, dst);
    }

    pub fn room_draw_object_nx4(&mut self, count: usize, src: &[u16], dst: usize) {
        assert!(src.len() >= count * 4);
        for column in 0..count {
            for row in 0..4 {
                self.set_tile(dst + xy(column, row), src[column * 4 + row]);
            }
        }
    }

    pub fn object_draw_nx4_both_bgs(&mut self, count: usize, src: &[u16], destination: usize) {
        assert!(src.len() >= count * 4);
        for column in 0..count {
            for row in 0..4 {
                let value = src[column * 4 + row];
                let offset = destination + xy(column, row);
                self.set_bg1(offset, value);
                self.set_bg2(offset, value);
            }
        }
    }

    pub fn object_draw_nx3_both_bgs(&mut self, count: usize, src: &[u16], destination: usize) {
        assert!(src.len() >= count * 3);
        for column in 0..count {
            for row in 0..3 {
                let value = src[column * 3 + row];
                let offset = destination + xy(column, row);
                self.set_bg1(offset, value);
                self.set_bg2(offset, value);
            }
        }
    }

    pub(super) fn write_both_bgs(&mut self, destination: u16, x: usize, y: usize, value: u16) {
        let offset = usize::from(destination.wrapping_add((y * 64 + x) as u16));
        self.set_bg1(offset, value);
        self.set_bg2(offset, value);
    }

    /// Exact translation of `LoadType1ObjectSubtype1`.
    pub fn load_type1_object_subtype1(&mut self, index: u8, mut dst: usize, mut dsto: u16) {
        let parameter = OBJECT_SUBTYPE1_PARAMS[usize::from(index)];
        let mut source = self
            .hooks
            .dungeon_object_data(usize::from(parameter) / 2)
            .to_vec();
        let width = |this: &Self| usize::from(this.game.room().object_width);
        match index {
            0x00 | 0xb8 | 0xb9 => {
                self.room_draw_get_object_size_1to15or32();
                for _ in 0..width(self) {
                    self.room_draw_rightwards_2x2(&source, dst);
                    dst += xy(2, 0);
                }
            }
            0x01 | 0x02 | 0xb6 | 0xb7 => {
                self.room_draw_get_object_size_1to15or26();
                for _ in 0..width(self) {
                    self.room_draw_object_nx4(2, &source, dst);
                    dst += xy(2, 0);
                }
            }
            0x03 | 0x04 => {
                self.room_draw_get_object_size_1to16();
                for _ in 0..width(self) {
                    for x in 0..2 {
                        for y in 0..4 {
                            self.write_both_bgs(dsto, x, y, source[x * 4 + y]);
                        }
                    }
                    dsto = dsto.wrapping_add(2);
                }
            }
            0x05 | 0x06 => {
                self.room_draw_get_object_size_1to16();
                for _ in 0..width(self) {
                    self.room_draw_object_nx4(2, &source, dst);
                    dst += 6;
                }
            }
            0x07 | 0x08 | 0x53 => {
                self.room_draw_get_object_size_1to16();
                for _ in 0..width(self) {
                    self.room_draw_rightwards_2x2(&source, dst);
                    dst += 2;
                }
            }
            0x09 | 0x0c | 0x0d | 0x10 | 0x11 | 0x14 => {
                self.object_size_a_to_a_plus15(6);
                for _ in 0..width(self) {
                    self.room_draw_draw_object_2x2_and1(&source, dst);
                    dst = dst.wrapping_add_signed(-63);
                }
            }
            0x0a | 0x0b | 0x0e | 0x0f | 0x12 | 0x13 => {
                self.object_size_a_to_a_plus15(6);
                for _ in 0..width(self) {
                    self.room_draw_draw_object_2x2_and1(&source, dst);
                    dst += 65;
                }
            }
            0x15..=0x20 => {
                self.object_size_a_to_a_plus15(6);
                let step = if matches!(index, 0x15 | 0x18 | 0x19 | 0x1c | 0x1d | 0x20) {
                    -63
                } else {
                    65
                };
                for _ in 0..width(self) {
                    for (y, &tile) in source.iter().take(5).enumerate() {
                        self.write_both_bgs(dsto, 0, y, tile);
                    }
                    dsto = dsto.wrapping_add_signed(step);
                }
            }
            0x21 => {
                let count =
                    (self.game.room().object_width << 2 | self.game.room().object_height) * 2 + 1;
                self.game.room_mut().object_width = count;
                self.room_draw_1x3_rightwards(2, &source, dst);
                dst += 2;
                for _ in 0..count {
                    self.room_draw_1x3_rightwards(1, &source[3..], dst);
                    dst += 1;
                }
                self.room_draw_1x3_rightwards(1, &source[6..], dst);
            }
            0x22 | 0x5f => {
                self.object_size_a_to_a_plus15(if index == 0x22 { 2 } else { 21 });
                if self.tile(dst) & 0x3ff != 0xe2 {
                    self.set_tile(dst, source[0]);
                }
                for _ in 0..width(self) {
                    dst += 1;
                    self.set_tile(dst, source[1]);
                }
                self.set_tile(dst + 1, source[2]);
            }
            0x23..=0x2e | 0x3f..=0x46 | 0xb3 | 0xb4 => {
                self.room_draw_get_object_size_1to16();
                let tile = self.tile(dst) & 0x3ff;
                if !matches!(tile, 0x1db | 0x1a6 | 0x1dd | 0x1fc) {
                    self.set_tile(dst, source[0]);
                }
                for _ in 0..width(self) {
                    dst += 1;
                    self.set_tile(dst, source[1]);
                }
                self.set_tile(dst + 1, source[2]);
            }
            0x2f | 0x30 => {
                self.object_size_a_to_a_plus15(10);
                let rail = source[0];
                let lower = index == 0x30;
                if self.tile(dst + if lower { 64 } else { 0 }) & 0x3ff != 0xe2 {
                    if lower {
                        self.set_tile(dst, rail);
                        self.set_tile(dst + 1, rail);
                        self.set_tile(dst + 64, source[1]);
                        self.set_tile(dst + 65, source[2]);
                    } else {
                        self.set_tile(dst, source[1]);
                        self.set_tile(dst + 1, source[2]);
                        self.set_tile(dst + 64, rail);
                        self.set_tile(dst + 65, rail);
                    }
                    dst += 2;
                }
                for _ in 0..width(self) {
                    self.set_tile(dst, if lower { rail } else { source[3] });
                    self.set_tile(dst + 64, if lower { source[3] } else { rail });
                    dst += 1;
                }
                if lower {
                    self.set_tile(dst, rail);
                    self.set_tile(dst + 1, rail);
                    self.set_tile(dst + 64, source[4]);
                    self.set_tile(dst + 65, source[5]);
                } else {
                    self.set_tile(dst, source[4]);
                    self.set_tile(dst + 1, source[5]);
                    self.set_tile(dst + 64, rail);
                    self.set_tile(dst + 65, rail);
                }
            }
            0x31 | 0x32 | 0x35 | 0x54 | 0x57..=0x5a => {}
            0x33 | 0xb2 | 0xba => {
                self.room_draw_get_object_size_1to16();
                for _ in 0..width(self) {
                    self.room_draw_4x4(&source, dst);
                    dst += 4;
                }
            }
            0x34 | 0x50 => {
                self.object_size_a_to_a_plus15(if index == 0x34 { 4 } else { 2 });
                for _ in 0..width(self) {
                    self.set_tile(dst, source[0]);
                    dst += 1;
                }
            }
            0x36 | 0x37 => {
                self.room_draw_get_object_size_1to16();
                for _ in 0..width(self) {
                    self.room_draw_4x4(&source, dst);
                    dst += 6;
                }
            }
            0x38 => {
                source = self.hooks.dungeon_object_data(0xe26 / 2).to_vec();
                self.room_draw_get_object_size_1to16();
                for _ in 0..width(self) {
                    self.room_draw_1x3_rightwards(2, &source, dst);
                    dst += 4;
                }
            }
            0x39 | 0x3d => {
                self.room_draw_get_object_size_1to16();
                for _ in 0..width(self) {
                    self.room_draw_object_nx4(2, &source, dst);
                    dst += 6;
                }
            }
            0x3a | 0x3b => {
                self.room_draw_get_object_size_1to16();
                for _ in 0..width(self) {
                    self.room_draw_1x3_rightwards(4, &source, dst);
                    dst += 8;
                }
            }
            0x3c => {
                source = self.hooks.dungeon_object_data(0x8ca / 2).to_vec();
                self.room_draw_get_object_size_1to16();
                for _ in 0..width(self) {
                    self.room_draw_rightwards_2x2(&source, dst);
                    self.room_draw_rightwards_2x2(&source[4..], dst + 384);
                    dst += 4;
                }
            }
            0x3e | 0x4b => {
                self.room_draw_get_object_size_1to16();
                for _ in 0..width(self) {
                    self.room_draw_rightwards_2x2(&source, dst);
                    dst += 14;
                }
            }
            0x47 => {
                self.room_draw_get_object_size_1to16();
                let count = self.game.room().object_width << 1;
                self.game.room_mut().object_width = count;
                self.room_draw_draw_object_2x2_and1(&source, dst);
                dst += 1;
                for _ in 0..count {
                    self.room_draw_draw_object_2x2_and1(&source[5..], dst);
                    dst += 1;
                }
                self.room_draw_draw_object_2x2_and1(&source[10..], dst);
            }
            0x48 => {
                self.room_draw_get_object_size_1to16();
                let count = self.game.room().object_width << 1;
                self.game.room_mut().object_width = count;
                self.room_draw_1x3_rightwards(1, &source, dst);
                dst += 1;
                for _ in 0..count {
                    for y in 0..3 {
                        self.set_tile(dst + y * 64, source[3 + y]);
                    }
                    dst += 1;
                }
                self.room_draw_1x3_rightwards(1, &source[6..], dst);
            }
            0x49 | 0x4a | 0x55 | 0x56 => {
                self.room_draw_get_object_size_1to16();
                self.room_draw_downwards_4x2_variable_spacing(
                    if index >= 0x55 { 12 } else { 4 },
                    &source,
                    dst,
                );
            }
            0x4c => {
                self.room_draw_get_object_size_1to16();
                let count = self.game.room().object_width << 1;
                self.game.room_mut().object_width = count;
                self.room_draw_rightward_bar_segment(&source, dst);
                dst += 1;
                for _ in 0..count {
                    self.room_draw_rightward_bar_segment(&source[3..], dst);
                    dst += 1;
                }
                self.room_draw_rightward_bar_segment(&source[6..], dst);
            }
            0x4d..=0x4f => {
                self.room_draw_get_object_size_1to16();
                self.room_draw_object_nx4(1, &source, dst);
                dst += 1;
                for _ in 0..width(self) {
                    self.room_draw_object_nx4(2, &source[4..], dst);
                    dst += 2;
                }
                self.room_draw_rightward_shelf_end(&source[12..], dst);
            }
            0x51 | 0x52 | 0x5b | 0x5c => {
                self.room_draw_get_object_size_1to16();
                let count = width(self);
                self.room_draw_1x3_rightwards(2, &source, dst);
                dst += 2;
                for _ in 1..count {
                    self.room_draw_1x3_rightwards(2, &source[6..], dst);
                    dst += 2;
                }
                self.room_draw_1x3_rightwards(2, &source[12..], dst);
            }
            0x5d => {
                self.room_draw_get_object_size_1to16();
                let count = self.game.room().object_width + 1;
                self.game.room_mut().object_width = count;
                self.room_draw_1x3_rightwards(2, &source, dst);
                dst += 2;
                for _ in 0..count {
                    self.room_draw_rightward_bar_segment(&source[6..], dst);
                    dst += 1;
                }
                self.room_draw_1x3_rightwards(2, &source[9..], dst);
            }
            0x5e | 0xbb => {
                self.room_draw_get_object_size_1to16();
                for _ in 0..width(self) {
                    self.room_draw_rightwards_2x2(&source, dst);
                    dst += 4;
                }
            }
            0x60 | 0x92 | 0x93 => {
                self.room_draw_get_object_size_1to15or32();
                for _ in 0..width(self) {
                    self.room_draw_rightwards_2x2(&source, dst);
                    dst += 128;
                }
            }
            0x61 | 0x62 | 0x90 | 0x91 => {
                self.room_draw_get_object_size_1to15or26();
                self.room_draw_downwards_4x2_variable_spacing(128, &source, dst);
            }
            0x63 | 0x64 => {
                self.room_draw_get_object_size_1to16();
                for _ in 0..width(self) {
                    for y in 0..2 {
                        for x in 0..4 {
                            self.write_both_bgs(dsto, x, y, source[y * 4 + x]);
                        }
                    }
                    dsto = dsto.wrapping_add(128);
                }
            }
            0x65 | 0x66 => {
                self.room_draw_get_object_size_1to16();
                self.room_draw_downwards_4x2_variable_spacing(384, &source, dst);
            }
            0x67 | 0x68 | 0x7d => {
                self.room_draw_get_object_size_1to16();
                for _ in 0..width(self) {
                    self.room_draw_rightwards_2x2(&source, dst);
                    dst += 128;
                }
            }
            0x69 | 0x8a => {
                self.object_size_a_to_a_plus15(if index == 0x69 { 2 } else { 21 });
                if self.tile(dst) & 0x3ff != 0xe3 {
                    self.set_tile(dst, source[0]);
                }
                for _ in 0..width(self) {
                    dst += 64;
                    self.set_tile(dst, source[1]);
                }
                self.set_tile(dst + 64, source[2]);
            }
            0x6a | 0x6b | 0x79 | 0x7a | 0x8d | 0x8e => {
                self.room_draw_get_object_size_1to16();
                for _ in 0..width(self) {
                    self.set_tile(dst, source[0]);
                    dst += 64;
                }
            }
            0x6c | 0x6d => {
                self.object_size_a_to_a_plus15(10);
                let rail = source[0];
                let right = index == 0x6d;
                if self.tile(dst + if right { 1 } else { 0 }) & 0x3ff != 0xe3 {
                    if right {
                        self.set_tile(dst, rail);
                        self.set_tile(dst + 64, rail);
                        self.set_tile(dst + 1, source[1]);
                        self.set_tile(dst + 65, source[2]);
                    } else {
                        self.set_tile(dst, source[1]);
                        self.set_tile(dst + 64, source[2]);
                        self.set_tile(dst + 1, rail);
                        self.set_tile(dst + 65, rail);
                    }
                    dst += 128;
                }
                for _ in 0..width(self) {
                    self.set_tile(dst, if right { rail } else { source[3] });
                    self.set_tile(dst + 1, if right { source[3] } else { rail });
                    dst += 64;
                }
                if right {
                    self.set_tile(dst, rail);
                    self.set_tile(dst + 64, rail);
                    self.set_tile(dst + 1, source[4]);
                    self.set_tile(dst + 65, source[5]);
                } else {
                    self.set_tile(dst, source[4]);
                    self.set_tile(dst + 64, source[5]);
                    self.set_tile(dst + 1, rail);
                    self.set_tile(dst + 65, rail);
                }
            }
            0x6e | 0x6f | 0x72 | 0x7e => {}
            0x70 | 0x94 => {
                self.room_draw_get_object_size_1to16();
                for _ in 0..width(self) {
                    self.room_draw_4x4(&source, dst);
                    dst += 256;
                }
            }
            0x71 => {
                self.object_size_a_to_a_plus15(4);
                for _ in 0..width(self) {
                    self.set_tile(dst, source[0]);
                    dst += 64;
                }
            }
            0x73 | 0x74 => {
                self.room_draw_get_object_size_1to16();
                for _ in 0..width(self) {
                    self.room_draw_4x4(&source, dst);
                    dst += 384;
                }
            }
            0x75 | 0x87 => {
                self.room_draw_get_object_size_1to16();
                for _ in 0..width(self) {
                    self.room_draw_object_nx4(2, &source, dst);
                    dst += 384;
                }
            }
            0x76 | 0x77 => {
                self.room_draw_get_object_size_1to16();
                for _ in 0..width(self) {
                    self.room_draw_object_nx4(3, &source, dst);
                    dst += 512;
                }
            }
            0x78 | 0x7b => {
                self.room_draw_get_object_size_1to16();
                for _ in 0..width(self) {
                    self.room_draw_rightwards_2x2(&source, dst);
                    dst += 896;
                }
            }
            0x7c => {
                self.room_draw_get_object_size_1to16();
                let count = self.game.room().object_width + 1;
                self.game.room_mut().object_width = count;
                for _ in 0..count {
                    self.set_tile(dst, source[0]);
                    dst += 64;
                }
            }
            0x7f | 0x80 => {
                self.room_draw_get_object_size_1to16();
                for _ in 0..width(self) {
                    self.room_draw_object_nx4(2, &source, dst);
                    dst += 768;
                }
            }
            0x81..=0x84 => {
                self.room_draw_get_object_size_1to16();
                for _ in 0..width(self) {
                    self.room_draw_object_nx4(3, &source, dst);
                    dst += 384;
                }
            }
            0x85 | 0x86 => {
                self.room_draw_get_object_size_1to16();
                let count = width(self);
                self.object_draw_3x2(&source, dst);
                dst += 128;
                for _ in 1..count {
                    self.object_draw_3x2(&source[6..], dst);
                    dst += 128;
                }
                self.object_draw_3x2(&source[12..], dst);
            }
            0x88 => {
                self.room_draw_get_object_size_1to16();
                let count = width(self);
                self.room_draw_rightwards_2x2(&source, dst);
                dst += 128;
                for _ in 0..count {
                    self.set_tile(dst, source[4]);
                    self.set_tile(dst + 1, source[5]);
                    dst += 64;
                }
                self.room_draw_1x3_rightwards(2, &source[6..], dst);
            }
            0x89 => {
                self.room_draw_get_object_size_1to16();
                for _ in 0..width(self) {
                    self.room_draw_rightwards_2x2(&source, dst);
                    dst += 256;
                }
            }
            0x8b | 0x8c => {
                self.object_size_a_to_a_plus15(8);
                for _ in 0..width(self) {
                    self.set_tile(dst, source[0]);
                    dst += 64;
                }
            }
            0x8f => {
                self.object_size_a_to_a_plus15(2);
                let count = self.game.room().object_width << 1;
                self.game.room_mut().object_width = count;
                self.set_tile(dst, source[0]);
                self.set_tile(dst + 1, source[1]);
                for _ in 0..count {
                    self.set_tile(dst + 64, source[2]);
                    self.set_tile(dst + 65, source[3]);
                    dst += 64;
                }
            }
            0x95 | 0x96 => {
                self.room_draw_get_object_size_1to16();
                for _ in 0..width(self) {
                    if index == 0x95 {
                        self.room_draw_single_pot(&source, dst, dsto);
                    } else {
                        self.room_draw_hammer_peg_single(&source, dst, dsto);
                    }
                    dst += 128;
                    dsto = dsto.wrapping_add(128);
                }
            }
            0x97..=0x9f | 0xad..=0xaf | 0xbe | 0xbf => {}
            0xa0 | 0xa5 | 0xa9 => {
                self.object_size_a_to_a_plus15(4);
                let mut count = width(self);
                while count != 0 {
                    self.object_fill_nx1(count, source[0], dst);
                    dst += 64;
                    count -= 1;
                }
            }
            0xa1 | 0xa6 | 0xaa => {
                self.object_size_a_to_a_plus15(4);
                let count = width(self);
                for n in 1..=count {
                    self.object_fill_nx1(n, source[0], dst);
                    dst += 64;
                }
            }
            0xa2 | 0xa7 | 0xab => {
                self.object_size_a_to_a_plus15(4);
                let mut count = width(self);
                while count != 0 {
                    self.object_fill_nx1(count, source[0], dst);
                    dst += 65;
                    count -= 1;
                }
            }
            0xa3 | 0xa8 | 0xac => {
                self.object_size_a_to_a_plus15(4);
                let mut count = width(self);
                while count != 0 {
                    self.object_fill_nx1(count, source[0], dst);
                    dst = dst.wrapping_add_signed(-63);
                    count -= 1;
                }
            }
            0xa4 => self.object_hole(&source, dst),
            0xb0 | 0xb1 => {
                self.object_size_a_to_a_plus15(8);
                self.object_fill_nx1(width(self), source[0], dst);
            }
            0xb5 => {
                source = self.hooks.dungeon_object_data(0xb16 / 2).to_vec();
                self.room_draw_get_object_size_1to16();
                for _ in 0..width(self) {
                    self.room_draw_object_nx4(2, &source, dst);
                    dst += 2;
                }
            }
            0xbc | 0xbd => {
                self.room_draw_get_object_size_1to16();
                for _ in 0..width(self) {
                    if index == 0xbc {
                        self.room_draw_single_pot(&source, dst, dsto);
                    } else {
                        self.room_draw_hammer_peg_single(&source, dst, dsto);
                    }
                    dst += 2;
                    dsto = dsto.wrapping_add(2);
                }
            }
            0xc0 | 0xc2 => {
                let tile = source[0];
                for by in 0..=usize::from(self.game.room().object_height) {
                    for bx in 0..=usize::from(self.game.room().object_width) {
                        for y in 0..4 {
                            for x in 0..4 {
                                self.set_tile(dst + xy(bx * 4 + x, by * 4 + y), tile);
                            }
                        }
                    }
                }
            }
            0xc1 => {
                let object_width = self.game.room().object_width.wrapping_add(4);
                let object_height = self.game.room().object_height.wrapping_add(1);
                self.game.room_mut().object_width = object_width;
                self.game.room_mut().object_height = object_height;
                let origin = dst;
                self.room_draw_1x3_rightwards(3, &source, dst);
                dst += 3;
                for _ in 0..object_width {
                    self.room_draw_1x3_rightwards(2, &source[9..], dst);
                    dst += 2;
                }
                self.room_draw_1x3_rightwards(3, &source[15..], dst);
                dst = origin + 192;
                for _ in 0..object_height {
                    let mut row = dst;
                    self.object_draw_3x2(&source[24..], row);
                    row += 3;
                    for _ in 0..object_width {
                        self.room_draw_rightwards_2x2(&source[30..], row);
                        row += 2;
                    }
                    self.object_draw_3x2(&source[34..], row);
                    dst += 128;
                }
                let bottom_origin = dst;
                self.room_draw_1x3_rightwards(3, &source[40..], dst);
                dst += 3;
                for _ in 0..object_width {
                    self.room_draw_1x3_rightwards(2, &source[49..], dst);
                    dst += 2;
                }
                self.room_draw_1x3_rightwards(3, &source[55..], dst);
                let overlay = self.hooks.dungeon_object_data(0x590 / 2).to_vec();
                let overlay_dst = bottom_origin.wrapping_add_signed(
                    (object_width + 2) as isize - (object_height + 1) as isize * 64,
                );
                self.room_draw_rightwards_2x2(&overlay, overlay_dst);
            }
            0xc3 | 0xd7 => {
                let object_width = self.game.room().object_width.wrapping_add(1);
                let object_height = self.game.room().object_height.wrapping_add(1);
                self.game.room_mut().object_width = object_width;
                self.game.room_mut().object_height = object_height;
                for _ in 0..object_height {
                    for bx in 0..object_width {
                        for y in 0..3 {
                            for x in 0..3 {
                                self.set_tile(dst + xy(usize::from(bx) * 3 + x, y), source[0]);
                            }
                        }
                    }
                    dst += 192;
                }
                self.game.room_mut().object_height = 0;
            }
            0xc4 | 0xdb | 0xc5..=0xca | 0xd1 | 0xd2 | 0xd9 | 0xdf..=0xe8 => {
                if index == 0xc4 {
                    source = self
                        .hooks
                        .dungeon_object_data(usize::from(self.game.room().second_floor_tiles) / 2)
                        .to_vec();
                } else if index == 0xdb {
                    source = self
                        .hooks
                        .dungeon_object_data(usize::from(self.game.room().first_floor_tiles) / 2)
                        .to_vec();
                }
                let object_width = self.game.room().object_width.wrapping_add(1);
                let object_height = self.game.room().object_height.wrapping_add(1);
                self.game.room_mut().object_width = object_width;
                self.game.room_mut().object_height = object_height;
                for _ in 0..object_height {
                    self.room_draw_a_many_32x32_blocks(usize::from(object_width), &source, dst);
                    dst += 256;
                }
                self.game.room_mut().object_height = 0;
            }
            0xcd | 0xce => {
                if !self.room_draw_check_if_wall_is_moved() {
                    return;
                }
                self.game.room_mut().front_follows_floor =
                    self.game.room().front_follows_floor.wrapping_add(1);
                let size0 =
                    usize::from(MOVING_WALL_SIZES0[usize::from(self.game.room().object_width & 3)]);
                let size1 = usize::from(
                    MOVING_WALL_SIZES1[usize::from(self.game.room().object_height & 3)],
                );
                self.game.room_mut().wall_size =
                    (self.game.room().object_height as u8).wrapping_mul(2);
                if index == 0xcd {
                    self.moving_wall_fill_replacement_buffer(
                        dsto.wrapping_sub(size1 as u16).wrapping_sub(1),
                    );
                    let wall = self.hooks.dungeon_object_data(0x3d8 / 2).to_vec();
                    let mut column = dst.wrapping_add_signed(-(size1 as isize));
                    for _ in 0..size1 {
                        self.set_tile(column, wall[0]);
                        let mut p = column;
                        for _ in 0..size0 * 2 + 4 {
                            self.set_tile(p + 64, wall[1]);
                            p += 64;
                        }
                        self.set_tile(p + 64, wall[2]);
                        column += 1;
                    }
                    let face = self.hooks.dungeon_object_data(0x72a / 2).to_vec();
                    self.room_draw_1x3_rightwards(3, &face, dst);
                    dst += 192;
                    for _ in 0..size0 {
                        self.object_draw_3x2(&face[9..], dst);
                        dst += 128;
                    }
                    self.room_draw_1x3_rightwards(3, &face[15..], dst);
                } else {
                    self.moving_wall_fill_replacement_buffer(dsto.wrapping_add(3 + size1 as u16));
                    let face = self.hooks.dungeon_object_data(0x75a / 2).to_vec();
                    let mut p = dst;
                    self.room_draw_1x3_rightwards(3, &face, p);
                    p += 192;
                    for _ in 0..size0 {
                        self.object_draw_3x2(&face[9..], p);
                        p += 128;
                    }
                    self.room_draw_1x3_rightwards(3, &face[15..], p);
                    let wall = self.hooks.dungeon_object_data(0x3d8 / 2).to_vec();
                    let mut column = dst + 3;
                    for _ in 0..size1 {
                        self.set_tile(column, wall[0]);
                        let mut q = column;
                        for _ in 0..size0 * 2 + 4 {
                            self.set_tile(q + 64, wall[1]);
                            q += 64;
                        }
                        self.set_tile(q + 64, wall[2]);
                        column += 1;
                    }
                }
            }
            0xd8 => {
                let object_width = self.game.room().object_width.wrapping_add(2);
                let object_height = self.game.room().object_height.wrapping_add(2);
                self.game.room_mut().object_width = object_width;
                self.game.room_mut().object_height = object_height;
                self.game.window_mut().pool_half_width = object_width << 4;
                self.game.window_mut().pool_half_height = object_height << 4;
                self.game.window_mut().pool_full_height = (object_height << 4).wrapping_sub(24);
                self.game.window_mut().pool_x = ((dsto & 0x3f) << 3)
                    .wrapping_add(object_width << 4)
                    .wrapping_add(self.game.room().corner_x);
                self.game.window_mut().pool_y = ((dsto & 0xfc0) >> 3)
                    .wrapping_add(object_height << 4)
                    .wrapping_add(self.game.room().corner_y);
                if self.game.room().progress & 0x800 != 0 {
                    self.game.room_mut().tags[0x1] = 0;
                    self.game.room_mut().back_layer = 0;
                    self.game.stairs_mut().dry_end = self.game.room().wet_stairs_up_north;
                    self.game.stairs_mut().dry_ladders_end = self.game.room().active_ladders;
                    self.game.room_mut().active_ladders = 0;
                    self.game.room_mut().wet_stairs_up_north = 0;
                    self.game.room_mut().wet_stairs = self.game.room().wet_stairs_up_south;
                    self.game.room_mut().wet_stairs_up_south = 0;
                    dsto = dsto
                        .wrapping_add((object_width - 1) << 1)
                        .wrapping_add((object_height - 1) << 7);
                    let water = self.hooks.dungeon_object_data(0x1438 / 2).to_vec();
                    self.draw_water_thing(usize::from(dsto), &water);
                } else {
                    source = self.hooks.dungeon_object_data(0x110 / 2).to_vec();
                    for _ in 0..object_height {
                        self.room_draw_a_many_32x32_blocks(usize::from(object_width), &source, dst);
                        dst += 256;
                    }
                    self.game.room_mut().object_height = 0;
                }
            }
            0xda => {
                let object_width = self.game.room().object_width.wrapping_add(2);
                let object_height = self.game.room().object_height.wrapping_add(2);
                self.game.room_mut().object_width = object_width;
                self.game.room_mut().object_height = object_height;
                self.game.window_mut().pool_half_width = (object_width << 4).wrapping_sub(24);
                self.game.window_mut().pool_full_height = (object_height << 4).wrapping_sub(8);
                self.game.window_mut().pool_half_height =
                    self.game.window().pool_full_height.wrapping_sub(24);
                self.game.window_mut().stream_length = 0;
                self.game.window_mut().pool_x = ((dsto & 0x3f) << 3)
                    .wrapping_add(object_width << 4)
                    .wrapping_add(self.game.room().corner_x);
                self.game.window_mut().pool_y = ((dsto & 0xfc0) >> 3)
                    .wrapping_add(object_height << 4)
                    .wrapping_add(self.game.room().corner_y)
                    .wrapping_sub(8);
                if self.game.room().progress & 0x800 != 0 {
                    self.game.room_mut().tags[0x1] = 0;
                } else {
                    self.game.room_mut().back_layer = 0;
                    self.game.stairs_mut().dry_end = self.game.room().wet_stairs_up_north;
                    self.game.stairs_mut().dry_ladders_end = self.game.room().active_ladders;
                    self.game.room_mut().active_ladders = 0;
                    self.game.room_mut().wet_stairs_up_north = 0;
                    self.game.room_mut().wet_stairs = self.game.room().wet_stairs_up_south;
                    self.game.room_mut().wet_stairs_up_south = 0;
                }
                source = self.hooks.dungeon_object_data(0x110 / 2).to_vec();
                let rows = object_height * 2 - 1;
                for _ in 0..rows {
                    let row = dst;
                    for _ in 0..object_width {
                        for y in 0..2 {
                            for x in 0..4 {
                                self.set_tile(dst + xy(x, y), source[y * 4 + x]);
                            }
                        }
                        dst += 4;
                    }
                    dst = row + 128;
                }
            }
            0xdc => {
                if self.game.sequence().rows[0] == 0x4000 {
                    dsto |= 0x1000;
                }
                let object_width = self.game.room().object_width.wrapping_add(1);
                let object_height = self
                    .game
                    .room()
                    .object_height
                    .wrapping_mul(2)
                    .wrapping_add(5);
                self.game.room_mut().object_width = object_width;
                self.game.room_mut().object_height = object_height;
                source = self.hooks.dungeon_object_data(0xab4 / 2).to_vec();
                for _ in 0..object_height {
                    self.object_chest_platform_helper(&source, usize::from(dsto));
                    dsto = dsto.wrapping_add(64);
                }
                self.object_chest_platform_helper(&source[1..], usize::from(dsto));
                dsto = dsto.wrapping_add(64);
                self.object_chest_platform_helper(&source[2..], usize::from(dsto));
                self.game.room_mut().object_height = 0;
            }
            0xdd => {
                let object_width = self.game.room().object_width.wrapping_add(1);
                let middle = self
                    .game
                    .room()
                    .object_height
                    .wrapping_mul(2)
                    .wrapping_add(1);
                self.game.room_mut().object_width = object_width;
                self.game.room_mut().object_height = middle;
                self.object_table_helper(&source, dst);
                dst += 64;
                for _ in 0..middle {
                    self.object_table_helper(&source[4..], dst);
                    dst += 64;
                }
                self.object_table_helper(&source[8..], dst);
                dst += 64;
                self.object_table_helper(&source[12..], dst);
                self.game.room_mut().object_height = 0;
            }
            0xde => {
                let object_width = self.game.room().object_width.wrapping_add(1);
                let object_height = self.game.room().object_height.wrapping_add(1);
                self.game.room_mut().object_width = object_width;
                self.game.room_mut().object_height = object_height;
                for _ in 0..object_height {
                    let mut row = dst;
                    for _ in 0..object_width {
                        self.room_draw_rightwards_2x2(&source, row);
                        row += 2;
                    }
                    dst += 128;
                }
                self.game.room_mut().object_height = 0;
            }
            0xcb | 0xcc | 0xcf | 0xd0 | 0xd3..=0xd6 | 0xe9..=0xf7 | 0xf8..=0xff => {
                panic!("invalid subtype-1 object {index:#04x}")
            }
        }
    }

    pub fn load_type1_object_subtype2(&mut self, index: u8, destination: usize, dsto: u16) {
        let offset = OBJECT_SUBTYPE2_PARAMS[usize::from(index)];
        let source = self
            .hooks
            .dungeon_object_data(usize::from(offset >> 1))
            .to_vec();
        match index {
            0x00..=0x07 | 0x1c | 0x24 | 0x25 | 0x29 => {
                self.room_draw_object_nx4(4, &source, destination);
            }
            0x08..=0x0f => self.object_draw_nx4_both_bgs(4, &source, usize::from(dsto)),
            0x10..=0x13 => self.object_draw_nx4_both_bgs(3, &source, usize::from(dsto)),
            0x14..=0x17 => self.object_draw_nx3_both_bgs(4, &source, usize::from(dsto)),
            0x18..=0x1b | 0x27 | 0x2b | 0x34 => {
                self.room_draw_rightwards_2x2(&source, destination);
            }
            0x1d | 0x21 | 0x26 => self.room_draw_1x3_rightwards(2, &source, destination),
            0x1e => self.room_draw_rightwards_2x2(&source, destination),
            0x1f => {
                let count = self.game.room().star_switches_end;
                let layer = self.object_layer();
                self.game.room_mut().star_switches[usize::from(count / 2)] = dsto | layer;
                self.game.room_mut().star_switches_end = count.wrapping_add(2);
                self.room_draw_rightwards_2x2(&source, destination);
            }
            0x20 => {
                self.game.room_mut().lit_torches = self.game.room().lit_torches.wrapping_add(1);
                self.room_draw_rightwards_2x2(&source, destination);
            }
            0x22 | 0x28 => self.object_draw_5x4(&source, destination),
            0x23 => self.room_draw_1x3_rightwards(4, &source, destination),
            0x2a => {
                self.game.room_mut().object_width = 1;
                self.room_draw_downwards_4x2_variable_spacing(1, &source, destination);
            }
            0x2c => self.room_draw_1x3_rightwards(6, &source, destination),
            0x2d..=0x3f => {
                self.load_type1_object_subtype2_stairs(index, destination, dsto, &source)
            }
            _ => panic!("invalid subtype-2 object"),
        }
    }

    /// Exact translation of `LoadType1ObjectSubtype3`.
    pub fn load_type1_object_subtype3(&mut self, index: u8, dst: usize, dsto: u16) {
        let offset = OBJECT_SUBTYPE3_PARAMS[usize::from(index)];
        let mut source = self
            .hooks
            .dungeon_object_data(usize::from(offset >> 1))
            .to_vec();
        match index {
            0x00 => {
                let room = usize::from(self.game.room().number);
                let open = if self.game.room().tags[0x1] == 27 {
                    self.game.history().room(room) & 0x100 != 0
                } else {
                    self.game.room().tags[0x1] == 25 && self.game.room().progress & 0x800 != 0
                };
                if open {
                    source = self.hooks.dungeon_object_data(0x162c / 2).to_vec();
                    self.room_draw_water_holding_object(5, &source, dst);
                } else {
                    self.game.room_mut().water_basin = dsto.wrapping_mul(2);
                    self.room_draw_water_holding_object(3, &source, dst);
                }
            }
            0x01 => {
                source = self.hooks.dungeon_object_data(0x162c / 2).to_vec();
                self.room_draw_water_holding_object(5, &source, dst);
            }
            0x02 => self.room_draw_water_holding_object(7, &source, dst),
            0x03 | 0x0e => {
                self.game.room_mut().has_rails = self.game.room().has_rails.wrapping_add(1);
                self.set_tile(dst, source[0]);
            }
            0x04..=0x0c | 0x0f => self.set_tile(dst, source[0]),
            0x0d | 0x17 => self.load_subtype3_prison_cell(dsto),
            0x10
            | 0x11
            | 0x13
            | 0x1a
            | 0x22..=0x25
            | 0x3e..=0x46
            | 0x49
            | 0x4a
            | 0x4f..=0x53
            | 0x56..=0x59
            | 0x5e
            | 0x5f
            | 0x63..=0x65
            | 0x75
            | 0x7c..=0x7e => {
                self.room_draw_rightwards_2x2(&source, dst);
            }
            0x12 => {
                if self.game.room().progress & 0x1000 != 0 {
                    return;
                }
                source = self.hooks.dungeon_object_data(0x1dd6 / 2).to_vec();
                let layer = self.object_layer();
                let base = usize::from(dsto | layer);
                for column in 0..3 {
                    for row in [0, 3, 6] {
                        self.set_bg2(base + xy(column * 2, row), source[0]);
                    }
                    for row in [1, 4, 7] {
                        self.set_bg2(base + xy(column * 2, row), source[1]);
                    }
                }
            }
            0x14 | 0x4e | 0x67 | 0x68 | 0x6c | 0x6d | 0x79 => {
                self.room_draw_1x3_rightwards(4, &source, dst);
            }
            0x15 => {
                if self.game.room().progress & 0x8000 == 0 {
                    source = self.hooks.dungeon_object_data(0x1dfa / 2).to_vec();
                    self.room_draw_some_big_decors(10, &source, usize::from(dsto));
                }
            }
            0x16 => self.room_draw_hammer_peg_single(&source, dst, dsto),
            0x18 => {
                let count = self.game.room().big_locks_end;
                let slot = usize::from(count >> 1);
                self.game.room_mut().big_locks_end = count.wrapping_add(2);
                if self.game.room().progress & CHEST_OPEN_MASKS[slot] == 0 {
                    self.game.room_mut().chest_places[slot] = dsto.wrapping_mul(2);
                    source = self.hooks.dungeon_object_data(0x1494 / 2).to_vec();
                    self.room_draw_rightwards_2x2(&source, dst);
                } else {
                    self.game.room_mut().chest_places[slot] = 0;
                }
            }
            0x19 => self.load_subtype3_chest(dst, dsto),
            0x1b | 0x1c => {
                if index == 0x1b {
                    let end = self.game.stairs().steps_end;
                    self.game.set_inner_place(usize::from(end / 2), dsto);
                    self.game.stairs_mut().steps_end = end.wrapping_add(2);
                } else {
                    let stairs = self.game.stairs_mut();
                    let end = stairs.steps_down_end;
                    stairs.step_places[usize::from(end / 2)] = dsto;
                    stairs.steps_down_end = end.wrapping_add(2);
                }
                self.draw_subtype3_stair_both_bgs(&source, dsto);
            }
            0x1d => self.load_subtype3_wet_stairs(&source, dst, dsto),
            0x1e..=0x21 => {
                let kind = match index {
                    0x1e => StairKind::UpStraightNorth,
                    0x1f => StairKind::DownStraightNorth,
                    0x20 => StairKind::UpStraightSouth,
                    _ => StairKind::DownStraightSouth,
                };
                self.game.stairs_mut().record(kind, dsto);
                self.room_draw_object_nx4(4, &source, dst);
            }
            0x26..=0x29 => self.load_subtype3_lower_stairs(index, &source, dsto),
            0x2a => {
                for (destination, source_offset) in [
                    (0x514, 0x16dc),
                    (0x554, 0x17f6),
                    (0x1514, 0x1914),
                    (0x1554, 0x1a2a),
                ] {
                    self.room_draw_single_lamp_cone(destination, source_offset);
                }
            }
            0x2b => self.draw_big_gray_segment(0x1010, &source, dst, dsto),
            0x2c => {
                for (state, source_offset, delta) in [
                    (0x2020, 0xe62, 0u16),
                    (0x2121, 0xe6a, 2),
                    (0x2222, 0xe72, 128),
                    (0x2323, 0xe7a, 130),
                ] {
                    source = self.hooks.dungeon_object_data(source_offset / 2).to_vec();
                    self.draw_big_gray_segment(
                        state,
                        &source,
                        dst + usize::from(delta),
                        dsto.wrapping_add(delta),
                    );
                }
            }
            object @ (0x2d | 0x2e | 0x54) => {
                self.hooks
                    .draw_scene_object(&mut self.game, object, &source, dst, dsto);
            }
            0x2f => self.room_draw_single_pot(&source, dst, dsto),
            0x30 => self.draw_big_gray_segment(0x1212, &source, dst, dsto),
            0x31 => {
                let count = self.game.room().chests_end;
                let slot = usize::from(count >> 1);
                let layer = self.object_layer() * 2;
                self.game.room_mut().chest_places[slot] = dsto.wrapping_mul(2) | 0x8000 | layer;
                let open = self.game.room().progress & CHEST_OPEN_MASKS[slot] != 0;
                if open {
                    self.game.room_mut().chest_places[slot] = 0;
                }
                let next = count.wrapping_add(2);
                self.game.room_mut().chests_end = next;
                self.game.room_mut().big_locks_end = next;
                source = self
                    .hooks
                    .dungeon_object_data(if open { 0x14c4 / 2 } else { 0x14ac / 2 })
                    .to_vec();
                self.room_draw_1x3_rightwards(4, &source, dst);
            }
            0x32 => self.room_draw_1x3_rightwards(4, &source, dst),
            0x33 => {
                let room = usize::from(self.game.room().number);
                if self.game.room().tags[0x1] == 27 && self.game.history().room(room) & 0x100 == 0 {
                    self.game.room_mut().back_layer = 0;
                    self.load_subtype3_wet_stairs(&source, dst, dsto);
                } else {
                    if self.game.room().tags[0x1] == 27 {
                        self.game.display_mut().blend_control = 2;
                        self.game.display_mut().blend_mode = 0x62;
                    }
                    let count = self.game.room().wet_stairs_up_south;
                    self.game.stairs_mut().step_places[usize::from(count / 2)] = dsto;
                    self.game.room_mut().wet_stairs_up_south = count.wrapping_add(2);
                    self.room_draw_4x4(&source, dst);
                }
            }
            0x34..=0x39 => panic!("invalid subtype-3 object {index:#04x}"),
            0x3a | 0x3b => {
                self.room_draw_1x3_rightwards(4, &source, dst);
                self.room_draw_1x3_rightwards(4, &source[12..], dst + xy(0, 3));
            }
            0x3c | 0x3d | 0x5c => self.room_draw_object_nx4(6, &source, dst),
            0x47 => self.room_draw_bombable_floor(&source, dst, dsto),
            0x48 | 0x66 | 0x6b | 0x7a => self.room_draw_4x4(&source, dst),
            0x4b | 0x76 | 0x77 => self.room_draw_1x3_rightwards(8, &source, dst),
            0x4c => {
                source = self.hooks.dungeon_object_data(0x1f92 / 2).to_vec();
                self.room_draw_some_big_decors(6, &source, usize::from(dsto));
            }
            0x4d | 0x5d => self.room_draw_1x3_rightwards(6, &source, dst),
            0x55 | 0x5b => {
                for (column, &tile) in source[..3].iter().enumerate() {
                    self.set_tile(dst + xy(column, 0), tile);
                }
                for row in 1..=3 {
                    for (column, &tile) in source[3..6].iter().enumerate() {
                        self.set_tile(dst + xy(column, row), tile);
                    }
                }
                for (column, &tile) in source[6..9].iter().enumerate() {
                    self.set_tile(dst + xy(column, 4), tile);
                }
            }
            0x5a => self.room_draw_water_holding_object(2, &source, dst),
            0x60 | 0x61 => {
                self.room_draw_1x3_rightwards(3, &source, dst);
                self.room_draw_1x3_rightwards(3, &source[9..], dst + xy(0, 3));
            }
            0x62 => self.load_subtype3_large_bg1_object(dsto),
            0x69 | 0x6a | 0x6e | 0x6f => self.room_draw_object_nx4(3, &source, dst),
            0x70 => {
                self.room_draw_4x4(&source, dst);
                source = self.hooks.dungeon_object_data(0x2376 / 2).to_vec();
                self.room_draw_4x4(&source, dst + xy(0, 2));
                source = self.hooks.dungeon_object_data(0x2396 / 2).to_vec();
                self.room_draw_4x4(&source, dst + xy(0, 6));
            }
            0x71 => {
                if self.game.quest().light_falls_from_above(self.game.memory()) {
                    self.object_draw_8x8(&source, dst);
                }
            }
            0x72 => {
                if self.game.room().progress & 0x8000 == 0 {
                    self.room_draw_some_big_decors(10, &source, usize::from(dsto));
                }
            }
            0x73 => {
                source = self.hooks.dungeon_object_data(0xe0 / 2).to_vec();
                self.room_draw_floor_chunks(&source);
            }
            0x74 => self.object_draw_8x8(&source, dst),
            0x78 => {
                self.room_draw_4x4(&source, dst);
                self.room_draw_4x4(&source[16..], dst.wrapping_add_signed(254));
                self.room_draw_4x4(&source[16..], dst.wrapping_add_signed(258));
            }
            0x7b => {
                self.room_draw_a_many_32x32_blocks(5, &source, dst);
                self.room_draw_a_many_32x32_blocks(5, &source, dst + xy(0, 4));
            }
            _ => panic!("invalid subtype-3 object {index:#04x}"),
        }
    }

    pub(super) fn load_subtype3_prison_cell(&mut self, dsto: u16) {
        let source = self.object_data::<6>(0x1488);
        let layer = self.object_layer();
        let base = usize::from(dsto | layer);
        for column in 0..5 {
            self.set_bg2(base + xy(2 + column, 0), source[1]);
            self.set_bg2(base + xy(9 + column, 0), source[1]);
            for (row, source_index) in [(1, 2), (2, 4), (3, 5)] {
                self.set_bg2(base + xy(2 + column, row), source[source_index]);
                self.set_bg2(base + xy(9 + column, row), source[source_index] | 0x4000);
            }
        }
        self.set_bg2(base, source[0]);
        self.set_bg2(base + xy(15, 0), source[0] | 0x4000);
        for column in [1, 7, 8, 14] {
            self.set_bg2(base + xy(column, 0), source[1]);
        }
        self.set_bg2(base + xy(1, 2), source[3]);
        self.set_bg2(base + xy(14, 2), source[3] | 0x4000);
    }

    pub(super) fn load_subtype3_chest(&mut self, dst: usize, dsto: u16) {
        if self.game.quest().is_credits(self.game.scene().module) {
            return;
        }
        let count = self.game.room().chests_end.wrapping_add(2);
        let slot = usize::from(self.game.room().chests_end >> 1);
        self.game.room_mut().chests_end = count;
        self.game.room_mut().big_locks_end = count;
        let tag_matches =
            |tag: u8| tag == 0x27 || tag == 0x3c || tag == 0x3e || (0x29..0x33).contains(&tag);
        let tag_index = if tag_matches(self.game.room().tags[0]) {
            Some(0usize)
        } else if tag_matches(self.game.room().tags[0x1]) {
            Some(1usize)
        } else {
            None
        };
        let layer = self.object_layer();
        self.game.room_mut().chest_places[slot] = (dsto | layer).wrapping_mul(2);
        if self.game.room().progress & CHEST_OPEN_MASKS[slot] == 0 {
            if let Some(tag) = tag_index {
                if self.game.room().progress & CHEST_OPEN_MASKS[tag] == 0 {
                    return;
                }
                self.game.room_mut().tags[tag] = 0;
            }
            let source = self.object_data::<4>(0x149c);
            self.room_draw_rightwards_2x2(&source, dst);
        } else {
            self.game.room_mut().chest_places[slot] = 0;
            if let Some(tag) = tag_index {
                self.game.room_mut().tags[tag] = 0;
            }
            let source = self.object_data::<4>(0x14a4);
            self.room_draw_rightwards_2x2(&source, dst);
        }
    }

    pub(super) fn draw_subtype3_stair_both_bgs(&mut self, source: &[u16], dsto: u16) {
        for column in 0..4 {
            for row in 0..4 {
                self.write_both_bgs(dsto, column, row, source[column * 4 + row]);
            }
        }
    }

    /// The bit that says an object is drawn on the front layer.
    pub(super) fn object_layer(&self) -> u16 {
        if self.game.sequence().rows[0] == 0x4000 {
            0x1000
        } else {
            0
        }
    }

    pub(super) fn load_subtype3_wet_stairs(&mut self, source: &[u16], dst: usize, dsto: u16) {
        let count = self.game.room().wet_stairs;
        self.game.stairs_mut().step_places[usize::from(count / 2)] = dsto;
        self.game.room_mut().wet_stairs = count.wrapping_add(2);
        self.room_draw_4x4(source, dst);
    }

    pub(super) fn load_subtype3_lower_stairs(&mut self, index: u8, source: &[u16], dsto: u16) {
        let kind = match index {
            0x26 => StairKind::UpStraightNorth,
            0x27 => StairKind::DownStraightNorth,
            0x28 => StairKind::UpStraightSouth,
            0x29 => StairKind::DownStraightSouth,
            _ => unreachable!(),
        };
        let layer = self.object_layer();
        self.game.stairs_mut().record(kind, dsto | layer);
        let down = index >= 0x28;
        for column in 0..4 {
            if down {
                for row in 0..3 {
                    self.set_bg1(
                        usize::from(dsto) + xy(column, row),
                        source[column * 4 + row],
                    );
                }
                let value = source[column * 4 + 3];
                self.set_bg1(usize::from(dsto) + xy(column, 3), value);
                self.set_bg2(usize::from(dsto) + xy(column, 3), value);
            } else {
                let value = source[column * 4];
                self.set_bg1(usize::from(dsto) + column, value);
                self.set_bg2(usize::from(dsto) + column, value);
                for row in 1..4 {
                    self.set_bg1(
                        usize::from(dsto) + xy(column, row),
                        source[column * 4 + row],
                    );
                }
            }
        }
        let priority_base = if down {
            dsto.wrapping_add(256)
        } else {
            dsto.wrapping_sub(256)
        };
        for row in 0..4 {
            self.raise_tile(usize::from(priority_base.wrapping_add((row * 64) as u16)));
        }
    }

    pub(super) fn load_subtype3_large_bg1_object(&mut self, dsto: u16) {
        let source = self.object_data::<242>(0x20f6);
        let base = usize::from(dsto);
        for column in 0..22 {
            for row in 0..11 {
                self.set_bg1(base + xy(column, row), source[column * 11 + row]);
            }
        }
        let trim = self.object_data::<6>(0x22da);
        for column in 0..3 {
            self.set_bg1(base + xy(9 + column, 11), trim[column]);
            self.set_bg1(base + xy(9 + column, 12), trim[column + 3]);
        }
    }

    pub(super) fn load_type1_object_subtype2_stairs(
        &mut self,
        index: u8,
        destination: usize,
        dsto: u16,
        source: &[u16],
    ) {
        match index {
            0x2d => self.record_floor_stairs(StairKind::UpNorth, dsto, destination, 0x1088),
            0x2e | 0x2f => {
                self.record_floor_stairs(StairKind::DownSouth, dsto, destination, 0x10a8)
            }
            0x30 | 0x3d => panic!("unused subtype-2 object"),
            0x31 => {
                let old = self.game.room().inner_stairs_down_south;
                self.game.set_inner_place(usize::from(old / 2), dsto);
                let next = old.wrapping_add(2);
                let room = self.game.room_mut();
                room.inner_stairs_down_south = next;
                room.ladders = next;
                self.game.stairs_mut().dry_ladders_end = next;
                self.object_draw_nx4_both_bgs(4, source, usize::from(dsto));
            }
            0x32 => self.record_non_submerged_stairs(source, destination, dsto),
            0x33 => {
                let room = usize::from(self.game.room().number);
                if self.game.room().tags[0x1] == 27 && self.game.history().room(room) & 0x100 == 0 {
                    self.game.room_mut().back_layer = 0;
                    let tiles = self.hooks.dungeon_object_data(0x10c8 / 2).to_vec();
                    self.record_non_submerged_stairs(&tiles, destination, dsto);
                } else {
                    let old = self.game.room().wet_stairs_up_north;
                    self.game.set_inner_place(usize::from(old / 2), dsto);
                    let next = old.wrapping_add(2);
                    self.game.room_mut().wet_stairs_up_north = next;
                    self.game.room_mut().active_ladders = next;
                    let tiles = self.hooks.dungeon_object_data(0x10c8 / 2).to_vec();
                    self.room_draw_4x4(&tiles, destination);
                }
            }
            0x34 => self.room_draw_rightwards_2x2(source, destination),
            0x35 | 0x36 => self.load_water_ladder(index, destination, dsto),
            0x37 => self.load_large_water_gate(source, destination, dsto),
            0x38..=0x3b => self.load_wall_staircase(index, destination, dsto),
            0x3c => {
                self.hooks
                    .draw_scene_object(&mut self.game, 0x3c, source, destination, dsto);
            }
            0x3e => self.room_draw_1x3_rightwards(6, source, destination),
            0x3f => {
                let layer = self.object_layer();
                let base = usize::from(dsto | layer);
                for column in 0..8 {
                    for row in 0..7 {
                        self.set_bg2(base + xy(column, row), source[column * 7 + row]);
                    }
                }
            }
            _ => unreachable!(),
        }
    }

    pub(super) fn record_floor_stairs(
        &mut self,
        kind: StairKind,
        dsto: u16,
        dst: usize,
        src: usize,
    ) {
        let layer = self.object_layer();
        self.game.stairs_mut().record(kind, dsto | layer);
        let tiles = self.hooks.dungeon_object_data(src / 2).to_vec();
        self.room_draw_4x4(&tiles, dst);
    }

    pub(super) fn record_non_submerged_stairs(&mut self, source: &[u16], dst: usize, dsto: u16) {
        let old = self.game.stairs().dry_end;
        self.game.set_inner_place(usize::from(old / 2), dsto);
        let next = old.wrapping_add(2);
        let stairs = self.game.stairs_mut();
        stairs.dry_end = next;
        stairs.dry_ladders_end = next;
        self.game.set_u16(at::DUNG_NUM_WATER_LADDERS, next);
        self.room_draw_4x4(source, dst);
    }

    pub(super) fn load_water_ladder(&mut self, kind: u8, dst: usize, dsto: u16) {
        let room = usize::from(self.game.room().number);
        let inactive = kind == 0x36
            || self.game.room().tags[0x1] == 27 && self.game.history().room(room) & 0x100 == 0;
        let tiles = self.hooks.dungeon_object_data(0x1108 / 2).to_vec();
        if inactive {
            let old = self.game.room().ladders;
            self.game.set_inner_place(usize::from(old / 2), dsto);
            let next = old.wrapping_add(2);
            self.game.room_mut().ladders = next;
            self.game.stairs_mut().dry_ladders_end = next;
            self.object_draw_4x2_both_bgs(&tiles, usize::from(dsto));
        } else {
            let old = self.game.room().active_ladders;
            self.game.set_inner_place(usize::from(old / 2), dsto);
            self.game.room_mut().active_ladders = old.wrapping_add(2);
            self.game.room_mut().object_width = 1;
            self.room_draw_downwards_4x2_variable_spacing(1, &tiles, dst);
        }
    }

    pub(super) fn load_large_water_gate(&mut self, source: &[u16], dst: usize, dsto: u16) {
        if self.game.room().progress & 0x800 == 0 {
            self.room_draw_object_nx4(10, source, dst);
            self.game.room_mut().water_gate_step = 0xf;
            self.game.room_mut().water_gate = dsto.wrapping_mul(2);
        } else {
            let tiles = self.hooks.dungeon_object_data(0x13e8 / 2).to_vec();
            self.room_draw_object_nx4(10, &tiles, dst);
            let read_at = self.game.room().read_at;
            self.room_tag_operate_water_flooring();
            self.game.room_mut().read_at = read_at;
        }
    }

    pub(super) fn load_wall_staircase(&mut self, kind: u8, dst: usize, dsto: u16) {
        let (kind, src, bg1) = match kind {
            0x38 => (StairKind::UpSpiral, 0x1148, false),
            0x39 => (StairKind::DownSpiral, 0x1160, false),
            0x3a => (StairKind::UpSpiralInFront, 0x1178, true),
            _ => (StairKind::DownSpiralInFront, 0x1190, true),
        };
        let layer = self.object_layer();
        self.game
            .stairs_mut()
            .record(kind, dsto.wrapping_sub(0x40) | layer);
        let tiles = self.hooks.dungeon_object_data(src / 2).to_vec();
        self.room_draw_1x3_rightwards(4, &tiles, dst);
        let base = if bg1 { Tiles::FRONT } else { 0 };
        for p in [dsto.wrapping_sub(1), dsto.wrapping_add(4)] {
            self.raise_tile(base + usize::from(p));
        }
    }

    pub fn room_draw_rightwards_2x2(&mut self, src: &[u16], dst: usize) {
        assert!(src.len() >= 4);
        self.set_tile(dst + xy(0, 0), src[0]);
        self.set_tile(dst + xy(0, 1), src[1]);
        self.set_tile(dst + xy(1, 0), src[2]);
        self.set_tile(dst + xy(1, 1), src[3]);
    }

    pub fn object_draw_3x2(&mut self, src: &[u16], dst: usize) {
        assert!(src.len() >= 6);
        for row in 0..2 {
            for column in 0..3 {
                self.set_tile(dst + xy(column, row), src[row * 3 + column]);
            }
        }
    }

    pub fn room_draw_water_holding_object(&mut self, count: usize, src: &[u16], dst: usize) {
        assert!(src.len() >= count * 4);
        for row in 0..count {
            for column in 0..4 {
                self.set_tile(dst + xy(column, row), src[row * 4 + column]);
            }
        }
    }

    pub fn room_draw_some_big_decors(&mut self, width: usize, src: &[u16], destination: usize) {
        assert!(src.len() >= width * 8);
        let destination = destination | usize::from(self.object_layer());
        for row in 0..8 {
            for column in 0..width {
                self.set_bg2(destination + xy(column, row), src[row * width + column]);
            }
        }
    }

    pub fn object_draw_8x8(&mut self, src: &[u16], dst: usize) {
        assert!(src.len() >= 64);
        self.room_draw_4x4(&src[0..16], dst + xy(0, 0));
        self.room_draw_4x4(&src[16..32], dst + xy(4, 0));
        self.room_draw_4x4(&src[32..48], dst + xy(0, 4));
        self.room_draw_4x4(&src[48..64], dst + xy(4, 4));
    }

    pub fn room_draw_floor_chunks(&mut self, src: &[u16]) {
        assert!(src.len() >= 8);
        for quadrant in DUNGEON_QUADRANT_OFFSETS {
            let mut destination = self.dsto_ptr(quadrant / 2);
            for _ in 0..8 {
                self.room_draw_a_many_32x32_blocks(8, src, destination);
                destination += xy(0, 4);
            }
        }
    }

    pub fn room_draw_draw_floors(&mut self, level_data: &[u8]) {
        let offset = usize::from(self.game.room().read_at);
        assert!(offset < level_data.len());
        self.game
            .sequence_mut()
            .overwrite(&DUNGEON_DRAW_OBJECT_OFFSETS_BG2);
        let floor_types = level_data[offset];
        self.game.room_mut().read_at = self.game.room().read_at.wrapping_add(1);
        let floor1 = floor_types & 0xf0;
        self.game.room_mut().first_floor_tiles = u16::from(floor1);
        let source = self.hooks.dungeon_object_data(usize::from(floor1) / 2);
        assert!(source.len() >= 8);
        let mut tiles = [0u16; 8];
        tiles.copy_from_slice(&source[..8]);
        self.room_draw_floor_chunks(&tiles);

        self.game
            .sequence_mut()
            .overwrite(&DUNGEON_DRAW_OBJECT_OFFSETS_BG1);
        let floor2 = (floor_types & 0x0f) << 4;
        self.game.room_mut().second_floor_tiles = u16::from(floor2);
        let source = self.hooks.dungeon_object_data(usize::from(floor2) / 2);
        assert!(source.len() >= 8);
        tiles.copy_from_slice(&source[..8]);
        self.room_draw_floor_chunks(&tiles);
    }

    /// Draws one of the three object streams in a room-layout record, followed
    /// by its door stream.  The cursor at `$BA` deliberately has the same
    /// slightly unusual ownership as the original parser.
    pub fn room_draw_draw_all_objects(&mut self, level_data: &[u8]) {
        loop {
            self.game.room_mut().object_width = 0;
            self.game.room_mut().object_height = 0;
            let offset = usize::from(self.game.room().read_at);
            assert!(offset + 1 < level_data.len());
            let descriptor = u16::from_le_bytes([level_data[offset], level_data[offset + 1]]);
            if descriptor == 0xffff {
                return;
            }
            if descriptor == 0xfff0 {
                break;
            }
            self.room_data_draw_object(descriptor, level_data);
        }
        loop {
            self.game.room_mut().read_at = self.game.room().read_at.wrapping_add(2);
            let offset = usize::from(self.game.room().read_at);
            assert!(offset + 1 < level_data.len());
            let descriptor = u16::from_le_bytes([level_data[offset], level_data[offset + 1]]);
            if descriptor == 0xffff {
                return;
            }
            self.room_data_draw_object_door(descriptor);
        }
    }

    pub fn room_data_draw_object(&mut self, descriptor: u16, level_data: &[u8]) {
        let offset = usize::from(self.game.room().read_at);
        assert!(offset + 2 < level_data.len());
        let mut index = level_data[offset + 2];
        self.game.room_mut().read_at = (offset as u16).wrapping_add(3);
        if descriptor & 0xfc != 0xfc {
            self.game.room_mut().object_width = descriptor & 3;
            self.game.room_mut().object_height = (descriptor >> 8) & 3;
            let x = usize::from((descriptor as u8) >> 2);
            let y = usize::from(descriptor >> 10);
            let destination = (y * 64 + x) as u16;
            if index < 0xf8 {
                self.load_type1_object_subtype1(index, self.dsto_ptr(destination), destination);
            } else {
                index = ((index & 7) << 4)
                    | (((descriptor >> 8) as u8 & 3) << 2)
                    | (descriptor as u8 & 3);
                self.load_type1_object_subtype3(index, self.dsto_ptr(destination), destination);
            }
        } else {
            let x = usize::from(((descriptor & 3) << 4) | ((descriptor >> 12) & 0xf));
            let y = usize::from(((descriptor >> 8) & 0xf) << 2 | u16::from(index >> 6));
            let destination = (y * 64 + x) as u16;
            self.load_type1_object_subtype2(index & 0x3f, self.dsto_ptr(destination), destination);
        }
    }

    #[must_use]
    pub fn room_draw_check_if_wall_is_moved(&mut self) -> bool {
        self.game.room_mut().floor_fraction[0] = 0;
        self.game.room_mut().floor_fraction[0x1] = 0;
        self.game.room_mut().floor_moves = 0;
        let tag_index = if (0x1c..0x20).contains(&self.game.room().tags[0]) {
            Some(0usize)
        } else if (0x1c..0x20).contains(&self.game.room().tags[0x1]) {
            Some(1usize)
        } else {
            None
        };
        if let Some(index) = tag_index
            && self.game.room().progress & (0x1000 >> index) != 0
        {
            self.game.room_mut().collision = 0;
            self.game.room_mut().tags[index] = 0;
            self.game.room_mut().back_layer = 0;
            return false;
        }
        true
    }

    pub fn moving_wall_fill_replacement_buffer(&mut self, destination: u16) {
        for index in 0..64 {
            self.game.room_mut().behind_wall[index] = 0x1ec;
        }
        self.game.room_mut().wall_target =
            (destination & 0x1f) | if destination & 0x20 != 0 { 0x400 } else { 0 } | 0x1000;
    }

    pub fn room_draw_single_lamp_cone(&mut self, destination_x2: u16, source_byte_offset: usize) {
        let source = self.hooks.dungeon_object_data(source_byte_offset / 2);
        assert!(source.len() >= 144);
        let mut tiles = [0u16; 144];
        tiles.copy_from_slice(&source[..144]);
        let destination = usize::from(destination_x2) / 2;
        for row in 0..12 {
            for column in 0..12 {
                self.set_bg1(destination + xy(column, row), tiles[row * 12 + column]);
            }
        }
    }

    pub fn room_draw_downwards_4x2_variable_spacing(
        &mut self,
        increment_words: usize,
        src: &[u16],
        mut destination: usize,
    ) {
        assert!(src.len() >= 8);
        let count = self.game.room().object_width;
        for _ in 0..count {
            for row in 0..2 {
                for column in 0..4 {
                    self.set_tile(destination + xy(column, row), src[row * 4 + column]);
                }
            }
            destination += increment_words;
        }
    }

    pub fn room_draw_draw_object_2x2_and1(&mut self, src: &[u16], destination: usize) -> usize {
        assert!(src.len() >= 5);
        for (row, &tile) in src[..5].iter().enumerate() {
            self.set_tile(destination + xy(0, row), tile);
        }
        destination
    }

    pub fn room_draw_rightward_shelf_end(&mut self, src: &[u16], destination: usize) -> usize {
        assert!(src.len() >= 4);
        for (row, &tile) in src[..4].iter().enumerate() {
            self.set_tile(destination + xy(0, row), tile);
        }
        destination
    }

    pub fn room_draw_rightward_bar_segment(&mut self, src: &[u16], destination: usize) -> usize {
        assert!(src.len() >= 3);
        for (row, &tile) in src[..3].iter().enumerate() {
            self.set_tile(destination + xy(0, row), tile);
        }
        destination
    }

    pub fn object_bombable_floor_helper(
        &mut self,
        state: u16,
        src: &[u16],
        src_below: &[u16],
        destination: usize,
        destination_offset: u16,
    ) {
        assert!(src.len() >= 4 && src_below.len() >= 4);
        let index = usize::from(self.game.room().objects_end >> 1);
        self.game.movables_mut().states[index] = state;
        self.game.room_mut().objects_end = self.game.room().objects_end.wrapping_add(2);
        self.game.movables_mut().sources[index] = self.game.room().read_at;
        self.game.movables_mut().places[index] =
            destination_offset.wrapping_mul(2) | (self.object_layer() * 2);
        let below = std::array::from_fn(|i| src_below[i]);
        self.game.movables_mut().set_tiles_below(index, below);
        self.room_draw_rightwards_2x2(src, destination);
    }

    pub fn draw_big_gray_segment(
        &mut self,
        state: u16,
        src: &[u16],
        destination: usize,
        destination_offset: u16,
    ) {
        assert!(src.len() >= 4);
        let index = usize::from(self.game.room().objects_end >> 1);
        self.game.movables_mut().states[index] = state;
        self.game.room_mut().objects_end = self.game.room().objects_end.wrapping_add(2);
        self.game.movables_mut().sources[index] = self.game.room().read_at;
        self.game.movables_mut().places[index] =
            destination_offset.wrapping_mul(2) | (self.object_layer() * 2);
        let below = [xy(0, 0), xy(0, 1), xy(1, 0), xy(1, 1)].map(|at| self.tile(destination + at));
        self.game.movables_mut().set_tiles_below(index, below);
        self.room_draw_rightwards_2x2(src, destination);
    }

    pub fn room_draw_single_pot(
        &mut self,
        src: &[u16],
        destination: usize,
        destination_offset: u16,
    ) {
        let index = usize::from(self.game.room().objects_end >> 1);
        self.game.room_mut().objects_end = self.game.room().objects_end.wrapping_add(2);
        self.game.movables_mut().states[index] = 0x1111;
        self.game.movables_mut().sources[index] = self.game.room().read_at;
        self.game.movables_mut().places[index] =
            destination_offset.wrapping_mul(2) | (self.object_layer() * 2);
        let below = [0x0d0e, 0x0d1e, 0x4d0e, 0x4d1e];
        self.game.movables_mut().set_tiles_below(index, below);
        if self.game.world_state().world != 0 {
            let dark = self.object_data::<4>(0xe92);
            self.room_draw_rightwards_2x2(&dark, destination);
        } else {
            self.room_draw_rightwards_2x2(src, destination);
        }
    }

    pub fn room_draw_hammer_peg_single(
        &mut self,
        src: &[u16],
        destination: usize,
        destination_offset: u16,
    ) {
        let index = usize::from(self.game.room().objects_end >> 1);
        self.game.room_mut().objects_end = self.game.room().objects_end.wrapping_add(2);
        self.game.movables_mut().states[index] = 0x4040;
        self.game.movables_mut().sources[index] = self.game.room().read_at;
        self.game.movables_mut().places[index] =
            destination_offset.wrapping_mul(2) | (self.object_layer() * 2);
        let below = [0x19d8, 0x19d9, 0x59d8, 0x59d9];
        self.game.movables_mut().set_tiles_below(index, below);
        self.room_draw_rightwards_2x2(src, destination);
    }

    pub fn draw_objects_pushable_block(&mut self, destination_x2: u16, object_slot: u16) {
        let index = usize::from(self.game.room().objects_end >> 1);
        self.game.room_mut().objects_end = self.game.room().objects_end.wrapping_add(2);
        self.game.movables_mut().states[index] = 0;
        self.game.movables_mut().sources[index] = object_slot;
        self.game.movables_mut().places[index] = destination_x2;
        let destination = self.dsto_ptr((destination_x2 >> 1) & 0x1fff);
        let below = [xy(0, 0), xy(0, 1), xy(1, 0), xy(1, 1)].map(|at| self.tile(destination + at));
        self.game.movables_mut().set_tiles_below(index, below);
        let source = self.object_data::<4>(0xe52);
        self.room_draw_rightwards_2x2(&source, destination);
    }

    pub fn draw_objects_lightable_torch(&mut self, destination_x2: u16, object_slot: u16) {
        let index = usize::from(self.game.room().torches_end >> 1);
        self.game.room_mut().torches_end = self.game.room().torches_end.wrapping_add(2);
        self.game.movables_mut().places[index] = destination_x2;
        self.game.movables_mut().sources[index] = object_slot;
        let mut source_offset = 0xec2;
        if destination_x2 & 0x8000 != 0 {
            source_offset = 0xeca;
            if self.game.room().lit_torches < 3 {
                self.game.room_mut().lit_torches = self.game.room().lit_torches.wrapping_add(1);
            }
        }
        let source = self.object_data::<4>(source_offset);
        let destination = self.dsto_ptr((destination_x2 >> 1) & 0x1fff);
        self.room_draw_rightwards_2x2(&source, destination);
    }

    pub fn room_draw_bombable_floor(
        &mut self,
        _src: &[u16],
        destination: usize,
        destination_offset: u16,
    ) {
        if let Some(bombed) = self.game.quest().bombed_floor_flag(self.game.room().number)
            && self.game.room().progress & bombed != 0
        {
            self.game.room_mut().object_width = 0;
            self.game.room_mut().object_height = 0;
            let hole = self.object_data::<1>(0x5aa);
            self.object_hole(&hole, destination);
            return;
        }
        let source = self.object_data::<16>(0x220);
        let below = self.object_data::<16>(0x5ba);
        for (index, (state, offset)) in [(0x3030, 0u16), (0x3131, 2), (0x3232, 128), (0x3333, 130)]
            .into_iter()
            .enumerate()
        {
            self.object_bombable_floor_helper(
                state,
                &source[index * 4..index * 4 + 4],
                &below[index * 4..index * 4 + 4],
                destination + usize::from(offset),
                destination_offset.wrapping_add(offset),
            );
        }
    }

    pub fn room_draw_16x16_single(&mut self, index_x2: u8) {
        let index = usize::from(index_x2 >> 1);
        let position = (self.game.movables().places[index] & 0x3fff) >> 1;
        let tiles = self.game.movables().tiles_below(index);
        let attribute = self
            .hooks
            .dungeon_tile_attribute(&self.game, usize::from(tiles[3] & 0x3ff));
        self.dungeon_store_2x2(position, tiles, attribute);
    }

    pub fn room_draw_get_object_size_1to16(&mut self) {
        let size =
            (self.game.room().object_width << 2 | self.game.room().object_height).wrapping_add(1);
        self.game.room_mut().object_width = size;
        self.game.room_mut().object_height = 0;
    }

    pub fn object_size_a_to_a_plus15(&mut self, addend: u8) {
        let size = (self.game.room().object_width << 2 | self.game.room().object_height)
            .wrapping_add(u16::from(addend));
        self.game.room_mut().object_width = size;
        self.game.room_mut().object_height = 0;
    }

    pub fn room_draw_get_object_size_1to15or26(&mut self) {
        let size = self.game.room().object_width << 2 | self.game.room().object_height;
        self.game.room_mut().object_width = if size == 0 { 26 } else { size };
    }

    pub fn room_draw_get_object_size_1to15or32(&mut self) {
        let size = self.game.room().object_width << 2 | self.game.room().object_height;
        self.game.room_mut().object_width = if size == 0 { 32 } else { size };
    }
}
