//! Persistent progress through the adventure, owned as Rust data.

use core::any::Any;

use crate::fields::{Place, QUEST_PROGRESS};
use crate::game::Game;
use crate::game_state::GameState;
use crate::quest::Stored;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct StoryState {
    /// Chapter reached: 0 at the start, 1 armed, 2 after the escape, 3 after the wizard.
    pub progress: u8,
    /// One bit per early event.
    pub events: u8,
    /// Set of markers shown on the world map.
    pub map_marker: u8,
    /// One bit per optional event.
    pub side_events: u8,
}

const PLACES: [Place; 2] = [
    Place::new(QUEST_PROGRESS, 3),
    Place::new(QUEST_PROGRESS.at(4), 1),
];

impl StoryState {
    fn field(&mut self, place: usize, offset: usize) -> &mut u8 {
        match (place, offset) {
            (0, 0) => &mut self.progress,
            (0, 1) => &mut self.events,
            (0, _) => &mut self.map_marker,
            _ => &mut self.side_events,
        }
    }
}

impl Stored for StoryState {
    fn name(&self) -> &'static str {
        "story"
    }

    fn places(&self) -> &'static [Place] {
        &PLACES
    }

    fn byte(&self, place: usize, offset: usize) -> u8 {
        *Self::field(&mut (*self).clone(), place, offset)
    }

    fn set_byte(&mut self, place: usize, offset: usize, value: u8) {
        *self.field(place, offset) = value;
    }
}

/// Reaches this quest's state inside the engine's memory.
///
/// Panics if another quest is active: story code must not run then.
pub trait StoryAccess {
    fn story(&self) -> &StoryState;
    fn story_mut(&mut self) -> &mut StoryState;
}

impl StoryAccess for GameState {
    fn story(&self) -> &StoryState {
        let state: &dyn Any = self.quest_state();
        state.downcast_ref().expect("original quest is active")
    }

    fn story_mut(&mut self) -> &mut StoryState {
        let state: &mut dyn Any = self.quest_state_mut();
        state.downcast_mut().expect("original quest is active")
    }
}

impl StoryAccess for Game<'_> {
    fn story(&self) -> &StoryState {
        self.memory().story()
    }

    fn story_mut(&mut self) -> &mut StoryState {
        self.bytes_mut().story_mut()
    }
}
