//! memory graphics scripts and callbacks; this context cannot borrow canvas.

use super::*;
use crate::fields::{self as at, Field};
use crate::game_state::GameState;

/// CPU-side graphics work, including callbacks that can re-enter gameplay.
pub struct GraphicsCpu<'a, A: GfxAssets, H: LoadGfxHooks> {
    pub memory: &'a mut GameState,
    pub assets: &'a A,
    pub hooks: &'a mut H,
}

impl<A: GfxAssets, H: LoadGfxHooks> GraphicsCpu<'_, A, H> {
    pub fn read8(&self, address: Field) -> u8 {
        self.memory.get_u8(address)
    }

    pub fn write8(&mut self, address: Field, value: u8) {
        self.memory.set_u8(address, value);
    }

    pub fn read16(&self, address: Field) -> u16 {
        self.memory.get_u16(address)
    }

    pub fn write16(&mut self, address: Field, value: u16) {
        self.memory.set_u16(address, value);
    }

    pub fn increment8(&mut self, address: Field) {
        self.memory
            .set_u8(address, self.memory.get_u8(address).wrapping_add(1));
    }

    pub fn palette(&self, base: Field, index: usize) -> u16 {
        self.read16(base + index * 2)
    }

    pub fn set_palette(&mut self, base: Field, index: usize, value: u16) {
        self.write16(base + index * 2, value);
    }

    fn asset_words(&self, asset: usize, offset: usize, count: usize) -> Vec<u16> {
        self.assets.raw(asset)[offset * 2..(offset + count) * 2]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|x| u16::from_le_bytes([x[0], x[1]]))
            .collect()
    }

    pub fn original_divide(dividend: u16, divisor: u8) -> u16 {
        if divisor == 0 {
            0xffff
        } else {
            dividend / u16::from(divisor)
        }
    }

    pub fn enable_force_blank(&mut self) {
        self.write8(at::BRIGHTNESS, 0x80);
        self.write8(at::RASTER_EFFECTS, 0);
    }

    pub fn load_overworld_map_palette(&mut self) {
        let offset = if self.read16(at::OVERWORLD_SCREEN_INDEX) & 0x40 != 0 {
            0x80
        } else {
            0
        };
        let colors = self.asset_words(ASSET_OW_MAP_PAL, offset, 128);
        for (i, color) in colors.into_iter().enumerate() {
            self.set_palette(at::MAIN_PALETTE_BUFFER, i, color);
        }
    }

    pub fn load_item_animation_gfx_one(
        &mut self,
        destination: Field,
        count: usize,
        table_index: usize,
        from_temp: bool,
    ) -> Field {
        let base = if from_temp { 0x14000 } else { 0 };
        let offset = INTRO_LOAD_GFX[table_index] * 24;
        if from_temp {
            expand_pair_in_memory(
                self.memory,
                destination,
                (at::UNPACKED_PICTURES + offset, 0x600 - offset),
                base + offset,
                count,
            );
        } else {
            conversion::expand_pair(
                self.memory.bytes_from_mut(destination),
                &self.assets.sprite(0)[offset..],
                offset,
                count,
            );
        }
        destination + count * 0x40
    }

    pub fn load_item_gfx_into_memory_4bpp_buffer(&mut self) {
        let mut dst = at::ANIMATED_PICTURES + 0x1480;
        for (count, index) in [(7, 0), (7, 1), (3, 2)] {
            dst = self.load_item_animation_gfx_one(dst, count, index, false);
        }
        self.decomp_spr_to_memory(at::UNPACKED_PICTURES, 95);
        for (count, index, temp) in [(4, 3, true), (3, 4, true), (1, 5, true), (4, 6, false)] {
            dst = self.load_item_animation_gfx_one(dst, count, index, temp);
        }
        self.decomp_spr_to_memory(at::UNPACKED_PICTURES, 96);
        for (count, index) in [(14, 7), (7, 8)] {
            dst = self.load_item_animation_gfx_one(dst, count, index, true);
        }
        self.decomp_spr_to_memory(at::UNPACKED_PICTURES, 95);
        self.load_item_animation_gfx_one(dst, 2, 9, true);
        self.decomp_spr_to_memory(at::UNPACKED_PICTURES, 84);
        expand_pair_in_memory(
            self.memory,
            at::ANIMATED_PICTURES + 0x2480,
            (at::UNPACKED_PICTURES, 0x600),
            0x14000,
            8,
        );
        self.decomp_spr_to_memory(at::UNPACKED_PICTURES, 96);
        expand_pair_in_memory(
            self.memory,
            at::ANIMATED_PICTURES + 0x3280,
            (at::UNPACKED_PICTURES, 0x600),
            0x14000,
            3,
        );
        self.load_item_gfx_auxiliary();
    }

    pub fn decompress_sword_graphics(&mut self) {
        self.decomp_spr_to_memory(at::MAP16_DECODE_TMP + 0x1be, 0x5f);
        self.decomp_spr_to_memory(at::UNPACKED_PICTURES, 0x5e);
        let offset = usize::from(
            SWORD_TYPE_TO_GFX_OFFS[usize::from(self.memory.get_u8(at::LINK_SWORD_TYPE))],
        );
        expand_pair_in_memory(
            self.memory,
            at::ANIMATED_PICTURES + 0x1000,
            (at::UNPACKED_PICTURES + offset, 0x1200 - offset),
            0x14000 + offset,
            12,
        );
    }

    pub fn decompress_shield_graphics(&mut self) {
        self.decomp_spr_to_memory(at::MAP16_DECODE_TMP + 0x1be, 0x5f);
        self.decomp_spr_to_memory(at::UNPACKED_PICTURES, 0x5e);
        let offset = usize::from(
            SHIELD_TYPE_TO_GFX_OFFS[usize::from(self.memory.get_u8(at::LINK_SHIELD_TYPE))],
        );
        expand_pair_in_memory(
            self.memory,
            at::ANIMATED_PICTURES + 0x1300,
            (at::UNPACKED_PICTURES + offset, 0x1200 - offset),
            0x14000 + offset,
            6,
        );
    }

    pub fn decompress_animated_dungeon_tiles(&mut self, pack: u8) {
        self.decomp_bg_to_memory(at::UNPACKED_PICTURES, usize::from(pack));
        self.convert_planes(
            at::ANIMATED_PICTURES + 0x2680,
            at::UNPACKED_PICTURES,
            48,
            false,
        );
        self.decomp_bg_to_memory(at::UNPACKED_PICTURES, 0x5c);
        self.convert_planes(
            at::ANIMATED_PICTURES + 0x2c80,
            at::UNPACKED_PICTURES,
            48,
            false,
        );
        for i in (0..512).step_by(2) {
            let a = self.memory.get_u16(at::ANIMATED_PICTURES + 0x2880 + i);
            let b = self.memory.get_u16(at::ANIMATED_PICTURES + 0x2c80 + i);
            let c = self.memory.get_u16(at::ANIMATED_PICTURES + 0x2e80 + i);
            let d = self.memory.get_u16(at::ANIMATED_PICTURES + 0x2a80 + i);
            self.memory.set_u16(at::ANIMATED_PICTURES + 0x2880 + i, b);
            self.memory.set_u16(at::ANIMATED_PICTURES + 0x2c80 + i, c);
            self.memory.set_u16(at::ANIMATED_PICTURES + 0x2e80 + i, d);
            self.memory.set_u16(at::ANIMATED_PICTURES + 0x2a80 + i, a);
        }
        self.memory.set_u16(at::ANIMATED_TILE_TARGET, 0x3b00);
    }

    pub fn decompress_animated_overworld_tiles(&mut self, pack: u8) {
        self.decomp_bg_to_memory(at::UNPACKED_PICTURES, usize::from(pack));
        self.convert_planes(
            at::ANIMATED_PICTURES + 0x2680,
            at::UNPACKED_PICTURES,
            64,
            false,
        );
        self.decomp_bg_to_memory(at::UNPACKED_PICTURES, usize::from(pack.wrapping_add(1)));
        self.convert_planes(
            at::ANIMATED_PICTURES + 0x2e80,
            at::UNPACKED_PICTURES,
            32,
            false,
        );
        self.memory.set_u16(at::ANIMATED_TILE_TARGET, 0x3c00);
    }

    pub fn load_item_gfx_auxiliary(&mut self) {
        self.decomp_bg_to_memory(at::UNPACKED_PICTURES, 0xf);
        self.convert_planes(
            at::ANIMATED_PICTURES + 0x3340,
            at::UNPACKED_PICTURES,
            16,
            false,
        );
        self.decomp_spr_to_memory(at::UNPACKED_PICTURES, 0x58);
        self.convert_planes(
            at::ANIMATED_PICTURES + 0x3540,
            at::UNPACKED_PICTURES,
            32,
            false,
        );
        self.decomp_bg_to_memory(at::UNPACKED_PICTURES, 5);
        self.convert_planes(
            at::ANIMATED_PICTURES + 0x3dc0,
            at::MAP16_DECODE_TMP + 0x3e,
            2,
            false,
        );
    }

    pub fn load_follower_graphics(&mut self) {
        let follower = self.memory.get_u8(at::FOLLOWER_INDICATOR);
        let artwork = self.memory.quest().follower_artwork(follower);
        self.decomp_spr_to_memory(at::MAP16_DECODE_TMP + 0x1be, artwork.pack);
        self.decomp_spr_to_memory(at::UNPACKED_PICTURES, 0x65);
        let source = at::UNPACKED_PICTURES + usize::from(artwork.offset);
        self.convert_planes(at::ANIMATED_PICTURES + 0x3940, source, 0x20, false);
    }

    pub fn write_unpacked_pictures(&mut self, index: u8) {
        let offset = usize::from(DECODE_ANIMATED_SPRITE_TILE[usize::from(index)]);
        expand_pair_in_memory(
            self.memory,
            at::ANIMATED_PICTURES + 0x3d40,
            (at::UNPACKED_PICTURES + offset, 0x1200 - offset),
            0x14000 + offset,
            2,
        );
    }

    pub fn decode_animated_sprite_tile_variable(&mut self, index: u8) {
        let pack = if index == 0x23 || index >= 0x37 {
            0x5d
        } else if index == 0xc || index >= 0x24 {
            0x5c
        } else {
            0x5b
        };
        self.decomp_spr_to_memory(at::MAP16_DECODE_TMP + 0x1be, pack);
        self.decomp_spr_to_memory(at::UNPACKED_PICTURES, 0x5a);
        self.write_unpacked_pictures(index);
    }

    pub fn decomp_spr(&self, dst: &mut [u8], gfx: usize) -> usize {
        decode_sprite(dst, self.assets, gfx)
    }

    pub fn decomp_bg(&self, dst: &mut [u8], gfx: usize) -> usize {
        decompress(dst, self.assets.background(gfx))
    }

    pub fn decomp_spr_to_memory(&mut self, offset: Field, gfx: usize) -> usize {
        decode_sprite(self.memory.bytes_from_mut(offset), self.assets, gfx)
    }

    pub fn decomp_bg_to_memory(&mut self, offset: Field, gfx: usize) -> usize {
        decompress(
            self.memory.bytes_from_mut(offset),
            self.assets.background(gfx),
        )
    }

    pub fn animate_mirror_warp_decompress_new_tile_sets(&mut self) {
        let main = MAIN_TILESETS[usize::from(self.memory.get_u8(at::MAIN_TILE_THEME_INDEX))];
        let aux = AUX_TILESETS[usize::from(self.memory.get_u8(at::AUX_TILE_THEME_INDEX))];
        for i in 0..4 {
            self.memory.set_u8(
                at::AUX_BG_SUBSET_0 + i,
                if aux[i] != 0 { aux[i] } else { main[i + 3] },
            );
        }
        let sprites = SPRITE_TILESETS[usize::from(self.memory.get_u8(at::SPRITE_GRAPHICS_INDEX))];
        for (i, value) in sprites.into_iter().enumerate() {
            if value != 0 {
                self.memory.set_u8(at::SPRITE_GFX_SUBSET_0 + i, value);
            }
        }
    }

    pub fn gfx_load_sprites_inner(&mut self, destination: Field) {
        let packs = SPRITE_TILESETS[usize::from(self.memory.get_u8(at::SPRITE_GRAPHICS_INDEX))];
        for (i, selected) in packs.into_iter().enumerate() {
            if selected != 0 {
                self.memory.set_u8(at::SPRITE_GFX_SUBSET_0 + i, selected);
            }
            let pack = usize::from(self.memory.get_u8(at::SPRITE_GFX_SUBSET_0 + i));
            let length = self.decomp_spr_to_memory(destination + i * 0x600, pack);
            debug_assert_eq!(length, 0x600);
        }
        self.memory.set_u8(at::GRADUAL_PICTURE_STEP, 0);
    }

    pub fn load_trans_aux_gfx(&mut self) {
        let packs = AUX_TILESETS[usize::from(self.memory.get_u8(at::AUX_TILE_THEME_INDEX))];
        for (i, pack) in packs.into_iter().enumerate() {
            if pack != 0 {
                self.memory.set_u8(at::AUX_BG_SUBSET_0 + i, pack);
                let length = self
                    .decomp_bg_to_memory(at::BACKGROUND_PICTURES + i * 0x600, usize::from(pack));
                debug_assert_eq!(length, 0x600);
            }
        }
        self.gfx_load_sprites_inner(at::BACKGROUND_PICTURES + 0x1800);
    }

    pub fn load_trans_aux_gfx_sprite(&mut self) {
        self.gfx_load_sprites_inner(at::BACKGROUND_PICTURES + 0x1800);
    }

    pub fn reload_previously_loaded_sheets(&mut self) {
        for i in 0..4 {
            let pack = usize::from(self.memory.get_u8(at::AUX_BG_SUBSET_0 + i));
            self.decomp_bg_to_memory(at::BACKGROUND_PICTURES + i * 0x600, pack);
        }
        for i in 0..4 {
            let pack = usize::from(self.memory.get_u8(at::SPRITE_GFX_SUBSET_0 + i));
            self.decomp_spr_to_memory(at::BACKGROUND_PICTURES + 0x1800 + i * 0x600, pack);
        }
        self.memory.set_u8(at::GRADUAL_PICTURE_STEP, 0);
    }

    pub fn attract_decompress_story_gfx(&mut self) {
        self.decomp_spr_to_memory(at::UNPACKED_PICTURES, 0x67);
        self.decomp_spr_to_memory(at::MAP16_DECODE_TMP + 0x3be, 0x68);
    }

    pub fn animate_mirror_warp(&mut self) {
        let state = self.memory.get_u8(at::OVERWORLD_MAP_STATE);
        self.memory
            .set_u8(at::OVERWORLD_MAP_STATE, state.wrapping_add(1));
        let refresh = MIRROR_WARP_REFRESH_LOAD[usize::from(state)];
        self.memory.set_u8(at::PENDING_PICTURE_JOB, refresh);
        self.memory.set_u8(at::HOLD_SCREEN_UPDATES, refresh);
        let xt = if self.read16(at::OVERWORLD_SCREEN_INDEX) & 0x40 != 0 {
            8
        } else {
            0
        };
        match state {
            0 => {
                let ctr = self
                    .memory
                    .get_u8(at::DUNG_STAIRS_TABLE_1 + 0x2)
                    .wrapping_add(1);
                self.memory.set_u8(at::DUNG_STAIRS_TABLE_1 + 0x2, ctr);
                if ctr != 32 {
                    self.memory.set_u8(at::OVERWORLD_MAP_STATE, 0);
                } else {
                    self.hooks.load_warp_destination(self.memory);
                }
            }
            1 => {
                self.animate_mirror_warp_decompress_new_tile_sets();
                self.decomp_bg_to_memory(at::UNPACKED_PICTURES, usize::from(VARIOUS_PACKS[xt]));
                self.decomp_bg_to_memory(
                    at::MAP16_DECODE_TMP + 0x1be,
                    usize::from(VARIOUS_PACKS[xt + 1]),
                );
                self.convert_planes(at::TILE_STAGING, at::UNPACKED_PICTURES, 64, true);
                self.convert_planes(
                    at::BLASTWALL_VAR12 + 0x7c0,
                    at::MAP16_DECODE_TMP + 0x1be,
                    64,
                    false,
                );
            }
            2 => {
                self.decomp_bg_to_memory(at::UNPACKED_PICTURES, usize::from(VARIOUS_PACKS[xt + 2]));
                self.decomp_bg_to_memory(
                    at::MAP16_DECODE_TMP + 0x1be,
                    usize::from(VARIOUS_PACKS[xt + 3]),
                );
                self.convert_planes(at::TILE_STAGING, at::UNPACKED_PICTURES, 64, false);
                self.convert_planes(
                    at::BLASTWALL_VAR12 + 0x7c0,
                    at::MAP16_DECODE_TMP + 0x1be,
                    64,
                    true,
                );
            }
            3 => {
                self.decomp_bg_to_memory(
                    at::UNPACKED_PICTURES,
                    usize::from(self.memory.get_u8(at::AUX_BG_SUBSET_1)),
                );
                self.decomp_bg_to_memory(
                    at::MAP16_DECODE_TMP + 0x1be,
                    usize::from(self.memory.get_u8(at::AUX_BG_SUBSET_2)),
                );
                self.convert_planes(at::TILE_STAGING, at::UNPACKED_PICTURES, 128, true);
            }
            4 => {
                self.decomp_bg_to_memory(at::UNPACKED_PICTURES, usize::from(VARIOUS_PACKS[xt + 4]));
                self.decomp_bg_to_memory(
                    at::MAP16_DECODE_TMP + 0x1be,
                    usize::from(VARIOUS_PACKS[xt + 5]),
                );
                self.convert_planes(at::TILE_STAGING, at::UNPACKED_PICTURES, 128, false);
            }
            5 => {
                self.hooks.pre_overworld_load_overlays(self.memory);
                if self
                    .memory
                    .quest()
                    .has_distant_backdrop(self.read8(at::OVERWORLD_SCREEN_INDEX))
                {
                    self.memory.set_u8(at::BLEND_LAYERS, 1);
                }
                self.memory.set_u8(
                    at::SUBMODULE_INDEX,
                    self.memory.get_u8(at::SUBMODULE_INDEX).wrapping_sub(1),
                );
                self.memory.set_u8(at::PENDING_PICTURE_JOB, 12);
                self.memory.set_u8(at::HOLD_SCREEN_UPDATES, 12);
            }
            6 | 9 => {
                self.memory.set_u8(at::PENDING_PICTURE_JOB, 13);
                self.memory.set_u8(at::HOLD_SCREEN_UPDATES, 13);
            }
            7 => {
                self.hooks.overworld_draw_mirror_position(self.memory);
                self.increment8(at::HOLD_SCREEN_UPDATES);
            }
            8 => {
                self.hooks.mirror_warp_load_sprites_and_colors(self.memory);
                self.memory.set_u8(at::PENDING_PICTURE_JOB, 12);
                self.memory.set_u8(at::HOLD_SCREEN_UPDATES, 12);
            }
            10 => {
                let screen = self.read8(at::OVERWORLD_SCREEN_INDEX);
                self.decompress_animated_overworld_tiles(
                    if self.memory.quest().is_highland(screen) {
                        0x58
                    } else {
                        0x5a
                    },
                );
            }
            11 => {
                let screen = self.read8(at::OVERWORLD_SCREEN_INDEX);
                self.memory.set_u8(
                    at::BLEND_LAYERS,
                    u8::from(matches!(
                        screen,
                        0 | 0x70 | 0x40 | 0x5b | 3 | 5 | 7 | 0x43 | 0x45 | 0x47
                    )),
                );
                let source = self.assets.sprite(usize::from(VARIOUS_PACKS[xt + 6]));
                do_3_to_4_high_16(
                    self.memory.bytes_at_mut(at::TILE_STAGING, 0x800),
                    source,
                    64,
                );
            }
            12 => {
                self.decomp_spr_to_memory(
                    at::UNPACKED_PICTURES,
                    usize::from(self.memory.get_u8(at::SPRITE_GFX_SUBSET_0)),
                );
                self.decomp_spr_to_memory(
                    at::MAP16_DECODE_TMP + 0x1be,
                    usize::from(self.memory.get_u8(at::SPRITE_GFX_SUBSET_1)),
                );
                let high = matches!(
                    self.memory.get_u16(at::SPRITE_GFX_SUBSET_0),
                    0x52 | 0x53 | 0x5a | 0x5b
                );
                self.convert_planes(at::TILE_STAGING, at::UNPACKED_PICTURES, 64, high);
                self.convert_planes(
                    at::BLASTWALL_VAR12 + 0x7c0,
                    at::MAP16_DECODE_TMP + 0x1be,
                    64,
                    false,
                );
            }
            13 => {
                self.decomp_spr_to_memory(
                    at::UNPACKED_PICTURES,
                    usize::from(self.memory.get_u8(at::SPRITE_GFX_SUBSET_2)),
                );
                self.decomp_spr_to_memory(
                    at::MAP16_DECODE_TMP + 0x1be,
                    usize::from(self.memory.get_u8(at::SPRITE_GFX_SUBSET_3)),
                );
                self.convert_planes(at::TILE_STAGING, at::UNPACKED_PICTURES, 128, false);
                self.hooks.handle_followers_after_mirroring(self.memory);
            }
            14 => self.memory.set_u8(at::OVERWORLD_MAP_STATE, 14),
            _ => {}
        }
    }

    pub fn graphics_load_chr_half_slot(&mut self) {
        let mut k = usize::from(self.memory.get_u8(at::LOAD_CHR_HALFSLOT_EVEN_ODD));
        if k == 0 {
            return;
        }
        let sp6 = GRAPHICS_LOAD_SP6[k - 1];
        if sp6 >= 0 {
            self.memory.set_u8(at::PALETTE_SP6R_INDOORS, sp6 as u8);
            self.memory
                .set_u16(at::OVERWORLD_PALETTE_AUX_OR_MAIN, 0x200);
            if k == 1 {
                self.memory.set_u8(at::PALETTE_SP6R_INDOORS, 10);
                self.palette_load_sprite_environment();
            } else {
                self.palette_load_sprite_environment_dungeon();
            }
            self.increment8(at::COLORS_CHANGED);
        }
        let mut tilebytes = 0x44;
        let mut bank_offset = 0;
        self.memory.set_u8(
            at::LOAD_CHR_HALFSLOT_EVEN_ODD,
            self.memory
                .get_u8(at::LOAD_CHR_HALFSLOT_EVEN_ODD)
                .wrapping_add(1),
        );
        if self.memory.get_u8(at::LOAD_CHR_HALFSLOT_EVEN_ODD) & 1 != 0 {
            self.memory.set_u8(at::LOAD_CHR_HALFSLOT_EVEN_ODD, 0);
            if k != 18 {
                bank_offset = 0x300;
                tilebytes = 0x46;
                if k == 2 {
                    self.memory.set_u8(at::FLAG_CUSTOM_SPELL_ANIM_ACTIVE, 0);
                }
            }
        }
        self.memory.set_u8(at::PENDING_PICTURE_TARGET, tilebytes);
        self.memory.set_u8(at::PENDING_PICTURE_JOB, 11);
        k = usize::from(GRAPHICS_HALF_SLOT_PACKS[k - 1]);
        if k == 1 {
            k = usize::from(self.memory.get_u8(at::MISC_SPRITES_GRAPHICS_INDEX));
        }
        let source = &self.assets.sprite(k)[bank_offset..bank_offset + 0x300];
        do_3_to_4_high_16(
            self.memory.bytes_at_mut(at::WIDE_PICTURES, 0x400),
            source,
            32,
        );
    }

    pub fn prep_trans_aux_gfx(&mut self) {
        self.convert_planes(at::TILE_STAGING, at::BACKGROUND_PICTURES, 0x40, true);
        if self.memory.get_u8(at::AUX_TILE_THEME_INDEX) >= 32 {
            self.convert_planes(
                at::BLASTWALL_VAR12 + 0x7c0,
                at::BACKGROUND_PICTURES + 0x600,
                0x80,
                true,
            );
            self.convert_planes(
                at::MESSAGING_TEXT_BUFFER + 0x600,
                at::BACKGROUND_PICTURES + 0x1200,
                0x40,
                false,
            );
        } else {
            self.convert_planes(
                at::BLASTWALL_VAR12 + 0x7c0,
                at::BACKGROUND_PICTURES + 0x600,
                0xc0,
                false,
            );
        }
    }

    pub fn load_new_sprite_gfx_set(&mut self) {
        self.convert_planes(
            at::TILE_STAGING,
            at::BACKGROUND_PICTURES + 0x1800,
            0xc0,
            false,
        );
        let pack = self.memory.get_u8(at::SPRITE_GFX_SUBSET_3);
        self.convert_planes(
            at::MESSAGING_TEXT_BUFFER + 0x600,
            at::ANIMATED_PICTURES + 0xa00,
            0x40,
            matches!(pack, 0x52 | 0x53 | 0x5a | 0x5b),
        );
    }

    fn convert_planes(&mut self, destination: Field, source: Field, count: usize, high: bool) {
        planar_buffer(self.memory, destination, source, count, high);
    }

    pub fn apply_palette_filter_bounce(&mut self) {
        let countdown = self.read16(at::PALETTE_FILTER_COUNTDOWN);
        let table_offset = usize::from(countdown >= 0x10);
        let mask = 0x8000u16 >> (countdown & 15);
        let lighten = self.read16(at::DARKENING_OR_LIGHTENING_SCREEN) != 0;
        let delta = if lighten { 1u16 } else { u16::MAX };
        let mut j = 0usize;
        loop {
            let a = self.palette(at::AUX_PALETTE_BUFFER, j);
            let mut c = self.palette(at::MAIN_PALETTE_BUFFER, j);
            if PALETTE_FILTERING_BITS[table_offset + usize::from((a & 0x1f) * 2)] & mask == 0 {
                c = c.wrapping_add(delta);
            }
            if PALETTE_FILTERING_BITS[table_offset + usize::from((a & 0x3e0) >> 4)] & mask == 0 {
                c = c.wrapping_add(delta << 5);
            }
            if PALETTE_FILTERING_BITS[table_offset + usize::from((a & 0x7c00) >> 9)] & mask == 0 {
                c = c.wrapping_add(delta << 10);
            }
            self.set_palette(at::MAIN_PALETTE_BUFFER, j, c);
            j += 1;
            j = match j {
                1 => 0x20,
                0xd8 => 0xe0,
                _ => j,
            };
            if j == 0xf0 {
                break;
            }
        }
        self.increment8(at::COLORS_CHANGED);
        let target = u16::from(self.read8(at::MOSAIC_TARGET_LEVEL));
        let reached = if !lighten {
            let next = countdown.wrapping_add(1);
            self.write16(at::PALETTE_FILTER_COUNTDOWN, next);
            next == target
        } else {
            self.write16(at::PALETTE_FILTER_COUNTDOWN, countdown.wrapping_sub(1));
            countdown == target
        };
        if !reached {
            return;
        }
        self.write16(
            at::DARKENING_OR_LIGHTENING_SCREEN,
            self.read16(at::DARKENING_OR_LIGHTENING_SCREEN) ^ 2,
        );
        self.write16(at::PALETTE_FILTER_COUNTDOWN, 0);
        self.increment8(at::SUBSUBMODULE_INDEX);
    }

    pub fn palette_filter_range(&mut self, from: usize, to: usize) {
        let countdown = self.read16(at::PALETTE_FILTER_COUNTDOWN);
        let table_offset = usize::from(countdown >= 0x10);
        let mask = 0x8000u16 >> (countdown & 15);
        let delta = if self.read16(at::DARKENING_OR_LIGHTENING_SCREEN) != 0 {
            1u16
        } else {
            u16::MAX
        };
        for j in from..to {
            let a = self.palette(at::AUX_PALETTE_BUFFER, j);
            let mut c = self.palette(at::MAIN_PALETTE_BUFFER, j);
            if PALETTE_FILTERING_BITS[table_offset + usize::from((a & 0x1f) * 2)] & mask == 0 {
                c = c.wrapping_add(delta);
            }
            if PALETTE_FILTERING_BITS[table_offset + usize::from((a & 0x3e0) >> 4)] & mask == 0 {
                c = c.wrapping_add(delta << 5);
            }
            if PALETTE_FILTERING_BITS[table_offset + usize::from((a & 0x7c00) >> 9)] & mask == 0 {
                c = c.wrapping_add(delta << 10);
            }
            self.set_palette(at::MAIN_PALETTE_BUFFER, j, c);
        }
    }

    pub fn palette_filter_incr_countdown(&mut self) {
        let next = self.read16(at::PALETTE_FILTER_COUNTDOWN).wrapping_add(1);
        self.write16(at::PALETTE_FILTER_COUNTDOWN, next);
        if next == 0x1f {
            self.write16(at::PALETTE_FILTER_COUNTDOWN, 0);
            let mode = self.read16(at::DARKENING_OR_LIGHTENING_SCREEN) ^ 2;
            self.write16(at::DARKENING_OR_LIGHTENING_SCREEN, mode);
            // A slip of the original: both speeds are counted up as if one number.
            if mode != 0 {
                let hero = self.memory.hero_mut();
                let (speed, carry) = hero.speed_y.cast_unsigned().overflowing_add(1);
                hero.speed_y = speed.cast_signed();
                hero.speed_x = hero.speed_x.wrapping_add(i8::from(carry));
            }
        }
        self.increment8(at::COLORS_CHANGED);
    }

    pub fn palette_filter_restore_additive(&mut self, from: usize, to: usize) {
        for i in from / 2..to / 2 {
            let c = self.palette(at::MAIN_PALETTE_BUFFER, i);
            let d = self.palette(at::AUX_PALETTE_BUFFER, i);
            let mut out = c;
            if c & 0x1f != d & 0x1f {
                out = out.wrapping_add(1);
            }
            if c & 0x3e0 != d & 0x3e0 {
                out = out.wrapping_add(0x20);
            }
            if c & 0x7c00 != d & 0x7c00 {
                out = out.wrapping_add(0x400);
            }
            self.set_palette(at::MAIN_PALETTE_BUFFER, i, out);
        }
    }

    pub fn palette_filter_restore_subtractive(&mut self, from: usize, to: usize) {
        for i in from / 2..to / 2 {
            let c = self.palette(at::MAIN_PALETTE_BUFFER, i);
            let d = self.palette(at::AUX_PALETTE_BUFFER, i);
            let mut out = c;
            if c & 0x1f != d & 0x1f {
                out = out.wrapping_sub(1);
            }
            if c & 0x3e0 != d & 0x3e0 {
                out = out.wrapping_sub(0x20);
            }
            if c & 0x7c00 != d & 0x7c00 {
                out = out.wrapping_sub(0x400);
            }
            self.set_palette(at::MAIN_PALETTE_BUFFER, i, out);
        }
    }

    pub fn reset_hud_palettes_4_and_5(&mut self) {
        for i in 16..24 {
            self.set_palette(at::MAIN_PALETTE_BUFFER, i, 0);
        }
        self.write16(at::PALETTE_FILTER_COUNTDOWN, 0);
        self.write16(at::DARKENING_OR_LIGHTENING_SCREEN, 2);
        self.increment8(at::COLORS_CHANGED);
    }

    pub fn palette_filter_history(&mut self) {
        self.palette_filter_range(0x10, 0x18);
        self.palette_filter_incr_countdown();
    }

    pub fn palette_filter_wish_ponds(&mut self) {
        self.memory.set_u8(at::BLEND_LAYERS, 2);
        self.memory.set_u8(at::BLEND_MODE, 0x30);
        self.palette_filter_wish_ponds_inner();
    }

    pub fn palette_filter_wish_ponds_inner(&mut self) {
        for i in 0xd0..0xd8 {
            self.set_palette(at::MAIN_PALETTE_BUFFER, i, 0);
        }
        self.write16(at::PALETTE_FILTER_COUNTDOWN, 0);
        self.write16(at::DARKENING_OR_LIGHTENING_SCREEN, 2);
        self.increment8(at::COLORS_CHANGED);
    }

    pub fn palette_filter_restore_sp5f(&mut self) {
        for i in 208..216 {
            self.set_palette(
                at::MAIN_PALETTE_BUFFER,
                i,
                self.palette(at::AUX_PALETTE_BUFFER, i),
            );
        }
        self.memory.set_u8(at::BLEND_LAYERS, 0);
        self.memory.set_u8(at::BLEND_MODE, 32);
        self.increment8(at::COLORS_CHANGED);
    }

    pub fn palette_filter_sp5f(&mut self) {
        for _ in 0..2 {
            self.palette_filter_range(208, 216);
            self.palette_filter_incr_countdown();
            if self.read16(at::PALETTE_FILTER_COUNTDOWN) == 0 {
                break;
            }
        }
    }

    pub fn palette_fade_intro_one_step(&mut self) {
        self.palette_filter_restore_additive(0x100, 0x1a0);
        self.palette_filter_restore_additive(0xc0, 0x100);
        self.write8(
            at::PALETTE_FILTER_COUNTDOWN,
            self.read8(at::PALETTE_FILTER_COUNTDOWN).wrapping_sub(1),
        );
        self.increment8(at::COLORS_CHANGED);
    }

    pub fn palette_fade_intro_2(&mut self) {
        self.palette_filter_restore_additive(0x40, 0xc0);
        self.palette_filter_restore_additive(0x40, 0xc0);
        self.write8(
            at::PALETTE_FILTER_COUNTDOWN,
            self.read8(at::PALETTE_FILTER_COUNTDOWN).wrapping_sub(1),
        );
        self.increment8(at::COLORS_CHANGED);
    }

    pub fn palette_filter_initialize_white_filter(&mut self) {
        for i in 0..256 {
            self.set_palette(at::AUX_PALETTE_BUFFER, i, 0x7fff);
        }
        self.set_palette(
            at::MAIN_PALETTE_BUFFER,
            32,
            self.palette(at::MAIN_PALETTE_BUFFER, 0),
        );
        self.write16(at::PALETTE_FILTER_COUNTDOWN, 0);
        self.write16(at::DARKENING_OR_LIGHTENING_SCREEN, 2);
        if self
            .memory
            .quest()
            .white_fade_clears_backdrop(self.read16(at::OVERWORLD_SCREEN_INDEX))
        {
            for i in [0, 32] {
                self.set_palette(at::AUX_PALETTE_BUFFER, i, 0);
                self.set_palette(at::MAIN_PALETTE_BUFFER, i, 0);
            }
        }
        self.memory.set_u8(at::DUNG_STAIRS_TABLE_1 + 0x3, 8); // mirror_vars.ctr
        self.memory.set_u8(at::DUNG_STAIRS_TABLE_1 + 0x2, 0); // mirror_vars.ctr2
    }

    pub fn mirror_warp_run_animation_submodules(&mut self) {
        let counter = self
            .memory
            .get_u8(at::DUNG_STAIRS_TABLE_1 + 0x3)
            .wrapping_sub(1);
        self.memory.set_u8(at::DUNG_STAIRS_TABLE_1 + 0x3, counter);
        if counter != 0 {
            self.animate_mirror_warp();
            return;
        }
        self.memory.set_u8(at::DUNG_STAIRS_TABLE_1 + 0x3, 2);
        self.palette_filter_blinding_white();
    }

    pub fn palette_filter_blinding_white(&mut self) {
        if self.read16(at::DARKENING_OR_LIGHTENING_SCREEN) == 0xff {
            return;
        }
        if self.read16(at::DARKENING_OR_LIGHTENING_SCREEN) == 2 {
            self.palette_filter_restore_additive(0x40, 0x1b0);
            self.palette_filter_restore_additive(0x1c0, 0x1e0);
        } else {
            self.palette_filter_restore_subtractive(0x40, 0x1b0);
            self.palette_filter_restore_subtractive(0x1c0, 0x1e0);
        }
        self.palette_filter_start_blinding_white();
    }

    pub fn palette_filter_start_blinding_white(&mut self) {
        self.set_palette(
            at::MAIN_PALETTE_BUFFER,
            0,
            self.palette(at::MAIN_PALETTE_BUFFER, 32),
        );
        let next = self.read16(at::PALETTE_FILTER_COUNTDOWN).wrapping_add(1);
        self.write16(at::PALETTE_FILTER_COUNTDOWN, next);
        if self.read16(at::DARKENING_OR_LIGHTENING_SCREEN) == 0 {
            if next == 66 {
                self.write16(at::DARKENING_OR_LIGHTENING_SCREEN, 0xff);
                self.memory.set_u8(at::DUNG_STAIRS_TABLE_1 + 0x3, 32);
            }
        } else if next == 31 {
            self.write16(
                at::DARKENING_OR_LIGHTENING_SCREEN,
                self.read16(at::DARKENING_OR_LIGHTENING_SCREEN) ^ 2,
            );
            if self.memory.get_u8(at::MAIN_MODULE_INDEX) != 21 {
                return;
            }
            self.hooks.reset_text_pictures();
            self.write8(at::RASTER_EFFECTS, 0);
            for i in 0..240 {
                self.write16(at::RASTER_LINES + i * 2, 0x778);
            }
            self.write8(at::RASTER_EFFECTS, 0xc0);
        }
        self.increment8(at::COLORS_CHANGED);
    }

    pub fn palette_filter_restore_bg_subtractive_strict(&mut self) {
        if self.read16(at::DARKENING_OR_LIGHTENING_SCREEN) == 255 {
            return;
        }
        self.palette_filter_restore_subtractive(0x40, 0x100);
        let next = self.read16(at::PALETTE_FILTER_COUNTDOWN).wrapping_add(1);
        self.write16(at::PALETTE_FILTER_COUNTDOWN, next);
        if next == 0x20 {
            self.write16(at::DARKENING_OR_LIGHTENING_SCREEN, 255);
            self.memory.set_u16(at::BLEND_LAYERS, 0);
        }
        self.increment8(at::COLORS_CHANGED);
    }

    pub fn palette_filter_restore_bg_additive_strict(&mut self) {
        self.palette_filter_restore_additive(0x40, 0x100);
        self.write16(
            at::PALETTE_FILTER_COUNTDOWN,
            self.read16(at::PALETTE_FILTER_COUNTDOWN).wrapping_add(1),
        );
        self.increment8(at::COLORS_CHANGED);
    }

    pub fn filter_majorly_whiten_color(&self, color: u16) -> u16 {
        let features = self.memory.get_u32(at::ENHANCED_FEATURES);
        let amount = if features & 65_536 != 0 { 3 } else { 14 };
        let red = (usize::from(color & 0x1f) + amount).min(0x1f) as u16;
        let green = (usize::from(color & 0x3e0) + (amount << 5)).min(0x3e0) as u16;
        let blue = (usize::from(color & 0x7c00) + (amount << 10)).min(0x7c00) as u16;
        red | green | blue
    }

    pub fn filter_majorly_whiten_bg(&mut self) {
        for i in 32..128 {
            let color = self.filter_majorly_whiten_color(self.palette(at::AUX_PALETTE_BUFFER, i));
            self.set_palette(at::MAIN_PALETTE_BUFFER, i, color);
        }
        let backdrop = if self.palette(at::AUX_PALETTE_BUFFER, 0) != 0 {
            self.palette(at::MAIN_PALETTE_BUFFER, 32)
        } else {
            0
        };
        self.set_palette(at::MAIN_PALETTE_BUFFER, 0, backdrop);
    }

    pub fn palette_set_bg_and_fixed_color(&mut self, color: u16) {
        for base in [at::MAIN_PALETTE_BUFFER, at::AUX_PALETTE_BUFFER] {
            self.set_palette(base, 0, color);
            self.set_palette(base, 32, color);
        }
        self.set_backdrop_color_black();
    }

    pub fn palette_bg_and_fixed_color_black(&mut self) {
        self.palette_set_bg_and_fixed_color(0);
    }

    pub fn set_backdrop_color_black(&mut self) {
        self.memory.set_u8(at::TINT_RED, 0x20);
        self.memory.set_u8(at::TINT_GREEN, 0x40);
        self.memory.set_u8(at::TINT_BLUE, 0x80);
    }

    pub fn palette_get_ow_bg_color(&self) -> u16 {
        self.memory.quest().backdrop_color(
            self.read16(at::OVERWORLD_SCREEN_INDEX),
            self.read16(at::DUNGEON_ROOM_INDEX),
        )
    }

    pub fn palette_set_ow_bg_color(&mut self) {
        let color = self.palette_get_ow_bg_color();
        self.palette_set_bg_and_fixed_color(color);
    }

    pub fn palette_special_ow(&mut self) {
        let color = self.palette_get_ow_bg_color();
        self.set_palette(at::AUX_PALETTE_BUFFER, 0, color);
        self.set_palette(at::AUX_PALETTE_BUFFER, 32, color);
        self.set_backdrop_color_black();
    }

    pub fn palette_set_translucency_swap(&mut self, value: bool) {
        self.write8(at::PALETTE_SWAP_FLAG, u8::from(value));
        for i in 0..8 {
            for (a, b) in [(0x80, 0xf0), (0x88, 0xf8), (0xb8, 0xd8)] {
                let ca = self.palette(at::AUX_PALETTE_BUFFER, i + a);
                let cb = self.palette(at::AUX_PALETTE_BUFFER, i + b);
                self.set_palette(at::AUX_PALETTE_BUFFER, i + b, ca);
                self.set_palette(at::MAIN_PALETTE_BUFFER, i + b, ca);
                self.set_palette(at::AUX_PALETTE_BUFFER, i + a, cb);
                self.set_palette(at::MAIN_PALETTE_BUFFER, i + a, cb);
            }
        }
        self.increment8(at::COLORS_CHANGED);
    }

    pub fn palette_assert_translucency_swap(&mut self) {
        self.palette_set_translucency_swap(true);
    }

    pub fn palette_revert_translucency_swap(&mut self) {
        self.palette_set_translucency_swap(false);
    }

    pub fn overworld_copy_palettes_to_cache(&mut self) {
        self.memory
            .copy_field(at::AUX_PALETTE_BUFFER, 512, at::MAIN_PALETTE_BUFFER);
        self.increment8(at::COLORS_CHANGED);
    }

    pub fn special_overworld_copy_palettes_to_cache(&mut self) {
        for i in 32..256 {
            self.set_palette(at::MAIN_PALETTE_BUFFER, i, 0);
        }
        for i in 0..8 {
            for offset in [0, 8, 0x10, 0x18, 0xd8, 0xe8, 0xf0, 0xf8] {
                self.set_palette(
                    at::MAIN_PALETTE_BUFFER,
                    i + offset,
                    self.palette(at::AUX_PALETTE_BUFFER, i + offset),
                );
            }
        }
        self.write8(at::MOSAIC, 0xf7);
        self.write8(at::MOSAIC_LEVEL, 0xf7);
        self.increment8(at::COLORS_CHANGED);
    }

    pub fn palette_restore_coldata(&mut self) {
        if self.memory.get_u8(at::PLAYER_IS_INDOORS) != 0 {
            return;
        }
        let [red, green, blue] = self
            .memory
            .quest()
            .resting_tint(self.read8(at::OVERWORLD_SCREEN_INDEX));
        self.memory.set_u8(at::TINT_RED, red);
        self.memory.set_u8(at::TINT_GREEN, green);
        self.memory.set_u8(at::TINT_BLUE, blue);
    }

    pub fn palette_restore_bg_from_flash(&mut self) {
        self.memory.copy_field(
            at::AUX_PALETTE_BUFFER + 64,
            192,
            at::MAIN_PALETTE_BUFFER + 64,
        );
        self.set_palette(
            at::MAIN_PALETTE_BUFFER,
            0,
            self.palette(at::MAIN_PALETTE_BUFFER, 32),
        );
        self.palette_restore_coldata();
    }

    pub fn palette_restore_bg_and_hud(&mut self) {
        self.memory
            .copy_field(at::AUX_PALETTE_BUFFER, 256, at::MAIN_PALETTE_BUFFER);
        self.increment8(at::COLORS_CHANGED);
        self.palette_restore_coldata();
    }

    pub fn palette_load_single(&mut self, source: &[u16], destination: usize, entries: usize) {
        let destination =
            (destination + usize::from(self.memory.get_u16(at::OVERWORLD_PALETTE_AUX_OR_MAIN))) / 2;
        for (i, &color) in source[..=entries].iter().enumerate() {
            self.set_palette(at::AUX_PALETTE_BUFFER, destination + i, color);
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
            let destination = (destination
                + row * 0x20
                + usize::from(self.memory.get_u16(at::OVERWORLD_PALETTE_AUX_OR_MAIN)))
                / 2;
            for (i, &color) in source[row * width..(row + 1) * width].iter().enumerate() {
                self.set_palette(at::AUX_PALETTE_BUFFER, destination + i, color);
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
            self.set_palette(at::AUX_PALETTE_BUFFER, destination / 2 + i, color);
            self.set_palette(at::MAIN_PALETTE_BUFFER, destination / 2 + i, color);
        }
    }

    fn load_asset_single(
        &mut self,
        asset: usize,
        offset: usize,
        destination: usize,
        entries: usize,
    ) {
        let colors = self.asset_words(asset, offset, entries + 1);
        self.palette_load_single(&colors, destination, entries);
    }

    fn load_asset_multiple(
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

    fn load_asset_arbitrary(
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
        let offset = usize::from(self.memory.get_u8(at::PALETTE_SP0L)) * 7;
        let destination = if self.read8(at::PALETTE_SWAP_FLAG) != 0 {
            0x1e2
        } else {
            0x102
        };
        self.load_asset_single(ASSET_PAL_SPR_AUX3, offset, destination, 6);
    }

    pub fn palette_load_sprite_main(&mut self) {
        let offset = if self.read16(at::OVERWORLD_SCREEN_INDEX) & 0x40 != 0 {
            60
        } else {
            0
        };
        self.load_asset_multiple(ASSET_PAL_MAIN_SPR, offset, 0x122, 14, 3);
    }

    pub fn palette_load_sp5l(&mut self) {
        self.load_asset_single(
            ASSET_PAL_SPR_AUX1,
            usize::from(self.memory.get_u8(at::PALETTE_SP5L)) * 7,
            0x1a2,
            6,
        );
    }

    pub fn palette_load_sp6l(&mut self) {
        self.load_asset_single(
            ASSET_PAL_SPR_AUX1,
            usize::from(self.memory.get_u8(at::PALETTE_SP6L)) * 7,
            0x1c2,
            6,
        );
    }

    pub fn palette_load_sword(&mut self) {
        let sword = self.memory.get_u8(at::LINK_SWORD_TYPE);
        let offset = if sword as i8 > 0 {
            usize::from(sword - 1) * 3
        } else {
            0
        };
        self.load_asset_arbitrary(ASSET_PAL_SWORD, offset, 0x1b2, 2);
        self.increment8(at::COLORS_CHANGED);
    }

    pub fn palette_load_shield(&mut self) {
        let shield = self.memory.get_u8(at::LINK_SHIELD_TYPE);
        self.load_asset_arbitrary(
            ASSET_PAL_SHIELD,
            usize::from(shield.saturating_sub(1)) * 4,
            0x1b8,
            3,
        );
        self.increment8(at::COLORS_CHANGED);
    }

    pub fn palette_load_sprite_environment(&mut self) {
        if self.memory.get_u8(at::PLAYER_IS_INDOORS) != 0 {
            self.palette_load_sprite_environment_dungeon();
        } else {
            self.palette_misc_sprite_outdoors();
        }
    }

    pub fn palette_load_sprite_environment_dungeon(&mut self) {
        self.load_asset_single(
            ASSET_PAL_MISC_SPR,
            usize::from(self.memory.get_u8(at::PALETTE_SP6R_INDOORS)) * 7,
            0x1d2,
            6,
        );
    }

    pub fn palette_misc_sprite_outdoors(&mut self) {
        let index = if self.read16(at::OVERWORLD_SCREEN_INDEX) & 0x40 != 0 {
            9
        } else {
            7
        };
        let destination = if self.read8(at::PALETTE_SWAP_FLAG) != 0 {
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
            usize::from(self.memory.get_u8(at::LINK_ARMOR)) * 15,
            0x1e2,
            14,
        );
        self.palette_update_gloves_color();
    }

    pub fn palette_update_gloves_color(&mut self) {
        let gloves = self.memory.get_u8(at::LINK_ITEM_GLOVES);
        if gloves != 0 {
            for base in [at::AUX_PALETTE_BUFFER, at::MAIN_PALETTE_BUFFER] {
                self.set_palette(
                    base,
                    0xfd,
                    self.assets.gloves_color(usize::from(gloves - 1)),
                );
            }
        }
        self.increment8(at::COLORS_CHANGED);
    }

    pub fn palette_load_dungeon_map_bg(&mut self) {
        self.load_asset_multiple(ASSET_PAL_MAP_BG, 0, 0x40, 15, 5);
    }

    pub fn palette_load_hud(&mut self) {
        self.load_asset_multiple(
            ASSET_HUD_PAL,
            usize::from(self.memory.get_u8(at::HUD_PALETTE)) * 32,
            0,
            15,
            1,
        );
    }

    pub fn palette_load_dungeon_set(&mut self) {
        let offset = usize::from(self.memory.get_u8(at::PALETTE_MAIN_INDOORS) >> 1) * 90;
        self.load_asset_multiple(ASSET_PAL_DUNG_BG_MAIN, offset, 0x42, 14, 5);
        let destination = if self.read8(at::PALETTE_SWAP_FLAG) != 0 {
            0x1f2
        } else {
            0x112
        };
        self.load_asset_single(ASSET_PAL_DUNG_BG_MAIN, offset, destination, 6);
    }

    pub fn palette_load_owbg3(&mut self) {
        self.load_asset_single(
            ASSET_PAL_OW_AUX3,
            usize::from(self.memory.get_u8(at::OVERWORLD_PALETTE_AUX3_BP7_LO)) * 7,
            0xe2,
            6,
        );
    }

    pub fn palette_load_owbg_main(&mut self) {
        self.load_asset_multiple(
            ASSET_PAL_OW_MAIN,
            usize::from(self.memory.get_u8(at::OVERWORLD_PALETTE_MODE)) * 35,
            0x42,
            6,
            4,
        );
    }

    pub fn palette_load_owbg1(&mut self) {
        self.load_asset_multiple(
            ASSET_PAL_OW_AUX12,
            usize::from(self.memory.get_u8(at::OVERWORLD_PALETTE_AUX1_BP2TO4_HI)) * 21,
            0x52,
            6,
            2,
        );
    }

    pub fn palette_load_owbg2(&mut self) {
        self.load_asset_multiple(
            ASSET_PAL_OW_AUX12,
            usize::from(self.memory.get_u8(at::OVERWORLD_PALETTE_AUX2_BP5TO7_HI)) * 21,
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
        self.increment8(at::COLORS_CHANGED);
    }

    pub fn load_actual_gear_palettes(&mut self) {
        self.load_gear_palettes(
            self.memory.get_u8(at::LINK_SWORD_TYPE),
            self.memory.get_u8(at::LINK_SHIELD_TYPE),
            self.memory.get_u8(at::LINK_ARMOR),
        );
        let features = self.memory.get_u32(at::ENHANCED_FEATURES);
        if features & 4096 != 0 {
            self.palette_update_gloves_color();
        }
    }

    pub fn palette_electro_themed_gear(&mut self) {
        self.load_gear_palettes(2, 2, 4);
    }

    pub fn load_gear_palettes_bunny(&mut self) {
        self.load_gear_palettes(
            self.memory.get_u8(at::LINK_SWORD_TYPE),
            self.memory.get_u8(at::LINK_SHIELD_TYPE),
            3,
        );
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
            for base in [at::AUX_PALETTE_BUFFER, at::MAIN_PALETTE_BUFFER] {
                self.set_palette(base, 0xe8 + i, main[7 + i]);
                self.set_palette(base, 0xf8 + i, main[22 + i]);
            }
        }
    }

    pub fn palette_load_for_file_select_armor(&mut self, offset: usize, armor: u8, gloves: u8) {
        let colors = self.asset_words(ASSET_PAL_ARMOR_GLOVES, usize::from(armor) * 15, 15);
        for (i, color) in colors.into_iter().enumerate() {
            for base in [at::AUX_PALETTE_BUFFER, at::MAIN_PALETTE_BUFFER] {
                self.set_palette(base, offset + 0x81 + i, color);
            }
        }
        if gloves != 0 {
            for base in [at::AUX_PALETTE_BUFFER, at::MAIN_PALETTE_BUFFER] {
                self.set_palette(
                    base,
                    offset + 0x8d,
                    self.assets.gloves_color(usize::from(gloves - 1)),
                );
            }
        }
    }

    pub fn palette_load_for_file_select_sword(&mut self, offset: usize, sword: u8) {
        let colors = self.asset_words(ASSET_PAL_SWORD, usize::from(sword.saturating_sub(1)) * 3, 3);
        for (i, color) in colors.into_iter().enumerate() {
            for base in [at::AUX_PALETTE_BUFFER, at::MAIN_PALETTE_BUFFER] {
                self.set_palette(base, offset + 0x99 + i, color);
            }
        }
    }

    pub fn palette_load_for_file_select_shield(&mut self, offset: usize, shield: u8) {
        let colors = self.asset_words(
            ASSET_PAL_SHIELD,
            usize::from(shield.saturating_sub(1)) * 4,
            4,
        );
        for (i, color) in colors.into_iter().enumerate() {
            for base in [at::AUX_PALETTE_BUFFER, at::MAIN_PALETTE_BUFFER] {
                self.set_palette(base, offset + 0x9c + i, color);
            }
        }
    }

    pub fn overworld_load_palettes(&mut self, bg: u8, sprites: u8) {
        self.memory.set_u16(at::OVERWORLD_PALETTE_AUX_OR_MAIN, 0);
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
        for (address, value) in [
            (at::OVERWORLD_PALETTE_AUX1_BP2TO4_HI, bg_info[0]),
            (at::OVERWORLD_PALETTE_AUX2_BP5TO7_HI, bg_info[1]),
            (at::OVERWORLD_PALETTE_AUX3_BP7_LO, bg_info[2]),
        ] {
            if value >= 0 {
                self.memory.set_u8(address, value as u8);
            }
        }
        let sprite_offset = usize::from(sprites) * 2;
        for (address, value) in [
            (at::PALETTE_SP5L, OW_SPR_PAL_INFO[sprite_offset]),
            (at::PALETTE_SP6L, OW_SPR_PAL_INFO[sprite_offset + 1]),
        ] {
            if value >= 0 {
                self.memory.set_u8(address, value as u8);
            }
        }
        self.palette_load_owbg1();
        self.palette_load_owbg2();
        self.palette_load_owbg3();
        self.palette_load_sp5l();
        self.palette_load_sp6l();
    }

    pub fn overworld_load_all_palettes(&mut self) {
        self.memory
            .fill_field(at::AUX_PALETTE_BUFFER + 0x180, 0x80, 0);
        self.memory.fill_field(at::MAIN_PALETTE_BUFFER, 512, 0);
        for (address, value) in [
            (at::OVERWORLD_PALETTE_MODE, 5),
            (at::OVERWORLD_PALETTE_AUX1_BP2TO4_HI, 3),
            (at::OVERWORLD_PALETTE_AUX2_BP5TO7_HI, 3),
            (at::OVERWORLD_PALETTE_AUX3_BP7_LO, 0),
            (at::PALETTE_SP6R_INDOORS, 5),
            (at::PALETTE_SP0L, 11),
            (at::PALETTE_SWAP_FLAG, 0),
        ] {
            self.memory.set_u8(address, value);
        }
        self.memory.set_u16(at::OVERWORLD_PALETTE_AUX_OR_MAIN, 0);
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
            self.set_palette(
                at::MAIN_PALETTE_BUFFER,
                0xd8 + i,
                self.palette(at::AUX_PALETTE_BUFFER, 0xe8 + i),
            );
        }
    }

    pub fn dungeon_load_palettes(&mut self) {
        self.memory.set_u16(at::OVERWORLD_PALETTE_AUX_OR_MAIN, 0);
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
        self.memory.set_u8(
            at::OVERWORLD_PAL_UNK1,
            self.memory.get_u8(at::PALETTE_MAIN_INDOORS),
        );
        self.memory.set_u8(
            at::OVERWORLD_PAL_UNK2,
            self.memory.get_u8(at::OVERWORLD_PALETTE_AUX3_BP7_LO),
        );
        self.memory.set_u8(
            at::OVERWORLD_PAL_UNK3,
            self.memory.get_u8(at::PALETTE_CHOICE_3),
        );
        self.write16(at::DARKENING_OR_LIGHTENING_SCREEN, 2);
        self.write16(at::PALETTE_FILTER_COUNTDOWN, 0);
        self.write16(at::MOSAIC_TARGET_LEVEL, 0);
        self.overworld_copy_palettes_to_cache();
    }

    pub fn overworld_load_screens_palette_set(&mut self) {
        let screen = self.read8(at::OVERWORLD_SCREEN_INDEX);
        let mut index = if self.memory.quest().is_highland(screen) {
            2
        } else {
            0
        };
        if self.read16(at::OVERWORLD_SCREEN_INDEX) & 0x40 != 0 {
            index += 1;
        }
        self.overworld_load_area_palettes_ex(index);
    }

    pub fn overworld_load_area_palettes_ex(&mut self, index: u8) {
        self.memory.set_u8(at::OVERWORLD_PALETTE_MODE, index);
        self.memory.set_u16(
            at::OVERWORLD_PALETTE_AUX_OR_MAIN,
            self.memory.get_u16(at::OVERWORLD_PALETTE_AUX_OR_MAIN) & 0xff,
        );
        self.palette_load_sprite_main();
        self.palette_load_sprite_environment();
        self.palette_load_sp5l();
        self.palette_load_sp6l();
        self.palette_load_sword();
        self.palette_load_shield();
        self.palette_load_link_armor_and_gloves();
        self.memory.set_u8(
            at::PALETTE_SP0L,
            if self.memory.world_state().world & 0x40 != 0 {
                3
            } else {
                1
            },
        );
        self.palette_load_sp0l();
        self.palette_load_hud();
        self.palette_load_owbg_main();
    }

    pub fn dungeon_handle_translucency_and_palette(&mut self) {
        if self.read8(at::PALETTE_SWAP_FLAG) != 0 {
            self.palette_revert_translucency_swap();
        }
        self.memory.set_u8(at::BLEND_CONTROL, 2);
        self.memory.set_u8(at::BLEND_MODE, 0xb3);
        let mut torch = self.memory.get_u8(at::DUNG_NUM_LIT_TORCHES);
        if self.memory.get_u8(at::DUNG_WANT_LIGHTS_OUT) == 0 {
            let property = self.memory.get_u8(at::DUNG_HDR_BG2_PROPERTIES);
            let mut color_math = match property {
                7 => 0x32,
                4 => 0x62,
                _ => 0x20,
            };
            if property == 2 {
                self.palette_assert_translucency_swap();
                let palettes = self
                    .memory
                    .quest()
                    .apparition_palettes(self.read16(at::DUNGEON_ROOM_INDEX));
                if !palettes.is_empty() {
                    self.memory.fill_field(at::SCENE_PALETTE_SETTING, 12, 0);
                    for palette in palettes {
                        self.load_asset_arbitrary(
                            ASSET_PAL_SPR_AUX1,
                            palette.source * 7,
                            palette.destination,
                            6,
                        );
                    }
                    self.increment8(at::COLORS_CHANGED);
                }
                color_math = 0x70;
            }
            self.memory.set_u8(at::BLEND_MODE, color_math);
            torch = 3;
        }
        self.memory.set_u8(
            at::OVERWORLD_FIXED_COLOR_PLUSMINUS,
            LIT_TORCHES_COLOR_PLUS[usize::from(torch)],
        );
        self.write16(at::PALETTE_FILTER_COUNTDOWN, 31);
        self.write8(at::MOSAIC_TARGET_LEVEL, 0);
        self.write16(at::DARKENING_OR_LIGHTENING_SCREEN, 2);
        self.memory.set_u16(at::OVERWORLD_PALETTE_AUX_OR_MAIN, 0);
        self.palette_load_dungeon_set();
        self.palette_load_sp0l();
        self.palette_load_sp5l();
        self.palette_load_sp6l();
        self.increment8(at::SUBSUBMODULE_INDEX);
    }

    pub fn handle_screen_flash(&mut self) {
        let count = self.memory.get_u8(at::INTRO_TIMES_PAL_FLASH);
        if count == 0 || self.memory.get_u8(at::SUBMODULE_INDEX) != 0 {
            return;
        }
        self.memory.set_u8(at::INTRO_TIMES_PAL_FLASH, count - 1);
        if count == 1 {
            self.palette_restore_bg_and_hud();
            return;
        }
        if count & 1 != 0 {
            self.filter_majorly_whiten_bg();
        } else {
            self.palette_restore_bg_from_flash();
        }
        self.increment8(at::COLORS_CHANGED);
    }

    pub fn palette_filter_whirlpool_blue(&mut self) {
        if self.memory.get_u8(at::FRAME_COUNTER) & 1 != 0 {
            for i in 0x20..0x100 {
                let mut color = self.palette(at::MAIN_PALETTE_BUFFER, i);
                if color & 0x7c00 != 0x7c00 {
                    color = color.wrapping_add(0x400);
                }
                self.set_palette(at::MAIN_PALETTE_BUFFER, i, color);
            }
            self.set_palette(
                at::MAIN_PALETTE_BUFFER,
                0,
                self.palette(at::MAIN_PALETTE_BUFFER, 32),
            );
            let countdown = self.read16(at::PALETTE_FILTER_COUNTDOWN);
            if countdown & 1 == 0 {
                self.write8(
                    at::MOSAIC_LEVEL,
                    self.read8(at::MOSAIC_LEVEL).wrapping_add(16),
                );
            }
            self.write16(at::PALETTE_FILTER_COUNTDOWN, countdown.wrapping_add(1));
            if countdown.wrapping_add(1) == 31 {
                self.write16(at::PALETTE_FILTER_COUNTDOWN, 0);
                self.increment8(at::SUBSUBMODULE_INDEX);
                self.write8(at::MOSAIC_LEVEL, 0xf0);
            }
        }
        self.write8(at::LAYER_MODE, 9);
        self.write8(at::MOSAIC, self.read8(at::MOSAIC_LEVEL) | 3);
        self.increment8(at::COLORS_CHANGED);
    }

    pub fn palette_filter_isolate_whirlpool_blue(&mut self) {
        for i in 0x20..0x100 {
            let mut color = self.palette(at::MAIN_PALETTE_BUFFER, i);
            if color & 0x3e0 != 0 {
                color = color.wrapping_sub(0x20);
            }
            if color & 0x1f != 0 {
                color = color.wrapping_sub(1);
            }
            self.set_palette(at::MAIN_PALETTE_BUFFER, i, color);
        }
        self.set_palette(
            at::MAIN_PALETTE_BUFFER,
            0,
            self.palette(at::MAIN_PALETTE_BUFFER, 32),
        );
        let countdown = self.read16(at::PALETTE_FILTER_COUNTDOWN).wrapping_add(1);
        self.write16(at::PALETTE_FILTER_COUNTDOWN, countdown);
        if countdown == 31 {
            self.write16(at::PALETTE_FILTER_COUNTDOWN, 0);
            self.increment8(at::SUBSUBMODULE_INDEX);
            self.write8(at::MOSAIC_LEVEL, 0xf0);
        }
        self.write8(at::LAYER_MODE, 9);
        self.write8(at::MOSAIC, self.read8(at::MOSAIC_LEVEL) | 3);
        self.increment8(at::COLORS_CHANGED);
    }

    pub fn palette_filter_whirlpool_restore_blue(&mut self) {
        if self.memory.get_u8(at::FRAME_COUNTER) & 1 != 0 {
            for i in 0x20..0x100 {
                let target = self.palette(at::AUX_PALETTE_BUFFER, i) & 0x7c00;
                let mut color = self.palette(at::MAIN_PALETTE_BUFFER, i);
                if color & 0x7c00 != target {
                    color = color.wrapping_sub(0x400);
                }
                self.set_palette(at::MAIN_PALETTE_BUFFER, i, color);
            }
            self.set_palette(
                at::MAIN_PALETTE_BUFFER,
                0,
                self.palette(at::MAIN_PALETTE_BUFFER, 32),
            );
            let countdown = self.read16(at::PALETTE_FILTER_COUNTDOWN);
            if countdown & 1 == 0 {
                self.write8(
                    at::MOSAIC_LEVEL,
                    self.read8(at::MOSAIC_LEVEL).wrapping_sub(16),
                );
            }
            self.write16(at::PALETTE_FILTER_COUNTDOWN, countdown.wrapping_add(1));
            if countdown.wrapping_add(1) == 31 {
                self.write16(at::PALETTE_FILTER_COUNTDOWN, 0);
                self.increment8(at::SUBSUBMODULE_INDEX);
                self.write8(at::MOSAIC_LEVEL, 0);
            }
        }
        self.write8(at::LAYER_MODE, 9);
        self.write8(at::MOSAIC, self.read8(at::MOSAIC_LEVEL) | 3);
        self.increment8(at::COLORS_CHANGED);
    }

    pub fn palette_filter_whirlpool_restore_red_green(&mut self) {
        for i in 0x20..0x100 {
            let target = self.palette(at::AUX_PALETTE_BUFFER, i);
            let mut color = self.palette(at::MAIN_PALETTE_BUFFER, i);
            if color & 0x3e0 != target & 0x3e0 {
                color = color.wrapping_add(0x20);
            }
            if color & 0x1f != target & 0x1f {
                color = color.wrapping_add(1);
            }
            self.set_palette(at::MAIN_PALETTE_BUFFER, i, color);
        }
        self.set_palette(
            at::MAIN_PALETTE_BUFFER,
            0,
            self.palette(at::MAIN_PALETTE_BUFFER, 32),
        );
        let countdown = self.read16(at::PALETTE_FILTER_COUNTDOWN).wrapping_add(1);
        self.write16(at::PALETTE_FILTER_COUNTDOWN, countdown);
        if countdown == 31 {
            self.write16(at::PALETTE_FILTER_COUNTDOWN, 0);
            self.increment8(at::SUBSUBMODULE_INDEX);
        }
        self.increment8(at::COLORS_CHANGED);
    }

    pub fn iris_spotlight_calculate_circle_value(&self, radius: u8) -> u16 {
        let spotlight_radius = self.memory.get_u16(at::SPOTLIGHT_VAR1) as u8;
        let index = (Self::original_divide(u16::from(radius) << 8, spotlight_radius) >> 1) as u8;
        let curve = SPOTLIGHT_CIRCLE[usize::from(index)];
        let scaled = ((u16::from(curve) * u16::from(spotlight_radius)) >> 8) as u8;
        let spread = 2 * u16::from(scaled);
        if curve == 0 {
            return 0xff;
        }
        let center = self.memory.get_u16(at::SPOTLIGHT_VAR3);
        let left = center.wrapping_sub(spread);
        let left = if (left as i16) < 0 { 0 } else { left.min(255) };
        let right = center.wrapping_add(spread).min(255);
        let value = left | right << 8;
        if value == 0xffff { 0xff } else { value }
    }

    pub fn iris_spotlight_reset_table(&mut self) {
        for i in 0..240 {
            self.write16(at::RASTER_LINES + i * 2, 0xff00);
        }
    }

    pub fn iris_spotlight_close(&mut self) {
        self.spotlight_internal(0x7e, 0);
    }

    pub fn spotlight_open(&mut self) {
        self.spotlight_internal(0, 2);
    }

    pub fn spotlight_internal(&mut self, radius: u8, mode: u8) {
        self.memory.set_u16(at::SPOTLIGHT_VAR1, u16::from(radius));
        self.memory.set_u16(at::SPOTLIGHT_VAR2, u16::from(mode));
        self.hooks.reset_text_pictures();
        self.hooks.use_iris();
        self.memory.set_u8(at::SCENERY_WINDOW, 0x33);
        self.memory.set_u8(at::TEXT_WINDOW, 3);
        self.memory.set_u8(at::SPRITE_WINDOW, 0x33);
        self.memory.set_u8(
            at::WINDOWED_VISIBLE_LAYERS,
            self.memory.get_u8(at::VISIBLE_LAYERS),
        );
        self.memory.set_u8(
            at::WINDOWED_BLEND_LAYERS,
            self.memory.get_u8(at::BLEND_LAYERS),
        );
        if self.memory.get_u8(at::PLAYER_IS_INDOORS) == 0 {
            self.set_backdrop_color_black();
        }
        self.iris_spotlight_configure_table();
        self.write8(at::RASTER_EFFECTS, 0x80);
        self.write8(at::BRIGHTNESS, 0xf);
    }

    pub fn iris_spotlight_configure_table(&mut self) {
        let center_y = self
            .memory
            .hero()
            .y
            .wrapping_sub(self.memory.get_u16(at::BACK_SCROLL_Y))
            .wrapping_add(12);
        let radius = self.memory.get_u16(at::SPOTLIGHT_VAR1);
        self.memory
            .set_u16(at::SPOTLIGHT_Y_LOWER, center_y.wrapping_sub(radius));
        self.memory
            .set_u16(at::SPOTLIGHT_Y_UPPER, center_y.wrapping_add(radius));
        self.memory.set_u16(
            at::SPOTLIGHT_VAR3,
            self.memory
                .hero()
                .x
                .wrapping_sub(self.memory.get_u16(at::BACK_SCROLL_X))
                .wrapping_add(8),
        );
        self.memory.set_u16(at::SPOTLIGHT_VAR4, radius);
        let mut lower = center_y.wrapping_mul(2);
        if lower < 224 {
            lower = 224;
        }
        let mut upper = center_y.wrapping_mul(2).wrapping_sub(lower);
        loop {
            let mut value = 0xff;
            if lower < self.memory.get_u16(at::SPOTLIGHT_Y_UPPER) {
                let r = self.memory.get_u8(at::SPOTLIGHT_VAR4);
                if self.memory.get_u16(at::SPOTLIGHT_VAR4) != 0 {
                    self.memory.set_u16(
                        at::SPOTLIGHT_VAR4,
                        self.memory.get_u16(at::SPOTLIGHT_VAR4).wrapping_sub(1),
                    );
                }
                value = self.iris_spotlight_calculate_circle_value(r);
            }
            if upper < 240 {
                self.write16(at::RASTER_LINES + usize::from(upper) * 2, value);
            }
            if lower < 240 {
                self.write16(at::RASTER_LINES + usize::from(lower) * 2, value);
            }
            if upper == center_y {
                break;
            }
            upper = upper.wrapping_add(1);
            lower = lower.wrapping_sub(1);
        }
        for i in 224..240 {
            self.write16(at::RASTER_LINES + i * 2, 0);
        }
        self.memory
            .copy_field(at::RASTER_LINES, 448, at::RASTER_LINES_SPARE);
        let mode = usize::from(self.memory.get_u8(at::SPOTLIGHT_VAR2) >> 1);
        self.memory.set_u16(
            at::SPOTLIGHT_VAR1,
            self.memory
                .get_u16(at::SPOTLIGHT_VAR1)
                .wrapping_add_signed(i16::from(SPOTLIGHT_DELTA_SIZE[mode])),
        );
        if self.memory.get_u16(at::SPOTLIGHT_VAR1) != u16::from(SPOTLIGHT_GOAL[mode]) {
            return;
        }
        if self.memory.get_u16(at::SPOTLIGHT_VAR2) == 0 {
            self.write8(at::BRIGHTNESS, 0x80);
        } else {
            self.iris_spotlight_reset_table();
        }
        self.write8(at::SUBSUBMODULE_INDEX, 0);
        self.memory.set_u8(at::SUBMODULE_INDEX, 0);
        if matches!(self.memory.get_u8(at::MAIN_MODULE_INDEX), 7 | 16) {
            if self.memory.get_u8(at::PLAYER_IS_INDOORS) == 0 {
                self.memory.set_u8(
                    at::SOUND_EFFECT_AMBIENT,
                    self.memory.get_u8(
                        at::OVERWORLD_MUSIC + usize::from(self.read8(at::OVERWORLD_SCREEN_INDEX)),
                    ) >> 4,
                );
            }
            if self.memory.get_u8(at::QUEUED_MUSIC_CONTROL) != 0xff {
                self.memory.set_u8(
                    at::MUSIC_CONTROL,
                    self.memory.get_u8(at::QUEUED_MUSIC_CONTROL),
                );
            }
        }
        self.memory.set_u8(
            at::MAIN_MODULE_INDEX,
            self.memory.get_u8(at::SAVED_MODULE_FOR_MENU),
        );
        if self.memory.get_u8(at::MAIN_MODULE_INDEX) == 6 {
            self.hooks.sprite_reset_all(self.memory);
        }
    }

    pub fn adjust_water_raster_window(&mut self) {
        let center = self
            .memory
            .get_u16(at::WATER_RASTER_VAR1)
            .wrapping_sub(self.memory.get_u16(at::BACK_SCROLL_Y));
        self.memory.set_u16(
            at::SPOTLIGHT_Y_LOWER,
            center.wrapping_sub(self.memory.get_u16(at::WATER_RASTER_VAR2)),
        );
        self.memory.set_u16(
            at::SPOTLIGHT_Y_UPPER,
            center.wrapping_add(self.memory.get_u16(at::WATER_RASTER_VAR2)),
        );
        self.adjust_water_raster_window_x(center);
    }

    pub fn adjust_water_raster_window_x(&mut self, center_y: u16) {
        let center_x = self
            .memory
            .get_u16(at::WATER_RASTER_VAR0)
            .wrapping_sub(self.memory.get_u16(at::BACK_SCROLL_X));
        self.memory.set_u16(at::SPOTLIGHT_VAR3, center_x);
        let spread = self.memory.get_u16(at::WATER_RASTER_VAR3).saturating_sub(1);
        let left = center_x.wrapping_sub(spread).min(255);
        let right = center_x.wrapping_add(spread).min(255);
        let window = left | right << 8;
        let mut lower = center_y.wrapping_mul(2);
        if lower < 0xe0 {
            lower = 0xe0;
        }
        let mut upper = center_y.wrapping_mul(2).wrapping_sub(lower);
        loop {
            if upper as i16 >= 0 {
                let value = if self.memory.get_u16(at::SPOTLIGHT_Y_LOWER) as i16 >= 0
                    && upper < self.memory.get_u16(at::SPOTLIGHT_Y_LOWER)
                {
                    0xff
                } else {
                    window
                };
                if upper < 240 {
                    self.write16(
                        at::RASTER_LINES + usize::from(upper) * 2,
                        if value == 0xffff { 0xff } else { value },
                    );
                }
            }
            let value = if lower >= self.memory.get_u16(at::SPOTLIGHT_Y_UPPER) {
                0xff
            } else {
                if lower >= 225 && self.memory.get_u16(at::WATER_WINDOW_COUNTDOWN) != 0 {
                    self.memory.set_u16(
                        at::WATER_WINDOW_COUNTDOWN,
                        self.memory.get_u16(at::WATER_WINDOW_COUNTDOWN) - 1,
                    );
                }
                window
            };
            if lower < 240 {
                self.write16(
                    at::RASTER_LINES + usize::from(lower) * 2,
                    if value == 0xffff { 0xff } else { value },
                );
            }
            let done = center_y == upper;
            lower = lower.wrapping_sub(1);
            upper = upper.wrapping_add(1);
            if done {
                break;
            }
        }
    }

    pub fn flood_dam_prep_flood_raster(&mut self) {
        self.memory.set_u16(
            at::SPOTLIGHT_Y_LOWER,
            self.memory
                .get_u16(at::WATER_RASTER_VAR1)
                .wrapping_sub(self.memory.get_u16(at::BACK_SCROLL_Y)),
        );
        let center_x = self
            .memory
            .get_u16(at::WATER_RASTER_VAR0)
            .wrapping_sub(self.memory.get_u16(at::BACK_SCROLL_X));
        self.memory.set_u16(at::SPOTLIGHT_VAR3, center_x);
        let radius = self.memory.get_u16(at::WATER_RASTER_VAR3) ^ 1;
        let mut line = 0usize;
        let upper = usize::from(self.memory.get_u16(at::SPOTLIGHT_Y_UPPER));
        loop {
            self.write16(at::RASTER_LINES + line * 2, 0xff00);
            line += 1;
            if line == upper {
                break;
            }
        }
        let spread = radius.wrapping_add(1);
        let window =
            center_x.wrapping_add(spread) << 8 | u16::from(center_x.wrapping_sub(spread) as u8);
        let end = self
            .memory
            .get_u16(at::SPOTLIGHT_Y_UPPER)
            .wrapping_add(self.memory.get_u16(at::WATER_RASTER_VAR2))
            ^ 1;
        loop {
            if line >= usize::from(end) {
                self.write16(at::RASTER_LINES + line * 2, 0xff);
            } else {
                let mut mapped = (line as u16).wrapping_mul(2);
                while mapped >= 480 {
                    mapped = mapped.wrapping_mul(2);
                }
                self.write16(
                    at::RASTER_LINES + usize::from(mapped >> 1) * 2,
                    if window == 0xffff { 0xff } else { window },
                );
            }
            line += 1;
            if line >= 225 {
                break;
            }
        }
    }

    pub fn graphics_incremental_canvas_upload(&mut self) {
        let counter = self.memory.get_u8(at::GRADUAL_PICTURE_STEP);
        if counter == 16 {
            return;
        }
        self.memory.set_u8(at::PENDING_MAP_TARGET, 0x50 + counter);
        self.memory
            .set_u16(at::PENDING_MAP_SOURCE, u16::from(counter) << 9);
        self.memory.set_u8(at::GRADUAL_PICTURE_STEP, counter + 1);
    }

    pub fn link_zap_handle_mosaic(&mut self) {
        let mut level = self.read8(at::MOSAIC_LEVEL);
        if self.memory.get_u8(at::MOSAIC_INC_OR_DEC) == 0 {
            level = level.wrapping_add(0x10);
            if level == 0xc0 {
                self.memory.set_u8(at::MOSAIC_INC_OR_DEC, 1);
            }
        } else {
            level = level.wrapping_sub(0x10);
            if level == 0 {
                self.memory.set_u8(at::MOSAIC_INC_OR_DEC, 0);
            }
        }
        self.write8(at::MOSAIC_LEVEL, level);
        self.write8(at::MOSAIC, level >> 1 | 3);
        self.write8(at::LAYER_MODE, 9);
    }

    pub fn player_set_custom_mosaic_level(&mut self, value: u8) {
        self.memory.set_u8(at::MOSAIC_INC_OR_DEC, 0);
        self.write8(at::MOSAIC_LEVEL, value);
        self.write8(at::MOSAIC, value >> 1 | 3);
        self.write8(at::LAYER_MODE, 9);
    }

    pub fn reset_star_tile_graphics(&mut self) {
        self.memory.set_u8(at::FLOOR_PATTERN_SWAPPED, 0);
        self.dungeon_restore_star_tile_chr();
    }

    pub fn dungeon_restore_star_tile_chr(&mut self) {
        let (first, second) = if self.memory.get_u8(at::FLOOR_PATTERN_SWAPPED) != 0 {
            (32, 0)
        } else {
            (0, 32)
        };
        self.memory
            .copy_field(at::ANIMATED_PICTURES + 0x3dc0 + first, 32, at::TILE_STAGING);
        self.memory.copy_field(
            at::ANIMATED_PICTURES + 0x3dc0 + second,
            32,
            at::TILE_STAGING + 0x20,
        );
        self.memory.set_u8(at::PENDING_PICTURE_JOB, 0x18);
    }

    pub fn dungeon_update_peg_gfx_buffer(&mut self, first: usize, second: usize) {
        self.memory.copy_field(
            at::ANIMATED_PICTURES + 0x3340 + first,
            128,
            at::TILE_STAGING,
        );
        self.memory.copy_field(
            at::ANIMATED_PICTURES + 0x3340 + second,
            128,
            at::TILE_STAGING + 0x80,
        );
        self.memory.set_u8(at::PENDING_PICTURE_JOB, 23);
    }

    pub fn recover_peg_gfx_from_mapping(&mut self) {
        if self.memory.get_u8(at::ORANGE_BLUE_BARRIER_STATE) != 0 {
            self.dungeon_update_peg_gfx_buffer(0x180, 0);
        } else {
            self.dungeon_update_peg_gfx_buffer(0, 0x180);
        }
    }

    pub fn update_pegs_step_1(&mut self) {
        if self.memory.get_u8(at::ORANGE_BLUE_BARRIER_STATE) != 0 {
            self.dungeon_update_peg_gfx_buffer(0x80, 0x100);
        } else {
            self.dungeon_update_peg_gfx_buffer(0x100, 0x80);
        }
    }

    pub fn update_pegs_step_2(&mut self) {
        if self.memory.get_u8(at::ORANGE_BLUE_BARRIER_STATE) != 0 {
            self.dungeon_update_peg_gfx_buffer(0x100, 0x80);
        } else {
            self.dungeon_update_peg_gfx_buffer(0x80, 0x100);
        }
    }
}

