//! The menu of items: how it opens, closes and answers the buttons.

use super::*;

impl<R: HudRuntime> Hud<'_, '_, R> {
    pub fn run_module(&mut self) {
        at::count(&mut self.game.status_mut().frame);
        match self.game.area().load_step {
            0 => self.clear_tilemap(),
            1 => self.init_menu(),
            2 => self.bring_menu_down(),
            3 => self.choose_next_mode(),
            4 => self.normal_menu(),
            5 => self.update_hud(),
            6 => self.close_menu(),
            7 => self.goto_bottle_menu(),
            8 => self.init_bottle_menu(),
            9 => self.expand_bottle_menu(),
            10 => self.bottle_menu(),
            11 => self.erase_bottle_menu(),
            12 => self.restore_normal_menu(),
            _ => panic!("invalid HUD map state"),
        }
    }

    pub fn clear_tilemap(&mut self) {
        for i in 0..1024 {
            self.game.edits_mut().set_tile(i, 0x207f);
        }
        self.game.sounds_mut().effect_b = 17;
        self.game.display_mut().pending_picture_job = 1;
        at::put_low(0x22, &mut self.game.display_mut().picture_target);
        at::count(&mut self.game.area_mut().load_step);
    }

    pub fn init_menu(&mut self) {
        self.search_for_equipped_item();
        self.draw_y_button_items();
        self.draw_ability_box();
        self.draw_progress_icons();
        self.draw_equipment_box();
        self.draw_selected_y_button_item();
        if self.have_any_items() {
            let first = (0..4).find(|&i| self.game.pack().bottles[i] != 0);
            match first {
                None => self.game.pack_mut().bottle = 0,
                Some(slot) if self.game.pack().bottle == 0 => {
                    self.game.pack_mut().bottle = slot as u8 + 1;
                }
                Some(_) => {}
            }
            if self.game.menu().item == 16 {
                self.game.menu_mut().blink_timer = 16;
                self.draw_bottle_menu();
            }
        }
        self.game.menu_mut().blink_timer = 16;
        self.game.display_mut().pending_picture_job = 1;
        at::put_low(0x22, &mut self.game.display_mut().picture_target);
        at::count(&mut self.game.area_mut().load_step);
    }

    pub fn bring_menu_down(&mut self) {
        let y = self.game.camera().text_y.wrapping_sub(8);
        self.game.camera_mut().text_y = y;
        if y == 0xff18 {
            at::count(&mut self.game.area_mut().load_step);
        }
    }

    pub fn choose_next_mode(&mut self) {
        if self.have_any_items() {
            self.game.display_mut().pending_picture_job = 1;
            at::put_low(0x22, &mut self.game.display_mut().picture_target);
            self.draw_selected_y_button_item();
            self.game.area_mut().load_step = if self.game.menu().item == 16 { 10 } else { 4 };
        } else if self.game.buttons().pressed != 0 {
            self.game.area_mut().load_step = 5;
        }
    }

    pub fn button_index(&self) -> usize {
        if !self.feature(FEATURE_SWITCH_LR) {
            return 0;
        }
        let joy = self.game.buttons().held_more;
        if joy & JOY_X != 0 {
            1
        } else if joy & JOY_L != 0 {
            2
        } else if joy & JOY_R != 0 {
            3
        } else {
            0
        }
    }

    /// The item that a button uses: Y, X, L or R.
    pub(super) fn button_item(&mut self, button: usize) -> &mut u8 {
        match button {
            0 => &mut self.game.menu_mut().item,
            1 => &mut self.game.status_mut().item_x,
            2 => &mut self.game.status_mut().item_l,
            _ => &mut self.game.status_mut().item_r,
        }
    }

