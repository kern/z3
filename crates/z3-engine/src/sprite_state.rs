//! The characters that live in rooms and areas.
//!
//! [`Characters`] holds them. Slot identity and iteration order are
//! independent of activity: inactive slots keep what they held. Some rules
//! index past the slots, as the original does; those reach whatever its layout
//! has there.

use crate::fields::store::Stored;
use crate::fields::{self as at, Field, Place};
use crate::game::Game;
use crate::game_state::GameState;
use crate::position::{Height, SplitPosition};
use crate::velocity::VelocityByte;

pub const SPRITE_CAPACITY: usize = 16;

const X_POSITION: SplitPosition<16> = SplitPosition::world(
    layout::SPRITE_X_SUBPIXEL,
    layout::SPRITE_X_LO,
    layout::SPRITE_X_HI,
);
const Y_POSITION: SplitPosition<16> = SplitPosition::world(
    layout::SPRITE_Y_SUBPIXEL,
    layout::SPRITE_Y_LO,
    layout::SPRITE_Y_HI,
);
const HEIGHT: SplitPosition<8> = SplitPosition::height(layout::SPRITE_Z_SUBPOS, layout::SPRITE_Z);

/// A validated slot in the physical sprite pool. Slots are never compacted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SpriteSlot(u8);

impl SpriteSlot {
    #[must_use]
    pub fn new(index: usize) -> Option<Self> {
        (index < SPRITE_CAPACITY).then_some(Self(index as u8))
    }

    #[must_use]
    pub const fn index(self) -> usize {
        self.0 as usize
    }

    pub fn all() -> impl ExactSizeIterator<Item = Self> + DoubleEndedIterator {
        (0..SPRITE_CAPACITY as u8).map(Self)
    }
}

/// Someone or something that lives in a room or an area. The slot of one that
/// is gone keeps what it held, as in the original.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct Character {
    pub y: u16,
    pub x: u16,
    pub velocity_y: i8,
    pub velocity_x: i8,
    pub subpixel_y: u8,
    pub subpixel_x: u8,
    pub ai_state: u8,
    pub scratch_a: u8,
    pub scratch_b: u8,
    pub scratch_c: u8,
    pub graphics: u8,
    pub state: u8,
    pub scratch_d: u8,
    pub main_delay: u8,
    pub aux1_delay: u8,
    pub aux2_delay: u8,
    pub kind: u8,
    pub subtype: u8,
    pub flags2: u8,
    pub health: u8,
    pub flags3: u8,
    pub wall_collision: u8,
    pub subtype2: u8,
    pub scratch_e: u8,
    pub scratch_f: u8,
    pub head_direction: u8,
    pub animation_clock: u8,
    pub scratch_g: u8,
    pub aux3_delay: u8,
    pub hit_timer: u8,
    pub pause: u8,
    pub aux4_delay: u8,
    pub floor: u8,
    pub recoil_y: i8,
    pub recoil_x: i8,
    pub cel_flags: u8,
    pub flags4: u8,
    pub z: u8,
    pub velocity_z: i8,
    pub subpixel_z: u8,
    pub stunned: u8,
    pub flags: u8,
    pub object_priority: u8,
    pub ignore_projectile: u8,
    pub unknown2: u8,
    pub scratch_n: u8,
    pub flags5: u8,
    pub room: u8,
    pub deflection_bits: u8,
    pub death_action: u8,
    pub bump_damage: u8,
    pub damage: u8,
    pub scratch_i: u8,
    pub unknown3: u8,
    pub unknown4: u8,
    pub unknown5: u8,
    pub unknown1: u8,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct Characters {
    slots: [Character; SPRITE_CAPACITY],
}

impl Characters {
    pub(crate) fn get(&self, slot: usize) -> &Character {
        &self.slots[slot]
    }

    pub(crate) fn get_mut(&mut self, slot: usize) -> &mut Character {
        &mut self.slots[slot]
    }

    /// Moves everyone back by a distance across and down.
    pub(crate) fn move_places(&mut self, across: u16, down: u16) {
        for character in &mut self.slots {
            character.x = character.x.wrapping_sub(across);
            character.y = character.y.wrapping_sub(down);
        }
    }
}

impl Stored for Characters {
    fn name(&self) -> &'static str {
        "characters"
    }

    fn places(&self) -> &'static [Place] {
        PLACES
    }

    fn byte(&self, place: usize, slot: usize) -> u8 {
        FIELDS[place].of(&self.slots[slot])
    }

    fn set_byte(&mut self, place: usize, slot: usize, value: u8) {
        FIELDS[place].set_of(&mut self.slots[slot], value);
    }
}

#[derive(Clone, Copy)]
pub struct SpritePool<'a> {
    bytes: &'a GameState,
}

