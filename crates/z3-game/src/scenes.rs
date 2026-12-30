//! The original adventure's characters, followers, scenes and story modules.

use crate::ancilla_scenes::{AncillaScenes, BuriedItems};
use crate::attract::AttractRuntime;
use crate::character_rules;
use crate::characters::DeathStart;
use crate::dungeon_scenes::DungeonScenes;
use crate::ending::EndingCall;
use crate::fields as at;
use crate::game::Game;
use crate::garnish_scenes::GarnishScenes;
use crate::integration::{IntegratedGame, NativeGameServices, StoryModule};
use crate::load_gfx::LoadGfx;
use crate::pond_scenes::PondScenes;
use crate::sprite::{PrepCelCoordsRet, Sprite, SpriteSpawnInfo};
use crate::{overworld_scenes, tagalong};
use z3_engine::native_services::NoGfxHooks;
use z3_engine::scenes::QuestScenes;

/// Results that one step of a character leaves for its next.
#[derive(Clone, Debug, Default)]
pub struct OriginalScenes {
    pub last_sprite_cel: PrepCelCoordsRet,
    pub ending_sprite_cel: PrepCelCoordsRet,
    pub last_bank1_spawn: Option<(usize, SpriteSpawnInfo)>,
    pub last_bank2a_spawn: Option<(usize, SpriteSpawnInfo)>,
}

impl QuestScenes for OriginalScenes {
    type Action = EndingCall;

