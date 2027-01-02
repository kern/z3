//! Waters that someone lives in: one gives back what is thrown in, or better,
//! and one lets the hero carry more for money.

use crate::natives::Mind;
use crate::natives::people::townsfolk::{WAITS, was_said};
use z3_engine::characters::sprite::SpriteHooks;
use z3_engine::state::numbers::Amount;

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

/// So many things can come back better.
pub const BETTER: usize = 5;
/// So many kinds of luck there are to have, and sums of money to throw.
pub const LUCKS: usize = 4;
pub const CHOICES: usize = 4;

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
    pub about: [u16; BETTER],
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
    pub lucks: [u16; LUCKS],
    /// Two choices for the first time, and two for later.
    pub prices: [u8; CHOICES],
}

/// A number below 100 as it is written, a digit in each half.
pub(super) const fn in_tens(number: u8) -> u8 {
    const HALF: u8 = 16;
    const TEN: u8 = 10;
    number / TEN * HALF + number % TEN
}

/// The longest pause.
const LONG: u8 = u8::MAX;
/// Turns from one step darker or lighter to the next. So many steps before it
/// is as light as ever, she is gone.
const FADES: u8 = 8;
const IS_GONE: u8 = 30;
/// How far above the middle of the water she appears, and her song.
const ABOVE: u16 = 80;
const SONG: u8 = 0x1b;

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
        /// What it does, in this order.
        const WAITS: u8 = 0;
        const ASKED: u8 = 1;
        const THROWS: u8 = 2;
        const SINKS: u8 = 3;
        const APPEARS: u8 = 4;
        const ASKS_WHOSE: u8 = 5;
        const REWARDS: u8 = 6;
        const RETURNS: u8 = 7;
        const VANISHES: u8 = 8;
        const HANDS_OVER: u8 = 9;
        const TELLS: u8 = 10;
        const DOUBTS: u8 = 11;
        const ASKS_AGAIN: u8 = 12;
        const PRAISES: u8 = 13;
        match self.game.sprite(slot).ai_state() {
            WAITS => {
                self.game.hero_mut().is_held = 0;
                if self.game.sprite(slot).main_delay() != 0 || self.check_if_link_is_busy() {
                    return;
                }
                if was_said(self.show_message_on_contact(slot, says.asks)) {
                    self.game.set_sprite_ai_state(slot, ASKED);
                    does(self, slot, Pond::Stills);
                    self.game.hero_mut().facing = 0;
                    self.game.set_sprite_head_direction(slot, 0);
                }
            }
            ASKED => {
                if self.hears_yes() {
                    self.show_message(says.chooses);
                    self.game.set_sprite_ai_state(slot, THROWS);
                    self.game.hero_mut().is_held = 1;
                } else {
                    self.show_message(says.no);
                    self.game.set_sprite_ai_state(slot, WAITS);
                    self.game.set_sprite_main_delay(slot, LONG);
                }
            }
            THROWS => {
                self.game.set_sprite_ai_state(slot, SINKS);
                let choice = usize::from(self.game.dialogue().choice);
                self.game.set_sprite_scratch_c(slot, choice as u8);
                let (item, picture) = throws(self, choice);
                self.game.set_sprite_graphics(slot, picture);
                self.game.set_sprite_scratch_d(slot, item);
                self.game.set_sprite_main_delay(slot, LONG);
            }
            SINKS => {
                let own = self.game.sprite(slot).kind();
                if self.game.sprite(slot).main_delay() == 0
                    && let Some((spawned, info)) = self.spawn_from(slot, own)
                {
                    self.set_sprite_x(spawned, info.r0_x);
                    self.set_sprite_y(spawned, info.r2_y.wrapping_sub(ABOVE));
                    self.game.sounds_mut().song = SONG;
                    self.game.sounds_mut().last_sent = 0;
                    self.game.set_sprite_scratch_b(spawned, 1);
                    does(self, slot, Pond::Darkens);
                    self.game.set_sprite_scratch_e(slot, spawned as u8);
                    self.game.set_sprite_ai_state(slot, APPEARS);
                    self.game.set_sprite_main_delay(slot, LONG);
                }
            }
            APPEARS => {
                if self.game.scene().frame.is_multiple_of(FADES) {
                    does(self, slot, Pond::Fades);
                    if self.game.look().countdown.to_le_bytes()[0] == 0 {
                        self.show_message(says.is_yours);
                        does(self, slot, Pond::Shows);
                        self.game.set_sprite_ai_state(slot, ASKS_WHOSE);
                    }
                }
            }
            ASKS_WHOSE => {
                let next = if self.hears_yes() { REWARDS } else { DOUBTS };
                self.game.set_sprite_ai_state(slot, next);
            }
            REWARDS => {
                self.game.set_sprite_ai_state(slot, RETURNS);
                let (better, message, about) = wish(self.game.sprite(slot).graphics());
                if let Some(better) = better {
                    self.game.set_sprite_graphics(slot, better);
                    self.game.set_sprite_head_direction(slot, about);
                }
                self.show_message(message);
            }
            RETURNS => {
                let choice = usize::from(self.game.sprite(slot).scratch_c());
                let count = self.game.sprite(slot).scratch_d();
                keeps(self, choice, count);
                does(self, slot, Pond::Dissolves);
                self.game.set_sprite_ai_state(slot, VANISHES);
            }
            VANISHES => {
                if self.game.scene().frame.is_multiple_of(FADES) {
                    does(self, slot, Pond::Fades);
                    match self.game.look().countdown.to_le_bytes()[0] {
                        IS_GONE => {
                            let spawned = usize::from(self.game.sprite(slot).scratch_e());
                            self.game.set_sprite_state(spawned, 0);
                        }
                        0 => self.game.set_sprite_ai_state(slot, HANDS_OVER),
                        _ => {}
                    }
                }
            }
            HANDS_OVER => {
                does(self, slot, Pond::Clears);
                let item = self.game.sprite(slot).graphics();
                self.host.link_receive_item(self.game, item, 2);
                self.game.set_sprite_ai_state(slot, TELLS);
            }
            TELLS => {
                let head_direction = self.game.sprite(slot).head_direction();
                if head_direction != 0 {
                    self.show_message(says.about[usize::from(head_direction - 1)]);
                }
                self.game.set_sprite_ai_state(slot, WAITS);
                self.game.set_sprite_main_delay(slot, LONG);
            }
            DOUBTS => {
                self.show_message(says.is_sure);
                self.game.set_sprite_ai_state(slot, ASKS_AGAIN);
            }
            ASKS_AGAIN => {
                let next = if self.hears_yes() { PRAISES } else { REWARDS };
                self.game.set_sprite_ai_state(slot, next);
            }
            PRAISES => {
                self.show_message(says.honest);
                self.game.set_sprite_ai_state(slot, RETURNS);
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
        /// What it does, in this order.
        const WAITS: u8 = 0;
        const ASKED: u8 = 1;
        const CHOOSES: u8 = 2;
        const THROWS: u8 = 3;
        const SINKS: u8 = 4;
        const COMES: u8 = 5;
        const APPEARS: u8 = 6;
        const ASKS_WHICH: u8 = 7;
        const MORE_BOMBS: u8 = 8;
        const DISSOLVES: u8 = 9;
        const VANISHES: u8 = 10;
        const IS_OVER: u8 = 11;
        const MORE_ARROWS: u8 = 12;
        const TELLS_LUCK: u8 = 13;
        const NEW_LUCK: u8 = 14;
        /// So much money brings her out. It is given back for nothing.
        const ENOUGH: u8 = 100;
        const SINKING: u8 = 80;
        match self.game.sprite(k).ai_state() {
            WAITS => {
                self.game.hero_mut().is_held = 0;
                if self.game.sprite(k).main_delay() == 0
                    && !self.check_if_link_is_busy()
                    && was_said(self.show_message_on_contact(k, says.asks))
                {
                    self.game.set_sprite_ai_state(k, ASKED);
                    does(self, k, Pond::Stills);
                    self.game.hero_mut().facing = 0;
                }
            }
            ASKED => {
                if self.hears_yes() {
                    let i = usize::from(
                        (self.game.pack().bomb_upgrades | self.game.pack().arrow_upgrades) != 0,
                    ) * 2;
                    self.game.set_sprite_graphics(k, i as u8);
                    self.game.dialogue_mut().digits[0] = in_tens(says.prices[i]);
                    self.game.dialogue_mut().digits[0x1] = in_tens(says.prices[i + 1]);
                    self.show_message(says.how_much);
                    self.game.set_sprite_ai_state(k, CHOOSES);
                    self.game.hero_mut().is_held = 1;
                } else {
                    self.leaves_water(k, says.no);
                }
            }
            CHOOSES => {
                let i = usize::from(self.game.sprite(k).graphics() + self.game.dialogue().choice);
                self.game.dialogue_mut().digits[0x1] = in_tens(says.prices[i]);
                if self.game.amount(Amount::Money) < i64::from(says.prices[i]) {
                    self.leaves_water(k, says.no);
                } else {
                    self.game.set_sprite_scratch_d(k, says.prices[i]);
                    self.game.set_sprite_head_direction(k, i as u8);
                    self.game.set_sprite_ai_state(k, THROWS);
                }
            }
            THROWS => {
                let n = u16::from(self.game.sprite(k).scratch_d());
                self.game.set_sprite_main_delay(k, SINKING);
                self.game.add_amount(Amount::Money, -i64::from(n));
                let t = self.game.pack().pond_money.wrapping_add(n as u8);
                self.game.pack_mut().pond_money = t;
                let choice = self.game.sprite(k).head_direction();
                throws(self, choice);
                if t >= ENOUGH {
                    self.game.pack_mut().pond_money = t - ENOUGH;
                    self.game.set_sprite_ai_state(k, COMES);
                } else {
                    self.game.dialogue_mut().digits[0] = in_tens(t);
                    self.game.set_sprite_ai_state(k, SINKS);
                }
            }
            SINKS => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.show_message(says.thanks);
                    self.game.set_sprite_ai_state(k, TELLS_LUCK);
                }
            }
            COMES => {
                if self.game.sprite(k).main_delay() == 0
                    && let Some((j, _)) = self.spawn_from(k, self.game.sprite(k).kind())
                {
                    self.set_sprite_x(j, self.sprite_x(k));
                    self.set_sprite_y(j, self.sprite_y(k).wrapping_sub(ABOVE));
                    self.game.sounds_mut().song = SONG;
                    self.game.sounds_mut().last_sent = 0;
                    self.game.set_sprite_scratch_b(j, 1);
                    does(self, k, Pond::Darkens);
                    self.game.set_sprite_scratch_e(k, j as u8);
                    self.game.set_sprite_ai_state(k, APPEARS);
                    self.game.set_sprite_main_delay(k, LONG);
                }
            }
            APPEARS => {
                if self.game.scene().frame.is_multiple_of(FADES) {
                    does(self, k, Pond::Fades);
                    if self.game.look().countdown == 0 {
                        self.show_message(says.offers);
                        does(self, k, Pond::Shows);
                        self.game.set_sprite_ai_state(k, ASKS_WHICH);
                    }
                }
            }
            ASKS_WHICH => {
                let next = if self.hears_yes() {
                    MORE_BOMBS
                } else {
                    MORE_ARROWS
                };
                self.game.set_sprite_ai_state(k, next);
            }
            state @ (MORE_BOMBS | MORE_ARROWS) => {
                const MAX_BOMBS: [u8; 8] = [0x10, 0x15, 0x20, 0x25, 0x30, 0x35, 0x40, 0x50];
                const MAX_ARROWS: [u8; 8] = [0x30, 0x35, 0x40, 0x45, 0x50, 0x55, 0x60, 0x70];
                let bomb = state == MORE_BOMBS;
                let pack = self.game.pack_mut();
                let upgrades = if bomb {
                    &mut pack.bomb_upgrades
                } else {
                    &mut pack.arrow_upgrades
                };
                let i = upgrades.wrapping_add(1);
                if usize::from(i) != MAX_BOMBS.len() {
                    *upgrades = i;
                    let value = if bomb {
                        MAX_BOMBS[usize::from(i)]
                    } else {
                        MAX_ARROWS[usize::from(i)]
                    };
                    if bomb {
                        pack.bomb_refill = value;
                    } else {
                        pack.arrow_refill = value;
                    }
                    self.game.dialogue_mut().digits[0] = value;
                    self.show_message(if bomb { says.bombs } else { says.arrows });
                } else {
                    self.game.add_amount(Amount::Money, ENOUGH.into());
                    self.show_message(says.has_all);
                }
                self.game.set_sprite_ai_state(k, DISSOLVES);
            }
            DISSOLVES => {
                does(self, k, Pond::Dissolves);
                self.game.set_sprite_ai_state(k, VANISHES);
            }
            VANISHES => {
                if self.game.scene().frame.is_multiple_of(FADES) {
                    does(self, k, Pond::Fades);
                    let countdown = self.game.look().countdown;
                    if countdown == IS_GONE.into() {
                        let fairy = usize::from(self.game.sprite(k).scratch_e());
                        self.game.set_sprite_state(fairy, 0);
                    } else if countdown == 0 {
                        self.game.set_sprite_ai_state(k, IS_OVER);
                    }
                }
            }
            IS_OVER => {
                does(self, k, Pond::Clears);
                self.game.set_sprite_ai_state(k, WAITS);
                self.game.set_sprite_main_delay(k, LONG);
            }
            TELLS_LUCK => {
                self.show_message(says.tells_luck);
                self.game.set_sprite_ai_state(k, NEW_LUCK);
            }
            NEW_LUCK => {
                const L: [u8; 4] = [1, 0, 0, 2];
                let i = usize::from(self.random()) % L.len();
                self.game.cast_mut().luck = L[i];
                self.game.cast_mut().lucky_kills = 0;
                self.show_message(says.lucks[i]);
                self.game.set_sprite_ai_state(k, WAITS);
                self.game.set_sprite_main_delay(k, LONG);
            }
            _ => {}
        }
    }

    /// Says so, and asks again after a while.
    pub fn leaves_water(&mut self, k: usize, message: u16) {
        self.show_message(message);
        self.game.set_sprite_ai_state(k, WAITS);
        self.game.set_sprite_main_delay(k, LONG);
    }
}
