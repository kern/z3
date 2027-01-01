use crate::game::Game;
use crate::story_state::StoryAccess;
use z3_verify::mapping::OriginalAccess;

const ANCILLA_TYPE: usize = 0xc4a;
const AUX_TILE_THEME_INDEX: usize = 0xaa2;
const BGMODE: usize = 0x94;
const BYTE_010F: usize = 0x10f;
const BYTE_069C: usize = 0x69c;
const BYTE_0AA0: usize = 0xaa0;
const CAMERA_SCROLL_HIGH: usize = 0x61a;
const CURRENT_AREA_OF_PLAYER: usize = 0x700;
const DUNGEON_ROOM: usize = 0xa0;
const EXIT_CACHE: usize = 0xc140;
const FLAG_OVERWORLD_AREA_DID_CHANGE: usize = 0xabf;
const FLAG_UPDATE_HUD: usize = 0x16;
const FOLLOWER_INDICATOR: usize = 0xf3cc;
const BRIGHTNESS: usize = 0x13;
const LEFT_RIGHT_SCROLL_TARGET_END: usize = 0x616;
const LINK_ACTUAL_VELOCITY_Z: usize = 0x29;
const LINK_DIRECTION: usize = 0x67;
const LINK_DIRECTION_MASK_A: usize = 0x42;
const LINK_IS_BUNNY: usize = 0x56;
const LINK_IS_BUNNY_MIRROR: usize = 0x2e0;
const LINK_ITEM_MOON_PEARL: usize = 0xf357;
const LINK_NUM_KEYS: usize = 0xf36f;
const LINK_PLAYER_STATE: usize = 0x5d;
const LINK_QUADRANT_X: usize = 0xa9;
const LINK_QUADRANT_Y: usize = 0xaa;
const LINK_X: usize = 0x22;
const LINK_X_VELOCITY: usize = 0x31;
const LINK_Y: usize = 0x20;
const LINK_Z: usize = 0x24;
const MAIN_MODULE: usize = 0x10;
const MAIN_TILE_THEME_INDEX: usize = 0xaa1;
const MAP16_LOAD_DST_OFFSET: usize = 0x86;
const MAP16_LOAD_SRC_OFFSET: usize = 0x84;
const MAP16_LOAD_VAR2: usize = 0x88;
const MISC_SPRITE_GRAPHICS_INDEX: usize = 0xaa4;
const MOSAIC: usize = 0x95;
const MOSAIC_LEVEL: usize = 0xc011;
const MOVE_OVERLAY_COUNTER: usize = 0x494;
const OVERWORLD_AREA_INDEX: usize = 0x40a;
const OVERWORLD_AREA_IS_BIG: usize = 0x712;
const OVERWORLD_AREA_IS_BIG_BACKUP: usize = 0x714;
const OVERWORLD_MUSIC: usize = 0x15b00;
const OVERWORLD_OFFSET_BASE_Y_ADDR: usize = 0x708;
const OVERWORLD_OFFSET_MASK_X: usize = 0x70e;
const OVERWORLD_OFFSET_MASK_Y: usize = 0x70a;
const OVERWORLD_RIGHT_BOTTOM_BOUND: usize = 0x716;
const OVERWORLD_SCREEN_TRANSITION: usize = 0x418;
const OVERWORLD_SPRITE_GFX: usize = 0xfcc0;
const OVERWORLD_SPRITE_PALETTES: usize = 0xfd40;
const OVERWORLD_TRANS_DIR2: usize = 0x416;
const OVERWORLD_TRANS_DIR: usize = 0x410;
const OVERWORLD_UNK1: usize = 0x624;
const OW_SCROLL_VARS0: usize = 0x600;
const PLAYER_CEL_X_OFFSET: usize = 0x45;
const QUEUED_MUSIC_CONTROL: usize = 0x132;
const SPRITE_GRAPHICS_INDEX: usize = 0xaa3;
const TILEMAP_LOCATION_CALC_MASK: usize = 0xec;
const VISIBLE_LAYERS: usize = 0x1c;
const TRANSITION_COUNTER: usize = 0x126;
const UP_DOWN_SCROLL_TARGET: usize = 0x610;
const WHICH_ENTRANCE: usize = 0x10e;

use z3_engine::overworld::*;

const AUX_PALETTE_BUFFER: usize = 0xc300;
const FRONT_SCROLL_X: usize = 0xe0;
const FRONT_SCROLL_Y: usize = 0xe6;
const BACK_SCROLL_X: usize = 0xe2;
const BACK_SCROLL_Y: usize = 0xe8;
const BIG_ROCK_STARTING_ADDRESS: usize = 0x698;
const BLEND_MODE: usize = 0x9a;
const DOOR_OPEN_CLOSED_COUNTER: usize = 0x692;
const DUNG_BG2: usize = 0x2000;
const FLAG_UPDATE_PALETTE: usize = 0x15;
const FRAME_COUNTER: usize = 0x1a;
const MAIN_PALETTE_BUFFER: usize = 0xc500;
const OVERWORLD_SCREEN_INDEX: usize = 0x8a;
const PALETTE_FILTER_COUNTDOWN: usize = 0xc007;
const AREA_PUZZLE_PROGRESS: usize = 0x4c8;
const SAVE_OW_EVENT_INFO: usize = 0xf280;
const SOUND_EFFECT_1: usize = 0x12e;
const SOUND_EFFECT_2: usize = 0x12f;
const SUBMODULE: usize = 0x11;
const SUBSUBMODULE: usize = 0xb0;

