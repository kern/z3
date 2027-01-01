#!/usr/bin/env ruby
# Reports C function definitions which do not have a mechanically matching
# snake_case Rust function. This is intentionally conservative: renamed
# adapters can be allow-listed only after their equivalence is reviewed.

ROOT = File.expand_path("..", __dir__)

PAIRS = {
  "c/src/ancilla.c" => %w[crates/z3-game/src/original_quest.rs crates/z3-game/src/ancilla_scenes.rs crates/z3-game/src/pond_scenes.rs crates/z3-engine/src/effects/ancilla.rs crates/z3-engine/src/effects/ancilla/handlers.rs],
  "c/src/attract.c" => %w[crates/z3-game/src/attract.rs],
  "c/src/audio.c" => %w[crates/z3-verify/src/console/audio.rs crates/z3-synth/src/requests.rs],
  "c/src/config.c" => %w[crates/z3-verify/src/console/config.rs],
  "c/src/dungeon.c" => %w[crates/z3-game/src/dungeon_scenes.rs crates/z3-engine/src/rooms/dungeon.rs],
  "c/src/ending.c" => %w[crates/z3-game/src/ending.rs],
  "c/src/hud.c" => %w[crates/z3-engine/src/state/numbers.rs crates/z3-game/src/original_quest.rs crates/z3-engine/src/menus/hud.rs],
  "c/src/load_gfx.c" => %w[crates/z3-game/src/original_quest.rs crates/z3-game/src/palette_scenes.rs crates/z3-engine/src/drawing/load_gfx.rs],
  "c/src/main.c" => %w[
    crates/z3-verify/src/console/host.rs
    crates/z3-engine/src/hero/hero_file.rs
    crates/z3-verify/src/console/runtime.rs
    crates/z3-engine/src/content/assets.rs
    crates/z3-verify/src/console/audio.rs
    crates/z3-verify/src/console/config.rs
    crates/z3-snes/src/system.rs
    crates/z3-play/src/main.rs
    crates/z3-play/src/input.rs
    crates/z3-play/src/output.rs
    crates/z3-host/src/lib.rs
  ],
  "c/src/messaging.c" => %w[crates/z3-game/src/original_quest.rs crates/z3-engine/src/menus/messaging.rs],
  "c/src/misc.c" => %w[crates/z3-game/src/misc.rs crates/z3-engine/src/turn/misc.rs crates/z3-engine/src/turn/integration.rs crates/z3-engine/src/turn/frame_support.rs crates/z3-engine/src/hero/inventory_receipt.rs crates/z3-engine/src/hero/inventory_receipt/target_schema.rs],
  "c/src/nmi.c" => %w[crates/z3-engine/src/drawing/publish.rs crates/z3-verify/src/console/console_screen.rs],
  "c/src/overlord.c" => %w[crates/z3-game/src/overlord.rs crates/z3-game/src/boss_state.rs crates/z3-engine/src/characters/overlord_state.rs crates/z3-kit/src/natives/orbit.rs],
  "c/src/overworld.c" => %w[crates/z3-engine/src/turn/native_services.rs crates/z3-game/src/overworld_scenes.rs crates/z3-game/src/original_quest.rs crates/z3-engine/src/overworld/mod.rs],
  "c/src/player.c" => %w[crates/z3-game/src/digging_game.rs crates/z3-game/src/ancilla_scenes.rs crates/z3-engine/src/hero/player.rs crates/z3-engine/src/hero/swim_state.rs],
  "c/src/player_oam.c" => %w[crates/z3-engine/src/hero/player_cel.rs],
  "c/src/poly.c" => %w[crates/z3-engine/src/drawing/poly.rs],
  "c/src/select_file.c" => %w[crates/z3-game/src/select_file.rs],
  "c/src/spc_player.c" => %w[crates/z3-synth/src/spc_player.rs crates/z3-synth/src/spc_player/sfx.rs crates/z3-synth/src/spc_player/sfx_cursor.rs crates/z3-synth/src/spc_player/ram_mapping.rs crates/z3-synth/src/spc_player/phrase_cursor.rs crates/z3-synth/src/spc_player/pattern_cursor.rs crates/z3-synth/src/spc_player/data.rs crates/z3-synth/src/spc_player/upload.rs],
  "c/src/sprite.c" => %w[crates/z3-game/src/garnish_scenes.rs crates/z3-engine/src/characters/sprite.rs crates/z3-engine/src/characters/garnish_state.rs],
  "c/src/sprite_main.c" => %w[crates/z3-engine/src/characters/sprite_effects.rs crates/z3-game/src/folk.rs crates/z3-game/src/creatures.rs crates/z3-game/src/rulers.rs crates/z3-game/src/dwellers.rs crates/z3-engine/src/characters/garnish_state.rs crates/z3-kit/src/natives/orbit.rs crates/z3-kit/src/natives/creatures/walkers.rs crates/z3-kit/src/natives/creatures/guards.rs crates/z3-kit/src/natives/creatures/beasts.rs crates/z3-kit/src/natives/bosses/rulers.rs crates/z3-kit/src/natives/bosses/warlock.rs crates/z3-kit/src/natives/bosses/hooded.rs crates/z3-kit/src/natives/bosses/masked.rs crates/z3-kit/src/natives/bosses/shelled.rs crates/z3-kit/src/natives/bosses/trident.rs crates/z3-kit/src/natives/bosses/phantom.rs crates/z3-kit/src/natives/people/townsfolk.rs crates/z3-kit/src/natives/people/trades.rs crates/z3-kit/src/natives/people/gifts.rs crates/z3-kit/src/natives/people/minigames.rs crates/z3-kit/src/natives/people/ponds.rs crates/z3-kit/src/natives/props/platforms.rs crates/z3-kit/src/natives/props/splashes.rs crates/z3-kit/src/natives/props/stones.rs crates/z3-kit/src/natives/props/switches.rs crates/z3-kit/src/natives/props/trees.rs],
  "c/src/tagalong.c" => %w[crates/z3-game/src/tagalong.rs],
  "c/src/tile_detect.c" => %w[crates/z3-engine/src/hero/tile_detect.rs],
  # c/src/util.c is left out: strings, arrays and files are what the standard
  # library of Rust has.
  "c/src/zelda_cpu_infra.c" => %w[
    crates/z3-verify/src/c_oracle.rs
    crates/z3-verify/src/lib.rs
    crates/z3-verify/src/schema.rs
    crates/z3-verify/src/legacy_snapshot.rs
    crates/z3-verify/src/checks/cpu.rs
    crates/z3-verify/src/checks/integrated_frame.rs
    crates/z3-verify/src/console/runtime.rs
    crates/z3-snes/src/cpu.rs
  ],
  "c/src/zelda_rtl.c" => %w[crates/z3-engine/src/turn/mod.rs crates/z3-verify/src/console/driver.rs crates/z3-engine/src/drawing/cel.rs crates/z3-verify/src/console/runtime.rs crates/z3-verify/src/console/runtime/recorder.rs crates/z3-verify/src/console/runtime/recorder/recording_file.rs crates/z3-verify/src/console/runtime/recorder/replay_log.rs crates/z3-verify/src/console/host.rs crates/z3-engine/src/content/assets.rs crates/z3-snes/src/ppu.rs crates/z3-verify/src/c_oracle.rs],
  "c/snes/apu.c" => %w[crates/z3-snes/src/apu.rs],
  "c/snes/cart.c" => %w[crates/z3-snes/src/cart.rs],
  "c/snes/cpu.c" => %w[crates/z3-snes/src/cpu.rs],
  "c/snes/dma.c" => %w[crates/z3-snes/src/dma.rs],
  "c/snes/dsp.c" => %w[crates/z3-synth/src/dsp.rs crates/z3-synth/src/dsp_layout.rs crates/z3-snes/src/dsp.rs],
  "c/snes/input.c" => %w[crates/z3-snes/src/input.rs],
  "c/snes/ppu.c" => %w[crates/z3-snes/src/ppu.rs],
  "c/snes/snes.c" => %w[crates/z3-snes/src/system.rs crates/z3-snes/src/bus.rs],
  "c/snes/snes_other.c" => %w[crates/z3-snes/src/system.rs crates/z3-snes/src/bus.rs],
  "c/snes/spc.c" => %w[crates/z3-snes/src/spc.rs],
}.freeze

