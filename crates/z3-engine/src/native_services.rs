//! Production cross-module service composition for the native runtime.

use crate::dungeon::DungeonHooks;
use crate::fields::{self as at, Field};
use crate::game::Game;
use crate::game_state::GameState;
use crate::hud::{Hud, HudRenderOp, HudRuntime};
use crate::integration::{
    NativeGameServices, NativeHostAction, OverworldCall, OverworldServices, SpotlightServices,
    UnifiedGameplayServices,
};
use crate::load_gfx::{GraphicsCpu, GraphicsUpload, LoadGfx, LoadGfxHooks};
use crate::messaging::{Messaging, MessagingAssets, MessagingRuntime};
use crate::misc::{MiscCall, MiscHooks};
use crate::numbers::Amount;
use crate::overworld::{self, PlayerControlHooks, PreOverworldHooks, TransitionHooks};
use crate::player_cel::PlayerCelHooks;
use crate::scenes::QuestScenes;
use crate::screen::LineEffect;

/// Marker used only for LoadGfx entrypoints whose C bodies make no
/// cross-translation-unit calls. Callback-bearing entrypoints are routed
/// through `NativeGameServices::with_load_gfx`, which owns the real hooks.
pub struct NoGfxHooks;
impl LoadGfxHooks for NoGfxHooks {
    fn reset_text_pictures(&mut self) {
        unreachable!("hook-free LoadGfx entrypoint wrote the DISPLAY")
    }
    fn use_iris(&mut self) {
        unreachable!("hook-free LoadGfx entrypoint configured RASTER")
    }
    fn load_warp_destination(&mut self, _memory: &mut GameState) {
        unreachable!("hook-free LoadGfx entrypoint changed warp destination")
    }
    fn pre_overworld_load_overlays(&mut self, _memory: &mut GameState) {
        unreachable!("hook-free LoadGfx entrypoint loaded overlays")
    }
    fn overworld_draw_mirror_position(&mut self, _memory: &mut GameState) {
        unreachable!("hook-free LoadGfx entrypoint drew mirror position")
    }
    fn mirror_warp_load_sprites_and_colors(&mut self, _memory: &mut GameState) {
        unreachable!("hook-free LoadGfx entrypoint loaded mirror sprites")
    }
    fn handle_followers_after_mirroring(&mut self, _memory: &mut GameState) {
        unreachable!("hook-free LoadGfx entrypoint handled followers")
    }
    fn sprite_reset_all(&mut self, _memory: &mut GameState) {
        unreachable!("hook-free LoadGfx entrypoint reset sprites")
    }
    fn file_select_gear(&mut self, _slot: usize) -> (u8, u8, u8, u8) {
        unreachable!("hook-free LoadGfx entrypoint requested SAVE_FILE gear")
    }
}

impl<Q: QuestScenes> NativeGameServices<'_, Q> {
    pub fn with_load_gfx(
        &mut self,
        game: &mut Game<'_>,
        operation: impl FnOnce(
            &mut GraphicsCpu<'_, crate::assets::RuntimeAssets<'_>, NativeGameServices<'_, Q>>,
        ),
    ) {
        let assets = self.assets;
        operation(&mut GraphicsCpu {
            memory: game.bytes_mut(),
            assets,
            hooks: self,
        });
    }

    pub fn with_graphics_upload(
        &mut self,
        game: &mut Game<'_>,
        operation: impl FnOnce(&mut GraphicsUpload<'_, crate::assets::RuntimeAssets<'_>>),
    ) {
        operation(&mut GraphicsUpload {
            memory: game.bytes_mut(),
            canvas: self.scratch_canvas.as_mut(),
            assets: self.assets,
        });
    }
}

