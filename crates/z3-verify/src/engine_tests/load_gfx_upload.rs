use crate::mapping::OriginalImage;
use z3_engine::drawing::load_gfx::*;
use z3_engine::game_state::GameState;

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
            let mut canvas = vec![0xbeef; z3_engine::drawing::screen::PICTURE_WORDS];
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
