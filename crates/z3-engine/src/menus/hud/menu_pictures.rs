//! Draws the menu of items.

use super::*;

impl<R: HudRuntime> Hud<'_, '_, R> {
    pub(super) fn draw_item_at(&mut self, index: usize, icon: [u16; 4]) {
        self.menu_set(index, icon[0]);
        self.menu_set(index + 1, icon[1]);
        self.menu_set(index + 32, icon[2]);
        self.menu_set(index + 33, icon[3]);
    }

    pub(super) fn draw_nxn(&mut self, index: usize, src: &[u16], width: usize, height: usize) {
        for y in 0..height {
            for x in 0..width {
                self.menu_set(index + hud_xy(x, y), src[y * width + x]);
            }
        }
    }

    pub(super) fn copy_2x2(&mut self, dst: usize, src: usize) {
        let tiles = [
            self.menu_get(src),
            self.menu_get(src + 1),
            self.menu_get(src + 32),
            self.menu_get(src + 33),
        ];
        self.draw_item_at(dst, tiles);
    }

    pub(super) fn draw_box(&mut self, x1: usize, y1: usize, x2: usize, y2: usize, palette: u16) {
        let corner = 0x20fb | palette << 10;
        self.menu_set(hud_xy(x1, y1), corner);
        self.menu_set(hud_xy(x2, y1), corner + 0x4000);
        self.menu_set(hud_xy(x1, y2), corner + 0x8000);
        self.menu_set(hud_xy(x2, y2), corner + 0xc000);
        let side = 0x20fc | palette << 10;
        for y in y1 + 1..y2 {
            self.menu_set(hud_xy(x1, y), side);
            self.menu_set(hud_xy(x2, y), side + 0x4000);
        }
        let edge = 0x20f9 | palette << 10;
        for x in x1 + 1..x2 {
            self.menu_set(hud_xy(x, y1), edge);
            self.menu_set(hud_xy(x, y2), edge + 0x8000);
        }
        for y in y1 + 1..y2 {
            for x in x1 + 1..x2 {
                self.menu_set(hud_xy(x, y), 0x24f5);
            }
        }
    }

    pub(super) fn draw_flashing_circle(&mut self, p: usize, palette: u16) {
        let pp = palette << 10;
        for (offset, tile) in [
            (-32, 0x2061),
            (-31, 0x6061),
            (-1, 0x2070),
            (2, 0x6070),
            (31, 0xa070),
            (34, 0xe070),
            (64, 0xa061),
            (65, 0xe061),
            (-33, 0x2060),
            (-30, 0x6060),
            (66, 0xe060),
            (63, 0xa060),
        ] {
            self.menu_set((p as isize + offset) as usize, pp | tile);
        }
    }

    pub(super) fn icon_for(&self, item: u8) -> [u16; 4] {
        if item == 0 {
            return EMPTY_ICON;
        }
        if let Some(tool) = self.game.quest().menu_tool(self.game.memory(), item) {
            return if tool.owned { tool.icon } else { EMPTY_ICON };
        }
        if later_menu_cell(item).is_some() {
            return EMPTY_ICON;
        }
        let mut value = self.item(item);
        if item == 4 {
            value = u8::from(value != 0);
        } else if item == 16 {
            value = if value == 0 {
                0
            } else {
                self.game.pack().bottles[usize::from(value - 1)]
            };
        }
        Self::item_box_icon(item - 1, value)
    }