impl<'a> SpritePool<'a> {
    #[must_use]
    pub fn get(self, slot: SpriteSlot) -> SpriteRef<'a> {
        self.at(slot.index())
    }

    /// Addresses a legacy index without clamping it to the physical pool.
    ///
    /// Some translated calls intentionally read with a sentinel parent such
    /// as 0xff. Preserve the original `field_base + index` behavior there;
    /// use [`Self::get`] for a validated physical slot.
    #[must_use]
    pub fn at(self, index: usize) -> SpriteRef<'a> {
        SpriteRef {
            bytes: self.bytes,
            index,
        }
    }

    /// Finds the highest inactive physical slot without clearing its bytes.
    #[must_use]
    pub fn find_inactive_rev(self) -> Option<SpriteSlot> {
        SpriteSlot::all()
            .rev()
            .find(|&slot| self.get(slot).state() == 0)
    }
}

pub struct SpritePoolMut<'a> {
    bytes: &'a mut GameState,
}

impl<'a> SpritePoolMut<'a> {
    #[must_use]
    pub fn get(self, slot: SpriteSlot) -> SpriteMut<'a> {
        self.at(slot.index())
    }

    /// Mutable counterpart of [`SpritePool::at`], with identical indexing.
    #[must_use]
    pub fn at(self, index: usize) -> SpriteMut<'a> {
        SpriteMut {
            bytes: self.bytes,
            index,
        }
    }
}

#[derive(Clone, Copy)]
pub struct SpriteRef<'a> {
    bytes: &'a GameState,
    index: usize,
}

pub struct SpriteMut<'a> {
    bytes: &'a mut GameState,
    index: usize,
}

impl SpriteMut<'_> {
    pub fn approach_velocity(&mut self, x: u8, y: u8) {
        for (field, target) in [(SpriteField::VelocityX, x), (SpriteField::VelocityY, y)] {
            let value = self.as_read_only().field(field);
            if value != target {
                self.set_field(
                    field,
                    VelocityByte::from_bits(value)
                        .approaching(VelocityByte::from_bits(target))
                        .bits(),
                );
            }
        }
    }

    #[must_use]
    pub fn as_read_only(&self) -> SpriteRef<'_> {
        SpriteRef {
            bytes: self.bytes,
            index: self.index,
        }
    }
}

impl GameState {
    /// The character in a slot.
    #[must_use]
    pub fn sprite(&self, index: usize) -> SpriteRef<'_> {
        SpriteRef { bytes: self, index }
    }
}

impl Game<'_> {
    pub fn move_sprite_x(&mut self, index: usize) {
        let velocity = self.sprite(index).velocity_x() as i8;
        if velocity == 0 {
            return;
        }
        let position = X_POSITION.load(self, index);
        X_POSITION.store(self, index, position.advanced(velocity));
    }

    pub fn move_sprite_y(&mut self, index: usize) {
        let velocity = self.sprite(index).velocity_y() as i8;
        if velocity == 0 {
            return;
        }
        let position = Y_POSITION.load(self, index);
        Y_POSITION.store(self, index, position.advanced(velocity));
    }

    pub fn move_sprite_z(&mut self, index: usize) {
        let position = Height::from_parts(
            u16::from(self.sprite(index).z()),
            self.sprite(index).subpixel_z(),
        );
        let velocity = self.sprite(index).velocity_z() as i8;
        HEIGHT.store(self, index, position.advanced(velocity));
    }

    /// Clears every main character field, whether or not the slot is in use.
    pub fn clear_character_fields(&mut self) {
        self.bytes_mut()
            .clear_between(at::SPRITE_Y_LO, at::TILE_EDITS_LENGTH);
    }

    #[must_use]
    pub fn sprites(&self) -> SpritePool<'_> {
        SpritePool {
            bytes: self.memory(),
        }
    }

    #[must_use]
    pub fn sprites_mut(&mut self) -> SpritePoolMut<'_> {
        SpritePoolMut {
            bytes: self.bytes_mut(),
        }
    }

    /// Named access retaining the original index, including legacy sentinels.
    #[must_use]
    pub fn sprite(&self, index: usize) -> SpriteRef<'_> {
        self.sprites().at(index)
    }

    #[must_use]
    pub fn sprite_mut(&mut self, index: usize) -> SpriteMut<'_> {
        self.sprites_mut().at(index)
    }
}

/// A part of a [`Character`] as the byte that the rules use.
macro_rules! part {
    (get $of:ident (whole $field:ident)) => {
        $of.$field
    };
    (get $of:ident (signed $field:ident)) => {
        $of.$field.cast_unsigned()
    };
    (get $of:ident (low $field:ident)) => {
        $of.$field.to_le_bytes()[0]
    };
    (get $of:ident (high $field:ident)) => {
        $of.$field.to_le_bytes()[1]
    };
    (set $of:ident (whole $field:ident) $value:ident) => {
        $of.$field = $value
    };
    (set $of:ident (signed $field:ident) $value:ident) => {
        $of.$field = $value.cast_signed()
    };
    (set $of:ident (low $field:ident) $value:ident) => {
        $of.$field = $of.$field & 0xff00 | u16::from($value)
    };
    (set $of:ident (high $field:ident) $value:ident) => {
        $of.$field = $of.$field & 0xff | u16::from($value) << 8
    };
}

