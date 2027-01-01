use super::*;
use crate::drawing::cel::CelEnt;

struct Hooks;

impl SpriteHooks for Hooks {}

#[derive(Default)]
struct GarnishHooks {
    flash_gate: Option<u8>,
    flashes: usize,
    tile_slots: Vec<u8>,
}

impl SpriteHooks for GarnishHooks {
    fn handle_screen_flash(&mut self, game: &mut Game<'_>) {
        self.flashes += 1;
        if let Some(marker) = self.flash_gate {
            game.set_garnish_active_marker(marker);
            game.set_garnish_kind(29, 5);
            game.set_garnish_countdown(29, 1);
        }
    }

    fn dungeon_update_tilemap_with_common_tile(
        &mut self,
        game: &mut Game<'_>,
        _x: u16,
        _y: u16,
        _tile: u8,
    ) {
        self.tile_slots.push(game.cast().slot);
        game.set_garnish_active_marker(0);
        // Slot14 was already visited; slot4 has not yet been visited.
        for slot in [4, 14] {
            game.set_garnish_kind(slot, 13);
            game.set_garnish_countdown(slot, 2);
        }
        // FallingTile must read coordinates live after this callback.
        game.garnish_mut(10).set_x(12);
        game.garnish_mut(10).set_y(44);
    }
}

#[test]
fn garnish_lower_pass_keeps_live_hook_state_and_reverse_slot_order() {
    let mut bytes = GameState::default();
    let mut hooks = GarnishHooks::default();
    let mut sprite = Sprite::new(&mut bytes, &mut hooks);
    sprite.cel_reset_region_bases();
    sprite.game.set_garnish_active_marker(1);
    sprite.game.set_garnish_kind(10, 3);
    sprite.game.set_garnish_countdown(10, 31);
    sprite.garnish_execute_lower_slots();
    assert_eq!(sprite.game.garnish_active_marker(), 0);
    assert_eq!(sprite.game.garnish_countdown(4), 1);
    assert_eq!(sprite.game.garnish_countdown(14), 2);
    assert_eq!(sprite.game.cast().slot, 0);
    assert_eq!(
        cel::read(&sprite.game, 12),
        CelEnt {
            x: 16,
            y: 32,
            charnum: 0x80,
            flags: 0x30
        }
    );
    assert_eq!(hooks.tile_slots, [10]);
    assert_eq!(hooks.flashes, 0);
}

#[derive(Default)]
struct ExecutionHooks {
    random_calls: usize,
}

impl SpriteHooks for ExecutionHooks {
    fn random_u8(&mut self, _: &mut Game<'_>) -> u8 {
        self.random_calls += 1;
        3
    }
}

struct TerrainHooks;

impl SpriteHooks for TerrainHooks {
    fn throwable_scenery_flags(&self, kind: u8) -> u8 {
        [0x0c, 0x0c, 0x0c, 0, 0, 0, 0xb0, 0x08, 0xb4][usize::from(kind)]
    }
}

struct LoaderHooks;

impl SpriteHooks for LoaderHooks {
    fn dungeon_sprite_data(&self, _room: u16) -> &[u8] {
        &[1, 0x12, 0x34, 0x21, 0xff, 0, 0]
    }
    fn overworld_sprite_data(&self, _game: &Game<'_>, _area: u16) -> &[u8] {
        &[0x23, 0x45, 0x21, 0xff, 0, 0]
    }
}

#[test]
fn movement_preserves_signed_4_4_velocity_and_subpixels() {
    let mut bytes = GameState::default();
    let mut hooks = Hooks;
    let mut sprites = Sprite::new(&mut bytes, &mut hooks);
    sprites.sprite_set_x(0, 0x1234);
    sprites.game.set_sprite_subpixel_x(0, 0xf8);
    sprites.game.set_sprite_velocity_x(0, (-2i8) as u8);
    sprites.sprite_move_x(0);
    assert_eq!(sprites.sprite_get_x(0), 0x1234);
    assert_eq!(sprites.game.sprite(0).subpixel_x(), 0xd8);
    sprites.game.set_sprite_velocity_x(0, 8);
    sprites.sprite_move_x(0);
    assert_eq!(sprites.sprite_get_x(0), 0x1235);
    assert_eq!(sprites.game.sprite(0).subpixel_x(), 0x58);
}

