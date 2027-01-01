//! Arriving on land, from a room, another land or a saved game.

use super::*;

pub fn set_song_list(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    let songs = game.quest().overworld_songs(game.memory());
    let (special_song, offset) = (songs.special_area, songs.set * 64);
    let songs = &mut game.outdoors_mut().music;
    songs[..64].copy_from_slice(&assets.overworld_music_sets()[offset..offset + 64]);
    songs[64..].copy_from_slice(&assets.overworld_music_sets2()[..96]);
    songs[128] = special_song;
}

pub fn load_cached_entrance_properties(game: &mut Game<'_>) {
    let way = game.returns().from_room.clone();
    game.go_back(&way);
    if game.quest().exit_is_above_doorstep(game.room().number) {
        game.hero_mut().y = game.hero().y.wrapping_sub(0x10);
    }
    (game.hero_mut().facing, game.hero_mut().step_y) = (2, 0);
    if game.area().open_door == 0xffff {
        game.hero_mut().y = game.hero().y.wrapping_add(0x20);
        game.hero_mut().facing = 0;
    }
}

pub fn load_overworld_from_dungeon(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut load_gfx_and_screen_size: impl FnMut(&mut Game<'_>),
) {
    game.scene_mut().indoors = 0;
    game.room_mut().needs_lamp = 0;
    game.set_u16(at::OVERWORLD_FIXED_COLOR_PLUSMINUS, 0);
    game.room_mut().dungeon = 0xff;
    game.room_mut().remembered_tiles_end = 0;
    let room = game.room().number;
    if game.quest().remembers_its_entrance(room) {
        load_cached_entrance_properties(game);
    } else {
        let index = (0..79)
            .rev()
            .find(|&index| assets.exit_rooms()[index] == room)
            .expect("dungeon room missing from overworld exit table");
        let vertical = assets.exit_scroll_y()[index];
        let horizontal = assets.exit_scroll_x()[index];
        game.camera_mut().show_all_at(horizontal, vertical);
        game.hero_mut().y = assets.exit_link_y()[index];
        game.hero_mut().x = assets.exit_link_x()[index];
        let source = assets.exit_map16_source_offsets()[index];
        game.strip_mut().source = source;
        game.strip_mut().position = (source.wrapping_sub(0x400) & 0xf80) >> 7;
        game.strip_mut().target = (source.wrapping_sub(0x10) & 0x3e) >> 1;
        let camera_y = assets.exit_camera_y()[index];
        game.camera_mut().follow_y_low = camera_y;
        game.camera_mut().follow_y_high = camera_y.wrapping_sub(2);
        let camera_x = assets.exit_camera_x()[index];
        game.camera_mut().follow_x_low = camera_x;
        game.camera_mut().follow_x_high = camera_x.wrapping_sub(2);
        (game.hero_mut().facing, game.hero_mut().step_y) = (2, 0);
        game.area_mut().open_door = assets.exit_normal_doors()[index];
        game.area_mut().changed_place = assets.exit_fancy_doors()[index];
        let screen = u16::from(assets.exit_screen_indices()[index]);
        game.area_mut().region = screen;
        game.area_mut().number = screen;
        let unk1 = assets.exit_unk1()[index] as i16 as u16;
        let unk3 = assets.exit_unk3()[index] as i16 as u16;
        game.camera_mut().since_strip[0] = unk1;
        game.camera_mut().since_strip[1] = 0u16.wrapping_sub(unk1);
        game.camera_mut().since_strip[2] = unk3;
        game.camera_mut().since_strip[3] = 0u16.wrapping_sub(unk3);
    }
    load_new_screen_properties(game, &mut load_gfx_and_screen_size);
}

pub fn enter_special_area(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut load_from_dungeon: impl FnMut(&mut Game<'_>),
    mut load_palettes: impl FnMut(&mut Game<'_>, u8, u8),
    mut apply_special_overworld_palette: impl FnMut(&mut Game<'_>),
) {
    game.room_mut().remembered_tiles_end = 0;
    game.returns_mut().from_special_area = game.way_back();
    load_from_dungeon(game);
    let special_room = game.quest().special_area_room(game.room().number);
    game.room_mut().number = special_room;
    let room_backup = game.room().number.to_le_bytes()[0];
    let index = room_backup.wrapping_sub(0x80);
    at::put_low(index, &mut game.room_mut().number);
    let i = usize::from(index);
    game.hero_mut().facing = assets.special_exit_direction()[i];
    game.look_mut().load_step = 0;
    game.look_mut().characters = assets.special_exit_sprite_gfx()[i];
    game.look_mut().more_tiles = assets.special_exit_aux_gfx()[i];
    load_palettes(
        game,
        assets.special_exit_bg_palette()[i],
        assets.special_exit_sprite_palette()[i],
    );
    let area = i & 0x3f;
    game.area_mut().base_y = assets.special_exit_top()[area];
    game.area_mut().base_x = assets.special_exit_left_edge()[area] >> 3;
    game.area_mut().mask_y = 0x3f0;
    game.area_mut().mask_x = 0x7e;
    let area = i & 0x7f;
    game.camera_mut().bounds_y[0] = assets.special_exit_top()[area];
    game.camera_mut().bounds_y[1] = assets.special_exit_bottom()[area];
    game.camera_mut().bounds_y[2] = assets.special_exit_left()[area];
    game.camera_mut().bounds_y[3] = assets.special_exit_right()[area];
    game.camera_mut().targets[0] = assets.special_exit_up_target()[area] as u16;
    game.camera_mut().targets[1] = assets.special_exit_down_target()[area] as u16;
    game.camera_mut().targets[2] = assets.special_exit_left_target()[area] as u16;
    game.camera_mut().targets[3] = assets.special_exit_right_target()[area] as u16;
    at::put_low(room_backup, &mut game.room_mut().number);
    apply_special_overworld_palette(game);
}

pub fn load_overworld_from_special_overworld(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut load_palettes: impl FnMut(&mut Game<'_>, u8, u8),
    mut palette_special_overworld: impl FnMut(&mut Game<'_>),
    mut reset_swimming_state: impl FnMut(&mut Game<'_>),
    mut load_gfx_and_screen_size: impl FnMut(&mut Game<'_>),
) {
    game.room_mut().remembered_tiles_end = 0;
    let way = game.returns().from_special_area.clone();
    game.go_back(&way);
    let screen = usize::from(game.area().number.to_le_bytes()[0]);
    let background = assets.background_palettes()[screen];
    let sprites = game.outdoors().character_colors[screen];
    load_palettes(game, background, sprites);
    palette_special_overworld(game);
    game.room_mut().quadrant_x = 0;
    game.room_mut().quadrant_y = 2;
    game.room_mut().is_wide = 2;
    game.room_mut().is_tall = 2;
    game.hero_mut().put_sword_away();
    game.hero_mut().open_ways_a = 0x0f;
    game.hero_mut().open_ways_b = 0x0f;
    game.hero_mut().set_z_low(0xff);
    game.hero_mut().speed_z = -1;
    reset_swimming_state(game);
    load_gfx_and_screen_size(game);
    at::put_low(228, &mut game.area_mut().size);
    game.area_mut().is_big &= 0xff;
}

pub fn load_new_screen_properties(
    game: &mut Game<'_>,
    mut load_gfx_and_screen_size: impl FnMut(&mut Game<'_>),
) {
    game.room_mut().tile_mask = !7u16;
    load_gfx_and_screen_size(game);
    at::put_low(0xe4, &mut game.area_mut().size);
    game.area_mut().is_big &= 0xff;
    let big = game.area().is_big != 0;
    let area = usize::from(game.area().number & 0x3f);
    set_camera_boundaries(game, big, area);
    game.room_mut().quadrant_x = 0;
    game.room_mut().quadrant_y = 2;
    game.room_mut().is_wide = 2;
    game.room_mut().is_tall = 2;
    game.hero_mut().put_sword_away();
    game.hero_mut().open_ways_a = 0x0f;
    game.hero_mut().open_ways_b = 0x0f;
    game.hero_mut().set_z_low(0xff);
    game.hero_mut().speed_z = -1;
}

pub fn load_gfx_and_screen_size(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    let screen = usize::from(game.area().number.to_le_bytes()[0]);
    game.look_mut().load_step = 0;
    game.look_mut().characters = game.outdoors().characters_in(screen);
    game.look_mut().more_tiles = assets
        .overworld_aux_tile_themes()
        .get(screen)
        .copied()
        .unwrap_or(0);
    game.area_mut().was_big = game.area().is_big.to_le_bytes()[0];
    let is_small = assets.overworld_map_is_small()[screen & 0x3f] != 0;
    at::put_low(if is_small { 0 } else { 0x20 }, &mut game.area_mut().is_big);
    let size = &mut game.area_mut().size;
    *size = *size & 0xff | if is_small { 0x100 } else { 0x300 };
    game.look_mut().main_tiles = if game.area().number & 0x40 != 0 {
        0x21
    } else {
        0x20
    };
    let pack = 6 + if game.area().number & 0x40 != 0 { 8 } else { 0 };
    game.look_mut().more_characters = VARIOUS_PACKS[pack];
    let area = screen & 0xbf;
    game.area_mut().base_y = game
        .quest()
        .world_layout()
        .origin_y
        .get(area)
        .copied()
        .unwrap_or(0);
    game.area_mut().base_x = game
        .quest()
        .world_layout()
        .origin_x
        .get(area)
        .copied()
        .unwrap_or(0)
        >> 3;
    let mask = if is_small { 0x1f0 } else { 0x3f0 };
    game.area_mut().mask_y = mask;
    game.area_mut().mask_x = mask >> 3;
}

pub fn load_overlays(
    game: &mut Game<'_>,
    mut initialize_sprite_slots: impl FnMut(&mut Game<'_>),
    mut reload_overworld_sprites: impl FnMut(&mut Game<'_>),
    mut load_overlays_inner: impl FnMut(&mut Game<'_>),
) {
    initialize_sprite_slots(game);
    reload_overworld_sprites(game);
    game.hero_mut().carries = 0;
    game.hero_mut().lift_state = 0;
    game.sounds_mut().ambient = 5;
    load_overlays_inner(game);
}

pub fn pre_overworld_load_overlays(
    game: &mut Game<'_>,
    mut load_overlays_inner: impl FnMut(&mut Game<'_>),
) {
    game.sounds_mut().ambient = 5;
    load_overlays_inner(game);
}

pub fn load_overlays_inner(
    game: &mut Game<'_>,
    mut load_overworld_overlay: impl FnMut(&mut Game<'_>),
) {
    let (area, strip) = (game.area(), game.strip());
    let beneath = UnderOverlay {
        area: area.number,
        map_source: strip.source,
        map_position: strip.position,
        map_target: strip.target,
        transition: area.transition.to_le_bytes()[0],
        leaves_towards: area.leaves_towards,
        scrolls_towards: area.scrolls_towards,
    };
    game.returns_mut().under_overlay = beneath.clone();
    game.area_mut().overlay = 0;
    game.camera_mut().front_y_fraction = 0;
    game.camera_mut().front_x_fraction = 0;

    let screen = game.area().number;
    let room = game.room().number;
    let overlay = match game.quest().overlay(game.memory(), screen, room) {
        Overlay::Shown(overlay) => overlay,
        Overlay::Hidden { ambience } => {
            if let Some(ambience) = ambience {
                game.sounds_mut().ambient = ambience;
            }
            game.display_mut().blend_layers = 0;
            game.scene_mut().step = game.scene().step.wrapping_add(1);
            return;
        }
    };

    game.strip_mut().source = 0x390;
    game.area_mut().overlay = overlay;
    game.area_mut().number = overlay;
    game.strip_mut().position = 0x1f;
    game.strip_mut().target = 0;
    game.area_mut().transition = 0;
    game.area_mut().leaves_towards = 0;
    game.area_mut().scrolls_towards = 0;
    game.display_mut().blend_control = 0x82;
    game.display_mut().visible_layers = 0x16;
    game.display_mut().blend_layers = 1;
    game.sounds_mut().ambient = game.outdoors().music[usize::from(overlay)] >> 4;
    let look = game.quest().overlay_look(overlay);
    let by_mirror = matches!(game.scene().step, 35 | 44);
    let screen = beneath.area.to_le_bytes()[0];
    if look.veil == Veil::Translucent {
        game.display_mut().blend_mode = 0x72;
    } else {
        if look.veil == Veil::Unseen && !game.quest().shows_every_overlay(screen, by_mirror) {
            game.display_mut().blend_layers = 0;
        }
        game.display_mut().blend_mode = 0x20;
    }
    load_overworld_overlay(game);
    if look.starts_lower {
        game.camera_mut().front_y |= 0x100;
    }
    // As in the original, it may have changed in between.
    let beneath = game.returns().under_overlay.clone();
    let area = game.area_mut();
    area.number = beneath.area;
    at::put_low(beneath.transition, &mut area.transition);
    area.leaves_towards = beneath.leaves_towards;
    area.scrolls_towards = beneath.scrolls_towards;
    let strip = game.strip_mut();
    strip.source = beneath.map_source;
    strip.position = beneath.map_position;
    strip.target = beneath.map_target;
}

pub fn module08_overworld_load(
    game: &mut Game<'_>,
    mut dispatch_pre_overworld: impl FnMut(&mut Game<'_>, u8),
) {
    let submodule = game.scene().step;
    dispatch_pre_overworld(game, submodule);
}

pub fn pre_overworld_load_properties(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    hooks: &mut impl PreOverworldHooks,
) {
    game.display_mut().blend_control = 0x82;
    game.room_mut().has_rails = 0;
    adjust_link_bunny_status(game);
    if game.scene().module == 8 {
        hooks.load_from_dungeon(game);
    } else {
        hooks.load_from_special_overworld(game);
    }
    set_song_list(game, assets);
    game.pack_mut().keys = 0xff;
    hooks.hud_refill_logic(game);

    let screen = game.area().number.to_le_bytes()[0];
    let room = game.room().number.to_le_bytes()[0];
    let arrival = game.quest().outdoor_arrival(game.memory(), screen, room);
    let (track, animated_tiles) = (arrival.song, arrival.animated_tiles);
    game.sounds_mut().next_song = track;
    hooks.decompress_animated_tiles(game, animated_tiles);
    hooks.initialize_tilesets(game);
    hooks.load_screen_palette_set(game);
    let palette_index = usize::from(screen);
    let sprite_palette = game.outdoors().character_colors[palette_index];
    hooks.load_palettes(
        game,
        assets.background_palettes()[palette_index],
        sprite_palette,
    );
    hooks.set_overworld_background_color(game);
    if game.scene().module == 8 {
        hooks.load_palettes_inner(game);
    } else {
        hooks.copy_special_palettes_to_cache(game);
    }
    set_fixed_color_and_scroll(game);
    game.look_mut().tint_change = 0;
    hooks.initialize_follower(game);
    let screen = game.area().number.to_le_bytes()[0];
    if let Some(picture) = game.quest().screen_picture(screen) {
        hooks.decode_animated_sprite_tile(game, picture);
    }
    game.scene_mut().interrupted = 9;
    hooks.reload_overworld_sprites(game);
    if game.area().number & 0x40 == 0 {
        hooks.initialize_mirror_portal(game);
    }
    game.sounds_mut().ambient = if game.quest().is_raining(game.memory()) {
        1
    } else {
        5
    };
    if game.quest().follower_leaves_outdoors(game.companion().kind) {
        game.companion_mut().kind = 0;
    }
    game.hero_mut().in_doorway = 0;
    game.hero_mut().tool_buttons = 0;
    game.hero_mut().sword_step = 0;
    game.hero_mut().keeps_facing = 0;
    game.hero_mut().gait = 0;
    game.hero_mut().wades_in = 0;
    hooks.reset_torch_background_and_player(game);
    if !game.hero_keeps_shape() && game.world_state().world != 0 {
        game.hero_mut().is_bunny = 1;
        game.hero_mut().looks_like_bunny = 1;
        game.hero_mut().action = 23;
        hooks.load_bunny_palettes(game);
    }
    game.display_mut().layer_mode = 9;
    game.room_mut().is_dark = 0;
    game.room_mut().collision = 0;
    game.hero_mut().layer = 0;
    game.hero_mut().collision_layer = 0;
    game.scene_mut().step = game.scene().step.wrapping_add(1);
    game.display_mut().hud_changed = game.display().hud_changed.wrapping_add(1);
    game.room_mut().progress = 0;
    hooks.load_overworld_music_if_needed(game);
}

pub fn reset_ancilla_and_cutscene(
    game: &mut Game<'_>,
    mut terminate_select_interactives: impl FnMut(&mut Game<'_>, u8),
) {
    terminate_select_interactives(game, 0);
    game.hero_mut().untouchable = 0;
    game.hero_mut().sword_step = 0;
    game.hero_mut().tool_buttons = 0;
    game.hero_mut().holds_sword_up = 0;
    game.hero_mut().is_held = 0;
}

pub fn module08_load_and_advance(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    draw_quadrants_and_overlays: impl FnMut(&mut Game<'_>),
) {
    load_and_build_screen(game, assets, draw_quadrants_and_overlays);
    game.scene_mut().module = 16;
    game.scene_mut().step = 0;
    game.scene_mut().substep = 0;
}
