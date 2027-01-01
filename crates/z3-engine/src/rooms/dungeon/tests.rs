use super::*;

struct Hooks;
impl DungeonHooks for Hooks {}

struct AssetHooks {
    words: [u16; 1024],
}

impl DungeonHooks for AssetHooks {
    fn dungeon_object_data(&self, word_offset: usize) -> &[u16] {
        &self.words[word_offset..]
    }
}

struct LargeAssetHooks {
    words: Vec<u16>,
}

impl DungeonHooks for LargeAssetHooks {
    fn dungeon_object_data(&self, word_offset: usize) -> &[u16] {
        &self.words[word_offset..]
    }
}

struct AttributeHooks;
impl DungeonHooks for AttributeHooks {
    fn dungeon_tile_attribute(&self, _game: &Game<'_>, tile: usize) -> u8 {
        [0x12, 0x20][tile]
    }
}

#[derive(Default)]
struct RuntimeHooks {
    overworld_bombs: Vec<(u16, u16)>,
    landings: usize,
    filters: usize,
    mosaics: usize,
}

impl DungeonHooks for RuntimeHooks {
    fn overworld_bomb_tiles_32x32(&mut self, _game: &mut Game<'_>, x: u16, y: u16) {
        self.overworld_bombs.push((x, y));
    }
    fn handle_dungeon_landing_from_pit(&mut self, _game: &mut Game<'_>) {
        self.landings += 1;
    }
    fn apply_palette_filter_bounce(&mut self, _game: &mut Game<'_>) {
        self.filters += 1;
    }
    fn conditional_mosaic_control(&mut self, _game: &mut Game<'_>) {
        self.mosaics += 1;
    }
}

#[test]
fn all_object_parser_switches_to_door_stream_at_fff0() {
    let mut bytes = GameState::default();
    let mut hooks = Hooks;
    let mut dungeon = Dungeon::new(&mut bytes, &mut hooks);
    dungeon.room_draw_draw_all_objects(&[0xf0, 0xff, 0xff, 0xff]);
    assert_eq!(dungeon.game.room().read_at, 2);
    assert_eq!(
        (
            dungeon.game.room().object_width,
            dungeon.game.room().object_height
        ),
        (0, 0)
    );
}

#[test]
fn bombs_delegate_outdoors_without_touching_dungeon_state() {
    let mut bytes = GameState::default();
    let mut hooks = RuntimeHooks::default();
    {
        let mut dungeon = Dungeon::new(&mut bytes, &mut hooks);
        dungeon.game.scene_mut().module = 9;
        dungeon.bomb_check_for_destructibles(0x123, 0x456, 2);
        assert_eq!(dungeon.game.scene().step, 0);
    }
    assert_eq!(hooks.overworld_bombs, [(0x123, 0x456)]);
}

#[test]
fn warp_dispatch_uses_exact_state_one_mosaic_filter_pair() {
    let mut bytes = GameState::default();
    let mut hooks = RuntimeHooks::default();
    {
        let mut dungeon = Dungeon::new(&mut bytes, &mut hooks);
        dungeon.game.scene_mut().substep = 1;
        dungeon.module07_15_warp_pad();
        assert_eq!(dungeon.game.scene().substep, 1);
    }
    assert_eq!((hooks.mosaics, hooks.filters), (1, 1));
}

#[test]
fn falling_entrance_state_four_falls_through_to_landing() {
    let mut bytes = GameState::default();
    let mut hooks = RuntimeHooks::default();
    {
        let mut dungeon = Dungeon::new(&mut bytes, &mut hooks);
        dungeon.game.scene_mut().substep = 4;
        dungeon.game.display_mut().brightness = 13;
        dungeon.game.scene_mut().step = 1;
        dungeon.module11_dungeon_falling_entrance();
        assert_eq!(dungeon.game.display().brightness, 14);
    }
    assert_eq!(hooks.landings, 1);
}