// One reviewed location per field, matching the uint8 arrays in variables.h.
// Game setters allow the existing read/modify/write expressions to retain
// their receiver/argument evaluation order via Rust's two-phase borrowing.
macro_rules! sprite_fields {
    ($($field:ident $part:tt => $get:ident, $set:ident, $ram_set:ident => $base:ident = $place:expr;)*) => {
        /// A reviewed sprite byte field for table-driven operations.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum SpriteField { $($field,)* }

        impl SpriteField {
            fn place(self) -> Field {
                match self { $(Self::$field => layout::$base,)* }
            }

            fn of(self, character: &Character) -> u8 {
                match self { $(Self::$field => part!(get character $part),)* }
            }

            fn set_of(self, character: &mut Character, value: u8) {
                match self { $(Self::$field => part!(set character $part value),)* }
            }
        }

        const FIELDS: &[SpriteField] = &[$(SpriteField::$field,)*];
        const PLACES: &[Place] = &[$(Place::new($place, SPRITE_CAPACITY),)*];

        pub(crate) mod layout {
            use super::{Field, at};
            $(pub const $base: Field = ($place).unbounded();)*
        }

        impl SpriteRef<'_> {
            $(#[must_use]
            pub fn $get(self) -> u8 {
                match self.bytes.characters.slots.get(self.index) {
                    Some(character) => part!(get character $part),
                    None => self.bytes.get_u8(layout::$base + self.index),
                }
            })*
        }

        impl SpriteMut<'_> {
            $(#[must_use]
            pub fn $get(&self) -> u8 {
                self.as_read_only().$get()
            }

            pub fn $set(&mut self, value: u8) {
                self.bytes.forget_delay(layout::$base, self.index);
                match self.bytes.characters.slots.get_mut(self.index) {
                    Some(character) => part!(set character $part value),
                    None => self.bytes.set_u8(layout::$base + self.index, value),
                }
            })*
        }

        impl Game<'_> {
            $(pub fn $ram_set(&mut self, index: usize, value: u8) {
                self.sprite_mut(index).$set(value);
            })*
        }
    };
}