impl<Q: QuestScenes> LoadGfxHooks for NativeGameServices<'_, Q> {
    fn reset_text_pictures(&mut self) {
        self.pending_text_picture_reset = true;
    }

    fn use_iris(&mut self) {
        self.pending_iris = true;
    }

    fn load_warp_destination(&mut self, memory: &mut GameState) {
        let mut game = Game::new(memory);
        if game.get_u8(at::MAIN_MODULE_INDEX) != 21 {
            return;
        }
        PreOverworldHooks::load_from_dungeon(self, &mut game);
        self.with_load_gfx(&mut game, |gfx| {
            gfx.decompress_animated_overworld_tiles(0x5a);
        });
        overworld::reset_ancilla_and_cutscene(&mut game, |game, selected| {
            crate::ancilla::Ancilla {
                game,
                runtime: self,
            }
            .terminate_select_interactives(selected);
        });
    }

    fn pre_overworld_load_overlays(&mut self, memory: &mut GameState) {
        let mut game = Game::new(memory);
        overworld::pre_overworld_load_overlays(&mut game, |game| {
            overworld::load_overlays_inner(game, |game| {
                overworld::load_overworld_overlay(game, self.assets);
            });
        });
    }

    fn overworld_draw_mirror_position(&mut self, memory: &mut GameState) {
        let mut game = Game::new(memory);
        overworld::draw_screen_at_current_mirror_position(&mut game, self.assets, |game| {
            overworld::draw_quadrants_and_overlays(
                game,
                self.assets,
                overworld::overworld_load_event_overlay,
            );
        });
    }

    fn mirror_warp_load_sprites_and_colors(&mut self, memory: &mut GameState) {
        let services = std::cell::RefCell::new(self);
        let assets = services.borrow().assets;
        let mut game = Game::new(memory);
        overworld::mirror_warp_load_sprites_and_colors(
            &mut game,
            assets,
            |game| {
                services
                    .borrow_mut()
                    .with_load_gfx(game, |gfx| gfx.overworld_load_screens_palette_set())
            },
            |game, background, sprites| {
                services
                    .borrow_mut()
                    .with_load_gfx(game, |gfx| gfx.overworld_load_palettes(background, sprites))
            },
            |game| {
                services
                    .borrow_mut()
                    .with_load_gfx(game, |gfx| gfx.palette_special_ow())
            },
            |game| {
                crate::sprite::Sprite::new(game.bytes_mut(), &mut **services.borrow_mut())
                    .sprite_reset_all()
            },
            |game| PreOverworldHooks::reload_overworld_sprites(&mut **services.borrow_mut(), game),
            |game| {
                crate::player::Player {
                    game,
                    runtime: &mut **services.borrow_mut(),
                    applied_movement_to_camera: false,
                }
                .link_item_reset_from_overworld_things();
            },
            |game| {
                TransitionHooks::reset_torch_background_and_player(
                    &mut **services.borrow_mut(),
                    game,
                )
            },
            |game| PreOverworldHooks::initialize_mirror_portal(&mut **services.borrow_mut(), game),
        );
    }

    fn handle_followers_after_mirroring(&mut self, memory: &mut GameState) {
        let mut game = Game::new(memory);
        crate::player::Player {
            game: &mut game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .handle_followers_after_mirroring();
    }

    fn sprite_reset_all(&mut self, memory: &mut GameState) {
        crate::sprite::Sprite::new(memory, self).sprite_reset_all();
    }
}
impl<Q: QuestScenes> MessagingRuntime for NativeGameServices<'_, Q> {
    fn misc_bugfixes_enabled(&self) -> bool {
        self.enhanced_features0 & 0x1000 != 0
    }

    fn run_hud_module(&mut self, game: &mut Game<'_>) {
        Hud {
            game,
            runtime: self,
        }
        .run_module();
    }

    fn hud_floor_indicator(&mut self, game: &mut Game<'_>) {
        Hud {
            game,
            runtime: self,
        }
        .floor_indicator();
    }

    fn link_cel_main(&mut self, game: &mut Game<'_>) {
        UnifiedGameplayServices::run_link_cel_main(self, game);
    }

    fn enable_force_blank(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |gfx| gfx.enable_force_blank());
    }

    fn reset_hud_palettes_4_and_5(&mut self, game: &mut Game<'_>) {
        LoadGfx {
            memory: game.bytes_mut(),
            canvas: self.scratch_canvas.as_mut(),
            assets: self.assets,
            hooks: &mut NoGfxHooks,
        }
        .reset_hud_palettes_4_and_5();
    }

    fn decompress_story_gfx(&mut self, game: &mut Game<'_>) {
        LoadGfx {
            memory: game.bytes_mut(),
            canvas: self.scratch_canvas.as_mut(),
            assets: self.assets,
            hooks: &mut NoGfxHooks,
        }
        .attract_decompress_story_gfx();
    }

    fn palette_filter_history(&mut self, game: &mut Game<'_>) {
        LoadGfx {
            memory: game.bytes_mut(),
            canvas: self.scratch_canvas.as_mut(),
            assets: self.assets,
            hooks: &mut NoGfxHooks,
        }
        .palette_filter_history();
    }

    fn apply_palette_filter_bounce(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |gfx| gfx.apply_palette_filter_bounce());
    }

    fn reset_transition_props_and_advance_reset_interface(&mut self, game: &mut Game<'_>) {
        crate::dungeon::Dungeon::new(game.bytes_mut(), self)
            .reset_transition_props_and_advance_reset_interface();
    }

    fn hud_refill_health(&mut self, game: &mut Game<'_>) -> bool {
        Hud {
            game,
            runtime: self,
        }
        .refill_health()
    }

    fn hud_refill_magic(&mut self, game: &mut Game<'_>) -> bool {
        Hud {
            game,
            runtime: self,
        }
        .refill_magic_power()
    }

    fn draw_selected_item(&mut self, game: &mut Game<'_>, item: u8) {
        let value = if matches!(item, 3 | 32) {
            1
        } else {
            game.get_u8(at::LINK_ITEM_BOW + usize::from(item))
        };
        let tool = game.quest().menu_tool(game.memory(), item.wrapping_add(1));
        let icon = tool.map_or_else(
            || Hud::<NativeGameServices<'_, Q>>::item_box_icon(item, value),
            |tool| tool.icon,
        );
        game.set_u16(at::TILE_EDITS_MAP + 0x2c2, icon[0]);
        game.set_u16(at::TILE_EDITS_MAP + 0x2c4, icon[1]);
        game.set_u16(at::TILE_EDITS_MAP + 0x2ec, icon[2]);
        game.set_u16(at::TILE_EDITS_MAP + 0x2ee, icon[3]);
    }

    fn world_map_load_light(&mut self, game: &mut Game<'_>) {
        crate::integration::setup_world_map_registers(game);
        self.pending_host_actions
            .push(NativeHostAction::WorldMapLoadLight);
    }

    fn world_map_load_dark(&mut self, game: &mut Game<'_>) {
        if game.get_u16(at::OVERWORLD_SCREEN_INDEX) & 0x40 != 0 {
            game.bytes_at_mut(at::TILE_EDITS_LENGTH, 1024)
                .copy_from_slice(&self.assets.bytes(68)[..1024]);
            game.set_u8(at::PENDING_PICTURE_JOB, 21);
        }
        game.set_u8(
            at::OVERWORLD_MAP_STATE,
            game.get_u8(at::OVERWORLD_MAP_STATE).wrapping_add(1),
        );
    }

    fn world_map_load_sprite_gfx(&mut self, game: &mut Game<'_>) {
        game.set_u8(at::LOAD_CHR_HALFSLOT_EVEN_ODD, 0x10);
        LoadGfx {
            memory: game.bytes_mut(),
            canvas: self.scratch_canvas.as_mut(),
            assets: self.assets,
            hooks: &mut NoGfxHooks,
        }
        .graphics_load_chr_half_slot();
        game.set_u8(at::LOAD_CHR_HALFSLOT_EVEN_ODD, 0);
        game.set_u8(
            at::OVERWORLD_MAP_STATE,
            game.get_u8(at::OVERWORLD_MAP_STATE).wrapping_add(1),
        );
    }

    fn world_map_restore_gfx(&mut self, game: &mut Game<'_>) {
        let brightness = game.get_u8(at::BRIGHTNESS).wrapping_sub(1);
        game.set_u8(at::BRIGHTNESS, brightness);
        if brightness != 0 {
            return;
        }
        self.with_load_gfx(game, |gfx| gfx.enable_force_blank());
        game.set_u8(
            at::OVERWORLD_MAP_STATE,
            game.get_u8(at::OVERWORLD_MAP_STATE).wrapping_add(1),
        );
        let palette = game.bytes_at(at::AUX_PALETTE_BUFFER, 512).to_vec();
        game.bytes_at_mut(at::MAIN_PALETTE_BUFFER, 512)
            .copy_from_slice(&palette);
        game.set_u16(at::BLEND_CONTROL, game.get_u16(at::MAPBAK_BLEND_CONTROL));
        game.set_u16(at::TEXT_SCROLL_X, 0);
        game.set_u16(at::TEXT_SCROLL_Y, 0);
        for (dst, src) in [
            (at::FRONT_SCROLL_X, at::MAPBAK_FRONT_SCROLL_X),
            (at::BACK_SCROLL_X, at::MAPBAK_BACK_SCROLL_X),
            (at::FRONT_SCROLL_Y, at::MAPBAK_FRONT_SCROLL_Y),
            (at::BACK_SCROLL_Y, at::MAPBAK_BACK_SCROLL_Y),
        ] {
            game.set_u16(dst, game.get_u16(src));
        }
        game.set_u16(at::VISIBLE_LAYERS, game.get_u16(at::MAPBAK_TM));
        self.pending_host_actions
            .push(NativeHostAction::LineEffect(LineEffect::MapTilting));
        game.set_u8(at::RASTER_EFFECTS, 0x80);
        game.set_u8(at::LAYER_MODE, 9);
        game.set_u8(at::HOLD_SCREEN_UPDATES, 0);
    }

    fn world_map_exit(&mut self, game: &mut Game<'_>) {
        game.set_u16(at::OVERWORLD_PALETTE_AUX_OR_MAIN, 0);
        game.set_u8(at::OVERWORLD_PALETTE_AUX3_BP7_LO + 0x1, 0);
        self.with_graphics_upload(game, |gfx| gfx.initialize_tilesets());
        game.set_u8(
            at::COLORS_CHANGED,
            game.get_u8(at::COLORS_CHANGED).wrapping_add(1),
        );
        game.set_u8(at::DUNG_DRAW_WIDTH_INDICATOR, 0);
        game.set_u8(at::OVERWORLD_MAP_STATE, 0);
        game.set_u8(at::SUBSUBMODULE_INDEX, 0);
        game.set_u8(
            at::MAIN_MODULE_INDEX,
            game.get_u8(at::SAVED_MODULE_FOR_MENU),
        );
        game.set_u8(at::SUBMODULE_INDEX, 32);
        game.set_u16(at::TILE_EDITS_LENGTH, 0);
        game.set_u8(at::RASTER_EFFECTS, game.get_u8(at::MAPBAK_RASTER_EFFECTS));
        let music =
            game.get_u8(at::OVERWORLD_MUSIC + usize::from(game.get_u8(at::OVERWORLD_SCREEN_INDEX)));
        game.set_u8(at::SOUND_EFFECT_AMBIENT, music >> 4);
        game.set_u8(at::SOUND_EFFECT_2, 0x10);
        game.set_u8(at::MUSIC_CONTROL, 0xf3);
    }

    fn dungeon_map_step(&mut self, game: &mut Game<'_>, state: u8) {
        assert!(
            crate::native_messaging_services::dungeon_map_terminal_step(self, game, state),
            "all non-terminal dungeon/world map steps are owned directly by Messaging"
        );
    }

    fn death_step(&mut self, game: &mut Game<'_>, state: u8) {
        crate::native_messaging_services::death_step(self, game, state);
    }

    fn iris_spotlight_reset_table(&mut self, game: &mut Game<'_>) {
        LoadGfx {
            memory: game.bytes_mut(),
            canvas: self.scratch_canvas.as_mut(),
            assets: self.assets,
            hooks: &mut NoGfxHooks,
        }
        .iris_spotlight_reset_table();
    }

    fn flute_load_overlay(&mut self, game: &mut Game<'_>) {
        let module = game.get_u16(at::MAIN_MODULE_INDEX);
        let map_state = game.get_u16(at::OVERWORLD_MAP_STATE);
        overworld::load_and_build_screen(game, self.assets, |game| {
            overworld::draw_quadrants_and_overlays(
                game,
                self.assets,
                overworld::overworld_load_event_overlay,
            );
        });
        game.set_u16(at::OVERWORLD_MAP_STATE, map_state.wrapping_add(1));
        game.set_u16(at::MAIN_MODULE_INDEX, module);
    }

    fn flute_load_selected_screen(&mut self, game: &mut Game<'_>) {
        let quest = game.quest();
        quest.on_screen_change(game.bytes_mut());
        let services = std::cell::RefCell::new(self);
        let assets = services.borrow().assets;
        if game.get_u8(at::SEQUENCE_COUNTER) & 0x40 == 0 {
            overworld::flute_menu_load_transport(game, |game, position| {
                overworld::load_bird_travel_position(
                    game,
                    assets,
                    usize::from(position),
                    |game| overworld::load_gfx_and_screen_size(game, assets),
                    |game| {
                        crate::sprite::Sprite::new(game.bytes_mut(), &mut **services.borrow_mut())
                            .sprite_reset_all();
                    },
                    |game| {
                        PreOverworldHooks::reload_overworld_sprites(
                            &mut **services.borrow_mut(),
                            game,
                        );
                    },
                    |game| {
                        TransitionHooks::reset_torch_background_and_player(
                            &mut **services.borrow_mut(),
                            game,
                        );
                    },
                );
            });
        }
        overworld::flute_menu_load_selected_screen_palettes(
            game,
            assets,
            |game| {
                services
                    .borrow_mut()
                    .with_load_gfx(game, |gfx| gfx.overworld_load_screens_palette_set());
            },
            |game, bg, sprites| {
                services
                    .borrow_mut()
                    .with_load_gfx(game, |gfx| gfx.overworld_load_palettes(bg, sprites));
            },
            |game| {
                services
                    .borrow_mut()
                    .with_load_gfx(game, |gfx| gfx.palette_set_ow_bg_color());
            },
            |game| {
                services
                    .borrow_mut()
                    .with_load_gfx(game, |gfx| gfx.overworld_load_palettes_inner());
            },
        );
        let animated_tiles = game
            .quest()
            .animated_tiles(game.get_u8(at::OVERWORLD_SCREEN_INDEX));
        services.borrow_mut().with_load_gfx(game, |gfx| {
            gfx.decompress_animated_overworld_tiles(animated_tiles);
        });
        services
            .borrow_mut()
            .with_graphics_upload(game, |gfx| gfx.initialize_tilesets());
        overworld::overworld_set_fixed_col_and_scroll(game);
        game.set_u16(at::OVERWORLD_PALETTE_AUX_OR_MAIN, 0);
        game.set_u8(at::OVERWORLD_PALETTE_AUX3_BP7_LO + 0x1, 0);
        game.set_u8(
            at::OVERWORLD_MAP_STATE,
            game.get_u8(at::OVERWORLD_MAP_STATE).wrapping_add(1),
        );
        game.set_u8(at::DUNG_DRAW_WIDTH_INDICATOR, 0);
        overworld::overworld_load_overlays2(game, assets);
        game.set_u8(
            at::SUBMODULE_INDEX,
            game.get_u8(at::SUBMODULE_INDEX).wrapping_sub(1),
        );
        game.set_u8(at::SOUND_EFFECT_2, 16);
        let music =
            game.get_u8(at::OVERWORLD_MUSIC + usize::from(game.get_u8(at::OVERWORLD_SCREEN_INDEX)));
        game.set_u8(at::SOUND_EFFECT_AMBIENT, music >> 4);
        let playing =
            OverworldServices::is_playing_music_track(&mut **services.borrow_mut(), music & 0x0f);
        game.set_u8(at::MUSIC_CONTROL, if playing { 0xf3 } else { music & 0x0f });
    }

    fn flute_finish(&mut self, game: &mut Game<'_>) {
        crate::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .add_bird_travel_something(0x27, 4);
        UnifiedGameplayServices::run_sprite_main(self, game);
    }

    fn flute_sprite_main(&mut self, game: &mut Game<'_>) {
        UnifiedGameplayServices::run_sprite_main(self, game);
    }

    fn transfer_map_characters(&mut self, _game: &mut Game<'_>) {
        self.pending_host_actions
            .push(NativeHostAction::TransferMode7Characters);
    }

    fn overworld_map_setup_raster(&mut self, _game: &mut Game<'_>, _zoomed: bool) {
        self.pending_host_actions
            .push(NativeHostAction::WorldMapTilt);
    }

    fn prayer_setup_raster(&mut self, game: &mut Game<'_>) {
        self.pending_host_actions
            .push(NativeHostAction::LineEffect(LineEffect::PrayerLight));
        game.set_u8(at::SCENERY_WINDOW, 0x33);
        game.set_u8(at::TEXT_WINDOW, 3);
        game.set_u8(at::SPRITE_WINDOW, 0x33);
        game.set_u8(at::WINDOWED_VISIBLE_LAYERS, game.get_u8(at::VISIBLE_LAYERS));
        game.set_u8(at::WINDOWED_BLEND_LAYERS, game.get_u8(at::BLEND_LAYERS));
        game.set_u8(at::RASTER_EFFECTS, 0x80);
        game.bytes_at_mut(at::RASTER_LINES, 240 * 2).fill(0);
    }

    fn dungeon_map_prepare_graphics(&mut self, game: &mut Game<'_>) {
        let raster = game.get_u8(at::RASTER_EFFECTS);
        game.set_u8(at::RASTER_EFFECTS, 0);
        game.set_u8(
            at::MAPBAK_MAIN_TILE_THEME_INDEX,
            game.get_u8(at::MAIN_TILE_THEME_INDEX),
        );
        game.set_u8(
            at::MAPBAK_SPRITE_GRAPHICS_INDEX,
            game.get_u8(at::SPRITE_GRAPHICS_INDEX),
        );
        game.set_u8(
            at::MAPBAK_AUX_TILE_THEME_INDEX,
            game.get_u8(at::AUX_TILE_THEME_INDEX),
        );
        game.set_u8(at::MAPBAK_TM, game.get_u8(at::VISIBLE_LAYERS));
        game.set_u8(at::MAPBAK_TS, game.get_u8(at::BLEND_LAYERS));
        game.set_u8(at::MAIN_TILE_THEME_INDEX, 32);
        game.set_u8(
            at::SPRITE_GRAPHICS_INDEX,
            0x80 | (game.get_u16(at::CUR_PALACE_INDEX_X2) >> 1) as u8,
        );
        game.set_u8(at::AUX_TILE_THEME_INDEX, 64);
        game.set_u8(at::VISIBLE_LAYERS, 0x16);
        game.set_u8(at::BLEND_LAYERS, 1);
        self.with_graphics_upload(game, |gfx| {
            gfx.erase_tile_maps_dungeonmap();
            gfx.initialize_tilesets();
        });
        game.set_u16(at::OVERWORLD_PALETTE_AUX_OR_MAIN, 0x200);
        self.with_load_gfx(game, |gfx| {
            gfx.palette_load_dungeon_map_bg();
            gfx.palette_load_dungeon_map_sprite();
        });
        game.set_u8(at::HUD_PALETTE, 1);
        self.with_load_gfx(game, |gfx| {
            gfx.palette_load_hud();
            gfx.load_actual_gear_palettes();
        });
        game.set_u8(
            at::COLORS_CHANGED,
            game.get_u8(at::COLORS_CHANGED).wrapping_add(1),
        );
        game.set_u8(
            at::DUNGMAP_INIT_STATE,
            game.get_u8(at::DUNGMAP_INIT_STATE).wrapping_add(1),
        );
        game.set_u8(at::RASTER_EFFECTS, raster);
        game.set_u8(at::PENDING_MAP_STRIPES, 9);
        game.set_u8(at::HOLD_SCREEN_UPDATES, 9);
    }

    fn dungeon_map_recover_graphics(&mut self, game: &mut Game<'_>) {
        crate::native_messaging_services::dungeon_map_recover_graphics(self, game);
    }

    fn interface_gameplay_step(&mut self, game: &mut Game<'_>, run_world: bool) {
        if game.get_u8(at::PLAYER_IS_INDOORS) != 0 && game.get_u8(at::SUBMODULE_INDEX) != 3 {
            crate::dungeon::Dungeon::new(game.bytes_mut(), self).dungeon_push_block_handler();
        }
        if !run_world {
            return;
        }
        UnifiedGameplayServices::run_sprite_main(self, game);
        UnifiedGameplayServices::run_link_cel_main(self, game);
        if game.get_u8(at::PLAYER_IS_INDOORS) == 0 {
            overworld::overworld_overlay_handle_rain(game);
        }
        Hud {
            game,
            runtime: self,
        }
        .refill_logic();
        if game.get_u8(at::SUBMODULE_INDEX) != 2 {
            DungeonHooks::orient_lamp_light_cone(self, game);
        }
    }

    fn display_select_menu(&mut self, game: &mut Game<'_>) {
        HudRuntime::display_select_menu(self, game);
    }

    fn link_reset_properties_c(&mut self, game: &mut Game<'_>) {
        crate::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .link_reset_properties_c();
    }

    fn death_finalize_choice(
        &mut self,
        game: &mut Game<'_>,
        save_file: &mut [u8],
        count_as_death: bool,
    ) {
        // Death_Func15 is also reached by Module17_SaveAndQuit. Calling back
        // into Messaging::death_func15 here would recurse indefinitely.
        game.set_u8(at::MUSIC_CONTROL, 0xf1);
        if game.get_u8(at::PLAYER_IS_INDOORS) != 0 {
            crate::dungeon::Dungeon::new(game.bytes_mut(), self).dungeon_flag_room_data_quadrants();
        }
        overworld::adjust_link_bunny_status(game);
        if game.quest().resets_world_on_death(game.memory()) {
            game.world_state_mut().world = 0;
            if !game.hero_keeps_shape() {
                overworld::force_nonbunny_status(game);
            }
        }
        if game
            .quest()
            .is_final_arena(game.get_u16(at::DUNGEON_ROOM_INDEX))
        {
            game.set_u8(at::PLAYER_IS_INDOORS, 0);
        }
        let room = game.get_u8(at::DUNGEON_ROOM_INDEX);
        crate::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .reset_some_things_after_death(room);
        if game
            .quest()
            .follower_leaves_on_death(game.get_u8(at::FOLLOWER_INDICATOR))
        {
            game.set_u8(at::FOLLOWER_INDICATOR, 0);
        }
        let health = crate::messaging::health_after_death(game);
        game.set_u8(at::DEATH_VAR4, health.min(0xff) as u8);
        game.set_amount(Amount::Health, health);
        let palace = game.get_u8(at::CUR_PALACE_INDEX_X2);
        if palace != 0xff {
            let slot = game.quest().key_slot(palace);
            crate::dungeon::leave_keys(game, slot);
        }
        crate::sprite::Sprite::new(game.bytes_mut(), self).sprite_reset_all();
        if game.get_u16(at::DEATH_VAR2) == 0xffff
            && (self.enhanced_features0 & 0x1000 == 0 || count_as_death)
        {
            game.set_u16(
                at::DEATH_SAVE_COUNTER,
                game.get_u16(at::DEATH_SAVE_COUNTER).wrapping_add(1),
            );
        }
        game.set_u8(at::DEATH_VAR5, game.get_u8(at::DEATH_VAR5).wrapping_add(1));
        let messages: [&[u8]; 0] = [];
        let dictionary: [&[u8]; 0] = [];
        let assets = MessagingAssets {
            dialogue_flags: 0,
            dictionary: &dictionary,
            messages: &messages,
            font_tiles: &[],
            font_widths: &[],
            light_overworld_tilemap: &[],
            dungeon_map_floor_layout: &[],
            dungeon_map_info: &[],
        };
        if game.get_u8(at::SUBSUBMODULE_INDEX) != 1 {
            if game.get_u8(at::PLAYER_IS_INDOORS) != 0 {
                if !game
                    .quest()
                    .follower_restarts_outside(game.get_u8(at::FOLLOWER_INDICATOR))
                    && palace != 0xff
                {
                    game.set_u8(at::DEATH_VAR4, 0);
                } else {
                    game.set_u8(at::QUEUED_MUSIC_CONTROL, 0);
                    game.set_u8(at::PLAYER_IS_INDOORS, 0);
                }
            }
            if game.get_u8(at::PLAYER_IS_INDOORS) == 0 && game.world_state().world != 0 {
                game.set_u16(at::DUNGEON_ROOM_INDEX, game.quest().second_world_room());
            }
            if game.quest().hero_is_armed(game.memory()) {
                if game.get_u8(at::SUBSUBMODULE_INDEX) == 0 {
                    Messaging {
                        game,
                        save_file,
                        assets: &assets,
                        runtime: self,
                    }
                    .save_game_file();
                }
                game.set_u8(at::MAIN_MODULE_INDEX, 5);
                game.set_u8(at::SUBMODULE_INDEX, 0);
                game.set_u8(at::PENDING_MAP_STRIPES, 0);
            } else {
                let slot = u16::from_le_bytes([save_file[0x1ffe], save_file[0x1fff]]);
                let offset = usize::from((slot >> 1).wrapping_sub(1)) * 0x500;
                game.set_u16(at::WORK, offset as u16);
                game.set_u8(at::DEATH_VAR5, 0);
                Messaging {
                    game,
                    save_file,
                    assets: &assets,
                    runtime: self,
                }
                .copy_save_to_memory(offset);
            }
        } else {
            if game.quest().hero_is_armed(game.memory()) {
                Messaging {
                    game,
                    save_file,
                    assets: &assets,
                    runtime: self,
                }
                .save_game_file();
            }
            game.set_u8(at::VISIBLE_LAYERS, 16);
            game.set_u8(at::PLAYER_IS_INDOORS, 0);
            game.set_u8(
                at::HOLD_SCREEN_UPDATES,
                game.get_u8(at::HOLD_SCREEN_UPDATES).wrapping_add(1),
            );
            Q::return_to_title(self, game);
            game.set_u8(at::DEATH_VAR4, 0);
            game.set_u8(at::DEATH_VAR5, 0);
            game.set_u8(at::QUEUED_MUSIC_CONTROL, 0);
            for address in [
                at::FRONT_SCROLL_X,
                at::BACK_SCROLL_X,
                at::TEXT_SCROLL_X,
                at::FRONT_SCROLL_Y,
                at::BACK_SCROLL_Y,
                at::TEXT_SCROLL_Y,
            ] {
                game.set_u16(address, 0);
            }
            for address in [
                at::FRONT_SCROLL_X_SHOWN,
                at::BACK_SCROLL_X_SHOWN,
                at::FRONT_SCROLL_Y_SHOWN,
                at::BACK_SCROLL_Y_SHOWN,
            ] {
                game.set_u16(address, 0);
            }
            game.bytes_mut().clear_save_block();
            game.set_u8(at::FLAG_WHICH_MUSIC_TYPE, 0);
            crate::misc::load_overworld_songs(game, self);
        }
    }

    fn load_actual_gear_palettes(&mut self, game: &mut Game<'_>) {
        LoadGfx {
            memory: game.bytes_mut(),
            canvas: self.scratch_canvas.as_mut(),
            assets: self.assets,
            hooks: &mut NoGfxHooks,
        }
        .load_actual_gear_palettes();
    }

    fn calculate_link_sfx_pan(&mut self, game: &mut Game<'_>) -> u8 {
        crate::misc::link_calculate_sfx_pan(game)
    }
}
impl<Q: QuestScenes> DungeonHooks for NativeGameServices<'_, Q> {
    fn draw_scene_object(
        &mut self,
        game: &mut Game<'_>,
        object: u8,
        tiles: &[u16],
        address: Field,
        position: u16,
    ) {
        Q::draw_scene_object(self, game, object, tiles, address, position);
    }
    fn run_scene_layer_effect(&mut self, game: &mut Game<'_>, effect: u8) {
        Q::run_layer_effect(self, game, effect);
    }
    fn run_scene_room_tag(&mut self, game: &mut Game<'_>, tag: u8, slot: usize) {
        Q::run_room_tag(self, game, tag, slot);
    }
    fn run_scene_submodule(&mut self, game: &mut Game<'_>, submodule: u8) {
        Q::run_dungeon_submodule(self, game, submodule);
    }
    fn dungeon_draw_pushable_block(&mut self, game: &mut Game<'_>, tilemap: u16, object: u16) {
        crate::dungeon::Dungeon::new(game.bytes_mut(), self)
            .draw_objects_pushable_block(tilemap, object);
    }

    fn dungeon_draw_lightable_torch(&mut self, game: &mut Game<'_>, descriptor: u16, object: u16) {
        crate::dungeon::Dungeon::new(game.bytes_mut(), self)
            .draw_objects_lightable_torch(descriptor, object);
    }

    fn dungeon_movable_block(&self, index: usize) -> (u16, u16) {
        self.assets.dungeon_movable_block(index)
    }

    fn dungeon_movable_init_data(&self) -> &[u8] {
        self.assets.bytes(53)
    }

    fn dungeon_torch_init_data(&self) -> &[u8] {
        self.assets.bytes(54)
    }

    fn dungeon_torch_junk_data(&self) -> &[u8] {
        self.assets.bytes(55)
    }

    fn dungeon_torch_data(&self, index: usize) -> u16 {
        self.assets.dungeon_torch_data(index)
    }

    fn dungeon_entrance(
        &self,
        starting_point: bool,
        index: usize,
    ) -> crate::dungeon::DungeonEntrance {
        self.assets.dungeon_entrance(starting_point, index)
    }

    fn dungeon_transition_aux_gfx_sprite(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |gfx| gfx.load_trans_aux_gfx_sprite());
    }
    fn dungeon_transition_aux_gfx(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |gfx| gfx.load_trans_aux_gfx());
    }
    fn dungeon_refresh_upload_tilemap(&mut self, game: &mut Game<'_>) {
        const ADDRS: [usize; 35] = [
            0, 0, 4, 8, 12, 8, 12, 0, 4, 0, 8, 4, 12, 4, 12, 0, 8, 16, 20, 24, 28, 24, 28, 16, 20,
            16, 24, 20, 28, 20, 28, 16, 24, 96, 104,
        ];
        let dst = ADDRS[usize::from(game.get_u8(at::PENDING_PICTURE_TARGET))] << 8;
        for (i, bytes) in game
            .bytes_at(at::TILE_EDITS_LENGTH, 0x800)
            .as_chunks::<2>()
            .0
            .iter()
            .enumerate()
        {
            self.scratch_canvas[dst + i] = u16::from_le_bytes([bytes[0], bytes[1]]);
        }
        game.set_u16(at::TILE_EDITS_LENGTH, 0);
        game.set_u8(at::HOLD_SCREEN_UPDATES, 0);
    }
    fn dungeon_entrance_music(&self, entrance: usize) -> u8 {
        self.assets.bytes(27)[entrance]
    }
    fn dungeon_starting_music(&self, starting_point: usize) -> u8 {
        self.assets.bytes(45)[starting_point]
    }
    fn dungeon_entrance_music_track(&self, entrance: usize) -> u8 {
        self.assets.bytes(27)[entrance]
    }
    fn hud_rebuild(&mut self, game: &mut Game<'_>) {
        Hud {
            game,
            runtime: self,
        }
        .rebuild();
    }
    fn hud_refill_logic(&mut self, game: &mut Game<'_>) {
        Hud {
            game,
            runtime: self,
        }
        .refill_logic();
    }
    fn hud_floor_indicator(&mut self, game: &mut Game<'_>) {
        Hud {
            game,
            runtime: self,
        }
        .floor_indicator();
    }
    fn initialize_tilesets(&mut self, game: &mut Game<'_>) {
        self.with_graphics_upload(game, |g| g.initialize_tilesets());
    }
    fn dungeon_load_palettes(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |g| g.dungeon_load_palettes());
    }
    fn decompress_animated_dungeon_tiles(&mut self, game: &mut Game<'_>, set: u8) {
        self.with_load_gfx(game, |g| g.decompress_animated_dungeon_tiles(set));
    }
    fn load_gear_palettes_bunny(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |g| g.load_gear_palettes_bunny());
    }
    fn hud_remove_super_bomb_indicator(&mut self, game: &mut Game<'_>) {
        Hud {
            game,
            runtime: self,
        }
        .remove_super_bomb_indicator();
    }
    fn link_tuck_into_bed(&mut self, game: &mut Game<'_>) {
        crate::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .link_tuck_into_bed();
    }
    fn enable_force_blank(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |g| g.enable_force_blank());
    }
    fn sprite_repel_dash(&mut self, game: &mut Game<'_>) {
        crate::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .sprite_repel_dash();
    }
    fn ancilla_add_door_debris(&mut self, game: &mut Game<'_>) -> i32 {
        crate::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .add_door_debris()
        .map_or(-1, |k| k as i32)
    }
    fn overworld_bomb_tiles_32x32(&mut self, game: &mut Game<'_>, x: u16, y: u16) {
        let assets = self.assets;
        let services = std::cell::RefCell::new(self);
        overworld::bomb_tiles_32x32(game, assets, x, y, |game, kind, x, y| {
            crate::sprite::Sprite::new(game.bytes_mut(), &mut **services.borrow_mut())
                .sprite_spawn_immediately_smashed_terrain(kind, x, y);
        });
    }
    fn dungeon_calculate_sfx_pan(&self, game: &Game<'_>, x: u16) -> u8 {
        crate::misc::calculate_sfx_pan_arbitrary(game, x as u8)
    }

    fn dungeon_object_data(&self, word_offset: usize) -> &[u16] {
        self.assets.dungeon_object_data(word_offset)
    }

    fn dungeon_tele_message(&self, room: usize) -> u16 {
        self.assets.words(9)[room]
    }
    fn dungeon_pits_hurt_player(&self) -> &[u16] {
        self.assets.words(10)
    }
    fn dungeon_tile_attribute(&self, game: &Game<'_>, tile: usize) -> u8 {
        game.get_u8(at::ATTRIBUTES_FOR_TILE + tile)
    }

    fn dungeon_room_door_info(&self, room: usize) -> &[u16] {
        self.assets.dungeon_room_door_info(room)
    }

    fn dungeon_room_header(&self, room: usize) -> &[u8] {
        self.assets.dungeon_room_header(room)
    }

    fn dungeon_room_chests(&self) -> &[u8] {
        self.assets.dungeon_room_chests()
    }

    fn dungeon_secrets(&self) -> &[u8] {
        self.assets.dungeon_secrets()
    }

    fn default_room_layout(&self, layout: usize) -> &[u8] {
        self.assets.default_room_layout(layout)
    }

    fn dungeon_room_layout(&self, room: usize) -> &[u8] {
        self.assets.dungeon_room_layout(room)
    }

    fn dungeon_restore_star_tile_chr(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |g| g.dungeon_restore_star_tile_chr());
    }
    fn cache_camera_properties(&mut self, game: &mut Game<'_>) {
        crate::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .cache_camera_properties();
    }
    fn prep_trans_aux_gfx(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |g| g.prep_trans_aux_gfx());
    }
    fn iris_spotlight_reset_table(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |g| g.iris_spotlight_reset_table());
    }
    fn dungeon_prep_overlay_transfer_next(
        &mut self,
        game: &mut Game<'_>,
        dst: usize,
        source: u16,
    ) -> usize {
        crate::misc::dungeon_prep_overlay_transfer_next_prep(game, dst, source)
    }
    fn dungeon_prep_overlay_transfer_watergate(
        &mut self,
        game: &mut Game<'_>,
        dst: usize,
        source: u16,
        mode: u16,
        loops: usize,
    ) -> usize {
        crate::misc::dungeon_prep_overlay_transfer_watergate(game, dst, source, mode, loops)
    }
    fn sprite_check_if_screen_is_clear(&self, game: &Game<'_>) -> bool {
        (0..16).all(|i| {
            let x = u16::from(game.get_u8(at::SPRITE_X_LO + i))
                | u16::from(game.get_u8(at::SPRITE_X_HI + i)) << 8;
            let y = u16::from(game.get_u8(at::SPRITE_Y_LO + i))
                | u16::from(game.get_u8(at::SPRITE_Y_HI + i)) << 8;
            game.get_u8(at::SPRITE_STATE + i) == 0
                || game.get_u8(at::SPRITE_FLAGS4 + i) & 0x40 != 0
                || x.wrapping_sub(game.get_u16(at::BACK_SCROLL_X)) >= 256
                || y.wrapping_sub(game.get_u16(at::BACK_SCROLL_Y)) >= 256
        }) && game.controllers().room_clear()
            && !crate::sprite::blocks_other_groups(game, true)
    }
    fn sprite_check_if_room_is_clear(&self, game: &Game<'_>) -> bool {
        (0..16).all(|i| {
            game.get_u8(at::SPRITE_STATE + i) == 0 || game.get_u8(at::SPRITE_FLAGS4 + i) & 0x40 != 0
        }) && game.controllers().room_clear()
            && !crate::sprite::blocks_other_groups(game, false)
    }
    fn load_overworld_songs(&mut self, game: &mut Game<'_>) {
        crate::misc::load_overworld_songs(game, self);
    }
    fn load_dungeon_songs(&mut self, game: &mut Game<'_>) {
        crate::misc::load_dungeon_songs(game, self);
    }
    fn apply_palette_filter_bounce(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |g| g.apply_palette_filter_bounce());
    }
    fn dungeon_handle_translucency_and_palette(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |g| g.dungeon_handle_translucency_and_palette());
    }
    fn hud_restore_torch_background(&mut self, game: &mut Game<'_>) {
        Hud {
            game,
            runtime: self,
        }
        .restore_torch_background();
    }
    fn ancilla_terminate_select_interactives(&mut self, game: &mut Game<'_>, kind: u8) -> u8 {
        crate::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .terminate_select_interactives(kind)
    }
    fn turn_while_dashing_enabled(&self) -> bool {
        self.enhanced_features0 & 4 != 0
    }
    fn overworld_copy_palettes_to_cache(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |g| g.overworld_copy_palettes_to_cache());
    }
    fn orient_lamp_light_cone(&mut self, game: &mut Game<'_>) {
        if game.get_u8(at::HDR_DUNGEON_DARK_WITH_LANTERN) == 0
            || game.get_u8(at::SUBMODULE_INDEX) == 20
        {
            return;
        }
        const T0: [u16; 4] = [0, 256, 0, 256];
        const T1: [u16; 4] = [0, 0, 256, 256];
        const T2: [i16; 4] = [52, -2, 56, 6];
        const T3: [i16; 4] = [64, 64, 82, -176];
        const T4: [i16; 4] = [128, 384, 160, 160];
        let a = usize::from(game.get_u8(at::LINK_DIRECTION_FACING) >> 1);
        let doorway = game.get_u8(at::IS_STANDING_IN_DOORWAY);
        let mut idx = a;
        if doorway != 0 {
            idx = usize::from(doorway & 0xfe);
            if idx != 0 {
                if a < 2 {
                    idx += usize::from(game.get_u8(at::LINK_X_COORD).wrapping_add(8) >= 0x80);
                } else {
                    idx = a;
                }
            } else if a >= 2 {
                idx += usize::from(game.get_u8(at::LINK_Y_COORD) >= 0x80);
            } else {
                idx = a;
            }
        }
        if idx < 2 {
            game.set_u16(
                at::FRONT_SCROLL_X,
                game.get_u16(at::BACK_SCROLL_X)
                    .wrapping_sub(game.get_u16(at::LINK_X_COORD).wrapping_sub(0x77))
                    .wrapping_add(T0[idx]),
            );
            let v = game
                .get_u16(at::BACK_SCROLL_Y)
                .wrapping_sub(game.get_u16(at::LINK_Y_COORD).wrapping_sub(0x58))
                .wrapping_add(T1[idx])
                .wrapping_add_signed(T2[idx])
                .wrapping_add_signed(T3[idx]);
            let v = if (v as i16) < 0 {
                0
            } else {
                v.min(T4[idx] as u16)
            };
            game.set_u16(at::FRONT_SCROLL_Y, v.wrapping_add_signed(-T3[idx]));
        } else {
            game.set_u16(
                at::FRONT_SCROLL_Y,
                game.get_u16(at::BACK_SCROLL_Y)
                    .wrapping_sub(game.get_u16(at::LINK_Y_COORD).wrapping_sub(0x72))
                    .wrapping_add(T1[idx]),
            );
            let v = game
                .get_u16(at::BACK_SCROLL_X)
                .wrapping_sub(game.get_u16(at::LINK_X_COORD).wrapping_sub(0x58))
                .wrapping_add(T0[idx])
                .wrapping_add_signed(T2[idx])
                .wrapping_add_signed(T3[idx]);
            let v = if (v as i16) < 0 {
                0
            } else {
                v.min(T4[idx] as u16)
            };
            game.set_u16(at::FRONT_SCROLL_X, v.wrapping_add_signed(-T3[idx]));
        }
    }
    fn link_handle_moving_animation_full_long_entry(&mut self, game: &mut Game<'_>) {
        crate::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .link_handle_moving_animation_full_long_entry();
    }
    fn mirror_bg1_bg2_offsets(&mut self, game: &mut Game<'_>) {
        crate::dungeon::Dungeon::new(game.bytes_mut(), self).mirror_bg1_bg2_offs();
    }
    fn conditional_mosaic_control(&mut self, game: &mut Game<'_>) {
        overworld::conditional_mosaic_control(game);
    }
    fn dungeon_custom_tile_attributes(&self, theme: usize) -> &[u8] {
        &self.assets.bytes(52)[usize::from(self.assets.words(51)[theme])..]
    }
    fn update_pegs_step1(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |g| g.update_pegs_step_1());
    }
    fn update_pegs_step2(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |g| g.update_pegs_step_2());
    }
    fn recover_peg_gfx_from_mapping(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |g| g.recover_peg_gfx_from_mapping());
    }
    fn dungeon_reset_sprites(&mut self, game: &mut Game<'_>) {
        crate::sprite::Sprite::new(game.bytes_mut(), self).dungeon_reset_sprites();
    }
    fn sprite_reset_all(&mut self, game: &mut Game<'_>) {
        crate::sprite::Sprite::new(game.bytes_mut(), self).sprite_reset_all();
    }
    fn load_new_sprite_gfx_set(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |g| g.load_new_sprite_gfx_set());
    }
    fn palette_assert_translucency_swap(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |g| g.palette_assert_translucency_swap());
    }
    fn room_draw_adjust_torch_lighting_change(
        &mut self,
        game: &mut Game<'_>,
        x: u16,
        source: u16,
        transfer: u16,
    ) {
        crate::misc::room_draw_adjust_torch_lighting_change(game, self, x, source, transfer);
    }
    fn ancilla_add_blast_wall(&mut self, game: &mut Game<'_>) {
        crate::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .add_blast_wall();
    }
    fn ancilla_spawn_falling_prize(&mut self, game: &mut Game<'_>, item: u8) -> i32 {
        crate::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .add_falling_prize(0x29, item, 4)
        .map_or(-1, |k| k as i32)
    }
    fn spotlight_open(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |g| g.spotlight_open());
    }
    fn iris_spotlight_configure_table(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |g| g.iris_spotlight_configure_table());
    }
    fn overworld_reset_mosaic_always_increase(&mut self, game: &mut Game<'_>) {
        overworld::reset_mosaic_always_increase(game);
    }
    fn palette_revert_translucency_swap(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |g| g.palette_revert_translucency_swap());
    }
    fn recover_position_after_drowning(&mut self, game: &mut Game<'_>) {
        let services = std::cell::RefCell::new(self);
        overworld::recover_position_after_drowning(
            game,
            |game| {
                crate::dungeon::Dungeon::new(game.bytes_mut(), &mut **services.borrow_mut())
                    .dungeon_play_blip_and_cache_quadrant_visits();
            },
            |game| {
                crate::player::Player {
                    game,
                    runtime: &mut **services.borrow_mut(),
                    applied_movement_to_camera: false,
                }
                .link_reset_state_after_damaging_pit();
            },
            |game| Q::prepare_follower(&mut **services.borrow_mut(), game),
        );
    }
    fn is_playing_music_track_here(&self, track: u8) -> bool {
        self.soundtrack
            .is_playing(track, self.music_unk1, self.music_area, self.music_entrance)
    }
    fn adjust_water_raster_window(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |g| g.adjust_water_raster_window());
    }
    fn adjust_water_raster_window_x(&mut self, game: &mut Game<'_>, upper: u16) {
        self.with_load_gfx(game, |g| g.adjust_water_raster_window_x(upper));
    }
    fn save_dungeon_keys(&mut self, game: &mut Game<'_>) {
        crate::dungeon::Dungeon::new(game.bytes_mut(), self).save_dungeon_keys();
    }
    fn graphics_load_chr_half_slot(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |g| g.graphics_load_chr_half_slot());
    }
    fn dungeon_room_overlay(&self, index: usize) -> &[u8] {
        &self.assets.bytes(48)[usize::from(self.assets.words(49)[index])..]
    }
    fn sprite_load_graphics_properties_light_world_only(&mut self, game: &mut Game<'_>) {
        overworld::sprite_load_graphics_properties_light_world_only(game, self.assets);
    }
    fn cel_allocate_from_region_b(&mut self, game: &mut Game<'_>, bytes: u8) -> (u16, u16) {
        crate::sprite::Sprite::new(game.bytes_mut(), self).cel_allocate_from_region_b(bytes);
        (
            game.get_u16(at::CEL_CUR_PTR),
            game.get_u16(at::CEL_EXT_CUR_PTR),
        )
    }
    fn handle_indoor_camera_and_doors(&mut self, game: &mut Game<'_>) {
        crate::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .handle_indoor_camera_and_doors();
    }
    fn ancilla_sfx2_near(&mut self, game: &mut Game<'_>, sound: u8) {
        crate::misc::ancilla_sfx2_near(game, sound);
    }
    fn link_move_position(&mut self, game: &mut Game<'_>) {
        crate::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .link_move_position();
    }
    fn link_handle_moving_animation_start_with_dash(&mut self, game: &mut Game<'_>) {
        crate::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .link_handle_moving_animation_start_with_dash();
    }
    fn follower_initialize(&mut self, game: &mut Game<'_>) {
        Q::prepare_follower(self, game);
    }
    fn flood_dam_prep_flood_raster(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |g| g.flood_dam_prep_flood_raster());
    }
    fn graphics_incremental_canvas_upload(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |g| g.graphics_incremental_canvas_upload());
    }
    fn misc_bug_fixes_enabled(&self) -> bool {
        self.enhanced_features0 & 0x1000 != 0
    }
    fn sprite_spawn_dynamically(&mut self, game: &mut Game<'_>, parent: u8, kind: u8) -> i32 {
        let mut info = crate::sprite::SpriteSpawnInfo::default();
        crate::sprite::Sprite::new(game.bytes_mut(), self).sprite_spawn_dynamically(
            usize::from(parent),
            kind,
            &mut info,
        )
    }
    fn load_follower_graphics(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |g| g.load_follower_graphics());
    }
    fn palette_filter_restore_bg_subtractive_strict(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |g| g.palette_filter_restore_bg_subtractive_strict());
    }
    fn main_show_text_message(&mut self, game: &mut Game<'_>) {
        crate::misc::main_show_text_message(game);
    }
    fn get_random_number(&mut self, game: &mut Game<'_>) -> u8 {
        crate::misc::get_random_number(game)
    }
    fn break_pots_with_sword_enabled(&self) -> bool {
        self.enhanced_features0 & 32 != 0
    }
    fn sprite_spawn_immediately_smashed_terrain(
        &mut self,
        game: &mut Game<'_>,
        kind: u8,
        x: u16,
        y: u16,
    ) {
        crate::sprite::Sprite::new(game.bytes_mut(), self)
            .sprite_spawn_immediately_smashed_terrain(kind, x, y);
    }
    fn ancilla_add_bush_poof(&mut self, game: &mut Game<'_>, x: u16, y: u16) {
        crate::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .add_bush_poof(x, y);
    }
    fn link_handle_velocity(&mut self, game: &mut Game<'_>) {
        crate::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .link_handle_velocity();
    }
    fn apply_links_movement_to_camera(&mut self, game: &mut Game<'_>) {
        crate::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .apply_links_movement_to_camera();
    }
    fn link_check_for_edge_screen_transition(&mut self, game: &mut Game<'_>) -> bool {
        crate::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .link_check_for_edge_screen_transition()
    }
    fn handle_dungeon_landing_from_pit(&mut self, game: &mut Game<'_>) {
        crate::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .handle_dungeon_landing_from_pit();
    }

    fn sprite_main(&mut self, game: &mut Game<'_>) {
        UnifiedGameplayServices::run_sprite_main(self, game);
    }

    fn link_cel_main(&mut self, game: &mut Game<'_>) {
        UnifiedGameplayServices::run_link_cel_main(self, game);
    }

    fn did_press_button_for_map(&self, game: &Game<'_>) -> bool {
        if game.get_u8(at::HUD_CUR_ITEM_X) != 0 {
            game.get_u8(at::BUTTONS_PRESSED) & 0x20 != 0
        } else {
            game.get_u8(at::BUTTONS_PRESSED_2) & 0x40 != 0
        }
    }

    fn display_select_menu(&mut self, game: &mut Game<'_>) {
        crate::messaging::display_select_menu_core(game);
    }

    fn hud_handle_item_switch_inputs(&mut self, game: &mut Game<'_>) {
        Hud {
            game,
            runtime: self,
        }
        .handle_item_switch_inputs();
    }

    fn link_main(&mut self, game: &mut Game<'_>) {
        crate::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .link_main();
    }
}