#[test]
fn speed_projection_preserves_c_octant_and_signed_bytes() {
    let right = PairU8 { a: 0, b: 40 };
    let below = PairU8 {
        a: 1,
        b: (-20i8) as u8,
    };
    assert_eq!(
        Sprite::<Hooks>::project_speed(right, below, 16),
        ProjectSpeedRet {
            x: 16,
            y: (-8i8) as u8,
            xdiff: 40,
            ydiff: (-20i8) as u8
        }
    );
    assert_eq!(
        Sprite::<Hooks>::project_speed(right, below, 0),
        ProjectSpeedRet::default()
    );
}

#[test]
fn guard_parry_negative_hit_timer_short_circuits_before_randomness() {
    let mut bytes = GameState::default();
    let mut hooks = ExecutionHooks::default();
    let mut sprites = Sprite::new(&mut bytes, &mut hooks);
    sprites.game.set_sprite_floor(0, 0);
    sprites.game.set_sprite_hit_timer(0, 0x80);
    sprites.guard_parry_sword_attacks(0);
    assert_eq!(sprites.hooks.random_calls, 0);
    assert_eq!(sprites.game.sprite(0).scratch_f(), 0);
}

#[test]
fn dispatch_table_inventory_matches_c_function_pointer_tables() {
    assert_eq!(
        SPRITE_EXECUTE_SINGLE,
        [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]
    );
    assert_eq!(GARNISH_FUNCS[12], 0);
    assert_eq!(GARNISH_FUNCS.len(), 22);
    assert_eq!(GARNISH_CEL_MEM_SIZE.len(), 23);
}

#[test]
fn cel_region_allocation_wraps_through_original_eight_positions() {
    let mut bytes = GameState::default();
    let mut hooks = Hooks;
    let mut sprites = Sprite::new(&mut bytes, &mut hooks);
    sprites.game.drawing_mut().region_turns[0] = 0x1234;
    sprites.cel_reset_region_bases();
    assert_eq!(sprites.game.drawing().region_turns[0], 0x1234);
    sprites.game.drawing_mut().region_turns[0] = 0;
    assert_eq!(sprites.cel_allocate_from_region_a(4), 0x30);
    sprites.game.drawing_mut().region_ends[0] = CEL_GET_BUFFER_POS_TAB0[0] - 1;
    assert_eq!(
        sprites.cel_allocate_from_region_a(4),
        CEL_GET_BUFFER_POS_TAB1[0] as u8
    );
    assert_eq!(
        sprites.game.drawing().size_cursor,
        0xa20 + (CEL_GET_BUFFER_POS_TAB1[0] >> 2)
    );
}

#[test]
fn hitbox_overlap_matches_c_boundary_and_page_rules() {
    let mut box_ = SpriteHitBox {
        r0_xlo: 0xf8,
        r1_ylo: 0x20,
        r2: 8,
        r3: 8,
        r4_spr_xlo: 0x00,
        r5_spr_ylo: 0x27,
        r6_spr_xsize: 8,
        r7_spr_ysize: 8,
        r8_xhi: 0,
        r9_yhi: 1,
        r10_spr_xhi: 1,
        r11_spr_yhi: 1,
    };
    assert!(Sprite::<Hooks>::check_if_hit_boxes_overlap(&box_));
    box_.r5_spr_ylo = 0x28;
    assert!(Sprite::<Hooks>::check_if_hit_boxes_overlap(&box_));
    box_.r5_spr_ylo = 0x29;
    assert!(!Sprite::<Hooks>::check_if_hit_boxes_overlap(&box_));
    box_.r10_spr_xhi = 0x80;
    assert!(!Sprite::<Hooks>::check_if_hit_boxes_overlap(&box_));
}