#[test]
fn subtype1_ceiling_draws_one_rightward_2x2_unit() {
    let mut bytes = GameState::default();
    let mut hooks = AssetHooks { words: [0; 1024] };
    hooks.words[0x3d8 / 2..0x3d8 / 2 + 4].copy_from_slice(&[1, 2, 3, 4]);
    let mut dungeon = Dungeon::new(&mut bytes, &mut hooks);
    dungeon.game.room_mut().object_width = 0;
    dungeon.game.room_mut().object_height = 1;
    dungeon.load_type1_object_subtype1(0x00, 0, 0);
    assert_eq!(dungeon.game.tiles().words[0], 1);
    assert_eq!(dungeon.game.tiles().words[xy(0, 1)], 2);
    assert_eq!(dungeon.game.tiles().words[1], 3);
    assert_eq!(dungeon.game.tiles().words[xy(1, 1)], 4);
}

#[test]
fn subtype1_low_wall_mirrors_tiles_to_both_backgrounds() {
    let mut bytes = GameState::default();
    let mut hooks = AssetHooks { words: [0; 1024] };
    hooks.words[0x328 / 2..0x328 / 2 + 8].copy_from_slice(&[10, 11, 12, 13, 14, 15, 16, 17]);
    let mut dungeon = Dungeon::new(&mut bytes, &mut hooks);
    dungeon.game.room_mut().object_width = 0;
    dungeon.game.room_mut().object_height = 0;
    dungeon.load_type1_object_subtype1(0x03, 0, 9);
    for x in 0..2 {
        for y in 0..4 {
            let offset = 9 + xy(x, y);
            let expected = 10 + (x * 4 + y) as u16;
            assert_eq!(dungeon.game.tiles().words[Tiles::FRONT + offset], expected);
            assert_eq!(dungeon.game.tiles().words[offset], expected);
        }
    }
}

#[test]
fn subtype1_edge_preserves_protected_first_tile() {
    let mut bytes = GameState::default();
    let mut hooks = AssetHooks { words: [0; 1024] };
    hooks.words[0x63c / 2..0x63c / 2 + 3].copy_from_slice(&[20, 21, 22]);
    let mut dungeon = Dungeon::new(&mut bytes, &mut hooks);
    dungeon.game.room_mut().object_width = 0;
    dungeon.game.room_mut().object_height = 0;
    dungeon.game.tiles_mut().words[0] = 0x1db;
    dungeon.load_type1_object_subtype1(0x23, 0, 0);
    assert_eq!(dungeon.game.tiles().words[0], 0x1db);
    assert_eq!(dungeon.game.tiles().words[1], 21);
    assert_eq!(dungeon.game.tiles().words[2], 22);
}

#[test]
fn subtype3_closed_water_face_switches_to_open_asset_from_saved_room_state() {
    let mut bytes = GameState::default();
    let mut hooks = LargeAssetHooks {
        words: vec![0; 0x1800],
    };
    for (index, word) in hooks.words[0x1614 / 2..0x1614 / 2 + 12]
        .iter_mut()
        .enumerate()
    {
        *word = 0x100 + index as u16;
    }
    for (index, word) in hooks.words[0x162c / 2..0x162c / 2 + 20]
        .iter_mut()
        .enumerate()
    {
        *word = 0x200 + index as u16;
    }
    let mut dungeon = Dungeon::new(&mut bytes, &mut hooks);
    dungeon.game.room_mut().tags[0x1] = 27;
    dungeon.game.room_mut().number = 3;
    dungeon.game.history_mut().rooms[3] = 0x100;
    dungeon.game.room_mut().water_basin = 0xbeef;
    dungeon.load_type1_object_subtype3(0x00, 0, 0x123);
    assert_eq!(dungeon.game.tiles().words[0], 0x200);
    assert_eq!(dungeon.game.tiles().words[xy(3, 4)], 0x213);
    assert_eq!(dungeon.game.room().water_basin, 0xbeef);
}

