//! Games for a prize: shooting at what goes by, digging against the clock,
//! opening chests, and a race.

use crate::natives::Mind;
use crate::natives::people::ponds::in_tens;
use crate::natives::people::townsfolk::{AGREED, ASKED, WAITS, was_said};
use z3_engine::characters::sprite::SpriteHooks;
use z3_engine::fields as at;
use z3_engine::state::numbers::Amount;

/// What the host of a game says, and what a round costs.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Game {
    pub asks: u16,
    pub price: u16,
    pub begins: u16,
    pub no: u16,
    /// While a round goes on, or to ask for another.
    pub goes_on: u16,
    pub over: u16,
}

/// What is said at the end of a race: to who cheats, the time, to who wins, to
/// who is late, and to who has won before.
pub type RaceSays = [u16; 5];

/// The clock of a race, and what it showed at the end.
const CLOCK: at::Field = at::TRAIL_SCRATCH.at(0x3a4);
const CLOCK_HIGH: at::Field = at::TRAIL_SCRATCH.at(0x3a6);
const RESULT: at::Field = at::TRAIL_SCRATCH.at(0x3a8);
const RESULT_HIGH: at::Field = at::TRAIL_SCRATCH.at(0x3aa);

/// The engine's number of the box in which a host is heard.
const HEARS: u8 = 10;
const PLAYS: u8 = 2;
const PLAYS_ON: u8 = 3;

impl<H: SpriteHooks> Mind<'_, '_, H> {
    /// The host of an archery game, who beats the time and lends five arrows. Stage
    /// 2 is a round.
    pub fn archery_host(
        &mut self,
        slot: usize,
        game: Game,
        lends: &mut impl FnMut(&mut Self, usize),
        shows_left: &mut impl FnMut(&mut Self, usize) -> bool,
    ) {
        /// Turns of a beat.
        const BEAT: u8 = 8;
        /// The hand is up in the second half of it.
        const HIGH: u8 = 4;
        const SOUND: u8 = 0x11;
        /// Turns that each look stays during a round.
        const STAYS: u8 = 32;
        if self.return_if_inactive(slot) {
            return;
        }
        self.game.set_sprite_flags4(slot, 0);
        self.stops_hero(slot);
        let delay = self.game.sprite(slot).main_delay();
        if delay != 0 {
            if delay.is_multiple_of(BEAT) {
                self.sfx2(slot, SOUND);
            }
            self.game.set_sprite_graphics(slot, delay / HIGH % 2);
        } else {
            const GRAPHICS: [u8; 4] = [3, 4, 3, 2];
            let graphics_index = if self.game.sprite(slot).ai_state() != 0 {
                usize::from(self.game.scene().frame / STAYS % GRAPHICS.len() as u8)
            } else {
                0
            };
            self.game
                .set_sprite_graphics(slot, GRAPHICS[graphics_index]);
        }

        match self.game.sprite(slot).ai_state() {
            WAITS => {
                self.game.set_sprite_flags4(slot, HEARS);
                if self.check_damage_same_layer(slot) && self.presses_action() {
                    self.game.set_sprite_ai_state(slot, ASKED);
                    self.host_says(slot, game.asks);
                }
            }
            ASKED | PLAYS_ON => {
                if self.hears_yes() && self.game.amount(Amount::Money) >= i64::from(game.price) {
                    self.game.set_sprite_head_direction(slot, 0);
                    self.game.cast_mut().hit_streak = 0;
                    self.game.set_sprite_ai_state(slot, PLAYS);
                    self.host_says(slot, game.begins);
                } else {
                    self.game.set_sprite_ai_state(slot, WAITS);
                    self.host_says(slot, game.no);
                }
            }
            PLAYS => self.watches_archery(slot, game, lends, shows_left),
            _ => {}
        }
    }