    pub fn normal_menu(&mut self) {
        at::count(&mut self.game.menu_mut().blink_timer);
        if self.game.buttons().held == 0 {
            self.game.status_mut().pressed = 0;
        }
        let filtered = self.game.buttons().pressed;
        if filtered & JOY_START != 0 {
            self.game.area_mut().load_step = 5;
            self.game.sounds_mut().effect_b = 18;
            return;
        }
        if self.game.buttons().held & JOY_SELECT != 0
            && self.game.quest().hero_is_armed(self.game.memory())
        {
            self.game.camera_mut().text_y = 0xfff8;
            self.close_menu();
            self.runtime.display_select_menu(self.game);
            return;
        }
        if self.game.buttons().held & JOY_Y != 0
            && self.game.buttons().held_more & JOY_X == 0
            && self.feature(FEATURE_SWITCH_LR)
        {
            if filtered & JOY_UP != 0 {
                self.reorder_item(-5);
            } else if filtered & JOY_DOWN != 0 {
                self.reorder_item(5);
            } else if filtered & JOY_LEFT != 0 {
                self.reorder_item(-1);
            } else if filtered & JOY_RIGHT != 0 {
                self.reorder_item(1);
            }
        } else if self.game.status().pressed == 0 {
            let index = self.button_index();
            let mut item = *self.button_item(index);
            let old = item;
            if filtered & JOY_UP != 0 {
                self.equip_vertical(&mut item, false);
            } else if filtered & JOY_DOWN != 0 {
                self.equip_vertical(&mut item, true);
            } else if filtered & JOY_LEFT != 0 {
                self.equip_previous(&mut item, index == 0);
            } else if filtered & JOY_RIGHT != 0 {
                self.equip_next(&mut item, index == 0);
            }
            *self.button_item(index) = item;
            self.game.status_mut().pressed = filtered;
            if item != old {
                self.game.menu_mut().blink_timer = 16;
                self.game.sounds_mut().effect_b = 32;
            }
        }
        self.draw_y_button_items();
        self.draw_selected_y_button_item();
        if self.game.menu().item == 16 {
            self.game.area_mut().load_step = 7;
        }
        self.game.display_mut().pending_picture_job = 1;
        at::put_low(0x22, &mut self.game.display_mut().picture_target);
    }

    pub fn update_hud(&mut self) {
        at::count(&mut self.game.area_mut().load_step);
        self.rebuild();
        self.update_equipped_item();
    }

    pub fn lookup_inventory_item(item: u8) -> u8 {
        const MAP: [u8; 21] = [
            0, 3, 2, 14, 1, 10, 5, 6, 15, 16, 17, 9, 4, 8, 7, 12, 11, 18, 13, 19, 20,
        ];
        MAP[usize::from(item)]
    }

    pub fn update_equipped_item(&mut self) {
        let item = self.game.menu().item;
        if later_menu_cell(item).is_some() {
            self.game.hero_mut().item_in_use = item;
            return;
        }
        if item >= 21 {
            self.game.pack_mut().bottle = item - 21 + 1;
        }
        self.game.hero_mut().item_in_use = Self::lookup_inventory_item(item);
    }

    pub fn close_menu(&mut self) {
        let y = self.game.camera().text_y.wrapping_add(8);
        self.game.camera_mut().text_y = y;
        if y != 0 {
            return;
        }
        self.rebuild();
        self.game.area_mut().load_step = 0;
        self.game.scene_mut().step = 0;
        self.game.scene_mut().module = self.game.scene().interrupted;
        // The C source tests `submodule_index` immediately after clearing it,
        // so its torch-restoration call is intentionally unreachable here.
        if !matches!(self.game.hero().item_in_use, 5 | 6) {
            self.game.hero_mut().closed_menu_with = 2;
            self.game.hero_mut().tool_mark = 0;
        } else {
            debug_assert_eq!(self.game.hero().tool_mark, 0);
            self.game.hero_mut().closed_menu_with = 0;
        }
    }

    pub fn goto_bottle_menu(&mut self) {
        self.game.menu_mut().bottle_row = 0;
        at::count(&mut self.game.area_mut().load_step);
    }

    pub fn init_bottle_menu(&mut self) {
        let row = self.game.menu().bottle_row;
        for x in 21..=30 {
            self.menu_set(hud_xy(x, 11 + usize::from(row)), 0x207f);
        }
        let next = row + 1;
        self.game.menu_mut().bottle_row = next;
        if next == 19 {
            at::count(&mut self.game.area_mut().load_step);
            self.game.menu_mut().bottle_row = 17;
        }
        self.game.display_mut().pending_picture_job = 1;
        at::put_low(0x22, &mut self.game.display_mut().picture_target);
    }