#[test]
fn subtype3_chest_keeps_location_when_tag_blocks_drawing() {
    let mut bytes = GameState::default();
    let mut hooks = LargeAssetHooks {
        words: vec![0; 0x1800],
    };
    hooks.words[0x149c / 2..0x149c / 2 + 4].copy_from_slice(&[1, 2, 3, 4]);
    let mut dungeon = Dungeon::new(&mut bytes, &mut hooks);
    dungeon.game.room_mut().tags[0] = 0x27;
    dungeon.game.sequence_mut().rows[0] = 0x4000;
    dungeon.load_type1_object_subtype3(0x19, 0, 0x20);
    assert_eq!(dungeon.game.room().chests_end, 2);
    assert_eq!(dungeon.game.room().big_locks_end, 2);
    assert_eq!(dungeon.game.room().chest_places[0], 0x2040);
    assert_eq!(dungeon.game.room().tags[0], 0x27);
    assert_eq!(dungeon.game.tiles().words[0], 0);
}

#[test]
fn subtype3_lower_up_stairs_propagate_counters_and_prioritize_row_above() {
    let mut bytes = GameState::default();
    let mut hooks = LargeAssetHooks {
        words: vec![0; 0x1800],
    };
    for (index, word) in hooks.words[0x1228 / 2..0x1228 / 2 + 16]
        .iter_mut()
        .enumerate()
    {
        *word = 0x300 + index as u16;
    }
    let mut dungeon = Dungeon::new(&mut bytes, &mut hooks);
    dungeon.game.sequence_mut().rows[0] = 0x4000;
    dungeon.game.stairs_mut().ends[StairKind::UpStraightNorth as usize] = 4;
    for row in 0..4 {
        dungeon.set_bg2(0x40 + xy(0, row), 0x123);
    }
    dungeon.load_type1_object_subtype3(0x26, Tiles::FRONT + 0x140, 0x140);
    assert_eq!(dungeon.game.stairs().places[2], 0x1140);
    assert_eq!(dungeon.game.stairs().ends, [0, 0, 0, 6, 6, 6, 6, 6, 6, 6]);
    assert_eq!(dungeon.game.tiles().words[Tiles::FRONT + 0x140], 0x300);
    assert_eq!(dungeon.game.tiles().words[0x140], 0x300);
    assert_eq!(dungeon.game.tiles().words[0x40 + xy(0, 3)], 0x2123);
}

#[test]
fn subtype3_large_bg1_object_uses_column_major_source_and_trim() {
    let mut bytes = GameState::default();
    let mut hooks = LargeAssetHooks {
        words: vec![0; 0x1800],
    };
    for (index, word) in hooks.words[0x20f6 / 2..0x20f6 / 2 + 242]
        .iter_mut()
        .enumerate()
    {
        *word = index as u16 + 1;
    }
    hooks.words[0x22da / 2..0x22da / 2 + 6].copy_from_slice(&[0xa0, 0xa1, 0xa2, 0xb0, 0xb1, 0xb2]);
    let mut dungeon = Dungeon::new(&mut bytes, &mut hooks);
    dungeon.load_type1_object_subtype3(0x62, Tiles::FRONT, 0);
    assert_eq!(dungeon.game.tiles().words[Tiles::FRONT + xy(0, 10)], 11);
    assert_eq!(dungeon.game.tiles().words[Tiles::FRONT + xy(21, 10)], 242);
    assert_eq!(dungeon.game.tiles().words[Tiles::FRONT + xy(11, 11)], 0xa2);
    assert_eq!(dungeon.game.tiles().words[Tiles::FRONT + xy(11, 12)], 0xb2);
}

#[test]
fn object_draw_5x4_uses_sixty_four_word_rows() {
    let mut bytes = GameState::default();
    let mut hooks = Hooks;
    let mut dungeon = Dungeon::new(&mut bytes, &mut hooks);
    let src = core::array::from_fn::<_, 20, _>(|i| 0x1000 + i as u16);
    dungeon.object_draw_5x4(&src, 0);
    assert_eq!(dungeon.game.tiles().words[0], 0x1000);
    assert_eq!(dungeon.game.tiles().words[3], 0x1003);
    assert_eq!(dungeon.game.tiles().words[xy(0, 4)], 0x1010);
    assert_eq!(dungeon.game.tiles().words[xy(3, 4)], 0x1013);
}