    /// Value-selected equivalent of C `Hud_GetItemBoxPtr(item)[value]`.
    /// `item_index` is the C table's zero-based item index.
    pub fn item_box_icon(item_index: u8, value: u8) -> [u16; 4] {
        match item_index {
            0 => [
                [0x20f5; 4],
                [0x28ba, 0x28e9, 0x28e8, 0x28cb],
                [0x28ba, 0x284a, 0x2849, 0x28cb],
                [0x28ba, 0x28e9, 0x28e8, 0x28cb],
                [0x28ba, 0x28bb, 0x24ca, 0x28cb],
            ][usize::from(value.min(4))],
            1 => [
                [0x20f5; 4],
                [0x2cb8, 0x2cb9, 0x2cf5, 0x2cc9],
                [0x24b8, 0x24b9, 0x24f5, 0x24c9],
            ][usize::from(value.min(2))],
            2 => two(EMPTY_ICON, [0x24f5, 0x24f6, 0x24c0, 0x24f5], value),
            3 => two(EMPTY_ICON, [0x2cb2, 0x2cb3, 0x2cc2, 0x6cc2], value),
            4 => [
                [0x20f5; 4],
                [0x2444, 0x2445, 0x2446, 0x2447],
                [0x203b, 0x203c, 0x203d, 0x203e],
            ][usize::from(value.min(2))],
            5 => two(EMPTY_ICON, [0x24b0, 0x24b1, 0x24c0, 0x24c1], value),
            6 => two(EMPTY_ICON, [0x2cb0, 0x2cbe, 0x2cc0, 0x2cc1], value),
            7 => two(EMPTY_ICON, [0x287d, 0x287e, 0xe87e, 0xe87d], value),
            8 => two(EMPTY_ICON, [0x2876, 0x2877, 0xe877, 0xe876], value),
            9 => two(EMPTY_ICON, [0x2866, 0x2867, 0xe867, 0xe866], value),
            10 => two(EMPTY_ICON, [0x24bc, 0x24bd, 0x24cc, 0x24cd], value),
            11 => two(EMPTY_ICON, [0x20b6, 0x20b7, 0x20c6, 0x20c7], value),
            12 => [
                [0x20f5; 4],
                [0x20d0, 0x20d1, 0x20e0, 0x20e1],
                [0x2cd4, 0x2cd5, 0x2ce4, 0x2ce5],
                [0x2cd4, 0x2cd5, 0x2ce4, 0x2ce5],
            ][usize::from(value.min(3))],
            13 => two(EMPTY_ICON, [0x3c40, 0x3c41, 0x2842, 0x3c43], value),
            14 => two(EMPTY_ICON, [0x3ca5, 0x3ca6, 0x3cd8, 0x3cd9], value),
            15 | 28..=31 => BOTTLE_ICONS[usize::from(value.min(8))],
            16 => two(EMPTY_ICON, [0x24dc, 0x24dd, 0x24ec, 0x24ed], value),
            17 => two(EMPTY_ICON, [0x2cdc, 0x2cdd, 0x2cec, 0x2ced], value),
            18 => two(EMPTY_ICON, [0x24b4, 0x24b5, 0x24c4, 0x24c5], value),
            19 => [
                [0x20f5; 4],
                [0x28de, 0x28df, 0x28ee, 0x28ef],
                [0x2c62, 0x2c63, 0x2c72, 0x2c73],
                [0x2886, 0x2887, 0x2888, 0x2889],
            ][usize::from(value.min(3))],
            20 => [
                EMPTY_ICON,
                [0x2130, 0x2131, 0x2140, 0x2141],
                [0x28da, 0x28db, 0x28ea, 0x28eb],
            ][usize::from(value.min(2))],
            21 => two(EMPTY_ICON, [0x3429, 0x342a, 0x342b, 0x342c], value),
            22 => two(EMPTY_ICON, [0x2c9a, 0x2c9b, 0x2c9d, 0x2c9e], value),
            23 => two(EMPTY_ICON, [0x2433, 0x2434, 0x2435, 0x2436], value),
            24 => EMPTY_ICON,
            25 => [
                EMPTY_ICON,
                [0x2c64, 0x2cce, 0x2c75, 0x3d25],
                [0x2c8a, 0x2c65, 0x2474, 0x3d26],
                [0x248a, 0x2465, 0x3c74, 0x2d48],
                [0x288a, 0x2865, 0x2c74, 0x2d39],
            ][usize::from(value.min(4))],
            26 => [
                [0x24f5; 4],
                [0x2cfd, 0x6cfd, 0x2cfe, 0x6cfe],
                [0x34ff, 0x74ff, 0x349f, 0x749f],
                [0x2880, 0x2881, 0x288d, 0x288e],
            ][usize::from(value.min(3))],
            27 => [
                [0x3c68, 0x7c68, 0x3c78, 0x7c78],
                [0x2c68, 0x6c68, 0x2c78, 0x6c78],
                [0x2468, 0x6468, 0x2478, 0x6478],
                [0; 4],
                [0; 4],
            ][usize::from(value.min(4))],
            _ => EMPTY_ICON,
        }
    }

