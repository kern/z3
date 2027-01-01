//! How a land blurs in and out, and the worlds change.

use super::*;

pub fn reset_mosaic_down(game: &mut Game<'_>) {
    let mut level = game.display().mosaic_level;
    if game.look().countdown & 1 != 0 {
        level = level.wrapping_sub(0x10);
        game.display_mut().mosaic_level = level;
    }
    game.display_mut().layer_mode = 9;
    game.display_mut().mosaic = level | 7;
}

pub fn overworld_func1d() -> ! {
    panic!("Overworld_Func1D is an unreachable assertion stub in the C port")
}

pub fn overworld_func1e() -> ! {
    panic!("Overworld_Func1E is an unreachable assertion stub in the C port")
}

pub fn conditional_mosaic_control(game: &mut Game<'_>) {
    let mut level = game.display().mosaic_level;
    if game.look().countdown & 1 != 0 {
        level = level.wrapping_add(0x10);
        game.display_mut().mosaic_level = level;
    }
    game.display_mut().layer_mode = 9;
    game.display_mut().mosaic = level | 7;
}

pub fn reset_mosaic_always_increase(game: &mut Game<'_>) {
    let level = game.display().mosaic_level.wrapping_add(0x10);
    game.display_mut().mosaic_level = level;
    game.display_mut().layer_mode = 9;
    game.display_mut().mosaic = level | 7;
}