impl<Q: QuestScenes> PlayerCelHooks for NativeGameServices<'_, Q> {
    fn enhanced_features0(&self) -> u32 {
        self.enhanced_features0
    }

    fn swimming_animation(&self, index: usize) -> u8 {
        // kSwimmingTab1 from c/src/player_oam.c. Keep the production service
        // explicit so it cannot silently inherit a placeholder hook.
        [2, 0, 1, 0][index]
    }
}

impl<Q: QuestScenes> MiscHooks for NativeGameServices<'_, Q> {
    fn begin_receipt_scene(&mut self, game: &mut Game<'_>, slot: usize, item: u8) -> bool {
        Q::begin_receipt_scene(self, game, slot, item)
    }
    fn call(&mut self, game: &mut Game<'_>, call: MiscCall) {
        match call {
            #[cfg(test)]
            MiscCall::MsCutscene(..) => unreachable!("used by the frozen reference only"),
            MiscCall::HudSearchEquipped => Hud {
                game,
                runtime: self,
            }
            .search_for_equipped_item(),
            MiscCall::HudRebuild => Hud {
                game,
                runtime: self,
            }
            .rebuild(),
            MiscCall::HudUpdateEquipped => Hud {
                game,
                runtime: self,
            }
            .update_equipped_item(),
            MiscCall::ModulePreDungeon => {
                crate::dungeon::Dungeon::new(game.bytes_mut(), self).module_pre_dungeon();
            }
            MiscCall::LoadOwMusicIfNeeded => {
                crate::dungeon::Dungeon::new(game.bytes_mut(), self).load_ow_music_if_needed();
            }
            MiscCall::InitializeMirrorRaster => {
                let mut setup = None;
                overworld::initialize_mirror_raster(game, |value| setup = Some(value));
                self.pending_mirror_line_effect = setup;
            }
            MiscCall::PaletteWhiteFilter => {
                self.with_load_gfx(game, |gfx| gfx.palette_filter_initialize_white_filter());
            }
            MiscCall::OverworldLoadGfx => overworld::load_gfx_and_screen_size(game, self.assets),
            MiscCall::LinkResetProperties => {
                crate::player::Player {
                    game,
                    runtime: self,
                    applied_movement_to_camera: false,
                }
                .link_reset_properties_a();
            }
            MiscCall::MirrorBuildWaving => {
                let services = std::cell::RefCell::new(self);
                overworld::mirror_warp_build_waving_raster_table(game, |game| {
                    services.borrow_mut().with_load_gfx(game, |gfx| {
                        gfx.mirror_warp_run_animation_submodules();
                    });
                });
            }
            MiscCall::MirrorBuildDewaving => {
                let services = std::cell::RefCell::new(self);
                overworld::mirror_warp_build_dewaving_raster_table(
                    game,
                    |game| {
                        services.borrow_mut().with_load_gfx(game, |gfx| {
                            gfx.mirror_warp_run_animation_submodules();
                        });
                    },
                    overworld::set_fixed_color_and_scroll,
                );
            }
            MiscCall::ReloadSheets => {
                self.with_load_gfx(game, |gfx| gfx.reload_previously_loaded_sheets());
            }
            MiscCall::HudRebuildIndoor => Hud {
                game,
                runtime: self,
            }
            .rebuild_indoor(),
            MiscCall::ResetAncillaCutscene => {
                let services = std::cell::RefCell::new(self);
                overworld::reset_ancilla_and_cutscene(game, |game, selected| {
                    crate::ancilla::Ancilla {
                        game,
                        runtime: &mut **services.borrow_mut(),
                    }
                    .terminate_select_interactives(selected);
                });
            }
            MiscCall::OverworldSetSongList => overworld::set_song_list(game, self.assets),
            MiscCall::SpriteMain => UnifiedGameplayServices::run_sprite_main(self, game),
            MiscCall::LinkCelMain => UnifiedGameplayServices::run_link_cel_main(self, game),
            MiscCall::DungeonResetTorchAndPlayer => {
                crate::dungeon::Dungeon::new(game.bytes_mut(), self)
                    .dungeon_reset_torch_background_and_player_inner();
            }
            MiscCall::HudRefillLogic => Hud {
                game,
                runtime: self,
            }
            .refill_logic(),
            MiscCall::LinkAnimateVictorySpin => {
                crate::player::Player {
                    game,
                    runtime: self,
                    applied_movement_to_camera: false,
                }
                .link_animate_victory_spin();
            }
            MiscCall::LinkMain => DungeonHooks::link_main(self, game),
            MiscCall::DungeonPrepExitSpotlight => self.prep_exit_with_spotlight(game),
            MiscCall::SpotlightConfigure => {
                let services = std::cell::RefCell::new(self);
                overworld::spotlight_configure_table_and_control(
                    game,
                    |game| services.borrow_mut().configure_spotlight_table(game),
                    |game| services.borrow_mut().open_spotlight_next(game),
                );
            }
            MiscCall::PaletteRevertSwap => {
                self.with_load_gfx(game, |gfx| gfx.palette_revert_translucency_swap());
            }
            MiscCall::OpenSpotlightNext2 => {
                let services = std::cell::RefCell::new(self);
                let assets = services.borrow().assets;
                overworld::open_spotlight_next2(
                    game,
                    |game| {
                        let mut services = services.borrow_mut();
                        LoadGfx {
                            memory: game.bytes_mut(),
                            canvas: services.scratch_canvas.as_mut(),
                            assets,
                            hooks: &mut NoGfxHooks,
                        }
                        .enable_force_blank();
                    },
                    |game| {
                        crate::dungeon::Dungeon::new(
                            game.bytes_mut(),
                            &mut **services.borrow_mut(),
                        )
                        .dungeon_reset_torch_background_and_player_inner();
                    },
                );
            }
            MiscCall::EnableForceBlank => self.with_load_gfx(game, |gfx| gfx.enable_force_blank()),
            MiscCall::EraseTileMaps => {
                self.with_graphics_upload(game, |gfx| gfx.erase_tile_maps_normal());
            }
            MiscCall::LoadDefaultGraphics => {
                self.with_graphics_upload(game, |gfx| gfx.load_default_graphics());
            }
            MiscCall::SpriteLoadGraphicsProperties => {
                overworld::sprite_load_graphics_properties(game, self.assets);
            }
            MiscCall::DecompressSword => {
                self.with_load_gfx(game, |gfx| gfx.decompress_sword_graphics());
            }
            MiscCall::DecompressShield => {
                self.with_load_gfx(game, |gfx| gfx.decompress_shield_graphics());
            }
            MiscCall::LinkInitialize => {
                crate::player::Player {
                    game,
                    runtime: self,
                    applied_movement_to_camera: false,
                }
                .link_initialize();
            }
            MiscCall::LoadFollowerGraphics => {
                self.with_load_gfx(game, |gfx| gfx.load_follower_graphics());
            }
            MiscCall::DungeonLoadPalettes => {
                self.with_load_gfx(game, |gfx| gfx.dungeon_load_palettes());
            }
            MiscCall::PaletteUpdateGloves => {
                self.with_load_gfx(game, |gfx| gfx.palette_update_gloves_color());
            }
            MiscCall::RefreshIcon => Hud {
                game,
                runtime: self,
            }
            .refresh_icon(),
            MiscCall::PaletteLoadShield => {
                self.with_load_gfx(game, |gfx| gfx.palette_load_shield());
            }
            MiscCall::PaletteLoadSword => {
                self.with_load_gfx(game, |gfx| gfx.palette_load_sword());
            }
            MiscCall::DecodeAnimatedTile(tile) => {
                self.with_load_gfx(game, |gfx| gfx.decode_animated_sprite_tile_variable(tile));
            }
            MiscCall::SaveDungeonKeys => {
                crate::dungeon::Dungeon::new(game.bytes_mut(), self).save_dungeon_keys();
            }
            MiscCall::FlagRoomQuadrants => {
                crate::dungeon::Dungeon::new(game.bytes_mut(), self)
                    .dungeon_flag_room_data_quadrants();
            }
            MiscCall::SpriteResetAll => {
                crate::sprite::Sprite::new(game.bytes_mut(), self).sprite_reset_all();
            }
            MiscCall::ResetAfterDeath(speed) => {
                crate::player::Player {
                    game,
                    runtime: self,
                    applied_movement_to_camera: false,
                }
                .reset_some_things_after_death(speed);
            }
            MiscCall::TerminateInteractives(selected) => {
                crate::ancilla::Ancilla {
                    game,
                    runtime: self,
                }
                .terminate_select_interactives(selected);
            }
            MiscCall::AddVictorySpin => {
                let _ = crate::ancilla::Ancilla {
                    game,
                    runtime: self,
                }
                .add_victory_spin();
            }
            MiscCall::CapePoof(kind, limit) => {
                let _ = crate::ancilla::Ancilla {
                    game,
                    runtime: self,
                }
                .add_cape_poof(kind, limit);
            }
            MiscCall::LineEffect(effect) => self
                .pending_host_actions
                .push(NativeHostAction::LineEffect(effect)),
            MiscCall::RenderText => self.pending_host_actions.push(NativeHostAction::RenderText),
            MiscCall::DeathFunc15(count_as_death) => self
                .pending_host_actions
                .push(NativeHostAction::DeathFunc15(count_as_death)),
        }
    }
    fn route_main_module(&mut self, _game: &mut Game<'_>, _module: u8) {
        self.pending_host_actions
            .push(NativeHostAction::RouteMainModule);
    }
    fn load_song_bank(&mut self, _game: &mut Game<'_>, bank: u8) {
        self.pending_host_actions
            .push(NativeHostAction::LoadSongBank(bank));
    }
    fn predefined_tile_word(&self, word_index: usize) -> u16 {
        self.assets.words(69)[word_index]
    }
    fn refill_magic(&mut self, game: &mut Game<'_>) -> bool {
        Hud {
            game,
            runtime: self,
        }
        .refill_magic_power()
    }
    fn refill_health(&mut self, game: &mut Game<'_>) -> bool {
        Hud {
            game,
            runtime: self,
        }
        .refill_health()
    }
    fn add_ancilla(&mut self, game: &mut Game<'_>, kind: u8, limit: u8) -> i32 {
        (crate::ancilla::Ancilla {
            game,
            runtime: self,
        })
        .add_ancilla(kind, limit)
        .map_or(-1, |slot| slot as i32)
    }
    fn set_ancilla_xy(&mut self, game: &mut Game<'_>, ancilla: usize, x: u16, y: u16) {
        let mut context = crate::ancilla::Ancilla {
            game,
            runtime: self,
        };
        context.set_x(ancilla, x);
        context.set_y(ancilla, y);
    }
    fn sprite_x(&self, game: &Game<'_>, sprite: usize) -> u16 {
        u16::from(game.get_u8(at::SPRITE_X_LO + sprite))
            | u16::from(game.get_u8(at::SPRITE_X_HI + sprite)) << 8
    }
    fn dungeon_item_tile_action(&mut self, game: &mut Game<'_>, x: u16, y: u16) -> u8 {
        crate::dungeon::Dungeon::new(game.bytes_mut(), self).handle_item_tile_action_dungeon(x, y)
    }
    fn overworld_item_tile_action(&mut self, game: &mut Game<'_>, x: u16, y: u16) -> u8 {
        let assets = self.assets;
        let services = std::cell::RefCell::new(self);
        overworld::tool_and_tile_interaction(
            game,
            assets,
            x,
            y,
            |game, kind, sx, sy| {
                crate::sprite::Sprite::new(game.bytes_mut(), &mut **services.borrow_mut())
                    .sprite_spawn_immediately_smashed_terrain(kind as u8, sx, sy);
            },
            |game, sx, sy| {
                let _ = crate::ancilla::Ancilla {
                    game,
                    runtime: &mut **services.borrow_mut(),
                }
                .add_bush_poof(sx, sy);
            },
        ) as u8
    }
}

