//! Story modules of `c/src/misc.c`.
//!
//! Operations owned by other modules are exposed through [`MiscHooks`].
use crate::fields::{self as at, Field};
pub use crate::frame_support::{
    ancilla_sfx2_near, ancilla_sfx3_near, calculate_sfx_pan, calculate_sfx_pan_arbitrary,
    get_random_number, link_calculate_sfx_pan, main_show_text_message, refresh_prepare_sprites,
    src_ptr,
};
use crate::game::Game;
use crate::story_state::StoryAccess;

pub use z3_engine::misc::*;
pub fn sound_load_intro_song_bank<H: MiscHooks>(r: &mut Game<'_>, hooks: &mut H) {
    hooks.load_song_bank(r, 0);
}
pub fn load_credits_songs<H: MiscHooks>(r: &mut Game<'_>, hooks: &mut H) {
    hooks.load_song_bank(r, 2);
}

pub fn module_unknown0() {
    panic!("C Module_Unknown0 assertion");
}
pub fn module_unknown1() {
    panic!("C Module_Unknown1 assertion");
}

fn kill_agahnim_load_music<H: MiscHooks>(r: &mut Game<'_>, hooks: &mut H) {
    r.set_u8(at::HOLD_SCREEN_UPDATES, 0);
    inc8(r, at::OVERWORLD_MAP_STATE);
    inc8(r, at::SUBMODULE_INDEX);
    hooks.call(r, MiscCall::LoadOwMusicIfNeeded);
}
fn kill_agahnim_init<H: MiscHooks>(r: &mut Game<'_>, hooks: &mut H) {
    r.set_u8(at::MUSIC_CONTROL, 8);
    r.set_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS, 8);
    hooks.call(r, MiscCall::InitializeMirrorRaster);
    r.set_u8(at::OVERWORLD_MAP_STATE, 0);
    hooks.call(r, MiscCall::PaletteWhiteFilter);
    hooks.call(r, MiscCall::OverworldLoadGfx);
    inc8(r, at::SUBMODULE_INDEX);
    r.set_u8(at::LINK_PLAYER_HANDLER_STATE, 20);
    r.set_u16(at::BG1_X_OFFSET, 0);
    r.set_u16(at::BG1_Y_OFFSET, 0);
    r.set_u16(at::DUNG_SAVEGAME_STATE_BITS, 0);
    r.set_u16(at::LINK_Y_VEL, 0);
    r.set_u16(at::MAIN_PALETTE_BUFFER, 0x7fff);
    r.set_u16(at::MAIN_PALETTE_BUFFER + 64, 0x7fff);
    hooks.call(r, MiscCall::TerminateInteractives(0));
    hooks.call(r, MiscCall::LinkResetProperties);
}
fn kill_agahnim_func2<H: MiscHooks>(r: &mut Game<'_>, hooks: &mut H) {
    r.set_u8(at::RASTER_EFFECTS, 192);
    hooks.call(r, MiscCall::MirrorBuildWaving);
    inc8(r, at::SUBMODULE_INDEX);
    r.set_u8(at::SUBSUBMODULE_INDEX, 0);
}
fn kill_agahnim_func3<H: MiscHooks>(r: &mut Game<'_>, hooks: &mut H) {
    hooks.call(r, MiscCall::MirrorBuildWaving);
    if r.get_u8(at::SUBSUBMODULE_INDEX) != 0 {
        r.set_u8(at::SUBSUBMODULE_INDEX, 0);
        inc8(r, at::SUBMODULE_INDEX);
    }
}
fn kill_agahnim_func4<H: MiscHooks>(r: &mut Game<'_>, hooks: &mut H) {
    hooks.call(r, MiscCall::MirrorBuildDewaving);
    if r.get_u8(at::SUBSUBMODULE_INDEX) != 0 {
        r.set_u8(at::SUBSUBMODULE_INDEX, 0);
        inc8(r, at::SUBMODULE_INDEX);
    }
}
fn kill_agahnim_func5<H: MiscHooks>(r: &mut Game<'_>, hooks: &mut H) {
    hooks.call(r, MiscCall::LineEffect(crate::screen::LineEffect::Iris));
    for i in 0..240 {
        r.set_u16(at::RASTER_LINES + i * 2, 0xff00);
    }
    r.set_u16(at::PALETTE_FILTER_COUNTDOWN, 0);
    r.set_u16(at::DARKENING_OR_LIGHTENING_SCREEN, 0);
    r.set_u16(at::DIALOGUE_MESSAGE_INDEX, 0x35);
    main_show_text_message(r);
    hooks.call(r, MiscCall::ReloadSheets);
    hooks.call(r, MiscCall::HudRebuildIndoor);
    r.set_u8(at::RASTER_EFFECTS, 0x80);
    r.set_u8(at::MAIN_MODULE_INDEX, 21);
    r.set_u8(at::SUBMODULE_INDEX, 6);
    r.set_u8(at::SUBSUBMODULE_INDEX, 24);
}
fn kill_agahnim_func6(r: &mut Game<'_>) {
    let v = r.get_u8(at::SUBSUBMODULE_INDEX).wrapping_sub(1);
    r.set_u8(at::SUBSUBMODULE_INDEX, v);
    if v == 0 {
        inc8(r, at::SUBMODULE_INDEX);
        r.set_u8(at::SOUND_EFFECT_AMBIENT, 9);
    }
}
fn kill_agahnim_func7<H: MiscHooks>(r: &mut Game<'_>, hooks: &mut H) {
    hooks.call(r, MiscCall::RenderText);
    if r.get_u8(at::SUBMODULE_INDEX) == 0 {
        r.set_u8(at::OVERWORLD_MAP_STATE, 0);
        r.set_u8(at::SOUND_EFFECT_AMBIENT, 5);
        if r.get_u8(at::LINK_ITEM_MOON_PEARL) == 0 {
            r.set_u16(at::DIALOGUE_MESSAGE_INDEX, 0x36);
            main_show_text_message(r);
            r.set_u8(at::SOUND_EFFECT_AMBIENT, 0);
            r.set_u8(at::MAIN_MODULE_INDEX, 21);
            r.set_u8(at::SUBMODULE_INDEX, 8);
        } else {
            r.set_u8(at::SUBMODULE_INDEX, 9);
        }
    }
}
fn kill_agahnim_func8<H: MiscHooks>(r: &mut Game<'_>, hooks: &mut H) {
    hooks.call(r, MiscCall::RenderText);
    if r.get_u8(at::SUBMODULE_INDEX) == 0 {
        r.set_u8(at::SUBSUBMODULE_INDEX, 32);
        r.set_u8(at::SUBMODULE_INDEX, 12);
    }
}
fn kill_agahnim_func12<H: MiscHooks>(r: &mut Game<'_>, hooks: &mut H) {
    let v = r.get_u8(at::SUBSUBMODULE_INDEX).wrapping_sub(1);
    r.set_u8(at::SUBSUBMODULE_INDEX, v);
    if v != 0 {
        return;
    }
    hooks.call(r, MiscCall::ResetAncillaCutscene);
    hooks.call(r, MiscCall::OverworldSetSongList);
    r.set_u8(
        at::SAVE_OW_EVENT_INFO + 0x1b,
        r.get_u8(at::SAVE_OW_EVENT_INFO + 0x1b) | 32,
    );
    r.set_u8(at::CUR_PALACE_INDEX_X2, 255);
    r.set_u8(at::SUBMODULE_INDEX, 0);
    r.set_u8(at::OVERWORLD_MAP_STATE, 0);
    r.set_u8(at::HOLD_SCREEN_UPDATES, 0);
    r.set_u8(at::MAIN_MODULE_INDEX, 9);
    r.set_u8(at::FRONT_SCROLL_Y, 0);
    r.set_u8(
        at::MUSIC_CONTROL,
        if r.get_u8(at::LINK_ITEM_MOON_PEARL) != 0 {
            9
        } else {
            4
        },
    );
    r.story_mut().map_marker = 6;
}