#[test]
fn both_background_draw_writes_identical_words() {
    let mut bytes = GameState::default();
    let mut hooks = Hooks;
    let mut dungeon = Dungeon::new(&mut bytes, &mut hooks);
    dungeon.object_draw_4x2_both_bgs(&[1, 2, 3, 4, 5, 6, 7, 8], 9);
    for row in 0..2 {
        for column in 0..4 {
            let offset = 9 + xy(column, row);
            assert_eq!(
                dungeon.game.tiles().words[Tiles::FRONT + offset],
                dungeon.game.tiles().words[offset]
            );
            assert_eq!(
                dungeon.game.tiles().words[Tiles::FRONT + offset],
                (row * 4 + column + 1) as u16
            );
        }
    }
}

#[test]
fn chest_platform_preserves_postincrement_destination_quirk() {
    let mut bytes = GameState::default();
    let mut hooks = Hooks;
    let mut dungeon = Dungeon::new(&mut bytes, &mut hooks);
    at::put_low(2, &mut dungeon.game.room_mut().object_width);
    let mut src = [0; 19];
    src[0] = 1;
    src[3] = 2;
    src[6] = 3;
    src[9] = 4;
    src[12] = 5;
    src[15] = 6;
    src[18] = 7;
    dungeon.object_chest_platform_helper(&src, 0);
    for (offset, expected) in [
        (0, 1),
        (1, 2),
        (2, 2),
        (3, 3),
        (4, 4),
        (8, 5),
        (9, 6),
        (10, 6),
        (11, 7),
    ] {
        assert_eq!(dungeon.game.tiles().words[offset], expected);
    }
}

#[test]
fn many_32x32_blocks_repeat_the_source_two_rows_vertically() {
    let mut bytes = GameState::default();
    let mut hooks = Hooks;
    let mut dungeon = Dungeon::new(&mut bytes, &mut hooks);
    dungeon.room_draw_a_many_32x32_blocks(2, &[1, 2, 3, 4, 5, 6, 7, 8], Tiles::FRONT);
    for row in 0..4 {
        for column in 0..8 {
            assert_eq!(
                dungeon.game.tiles().words[Tiles::FRONT + xy(column, row)],
                [1, 2, 3, 4, 5, 6, 7, 8][(row & 1) * 4 + (column & 3)]
            );
        }
    }
}

#[test]
fn store_2x2_builds_four_canvas_packets_and_parallel_attributes() {
    let mut bytes = GameState::default();
    let mut hooks = Hooks;
    let mut dungeon = Dungeon::new(&mut bytes, &mut hooks);
    dungeon.dungeon_store_2x2(0x83, [0x1111, 0x2222, 0x3333, 0x4444], 0x8e);
    for (i, position) in [0x83u16, 0xc3, 0x84, 0xc4].into_iter().enumerate() {
        assert_eq!(
            dungeon.game.edits().word(i * 6),
            Dungeon::<Hooks>::dungeon_map_canvas_addr(position)
        );
        assert_eq!(dungeon.game.edits().word(0x2 + i * 6), 0x100);
        assert_eq!(dungeon.game.tiles().kinds[usize::from(position)], 0x8e);
    }
    assert_eq!(dungeon.game.edits().word(0x18), 0xffff);
    assert_eq!(dungeon.game.edits().length(), 24);
    assert_eq!(dungeon.game.display().pending_map_stripes, 1);
}

#[test]
fn room_bounds_helpers_use_wrapping_original_words() {
    let mut bounds = RoomBounds {
        a0: 0xff80,
        b0: 0x100,
        a1: 0x80,
        b1: 0xffff,
    };
    Dungeon::<Hooks>::room_bounds_add_a(&mut bounds);
    Dungeon::<Hooks>::room_bounds_sub_b(&mut bounds);
    assert_eq!(
        bounds,
        RoomBounds {
            a0: 0x80,
            b0: 0xff00,
            a1: 0x180,
            b1: 0xfdff
        }
    );
}

