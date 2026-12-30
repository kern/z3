//! The engine's view of the state it is working on.

use crate::ancilla_state::{AncillaMut, AncillaRef};
use crate::game_state::GameState;
use crate::player_state::{PlayerMut, PlayerRef};

pub struct Game<'a> {
    bytes: &'a mut GameState,
}

impl<'a> Game<'a> {
    #[must_use]
    pub fn new(bytes: &'a mut GameState) -> Self {
        Self { bytes }
    }

    /// Borrows all live game memory, including Rust-owned domains.
    #[must_use]
    pub fn memory(&self) -> &GameState {
        self.bytes
    }

    #[must_use]
    pub fn world_state(&self) -> &crate::world_state::WorldState {
        self.bytes.world_state()
    }

    pub fn world_state_mut(&mut self) -> &mut crate::world_state::WorldState {
        self.bytes.world_state_mut()
    }

    /// Rules of the active adventure.
    #[must_use]
    pub fn quest(&self) -> &'static dyn crate::quest::Quest {
        self.bytes.quest()
    }

    /// Borrows the named player fields directly from the live state.
    #[must_use]
    pub fn player(&self) -> PlayerRef<'_> {
        PlayerRef::new(self.bytes)
    }

    /// Exclusively borrows the named player fields without copying state.
    #[must_use]
    pub fn player_mut(&mut self) -> PlayerMut<'_> {
        PlayerMut::new(self.bytes)
    }

    /// Borrows an effect slot without copying it.
    #[must_use]
    pub fn ancilla(&self, slot: usize) -> AncillaRef<'_> {
        AncillaRef::new(self.bytes, slot)
    }

    #[must_use]
    pub fn ancilla_mut(&mut self, slot: usize) -> AncillaMut<'_> {
        AncillaMut::new(self.bytes, slot)
    }

    /// Clears the hero's coordinates, speed and other working state.
    pub fn clear_hero_working_state(&mut self) {
        self.bytes
            .fill_field(crate::fields::LINK_Y_COORD.unbounded(), 0x70, 0);
    }

    /// The title screen clears all state from the room tiles on, two bytes in
    /// each of fifteen blocks at a time.
    pub fn clear_startup_block(&mut self, block: usize, offset: u16) {
        let start = crate::fields::DUNG_BG2.unbounded();
        self.bytes
            .set_u16(start + block * 0x2000 + usize::from(offset), 0);
    }

    /// Reborrows all game memory for translated units whose C entrypoints own
    /// their `Game` wrapper internally.
    pub fn bytes_mut(&mut self) -> &mut GameState {
        self.bytes
    }
}
