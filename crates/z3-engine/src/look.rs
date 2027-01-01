//! Which pictures and colors are used, and how they fade.

use crate::fields::store::stored;

/// The themes of the tiles and characters, and the fade that runs.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Look {
    /// How many steps of the fade are done or left.
    pub countdown: u16,
    /// 0 is towards dark, 2 towards light.
    pub direction: u16,
    pub target: u8,
    pub tint_change: u8,
    /// Where colors are loaded to: 0 for the goal of a fade, 0x200 to show them
    /// at once.
    pub palette_target: u16,
    pub is_swapped: u8,
    /// Which pictures the tiles have.
    pub main_tiles: u8,
    pub more_tiles: u8,
    /// Which pictures the characters have.
    pub characters: u8,
    pub more_characters: u8,
    pub loaded_characters: u8,
    /// Which half of the characters' pictures to load next.
    pub half_slot: u8,
    pub character_colors_0: u8,
    pub character_colors_5: u8,
    pub character_colors_6: u8,
    pub character_colors_6_indoors: u8,
    pub hud_colors: u8,
    pub room_colors: u8,
    /// How long the screen still flashes.
    pub flashes: u8,
    pub load_step: u8,
    pub tile_packs: [u8; 4],
    pub character_packs: [u8; 4],
    /// Which sets of colors an area uses.
    pub main_colors: u8,
    pub upper_colors: u8,
    pub lower_colors: u8,
    pub last_colors: u8,
    pub map_mark: u8,
    pub other_colors: u8,
    pub previous_room_colors: u8,
    pub previous_last_colors: u8,
    pub previous_other_colors: u8,
    pub unused_theme: u16,
    pub area_theme: u8,
    /// How far each of three apparitions has faded, and then which way each goes.
    pub apparitions: [u16; 6],
}

stored! { Look, "look";
    PALETTE_FILTER_COUNTDOWN: countdown, u16;
    DARKENING_OR_LIGHTENING_SCREEN: direction, u16;
    MOSAIC_TARGET_LEVEL: target, u8;
    OVERWORLD_FIXED_COLOR_PLUSMINUS: tint_change, u8;
    OVERWORLD_PALETTE_AUX_OR_MAIN: palette_target, u16;
    PALETTE_SWAP_FLAG: is_swapped, u8;
    MAIN_TILE_THEME_INDEX: main_tiles, u8;
    AUX_TILE_THEME_INDEX: more_tiles, u8;
    SPRITE_GRAPHICS_INDEX: characters, u8;
    MISC_SPRITES_GRAPHICS_INDEX: more_characters, u8;
    LOADED_PICTURE_THEME: loaded_characters, u8;
    LOAD_CHR_HALFSLOT_EVEN_ODD: half_slot, u8;
    PALETTE_SP0L: character_colors_0, u8;
    PALETTE_SP5L: character_colors_5, u8;
    PALETTE_SP6L: character_colors_6, u8;
    PALETTE_SP6R_INDOORS: character_colors_6_indoors, u8;
    HUD_PALETTE: hud_colors, u8;
    PALETTE_MAIN_INDOORS: room_colors, u8;
    INTRO_TIMES_PAL_FLASH: flashes, u8;
    GRADUAL_PICTURE_STEP: load_step, u8;
    AUX_BG_SUBSET_0: tile_packs, [u8; 4];
    SPRITE_GFX_SUBSET_0: character_packs, [u8; 4];
    OVERWORLD_PALETTE_MODE: main_colors, u8;
    OVERWORLD_PALETTE_AUX1_BP2TO4_HI: upper_colors, u8;
    OVERWORLD_PALETTE_AUX2_BP5TO7_HI: lower_colors, u8;
    OVERWORLD_PALETTE_AUX3_BP7_LO: last_colors, u8;
    OVERWORLD_PALETTE_AUX3_BP7_LO + 1: map_mark, u8;
    PALETTE_CHOICE_3: other_colors, u8;
    OVERWORLD_PAL_UNK1: previous_room_colors, u8;
    OVERWORLD_PAL_UNK2: previous_last_colors, u8;
    OVERWORLD_PAL_UNK3: previous_other_colors, u8;
    UNUSED_CONFIG_GFX: unused_theme, u16;
    AUX_TILE_THEME: area_theme, u8;
    SCENE_PALETTE_SETTING: apparitions, [u16; 6];
}