    pub(super) fn set_tile(&mut self, index: usize, value: u16) {
        self.game.status_mut().tiles[index] = value;
    }

    pub(super) fn item(&self, item: u8) -> u8 {
        self.game.get_u8(at::LINK_ITEM_BOW + usize::from(item) - 1)
    }

    pub fn draw_y_button_items(&mut self) {
        const LETTERS: [[u16; 2]; 4] = [
            [0x3cf0, 0x3cf1],
            [0x2cf0, 0xacf0],
            [0x300e, 0x300f],
            [0x300c, 0x300d],
        ];
        const PALETTES: [u16; 4] = [7, 3, 4, 4];
        let button = self.button_index();
        if button >= 2 {
            self.runtime
                .render(HudRenderOp::SwitchLetterTiles(button as u8), self.game);
        }
        self.draw_box(1, 5, 19, 19, PALETTES[button]);
        self.menu_set(hud_xy(2, 6), LETTERS[button][0]);
        self.menu_set(hud_xy(2, 7), LETTERS[button][1]);
        self.menu_set(hud_xy(3, 5), 0x246e);
        self.menu_set(hud_xy(4, 5), 0x246f);
        let chosen = *self.button_item(button);
        let page = later_menu_cell(chosen).map_or(0, |(page, _)| page);
        if self.menu_pages() > 1 {
            self.menu_set(hud_xy(18, 5), 0x2491 + u16::from(page));
        }
        for (i, &position) in ITEM_POSITIONS.iter().enumerate() {
            if page > 0 {
                self.draw_item_at(position, self.icon_for(menu_cell(page, i as u8)));
                continue;
            }
            let ordered = self.game.status().order[i];
            self.draw_item_at(
                position,
                self.icon_for(if ordered == 0 { i as u8 + 1 } else { ordered }),
            );
        }
    }

    pub fn draw_ability_box(&mut self) {
        const TEXT: [u16; 80] = [
            0x2cf5, 0x2cf5, 0x2cf5, 0x2cf5, 0x2cf5, 0x2d5b, 0x2d58, 0x2d55, 0x2d63, 0x2d27, 0x2cf5,
            0x2cf5, 0x2cf5, 0x2cf5, 0x2cf5, 0x2cf5, 0x2d61, 0x2d54, 0x2d50, 0x2d53, 0x2cf5, 0x2cf5,
            0x2cf5, 0x2cf5, 0x2cf5, 0x2cf5, 0x2d63, 0x2d50, 0x2d5b, 0x2d5a, 0x207f, 0x207f, 0x207f,
            0x207f, 0x207f, 0x207f, 0x207f, 0x207f, 0x207f, 0x207f, 0x2cf5, 0x2cf5, 0x2c2e, 0x2cf5,
            0x2cf5, 0x2d5f, 0x2d64, 0x2d5b, 0x2d5b, 0x2cf5, 0x2cf5, 0x2cf5, 0x2cf5, 0x2cf5, 0x2cf5,
            0x2cf5, 0x2d61, 0x2d64, 0x2d5d, 0x2cf5, 0x2cf5, 0x2cf5, 0x2cf5, 0x2cf5, 0x2cf5, 0x2cf5,
            0x2d62, 0x2d66, 0x2d58, 0x2d5c, 0x2cf5, 0x2cf5, 0x2cf5, 0x207f, 0x207f, 0x2c01, 0x2c18,
            0x2c28, 0x207f, 0x207f,
        ];
        const GLOVE_TEXT: [u16; 20] = [
            0x2cf5, 0x2cf5, 0x2cf5, 0x2cf5, 0x2cf5, 0x2d5b, 0x2d58, 0x2d55, 0x2d63, 0x2d28, 0x2cf5,
            0x2cf5, 0x2cf5, 0x2cf5, 0x2cf5, 0x2d5b, 0x2d58, 0x2d55, 0x2d63, 0x2d29,
        ];
        self.draw_box(1, 21, 19, 29, 1);
        let mut flags = self.game.pack().abilities;
        for row in 0..2 {
            for col in 0..3 {
                if flags & 0x80 != 0 {
                    let off = row * 40 + col * 10;
                    self.draw_nxn(
                        hud_xy(4 + col * 5, 22 + row * 2),
                        &TEXT[off..off + 10],
                        5,
                        2,
                    );
                }
                flags <<= 1;
            }
            flags <<= 1;
        }
        self.menu_set(hud_xy(2, 22), 0xa4f0);
        self.menu_set(hud_xy(2, 23), 0x24f2);
        self.menu_set(hud_xy(3, 21), 0x2482);
        self.menu_set(hud_xy(4, 21), 0x2483);
        const GLOVES: [[u16; 4]; 3] = [
            EMPTY_ICON,
            [0x2130, 0x2131, 0x2140, 0x2141],
            [0x28da, 0x28db, 0x28ea, 0x28eb],
        ];
        const BOOTS: [[u16; 4]; 2] = [EMPTY_ICON, [0x3429, 0x342a, 0x342b, 0x342c]];
        const FLIPPERS: [[u16; 4]; 2] = [EMPTY_ICON, [0x2c9a, 0x2c9b, 0x2c9d, 0x2c9e]];
        let gloves = usize::from(self.game.pack().gloves.min(2));
        self.draw_item_at(hud_xy(8, 27), GLOVES[gloves]);
        self.draw_item_at(
            hud_xy(4, 27),
            BOOTS[usize::from(self.game.pack().boots.min(1))],
        );
        self.draw_item_at(
            hud_xy(12, 27),
            FLIPPERS[usize::from(self.game.pack().flippers.min(1))],
        );
        self.draw_item_at(
            hud_xy(16, 27),
            self.game
                .quest()
                .charm_icon(self.game.memory())
                .unwrap_or(EMPTY_ICON),
        );
        if gloves != 0 {
            let off = usize::from(gloves != 1) * 10;
            self.draw_nxn(hud_xy(4, 22), &GLOVE_TEXT[off..off + 10], 5, 2);
        }
    }

