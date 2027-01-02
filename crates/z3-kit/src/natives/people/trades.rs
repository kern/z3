//! People who trade: one sells what he has, one tells what comes, one brews,
//! one forges, and one comes out of the water for it.

use crate::natives::Mind;
use crate::natives::people::ponds::in_tens;
use crate::natives::people::townsfolk::{AGREED, ASKED, WAITS};
use z3_engine::characters::sprite::SpriteHooks;
use z3_engine::state::numbers::Amount;

/// So many things are thrown at once.
pub const THROWN: usize = 5;
/// A fortune teller knows so many readings.
pub const READINGS: usize = 4;

/// What someone who sells says, and the price.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Offer {
    pub asks: u16,
    pub price: u16,
    pub yes: u16,
    pub no: u16,
}

/// What a seller says to the hero who brings a bee, and a fish, and what he
/// throws for each.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Catches {
    pub says: [u16; 2],
    pub for_bee: u8,
    pub for_fish: [u8; THROWN],
}

/// What a smith says.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SmithSays {
    pub asks: u16,
    pub offers: u16,
    pub names_price: u16,
    /// Your sword can't be better.
    pub knows_none: u16,
    pub no: u16,
    pub yes: u16,
    pub done: u16,
    /// The other one is lost.
    pub misses: u16,
    /// The other one is back.
    pub greets: u16,
    pub works: u16,
    pub thanks: u16,
    /// Someone hits things with a hammer here.
    pub complains: u16,
}

/// What a quest does for a smith.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Smith {
    TakesSword,
    GivesSword,
    /// The other one stands next to the hero.
    Reunites,
}

/// How things are with the smiths.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Smithy {
    /// The hero brings the lost one.
    pub returns: bool,
    /// Both are there.
    pub is_whole: bool,
    /// The sword can be better.
    pub can_forge: bool,
}

/// What a fortune teller says, and what each reading costs.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Fortune {
    pub poor: u16,
    pub asks: u16,
    pub no: u16,
    pub names_price: u16,
    pub prices: [u16; READINGS],
}

/// What makes a hero as well as can be: 20 hearts.
const HEALS: i64 = 0xa0;

impl<H: SpriteHooks> Mind<'_, '_, H> {
    /// Someone who sells one thing once, and pays for a bee or for a fish that lies
    /// near. `sold` is what he says afterwards. Field A says that he is out of sight,
    /// and field E whose catch he sees.
    pub fn vendor(
        &mut self,
        slot: usize,
        offer: Offer,
        sold: Option<u16>,
        catches: &Catches,
        hands_over: &mut impl FnMut(&mut Self, usize),
    ) {
        /// What they do, in this order.
        const WAITS: u8 = 0;
        const ASKED: u8 = 1;
        const SELLS: u8 = 2;
        const SEES_CATCH: u8 = 3;
        const THROWS: u8 = 4;
        const BLINKS: u8 = 20;
        /// In field E: a fish, and where it is.
        const IS_FISH: u8 = 0x80;
        const SLOT: u8 = 0xf;
        self.behave_as_barrier(slot);
        if self.check_if_link_is_busy() {
            return;
        }
        if self.random() == 0 {
            self.game.set_sprite_main_delay(slot, BLINKS);
            self.game.set_sprite_graphics(slot, 1);
        } else if self.game.sprite(slot).main_delay() == 0 {
            self.game.set_sprite_graphics(slot, 0);
        }
        match self.game.sprite(slot).ai_state() {
            WAITS => {
                if self.game.sprite(slot).scratch_a() == 0
                    && self.game.sprite(slot).scratch_e() != 0
                {
                    self.game.set_sprite_ai_state(slot, SEES_CATCH);
                } else if let Some(message) = sold {
                    self.is_told(slot, message);
                } else {
                    self.asks(slot, offer.asks);
                }
            }
            ASKED => {
                let agreed =
                    self.hears_yes() && self.game.amount(Amount::Money) >= i64::from(offer.price);
                self.settles(slot, agreed, [offer.yes, offer.no]);
            }
            SELLS => {
                hands_over(self, slot);
                self.game.add_amount(Amount::Money, -i64::from(offer.price));
                self.game.set_sprite_ai_state(slot, WAITS);
            }
            SEES_CATCH => {
                let is_fish = self.game.sprite(slot).scratch_e() & IS_FISH != 0;
                self.show_message(catches.says[usize::from(is_fish)]);
                self.game.set_sprite_ai_state(slot, THROWS);
            }
            THROWS => {
                let target = self.game.sprite(slot).scratch_e();
                let is_fish = target & IS_FISH != 0;
                let other = if is_fish { target & SLOT } else { target - 1 };
                self.game.set_sprite_state(usize::from(other), 0);
                let kinds = if is_fish {
                    catches.for_fish
                } else {
                    [catches.for_bee; THROWN]
                };
                self.throws_five(slot, &kinds, !is_fish);
                self.game.set_sprite_scratch_e(slot, 0);
                self.game.set_sprite_ai_state(slot, WAITS);
            }
            _ => {}
        }
    }