struct Assets {
    areas: [u16; 129],
    positions: [u16; 129],
    entrance_ids: [u8; 129],
    signs: [u16; 2],
    backgrounds: [u8; 2],
    graphics: [u8; 256],
    palettes: [u8; 256],
    sprite_offsets: Vec<u16>,
    sprites: Vec<u8>,
    map16: Vec<u16>,
    attributes: Vec<u8>,
    enemy_damage: Vec<u8>,
    music_sets: Vec<u8>,
    music_sets2: Vec<u8>,
    fall_areas: [u16; 19],
    fall_positions: [u16; 19],
    fall_entrances: [u8; 19],
    whirlpools: Vec<u16>,
    map32: [Vec<u8>; 4],
    hibytes: Vec<Vec<u8>>,
    lobytes: Vec<Vec<u8>>,
    map_is_small: [u8; 256],
    secrets: Vec<u8>,
    secret_offsets: [u16; 128],
    aux_themes: [u8; 256],
    special_top: [u16; 128],
    special_bottom: [u16; 128],
    special_left: [u16; 128],
    special_right: [u16; 128],
    special_targets: [[i16; 128]; 4],
    special_left_edge: [u16; 64],
    special_direction: [u8; 128],
    special_sprite_gfx: [u8; 128],
    special_aux_gfx: [u8; 128],
    special_bg_palette: [u8; 128],
    special_sprite_palette: [u8; 128],
}

impl OverworldAssets for Assets {
    fn entrance_areas(&self) -> &[u16] {
        &self.areas
    }
    fn entrance_positions(&self) -> &[u16] {
        &self.positions
    }
    fn entrance_ids(&self) -> &[u8] {
        &self.entrance_ids
    }
    fn sign_text(&self) -> &[u16] {
        &self.signs
    }
    fn background_palettes(&self) -> &[u8] {
        &self.backgrounds
    }
    fn sprite_graphics(&self) -> &[u8] {
        &self.graphics
    }
    fn sprite_palettes(&self) -> &[u8] {
        &self.palettes
    }
    fn sprite_offsets(&self) -> &[u16] {
        &self.sprite_offsets
    }
    fn sprites(&self) -> &[u8] {
        &self.sprites
    }
    fn map16_to_map8(&self) -> &[u16] {
        &self.map16
    }
    fn map8_tile_attributes(&self) -> &[u8] {
        &self.attributes
    }
    fn enemy_damage_data(&self) -> &[u8] {
        &self.enemy_damage
    }
    fn overworld_music_sets(&self) -> &[u8] {
        &self.music_sets
    }
    fn overworld_music_sets2(&self) -> &[u8] {
        &self.music_sets2
    }
    fn fall_hole_areas(&self) -> &[u16] {
        &self.fall_areas
    }
    fn fall_hole_positions(&self) -> &[u16] {
        &self.fall_positions
    }
    fn fall_hole_entrances(&self) -> &[u8] {
        &self.fall_entrances
    }
    fn whirlpool_areas(&self) -> &[u16] {
        &self.whirlpools
    }
    fn map32_to_map16(&self) -> [&[u8]; 4] {
        [
            &self.map32[0],
            &self.map32[1],
            &self.map32[2],
            &self.map32[3],
        ]
    }
    fn overworld_hibytes(&self, screen: usize) -> &[u8] {
        &self.hibytes[screen]
    }
    fn overworld_lobytes(&self, screen: usize) -> &[u8] {
        &self.lobytes[screen]
    }
    fn overworld_map_is_small(&self) -> &[u8] {
        &self.map_is_small
    }
    fn overworld_secrets(&self) -> &[u8] {
        &self.secrets
    }
    fn overworld_secret_offsets(&self) -> &[u16] {
        &self.secret_offsets
    }
    fn overworld_aux_tile_themes(&self) -> &[u8] {
        &self.aux_themes
    }
    fn special_exit_top(&self) -> &[u16] {
        &self.special_top
    }
    fn special_exit_bottom(&self) -> &[u16] {
        &self.special_bottom
    }
    fn special_exit_left(&self) -> &[u16] {
        &self.special_left
    }
    fn special_exit_right(&self) -> &[u16] {
        &self.special_right
    }
    fn special_exit_up_target(&self) -> &[i16] {
        &self.special_targets[0]
    }
    fn special_exit_down_target(&self) -> &[i16] {
        &self.special_targets[1]
    }
    fn special_exit_left_target(&self) -> &[i16] {
        &self.special_targets[2]
    }
    fn special_exit_right_target(&self) -> &[i16] {
        &self.special_targets[3]
    }
    fn special_exit_left_edge(&self) -> &[u16] {
        &self.special_left_edge
    }
    fn special_exit_direction(&self) -> &[u8] {
        &self.special_direction
    }
    fn special_exit_sprite_gfx(&self) -> &[u8] {
        &self.special_sprite_gfx
    }
    fn special_exit_aux_gfx(&self) -> &[u8] {
        &self.special_aux_gfx
    }
    fn special_exit_bg_palette(&self) -> &[u8] {
        &self.special_bg_palette
    }
    fn special_exit_sprite_palette(&self) -> &[u8] {
        &self.special_sprite_palette
    }
}

