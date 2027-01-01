//! Cross-unit portions of `messaging.c` used by the production service.
//!
//! These live outside `native_services.rs` so the large DungeonHooks routing
//! pass can proceed independently without losing the exact messaging ports.

use crate::fields as at;
use crate::numbers::Amount;
use crate::{
    ancilla::Ancilla,
    dungeon::{Dungeon, DungeonHooks},
    game::Game,
    hud::Hud,
    integration::NativeGameServices,
    messaging::MessagingRuntime,
    overworld,
    scenes::QuestScenes,
};

/// Exact `DungeonMap_RecoverGFX` body.
pub fn dungeon_map_recover_graphics<Q: QuestScenes>(
    services: &mut NativeGameServices<'_, Q>,
    game: &mut Game<'_>,
) {
    let raster = game.display().raster_effects;
    game.display_mut().raster_effects = 0;
    services.with_graphics_upload(game, |gfx| gfx.erase_tile_maps_normal());
    game.display_mut().visible_layers = game.get_u8(at::MAPBAK_TM);
    game.display_mut().blend_layers = game.get_u8(at::MAPBAK_TS);
    game.set_u8(
        at::MAIN_TILE_THEME_INDEX,
        game.get_u8(at::MAPBAK_MAIN_TILE_THEME_INDEX),
    );
    game.set_u8(
        at::SPRITE_GRAPHICS_INDEX,
        game.get_u8(at::MAPBAK_SPRITE_GRAPHICS_INDEX),
    );
    game.set_u8(
        at::AUX_TILE_THEME_INDEX,
        game.get_u8(at::MAPBAK_AUX_TILE_THEME_INDEX),
    );
    services.with_graphics_upload(game, |gfx| gfx.initialize_tilesets());
    game.set_u16(at::OVERWORLD_PALETTE_AUX_OR_MAIN, 0);
    game.set_u8(at::HUD_PALETTE, 0);
    Hud {
        game,
        runtime: services,
    }
    .rebuild();
    game.set_u8(at::OVERWORLD_SCREEN_TRANSITION, 0);
    game.set_u8(at::DUNG_CUR_QUADRANT_UPLOAD, 0);
    loop {
        {
            let mut dungeon = Dungeon::new(game.bytes_mut(), services);
            dungeon.water_flood_build_one_quadrant_for_canvas();
        }
        DungeonHooks::dungeon_refresh_upload_tilemap(services, game);
        {
            let mut dungeon = Dungeon::new(game.bytes_mut(), services);
            dungeon.dungeon_prepare_next_room_quadrant_upload();
        }
        DungeonHooks::dungeon_refresh_upload_tilemap(services, game);
        if game.get_u8(at::DUNG_CUR_QUADRANT_UPLOAD) == 0x10 {
            break;
        }
    }
    game.display_mut().pending_picture_job = 0;
    game.scene_mut().substep = 0;
    game.display_mut().raster_effects = raster;
    let palette = game.bytes_at(at::MAPBAK_PALETTE, 512).to_vec();
    game.bytes_at_mut(at::MAIN_PALETTE_BUFFER, 512)
        .copy_from_slice(&palette);
    let plusminus = game.get_u8(at::OVERWORLD_FIXED_COLOR_PLUSMINUS);
    for address in [at::TINT_RED, at::TINT_GREEN, at::TINT_BLUE] {
        game.set_u8(address, game.get_u8(address) | plusminus);
    }
    game.sounds_mut().effect_b = 16;
    game.sounds_mut().song = 0xf3;
    services.with_load_gfx(game, |gfx| gfx.recover_peg_gfx_from_mapping());
    game.display_mut().colors_changed = game.display().colors_changed.wrapping_add(1);
    game.set_u8(
        at::OVERWORLD_MAP_STATE,
        game.get_u8(at::OVERWORLD_MAP_STATE).wrapping_add(1),
    );
    game.display_mut().brightness = 0;
    game.display_mut().hold_updates = 0;
}

