//! Games for a prize: shooting at what goes by, digging against the clock,
//! opening chests, and a race.

use super::Mind;
use z3_engine::fields as at;
use z3_engine::numbers::Amount;
use z3_engine::sprite::SpriteHooks;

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

/// The clock of a race, and what it showed at the end.
const CLOCK: at::Field = at::TRAIL_SCRATCH.at(0x3a4);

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
        if self.return_if_inactive(slot) {
            return;
        }
        self.game.set_sprite_flags4(slot, 0);
        self.stops_hero(slot);
        let delay = self.game.sprite(slot).main_delay();
        if delay != 0 {
            if delay & 7 == 0 {
                self.sfx2(slot, 0x11);
            }
            self.game.set_sprite_graphics(slot, (delay & 4) >> 2);
        } else {
            const GRAPHICS: [u8; 4] = [3, 4, 3, 2];
            let graphics_index = if self.game.sprite(slot).ai_state() != 0 {
                usize::from(self.game.get_u8(at::FRAME_COUNTER) >> 5 & 3)
            } else {
                0
            };
            self.game
                .set_sprite_graphics(slot, GRAPHICS[graphics_index]);
        }

        match self.game.sprite(slot).ai_state() {
            0 => {
                self.game.set_sprite_flags4(slot, 10);
                if self.check_damage_same_layer(slot)
                    && self.game.get_u8(at::BUTTONS_PRESSED_2) & 0x80 != 0
                {
                    self.game.set_sprite_ai_state(slot, 1);
                    self.host_says(slot, game.asks);
                }
            }
            1 | 3 => {
                if self.hears_yes() && self.game.amount(Amount::Money) >= i64::from(game.price) {
                    self.game.set_sprite_head_direction(slot, 0);
                    self.game.set_u8(at::HIT_STREAK, 0);
                    self.game.set_sprite_ai_state(slot, 2);
                    self.host_says(slot, game.begins);
                } else {
                    self.game.set_sprite_ai_state(slot, 0);
                    self.host_says(slot, game.no);
                }
            }
            2 => self.watches_archery(slot, game, lends, shows_left),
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
        if self.game.sprite(slot).head_direction() == 0 {
            self.game.set_u8(at::BORROWED_ARROWS_LEFT, 5);
            lends(self, slot);
            self.game.set_sprite_aux1_delay(slot, 39);
            self.game.add_amount(Amount::Money, -i64::from(game.price));
            self.game.set_sprite_head_direction(
                slot,
                self.game.sprite(slot).head_direction().wrapping_add(1),
            );
        }
        if !shows_left(self, slot) {
            return;
        }
        let ancilla_active = (0..5).fold(0, |active, i| {
            active | self.game.get_u8(at::ANCILLA_TYPE + i)
        });
        if self.game.get_u8(at::BORROWED_ARROWS_LEFT)
            | self.game.sprite(slot).aux4_delay()
            | ancilla_active
            != 0
        {
            return;
        }
        self.game.set_sprite_flags4(slot, 0xa);
        if self.check_damage_same_layer(slot) && self.game.get_u8(at::BUTTONS_PRESSED_2) & 0x80 != 0
        {
            self.host_says(slot, game.goes_on);
            self.game.set_sprite_ai_state(slot, 3);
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
        if self.return_if_inactive(slot) {
            return;
        }
        if self.game.sprite(slot).aux3_delay() == 1 {
            self.game.set_u8(at::SOUND_EFFECT_1, 0x3c);
        }
        let subtype = self.game.sprite(slot).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(slot, subtype);
        self.move_x(slot);
        if self.game.sprite(slot).aux1_delay() == 0 {
            let delay = self.game.sprite(slot).main_delay();
            self.game.set_sprite_ignore_projectile(slot, delay);
            if delay == 0 {
                if self.check_tile_collision(slot) != 0 {
                    self.game.set_sprite_main_delay(slot, 16);
                    self.game.set_sprite_aux2_delay(slot, 0);
                }
            } else if delay == 1 {
                const TARGET_X: [u8; 2] = [(-24_i8) as u8, 8];
                let graphics = usize::from(self.game.sprite(slot).graphics());
                self.game.set_sprite_x_low(slot, TARGET_X[graphics]);
                self.game
                    .set_sprite_x_high(slot, (self.game.get_u16(at::LINK_X_COORD) >> 8) as u8);
                self.game.set_sprite_aux1_delay(slot, 32);
                self.game.set_sprite_scratch_g(slot, 0);
            }
        }
    }

    /// Pays for a hit, more for each in a row, as field B counts them. The host has
    /// slot 0.
    pub fn pays_for_hit(&mut self, slot: usize, prizes: &[u16]) {
        if self.game.sprite(slot).aux2_delay() == 96 && self.game.get_u8(at::SUBMODULE_INDEX) == 0 {
            self.game.set_sprite_main_delay(0, 112);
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
        if self.return_if_inactive(k) {
            return;
        }
        self.behave_as_barrier(k);
        self.move_xy(k);
        self.game.set_sprite_velocity_x(k, 0);
        match self.game.sprite(k).ai_state() {
            0 => {
                if self.game.sprite(k).y_low().wrapping_add(7) < self.game.get_u8(at::LINK_Y_COORD)
                    && self.direction_to_face_link(k) == 2
                {
                    if let Some(message) = refuses {
                        self.is_told(k, message);
                    } else {
                        self.asks(k, game.asks);
                    }
                }
            }
            1 => {
                if self.hears_yes() && self.game.amount(Amount::Money) >= i64::from(game.price) {
                    self.game.add_amount(Amount::Money, -i64::from(game.price));
                    self.show_message(game.begins);
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_sprite_graphics(k, 1);
                    self.game.set_sprite_main_delay(k, 80);
                    self.game.set_u8(CLOCK, 0);
                    self.game.set_u8(CLOCK + 1, 0);
                    self.game.set_sprite_aux1_delay(k, 5);
                    lends(self, k);
                    self.game.set_u8(at::MUSIC_CONTROL, songs[0]);
                } else {
                    self.show_message(game.no);
                    self.game.set_sprite_ai_state(k, 0);
                }
            }
            2 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 3);
                    self.game.set_sprite_graphics(k, 1);
                } else if self.game.sprite(k).aux1_delay() == 0 {
                    let g = self.game.sprite(k).graphics() ^ 3;
                    self.game.set_sprite_graphics(k, g);
                    if g & 1 != 0 {
                        self.game.set_sprite_velocity_x(k, (-16i8) as u8);
                    }
                    self.game.set_sprite_aux1_delay(k, 5);
                }
            }
            3 => {
                self.game.set_sprite_ai_state(k, 4);
                self.game.set_u8(at::SUPER_BOMB_INDICATOR_UNK1, 0);
                self.game.set_u8(at::SUPER_BOMB_INDICATOR_UNK2, seconds);
            }
            4 => {
                if (self.game.get_u8(at::SUPER_BOMB_INDICATOR_UNK2) as i8) > 0
                    || self.game.get_u8(at::LINK_POSITION_MODE) & 1 != 0
                {
                    return;
                }
                self.game.set_u8(at::MUSIC_CONTROL, songs[1]);
                self.game.set_sprite_ai_state(k, 5);
                self.game.set_u8(at::IS_ARCHER_OR_SHOVEL_GAME, 0);
                self.says(game.goes_on);
                self.game.set_u8(at::SUPER_BOMB_INDICATOR_UNK2, 254);
            }
            5 => {
                self.show_solicited_message(k, game.over);
            }
            _ => {}
        }
    }

    /// Lets the hero open some of the chests in the room.
    pub fn chest_host(&mut self, k: usize, game: Game, chances: u8) {
        match self.game.sprite(k).ai_state() {
            0 => {
                if self.game.get_u8(at::MINIGAME_CREDITS).wrapping_sub(1) >= 2
                    && self.show_solicited_message(k, game.asks) & 0x100 != 0
                {
                    self.game.set_sprite_ai_state(k, 1);
                }
            }
            1 => {
                if self.hears_yes() && self.game.pay(game.price) {
                    self.game.set_u8(at::MINIGAME_CREDITS, chances);
                    self.show_message(game.begins);
                    self.game.set_sprite_ai_state(k, 2);
                } else {
                    self.show_message(game.no);
                    self.game.set_sprite_ai_state(k, 0);
                }
            }
            2 => {
                let m = if self.game.get_u8(at::MINIGAME_CREDITS) == 0 {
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
        [cheats, tells, wins, late, again]: [u16; 5],
        limit: u16,
        has_prize: bool,
    ) {
        self.track_body_to_head(k);
        self.game.set_sprite_head_direction(k, 0);
        self.behave_as_barrier(k);
        self.game
            .set_sprite_graphics(k, self.game.get_u8(at::FRAME_COUNTER) >> 3 & 1);
        if self.game.get_u8(at::FLAG_OVERWORLD_AREA_DID_CHANGE) != 0 {
            self.show_message_on_contact(k, cheats);
            return;
        }
        match self.game.sprite(k).ai_state() {
            0 => {
                let elapsed = self.game.get_u16(CLOCK);
                self.game.set_u16(CLOCK + 0x4, elapsed);
                self.game
                    .set_u16(CLOCK + 0x6, self.game.get_u16(CLOCK + 0x2));
                let mut t = elapsed % 6000;
                let a = t / 600;
                t %= 600;
                let b = t / 60;
                t %= 60;
                let c = t / 10;
                t %= 10;
                self.game
                    .set_u8(at::DIALOGUE_NUMBER, t as u8 | (c as u8) << 4);
                self.game
                    .set_u8(at::DIALOGUE_NUMBER + 0x1, b as u8 | (a as u8) << 4);
                let result = self.show_message_on_contact(k, tells);
                if result & 0x100 != 0 {
                    self.game.set_sprite_scratch_d(k, result as u8);
                    self.game.set_sprite_head_direction(k, result as u8);
                    self.game.set_sprite_ai_state(k, 1);
                }
            }
            1 => {
                let (message, state) = if has_prize {
                    (again, 4)
                } else if self.game.get_u16(CLOCK + 0x4) < limit {
                    (wins, 3)
                } else {
                    (late, 2)
                };
                self.show_message(message);
                self.game.set_sprite_ai_state(k, state);
                if state != 4 {
                    let handler = self.game.get_u8(at::LINK_PLAYER_HANDLER_STATE);
                    self.game.set_sprite_scratch_d(k, handler);
                    self.game.set_sprite_head_direction(k, handler);
                }
            }
            state @ 2..=4 => {
                let message = [0, 0, late, wins, again][usize::from(state)];
                let result = if state == 2 {
                    self.show_message_on_contact(k, message)
                } else {
                    self.show_solicited_message(k, message)
                };
                if result & 0x100 != 0 {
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
        self.track_body_to_head(k);
        let head = self.direction_to_face_link(k) ^ 3;
        self.game.set_sprite_head_direction(k, head);
        match self.game.sprite(k).ai_state() {
            0 => {
                let message = if self.game.sprite(k).x_low() < self.game.get_u8(at::LINK_X_COORD) {
                    begins
                } else {
                    cheats
                };
                let result = self.show_message_on_contact(k, message);
                if message == begins && result & 0x100 != 0 {
                    self.game.set_sprite_scratch_d(k, result as u8);
                    self.game.set_sprite_head_direction(k, result as u8);
                    self.game.set_sprite_ai_state(k, 1);
                    self.game.set_u16(CLOCK, 0);
                    self.game.set_u16(CLOCK + 0x2, 0);
                    self.game.set_sprite_scratch_a(k, 0);
                    self.game.set_u8(at::FLAG_OVERWORLD_AREA_DID_CHANGE, 0);
                }
            }
            1 => {
                self.sfx3(k, 7);
                self.game.set_sprite_ai_state(k, 2);
            }
            2 => {
                let a = self.game.sprite(k).scratch_a().wrapping_add(1);
                self.game.set_sprite_scratch_a(k, a);
                if a == 63 {
                    self.game.set_sprite_scratch_a(k, 0);
                    let lo = self.game.get_u16(CLOCK).wrapping_add(1);
                    self.game.set_u16(CLOCK, lo);
                    if lo == 0 {
                        let hi = self.game.get_u16(CLOCK + 0x2).wrapping_add(1);
                        self.game.set_u16(CLOCK + 0x2, hi);
                    }
                }
            }
            _ => {}
        }
    }
}
