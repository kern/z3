use crate::mapping::OriginalImage;
use z3_engine::drawing::load_gfx::*;
use z3_engine::game_state::GameState;

#[test]
fn default_graphics_preserves_the_c_final_tile_scratch_residue() {
    let mut source = [0u8; 64 * 24];
    for (index, byte) in source[63 * 24..63 * 24 + 16].iter_mut().enumerate() {
        *byte = index as u8;
    }
    let mut memory = GameState::filled(0xa5);
    leave_default_graphics_scratch(&mut memory, &source);
    assert_eq!(
        &memory.legacy_bytes(0xbf..0xcf)[..],
        &[
            0x0f, 0, 0x0d, 0, 0x0b, 0, 0x09, 0, 0x07, 0, 0x05, 0, 0x03, 0, 0x01, 0
        ]
    );
}

#[test]
fn tileset_selection_preserves_zero_as_inherit_semantics() {
    let mut memory = GameState::default();
    let mut canvas = vec![0u16; 0x8000];
    let assets = FixtureAssets;
    let mut hooks = NoHooks;
    memory.legacy_write(0xaa1, 0);
    memory.legacy_write(0xaa2, 0);
    memory.legacy_write(0xaa3, 1);
    let mut gfx = LoadGfx {
        memory: &mut memory,
        canvas: &mut canvas,
        assets: &assets,
        hooks: &mut hooks,
    };
    gfx.animate_mirror_warp_decompress_new_tile_sets();
    assert_eq!(
        &gfx.memory.legacy_bytes(0xc2f8..0xc2fc)[..],
        &[6, 14, 31, 24]
    );
    assert_eq!(
        &gfx.memory.legacy_bytes(0xc2fc..0xc300)[..],
        &[70, 73, 12, 29]
    );
}

#[test]
fn star_and_peg_uploads_preserve_messaging_buffer_layout() {
    let mut memory = GameState::default();
    let mut canvas = vec![0u16; 0x8000];
    let assets = FixtureAssets;
    let mut hooks = NoHooks;
    for i in 0..0x300 {
        memory.legacy_write(0xb340 + i, i as u8);
    }
    for i in 0..64 {
        memory.legacy_write(0xbdc0 + i, (0x80 + i) as u8);
    }
    let mut gfx = LoadGfx {
        memory: &mut memory,
        canvas: &mut canvas,
        assets: &assets,
        hooks: &mut hooks,
    };
    gfx.reset_star_tile_graphics();
    assert_eq!(
        &gfx.memory.legacy_bytes(0x10000..0x10020)[..],
        &gfx.memory.legacy_bytes(0xbdc0..0xbde0)[..]
    );
    assert_eq!(
        &gfx.memory.legacy_bytes(0x10020..0x10040)[..],
        &gfx.memory.legacy_bytes(0xbde0..0xbe00)[..]
    );
    assert_eq!(gfx.memory.display().pending_picture_job, 0x18);
    gfx.dungeon_update_peg_gfx_buffer(0x80, 0x100);
    assert_eq!(
        &gfx.memory.legacy_bytes(0x10000..0x10080)[..],
        &gfx.memory.legacy_bytes(0xb3c0..0xb440)[..]
    );
    assert_eq!(
        &gfx.memory.legacy_bytes(0x10080..0x10100)[..],
        &gfx.memory.legacy_bytes(0xb440..0xb4c0)[..]
    );
    assert_eq!(gfx.memory.display().pending_picture_job, 23);
}

#[test]
fn asset_palette_loaders_honor_c_inclusive_counts_and_aux_offset() {
    let mut memory = GameState::filled(0xff);
    let mut canvas = vec![0u16; 0x8000];
    let assets = ZeroPaletteAssets;
    let mut hooks = NoHooks;
    memory.copy_legacy_in(0xaa8, &0x20u16.to_le_bytes());
    memory.legacy_write(0xab3, 0);
    let mut gfx = LoadGfx {
        memory: &mut memory,
        canvas: &mut canvas,
        assets: &assets,
        hooks: &mut hooks,
    };
    gfx.palette_load_owbg_main();
    for row in 0..5 {
        let first = 0x31 + row * 0x10;
        assert_eq!(gfx.memory.colors().goal[first..first + 7], [0; 7]);
        assert_eq!(gfx.memory.colors().goal[first + 7], 0xffff);
    }
    assert_eq!(gfx.memory.colors().shown[0x31], 0xffff);
}

struct FixtureAssets;

impl GfxAssets for FixtureAssets {
    fn sprite(&self, _: usize) -> &[u8] {
        &[]
    }
    fn background(&self, _: usize) -> &[u8] {
        &[]
    }
    fn raw(&self, _: usize) -> &[u8] {
        &[]
    }
    fn dialogue_font(&self) -> &[u8] {
        &[]
    }
}

struct NoHooks;

impl LoadGfxHooks for NoHooks {}

static ZERO_ASSET: [u8; 4096] = [0; 4096];

struct ZeroPaletteAssets;

impl GfxAssets for ZeroPaletteAssets {
    fn sprite(&self, _: usize) -> &[u8] {
        &[]
    }
    fn background(&self, _: usize) -> &[u8] {
        &[]
    }
    fn raw(&self, _: usize) -> &[u8] {
        &ZERO_ASSET
    }
    fn dialogue_font(&self) -> &[u8] {
        &[]
    }
}
