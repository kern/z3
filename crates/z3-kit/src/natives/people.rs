use super::Mind;
use z3_engine::fields as at;
use z3_engine::sprite::SpriteHooks;

/// Someone who asks waits in stage 0, hears the answer in stage 1, and does
/// what was agreed in stage 2.
impl<H: SpriteHooks> Mind<'_, '_, H> {
    /// Says something once the hero talks to them. True in that turn.
    pub fn is_told(&mut self, k: usize, message: u16) -> bool {
        self.body().sprite_show_solicited_message(k, message) & 0x100 != 0
    }

    /// Asks once the hero talks to them.
    pub fn asks(&mut self, k: usize, question: u16) -> bool {
        let asked = self.is_told(k, question);
        if asked {
            self.game.set_sprite_ai_state(k, 1);
        }
        asked
    }

    /// Whether the hero chose the first answer, which is yes.
    #[must_use]
    pub fn hears_yes(&self) -> bool {
        self.game.get_u8(at::CHOICE_IN_MULTISELECT_BOX) == 0
    }

    /// Says what comes of an answer, and goes on or waits again. Returns
    /// whether they agreed.
    pub fn settles(&mut self, k: usize, agreed: bool, [yes, no]: [u16; 2]) -> bool {
        self.show_message(if agreed { yes } else { no });
        self.game.set_sprite_ai_state(k, if agreed { 2 } else { 0 });
        agreed
    }

    /// Says something at once, wherever the hero is.
    pub fn says(&mut self, message: u16) {
        self.game.set_u16(at::DIALOGUE_MESSAGE_INDEX, message);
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
            self.game.set_u8(at::LINK_SPEED_SETTING, 0);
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