pub fn mosaic_transition_load_sprite_graphics(
    game: &mut Game<'_>,
    mut load_new_sprite_gfx_set: impl FnMut(&mut Game<'_>),
) {
    load_new_sprite_gfx_set(game);
    game.display_mut().brightness = 0x0f;
    game.display_mut().raster_effects = 0x80;
    at::put_low(
        game.look().target.wrapping_sub(1),
        &mut game.look_mut().countdown,
    );
    game.look_mut().target = 0;
    at::put_low(2, &mut game.look_mut().direction);
    game.scene_mut().substep = game.scene().substep.wrapping_add(1);
}

#[allow(clippy::too_many_arguments)]
pub fn start_mosaic_transition(
    game: &mut Game<'_>,
    mut conditional_mosaic_control: impl FnMut(&mut Game<'_>),
    mut is_playing_music_track: impl FnMut(u8) -> bool,
    mut reset_transition_props_and_interface: impl FnMut(&mut Game<'_>),
    mut apply_palette_filter_bounce: impl FnMut(&mut Game<'_>),
    mut decode_animated_sprite_tile: impl FnMut(&mut Game<'_>, u8),
    mut load_from_special_overworld: impl FnMut(&mut Game<'_>),
) {
    conditional_mosaic_control(game);
    match game.scene().substep {
        0 => {
            let screen = game.area().number.to_le_bytes()[0];
            if !game.quest().mosaic_exit_keeps_song(screen) {
                let music = game.outdoors().music[usize::from(screen)] & 0x0f;
                if !is_playing_music_track(music) {
                    game.sounds_mut().song = 0xf1;
                }
            }
            reset_transition_props_and_interface(game);
        }
        1 => apply_palette_filter_bounce(game),
        _ => {
            game.display_mut().brightness = 0x80;
            game.scene_mut().substep = 0;
            let screen = game.area().number.to_le_bytes()[0];
            if let Some(picture) = game.quest().screen_picture(screen) {
                decode_animated_sprite_tile(game, picture);
            }
            if game.area().region.to_le_bytes()[0] != 0 && game.scene().module != 11 {
                game.display_mut().visible_layers = 0x16;
                game.display_mut().blend_layers = 1;
                game.display_mut().blend_control = 0x82;
                game.display_mut().blend_mode = 0x20;
                game.scene_mut().step = game.scene().step.wrapping_add(1);
                return;
            }
            if game.scene().step == 36 {
                load_from_special_overworld(game);
                let screen = game.area().number.to_le_bytes()[0];
                if let Some(picture) = game.quest().screen_picture(screen) {
                    decode_animated_sprite_tile(game, picture);
                }
            }
            game.scene_mut().step = game.scene().step.wrapping_add(1);
        }
    }
}

pub fn overworld_func1c(
    game: &mut Game<'_>,
    mut load_new_sprite_gfx_set: impl FnMut(&mut Game<'_>),
    mut incremental_canvas_upload: impl FnMut(&mut Game<'_>),
    mut apply_palette_filter_bounce: impl FnMut(&mut Game<'_>),
) {
    reset_mosaic_down(game);
    match game.scene().substep {
        0 => mosaic_transition_load_sprite_graphics(game, &mut load_new_sprite_gfx_set),
        1 => {
            incremental_canvas_upload(game);
            apply_palette_filter_bounce(game);
        }
        _ => {
            let screen = game.area().number.to_le_bytes()[0];
            if let Some(song) = game.quest().song_when_mist_clears(screen) {
                game.sounds_mut().song = song;
            }
            game.scene_mut().step = 8;
            game.scene_mut().substep = 0;
        }
    }
}

pub fn overworld_func22(game: &mut Game<'_>) {
    let brightness = game.display().brightness.wrapping_add(1);
    game.display_mut().brightness = brightness;
    if brightness == 15 {
        game.scene_mut().step = 0;
        game.scene_mut().substep = 0;
    }
}

pub fn overworld_func18(
    game: &mut Game<'_>,
    mut enter_special_area: impl FnMut(&mut Game<'_>),
    mut load_overlays: impl FnMut(&mut Game<'_>),
) {
    game.hero_mut().swim_stroke = 0;
    let main_module = game.scene().module;
    let submodule = game.scene().step;
    enter_special_area(game);
    load_overlays(game);
    game.scene_mut().step = submodule.wrapping_add(1);
    game.scene_mut().module = main_module;
}

pub fn overworld_func19(game: &mut Game<'_>, mut load_and_advance: impl FnMut(&mut Game<'_>)) {
    let main_module = game.scene().module;
    let submodule = game.scene().step;
    load_and_advance(game);
    game.scene_mut().step = submodule.wrapping_add(1);
    game.scene_mut().module = main_module;
}

pub fn fade_back_in_from_mosaic(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut load_palettes: impl FnMut(&mut Game<'_>, u8, u8),
    mut load_new_sprite_gfx_set: impl FnMut(&mut Game<'_>),
    mut incremental_canvas_upload: impl FnMut(&mut Game<'_>),
    mut apply_palette_filter_bounce: impl FnMut(&mut Game<'_>),
    mut is_playing_music_track: impl FnMut(u8) -> bool,
) {
    reset_mosaic_down(game);
    match game.scene().substep {
        0 => {
            let screen = usize::from(game.area().number.to_le_bytes()[0]);
            let background = assets.background_palettes()[screen];
            let sprites = game.outdoors().character_colors[screen];
            load_palettes(game, background, sprites);
            mosaic_transition_load_sprite_graphics(game, &mut load_new_sprite_gfx_set);
        }
        1 => {
            incremental_canvas_upload(game);
            apply_palette_filter_bounce(game);
        }
        _ => {
            game.sounds_mut().last_sent = game.sounds().playing;
            let screen = game.area().number.to_le_bytes()[0];
            if !game.quest().mosaic_arrival_keeps_song(screen) {
                let music = game.outdoors().music[usize::from(screen)];
                let ambient = music >> 4;
                game.sounds_mut().ambient = if ambient != 0 { ambient } else { 5 };
                if !is_playing_music_track(music & 0x0f) {
                    game.sounds_mut().song = music & 0x0f;
                }
            }
            game.scene_mut().step = 8;
            game.scene_mut().substep = 0;
            if game.scene().module == 11 {
                game.scene_mut().module = 9;
                game.scene_mut().step = 31;
                game.area_mut().transition_timer = 12;
            }
        }
    }
}
pub fn overworld_mosaic_transition_load_sprite_graphics_and_set_mosaic(
    game: &mut Game<'_>,
    load: impl FnMut(&mut Game<'_>),
) {
    mosaic_transition_load_sprite_graphics(game, load);
}