# Reviewed spelling/abstraction differences where the Rust port already has the
# same implementation. Keep this list explicit: the audit must not silently
# accept arbitrary fuzzy renames.
EQUIVALENT_NAMES = {
  # The window of z3-play does what C's does, in parts of its own.
  "ChangeWindowScale" => "resize",
  "Die" => "main",
  "HandleInput" => "change",
  "HandleVolumeAdjustment" => "follow",
  "OpenOneGamepad" => "open_game_controller",
  "SdlRenderer_Destroy" => "drop",
  "SdlRenderer_Init" => "new",
  "ZeldaApuLock" => "play_sound",
  "ZeldaApuUnlock" => "play_sound",
  # C repeats the same circle maths for each ruler, and the same trade for each
  # ware. Compared by `verify scenes` and `verify overlord-state`.
  "ArmosMult" => "part",
  "ArmosSin" => "swing",
  "ArrgiMult" => "part",
  "ArrgiSin" => "swing",
  "GanonMult" => "part",
  "GanonSin" => "swing",
  "GuruguruBarMult" => "part",
  "GuruguruBarSin" => "swing",
  "HelmasaurMult" => "part",
  "HelmasaurSin" => "swing",
  "TrinexxHeadMult" => "part",
  "TrinexxHeadSin" => "swing",
  "ChainBallMult" => "part",
  "Kholdstare_CheckCollision" => "ice_eye_bounces",
  "Leever_StopAttack" => "digger_rests",
  "Sluggula_SetVelocity" => "slug_goes",
  "Sprite_ZeroVelocity" => "stand",
  "Tektite_ResetState" => "strider_rests",
  "ChainChomp_HandleLeash" => "chain_follows",
  "ChainChomp_MoveChain" => "chain_settles",
  "Guard_SetTimerAndAssertTileHitBox" => "guard_wakes",
  "Guard_ShootProbeAndStuff" => "guard_follows_wall",
  "Swamola_ProjectVelocityTowardsTarget" => "serpent_aims",
  # The largest creatures, which any quest can use.
  "Agahnim_PerformAttack" => "warlock_attacks",
  "Blind_Animate" => "hood_looks",
  "Blind_AnimateRobes" => "hood_robe",
  "Blind_CheckBumpDamage" => "hood_bumps",
  "Blind_Decelerate_X" => "hood_slows_across",
  "Blind_Decelerate_Y" => "hood_slows_down",
  "Blind_FireballFlurry" => "hood_flurry",
  "Blind_SpawnHead" => "hood_loses_head",
  "Blind_SpawnLaser" => "hood_glares",
  "Ganon_AttemptTridentCatch" => "is_there",
  "Ganon_EnableInvincibility" => "king_stunned",
  "Ganon_Func1" => "throws_fire",
  "Ganon_HandleAnimation_Idle" => "holds_trident",
  "Ganon_HandleFireBatCircle" => "bats_circle",
  "Ganon_Phase1_AnimateTridentSpin" => "spins_trident",
  "Ganon_SelectWarpLocation" => "king_warps",
  "Ganon_ShakeHead" => "king_laughs",
  "Ganon_SpawnSpiralBat" => "makes_bat",
  "GetPositionRelativeToTheGreatOverlordGanon" => "bat_circles",
  "HelmasaurKing_AttemptDamage" => "beast_tramples",
  "HelmasaurKing_CheckMaskDamageFromHammer" => "mask_meets_hammer",
  "HelmasaurKing_ChipAwayAtMask" => "mask_chips",
  "HelmasaurKing_ExplodeMask" => "mask_bursts",
  "HelmasaurKing_HandleMovement" => "beast_walks",
  "HelmasaurKing_MaybeFireball" => "beast_strikes",
  "HelmasaurKing_SpawnMaskDebris" => "mask_piece",
  "HelmasaurKing_SpitFireball" => "beast_spits",
  "Sidenexx_Explode" => "neck_bursts",
  "Sprite_MakeBossDeathExplosion_NoSound" => "bursts_quietly",
  "Sprite_MakeBossExplosion" => "bursts",
  "Sprite_ScheduleBossForDeath" => "large_one_dies",
  "SwishEvery16Frames" => "swishes",
  "Trinexx_HandleShellCollision" => "shell_bumps",
  "Trinexx_RestoreXY" => "goes_back",
  # Platforms, pipes, switches, trees and the sword in its stone.
  "LumberjackTree_SpawnLeaves" => "scatters_leaves",
  "MasterSword_SpawnLightBeam" => "sends_beams",
  "MasterSword_SpawnLightFountain" => "shines",
  "MasterSword_SpawnLightWell" => "shines",
  "MasterSword_SpawnPendantProp" => "sends_charm",
  "MasterSword_SpawnReplacementLightBeam" => "leaves_beam",
  "Pipe_HandlePlayerMovement" => "walks_in_pipe",
  "PullSwitch_HandleDownPulling" => "touches_switch",
  "PullSwitch_HandleUpPulling" => "touches_switch",
  "SomariaPlatform_DragLink" => "keeps_hero_on_top",
  "SomariaPlatform_HandleDrag" => "turns_with_track",
  "SomariaPlatform_HandleDragX" => "straightens_across",
  "SomariaPlatform_HandleDragY" => "straightens_down",
  "SomariaPlatform_HandleJunctions" => "chooses_way",
  "SomariaPlatform_LocatePath" => "finds_track",
  "SomariaPlatformAndPipe_CheckTile" => "ground_below",
  "SomariaPlatformAndPipe_HandleMovement" => "follows_track",
  "Sprite_MasterSword_LightBeam" => "sword_beam",
  "Sprite_MasterSword_LightFountain" => "sword_light",
  "Sprite_MasterSword_LightWell" => "sword_light",
  "Sprite_MasterSword_Prop" => "sword_charm",
  # People who trade, give and play.
  "DarkWorldHintNPC_Idle" => "asks",
  "DarkWorldHintNPC_RestoreHealth" => "sells_words",
  "DarkWorldHintNPC_HandlePayment" => "sells_words",
  "Smithy_ListenForHammer" => "hears_hammer",
  "Smithy_SpawnSpark" => "smith_strikes",
  "Hobo_SpawnBubble" => "breathes",
  "ArcheryGame_Host_ProctorGame" => "watches_archery",
  "ArcheryGameGuy_ShowMsg" => "host_says",
  "ShopItem_Arrows" => "shop_item",
  "ShopItem_Bee" => "shop_item",
  "ShopItem_Bombs" => "shop_item",
  "ShopItem_FighterShield" => "shop_item",
  "ShopItem_FireShield" => "shop_item",
  "ShopItem_Heart" => "shop_item",
  "ShopItem_RedPotion150" => "shop_item",
  "ThievesAttic_DrawLightenedHole" => "draw_lightened_hole",
  "WriteTo4BPPBuffer_at_7F4000" => "write_unpacked_pictures",
  "WriteTo4BPPBuffer_at_7F4000_item" => "write_unpacked_pictures",
  "TransferMode7Characters" => "transfer_map_characters",
  "Attract_TriggerBGDMA" => "trigger_bg_transfer",
  "ClearOamBuffer" => "clear_sprite_list",
  "HapinessPondRupees_ExecuteRupee" => "happiness_pond_execute_rupee",
  "HapinessPondRupees_GetState" => "happiness_pond_get_state",
  "HapinessPondRupees_SaveState" => "happiness_pond_save_state",
  "Intro_Clear1kbBlocksOfWRAM" => "intro_clear_startup_blocks",
  # The turn, its publishing and the amounts, which the engine now does for any
  # screen, sound player and quest.
  "ZeldaIsPlayingMusicTrackWithBug" => "keeps_song",
  "MaxRupees" => "money_limit",
  "HandleStripes14" => "apply_stripes",
  "Interrupt_NMI" => "finish_turn",
  "NMI_DoUpdates" => "do_updates",
  "NMI_ReadJoypads" => "read_buttons",
  "NMI_UpdateIRQGFX" => "publish_solids",
  "NMI_UpdateOWScroll" => "update_ow_scroll",
  "NMI_UploadTilemap" => "upload_tilemap",
  "WritePpuRegisters" => "show",
  "Startup_InitializeMemory" => "start_up",
  "ZeldaInitializationCode" => "initialize",
  "ZeldaRunFrameInternal" => "run_steps",
  "ZeldaRunPolyLoop" => "turn_solids",
  # Engine/quest split: story checks became answers from the quest, and the
  # original's scenes got plain names in z3-game.
  "Ancilla_CheckForEntranceTrigger" => "spell_opens_entrance",
  "AncillaAdd_GTCutscene" => "add_ganons_tower_cutscene",
  "AncillaAdd_MSCutscene" => "add_master_sword_cutscene",
  "AncillaDraw_GTCutsceneCrystal" => "gt_cutscene_draw_crystal",
  "AncillaDraw_WeathervaneExplosionWoodDebris" => "draw_weathervane_debris",
  "AncillaAdd_DugUpFlute" => "ancilla_add_dug_up_flute",
  "Hud_DrawProgressIcons_Crystals" => "progress_panel",
  "Hud_DrawProgressIcons_Pendants" => "progress_panel",
  "OverworldMap_CheckForCrystal" => "map_icon",
  "OverworldMap_CheckForPendant" => "map_icon",
  "Palette_LoadAgahnim" => "apparition_palettes",
  "SetTargetOverworldWarpToPyramid" => "load_warp_destination",
  "Dungeon_FloodSwampWater_PrepTileMap" => "dungeon_flood_prep_tile_map",
  "Module07_0B_DrainSwampPool" => "module07_0b_drain_pool",
  "Module07_0C_FloodSwampWater" => "module07_0c_flood_room",
  "CleanUpAndPrepDesertPrayerHDMA" => "clean_up_and_prep_prayer_hdma",
  "DesertHDMA_CalculateIrisShapeLine" => "prayer_calculate_iris_shape_line",
  "Module0E_05_DesertPrayer" => "module0e_05_prayer",
  "Module13_BossVictory_Pendant" => "module13_boss_victory_first_prize",
  "Module16_BossVictory_Crystal" => "module16_boss_victory_second_prize",
  "Overworld_DwDeathMountainPaletteAnimation" => "highland_palette_animation",
  "Link_PerformDesertPrayer" => "link_perform_prayer",
  "LinkState_ReadingDesertTablet" => "link_state_praying",
  "Garnish06_ZoroTrail" => "garnish06_crawler_trail",
  "Garnish07_BabasuFlash" => "garnish07_wall_flash",
  "Garnish14_KakKidDashDust" => "garnish14_dash_dust",
  "Sprite_MiniMoldorm_Recoil" => "sprite_segment_recoil",

  # audio.c: reviewed type/method translations. The Rust runtime splits the
  # C tagged MsuPlayer into PCM and OPUZ playback objects; both use the shared
  # `mix`, while OPUZ owns the exact file open/close lifecycle.
  "ApuWriteEnt" => "write",
  "MixToBuffer" => "mix",
  "MsuPlayer_CloseFile" => "finish",
  "MsuPlayer_Mix" => "mix",
  "MsuPlayer_Open" => "open",
  "ZeldaPopApuState" => "pop_into",
  "ZeldaResetApuQueue" => "reset",
  # Oracle-only byte snapshot of the translated APU queue.
  "ZeldaExportApuQueueForTest" => "oracle_snapshot",
  # Oracle-only wrapper around the already translated snapshot loader.
  "ZeldaLoadSnapshotForTest" => "load_snes_state",
  "ZeldaSaveSnapshotForTest" => "save_snes_state",
  # Oracle-only reference replay loader, paired with the Rust oracle client.
  "ZeldaLoadReferenceReplayForTest" => "load_reference_replay",

  # select_file.c: reviewed state wrappers and helpers consolidated into the
  # FileSelect state machine. Static stripe builders remain local Rust code.
  "CopyFile_ChooseSelection" => "choose_copy_source",
  "CopyFile_ChooseTarget" => "choose_copy_target",
  "CopyFile_ConfirmSelection" => "confirm_copy",
  "CopyFile_HandleConfirmation" => "confirm_copy",
  "CopyFile_SelectionAndBlinker" => "choose_copy_source",
  "CopyFile_TargetSelectionAndBlink" => "choose_copy_target",
  "FilePicker_DeleteHeaderStripe" => "delete_picker_header_stripe",
  "FileSelect_TriggerNameStripesAndAdvance" => "trigger_name_stripes",
  "FileSelect_TriggerStripesAndAdvance" => "trigger_file_select_stripes",
  "Intro_CheckCksum" => "check_checksum",
  "Intro_FixCksum" => "fix_checksum",
  "KILLFile_ChooseTarget" => "choose_erase_target",
  "KILLFile_HandleConfirmation" => "confirm_erase",
  "KILLFile_HandleSelection" => "choose_erase_target",
  "KILLFile_SetUp" => "setup_picker",
  "Module01_FileSelect" => "run_file_select_module",
  "Module02_CopyFile" => "run_copy_module",
  "Module03_KILLFile" => "run_erase_module",
  "Module04_NameFile" => "run_name_module",
  "Module_CopyFile_2" => "setup_picker",
  "Module_EraseFile_1" => "build_file_select_screen",
  "Module_NamePlayer_1" => "build_checkerboard_stripe",
  "Module_NamePlayer_2" => "run_name_module",
  "Module_SelectFile_0" => "initialize_file_select",
  "NameFile_CheckForScrollInputX" => "name_scroll_input_x",
  "NameFile_CheckForScrollInputY" => "name_scroll_input_y",
  "SelectFile_Func1" => "build_checkerboard_stripe",
  "SelectFile_Func16" => "confirm_erase",
  "SelectFile_Func17" => "draw_name_and_health",
  "SelectFile_Func5_DrawOams" => "draw_file_oam",
  "SelectFile_Func6_DrawOams2" => "draw_death_counter",

  # hud.c: reviewed private helpers and state wrappers consolidated into Hud.
  "CheckPalaceItemPosession" => "check_palace_item_possession",
  "CopyTilesForSwitchLR" => "draw_y_button_items",
  "DrawHudComponents" => "rebuild",
  "GetCurrentItemButtonPtr" => "button_item",
  "Hud_DoWeHaveThisItem" => "have_item",
  "Hud_DrawItem" => "draw_item_at",
  "Hud_EquipItemAbove" => "equip_vertical",
  "Hud_EquipItemBelow" => "equip_vertical",
  "Hud_EquipNextItem" => "equip_next",
  "Hud_EquipPrevItem" => "equip_previous",
  "Hud_GetIconForItem" => "icon_for",
  "Hud_GetItemBoxPtr" => "item_box_icon",
  "Hud_GetItemPosition" => "current_item_position",
  "Hud_GotoNextItem" => "goto_next",
  "Hud_GotoPrevItem" => "goto_previous",
  "Hud_Init" => "init_menu",
  "Hud_Module_Run" => "run_module",
  "Hud_UpdateItemBox" => "update_item_box",

  "Attract_Fade" => "fade",
  "Dungeon_SaveAndLoadLoadAllPalettes" => "dungeon_save_and_load_all_palettes",
  "Do3To4High16Bit" => "do_3_to_4_high_16",
  "Do3To4Low16Bit" => "do_3_to_4_low_16",
  "GetCompSpritePtr" => "sprite",
  "Overlord_GetX" => "get_x",
  "Overlord_GetY" => "get_y",
  "Overlord_Main" => "main",
  "Overlord_SetX" => "set_x",
  "Overlord_SetY" => "set_y",
  "PaletteFilter_RestoreBGSubstractiveStrict" =>
    "palette_filter_restore_bg_subtractive_strict",
  "LinkOam_Main" => "main",
  "Follower_AnimateMovement_preserved" => "animate_movement",
  "Follower_Main" => "main",
  "Tagalong_Draw" => "draw",
  "HandleNudgingInADoor" => "nudge_in_door",
  "Hookshot_CheckSingleLayerTileCollision" => "hookshot_single_layer",
  "Hookshot_CheckTileCollision" => "hookshot_collision",
  "Overworld_GetTileAttributeAtLocation" => "overworld_tile_attribute",
  "TileCheckForMirrorBonk" => "check_mirror_bonk",
  "KillAghanim_Init" => "kill_agahnim_init",
  "KillAghanim_Func2" => "kill_agahnim_func2",
  "KillAghanim_Func3" => "kill_agahnim_func3",
  "KillAghanim_Func4" => "kill_agahnim_func4",
  "KillAghanim_Func5" => "kill_agahnim_func5",
  "KillAghanim_Func6" => "kill_agahnim_func6",
  "KillAghanim_Func7" => "kill_agahnim_func7",
  "KillAghanim_Func8" => "kill_agahnim_func8",
  "KillAghanim_Func12" => "kill_agahnim_func12",
  "SpriteSfx_QueueSfx1WithPan" => "sprite_sfx1_with_pan",
  "SpriteSfx_QueueSfx2WithPan" => "sprite_sfx2_with_pan",
  "SpriteSfx_QueueSfx3WithPan" => "sprite_sfx3_with_pan",
  "CountBits32" => "count_ones",
  "FindCmdForGamepadButton" => "find",
  "FindCmdForSdlKey" => "find_command_for_sdl_key",
  "GamepadMap_Add" => "add",
  "GetIniSection" => "section_id",
  "HandleIniConfig" => "handle",
  "KeyMapHash_Add" => "add",
  "KeyMapHash_Find" => "find",
  "ParseBoolBit" => "set_bool_bit",
  "ParseGamepadButtonName" => "parse_gamepad_button",
  "ParseOneConfigFile" => "parse_config_file",
  "RegisterDefaultKeys" => "register_defaults",
  "CopyToVram" => "write_bytes",
  "CopyToVramLow" => "write_low",
  "CopyToVramVertical" => "write_vertical",
  "Interrupt_NMI_AudioParts_Locked" => "publish_sound",
  "NMI_HandleArbitraryTileMap" => "arbitrary",
  "NMI_RunTileMapUpdateDMA" => "copy_and_enable",
  "NMI_TileMapNothing" => "dispatch_update",
  "NMI_UpdateBG1Wall" => "dispatch_update",
  "NMI_UpdateBG2Left" => "dispatch_update",
  "NMI_UpdateBGChar0" => "dispatch_update",
  "NMI_UpdateBGChar1" => "dispatch_update",
  "NMI_UpdateBGChar2" => "dispatch_update",
  "NMI_UpdateBGChar3" => "dispatch_update",
  "NMI_UpdateBGChar3and4" => "dispatch_update",
  "NMI_UpdateBGChar5and6" => "dispatch_update",
  "NMI_UpdateBGCharHalf" => "dispatch_update",
  "NMI_UpdateLoadLightWorldMap" => "light_map",
  "NMI_UpdateObjChar0" => "dispatch_update",
  "NMI_UpdateObjChar2" => "dispatch_update",
  "NMI_UpdateObjChar3" => "dispatch_update",
  "NMI_UpdatePegTiles" => "dispatch_update",
  "NMI_UpdateStarTiles" => "dispatch_update",
  "NMI_UpdateSubscreenOverlay" => "dispatch_update",
  "NMI_UploadBG3Text" => "dispatch_update",
  "NMI_UploadDarkWorldMap" => "dark_map",
  "NMI_UploadGameOverText" => "dispatch_update",
  "NMI_UploadSubscreenOverlayFormer" => "dispatch_update",
  "NMI_UploadSubscreenOverlayLatter" => "dispatch_update",
  "NMI_UploadTilemap_doNothing" => "dispatch_update",
  "apu_free" => "default",
  "apu_init" => "new",
  "cart_free" => "default",
  "cart_init" => "new",
  "cart_load" => "load",
  "cart_read" => "read",
  "dma_free" => "default",
  "dma_init" => "new",
  "dma_read" => "read_register",
  "input_free" => "default",
  "input_init" => "new",
  "input_read" => "read",
  "cpu_adrAbl" => "addr",
  "cpu_adrAbs" => "addr",
  "cpu_adrAbx" => "addr",
  "cpu_adrAby" => "addr",
  "cpu_adrAlx" => "addr",
  "cpu_adrDp" => "addr",
  "cpu_adrDpx" => "addr",
  "cpu_adrDpy" => "addr",
  "cpu_adrIax" => "execute_special",
  "cpu_adrIdl" => "addr",
  "cpu_adrIdp" => "addr",
  "cpu_adrIdx" => "addr",
  "cpu_adrIdy" => "addr",
  "cpu_adrIly" => "addr",
  "cpu_adrImm" => "addr",
  "cpu_adrIsy" => "addr",
  "cpu_adrSr" => "addr",
  "cpu_asl" => "mem_op",
  "cpu_dec" => "mem_op",
  "cpu_doOpcode" => "run_opcode",
  "cpu_free" => "default",
  "cpu_inc" => "mem_op",
  "cpu_init" => "new",
  "cpu_lsr" => "mem_op",
  "cpu_rol" => "mem_op",
  "cpu_ror" => "mem_op",
  "cpu_tsb" => "tsb_trb",
  "dsp_decodeBrr" => "brr",
  "dsp_free" => "default",
  "dsp_handleEcho" => "echo",
  "dsp_handleGain" => "gain",
  "dsp_init" => "new",
  "FloatInterpolate" => "draw_mode7_upsampled",
  "PpuDrawBackground_2bpp" => "bg_pixel",
  "PpuDrawBackground_4bpp" => "bg_pixel",
  "PpuDrawBackground_mode7" => "mode7_pixel",
  "PpuDrawBackgrounds" => "pixel",
  "PpuDrawSprites" => "evaluate_sprites",
  "PpuDrawWholeLine" => "run_line",
  "PpuWindows_Calc" => "window_state",
  "PpuMosaicOffset" => "draw_dots",
  "PpuWindows_Clear" => "run_line",
  "for" => "run_line",
  "ppu_free" => "default",
  "ppu_getPixelForBgLayer" => "bg_pixel",
  "ppu_getPixelForMode7" => "mode7_pixel",
  "ppu_init" => "new",
  "spc_adc" => "add",
  "spc_adcm" => "alum",
  "spc_adrAbs" => "abs",
  "spc_adrAbsBit" => "abit",
  "spc_adrAbx" => "abx",
  "spc_adrAby" => "aby",
  "spc_adrDp" => "dp",
  "spc_adrDpDp" => "dpdp",
  "spc_adrDpWord" => "dpw",
  "spc_adrDpx" => "dpx",
  "spc_adrDpy" => "dpy",
  "spc_adrIdx" => "idx",
  "spc_adrIdy" => "idy",
  "spc_adrImm" => "imm",
  "spc_adrInd" => "ind",
  "spc_adrIndInd" => "ii",
  "spc_adrIndP" => "indp",
  "spc_and" => "alua",
  "spc_andm" => "alum",
  "spc_asl" => "shift",
  "spc_cmp" => "cmpreg",
  "spc_cmpm" => "alum",
  "spc_cmpx" => "cmpreg",
  "spc_cmpy" => "cmpreg",
  "spc_dec" => "incm",
  "spc_doOpcode" => "run_opcode",
  "spc_eor" => "alua",
  "spc_eorm" => "alum",
  "spc_free" => "default",
  "spc_inc" => "incm",
  "spc_init" => "new",
  "spc_lsr" => "shift",
  "spc_mov" => "load",
  "spc_movs" => "store",
  "spc_movsx" => "store",
  "spc_movsy" => "store",
  "spc_movx" => "load",
  "spc_movy" => "load",
  "spc_or" => "alua",
  "spc_orm" => "alum",
  "spc_pullByte" => "pull",
  "spc_pullWord" => "pullw",
  "spc_pushByte" => "push",
  "spc_pushWord" => "pushw",
  "spc_readOpcode" => "ro",
  "spc_readOpcodeWord" => "row",
  "spc_readWord" => "rw",
  "spc_rol" => "shift",
  "spc_ror" => "shift",
  "spc_sbc" => "add",
  "spc_sbcm" => "alum",
  "spc_setZN" => "zn",
  "spc_writeWord" => "ww",
  "snes_cpuRead" => "read",
  "snes_free" => "default",
  "snes_getAccessTime" => "read",
  "snes_init" => "new",
  "snes_printCpuLine" => "run_cpu_opcode",
  "snes_readReg" => "read_register",
  "snes_rread" => "read_raw",
  "snes_writeReg" => "write_register",
  "readHeader" => "read",
  "Asl" => "port_start_new_sound",
  "CalcTremolo" => "chan_handle_tick",
  "Chan_DoAnyFade" => "fade",
  # The C-only debug comparator is behind WITH_SPC_PLAYER_DEBUGGING=0; Rust's
  # executable differential verifier supersedes it for active builds.
  "CompareSpcImpls" => "copy_variables_to_ram",
  "HandleTremolo" => "chan_handle_tick",
  "Interrupt_Reset" => "initialize",
  "Not_Implemented" => "chan_handle_tick",
  "Port2_AllocateChan" => "allocate_sfx_channel",
  "Port2_HandleCmd" => "port_handle_cmd",
  "Port2_StartNewSound" => "port_start_new_sound",
  "Port3_AllocateChan" => "allocate_sfx_channel",
  "Port3_HandleCmd" => "port_handle_cmd",
  "Port3_StartNewSound" => "port_start_new_sound",
  "RunAudioPlayer" => "generate_samples",
  "SpcPlayer_Create" => "new",
  # The recorder's LogWriter owns the original 255-extension append loop.
  "ByteArray_AppendVl" => "variable_length",
  "EmuSyncMemoryRegion" => "import_canonical_state",
  "EmuSynchronizeWholeState" => "canonical_state",
  "IncrementCrystalCountdown" => "next",
  "InputStateReadFromFile" => "read_next_replay_state",
  "ReadFromFile" => "decode_state_file",
  "SaveLoadSlot" => "save_slot_path",
  "SimpleHdma_GetPtr" => "resolve_hdma_pointer",
  "SimpleHdma_Init" => "from_channel",
  "StateRecoderMultiPatch_Init" => "new",
  "StateRecorder_Init" => "default",
  "StateRecorder_Load" => "decode_state_file",
  "StateRecorder_RecordCmd" => "record_command",
  "StateRecorder_RecordPatchByte" => "record_patch",
  "StateRecorder_Save" => "encode_state_file",
  "ZeldaReadSram" => "read_sram",
  "ZeldaRunGameLoop" => "run_steps",
  "ZeldaSetupEmuCallbacks" => "step_integrated_raw",
  "ZeldaWriteSram" => "write_sram",
  "loadFunc" => "decode_state_file",
  "saveFunc" => "encode_state_file",
  "zelda_ppu_write" => "write",
  "zelda_ppu_write_word" => "write",
  "EmuInitialize" => "spawn",
  "EmuRunFrameWithCompare" => "step",
  "GetCartRamPtr" => "canonical_state",
  "GetPtr" => "region",
  "HookedFunctionRts" => "run_opcode",
  "MakeMySnapshot" => "canonical_state",
  "MakeSnapshot" => "encode",
  "PatchRom" => "write",
  "PatchRomArray" => "write",
  "PatchRomBP" => "write",
  "PatchRomByte" => "write",
  "PatchRomWord" => "write",
  "RestoreMySnapshot" => "import_canonical_state",
  "RestoreSnapshot" => "parse",
  "RomByte" => "read",
  "RunEmulatedFunc" => "run_opcode",
  "RunEmulatedFuncSilent" => "run_opcode",
  "RunEmulatedSnesFrame" => "step",
  "RunOrigAsmCodeOneLoop" => "step",
  "VerifySnapshotsEq" => "first_difference",
  "DrawPpuFrameWithPerf" => "draw",
  "FindInAssetArray" => "bytes",
  "HandleCommand_Locked" => "handle_command",
  "HandleGamepadAxisInput" => "handle_stick_axis",
  "HandleGamepadInput" => "handle_gamepad_button",
  "LoadAssets" => "load_asset_bundle",
  "LoadLinkGraphics" => "parse_link_graphics",
  "LoadRom" => "load_rom",
  "RemapSdlButton" => "find_command_for_sdl_key",
  "SwitchDirectory" => "find_project_directory",
}.freeze

