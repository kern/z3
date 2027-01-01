//! People who trade: one sells what he has, one tells what comes, one brews,
//! one forges, and one comes out of the water for it.

use super::Mind;
use z3_engine::fields as at;
use z3_engine::numbers::Amount;
use z3_engine::sprite::SpriteHooks;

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
    pub for_fish: [u8; 5],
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
    pub prices: [u16; 4],
}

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
        self.behave_as_barrier(slot);
        if self.check_if_link_is_busy() {
            return;
        }
        if self.random() == 0 {
            self.game.set_sprite_main_delay(slot, 20);
            self.game.set_sprite_graphics(slot, 1);
        } else if self.game.sprite(slot).main_delay() == 0 {
            self.game.set_sprite_graphics(slot, 0);
        }
        match self.game.sprite(slot).ai_state() {
            0 => {
                if self.game.sprite(slot).scratch_a() == 0
                    && self.game.sprite(slot).scratch_e() != 0
                {
                    self.game.set_sprite_ai_state(slot, 3);
                } else if let Some(message) = sold {
                    self.is_told(slot, message);
                } else {
                    self.asks(slot, offer.asks);
                }
            }
            1 => {
                let agreed =
                    self.hears_yes() && self.game.amount(Amount::Money) >= i64::from(offer.price);
                self.settles(slot, agreed, [offer.yes, offer.no]);
            }
            2 => {
                hands_over(self, slot);
                self.game.add_amount(Amount::Money, -i64::from(offer.price));
                self.game.set_sprite_ai_state(slot, 0);
            }
            3 => {
                let is_fish = self.game.sprite(slot).scratch_e() & 0x80 != 0;
                self.show_message(catches.says[usize::from(is_fish)]);
                self.game.set_sprite_ai_state(slot, 4);
            }
            4 => {
                let target = self.game.sprite(slot).scratch_e();
                let is_fish = target & 0x80 != 0;
                let other = if is_fish { target & 0xf } else { target - 1 };
                self.game.set_sprite_state(usize::from(other), 0);
                let kinds = if is_fish {
                    catches.for_fish
                } else {
                    [catches.for_bee; 5]
                };
                self.throws_five(slot, &kinds, !is_fish);
                self.game.set_sprite_scratch_e(slot, 0);
                self.game.set_sprite_ai_state(slot, 0);
            }
            _ => {}
        }
    }

    /// Throws five things in a half circle. What there is no room for is left out,
    /// or ends it if not `all`.
    pub fn throws_five(&mut self, k: usize, kinds: &[u8; 5], all: bool) {
        const ACROSS: [i8; 5] = [-6, -3, 0, 4, 7];
        const DOWN: [i8; 5] = [11, 14, 16, 14, 11];
        self.sfx3(k, 0x13);
        self.game.set_u8(at::TMP_COUNTER, 4);
        for i in (0..5).rev() {
            if all {
                self.game.set_u8(at::TMP_COUNTER, i as u8);
            }
            let Some(j) = self.spawn(k, kinds[i]) else {
                if all {
                    continue;
                }
                return;
            };
            let x = self.game.sprite(j).x_low();
            self.game.set_sprite_x_low(j, x.wrapping_add(4));
            self.game.set_sprite_stunned(j, 0xff);
            self.game
                .set_sprite_velocity_x(j, ACROSS[i].cast_unsigned());
            self.game.set_sprite_velocity_y(j, DOWN[i].cast_unsigned());
            self.game.set_sprite_velocity_z(j, 32);
            self.game.set_sprite_aux4_delay(j, 32);
            if !all {
                self.game.set_u8(at::TMP_COUNTER, (i as u8).wrapping_sub(1));
            }
        }
        if all {
            self.game.set_u8(at::TMP_COUNTER, 0xff);
        }
    }

    /// Sells a hint, and makes the hero well.
    pub fn sells_words(&mut self, k: usize, offer: Offer) {
        match self.game.sprite(k).ai_state() {
            0 => {
                self.asks(k, offer.asks);
            }
            1 => {
                let agreed = self.hears_yes() && self.game.pay(offer.price);
                self.settles(k, agreed, [offer.yes, offer.no]);
            }
            2 => {
                self.game.set_amount(Amount::HealthRefill, 0xa0);
                self.game.set_sprite_ai_state(k, 0);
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
        let saved_flags = self.game.sprite(slot).flags4();
        self.game.set_sprite_flags4(slot, 2);
        self.stops_hero(slot);
        self.game.set_sprite_flags4(slot, saved_flags);
        if self.game.get_u8(at::FRAME_COUNTER) == 0 {
            let animation_rate = (self.random() & 1) + 2;
            self.game.set_sprite_scratch_a(slot, animation_rate);
        }
        let shift = u32::from(self.game.sprite(slot).scratch_a()) + 1;
        let clock = u32::from(self.game.get_u8(at::FRAME_COUNTER));
        self.game
            .set_sprite_graphics(slot, (clock >> shift) as u8 & 7);
        if self.check_if_link_is_busy() {
            return;
        }
        match self.game.sprite(slot).ai_state() {
            0 => {
                if let Some(message) = says {
                    self.is_told(slot, message);
                } else if self.check_damage_same_layer(slot) {
                    is_offered(self, slot);
                }
            }
            1 => {
                self.game.set_sprite_ai_state(slot, 0);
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
        match self.game.sprite(slot).ai_state() {
            0 => {
                self.game.set_sprite_graphics(slot, 0);
                let selection = self.random() & 3;
                self.game.set_sprite_scratch_a(slot, selection << 1);
                self.game.set_sprite_ai_state(
                    slot,
                    if self.game.amount(Amount::Money)
                        < i64::from(says.prices[usize::from(selection)])
                    {
                        1
                    } else {
                        2
                    },
                );
            }
            1 => {
                self.show_solicited_message(slot, says.poor);
            }
            2 => {
                if self.show_solicited_message(slot, says.asks) & 0x100 != 0 {
                    self.game.set_sprite_main_delay(slot, 0xff);
                    self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 1);
                    self.game.set_sprite_ai_state(slot, 3);
                }
            }
            3 => {
                if self.hears_yes() {
                    if self.game.sprite(slot).main_delay() == 0 {
                        let state = self.game.sprite(slot).ai_state();
                        self.game.set_sprite_ai_state(slot, state.wrapping_add(1));
                    }
                    self.game
                        .set_sprite_graphics(slot, self.game.get_u8(at::FRAME_COUNTER) >> 4 & 1);
                } else {
                    self.show_message(says.no);
                    self.game.set_sprite_ai_state(slot, 2);
                    self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 0);
                }
            }
            4 => reads(self, slot),
            5 => {
                if !keeps_pose {
                    self.game.set_sprite_graphics(slot, 0);
                }
                let price = says.prices[usize::from(self.game.sprite(slot).scratch_a() >> 1)];
                self.game.set_u8(
                    at::DIALOGUE_NUMBER,
                    (price / 10) as u8 | ((price % 10) as u8) << 4,
                );
                self.game.set_u8(at::DIALOGUE_NUMBER + 1, 0);
                self.show_message(says.names_price);
                let state = self.game.sprite(slot).ai_state();
                self.game.set_sprite_ai_state(slot, state.wrapping_add(1));
            }
            6 => {
                let price = says.prices[usize::from(self.game.sprite(slot).scratch_a() >> 1)];
                self.game.add_amount(Amount::Money, -i64::from(price));
                let state = self.game.sprite(slot).ai_state();
                self.game.set_sprite_ai_state(slot, state.wrapping_add(1));
                self.game.set_amount(Amount::HealthRefill, 160);
                self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 0);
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
        if self.return_if_inactive(slot) {
            return;
        }
        match self.game.sprite(slot).ai_state() {
            0 => {
                if self
                    .game
                    .get_u16(at::LINK_X_COORD)
                    .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_X))
                    .wrapping_add(16)
                    < 32
                    && self
                        .game
                        .get_u16(at::LINK_Y_COORD)
                        .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_Y))
                        .wrapping_add(48)
                        < 96
                {
                    self.link_cancel_dash();
                    self.game.set_sprite_main_delay(slot, 127);
                    self.game.set_u8(at::SOUND_EFFECT_1, 0x35);
                    self.game.set_sprite_ai_state(slot, 1);
                    for other in (0..16).rev() {
                        if other != slot && self.game.sprite(other).deflection_bits() & 0x80 == 0 {
                            if self.game.sprite(other).state() == 10 {
                                self.game.set_u8(at::LINK_STATE_BITS, 0);
                                self.game.set_u8(at::LINK_PICKING_THROW_STATE, 0);
                            }
                            self.kill_self(other);
                        }
                    }
                }
            }
            1 => {
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(slot, 2);
                    self.game.set_sprite_main_delay(slot, 127);
                    self.game.set_u16(at::BG1_X_OFFSET, 0);
                    self.game.set_sprite_graphics(slot, 4);
                } else {
                    self.game
                        .set_u16(at::BG1_X_OFFSET, if delay & 1 != 0 { 0xffff } else { 1 });
                    self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 1);
                }
            }
            2 => {
                const SURFACING_GRAPHICS: [u8; 16] =
                    [0, 0, 0, 3, 9, 8, 7, 6, 9, 8, 7, 6, 5, 4, 5, 4];
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(slot, 3);
                    self.game.set_sprite_main_delay(slot, 127);
                } else {
                    if delay == 28 {
                        self.game.set_sprite_aux2_delay(slot, 15);
                        splashes(self, slot);
                    }
                    self.game
                        .set_sprite_graphics(slot, SURFACING_GRAPHICS[usize::from(delay >> 3)]);
                }
            }
            3 => {
                const DIALOGUE_GRAPHICS: [u8; 8] = [0, 0, 1, 2, 1, 2, 0, 0];
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(slot, 4);
                    self.game.set_sprite_main_delay(slot, 36);
                    return;
                }
                self.game
                    .set_sprite_graphics(slot, DIALOGUE_GRAPHICS[usize::from(delay >> 4)]);
                match delay {
                    80 => {
                        self.says(offer.asks);
                    }
                    79 => {
                        let answer = if self.hears_yes() { names_price } else { goes };
                        self.says(answer);
                        if !self.hears_yes() {
                            self.game.set_sprite_main_delay(slot, 0x30);
                        }
                    }
                    78 => {
                        if self.hears_yes()
                            && self.game.amount(Amount::Money) >= i64::from(offer.price)
                        {
                            self.game.add_amount(Amount::Money, -i64::from(offer.price));
                            self.says(offer.yes);
                            self.game.set_sprite_scratch_e(slot, 1);
                        } else {
                            self.says(offer.no);
                            self.game.set_sprite_main_delay(slot, 0x30);
                        }
                    }
                    77 if self.game.sprite(slot).scratch_e() != 0 => gives(self, slot),
                    _ => {}
                }
            }
            4 => {
                const SUBMERGE_GRAPHICS: [u8; 21] = [
                    12, 12, 12, 12, 12, 12, 11, 11, 11, 11, 11, 10, 10, 10, 10, 3, 3, 3, 3, 3, 3,
                ];
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.kill_self(slot);
                    self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 0);
                } else {
                    if delay == 29 {
                        self.game.set_sprite_aux2_delay(slot, 15);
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
        if ps == 5
            || ps == 7
            || ps == 9
            || state == 5
            || state == 7
            || state == 9
            || (state | ps) == 0
        {
            let old = self.game.sprite(k).scratch_b();
            self.game.set_sprite_scratch_b(k, old.wrapping_sub(1));
            if old == 0 {
                let a = self.game.sprite(k).scratch_a();
                self.game.set_sprite_scratch_a(k, a.wrapping_add(1) & 7);
                self.game.set_sprite_graphics(k, GFX[usize::from(a)]);
                self.game.set_sprite_scratch_b(k, DELAY[usize::from(a)]);
                if a == 1 {
                    self.game.set_sprite_velocity_z(k, 16);
                }
                if a == 3 {
                    self.smith_strikes(k);
                    self.sfx2(k, 5);
                }
            }
        }
        match state {
            0 => {
                self.game.set_sprite_scratch_c(k, 0);
                if !smithy.returns {
                    if self.hears_hammer(k) {
                        self.show_message(says.complains);
                        self.game.set_sprite_aux1_delay(k, 96);
                        self.game.set_sprite_scratch_c(k, 1);
                    } else if smithy.is_whole {
                        if self.show_solicited_message(k, says.asks) & 0x100 != 0 {
                            self.game.set_sprite_ai_state(k, 1);
                            self.game.set_sprite_scratch_c(k, 1);
                        }
                    } else {
                        self.show_solicited_message(k, says.misses);
                    }
                } else if self.game.get_u8(at::LINK_Y_COORD) < 0xc2 {
                    self.show_message(says.greets);
                    self.game.set_sprite_ai_state(k, 10);
                    self.game.set_u8(
                        at::FLAG_IS_LINK_IMMOBILIZED,
                        self.game
                            .get_u8(at::FLAG_IS_LINK_IMMOBILIZED)
                            .wrapping_add(1),
                    );
                }
            }
            1 => {
                let agreed = self.hears_yes();
                self.settles(k, agreed, [says.offers, says.no]);
            }
            2 => {
                if self.hears_yes() {
                    if smithy.can_forge {
                        self.show_message(says.names_price);
                        self.game.set_sprite_ai_state(k, 3);
                    } else {
                        self.show_message(says.knows_none);
                        self.game.set_sprite_ai_state(k, 0);
                    }
                } else {
                    self.show_message(says.no);
                    self.game.set_sprite_ai_state(k, 0);
                }
            }
            3 => {
                if !self.hears_yes() || !self.game.pay(10) {
                    self.show_message(says.no);
                    self.game.set_sprite_ai_state(k, 0);
                } else {
                    self.show_message(says.yes);
                    self.game.set_sprite_ai_state(partner, 5);
                    self.game.set_sprite_ai_state(k, 5);
                    self.game.set_u8(at::FLAG_OVERWORLD_AREA_DID_CHANGE, 0);
                    does(self, k, Smith::TakesSword);
                }
            }
            4 | 5 => {
                self.game.set_sprite_scratch_c(k, 0);
                if self.hears_hammer(k) {
                    self.show_message(says.complains);
                    self.game.set_sprite_aux1_delay(k, 96);
                    self.game.set_sprite_scratch_c(k, 1);
                } else if self.game.get_u8(at::FLAG_OVERWORLD_AREA_DID_CHANGE) != 0 {
                    if self.show_solicited_message(k, says.done) & 0x100 != 0 {
                        self.game.set_sprite_ai_state(k, state.wrapping_add(1));
                        self.game.set_sprite_graphics(k, 4);
                    }
                } else {
                    self.show_solicited_message(k, says.works);
                }
            }
            6 => {
                self.game.set_sprite_ai_state(k, 0);
                self.game.set_sprite_ai_state(partner, 0);
                does(self, k, Smith::GivesSword);
            }
            7..=9 => {}
            10 => {
                let own = self.game.sprite(k).kind();
                if let Some((j, _)) = self.spawn_from(k, own) {
                    self.set_sprite_x(j, self.game.get_u16(at::LINK_X_COORD));
                    self.set_sprite_y(j, self.game.get_u16(at::LINK_Y_COORD));
                    self.game.set_sprite_subtype2(j, 3);
                    self.game.set_sprite_ignore_projectile(j, 3);
                }
                self.game.set_sprite_ai_state(k, 11);
                does(self, k, Smith::Reunites);
                self.game.set_sprite_graphics(k, 4);
            }
            11 => {
                self.show_solicited_message(k, says.thanks);
            }
            _ => {}
        }
    }

    /// Whether the hero strikes with the hammer right here.
    pub fn hears_hammer(&mut self, k: usize) -> bool {
        self.game.sprite(k).aux1_delay() == 0
            && self.game.get_u8(at::HUD_CUR_ITEM) == 3
            && self.game.get_u8(at::LINK_ITEM_IN_HAND) & 2 != 0
            && self.game.get_u8(at::PLAYER_HANDLER_TIMER) == 2
            && self.check_damage_same_layer(k)
    }

    /// A spark flies. It is of the smith's own kind, in form 1.
    pub fn smith_strikes(&mut self, k: usize) {
        let own = self.game.sprite(k).kind();
        let Some(j) = self.spawn_on_ground(k, own) else {
            return;
        };
        let dx = if self.game.sprite(k).scratch_d() != 0 {
            (-15i8) as u8
        } else {
            15
        };
        self.game
            .set_sprite_x_low(j, self.game.sprite(j).x_low().wrapping_add(dx));
        self.game
            .set_sprite_y_low(j, self.game.sprite(j).y_low().wrapping_add(2));
        self.game.set_sprite_subtype2(j, 1);
    }

    /// The spark, soon gone.
    pub fn smiths_spark(&mut self, k: usize) {
        const GFX: [i8; 7] = [0, 1, 2, 1, 2, 1, -1];
        const DELAY: [u8; 6] = [4, 1, 3, 2, 1, 1];
        if self.return_if_inactive(k) {
            return;
        }
        if self.game.sprite(k).main_delay() == 0 {
            let a = self.game.sprite(k).scratch_a();
            self.game.set_sprite_scratch_a(k, a.wrapping_add(1) & 7);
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
