//! Hook-free graphics uploads with disjoint memory, canvas, and asset borrows.

use super::*;
use crate::fields::{self as at, Field};
use crate::game_state::GameState;

/// Uploads never borrow the gameplay callback owner.
pub struct GraphicsUpload<'a, A: GfxAssets> {
    pub memory: &'a mut GameState,
    pub canvas: &'a mut [u16],
    pub assets: &'a A,
}

impl<A: GfxAssets> GraphicsUpload<'_, A> {
    fn decomp_spr_to_memory(&mut self, offset: Field, gfx: usize) -> usize {
        decode_sprite(self.memory.bytes_from_mut(offset), self.assets, gfx)
    }

    fn decomp_bg_to_memory(&mut self, offset: Field, gfx: usize) -> usize {
        decompress(
            self.memory.bytes_from_mut(offset),
            self.assets.background(gfx),
        )
    }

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
            self.memory
                .bytes_at_mut(at::DUNG_LINE_PTRS_ROW0, 16)
                .copy_from_slice(&high_plane_scratch(source));
        }
    }

    fn convert_buffer_to_canvas(&mut self, canvas_offset: usize, source: Field, high: bool) {
        // These are separate memory owners, so neither conversion input nor
        // output needs an intermediate buffer. Release the immutable memory
        // source before committing the final low-memory scratch result.
        let input = self.memory.bytes_at(source, 0x600);
        convert_words(
            &mut self.canvas[canvas_offset..canvas_offset + 0x400],
            input,
            64,
            high,
        );
        if high {
            let scratch = high_plane_scratch(input);
            self.memory
                .bytes_at_mut(at::DUNG_LINE_PTRS_ROW0, 16)
                .copy_from_slice(&scratch);
        }
    }

    pub fn load_sprite_graphics(&mut self, canvas_offset: usize, pack: usize, temp: Field) {
        self.decomp_spr_to_memory(temp, pack);
        self.convert_buffer_to_canvas(
            canvas_offset,
            temp,
            matches!(pack, 0x52 | 0x53 | 0x5a | 0x5b | 0x5c | 0x5e | 0x5f),
        );
    }

    pub fn load_background_graphics(
        &mut self,
        canvas_offset: usize,
        pack: usize,
        slot: usize,
        temp: Field,
    ) {
        self.decomp_bg_to_memory(temp, pack);
        let high = if self.memory.get_u8(at::MAIN_TILE_THEME_INDEX) >= 0x20 {
            matches!(slot, 7 | 2 | 3 | 4)
        } else {
            slot >= 4
        };
        self.convert_buffer_to_canvas(canvas_offset, temp, high);
    }

    pub fn load_common_sprites(&mut self) {
        let misc = usize::from(self.memory.get_u8(at::MISC_SPRITES_GRAPHICS_INDEX));
        let assets = self.assets;
        self.convert_to_canvas(0x4400, assets.sprite(misc), true);
        if self.memory.get_u8(at::MAIN_MODULE_INDEX) != 1 {
            for (canvas, pack) in [(0x4800, 6), (0x4c00, 7)] {
                self.convert_to_canvas(canvas, assets.sprite(pack), false);
            }
        } else {
            self.load_sprite_graphics(0x4800, 94, at::UNPACKED_PICTURES);
            self.load_sprite_graphics(0x4c00, 95, at::UNPACKED_PICTURES);
        }
    }

    pub fn initialize_tilesets(&mut self) {
        self.load_common_sprites();
        let sprites = SPRITE_TILESETS[usize::from(self.memory.get_u8(at::SPRITE_GRAPHICS_INDEX))];
        for (i, selected) in sprites.into_iter().enumerate() {
            if selected != 0 {
                self.memory.set_u8(at::SPRITE_GFX_SUBSET_0 + i, selected);
            }
            let pack = usize::from(self.memory.get_u8(at::SPRITE_GFX_SUBSET_0 + i));
            self.load_sprite_graphics(
                0x5000 + i * 0x400,
                pack,
                at::BACKGROUND_PICTURES + 0x1800 + i * 0x600,
            );
        }
        let main = MAIN_TILESETS[usize::from(self.memory.get_u8(at::MAIN_TILE_THEME_INDEX))];
        let aux = AUX_TILESETS[usize::from(self.memory.get_u8(at::AUX_TILE_THEME_INDEX))];
        for i in 0..4 {
            self.memory.set_u8(
                at::AUX_BG_SUBSET_0 + i,
                if aux[i] != 0 { aux[i] } else { main[i + 3] },
            );
        }
        for (canvas, pack, slot, temp) in [
            (0x2000, main[0], 7, at::UNPACKED_PICTURES),
            (0x2400, main[1], 6, at::UNPACKED_PICTURES),
            (0x2800, main[2], 5, at::UNPACKED_PICTURES),
            (
                0x2c00,
                self.memory.get_u8(at::AUX_BG_SUBSET_0),
                4,
                at::BACKGROUND_PICTURES,
            ),
            (
                0x3000,
                self.memory.get_u8(at::AUX_BG_SUBSET_1),
                3,
                at::BACKGROUND_PICTURES + 0x600,
            ),
            (
                0x3400,
                self.memory.get_u8(at::AUX_BG_SUBSET_2),
                2,
                at::BACKGROUND_PICTURES + 0xc00,
            ),
            (
                0x3800,
                self.memory.get_u8(at::AUX_BG_SUBSET_3),
                1,
                at::BACKGROUND_PICTURES + 0x1200,
            ),
            (0x3c00, main[7], 0, at::UNPACKED_PICTURES),
        ] {
            self.load_background_graphics(canvas, usize::from(pack), slot, temp);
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
        self.decomp_spr_to_memory(at::UNPACKED_PICTURES, 0x5e);
        self.convert_buffer_to_canvas(0x5000, at::UNPACKED_PICTURES, true);

        self.decomp_spr_to_memory(at::UNPACKED_PICTURES, 0x5f);
        self.convert_buffer_to_canvas(0x5400, at::UNPACKED_PICTURES, true);

        self.transfer_font_to_canvas();

        self.decomp_spr_to_memory(at::UNPACKED_PICTURES, 0x6b);
        for index in 0..0x300 {
            self.canvas[0x7800 + index] = self.memory.get_u16(at::UNPACKED_PICTURES + index * 2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::z3_mapping::{OriginalImage, OriginalPlace};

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
            for source in [0xbf, 0x7800, 0x14000] {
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
                .load_sprite_graphics(0x4400, pack, at::Field::original(source));
                let mut expected_planes = [0; 0x800];
                convert_3_to_4(&mut expected_planes, &assets.0, 64, high, true);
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