#[test]
fn disabling_all_characters_clears_what_they_left_behind() {
    let mut bytes = GameState::filled(0x55);
    let mut hooks = Hooks;
    let mut sprites = Sprite::new(&mut bytes, &mut hooks);
    sprites.sprite_disable_all();
    assert_eq!(sprites.game.garnish_active_marker(), 0);
    let cast = sprites.game.cast();
    assert_eq!((cast.next_garnish, cast.hit_streak), (0, 0));
    assert_eq!(cast.borrowed_arrows, 0);
    let room = sprites.game.room();
    assert_eq!((room.item_number, room.trap_is_sprung), (0, 0));
}

#[test]
fn reset_all_uses_canonical_memory_regions_and_sentinel() {
    let mut bytes = GameState::filled(0x55);
    let mut hooks = Hooks;
    let mut sprites = Sprite::new(&mut bytes, &mut hooks);
    sprites.game.companion_mut().kind = 0;
    sprites.sprite_reset_all_no_disable();
    assert_eq!(sprites.game.companion().bomb_seconds, 0xfe);
    for block in 0..0x1000 {
        assert_eq!(sprites.game.residents().living_at(block), 0);
        assert!(!sprites.game.is_here(block));
    }
    assert_eq!(sprites.game.history().recent_rooms, [0xffff; 4]);
}

#[test]
fn overworld_proxima_load_marks_block_and_preserves_packed_coordinates() {
    let mut bytes = GameState::default();
    let mut hooks = Hooks;
    let mut sprites = Sprite::new(&mut bytes, &mut hooks);
    sprites.game.cast_mut().region_x = 0x0200;
    sprites.game.cast_mut().region_y = 0x0400;
    let block = 0x0132u16;
    sprites.game.residents_mut().set_living_at(block, 0x22);
    sprites.overworld_load_proxima_sprite_if_alive(block);
    assert_eq!(sprites.game.sprite(13).state(), 8);
    assert_eq!(sprites.game.sprite(13).kind(), 0x21);
    assert_eq!(sprites.game.get_u16(at::SPRITE_N + 13 * 2), block);
    assert_eq!(sprites.game.sprite(13).x_low(), 0x20);
    assert_eq!(sprites.game.sprite(13).y_low(), 0x30);
    assert_eq!(sprites.game.sprite(13).x_high(), 3);
    assert_eq!(sprites.game.sprite(13).y_high(), 4);
    assert!(sprites.game.is_here(block));
}

#[test]
fn dungeon_death_flags_are_sixteen_bit_per_room() {
    let mut bytes = GameState::default();
    let mut hooks = Hooks;
    let mut sprites = Sprite::new(&mut bytes, &mut hooks);
    sprites.game.scene_mut().indoors = 1;
    sprites.game.room_mut().shown = 3;
    sprites.game.set_sprite_scratch_n(12, 12);
    sprites.sprite_manually_set_death_flag_uw(12);
    assert_eq!(sprites.game.residents().defeated(3), 0x1000);
}

#[test]
fn throwable_terrain_initialization_preserves_external_flag_table_quirks() {
    let mut bytes = GameState::default();
    let mut hooks = TerrainHooks;
    let mut sprites = Sprite::new(&mut bytes, &mut hooks);
    sprites.game.scene_mut().indoors = 1;
    sprites.game.hero_mut().layer = 1;
    assert_eq!(
        sprites.sprite_spawn_throwable_terrain_silently(2, 0x1234, 0x5678),
        15
    );
    assert_eq!(sprites.game.sprite(15).state(), 10);
    assert_eq!(sprites.game.sprite(15).kind(), 0xec);
    assert_eq!(sprites.sprite_get_x(15), 0x1234);
    assert_eq!(sprites.sprite_get_y(15), 0x5678);
    assert_eq!(sprites.game.sprite(15).cel_flags(), 0x50);
    assert_eq!(sprites.game.sprite(15).unknown4(), 9);
    assert_eq!(sprites.game.hero().near_character, 2);
    assert_eq!(sprites.game.hero().touched_character, 2);
}