#[derive(Default)]
struct RecordingPreHooks {
    calls: Vec<&'static str>,
    animated_tiles: u8,
    palette: (u8, u8),
}

impl PreOverworldHooks for RecordingPreHooks {
    fn load_from_dungeon(&mut self, _: &mut Game<'_>) {
        self.calls.push("dungeon");
    }
    fn load_from_special_overworld(&mut self, _: &mut Game<'_>) {
        self.calls.push("special");
    }
    fn hud_refill_logic(&mut self, _: &mut Game<'_>) {
        self.calls.push("hud");
    }
    fn decompress_animated_tiles(&mut self, _: &mut Game<'_>, tiles: u8) {
        self.animated_tiles = tiles;
        self.calls.push("decompress");
    }
    fn initialize_tilesets(&mut self, _: &mut Game<'_>) {
        self.calls.push("tilesets");
    }
    fn load_screen_palette_set(&mut self, _: &mut Game<'_>) {
        self.calls.push("palette_set");
    }
    fn load_palettes(&mut self, _: &mut Game<'_>, background: u8, sprites: u8) {
        self.palette = (background, sprites);
        self.calls.push("palettes");
    }
    fn set_overworld_background_color(&mut self, _: &mut Game<'_>) {
        self.calls.push("background");
    }
    fn load_palettes_inner(&mut self, _: &mut Game<'_>) {
        self.calls.push("palettes_inner");
    }
    fn copy_special_palettes_to_cache(&mut self, _: &mut Game<'_>) {
        self.calls.push("palette_cache");
    }
    fn initialize_follower(&mut self, _: &mut Game<'_>) {
        self.calls.push("follower");
    }
    fn decode_animated_sprite_tile(&mut self, _: &mut Game<'_>, tile: u8) {
        assert_eq!(tile, 0x1e);
        self.calls.push("decode");
    }
    fn reload_overworld_sprites(&mut self, _: &mut Game<'_>) {
        self.calls.push("sprites");
    }
    fn initialize_mirror_portal(&mut self, _: &mut Game<'_>) {
        self.calls.push("mirror");
    }
    fn reset_torch_background_and_player(&mut self, _: &mut Game<'_>) {
        self.calls.push("torch");
    }
    fn load_bunny_palettes(&mut self, _: &mut Game<'_>) {
        self.calls.push("bunny");
    }
    fn load_overworld_music_if_needed(&mut self, _: &mut Game<'_>) {
        self.calls.push("music");
    }
}

#[derive(Default)]
struct RecordingTransitionHooks {
    reset: bool,
}

impl TransitionHooks for RecordingTransitionHooks {
    fn check_edge_screen_transition(&mut self, _: &mut Game<'_>) -> bool {
        false
    }
    fn reset_torch_background_and_player(&mut self, _: &mut Game<'_>) {
        self.reset = true;
    }
    fn is_playing_music_track(&mut self, _: u8) -> bool {
        false
    }
    fn load_palettes(&mut self, _: &mut Game<'_>, _: u8, _: u8) {
        panic!("mosaic path does not load palettes")
    }
    fn copy_palettes_to_cache(&mut self, _: &mut Game<'_>) {
        panic!("mosaic path does not cache palettes")
    }
}

fn assets() -> Assets {
    Assets {
        areas: [0; 129],
        positions: [0; 129],
        entrance_ids: [0; 129],
        signs: [0x1234, 0xabcd],
        backgrounds: [7, 9],
        graphics: core::array::from_fn(|i| i as u8),
        palettes: core::array::from_fn(|i| (255 - i) as u8),
        sprite_offsets: vec![0; 432],
        sprites: (0..=255).collect(),
        map16: vec![0; 16],
        attributes: vec![0; 512],
        enemy_damage: vec![0; 0x800],
        music_sets: (0..256).map(|i| i as u8).collect(),
        music_sets2: (0..96).map(|i| 255 - i as u8).collect(),
        fall_areas: [0; 19],
        fall_positions: [0; 19],
        fall_entrances: [0; 19],
        whirlpools: Vec::new(),
        map32: core::array::from_fn(|_| Vec::new()),
        hibytes: Vec::new(),
        lobytes: Vec::new(),
        map_is_small: [0; 256],
        secrets: vec![0xff, 0xff],
        secret_offsets: [0; 128],
        aux_themes: [0; 256],
        special_top: [0; 128],
        special_bottom: [0; 128],
        special_left: [0; 128],
        special_right: [0; 128],
        special_targets: [[0; 128]; 4],
        special_left_edge: [0; 64],
        special_direction: [0; 128],
        special_sprite_gfx: [0; 128],
        special_aux_gfx: [0; 128],
        special_bg_palette: [0; 128],
        special_sprite_palette: [0; 128],
    }
}

#[test]
fn tagalong_gate_and_direction_encoding_match_c() {
    let mut bytes = crate::new_memory();
    let mut game = Game::new(&mut bytes);
    for (direction, expected) in [(1, 3), (2, 2), (4, 1), (8, 0)] {
        assert_eq!(dir_to_enum(direction), expected);
    }
    game.write_u8(FOLLOWER_INDICATOR, 7);
    assert!(!can_enter_with_tagalong(&game, 58));
    assert!(can_enter_with_tagalong(&game, 59));
    game.write_u8(FOLLOWER_INDICATOR, 5);
    assert!(can_enter_with_tagalong(&game, 0));
}

