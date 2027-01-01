//! Sprite, garnish, collision, spawning, and sprite-loading logic.
//!
//! This module is a bounds-checked Rust port of `c/src/sprite.c`.

mod carried;
mod damage;
mod drawing;
mod dying;
mod garnishes;
mod loading;
mod moving;
mod running;
mod spawning;
mod talking;
mod tiles;

use crate::characters::groups::FILLED_SLOTS;
use crate::characters::sprite_state::{SpriteField, SpriteSlot};
use crate::characters::{
    DeathStart, HeartPlace, Parry, ShieldContact, Shock, SwordContact, Victory, WaterRule, props,
};
use crate::fields::{self as at, Field};
use crate::game_state::GameState;
use crate::hero::Hero;
use crate::menus::maps::Maps;
use crate::sound::{SoundPort, SoundRequest};
use crate::state::numbers::Amount;
use crate::state::velocity::VelocityByte;
use crate::{drawing::cel, game::Game};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PrepCelCoordsRet {
    pub x: u16,
    pub y: u16,
    pub r4: u8,
    pub flags: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SpriteHitBox {
    pub r0_xlo: u8,
    pub r8_xhi: u8,
    pub r1_ylo: u8,
    pub r9_yhi: u8,
    pub r2: u8,
    pub r3: u8,
    pub r4_spr_xlo: u8,
    pub r10_spr_xhi: u8,
    pub r5_spr_ylo: u8,
    pub r11_spr_yhi: u8,
    pub r6_spr_xsize: u8,
    pub r7_spr_ysize: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SpriteSpawnInfo {
    pub r0_x: u16,
    pub r2_y: u16,
    pub r4_z: u8,
    pub r5_overlord_x: u16,
    pub r7_overlord_y: u16,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrawMultipleData {
    pub x: i8,
    pub y: i8,
    pub char_flags: u16,
    pub ext: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ProjectSpeedRet {
    pub x: u8,
    pub y: u8,
    pub xdiff: u8,
    pub ydiff: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PairU8 {
    pub a: u8,
    pub b: u8,
}

pub trait SpriteHooks {
    /// Runs a visual effect that belongs to one of the quest's own characters.
    fn run_scene_garnish(&mut self, _game: &mut Game<'_>, _slot: usize, _effect: u8) {}
    /// Loads the starting properties of the sprite in this slot.
    fn load_sprite_properties(&mut self, _game: &mut Game<'_>, _slot: usize) {}
    /// Runs once when a sprite of this kind appears.
    fn prepare_sprite(&mut self, _game: &mut Game<'_>, _slot: usize, _kind: u8) {}
    /// Runs every frame while a sprite of this kind is active.
    fn run_sprite(&mut self, _game: &mut Game<'_>, _slot: usize, _kind: u8) {}
    /// Runs once for something found under a pot, bush or stone. Returns
    /// whether it is ready; the engine makes the rest last a while.
    fn uncover_sprite(&mut self, _game: &mut Game<'_>, _slot: usize, _kind: u8) -> bool {
        false
    }
    /// Starts the death of a character that has its own.
    fn begin_sprite_death(&mut self, _game: &mut Game<'_>, _slot: usize, _kind: u8) -> DeathStart {
        DeathStart::Ordinary
    }
    /// Runs as a dead character is about to drop its prize. Returns whether it
    /// turned into something else instead.
    fn finish_sprite_death(&mut self, _game: &mut Game<'_>, _slot: usize, _kind: u8) -> bool {
        false
    }
    fn garnish_alloc_limit(&mut self, _game: &mut Game<'_>, _limit: usize) -> Option<usize> {
        None
    }
    fn random_u8(&mut self, _game: &mut Game<'_>) -> u8 {
        0
    }
    fn ancilla_spawn_falling_prize(&mut self, _game: &mut Game<'_>, _item: u8) -> i32 {
        -1
    }
    fn tile_attribute(&mut self, _game: &mut Game<'_>, _floor: u8, _x: &mut u16, _y: u16) -> u8 {
        0
    }
    fn handle_indoor_camera_and_doors(&mut self, _game: &mut Game<'_>) {}
    fn link_cancel_dash(&mut self, _game: &mut Game<'_>) {}
    fn enhanced_features0(&self) -> u32 {
        0
    }
    fn sprite_prep_small_key(&mut self, _game: &mut Game<'_>, _slot: usize) {}
    fn throwable_scenery_flags(&self, _kind: u8) -> u8 {
        0
    }
    fn link_calculate_sfx_pan(&self, _game: &Game<'_>) -> u8 {
        0
    }
    fn sprite_sfx2_with_pan(&mut self, _game: &mut Game<'_>, _slot: usize, _sfx: u8) {}
    fn sprite_sfx3_with_pan(&mut self, _game: &mut Game<'_>, _slot: usize, _sfx: u8) {}
    fn link_receive_item(&mut self, _game: &mut Game<'_>, _item: u8, _method: u8) {}
    fn palette_load_shield(&mut self, _game: &mut Game<'_>) {}
    fn sprite_transmute_to_bomb(&mut self, _game: &mut Game<'_>, _slot: usize) {}
    fn sprite_draw_water_ripple(&mut self, _game: &mut Game<'_>, _slot: usize) {}
    fn dungeon_update_tilemap_with_common_tile(
        &mut self,
        _game: &mut Game<'_>,
        _x: u16,
        _y: u16,
        _tile: u8,
    ) {
    }
    fn overworld_sprite_data(&self, _game: &Game<'_>, _area: u16) -> &[u8] {
        &[]
    }
    fn dungeon_sprite_data(&self, _room: u16) -> &[u8] {
        &[]
    }
    fn sprite_prep_big_key_load_graphics(&mut self, _game: &mut Game<'_>, _slot: usize) {}
    fn sprite_prep_key_set_item_drop(&mut self, _game: &mut Game<'_>, _slot: usize) {}
    fn throwable_scenery_scatter_into_debris(&mut self, _game: &mut Game<'_>, _slot: usize) {}
    fn flame_draw(&mut self, _game: &mut Game<'_>, _slot: usize) {}
    fn prepare_dungeon_exit_from_boss_fight(&mut self, _game: &mut Game<'_>) {}
    fn sprite_spawn_poof_garnish(&mut self, _game: &mut Game<'_>, _slot: usize) {}
    fn handle_screen_flash(&mut self, _game: &mut Game<'_>) {}
    fn follower_main(&mut self, _game: &mut Game<'_>) {}
    fn ancilla_main(&mut self, _game: &mut Game<'_>) {}
    fn overlord_main(&mut self, _game: &mut Game<'_>) {}
}

pub struct Sprite<'a, 'h, H: SpriteHooks> {
    pub game: Game<'a>,
    pub hooks: &'h mut H,
}

/// Whether a character outside the working slots keeps a room or the screen
/// from being clear.
pub(crate) fn blocks_other_groups(game: &Game<'_>, on_screen: bool) -> bool {
    game.any_in_other_groups(|group, slot| {
        let character = group.character(slot);
        let near = |place: u16, camera: Field| place.wrapping_sub(game.get_u16(camera)) < 256;
        character.state != 0
            && character.flags4 & 0x40 == 0
            && (!on_screen
                || near(character.x, at::BACK_SCROLL_X) && near(character.y, at::BACK_SCROLL_Y))
    })
}

impl<'a, 'h, H: SpriteHooks> Sprite<'a, 'h, H> {
    pub fn new(memory: &'a mut GameState, hooks: &'h mut H) -> Self {
        Self {
            game: Game::new(memory),
            hooks,
        }
    }
    pub fn r8(&self, address: Field) -> u8 {
        self.game.get_u8(address)
    }
    pub fn r16(&self, address: Field) -> u16 {
        self.game.get_u16(address)
    }
    fn run_sprite_active_main(&mut self, slot: usize) {
        let kind = self.game.sprite(slot).kind();
        self.hooks.run_sprite(&mut self.game, slot, kind);
    }

    fn run_sprite_module_initialize(&mut self, slot: usize) {
        self.hooks.load_sprite_properties(&mut self.game, slot);
        self.game
            .set_sprite_state(slot, self.game.sprite(slot).state().wrapping_add(1));
        let kind = self.game.sprite(slot).kind();
        self.hooks.prepare_sprite(&mut self.game, slot, kind);
    }
    pub fn current_cel_index(&self) -> usize {
        cel::CelPointers::current_cursor(&self.game).index()
    }
    pub fn set_cel_plain(&mut self, index: usize, x: u16, y: u16, charnum: u8, flags: u8, big: u8) {
        cel::set_plain(&mut self.game, index, x as u8, y as u8, charnum, flags, big);
    }
}

pub const ABSORB_BIG_KEY: [u8; 2] = [0x40, 0x20];
pub const ABSORPTION_SFX: [u8; 15] = [
    0xb, 0xa, 0xa, 0xa, 0xb, 0xb, 0xb, 0xb, 0xb, 0xb, 0xb, 0xb, 0x2f, 0x2f, 0xb,
];

pub use crate::drawing::cel::{
    REGION_FALLBACKS as CEL_GET_BUFFER_POS_TAB1, REGION_LIMITS as CEL_GET_BUFFER_POS_TAB0,
};
pub const SPRITE2_RETURN_IF_RECOILING_MASKS: [u8; 6] = [3, 1, 0, 0, 0xc, 3];
pub const SPRITE_HITBOX_X_LO: [i8; 32] = [
    2, 3, 0, -3, -6, 0, 2, -8, 0, -4, -8, 0, -8, -16, 2, 2, 2, 2, 2, -8, 2, 2, -16, -8, -12, 4, -4,
    -12, 5, -32, -2, 4,
];
pub const SPRITE_HITBOX_X_HI: [i8; 32] = [
    0, 0, 0, -1, -1, 0, 0, -1, 0, -1, -1, 0, -1, -1, 0, 0, 0, 0, 0, -1, 0, 0, -1, -1, -1, 0, -1,
    -1, 0, -1, -1, 0,
];
pub const SPRITE_HITBOX_X_SIZE: [u8; 32] = [
    12, 1, 16, 20, 20, 8, 4, 32, 48, 24, 32, 32, 32, 48, 12, 12, 60, 124, 12, 32, 4, 12, 48, 32,
    40, 8, 24, 24, 5, 80, 4, 8,
];
pub const SPRITE_HITBOX_Y_LO: [i8; 32] = [
    0, 3, 4, -4, -8, 2, 0, -16, 12, -4, -8, 0, -10, -16, 2, 2, 2, 2, -3, -12, 2, 10, 0, -12, 16, 4,
    -4, -12, 3, -16, -8, 10,
];
pub const SPRITE_HITBOX_Y_HI: [i8; 32] = [
    0, 0, 0, -1, -1, 0, 0, -1, 0, -1, -1, 0, -1, -1, 0, 0, 0, 0, -1, -1, 0, 0, 0, -1, 0, 0, -1, -1,
    0, -1, -1, 0,
];
pub const SPRITE_HITBOX_Y_SIZE: [u8; 32] = [
    14, 1, 16, 21, 24, 4, 8, 40, 20, 24, 40, 29, 36, 48, 60, 124, 12, 12, 17, 28, 4, 2, 28, 20, 10,
    4, 24, 16, 5, 48, 8, 12,
];
pub const SPRITE_DAMAGE_TAB2: [u8; 4] = [6, 4, 0, 0];
pub const SPRITE_DAMAGE_TAB3: [u8; 4] = [4, 6, 0, 2];
pub const SPRITE_FUNC21_SFX: [u8; 9] = [0x1f, 0x1f, 0x1e, 0x1e, 0x1e, 0x1f, 0x1f, 0x1f, 0x1f];
pub const SPARKLE_GARNISH_XY: [i8; 4] = [-4, 12, 3, 8];
pub const SPRITE_HELD_Z_FOR_FRAME: [u8; 6] = [3, 2, 1, 3, 2, 1];
pub const SPRITE_HELD_X: [i8; 16] = [0, 0, 0, 0, 0, 0, 0, 0, -13, -10, -5, 0, 13, 10, 5, 0];
pub const SPRITE_HELD_Z: [u8; 16] = [13, 14, 15, 16, 0, 10, 22, 16, 8, 11, 14, 16, 8, 11, 14, 16];
pub const SPRITE_HELD_THROW_X_VEL: [i8; 4] = [0, 0, -62, 63];
pub const SPRITE_HELD_THROW_Y_VEL: [i8; 4] = [-62, 63, 0, 0];
pub const SPRITE_HELD_THROW_Z_VEL: [u8; 4] = [4, 4, 4, 4];
pub const SPRITE_STUNNED_MAIN_FUNC1_MASKS: [u8; 7] = [0x7f, 0xf, 3, 1, 0, 0, 0];
pub const SPRITE_FUNC7_TAB: [u8; 4] = [8, 4, 2, 1];
pub const SPRITE_FUNC5_X: [i8; 54] = [
    8, 8, 2, 14, 8, 8, -2, 10, 8, 8, 1, 14, 4, 4, 4, 4, 4, 4, -2, 10, 8, 8, -25, 40, 8, 8, 2, 14,
    8, 8, -8, 23, 8, 8, -20, 36, 8, 8, -1, 16, 8, 8, -1, 16, 8, 8, -8, 24, 8, 8, -8, 24, 8, 3,
];
pub const SPRITE_FUNC5_Y: [i8; 54] = [
    6, 20, 13, 13, 0, 8, 4, 4, 1, 14, 8, 8, 4, 4, 4, 4, -2, 10, 4, 4, -25, 40, 8, 8, 3, 16, 10, 10,
    -8, 25, 8, 8, -20, 36, 8, 8, -1, 16, 8, 8, 14, 3, 8, 8, -8, 24, 8, 8, -8, 32, 8, 8, 12, 4,
];
pub const SPRITE_SIMPLIFIED_TILE_ATTR: [u8; 256] = [
    0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 1, 1, 1, 1, 0, 0, 0, 0, 1, 1, 1, 1, 0, 3, 3, 3,
    0, 0, 0, 0, 0, 0, 1, 1, 4, 4, 4, 4, 4, 4, 4, 4, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 1, 1, 1, 1,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4, 4, 4, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
];
pub const SPRITE_FUNC5_TAB3: [i8; 256] = [
    0, 1, 2, 3, 2, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 1, 1, 1,
    1, 1, 1, 0, 0, 0, 1, 2, -1, -1, -1, -1, -1, -1, -1, -1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 1,
    1, 1, 1, 0, 1, 1, 1, 1, 1, 0, 1, 0, 1, 0, 0, -1, -1, -1, -1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 1, 0, 2, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1,
];
pub const SLOPED_TILE: [i8; 32] = [
    7, 6, 5, 4, 3, 2, 1, 0, 0, 1, 2, 3, 4, 5, 6, 7, 0, 1, 2, 3, 4, 5, 6, 7, 7, 6, 5, 4, 3, 2, 1, 0,
];
pub const SPRITE_FUNC1_TAB: [u8; 8] = [15, 15, 24, 15, 15, 19, 15, 15];
pub const SPRITE_FUNC1_TAB2: [u8; 8] = [6, 6, 6, 12, 6, 6, 6, 15];
pub const SCATTER_DEBRIS_DRAW_X: [i16; 64] = [
    0, 8, 0, 8, -2, 9, -1, 9, -4, 9, -1, 10, -6, 9, -1, 12, -7, 9, -2, 13, -9, 9, -3, 14, -4, -4,
    9, 15, -3, -3, -3, 9, -4, 4, 6, 10, -1, 4, 6, 7, 0, 2, 4, 7, 1, 1, 5, 7, 0, -2, 8, 9, -1, -6,
    9, 10, -2, -7, 12, 11, -3, -9, 4, 6,
];
pub const SCATTER_DEBRIS_DRAW_Y: [i8; 64] = [
    0, 0, 8, 8, 0, -1, 10, 10, 0, -3, 11, 7, 1, -4, 12, 8, 1, -4, 13, 9, 2, -4, 16, 10, 14, 14, -4,
    11, 16, 16, 16, -1, 2, -5, 5, 1, 3, -7, 8, 2, 4, -8, 4, 10, -9, 4, 4, 12, -10, 4, 8, 14, -12,
    4, 8, 15, -15, 3, 8, 17, -17, 1, 18, 15,
];
pub const SCATTER_DEBRIS_DRAW_CHAR: [u8; 64] = [
    0x58, 0x58, 0x58, 0x58, 0x58, 0x58, 0x58, 0x58, 0x58, 0x58, 0x58, 0x58, 0x58, 0x58, 0x58, 0x58,
    0x48, 0x58, 0x58, 0x58, 0x48, 0x58, 0x58, 0x48, 0x48, 0x48, 0x58, 0x48, 0x48, 0x48, 0x48, 0x48,
    0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59,
    0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59, 0x59,
];
pub const SCATTER_DEBRIS_DRAW_FLAGS: [u8; 64] = [
    0x80, 0, 0x80, 0x40, 0x80, 0x40, 0x80, 0, 0, 0xc0, 0, 0x80, 0x80, 0x40, 0x80, 0, 0x80, 0xc0, 0,
    0x80, 0, 0, 0x80, 0, 0x80, 0x80, 0x80, 0x80, 0, 0, 0, 0, 0x40, 0x40, 0x40, 0, 0x40, 0x40, 0x40,
    0, 0x40, 0x40, 0, 0, 0x80, 0, 0x40, 0x40, 0x40, 0, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40,
    0x40, 0, 0, 0x40, 0, 0, 0,
];
pub const SCATTER_DEBRIS_DRAW_X2: [i8; 12] = [-8, 8, 16, -5, 8, 15, -1, 7, 11, 1, 3, 8];
pub const SCATTER_DEBRIS_DRAW_Y2: [i8; 12] = [7, 2, 12, 9, 2, 10, 11, 2, 11, 7, 3, 8];
pub const SCATTER_DEBRIS_DRAW_CHAR2: [u8; 12] = [
    0xe2, 0xe2, 0xe2, 0xe2, 0xf2, 0xf2, 0xf2, 0xe2, 0xe2, 0xf2, 0xe2, 0xe2,
];
pub const SCATTER_DEBRIS_DRAW_FLAGS2: [u8; 12] = [0, 0, 0, 0, 0x80, 0x40, 0, 0x80, 0x40, 0, 0, 0];
pub const SPRITE_FUNC14_DAMAGE: [u8; 12] = [1, 2, 3, 4, 2, 3, 4, 5, 1, 1, 2, 3];
pub const ENEMY_DAMAGES: [u8; 128] = [
    0, 1, 32, 255, 252, 251, 0, 0, 0, 2, 64, 4, 0, 0, 0, 0, 0, 4, 64, 2, 3, 0, 0, 0, 0, 8, 64, 4,
    0, 0, 0, 0, 0, 16, 64, 8, 0, 0, 0, 0, 0, 16, 64, 8, 0, 0, 0, 0, 0, 4, 64, 16, 0, 0, 0, 0, 0,
    255, 64, 255, 252, 251, 0, 0, 0, 4, 64, 255, 252, 251, 32, 0, 0, 100, 24, 100, 0, 0, 0, 0, 0,
    249, 250, 255, 100, 0, 0, 0, 0, 8, 64, 253, 4, 16, 0, 0, 0, 8, 64, 254, 4, 0, 0, 0, 0, 16, 64,
    253, 0, 0, 0, 0, 0, 254, 64, 16, 0, 0, 0, 0, 0, 32, 64, 255, 0, 0, 0, 250,
];
pub const PLAYER_DAMAGES: [i8; 30] = [
    2, 1, 1, 4, 4, 4, 0, 0, 0, 8, 4, 2, 8, 8, 8, 16, 8, 4, 32, 16, 8, 32, 24, 16, 24, 16, 8, 64,
    48, 24,
];
pub const PLAYER_ACTION_BOX_RUN_Y_HI: [u8; 4] = [0xff, 0, 0, 0];
pub const PLAYER_ACTION_BOX_RUN_Y_LO: [u8; 4] = [0xf8, 16, 8, 8];
pub const PLAYER_ACTION_BOX_RUN_X_HI: [u8; 4] = [0, 0, 0xff, 0];
pub const PLAYER_ACTION_BOX_RUN_X_LO: [u8; 4] = [0, 0, 0xf8, 8];
pub const PLAYER_SETUP_ACTION_HIT_BOX_X: [i8; 65] = [
    0, 2, 0, 0, -8, 0, 2, 0, 2, 2, 1, 1, 0, 0, 0, 0, 0, 2, 4, 4, 0, 0, -4, -4, -6, 2, 1, 1, 0, 0,
    0, 0, 0, 0, 0, 0, 2, 2, 4, 4, 2, 2, 2, 2, 0, 0, 0, 0, 0, 0, 0, 0, -4, -4, -10, 0, 2, 2, 0, 0,
    0, 0, 0, 0, 0,
];
pub const PLAYER_SETUP_ACTION_HIT_BOX_W: [i8; 65] = [
    15, 4, 8, 8, 8, 8, 12, 8, 4, 4, 6, 6, 0, 0, 0, 0, 0, 4, 16, 12, 8, 8, 12, 11, 12, 4, 6, 6, 0,
    0, 0, 0, 0, 8, 8, 8, 10, 14, 15, 4, 4, 4, 6, 6, 0, 0, 0, 0, 0, 8, 8, 8, 10, 14, 15, 4, 4, 4, 6,
    6, 0, 0, 0, 0, 0,
];
pub const PLAYER_SETUP_ACTION_HIT_BOX_Y: [i8; 65] = [
    0, 2, 0, 2, 4, 4, 4, 7, 2, 2, 1, 1, 0, 0, 0, 0, 0, 2, 0, 2, -4, -3, -8, 0, 0, 2, 1, 1, 0, 0, 0,
    0, 0, 0, 0, 0, -2, 0, -4, 1, 2, 2, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, -2, 0, -4, 1, 2, 2, 1, 1, 0,
    0, 0, 0, 0,
];
pub const PLAYER_SETUP_ACTION_HIT_BOX_H: [i8; 65] = [
    15, 4, 8, 2, 12, 8, 12, 8, 4, 4, 6, 6, 0, 0, 0, 0, 0, 4, 8, 4, 12, 12, 12, 4, 8, 4, 6, 4, 0, 0,
    0, 0, 0, 8, 8, 8, 8, 8, 12, 4, 4, 4, 6, 6, 0, 0, 0, 0, 0, 8, 8, 8, 8, 8, 12, 4, 4, 4, 6, 6, 0,
    0, 0, 0, 0,
];
pub const PLAYER_SETUP_ACTION_HIT_BOX_TAB4: [i8; 13] = [1, 1, 1, 0, 0, 0, 0, 1, 1, 0, 0, 1, 1];
pub const SPRITE_PREP_AND_DRAW_SINGLE_LARGE_TAB1: [u8; 236] = [
    200, 0, 107, 0, 0, 0, 0, 0, 0, 203, 0, 8, 10, 11, 0, 0, 13, 0, 0, 86, 0, 0, 15, 17, 0, 19, 0,
    0, 0, 0, 20, 0, 21, 27, 0, 42, 42, 248, 0, 182, 0, 0, 0, 170, 0, 0, 28, 0, 0, 0, 0, 0, 0, 0, 0,
    243, 243, 0, 187, 39, 0, 0, 66, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 15, 63, 0, 0, 0, 64, 64, 68, 0,
    0, 0, 0, 71, 70, 0, 0, 72, 74, 101, 101, 0, 0, 0, 0, 0, 143, 0, 0, 76, 78, 78, 78, 78, 0, 48,
    36, 50, 56, 60, 129, 0, 82, 0, 0, 0, 0, 0, 0, 92, 0, 98, 94, 0, 0, 0, 101, 102, 0, 0, 0, 0,
    110, 14, 0, 59, 66, 0, 0, 117, 120, 123, 0, 0, 207, 0, 132, 141, 141, 141, 141, 0, 148, 117,
    160, 0, 0, 162, 166, 0, 0, 0, 177, 0, 181, 0, 189, 0, 0, 0, 105, 0, 0, 0, 0, 0, 92, 0, 214,
    230, 0, 0, 0, 219, 218, 233, 0, 0, 190, 192, 106, 0, 249, 215, 0, 0, 0, 216, 0, 0, 222, 227, 0,
    0, 0, 235, 0, 0, 0, 0, 0, 0, 244, 244, 29, 31, 31, 31, 32, 32, 32, 33, 34, 35, 35, 37, 40, 106,
    246, 41, 0, 0, 205, 206,
];
pub const SPRITE_PREP_AND_DRAW_SINGLE_LARGE_TAB2: [u8; 251] = [
    0xa0, 0xa2, 0xa0, 0xa2, 0x80, 0x82, 0x80, 0x82, 0xea, 0xec, 0x84, 0x4e, 0x61, 0xbd, 0x8c, 0x20,
    0x22, 0xc0, 0xc2, 0xe6, 0xe4, 0x82, 0xaa, 0x84, 0xac, 0x80, 0xa0, 0xca, 0xaf, 0x29, 0x39, 0xb,
    0x6e, 0x60, 0x62, 0x63, 0x4c, 0xea, 0xec, 0x24, 0x6b, 0x24, 0x22, 0x24, 0x26, 0x20, 0x30, 0x21,
    0x2a, 0x24, 0x86, 0x88, 0x8a, 0x8c, 0x8e, 0xa2, 0xa4, 0xa6, 0xa8, 0xaa, 0x84, 0x80, 0x82, 0x6e,
    0x40, 0x42, 0xe6, 0xe8, 0x80, 0x82, 0xc8, 0x8d, 0xe3, 0xe5, 0xc5, 0xe1, 4, 0x24, 0xe, 0x2e,
    0xc, 0xa, 0x9c, 0xc7, 0xb6, 0xb7, 0x60, 0x62, 0x64, 0x66, 0x68, 0x6a, 0xe4, 0xf4, 2, 2, 0, 4,
    0xc6, 0xcc, 0xce, 0x28, 0x84, 0x82, 0x80, 0xe5, 0x24, 0, 2, 4, 0xa0, 0xaa, 0xa4, 0xa6, 0xac,
    0xa2, 0xa8, 0xa6, 0x88, 0x86, 0x8e, 0xae, 0x8a, 0x42, 0x44, 0x42, 0x44, 0x64, 0x66, 0xcc, 0xcc,
    0xca, 0x87, 0x97, 0x8e, 0xae, 0xac, 0x8c, 0x8e, 0xaa, 0xac, 0xd2, 0xf3, 0x84, 0xa2, 0x84, 0xa4,
    0xe7, 0x8a, 0xa8, 0x8a, 0xa8, 0x88, 0xa0, 0xa4, 0xa2, 0xa6, 0xa6, 0xa6, 0xa6, 0x7e, 0x7f, 0x8a,
    0x88, 0x8c, 0xa6, 0x86, 0x8e, 0xac, 0x86, 0xbb, 0xac, 0xa9, 0xb9, 0xaa, 0xba, 0xbc, 0x8a, 0x8e,
    0x8a, 0x86, 0xa, 0xc2, 0xc4, 0xe2, 0xe4, 0xc6, 0xea, 0xec, 0xff, 0xe6, 0xc6, 0xcc, 0xec, 0xce,
    0xee, 0x4c, 0x6c, 0x4e, 0x6e, 0xc8, 0xc4, 0xc6, 0x88, 0x8c, 0x24, 0xe0, 0xae, 0xc0, 0xc8, 0xc4,
    0xc6, 0xe2, 0xe0, 0xee, 0xae, 0xa0, 0x80, 0xee, 0xc0, 0xc2, 0xbf, 0x8c, 0xaa, 0x86, 0xa8, 0xa6,
    0x2c, 0x28, 6, 0xdf, 0xcf, 0xa9, 0x46, 0x46, 0xea, 0xc0, 0xc2, 0xe0, 0xe8, 0xe2, 0xe6, 0xe4,
    0xb, 0x8e, 0xa0, 0xec, 0xea, 0xe9, 0x48, 0x58,
];
pub use crate::drawing::cel::REGION_INITIAL_BASES as CEL_RESET_REGION_BASES;
pub const GARNISH_CEL_MEM_SIZE: [u8; 23] = [
    0, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 8, 4, 4, 4, 8, 16,
];
pub const GARNISH_FUNCS: [u8; 22] = [
    1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 0, 14, 15, 16, 17, 18, 19, 20, 21, 22,
];
pub const SPRITE_EXECUTE_SINGLE: [u8; 12] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
pub const SPRITE_FALL_TAB1: [u8; 32] = [
    13, 13, 13, 13, 13, 13, 13, 12, 12, 12, 12, 12, 3, 3, 3, 3, 3, 2, 2, 2, 2, 1, 1, 1, 1, 0, 0, 0,
    0, 0, 0, 0,
];
pub const SPRITE_FALL_TAB2: [u8; 32] = [
    5, 5, 5, 5, 5, 5, 5, 4, 4, 4, 4, 4, 3, 3, 3, 3, 3, 2, 2, 2, 2, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0,
];
pub const SPRITE_FALL_TAB3: [u8; 16] = [
    0xff, 0x3f, 0x1f, 0xf, 0xf, 7, 3, 1, 0xff, 0x3f, 0x1f, 0xf, 7, 3, 1, 0,
];
pub const SPRITE_FALL_TAB4: [i8; 4] = [0, 4, 8, 0];
pub const SPRITE_DRAW_FALL1_X: [i8; 56] = [
    -4, 4, -4, 12, 0, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0, -4, 12, -4, 4, 0, 0, 0, 0, 0, 0, 0, 0, 4, 0,
    0, 0, -4, 12, -4, 4, 0, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0, 4, 0, 0, 0, 4, 0, 0, 0,
];
pub const SPRITE_DRAW_FALL1_Y: [i8; 56] = [
    -4, -4, 4, 12, 0, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0, -4, -4, 12, 4, 0, 0, 0, 0, 0, 0, 0, 0, 4, 0,
    0, 0, -4, -4, 12, 4, 0, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0, 4, 0, 0, 0, 4, 0, 0, 0,
];
pub const SPRITE_DRAW_FALL1_CHAR: [u8; 56] = [
    0xae, 0xa8, 0xa6, 0xaf, 0xaa, 0, 0, 0, 0xac, 0, 0, 0, 0xbe, 0, 0, 0, 0xa8, 0xae, 0xaf, 0xa6,
    0xaa, 0, 0, 0, 0xac, 0, 0, 0, 0xbe, 0, 0, 0, 0xa6, 0xaf, 0xae, 0xa8, 0xaa, 0, 0, 0, 0xac, 0, 0,
    0, 0xbe, 0, 0, 0, 0xb6, 0, 0, 0, 0x80, 0, 0, 0,
];
pub const SPRITE_DRAW_FALL1_FLAGS: [u8; 56] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x40, 0x40, 0x40, 0x40, 0x40, 0, 0, 0, 0x40, 0,
    0, 0, 0x40, 0, 0, 0, 0x80, 0x80, 0x80, 0x80, 0x80, 0, 0, 0, 0x80, 0, 0, 0, 0x80, 0, 0, 0, 1, 0,
    0, 0, 1, 0, 0, 0,
];
pub const SPRITE_DRAW_FALL1_EXT: [u8; 56] = [
    0, 2, 2, 0, 2, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 2, 2, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0,
    2, 0, 0, 2, 2, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];
pub const SPRITE_DISTRESS_X: [i8; 4] = [-3, 2, 7, 11];
pub const SPRITE_DISTRESS_Y: [i8; 4] = [-5, -7, -7, -5];
pub const PRIZE_MASKS: [u8; 7] = [1, 1, 1, 0, 1, 1, 1];
pub const PRIZE_ITEMS: [u8; 56] = [
    0xd8, 0xd8, 0xd8, 0xd8, 0xd9, 0xd8, 0xd8, 0xd9, 0xda, 0xd9, 0xda, 0xdb, 0xda, 0xd9, 0xda, 0xda,
    0xe0, 0xdf, 0xdf, 0xda, 0xe0, 0xdf, 0xd8, 0xdf, 0xdc, 0xdc, 0xdc, 0xdd, 0xdc, 0xdc, 0xde, 0xdc,
    0xe1, 0xd8, 0xe1, 0xe2, 0xe1, 0xd8, 0xe1, 0xe2, 0xdf, 0xd9, 0xd8, 0xe1, 0xdf, 0xdc, 0xd9, 0xd8,
    0xd8, 0xe3, 0xe0, 0xdb, 0xde, 0xd8, 0xdb, 0xe2,
];
pub const PRIZE_Z: [u8; 15] = [
    0, 0x24, 0x24, 0x24, 0x20, 0x20, 0x20, 0x24, 0x24, 0x24, 0x24, 0, 0x24, 0x20, 0x20,
];
pub const PERISH_OVERLAY_X: [i8; 32] = [
    0, 0, 0, 8, 0, 8, 0, 8, 8, 8, 0, 8, 0, 8, 0, 8, 0, 8, 0, 8, 0, 8, 0, 8, -3, 11, -3, 11, -6, 14,
    -6, 14,
];
pub const PERISH_OVERLAY_Y: [i8; 32] = [
    0, 0, 8, 8, 0, 0, 8, 8, 0, 0, 8, 8, 0, 0, 8, 8, 0, 0, 8, 8, 0, 0, 8, 8, -3, -3, 11, 11, -6, -6,
    14, 14,
];
pub const PERISH_OVERLAY_CHAR: [u8; 32] = [
    0, 0xb9, 0, 0, 0xb4, 0xb5, 0xb5, 0xb4, 0xb9, 0, 0, 0, 0xb5, 0xb4, 0xb4, 0xb5, 0xa8, 0xa8, 0xb8,
    0xb8, 0xa8, 0xa8, 0xb8, 0xb8, 0xa9, 0xa9, 0xa9, 0xa9, 0x9b, 0x9b, 0x9b, 0x9b,
];
pub const PERISH_OVERLAY_FLAGS: [u8; 32] = [
    4, 4, 4, 4, 4, 4, 0xc4, 0xc4, 0x44, 4, 4, 4, 0x44, 0x44, 0x84, 0x84, 4, 0x44, 4, 0x44, 4, 0x44,
    4, 0x44, 0x44, 4, 0xc4, 0x84, 4, 0x44, 0x84, 0xc4,
];
pub const SPRITE_RETURN_IF_LIFTED_DIRS: [u8; 4] = [4, 6, 0, 2];
pub const ABSORBABLE_TAB1: [u8; 15] = [0, 1, 1, 1, 2, 2, 2, 0, 1, 1, 2, 2, 1, 2, 2];
pub const ABSORBABLE_TAB2: [u8; 19] = [0, 0, 0, 0, 1, 2, 3, 0, 0, 4, 5, 0, 0, 0, 0, 2, 4, 6, 2];
pub const NUMBERED_ABSORBABLE_X: [i16; 18] = [0, 0, 8, 0, 0, 8, 0, 0, 8, 0, 0, 2, 0, 0, 2, 0, 0, 0];
pub const NUMBERED_ABSORBABLE_Y: [i16; 18] = [0, 0, 8, 0, 0, 8, 0, 0, 8, 0, 8, 8, 0, 8, 8, 0, 8, 8];
pub const NUMBERED_ABSORBABLE_CHAR: [u8; 18] = [
    0x6e, 0x6e, 0x68, 0x6e, 0x6e, 0x78, 0x6e, 0x6e, 0x79, 0x63, 0x73, 0x69, 0x63, 0x73, 0x6a, 0x63,
    0x73, 0x73,
];
pub const NUMBERED_ABSORBABLE_EXT: [u8; 18] =
    [2, 2, 0, 2, 2, 0, 2, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
pub const RUPEES_ABSORPTION: [u8; 3] = [1, 5, 20];
pub const BOMBS_ABSORPTION: [u8; 3] = [1, 4, 8];

#[cfg(test)]
mod tests;