impl<Q: QuestScenes> HudRuntime for NativeGameServices<'_, Q> {
    fn render(&mut self, operation: HudRenderOp, game: &mut Game<'_>) {
        match operation {
            HudRenderOp::SwitchLetterTiles(button) => {
                game.set_u8(at::LINK_TRANSFER_GRAPHICS_INDEX, button);
            }
        }
    }

    fn display_select_menu(&mut self, game: &mut Game<'_>) {
        Hud {
            game,
            runtime: self,
        }
        .run_module();
    }
}

impl<Q: QuestScenes> SpotlightServices for NativeGameServices<'_, Q> {
    fn prep_exit_with_spotlight(&mut self, game: &mut Game<'_>) {
        let services = std::cell::RefCell::new(self);
        let assets = services.borrow().assets;
        overworld::dungeon_prep_exit_with_spotlight(
            game,
            |entrance| assets.dungeon_entrance(false, usize::from(entrance)).music,
            |game| {
                Hud {
                    game,
                    runtime: &mut **services.borrow_mut(),
                }
                .floor_indicator()
            },
            |game| {
                services
                    .borrow_mut()
                    .with_load_gfx(game, |gfx| gfx.iris_spotlight_close())
            },
        );
    }
    fn configure_spotlight_table(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |gfx| gfx.iris_spotlight_configure_table());
    }
    fn open_spotlight_next(&mut self, game: &mut Game<'_>) {
        let services = std::cell::RefCell::new(self);
        let assets = services.borrow().assets;
        overworld::open_spotlight_next(
            game,
            |game| {
                let mut services = services.borrow_mut();
                LoadGfx {
                    memory: game.bytes_mut(),
                    canvas: services.scratch_canvas.as_mut(),
                    assets,
                    hooks: &mut NoGfxHooks,
                }
                .enable_force_blank();
            },
            |game| {
                let mut services = services.borrow_mut();
                crate::player::Player {
                    game,
                    runtime: &mut **services,
                    applied_movement_to_camera: false,
                }
                .link_item_reset_from_overworld_things();
            },
        );
    }
    fn spotlight_open(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |gfx| gfx.spotlight_open());
    }
    fn link_handle_velocity(&mut self, game: &mut Game<'_>) {
        crate::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .link_handle_velocity();
    }
    fn link_handle_moving_animation_full_long_entry(&mut self, game: &mut Game<'_>) {
        crate::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .link_handle_moving_animation_full_long_entry();
    }
}