    pub fn expand_bottle_menu(&mut self) {
        const TOP: [u16; 10] = [
            0x28fb, 0x28f9, 0x28f9, 0x28f9, 0x28f9, 0x28f9, 0x28f9, 0x28f9, 0x28f9, 0x68fb,
        ];
        const MID: [u16; 10] = [
            0x28fc, 0x24f5, 0x24f5, 0x24f5, 0x24f5, 0x24f5, 0x24f5, 0x24f5, 0x24f5, 0x68fc,
        ];
        const BOTTOM: [u16; 10] = [
            0xa8fb, 0xa8f9, 0xa8f9, 0xa8f9, 0xa8f9, 0xa8f9, 0xa8f9, 0xa8f9, 0xa8f9, 0xe8fb,
        ];
        let current = usize::from(self.game.menu().bottle_row);
        self.draw_nxn(hud_xy(21, 11 + current), &TOP, 10, 1);
        self.draw_nxn(hud_xy(21, 12 + current), &MID, 10, 1);
        self.draw_nxn(hud_xy(21, 29), &BOTTOM, 10, 1);
        let row = self.game.menu().bottle_row.wrapping_sub(1);
        self.game.menu_mut().bottle_row = row;
        if (row as i8) < 0 {
            at::count(&mut self.game.area_mut().load_step);
        }
        self.game.display_mut().pending_picture_job = 1;
        at::put_low(0x22, &mut self.game.display_mut().picture_target);
    }

    pub fn bottle_menu(&mut self) {
        at::count(&mut self.game.menu_mut().blink_timer);
        let input = self.game.buttons().pressed;
        if input & JOY_START != 0 {
            self.game.sounds_mut().effect_b = 18;
            self.game.area_mut().load_step = 5;
        } else if input & (JOY_LEFT | JOY_RIGHT) != 0 {
            let mut item = self.game.menu().item;
            if input & JOY_LEFT != 0 {
                self.equip_previous(&mut item, true);
            } else {
                self.equip_next(&mut item, true);
            }
            self.game.menu_mut().item = item;
            self.game.menu_mut().blink_timer = 16;
            self.game.sounds_mut().effect_b = 32;
            self.draw_y_button_items();
            self.draw_selected_y_button_item();
            at::count(&mut self.game.area_mut().load_step);
            self.game.menu_mut().bottle_row = 0;
            return;
        }
        self.draw_bottle_menu_update();
        if input & (JOY_DOWN | JOY_UP) != 0 {
            let old = self.game.pack().bottle - 1;
            let mut value = old;
            loop {
                value = if input & JOY_UP != 0 {
                    value.wrapping_sub(1) & 3
                } else {
                    value.wrapping_add(1) & 3
                };
                if self.game.pack().bottles[usize::from(value)] != 0 {
                    break;
                }
            }
            if old != value {
                self.game.pack_mut().bottle = value + 1;
                self.game.menu_mut().blink_timer = 16;
                self.game.sounds_mut().effect_b = 32;
            }
        }
    }

    pub fn erase_bottle_menu(&mut self) {
        let row = self.game.menu().bottle_row;
        for x in 21..=30 {
            self.menu_set(hud_xy(x, 11 + usize::from(row)), 0x207f);
        }
        self.game.menu_mut().bottle_row = row + 1;
        if row + 1 == 19 {
            at::count(&mut self.game.area_mut().load_step);
        }
        self.game.display_mut().pending_picture_job = 1;
        at::put_low(0x22, &mut self.game.display_mut().picture_target);
    }

    pub fn restore_normal_menu(&mut self) {
        self.draw_progress_icons();
        self.draw_equipment_box();
        self.game.area_mut().load_step = 4;
        self.game.display_mut().pending_picture_job = 1;
        at::put_low(0x22, &mut self.game.display_mut().picture_target);
    }
}