/// Exact two terminal dungeon-map dispatcher entries. The remaining drawing
/// entries are translated alongside their data tables in `messaging.rs`.
pub fn dungeon_map_terminal_step<Q: QuestScenes>(
    services: &mut NativeGameServices<'_, Q>,
    game: &mut Game<'_>,
    state: u8,
) -> bool {
    match state {
        6 => dungeon_map_recover_graphics(services, game),
        7 | 0x1b => {
            services.with_load_gfx(game, |gfx| gfx.dungeon_restore_star_tile_chr());
            game.set_u8(
                at::OVERWORLD_MAP_STATE,
                game.get_u8(at::OVERWORLD_MAP_STATE).wrapping_add(1),
            );
        }
        _ => return false,
    }
    true
}

fn death_prep_faint<Q: QuestScenes>(services: &mut NativeGameServices<'_, Q>, game: &mut Game<'_>) {
    game.hero_mut().facing = 2;
    game.set_u8(at::PLAYER_UNK1, 1);
    game.hero_mut().item_step = 0;
    game.set_u8(at::SOME_ANIMATION_TIMER_STEPS, 0);
    game.set_u8(at::SOME_ANIMATION_TIMER, 5);
    game.set_amount(Amount::HealthRefill, 0);
    game.set_amount(Amount::Health, 0);
    MessagingRuntime::link_reset_properties_c(services, game);
    let hero = game.hero_mut();
    hero.on_platform = 0;
    hero.looks_like_bunny = 0;
    hero.pushes = 0;
    hero.recoil = 0;
    hero.knocked_back_for = 0;
    hero.damage = 0;
    hero.is_transforming = 0;
    hero.gait = 0;
    hero.wants_poof = 0;
    for address in [
        at::DRAW_WATER_RIPPLES_OR_GRASS,
        at::FLAG_IS_ANCILLA_TO_PICK_UP,
    ] {
        game.set_u8(address, 0);
    }
    if game.hero_keeps_shape() {
        game.hero_mut().is_bunny = 0;
    }
    game.hero_mut().bunny_for = 0;
    let pan = MessagingRuntime::calculate_link_sfx_pan(services, game);
    game.sounds_mut().effect_a = 0x27 | pan;
    if !(0..4).any(|i| game.pack().bottles[i] == 6) {
        game.set_u16(at::INDEX_OF_CHANGABLE_DUNGEON_OBJS, 0);
    }
}

fn revival_fairy_main<Q: QuestScenes>(
    services: &mut NativeGameServices<'_, Q>,
    game: &mut Game<'_>,
) {
    Ancilla {
        game,
        runtime: services,
    }
    .revival_fairy_main();
}