impl<Q: QuestScenes> OverworldServices for NativeGameServices<'_, Q> {
    fn overworld_call(&mut self, game: &mut Game<'_>, call: OverworldCall) {
        match call {
            OverworldCall::LoadTransitionAuxGfx => LoadGfx {
                memory: game.bytes_mut(),
                canvas: self.scratch_canvas.as_mut(),
                assets: self.assets,
                hooks: &mut NoGfxHooks,
            }
            .load_trans_aux_gfx(),
            OverworldCall::PrepareTransitionAuxGfx => LoadGfx {
                memory: game.bytes_mut(),
                canvas: self.scratch_canvas.as_mut(),
                assets: self.assets,
                hooks: &mut NoGfxHooks,
            }
            .prep_trans_aux_gfx(),
            OverworldCall::LoadEventOverlay => overworld::overworld_load_event_overlay(game),
            OverworldCall::TriggerMapLoadStripe(axis, count) => {
                overworld::trigger_and_finish_map_load_stripe(game, self.assets, axis, count);
            }
            OverworldCall::LoadNewSpriteGfxSet => LoadGfx {
                memory: game.bytes_mut(),
                canvas: self.scratch_canvas.as_mut(),
                assets: self.assets,
                hooks: &mut NoGfxHooks,
            }
            .load_new_sprite_gfx_set(),
            OverworldCall::ReloadOverworldSprites => {
                crate::sprite::Sprite::new(game.bytes_mut(), self).sprite_reload_all_overworld();
            }
            OverworldCall::ReloadOverworldSpritesJustLoad => {
                crate::sprite::Sprite::new(game.bytes_mut(), self)
                    .sprite_overworld_reload_all_just_load();
            }
            OverworldCall::HandleMovingAnimation => {
                crate::player::Player {
                    game,
                    runtime: self,
                    applied_movement_to_camera: false,
                }
                .link_handle_moving_animation_full_long_entry();
            }
            OverworldCall::IncrementalCanvasUpload => LoadGfx {
                memory: game.bytes_mut(),
                canvas: self.scratch_canvas.as_mut(),
                assets: self.assets,
                hooks: &mut NoGfxHooks,
            }
            .graphics_incremental_canvas_upload(),
            OverworldCall::InitializeSpriteSlots => {
                crate::sprite::Sprite::new(game.bytes_mut(), self).sprite_initialize_slots();
            }
            OverworldCall::DisableFollower => Q::remove_follower(game),
            OverworldCall::ResetTransitionPropsAndInterface => {
                crate::dungeon::Dungeon::new(game.bytes_mut(), self)
                    .reset_transition_props_and_advance_reset_interface();
            }
            OverworldCall::ApplyPaletteFilterBounce => LoadGfx {
                memory: game.bytes_mut(),
                canvas: self.scratch_canvas.as_mut(),
                assets: self.assets,
                hooks: &mut NoGfxHooks,
            }
            .apply_palette_filter_bounce(),
            OverworldCall::DecodeAnimatedSpriteTile(tile) => LoadGfx {
                memory: game.bytes_mut(),
                canvas: self.scratch_canvas.as_mut(),
                assets: self.assets,
                hooks: &mut NoGfxHooks,
            }
            .decode_animated_sprite_tile_variable(tile),
            OverworldCall::LoadPalettes(background, sprites) => LoadGfx {
                memory: game.bytes_mut(),
                canvas: self.scratch_canvas.as_mut(),
                assets: self.assets,
                hooks: &mut NoGfxHooks,
            }
            .overworld_load_palettes(background, sprites),
            OverworldCall::ApplySpecialOverworldPalette => LoadGfx {
                memory: game.bytes_mut(),
                canvas: self.scratch_canvas.as_mut(),
                assets: self.assets,
                hooks: &mut NoGfxHooks,
            }
            .palette_special_ow(),
            OverworldCall::ResetSwimmingState => {
                crate::player::Player {
                    game,
                    runtime: self,
                    applied_movement_to_camera: false,
                }
                .link_reset_swimming_state();
            }
            OverworldCall::DrawQuadrantsAndOverlays => {
                overworld::draw_quadrants_and_overlays(
                    game,
                    self.assets,
                    overworld::overworld_load_event_overlay,
                );
            }
            OverworldCall::InitializeWhiteFilter => LoadGfx {
                memory: game.bytes_mut(),
                canvas: self.scratch_canvas.as_mut(),
                assets: self.assets,
                hooks: &mut NoGfxHooks,
            }
            .palette_filter_initialize_white_filter(),
            OverworldCall::RunAnimationSubmodules => self.with_load_gfx(game, |gfx| {
                gfx.mirror_warp_run_animation_submodules();
            }),
            OverworldCall::ResetRasterAndIris => LoadGfx {
                memory: game.bytes_mut(),
                canvas: self.scratch_canvas.as_mut(),
                assets: self.assets,
                hooks: &mut NoGfxHooks,
            }
            .iris_spotlight_reset_table(),
            OverworldCall::ReloadPreviouslyLoadedSheets => LoadGfx {
                memory: game.bytes_mut(),
                canvas: self.scratch_canvas.as_mut(),
                assets: self.assets,
                hooks: &mut NoGfxHooks,
            }
            .reload_previously_loaded_sheets(),
            OverworldCall::CacheQuadrantVisits => {
                crate::dungeon::Dungeon::new(game.bytes_mut(), self)
                    .dungeon_play_blip_and_cache_quadrant_visits();
            }
            OverworldCall::ResetLinkState => {
                crate::player::Player {
                    game,
                    runtime: self,
                    applied_movement_to_camera: false,
                }
                .link_reset_state_after_damaging_pit();
            }
            OverworldCall::InitializeFollower => Q::prepare_follower(self, game),
            OverworldCall::PaletteFilterBlindingWhite => {
                self.with_load_gfx(game, |gfx| gfx.palette_filter_blinding_white());
            }
            OverworldCall::PaletteFilterWhirlpoolBlue => LoadGfx {
                memory: game.bytes_mut(),
                canvas: self.scratch_canvas.as_mut(),
                assets: self.assets,
                hooks: &mut NoGfxHooks,
            }
            .palette_filter_whirlpool_blue(),
            OverworldCall::PaletteFilterIsolateWhirlpoolBlue => LoadGfx {
                memory: game.bytes_mut(),
                canvas: self.scratch_canvas.as_mut(),
                assets: self.assets,
                hooks: &mut NoGfxHooks,
            }
            .palette_filter_isolate_whirlpool_blue(),
            OverworldCall::FindPartnerWhirlpoolExit => {
                let assets = self.assets;
                let services = std::cell::RefCell::new(self);
                overworld::find_partner_whirlpool_exit(game, assets, |game, index| {
                    overworld::load_bird_travel_position(
                        game,
                        assets,
                        index,
                        |game| overworld::load_gfx_and_screen_size(game, assets),
                        |game| {
                            crate::sprite::Sprite::new(
                                game.bytes_mut(),
                                &mut **services.borrow_mut(),
                            )
                            .sprite_reset_all()
                        },
                        |game| {
                            PreOverworldHooks::reload_overworld_sprites(
                                &mut **services.borrow_mut(),
                                game,
                            )
                        },
                        |game| {
                            TransitionHooks::reset_torch_background_and_player(
                                &mut **services.borrow_mut(),
                                game,
                            )
                        },
                    );
                });
            }
            OverworldCall::LoadOverlayAndMap => {
                let module = game.get_u16(at::MAIN_MODULE_INDEX);
                let map_state = game.get_u16(at::OVERWORLD_MAP_STATE);
                overworld::load_and_build_screen(game, self.assets, |game| {
                    overworld::draw_quadrants_and_overlays(
                        game,
                        self.assets,
                        overworld::overworld_load_event_overlay,
                    );
                });
                game.set_u16(at::OVERWORLD_MAP_STATE, map_state.wrapping_add(1));
                game.set_u16(at::MAIN_MODULE_INDEX, module);
            }
            OverworldCall::WhirlpoolReloadPalettes => {
                let screen = usize::from(game.get_u8(at::OVERWORLD_SCREEN_INDEX));
                let background =
                    overworld::OverworldAssets::background_palettes(self.assets)[screen];
                let sprites = game.get_u8(at::OVERWORLD_SPRITE_PALETTES + screen);
                self.with_load_gfx(game, |gfx| {
                    gfx.palette_load_sprite_main();
                    gfx.palette_load_sprite_environment();
                    gfx.palette_load_sp0l();
                    gfx.palette_load_hud();
                    gfx.palette_load_owbg_main();
                    gfx.overworld_load_palettes(background, sprites);
                    gfx.palette_set_ow_bg_color();
                });
                overworld::overworld_set_fixed_col_and_scroll(game);
            }
            OverworldCall::WhirlpoolRestoreRedGreen => {
                self.with_load_gfx(game, |gfx| gfx.palette_filter_whirlpool_restore_red_green());
            }
            OverworldCall::WhirlpoolRestoreBlue => {
                self.with_load_gfx(game, |gfx| gfx.palette_filter_whirlpool_restore_blue());
            }
        }
    }
    fn is_playing_music_track(&mut self, track: u8) -> bool {
        self.soundtrack
            .is_playing(track, self.music_unk1, self.music_area, self.music_entrance)
    }
    fn setup_mirror_line_effect(&mut self, effect: LineEffect) {
        self.pending_mirror_line_effect = Some(effect);
    }
}

