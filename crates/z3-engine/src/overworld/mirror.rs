//! The mirror, which takes the hero to the other world.

use super::*;

pub fn initialize_mirror_raster(game: &mut Game<'_>, mut line_effect: impl FnMut(LineEffect)) {
    game.display_mut().raster_effects = 0;
    Ripple {
        bounds: [-0x200, 0x200],
        pulls: [-0x40, 0x40],
        ..Ripple::default()
    }
    .keep(game);
    // The original keeps the lines to sway here too. Nothing reads them.
    game.stairs_mut().places = [0, 21, 8, 8];
    line_effect(LineEffect::Ripple);
    let horizontal_scroll = game.camera().back_x;
    game.display_mut().lines.0.fill(horizontal_scroll);
    game.display_mut().raster_effects = 0xc0;
}

pub(super) fn shift_mirror_raster_table(game: &mut Game<'_>) {
    let mut y = 232usize;
    loop {
        let value = game.display().lines[y - 8];
        for offset in [0, 2, 4, 6] {
            game.display_mut().lines[y + offset] = value;
        }
        y -= 8;
        if y == 0 {
            break;
        }
    }
}

pub fn mirror_warp_build_waving_raster_table(
    game: &mut Game<'_>,
    mut run_animation_submodules: impl FnMut(&mut Game<'_>),
) {
    run_animation_submodules(game);
    if game.scene().frame & 1 != 0 {
        return;
    }
    shift_mirror_raster_table(game);
    let mut ripple = Ripple::kept(game);
    let mut offset = ripple.advance();
    if game.look().countdown >= 0x30 && offset & !7 == 0 {
        ripple.bounds = [-0x100, 0x100];
        game.scene_mut().substep = game.scene().substep.wrapping_add(1);
        offset = 0;
    }
    ripple.keep(game);
    let value = game.camera().back_x.wrapping_add(offset as u16);
    for index in [0, 2, 4, 6] {
        game.display_mut().lines[index] = value;
    }
}

pub fn mirror_warp_build_dewaving_raster_table(
    game: &mut Game<'_>,
    mut run_animation_submodules: impl FnMut(&mut Game<'_>),
    mut set_fixed_color_and_scroll: impl FnMut(&mut Game<'_>),
) {
    run_animation_submodules(game);
    if game.scene().frame & 1 != 0 {
        return;
    }
    shift_mirror_raster_table(game);
    let value = [0xc0usize, 0xc8, 0xd0, 0xd8]
        .into_iter()
        .fold(0, |value, index| value | game.display().lines[index]);
    if value != game.camera().back_x {
        return;
    }
    game.display_mut().raster_effects = 0;
    game.scene_mut().substep = game.scene().substep.wrapping_add(1);
    set_fixed_color_and_scroll(game);
    let screen = game.area().number.to_le_bytes()[0] & 0x7f;
    if !game.quest().has_distant_backdrop(screen) {
        let horizontal = game.camera().back_x;
        game.camera_mut().front_x = horizontal;
        game.camera_mut().shown_front_x = horizontal;
        game.camera_mut().shown_back_x = horizontal;
        let vertical = game.camera().back_y;
        game.camera_mut().front_y = vertical;
        game.camera_mut().shown_front_y = vertical;
        game.camera_mut().shown_back_y = vertical;
    }
}

#[allow(clippy::too_many_arguments)]
pub fn module09_mirror_warp(
    game: &mut Game<'_>,
    mut initialize_raster: impl FnMut(&mut Game<'_>),
    mut initialize_white_filter: impl FnMut(&mut Game<'_>),
    mut load_gfx_and_screen_size: impl FnMut(&mut Game<'_>),
    mut build_waving_table: impl FnMut(&mut Game<'_>),
    mut build_dewaving_table: impl FnMut(&mut Game<'_>),
    mut finalize_destination: impl FnMut(&mut Game<'_>),
) {
    game.display_mut().hold_updates = game.display().hold_updates.wrapping_add(1);
    match game.scene().substep {
        0 => {
            if game.area().number.to_le_bytes()[0] >= 0x80 {
                game.scene_mut().step = 0;
                game.scene_mut().substep = 0;
                game.area_mut().load_step = 0;
                return;
            }
            let song = game.quest().song_for(Moment::ChangingWorlds);
            game.sounds_mut().song = song;
            game.area_mut().has_changed = 8;
            game.hero_mut().blinks_for = 0x90;
            initialize_raster(game);
            let world = game.world_state().world ^ 0x40;
            game.world_state_mut().world = world;
            game.area_mut().puzzle_progress = 0;
            let screen = (game.area().number.to_le_bytes()[0] & 0x3f) | world;
            at::put_low(screen, &mut game.area_mut().number);
            at::put_low(screen, &mut game.area_mut().region);
            game.area_mut().load_step = 0;
            initialize_white_filter(game);
            load_gfx_and_screen_size(game);
            game.scene_mut().substep = game.scene().substep.wrapping_add(1);
        }
        1 => {
            game.scene_mut().substep = 2;
            game.display_mut().raster_effects = 0xc0;
            build_waving_table(game);
        }
        2 => build_waving_table(game),
        3 => build_dewaving_table(game),
        _ => finalize_destination(game),
    }
}

pub fn mirror_warp_finalize_and_load_destination(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut reset_raster_and_iris: impl FnMut(&mut Game<'_>),
    mut reload_previously_loaded_sheets: impl FnMut(&mut Game<'_>),
) {
    reset_raster_and_iris(game);
    at::put_low(0, &mut game.look_mut().countdown);
    at::put_low(0, &mut game.look_mut().direction);
    reload_previously_loaded_sheets(game);
    set_song_list(game, assets);
    game.display_mut().raster_effects = 0x80;
    let music = game.outdoors().music[usize::from(game.area().number.to_le_bytes()[0])];
    game.sounds_mut().song = music & 0x0f;
    game.sounds_mut().ambient = music >> 4;
    let screen = game.area().number.to_le_bytes()[0];
    if let Some(song) = game.quest().song_on_landing(game.memory(), screen) {
        game.sounds_mut().song = song;
    }
    game.scene_mut().interrupted = game.scene().step;
    game.scene_mut().step = 0;
    game.scene_mut().substep = 0;
    game.area_mut().load_step = 0;
    game.display_mut().hold_updates = 0;
}

pub fn draw_screen_at_current_mirror_position(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut draw_quadrants_and_overlays: impl FnMut(&mut Game<'_>),
) {
    let source = game.strip().source;
    let destination = game.strip().target;
    let variable = game.strip().position;
    let screen = usize::from(game.area().number.to_le_bytes()[0]);
    if assets.overworld_map_is_small()[screen] != 0 {
        game.strip_mut().source = 0x390;
        game.strip_mut().position = (0x390u16.wrapping_sub(0x400) & 0xf80) >> 7;
        game.strip_mut().target = (0x390u16.wrapping_sub(0x10) & 0x3e) >> 1;
    }
    draw_quadrants_and_overlays(game);
    if game.scene().step == 44 {
        recover_mirror_bonk_changed_tiles(game);
    }
    game.strip_mut().position = variable;
    game.strip_mut().target = destination;
    game.strip_mut().source = source;
}

#[allow(clippy::too_many_arguments)]
pub fn mirror_warp_load_sprites_and_colors(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut load_screen_palette_set: impl FnMut(&mut Game<'_>),
    mut load_palettes: impl FnMut(&mut Game<'_>, u8, u8),
    mut apply_special_overworld_palette: impl FnMut(&mut Game<'_>),
    mut reset_sprites: impl FnMut(&mut Game<'_>),
    mut reload_overworld_sprites: impl FnMut(&mut Game<'_>),
    mut reset_link_items: impl FnMut(&mut Game<'_>),
    mut reset_torch_background_and_player: impl FnMut(&mut Game<'_>),
    mut initialize_mirror_portal: impl FnMut(&mut Game<'_>),
) {
    game.hero_mut().blinks_for = 0x90;
    let source_offset = game.strip().source;
    let destination_offset = game.strip().target;
    let variable = game.strip().position;
    let screen = usize::from(game.area().number.to_le_bytes()[0]);
    if assets.overworld_map_is_small()[screen] != 0 {
        game.strip_mut().source = 0x390;
        game.strip_mut().position = 0x1f;
        game.strip_mut().target = 0;
    }
    let source = game.tiles().words[..Tiles::FRONT].to_vec();
    map16_to_map8(game, assets, &source, 0);
    game.strip_mut().position = variable;
    game.strip_mut().target = destination_offset;
    game.strip_mut().source = source_offset;
    load_screen_palette_set(game);
    let background = assets.background_palettes()[screen];
    let sprites = game.outdoors().character_colors[screen];
    load_palettes(game, background, sprites);
    apply_special_overworld_palette(game);
    set_fixed_color_and_scroll(game);
    if game
        .quest()
        .has_distant_backdrop(game.area().number.to_le_bytes()[0])
    {
        game.display_mut().blend_layers = 1;
    }
    for index in 0..96 {
        game.colors_mut().shown[32 + index] = 0x7fff;
    }
    game.colors_mut().shown[0] = 0x7fff;
    if game.quest().warp_clears_backdrop(game.area().number) {
        game.colors_mut().shown[0] = 0;
        game.colors_mut().shown[32] = 0;
    }
    reset_sprites(game);
    reload_overworld_sprites(game);
    reset_link_items(game);
    reset_torch_background_and_player(game);
    game.hero_mut().action = 20;
    if game.area().number & 0x40 == 0 {
        initialize_mirror_portal(game);
    }
}
