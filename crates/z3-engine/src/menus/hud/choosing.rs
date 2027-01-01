//! Which item is chosen, and how the next one is found.

use super::*;

impl<R: HudRuntime> Hud<'_, '_, R> {
    pub fn current_item_position(&self, item: u8) -> i32 {
        if item == 0 {
            return -1;
        }
        if let Some((page, position)) = later_menu_cell(item) {
            return i32::from(page) * HUD_ITEM_COUNT as i32 + i32::from(position);
        }
        if self.game.status().order[0] == 0 {
            return i32::from(item - 1);
        }
        (0..HUD_ITEM_COUNT)
            .find(|&i| self.game.status().order[i] == item)
            .unwrap_or(HUD_ITEM_COUNT - 1) as i32
    }

    pub(super) fn menu_pages(&self) -> u8 {
        self.game.quest().menu_pages().clamp(1, MAX_MENU_PAGES)
    }

    /// Steps between menu cells when there are several pages. Position 0 is
    /// "nothing chosen", which only some buttons allow.
    pub(super) fn step_across_pages(&self, item: &mut u8, first_item: bool, step: i32) {
        let first = i32::from(first_item);
        let last = i32::from(self.menu_pages()) * HUD_ITEM_COUNT as i32;
        let next = self.current_item_position(*item) + 1 + step;
        let next = if next < first {
            last
        } else if next > last {
            first
        } else {
            next
        };
        *item = match next {
            0 => 0,
            _ => self.cell_at((next - 1) as usize),
        };
    }

    pub(super) fn cell_at(&self, position: usize) -> u8 {
        let (page, position) = (position / HUD_ITEM_COUNT, position % HUD_ITEM_COUNT);
        match self.game.status().order[position] {
            ordered if page == 0 && ordered != 0 => ordered,
            _ => menu_cell(page as u8, position as u8),
        }
    }

    pub(super) fn goto_previous(&mut self, item: &mut u8, first_item: bool) {
        if self.menu_pages() > 1 {
            return self.step_across_pages(item, first_item, -1);
        }
        if self.game.status().order[0] != 0 {
            let pos = self.current_item_position(*item);
            *item = if pos == 0 && !first_item {
                0
            } else {
                let pos = if pos <= 0 {
                    HUD_ITEM_COUNT
                } else {
                    pos as usize
                };
                self.game.status().order[pos - 1]
            };
        } else {
            *item = if usize::from(*item) > usize::from(first_item) {
                item.wrapping_sub(1)
            } else {
                HUD_ITEM_COUNT as u8
            };
        }
    }

    pub(super) fn goto_next(&mut self, item: &mut u8, first_item: bool) {
        if self.menu_pages() > 1 {
            return self.step_across_pages(item, first_item, 1);
        }
        if self.game.status().order[0] != 0 {
            let pos = self.current_item_position(*item);
            let next = if pos < 0 || pos as usize >= HUD_ITEM_COUNT - 1 {
                0
            } else {
                pos as usize + 1
            };
            *item = self.game.status().order[next];
        } else {
            *item = if usize::from(*item) < HUD_ITEM_COUNT {
                item.wrapping_add(1)
            } else {
                u8::from(first_item)
            };
        }
    }

    pub fn have_item(&self, item: u8) -> bool {
        if item == 0 {
            return true;
        }
        match self.game.quest().menu_tool(self.game.memory(), item) {
            Some(tool) => tool.owned,
            None => later_menu_cell(item).is_none() && self.item(item) != 0,
        }
    }

    pub(super) fn equip_previous(&mut self, item: &mut u8, first_item: bool) {
        loop {
            self.goto_previous(item, first_item);
            if self.have_item(*item) {
                break;
            }
        }
    }

    pub(super) fn equip_next(&mut self, item: &mut u8, first_item: bool) {
        loop {
            self.goto_next(item, first_item);
            if self.have_item(*item) {
                break;
            }
        }
    }

    pub(super) fn equip_vertical(&mut self, item: &mut u8, down: bool) {
        let count = if *item == 0 && down { 1 } else { 5 };
        loop {
            for _ in 0..count {
                if down {
                    self.goto_next(item, true);
                } else {
                    self.goto_previous(item, true);
                }
            }
            if self.have_item(*item) {
                break;
            }
        }
    }

    pub fn have_any_items(&self) -> bool {
        (0..self.menu_pages())
            .flat_map(|page| (0..MENU_PAGE_CELLS).map(move |position| menu_cell(page, position)))
            .any(|cell| self.have_item(cell))
    }

    pub fn search_for_equipped_item(&mut self) {
        if !self.have_any_items() {
            self.game.menu_mut().item = 0;
            self.game.status_mut().mark = 0;
            return;
        }
        let mut item = self.game.menu().item;
        if item == 0 {
            item = 1;
        }
        if !self.have_item(item) {
            self.equip_next(&mut item, true);
        }
        self.game.menu_mut().item = item;
    }

    pub fn check_palace_item_possession(&self) -> bool {
        let dungeon = usize::from(self.game.room().dungeon >> 1);
        self.game
            .quest()
            .has_dungeon_treasure(self.game.memory(), dungeon)
    }

    pub fn handle_item_switch_inputs(&mut self) {
        if !self.feature(FEATURE_SWITCH_LR) {
            return;
        }
        let input = self.game.buttons().pressed_more;
        let direction = if input & JOY_L != 0 && self.game.status().item_l == 0 {
            self.game.status().item_r != 0
        } else if input & JOY_R != 0 && self.game.status().item_r == 0 {
            true
        } else {
            return;
        };
        let mut item = self.game.menu().item;
        for _ in 0..HUD_ITEM_COUNT * usize::from(self.menu_pages()) {
            if direction {
                self.goto_next(&mut item, true);
            } else {
                self.goto_previous(&mut item, true);
            }
            if self.have_item(item)
                && (!self.feature(FEATURE_SWITCH_LR_LIMIT) || self.current_item_position(item) <= 3)
            {
                if item != self.game.menu().item {
                    self.game.menu_mut().item = item;
                    self.game.sounds_mut().effect_b = 32;
                    self.update_equipped_item();
                    self.update_item_box();
                    at::count(&mut self.game.display_mut().hud_changed);
                }
                break;
            }
        }
    }

    pub fn reorder_item(&mut self, direction: i32) {
        // Only the first page can be rearranged.
        if later_menu_cell(self.game.menu().item).is_some() {
            return;
        }
        if self.game.status().order[0] == 0 {
            for i in 0..24 {
                self.game.status_mut().order[i] = i as u8 + 1;
            }
        }
        let old = self.current_item_position(self.game.menu().item) as usize;
        let new = (old as i32 + direction).rem_euclid(HUD_ITEM_COUNT as i32) as usize;
        let a = self.game.status().order[old];
        let b = self.game.status().order[new];
        self.game.status_mut().order[old] = b;
        self.game.status_mut().order[new] = a;
        self.draw_y_button_items();
        self.game.sounds_mut().effect_b = 32;
    }
}
