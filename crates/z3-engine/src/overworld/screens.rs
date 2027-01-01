//! From one screen of the land to the next.

use super::*;

pub fn handle_transitions(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    hooks: &mut impl TransitionHooks,
) {
    if game.area().scrolls_towards.to_le_bytes()[0] != 0 {
        handle_map_scroll(game, assets);
    }
    let area = usize::from(game.area().under_hero.to_le_bytes()[0] >> 1);
    let bound = game.area().size;
    let mut transition = None;
    if game.hero().step_y != 0 {
        let direction = game.hero().direction & 12;
        let offset = game
            .hero()
            .y
            .wrapping_sub(game.quest().world_layout().origin_y[area]);
        if offset < 4 {
            transition = Some((direction, 6u8, 8u8));
        } else if offset >= bound {
            transition = Some((direction, 4, 4));
        }
    }
    if game.hero().step_x != 0 {
        let direction = game.hero().direction & 3;
        let offset = game
            .hero()
            .x
            .wrapping_sub(game.quest().world_layout().origin_x[area]);
        if offset < 6 {
            transition = Some((direction, 2, 2));
        } else if offset >= bound.wrapping_add(4) {
            transition = Some((direction, 0, 1));
        }
    }
    let Some((direction, y, expected_direction)) = transition else {
        check_special_switch_area(game, assets);
        return;
    };
    if expected_direction != direction || hooks.check_edge_screen_transition(game) {
        check_special_switch_area(game, assets);
        return;
    }
    let transition_index = usize::from(y >> 1);
    hooks.reset_torch_background_and_player(game);
    let source = game.strip().source & SWITCH_AREA_MASK[transition_index];
    let pushed = usize::from(
        (game
            .area()
            .under_hero
            .wrapping_add_signed(SWITCH_AREA_DELTA[transition_index])
            >> 1)
            & 0x3f,
    );
    game.strip_mut().source = source
        .wrapping_add(game.quest().world_layout().edge_offsets[transition_index * 64 + pushed]);
    let old_screen = game.area().number.to_le_bytes()[0];
    if game.quest().leaving_silences_ambience(old_screen) {
        game.sounds_mut().ambient = 0x80;
    }
    let new_area = game.quest().world_layout().heads[pushed] | game.world_state().world;
    at::put_low(new_area, &mut game.area_mut().number);
    at::put_low(new_area, &mut game.area_mut().region);
    if game.world_state().world == 0 || game.hero_keeps_shape() {
        let music = game.outdoors().music[usize::from(new_area)];
        if music & 0xf0 == 0 {
            game.sounds_mut().ambient = 5;
        }
        if !hooks.is_playing_music_track(music & 0x0f) {
            game.sounds_mut().song = 0xf1;
        }
    }
    load_gfx_and_screen_size(game, assets);
    game.scene_mut().step = 1;
    at::put_low(direction, &mut game.area_mut().leaves_towards);
    at::put_low(direction, &mut game.area_mut().scrolls_towards);
    let direction_enum = dir_to_enum(direction);
    at::put_low(direction_enum, &mut game.area_mut().transition_direction);
    game.area_mut().transition = u16::from(direction_enum);
    at::put_low(0, &mut game.area_mut().open_door);
    at::put_low(0, &mut game.area_mut().changed_place);
    game.set_u16(at::TRANSITION_COUNTER, 0);
    if old_screen & 0x3f == 0 || new_area & 0xbf == 0 {
        game.scene_mut().substep = 0;
        game.scene_mut().step = 13;
        game.display_mut().mosaic = 0;
        game.display_mut().mosaic_level = 0;
    } else {
        let background = assets.background_palettes()[usize::from(new_area)];
        let sprites = game.outdoors().character_colors[usize::from(new_area)];
        hooks.load_palettes(game, background, sprites);
        hooks.copy_palettes_to_cache(game);
    }
}