#[test]
fn object_hole_overwrites_fill_with_rom_edges() {
    let mut bytes = GameState::default();
    let mut hooks = AssetHooks { words: [0; 1024] };
    hooks.words[0x63c / 2..0x63c / 2 + 6].copy_from_slice(&[10, 11, 12, 13, 14, 15]);
    hooks.words[0x648 / 2..0x648 / 2 + 2].copy_from_slice(&[16, 17]);
    let mut dungeon = Dungeon::new(&mut bytes, &mut hooks);
    dungeon.game.room_mut().object_width = 0;
    dungeon.game.room_mut().object_height = 0;
    dungeon.object_hole(&[9], 0);
    assert_eq!(dungeon.game.room().object_width, 4);
    assert_eq!(dungeon.game.tiles().words[xy(0, 0)], 10);
    assert_eq!(dungeon.game.tiles().words[xy(3, 0)], 12);
    assert_eq!(dungeon.game.tiles().words[xy(0, 3)], 13);
    assert_eq!(dungeon.game.tiles().words[xy(3, 3)], 15);
    assert_eq!(dungeon.game.tiles().words[xy(0, 1)], 16);
    assert_eq!(dungeon.game.tiles().words[xy(3, 2)], 17);
    assert_eq!(dungeon.game.tiles().words[xy(1, 1)], 9);
}

#[test]
fn moved_wall_saved_state_clears_matching_tag_and_collision() {
    let mut bytes = GameState::default();
    let mut hooks = Hooks;
    let mut dungeon = Dungeon::new(&mut bytes, &mut hooks);
    dungeon.game.room_mut().tags[0x1] = 0x1e;
    dungeon.game.room_mut().progress = 0x800;
    dungeon.game.room_mut().collision = 7;
    dungeon.game.room_mut().back_layer = 9;
    assert!(!dungeon.room_draw_check_if_wall_is_moved());
    assert_eq!(dungeon.game.room().tags[0x1], 0);
    assert_eq!(dungeon.game.room().collision, 0);
    assert_eq!(dungeon.game.room().back_layer, 0);
}

#[test]
fn visited_quadrant_uses_packed_layout_index_and_persists_it() {
    let mut bytes = GameState::default();
    let mut hooks = Hooks;
    let mut dungeon = Dungeon::new(&mut bytes, &mut hooks);
    dungeon.game.room_mut().number = 3;
    dungeon.game.room_mut().is_wide = 2;
    dungeon.game.room_mut().is_tall = 2;
    dungeon.game.room_mut().quadrant_x = 1;
    dungeon.game.room_mut().quadrant_y = 0;
    dungeon.game.room_mut().quadrants_visited = 0x20;
    dungeon.game.history_mut().rooms[3] = 0x100;
    dungeon.set_and_save_visited_quadrant_flags();
    assert_eq!(dungeon.game.room().quadrants_visited, 0x2f);
    assert_eq!(dungeon.game.history().rooms[3], 0x12f);
}

#[test]
fn door_graphics_remaps_only_when_the_raw_door_mask_is_open() {
    let mut bytes = GameState::default();
    let mut hooks = Hooks;
    let mut dungeon = Dungeon::new(&mut bytes, &mut hooks);
    dungeon.game.doors_mut().kinds[2] = 0x0144;
    assert_eq!(dungeon.get_door_graphics_index(2, 2), 0x44);
    dungeon.game.room_mut().open_doors_around = UPPER_BITMASKS[2];
    assert_eq!(dungeon.get_door_graphics_index(2, 2), 0x58);
}

#[test]
fn basic_attributes_copy_flip_bits_only_for_directional_attributes() {
    let mut bytes = GameState::default();
    let mut hooks = AttributeHooks;
    let mut dungeon = Dungeon::new(&mut bytes, &mut hooks);
    dungeon.game.tiles_mut().words[0] = 0x8000;
    dungeon.game.tiles_mut().words[1] = 0x4001;
    dungeon.dungeon_load_basic_attribute_full(1);
    assert_eq!(dungeon.game.tiles().kinds[0], 0x12 | 2);
    assert_eq!(dungeon.game.tiles().kinds[0x1], 0x20);
    assert_eq!(dungeon.game.room().object_width, 4);
    assert_eq!(dungeon.game.room().object_height, 2);
}