impl<Q: QuestScenes> PreOverworldHooks for NativeGameServices<'_, Q> {
    fn load_from_dungeon(&mut self, game: &mut Game<'_>) {
        overworld::load_overworld_from_dungeon(game, self.assets, |game| {
            overworld::load_gfx_and_screen_size(game, self.assets);
        });
    }
    fn load_from_special_overworld(&mut self, game: &mut Game<'_>) {
        let services = std::cell::RefCell::new(self);
        let assets = services.borrow().assets;
        overworld::load_overworld_from_special_overworld(
            game,
            assets,
            |game, background, sprites| {
                PreOverworldHooks::load_palettes(
                    &mut **services.borrow_mut(),
                    game,
                    background,
                    sprites,
                );
            },
            |game| {
                let mut services = services.borrow_mut();
                LoadGfx {
                    memory: game.bytes_mut(),
                    canvas: services.scratch_canvas.as_mut(),
                    assets,
                    hooks: &mut NoGfxHooks,
                }
                .palette_special_ow();
            },
            |game| {
                crate::player::Player {
                    game,
                    runtime: &mut **services.borrow_mut(),
                    applied_movement_to_camera: false,
                }
                .link_reset_swimming_state();
            },
            |game| overworld::load_gfx_and_screen_size(game, assets),
        );
    }
    fn hud_refill_logic(&mut self, game: &mut Game<'_>) {
        Hud {
            game,
            runtime: self,
        }
        .refill_logic();
    }
    fn decompress_animated_tiles(&mut self, game: &mut Game<'_>, set: u8) {
        LoadGfx {
            memory: game.bytes_mut(),
            canvas: self.scratch_canvas.as_mut(),
            assets: self.assets,
            hooks: &mut NoGfxHooks,
        }
        .decompress_animated_overworld_tiles(set);
    }
    fn initialize_tilesets(&mut self, game: &mut Game<'_>) {
        LoadGfx {
            memory: game.bytes_mut(),
            canvas: self.scratch_canvas.as_mut(),
            assets: self.assets,
            hooks: &mut NoGfxHooks,
        }
        .initialize_tilesets();
    }
    fn load_screen_palette_set(&mut self, game: &mut Game<'_>) {
        LoadGfx {
            memory: game.bytes_mut(),
            canvas: self.scratch_canvas.as_mut(),
            assets: self.assets,
            hooks: &mut NoGfxHooks,
        }
        .overworld_load_screens_palette_set();
    }
    fn load_palettes(&mut self, game: &mut Game<'_>, background: u8, sprites: u8) {
        LoadGfx {
            memory: game.bytes_mut(),
            canvas: self.scratch_canvas.as_mut(),
            assets: self.assets,
            hooks: &mut NoGfxHooks,
        }
        .overworld_load_palettes(background, sprites);
    }
    fn set_overworld_background_color(&mut self, game: &mut Game<'_>) {
        LoadGfx {
            memory: game.bytes_mut(),
            canvas: self.scratch_canvas.as_mut(),
            assets: self.assets,
            hooks: &mut NoGfxHooks,
        }
        .palette_set_ow_bg_color();
    }
    fn load_palettes_inner(&mut self, game: &mut Game<'_>) {
        LoadGfx {
            memory: game.bytes_mut(),
            canvas: self.scratch_canvas.as_mut(),
            assets: self.assets,
            hooks: &mut NoGfxHooks,
        }
        .overworld_load_palettes_inner();
    }
    fn copy_special_palettes_to_cache(&mut self, game: &mut Game<'_>) {
        LoadGfx {
            memory: game.bytes_mut(),
            canvas: self.scratch_canvas.as_mut(),
            assets: self.assets,
            hooks: &mut NoGfxHooks,
        }
        .special_overworld_copy_palettes_to_cache();
    }
    fn initialize_follower(&mut self, game: &mut Game<'_>) {
        Q::prepare_follower(self, game);
    }
    fn decode_animated_sprite_tile(&mut self, game: &mut Game<'_>, tile: u8) {
        LoadGfx {
            memory: game.bytes_mut(),
            canvas: self.scratch_canvas.as_mut(),
            assets: self.assets,
            hooks: &mut NoGfxHooks,
        }
        .decode_animated_sprite_tile_variable(tile);
    }
    fn reload_overworld_sprites(&mut self, game: &mut Game<'_>) {
        crate::sprite::Sprite::new(game.bytes_mut(), self).sprite_reload_all_overworld();
    }
    fn initialize_mirror_portal(&mut self, game: &mut Game<'_>) {
        crate::sprite::Sprite::new(game.bytes_mut(), self).sprite_initialize_mirror_portal();
    }
    fn reset_torch_background_and_player(&mut self, game: &mut Game<'_>) {
        crate::dungeon::Dungeon::new(game.bytes_mut(), self)
            .dungeon_reset_torch_background_and_player_inner();
    }
    fn load_bunny_palettes(&mut self, game: &mut Game<'_>) {
        LoadGfx {
            memory: game.bytes_mut(),
            canvas: self.scratch_canvas.as_mut(),
            assets: self.assets,
            hooks: &mut NoGfxHooks,
        }
        .load_gear_palettes_bunny();
    }
    fn load_overworld_music_if_needed(&mut self, game: &mut Game<'_>) {
        crate::dungeon::Dungeon::new(game.bytes_mut(), self).load_ow_music_if_needed();
    }
}