def normalized(name)
  name.downcase.delete("_")
end

# The engine and quests do not use the console's vocabulary. Each hardware word
# has one fixed replacement, so a renamed function still pairs with its C name.
PLAIN_WORDS = {
  "oam" => "cel", "vram" => "canvas", "hdma" => "raster", "dma" => "transfer",
  "nmi" => "refresh", "wram" => "memory", "sram" => "save_file", "cgram" => "palette",
  "ppu" => "display"
}.freeze

def plain(name)
  words = name.scan(/[A-Z]+(?![a-z])|[A-Z]?[a-z0-9]+|[A-Z]|_/)
  words.map { |word| PLAIN_WORDS.fetch(word.downcase, word) }.join
end

def translated_name?(c_name, rust_names)
  reviewed = EQUIVALENT_NAMES[c_name]
  return true if reviewed && (rust_names & [reviewed, plain(reviewed)]).any?

  [c_name, plain(c_name)].uniq.any? { |name| paired_name?(normalized(name), rust_names) }
end

def paired_name?(c, rust_names)
  rust_names.any? do |rust_name|
    r = normalized(rust_name)
    # The C SNES core uses a translation-unit prefix for methods whose Rust
    # receiver already supplies that namespace (`cpu_adc` -> `Cpu::adc`).
    # This is an exact namespace abstraction, not fuzzy name acceptance.
    variants = [c]
    %w[apu cart cpu dma dsp input ppu snes spc].each do |prefix|
      variants << c.delete_prefix(prefix) if c.start_with?(prefix) && c.length > prefix.length
    end
    variants.any? do |variant|
      variant == r || (r.length >= 5 && (variant.end_with?(r) || r.end_with?(variant)))
    end
  end