    /// Throws five things in a half circle. What there is no room for is left out,
    /// or ends it if not `all`.
    pub fn throws_five(&mut self, k: usize, kinds: &[u8; THROWN], all: bool) {
        const SOUND: u8 = 0x13;
        const MIDDLE: u8 = 4;
        const UP: u8 = 32;
        /// Turns until they can be taken.
        const SAFE: u8 = 32;
        const ACROSS: [i8; 5] = [-6, -3, 0, 4, 7];
        const DOWN: [i8; 5] = [11, 14, 16, 14, 11];
        self.sfx3(k, SOUND);
        self.game.cast_mut().counter = kinds.len() as u8 - 1;
        for i in (0..kinds.len()).rev() {
            if all {
                self.game.cast_mut().counter = i as u8;
            }
            let Some(j) = self.spawn(k, kinds[i]) else {
                if all {
                    continue;
                }
                return;
            };
            let x = self.game.sprite(j).x_low();
            self.game.set_sprite_x_low(j, x.wrapping_add(MIDDLE));
            self.game.set_sprite_stunned(j, u8::MAX);
            self.game
                .set_sprite_velocity_x(j, ACROSS[i].cast_unsigned());
            self.game.set_sprite_velocity_y(j, DOWN[i].cast_unsigned());
            self.game.set_sprite_velocity_z(j, UP);
            self.game.set_sprite_aux4_delay(j, SAFE);
            if !all {
                self.game.cast_mut().counter = (i as u8).wrapping_sub(1);
            }
        }
        if all {
            self.game.cast_mut().counter = u8::MAX;
        }
    }

    /// Sells a hint, and makes the hero well.
    pub fn sells_words(&mut self, k: usize, offer: Offer) {
        match self.game.sprite(k).ai_state() {
            WAITS => {
                self.asks(k, offer.asks);
            }
            ASKED => {
                let agreed = self.hears_yes() && self.game.pay(offer.price);
                self.settles(k, agreed, [offer.yes, offer.no]);
            }
            AGREED => {
                self.game.set_amount(Amount::HealthRefill, HEALS);
                self.game.set_sprite_ai_state(k, WAITS);
            }
            _ => {}
        }
    }

    /// Someone who stirs a pot. `says` what they say, or nothing while the hero
    /// holds something out: `is_offered` looks at what it is, and stage 1 gives the
    /// `brew`.
    pub fn brewer(
        &mut self,
        slot: usize,
        says: Option<u16>,
        brew: u8,
        is_offered: &mut impl FnMut(&mut Self, usize),
    ) {
        /// What it does, in this order.
        const WAITS: u8 = 0;
        const GIVES: u8 = 1;
        /// So many pictures of stirring.
        const LOOKS: u8 = 8;
        let saved_flags = self.game.sprite(slot).flags4();
        self.game.set_sprite_flags4(slot, 2);
        self.stops_hero(slot);
        self.game.set_sprite_flags4(slot, saved_flags);
        if self.game.scene().frame == 0 {
            let animation_rate = (self.random() & 1) + 2;
            self.game.set_sprite_scratch_a(slot, animation_rate);
        }
        let shift = u32::from(self.game.sprite(slot).scratch_a()) + 1;
        let clock = u32::from(self.game.scene().frame);
        self.game
            .set_sprite_graphics(slot, (clock >> shift) as u8 % LOOKS);
        if self.check_if_link_is_busy() {
            return;
        }
        match self.game.sprite(slot).ai_state() {
            WAITS => {
                if let Some(message) = says {
                    self.is_told(slot, message);
                } else if self.check_damage_same_layer(slot) {
                    is_offered(self, slot);
                }
            }
            GIVES => {
                self.game.set_sprite_ai_state(slot, WAITS);
                self.gives(brew);
            }
            _ => {}
        }
    }