#[test]
fn mosaic_and_graphics_property_helpers_preserve_wrapping_semantics() {
    let mut bytes = crate::new_memory();
    let mut game = Game::new(&mut bytes);
    game.write_u8(MOSAIC_LEVEL, 0);
    game.write_u16(PALETTE_FILTER_COUNTDOWN, 1);
    reset_mosaic_down(&mut game);
    assert_eq!(game.read_u8(MOSAIC_LEVEL), 0xf0);
    assert_eq!(game.read_u8(BGMODE), 9);
    assert_eq!(game.read_u8(MOSAIC), 0xf7);

    game.story_mut().progress = 3;
    let data = assets();
    load_sprite_graphics_properties(&mut game, &data);
    assert_eq!(
        game.read_bytes(OVERWORLD_SPRITE_GFX, 128),
        &data.graphics[128..256]
    );
    assert_eq!(
        game.read_bytes(OVERWORLD_SPRITE_PALETTES, 128),
        &data.palettes[128..256]
    );
    assert_eq!(get_sign_text(&data, 1), 0xabcd);
    assert_eq!(get_background_palette(&data, 1), 9);
}

#[test]
fn pre_overworld_load_preserves_music_goto_and_bunny_contract() {
    let data = assets();
    // The production table has 160 entries; use a dedicated asset below
    // by exercising screen zero while selecting the dark-world path via
    // the save flag.
    let mut bytes = crate::new_memory();
    let mut game = Game::new(&mut bytes);
    game.write_u8(MAIN_MODULE, 8);
    game.write_u8(OVERWORLD_SCREEN_INDEX, 0);
    game.world_state_mut().world = 1;
    game.write_u8(LINK_ITEM_MOON_PEARL, 0);
    game.write_u8(OVERWORLD_SPRITE_PALETTES, 12);
    game.write_u8(FOLLOWER_INDICATOR, 6);
    let mut hooks = RecordingPreHooks::default();
    pre_overworld_load_properties(&mut game, &data, &mut hooks);

    assert_eq!(game.read_u8(QUEUED_MUSIC_CONTROL), 4);
    assert_eq!(hooks.animated_tiles, 0x5a);
    assert_eq!(hooks.palette, (7, 12));
    assert_eq!(game.read_u8(LINK_IS_BUNNY), 1);
    assert_eq!(game.read_u8(LINK_IS_BUNNY_MIRROR), 1);
    assert_eq!(game.read_u8(LINK_PLAYER_STATE), 23);
    assert_eq!(game.read_u8(FOLLOWER_INDICATOR), 0);
    assert_eq!(game.read_u8(LINK_NUM_KEYS), 0xff);
    assert_eq!(game.read_u8(SUBMODULE), 1);
    assert_eq!(game.read_u8(FLAG_UPDATE_HUD), 1);
    assert!(hooks.calls.contains(&"dungeon"));
    assert!(hooks.calls.contains(&"palettes_inner"));
    assert!(hooks.calls.contains(&"mirror"));
    assert!(hooks.calls.contains(&"bunny"));
    assert_eq!(hooks.calls.last(), Some(&"music"));
}

#[test]
fn edge_transition_uses_exact_source_table_and_enters_mosaic_for_area_head_zero() {
    let data = assets();
    let mut bytes = crate::new_memory();
    let mut game = Game::new(&mut bytes);
    game.write_u8(OVERWORLD_SCREEN_INDEX, 1);
    game.write_u8(LINK_X_VELOCITY, 1);
    game.write_u8(LINK_DIRECTION, 1);
    game.write_u16(LINK_X, 10);
    game.write_u16(CURRENT_AREA_OF_PLAYER, 0);
    game.write_u16(OVERWORLD_RIGHT_BOTTOM_BOUND, 0);
    game.write_u16(MAP16_LOAD_SRC_OFFSET, 0xffff);
    let mut hooks = RecordingTransitionHooks::default();
    handle_transitions(&mut game, &data, &mut hooks);
    assert!(hooks.reset);
    assert_eq!(game.read_u16(MAP16_LOAD_SRC_OFFSET), 0xfe0);
    assert_eq!(game.read_u8(OVERWORLD_SCREEN_INDEX), 0);
    assert_eq!(game.read_u8(OVERWORLD_AREA_INDEX), 0);
    assert_eq!(game.read_u8(OVERWORLD_TRANS_DIR), 1);
    assert_eq!(game.read_u8(OVERWORLD_TRANS_DIR2), 1);
    assert_eq!(game.read_u8(BYTE_069C), 3);
    assert_eq!(game.read_u8(SUBMODULE), 13);
    assert_eq!(game.read_u8(MOSAIC), 0);
    assert_eq!(game.read_u8(MOSAIC_LEVEL), 0);
}