    /// One round. `shows_left` paints the arrows that are left, and says whether the
    /// host can be seen.
    pub fn watches_archery(
        &mut self,
        slot: usize,
        game: Game,
        lends: &mut impl FnMut(&mut Self, usize),
        shows_left: &mut impl FnMut(&mut Self, usize) -> bool,
    ) {
        const ARROWS: u8 = 5;
        const PAUSE: u8 = 39;
        /// The engine has so many effects of the hero.
        const SHOTS: usize = 5;
        if self.game.sprite(slot).head_direction() == 0 {
            self.game.cast_mut().borrowed_arrows = ARROWS;
            lends(self, slot);
            self.game.set_sprite_aux1_delay(slot, PAUSE);
            self.game.add_amount(Amount::Money, -i64::from(game.price));
            self.game.set_sprite_head_direction(
                slot,
                self.game.sprite(slot).head_direction().wrapping_add(1),
            );
        }
        if !shows_left(self, slot) {
            return;
        }
        let ancilla_active = (0..SHOTS).fold(0, |active, i| active | self.game.ancilla(i).kind());
        if self.game.cast().borrowed_arrows | self.game.sprite(slot).aux4_delay() | ancilla_active
            != 0
        {
            return;
        }
        self.game.set_sprite_flags4(slot, HEARS);
        if self.check_damage_same_layer(slot) && self.presses_action() {
            self.host_says(slot, game.goes_on);
            self.game.set_sprite_ai_state(slot, PLAYS_ON);
        }
    }

    /// Says something and stops beating the time.
    pub fn host_says(&mut self, slot: usize, message: u16) {
        self.says(message);
        self.game.set_sprite_main_delay(slot, 0);
    }

    /// What goes by to be shot at. It comes back at the side that its picture
    /// belongs to.
    pub fn archery_target(&mut self, slot: usize) {
        const SOUND: u8 = 0x3c;
        const LEAVES: u8 = 16;
        const COMES_BACK: u8 = 32;
        if self.return_if_inactive(slot) {
            return;
        }
        if self.game.sprite(slot).aux3_delay() == 1 {
            self.game.sounds_mut().effect_a = SOUND;
        }
        let subtype = self.game.sprite(slot).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(slot, subtype);
        self.move_x(slot);
        if self.game.sprite(slot).aux1_delay() == 0 {
            let delay = self.game.sprite(slot).main_delay();
            self.game.set_sprite_ignore_projectile(slot, delay);
            if delay == 0 {
                if self.check_tile_collision(slot) != 0 {
                    self.game.set_sprite_main_delay(slot, LEAVES);
                    self.game.set_sprite_aux2_delay(slot, 0);
                }
            } else if delay == 1 {
                const TARGET_X: [u8; 2] = [(-24_i8) as u8, 8];
                let graphics = usize::from(self.game.sprite(slot).graphics());
                self.game.set_sprite_x_low(slot, TARGET_X[graphics]);
                self.game
                    .set_sprite_x_high(slot, self.game.hero().x.to_le_bytes()[1]);
                self.game.set_sprite_aux1_delay(slot, COMES_BACK);
                self.game.set_sprite_scratch_g(slot, 0);
            }
        }
    }

    /// Pays for a hit, more for each in a row, as field B counts them. The host has
    /// slot 0.
    pub fn pays_for_hit(&mut self, slot: usize, prizes: &[u16]) {
        /// So many turns after the hit.
        const PAYS: u8 = 96;
        const CHEERS: u8 = 112;
        if self.game.sprite(slot).aux2_delay() == PAYS && self.game.scene().step == 0 {
            self.game.set_sprite_main_delay(0, CHEERS);
            let prize_index = usize::from(self.game.sprite(slot).scratch_b().wrapping_sub(1));
            self.game
                .add_amount(Amount::Money, i64::from(prizes[prize_index]));
        }
    }