    /// Tells what comes: names a price once it is told, and makes the hero well.
    /// `reads` says it, and goes on to the next stage.
    pub fn fortune_teller(
        &mut self,
        slot: usize,
        says: &Fortune,
        keeps_pose: bool,
        reads: &mut impl FnMut(&mut Self, usize),
    ) {
        /// What it does, in this order.
        const CHOOSES: u8 = 0;
        const IS_POOR: u8 = 1;
        const ASKS: u8 = 2;
        const HEARS: u8 = 3;
        const READS: u8 = 4;
        const NAMES_PRICE: u8 = 5;
        const TAKES_MONEY: u8 = 6;
        const PAUSE: u8 = u8::MAX;
        const STAYS: u8 = 16;
        /// The price has its digits the other way around: half a byte is one.
        const HALF: u32 = 4;
        match self.game.sprite(slot).ai_state() {
            CHOOSES => {
                self.game.set_sprite_graphics(slot, 0);
                let selection = self.random() % says.prices.len() as u8;
                self.game.set_sprite_scratch_a(slot, selection << 1);
                self.game.set_sprite_ai_state(
                    slot,
                    if self.game.amount(Amount::Money)
                        < i64::from(says.prices[usize::from(selection)])
                    {
                        IS_POOR
                    } else {
                        ASKS
                    },
                );
            }
            IS_POOR => {
                self.show_solicited_message(slot, says.poor);
            }
            ASKS => {
                if self.is_told(slot, says.asks) {
                    self.game.set_sprite_main_delay(slot, PAUSE);
                    self.game.hero_mut().is_held = 1;
                    self.game.set_sprite_ai_state(slot, HEARS);
                }
            }
            HEARS => {
                if self.hears_yes() {
                    if self.game.sprite(slot).main_delay() == 0 {
                        let state = self.game.sprite(slot).ai_state();
                        self.game.set_sprite_ai_state(slot, state.wrapping_add(1));
                    }
                    self.game
                        .set_sprite_graphics(slot, self.game.scene().frame / STAYS % 2);
                } else {
                    self.show_message(says.no);
                    self.game.set_sprite_ai_state(slot, ASKS);
                    self.game.hero_mut().is_held = 0;
                }
            }
            READS => reads(self, slot),
            NAMES_PRICE => {
                if !keeps_pose {
                    self.game.set_sprite_graphics(slot, 0);
                }
                let price = says.prices[usize::from(self.game.sprite(slot).scratch_a() >> 1)];
                self.game.dialogue_mut().digits[0] = in_tens(price as u8).rotate_right(HALF);
                self.game.dialogue_mut().digits[1] = 0;
                self.show_message(says.names_price);
                let state = self.game.sprite(slot).ai_state();
                self.game.set_sprite_ai_state(slot, state.wrapping_add(1));
            }
            TAKES_MONEY => {
                let price = says.prices[usize::from(self.game.sprite(slot).scratch_a() >> 1)];
                self.game.add_amount(Amount::Money, -i64::from(price));
                let state = self.game.sprite(slot).ai_state();
                self.game.set_sprite_ai_state(slot, state.wrapping_add(1));
                self.game.set_amount(Amount::HealthRefill, HEALS);
                self.game.hero_mut().is_held = 0;
            }
            _ => {}
        }
    }