#[test]
fn mosaic_transition_preserves_terminal_decode_and_special_reload_order() {
    use core::cell::RefCell;

    let mut bytes = crate::new_memory();
    let mut game = Game::new(&mut bytes);
    game.write_u8(SUBSUBMODULE, 2);
    game.write_u8(SUBMODULE, 36);
    game.write_u16(OVERWORLD_SCREEN_INDEX, 0x40);
    let calls = RefCell::new(Vec::new());
    start_mosaic_transition(
        &mut game,
        |_| calls.borrow_mut().push("mosaic"),
        |_| false,
        |_| calls.borrow_mut().push("reset"),
        |_| calls.borrow_mut().push("palette"),
        |_, value| {
            assert_eq!(value, 0x1e);
            calls.borrow_mut().push("decode");
        },
        |state| {
            calls.borrow_mut().push("load");
            state.write_u16(OVERWORLD_SCREEN_INDEX, 0x80);
        },
    );
    assert_eq!(calls.into_inner(), ["mosaic", "decode", "load", "decode"]);
    assert_eq!(game.read_u8(BRIGHTNESS), 0x80);
    assert_eq!(game.read_u8(SUBSUBMODULE), 0);
    assert_eq!(game.read_u8(SUBMODULE), 37);
}

#[test]
fn rain_overlay_preserves_flash_frames_and_four_step_scroll_pattern() {
    let mut bytes = crate::new_memory();
    let mut game = Game::new(&mut bytes);
    game.write_u8(OVERWORLD_SCREEN_INDEX, 0x70);
    game.write_u8(FRAME_COUNTER, 36);
    game.write_u8(MOVE_OVERLAY_COUNTER, 3);
    game.write_u16(FRONT_SCROLL_X, 0xff80);
    game.write_u16(FRONT_SCROLL_Y, 0x1234);
    handle_rain_overlay(&mut game);
    assert_eq!(game.read_u8(SOUND_EFFECT_1), 54);
    assert_eq!(game.read_u8(BLEND_MODE), 0x32);
    assert_eq!(game.read_u8(MOVE_OVERLAY_COUNTER), 0);
    assert_eq!(game.read_u16(FRONT_SCROLL_X), 0x0080);
    assert_eq!(game.read_u16(FRONT_SCROLL_Y), 0x1234);

    game.write_u8(SAVE_OW_EVENT_INFO + 0x70, 0x20);
    game.write_u8(FRAME_COUNTER, 44);
    handle_rain_overlay(&mut game);
    assert_eq!(game.read_u8(MOVE_OVERLAY_COUNTER), 0);
    assert_eq!(game.read_u8(BLEND_MODE), 0x32);
}

#[test]
fn special_switch_area_sets_exit_direction_and_modules() {
    let mut bytes = crate::new_memory();
    let mut game = Game::new(&mut bytes);
    game.write_u16(LINK_X, 0);
    game.write_u16(LINK_Y, 0);
    game.write_u16(OVERWORLD_OFFSET_MASK_X, 0);
    game.write_u16(OVERWORLD_OFFSET_MASK_Y, 0);
    game.write_u16(DUNG_BG2, 2);
    game.write_u16(OVERWORLD_SCREEN_INDEX, 15);
    let mut data = assets();
    data.map16[8] = 0xad;
    check_special_switch_area(&mut game, &data);
    assert_eq!(game.read_u16(DUNGEON_ROOM), 0x182);
    assert_eq!(game.read_u8(LINK_DIRECTION), 8);
    assert_eq!(game.read_u16(BYTE_069C), 0);
    assert_eq!(game.read_u16(OVERWORLD_SCREEN_TRANSITION), 0);
    assert_eq!(game.read_u8(SUBMODULE), 23);
    assert_eq!(game.read_u8(MAIN_MODULE), 11);
}

#[test]
fn peg_puzzles_preserve_word_sfx_and_exact_completion_side_effects() {
    let mut bytes = crate::new_memory();
    let mut game = Game::new(&mut bytes);
    game.write_u16(OVERWORLD_SCREEN_INDEX, 7);

    assert!(!crate::original_quest::handle_peg_puzzles(&mut game, 0x826));
    assert_eq!(game.read_u16(AREA_PUZZLE_PROGRESS), 2);
    assert_eq!(game.read_u16(SOUND_EFFECT_1), 0x2d00);
    assert!(!crate::original_quest::handle_peg_puzzles(&mut game, 0x5a0));
    assert!(!crate::original_quest::handle_peg_puzzles(&mut game, 0x81a));
    assert_eq!(game.read_u16(SOUND_EFFECT_1), 0x1b00);
    assert_eq!(game.read_u8(SAVE_OW_EVENT_INFO + 7), 0x20);
    assert_eq!(game.read_u8(SUBMODULE), 47);

    game.write_u16(AREA_PUZZLE_PROGRESS, 0);
    game.write_u8(SAVE_OW_EVENT_INFO + 7, 0);
    assert!(!crate::original_quest::handle_peg_puzzles(
        &mut game, 0x1234
    ));
    assert_eq!(game.read_u16(AREA_PUZZLE_PROGRESS), 0xffff);
    assert_eq!(game.read_u16(SOUND_EFFECT_1), 0x003c);

    game.write_u16(OVERWORLD_SCREEN_INDEX, 98);
    game.write_u16(AREA_PUZZLE_PROGRESS, 21);
    assert!(crate::original_quest::handle_peg_puzzles(&mut game, 0));
    assert_eq!(game.read_u8(SAVE_OW_EVENT_INFO + 0x62), 0x20);
    assert_eq!(game.read_u8(SOUND_EFFECT_2), 27);
    assert_eq!(game.read_u16(DOOR_OPEN_CLOSED_COUNTER), 0x50);
    assert_eq!(game.read_u16(BIG_ROCK_STARTING_ADDRESS), 0xd20);
}

