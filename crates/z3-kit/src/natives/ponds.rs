//! Waters that someone lives in: one gives back what is thrown in, or better,
//! and one lets the hero carry more for money.

use super::Mind;
use z3_engine::fields as at;
use z3_engine::numbers::Amount;
use z3_engine::sprite::SpriteHooks;

/// What a quest shows while someone comes out of the water.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Pond {
    /// The hero stands still, and what glitters around them is gone.
    Stills,
    /// She comes: it grows dark, to a song of her own.
    Darkens,
    /// One step darker or lighter.
    Fades,
    /// She is there.
    Shows,
    /// She begins to go.
    Dissolves,
    /// All is as before.
    Clears,
}

/// What is said at a water that things are thrown into.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WishSays {
    pub asks: u16,
    pub chooses: u16,
    pub no: u16,
    /// Did you throw this in?
    pub is_yours: u16,
    /// Are you sure?
    pub is_sure: u16,
    /// You are honest, and get it back.
    pub honest: u16,
    /// About five better things.
    pub about: [u16; 5],
}

/// What comes of a thing that was thrown in: the better one, what is said
/// with it, and what about it once the hero has it, if anything.
pub type Wish = (Option<u8>, u16, u8);

/// What is said at a water that money is thrown into, and how much.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WellSays {
    pub asks: u16,
    pub how_much: u16,
    pub no: u16,
    pub thanks: u16,
    pub offers: u16,
    pub bombs: u16,
    pub arrows: u16,
    pub has_all: u16,
    pub tells_luck: u16,
    pub lucks: [u16; 4],
    /// Two choices for the first time, and two for later.
    pub prices: [u8; 4],
}

/// A number below 100 as it is written, a digit in each half.
const fn in_tens(number: u8) -> u8 {
    number / 10 * 16 + number % 10
}