    /// Comes up with a great noise as the hero swims by, and sells one thing.
    pub fn water_king(
        &mut self,
        slot: usize,
        offer: Offer,
        names_price: u16,
        goes: u16,
        splashes: &mut impl FnMut(&mut Self, usize),
        gives: &mut impl FnMut(&mut Self, usize),
    ) {
        /// What it does, in this order.
        const HIDES: u8 = 0;
        const TREMBLES: u8 = 1;
        const COMES_UP: u8 = 2;
        const TALKS: u8 = 3;
        const GOES_DOWN: u8 = 4;
        /// How far away it sees the hero, across and down.
        const NEAR: (u16, u16) = (16, 48);
        const SLOTS: usize = 16;
        /// What the engine does not take away.
        const STAYS: u8 = 0x80;
        /// The engine's state of what the hero carries.
        const IS_CARRIED: u8 = 10;
        const LONG: u8 = 127;
        const SOUND: u8 = 0x35;
        const FIRST_LOOK: u8 = 4;
        /// Its splashes, when so many turns are left.
        const UP_SPLASH: u8 = 28;
        const DOWN_SPLASH: u8 = 29;
        const SPLASHES: u8 = 15;
        const GOING_DOWN: u8 = 36;
        const LEAVES_SOON: u8 = 0x30;
        /// What it says when so many turns are left.
        const ASKS: u8 = 80;
        const ANSWERS: u8 = 79;
        const SELLS: u8 = 78;
        const GIVES: u8 = 77;
        /// Turns that each of its looks stays.
        const SURFACING: u8 = 8;
        const TALKING: u8 = 16;
        if self.return_if_inactive(slot) {
            return;
        }
        match self.game.sprite(slot).ai_state() {
            HIDES => {
                if self
                    .game
                    .hero()
                    .x
                    .wrapping_sub(self.game.cast().x)
                    .wrapping_add(NEAR.0)
                    < NEAR.0 * 2
                    && self
                        .game
                        .hero()
                        .y
                        .wrapping_sub(self.game.cast().y)
                        .wrapping_add(NEAR.1)
                        < NEAR.1 * 2
                {
                    self.link_cancel_dash();
                    self.game.set_sprite_main_delay(slot, LONG);
                    self.game.sounds_mut().effect_a = SOUND;
                    self.game.set_sprite_ai_state(slot, TREMBLES);
                    for other in (0..SLOTS).rev() {
                        if other != slot && self.game.sprite(other).deflection_bits() & STAYS == 0 {
                            if self.game.sprite(other).state() == IS_CARRIED {
                                self.game.hero_mut().carries = 0;
                                self.game.hero_mut().lift_state = 0;
                            }
                            self.kill_self(other);
                        }
                    }
                }
            }
            TREMBLES => {
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(slot, COMES_UP);
                    self.game.set_sprite_main_delay(slot, LONG);
                    self.game.camera_mut().shake_x = 0;
                    self.game.set_sprite_graphics(slot, FIRST_LOOK);
                } else {
                    self.game.camera_mut().shake_x = if delay & 1 != 0 { u16::MAX } else { 1 };
                    self.game.hero_mut().is_held = 1;
                }
            }
            COMES_UP => {
                const SURFACING_GRAPHICS: [u8; 16] =
                    [0, 0, 0, 3, 9, 8, 7, 6, 9, 8, 7, 6, 5, 4, 5, 4];
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(slot, TALKS);
                    self.game.set_sprite_main_delay(slot, LONG);
                } else {
                    if delay == UP_SPLASH {
                        self.game.set_sprite_aux2_delay(slot, SPLASHES);
                        splashes(self, slot);
                    }
                    self.game.set_sprite_graphics(
                        slot,
                        SURFACING_GRAPHICS[usize::from(delay / SURFACING)],
                    );
                }
            }
            TALKS => {
                const DIALOGUE_GRAPHICS: [u8; 8] = [0, 0, 1, 2, 1, 2, 0, 0];
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(slot, GOES_DOWN);
                    self.game.set_sprite_main_delay(slot, GOING_DOWN);
                    return;
                }
                self.game
                    .set_sprite_graphics(slot, DIALOGUE_GRAPHICS[usize::from(delay / TALKING)]);
                match delay {
                    ASKS => {
                        self.says(offer.asks);
                    }
                    ANSWERS => {
                        let answer = if self.hears_yes() { names_price } else { goes };
                        self.says(answer);
                        if !self.hears_yes() {
                            self.game.set_sprite_main_delay(slot, LEAVES_SOON);
                        }
                    }
                    SELLS => {
                        if self.hears_yes()
                            && self.game.amount(Amount::Money) >= i64::from(offer.price)
                        {
                            self.game.add_amount(Amount::Money, -i64::from(offer.price));
                            self.says(offer.yes);
                            self.game.set_sprite_scratch_e(slot, 1);
                        } else {
                            self.says(offer.no);
                            self.game.set_sprite_main_delay(slot, LEAVES_SOON);
                        }
                    }
                    GIVES if self.game.sprite(slot).scratch_e() != 0 => gives(self, slot),
                    _ => {}
                }
            }
            GOES_DOWN => {
                const SUBMERGE_GRAPHICS: [u8; 21] = [
                    12, 12, 12, 12, 12, 12, 11, 11, 11, 11, 11, 10, 10, 10, 10, 3, 3, 3, 3, 3, 3,
                ];
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.kill_self(slot);
                    self.game.hero_mut().is_held = 0;
                } else {
                    if delay == DOWN_SPLASH {
                        self.game.set_sprite_aux2_delay(slot, SPLASHES);
                        splashes(self, slot);
                    }
                    self.game
                        .set_sprite_graphics(slot, SUBMERGE_GRAPHICS[usize::from(delay >> 1)]);
                }
            }
            _ => {}
        }
    }

    /// One of two smiths. The other has the slot in field E. They hammer in turns,
    /// and forge a better sword while the hero is away.
    pub fn smith(
        &mut self,
        k: usize,
        says: &SmithSays,
        smithy: Smithy,
        does: &mut impl FnMut(&mut Self, usize, Smith),
    ) {
        /// What they do, in this order.
        const WAITS: u8 = 0;
        const ASKED: u8 = 1;
        const OFFERS: u8 = 2;
        const NAMES_PRICE: u8 = 3;
        const WORKS: u8 = 4;
        const FORGES: u8 = 5;
        const GIVES_SWORD: u8 = 6;
        const REUNITES: u8 = 10;
        const THANKS: u8 = 11;
        /// They hammer in these stages, or if both wait.
        const LOUD: [u8; 3] = [5, 7, 9];
        const JUMPS: u8 = 16;
        /// The beat with which the hammer hits.
        const HITS: u8 = 3;
        const SOUND: u8 = 5;
        /// Turns until they hear the hero's hammer again.
        const BLOW_FOR: u8 = 96;
        /// The hero is this high when they come in.
        const COMES_IN: u8 = 0xc2;
        const PRICE: u16 = 10;
        const STANDS: u8 = 4;
        /// The form of the one who was lost.
        const OTHER: u8 = 3;
        const GFX: [u8; 8] = [0, 1, 2, 3, 3, 2, 1, 0];
        const DELAY: [u8; 8] = [24, 4, 1, 16, 16, 5, 10, 16];
        self.game
            .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(2));
        self.move_z(k);
        if (self.game.sprite(k).z() as i8) < 0 {
            self.game.set_sprite_z(k, 0);
            self.game.set_sprite_velocity_z(k, 0);
        }
        if self.return_if_inactive(k) {
            return;
        }
        let partner = usize::from(self.game.sprite(k).scratch_e());
        let ps = self.game.sprite(partner).ai_state();
        let state = self.game.sprite(k).ai_state();
        if LOUD.contains(&ps) || LOUD.contains(&state) || (state | ps) == WAITS {
            let old = self.game.sprite(k).scratch_b();
            self.game.set_sprite_scratch_b(k, old.wrapping_sub(1));
            if old == 0 {
                let a = self.game.sprite(k).scratch_a();
                self.game
                    .set_sprite_scratch_a(k, a.wrapping_add(1) % GFX.len() as u8);
                self.game.set_sprite_graphics(k, GFX[usize::from(a)]);
                self.game.set_sprite_scratch_b(k, DELAY[usize::from(a)]);
                if a == 1 {
                    self.game.set_sprite_velocity_z(k, JUMPS);
                }
                if a == HITS {
                    self.smith_strikes(k);
                    self.sfx2(k, SOUND);
                }
            }
        }
        match state {
            WAITS => {
                self.game.set_sprite_scratch_c(k, 0);
                if !smithy.returns {
                    if self.hears_hammer(k) {
                        self.show_message(says.complains);
                        self.game.set_sprite_aux1_delay(k, BLOW_FOR);
                        self.game.set_sprite_scratch_c(k, 1);
                    } else if smithy.is_whole {
                        if self.is_told(k, says.asks) {
                            self.game.set_sprite_ai_state(k, ASKED);
                            self.game.set_sprite_scratch_c(k, 1);
                        }
                    } else {
                        self.show_solicited_message(k, says.misses);
                    }
                } else if self.game.hero().y_low() < COMES_IN {
                    self.show_message(says.greets);
                    self.game.set_sprite_ai_state(k, REUNITES);
                    self.game.hero_mut().is_held = self.game.hero().is_held.wrapping_add(1);
                }
            }
            ASKED => {
                let agreed = self.hears_yes();
                self.settles(k, agreed, [says.offers, says.no]);
            }
            OFFERS => {
                if self.hears_yes() {
                    if smithy.can_forge {
                        self.show_message(says.names_price);
                        self.game.set_sprite_ai_state(k, NAMES_PRICE);
                    } else {
                        self.show_message(says.knows_none);
                        self.game.set_sprite_ai_state(k, WAITS);
                    }
                } else {
                    self.show_message(says.no);
                    self.game.set_sprite_ai_state(k, WAITS);
                }
            }
            NAMES_PRICE => {
                if !self.hears_yes() || !self.game.pay(PRICE) {
                    self.show_message(says.no);
                    self.game.set_sprite_ai_state(k, WAITS);
                } else {
                    self.show_message(says.yes);
                    self.game.set_sprite_ai_state(partner, FORGES);
                    self.game.set_sprite_ai_state(k, FORGES);
                    self.game.area_mut().has_changed = 0;
                    does(self, k, Smith::TakesSword);
                }
            }
            WORKS | FORGES => {
                self.game.set_sprite_scratch_c(k, 0);
                if self.hears_hammer(k) {
                    self.show_message(says.complains);
                    self.game.set_sprite_aux1_delay(k, BLOW_FOR);
                    self.game.set_sprite_scratch_c(k, 1);
                } else if self.game.area().has_changed != 0 {
                    if self.is_told(k, says.done) {
                        self.game.set_sprite_ai_state(k, state.wrapping_add(1));
                        self.game.set_sprite_graphics(k, STANDS);
                    }
                } else {
                    self.show_solicited_message(k, says.works);
                }
            }
            GIVES_SWORD => {
                self.game.set_sprite_ai_state(k, WAITS);
                self.game.set_sprite_ai_state(partner, WAITS);
                does(self, k, Smith::GivesSword);
            }
            REUNITES => {
                let own = self.game.sprite(k).kind();
                if let Some((j, _)) = self.spawn_from(k, own) {
                    self.set_sprite_x(j, self.game.hero().x);
                    self.set_sprite_y(j, self.game.hero().y);
                    self.game.set_sprite_subtype2(j, OTHER);
                    self.game.set_sprite_ignore_projectile(j, OTHER);
                }
                self.game.set_sprite_ai_state(k, THANKS);
                does(self, k, Smith::Reunites);
                self.game.set_sprite_graphics(k, STANDS);
            }
            THANKS => {
                self.show_solicited_message(k, says.thanks);
            }
            _ => {}
        }
    }

    /// Whether the hero strikes with the hammer right here.
    pub fn hears_hammer(&mut self, k: usize) -> bool {
        /// The engine's number of it in the menu.
        const HAMMER: u8 = 3;
        self.game.sprite(k).aux1_delay() == 0
            && self.game.menu().item == HAMMER
            && self.game.hero().item_in_hand & 2 != 0
            && self.game.hero().action_step == 2
            && self.check_damage_same_layer(k)
    }

    /// A spark flies. It is of the smith's own kind, in form 1.
    pub fn smith_strikes(&mut self, k: usize) {
        const ASIDE: i8 = 15;
        let own = self.game.sprite(k).kind();
        let Some(j) = self.spawn_on_ground(k, own) else {
            return;
        };
        let dx = if self.game.sprite(k).scratch_d() != 0 {
            -ASIDE
        } else {
            ASIDE
        };
        self.game
            .set_sprite_x_low(j, self.game.sprite(j).x_low().wrapping_add_signed(dx));
        self.game
            .set_sprite_y_low(j, self.game.sprite(j).y_low().wrapping_add(2));
        self.game.set_sprite_subtype2(j, 1);
    }

    /// The spark, soon gone.
    pub fn smiths_spark(&mut self, k: usize) {
        const BEATS: u8 = 8;
        const GFX: [i8; 7] = [0, 1, 2, 1, 2, 1, -1];
        const DELAY: [u8; 6] = [4, 1, 3, 2, 1, 1];
        if self.return_if_inactive(k) {
            return;
        }
        if self.game.sprite(k).main_delay() == 0 {
            let a = self.game.sprite(k).scratch_a();
            self.game.set_sprite_scratch_a(k, a.wrapping_add(1) % BEATS);
            let g = GFX[usize::from(a)];
            if g < 0 {
                self.game.set_sprite_state(k, 0);
                return;
            }
            self.game.set_sprite_graphics(k, g as u8);
            self.game.set_sprite_main_delay(k, DELAY[usize::from(a)]);
        }
    }
}