pub fn module15_mirror_warp_from_aga<H: MiscHooks>(r: &mut Game<'_>, hooks: &mut H) {
    match r.get_u8(at::SUBMODULE_INDEX) {
        0 => kill_agahnim_load_music(r, hooks),
        1 => kill_agahnim_init(r, hooks),
        2 => kill_agahnim_func2(r, hooks),
        3 => kill_agahnim_func3(r, hooks),
        4 => kill_agahnim_func4(r, hooks),
        5 => kill_agahnim_func5(r, hooks),
        6 => kill_agahnim_func6(r),
        7 => kill_agahnim_func7(r, hooks),
        8 => kill_agahnim_func8(r, hooks),
        9 => boss_victory_heal(r, hooks),
        10 => dungeon_start_victory_spin(r, hooks),
        11 => dungeon_run_victory_spin(r, hooks),
        12 => kill_agahnim_func12(r, hooks),
        _ => panic!("Agahnim state"),
    }
    let sub = r.get_u8(at::SUBMODULE_INDEX);
    if !(2..5).contains(&sub) {
        hooks.call(r, MiscCall::SpriteMain);
        hooks.call(r, MiscCall::LinkCelMain);
    }
}

pub fn triforce_room_link_approach_triforce(r: &mut Game<'_>) {
    let y = r.get_u16(at::LINK_Y_COORD) as u8;
    if y < 152 {
        r.set_u8(at::LINK_ANIMATION_STEPS, 0);
        r.set_u8(at::LINK_DIRECTION, 0);
        r.set_u8(at::LINK_DIRECTION_LAST, 0);
        let t = r.get_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK).wrapping_sub(1);
        r.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, t);
        if t == 0 {
            r.set_u8(at::LINK_POSE_FOR_ITEM, 2);
            inc8(r, at::SUBSUBMODULE_INDEX);
        }
    } else {
        if y < 169 {
            r.set_u8(at::LINK_SPEED_SETTING, 0x14);
        }
        r.set_u8(at::LINK_DIRECTION, 8);
        r.set_u8(at::LINK_DIRECTION_LAST, 8);
        r.set_u8(at::LINK_DIRECTION_FACING, 0);
        r.set_u8(at::LINK_DELAY_TIMER_SPIN_ATTACK, 64);
    }
}

fn inc8(r: &mut Game<'_>, address: Field) {
    r.set_u8(address, r.get_u8(address).wrapping_add(1));
}