pub fn module09_load_aux_gfx(
    game: &mut Game<'_>,
    mut load_transition_aux_gfx: impl FnMut(&mut Game<'_>),
    mut prepare_transition_aux_gfx: impl FnMut(&mut Game<'_>),
) {
    let quest = game.quest();
    quest.on_screen_change(game.bytes_mut());
    load_transition_aux_gfx(game);
    prepare_transition_aux_gfx(game);
    game.display_mut().hold_updates = 9;
    game.display_mut().pending_picture_job = 9;
    game.scene_mut().step = game.scene().step.wrapping_add(1);
}

pub fn finish_transition_gfx(game: &mut Game<'_>) {
    game.display_mut().hold_updates = 10;
    game.display_mut().pending_picture_job = 10;
    game.scene_mut().step = game.scene().step.wrapping_add(1);
}

pub fn module09_load_new_map_and_gfx(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    load_event_overlay: impl FnMut(&mut Game<'_>),
    trigger_map_load_stripe: impl FnMut(&mut Game<'_>, MapStripeAxis, u8),
    mut load_new_sprite_gfx_set: impl FnMut(&mut Game<'_>),
) {
    game.area_mut().puzzle_progress = 0;
    some_tile_map_change(game, assets, load_event_overlay);
    game.display_mut().hold_updates = game.display().hold_updates.wrapping_add(1);
    create_initial_new_screen_map_to_scroll(game, assets, trigger_map_load_stripe);
    load_new_sprite_gfx_set(game);
}

pub fn run_scroll_transition(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut handle_moving_animation: impl FnMut(&mut Game<'_>),
    mut incremental_canvas_upload: impl FnMut(&mut Game<'_>),
    initialize_sprite_slots: impl FnMut(&mut Game<'_>),
) {
    handle_moving_animation(game);
    incremental_canvas_upload(game);
    let result = scroll_transition(game, initialize_sprite_slots);
    if result & 0x0f == 0 {
        at::put_low(
            game.area().leaves_towards.to_le_bytes()[0],
            &mut game.area_mut().scrolls_towards,
        );
        transition_scroll_and_load_map(game, assets);
        at::put_low(0, &mut game.area_mut().scrolls_towards);
    }
}

pub fn start_scroll_transition(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    game.scene_mut().step = game.scene().step.wrapping_add(1);
    if game.area().leaves_towards.to_le_bytes()[0] >= 4 {
        at::put_low(
            game.area().leaves_towards.to_le_bytes()[0],
            &mut game.area_mut().scrolls_towards,
        );
        transition_scroll_and_load_map(game, assets);
        at::put_low(0, &mut game.area_mut().scrolls_towards);
    }
}

pub fn module09_load_new_sprites(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut reload_overworld_sprites: impl FnMut(&mut Game<'_>),
) {
    if game.area().transition == 1 {
        game.camera_mut().back_y = game.camera().back_y.wrapping_add(2);
        game.hero_mut().y = game.hero().y.wrapping_add(2);
    }
    reload_overworld_sprites(game);
    game.room_mut().remembered_tiles_end = 0;
    if !game.quest().is_raining(game.memory()) && game.scene().step != 18 {
        set_fixed_color_and_scroll(game);
    }
    start_scroll_transition(game, assets);
}

pub fn ease_off_scroll_transition(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut disable_follower: impl FnMut(&mut Game<'_>),
) {
    let small =
        assets.overworld_map_is_small()[usize::from(game.area().number.to_le_bytes()[0])] != 0;
    if small {
        at::put_low(
            game.area().leaves_towards.to_le_bytes()[0],
            &mut game.area_mut().scrolls_towards,
        );
        transition_scroll_and_load_map(game, assets);
        at::put_low(0, &mut game.area_mut().scrolls_towards);
    }
    let counter = game.scene().substep.wrapping_add(1);
    game.scene_mut().substep = counter;
    if counter < 8 || matches!(game.area().leaves_towards.to_le_bytes()[0], 8 | 2) && counter < 9 {
        return;
    }
    game.scene_mut().substep = 0;
    at::put_low(0, &mut game.area_mut().leaves_towards);
    if small {
        game.strip_mut().source = game.room().barriers;
        game.strip_mut().target = game.strip().other_target;
        game.strip_mut().position = game.strip().other_position;
    }
    game.scene_mut().step = game.scene().step.wrapping_add(1);
    disable_follower(game);
}

pub fn scroll_transition(
    game: &mut Game<'_>,
    mut initialize_sprite_slots: impl FnMut(&mut Game<'_>),
) -> u16 {
    let counter = game.room().transition_step.wrapping_add(1);
    game.room_mut().transition_step = counter;
    let transition = usize::from(game.area().transition);
    let delta = [-8i16, 8, -8, 8][transition];
    let threshold = [27u8, 27, 30, 30][transition];
    let camera_delta = [-0x70i16, 0x70, -0x70, 0x70][transition];
    let value;
    if transition < 2 {
        game.camera_mut().last_step[0] = delta as u8;
        value = game.camera().back_y.wrapping_add_signed(delta);
        game.camera_mut().back_y = value;
        let screen = game.area().number.to_le_bytes()[0];
        if !game.quest().has_distant_backdrop(screen) {
            game.camera_mut().front_y = value;
        }
        if counter >= threshold {
            game.hero_mut().y = game.hero().y.wrapping_add_signed(delta);
        }
        if value != game.camera().targets[transition] {
            return value;
        }
        if transition == 0 {
            game.camera_mut().back_y = value.wrapping_sub(2);
        }
        let coordinate = game.hero().y & !7;
        game.hero_mut().y = coordinate;
        let high = coordinate
            .wrapping_add_signed(camera_delta)
            .wrapping_add(11);
        game.camera_mut().follow_y_high = high;
        game.camera_mut().follow_y_low = high.wrapping_add(2);
        game.camera_mut().since_strip[0] = 0;
        game.camera_mut().since_strip[1] = 0;
    } else {
        game.camera_mut().last_step[1] = delta as u8;
        value = game.camera().back_x.wrapping_add_signed(delta);
        game.camera_mut().back_x = value;
        let screen = game.area().number.to_le_bytes()[0];
        if !game.quest().has_distant_backdrop(screen) {
            game.camera_mut().front_x = value;
        }
        if counter >= threshold {
            game.hero_mut().x = game.hero().x.wrapping_add_signed(delta);
        }
        if value != game.camera().targets[transition] {
            return value;
        }
        let coordinate = game.hero().x & !7;
        game.hero_mut().x = coordinate;
        let high = coordinate
            .wrapping_add_signed(camera_delta)
            .wrapping_add(11);
        game.camera_mut().follow_x_high = high;
        game.camera_mut().follow_x_low = high.wrapping_add(2);
        game.camera_mut().since_strip[2] = 0;
        game.camera_mut().since_strip[3] = 0;
    }
    let area_delta = [-8i16, 8, -1, 1][transition];
    let area = game
        .area()
        .under_hero
        .wrapping_shr(1)
        .wrapping_add_signed(area_delta);
    let big = game.area().is_big != 0;
    set_camera_boundaries(game, big, usize::from(area));
    game.area_mut().has_changed = 1;
    game.scene_mut().step = game.scene().step.wrapping_add(1);
    game.scene_mut().substep = 0;
    game.room_mut().transition_step = 0;
    initialize_sprite_slots(game);
    value
}

pub fn finalize_entry_onto_screen(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut handle_moving_animation: impl FnMut(&mut Game<'_>),
    mut operate_camera_scroll: impl FnMut(&mut Game<'_>),
) {
    handle_moving_animation(game);
    let direction = usize::from(game.area().transition_direction.to_le_bytes()[0]);
    let mut coordinate = if direction & 1 != 0 { 2i32 } else { -2 };
    if direction & 2 != 0 {
        coordinate += i32::from(game.hero().x);
        game.hero_mut().x = coordinate as u16;
    } else {
        coordinate += i32::from(game.hero().y);
        game.hero_mut().y = coordinate as u16;
    }
    if coordinate & 0xfe == [0xe0i32, 8, 0xe0, 0x10][direction] {
        game.scene_mut().step = 0;
        game.scene_mut().substep = 0;
        let screen = usize::from(game.area().number.to_le_bytes()[0]);
        let music = game.outdoors().music[screen];
        game.sounds_mut().ambient = music >> 4;
        if game.sounds().playing == 0xf1 {
            game.sounds_mut().song = music & 0x0f;
        }
    }
    operate_camera_scroll(game);
    if game.area().scrolls_towards.to_le_bytes()[0] != 0 {
        handle_map_scroll(game, assets);
    }
}

pub fn overworld_func1f(
    game: &mut Game<'_>,
    mut handle_moving_animation: impl FnMut(&mut Game<'_>),
    mut operate_camera_scroll: impl FnMut(&mut Game<'_>),
) {
    handle_moving_animation(game);
    let direction = game.area().transition_direction.to_le_bytes()[0];
    let velocity = if direction & 1 != 0 { 1i8 } else { -1 };
    if direction & 2 != 0 {
        game.hero_mut().x = game.hero().x.wrapping_add_signed(i16::from(velocity));
        game.hero_mut().step_x = (velocity as u8).cast_signed();
    } else {
        game.hero_mut().y = game.hero().y.wrapping_add_signed(i16::from(velocity));
        game.hero_mut().step_y = (velocity as u8).cast_signed();
    }
    let countdown = game.area().transition_timer.wrapping_sub(1);
    game.area_mut().transition_timer = countdown;
    if countdown == 0 {
        game.scene_mut().module = 9;
        game.scene_mut().step = 0;
        game.scene_mut().substep = 0;
    }
    operate_camera_scroll(game);
}