impl<H: SpriteHooks> Mind<'_, '_, H> {
    /// A water that gives back what is thrown in, and sometimes something better.
    /// `throws` takes a choice of the list out of the hero's hands and says how many
    /// there were and how it looks; `wish` what comes of it; `keeps` what stays with
    /// the hero.
    pub fn wishing_water(
        &mut self,
        slot: usize,
        says: &WishSays,
        wish: &dyn Fn(u8) -> Wish,
        throws: &mut impl FnMut(&mut Self, usize) -> (u8, u8),
        keeps: &mut impl FnMut(&mut Self, usize, u8),
        does: &mut impl FnMut(&mut Self, usize, Pond),
    ) {
        match self.game.sprite(slot).ai_state() {
            0 => {
                self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 0);
                if self.game.sprite(slot).main_delay() != 0 || self.check_if_link_is_busy() {
                    return;
                }
                if self.show_message_on_contact(slot, says.asks) & 0x100 != 0 {
                    self.game.set_sprite_ai_state(slot, 1);
                    does(self, slot, Pond::Stills);
                    self.game.set_u8(at::LINK_DIRECTION_FACING, 0);
                    self.game.set_sprite_head_direction(slot, 0);
                }
            }
            1 => {
                if self.hears_yes() {
                    self.show_message(says.chooses);
                    self.game.set_sprite_ai_state(slot, 2);
                    self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 1);
                } else {
                    self.show_message(says.no);
                    self.game.set_sprite_ai_state(slot, 0);
                    self.game.set_sprite_main_delay(slot, 0xff);
                }
            }
            2 => {
                self.game.set_sprite_ai_state(slot, 3);
                let choice = usize::from(self.game.get_u8(at::CHOICE_IN_MULTISELECT_BOX));
                self.game.set_sprite_scratch_c(slot, choice as u8);
                let (item, picture) = throws(self, choice);
                self.game.set_sprite_graphics(slot, picture);
                self.game.set_sprite_scratch_d(slot, item);
                self.game.set_sprite_main_delay(slot, 0xff);
            }
            3 => {
                let own = self.game.sprite(slot).kind();
                if self.game.sprite(slot).main_delay() == 0
                    && let Some((spawned, info)) = self.spawn_from(slot, own)
                {
                    self.set_sprite_x(spawned, info.r0_x);
                    self.set_sprite_y(spawned, info.r2_y.wrapping_sub(80));
                    self.game.set_u8(at::MUSIC_CONTROL, 0x1b);
                    self.game.set_u8(at::LAST_MUSIC_CONTROL, 0);
                    self.game.set_sprite_scratch_b(spawned, 1);
                    does(self, slot, Pond::Darkens);
                    self.game.set_sprite_scratch_e(slot, spawned as u8);
                    self.game.set_sprite_ai_state(slot, 4);
                    self.game.set_sprite_main_delay(slot, 0xff);
                }
            }
            4 => {
                if self.game.get_u8(at::FRAME_COUNTER) & 7 == 0 {
                    does(self, slot, Pond::Fades);
                    if self.game.get_u8(at::PALETTE_FILTER_COUNTDOWN) == 0 {
                        self.show_message(says.is_yours);
                        does(self, slot, Pond::Shows);
                        self.game.set_sprite_ai_state(slot, 5);
                    }
                }
            }
            5 => {
                let next = if self.hears_yes() { 6 } else { 11 };
                self.game.set_sprite_ai_state(slot, next);
            }
            6 => {
                self.game.set_sprite_ai_state(slot, 7);
                let (better, message, about) = wish(self.game.sprite(slot).graphics());
                if let Some(better) = better {
                    self.game.set_sprite_graphics(slot, better);
                    self.game.set_sprite_head_direction(slot, about);
                }
                self.show_message(message);
            }
            7 => {
                let choice = usize::from(self.game.sprite(slot).scratch_c());
                let count = self.game.sprite(slot).scratch_d();
                keeps(self, choice, count);
                does(self, slot, Pond::Dissolves);
                self.game.set_sprite_ai_state(slot, 8);
            }
            8 => {
                if self.game.get_u8(at::FRAME_COUNTER) & 7 == 0 {
                    does(self, slot, Pond::Fades);
                    match self.game.get_u8(at::PALETTE_FILTER_COUNTDOWN) {
                        30 => {
                            let spawned = usize::from(self.game.sprite(slot).scratch_e());
                            self.game.set_sprite_state(spawned, 0);
                        }
                        0 => self.game.set_sprite_ai_state(slot, 9),
                        _ => {}
                    }
                }
            }
            9 => {
                does(self, slot, Pond::Clears);
                let item = self.game.sprite(slot).graphics();
                self.host.link_receive_item(self.game, item, 2);
                self.game.set_sprite_ai_state(slot, 10);
            }
            10 => {
                let head_direction = self.game.sprite(slot).head_direction();
                if head_direction != 0 {
                    self.show_message(says.about[usize::from(head_direction - 1)]);
                }
                self.game.set_sprite_ai_state(slot, 0);
                self.game.set_sprite_main_delay(slot, 0xff);
            }
            11 => {
                self.show_message(says.is_sure);
                self.game.set_sprite_ai_state(slot, 12);
            }
            12 => {
                let next = if self.hears_yes() { 13 } else { 6 };
                self.game.set_sprite_ai_state(slot, next);
            }
            13 => {
                self.show_message(says.honest);
                self.game.set_sprite_ai_state(slot, 7);
            }
            _ => {}
        }
    }

    /// A water that money is thrown into. For every hundred the hero may carry more
    /// of one thing, and otherwise their luck changes. `throws` shows the money.
    pub fn money_water(
        &mut self,
        k: usize,
        says: &WellSays,
        throws: &mut impl FnMut(&mut Self, u8),
        does: &mut impl FnMut(&mut Self, usize, Pond),
    ) {
        match self.game.sprite(k).ai_state() {
            0 => {
                self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 0);
                if self.game.sprite(k).main_delay() == 0
                    && !self.check_if_link_is_busy()
                    && self.show_message_on_contact(k, says.asks) & 0x100 != 0
                {
                    self.game.set_sprite_ai_state(k, 1);
                    does(self, k, Pond::Stills);
                    self.game.set_u8(at::LINK_DIRECTION_FACING, 0);
                }
            }
            1 => {
                if self.hears_yes() {
                    let i = usize::from(
                        (self.game.get_u8(at::LINK_BOMB_UPGRADES)
                            | self.game.get_u8(at::LINK_ARROW_UPGRADES))
                            != 0,
                    ) * 2;
                    self.game.set_sprite_graphics(k, i as u8);
                    self.game
                        .set_u8(at::DIALOGUE_NUMBER, in_tens(says.prices[i]));
                    self.game
                        .set_u8(at::DIALOGUE_NUMBER + 0x1, in_tens(says.prices[i + 1]));
                    self.show_message(says.how_much);
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 1);
                } else {
                    self.leaves_water(k, says.no);
                }
            }
            2 => {
                let i = usize::from(
                    self.game.sprite(k).graphics()
                        + self.game.get_u8(at::CHOICE_IN_MULTISELECT_BOX),
                );
                self.game
                    .set_u8(at::DIALOGUE_NUMBER + 0x1, in_tens(says.prices[i]));
                if self.game.amount(Amount::Money) < i64::from(says.prices[i]) {
                    self.leaves_water(k, says.no);
                } else {
                    self.game.set_sprite_scratch_d(k, says.prices[i]);
                    self.game.set_sprite_head_direction(k, i as u8);
                    self.game.set_sprite_ai_state(k, 3);
                }
            }
            3 => {
                let n = u16::from(self.game.sprite(k).scratch_d());
                self.game.set_sprite_main_delay(k, 80);
                self.game.add_amount(Amount::Money, -i64::from(n));
                let t = self
                    .game
                    .get_u8(at::LINK_RUPEES_IN_POND)
                    .wrapping_add(n as u8);
                self.game.set_u8(at::LINK_RUPEES_IN_POND, t);
                let choice = self.game.sprite(k).head_direction();
                throws(self, choice);
                if t >= 100 {
                    self.game.set_u8(at::LINK_RUPEES_IN_POND, t - 100);
                    self.game.set_sprite_ai_state(k, 5);
                } else {
                    self.game.set_u8(at::DIALOGUE_NUMBER, in_tens(t));
                    self.game.set_sprite_ai_state(k, 4);
                }
            }
            4 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.show_message(says.thanks);
                    self.game.set_sprite_ai_state(k, 13);
                }
            }
            5 => {
                if self.game.sprite(k).main_delay() == 0
                    && let Some((j, _)) = self.spawn_from(k, self.game.sprite(k).kind())
                {
                    self.set_sprite_x(j, self.sprite_x(k));
                    self.set_sprite_y(j, self.sprite_y(k).wrapping_sub(80));
                    self.game.set_u8(at::MUSIC_CONTROL, 0x1b);
                    self.game.set_u8(at::LAST_MUSIC_CONTROL, 0);
                    self.game.set_sprite_scratch_b(j, 1);
                    does(self, k, Pond::Darkens);
                    self.game.set_sprite_scratch_e(k, j as u8);
                    self.game.set_sprite_ai_state(k, 6);
                    self.game.set_sprite_main_delay(k, 255);
                }
            }
            6 => {
                if self.game.get_u8(at::FRAME_COUNTER) & 7 == 0 {
                    does(self, k, Pond::Fades);
                    if self.game.get_u16(at::PALETTE_FILTER_COUNTDOWN) == 0 {
                        self.show_message(says.offers);
                        does(self, k, Pond::Shows);
                        self.game.set_sprite_ai_state(k, 7);
                    }
                }
            }
            7 => {
                let next = if self.hears_yes() { 8 } else { 12 };
                self.game.set_sprite_ai_state(k, next);
            }
            state @ (8 | 12) => {
                const MAX_BOMBS: [u8; 8] = [0x10, 0x15, 0x20, 0x25, 0x30, 0x35, 0x40, 0x50];
                const MAX_ARROWS: [u8; 8] = [0x30, 0x35, 0x40, 0x45, 0x50, 0x55, 0x60, 0x70];
                let bomb = state == 8;
                let upgrade_addr = if bomb {
                    at::LINK_BOMB_UPGRADES
                } else {
                    at::LINK_ARROW_UPGRADES
                };
                let i = self.game.get_u8(upgrade_addr).wrapping_add(1);
                if i != 8 {
                    self.game.set_u8(upgrade_addr, i);
                    let value = if bomb {
                        MAX_BOMBS[usize::from(i)]
                    } else {
                        MAX_ARROWS[usize::from(i)]
                    };
                    self.game.set_u8(at::DIALOGUE_NUMBER, value);
                    self.game.set_u8(
                        if bomb {
                            at::LINK_BOMB_FILLER
                        } else {
                            at::LINK_ARROW_FILLER
                        },
                        value,
                    );
                    self.show_message(if bomb { says.bombs } else { says.arrows });
                } else {
                    self.game.add_amount(Amount::Money, 100);
                    self.show_message(says.has_all);
                }
                self.game.set_sprite_ai_state(k, 9);
            }
            9 => {
                does(self, k, Pond::Dissolves);
                self.game.set_sprite_ai_state(k, 10);
            }
            10 => {
                if self.game.get_u8(at::FRAME_COUNTER) & 7 == 0 {
                    does(self, k, Pond::Fades);
                    let countdown = self.game.get_u16(at::PALETTE_FILTER_COUNTDOWN);
                    if countdown == 30 {
                        let fairy = usize::from(self.game.sprite(k).scratch_e());
                        self.game.set_sprite_state(fairy, 0);
                    } else if countdown == 0 {
                        self.game.set_sprite_ai_state(k, 11);
                    }
                }
            }
            11 => {
                does(self, k, Pond::Clears);
                self.game.set_sprite_ai_state(k, 0);
                self.game.set_sprite_main_delay(k, 255);
            }
            13 => {
                self.show_message(says.tells_luck);
                self.game.set_sprite_ai_state(k, 14);
            }
            14 => {
                const L: [u8; 4] = [1, 0, 0, 2];
                let i = usize::from(self.random() & 3);
                self.game.set_u8(at::ITEM_DROP_LUCK, L[i]);
                self.game.set_u8(at::LUCK_KILL_COUNTER, 0);
                self.show_message(says.lucks[i]);
                self.game.set_sprite_ai_state(k, 0);
                self.game.set_sprite_main_delay(k, 255);
            }
            _ => {}
        }
    }

    /// Says so, and asks again after a while.
    pub fn leaves_water(&mut self, k: usize, message: u16) {
        self.show_message(message);
        self.game.set_sprite_ai_state(k, 0);
        self.game.set_sprite_main_delay(k, 255);
    }
}
