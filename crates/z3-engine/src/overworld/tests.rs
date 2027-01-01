use super::*;

#[test]
fn a_ripple_turns_at_its_bound_and_comes_back_past_zero() {
    let mut ripple = Ripple {
        bounds: [-0x200, 0x200],
        pulls: [-0x40, 0x40],
        speed: -0x1d0,
        offset: 5,
        fraction: 9,
        ..Ripple::default()
    };
    assert_eq!(ripple.advance(), 0xfffe);
    assert_eq!((ripple.side, ripple.speed, ripple.fraction), (2, -0x200, 0));
    (ripple.speed, ripple.offset) = (0x140, 0xffff);
    assert_eq!(ripple.advance(), 0x10000, "not wrapped");
    assert_eq!((ripple.side, ripple.offset, ripple.fraction), (2, 0, 0x80));
}
use crate::game_state::GameState;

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
struct RecordingPlayerHooks(Vec<&'static str>);

impl PlayerControlHooks for RecordingPlayerHooks {
    fn did_press_map(&mut self, _: &mut Game<'_>) -> bool {
        false
    }
    fn display_select_menu(&mut self, _: &mut Game<'_>) {
        self.0.push("menu");
    }
    fn handle_item_switch_inputs(&mut self, _: &mut Game<'_>) {
        self.0.push("item");
    }
    fn animate_entrance(&mut self, _: &mut Game<'_>) {
        self.0.push("animate");
    }
    fn link_main(&mut self, _: &mut Game<'_>) {
        self.0.push("link");
    }
    fn super_bomb_indicator(&mut self, _: &mut Game<'_>) {
        self.0.push("bomb");
    }
    fn load_chr_half_slot(&mut self, _: &mut Game<'_>) {
        self.0.push("chr");
    }
    fn operate_camera_scroll(&mut self, _: &mut Game<'_>) {
        self.0.push("camera");
    }
    fn use_entrance(&mut self, _: &mut Game<'_>) {
        self.0.push("entrance");
    }
    fn animate_dark_world_palette(&mut self, _: &mut Game<'_>) {
        self.0.push("palette");
    }
    fn handle_transitions(&mut self, _: &mut Game<'_>) {
        self.0.push("transitions");
    }
    fn scroll_and_check_special_exit(&mut self, _: &mut Game<'_>) {
        self.0.push("special");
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
fn fixed_entrance_pairs_match_as_pairs_only() {
    assert!(lookup_in_ow_entrance_tab(0xfe, 0x14a));
    assert!(lookup_in_ow_entrance_tab(0x177, 0x167));
    assert!(!lookup_in_ow_entrance_tab(0xfe, 0x167));
}

#[test]
fn dynamic_entrance_search_prefers_highest_index() {
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    game.area_mut().region = 3;
    let mut data = assets();
    data.areas[4] = 3;
    data.positions[4] = 0xbeef;
    data.areas[128] = 3;
    data.positions[128] = 0xbeef;
    assert_eq!(lookup_in_ow_entrance_tab2(&game, &data, 0xbeef), Some(128));
}

#[test]
fn special_area_caches_current_world_and_loads_signed_destination_tables() {
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    let mut data = assets();
    let index = 3usize;
    data.special_direction[index] = 6;
    data.special_sprite_gfx[index] = 0x45;
    data.special_aux_gfx[index] = 0x67;
    data.special_bg_palette[index] = 0x12;
    data.special_sprite_palette[index] = 0x34;
    data.special_top[index] = 0x1111;
    data.special_bottom[index] = 0x2222;
    data.special_left[index] = 0x3333;
    data.special_right[index] = 0x4444;
    data.special_targets[0][index] = -1;
    data.special_targets[1][index] = -2;
    data.special_targets[2][index] = 0x1234;
    data.special_targets[3][index] = -0x1234;
    data.special_left_edge[index] = 0x2a8;

    for (word, value) in [
        (at::OVERWORLD_AREA_INDEX, 0x10),
        (at::VISIBLE_LAYERS, 0x1514),
        (at::BACK_SCROLL_Y, 0x2020),
        (at::BACK_SCROLL_X, 0x3030),
        (at::OVERWORLD_SCREEN_INDEX, 0x60),
        (at::MAP16_LOAD_SRC_OFF, 0x7070),
        (at::CAMERA_Y_COORD_SCROLL_LOW, 0x8080),
        (at::CAMERA_Y_COORD_SCROLL_LOW + 4, 0x9090),
    ] {
        game.set_u16(word, value);
    }
    (game.hero_mut().y, game.hero_mut().x) = (0x4040, 0x5050);
    for offset in (0..8).step_by(2) {
        game.camera_mut().bounds_y[offset / 2] = 0xa000 + offset as u16;
        game.camera_mut().targets[offset / 2] = 0xb000 + offset as u16;
        game.camera_mut().since_strip[offset / 2] = 0xc000 + offset as u16;
    }
    game.look_mut().area_theme = 0xd0;
    game.look_mut().main_tiles = 0xd1;
    game.look_mut().more_tiles = 0xd2;
    game.look_mut().characters = 0xd3;

    let mut loaded = false;
    let mut palette = None;
    let mut special_palette = false;
    enter_special_area(
        &mut game,
        &data,
        |game| {
            loaded = true;
            game.room_mut().number = 0x83;
        },
        |_, bg, sprite| palette = Some((bg, sprite)),
        |_| special_palette = true,
    );

    assert!(loaded && special_palette);
    assert_eq!(palette, Some((0x12, 0x34)));
    assert_eq!(game.returns().from_special_area.region, 0x10);
    assert_eq!(game.returns().from_special_area.y, 0x4040);
    assert_eq!(game.returns().from_special_area.x, 0x5050);
    assert_eq!(game.returns().from_special_area.since_strip[0], 0xc000);
    assert_eq!(game.room().number.to_le_bytes()[0], 0x83);
    assert_eq!(game.hero().facing, 6);
    assert_eq!(game.look().characters, 0x45);
    assert_eq!(game.look().more_tiles, 0x67);
    assert_eq!(game.area().base_y, 0x1111);
    assert_eq!(game.area().base_x, 0x55);
    assert_eq!(game.camera().targets[0], 0xffff);
    assert_eq!(game.camera().targets[1], 0xfffe);
    assert_eq!(game.camera().targets[2], 0x1234);
    assert_eq!(game.camera().targets[3], 0xedcc);
}

#[test]
fn use_entrance_selects_highest_matching_dynamic_entrance() {
    let mut data = assets();
    data.map16.resize(4, 0);
    data.map16[2] = 0xfe;
    data.map16[3] = 0x14a;
    data.areas[128] = 0;
    data.positions[128] = 0;
    data.entrance_ids[128] = 9;
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    game.hero_mut().facing = 2;
    use_entrance(&mut game, &data, |_| panic!("unexpected message"));
    assert_eq!(game.area().entrance.to_le_bytes()[0], 9);
    assert_eq!(game.scene().module, 15);
    assert_eq!(game.scene().interrupted, 6);
    assert_eq!(game.scene().step, 0);
    assert_eq!(game.scene().substep, 0);
}

#[test]
fn player_control_preserves_callback_order_and_current_area_encoding() {
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    game.scene_mut().module = 9;
    game.hero_mut().x = 0x1400;
    game.hero_mut().y = 0x0a00;
    let mut hooks = RecordingPlayerHooks::default();
    module09_player_control(&mut game, &mut hooks);
    assert_eq!(game.area().under_hero, 0x54);
    assert_eq!(
        hooks.0,
        [
            "item",
            "link",
            "bomb",
            "chr",
            "camera",
            "entrance",
            "palette",
            "transitions"
        ]
    );
}

#[test]
fn bank02_decompresses_every_command_shape_and_overlapping_copy() {
    let source = [
        0x02, 1, 2, 3, // literal, length 3
        0x21, 9, // fill, length 2
        0x43, 4, 5, // alternating, length 4
        0x62, 6, // incrementing, length 3
        0x84, 0, 0, // copy first five output bytes
        0x83, 0, 12, // overlapping copy from the preceding sequence
        0xff,
    ];
    let mut destination = [0u8; 32];
    let length = decompress_bank02(&mut destination, &source);
    assert_eq!(length, 21);
    assert_eq!(
        &destination[..length],
        &[
            1, 2, 3, 9, 9, 4, 5, 4, 5, 6, 7, 8, 1, 2, 3, 9, 9, 1, 2, 3, 9
        ]
    );

    // Extended command: command 0 becomes a 257-byte literal run.
    let mut extended = vec![0xe1, 0];
    extended.extend(0..=255);
    extended.push(0);
    extended.push(0xff);
    let mut output = [0u8; 257];
    assert_eq!(decompress_bank02(&mut output, &extended), 257);
    assert_eq!(&output[..4], &[0, 1, 2, 3]);
    assert_eq!(output[256], 0);
}

#[test]
fn map32_definition_expands_packed_high_nibbles_and_caches_group() {
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    game.picture_store_mut()
        .set_unpacked_word(DECODED_GROUP, 0xffff);
    let tables = [
        [0x10, 0x11, 0x12, 0x13, 0x45, 0x67],
        [0x20, 0x21, 0x22, 0x23, 0x89, 0xab],
        [0x30, 0x31, 0x32, 0x33, 0xcd, 0xef],
        [0x40, 0x41, 0x42, 0x43, 0x12, 0x34],
    ];
    parse_map32_definition(
        &mut game,
        [&tables[0], &tables[1], &tables[2], &tables[3]],
        0,
        4,
    );
    assert_eq!(game.tiles().words[0], 0x0612);
    assert_eq!(game.tiles().words[0x1], 0x0a22);
    assert_eq!(game.tiles().words[0x40], 0x0e32);
    assert_eq!(game.tiles().words[0x41], 0x0342);
    assert_eq!(game.picture_store().unpacked_word(DECODED_GROUP + 2), 0);

    // Same eight-entry group uses the cached bytes instead of rereading assets.
    let replacement = [[0xff; 6]; 4];
    parse_map32_definition(
        &mut game,
        [
            &replacement[0],
            &replacement[1],
            &replacement[2],
            &replacement[3],
        ],
        0x80,
        6,
    );
    assert_eq!(game.tiles().words[0x80], 0x0713);
    assert_eq!(game.tiles().words[0x81], 0x0b23);
}

#[test]
fn tile_attribute_uses_wrapping_masked_overworld_coordinates() {
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    game.area_mut().base_x = 0xfff8;
    game.area_mut().base_y = 0x0100;
    game.area_mut().mask_x = 0x003f;
    game.area_mut().mask_y = 0x003f;
    // (4 - 0xfff8) wraps to 12; (0x103 - 0x100) is 3. Combined byte
    // offset is 12 | (3 << 3) = 28.
    game.tiles_mut().words[14] = 5;
    assert_eq!(
        read_tile_attribute(&game, &[0, 1, 2, 3, 4, 0xa7], 4, 0x103),
        0xa7
    );
}

#[test]
fn link_map16_coordinates_keep_the_c_ports_unusual_x_scaling() {
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    game.hero_mut().x = 0x128;
    game.hero_mut().y = 0x234;
    game.hero_mut().facing = 4; // left: (-3, 12)
    game.area_mut().base_x = 0x20;
    game.area_mut().base_y = 0x200;
    game.area_mut().mask_x = 0x3f;
    game.area_mut().mask_y = 0x7f;
    let (position, point) = get_link_map16_coords(&game);
    assert_eq!(point, Point16U { x: 0x120, y: 0x240 });
    assert_eq!(position, 0x204);
}

#[test]
fn map16_under_link_uses_eight_pixel_x_and_twelve_pixel_y_probe() {
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    game.hero_mut().x = 0x128;
    game.hero_mut().y = 0x214;
    game.area_mut().base_x = 0x20;
    game.area_mut().base_y = 0x200;
    game.area_mut().mask_x = 0x3f;
    game.area_mut().mask_y = 0x3f;
    // x probe = 0x26, y delta = 0x20, so position = 0x106.
    game.tiles_mut().words[0x83] = 2;
    let mut data = assets();
    data.map16[8..12].copy_from_slice(&[0x10, 0x11, 0x12, 0x13]);
    assert_eq!(
        get_map16_of_link_mult8(&game, &data),
        &[0x10, 0x11, 0x12, 0x13]
    );
}

#[test]
fn hammer_sound_uses_first_map8_quadrant_and_attribute_ranges() {
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    let mut data = assets();
    data.map16[8] = 0x205; // map16 2, first quadrant; mask to attribute 5
    data.attributes[5] = 0x53;
    pick_hammer_sfx(&mut game, &data, 2);
    assert_eq!(game.sounds().effect_a, 17);

    data.attributes[5] = 0x4f;
    game.sounds_mut().effect_a = 0xaa;
    pick_hammer_sfx(&mut game, &data, 2);
    assert_eq!(game.sounds().effect_a, 0xaa);
}

#[test]
fn tool_interaction_cuts_bush_updates_map_and_emits_both_effects() {
    use core::cell::Cell;

    let mut data = assets();
    data.map16.resize(0x4000, 0);
    data.map16[0x36 * 4] = 5;
    data.attributes[5] = 0x51;
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    game.area_mut().mask_x = 0xffff;
    game.area_mut().mask_y = 0xffff;
    game.tiles_mut().words[0] = 0x36;

    let terrain = Cell::new(None);
    let poof = Cell::new(None);
    let result = tool_and_tile_interaction(
        &mut game,
        &data,
        0,
        0,
        |_, kind, x, y| terrain.set(Some((kind, x, y))),
        |_, x, y| poof.set(Some((x, y))),
    );

    assert_eq!(result, 0x51);
    assert_eq!(game.tiles().words[0], 0xdc7);
    assert_eq!(game.lists().change(0).1, 0xdc7);
    assert_eq!(game.room().remembered_tiles_end, 2);
    assert_eq!(game.display().pending_map_stripes, 1);
    assert_eq!(terrain.get(), Some((2, 0, 0)));
    assert_eq!(poof.get(), Some((0, 0)));
}

#[test]
fn memorized_and_canvas_map16_updates_match_byte_offsets_and_endianness() {
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    let mut data = assets();
    data.map16.resize(0x40, 0);
    data.map16[0x0c..0x10].copy_from_slice(&[0x1111, 0x2222, 0x3333, 0x4444]);

    memorize_map16_change(&mut game, 0x0822, 3);
    assert_eq!(game.room().remembered_tiles_end, 2);
    assert_eq!(game.lists().change(0), (0x0822, 3));
    memorize_map16_change(&mut game, 0x1234, 0xdc5);
    assert_eq!(game.room().remembered_tiles_end, 2);

    draw_map16_persist(&mut game, &data, 0x0822, 3);
    assert_eq!(game.tiles().words[0x411], 3);
    assert_eq!(game.edits().length(), 16);
    assert_eq!(
        game.edits().queue()[..18],
        [
            0x0c, 0x02, 0x00, 0x03, 0x11, 0x11, 0x22, 0x22, 0x0c, 0x22, 0x00, 0x03, 0x33, 0x33,
            0x44, 0x44, 0xff, 0xff,
        ]
    );
}

#[test]
fn mirror_raster_initialization_matches_struct_layout_and_scanline_fill() {
    let mut bytes = GameState::filled(0xa5);
    let mut game = Game::new(&mut bytes);
    game.camera_mut().back_x = 0x778;
    let mut setup = None;
    initialize_mirror_raster(&mut game, |args| setup = Some(args));
    assert_eq!(game.display().raster_effects, 0xc0);
    assert_eq!(game.room().star_switches[0], 0);
    assert_eq!(game.room().star_switches[1].cast_signed(), -0x200);
    assert_eq!(game.room().star_switches[2], 0x200);
    assert_eq!(game.room().star_switches[3].cast_signed(), -0x40);
    assert_eq!(game.room().star_switches[4], 0x40);
    assert_eq!(game.stairs().places, [0, 21, 8, 8]);
    assert_eq!(game.display().lines[0], 0x778);
    assert_eq!(game.display().lines[239], 0x778);
    assert_eq!(setup, Some(LineEffect::Ripple));
}

#[test]
fn mirror_wave_builders_preserve_c_shift_and_terminal_scroll_copies() {
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    for index in 0..240 {
        game.display_mut().lines[index] = index as u16;
    }
    game.camera_mut().back_x = 0x778;
    game.room_mut().star_switches[1] = (-0x200i16) as u16;
    game.room_mut().star_switches[3] = (-0x40i16) as u16;
    let mut animation_calls = 0;
    mirror_warp_build_waving_raster_table(&mut game, |_| animation_calls += 1);
    assert_eq!(animation_calls, 1);
    assert_eq!(game.display().lines[232], 224);
    assert_eq!(game.display().lines[0], 0x777);
    assert_eq!(game.display().lines[2], 0x777);

    game.display_mut().lines.0.fill(0x778);
    game.camera_mut().back_y = 0x456;
    game.display_mut().raster_effects = 0xc0;
    let mut fixed_calls = 0;
    mirror_warp_build_dewaving_raster_table(
        &mut game,
        |_| animation_calls += 1,
        |_| fixed_calls += 1,
    );
    assert_eq!(animation_calls, 2);
    assert_eq!(fixed_calls, 1);
    assert_eq!(game.display().raster_effects, 0);
    assert_eq!(game.scene().substep, 1);
    assert_eq!(game.camera().front_x, 0x778);
    assert_eq!(game.camera().shown_front_x, 0x778);
    assert_eq!(game.camera().shown_back_x, 0x778);
    assert_eq!(game.camera().front_y, 0x456);
    assert_eq!(game.camera().shown_front_y, 0x456);
    assert_eq!(game.camera().shown_back_y, 0x456);
}

#[test]
fn mirror_warp_state_one_falls_through_to_wave_builder() {
    use core::cell::Cell;

    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    game.scene_mut().substep = 1;
    let waves = Cell::new(0);
    module09_mirror_warp(
        &mut game,
        |_| panic!("unexpected initialize"),
        |_| panic!("unexpected white filter"),
        |_| panic!("unexpected graphics load"),
        |_| waves.set(waves.get() + 1),
        |_| panic!("unexpected dewave"),
        |_| panic!("unexpected finalize"),
    );
    assert_eq!(waves.get(), 1);
    assert_eq!(game.scene().substep, 2);
    assert_eq!(game.display().raster_effects, 0xc0);
    assert_eq!(game.display().hold_updates, 1);
}

#[test]
fn whirlpool_state_machine_preserves_callback_and_terminal_order() {
    #[derive(Debug)]
    struct Songs;
    impl crate::quest::Quest for Songs {
        fn name(&self) -> &'static str {
            "songs"
        }
        fn song_for(&self, moment: Moment) -> u8 {
            if moment == Moment::InOtherWorld { 9 } else { 2 }
        }
    }
    let mut bytes = GameState::filled_for(crate::quest::ActiveQuest::new(&Songs), 0);
    let mut game = Game::new(&mut bytes);
    module09_whirlpool(&mut game, |_| panic!(), |_| panic!());
    assert_eq!(game.sounds().effect_a, 0x34);
    assert_eq!(game.sounds().ambient, 5);
    assert_eq!(game.scene().substep, 1);
    assert_eq!(game.display().hold_updates, 1);

    let mut blue = 0;
    module09_whirlpool(&mut game, |_| blue += 1, |_| panic!());
    assert_eq!(blue, 1);
    game.scene_mut().substep = 2;
    let mut isolate = 0;
    module09_whirlpool(&mut game, |_| panic!(), |_| isolate += 1);
    assert_eq!(isolate, 1);

    game.scene_mut().substep = 3;
    game.world_state_mut().world = 0x40;
    module09_whirlpool(&mut game, |_| panic!(), |_| panic!());
    assert_eq!(game.display().tint_blue, 0x9f);
    assert_eq!(game.sounds().song, 9);
    assert_eq!(game.scene().step, 0);
    assert_eq!(game.scene().substep, 0);
    assert_eq!(game.display().hold_updates, 0);
}

#[test]
fn drowning_recovery_walks_two_pixels_and_dispatches_scroll_in_c_order() {
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    game.hero_mut().x = 12;
    game.returns_mut().checkpoint.x = 9;
    game.hero_mut().y = 5;
    game.returns_mut().checkpoint.y = 6;
    at::put_low(8, &mut game.area_mut().scrolls_towards);
    let order = std::cell::RefCell::new(Vec::new());
    scroll_to_land(
        &mut game,
        |_| order.borrow_mut().push(1),
        |_| order.borrow_mut().push(2),
    );
    assert_eq!(*order.borrow(), [1, 2]);
    assert_eq!(game.hero().x, 10);
    assert_eq!(game.hero().y, 6);
    assert_eq!(game.hero().step_x, -2);
    assert_eq!(game.hero().step_y, 1);
    assert_eq!(game.scene().substep, 0);

    scroll_to_land(&mut game, |_| {}, |_| {});
    assert_eq!(game.hero().x, 9);
    assert_eq!(game.scene().substep, 1);
    assert_eq!(game.hero().knocked_back_for, 0);
    assert_eq!(game.hero().recoils_from_hit, 0);
}

#[test]
fn flute_transport_captures_byte_before_shifting_shared_word() {
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    game.room_mut().remembered_tiles_end = 12;
    game.maps_mut().mark_step[..2].copy_from_slice(&[0x23, 0x81]);
    let mut observed = None;
    flute_menu_load_transport(&mut game, |state, position| {
        observed = Some((position, state.maps().mark_step[..2].to_vec()));
    });
    assert_eq!(game.room().remembered_tiles_end, 0);
    assert_eq!(observed, Some((0x23, vec![0x46, 0x02])));
}

#[test]
fn partner_whirlpool_uses_last_matching_area_and_transport_offset() {
    let mut data = assets();
    data.whirlpools = vec![4, 7, 4];
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    game.area_mut().number = 4;
    game.room_mut().remembered_tiles_end = 8;
    let mut destination = None;
    assert!(find_partner_whirlpool_exit(&mut game, &data, |_, index| {
        destination = Some(index)
    }));
    assert_eq!(destination, Some(11));
    assert_eq!(game.room().remembered_tiles_end, 0);

    game.area_mut().number = 5;
    assert!(!find_partner_whirlpool_exit(&mut game, &data, |_, _| {
        panic!()
    }));
}

#[test]
fn map16_stripe_builder_preserves_wrapping_row_buffer_and_canvas_headers() {
    let mut data = assets();
    data.map16 = (0..32u16)
        .flat_map(|tile| [tile * 4, tile * 4 + 1, tile * 4 + 2, tile * 4 + 3])
        .collect();
    let mut source = vec![0; Tiles::FRONT];
    for tile in 0..32u16 {
        source[usize::from(tile)] = tile;
    }
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    game.strip_mut().source = 0x410;
    game.strip_mut().target = 31;
    game.strip_mut().position = 0x12;
    copy_map16_to_buffer(&mut game, &data, &source, 0x1000, 0, 0);
    assert_eq!(game.get_u16(at::DUNG_REPLACEMENT_TILE_STATE), 1);
    assert_eq!(game.get_u16(at::DUNG_REPLACEMENT_TILE_STATE + 31 * 2), 0);
    assert_eq!(game.picture_store().unpacked_word(0), 0x1880);
    assert_eq!(game.picture_store().unpacked_word(2), 0x1c80);
    assert_eq!(game.get_u16(at::DUNG_BG2_ATTR_TABLE), 4);
    assert_eq!(game.get_u16(at::DUNG_BG2_ATTR_TABLE + 2), 5);
    assert_eq!(game.get_u16(at::DUNG_BG2_ATTR_TABLE + 64), 6);
    assert_eq!(game.get_u16(at::DUNG_BG2_ATTR_TABLE + 66), 7);
}

#[test]
fn quadrant_decompression_interleaves_planes_then_expands_map32_cells() {
    let mut data = assets();
    data.map32 = [
        vec![1, 2, 3, 4, 0x50, 0x60],
        vec![7, 8, 9, 10, 0xb0, 0xc0],
        vec![13, 14, 15, 16, 0x10, 0x20],
        vec![19, 20, 21, 22, 0x30, 0x40],
    ];
    let zeros = vec![0xe4, 0xff, 0, 0xff];
    data.hibytes = vec![zeros.clone()];
    data.lobytes = vec![zeros];
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    decompress_and_draw_one_quadrant(&mut game, &data, 0, 0);
    assert_eq!(game.tiles().words[0], 0x501);
    assert_eq!(game.tiles().words[0x1], 0xb07);
    assert_eq!(game.tiles().words[0x40], 0x10d);
    assert_eq!(game.tiles().words[0x41], 0x313);
    assert_eq!(game.tiles().words[0x80], 0x501);
    assert_eq!(game.picture_store().unpacked_word(DECODED_GROUP), 0);
}

#[test]
fn overlay_load_builds_map8_buffer_and_arms_refresh() {
    let mut data = assets();
    data.map32 = core::array::from_fn(|_| vec![0; 6]);
    let zeros = vec![0xe4, 0xff, 0, 0xff];
    data.hibytes = vec![zeros.clone()];
    data.lobytes = vec![zeros];
    data.map16 = vec![0x1111, 0x2222, 0x3333, 0x4444];
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    game.scene_mut().step = 6;
    load_overworld_overlay(&mut game, &data);
    assert_eq!(game.get_u16(at::DUNG_BG2_ATTR_TABLE), 0x1111);
    assert_eq!(game.get_u16(at::DUNG_BG2_ATTR_TABLE + 2), 0x2222);
    assert_eq!(game.display().hold_updates, 4);
    assert_eq!(game.display().pending_picture_job, 4);
    assert_eq!(game.scene().step, 7);
}

#[test]
fn ambient_overlay_temporarily_uses_small_map_offsets_then_restores_them() {
    let mut data = assets();
    data.map16 = vec![0x1111, 0x2222, 0x3333, 0x4444];
    data.map_is_small[2] = 1;
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    game.area_mut().number = 2;
    game.strip_mut().source = 0x777;
    game.strip_mut().target = 9;
    game.strip_mut().position = 3;
    game.scene_mut().step = 5;
    game.display_mut().brightness = 15;
    let mut observed = None;
    load_ambient_overlay(&mut game, &data, true, |state| {
        observed = Some((
            state.strip().source,
            state.strip().target,
            state.strip().position,
        ));
    });
    assert_eq!(observed, Some((0x390, 0, 0x1f)));
    assert_eq!(game.strip().source, 0x777);
    assert_eq!(game.strip().target, 9);
    assert_eq!(game.strip().position, 3);
    assert_eq!(game.display().pending_picture_job, 4);
    assert_eq!(game.display().hold_updates, 4);
    assert_eq!(game.scene().step, 6);
    assert_eq!(game.display().brightness, 0);
}

#[test]
fn initial_scroll_map_dispatches_all_big_and_small_directions() {
    for small in [false, true] {
        for (direction, axis, count) in [
            (1, MapStripeAxis::X, 8),
            (2, MapStripeAxis::X, 7),
            (4, MapStripeAxis::Y, 8),
            (8, MapStripeAxis::Y, 7),
        ] {
            let mut data = assets();
            data.map_is_small[0] = u8::from(small);
            let mut bytes = GameState::default();
            let mut game = Game::new(&mut bytes);
            game.strip_mut().source = 0x1234;
            game.strip_mut().target = 5;
            game.strip_mut().position = 6;
            at::put_low(direction, &mut game.area_mut().scrolls_towards);
            let mut call = None;
            assert!(create_initial_new_screen_map_to_scroll(
                &mut game,
                &data,
                |_, got_axis, got_count| call = Some((got_axis, got_count))
            ));
            assert_eq!(call, Some((axis, count)));
        }
    }

    let mut data = assets();
    data.map_is_small[0] = 1;
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    game.strip_mut().source = 0x1234;
    game.strip_mut().target = 5;
    game.strip_mut().position = 6;
    at::put_low(8, &mut game.area_mut().scrolls_towards);
    assert!(create_initial_new_screen_map_to_scroll(
        &mut game,
        &data,
        |_, _, _| {}
    ));
    assert_eq!(game.room().barriers, 0xb34);
    assert_eq!(game.strip().other_target, 5);
    assert_eq!(game.strip().other_position, 10);
    assert_eq!(game.strip().source, 0x1390);
    assert_eq!(game.strip().target, 0);
    assert_eq!(game.strip().position, 31);
}

#[test]
fn horizontal_and_vertical_stripe_buffers_match_interleaved_canvas_layout() {
    let mut data = assets();
    data.map16 = (0..32u16)
        .flat_map(|tile| [tile * 4, tile * 4 + 1, tile * 4 + 2, tile * 4 + 3])
        .collect();
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    for index in 0..32 {
        game.tiles_mut().words[index * 64] = index as u16;
    }
    at::put_low(1, &mut game.area_mut().scrolls_towards);
    game.strip_mut().source = 0x3d0;
    assert_eq!(buffer_and_build_map16_stripes_x(&mut game, &data, 0), 264);
    assert_eq!(game.edits().strip_word(0), 0);
    assert_eq!(game.edits().strip_word(66), 1);
    assert_eq!(game.edits().strip_word(2), 0);
    assert_eq!(game.edits().strip_word(68), 1);
    assert_eq!(game.edits().strip_word(4), 2);
    assert_eq!(game.edits().strip_word(70), 3);

    for index in 0..32 {
        game.tiles_mut().words[index] = index as u16;
    }
    at::put_low(4, &mut game.area_mut().scrolls_towards);
    game.strip_mut().source = 0xf410;
    assert_eq!(buffer_and_build_map16_stripes_y(&mut game, &data, 0), 260);
    assert_eq!(game.edits().strip_word(0), 0);
    assert_eq!(game.edits().strip_word(2), 0);
    assert_eq!(game.edits().strip_word(4), 1);
    assert_eq!(game.edits().strip_word(64 + 2), 2);
    assert_eq!(game.edits().strip_word(66 + 2), 3);
}

#[test]
fn transition_and_initial_stripe_wrappers_update_offsets_after_build() {
    let mut data = assets();
    data.map16 = (0..32u16)
        .flat_map(|tile| [tile * 4, tile * 4 + 1, tile * 4 + 2, tile * 4 + 3])
        .collect();
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    for index in 0..32 {
        game.tiles_mut().words[index * 64] = index as u16;
    }
    at::put_low(1, &mut game.area_mut().scrolls_towards);
    game.strip_mut().source = 0x3d0;
    transition_scroll_and_load_map(&mut game, &data);
    assert_eq!(game.edits().strip_word(0), 0x8040);
    assert_eq!(game.strip().source, 0x3d2);
    assert_eq!(game.strip().target, 1);
    assert_eq!(game.display().pending_picture_job, 3);
    assert_eq!(game.edits().strip_word(2 + 264), 0xffff);
    assert_eq!(game.edits().strip_word(2 + 266), 0xffff);

    game.strip_mut().source = 0x410;
    game.strip_mut().target = 0;
    game.strip_mut().position = 0;
    trigger_and_finish_map_load_stripe(&mut game, &data, MapStripeAxis::Y, 2);
    assert_eq!(game.area().scrolls_towards.to_le_bytes()[0], 8);
    assert_eq!(game.strip().source, 0x310);
    assert_eq!(game.strip().position, 30);
    assert_eq!(game.edits().strip_word(0), 0x80);
}

#[test]
fn incremental_map_scroll_honors_boundaries_and_diagonal_direction_bits() {
    let mut data = assets();
    data.map_is_small[0] = 1;
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    game.strip_mut().source = 0x80;
    game.strip_mut().position = 0;
    at::put_low(8, &mut game.area_mut().scrolls_towards);
    handle_map_scroll(&mut game, &data);
    assert_eq!(game.strip().source, 0);
    assert_eq!(game.strip().position, 31);
    assert_eq!(game.area().scrolls_towards.to_le_bytes()[0], 0);
    assert_eq!(game.edits().strip_word(0), 0xffff);

    game.strip_mut().source = 0x1700;
    game.strip_mut().position = 7;
    at::put_low(5, &mut game.area_mut().scrolls_towards);
    handle_map_scroll(&mut game, &data);
    assert_eq!(game.strip().source, 0x1780);
    assert_eq!(game.strip().position, 8);
    assert_eq!(game.area().scrolls_towards.to_le_bytes()[0], 1);
    assert_eq!(game.area().transition, 1);

    game.strip_mut().source = 0;
    at::put_low(8, &mut game.area_mut().scrolls_towards);
    handle_map_scroll(&mut game, &data);
    assert_eq!(game.strip().source, 0);
}

#[test]
fn camera_boundary_step_updates_axis_accumulator_and_transition_bit() {
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    game.camera_mut().back_x = 100;
    game.camera_mut().bounds_y[0] = 200;
    game.camera_mut().follow_y_high = 50;
    game.camera_mut().since_strip[0] = 15;
    assert_eq!(camera_boundary_check(&mut game, 0, 0, 1, 0), 1);
    assert_eq!(game.camera().back_x, 101);
    assert_eq!(game.camera().follow_y_high, 51);
    assert_eq!(game.camera().follow_y_low, 53);
    assert_eq!(game.camera().since_strip[0], 0);
    assert_eq!(game.area().scrolls_towards, 8);

    game.camera_mut().back_x = 200;
    game.camera_mut().since_strip[0] = 0x1234;
    game.camera_mut().since_strip[1] = 0x5678;
    assert_eq!(camera_boundary_check(&mut game, 0, 0, -1, 0), 0);
    assert_eq!(game.camera().since_strip[0], 0);
    assert_eq!(game.camera().since_strip[1], 0);
}

#[test]
fn camera_scroll_accumulates_pixels_and_half_speed_bg1_motion() {
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    game.hero_mut().y = 100;
    game.hero_mut().step_y = 2;
    game.camera_mut().follow_y_high = 50;
    game.camera_mut().back_y = 100;
    game.camera_mut().bounds_y[1] = 200;
    game.camera_mut().front_y = 10;

    operate_camera_scroll(&mut game);

    assert_eq!(game.camera().back_y, 102);
    assert_eq!(game.camera().follow_y_high, 52);
    assert_eq!(game.camera().follow_y_low, 54);
    assert_eq!(game.camera().last_step, [2, 0]);
    assert_eq!(game.camera().front_y, 11);
    assert_eq!(game.camera().front_y_fraction, 0);
}

#[test]
fn camera_scroll_preserves_negative_half_pixel_carry() {
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    game.hero_mut().x = 8;
    game.hero_mut().step_x = -1;
    game.camera_mut().follow_x_low = 50;
    game.camera_mut().back_x = 100;
    game.camera_mut().bounds_y[2] = 200;
    game.camera_mut().front_x = 10;

    operate_camera_scroll(&mut game);

    assert_eq!(game.camera().back_x, 99);
    assert_eq!(game.camera().last_step[1], 0xff);
    assert_eq!(game.room().star_switches[0], 0xff);
    assert_eq!(game.camera().front_x, 9);
    assert_eq!(game.camera().front_x_fraction, 0x8000);
}

#[test]
fn finalize_entry_moves_link_then_restores_modules_music_and_camera() {
    use std::cell::RefCell;

    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    let data = assets();
    at::put_low(3, &mut game.area_mut().transition_direction);
    game.hero_mut().x = 0x0e;
    game.scene_mut().step = 9;
    game.scene_mut().substep = 4;
    at::put_low(2, &mut game.area_mut().number);
    game.outdoors_mut().music[2] = 0x9a;
    game.sounds_mut().playing = 0xf1;

    let calls = RefCell::new(Vec::new());
    finalize_entry_onto_screen(
        &mut game,
        &data,
        |_| calls.borrow_mut().push(1),
        |_| calls.borrow_mut().push(2),
    );

    assert_eq!(game.hero().x, 0x10);
    assert_eq!(game.scene().step, 0);
    assert_eq!(game.scene().substep, 0);
    assert_eq!(game.sounds().ambient, 9);
    assert_eq!(game.sounds().song, 0x0a);
    assert_eq!(*calls.borrow(), [1, 2]);
}

#[test]
fn func1f_moves_one_pixel_and_completes_the_countdown() {
    use std::cell::RefCell;

    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    at::put_low(2, &mut game.area_mut().transition_direction);
    game.hero_mut().x = 0x100;
    game.area_mut().transition_timer = 1;
    game.scene_mut().module = 3;
    game.scene_mut().step = 4;
    game.scene_mut().substep = 5;
    let calls = RefCell::new(Vec::new());

    overworld_func1f(
        &mut game,
        |_| calls.borrow_mut().push(1),
        |_| calls.borrow_mut().push(2),
    );

    assert_eq!(game.hero().x, 0xff);
    assert_eq!(game.hero().step_x, -1);
    assert_eq!(game.scene().module, 9);
    assert_eq!(game.scene().step, 0);
    assert_eq!(game.scene().substep, 0);
    assert_eq!(*calls.borrow(), [1, 2]);
}

#[test]
fn powder_secret_adjustment_only_changes_state_for_the_powder_bit() {
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    game.ground_mut().secret = 0x1234;
    adjust_secret_for_powder(&mut game);
    assert_eq!(game.ground().secret, 0x1234);
    game.hero_mut().item_in_hand = 0x40;
    adjust_secret_for_powder(&mut game);
    assert_eq!(game.ground().secret, 4);
}

#[test]
fn secret_reveal_preserves_chime_event_and_powder_rules() {
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    let mut data = assets();
    data.secrets = vec![0x34, 0x12, 0x82, 0xff, 0xff];
    game.area_mut().number = 2;
    assert_eq!(reveal_secret(&mut game, &data, 0x1234), 0x212);
    assert_eq!(game.ground().secret.to_le_bytes()[0], 0xff);
    assert_eq!(game.sounds().effect_b, 0x1b);

    game.sounds_mut().effect_b = 0;
    game.history_mut().screens[2] = 2;
    game.settings_mut().features = 0x1000;
    game.hero_mut().item_in_hand = 0x40;
    assert_eq!(reveal_secret(&mut game, &data, 0x1234), 0x212);
    assert_eq!(game.ground().secret.to_le_bytes()[0], 4);
    assert_eq!(game.sounds().effect_b, 0x1b);

    data.secrets[2] = 5;
    game.hero_mut().item_in_hand = 0;
    assert_eq!(reveal_secret(&mut game, &data, 0x1234), 0);
    assert_eq!(game.ground().secret.to_le_bytes()[0], 5);
}

#[test]
fn bomb_tile_replaces_bush_and_spawns_smashed_terrain() {
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    let mut data = assets();
    data.map16.resize(0xdc9 * 4, 0);
    game.area_mut().mask_x = 0x3f;
    game.area_mut().mask_y = 0x3f0;
    game.tiles_mut().words[1] = 0x36;
    let mut spawned = None;
    bomb_tile(&mut game, &data, 16, 0, |_, kind, x, y| {
        spawned = Some((kind, x, y));
    });
    assert_eq!(game.tiles().words[1], 0xdc7);
    assert_eq!(game.room().remembered_tiles_end, 2);
    assert_eq!(game.lists().change(0), (2, 0xdc7));
    assert_eq!(spawned, Some((2, 16, 0)));
    assert_eq!(game.display().pending_map_stripes, 1);
}

#[test]
fn mirror_bonk_restore_replays_every_memorized_map16_change() {
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    game.room_mut().remembered_tiles_end = 4;
    game.lists_mut().remember_change(0, 0x20, 0x1234);
    game.lists_mut().remember_change(1, 0x42, 0xabcd);
    recover_mirror_bonk_changed_tiles(&mut game);
    assert_eq!(game.tiles().words[0x10], 0x1234);
    assert_eq!(game.tiles().words[0x21], 0xabcd);
}

#[test]
fn enemy_damage_subclasses_expand_high_nibble_then_low_nibble() {
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    let mut data = assets();
    data.enemy_damage[0] = 0xa5;
    data.enemy_damage[1] = 0x3c;
    data.enemy_damage[0x7ff] = 0xe1;
    decompress_enemy_damage_subclasses(&mut game, &data);
    assert_eq!(game.picture_store().unpacked[..2], [0xa5, 0x3c]);
    assert_eq!(game.cast().damage_classes[0][..4], [0xa, 5, 3, 0xc]);
    assert_eq!(game.cast().damage_classes[255][14..], [0xe, 1]);
}

#[test]
fn camera_boundaries_use_area_origin_and_small_or_big_extents() {
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    set_camera_boundaries(&mut game, false, 18);
    assert_eq!(game.camera().bounds_y, [0x400, 0x51e, 0x400, 0x500]);
    assert_eq!(game.camera().targets[0], 0x320);
    assert_eq!(game.camera().targets[1], 0x600);
    assert_eq!(game.camera().targets[2], 0x300);
    assert_eq!(game.camera().targets[3], 0x600);

    set_camera_boundaries(&mut game, true, 58);
    assert_eq!(game.camera().bounds_y[0], 0xe00);
    assert_eq!(game.camera().bounds_y[1], 0x111e);
    assert_eq!(game.camera().bounds_y[2], 0x400);
    assert_eq!(game.camera().bounds_y[3], 0x700);
}

#[test]
fn pit_damage_and_bunny_reset_keep_c_underflow_and_feature_rules() {
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    game.pack_mut().health = 4;
    take_damage_from_pit(&mut game);
    assert_eq!(game.hero().hidden, 12);
    assert_eq!(game.scene().step, 42);
    assert_eq!(game.pack().health, 0);
    game.scene_mut().indoors = 1;
    game.pack_mut().health = 0x20;
    take_damage_from_pit(&mut game);
    assert_eq!(game.scene().step, 20);
    assert_eq!(game.pack().health, 0x18);

    game.pack_mut().moon_pearl = 1;
    game.hero_mut().is_bunny = 1;
    game.hero_mut().looks_like_bunny = 1;
    game.hero_mut().is_running = 1;
    game.settings_mut().features = 4;
    adjust_link_bunny_status(&mut game);
    assert_eq!(game.hero().is_bunny, 0);
    assert_eq!(game.hero().looks_like_bunny, 0);
    assert_eq!(game.hero().is_running, 0);
}

#[test]
fn drowning_recovery_restores_cached_state_and_enters_death_module() {
    use std::cell::RefCell;

    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    game.returns_mut().checkpoint.y = 0x1234;
    game.returns_mut().checkpoint.x = 0x5678;
    for offset in (0..8).step_by(2) {
        game.returns_mut().checkpoint.bounds[offset / 2] = 0x100 + offset as u16;
        game.returns_mut().checkpoint.targets[offset / 2] = 0x200 + offset as u16;
    }
    game.camera_mut().follow_y_low = 0x300;
    game.camera_mut().follow_x_low = 0x400;
    let point = &mut game.returns_mut().checkpoint;
    (point.is_wide, point.is_tall) = (0x21, 0x43);
    (point.quadrant_x, point.quadrant_y) = (0x65, 0x87);
    (point.facing, point.layer, point.collision_layer) = (8, 7, 6);
    (point.in_doorway, point.floor) = (5, 4);
    game.display_mut().visible_layers = 0x15;
    game.display_mut().blend_layers = 0x16;
    game.scene_mut().module = 9;
    game.pack_mut().health = 0;
    let calls = RefCell::new(Vec::new());

    recover_position_after_drowning(
        &mut game,
        |_| calls.borrow_mut().push(1),
        |_| calls.borrow_mut().push(2),
        |_| calls.borrow_mut().push(3),
    );

    assert_eq!(game.hero().y, 0x1234);
    assert_eq!(game.hero().x, 0x5678);
    assert_eq!(game.camera().bounds_y[0], 0x100);
    assert_eq!(game.camera().bounds_y[2], 0x102);
    assert_eq!(game.camera().bounds_x[0], 0x104);
    assert_eq!(game.camera().bounds_x[2], 0x106);
    assert_eq!(game.camera().follow_y_high, 0x2fe);
    assert_eq!(game.camera().follow_x_high, 0x3fe);
    assert_eq!(game.get_u16(at::QUADRANT_FULLSIZE_X), 0x4321);
    assert_eq!(game.get_u16(at::LINK_QUADRANT_X), 0x8765);
    assert_eq!(*calls.borrow(), [1, 2, 3]);
    assert_eq!(game.returns().covered.visible_layers, 0x15);
    assert_eq!(game.returns().covered.blend_layers, 0x16);
    assert_eq!(game.scene().interrupted, 9);
    assert_eq!(game.scene().module, 18);
    assert_eq!(game.scene().step, 1);
    assert_eq!(game.hero().blinks_for, 0);
}

#[test]
fn directional_stripe_wrappers_preserve_c_boundary_behavior() {
    let mut data = assets();
    data.map16.resize(0x4000, 0);
    data.map_is_small[0] = 1;
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    game.strip_mut().source = 0x80;
    game.strip_mut().position = 5;
    let destination = check_for_newly_loaded_map_areas_north(&mut game, &data, 0);
    assert_eq!(destination, 0);
    assert_eq!(game.strip().source, 0);
    assert_eq!(game.strip().position, 4);

    // Once already at the northern boundary the C helper returns without
    // touching either the destination or scroll state.
    let destination = check_for_newly_loaded_map_areas_north(&mut game, &data, 6);
    assert_eq!(destination, 6);
    assert_eq!(game.strip().source, 0);
    assert_eq!(game.strip().position, 4);
}