    pub fn draw_progress_icons(&mut self) {
        let quest = self.game.quest();
        for tile in quest.progress_panel(self.game.memory()) {
            self.menu_set(hud_xy(21 + tile.x, 11 + tile.y), tile.tile);
        }
    }

    pub fn draw_equipment_box(&mut self) {
        const LABELS: [u16; 16] = [
            0x2479, 0x247a, 0x247b, 0x247c, 0x248c, 0x24f5, 0x24f5, 0x24f5, 0x2469, 0x246a, 0x246b,
            0x246c, 0x246d, 0x246e, 0x246f, 0x24f5,
        ];
        const HEART_PIECE: [[u16; 4]; 4] = [
            [0x2484, 0x6484, 0x2485, 0x6485],
            [0x24ad, 0x6484, 0x2485, 0x6485],
            [0x24ad, 0x6484, 0x24ae, 0x6485],
            [0x24ad, 0x64ad, 0x24ae, 0x6485],
        ];
        const SWORD: [[u16; 4]; 5] = [
            EMPTY_ICON,
            [0x2c64, 0x2cce, 0x2c75, 0x3d25],
            [0x2c8a, 0x2c65, 0x2474, 0x3d26],
            [0x248a, 0x2465, 0x3c74, 0x2d48],
            [0x288a, 0x2865, 0x2c74, 0x2d39],
        ];
        const SHIELD: [[u16; 4]; 4] = [
            [0x24f5; 4],
            [0x2cfd, 0x6cfd, 0x2cfe, 0x6cfe],
            [0x34ff, 0x74ff, 0x349f, 0x749f],
            [0x2880, 0x2881, 0x288d, 0x288e],
        ];
        const ARMOR: [[u16; 4]; 3] = [
            [0x3c68, 0x7c68, 0x3c78, 0x7c78],
            [0x2c68, 0x6c68, 0x2c78, 0x6c78],
            [0x2468, 0x6468, 0x2478, 0x6478],
        ];
        self.draw_box(21, 21, 30, 29, 2);
        for x in 22..30 {
            self.menu_set(hud_xy(x, 25), 0x28d7);
        }
        self.draw_nxn(hud_xy(22, 22), &LABELS[..8], 8, 1);
        self.draw_nxn(hud_xy(22, 26), &LABELS[8..], 8, 1);
        let palace = self.game.room().dungeon;
        if palace == 0xff {
            for x in 22..30 {
                self.menu_set(hud_xy(x, 26), 0x24f5);
            }
            self.draw_item_at(
                hud_xy(25, 27),
                HEART_PIECE[usize::from(self.game.pack().heart_pieces.min(3))],
            );
        }
        let sword = self.game.pack().sword;
        self.draw_item_at(
            hud_xy(22, 23),
            SWORD[if sword == 0xff {
                0
            } else {
                usize::from(sword.min(4))
            }],
        );
        self.draw_item_at(
            hud_xy(25, 23),
            SHIELD[usize::from(self.game.pack().shield.min(3))],
        );
        self.draw_item_at(
            hud_xy(28, 23),
            ARMOR[usize::from(self.game.pack().armor.min(2))],
        );
        if palace != 0xff {
            let shift = palace >> 1;
            if self.game.pack().big_keys.wrapping_shl(u32::from(shift)) & 0x8000 != 0 {
                let icon = if self.check_palace_item_possession() {
                    [0x354b, 0x354c, 0x354d, 0x354e]
                } else {
                    [0x28d6, 0x68d6, 0x28e6, 0x28e7]
                };
                self.draw_item_at(hud_xy(28, 27), icon);
            }
            if self.game.pack().maps.wrapping_shl(u32::from(shift)) & 0x8000 != 0 {
                self.draw_item_at(hud_xy(22, 27), [0x28de, 0x28df, 0x28ee, 0x28ef]);
            }
            if self.game.pack().compasses.wrapping_shl(u32::from(shift)) & 0x8000 != 0 {
                self.draw_item_at(hud_xy(25, 27), [0x24bf, 0x64bf, 0x2ccf, 0x6ccf]);
            }
        }
    }

