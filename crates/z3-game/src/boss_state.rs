//! Working memory of the original bosses, which share one block of bytes.

use crate::fields::CONTROLLER_SCRATCH;
use crate::game::Game;
use crate::game_state::GameState;

/// The controllers' bytes, free while a boss is present, with explicitly overlapping named interpretations.
/// Orbit outputs, compact Arrghi positions, Helmasaur tail/leg/control bytes
/// and Trinexx words are aliases, not separately owned fields or eight-slot
/// buffers. A lane indexed past its end reads the next one.
#[derive(Clone, Copy)]
pub struct BossWorkspaceRef<'a> {
    bytes: &'a GameState,
}
pub struct BossWorkspaceMut<'a> {
    bytes: &'a mut GameState,
}
impl BossWorkspaceMut<'_> {
    pub fn as_read_only(&self) -> BossWorkspaceRef<'_> {
        BossWorkspaceRef { bytes: self.bytes }
    }
}
pub trait BossMemory {
    fn boss_workspace(&self) -> BossWorkspaceRef<'_>;
    fn boss_workspace_mut(&mut self) -> BossWorkspaceMut<'_>;
}
impl BossMemory for Game<'_> {
    fn boss_workspace(&self) -> BossWorkspaceRef<'_> {
        BossWorkspaceRef {
            bytes: self.memory(),
        }
    }
    fn boss_workspace_mut(&mut self) -> BossWorkspaceMut<'_> {
        BossWorkspaceMut {
            bytes: self.bytes_mut(),
        }
    }
}
macro_rules! boss_indexed_fields {
    ($($get:ident, $set:ident, $read:ident, $write:ident => $offset:literal;)*) => {
        impl BossWorkspaceRef<'_> { $(pub fn $get(&self, index: usize) -> u8 { self.bytes.get_u8(CONTROLLER_SCRATCH + $offset + index) })* }
        impl BossWorkspaceMut<'_> { $(pub fn $get(&self, index: usize) -> u8 { self.as_read_only().$get(index) }
            pub fn $set(&mut self, index: usize, value: u8) { self.bytes.set_u8(CONTROLLER_SCRATCH + $offset + index, value); })* }
        pub trait BossLanes { $(fn $read(&self, index: usize) -> u8; fn $write(&mut self, index: usize, value: u8);)* }
        impl BossLanes for Game<'_> { $(fn $read(&self, index: usize) -> u8 { self.boss_workspace().$get(index) }
            fn $write(&mut self, index: usize, value: u8) { self.boss_workspace_mut().$set(index, value); })* }
    };
}
boss_indexed_fields! {
    orbit_x_low, set_orbit_x_low, boss_orbit_x_low, set_boss_orbit_x_low => 0x10;
    orbit_x_high, set_orbit_x_high, boss_orbit_x_high, set_boss_orbit_x_high => 0x20;
    orbit_y_low, set_orbit_y_low, boss_orbit_y_low, set_boss_orbit_y_low => 0x30;
    orbit_y_high, set_orbit_y_high, boss_orbit_y_high, set_boss_orbit_y_high => 0x40;
    arrghi_x_low, set_arrghi_x_low, boss_arrghi_x_low, set_boss_arrghi_x_low => 0x08;
    arrghi_x_high, set_arrghi_x_high, boss_arrghi_x_high, set_boss_arrghi_x_high => 0x18;
    arrghi_y_low, set_arrghi_y_low, boss_arrghi_y_low, set_boss_arrghi_y_low => 0x28;
    arrghi_y_high, set_arrghi_y_high, boss_arrghi_y_high, set_boss_arrghi_y_high => 0x38;
    helmasaur_leg_frame, set_helmasaur_leg_frame, boss_helmasaur_leg_frame, set_boss_helmasaur_leg_frame => 0x08;
    helmasaur_tail_x, set_helmasaur_tail_x, boss_helmasaur_tail_x, set_boss_helmasaur_tail_x => 0x0d;
    helmasaur_tail_y, set_helmasaur_tail_y, boss_helmasaur_tail_y, set_boss_helmasaur_tail_y => 0x1d;
    trinexx_control, set_trinexx_control, boss_trinexx_control, set_boss_trinexx_control => 0x08;
}
macro_rules! boss_byte_fields {
    ($($get:ident, $set:ident, $read:ident, $write:ident => $offset:literal;)*) => {
        impl BossWorkspaceRef<'_> { $(pub fn $get(&self) -> u8 { self.bytes.get_u8(CONTROLLER_SCRATCH + $offset) })* }
        impl BossWorkspaceMut<'_> { $(pub fn $get(&self) -> u8 { self.as_read_only().$get() }
            pub fn $set(&mut self, value: u8) { self.bytes.set_u8(CONTROLLER_SCRATCH + $offset, value); })* }
        pub trait BossBytes { $(fn $read(&self) -> u8; fn $write(&mut self, value: u8);)* }
        impl BossBytes for Game<'_> { $(fn $read(&self) -> u8 { self.boss_workspace().$get() }
            fn $write(&mut self, value: u8) { self.boss_workspace_mut().$set(value); })* }
    };
}
boss_byte_fields! {
    orbit_phase_low, set_orbit_phase_low, boss_orbit_phase_low, set_boss_orbit_phase_low => 0x08;
    orbit_phase_high, set_orbit_phase_high, boss_orbit_phase_high, set_boss_orbit_phase_high => 0x09;
    orbit_radius, set_orbit_radius, boss_orbit_radius, set_boss_orbit_radius => 0x0a;
    orbit_count, set_orbit_count, boss_orbit_count, set_boss_orbit_count => 0x0b;
    orbit_speed, set_orbit_speed, boss_orbit_speed, set_boss_orbit_speed => 0x0c;
    helmasaur_animation_clock, set_helmasaur_animation_clock, boss_helmasaur_animation_clock, set_boss_helmasaur_animation_clock => 0x0c;
    helmasaur_phase_low, set_helmasaur_phase_low, boss_helmasaur_phase_low, set_boss_helmasaur_phase_low => 0x2d;
    helmasaur_turn, set_helmasaur_turn, boss_helmasaur_turn, set_boss_helmasaur_turn => 0x2e;
    helmasaur_radius, set_helmasaur_radius, boss_helmasaur_radius, set_boss_helmasaur_radius => 0x2f;
    helmasaur_swing_state, set_helmasaur_swing_state, boss_helmasaur_swing_state, set_boss_helmasaur_swing_state => 0x30;
    helmasaur_velocity_low, set_helmasaur_velocity_low, boss_helmasaur_velocity_low, set_boss_helmasaur_velocity_low => 0x31;
    helmasaur_velocity_high, set_helmasaur_velocity_high, boss_helmasaur_velocity_high, set_boss_helmasaur_velocity_high => 0x32;
    helmasaur_next_tail, set_helmasaur_next_tail, boss_helmasaur_next_tail, set_boss_helmasaur_next_tail => 0x33;
    trinexx_target_x_low, set_trinexx_target_x_low, boss_trinexx_target_x_low, set_boss_trinexx_target_x_low => 0x08;
    trinexx_target_y_low, set_trinexx_target_y_low, boss_trinexx_target_y_low, set_boss_trinexx_target_y_low => 0x09;
    trinexx_bend, set_trinexx_bend, boss_trinexx_bend, set_boss_trinexx_bend => 0x0a;
    trinexx_direction, set_trinexx_direction, boss_trinexx_direction, set_boss_trinexx_direction => 0x0b;
    trinexx_clock, set_trinexx_clock, boss_trinexx_clock, set_boss_trinexx_clock => 0x0c;
    trinexx_delay, set_trinexx_delay, boss_trinexx_delay, set_boss_trinexx_delay => 0x0d;
    trinexx_startup_delay, set_trinexx_startup_delay, boss_trinexx_startup_delay, set_boss_trinexx_startup_delay => 0x0e;
    trinexx_tail_phase_low, set_trinexx_tail_phase_low, boss_trinexx_tail_phase_low, set_boss_trinexx_tail_phase_low => 0x0f;
    trinexx_ready, set_trinexx_ready, boss_trinexx_ready, set_boss_trinexx_ready => 0x10;
}
macro_rules! boss_word_fields {
    ($($get:ident, $set:ident, $read:ident, $write:ident => $offset:literal;)*) => {
        impl BossWorkspaceRef<'_> { $(pub fn $get(&self) -> u16 {
            self.bytes.get_u16(CONTROLLER_SCRATCH + $offset) })* }
        impl BossWorkspaceMut<'_> { $(pub fn $get(&self) -> u16 { self.as_read_only().$get() }
            pub fn $set(&mut self, value: u16) { self.bytes.set_u16(CONTROLLER_SCRATCH + $offset, value); })* }
        pub trait BossWords { $(fn $read(&self) -> u16; fn $write(&mut self, value: u16);)* }
        impl BossWords for Game<'_> { $(fn $read(&self) -> u16 { self.boss_workspace().$get() }
            fn $write(&mut self, value: u16) { self.boss_workspace_mut().$set(value); })* }
    };
}
// The odd words below intentionally include neighboring byte fields. In
// particular Trinexx's phase HIGH byte IS the ready flag, never a private copy.
boss_word_fields! {
    orbit_phase, set_orbit_phase, boss_orbit_phase, set_boss_orbit_phase => 0x08;
    helmasaur_phase, set_helmasaur_phase, boss_helmasaur_phase, set_boss_helmasaur_phase => 0x2d;
    helmasaur_velocity, set_helmasaur_velocity, boss_helmasaur_velocity, set_boss_helmasaur_velocity => 0x31;
    trinexx_tail_phase, set_trinexx_tail_phase, boss_trinexx_tail_phase, set_boss_trinexx_tail_phase => 0x0f;
}

#[cfg(test)]
mod tests;