#[test]
fn waterfall_cleanup_only_terminates_splashes_on_screen_fifteen() {
    let mut bytes = crate::new_memory();
    let mut game = Game::new(&mut bytes);
    game.write_u16(OVERWORLD_SCREEN_INDEX, 0x10f);
    for (slot, kind) in [0x41, 3, 0x41, 0x40, 0x41].into_iter().enumerate() {
        game.write_u8(ANCILLA_TYPE + slot, kind);
    }
    terminate_waterfall_splashes(&mut game);
    assert_eq!(game.read_bytes(ANCILLA_TYPE, 5), [0, 3, 0, 0x40, 0]);

    game.write_u16(OVERWORLD_SCREEN_INDEX, 0x10e);
    game.write_u8(ANCILLA_TYPE, 0x41);
    terminate_waterfall_splashes(&mut game);
    assert_eq!(game.read_u8(ANCILLA_TYPE), 0x41);
}

#[test]
fn pit_destination_scans_from_last_entry_and_uses_houlihan_fallback() {
    let mut data = assets();
    data.fall_areas[2] = 9;
    data.fall_positions[2] = 0x106;
    data.fall_entrances[2] = 17;
    data.fall_areas[18] = 9;
    data.fall_positions[18] = 0x106;
    data.fall_entrances[18] = 44;
    let mut bytes = crate::new_memory();
    let mut game = Game::new(&mut bytes);
    game.write_u16(LINK_X, 0x37);
    game.write_u16(LINK_Y, 0x27);
    game.write_u16(OVERWORLD_OFFSET_MASK_X, 0x3f);
    game.write_u16(OVERWORLD_OFFSET_MASK_Y, 0x3f);
    game.write_u16(OVERWORLD_AREA_INDEX, 9);
    game.write_u8(BYTE_010F, 0xa5);
    get_pit_destination(&mut game, &data);
    assert_eq!(game.read_u8(WHICH_ENTRANCE), 44);
    assert_eq!(game.read_u8(BYTE_010F), 0);

    game.write_u16(OVERWORLD_AREA_INDEX, 10);
    game.world_state_mut().world = 0x40;
    get_pit_destination(&mut game, &data);
    assert_eq!(game.world_state().world, 0);
    assert_eq!(game.read_u8(WHICH_ENTRANCE), 130);
}

#[test]
fn death_mountain_palette_animation_uses_exact_flash_frames() {
    let mut bytes = crate::new_memory();
    let mut game = Game::new(&mut bytes);
    game.write_u16(OVERWORLD_SCREEN_INDEX, 0x43);
    game.write_u8(FRAME_COUNTER, 36);
    highland_palette_animation(&mut game);
    assert_eq!(game.read_u8(SOUND_EFFECT_1), 54);
    assert_eq!(game.read_u16(MAIN_PALETTE_BUFFER + 0x31 * 2), 0x884);
    assert_eq!(game.read_u16(MAIN_PALETTE_BUFFER + 0x39 * 2), 0x884);
    assert_eq!(game.read_u16(MAIN_PALETTE_BUFFER + 0x69 * 2), 0x1908);
    assert_eq!(game.read_u8(FLAG_UPDATE_PALETTE), 1);

    game.write_u8(FRAME_COUNTER, 5);
    game.write_u16(AUX_PALETTE_BUFFER + 0x31 * 2, 0x4567);
    highland_palette_animation(&mut game);
    assert_eq!(game.read_u16(MAIN_PALETTE_BUFFER + 0x31 * 2), 0x4567);
}

#[test]
fn bomb_door_overlay_uses_event_bits_and_byte_screen_index() {
    let mut bytes = crate::new_memory();
    let mut game = Game::new(&mut bytes);
    game.write_u16(OVERWORLD_SCREEN_INDEX, 0x33);
    handle_overlays_and_bomb_doors(&mut game, |_| {});
    assert_eq!(game.read_u16(DUNG_BG2 + 340 * 2), 0x20f);

    let screen = crate::world_data::BOMBED_ENTRANCES
        .iter()
        .position(|&position| position != 0)
        .unwrap();
    game.write_u16(OVERWORLD_SCREEN_INDEX, screen as u16);
    game.write_u8(SAVE_OW_EVENT_INFO + screen, 0x22);
    let mut event_calls = 0;
    handle_overlays_and_bomb_doors(&mut game, |_| event_calls += 1);
    assert_eq!(event_calls, 1);
    let position = usize::from(crate::world_data::BOMBED_ENTRANCES[screen]);
    assert_eq!(game.read_u16(DUNG_BG2 + position), 0xdb4);
    assert_eq!(game.read_u16(DUNG_BG2 + position + 2), 0xdb5);
}