#[test]
fn absorbable_rupee_updates_goal_with_wrapping_arithmetic() {
    let mut bytes = GameState::default();
    let mut hooks = Hooks;
    let mut sprites = Sprite::new(&mut bytes, &mut hooks);
    sprites.game.set_sprite_kind(0, 0xda);
    sprites.game.set_sprite_state(0, 9);
    sprites.game.pack_mut().money = 0xffff;
    sprites.sprite_handle_absorption_by_player(0);
    assert_eq!(sprites.game.sprite(0).state(), 0);
    assert_eq!(sprites.game.pack().money, 4);
}

#[test]
fn moldorm_recoil_damage_253_enters_burn_state_exactly() {
    let mut bytes = GameState::default();
    let mut hooks = Hooks;
    let mut sprites = Sprite::new(&mut bytes, &mut hooks);
    sprites.game.set_sprite_state(3, 9);
    sprites.game.set_sprite_damage(3, 253);
    sprites.game.set_sprite_flags2(3, 0x22);
    sprites.sprite_segment_recoil(3);
    assert_eq!(sprites.game.sprite(3).state(), 7);
    assert_eq!(sprites.game.sprite(3).main_delay(), 0x70);
    assert_eq!(sprites.game.sprite(3).flags2(), 0x24);
    assert_eq!(sprites.game.sprite(3).damage(), 0);
}

#[test]
fn bulk_loaders_decode_packed_dungeon_and_overworld_records() {
    let mut bytes = GameState::default();
    let mut hooks = LoaderHooks;
    let mut sprites = Sprite::new(&mut bytes, &mut hooks);
    sprites.game.room_mut().shown = 0x0020;
    sprites.dungeon_load_sprites();
    assert_eq!(sprites.game.drawing().sorts, 1);
    assert_eq!(sprites.game.sprite(0).state(), 8);
    assert_eq!(sprites.game.sprite(0).kind(), 0x21);
    // The C loader masks the packed local coordinate to nine bits.
    assert_eq!(sprites.sprite_get_x(0), 0x0140);
    assert_eq!(sprites.sprite_get_y(0), 0x0520);

    sprites.game.area_mut().region = 0;
    sprites.overworld_load_sprites();
    let page: u8 = ((0x23u8 >> 4) << 2).wrapping_add(0x45 >> 4);
    let cell: u8 = (0x45 & 0x0f) | 0x23 << 4;
    assert_eq!(
        sprites
            .game
            .residents()
            .living_at(u16::from_le_bytes([cell, page])),
        0x22
    );
}

#[test]
fn buzz_blob_drop_preserves_adjacent_table_overread_value() {
    let mut bytes = GameState::default();
    let mut hooks = Hooks;
    let mut sprites = Sprite::new(&mut bytes, &mut hooks);
    sprites.sprite_set_x(0, 0x1000);
    sprites.prepare_enemy_drop(0, 0x0d);
    assert_eq!(sprites.sprite_get_x(0), 0x1008);
    assert_eq!(sprites.game.sprite(0).velocity_z(), 0);
}

#[test]
fn enemy_hit_sound_pan_follows_enemy_instead_of_link() {
    let mut bytes = GameState::default();
    let mut hooks = Hooks;
    let mut sprites = Sprite::new(&mut bytes, &mut hooks);
    sprites.game.camera_mut().back_x = 0x300;
    sprites.game.hero_mut().x = 0x380;
    sprites.game.set_sprite_flags5(3, 0x10);
    sprites.sprite_set_x(3, 0x330);
    sprites.sprite_give_damage(3, 1, 0x20);
    assert_eq!(sprites.game.sounds().effect_b, 0x9c);
    sprites.sprite_func22(3);
    assert_eq!(sprites.game.sounds().effect_a, 0xa8);

    sprites.game.hero_mut().x = 0x330;
    sprites.sprite_set_x(3, 0x380);
    sprites.sprite_give_damage(3, 1, 0x20);
    assert_eq!(sprites.game.sounds().effect_b, 0x1c);
    sprites.sprite_func22(3);
    assert_eq!(sprites.game.sounds().effect_a, 0x28);
}
