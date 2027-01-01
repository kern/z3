//! The circle that opens and closes around the hero.

use super::*;

pub fn spotlight_configure_table_and_control(
    game: &mut Game<'_>,
    mut configure_table: impl FnMut(&mut Game<'_>),
    mut open_spotlight_next: impl FnMut(&mut Game<'_>),
) {
    configure_table(game);
    game.solid_mut().is_shown = 0;
    game.solid_mut().has_changed = 0;
    if game.scene().step != 0 {
        return;
    }
    if game.scene().module == 6 {
        game.hero_mut().y = game.returns().from_room.y;
    }
    open_spotlight_next(game);
}

pub fn module10_open_iris(game: &mut Game<'_>, mut spotlight_open: impl FnMut(&mut Game<'_>)) {
    spotlight_open(game);
    game.scene_mut().step = game.scene().step.wrapping_add(1);
}

pub fn module10_spotlight_open(
    game: &mut Game<'_>,
    mut sprite_main: impl FnMut(&mut Game<'_>),
    mut spotlight_open: impl FnMut(&mut Game<'_>),
    mut configure_table: impl FnMut(&mut Game<'_>),
    mut open_spotlight_next: impl FnMut(&mut Game<'_>),
    mut link_cel_main: impl FnMut(&mut Game<'_>),
) {
    sprite_main(game);
    if game.scene().step == 0 {
        module10_open_iris(game, &mut spotlight_open);
    } else {
        spotlight_configure_table_and_control(game, &mut configure_table, &mut open_spotlight_next);
    }
    link_cel_main(game);
}

pub fn open_spotlight_next(
    game: &mut Game<'_>,
    mut enable_force_blank: impl FnMut(&mut Game<'_>),
    mut reset_link_items: impl FnMut(&mut Game<'_>),
) {
    if game.scene().module != 9 {
        enable_force_blank(game);
        reset_link_items(game);
    }
    if game.scene().module == 9 {
        if !game.quest().exits_without_walking(game.room().number) {
            game.scene_mut().step = if game.hero().facing != 0 { 0x0a } else { 0x0b };
        }
        game.area_mut().transition_timer = 16;
        let rock = game.area().changed_place;
        if (game.area().open_door.to_le_bytes()[0] | rock as u8) != 0 && rock >> 8 != 0 {
            at::put_low(
                if rock & 0x8000 != 0 { 0x18 } else { 0 },
                &mut game.room_mut().door_counter,
            );
            game.area_mut().changed_place = rock & 0x7fff;
            at::put_low(0, &mut game.room_mut().door_step);
            game.scene_mut().step = 9;
            game.scene_mut().substep = 0;
            game.sounds_mut().effect_b = 21;
        }
    }
    let hero = game.hero_mut();
    hero.holds_sword_up = 0;
    let display = game.display_mut();
    display.scenery_window = 0;
    display.text_window = 0;
    display.sprite_window = 0;
    display.windowed_visible_layers = 0;
    display.windowed_blend_layers = 0;
    let screen = game.area().number.to_le_bytes()[0];
    if let Some([red, green, blue]) = game.quest().arrival_tint(screen) {
        game.display_mut().tint_red = red;
        game.display_mut().tint_green = green;
        game.display_mut().tint_blue = blue;
    }
}

pub fn dungeon_prep_exit_with_spotlight(
    game: &mut Game<'_>,
    mut entrance_music_track: impl FnMut(u16) -> u8,
    mut hud_floor_indicator: impl FnMut(&mut Game<'_>),
    mut iris_spotlight_close: impl FnMut(&mut Game<'_>),
) {
    game.solid_mut().is_shown = 0;
    game.solid_mut().has_changed = 0;
    if game.scene().indoors == 0 {
        terminate_waterfall_splashes(game);
        game.returns_mut().from_room.y = game.hero().y;
    }
    let entrance_song = entrance_music_track(game.area().entrance);
    if let Some(mut music) = game
        .quest()
        .doorway_song_change(game.memory(), entrance_song)
    {
        if music != 0xf2 {
            music = 0xf1;
        } else if game.sounds().playing == 12 {
            music = 7;
        }
        game.sounds_mut().song = music;
    }
    at::put_low(0, &mut game.scene_mut().floor_sign_timer);
    hud_floor_indicator(game);
    game.display_mut().hud_changed = game.display().hud_changed.wrapping_add(1);
    iris_spotlight_close(game);
    game.scene_mut().step = game.scene().step.wrapping_add(1);
}

pub fn module0f_spotlight_close(
    game: &mut Game<'_>,
    mut sprite_main: impl FnMut(&mut Game<'_>),
    mut prep_exit: impl FnMut(&mut Game<'_>),
    mut configure_and_control: impl FnMut(&mut Game<'_>),
    mut handle_velocity: impl FnMut(&mut Game<'_>),
    mut handle_moving_animation: impl FnMut(&mut Game<'_>),
    mut link_cel_main: impl FnMut(&mut Game<'_>),
) {
    sprite_main(game);
    if game.scene().step == 0 {
        prep_exit(game);
    } else {
        configure_and_control(game);
    }
    let outdoors = game.scene().indoors == 0;
    if outdoors {
        if game
            .quest()
            .has_waterfall_entrance(game.area().number.to_le_bytes()[0])
        {
            game.hero_mut().wades_in = 1;
        }
        game.hero_mut().gait = 6;
        handle_velocity(game);
        game.hero_mut().step_x = 0;
        game.hero_mut().step_y = 0;
    }
    let direction_index = if outdoors {
        usize::from(
            game.quest()
                .entrance_is_walked_down_into(game.area().entrance),
        )
    } else {
        usize::from(game.hero().facing >> 1)
    };
    let direction = [8u8, 4, 2, 1][direction_index];
    game.hero_mut().direction = direction;
    game.hero_mut().last_direction = direction;
    handle_moving_animation(game);
    link_cel_main(game);
}
pub fn module10_00_open_iris(game: &mut Game<'_>, spotlight: impl FnMut(&mut Game<'_>)) {
    module10_open_iris(game, spotlight);
}
pub fn open_spotlight_next2(
    game: &mut Game<'_>,
    blank: impl FnMut(&mut Game<'_>),
    reset: impl FnMut(&mut Game<'_>),
) {
    open_spotlight_next(game, blank, reset);
}
