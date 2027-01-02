//! People who give something away, once they are asked, woken or well paid
//! with a secret.

use crate::natives::Mind;
use crate::natives::people::townsfolk::{AGREED, ASKED, WAITS, was_said};
use z3_engine::characters::sprite::SpriteHooks;

/// What a quest does for someone who plays music.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Player {
    Gives,
    /// Hears the song, and it grows quiet around.
    Listens,
    /// Is something else now.
    Changes,
}

/// How things are with someone who plays.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Tune {
    /// Misses what they play with.
    IsLost,
    /// The hero looks for it.
    IsSought,
    /// The hero has it.
    IsFound,
    IsOver,
}

/// What someone ill says: waiting, offering what they have, and after that.
pub type SickSays = [u16; 3];
/// What a player says: asks, yes, no, waiting, and remembering.
pub type PlayerSays = [u16; 5];
/// What the one with a secret says: that it is one, asks, no, thanks, and calls.
pub type KeeperSays = [u16; 5];

/// What a quest does for someone with a secret.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Secret {
    /// Comes along with the hero.
    Follows,
    /// Pays for the promise.
    Pays,
}

/// What a quest does for a great fish.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GreatFish {
    /// Falls into the water, or leaves it.
    Plops,
    Splashes,
    Gives,
    /// Has nothing more to give, and spits.
    Spits,
}

impl<H: SpriteHooks> Mind<'_, '_, H> {
    /// Gives something once to whoever asks. `gives` does so and says whether it was
    /// still there.
    pub fn gives_once(
        &mut self,
        k: usize,
        asks: u16,
        gives: &mut impl FnMut(&mut Self, usize) -> bool,
    ) {
        self.behave_as_barrier(k);
        match self.game.sprite(k).ai_state() {
            WAITS => {
                self.asks(k, asks);
            }
            ASKED => {
                let given = gives(self, k);
                self.game
                    .set_sprite_ai_state(k, if given { AGREED } else { WAITS });
            }
            AGREED => self.game.set_sprite_ai_state(k, WAITS),
            _ => {}
        }
    }

