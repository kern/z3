//! Which colors a place and the hero have.

use super::*;

impl<A: GfxAssets, H: LoadGfxHooks> GraphicsCpu<'_, A, H> {
    pub fn load_overworld_map_palette(&mut self) {
        let offset = if self.memory.area().number & 0x40 != 0 {
            0x80
        } else {
            0
        };
        let colors = self.asset_words(ASSET_OW_MAP_PAL, offset, 128);
        for (i, color) in colors.into_iter().enumerate() {
            self.memory.colors_mut().shown[i] = color;
        }
    }

    pub fn palette_set_bg_and_fixed_color(&mut self, color: u16) {
        let colors = self.memory.colors_mut();
        colors.set(0, color);
        colors.set(32, color);
        self.set_backdrop_color_black();
    }

    pub fn palette_bg_and_fixed_color_black(&mut self) {
        self.palette_set_bg_and_fixed_color(0);
    }

    pub fn set_backdrop_color_black(&mut self) {
        self.memory.display_mut().tint_red = 0x20;
        self.memory.display_mut().tint_green = 0x40;
        self.memory.display_mut().tint_blue = 0x80;
    }

    pub fn palette_get_ow_bg_color(&self) -> u16 {
        self.memory
            .quest()
            .backdrop_color(self.memory.area().number, self.memory.room().number)
    }

    pub fn palette_set_ow_bg_color(&mut self) {
        let color = self.palette_get_ow_bg_color();
        self.palette_set_bg_and_fixed_color(color);
    }

    pub fn palette_special_ow(&mut self) {
        let color = self.palette_get_ow_bg_color();
        self.memory.colors_mut().goal[0] = color;
        self.memory.colors_mut().goal[32] = color;
        self.set_backdrop_color_black();
    }

    pub fn palette_set_translucency_swap(&mut self, value: bool) {
        self.memory.look_mut().is_swapped = u8::from(value);
        for i in 0..8 {
            for (a, b) in [(0x80, 0xf0), (0x88, 0xf8), (0xb8, 0xd8)] {
                let ca = self.memory.colors().goal[i + a];
                let cb = self.memory.colors().goal[i + b];
                self.memory.colors_mut().goal[i + b] = ca;
                self.memory.colors_mut().shown[i + b] = ca;
                self.memory.colors_mut().goal[i + a] = cb;
                self.memory.colors_mut().shown[i + a] = cb;
            }
        }
        at::count(&mut self.memory.display_mut().colors_changed);
    }

    pub fn palette_assert_translucency_swap(&mut self) {
        self.palette_set_translucency_swap(true);
    }

    pub fn palette_revert_translucency_swap(&mut self) {
        self.palette_set_translucency_swap(false);
    }

    pub fn overworld_copy_palettes_to_cache(&mut self) {
        self.memory.colors_mut().show_goal();
        at::count(&mut self.memory.display_mut().colors_changed);
    }

    pub fn special_overworld_copy_palettes_to_cache(&mut self) {
        for i in 32..256 {
            self.memory.colors_mut().shown[i] = 0;
        }
        for i in 0..8 {
            for offset in [0, 8, 0x10, 0x18, 0xd8, 0xe8, 0xf0, 0xf8] {
                self.memory.colors_mut().shown[i + offset] = self.memory.colors().goal[i + offset];
            }
        }
        self.memory.display_mut().mosaic = 0xf7;
        self.memory.display_mut().mosaic_level = 0xf7;
        at::count(&mut self.memory.display_mut().colors_changed);
    }

    pub fn palette_restore_coldata(&mut self) {
        if self.memory.scene().indoors != 0 {
            return;
        }
        let [red, green, blue] = self
            .memory
            .quest()
            .resting_tint(self.memory.area().number.to_le_bytes()[0]);
        self.memory.display_mut().tint_red = red;
        self.memory.display_mut().tint_green = green;
        self.memory.display_mut().tint_blue = blue;
    }

    pub fn palette_restore_bg_from_flash(&mut self) {
        let colors = self.memory.colors_mut();
        colors.shown[32..128].copy_from_slice(&colors.goal[32..128]);
        colors.shown[0] = colors.shown[32];
        self.palette_restore_coldata();
    }

    pub fn palette_restore_bg_and_hud(&mut self) {
        let colors = self.memory.colors_mut();
        colors.shown[..128].copy_from_slice(&colors.goal[..128]);
        at::count(&mut self.memory.display_mut().colors_changed);
        self.palette_restore_coldata();
    }

    pub fn palette_load_single(&mut self, source: &[u16], destination: usize, entries: usize) {
        let destination = (destination + usize::from(self.memory.look().palette_target)) / 2;
        for (i, &color) in source[..=entries].iter().enumerate() {
            *self.memory.colors_mut().loaded_mut(destination + i) = color;
        }
    }

    pub fn palette_load_multiple(
        &mut self,
        source: &[u16],
        destination: usize,
        entries: usize,
        palettes: usize,
    ) {
        let width = entries + 1;
        for row in 0..=palettes {
            let destination =
                (destination + row * 0x20 + usize::from(self.memory.look().palette_target)) / 2;
            for (i, &color) in source[row * width..(row + 1) * width].iter().enumerate() {
                *self.memory.colors_mut().loaded_mut(destination + i) = color;
            }
        }
    }

    pub fn palette_load_multiple_arbitrary(
        &mut self,
        source: &[u16],
        destination: usize,
        entries: usize,
    ) {
        self.load_gear_palette(destination, source, entries + 1);
    }

    pub fn load_gear_palette(&mut self, destination: usize, source: &[u16], entries: usize) {
        for (i, &color) in source[..entries].iter().enumerate() {
            self.memory.colors_mut().set(destination / 2 + i, color);
        }
    }

    pub(super) fn load_asset_single(
        &mut self,
        asset: usize,
        offset: usize,
        destination: usize,
        entries: usize,
    ) {
        let colors = self.asset_words(asset, offset, entries + 1);
        self.palette_load_single(&colors, destination, entries);
    }

    pub(super) fn load_asset_multiple(
        &mut self,
        asset: usize,
        offset: usize,
        destination: usize,
        entries: usize,
        palettes: usize,
    ) {
        let colors = self.asset_words(asset, offset, (entries + 1) * (palettes + 1));
        self.palette_load_multiple(&colors, destination, entries, palettes);
    }

    pub(super) fn load_asset_arbitrary(
        &mut self,
        asset: usize,
        offset: usize,
        destination: usize,
        entries: usize,
    ) {
        let colors = self.asset_words(asset, offset, entries + 1);
        self.palette_load_multiple_arbitrary(&colors, destination, entries);
    }

    pub fn palette_load_sp0l(&mut self) {
        let offset = usize::from(self.memory.look().character_colors_0) * 7;
        let destination = if self.memory.look().is_swapped != 0 {
            0x1e2
        } else {
            0x102
        };
        self.load_asset_single(ASSET_PAL_SPR_AUX3, offset, destination, 6);
    }

    pub fn palette_load_sprite_main(&mut self) {
        let offset = if self.memory.area().number & 0x40 != 0 {
            60
        } else {
            0
        };
        self.load_asset_multiple(ASSET_PAL_MAIN_SPR, offset, 0x122, 14, 3);
    }

    pub fn palette_load_sp5l(&mut self) {
        self.load_asset_single(
            ASSET_PAL_SPR_AUX1,
            usize::from(self.memory.look().character_colors_5) * 7,
            0x1a2,
            6,
        );
    }

    pub fn palette_load_sp6l(&mut self) {
        self.load_asset_single(
            ASSET_PAL_SPR_AUX1,
            usize::from(self.memory.look().character_colors_6) * 7,
            0x1c2,
            6,
        );
    }

    pub fn palette_load_sword(&mut self) {
        let sword = self.memory.pack().sword;
        let offset = if sword as i8 > 0 {
            usize::from(sword - 1) * 3
        } else {
            0
        };
        self.load_asset_arbitrary(ASSET_PAL_SWORD, offset, 0x1b2, 2);
        at::count(&mut self.memory.display_mut().colors_changed);
    }

    pub fn palette_load_shield(&mut self) {
        let shield = self.memory.pack().shield;
        self.load_asset_arbitrary(
            ASSET_PAL_SHIELD,
            usize::from(shield.saturating_sub(1)) * 4,
            0x1b8,
            3,
        );
        at::count(&mut self.memory.display_mut().colors_changed);
    }

    pub fn palette_load_sprite_environment(&mut self) {
        if self.memory.scene().indoors != 0 {
            self.palette_load_sprite_environment_dungeon();
        } else {
            self.palette_misc_sprite_outdoors();
        }
    }

    pub fn palette_load_sprite_environment_dungeon(&mut self) {
        self.load_asset_single(
            ASSET_PAL_MISC_SPR,
            usize::from(self.memory.look().character_colors_6_indoors) * 7,
            0x1d2,
            6,
        );
    }

    pub fn palette_misc_sprite_outdoors(&mut self) {
        let index = if self.memory.area().number & 0x40 != 0 {
            9
        } else {
            7
        };
        let destination = if self.memory.look().is_swapped != 0 {
            0x1f2
        } else {
            0x112
        };
        self.load_asset_single(ASSET_PAL_MISC_SPR, index * 7, destination, 6);
        self.load_asset_single(ASSET_PAL_MISC_SPR, (index - 1) * 7, 0x1d2, 6);
    }

    pub fn palette_load_dungeon_map_sprite(&mut self) {
        self.load_asset_multiple(ASSET_PAL_MAP_SPR, 0, 0x182, 6, 2);
    }

    pub fn palette_load_link_armor_and_gloves(&mut self) {
        self.load_asset_arbitrary(
            ASSET_PAL_ARMOR_GLOVES,
            usize::from(self.memory.pack().armor) * 15,
            0x1e2,
            14,
        );
        self.palette_update_gloves_color();
    }

    pub fn palette_update_gloves_color(&mut self) {
        let gloves = self.memory.pack().gloves;
        if gloves != 0 {
            self.memory
                .colors_mut()
                .set(0xfd, self.assets.gloves_color(usize::from(gloves - 1)));
        }
        at::count(&mut self.memory.display_mut().colors_changed);
    }

    pub fn palette_load_dungeon_map_bg(&mut self) {
        self.load_asset_multiple(ASSET_PAL_MAP_BG, 0, 0x40, 15, 5);
    }

    pub fn palette_load_hud(&mut self) {
        self.load_asset_multiple(
            ASSET_HUD_PAL,
            usize::from(self.memory.look().hud_colors) * 32,
            0,
            15,
            1,
        );
    }

    pub fn palette_load_dungeon_set(&mut self) {
        let offset = usize::from(self.memory.look().room_colors >> 1) * 90;
        self.load_asset_multiple(ASSET_PAL_DUNG_BG_MAIN, offset, 0x42, 14, 5);
        let destination = if self.memory.look().is_swapped != 0 {
            0x1f2
        } else {
            0x112
        };
        self.load_asset_single(ASSET_PAL_DUNG_BG_MAIN, offset, destination, 6);
    }

    pub fn palette_load_owbg3(&mut self) {
        self.load_asset_single(
            ASSET_PAL_OW_AUX3,
            usize::from(self.memory.look().last_colors) * 7,
            0xe2,
            6,
        );
    }

    pub fn palette_load_owbg_main(&mut self) {
        self.load_asset_multiple(
            ASSET_PAL_OW_MAIN,
            usize::from(self.memory.look().main_colors) * 35,
            0x42,
            6,
            4,
        );
    }

    pub fn palette_load_owbg1(&mut self) {
        self.load_asset_multiple(
            ASSET_PAL_OW_AUX12,
            usize::from(self.memory.look().upper_colors) * 21,
            0x52,
            6,
            2,
        );
    }

    pub fn palette_load_owbg2(&mut self) {
        self.load_asset_multiple(
            ASSET_PAL_OW_AUX12,
            usize::from(self.memory.look().lower_colors) * 21,
            0xb2,
            6,
            2,
        );
    }

    pub fn load_gear_palettes(&mut self, sword: u8, shield: u8, armor: u8) {
        let sword_offset = if sword != 0 && sword != 255 {
            usize::from(sword - 1) * 3
        } else {
            0
        };
        self.load_asset_arbitrary(ASSET_PAL_SWORD, sword_offset, 0x1b2, 2);
        self.load_asset_arbitrary(
            ASSET_PAL_SHIELD,
            usize::from(shield.saturating_sub(1)) * 4,
            0x1b8,
            3,
        );
        self.load_asset_arbitrary(ASSET_PAL_ARMOR_GLOVES, usize::from(armor) * 15, 0x1e2, 14);
        at::count(&mut self.memory.display_mut().colors_changed);
    }

    pub fn load_actual_gear_palettes(&mut self) {
        self.load_gear_palettes(
            self.memory.pack().sword,
            self.memory.pack().shield,
            self.memory.pack().armor,
        );
        let features = self.memory.settings().features;
        if features & 4096 != 0 {
            self.palette_update_gloves_color();
        }
    }

    pub fn palette_electro_themed_gear(&mut self) {
        self.load_gear_palettes(2, 2, 4);
    }

    pub fn load_gear_palettes_bunny(&mut self) {
        self.load_gear_palettes(self.memory.pack().sword, self.memory.pack().shield, 3);
    }

    pub fn palette_load_for_file_select(&mut self) {
        for slot in 0..3 {
            let (armor, gloves, sword, shield) = self.hooks.file_select_gear(slot);
            let offset = slot * 0x20;
            self.palette_load_for_file_select_armor(offset, armor, gloves);
            self.palette_load_for_file_select_sword(offset, sword);
            self.palette_load_for_file_select_shield(offset, shield);
        }
        let main = self.asset_words(ASSET_PAL_MAIN_SPR, 0, 30);
        for i in 0..7 {
            let colors = self.memory.colors_mut();
            colors.set(0xe8 + i, main[7 + i]);
            colors.set(0xf8 + i, main[22 + i]);
        }
    }

    pub fn palette_load_for_file_select_armor(&mut self, offset: usize, armor: u8, gloves: u8) {
        let colors = self.asset_words(ASSET_PAL_ARMOR_GLOVES, usize::from(armor) * 15, 15);
        for (i, color) in colors.into_iter().enumerate() {
            self.memory.colors_mut().set(offset + 0x81 + i, color);
        }
        if gloves != 0 {
            self.memory.colors_mut().set(
                offset + 0x8d,
                self.assets.gloves_color(usize::from(gloves - 1)),
            );
        }
    }

    pub fn palette_load_for_file_select_sword(&mut self, offset: usize, sword: u8) {
        let colors = self.asset_words(ASSET_PAL_SWORD, usize::from(sword.saturating_sub(1)) * 3, 3);
        for (i, color) in colors.into_iter().enumerate() {
            self.memory.colors_mut().set(offset + 0x99 + i, color);
        }
    }

    pub fn palette_load_for_file_select_shield(&mut self, offset: usize, shield: u8) {
        let colors = self.asset_words(
            ASSET_PAL_SHIELD,
            usize::from(shield.saturating_sub(1)) * 4,
            4,
        );
        for (i, color) in colors.into_iter().enumerate() {
            self.memory.colors_mut().set(offset + 0x9c + i, color);
        }
    }

    pub fn overworld_load_palettes(&mut self, bg: u8, sprites: u8) {
        self.memory.look_mut().palette_target = 0;
        let bg_offset = usize::from(bg) * 3;
        // The credits scene requests palette 167; the C table access runs into
        // adjacent static data. Preserve the observed C oracle bytes here.
        let bg_info = if bg == 167 {
            [0, -49, -67]
        } else {
            [
                OW_BG_PAL_INFO.get(bg_offset).copied().unwrap_or(-1),
                OW_BG_PAL_INFO.get(bg_offset + 1).copied().unwrap_or(-1),
                OW_BG_PAL_INFO.get(bg_offset + 2).copied().unwrap_or(-1),
            ]
        };
        let look = self.memory.look_mut();
        for (set, value) in [
            (&mut look.upper_colors, bg_info[0]),
            (&mut look.lower_colors, bg_info[1]),
            (&mut look.last_colors, bg_info[2]),
        ] {
            if value >= 0 {
                *set = value as u8;
            }
        }
        let sprite_offset = usize::from(sprites) * 2;
        let look = self.memory.look_mut();
        for (set, value) in [
            (&mut look.character_colors_5, OW_SPR_PAL_INFO[sprite_offset]),
            (
                &mut look.character_colors_6,
                OW_SPR_PAL_INFO[sprite_offset + 1],
            ),
        ] {
            if value >= 0 {
                *set = value as u8;
            }
        }
        self.palette_load_owbg1();
        self.palette_load_owbg2();
        self.palette_load_owbg3();
        self.palette_load_sp5l();
        self.palette_load_sp6l();
    }

    pub fn overworld_load_all_palettes(&mut self) {
        let colors = self.memory.colors_mut();
        colors.goal[0xc0..].fill(0);
        colors.shown.fill(0);
        let look = self.memory.look_mut();
        look.main_colors = 5;
        look.upper_colors = 3;
        look.lower_colors = 3;
        look.last_colors = 0;
        look.character_colors_6_indoors = 5;
        look.character_colors_0 = 11;
        look.is_swapped = 0;
        self.memory.look_mut().palette_target = 0;
        self.palette_bg_and_fixed_color_black();
        self.palette_load_sp0l();
        self.palette_load_sprite_main();
        self.palette_load_owbg_main();
        self.palette_load_owbg1();
        self.palette_load_owbg2();
        self.palette_load_owbg3();
        self.palette_load_sprite_environment_dungeon();
        self.palette_load_hud();
        for i in 0..8 {
            self.memory.colors_mut().shown[0xd8 + i] = self.memory.colors().goal[0xe8 + i];
        }
    }

    pub fn dungeon_load_palettes(&mut self) {
        self.memory.look_mut().palette_target = 0;
        self.palette_bg_and_fixed_color_black();
        self.palette_load_sp0l();
        self.palette_load_sprite_main();
        self.palette_load_sp5l();
        self.palette_load_sp6l();
        self.palette_load_sword();
        self.palette_load_shield();
        self.palette_load_sprite_environment();
        self.palette_load_link_armor_and_gloves();
        self.palette_load_hud();
        self.palette_load_dungeon_set();
        self.overworld_load_palettes_inner();
    }

    pub fn overworld_load_palettes_inner(&mut self) {
        self.memory.look_mut().previous_room_colors = self.memory.look().room_colors;
        self.memory.look_mut().previous_last_colors = self.memory.look().last_colors;
        self.memory.look_mut().previous_other_colors = self.memory.look().other_colors;
        self.memory.look_mut().direction = 2;
        self.memory.look_mut().countdown = 0;
        self.memory.set_u16(at::MOSAIC_TARGET_LEVEL, 0);
        self.overworld_copy_palettes_to_cache();
    }

    pub fn overworld_load_screens_palette_set(&mut self) {
        let screen = self.memory.area().number.to_le_bytes()[0];
        let mut index = if self.memory.quest().is_highland(screen) {
            2
        } else {
            0
        };
        if self.memory.area().number & 0x40 != 0 {
            index += 1;
        }
        self.overworld_load_area_palettes_ex(index);
    }

    pub fn overworld_load_area_palettes_ex(&mut self, index: u8) {
        self.memory.look_mut().main_colors = index;
        self.memory.look_mut().palette_target &= 0xff;
        self.palette_load_sprite_main();
        self.palette_load_sprite_environment();
        self.palette_load_sp5l();
        self.palette_load_sp6l();
        self.palette_load_sword();
        self.palette_load_shield();
        self.palette_load_link_armor_and_gloves();
        self.memory.look_mut().character_colors_0 = if self.memory.world_state().world & 0x40 != 0 {
            3
        } else {
            1
        };
        self.palette_load_sp0l();
        self.palette_load_hud();
        self.palette_load_owbg_main();
    }
}
