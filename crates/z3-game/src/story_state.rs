//! Persistent progress through the adventure, owned as Rust data.

use core::any::Any;

use crate::game::Game;
use crate::game_state::GameState;
use z3_engine::stored;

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
    /// How the shell of the three-headed boss turns red, and blue.
    pub red_fade: Fade,
    pub blue_fade: Fade,
    /// In the digging game: the tries, and the prize once it was found.
    pub holes_dug: u8,
    pub dug_up_prize: u8,
}

/// A slow change of colors.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Fade {
    pub delay: u8,
    pub step: u8,
}

stored! { StoryState, "story";
    QUEST_PROGRESS: progress, u8;
    QUEST_PROGRESS + 1: events, u8;
    QUEST_PROGRESS + 2: map_marker, u8;
    QUEST_PROGRESS + 4: side_events, u8;
    WARP_FADE_DELAY_A: red_fade.delay, u8;
    WARP_FADE_DELAY_B: blue_fade.delay, u8;
    WARP_FADE_STEP_A: red_fade.step, u8;
    WARP_FADE_STEP_B: blue_fade.step, u8;
    SCENE_TABLE + 0xfe: dug_up_prize, u8;
    SCENE_TABLE + 0xff: holes_dug, u8;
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