    /// Lends a shovel for so many seconds, steps aside, and takes it back.
    /// `refuses` is what is said to those who may not play. The songs are for the
    /// round and after it.
    pub fn digging_host(
        &mut self,
        k: usize,
        game: Game,
        seconds: u8,
        songs: [u8; 2],
        refuses: Option<u16>,
        lends: &mut impl FnMut(&mut Self, usize),
    ) {
        /// What they do, in this order.
        const WAITS: u8 = 0;
        const ASKED: u8 = 1;
        const STEPS_ASIDE: u8 = 2;
        const BEGINS: u8 = 3;
        const WATCHES: u8 = 4;
        const IS_OVER: u8 = 5;
        /// The hero has to be so far below.
        const NEAR: u8 = 7;
        const STEPPING: u8 = 80;
        const STEP: u8 = 5;
        const OTHER_FOOT: u8 = 3;
        const LEFT: i8 = -16;
        /// The engine's number of a clock that does not run.
        const IS_STOPPED: u8 = 254;
        if self.return_if_inactive(k) {
            return;
        }
        self.behave_as_barrier(k);
        self.move_xy(k);
        self.game.set_sprite_velocity_x(k, 0);
        match self.game.sprite(k).ai_state() {
            WAITS => {
                if self.game.sprite(k).y_low().wrapping_add(NEAR) < self.game.hero().y_low()
                    && self.direction_to_face_link(k) == 2
                {
                    if let Some(message) = refuses {
                        self.is_told(k, message);
                    } else {
                        self.asks(k, game.asks);
                    }
                }
            }
            ASKED => {
                if self.hears_yes() && self.game.amount(Amount::Money) >= i64::from(game.price) {
                    self.game.add_amount(Amount::Money, -i64::from(game.price));
                    self.show_message(game.begins);
                    self.game.set_sprite_ai_state(k, STEPS_ASIDE);
                    self.game.set_sprite_graphics(k, 1);
                    self.game.set_sprite_main_delay(k, STEPPING);
                    self.game.set_u8(CLOCK, 0);
                    self.game.set_u8(CLOCK + 1, 0);
                    self.game.set_sprite_aux1_delay(k, STEP);
                    lends(self, k);
                    self.game.sounds_mut().song = songs[0];
                } else {
                    self.show_message(game.no);
                    self.game.set_sprite_ai_state(k, WAITS);
                }
            }
            STEPS_ASIDE => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, BEGINS);
                    self.game.set_sprite_graphics(k, 1);
                } else if self.game.sprite(k).aux1_delay() == 0 {
                    let g = self.game.sprite(k).graphics() ^ OTHER_FOOT;
                    self.game.set_sprite_graphics(k, g);
                    if g & 1 != 0 {
                        self.game.set_sprite_velocity_x(k, LEFT.cast_unsigned());
                    }
                    self.game.set_sprite_aux1_delay(k, STEP);
                }
            }
            BEGINS => {
                self.game.set_sprite_ai_state(k, WATCHES);
                self.game.companion_mut().bomb_frames = 0;
                self.game.companion_mut().bomb_seconds = seconds;
            }
            WATCHES => {
                if (self.game.companion().bomb_seconds as i8) > 0
                    || self.game.hero().item_pose & 1 != 0
                {
                    return;
                }
                self.game.sounds_mut().song = songs[1];
                self.game.set_sprite_ai_state(k, IS_OVER);
                self.game.hero_mut().plays_game = 0;
                self.says(game.goes_on);
                self.game.companion_mut().bomb_seconds = IS_STOPPED;
            }
            IS_OVER => {
                self.show_solicited_message(k, game.over);
            }
            _ => {}
        }
    }

    /// Lets the hero open some of the chests in the room.
    pub fn chest_host(&mut self, k: usize, game: Game, chances: u8) {
        match self.game.sprite(k).ai_state() {
            WAITS => {
                if self.game.room().chances.wrapping_sub(1) >= 2 && self.is_told(k, game.asks) {
                    self.game.set_sprite_ai_state(k, ASKED);
                }
            }
            ASKED => {
                if self.hears_yes() && self.game.pay(game.price) {
                    self.game.room_mut().chances = chances;
                    self.show_message(game.begins);
                    self.game.set_sprite_ai_state(k, AGREED);
                } else {
                    self.show_message(game.no);
                    self.game.set_sprite_ai_state(k, WAITS);
                }
            }
            AGREED => {
                let m = if self.game.room().chances == 0 {
                    game.over
                } else {
                    game.goes_on
                };
                self.show_solicited_message(k, m);
            }
            _ => {}
        }
    }

    /// Stands at the end of a race and tells how long it took. Whoever takes less
    /// than the `limit` wins.
    pub fn race_goal(
        &mut self,
        k: usize,
        [cheats, tells, wins, late, again]: RaceSays,
        limit: u16,
        has_prize: bool,
    ) {
        /// What it does, in this order.
        const WAITS: u8 = 0;
        const TELLS: u8 = 1;
        const IS_LATE: u8 = 2;
        const WINS: u8 = 3;
        const HAS_WON: u8 = 4;
        const STEP: u8 = 8;
        const MINUTE: u16 = 60;
        const MOST_MINUTES: u16 = 100;
        self.track_body_to_head(k);
        self.game.set_sprite_head_direction(k, 0);
        self.behave_as_barrier(k);
        self.game
            .set_sprite_graphics(k, self.game.scene().frame / STEP % 2);
        if self.game.area().has_changed != 0 {
            self.show_message_on_contact(k, cheats);
            return;
        }
        match self.game.sprite(k).ai_state() {
            WAITS => {
                let elapsed = self.game.get_u16(CLOCK);
                self.game.set_u16(RESULT, elapsed);
                self.game
                    .set_u16(RESULT_HIGH, self.game.get_u16(CLOCK_HIGH));
                // Two digits for the seconds and two for the minutes.
                self.game.dialogue_mut().digits[0] = in_tens((elapsed % MINUTE) as u8);
                self.game.dialogue_mut().digits[1] =
                    in_tens((elapsed / MINUTE % MOST_MINUTES) as u8);
                let result = self.show_message_on_contact(k, tells);
                if was_said(result) {
                    self.game.set_sprite_scratch_d(k, result as u8);
                    self.game.set_sprite_head_direction(k, result as u8);
                    self.game.set_sprite_ai_state(k, TELLS);
                }
            }
            TELLS => {
                let (message, state) = if has_prize {
                    (again, HAS_WON)
                } else if self.game.get_u16(RESULT) < limit {
                    (wins, WINS)
                } else {
                    (late, IS_LATE)
                };
                self.show_message(message);
                self.game.set_sprite_ai_state(k, state);
                if state != HAS_WON {
                    let handler = self.game.hero().action;
                    self.game.set_sprite_scratch_d(k, handler);
                    self.game.set_sprite_head_direction(k, handler);
                }
            }
            state @ IS_LATE..=HAS_WON => {
                let message = [0, 0, late, wins, again][usize::from(state)];
                let result = if state == IS_LATE {
                    self.show_message_on_contact(k, message)
                } else {
                    self.show_solicited_message(k, message)
                };
                if was_said(result) {
                    self.game.set_sprite_scratch_d(k, result as u8);
                    self.game.set_sprite_head_direction(k, result as u8);
                }
            }
            _ => {}
        }
    }

    /// Stands at the start of a race and lets the clock run for those who come from
    /// the right side.
    pub fn race_start(&mut self, k: usize, [begins, cheats]: [u16; 2]) {
        /// What it does, in this order.
        const WAITS: u8 = 0;
        const STARTS: u8 = 1;
        const RUNS: u8 = 2;
        const SOUND: u8 = 7;
        /// Turns of what the clock counts as a second.
        const SECOND: u8 = 63;
        /// What turns a way around.
        const AWAY: u8 = 3;
        self.track_body_to_head(k);
        let head = self.direction_to_face_link(k) ^ AWAY;
        self.game.set_sprite_head_direction(k, head);
        match self.game.sprite(k).ai_state() {
            WAITS => {
                let message = if self.game.sprite(k).x_low() < self.game.hero().x_low() {
                    begins
                } else {
                    cheats
                };
                let result = self.show_message_on_contact(k, message);
                if message == begins && was_said(result) {
                    self.game.set_sprite_scratch_d(k, result as u8);
                    self.game.set_sprite_head_direction(k, result as u8);
                    self.game.set_sprite_ai_state(k, STARTS);
                    self.game.set_u16(CLOCK, 0);
                    self.game.set_u16(CLOCK_HIGH, 0);
                    self.game.set_sprite_scratch_a(k, 0);
                    self.game.area_mut().has_changed = 0;
                }
            }
            STARTS => {
                self.sfx3(k, SOUND);
                self.game.set_sprite_ai_state(k, RUNS);
            }
            RUNS => {
                let a = self.game.sprite(k).scratch_a().wrapping_add(1);
                self.game.set_sprite_scratch_a(k, a);
                if a == SECOND {
                    self.game.set_sprite_scratch_a(k, 0);
                    let lo = self.game.get_u16(CLOCK).wrapping_add(1);
                    self.game.set_u16(CLOCK, lo);
                    if lo == 0 {
                        let hi = self.game.get_u16(CLOCK_HIGH).wrapping_add(1);
                        self.game.set_u16(CLOCK_HIGH, hi);
                    }
                }
            }
            _ => {}
        }
    }
}