    fn run_module(
        runner: &mut IntegratedGame<'_, '_, NativeGameServices<'_>>,
        game: &mut Game<'_>,
        module: u8,
    ) {
        let module = StoryModule::from_index(module)
            .unwrap_or_else(|| panic!("main module index {module:#04x} outside C routing table"));
        crate::integration::run_story_module(runner, game, module);
    }
    fn run_action(
        runner: &mut IntegratedGame<'_, '_, NativeGameServices<'_>>,
        game: &mut Game<'_>,
        call: EndingCall,
    ) {
        crate::integration::run_ending_call(runner, game, call);
    }
    fn return_to_title(host: &mut NativeGameServices<'_>, game: &mut Game<'_>) {
        AttractRuntime::intro_initialize_memory_darken(host, game);
        AttractRuntime::overworld_load_all_palettes(host, game);
        game.set_u8(at::TEXT_SCROLL_Y, 0);
        for address in [
            at::MAP_TILT_CENTER_Y,
            at::MAP_TILT_CENTER_X,
            at::FRONT_SCROLL_X_SHOWN,
            at::FRONT_SCROLL_Y_SHOWN,
            at::BACK_SCROLL_X_SHOWN,
            at::BACK_SCROLL_Y_SHOWN,
        ] {
            game.set_u16(address, 0);
        }
        game.set_u8(at::MUSIC_CONTROL, 0xf1);
        game.set_u8(at::ATTRACT_SEQUENCE, 0);
        game.set_u8(at::MAIN_MODULE_INDEX, 0);
        game.set_u8(at::SUBMODULE_INDEX, 10);
        game.set_u8(at::SUBSUBMODULE_INDEX, 10);
    }
    fn run_overworld_submodule(
        host: &mut NativeGameServices<'_>,
        game: &mut Game<'_>,
        submodule: u8,
    ) {
        match submodule {
            43 => overworld_scenes::overworld_func2b(game, |game| {
                host.with_load_gfx(game, |gfx| gfx.palette_filter_blinding_white());
            }),
            45 => overworld_scenes::overworld_weathervane_explosion(),
            47 => overworld_scenes::overworld_func2f(game, host.assets),
            _ => unreachable!("overworld submodule {submodule} is not a scene"),
        }
    }
    fn prepare_follower(host: &mut NativeGameServices<'_>, game: &mut Game<'_>) {
        tagalong::initialize(game, host);
    }
    fn run_follower(host: &mut NativeGameServices<'_>, game: &mut Game<'_>) {
        tagalong::main(game, host);
    }
    fn remove_follower(game: &mut Game<'_>) {
        tagalong::disable(game);
    }
    fn run_overlords(host: &mut NativeGameServices<'_>, game: &mut Game<'_>) {
        crate::overlord::main(game, host);
    }
    fn begin_receipt_scene(
        host: &mut NativeGameServices<'_>,
        game: &mut Game<'_>,
        slot: usize,
        item: u8,
    ) -> bool {
        const MASTER_SWORD: u8 = 1;
        if item != MASTER_SWORD || game.get_u8(at::ITEM_RECEIPT_METHOD) == 2 {
            return false;
        }
        game.set_u8(at::ANCILLA_TIMER + slot, 160);
        game.set_u8(at::SUBMODULE_INDEX, 43);
        game.set_u8(at::PALETTE_FILTER_COUNTDOWN, 0);
        let _ = crate::ancilla::Ancilla {
            game,
            runtime: host,
        }
        .add_master_sword_cutscene(0x35, 4);
        true
    }
    fn draw_scene_object(
        host: &mut NativeGameServices<'_>,
        game: &mut Game<'_>,
        object: u8,
        tiles: &[u16],
        address: at::Field,
        position: u16,
    ) {
        let mut dungeon = crate::dungeon::Dungeon::new(game.bytes_mut(), host);
        match object {
            0x2d => dungeon.load_subtype3_agahnim_altar(position),
            0x2e => dungeon.room_draw_agahnims_windows(usize::from(position)),
            0x3c => dungeon.load_sanctuary_wall(tiles, address, position),
            0x54 => dungeon.room_draw_fortune_teller_room(usize::from(position)),
            _ => unreachable!("room object {object:#x} is not a scene"),
        }
    }
    fn run_layer_effect(host: &mut NativeGameServices<'_>, game: &mut Game<'_>, effect: u8) {
        let mut dungeon = crate::dungeon::Dungeon::new(game.bytes_mut(), host);
        match effect {
            4 => dungeon.layer_effect_trinexx(),
            5 => dungeon.layer_effect_agahnim2(),
            7 => dungeon.layer_effect_ganon(),
            _ => unreachable!("layer effect {effect} is not a scene"),
        }
    }
    fn run_room_tag(host: &mut NativeGameServices<'_>, game: &mut Game<'_>, tag: u8, slot: usize) {
        let mut dungeon = crate::dungeon::Dungeon::new(game.bytes_mut(), host);
        match tag {
            56 => dungeon.room_tag_agahnim(slot),
            61 => dungeon.room_tag_ganon_door(slot),
            _ => unreachable!("room tag {tag} is not a scene"),
        }
    }
    fn run_dungeon_submodule(
        host: &mut NativeGameServices<'_>,
        game: &mut Game<'_>,
        submodule: u8,
    ) {
        let mut dungeon = crate::dungeon::Dungeon::new(game.bytes_mut(), host);
        match submodule {
            24 => dungeon.module07_18_rescued_maiden(),
            26 => dungeon.module07_1a_room_draw_open_triforce_door_bounce(),
            _ => unreachable!("dungeon submodule {submodule} is not a scene"),
        }
    }
    fn animate_entrance(host: &mut NativeGameServices<'_>, game: &mut Game<'_>) {
        match crate::overworld_scenes::animate_entrance(game) {
            crate::overworld_scenes::EntranceAnimation::PalaceOfDarkness => {
                crate::overworld_scenes::animate_entrance_palace_of_darkness(game, host.assets);
            }
            crate::overworld_scenes::EntranceAnimation::SkullWoods => {
                crate::overworld_scenes::animate_entrance_skull_woods(game, host.assets);
            }
            crate::overworld_scenes::EntranceAnimation::MiseryMire => {
                crate::overworld_scenes::animate_entrance_misery_mire(game, host.assets);
            }
            crate::overworld_scenes::EntranceAnimation::TurtleRock => {
                let services = std::cell::RefCell::new(host);
                let assets = services.borrow().assets;
                crate::overworld_scenes::animate_entrance_turtle_rock(
                    game,
                    assets,
                    |game, value| {
                        crate::dungeon::Dungeon::new(
                            game.bytes_mut(),
                            &mut **services.borrow_mut(),
                        )
                        .dungeon_approach_fixed_color_variable(value);
                    },
                    |game, from, to| {
                        let mut services = services.borrow_mut();
                        LoadGfx {
                            memory: game.bytes_mut(),
                            canvas: services.scratch_canvas.as_mut(),
                            assets,
                            hooks: &mut NoGfxHooks,
                        }
                        .palette_filter_restore_additive(usize::from(from), usize::from(to));
                    },
                    |game, from, to| {
                        let mut services = services.borrow_mut();
                        LoadGfx {
                            memory: game.bytes_mut(),
                            canvas: services.scratch_canvas.as_mut(),
                            assets,
                            hooks: &mut NoGfxHooks,
                        }
                        .palette_filter_restore_subtractive(usize::from(from), usize::from(to));
                    },
                );
            }
            crate::overworld_scenes::EntranceAnimation::GanonsTower => {
                let services = std::cell::RefCell::new(host);
                let assets = services.borrow().assets;
                crate::overworld_scenes::animate_entrance_ganons_tower(game, assets, |game| {
                    crate::overworld_scenes::ganon_tower_entrance_flash(game, |game| {
                        services
                            .borrow_mut()
                            .with_load_gfx(game, |gfx| gfx.palette_filter_blinding_white());
                    });
                });
            }
        }
    }
    fn run_garnish(
        host: &mut NativeGameServices<'_>,
        game: &mut Game<'_>,
        slot: usize,
        effect: u8,
    ) {
        Sprite::new(game.bytes_mut(), host).run_scene(slot, effect);
    }
    fn prepare_sprite(
        host: &mut NativeGameServices<'_>,
        game: &mut Game<'_>,
        slot: usize,
        kind: u8,
    ) {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: host,
        }
        .dispatch_prep(slot, kind);
    }
    fn run_sprite(host: &mut NativeGameServices<'_>, game: &mut Game<'_>, slot: usize, kind: u8) {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: host,
        }
        .dispatch_active(slot, kind);
    }
    fn uncover_sprite(
        _host: &mut NativeGameServices<'_>,
        game: &mut Game<'_>,
        slot: usize,
        kind: u8,
    ) -> bool {
        character_rules::uncover(game, slot, kind)
    }
    fn begin_sprite_death(
        host: &mut NativeGameServices<'_>,
        game: &mut Game<'_>,
        slot: usize,
        kind: u8,
    ) -> DeathStart {
        character_rules::begin_death(game, host, slot, kind)
    }
    fn finish_sprite_death(
        host: &mut NativeGameServices<'_>,
        game: &mut Game<'_>,
        slot: usize,
        kind: u8,
    ) -> bool {
        character_rules::finish_death(game, host, slot, kind)
    }
    fn arrow_landed(
        _host: &mut NativeGameServices<'_>,
        game: &mut Game<'_>,
        character: Option<usize>,
    ) {
        character_rules::arrow_landed(game, character);
    }
    fn run_ancilla(host: &mut NativeGameServices<'_>, game: &mut Game<'_>, slot: usize, kind: u8) {
        let mut ancilla = crate::ancilla::Ancilla {
            game,
            runtime: host,
        };
        match kind {
            0x20 => ancilla.blanket(slot),
            0x21 => ancilla.snore(slot),
            0x24 => ancilla.gravestone(slot),
            0x28 => ancilla.wish_pond_item(slot),
            0x42 => ancilla.happiness_pond_rupees(slot),
            0x34 => ancilla.skull_woods_fire(slot),
            0x35 => ancilla.master_sword_receipt(slot),
            0x36 => ancilla.flute(slot),
            0x37 => ancilla.weathervane_explosion(slot),
            0x38 => ancilla.cutscene_duck(slot),
            0x3e => ancilla.rising_crystal(slot),
            0x40 => ancilla.dwarf_poof(slot),
            0x41 => ancilla.waterfall_splash(slot),
            0x43 => ancilla.ganons_tower_cutscene(slot),
            _ => unreachable!("ancilla {kind:#x} is not a scene"),
        }
    }
    fn animate_receipt(
        host: &mut NativeGameServices<'_>,
        game: &mut Game<'_>,
        slot: usize,
        item: u8,
    ) -> bool {
        crate::ancilla::Ancilla {
            game,
            runtime: host,
        }
        .animate_story_receipt(slot, item)
    }
    fn change_landmark(host: &mut NativeGameServices<'_>, game: &mut Game<'_>) {
        crate::overworld_scenes::alter_weathervane(game, host.assets, |game| {
            crate::overworld::overworld_do_map_update32x32_b(game, host.assets);
        });
    }
    fn burn_scenery(host: &mut NativeGameServices<'_>, game: &mut Game<'_>, tile: u8) {
        if tile == 0x43 {
            crate::ancilla::Ancilla {
                game,
                runtime: host,
            }
            .fire_rod_shot_become_skull_woods_fire();
        }
    }
    fn dig_for_prize(host: &mut NativeGameServices<'_>, game: &mut Game<'_>) {
        use crate::digging_game::DiggingGame;
        crate::player::Player {
            game,
            runtime: host,
            applied_movement_to_camera: false,
        }
        .digging_game_guy_attempt_prize_spawn();
    }
    fn dig_up_buried_item(host: &mut NativeGameServices<'_>, game: &mut Game<'_>) {
        crate::player::Player {
            game,
            runtime: host,
            applied_movement_to_camera: false,
        }
        .ancilla_add_dug_up_flute(54, 0);
    }
    fn add_ancilla(host: &mut NativeGameServices<'_>, game: &mut Game<'_>, kind: u8, limit: u8) {
        let mut ancilla = crate::ancilla::Ancilla {
            game,
            runtime: host,
        };
        let _ = match kind {
            0x24 => ancilla.add_gravestone(kind, limit),
            0x37 => ancilla.add_exploding_weathervane(kind, limit),
            0x40 => ancilla.add_dwarf_poof(kind, limit),
            0x21 => ancilla.add_snoring(kind, limit),
            0x20 => {
                ancilla.add_blanket(kind);
                None
            }
            _ => unreachable!("ancilla {kind:#x} is not a scene"),
        };
    }
    fn release_bee(host: &mut NativeGameServices<'_>, game: &mut Game<'_>, index: usize) -> bool {
        crate::sprite_main_bank2b::SpriteMainBank2b {
            game,
            runtime: host,
        }
        .release_bee_from_bottle(index)
            >= 0
    }
}