#[cfg(test)]
mod context_tests {
    use super::*;
    use crate::z3_mapping::{OriginalImage, OriginalPlace};

    struct Assets;
    impl GfxAssets for Assets {
        fn sprite(&self, _: usize) -> &[u8] {
            &[0; 0x600]
        }
        fn background(&self, _: usize) -> &[u8] {
            // Byte fills of 1024 and 512 bytes, followed by end of stream.
            &[0xe7, 0xff, 0x55, 0xe5, 0xff, 0x55, 0xff]
        }
        fn raw(&self, _: usize) -> &[u8] {
            unreachable!()
        }
        fn dialogue_font(&self) -> &[u8] {
            unreachable!()
        }
    }

    struct Hooks {
        canvas: Box<[u16; crate::screen::PICTURE_WORDS]>,
        calls: Vec<u8>,
    }
    impl Hooks {
        fn nested(&mut self, memory: &mut GameState, stage: u8) {
            self.calls.push(stage);
            // A graphics script has no outstanding canvas borrow or temporary
            // replacement owner when it calls back into gameplay.
            assert_eq!(self.canvas[17], 0xface);
            self.canvas[18] = u16::from(stage);
            let mut gfx = GraphicsCpu {
                memory,
                assets: &Assets,
                hooks: self,
            };
            gfx.enable_force_blank();
            gfx.decompress_animated_overworld_tiles(0);
        }
    }
    impl LoadGfxHooks for Hooks {
        fn load_warp_destination(&mut self, memory: &mut GameState) {
            self.nested(memory, 0);
        }
        fn mirror_warp_load_sprites_and_colors(&mut self, memory: &mut GameState) {
            self.nested(memory, 8);
        }
        fn handle_followers_after_mirroring(&mut self, memory: &mut GameState) {
            assert!(
                memory
                    .legacy_bytes(0x10000..0x11000)
                    .iter()
                    .all(|&byte| byte == 0)
            );
            self.nested(memory, 13);
        }
    }