    pub fn draw_selected_y_button_item(&mut self) {
        const PALETTES: [u16; 4] = [7, 3, 4, 4];
        let button = self.button_index();
        let item = *self.button_item(button);
        self.draw_box(21, 5, 30, 10, PALETTES[button]);
        if item != 0 {
            let pos = ITEM_POSITIONS[match later_menu_cell(item) {
                Some((_, position)) => usize::from(position),
                None => self.current_item_position(item).max(0) as usize,
            }];
            self.copy_2x2(hud_xy(25, 6), pos);
            if self.game.menu().blink_timer & 0x10 != 0 {
                self.draw_flashing_circle(pos, PALETTES[button]);
            }
        }
        let level = if item == 0 || later_menu_cell(item).is_some() {
            0
        } else if item == 16 && self.game.pack().bottle != 0 {
            let slot = usize::from((self.game.pack().bottle - 1).min(3));
            self.game.pack().bottles[slot]
        } else {
            self.item(item)
        };
        let quest = self.game.quest();
        let name = if item == 0 && button != 0 {
            quest.unassigned_button_name()
        } else {
            quest.item_name(item, level)
        };
        self.draw_nxn(hud_xy(22, 8), name, 8, 2);
    }

    pub fn draw_bottle_menu(&mut self) {
        self.draw_box(21, 11, 30, 29, 2);
        for i in 0..4 {
            let kind = usize::from(self.game.pack().bottles[i].min(8));
            self.draw_item_at(hud_xy(25, 13 + i * 4), BOTTLE_ICONS[kind]);
        }
        let selected = self.game.pack().bottle;
        if selected != 0 {
            let slot = usize::from((selected - 1).min(3));
            let kind = usize::from(self.game.pack().bottles[slot].min(8));
            self.draw_item_at(ITEM_POSITIONS[15], BOTTLE_ICONS[kind]);
            if self.game.menu().blink_timer & 0x10 != 0 {
                self.draw_flashing_circle(hud_xy(25, 13 + slot * 4), 7);
            }
        }
    }

    pub fn draw_bottle_menu_update(&mut self) {
        self.draw_bottle_menu();
        self.draw_selected_y_button_item();
        self.game.display_mut().pending_picture_job = 1;
        at::put_low(0x22, &mut self.game.display_mut().picture_target);
    }
}
