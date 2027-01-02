//! People who walk about and look at the hero.

use crate::natives::Mind;
use z3_engine::characters::sprite::SpriteHooks;

/// The stages of someone who asks.
pub const WAITS: u8 = 0;
pub const ASKED: u8 = 1;
pub const AGREED: u8 = 2;

/// What the engine adds to the way to look when something was said.
const WAS_SAID: u16 = 0x100;

/// Whether something was said, by what showing it returned.
#[must_use]
pub const fn was_said(shown: u16) -> bool {
    shown & WAS_SAID != 0
}

/// Someone who asks waits in stage 0, hears the answer in stage 1, and does
/// what was agreed in stage 2.
impl<H: SpriteHooks> Mind<'_, '_, H> {
    /// Says something once the hero talks to them. True in that turn.
    pub fn is_told(&mut self, k: usize, message: u16) -> bool {
        was_said(self.body().sprite_show_solicited_message(k, message))
    }

    /// Asks once the hero talks to them.
    pub fn asks(&mut self, k: usize, question: u16) -> bool {
        let asked = self.is_told(k, question);
        if asked {
            self.game.set_sprite_ai_state(k, ASKED);
        }
        asked
    }

    /// Whether the hero begins to do something with what is before them.
    #[must_use]
    pub fn presses_action(&self) -> bool {
        const ACTION: u8 = 0x80;
        self.game.buttons().pressed_more & ACTION != 0
    }

    /// Whether the hero chose the first answer, which is yes.
    #[must_use]
    pub fn hears_yes(&self) -> bool {
        self.game.dialogue().choice == 0
    }

    /// Says what comes of an answer, and goes on or waits again. Returns
    /// whether they agreed.
    pub fn settles(&mut self, k: usize, agreed: bool, [yes, no]: [u16; 2]) -> bool {
        self.show_message(if agreed { yes } else { no });
        self.game
            .set_sprite_ai_state(k, if agreed { AGREED } else { WAITS });
        agreed
    }

    /// Says something at once, wherever the hero is.
    pub fn says(&mut self, message: u16) {
        self.game.dialogue_mut().number = message;
        self.show_message_minimal();
    }

    pub fn show_solicited_message(&mut self, k: usize, message: u16) -> u16 {
        self.body().sprite_show_solicited_message(k, message)
    }

    /// Says something to whoever touches them. The lowest bits are the way to
    /// look, and bit 8 says that they do.
    pub fn show_message_on_contact(&mut self, k: usize, message: u16) -> u16 {
        self.body().sprite_show_message_on_contact(k, message)
    }

    /// Whether the hero is doing something that nobody should disturb.
    pub fn check_if_link_is_busy(&mut self) -> bool {
        self.body().sprite_check_if_link_is_busy()
    }

    /// Nobody walks through them.
    pub fn behave_as_barrier(&mut self, k: usize) {
        self.body().sprite_behave_as_barrier(k);
    }

    /// Turns the body after the head. Whether it is there.
    pub fn track_body_to_head(&mut self, k: usize) -> bool {
        self.body().sprite_track_body_to_head(k)
    }

    /// Stops a hero who runs into them.
    pub fn stops_hero(&mut self, k: usize) {
        if self.check_damage_same_layer(k) {
            self.nullify_hookshot_drag();
            self.game.hero_mut().gait = 0;
            self.link_cancel_dash();
        }
    }

    /// Gives the hero something, who holds it up.
    pub fn gives(&mut self, item: u8) {
        self.host.link_receive_item(self.game, item, 0);
    }

    /// Takes the next of some poses, each for so many turns. Field A counts
    /// them. False once all are over.
    pub fn next_pose(&mut self, k: usize, poses: &[(u8, u8)]) -> bool {
        let next = self.game.sprite(k).scratch_a();
        let Some(&(pose, turns)) = poses.get(usize::from(next)) else {
            return false;
        };
        self.game.set_sprite_graphics(k, pose);
        self.game.set_sprite_main_delay(k, turns);
        self.game.set_sprite_scratch_a(k, next + 1);
        true
    }
}