#[test]
fn screen_scroll_transition_returns_early_until_target_then_finalizes() {
    let mut bytes = crate::new_memory();
    let mut game = Game::new(&mut bytes);
    game.write_u16(OVERWORLD_SCREEN_TRANSITION, 1);
    game.write_u16(BACK_SCROLL_Y, 100);
    game.write_u16(UP_DOWN_SCROLL_TARGET + 2, 500);
    assert_eq!(scroll_transition(&mut game, |_| panic!()), 108);
    assert_eq!(game.read_u8(TRANSITION_COUNTER), 1);

    game.write_u16(OVERWORLD_SCREEN_TRANSITION, 3);
    game.write_u16(BACK_SCROLL_X, 100);
    game.write_u16(UP_DOWN_SCROLL_TARGET + 6, 108);
    game.write_u8(TRANSITION_COUNTER, 29);
    game.write_u16(LINK_X, 0x208);
    game.write_u16(CURRENT_AREA_OF_PLAYER, 2);
    let mut initialized = 0;
    assert_eq!(scroll_transition(&mut game, |_| initialized += 1), 108);
    assert_eq!(initialized, 1);
    assert_eq!(game.read_u16(LINK_X), 0x210);
    assert_eq!(game.read_u8(TRANSITION_COUNTER), 0);
    assert_eq!(game.read_u8(FLAG_OVERWORLD_AREA_DID_CHANGE), 1);
    assert_eq!(game.read_u8(SUBMODULE), 1);
    assert_eq!(
        game.read_u16(OW_SCROLL_VARS0 + 4),
        crate::world_data::ORIGIN_X[2]
    );
}

#[test]
fn sprite_pointer_selects_progress_bank_with_exact_144_entry_stride() {
    let mut bytes = crate::new_memory();
    let mut game = Game::new(&mut bytes);
    let mut data = assets();
    data.sprite_offsets[4] = 3;
    data.sprite_offsets[148] = 7;
    data.sprite_offsets[292] = 11;
    assert_eq!(get_overworld_sprite_ptr(&game, &data, 4)[0], 3);
    game.story_mut().progress = 2;
    assert_eq!(get_overworld_sprite_ptr(&game, &data, 4)[0], 7);
    game.story_mut().progress = 3;
    assert_eq!(get_overworld_sprite_ptr(&game, &data, 4)[0], 11);
    game.story_mut().progress = 4;
    assert_eq!(get_overworld_sprite_ptr(&game, &data, 4)[0], 3);
}

#[test]
fn mosaic_growth_and_song_bank_selection_preserve_c_wrapping_and_overwrite() {
    let mut bytes = crate::new_memory();
    let mut game = Game::new(&mut bytes);
    game.write_u8(MOSAIC_LEVEL, 0xf8);
    game.write_u16(PALETTE_FILTER_COUNTDOWN, 1);
    conditional_mosaic_control(&mut game);
    assert_eq!(game.read_u8(MOSAIC_LEVEL), 8);
    assert_eq!(game.read_u8(MOSAIC), 15);
    reset_mosaic_always_increase(&mut game);
    assert_eq!(game.read_u8(MOSAIC_LEVEL), 0x18);

    let data = assets();
    game.story_mut().progress = 2;
    game.write_u8(0xf359, 1);
    set_song_list(&mut game, &data);
    assert_eq!(game.read_bytes(OVERWORLD_MUSIC, 3), [0x40, 0x41, 0x42]);
    assert_eq!(game.read_u8(OVERWORLD_MUSIC + 128), 5);
    assert_eq!(game.read_u8(OVERWORLD_MUSIC + 159), 160);

    game.story_mut().progress = 3;
    set_song_list(&mut game, &data);
    assert_eq!(game.read_bytes(OVERWORLD_MUSIC, 3), [0xc0, 0xc1, 0xc2]);
    assert_eq!(game.read_u8(OVERWORLD_MUSIC + 128), 2);
}

#[test]
fn cached_entrance_restore_rebuilds_scroll_and_map16_derived_fields() {
    let mut bytes = crate::new_memory();
    let mut game = Game::new(&mut bytes);
    game.write_u16(EXIT_CACHE, 0x23);
    game.write_u16(EXIT_CACHE + 2, 0x1514);
    game.write_u16(EXIT_CACHE + 4, 0x222);
    game.write_u16(EXIT_CACHE + 6, 0x444);
    game.write_u16(EXIT_CACHE + 8, 0x666);
    game.write_u16(EXIT_CACHE + 10, 0x888);
    game.write_u16(EXIT_CACHE + 12, 0x2a);
    game.write_u16(EXIT_CACHE + 14, 0x790);
    game.write_u16(EXIT_CACHE + 16, 0x321);
    game.write_u16(EXIT_CACHE + 18, 0x543);
    for offset in (0..8).step_by(2) {
        game.write_u16(EXIT_CACHE + 20 + offset, 0x1000 + offset as u16);
        game.write_u16(EXIT_CACHE + 28 + offset, 0x2000 + offset as u16);
        game.write_u16(EXIT_CACHE + 42 + offset, 0x3000 + offset as u16);
    }
    game.write_u8(EXIT_CACHE + 36, 0x51);
    game.write_u8(EXIT_CACHE + 37, 0x52);
    game.write_u8(EXIT_CACHE + 38, 0x53);
    game.write_u8(EXIT_CACHE + 39, 0x54);
    game.write_u16(DUNGEON_ROOM, 0x130);

    load_cached_entrance_properties(&mut game);

    assert_eq!(game.read_u16(OVERWORLD_AREA_INDEX), 0x23);
    assert_eq!(game.read_u16(VISIBLE_LAYERS), 0x1514);
    assert_eq!(game.read_u16(FRONT_SCROLL_Y), 0x222);
    assert_eq!(game.read_u16(BACK_SCROLL_X), 0x444);
    assert_eq!(game.read_u16(LINK_Y), 0x666);
    assert_eq!(game.read_u16(LINK_X), 0x888);
    assert_eq!(game.read_u16(MAP16_LOAD_VAR2), 7);
    assert_eq!(game.read_u16(MAP16_LOAD_DST_OFFSET), 0);
    assert_eq!(game.read_u16(CAMERA_SCROLL_HIGH), 0x31f);
    assert_eq!(game.read_u16(CAMERA_SCROLL_HIGH + 4), 0x541);
    assert_eq!(game.read_u16(OW_SCROLL_VARS0 + 6), 0x1006);
    assert_eq!(game.read_u16(LEFT_RIGHT_SCROLL_TARGET_END), 0x2006);
    assert_eq!(game.read_u16(OVERWORLD_UNK1 + 6), 0x3006);
    assert_eq!(game.read_u8(BYTE_0AA0), 0x51);
    assert_eq!(game.read_u8(SPRITE_GRAPHICS_INDEX), 0x54);
}