sprite_fields! {
    YLow (low y) => y_low, set_y_low, set_sprite_y_low => SPRITE_Y_LO = at::SPRITE_Y_LO;
    XLow (low x) => x_low, set_x_low, set_sprite_x_low => SPRITE_X_LO = at::SPRITE_X_LO;
    YHigh (high y) => y_high, set_y_high, set_sprite_y_high => SPRITE_Y_HI = at::SPRITE_Y_HI;
    XHigh (high x) => x_high, set_x_high, set_sprite_x_high => SPRITE_X_HI = at::SPRITE_X_HI;
    VelocityY (signed velocity_y) => velocity_y, set_velocity_y, set_sprite_velocity_y => SPRITE_Y_VEL = at::SPRITE_Y_VEL;
    VelocityX (signed velocity_x) => velocity_x, set_velocity_x, set_sprite_velocity_x => SPRITE_X_VEL = at::SPRITE_X_VEL;
    SubpixelY (whole subpixel_y) => subpixel_y, set_subpixel_y, set_sprite_subpixel_y => SPRITE_Y_SUBPIXEL = at::SPRITE_Y_SUBPIXEL;
    SubpixelX (whole subpixel_x) => subpixel_x, set_subpixel_x, set_sprite_subpixel_x => SPRITE_X_SUBPIXEL = at::SPRITE_X_SUBPIXEL;
    AiState (whole ai_state) => ai_state, set_ai_state, set_sprite_ai_state => SPRITE_AI_STATE = at::SPRITE_AI_STATE;
    ScratchA (whole scratch_a) => scratch_a, set_scratch_a, set_sprite_scratch_a => SPRITE_A = at::SPRITE_A;
    ScratchB (whole scratch_b) => scratch_b, set_scratch_b, set_sprite_scratch_b => SPRITE_B = at::SPRITE_B;
    ScratchC (whole scratch_c) => scratch_c, set_scratch_c, set_sprite_scratch_c => SPRITE_C = at::SPRITE_C;
    Graphics (whole graphics) => graphics, set_graphics, set_sprite_graphics => SPRITE_GRAPHICS = at::SPRITE_GRAPHICS;
    State (whole state) => state, set_state, set_sprite_state => SPRITE_STATE = at::SPRITE_STATE;
    ScratchD (whole scratch_d) => scratch_d, set_scratch_d, set_sprite_scratch_d => SPRITE_D = at::SPRITE_D;
    MainDelay (whole main_delay) => main_delay, set_main_delay, set_sprite_main_delay => SPRITE_DELAY_MAIN = at::SPRITE_DELAY_MAIN;
    Aux1Delay (whole aux1_delay) => aux1_delay, set_aux1_delay, set_sprite_aux1_delay => SPRITE_DELAY_AUX1 = at::SPRITE_DELAY_AUX1;
    Aux2Delay (whole aux2_delay) => aux2_delay, set_aux2_delay, set_sprite_aux2_delay => SPRITE_DELAY_AUX2 = at::SPRITE_DELAY_AUX2;
    Kind (whole kind) => kind, set_kind, set_sprite_kind => SPRITE_TYPE = at::SPRITE_TYPE;
    Subtype (whole subtype) => subtype, set_subtype, set_sprite_subtype => SPRITE_SUBTYPE = at::SPRITE_SUBTYPE;
    Flags2 (whole flags2) => flags2, set_flags2, set_sprite_flags2 => SPRITE_FLAGS2 = at::SPRITE_FLAGS2;
    Health (whole health) => health, set_health, set_sprite_health => SPRITE_HEALTH = at::SPRITE_HEALTH;
    Flags3 (whole flags3) => flags3, set_flags3, set_sprite_flags3 => SPRITE_FLAGS3 = at::SPRITE_FLAGS3;
    WallCollision (whole wall_collision) => wall_collision, set_wall_collision, set_sprite_wall_collision => SPRITE_WALLCOLL = at::SPRITE_WALLCOLL;
    Subtype2 (whole subtype2) => subtype2, set_subtype2, set_sprite_subtype2 => SPRITE_SUBTYPE2 = at::SPRITE_SUBTYPE2;
    ScratchE (whole scratch_e) => scratch_e, set_scratch_e, set_sprite_scratch_e => SPRITE_E = at::SPRITE_E;
    ScratchF (whole scratch_f) => scratch_f, set_scratch_f, set_sprite_scratch_f => SPRITE_F = at::SPRITE_F;
    HeadDirection (whole head_direction) => head_direction, set_head_direction, set_sprite_head_direction => SPRITE_HEAD_DIR = at::SPRITE_HEAD_DIR;
    AnimationClock (whole animation_clock) => animation_clock, set_animation_clock, set_sprite_animation_clock => SPRITE_ANIM_CLOCK = at::SPRITE_ANIM_CLOCK;
    ScratchG (whole scratch_g) => scratch_g, set_scratch_g, set_sprite_scratch_g => SPRITE_G = at::SPRITE_G;
    Aux3Delay (whole aux3_delay) => aux3_delay, set_aux3_delay, set_sprite_aux3_delay => SPRITE_DELAY_AUX3 = at::SPRITE_DELAY_AUX3;
    HitTimer (whole hit_timer) => hit_timer, set_hit_timer, set_sprite_hit_timer => SPRITE_HIT_TIMER = at::SPRITE_HIT_TIMER;
    Pause (whole pause) => pause, set_pause, set_sprite_pause => SPRITE_PAUSE = at::SPRITE_PAUSE;
    Aux4Delay (whole aux4_delay) => aux4_delay, set_aux4_delay, set_sprite_aux4_delay => SPRITE_DELAY_AUX4 = at::SPRITE_DELAY_AUX4;
    Floor (whole floor) => floor, set_floor, set_sprite_floor => SPRITE_FLOOR = at::SPRITE_FLOOR;
    RecoilY (signed recoil_y) => recoil_y, set_recoil_y, set_sprite_recoil_y => SPRITE_Y_RECOIL = at::SPRITE_Y_RECOIL;
    RecoilX (signed recoil_x) => recoil_x, set_recoil_x, set_sprite_recoil_x => SPRITE_X_RECOIL = at::SPRITE_X_RECOIL;
    CelFlags (whole cel_flags) => cel_flags, set_cel_flags, set_sprite_cel_flags => SPRITE_CEL_FLAGS = at::SPRITE_CEL_FLAGS;
    Flags4 (whole flags4) => flags4, set_flags4, set_sprite_flags4 => SPRITE_FLAGS4 = at::SPRITE_FLAGS4;
    Z (whole z) => z, set_z, set_sprite_z => SPRITE_Z = at::SPRITE_Z;
    VelocityZ (signed velocity_z) => velocity_z, set_velocity_z, set_sprite_velocity_z => SPRITE_Z_VEL = at::SPRITE_Z_VEL;
    SubpixelZ (whole subpixel_z) => subpixel_z, set_subpixel_z, set_sprite_subpixel_z => SPRITE_Z_SUBPOS = at::SPRITE_Z_SUBPOS;
    Stunned (whole stunned) => stunned, set_stunned, set_sprite_stunned => SPRITE_STUNNED = at::SPRITE_STUNNED;
    Flags (whole flags) => flags, set_flags, set_sprite_flags => SPRITE_FLAGS = at::SPRITE_FLAGS;
    ObjectPriority (whole object_priority) => object_priority, set_object_priority, set_sprite_object_priority => SPRITE_OBJ_PRIO = at::SPRITE_OBJ_PRIO;
    IgnoreProjectile (whole ignore_projectile) => ignore_projectile, set_ignore_projectile, set_sprite_ignore_projectile => SPRITE_IGNORE_PROJECTILE = at::SPRITE_IGNORE_PROJECTILE;
    Unknown2 (whole unknown2) => unknown2, set_unknown2, set_sprite_unknown2 => SPRITE_UNK2 = at::SPRITE_UNK2;
    ScratchN (whole scratch_n) => scratch_n, set_scratch_n, set_sprite_scratch_n => SPRITE_N = at::SPRITE_N;
    Flags5 (whole flags5) => flags5, set_flags5, set_sprite_flags5 => SPRITE_FLAGS5 = at::SPRITE_FLAGS5;
    Room (whole room) => room, set_room, set_sprite_room => SPRITE_ROOM = at::SPRITE_ROOM;
    DeflectionBits (whole deflection_bits) => deflection_bits, set_deflection_bits, set_sprite_deflection_bits => SPRITE_DEFL_BITS = at::SPRITE_DEFL_BITS;
    DeathAction (whole death_action) => death_action, set_death_action, set_sprite_death_action => SPRITE_DIE_ACTION = at::SPRITE_DIE_ACTION;
    BumpDamage (whole bump_damage) => bump_damage, set_bump_damage, set_sprite_bump_damage => SPRITE_BUMP_DAMAGE = at::SPRITE_BUMP_DAMAGE;
    Damage (whole damage) => damage, set_damage, set_sprite_damage => SPRITE_GIVE_DAMAGE = at::SPRITE_GIVE_DAMAGE;
    ScratchI (whole scratch_i) => scratch_i, set_scratch_i, set_sprite_scratch_i => SPRITE_I = at::SPRITE_I;
    Unknown3 (whole unknown3) => unknown3, set_unknown3, set_sprite_unknown3 => SPRITE_UNK3 = at::SPRITE_UNK3;
    Unknown4 (whole unknown4) => unknown4, set_unknown4, set_sprite_unknown4 => SPRITE_UNK4 = at::SPRITE_UNK4;
    Unknown5 (whole unknown5) => unknown5, set_unknown5, set_sprite_unknown5 => SPRITE_UNK5 = at::SPRITE_UNK5;
    Unknown1 (whole unknown1) => unknown1, set_unknown1, set_sprite_unknown1 => SPRITE_UNK1 = at::SPRITE_UNK1;
}