#[test]
fn door_flagging_preserves_remap_trapdoor_and_invisible_paths() {
    let mut bytes = GameState::default();
    let mut hooks = Hooks;
    let mut dungeon = Dungeon::new(&mut bytes, &mut hooks);
    dungeon.game.room_mut().open_doors_around = UPPER_BITMASKS[0];
    assert_eq!(
        dungeon.room_draw_flag_doors_and_get_final_type(3, 0x48, 0x123),
        0x58
    );
    assert_eq!(dungeon.game.doors().directions[0], 3);
    assert_eq!(dungeon.game.doors().places[0], 0x246);
    assert_eq!(dungeon.game.doors().kinds[0], 0x48);
    assert_eq!(dungeon.game.room().open_doors, UPPER_BITMASKS[0]);
    assert_eq!(dungeon.game.room().door, 2);

    dungeon.game.room_mut().trapdoors_down = 1;
    dungeon.game.room_mut().open_doors_around = UPPER_BITMASKS[1];
    assert_eq!(
        dungeon.room_draw_flag_doors_and_get_final_type(0, 68, 7),
        68
    );

    dungeon.game.room_mut().open_doors_around = 0;
    assert_eq!(dungeon.room_draw_flag_doors_and_get_final_type(2, 26, 9), 0);
    assert_eq!(dungeon.game.room().invisible_door, 0x0404);
    assert_eq!(dungeon.game.room().open_doors_around, UPPER_BITMASKS[2]);
}

#[test]
fn transition_landing_masks_attributes_and_moves_on_the_selected_axis() {
    let mut bytes = GameState::default();
    let mut hooks = Hooks;
    let mut dungeon = Dungeon::new(&mut bytes, &mut hooks);
    dungeon.game.hero_mut().y = 0x112;
    dungeon.game.hero_mut().x = 0x108;
    let position = usize::from(
        ((0x112u16.wrapping_add(12) & 0x1f8) << 3) | ((0x108u16.wrapping_add(8) & 0x1f8) >> 3),
    );
    dungeon.game.tiles_mut().kinds[position] = 0x84;
    assert_eq!(dungeon.calculate_transition_landing(), 3);
    assert_eq!(dungeon.game.hero().door_edge, 3);

    at::put_low(2, &mut dungeon.game.area_mut().transition);
    dungeon.game.hero_mut().door_edge = 0;
    dungeon.game.hero_mut().x = 0x1234;
    let completed = dungeon.dungeon_transition_move_link_out_door();
    assert_eq!(dungeon.game.hero().x, 0x1236);
    assert_eq!(completed, (0x36 & 0xfe) == STAIRCASE_TAB2[10] as u8);
}

#[test]
fn activated_water_attributes_rebuild_both_staircase_directions() {
    let mut bytes = GameState::default();
    let mut hooks = Hooks;
    let mut dungeon = Dungeon::new(&mut bytes, &mut hooks);
    dungeon.game.stairs_mut().dry_end = 2;
    dungeon.game.room_mut().wet_stairs = 2;
    dungeon.game.stairs_mut().inner_places[0] = 0x120;
    dungeon.game.stairs_mut().step_places[0] = 0x320;
    dungeon.game.scene_mut().step = 7;
    dungeon.game.scene_mut().turn_finished = 7;
    dungeon.game.scene_mut().substep = 7;
    dungeon.dungeon_set_attr_for_activated_water();
    assert_eq!(
        dungeon.game.get_u16(at::DUNG_BG2_ATTR_TABLE + 0x120),
        0x0003
    );
    assert_eq!(
        dungeon.game.get_u16(at::DUNG_BG1_ATTR_TABLE + 0x120),
        0x0a03
    );
    assert_eq!(
        dungeon
            .game
            .get_u16(at::DUNG_BG2_ATTR_TABLE + 0x320 + xy(0, 3)),
        0x0003
    );
    assert_eq!(
        dungeon
            .game
            .get_u16(at::DUNG_BG1_ATTR_TABLE + 0x320 + xy(2, 3)),
        0x030a
    );
    assert_eq!(
        (
            dungeon.game.scene().step,
            dungeon.game.scene().turn_finished,
            dungeon.game.scene().substep
        ),
        (0, 0, 0)
    );
}