end

def c_functions(path)
  output = IO.popen(["ctags", "-x", path], &:read)
  raise "ctags failed for #{path}" unless $?.success?

  output.lines.each_with_object([]) do |line, functions|
    fields = line.split(nil, 4)
    if fields.length == 4 && fields[3].include?("{") && !fields[3].include?("#define")
      functions << fields[0]
    end
  end
end

# A file and the files it is split into, in the folder of the same name.
def with_parts(path)
  parts = Dir["#{path.delete_suffix('/mod.rs').delete_suffix('.rs')}/**/*.rs"]
  ([path] + parts.reject { |part| part.match?(/tests?\.rs\z|frozen/) }).uniq
end

def rust_functions(paths)
  paths.flat_map { |path| with_parts(path) }.flat_map do |path|
    next [] unless File.file?(path)

    File.read(path).scan(/(?:pub\s+)?(?:const\s+)?fn\s+([A-Za-z_][A-Za-z0-9_]*)/).flatten
  end
end

total = 0
translated = 0
all_missing = {}

Dir.chdir(ROOT) do
  PAIRS.each do |c_path, rust_paths|
    source = c_functions(c_path)
    rust = rust_functions(rust_paths)
    missing = source.reject { |name| translated_name?(name, rust) }
    total += source.length
    translated += source.length - missing.length
    all_missing[c_path] = missing unless missing.empty?
    puts format("%-24s %4d/%-4d missing %d", c_path, source.length - missing.length, source.length, missing.length)
  end
end

puts format("TOTAL                    %4d/%-4d missing %d", translated, total, total - translated)
if ARGV.include?("--list")
  all_missing.each do |path, names|
    puts "\n#{path}:"
    names.each { |name| puts "  #{name}" }
  end
end

exit(all_missing.empty? ? 0 : 1)
