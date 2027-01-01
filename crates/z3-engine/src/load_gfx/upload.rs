//! Hook-free graphics uploads with disjoint memory, canvas, and asset borrows.

use super::*;
use crate::game_state::GameState;
use crate::picture_store::PACK;

/// Uploads never borrow the gameplay callback owner.
pub struct GraphicsUpload<'a, A: GfxAssets> {
    pub memory: &'a mut GameState,
    pub canvas: &'a mut [u16],
    pub assets: &'a A,
}

impl<A: GfxAssets> GraphicsUpload<'_, A> {
    pub fn erase_tile_maps(&mut self, high: u16, low: u16) {
        self.canvas[..0x2000].fill(low);
        self.canvas[0x6000..0x6800].fill(high);
    }

    pub fn erase_tile_maps_normal(&mut self) {
        self.erase_tile_maps(0x7f, 0x1ec);
    }

    pub fn erase_tile_maps_dungeonmap(&mut self) {
        self.erase_tile_maps(0x7f, 0x300);
    }

    fn convert_to_canvas(&mut self, canvas_offset: usize, source: &[u8], high: bool) {
        convert_words(
            &mut self.canvas[canvas_offset..canvas_offset + 0x400],
            source,
            64,
            high,
        );
        if high {
            // C's `Do3To4High` uses this memory range as an eight-word
            // temporary, so the final converted tile remains observable.
            let scratch = high_plane_scratch(source);
            self.memory.sequence_mut().overwrite(&scratch);
        }
    }

    /// Where a pack is unpacked to: with the packs in use if it is `kept`.
    fn unpacked(&mut self, kept: Option<usize>) -> &mut [u8] {
        let artwork = self.memory.picture_store_mut();
        match kept {
            Some(index) => &mut artwork.packs.0[index * PACK..],
            None => &mut artwork.unpacked.0,
        }
    }

    fn convert_unpacked_to_canvas(
        &mut self,
        canvas_offset: usize,
        kept: Option<usize>,
        high: bool,
    ) {
        let artwork = self.memory.picture_store();
        let input = match kept {
            Some(index) => &artwork.packs.0[index * PACK..][..PACK],
            None => &artwork.unpacked.0[..PACK],
        };
        convert_words(
            &mut self.canvas[canvas_offset..canvas_offset + 0x400],
            input,
            64,
            high,
        );
        if high {
            let scratch = high_plane_scratch(input);
            self.memory.sequence_mut().overwrite(&scratch);
        }
    }

    pub fn load_sprite_graphics(&mut self, canvas_offset: usize, pack: usize, kept: Option<usize>) {
        let assets = self.assets;
        decode_sprite(self.unpacked(kept), assets, pack);
        self.convert_unpacked_to_canvas(
            canvas_offset,
            kept,
            matches!(pack, 0x52 | 0x53 | 0x5a | 0x5b | 0x5c | 0x5e | 0x5f),
        );
    }

    pub fn load_background_graphics(
        &mut self,
        canvas_offset: usize,
        pack: usize,
        slot: usize,
        kept: Option<usize>,
    ) {
        let assets = self.assets;
        decompress(self.unpacked(kept), assets.background(pack));
        let high = if self.memory.look().main_tiles >= 0x20 {
            matches!(slot, 7 | 2 | 3 | 4)
        } else {
            slot >= 4
        };
        self.convert_unpacked_to_canvas(canvas_offset, kept, high);
    }

    pub fn load_common_sprites(&mut self) {
        let misc = usize::from(self.memory.look().more_characters);
        let assets = self.assets;
        self.convert_to_canvas(0x4400, assets.sprite(misc), true);
        if self.memory.scene().module != 1 {
            for (canvas, pack) in [(0x4800, 6), (0x4c00, 7)] {
                self.convert_to_canvas(canvas, assets.sprite(pack), false);
            }
        } else {
            self.load_sprite_graphics(0x4800, 94, None);
            self.load_sprite_graphics(0x4c00, 95, None);
        }
    }

    pub fn initialize_tilesets(&mut self) {
        self.load_common_sprites();
        let sprites = SPRITE_TILESETS[usize::from(self.memory.look().characters)];
        for (i, selected) in sprites.into_iter().enumerate() {
            if selected != 0 {
                self.memory.look_mut().character_packs[i] = selected;
            }
            let pack = usize::from(self.memory.look().character_packs[i]);
            self.load_sprite_graphics(0x5000 + i * 0x400, pack, Some(4 + i));
        }
        let main = MAIN_TILESETS[usize::from(self.memory.look().main_tiles)];
        let aux = AUX_TILESETS[usize::from(self.memory.look().more_tiles)];
        for i in 0..4 {
            self.memory.look_mut().tile_packs[i] = if aux[i] != 0 { aux[i] } else { main[i + 3] };
        }
        for (canvas, pack, slot, kept) in [
            (0x2000, main[0], 7, None),
            (0x2400, main[1], 6, None),
            (0x2800, main[2], 5, None),
            (0x2c00, self.memory.look().tile_packs[0], 4, Some(0)),
            (0x3000, self.memory.look().tile_packs[1], 3, Some(1)),
            (0x3400, self.memory.look().tile_packs[2], 2, Some(2)),
            (0x3800, self.memory.look().tile_packs[3], 1, Some(3)),
            (0x3c00, main[7], 0, None),
        ] {
            self.load_background_graphics(canvas, usize::from(pack), slot, kept);
        }
    }

    pub fn load_default_graphics(&mut self) {
        let assets = self.assets;
        let source = assets.sprite(0);
        self.convert_to_canvas(0x4000, source, true);
        // The C converter uses g_ram[0xbf..0xcf] as eight 16-bit scratch words
        // array. It processes each tile's first 16 bytes in reverse-index
        // order and leaves the final tile's plane OR masks observable in
        // memory, so canonical state parity must preserve that residue.
        leave_default_graphics_scratch(self.memory, source);
        decomp_and_upload_2bpp(self.memory, self.canvas, self.assets, 0x7000, 0x6a);
        decomp_and_upload_2bpp(self.memory, self.canvas, self.assets, 0x7400, 0x6b);
        decomp_and_upload_2bpp(self.memory, self.canvas, self.assets, 0x7800, 0x69);
    }

    pub fn attract_load_bg3_gfx(&mut self) {
        decomp_and_upload_2bpp(self.memory, self.canvas, self.assets, 0x7800, 0x67);
    }

    pub fn transfer_font_to_canvas(&mut self) {
        let font = self.assets.dialogue_font();
        for (i, pair) in font[..0x1000].as_chunks::<2>().0.iter().enumerate() {
            self.canvas[0x7000 + i] = u16::from_le_bytes([pair[0], pair[1]]);
        }
    }

    pub fn load_file_select_graphics(&mut self) {
        for (canvas, pack) in [(0x5000, 0x5e), (0x5400, 0x5f)] {
            self.load_sprite_graphics(canvas, pack, None);
        }
        self.transfer_font_to_canvas();

        let assets = self.assets;
        decode_sprite(self.unpacked(None), assets, 0x6b);
        for index in 0..0x300 {
            self.canvas[0x7800 + index] = self.memory.picture_store().unpacked_word(index * 2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::z3_mapping::OriginalImage;

    struct RawAssets(Vec<u8>);
    impl GfxAssets for RawAssets {
        fn sprite(&self, _: usize) -> &[u8] {
            &self.0
        }
        fn background(&self, _: usize) -> &[u8] {
            unreachable!()
        }
        fn raw(&self, _: usize) -> &[u8] {
            unreachable!()
        }
        fn dialogue_font(&self) -> &[u8] {
            unreachable!()
        }
    }

    #[test]
    fn uploads_preserve_exact_planes_and_only_the_observable_high_scratch() {
        let assets = RawAssets(
            (0..0x600)
                .map(|index| (index * 37 + index / 17) as u8)
                .collect(),
        );
        for (pack, high) in [(12, false), (0x52, true)] {
            for (source, kept) in [(0x7800, Some(4)), (0x14000, None)] {
                let mut memory = GameState::filled(0xa5);
                let mut expected_memory = memory.to_image();
                expected_memory[source..source + 0x600].copy_from_slice(&assets.0);
                if high {
                    for row in 0..8 {
                        expected_memory[0xbf + (7 - row) * 2] =
                            assets.0[63 * 24 + row * 2] | assets.0[63 * 24 + row * 2 + 1];
                        expected_memory[0xc0 + (7 - row) * 2] = 0;
                    }
                }
                let mut canvas = vec![0xbeef; crate::screen::PICTURE_WORDS];
                GraphicsUpload {
                    memory: &mut memory,
                    canvas: &mut canvas,
                    assets: &assets,
                }
                .load_sprite_graphics(0x4400, pack, kept);
                let mut expected_planes = [0; 0x800];
                convert_3_to_4(&mut expected_planes, &assets.0, 64, high);
                let expected_words = expected_planes
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|bytes| u16::from_le_bytes([bytes[0], bytes[1]]))
                    .collect::<Vec<_>>();
                assert_eq!(&canvas[0x4400..0x4800], expected_words.as_slice());
                assert!(
                    canvas[..0x4400]
                        .iter()
                        .chain(&canvas[0x4800..])
                        .all(|&word| word == 0xbeef)
                );
                assert_eq!(memory.to_image(), expected_memory);
            }
        }
    }
}
