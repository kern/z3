//! Shared parts of `c/src/misc.c`: loading, torches, sounds, victories, receipts.
//!
//! Operations owned by other modules are exposed through [`MiscHooks`].
use crate::fields::{self as at, Field};
pub use crate::frame_support::{
    ancilla_sfx2_near, ancilla_sfx3_near, calculate_sfx_pan, calculate_sfx_pan_arbitrary,
    get_random_number, link_calculate_sfx_pan, main_show_text_message, refresh_prepare_sprites,
    src_ptr,
};
use crate::game::Game;
use crate::inventory_receipt::{InventoryAccess, InventoryTarget, ReceiptItem, new_item};
use crate::quest::Celebration;
use crate::sound::{SoundPort, SoundRequest};

pub const RECEIVE_ITEM_TAB1: [u8; 76] = [
    0, 0, 0, 0, 0, 2, 2, 0, 0, 0, 0, 0, 0, 2, 2, 2, 2, 2, 2, 0, 2, 0, 2, 2, 0, 2, 2, 2, 2, 2, 2, 2,
    2, 2, 2, 2, 0, 2, 2, 2, 2, 2, 0, 2, 2, 2, 2, 2, 2, 2, 2, 2, 0, 0, 0, 2, 2, 2, 2, 2, 2, 2, 2, 2,
    2, 2, 0, 0, 2, 0, 2, 2, 2, 0, 2, 2,
];
const RECEIVE_ITEM_TAB2: [i8; 76] = [
    -5, -5, -5, -5, -5, -4, -4, -5, -5, -4, -4, -4, -2, -4, -4, -4, -4, -4, -4, -4, -4, -4, -4, -4,
    -4, -4, -4, -4, -4, -4, -4, -4, -4, -4, -4, -5, -4, -4, -4, -4, -4, -4, -2, -4, -4, -4, -4, -4,
    -4, -4, -4, -4, -2, -2, -2, -4, -4, -4, -4, -4, -4, -4, -4, -4, -4, -4, -2, -2, -4, -2, -4, -4,
    -4, -5, -4, -4,
];
const RECEIVE_ITEM_TAB3: [u8; 76] = [
    4, 4, 4, 4, 4, 0, 0, 4, 4, 4, 4, 4, 5, 0, 0, 0, 0, 0, 0, 4, 0, 4, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4, 4, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 4, 4, 0, 4, 0, 0, 0, 4, 0, 0,
];
pub const RECEIVE_ITEM_GFX: [u8; 76] = [
    6, 0x18, 0x18, 0x18, 0x2d, 0x20, 0x2e, 9, 9, 0xa, 8, 5, 0x10, 0xb, 0x2c, 0x1b, 0x1a, 0x1c,
    0x14, 0x19, 0xc, 7, 0x1d, 0x2f, 7, 0x15, 0x12, 0xd, 0xd, 0xe, 0x11, 0x17, 0x28, 0x27, 4, 4,
    0xf, 0x16, 3, 0x13, 1, 0x1e, 0x10, 0, 0, 0, 0, 0, 0, 0x30, 0x22, 0x21, 0x24, 0x24, 0x24, 0x23,
    0x23, 0x23, 0x29, 0x2a, 0x2c, 0x2b, 3, 3, 0x34, 0x35, 0x31, 0x33, 2, 0x32, 0x36, 0x37, 0x2c, 6,
    0xc, 0x38,
];
const LIT_TORCH_COLORS: [u8; 4] = [31, 8, 4, 0];
const DUNGEON_DEFAULT_ATTR: [u8; 384] = [
    1, 1, 1, 0, 2, 1, 2, 0, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 0, 0, 1, 0, 0, 2, 0, 0, 2, 2, 2, 2, 2,
    2, 2, 2, 2, 1, 1, 1, 2, 2, 2, 2, 2, 1, 1, 0, 0, 2, 2, 2, 2, 2, 2, 1, 2, 2, 2, 2, 2, 1, 1, 0, 0,
    0, 0, 0, 0x2a, 1, 0x20, 1, 1, 4, 1, 1, 0x18, 1, 2, 0x1c, 1, 0x28, 0x28, 0x2a, 0x2a, 1, 2, 1, 1,
    4, 0, 0, 0, 0x28, 1, 0xa, 0, 1, 1, 0xc, 0xc, 2, 2, 2, 2, 0x28, 0x2a, 0x20, 0x20, 0x20, 2, 8, 0,
    4, 4, 1, 1, 1, 2, 2, 2, 0, 0, 0x20, 0x20, 0, 2, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0x18, 0x10, 0x10, 1, 1, 1, 1, 1, 4, 4, 4, 4, 4, 4, 1, 2, 2,
    0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0x62, 0x62, 0, 0, 0x24, 0x24, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x62, 0x62, 0x27, 2, 2, 2,
    0x27, 0x27, 1, 0, 0, 0, 0, 0x24, 0, 0, 0, 0, 0x27, 0x27, 0x27, 0x27, 0x27, 0x10, 2, 1, 0, 0, 0,
    0x24, 0, 0, 0, 0, 0x27, 2, 2, 2, 0x27, 0x27, 0x27, 0x27, 2, 2, 2, 0x24, 0, 0, 0, 0, 0x27, 0x27,
    0x27, 0x27, 0x27, 0x20, 2, 2, 1, 2, 2, 0x23, 2, 0, 0, 0, 0x27, 0x27, 0x27, 0x27, 0x27, 0x20, 2,
    0x27, 2, 0x54, 0, 0, 0x27, 2, 2, 2, 0x27, 0x27, 0x27, 0x27, 0x27, 0x27, 2, 0x27, 2, 0x54, 0, 0,
    0x27, 2, 2, 2, 0x27, 0x27, 0, 0x27, 0x60, 0x60, 1, 1, 1, 1, 2, 2, 0xd, 0, 0, 0x4b, 0x67, 0x67,
    0x67, 0x67, 0x66, 0x66, 0x66, 0x66, 0, 0, 0x20, 0x20, 0x20, 0x20, 0x20, 0x20, 0x27, 0x63, 0x27,
    0x55, 0x55, 1, 0x44, 0, 1, 0x20, 2, 2, 0x1c, 0x3a, 0x3b, 0, 0x27, 0x63, 0x27, 0x53, 0x53, 1,
    0x44, 1, 0xd, 0, 0, 0, 9, 9, 9, 9,
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MiscCall {
    /// Only the frozen receipt reference still makes this call.
    #[cfg(test)]
    MsCutscene(u8, u8),
    HudSearchEquipped,
    HudRebuild,
    HudUpdateEquipped,
    ModulePreDungeon,
    LoadOwMusicIfNeeded,
    InitializeMirrorRaster,
    PaletteWhiteFilter,
    OverworldLoadGfx,
    TerminateInteractives(u8),
    LinkResetProperties,
    MirrorBuildWaving,
    MirrorBuildDewaving,
    LineEffect(crate::screen::LineEffect),
    ReloadSheets,
    HudRebuildIndoor,
    RenderText,
    ResetAncillaCutscene,
    OverworldSetSongList,
    SpriteMain,
    LinkCelMain,
    DungeonResetTorchAndPlayer,
    HudRefillLogic,
    LinkAnimateVictorySpin,
    AddVictorySpin,
    LinkMain,
    DungeonPrepExitSpotlight,
    SpotlightConfigure,
    PaletteRevertSwap,
    OpenSpotlightNext2,
    EnableForceBlank,
    EraseTileMaps,
    LoadDefaultGraphics,
    SpriteLoadGraphicsProperties,
    DecompressSword,
    DecompressShield,
    LinkInitialize,
    LoadFollowerGraphics,
    DungeonLoadPalettes,
    PaletteUpdateGloves,
    RefreshIcon,
    CapePoof(u8, u8),
    PaletteLoadShield,
    PaletteLoadSword,
    DecodeAnimatedTile(u8),
    SaveDungeonKeys,
    FlagRoomQuadrants,
    SpriteResetAll,
    ResetAfterDeath(u8),
    DeathFunc15(bool),
}

pub trait MiscHooks {
    fn call(&mut self, game: &mut Game<'_>, call: MiscCall);
    fn route_main_module(&mut self, game: &mut Game<'_>, module: u8);
    fn load_song_bank(&mut self, game: &mut Game<'_>, bank: u8);
    fn predefined_tile_word(&self, word_index: usize) -> u16;
    fn refill_magic(&mut self, game: &mut Game<'_>) -> bool;
    fn refill_health(&mut self, game: &mut Game<'_>) -> bool;
    /// Starts a scene for an item just received; false when there is none.
    fn begin_receipt_scene(&mut self, _game: &mut Game<'_>, _slot: usize, _item: u8) -> bool {
        false
    }
    fn add_ancilla(&mut self, game: &mut Game<'_>, kind: u8, arg: u8) -> i32;
    fn set_ancilla_xy(&mut self, game: &mut Game<'_>, ancilla: usize, x: u16, y: u16);
    fn sprite_x(&self, game: &Game<'_>, sprite: usize) -> u16;
    fn dungeon_item_tile_action(&mut self, game: &mut Game<'_>, x: u16, y: u16) -> u8;
    fn overworld_item_tile_action(&mut self, game: &mut Game<'_>, x: u16, y: u16) -> u8;
}

#[must_use]
pub fn sprite_calculate_sfx_pan<H: MiscHooks>(r: &Game<'_>, hooks: &H, k: usize) -> u8 {
    calculate_sfx_pan(r, hooks.sprite_x(r, k))
}

pub fn sprite_sfx1_with_pan<H: MiscHooks>(r: &mut Game<'_>, hooks: &H, k: usize, a: u8) {
    SoundPort::Ambient.queue_if_idle_with(r, |game| {
        SoundRequest::at_world_x(game, a, hooks.sprite_x(game, k))
    });
}

pub fn sprite_sfx2_with_pan<H: MiscHooks>(r: &mut Game<'_>, hooks: &H, k: usize, a: u8) {
    SoundPort::EffectsA.queue_if_idle_with(r, |game| {
        SoundRequest::at_world_x(game, a, hooks.sprite_x(game, k))
    });
}

pub fn sprite_sfx3_with_pan<H: MiscHooks>(r: &mut Game<'_>, hooks: &H, k: usize, a: u8) {
    SoundPort::EffectsB.queue_if_idle_with(r, |game| {
        SoundRequest::at_world_x(game, a, hooks.sprite_x(game, k))
    });
}

pub fn item_receipt_give_bottled_item(r: &mut Game<'_>, item: u8) {
    crate::inventory_receipt::give_bottled_receipt(r, item);
}

pub fn handle_item_tile_action_overworld<H: MiscHooks>(
    r: &mut Game<'_>,
    hooks: &mut H,
    x: u16,
    y: u16,
) -> u8 {
    if r.get_u8(at::PLAYER_IS_INDOORS) != 0 {
        hooks.dungeon_item_tile_action(r, x, y)
    } else {
        hooks.overworld_item_tile_action(r, x, y)
    }
}

pub fn dungeon_prep_overlay_transfer_watergate(
    r: &mut Game<'_>,
    mut dst: usize,
    mut r8: u16,
    r6: u16,
    loops: usize,
) -> usize {
    for _ in 0..loops {
        let x = usize::from(r8 >> 1);
        let values = [
            (r8 & 0x40) << 4 | (r8 & 0x303f) >> 1 | (r8 & 0xf80) >> 2,
            r6,
            r.get_u16(at::DUNG_BG2 + x * 2),
            r.get_u16(at::DUNG_BG2 + (x + if r6 & 1 == 0 { 1 } else { 64 }) * 2),
            r.get_u16(at::DUNG_BG2 + (x + if r6 & 1 == 0 { 2 } else { 128 }) * 2),
            r.get_u16(at::DUNG_BG2 + (x + if r6 & 1 == 0 { 3 } else { 192 }) * 2),
        ];
        for (i, value) in values.into_iter().enumerate() {
            r.set_u16(at::TILE_EDITS_MAP + (dst + i) * 2, value);
        }
        r8 = r8.wrapping_add(if r6 & 1 == 0 { 128 } else { 2 });
        dst += 6;
    }
    r.set_u16(at::TILE_EDITS_MAP + dst * 2, 0xffff);
    dst
}

pub fn dungeon_prep_overlay_transfer_next_prep(r: &mut Game<'_>, dst: usize, r8: u16) -> usize {
    dungeon_prep_overlay_transfer_watergate(r, dst, r8, 0x880 + u16::from((r8 & 0x3f) >= 0x3a), 4)
}

pub fn room_draw_adjust_torch_lighting_change<H: MiscHooks>(
    r: &mut Game<'_>,
    hooks: &H,
    x: u16,
    y: u16,
    r8: u16,
) {
    let src = src_ptr(y);
    let x = usize::from(x >> 1);
    for (off, si) in [(0, 0), (64, 1), (1, 2), (65, 3)] {
        r.set_u16(
            at::DUNG_BG2 + (x + off) * 2,
            hooks.predefined_tile_word(src + si),
        );
    }
    dungeon_prep_overlay_transfer_next_prep(r, 0, r8);
}

pub fn load_overworld_songs<H: MiscHooks>(r: &mut Game<'_>, hooks: &mut H) {
    hooks.load_song_bank(r, 0);
}

pub fn load_dungeon_songs<H: MiscHooks>(r: &mut Game<'_>, hooks: &mut H) {
    hooks.load_song_bank(r, 1);
}

pub fn dungeon_light_torch<H: MiscHooks>(r: &mut Game<'_>, hooks: &H) {
    let selector = r.get_u8(at::TORCH_ATTRIBUTE);
    if selector & 0xf0 != 0xc0 {
        r.set_u8(at::TORCH_ATTRIBUTE, 0);
        return;
    }
    let room = u16::from(r.get_u8(at::DUNGEON_ROOM_INDEX));
    let timer = if r.quest().is_final_arena(room) {
        0x80
    } else {
        0xc0
    };
    let i =
        usize::from(selector & 0xf) + usize::from(r.get_u16(at::DUNG_INDEX_OF_TORCHES_START) >> 1);
    let opos = usize::from(r.get_u16(at::DUNG_OBJECT_POS_IN_OBJDATA + i * 2));
    let mut tilemap = r.get_u16(at::DUNG_OBJECT_TILEMAP_POS + i * 2);
    if tilemap & 0x8000 != 0 {
        return;
    }
    tilemap |= 0x8000;
    r.set_u16(at::DUNG_OBJECT_TILEMAP_POS + i * 2, tilemap);
    // This branch is unreachable for the two timer values selected above, but
    // is retained because it is present in the C routine.
    if timer == 0 {
        r.set_u16(at::DUNG_TORCH_DATA + opos * 2, tilemap);
    }
    let x = tilemap & 0x3fff;
    room_draw_adjust_torch_lighting_change(r, hooks, x, 0xeca, x);
    let pan = calculate_sfx_pan_arbitrary(r, ((x & 0x7f) * 2) as u8);
    r.set_u8(at::SOUND_EFFECT_1, 42 | pan);
    r.set_u8(at::PENDING_TILE_EDITS, 1);
    if r.get_u8(at::DUNG_WANT_LIGHTS_OUT) != 0 {
        let old = r.get_u8(at::DUNG_NUM_LIT_TORCHES);
        r.set_u8(at::DUNG_NUM_LIT_TORCHES, old.wrapping_add(1));
        if old < 3 {
            r.set_u8(at::BLEND_LAYERS, 0);
            r.set_u8(
                at::OVERWORLD_FIXED_COLOR_PLUSMINUS,
                LIT_TORCH_COLORS[usize::from(old.wrapping_add(1))],
            );
            r.set_u8(at::SUBMODULE_INDEX, 10);
            r.set_u8(at::SUBSUBMODULE_INDEX, 0);
        }
    }
    r.set_u8(at::DUNG_TORCH_TIMERS + usize::from(selector & 0xf), timer);
    r.set_u8(at::TORCH_ATTRIBUTE, 0);
}

pub fn init_load_default_tile_attr(r: &mut Game<'_>) {
    for (i, &v) in DUNGEON_DEFAULT_ATTR[..0x140].iter().enumerate() {
        r.set_u8(at::ATTRIBUTES_FOR_TILE + i, v);
    }
    for (i, &v) in DUNGEON_DEFAULT_ATTR[0x140..].iter().enumerate() {
        r.set_u8(at::ATTRIBUTES_FOR_TILE + 0x1c0 + i, v);
    }
}

pub fn load_dungeon_room_rebuild_hud<H: MiscHooks>(r: &mut Game<'_>, hooks: &mut H) {
    r.set_u8(at::MOSAIC_LEVEL, 0);
    r.set_u8(at::MOSAIC, 7);
    for call in [
        MiscCall::HudSearchEquipped,
        MiscCall::HudRebuild,
        MiscCall::HudUpdateEquipped,
        MiscCall::ModulePreDungeon,
    ] {
        hooks.call(r, call);
    }
}

pub fn module05_load_file<H: MiscHooks>(r: &mut Game<'_>, hooks: &mut H) {
    hooks.call(r, MiscCall::EnableForceBlank);
    r.set_u8(at::OVERWORLD_MAP_STATE, 0);
    r.set_u8(at::DUNG_UNK6, 0);
    for a in [
        at::FOLLOWER_MARK,
        at::DRAW_STATE,
        at::FOLLOWER_VAR5,
        at::LIFT_BLOCKED,
        at::FLUTE_BIRD_INDOORS,
    ] {
        r.set_u8(a, 0);
    }
    for call in [
        MiscCall::EraseTileMaps,
        MiscCall::LoadDefaultGraphics,
        MiscCall::SpriteLoadGraphicsProperties,
    ] {
        hooks.call(r, call);
    }
    init_load_default_tile_attr(r);
    hooks.call(r, MiscCall::DecompressSword);
    hooks.call(r, MiscCall::DecompressShield);
    hooks.call(r, MiscCall::LinkInitialize);
    hooks.call(r, MiscCall::LoadFollowerGraphics);
    for i in 0..4 {
        r.set_u8(at::SPRITE_GFX_SUBSET_0 + i, 70);
    }
    r.set_u16(at::FOLLOWER_MESSAGE_TIMER, 0x200);
    r.set_u8(at::SPLIT_LINE, 48);
    if r.world_state().world != 0 {
        if r.get_u8(at::PLAYER_IS_INDOORS) != 0 {
            load_dungeon_room_rebuild_hud(r, hooks);
            return;
        }
        for call in [
            MiscCall::HudSearchEquipped,
            MiscCall::HudRebuild,
            MiscCall::HudUpdateEquipped,
        ] {
            hooks.call(r, call);
        }
        r.set_u8(at::DEATH_VAR5, 0);
        r.set_u16(at::DUNGEON_ROOM_INDEX, r.quest().second_world_room());
        r.set_u8(at::MAIN_MODULE_INDEX, 8);
        r.set_u8(at::SUBMODULE_INDEX, 0);
        r.set_u8(at::SUBSUBMODULE_INDEX, 0);
        r.set_u8(at::DEATH_VAR4, 0);
    } else {
        let died = r.get_u8(at::DEATH_VAR5) != 0 && r.get_u8(at::DEATH_VAR4) == 0;
        let question = r.quest().start_choice_message(r.memory());
        let Some(question) = question.filter(|_| r.get_u8(at::MOSAIC_LEVEL) == 0 && !died) else {
            load_dungeon_room_rebuild_hud(r, hooks);
            return;
        };
        r.set_u16(at::DIALOGUE_MESSAGE_INDEX, question);
        main_show_text_message(r);
        hooks.call(r, MiscCall::DungeonLoadPalettes);
        r.set_u8(at::BRIGHTNESS, 15);
        r.set_u8(at::VISIBLE_LAYERS, 4);
        r.set_u8(at::BLEND_LAYERS, 0);
        r.set_u8(at::MAIN_MODULE_INDEX, 27);
    }
}

pub fn boss_victory_heal<H: MiscHooks>(r: &mut Game<'_>, hooks: &mut H) {
    if !hooks.refill_magic(r) {
        inc8(r, at::OVERWORLD_MAP_STATE);
    }
    if !hooks.refill_health(r) {
        inc8(r, at::OVERWORLD_MAP_STATE);
    }
    if r.get_u8(at::OVERWORLD_MAP_STATE) == 0 {
        r.set_u8(at::BUTTON_MASK_B_Y, r.get_u8(at::BUTTON_MASK_B_Y) & !0x40);
        hooks.call(r, MiscCall::DungeonResetTorchAndPlayer);
        r.set_u8(at::LINK_DIRECTION_FACING, 2);
        r.set_u8(at::LINK_DIRECTION_LAST, 4);
        inc8(r, at::HUD_CHANGED);
        inc8(r, at::SUBMODULE_INDEX);
        r.set_u8(at::SUBSUBMODULE_INDEX, 16);
        inc8(r, at::FLAG_IS_LINK_IMMOBILIZED);
    }
    r.set_u8(at::OVERWORLD_MAP_STATE, 0);
    hooks.call(r, MiscCall::HudRefillLogic);
}

pub fn dungeon_start_victory_spin<H: MiscHooks>(r: &mut Game<'_>, hooks: &mut H) {
    let v = r.get_u8(at::SUBSUBMODULE_INDEX).wrapping_sub(1);
    r.set_u8(at::SUBSUBMODULE_INDEX, v);
    if v != 0 {
        return;
    }
    r.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 0);
    r.set_u8(at::LINK_DIRECTION_FACING, 2);
    hooks.call(r, MiscCall::LinkAnimateVictorySpin);
    hooks.call(r, MiscCall::TerminateInteractives(0));
    hooks.call(r, MiscCall::AddVictorySpin);
    inc8(r, at::SUBMODULE_INDEX);
}

pub fn dungeon_run_victory_spin<H: MiscHooks>(r: &mut Game<'_>, hooks: &mut H) {
    hooks.call(r, MiscCall::LinkMain);
    if r.get_u8(at::LINK_PLAYER_HANDLER_STATE) != 0 {
        return;
    }
    if r.get_u8(at::LINK_SWORD_TYPE).wrapping_add(1) & 0xfe != 0 {
        r.set_u8(at::SOUND_EFFECT_1, 0x2c);
    }
    r.set_u8(at::LINK_FORCE_HOLD_SWORD_UP, 1);
    r.set_u8(at::SUBSUBMODULE_INDEX, 32);
    inc8(r, at::SUBMODULE_INDEX);
}

pub fn dungeon_close_victory_spin(r: &mut Game<'_>) {
    let v = r.get_u8(at::SUBSUBMODULE_INDEX).wrapping_sub(1);
    r.set_u8(at::SUBSUBMODULE_INDEX, v);
    if v != 0 {
        return;
    }
    inc8(r, at::SUBMODULE_INDEX);
    r.set_u8(at::LINK_Y_VEL, 0);
    r.set_u8(at::LINK_X_VEL, 0);
    r.set_u8(at::OVERWORLD_FIXED_COLOR_PLUSMINUS, 0);
}

pub fn module13_boss_victory_first_prize<H: MiscHooks>(r: &mut Game<'_>, hooks: &mut H) {
    match r.get_u8(at::SUBMODULE_INDEX) {
        0 => boss_victory_heal(r, hooks),
        1 => dungeon_start_victory_spin(r, hooks),
        2 => dungeon_run_victory_spin(r, hooks),
        3 => dungeon_close_victory_spin(r),
        4 => hooks.call(r, MiscCall::DungeonPrepExitSpotlight),
        5 => hooks.call(r, MiscCall::SpotlightConfigure),
        _ => panic!("boss victory state"),
    }
    hooks.call(r, MiscCall::SpriteMain);
    hooks.call(r, MiscCall::LinkCelMain);
}

pub fn module16_boss_victory_second_prize<H: MiscHooks>(r: &mut Game<'_>, hooks: &mut H) {
    match r.get_u8(at::SUBMODULE_INDEX) {
        0 => boss_victory_heal(r, hooks),
        1 => dungeon_start_victory_spin(r, hooks),
        2 => dungeon_run_victory_spin(r, hooks),
        3 => dungeon_close_victory_spin(r),
        4 => module16_04_fade_and_end(r, hooks),
        _ => {}
    }
    hooks.call(r, MiscCall::SpriteMain);
    hooks.call(r, MiscCall::LinkCelMain);
}

pub fn module16_04_fade_and_end<H: MiscHooks>(r: &mut Game<'_>, hooks: &mut H) {
    let v = r.get_u8(at::BRIGHTNESS).wrapping_sub(1);
    r.set_u8(at::BRIGHTNESS, v);
    if v != 0 {
        return;
    }
    r.set_u16(at::BG1_X_OFFSET, 0);
    r.set_u16(at::BG1_Y_OFFSET, 0);
    r.set_u8(at::LINK_Y_VEL, 0);
    r.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 0);
    hooks.call(r, MiscCall::PaletteRevertSwap);
    r.set_u8(at::LINK_PLAYER_HANDLER_STATE, 0);
    r.set_u8(at::LINK_RECEIVEITEM_INDEX, 0);
    r.set_u8(at::LINK_POSE_FOR_ITEM, 0);
    r.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 0);
    r.set_u8(at::MAIN_MODULE_INDEX, r.get_u8(at::SAVED_MODULE_FOR_MENU));
    r.set_u8(at::SUBMODULE_INDEX, 0);
    r.set_u8(at::SUBSUBMODULE_INDEX, 0);
    hooks.call(r, MiscCall::OpenSpotlightNext2);
}

pub fn ancilla_add_item_receipt<H: MiscHooks>(
    r: &mut Game<'_>,
    hooks: &mut H,
    ain: u8,
    yin: u8,
    chest_pos: i32,
) {
    let ancilla = hooks.add_ancilla(r, ain, yin);
    if ancilla < 0 {
        return;
    }
    let ancilla = ancilla as usize;
    let j = usize::from(r.get_u8(at::LINK_RECEIVEITEM_INDEX));
    let quest = r.quest();
    let prize = quest.celebration(j as u8);
    let is_prize = prize != Celebration::Ordinary;
    r.set_u8(
        at::FLAG_IS_LINK_IMMOBILIZED,
        if prize == Celebration::GrandPrize {
            2
        } else {
            1
        },
    );
    if j == 0 {
        let target = ReceiptItem::from_raw(4).spec().target;
        r.set_inventory_byte(target, ReceiptItem::from_raw(0).spec().initial_value as u8);
    }
    if let Some(item) = new_item(r, j as u8) {
        receive_new_item(r, hooks, ancilla, j as u8, item, chest_pos);
        return;
    }
    let spec = ReceiptItem::from_raw(j as u8).spec();
    let p = spec.target;
    let value = spec.initial_value;
    if value >= 0 {
        r.set_inventory_byte(p, value as u8);
    }

    if matches!(j, 0x4b | 0x1e) {
        r.set_u8(
            at::LINK_ABILITY_FLAGS,
            r.get_u8(at::LINK_ABILITY_FLAGS) | if j == 0x4b { 4 } else { 2 },
        );
    }
    if matches!(j, 0x1b | 0x1c) {
        hooks.call(r, MiscCall::PaletteUpdateGloves);
    } else if p == InventoryTarget::Story {
        if quest.on_story_item(r.bytes_mut(), j as u8) {
            hooks.call(r, MiscCall::RefreshIcon);
        }
        if is_prize {
            inc8(r, at::OVERWORLD_MAP_STATE);
        }
        if prize == Celebration::GrandPrize {
            drop_everything(r, hooks);
        }
    } else if j == 0x22 {
        if r.inventory_byte(p) == 0 {
            r.set_inventory_byte(p, 1);
        }
    } else if matches!(j, 0x25 | 0x32 | 0x33) {
        let shift = r.get_u8(at::CUR_PALACE_INDEX_X2) >> 1;
        // C does this with 32 bits. Outside every palace the shift is larger, for
        // which C has no rule; processors use its lowest five bits.
        let bit = 0x8000_u32.wrapping_shr(u32::from(shift)) as u16;
        r.insert_inventory_dungeon_bits(p, bit);
    } else if j == 0x3e {
        if r.get_u8(at::LINK_STATE_BITS) & 0x80 != 0 {
            r.set_u8(at::LINK_PICKING_THROW_STATE, 2);
        }
    } else {
        let increment = if j == 0x24 {
            Some(1)
        } else if r.get_u8(at::ITEM_RECEIPT_METHOD) != 2 {
            match j {
                0x27 => Some(1),
                0x28 => Some(3),
                0x31 => Some(10),
                _ => None,
            }
        } else {
            None
        };
        if let Some(t) = increment {
            if let Some(amount) = p.amount().filter(|_| r.limits().is_some()) {
                r.add_amount(amount, i64::from(t));
            } else {
                let v = r.inventory_byte(p).wrapping_add(t).min(99);
                r.set_inventory_byte(p, v);
            }
            hooks.call(r, MiscCall::RefreshIcon);
        } else if j == 0x17 {
            r.set_inventory_byte(p, r.inventory_byte(p).wrapping_add(1) & 3);
            r.set_u8(at::SOUND_EFFECT_2, 0x2d | link_calculate_sfx_pan(r));
        } else if quest.receipt_is_scene(j as u8) {
            hooks.call(r, MiscCall::OverworldSetSongList);
        } else {
            item_receipt_give_bottled_item(r, j as u8);
        }
    }

    let mut gfx = RECEIVE_ITEM_GFX[j];
    if gfx == 0xff {
        gfx = 0;
    } else if matches!(gfx, 0x20 | 0x2d | 0x2e) {
        hooks.call(r, MiscCall::DecompressShield);
        hooks.call(r, MiscCall::PaletteLoadShield);
    }
    hooks.call(r, MiscCall::DecodeAnimatedTile(gfx));
    if matches!(gfx, 6 | 0x18) && j != 0 {
        hooks.call(r, MiscCall::DecompressSword);
        hooks.call(r, MiscCall::PaletteLoadSword);
    }
    r.set_u8(at::ANCILLA_ITEM_TO_LINK + ancilla, j as u8);
    r.set_u8(at::ANCILLA_ARR1 + ancilla, 0);
    let scene = hooks.begin_receipt_scene(r, ancilla, j as u8);
    r.set_u8(at::ANCILLA_ARR3 + ancilla, if scene { 2 } else { 9 });
    r.set_u8(at::ANCILLA_ARR4 + ancilla, 5);
    r.set_u8(
        at::ANCILLA_STEP + ancilla,
        r.get_u8(at::ITEM_RECEIPT_METHOD),
    );
    let aux = if is_prize {
        0x68
    } else if j == 0x26 {
        2
    } else if r.get_u8(at::ITEM_RECEIPT_METHOD) != 0 {
        0x38
    } else {
        0x60
    };
    r.set_u8(at::ANCILLA_AUX_TIMER + ancilla, aux);

    let method = r.get_u8(at::ITEM_RECEIPT_METHOD);
    let (x, y) = if method == 1 {
        let y = ((chest_pos & 0x1f80) >> 4)
            + i32::from(r.get_u16(at::DUNG_LOADE_BGOFFS_V_COPY) & !0xff)
            + i32::from(RECEIVE_ITEM_TAB2[j]);
        let x = ((chest_pos & 0x7e) << 2)
            + i32::from(r.get_u16(at::DUNG_LOADE_BGOFFS_H_COPY) & !0xff)
            + i32::from(RECEIVE_ITEM_TAB3[j]);
        (x, y)
    } else {
        if r.get_u8(at::ANCILLA_STEP + ancilla) == 0 && quest.receipt_is_scene(j as u8) {
            r.set_u8(at::SOUND_EFFECT_1, link_calculate_sfx_pan(r) | 0x2c);
        } else if is_prize {
            let song = quest.song_for(crate::quest::Moment::PrizeWon);
            r.set_u8(at::MUSIC_CONTROL, link_calculate_sfx_pan(r) | song);
        } else if !matches!(j, 0x3e | 0x17) {
            r.set_u8(at::SOUND_EFFECT_2, link_calculate_sfx_pan(r) | 0xf);
        }
        let effective_method = if method == 3 { 0 } else { method };
        let xoff = if effective_method != 0 {
            RECEIVE_ITEM_TAB3[j]
        } else if RECEIVE_ITEM_TAB1[j] == 0 {
            10
        } else if prize == Celebration::GrandPrize {
            0
        } else {
            6
        };
        let x = i32::from(r.get_u16(at::LINK_X_COORD)) + i32::from(xoff);
        let yoff = if effective_method != 0 {
            i32::from(RECEIVE_ITEM_TAB2[j])
        } else {
            -14
        };
        let y = i32::from(r.get_u16(at::LINK_Y_COORD))
            + yoff
            + if effective_method == 2 { -8 } else { 0 };
        (x, y)
    };
    hooks.set_ancilla_xy(r, ancilla, x as u16, y as u16);
}

/// Frees the hero's hands and lifts the cape for a scene.
fn drop_everything<H: MiscHooks>(r: &mut Game<'_>, hooks: &mut H) {
    for i in (0..5).rev() {
        if matches!(r.get_u8(at::ANCILLA_TYPE + i), 7 | 0x2c) {
            r.set_u8(at::ANCILLA_TYPE + i, 0);
            r.set_u8(at::LINK_STATE_BITS, 0);
            r.set_u8(at::LINK_PICKING_THROW_STATE, 0);
        }
    }
    if r.get_u8(at::LINK_CAPE_MODE) != 0 {
        r.set_u8(at::LINK_BUNNY_TRANSFORM_TIMER, 32);
        r.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 0);
        r.set_u8(at::LINK_CAPE_MODE, 0);
        hooks.call(r, MiscCall::CapePoof(0x23, 4));
        r.set_u8(at::SOUND_EFFECT_1, 0x15 | link_calculate_sfx_pan(r));
    }
}

/// Shows an item the quest added and lets the quest keep it.
fn receive_new_item<H: MiscHooks>(
    r: &mut Game<'_>,
    hooks: &mut H,
    ancilla: usize,
    number: u8,
    item: crate::quest::NewItem,
    chest_pos: i32,
) {
    let quest = r.quest();
    quest.on_new_item(r.bytes_mut(), number);
    hooks.call(r, MiscCall::DecodeAnimatedTile(item.picture));
    r.set_u8(at::ANCILLA_ITEM_TO_LINK + ancilla, number);
    r.set_u8(at::ANCILLA_ARR1 + ancilla, 0);
    let scene = hooks.begin_receipt_scene(r, ancilla, number);
    r.set_u8(at::ANCILLA_ARR3 + ancilla, if scene { 2 } else { 9 });
    r.set_u8(at::ANCILLA_ARR4 + ancilla, 5);
    let method = r.get_u8(at::ITEM_RECEIPT_METHOD);
    r.set_u8(at::ANCILLA_STEP + ancilla, method);
    r.set_u8(
        at::ANCILLA_AUX_TIMER + ancilla,
        if method != 0 { 0x38 } else { 0x60 },
    );
    let inset = if item.wide { 0 } else { 4 };
    let (x, y) = if method == 1 {
        (
            ((chest_pos & 0x7e) << 2)
                + i32::from(r.get_u16(at::DUNG_LOADE_BGOFFS_H_COPY) & !0xff)
                + inset,
            ((chest_pos & 0x1f80) >> 4)
                + i32::from(r.get_u16(at::DUNG_LOADE_BGOFFS_V_COPY) & !0xff)
                - 4,
        )
    } else {
        r.set_u8(at::SOUND_EFFECT_2, link_calculate_sfx_pan(r) | 0xf);
        (
            i32::from(r.get_u16(at::LINK_X_COORD)) + 6 + inset,
            i32::from(r.get_u16(at::LINK_Y_COORD)) - 14,
        )
    };
    hooks.set_ancilla_xy(r, ancilla, x as u16, y as u16);
}

pub fn module17_save_and_quit<H: MiscHooks>(r: &mut Game<'_>, hooks: &mut H) {
    if r.get_u8(at::SUBMODULE_INDEX) == 0 {
        inc8(r, at::SUBMODULE_INDEX);
    }
    if r.get_u8(at::SUBMODULE_INDEX) == 1 {
        let v = r.get_u8(at::BRIGHTNESS).wrapping_sub(1);
        r.set_u8(at::BRIGHTNESS, v);
        if v == 0 {
            r.set_u8(at::MOSAIC, 15);
            r.set_u8(at::SUBSUBMODULE_INDEX, 1);
            hooks.call(r, MiscCall::DeathFunc15(false));
        }
    }
    hooks.call(r, MiscCall::SpriteMain);
    hooks.call(r, MiscCall::LinkCelMain);
}

pub fn wallmaster_send_player_to_last_entrance<H: MiscHooks>(r: &mut Game<'_>, hooks: &mut H) {
    for call in [
        MiscCall::SaveDungeonKeys,
        MiscCall::FlagRoomQuadrants,
        MiscCall::SpriteResetAll,
    ] {
        hooks.call(r, call);
    }
    r.set_u8(at::DEATH_VAR4, 0);
    r.set_u8(at::MAIN_MODULE_INDEX, 17);
    r.set_u8(at::SUBMODULE_INDEX, 0);
    r.set_u8(at::PENDING_MAP_STRIPES, 0);
    hooks.call(r, MiscCall::ResetAfterDeath(17));
}

fn inc8(r: &mut Game<'_>, address: Field) {
    r.set_u8(address, r.get_u8(address).wrapping_add(1));
}

/// Addresses for the frozen receipt code below.
#[cfg(test)]
mod frozen_addresses {
    use crate::z3_mapping::OriginalAccess;
    pub const ABILITY_FLAGS: usize = 0xf379;
    pub const ANC_ARR1: usize = 0x3a4;
    pub const ANC_ARR3: usize = 0x39f;
    pub const ANC_ARR4: usize = 0xbf0;
    pub const ANC_AUX_TIMER: usize = 0x3b1;
    pub const ANC_ITEM: usize = 0xc5e;
    pub const ANC_STEP: usize = 0xc54;
    pub const ANC_TIMER: usize = 0xc68;
    pub const ANC_TYPE: usize = 0xc4a;
    pub const BOTTLES: usize = 0xf35c;
    pub const BUNNY_TIMER: usize = 0x2e2;
    pub const CAPE_MODE: usize = 0x55;
    pub const DISABLE_DAMAGE: usize = 0x37b;
    pub const DUNG_BG_H: usize = 0x62c;
    pub const DUNG_BG_V: usize = 0x62e;
    pub const IMMOBILIZED: usize = 0x2e4;
    pub const IS_BUNNY: usize = 0x56;
    pub const LINK_STATE_BITS: usize = 0x308;
    pub const LINK_X: usize = 0x22;
    pub const LINK_Y: usize = 0x20;
    pub const MAP_ICONS: usize = 0xf3c7;
    pub const MAP_STATE: usize = 0x200;
    pub const MUSHROOM: usize = 0xf344;
    pub const MUSIC: usize = 0x12c;
    pub const PALACE_X2: usize = 0x40c;
    pub const PALETTE_COUNTDOWN: usize = 0xc007;
    pub const PICK_THROW: usize = 0x309;
    pub const RECEIPT_METHOD: usize = 0x2e9;
    pub const RECEIVE_ITEM: usize = 0x2d8;
    pub const SFX1: usize = 0x12e;
    pub const SFX2: usize = 0x12f;
    pub const SUB: usize = 0x11;

    pub fn inc8(game: &mut crate::game::Game<'_>, address: usize) {
        game.write_u8(address, game.read_u8(address).wrapping_add(1));
    }
}

#[cfg(test)]
pub(crate) mod receipt_frozen;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_state::GameState;

    #[derive(Default)]
    struct Hooks {
        calls: Vec<MiscCall>,
        xy: Option<(usize, u16, u16)>,
        magic: bool,
        health: bool,
    }
    impl MiscHooks for Hooks {
        fn call(&mut self, _: &mut Game<'_>, call: MiscCall) {
            self.calls.push(call);
        }
        fn route_main_module(&mut self, _: &mut Game<'_>, module: u8) {
            self.calls.push(MiscCall::DecodeAnimatedTile(module));
        }
        fn load_song_bank(&mut self, _: &mut Game<'_>, bank: u8) {
            self.calls.push(MiscCall::DecodeAnimatedTile(bank));
        }
        fn predefined_tile_word(&self, word_index: usize) -> u16 {
            0x4000 | word_index as u16
        }
        fn refill_magic(&mut self, _: &mut Game<'_>) -> bool {
            self.magic
        }
        fn refill_health(&mut self, _: &mut Game<'_>) -> bool {
            self.health
        }
        fn add_ancilla(&mut self, _: &mut Game<'_>, _: u8, _: u8) -> i32 {
            0
        }
        fn set_ancilla_xy(&mut self, _: &mut Game<'_>, ancilla: usize, x: u16, y: u16) {
            self.xy = Some((ancilla, x, y));
        }
        fn sprite_x(&self, _: &Game<'_>, sprite: usize) -> u16 {
            0x100 + sprite as u16
        }
        fn dungeon_item_tile_action(&mut self, _: &mut Game<'_>, x: u16, _: u16) -> u8 {
            x as u8
        }
        fn overworld_item_tile_action(&mut self, _: &mut Game<'_>, _: u16, y: u16) -> u8 {
            y as u8
        }
    }

    #[test]
    fn rng_matches_wrapping_lfsr_step() {
        let mut bytes = GameState::default();
        let mut r = Game::new(&mut bytes);
        r.set_u8(at::RANDOM_STATE, 0xfe);
        r.set_u8(at::FRAME_COUNTER, 3);
        assert_eq!(get_random_number(&mut r), 0);
        r.set_u8(at::FRAME_COUNTER, 0);
        assert_eq!(get_random_number(&mut r), 0xb8);
    }

    #[test]
    fn sound_pan_uses_signed_wrapped_screen_delta() {
        let mut bytes = GameState::default();
        let mut r = Game::new(&mut bytes);
        r.set_u16(at::BACK_SCROLL_X, 100);
        assert_eq!(calculate_sfx_pan(&r, 99), 0x80);
        assert_eq!(calculate_sfx_pan(&r, 259), 0);
        assert_eq!(calculate_sfx_pan(&r, 260), 0x40);
    }

    #[test]
    fn refresh_packs_cel_and_advances_transfer_animations() {
        let mut bytes = GameState::default();
        let mut r = Game::new(&mut bytes);
        for (i, v) in [1, 2, 3, 0].into_iter().enumerate() {
            r.set_u8(at::BYTEWISE_EXTENDED_CEL + i, v);
        }
        r.set_u16(at::BG_TILE_ANIMATION_COUNTDOWN, 1);
        r.set_u16(at::SECOND_TILE_ANIMATION_TIMER, 1);
        refresh_prepare_sprites(&mut r);
        assert_eq!(r.get_u8(at::EXTENDED_CEL), 0x39);
        assert_eq!(r.get_u16(at::TRANSFER_SOURCE_ADDR_3), 0x8080);
        assert_eq!(r.get_u16(at::TRANSFER_SOURCE_ADDR_0), 0x8280);
        assert_eq!(r.get_u16(at::TILE_ANIMATION_OFFSET), 0x400);
        assert_eq!(r.get_u16(at::ANIMATED_TILE_DATA_SRC), 0xaa80);
        assert_eq!(r.get_u16(at::SECOND_TILE_ANIMATION_TIMER), 4);
        assert_eq!(r.get_u16(at::TRANSFER_SOURCE_ADDR_9), 0xb2a0);
    }

    #[test]
    fn overlay_transfer_preserves_horizontal_and_vertical_stride_quirks() {
        let mut bytes = GameState::default();
        let mut r = Game::new(&mut bytes);
        for i in 0..256 {
            r.set_u16(at::DUNG_BG2 + i * 2, i as u16);
        }
        assert_eq!(
            dungeon_prep_overlay_transfer_watergate(&mut r, 0, 0, 0x880, 1),
            6
        );
        assert_eq!(
            (
                r.get_u16(at::TILE_EDITS_MAP + 4),
                r.get_u16(at::TILE_EDITS_MAP + 6),
                r.get_u16(at::TILE_EDITS_MAP + 10)
            ),
            (0, 1, 3)
        );
        assert_eq!(
            dungeon_prep_overlay_transfer_watergate(&mut r, 8, 0, 0x881, 1),
            14
        );
        assert_eq!(
            (
                r.get_u16(at::TILE_EDITS_MAP + 20),
                r.get_u16(at::TILE_EDITS_MAP + 22),
                r.get_u16(at::TILE_EDITS_MAP + 26)
            ),
            (0, 64, 192)
        );
    }

    #[test]
    fn bottle_and_item_receipt_paths_use_exact_save_offsets() {
        let mut bytes = GameState::default();
        let mut r = Game::new(&mut bytes);
        item_receipt_give_bottled_item(&mut r, 0x2b);
        assert_eq!(r.get_u8(at::LINK_BOTTLE_INFO), 3);
        r.set_u8(at::LINK_RECEIVEITEM_INDEX, 0x24);
        r.set_u8(at::LINK_NUM_KEYS, 98);
        r.set_u16(at::LINK_X_COORD, 0x120);
        r.set_u16(at::LINK_Y_COORD, 0x220);
        let mut hooks = Hooks::default();
        ancilla_add_item_receipt(&mut r, &mut hooks, 0x22, 4, 0);
        assert_eq!(r.get_u8(at::LINK_NUM_KEYS), 99);
        assert_eq!(hooks.xy, Some((0, 0x12a, 0x212)));
        assert!(hooks.calls.contains(&MiscCall::RefreshIcon));
    }

    #[test]
    fn default_attributes_keep_the_c_gap_untouched() {
        let mut bytes = GameState::filled(0xaa);
        let mut r = Game::new(&mut bytes);
        init_load_default_tile_attr(&mut r);
        assert_eq!(
            r.bytes_at(at::ATTRIBUTES_FOR_TILE, 0x140),
            &DUNGEON_DEFAULT_ATTR[..0x140]
        );
        assert!(
            r.bytes_at(at::ATTRIBUTES_FOR_TILE + 0x140, 0x80)
                .iter()
                .all(|&v| v == 0xaa)
        );
        assert_eq!(
            r.bytes_at(at::ATTRIBUTES_FOR_TILE + 0x1c0, 64),
            &DUNGEON_DEFAULT_ATTR[0x140..]
        );
    }
}
