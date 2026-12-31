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
}
