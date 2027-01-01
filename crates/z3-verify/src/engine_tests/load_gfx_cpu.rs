use crate::mapping::{OriginalImage, OriginalPlace};
use z3_engine::drawing::load_gfx::*;
use z3_engine::fields::{self as at};
use z3_engine::game_state::GameState;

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
    canvas: Box<[u16; z3_engine::drawing::screen::PICTURE_WORDS]>,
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
            canvas: Box::new([0xface; z3_engine::drawing::screen::PICTURE_WORDS]),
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