impl SpriteRef<'_> {
    #[must_use]
    pub fn field(self, field: SpriteField) -> u8 {
        match self.bytes.characters.slots.get(self.index) {
            Some(character) => field.of(character),
            None => self.bytes.get_u8(field.place() + self.index),
        }
    }

    #[must_use]
    pub fn signed_field(self, field: SpriteField) -> i8 {
        self.field(field) as i8
    }

    #[must_use]
    pub fn x(self) -> u16 {
        u16::from_le_bytes([self.x_low(), self.x_high()])
    }

    #[must_use]
    pub fn y(self) -> u16 {
        u16::from_le_bytes([self.y_low(), self.y_high()])
    }

    /// Word alias of scratch N: its stride is two, overlapping other slots.
    #[must_use]
    pub fn scratch_n_word(self) -> u16 {
        self.bytes.get_u16(layout::SPRITE_N + self.index * 2)
    }
}

impl SpriteMut<'_> {
    pub fn set_field(&mut self, field: SpriteField, value: u8) {
        self.bytes.forget_delay(field.place(), self.index);
        self.write(field, value);
    }

    fn write(&mut self, field: SpriteField, value: u8) {
        match self.bytes.characters.slots.get_mut(self.index) {
            Some(character) => field.set_of(character, value),
            None => self.bytes.set_u8(field.place() + self.index, value),
        }
    }

    pub fn set_signed_field(&mut self, field: SpriteField, value: i8) {
        self.set_field(field, value as u8);
    }

    #[must_use]
    pub fn x(&self) -> u16 {
        self.as_read_only().x()
    }

    #[must_use]
    pub fn y(&self) -> u16 {
        self.as_read_only().y()
    }

    pub fn set_x(&mut self, value: u16) {
        let [low, high] = value.to_le_bytes();
        self.set_x_low(low);
        self.set_x_high(high);
    }

    pub fn set_y(&mut self, value: u16) {
        let [low, high] = value.to_le_bytes();
        self.set_y_low(low);
        self.set_y_high(high);
    }

    pub fn set_scratch_n_word(&mut self, value: u16) {
        self.bytes.set_u16(layout::SPRITE_N + self.index * 2, value);
    }

    /// The four action countdowns tick in this order, leaving zero untouched.
    pub fn tick_action_delays(&mut self) {
        for field in [
            SpriteField::MainDelay,
            SpriteField::Aux1Delay,
            SpriteField::Aux2Delay,
            SpriteField::Aux3Delay,
        ] {
            self.tick(field);
        }
        self.bytes.follow_character_delays(self.index);
    }

    pub fn tick_last_delay(&mut self) {
        self.tick(SpriteField::Aux4Delay);
        self.bytes.follow_character_delays(self.index);
    }

    fn tick(&mut self, field: SpriteField) {
        let value = self.as_read_only().field(field);
        if value != 0 {
            self.write(field, value - 1);
        }
    }

    /// Clears only the forty transient fields reset by sprite preparation.
    /// Inactive coordinates, kind, room and all other bytes remain live.
    pub fn reset_transient(&mut self) {
        use SpriteField::*;
        for field in [
            Pause,
            ScratchE,
            VelocityX,
            VelocityY,
            VelocityZ,
            SubpixelX,
            SubpixelY,
            SubpixelZ,
            AiState,
            Graphics,
            ScratchD,
            MainDelay,
            Aux1Delay,
            Aux2Delay,
            Aux4Delay,
            HeadDirection,
            AnimationClock,
            ScratchG,
            HitTimer,
            WallCollision,
            Z,
            Health,
            ScratchF,
            RecoilX,
            RecoilY,
            ScratchA,
            ScratchB,
            ScratchC,
            Unknown2,
            Subtype2,
            IgnoreProjectile,
            ObjectPriority,
            CelFlags,
            Stunned,
            Damage,
            Unknown3,
            Unknown4,
            Unknown5,
            Unknown1,
            ScratchI,
        ] {
            self.set_field(field, 0);
        }
    }

    pub fn apply_initial_properties(&mut self, properties: SpriteInitialProperties) {
        use SpriteField::*;
        for (field, value) in [
            (Flags2, properties.flags2),
            (Health, properties.health),
            (Flags4, properties.flags4),
            (Flags5, properties.flags5),
            (DeflectionBits, properties.deflection_bits),
            (BumpDamage, properties.bump_damage),
            (Flags, properties.flags),
            (Flags3, properties.flags3),
            (CelFlags, properties.cel_flags),
        ] {
            self.set_field(field, value);
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SpriteInitialProperties {
    pub flags2: u8,
    pub health: u8,
    pub flags4: u8,
    pub flags5: u8,
    pub deflection_bits: u8,
    pub bump_damage: u8,
    pub flags: u8,
    pub flags3: u8,
    pub cel_flags: u8,
}

// Compatibility layout of the twenty-four transition-cache fields. This is
// not a complete entity snapshot: execution deliberately retains all effects
// on fields outside this list when the transient fields are restored.
const TRANSITION_FIELDS: [(SpriteField, Field); 24] = {
    use SpriteField::*;
    [
        (State, at::ALT_SPRITE_STATE),
        (Kind, at::ALT_SPRITE_TYPE),
        (XLow, at::ALT_SPRITE_X_LO),
        (XHigh, at::ALT_SPRITE_X_HI),
        (YLow, at::ALT_SPRITE_Y_LO),
        (YHigh, at::ALT_SPRITE_Y_HI),
        (Graphics, at::ALT_SPRITE_GRAPHICS),
        (ScratchA, at::ALT_SPRITE_A),
        (HeadDirection, at::ALT_SPRITE_HEAD_DIR),
        (CelFlags, at::ALT_SPRITE_CEL_FLAGS),
        (ObjectPriority, at::ALT_SPRITE_OBJ_PRIO),
        (ScratchD, at::ALT_SPRITE_D),
        (Flags2, at::ALT_SPRITE_FLAGS2),
        (Floor, at::ALT_SPRITE_FLOOR),
        (AiState, at::ALT_SPRITE_SPAWNED_FLAG),
        (Flags3, at::ALT_SPRITE_FLAGS3),
        (ScratchB, at::ALT_SPRITE_B),
        (ScratchC, at::ALT_SPRITE_C),
        (ScratchE, at::ALT_SPRITE_E),
        (Subtype2, at::ALT_SPRITE_SUBTYPE2),
        (Z, at::ALT_SPRITE_HEIGHT_ABOVE_SHADOW),
        (MainDelay, at::ALT_SPRITE_DELAY_MAIN),
        (ScratchI, at::ALT_SPRITE_I),
        (IgnoreProjectile, at::ALT_SPRITE_MAYBE_IGNORE_PROJECTILE),
    ]
};

pub struct SpriteTransientSnapshot([u8; 24]);

impl Game<'_> {
    pub fn cached_sprite_present(&self, index: usize) -> bool {
        self.get_u8(TRANSITION_FIELDS[0].1 + index) != 0
    }

    pub fn clear_cached_sprite(&mut self, index: usize) {
        self.set_u8(TRANSITION_FIELDS[0].1 + index, 0);
    }

    /// Saves the original fields before publishing cached fields into the live
    /// slot. Each write is immediate; this does not install a second authority.
    pub fn activate_cached_sprite(&mut self, index: usize) -> SpriteTransientSnapshot {
        let backup = TRANSITION_FIELDS.map(|(field, _)| self.sprite(index).field(field));
        for (field, cached) in TRANSITION_FIELDS {
            self.set_sprite_field(index, field, self.get_u8(cached + index));
        }
        SpriteTransientSnapshot(backup)
    }

    pub fn restore_sprite_transient(&mut self, index: usize, snapshot: SpriteTransientSnapshot) {
        for ((field, _), value) in TRANSITION_FIELDS.into_iter().zip(snapshot.0) {
            self.set_sprite_field(index, field, value);
        }
    }

    /// Captures one transition slot with the original pre-check/post-check
    /// write order. Paused and special states retain only the first six fields.
    pub fn cache_sprite_for_transition(&mut self, index: usize) {
        use SpriteField::*;
        self.clear_cached_sprite(index);
        for (field, cached) in [
            (Kind, at::ALT_SPRITE_TYPE),
            (XLow, at::ALT_SPRITE_X_LO),
            (Graphics, at::ALT_SPRITE_GRAPHICS),
            (XHigh, at::ALT_SPRITE_X_HI),
            (YLow, at::ALT_SPRITE_Y_LO),
            (YHigh, at::ALT_SPRITE_Y_HI),
        ] {
            self.set_u8(cached + index, self.sprite(index).field(field));
        }
        if self.sprite(index).pause() != 0 || matches!(self.sprite(index).state(), 4 | 10) {
            return;
        }
        for &(field, cached) in TRANSITION_FIELDS
            .iter()
            .filter(|(field, _)| !matches!(field, Kind | XLow | XHigh | YLow | YHigh | Graphics))
        {
            self.set_u8(cached + index, self.sprite(index).field(field));
        }
    }

    pub fn set_sprite_field(&mut self, index: usize, field: SpriteField, value: u8) {
        self.sprite_mut(index).set_field(field, value);
    }

    pub fn set_sprite_signed_field(&mut self, index: usize, field: SpriteField, value: i8) {
        self.sprite_mut(index).set_signed_field(field, value);
    }

    pub fn set_sprite_x(&mut self, index: usize, value: u16) {
        self.sprite_mut(index).set_x(value);
    }

    pub fn set_sprite_y(&mut self, index: usize, value: u16) {
        self.sprite_mut(index).set_y(value);
    }

    pub fn set_sprite_scratch_n_word(&mut self, index: usize, value: u16) {
        self.sprite_mut(index).set_scratch_n_word(value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_state::GameState;
    use crate::z3_mapping::{OriginalAccess, OriginalImage};

    #[test]
    fn action_delay_tick_preserves_other_fields_and_slots() {
        for slot in [0, 15] {
            let mut bytes = GameState::filled(0xa5);
            let mut game = Game::new(&mut bytes);
            game.set_sprite_main_delay(slot, 0);
            game.set_sprite_aux1_delay(slot, 1);
            game.set_sprite_aux2_delay(slot, 0xff);
            game.set_sprite_aux3_delay(slot, 0x80);
            let mut expected = game.memory().to_image();
            expected[0xe00 + slot] = 0;
            expected[0xe10 + slot] = 0xfe;
            expected[0xee0 + slot] = 0x7f;
            game.sprite_mut(slot).tick_action_delays();
            assert_eq!(game.memory().to_image(), expected);
        }
    }

    #[test]
    fn cache_activation_observes_raw_patches_and_restores_only_declared_fields() {
        let mut bytes =
            GameState::from_image(&std::array::from_fn(|index| (index as u8).wrapping_mul(37)));
        let mut game = Game::new(&mut bytes);
        let slot = 15;
        game.set_sprite_state(slot, 9);
        game.set_sprite_pause(slot, 0);
        game.cache_sprite_for_transition(slot);
        // A replay patch to cached X is visible without any synchronization.
        game.write_u8(0x1d20 + slot, 0xee);
        let mut expected = game.memory().to_image();
        let saved = game.activate_cached_sprite(slot);
        assert_eq!(game.sprite(slot).x_low(), 0xee);
        game.set_sprite_x_low(slot, 0xa1);
        game.set_sprite_aux4_delay(slot, 0x77);
        game.set_sprite_unknown3(slot, 0x88);
        expected[0xf10 + slot] = 0x77;
        expected[0x1fa1c + slot] = 0x88;
        game.restore_sprite_transient(slot, saved);
        assert_eq!(game.memory().to_image(), expected);
        assert!(game.cached_sprite_present(slot));
        game.clear_cached_sprite(slot);
        assert!(!game.cached_sprite_present(slot));
    }

    #[test]
    fn slot_identity_reverse_search_and_inactive_bytes_are_preserved() {
        assert_eq!(SpriteSlot::new(15).unwrap().index(), 15);
        assert_eq!(SpriteSlot::new(16), None);
        assert_eq!(SpriteSlot::new(0xff), None);
        assert_eq!(
            SpriteSlot::all()
                .rev()
                .map(SpriteSlot::index)
                .collect::<Vec<_>>(),
            (0..16).rev().collect::<Vec<_>>()
        );
        let mut bytes = GameState::from_image(&std::array::from_fn(|index| index as u8));
        let mut game = Game::new(&mut bytes);
        for slot in SpriteSlot::all() {
            game.sprites_mut().get(slot).set_state(0xff);
        }
        assert_eq!(game.sprites().find_inactive_rev(), None);
        game.set_sprite_state(3, 0);
        game.set_sprite_state(15, 0);
        let before = game.memory().to_image();
        assert_eq!(game.sprites().find_inactive_rev(), SpriteSlot::new(15));
        // Searching and reading an inactive slot must not initialize or clear it.
        let slot = game.sprites().get(SpriteSlot::new(15).unwrap());
        assert_eq!(slot.kind(), before[0xe20 + 15]);
        assert_eq!(slot.scratch_a(), before[0xd90 + 15]);
        assert_eq!(game.memory().to_image(), before);
        game.set_sprite_state(15, 0x80);
        assert_eq!(game.sprites().find_inactive_rev(), SpriteSlot::new(3));
    }

    #[test]
    fn raw_words_alias_adjacent_slots_and_the_next_array() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        game.set_sprite_scratch_n_word(7, 0xabcd);
        assert_eq!(game.sprite(14).scratch_n(), 0xcd);
        assert_eq!(game.sprite(15).scratch_n(), 0xab);
        assert_eq!(game.sprite(7).scratch_n(), 0);
        assert_eq!(game.sprite(7).scratch_n_word(), 0xabcd);
        game.set_sprite_scratch_n(15, 0x12);
        assert_eq!(game.sprite(7).scratch_n_word(), 0x12cd);
        game.write_u16(0xd1f, 0x5678);
        assert_eq!(game.sprite(15).x_low(), 0x78);
        assert_eq!(game.sprite(0).y_high(), 0x56);
    }

    #[test]
    fn legacy_sentinel_access_keeps_the_original_address_instead_of_clamping() {
        let mut bytes =
            GameState::from_image(&std::array::from_fn(|index| (index ^ (index >> 8)) as u8));
        let mut game = Game::new(&mut bytes);
        assert_eq!(game.sprite(0xff).x_low(), game.read_u8(0xd10 + 0xff));
        assert_eq!(game.sprite(0xff).z(), game.read_u8(0xf70 + 0xff));
        game.set_sprite_floor(0xff, 0xfe);
        assert_eq!(game.read_u8(0xf20 + 0xff), 0xfe);
        assert_ne!(game.sprite(15).floor(), 0xfe);
    }

    #[test]
    fn named_slot_writes_match_the_whole_canonical_image() {
        let mut expected =
            GameState::from_image(&std::array::from_fn(|index| (index.wrapping_mul(37)) as u8));
        let mut actual = expected.clone();
        {
            let mut game = Game::new(&mut expected);
            for slot in [0, 7, 15, 0xff] {
                game.write_u8(0xd10 + slot, 0xfe);
                game.write_u8(0xd30 + slot, 0xff);
                game.write_u8(0xd00 + slot, 0x34);
                game.write_u8(0xd20 + slot, 0x12);
                game.write_u8(0xd70 + slot, 0xff);
                game.write_u8(0xd50 + slot, (-2i8) as u8);
                game.write_u8(0xdd0 + slot, 0xff);
                game.write_u8(0xe40 + slot, 0xa5);
                game.write_u8(0xe50 + slot, 0x80);
                game.write_u8(0xf50 + slot, 0x67);
                game.write_u8(0x1f9c2 + slot, 0x98);
                game.write_u16(0xbc0 + slot * 2, 0xabcd);
            }
        }
        {
            let mut game = Game::new(&mut actual);
            for slot in [0, 7, 15, 0xff] {
                game.set_sprite_x(slot, 0xfffe);
                game.set_sprite_y(slot, 0x1234);
                game.set_sprite_subpixel_x(slot, 0xff);
                game.set_sprite_velocity_x(slot, (-2i8) as u8);
                game.set_sprite_state(slot, 0xff);
                game.set_sprite_flags2(slot, 0xa5);
                game.set_sprite_health(slot, 0x80);
                game.set_sprite_cel_flags(slot, 0x67);
                game.set_sprite_scratch_i(slot, 0x98);
                game.set_sprite_scratch_n_word(slot, 0xabcd);
            }
        }
        assert_eq!(actual, expected);
    }
}