impl<Q: QuestScenes> PlayerControlHooks for NativeGameServices<'_, Q> {
    fn did_press_map(&mut self, game: &mut Game<'_>) -> bool {
        DungeonHooks::did_press_button_for_map(self, game)
    }
    fn display_select_menu(&mut self, game: &mut Game<'_>) {
        HudRuntime::display_select_menu(self, game);
    }
    fn handle_item_switch_inputs(&mut self, game: &mut Game<'_>) {
        Hud {
            game,
            runtime: self,
        }
        .handle_item_switch_inputs();
    }
    fn animate_entrance(&mut self, game: &mut Game<'_>) {
        Q::animate_entrance(self, game);
    }
    fn link_main(&mut self, game: &mut Game<'_>) {
        DungeonHooks::link_main(self, game);
    }
    fn super_bomb_indicator(&mut self, game: &mut Game<'_>) {
        Hud {
            game,
            runtime: self,
        }
        .super_bomb_indicator();
    }
    fn load_chr_half_slot(&mut self, game: &mut Game<'_>) {
        LoadGfx {
            memory: game.bytes_mut(),
            canvas: self.scratch_canvas.as_mut(),
            assets: self.assets,
            hooks: &mut NoGfxHooks,
        }
        .graphics_load_chr_half_slot();
    }
    fn operate_camera_scroll(&mut self, game: &mut Game<'_>) {
        overworld::operate_camera_scroll(game);
    }
    fn use_entrance(&mut self, game: &mut Game<'_>) {
        overworld::use_entrance(game, self.assets, crate::misc::main_show_text_message);
    }
    fn animate_dark_world_palette(&mut self, game: &mut Game<'_>) {
        overworld::highland_palette_animation(game);
    }
    fn handle_transitions(&mut self, game: &mut Game<'_>) {
        overworld::handle_transitions(game, self.assets, self);
    }
    fn scroll_and_check_special_exit(&mut self, game: &mut Game<'_>) {
        overworld::scroll_and_check_for_special_overworld_exit(game, self.assets);
    }
}

