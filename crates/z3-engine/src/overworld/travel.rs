//! Flying with the bird, whirlpools and being washed ashore.

use super::*;

pub fn recover_position_after_drowning(
    game: &mut Game<'_>,
    mut cache_quadrant_visits: impl FnMut(&mut Game<'_>),
    mut reset_link_state: impl FnMut(&mut Game<'_>),
    mut initialize_follower: impl FnMut(&mut Game<'_>),
) {
    let point = game.returns().checkpoint.clone();
    (game.hero_mut().x, game.hero_mut().y) = (point.x, point.y);
    let camera = game.camera_mut();
    (camera.bounds_y[0], camera.bounds_y[2]) = (point.bounds[0], point.bounds[1]);
    (camera.bounds_x[0], camera.bounds_x[2]) = (point.bounds[2], point.bounds[3]);
    camera.targets = point.targets;
    if game.scene().indoors != 0 {
        let (x, y) = (point.follow_x, point.follow_y);
        game.camera_mut().follow_y_low = y;
        game.camera_mut().follow_y_high = y.wrapping_add(2);
        game.camera_mut().follow_x_low = x;
        game.camera_mut().follow_x_high = x.wrapping_add(2);
    }
    let room = game.room_mut();
    (room.is_wide, room.is_tall) = (point.is_wide, point.is_tall);
    (room.quadrant_x, room.quadrant_y) = (point.quadrant_x, point.quadrant_y);
    room.floor = point.floor;
    if game.scene().indoors == 0 {
        game.camera_mut().follow_y_high = game.camera().follow_y_low.wrapping_sub(2);
        game.camera_mut().follow_x_high = game.camera().follow_x_low.wrapping_sub(2);
    }
    let hero = game.hero_mut();
    hero.facing = point.facing;
    hero.layer = point.layer;
    hero.collision_layer = point.collision_layer;
    hero.in_doorway = point.in_doorway;
    game.hero_mut().hidden = 0;
    game.hero_mut().blinks_for = 0x90;
    cache_quadrant_visits(game);
    game.hero_mut().untouchable = 0;
    reset_link_state(game);
    game.companion_mut().waits = 0;
    initialize_follower(game);
    game.room_mut().water_puzzle = 0;
    game.area_mut().load_step = 0;
    game.scene_mut().substep = 0;
    game.area_mut().transition = 0;
    game.scene_mut().step = 0;
    if game.amount(Amount::Health) == 0 {
        game.returns_mut().covered.visible_layers = game.display().visible_layers;
        game.returns_mut().covered.blend_layers = game.display().blend_layers;
        game.scene_mut().interrupted = game.scene().module;
        game.scene_mut().module = 18;
        game.scene_mut().step = 1;
        game.hero_mut().blinks_for = 0;
    }
}

/// The song of the world the hero is in.
pub fn world_song(game: &Game<'_>) -> u8 {
    game.quest().song_for(if game.world_state().world != 0 {
        Moment::InOtherWorld
    } else {
        Moment::InFirstWorld
    })
}

pub fn module09_whirlpool(
    game: &mut Game<'_>,
    mut palette_filter_whirlpool_blue: impl FnMut(&mut Game<'_>),
    mut palette_filter_isolate_whirlpool_blue: impl FnMut(&mut Game<'_>),
) {
    game.display_mut().hold_updates = game.display().hold_updates.wrapping_add(1);
    match game.scene().substep {
        0 => {
            game.sounds_mut().effect_a = 0x34;
            game.sounds_mut().ambient = 5;
            game.area_mut().load_step = 0;
            game.look_mut().countdown = 0;
            game.scene_mut().substep = 1;
        }
        1 => palette_filter_whirlpool_blue(game),
        2 => palette_filter_isolate_whirlpool_blue(game),
        3 => {
            game.display_mut().tint_blue = 0x9f;
            game.sounds_mut().song = world_song(game);
            game.scene_mut().step = 0;
            game.scene_mut().substep = 0;
            game.area_mut().load_step = 0;
            game.display_mut().hold_updates = 0;
        }
        4 | 6 => {
            game.display_mut().pending_picture_job = 13;
            game.display_mut().hold_updates = game.display().hold_updates.wrapping_add(1);
            game.scene_mut().substep = game.scene().substep.wrapping_add(1);
        }
        _ => {}
    }
}

pub fn scroll_to_land(
    game: &mut Game<'_>,
    mut operate_camera_scroll: impl FnMut(&mut Game<'_>),
    mut handle_map_scroll: impl FnMut(&mut Game<'_>),
) {
    let old_x = game.hero().x;
    let target_x = game.returns().checkpoint.x;
    let mut x = old_x;
    if x != target_x {
        let delta = if x > target_x { u16::MAX } else { 1 };
        x = x.wrapping_add(delta);
        if x != target_x {
            x = x.wrapping_add(delta);
        }
        game.hero_mut().x = x;
    }
    let old_y = game.hero().y;
    let target_y = game.returns().checkpoint.y;
    let mut y = old_y;
    if y != target_y {
        let delta = if y > target_y { u16::MAX } else { 1 };
        y = y.wrapping_add(delta);
        if y != target_y {
            y = y.wrapping_add(delta);
        }
        game.hero_mut().y = y;
    }
    game.hero_mut().step_y = (y.wrapping_sub(old_y) as u8).cast_signed();
    game.hero_mut().step_x = (x.wrapping_sub(old_x) as u8).cast_signed();
    if y == target_y && x == target_x {
        game.scene_mut().substep = game.scene().substep.wrapping_add(1);
        game.hero_mut().knocked_back_for = 0;
        game.hero_mut().recoils_from_hit = 0;
    }
    operate_camera_scroll(game);
    if game.area().scrolls_towards.to_le_bytes()[0] != 0 {
        handle_map_scroll(game);
    }
}

pub fn module09_recover_from_drowning(
    game: &mut Game<'_>,
    mut scroll_toward_land: impl FnMut(&mut Game<'_>),
    mut recover_position: impl FnMut(&mut Game<'_>),
) {
    if game.scene().substep == 0 {
        scroll_toward_land(game);
    } else {
        recover_position(game);
    }
}

pub fn flute_menu_load_transport(
    game: &mut Game<'_>,
    mut load_bird_travel_position: impl FnMut(&mut Game<'_>, u8),
) {
    game.room_mut().remembered_tiles_end = 0;
    let position = game.maps().mark_step[0];
    let [low, high, ..] = &mut game.maps_mut().mark_step;
    let doubled = u16::from_le_bytes([*low, *high]).wrapping_shl(1);
    [*low, *high] = doubled.to_le_bytes();
    load_bird_travel_position(game, position);
}

#[allow(clippy::too_many_arguments)]
pub fn load_bird_travel_position(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    index: usize,
    mut load_gfx_and_screen_size: impl FnMut(&mut Game<'_>),
    mut reset_sprites: impl FnMut(&mut Game<'_>),
    mut reload_overworld_sprites: impl FnMut(&mut Game<'_>),
    mut reset_torch_background_and_player: impl FnMut(&mut Game<'_>),
) {
    let vertical = assets.bird_scroll_y()[index];
    let camera = game.camera_mut();
    camera.front_y = vertical;
    camera.back_y = vertical;
    camera.shown_front_y = vertical;
    camera.shown_back_y = vertical;
    let horizontal = assets.bird_scroll_x()[index];
    let camera = game.camera_mut();
    camera.front_x = horizontal;
    camera.back_x = horizontal;
    camera.shown_front_x = horizontal;
    camera.shown_back_x = horizontal;
    game.hero_mut().y = assets.bird_link_y()[index];
    game.hero_mut().x = assets.bird_link_x()[index];
    let unk1 = assets.bird_unk1()[index] as i16 as u16;
    let unk3 = assets.bird_unk3()[index] as i16 as u16;
    game.camera_mut().since_strip[0] = unk1;
    game.camera_mut().since_strip[1] = 0u16.wrapping_sub(unk1);
    game.camera_mut().since_strip[2] = unk3;
    game.camera_mut().since_strip[3] = 0u16.wrapping_sub(unk3);
    let screen = assets.bird_screen_indices()[index];
    game.area_mut().region = screen;
    game.area_mut().number = screen;
    let source = assets.bird_map16_source_offsets()[index];
    game.strip_mut().source = source;
    game.strip_mut().position = (source.wrapping_sub(0x400) & 0xf80) >> 7;
    game.strip_mut().target = (source.wrapping_sub(0x10) & 0x3e) >> 1;
    let camera_y = assets.bird_camera_y()[index];
    game.camera_mut().follow_y_low = camera_y;
    game.camera_mut().follow_y_high = camera_y.wrapping_sub(2);
    let camera_x = assets.bird_camera_x()[index];
    game.camera_mut().follow_x_low = camera_x;
    game.camera_mut().follow_x_high = camera_x.wrapping_sub(2);
    game.area_mut().open_door = 0;
    game.area_mut().changed_place = 0;
    load_new_screen_properties(game, &mut load_gfx_and_screen_size);
    reset_sprites(game);
    reload_overworld_sprites(game);
    game.hero_mut().in_doorway = 0;
    reset_torch_background_and_player(game);
}

pub fn find_partner_whirlpool_exit(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut load_bird_travel_position: impl FnMut(&mut Game<'_>, usize),
) -> bool {
    let screen = game.area().number;
    let Some(index) = assets
        .whirlpool_areas()
        .iter()
        .rposition(|&area| area == screen)
    else {
        return false;
    };
    game.room_mut().remembered_tiles_end = 0;
    load_bird_travel_position(game, index + 9);
    true
}

pub fn flute_menu_load_selected_screen_palettes(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut load_screens_palette_set: impl FnMut(&mut Game<'_>),
    mut load_palettes: impl FnMut(&mut Game<'_>, u8, u8),
    mut set_background_color: impl FnMut(&mut Game<'_>),
    mut load_palettes_inner: impl FnMut(&mut Game<'_>),
) {
    load_screens_palette_set(game);
    let screen = usize::from(game.area().number.to_le_bytes()[0]);
    let background = assets.background_palettes()[screen];
    let sprites = game.outdoors().character_colors[screen];
    load_palettes(game, background, sprites);
    set_background_color(game);
    load_palettes_inner(game);
}
pub fn module09_2a_recover_from_drowning(
    game: &mut Game<'_>,
    scroll: impl FnMut(&mut Game<'_>),
    recover: impl FnMut(&mut Game<'_>),
) {
    module09_recover_from_drowning(game, scroll, recover);
}
pub fn module09_2e_whirlpool(
    game: &mut Game<'_>,
    blue: impl FnMut(&mut Game<'_>),
    isolate: impl FnMut(&mut Game<'_>),
) {
    module09_whirlpool(game, blue, isolate);
}