/// Cross-unit bodies used by the game-over dispatcher in `messaging.c`.
///
/// The local timing/letter state machine remains in [`crate::messaging`]; this
/// function owns the exact LoadGfx, Ancilla, Dungeon, Hud, and Overworld calls
/// that the C translation dispatches across compilation units.
pub fn death_step<Q: QuestScenes>(
    services: &mut NativeGameServices<'_, Q>,
    game: &mut Game<'_>,
    state: u8,
) {
    match state {
        // `GameOver_DelayBeforeIris` calls this after its local timer and letter
        // initialization have completed.
        2 => services.with_load_gfx(game, |gfx| gfx.iris_spotlight_close()),
        3 => {
            services.with_load_gfx(game, |gfx| {
                gfx.palette_filter_restore_bg_subtractive_strict()
            });
            game.set_u16(
                at::MAIN_PALETTE_BUFFER,
                game.get_u16(at::MAIN_PALETTE_BUFFER + 0x40),
            );
            let main_module = game.scene().module;
            services.with_load_gfx(game, |gfx| gfx.iris_spotlight_configure_table());
            game.scene_mut().module = main_module;
            if game.scene().step != 0 {
                return;
            }
            for palette in 2..=7 {
                for color in 0..16 {
                    game.set_u16(at::MAIN_PALETTE_BUFFER + (palette * 16 + color) * 2, 0x18);
                }
            }
            game.set_u16(at::MAIN_PALETTE_BUFFER, 0x18);
            game.set_u16(at::MAIN_PALETTE_BUFFER + 0x40, 0x18);
            services.with_load_gfx(game, |gfx| gfx.iris_spotlight_reset_table());
            game.display_mut().tint_red = 0x20;
            game.display_mut().tint_green = 0x40;
            game.display_mut().tint_blue = 0x80;
            game.display_mut().scenery_window = 0;
            game.display_mut().text_window = 0;
            game.display_mut().sprite_window = 0;
            game.scene_mut().step = 4;
            game.display_mut().colors_changed = game.display().colors_changed.wrapping_add(1);
            game.display_mut().brightness = 15;
            game.display_mut().visible_layers = 20;
            game.display_mut().blend_layers = 0;
            game.display_mut().blend_mode = 32;
            game.set_u8(at::SEQUENCE_COUNTER, 64);
            game.set_u8(at::PALETTE_FILTER_COUNTDOWN, 0);
            game.set_u8(at::DARKENING_OR_LIGHTENING_SCREEN, 0);
            death_prep_faint(services, game);
        }
        5 => {
            services.with_load_gfx(game, |gfx| {
                gfx.palette_filter_restore_bg_subtractive_strict()
            });
            game.set_u16(
                at::MAIN_PALETTE_BUFFER,
                game.get_u16(at::MAIN_PALETTE_BUFFER + 0x40),
            );
            if game.get_u8(at::DARKENING_OR_LIGHTENING_SCREEN) != 0xff {
                return;
            }
            game.display_mut().mosaic_level = 0;
            game.set_u8(at::MOSAIC_INC_OR_DEC, 0);
            game.display_mut().mosaic = 3;
            for i in 0..4 {
                if game.pack().bottles[i] == 6 {
                    game.pack_mut().bottles[i] = 2;
                    game.set_u8(at::SEQUENCE_COUNTER, 12);
                    game.set_u8(at::LOAD_CHR_HALFSLOT_EVEN_ODD, 15);
                    services.with_load_gfx(game, |gfx| gfx.graphics_load_chr_half_slot());
                    game.set_u8(at::LOAD_CHR_HALFSLOT_EVEN_ODD, 0);
                    game.scene_mut().step = 10;
                    return;
                }
            }
            game.set_u8(at::INDEX_OF_CHANGABLE_DUNGEON_OBJS, 0);
            game.set_u8(at::INDEX_OF_CHANGABLE_DUNGEON_OBJS + 0x1, 0);
            game.display_mut().pending_picture_job = 22;
            game.display_mut().hold_updates = 22;
            game.scene_mut().step = game.scene().step.wrapping_add(1);
        }
        6 => {
            game.set_u8(at::SEQUENCE_COUNTER, 12);
            game.set_u8(at::LOAD_CHR_HALFSLOT_EVEN_ODD, 15);
            services.with_load_gfx(game, |gfx| gfx.graphics_load_chr_half_slot());
            game.set_u8(at::LOAD_CHR_HALFSLOT_EVEN_ODD, 0);
            game.set_u8(at::PALETTE_SP6R_INDOORS, 5);
            game.set_u16(at::OVERWORLD_PALETTE_AUX_OR_MAIN, 0x200);
            services.with_load_gfx(game, |gfx| {
                gfx.palette_load_sprite_environment_dungeon();
                gfx.palette_load_sprite_main();
            });
            game.display_mut().colors_changed = game.display().colors_changed.wrapping_add(1);
        }
        10 => {
            Ancilla {
                game,
                runtime: services,
            }
            .configure_revival_ancillae();
            game.set_amount(Amount::HealthRefill, 56);
            game.scene_mut().step = game.scene().step.wrapping_add(1);
            game.set_u8(at::OVERWORLD_MAP_STATE, 0);
        }
        11 => revival_fairy_main(services, game),
        // Restore0D still refills the HUD while its heart animation runs.
        0x31 => {
            revival_fairy_main(services, game);
            Hud {
                game,
                runtime: services,
            }
            .refill_logic();
        }
        12 => {
            if game.amount(Amount::HealthRefill) == 0 {
                let palette = game.bytes_at(at::MAPBAK_PALETTE, 256).to_vec();
                game.bytes_at_mut(at::AUX_PALETTE_BUFFER, 256)
                    .copy_from_slice(&palette);
                game.bytes_at_mut(at::MAIN_PALETTE_BUFFER + 0x40, 192)
                    .fill(0);
                game.set_u16(at::MAIN_PALETTE_BUFFER, 0);
                game.set_u16(at::PALETTE_FILTER_COUNTDOWN, 0);
                game.set_u16(at::DARKENING_OR_LIGHTENING_SCREEN, 2);
                game.set_u16(at::BLEND_CONTROL, game.get_u16(at::MAPBAK_BLEND_CONTROL));
                game.scene_mut().step = game.scene().step.wrapping_add(1);
            }
            revival_fairy_main(services, game);
            Hud {
                game,
                runtime: services,
            }
            .refill_logic();
        }
        13 => {
            game.set_u8(at::LOAD_CHR_HALFSLOT_EVEN_ODD, 1);
            services.with_load_gfx(game, |gfx| gfx.graphics_load_chr_half_slot());
            let fixed_color = game.get_u8(at::OVERWORLD_FIXED_COLOR_PLUSMINUS);
            Dungeon::new(game.bytes_mut(), services)
                .dungeon_approach_fixed_color_variable(fixed_color);
            game.scene_mut().step = game.scene().step.wrapping_add(1);
            revival_fairy_main(services, game);
            Hud {
                game,
                runtime: services,
            }
            .refill_logic();
        }
        14 => {
            services.with_load_gfx(game, |gfx| gfx.graphics_load_chr_half_slot());
            game.display_mut().blend_layers = game.get_u8(at::MAPBAK_TS);
            game.scene_mut().step = game.scene().step.wrapping_add(1);
        }
        15 => {
            services.with_load_gfx(game, |gfx| gfx.palette_filter_restore_bg_additive_strict());
            game.set_u16(
                at::MAIN_PALETTE_BUFFER,
                game.get_u16(at::MAIN_PALETTE_BUFFER + 0x40),
            );
            if game.get_u8(at::PALETTE_FILTER_COUNTDOWN) != 32 {
                return;
            }
            if game.scene().indoors == 0 {
                overworld::overworld_set_fixed_col_and_scroll(game);
            }
            game.display_mut().blend_layers = game.get_u8(at::MAPBAK_TS);
            game.scene_mut().module = game.scene().interrupted;
            game.scene_mut().step = 0;
            game.hero_mut().blinks_for = 144;
            game.sounds_mut().song = game.get_u8(at::MUSIC_UNK1_DEATH);
            game.sounds_mut().ambient = game.get_u8(at::SOUND_EFFECT_AMBIENT_LAST_DEATH);
            game.set_u16(
                at::PALETTE_FILTER_COUNTDOWN,
                game.get_u16(at::MAPBAK_BG1_X_OFFSET),
            );
            game.set_u16(
                at::DARKENING_OR_LIGHTENING_SCREEN,
                game.get_u16(at::MAPBAK_BG1_Y_OFFSET),
            );
        }
        0x30 => {
            Ancilla {
                game,
                runtime: services,
            }
            .game_over_text_draw();
        }
        _ => unreachable!("unsupported native game-over dispatcher state {state:#x}"),
    }
}