#[test]
fn water_vomit_builds_four_vertical_canvas_packets_from_bg2() {
    let mut bytes = GameState::default();
    let mut hooks = Hooks;
    let mut dungeon = Dungeon::new(&mut bytes, &mut hooks);
    dungeon.game.room_mut().water_basin = 0x40;
    let source = core::array::from_fn::<_, 20, _>(|index| 0x4000 + index as u16);
    dungeon.dungeon_adjust_water_vomit(&source, 5);
    let position = 0x20 + xy(0, 2);
    assert_eq!(dungeon.game.tiles().words[position], 0x4000);
    assert_eq!(dungeon.game.tiles().words[position + xy(3, 4)], 0x4013);
    assert_eq!(
        dungeon.game.edits().word(0),
        Dungeon::<Hooks>::dungeon_map_canvas_addr(position as u16)
    );
    assert_eq!(dungeon.game.edits().word(0x2), 0x980);
    assert_eq!(dungeon.game.edits().word(0x4), 0x4000);
    assert_eq!(dungeon.game.edits().word(56), 0xffff);
    assert_eq!(dungeon.game.display().pending_map_stripes, 1);
}

#[test]
fn camera_boundary_selection_tracks_direction_and_quadrant() {
    let mut bytes = GameState::default();
    let mut hooks = Hooks;
    let mut dungeon = Dungeon::new(&mut bytes, &mut hooks);
    dungeon.game.hero_mut().direction = 1;
    dungeon.game.room_mut().quadrant_x = 1;
    dungeon.handle_edge_transition_adjust_camera_boundaries(2);
    assert_eq!(dungeon.game.area().transition.to_le_bytes()[0], 2);
    assert_eq!(
        (
            dungeon.game.camera().follow_x_low,
            dungeon.game.camera().follow_x_high
        ),
        (383, 385)
    );

    dungeon.game.hero_mut().direction = 8;
    dungeon.game.room_mut().quadrant_y = 0;
    dungeon.handle_edge_transition_adjust_camera_boundaries(3);
    assert_eq!(
        (
            dungeon.game.camera().follow_y_low,
            dungeon.game.camera().follow_y_high
        ),
        (136, 138)
    );
}

#[test]
fn falling_push_block_uses_signed_timeout_and_four_frame_cleanup() {
    let mut bytes = GameState::default();
    let mut hooks = Hooks;
    let mut dungeon = Dungeon::new(&mut bytes, &mut hooks);
    dungeon.game.movables_mut().held[0x1] = 4;
    dungeon.game.movables_mut().held[0] = 9;
    dungeon.game.movables_mut().held[0x1] = 4;
    dungeon
        .game
        .set_u8(at::DUNG_REPLACEMENT_TILE_STATE + 3 * 2, 7);
    for expected in 1..=4 {
        dungeon.game.movables_mut().fall_timer = 0;
        dungeon.push_block_handle_falling(6);
        assert_eq!(
            dungeon.game.movables().fall_step,
            if expected == 4 { 0 } else { expected }
        );
    }
    assert_eq!(
        dungeon.game.get_u8(at::DUNG_REPLACEMENT_TILE_STATE + 3 * 2),
        0
    );
    assert_eq!(dungeon.game.movables().held[0], 9);
    assert_eq!(dungeon.game.movables().held[0x1], 0);
}

#[test]
fn exploding_wall_stripes_emit_two_vertical_packets_per_column() {
    let mut bytes = GameState::default();
    let mut hooks = Hooks;
    let mut dungeon = Dungeon::new(&mut bytes, &mut hooks);
    dungeon.game.room_mut().blown_wall_step = 0;
    dungeon.game.room_mut().door = 0;
    dungeon.game.doors_mut().directions[0] = 0;
    for column in 0..3 {
        for row in 0..12 {
            dungeon.set_bg2(100 + xy(column, row), (column * 0x100 + row) as u16);
        }
    }
    dungeon.clear_and_stripe_exploding_wall(100);
    assert_eq!(
        dungeon.game.edits().strip_word(0),
        Dungeon::<Hooks>::dungeon_map_canvas_addr_no_swap(100)
    );
    assert_eq!(dungeon.game.edits().strip_word(0x2), 0xa81);
    assert_eq!(dungeon.game.edits().strip_word(0x4), 0);
    assert_eq!(dungeon.game.edits().strip_word(0x12), 5);
    assert_eq!(dungeon.game.edits().strip_word(3 * 32), 0xffff);
}