impl<Q: QuestScenes> TransitionHooks for NativeGameServices<'_, Q> {
    fn check_edge_screen_transition(&mut self, game: &mut Game<'_>) -> bool {
        crate::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .link_check_for_edge_screen_transition()
    }

    fn reset_torch_background_and_player(&mut self, game: &mut Game<'_>) {
        crate::dungeon::Dungeon::new(game.bytes_mut(), self)
            .dungeon_reset_torch_background_and_player_inner();
    }

    fn is_playing_music_track(&mut self, track: u8) -> bool {
        OverworldServices::is_playing_music_track(self, track)
    }

    fn load_palettes(&mut self, game: &mut Game<'_>, background: u8, sprites: u8) {
        LoadGfx {
            memory: game.bytes_mut(),
            canvas: self.scratch_canvas.as_mut(),
            assets: self.assets,
            hooks: &mut NoGfxHooks,
        }
        .overworld_load_palettes(background, sprites);
    }

    fn copy_palettes_to_cache(&mut self, game: &mut Game<'_>) {
        LoadGfx {
            memory: game.bytes_mut(),
            canvas: self.scratch_canvas.as_mut(),
            assets: self.assets,
            hooks: &mut NoGfxHooks,
        }
        .overworld_copy_palettes_to_cache();
    }
}