    #[test]
    fn mirror_callbacks_reenter_cpu_graphics_without_replacing_the_canvas_owner() {
        for stage in [0, 8, 13] {
            let mut memory = GameState::default();
            memory.legacy_write(0x200, stage);
            memory.legacy_write(0x6ba, 31);
            memory.legacy_write(0x10, 21);
            let mut hooks = Hooks {
                canvas: Box::new([0xface; crate::screen::PICTURE_WORDS]),
                calls: Vec::new(),
            };
            let canvas_address = hooks.canvas.as_ptr();
            GraphicsCpu {
                memory: &mut memory,
                assets: &Assets,
                hooks: &mut hooks,
            }
            .animate_mirror_warp();
            assert_eq!(hooks.calls, [stage]);
            assert_eq!(hooks.canvas.as_ptr(), canvas_address);
            assert_eq!(hooks.canvas[17], 0xface);
            assert_eq!(hooks.canvas[18], u16::from(stage));
            assert_eq!(
                u16::from_le_bytes([memory.legacy_read(0x134), memory.legacy_read(0x135)]),
                0x3c00
            );
            assert_eq!(memory.legacy_read(0x200), stage + 1);
            assert_eq!(memory.legacy_read(at::BRIGHTNESS.address()), 0x80);
        }
    }
}
