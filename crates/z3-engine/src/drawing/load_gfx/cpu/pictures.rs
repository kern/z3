//! Unpacks pictures of characters, items and tiles.

use super::*;

impl<A: GfxAssets, H: LoadGfxHooks> GraphicsCpu<'_, A, H> {
    pub fn load_item_animation_gfx_one(
        &mut self,
        destination: usize,
        count: usize,
        table_index: usize,
        from_temp: bool,
    ) -> usize {
        let offset = INTRO_LOAD_GFX[table_index] * 24;
        let artwork = self.memory.picture_store_mut();
        if from_temp {
            artwork.keep_pair(destination, offset, count);
        } else {
            let source = &self.assets.sprite(0)[offset..];
            expand_pair(&mut artwork.moving.0[destination..], source, offset, count);
        }
        destination + count * 0x40
    }

    pub fn load_item_gfx_into_memory_4bpp_buffer(&mut self) {
        let mut dst = 0x480;
        for (count, index) in [(7, 0), (7, 1), (3, 2)] {
            dst = self.load_item_animation_gfx_one(dst, count, index, false);
        }
        self.unpack_sprite(0, 95);
        for (count, index, temp) in [(4, 3, true), (3, 4, true), (1, 5, true), (4, 6, false)] {
            dst = self.load_item_animation_gfx_one(dst, count, index, temp);
        }
        self.unpack_sprite(0, 96);
        for (count, index) in [(14, 7), (7, 8)] {
            dst = self.load_item_animation_gfx_one(dst, count, index, true);
        }
        self.unpack_sprite(0, 95);
        self.load_item_animation_gfx_one(dst, 2, 9, true);
        self.unpack_sprite(0, 84);
        self.memory.picture_store_mut().keep_pair(0x1480, 0, 8);
        self.unpack_sprite(0, 96);
        self.memory.picture_store_mut().keep_pair(0x2280, 0, 3);
        self.load_item_gfx_auxiliary();
    }

    pub fn decompress_sword_graphics(&mut self) {
        self.unpack_sprite(PACK, 0x5f);
        self.unpack_sprite(0, 0x5e);
        let offset = usize::from(SWORD_TYPE_TO_GFX_OFFS[usize::from(self.memory.pack().sword)]);
        self.memory.picture_store_mut().keep_pair(0x0, offset, 12);
    }

    pub fn decompress_shield_graphics(&mut self) {
        self.unpack_sprite(PACK, 0x5f);
        self.unpack_sprite(0, 0x5e);
        let offset = usize::from(SHIELD_TYPE_TO_GFX_OFFS[usize::from(self.memory.pack().shield)]);
        self.memory.picture_store_mut().keep_pair(0x300, offset, 6);
    }

    pub fn decompress_animated_dungeon_tiles(&mut self, pack: u8) {
        self.unpack_background(0, usize::from(pack));
        self.memory.picture_store_mut().keep(0x1680, 0, 48);
        self.unpack_background(0, 0x5c);
        self.memory.picture_store_mut().keep(0x1c80, 0, 48);
        // The second to fifth frame change places.
        let frames = &mut self.memory.picture_store_mut().moving.0[0x1880..0x2080];
        let (frames, _) = frames.as_chunks_mut::<0x200>();
        frames.swap(0, 1);
        frames.swap(0, 2);
        frames.swap(2, 3);
        self.memory.motion_mut().tiles_target = 0x3b00;
    }

    pub fn decompress_animated_overworld_tiles(&mut self, pack: u8) {
        self.unpack_background(0, usize::from(pack));
        self.memory.picture_store_mut().keep(0x1680, 0, 64);
        self.unpack_background(0, usize::from(pack.wrapping_add(1)));
        self.memory.picture_store_mut().keep(0x1e80, 0, 32);
        self.memory.motion_mut().tiles_target = 0x3c00;
    }

    pub fn load_item_gfx_auxiliary(&mut self) {
        self.unpack_background(0, 0xf);
        self.memory.picture_store_mut().keep(0x2340, 0, 16);
        self.unpack_sprite(0, 0x58);
        self.memory.picture_store_mut().keep(0x2540, 0, 32);
        self.unpack_background(0, 5);
        self.memory.picture_store_mut().keep(0x2dc0, 0x480, 2);
    }

    pub fn load_follower_graphics(&mut self) {
        let follower = self.memory.companion().kind;
        let artwork = self.memory.quest().follower_artwork(follower);
        self.unpack_sprite(PACK, artwork.pack);
        self.unpack_sprite(0, 0x65);
        let source = usize::from(artwork.offset);
        self.memory.picture_store_mut().keep(0x2940, source, 0x20);
    }

    pub fn write_unpacked_pictures(&mut self, index: u8) {
        let offset = usize::from(DECODE_ANIMATED_SPRITE_TILE[usize::from(index)]);
        self.memory.picture_store_mut().keep_pair(0x2d40, offset, 2);
    }

    pub fn decode_animated_sprite_tile_variable(&mut self, index: u8) {
        let pack = if index == 0x23 || index >= 0x37 {
            0x5d
        } else if index == 0xc || index >= 0x24 {
            0x5c
        } else {
            0x5b
        };
        self.unpack_sprite(PACK, pack);
        self.unpack_sprite(0, 0x5a);
        self.write_unpacked_pictures(index);
    }

    pub fn decomp_spr(&self, dst: &mut [u8], gfx: usize) -> usize {
        decode_sprite(dst, self.assets, gfx)
    }

    pub fn decomp_bg(&self, dst: &mut [u8], gfx: usize) -> usize {
        decompress(dst, self.assets.background(gfx))
    }

    /// Unpacks a pack of characters, and returns its length.
    pub(super) fn unpack_sprite(&mut self, place: usize, gfx: usize) -> usize {
        let unpacked = &mut self.memory.picture_store_mut().unpacked.0[place..];
        decode_sprite(unpacked, self.assets, gfx)
    }

    /// The same for a pack of the ground.
    pub(super) fn unpack_background(&mut self, place: usize, gfx: usize) -> usize {
        let unpacked = &mut self.memory.picture_store_mut().unpacked.0[place..];
        decompress(unpacked, self.assets.background(gfx))
    }

    /// Takes a pack of characters into use. The first four are of the ground.
    pub(super) fn take_sprite_pack(&mut self, index: usize, gfx: usize) -> usize {
        let pack = &mut self.memory.picture_store_mut().packs.0[index * PACK..];
        decode_sprite(pack, self.assets, gfx)
    }

    pub(super) fn take_background_pack(&mut self, index: usize, gfx: usize) -> usize {
        let pack = &mut self.memory.picture_store_mut().packs.0[index * PACK..];
        decompress(pack, self.assets.background(gfx))
    }

    pub fn animate_mirror_warp_decompress_new_tile_sets(&mut self) {
        let main = MAIN_TILESETS[usize::from(self.memory.look().main_tiles)];
        let aux = AUX_TILESETS[usize::from(self.memory.look().more_tiles)];
        for i in 0..4 {
            self.memory.look_mut().tile_packs[i] = if aux[i] != 0 { aux[i] } else { main[i + 3] };
        }
        let sprites = SPRITE_TILESETS[usize::from(self.memory.look().characters)];
        for (i, value) in sprites.into_iter().enumerate() {
            if value != 0 {
                self.memory.look_mut().character_packs[i] = value;
            }
        }
    }

    pub fn gfx_load_sprites_inner(&mut self) {
        let packs = SPRITE_TILESETS[usize::from(self.memory.look().characters)];
        for (i, selected) in packs.into_iter().enumerate() {
            if selected != 0 {
                self.memory.look_mut().character_packs[i] = selected;
            }
            let pack = usize::from(self.memory.look().character_packs[i]);
            let length = self.take_sprite_pack(4 + i, pack);
            debug_assert_eq!(length, 0x600);
        }
        self.memory.look_mut().load_step = 0;
    }

    pub fn load_trans_aux_gfx(&mut self) {
        let packs = AUX_TILESETS[usize::from(self.memory.look().more_tiles)];
        for (i, pack) in packs.into_iter().enumerate() {
            if pack != 0 {
                self.memory.look_mut().tile_packs[i] = pack;
                let length = self.take_background_pack(i, usize::from(pack));
                debug_assert_eq!(length, 0x600);
            }
        }
        self.gfx_load_sprites_inner();
    }

    pub fn load_trans_aux_gfx_sprite(&mut self) {
        self.gfx_load_sprites_inner();
    }

    pub fn reload_previously_loaded_sheets(&mut self) {
        for i in 0..4 {
            let pack = usize::from(self.memory.look().tile_packs[i]);
            self.take_background_pack(i, pack);
        }
        for i in 0..4 {
            let pack = usize::from(self.memory.look().character_packs[i]);
            self.take_sprite_pack(4 + i, pack);
        }
        self.memory.look_mut().load_step = 0;
    }

    pub fn attract_decompress_story_gfx(&mut self) {
        self.unpack_sprite(0, 0x67);
        self.unpack_sprite(0x800, 0x68);
    }

    pub fn animate_mirror_warp(&mut self) {
        let state = self.memory.area().load_step;
        self.memory.area_mut().load_step = state.wrapping_add(1);
        let refresh = MIRROR_WARP_REFRESH_LOAD[usize::from(state)];
        self.memory.display_mut().pending_picture_job = refresh;
        self.memory.display_mut().hold_updates = refresh;
        let xt = if self.memory.area().number & 0x40 != 0 {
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
                    self.memory.area_mut().load_step = 0;
                } else {
                    self.hooks.load_warp_destination(self.memory);
                }
            }
            1 => {
                self.animate_mirror_warp_decompress_new_tile_sets();
                self.unpack_background(0, usize::from(VARIOUS_PACKS[xt]));
                self.unpack_background(PACK, usize::from(VARIOUS_PACKS[xt + 1]));
                self.memory.picture_store_mut().prepare(0, 0, 64, true);
                self.memory
                    .picture_store_mut()
                    .prepare(0x800, PACK, 64, false);
            }
            2 => {
                self.unpack_background(0, usize::from(VARIOUS_PACKS[xt + 2]));
                self.unpack_background(PACK, usize::from(VARIOUS_PACKS[xt + 3]));
                self.memory.picture_store_mut().prepare(0, 0, 64, false);
                self.memory
                    .picture_store_mut()
                    .prepare(0x800, PACK, 64, true);
            }
            3 => {
                self.unpack_background(0, usize::from(self.memory.look().tile_packs[1]));
                self.unpack_background(PACK, usize::from(self.memory.look().tile_packs[2]));
                self.memory.picture_store_mut().prepare(0, 0, 128, true);
            }
            4 => {
                self.unpack_background(0, usize::from(VARIOUS_PACKS[xt + 4]));
                self.unpack_background(PACK, usize::from(VARIOUS_PACKS[xt + 5]));
                self.memory.picture_store_mut().prepare(0, 0, 128, false);
            }
            5 => {
                self.hooks.pre_overworld_load_overlays(self.memory);
                if self
                    .memory
                    .quest()
                    .has_distant_backdrop(self.memory.area().number.to_le_bytes()[0])
                {
                    self.memory.display_mut().blend_layers = 1;
                }
                self.memory.scene_mut().step = self.memory.scene().step.wrapping_sub(1);
                self.memory.display_mut().pending_picture_job = 12;
                self.memory.display_mut().hold_updates = 12;
            }
            6 | 9 => {
                self.memory.display_mut().pending_picture_job = 13;
                self.memory.display_mut().hold_updates = 13;
            }
            7 => {
                self.hooks.overworld_draw_mirror_position(self.memory);
                at::count(&mut self.memory.display_mut().hold_updates);
            }
            8 => {
                self.hooks.mirror_warp_load_sprites_and_colors(self.memory);
                self.memory.display_mut().pending_picture_job = 12;
                self.memory.display_mut().hold_updates = 12;
            }
            10 => {
                let screen = self.memory.area().number.to_le_bytes()[0];
                self.decompress_animated_overworld_tiles(
                    if self.memory.quest().is_highland(screen) {
                        0x58
                    } else {
                        0x5a
                    },
                );
            }
            11 => {
                let screen = self.memory.area().number.to_le_bytes()[0];
                self.memory.display_mut().blend_layers = u8::from(matches!(
                    screen,
                    0 | 0x70 | 0x40 | 0x5b | 3 | 5 | 7 | 0x43 | 0x45 | 0x47
                ));
                let source = self.assets.sprite(usize::from(VARIOUS_PACKS[xt + 6]));
                do_3_to_4_high_16(
                    &mut self.memory.picture_store_mut().prepared.0[..0x800],
                    source,
                    64,
                );
            }
            12 => {
                self.unpack_sprite(0, usize::from(self.memory.look().character_packs[0]));
                self.unpack_sprite(PACK, usize::from(self.memory.look().character_packs[1]));
                let high = matches!(
                    self.memory.look().character_packs,
                    [0x52 | 0x53 | 0x5a | 0x5b, 0, ..]
                );
                self.memory.picture_store_mut().prepare(0, 0, 64, high);
                self.memory
                    .picture_store_mut()
                    .prepare(0x800, PACK, 64, false);
            }
            13 => {
                self.unpack_sprite(0, usize::from(self.memory.look().character_packs[2]));
                self.unpack_sprite(PACK, usize::from(self.memory.look().character_packs[3]));
                self.memory.picture_store_mut().prepare(0, 0, 128, false);
                self.hooks.handle_followers_after_mirroring(self.memory);
            }
            14 => self.memory.area_mut().load_step = 14,
            _ => {}
        }
    }

    pub fn graphics_load_chr_half_slot(&mut self) {
        let mut k = usize::from(self.memory.look().half_slot);
        if k == 0 {
            return;
        }
        let sp6 = GRAPHICS_LOAD_SP6[k - 1];
        if sp6 >= 0 {
            self.memory.look_mut().character_colors_6_indoors = sp6 as u8;
            self.memory.look_mut().palette_target = 0x200;
            if k == 1 {
                self.memory.look_mut().character_colors_6_indoors = 10;
                self.palette_load_sprite_environment();
            } else {
                self.palette_load_sprite_environment_dungeon();
            }
            at::count(&mut self.memory.display_mut().colors_changed);
        }
        let mut tilebytes = 0x44;
        let mut bank_offset = 0;
        self.memory.look_mut().half_slot = self.memory.look().half_slot.wrapping_add(1);
        if self.memory.look().half_slot & 1 != 0 {
            self.memory.look_mut().half_slot = 0;
            if k != 18 {
                bank_offset = 0x300;
                tilebytes = 0x46;
                if k == 2 {
                    self.memory.hero_mut().casts_spell = 0;
                }
            }
        }
        at::put_low(tilebytes, &mut self.memory.display_mut().picture_target);
        self.memory.display_mut().pending_picture_job = 11;
        k = usize::from(GRAPHICS_HALF_SLOT_PACKS[k - 1]);
        if k == 1 {
            k = usize::from(self.memory.look().more_characters);
        }
        let source = &self.assets.sprite(k)[bank_offset..bank_offset + 0x300];
        do_3_to_4_high_16(
            &mut self.memory.picture_store_mut().prepared.0[0x1000..0x1400],
            source,
            32,
        );
    }

    pub fn prep_trans_aux_gfx(&mut self) {
        self.memory
            .picture_store_mut()
            .prepare_pack(0, 0, 0x40, true);
        if self.memory.look().more_tiles >= 32 {
            self.memory
                .picture_store_mut()
                .prepare_pack(0x800, 1, 0x80, true);
            self.memory
                .picture_store_mut()
                .prepare_pack(0x1800, 3, 0x40, false);
        } else {
            self.memory
                .picture_store_mut()
                .prepare_pack(0x800, 1, 0xc0, false);
        }
    }

    pub fn load_new_sprite_gfx_set(&mut self) {
        self.memory
            .picture_store_mut()
            .prepare_pack(0, 4, 0xc0, false);
        let pack = self.memory.look().character_packs[3];
        self.memory.picture_store_mut().prepare_pack(
            0x1800,
            7,
            0x40,
            matches!(pack, 0x52 | 0x53 | 0x5a | 0x5b),
        );
    }

    pub fn graphics_incremental_canvas_upload(&mut self) {
        let counter = self.memory.look().load_step;
        if counter == 16 {
            return;
        }
        self.memory.display_mut().pending_map_target = 0x50 + counter;
        self.memory.display_mut().map_source = u16::from(counter) << 9;
        self.memory.look_mut().load_step = counter + 1;
    }

    pub fn reset_star_tile_graphics(&mut self) {
        self.memory.room_mut().floor_is_swapped = 0;
        self.dungeon_restore_star_tile_chr();
    }

    pub fn dungeon_restore_star_tile_chr(&mut self) {
        let (first, second) = if self.memory.room().floor_is_swapped != 0 {
            (32, 0)
        } else {
            (0, 32)
        };
        let start = 0x2dc0 + first;
        self.memory
            .picture_store_mut()
            .prepare_moving(0, start..start + 32);
        let start = 0x2dc0 + second;
        self.memory
            .picture_store_mut()
            .prepare_moving(0x20, start..start + 32);
        self.memory.display_mut().pending_picture_job = 0x18;
    }

    pub fn dungeon_update_peg_gfx_buffer(&mut self, first: usize, second: usize) {
        let start = 0x2340 + first;
        self.memory
            .picture_store_mut()
            .prepare_moving(0, start..start + 128);
        let start = 0x2340 + second;
        self.memory
            .picture_store_mut()
            .prepare_moving(0x80, start..start + 128);
        self.memory.display_mut().pending_picture_job = 23;
    }

    pub fn recover_peg_gfx_from_mapping(&mut self) {
        if self.memory.room().barriers.to_le_bytes()[0] != 0 {
            self.dungeon_update_peg_gfx_buffer(0x180, 0);
        } else {
            self.dungeon_update_peg_gfx_buffer(0, 0x180);
        }
    }

    pub fn update_pegs_step_1(&mut self) {
        if self.memory.room().barriers.to_le_bytes()[0] != 0 {
            self.dungeon_update_peg_gfx_buffer(0x80, 0x100);
        } else {
            self.dungeon_update_peg_gfx_buffer(0x100, 0x80);
        }
    }

    pub fn update_pegs_step_2(&mut self) {
        if self.memory.room().barriers.to_le_bytes()[0] != 0 {
            self.dungeon_update_peg_gfx_buffer(0x100, 0x80);
        } else {
            self.dungeon_update_peg_gfx_buffer(0x80, 0x100);
        }
    }
}