#[test]
fn new_screen_properties_loads_gfx_before_deriving_bounds() {
    let mut bytes = crate::new_memory();
    let mut game = Game::new(&mut bytes);
    load_new_screen_properties(&mut game, |game| {
        game.write_u16(OVERWORLD_AREA_IS_BIG, 0x101);
        game.write_u16(OVERWORLD_SCREEN_INDEX, 2);
    });
    assert_eq!(game.read_u16(TILEMAP_LOCATION_CALC_MASK), 0xfff8);
    assert_eq!(game.read_u8(OVERWORLD_RIGHT_BOTTOM_BOUND), 0xe4);
    assert_eq!(game.read_u16(OVERWORLD_AREA_IS_BIG), 1);
    assert_eq!(
        game.read_u16(OW_SCROLL_VARS0),
        crate::world_data::ORIGIN_Y[2]
    );
    assert_eq!(game.read_u8(LINK_QUADRANT_X), 0);
    assert_eq!(game.read_u8(LINK_QUADRANT_Y), 2);
    assert_eq!(game.read_u8(PLAYER_CEL_X_OFFSET), 0x80);
    assert_eq!(game.read_u8(LINK_DIRECTION_MASK_A), 0x0f);
    assert_eq!(game.read_u8(LINK_Z), 0xff);
    assert_eq!(game.read_u8(LINK_ACTUAL_VELOCITY_Z), 0xff);
}

#[test]
fn gfx_and_screen_size_selects_dark_world_themes_and_big_area_masks() {
    let mut data = assets();
    data.aux_themes[0x45] = 0x2a;
    data.map_is_small[5] = 0;
    let mut bytes = crate::new_memory();
    let mut game = Game::new(&mut bytes);
    game.write_u8(OVERWORLD_SCREEN_INDEX, 0x45);
    game.write_u8(OVERWORLD_SPRITE_GFX + 0x45, 0x37);
    game.write_u8(OVERWORLD_AREA_IS_BIG, 0xa5);
    load_gfx_and_screen_size(&mut game, &data);
    assert_eq!(game.read_u8(SPRITE_GRAPHICS_INDEX), 0x37);
    assert_eq!(game.read_u8(AUX_TILE_THEME_INDEX), 0x2a);
    assert_eq!(game.read_u8(OVERWORLD_AREA_IS_BIG_BACKUP), 0xa5);
    assert_eq!(game.read_u8(OVERWORLD_AREA_IS_BIG), 0x20);
    assert_eq!(game.read_u8(OVERWORLD_RIGHT_BOTTOM_BOUND + 1), 3);
    assert_eq!(game.read_u8(MAIN_TILE_THEME_INDEX), 0x21);
    assert_eq!(game.read_u8(MISC_SPRITE_GRAPHICS_INDEX), 0x0b);
    assert_eq!(
        game.read_u16(OVERWORLD_OFFSET_BASE_Y_ADDR),
        crate::world_data::ORIGIN_Y[5]
    );
    assert_eq!(game.read_u16(OVERWORLD_OFFSET_MASK_Y), 0x3f0);
    assert_eq!(game.read_u16(OVERWORLD_OFFSET_MASK_X), 0x7e);
}

#[test]
fn event_overlay_applies_castle_and_pyramid_tables_exactly() {
    let mut bytes = crate::new_memory();
    let mut game = Game::new(&mut bytes);
    game.write_u16(OVERWORLD_SCREEN_INDEX, 0);
    overworld_load_event_overlay(&mut game);
    assert_eq!(game.read_u16(DUNG_BG2 + (16 * 64 + 11) * 2), 0xe32);
    assert_eq!(game.read_u16(DUNG_BG2 + (17 * 64 + 12) * 2), 0xe33);
    assert_eq!(game.read_u16(DUNG_BG2 + (20 * 64 + 13) * 2), 0xe3e);

    game.write_u16(OVERWORLD_SCREEN_INDEX, 59);
    overworld_load_event_overlay(&mut game);
    assert_eq!(game.read_u16(DUNG_BG2 + (7 * 64 + 22) * 2), 0xddf);
    assert_eq!(game.read_u16(DUNG_BG2 + (13 * 64 + 20) * 2), 0xdf1);
    assert_eq!(game.read_u16(DUNG_BG2 + (14 * 64 + 28) * 2), 0xe05);
}