    /// Someone who sleeps and snores bubbles. Woken, they give what they have.
    pub fn sleeper(&mut self, k: usize, says: u16, gives: &mut impl FnMut(&mut Self, usize)) {
        /// What they do, in this order.
        const SLEEPS: u8 = 0;
        const WAKES: u8 = 1;
        const GIVES: u8 = 2;
        const IS_AWAKE: u8 = 3;
        /// The engine's numbers of the boxes in which they are touched, and heard.
        const TOUCHES: u8 = 3;
        const HEARS: u8 = 7;
        const BUBBLE_BURSTS: u8 = 4;
        /// Turns from one bubble to the next.
        const BREATH: u8 = 160;
        const NOBODY: u8 = u8::MAX;
        if self.return_if_inactive(k) {
            return;
        }
        self.game.set_sprite_flags4(k, TOUCHES);
        self.stops_hero(k);
        match self.game.sprite(k).ai_state() {
            SLEEPS => {
                self.game.set_sprite_flags4(k, HEARS);
                if self.check_damage_same_layer(k) && self.presses_action() {
                    self.game.set_sprite_ai_state(k, WAKES);
                    let bubble = usize::from(self.game.sprite(k).scratch_e());
                    self.game.set_sprite_main_delay(bubble, BUBBLE_BURSTS);
                    self.game.hero_mut().is_held = 1;
                }
                if self.game.sprite(k).aux2_delay() == 0 {
                    self.game.set_sprite_aux2_delay(k, BREATH);
                    let bubble = self.breathes(k).map_or(NOBODY, |j| j as u8);
                    self.game.set_sprite_scratch_e(k, bubble);
                }
            }
            WAKES if self.game.sprite(k).main_delay() == 0 => {
                const POSES: [(u8, u8); 7] =
                    [(0, 6), (1, 2), (0, 6), (1, 6), (0, 2), (1, 100), (2, 30)];
                if !self.next_pose(k, &POSES) {
                    self.show_message(says);
                    self.game.set_sprite_ai_state(k, GIVES);
                }
            }
            GIVES => {
                self.game.set_sprite_ai_state(k, IS_AWAKE);
                self.game.set_sprite_graphics(k, 1);
                gives(self, k);
            }
            IS_AWAKE => {
                self.game.hero_mut().is_held = 0;
                self.game.set_sprite_graphics(k, 0);
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_main_delay(k, BREATH);
                    self.breathes(k);
                }
            }
            _ => {}
        }
    }

    /// A bubble, of the sleeper's own kind, in form 1.
    pub fn breathes(&mut self, k: usize) -> Option<usize> {
        const FLOATS: u8 = 96;
        const GROWS: u8 = 48;
        let own = self.game.sprite(k).kind();
        let j = self.spawn(k, own)?;

        self.game.set_sprite_subtype2(j, 1);
        self.game.set_sprite_velocity_z(j, 2);
        self.game.set_sprite_main_delay(j, FLOATS);
        self.game.set_sprite_aux1_delay(j, GROWS);
        self.game.set_sprite_ignore_projectile(j, GROWS);
        self.game.set_sprite_flags2(j, 0);
        Some(j)
    }

    /// Someone ill in bed who lends what they can't use, if the hero `may_have` it.
    pub fn sick_one(
        &mut self,
        k: usize,
        [waits, offers, thanks]: SickSays,
        may_have: bool,
        gift: u8,
    ) {
        /// What they do, in this order.
        const LIES: u8 = 0;
        const WAKES: u8 = 1;
        const LENDS: u8 = 2;
        const THANKS: u8 = 3;
        if self.return_if_inactive(k) {
            return;
        }
        match self.game.sprite(k).ai_state() {
            LIES => {
                if self.check_if_link_is_busy() || !self.check_damage_same_layer(k) {
                    return;
                }
                if !may_have {
                    self.show_solicited_message(k, waits);
                } else {
                    self.game.hero_mut().is_held = self.game.hero().is_held.wrapping_add(1);
                    self.game.set_sprite_ai_state(k, WAKES);
                }
            }
            WAKES if self.game.sprite(k).main_delay() == 0 => {
                const POSES: [(u8, u8); 7] =
                    [(0, 8), (1, 12), (0, 8), (1, 12), (0, 8), (1, 96), (2, 16)];
                if !self.next_pose(k, &POSES) {
                    self.show_message(offers);
                    self.game.set_sprite_ai_state(k, LENDS);
                }
            }
            LENDS => {
                self.gives(gift);
                self.game.hero_mut().is_held = 0;
                self.game.set_sprite_ai_state(k, THANKS);
            }
            THANKS => {
                self.game.set_sprite_graphics(k, 1);
                self.show_solicited_message(k, thanks);
            }
            _ => {}
        }
    }

    /// Someone who can't play any more, lends what they played with, and hears it
    /// once more.
    pub fn player(
        &mut self,
        k: usize,
        [asks, yes, no, waits, remembers]: PlayerSays,
        tune: Tune,
        is_played: bool,
        does: &mut impl FnMut(&mut Self, usize, Player),
    ) {
        /// What they do, in this order.
        const WAITS: u8 = 0;
        const ASKED: u8 = 1;
        const GIVES: u8 = 2;
        const HEARS: u8 = 3;
        const DANCES: u8 = 4;
        const IS_OVER: u8 = 5;
        /// How they look in the end.
        const TRANSFORMED: u8 = 3;
        /// From this pose on there is a sound with each.
        const FIRST_SOUND: u8 = 3;
        const SOUND: u8 = 0x33;
        /// The engine's order to play as loud as before.
        const FULL_VOLUME: u8 = 0xf3;
        const GRAPHICS: [i8; 20] = [1, 1, 1, 1, 2, 1, 2, 1, 2, 1, 2, 3, 2, 3, 2, 3, 2, 3, 2, -1];
        const DELAY: [i8; 19] = [
            -1, -1, -1, 16, 2, 12, 6, 8, 10, 4, 14, 2, 10, 6, 6, 10, 2, 14, 2,
        ];
        if self.return_if_inactive(k) {
            return;
        }
        match self.game.sprite(k).ai_state() {
            WAITS => match tune {
                Tune::IsLost => {
                    self.asks(k, asks);
                }
                Tune::IsSought => {
                    self.show_solicited_message(k, waits);
                }
                Tune::IsFound => {
                    self.game.set_sprite_graphics(k, 1);
                    if was_said(self.show_solicited_message(k, remembers)) {
                        self.game.set_sprite_ai_state(k, HEARS);
                    }
                }
                Tune::IsOver => self.game.set_sprite_graphics(k, TRANSFORMED),
            },
            ASKED => {
                let agreed = self.hears_yes();
                self.settles(k, agreed, [yes, no]);
            }
            GIVES => {
                does(self, k, Player::Gives);
                self.game.set_sprite_ai_state(k, WAITS);
            }
            HEARS => {
                if is_played {
                    self.game.set_sprite_ai_state(k, DANCES);
                    does(self, k, Player::Listens);
                    self.game.hero_mut().is_held = self.game.hero().is_held.wrapping_add(1);
                }
            }
            DANCES if self.game.sprite(k).main_delay() == 0 => {
                let a = self.game.sprite(k).scratch_a();
                if a >= FIRST_SOUND {
                    self.sfx2(k, SOUND);
                }
                self.game.set_sprite_scratch_a(k, a.wrapping_add(1));
                let graphic = GRAPHICS[usize::from(a)];
                if graphic >= 0 {
                    self.game.set_sprite_graphics(k, graphic as u8);
                    self.game
                        .set_sprite_main_delay(k, DELAY[usize::from(a)] as u8);
                } else {
                    self.game.sounds_mut().song = FULL_VOLUME;
                    self.game.set_sprite_ai_state(k, IS_OVER);
                    self.game.hero_mut().is_held = 0;
                }
            }
            IS_OVER => {
                self.game.set_sprite_graphics(k, TRANSFORMED);
                does(self, k, Player::Changes);
            }
            _ => {}
        }
    }

    /// Someone who comes along once the way is free, and pays the hero who keeps
    /// quiet about them.
    pub fn secret_keeper(
        &mut self,
        k: usize,
        [says, asks, no, thanks, calls]: KeeperSays,
        does: &mut impl FnMut(&mut Self, usize, Secret),
    ) {
        /// What they do, in this order.
        const WAITS: u8 = 0;
        const JOINS: u8 = 1;
        const ASKS: u8 = 2;
        const HEARS: u8 = 3;
        const THANKS: u8 = 4;
        const STAYS: u8 = 5;
        const ONE_TILE: u8 = 16;
        self.behave_as_barrier(k);
        match self.game.sprite(k).ai_state() {
            WAITS => {
                self.show_solicited_message(k, says);
                let old_x = self.game.sprite(k).x_low();
                self.game.set_sprite_x_low(k, old_x.wrapping_sub(ONE_TILE));
                self.get_16bit_coords(k);
                self.game.set_sprite_velocity_x(k, 1);
                self.game.set_sprite_velocity_y(k, 1);
                if self.check_tile_collision(k) == 0 {
                    self.game.set_sprite_ai_state(k, JOINS);
                    if self.game.companion().kind != 0 {
                        self.game.set_sprite_ai_state(k, STAYS);
                    }
                }
                self.game.set_sprite_x_low(k, old_x);
            }
            JOINS => {
                does(self, k, Secret::Follows);
                self.game.set_sprite_state(k, 0);
            }
            ASKS => {
                if self.check_if_link_is_busy() {
                    return;
                }
                let result = if self.game.companion().was_left != 0 {
                    self.show_solicited_message(k, asks)
                } else {
                    self.show_message_on_contact(k, asks)
                };
                if was_said(result) {
                    self.game.set_sprite_ai_state(k, HEARS);
                }
            }
            HEARS => {
                if self.hears_yes() {
                    if self.game.companion().was_left != 0 {
                        self.show_message(calls);
                        self.game.set_sprite_ai_state(k, ASKS);
                    } else {
                        does(self, k, Secret::Pays);
                        self.game.set_sprite_ai_state(k, THANKS);
                        self.game.companion_mut().kind = 0;
                    }
                } else {
                    self.show_message(no);
                    self.game.set_sprite_ai_state(k, ASKS);
                }
            }
            THANKS => {
                self.show_solicited_message(k, thanks);
            }
            STAYS => {
                self.show_solicited_message(k, says);
            }
            _ => {}
        }
    }

    /// A great fish that something was thrown at. It comes up, gives what it has if
    /// it has not yet, and goes.
    pub fn great_fish(
        &mut self,
        k: usize,
        says: [u16; 2],
        has_given: bool,
        does: &mut impl FnMut(&mut Self, usize, GreatFish),
    ) {
        /// What it does, in this order.
        const HIDES: u8 = 0;
        const TREMBLES: u8 = 1;
        const LEAPS: u8 = 2;
        const TALKS: u8 = 3;
        const SLOTS: usize = 16;
        /// The engine's state of what falls into the water.
        const FALLS_IN: u8 = 3;
        /// How far away it still hears that.
        const NEAR: u16 = 32;
        const LONG: u8 = u8::MAX;
        /// The ground trembles once so many turns are left.
        const QUAKES: u8 = 0xc0;
        const TREMBLING: u8 = 7;
        const QUIET: u8 = 5;
        /// How fast it jumps, and falls again.
        const JUMPS: u8 = 48;
        /// Turns that each of its looks stays when it leaps.
        const LOOK: u8 = 4;
        /// What happens when so many turns are left.
        const SPLASHES: [u8; 3] = [160, 252, 4];
        const PLOPS: u8 = 10;
        const SPEAKS: u8 = 96;
        const GIVES: u8 = 80;
        /// It can be seen so many turns before the end.
        const IS_UP: u8 = 160;
        const LAST_LOOK: u8 = 8;
        if self.return_if_inactive(k) {
            return;
        }
        match self.game.sprite(k).ai_state() {
            HIDES => {
                for j in (0..SLOTS).rev() {
                    if j != k
                        && self.game.sprite(j).state() == FALLS_IN
                        && self
                            .game
                            .cast()
                            .x
                            .wrapping_sub(self.sprite_x(j))
                            .wrapping_add(NEAR)
                            < NEAR * 2
                        && self
                            .game
                            .cast()
                            .y
                            .wrapping_sub(self.sprite_y(j))
                            .wrapping_add(NEAR)
                            < NEAR * 2
                    {
                        self.game.set_sprite_ai_state(k, TREMBLES);
                        self.game.set_sprite_main_delay(k, LONG);
                        return;
                    }
                }
            }
            TREMBLES => {
                let j = self.game.sprite(k).main_delay();
                if j == 0 {
                    self.game.set_sprite_ai_state(k, LEAPS);
                    self.game.set_sprite_main_delay(k, LONG);
                    self.game.camera_mut().shake_x = 0;
                    self.game.sounds_mut().ambient = QUIET;
                    self.game.set_sprite_velocity_z(k, JUMPS);
                    self.game.set_sprite_velocity_x(k, 0);
                    does(self, k, GreatFish::Plops);
                } else if j < QUAKES {
                    if j == QUAKES - 1 {
                        self.game.sounds_mut().ambient = TREMBLING;
                    }
                    self.game.camera_mut().shake_x = if j & 1 != 0 { u16::MAX } else { 1 };
                    self.game.hero_mut().is_held = 1;
                }
            }
            LEAPS => {
                const G: [u8; 16] = [1, 2, 2, 2, 2, 3, 3, 3, 4, 4, 4, 5, 0, 0, 0, 0];
                let s = self.game.sprite(k).subtype2().wrapping_add(1);
                self.game.set_sprite_subtype2(k, s);
                self.move_xyz(k);
                let z = self.game.sprite(k).velocity_z().wrapping_sub(2);
                self.game.set_sprite_velocity_z(k, z);
                if z == JUMPS.wrapping_neg() {
                    does(self, k, GreatFish::Plops);
                }
                if (self.game.sprite(k).z() as i8) < 0 {
                    self.game.set_sprite_z(k, 0);
                    self.game.set_sprite_ai_state(k, TALKS);
                    self.game.set_sprite_main_delay(k, LONG);
                }
                self.game.set_sprite_graphics(k, G[usize::from(s / LOOK)]);
            }
            TALKS => {
                const G: [u8; 20] = [0, 6, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 6, 6];
                let j = self.game.sprite(k).main_delay();
                if j == 0 {
                    self.game.set_sprite_state(k, 0);
                } else {
                    if SPLASHES.contains(&j) {
                        does(self, k, GreatFish::Splashes);
                    } else if j == PLOPS {
                        does(self, k, GreatFish::Plops);
                    } else if j == SPEAKS {
                        self.game.hero_mut().is_held = 0;
                        self.says(says[usize::from(has_given)]);
                        return;
                    } else if j == GIVES {
                        does(
                            self,
                            k,
                            if has_given {
                                GreatFish::Spits
                            } else {
                                GreatFish::Gives
                            },
                        );
                    }
                    if j < IS_UP {
                        self.game
                            .set_sprite_graphics(k, G[usize::from(j / LAST_LOOK)]);
                    }
                }
            }
            _ => {}
        }
    }
}
