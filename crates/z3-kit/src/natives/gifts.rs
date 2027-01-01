//! People who give something away, once they are asked, woken or well paid
//! with a secret.

use super::Mind;
use z3_engine::fields as at;
use z3_engine::sprite::SpriteHooks;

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
            0 => {
                self.asks(k, asks);
            }
            1 => {
                let given = gives(self, k);
                self.game.set_sprite_ai_state(k, if given { 2 } else { 0 });
            }
            2 => self.game.set_sprite_ai_state(k, 0),
            _ => {}
        }
    }

    /// Someone who sleeps and snores bubbles. Woken, they give what they have.
    pub fn sleeper(&mut self, k: usize, says: u16, gives: &mut impl FnMut(&mut Self, usize)) {
        if self.return_if_inactive(k) {
            return;
        }
        self.game.set_sprite_flags4(k, 3);
        self.stops_hero(k);
        match self.game.sprite(k).ai_state() {
            0 => {
                self.game.set_sprite_flags4(k, 7);
                if self.check_damage_same_layer(k)
                    && self.game.get_u8(at::BUTTONS_PRESSED_2) & 0x80 != 0
                {
                    self.game.set_sprite_ai_state(k, 1);
                    let bubble = usize::from(self.game.sprite(k).scratch_e());
                    self.game.set_sprite_main_delay(bubble, 4);
                    self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 1);
                }
                if self.game.sprite(k).aux2_delay() == 0 {
                    self.game.set_sprite_aux2_delay(k, 160);
                    let bubble = self.breathes(k).map_or(255, |j| j as u8);
                    self.game.set_sprite_scratch_e(k, bubble);
                }
            }
            1 if self.game.sprite(k).main_delay() == 0 => {
                const WAKES: [(u8, u8); 7] =
                    [(0, 6), (1, 2), (0, 6), (1, 6), (0, 2), (1, 100), (2, 30)];
                if !self.next_pose(k, &WAKES) {
                    self.show_message(says);
                    self.game.set_sprite_ai_state(k, 2);
                }
            }
            2 => {
                self.game.set_sprite_ai_state(k, 3);
                self.game.set_sprite_graphics(k, 1);
                gives(self, k);
            }
            3 => {
                self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 0);
                self.game.set_sprite_graphics(k, 0);
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_main_delay(k, 160);
                    self.breathes(k);
                }
            }
            _ => {}
        }
    }

    /// A bubble, of the sleeper's own kind, in form 1.
    pub fn breathes(&mut self, k: usize) -> Option<usize> {
        let own = self.game.sprite(k).kind();
        let j = self.spawn(k, own)?;

        self.game.set_sprite_subtype2(j, 1);
        self.game.set_sprite_velocity_z(j, 2);
        self.game.set_sprite_main_delay(j, 96);
        self.game.set_sprite_aux1_delay(j, 48);
        self.game.set_sprite_ignore_projectile(j, 48);
        self.game.set_sprite_flags2(j, 0);
        Some(j)
    }

    /// Someone ill in bed who lends what they can't use, if the hero `may_have` it.
    pub fn sick_one(
        &mut self,
        k: usize,
        [waits, offers, thanks]: [u16; 3],
        may_have: bool,
        gift: u8,
    ) {
        if self.return_if_inactive(k) {
            return;
        }
        match self.game.sprite(k).ai_state() {
            0 => {
                if self.check_if_link_is_busy() || !self.check_damage_same_layer(k) {
                    return;
                }
                if !may_have {
                    self.show_solicited_message(k, waits);
                } else {
                    self.game.set_u8(
                        at::FLAG_IS_LINK_IMMOBILIZED,
                        self.game
                            .get_u8(at::FLAG_IS_LINK_IMMOBILIZED)
                            .wrapping_add(1),
                    );
                    self.game.set_sprite_ai_state(k, 1);
                }
            }
            1 if self.game.sprite(k).main_delay() == 0 => {
                const WAKES: [(u8, u8); 7] =
                    [(0, 8), (1, 12), (0, 8), (1, 12), (0, 8), (1, 96), (2, 16)];
                if !self.next_pose(k, &WAKES) {
                    self.show_message(offers);
                    self.game.set_sprite_ai_state(k, 2);
                }
            }
            2 => {
                self.gives(gift);
                self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 0);
                self.game.set_sprite_ai_state(k, 3);
            }
            3 => {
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
        [asks, yes, no, waits, remembers]: [u16; 5],
        tune: Tune,
        is_played: bool,
        does: &mut impl FnMut(&mut Self, usize, Player),
    ) {
        const GRAPHICS: [i8; 20] = [1, 1, 1, 1, 2, 1, 2, 1, 2, 1, 2, 3, 2, 3, 2, 3, 2, 3, 2, -1];
        const DELAY: [i8; 19] = [
            -1, -1, -1, 16, 2, 12, 6, 8, 10, 4, 14, 2, 10, 6, 6, 10, 2, 14, 2,
        ];
        if self.return_if_inactive(k) {
            return;
        }
        match self.game.sprite(k).ai_state() {
            0 => match tune {
                Tune::IsLost => {
                    self.asks(k, asks);
                }
                Tune::IsSought => {
                    self.show_solicited_message(k, waits);
                }
                Tune::IsFound => {
                    self.game.set_sprite_graphics(k, 1);
                    if self.show_solicited_message(k, remembers) & 0x100 != 0 {
                        self.game.set_sprite_ai_state(k, 3);
                    }
                }
                Tune::IsOver => self.game.set_sprite_graphics(k, 3),
            },
            1 => {
                let agreed = self.hears_yes();
                self.settles(k, agreed, [yes, no]);
            }
            2 => {
                does(self, k, Player::Gives);
                self.game.set_sprite_ai_state(k, 0);
            }
            3 => {
                if is_played {
                    self.game.set_sprite_ai_state(k, 4);
                    does(self, k, Player::Listens);
                    self.game.set_u8(
                        at::FLAG_IS_LINK_IMMOBILIZED,
                        self.game
                            .get_u8(at::FLAG_IS_LINK_IMMOBILIZED)
                            .wrapping_add(1),
                    );
                }
            }
            4 if self.game.sprite(k).main_delay() == 0 => {
                let a = self.game.sprite(k).scratch_a();
                if a >= 3 {
                    self.sfx2(k, 0x33);
                }
                self.game.set_sprite_scratch_a(k, a.wrapping_add(1));
                let graphic = GRAPHICS[usize::from(a)];
                if graphic >= 0 {
                    self.game.set_sprite_graphics(k, graphic as u8);
                    self.game
                        .set_sprite_main_delay(k, DELAY[usize::from(a)] as u8);
                } else {
                    self.game.set_u8(at::MUSIC_CONTROL, 0xf3);
                    self.game.set_sprite_ai_state(k, 5);
                    self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 0);
                }
            }
            5 => {
                self.game.set_sprite_graphics(k, 3);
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
        [says, asks, no, thanks, calls]: [u16; 5],
        does: &mut impl FnMut(&mut Self, usize, Secret),
    ) {
        self.behave_as_barrier(k);
        match self.game.sprite(k).ai_state() {
            0 => {
                self.show_solicited_message(k, says);
                let old_x = self.game.sprite(k).x_low();
                self.game.set_sprite_x_low(k, old_x.wrapping_sub(16));
                self.get_16bit_coords(k);
                self.game.set_sprite_velocity_x(k, 1);
                self.game.set_sprite_velocity_y(k, 1);
                if self.check_tile_collision(k) == 0 {
                    self.game.set_sprite_ai_state(k, 1);
                    if self.game.get_u8(at::FOLLOWER_INDICATOR) != 0 {
                        self.game.set_sprite_ai_state(k, 5);
                    }
                }
                self.game.set_sprite_x_low(k, old_x);
            }
            1 => {
                does(self, k, Secret::Follows);
                self.game.set_sprite_state(k, 0);
            }
            2 => {
                if self.check_if_link_is_busy() {
                    return;
                }
                let result = if self.game.get_u8(at::FOLLOWER_DROPPED) != 0 {
                    self.show_solicited_message(k, asks)
                } else {
                    self.show_message_on_contact(k, asks)
                };
                if result & 0x100 != 0 {
                    self.game.set_sprite_ai_state(k, 3);
                }
            }
            3 => {
                if self.hears_yes() {
                    if self.game.get_u8(at::FOLLOWER_DROPPED) != 0 {
                        self.show_message(calls);
                        self.game.set_sprite_ai_state(k, 2);
                    } else {
                        does(self, k, Secret::Pays);
                        self.game.set_sprite_ai_state(k, 4);
                        self.game.set_u8(at::FOLLOWER_INDICATOR, 0);
                    }
                } else {
                    self.show_message(no);
                    self.game.set_sprite_ai_state(k, 2);
                }
            }
            4 => {
                self.show_solicited_message(k, thanks);
            }
            5 => {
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
        if self.return_if_inactive(k) {
            return;
        }
        match self.game.sprite(k).ai_state() {
            0 => {
                for j in (0usize..16).rev() {
                    if j != k
                        && self.game.sprite(j).state() == 3
                        && self
                            .game
                            .get_u16(at::CUR_SPRITE_X)
                            .wrapping_sub(self.sprite_x(j))
                            .wrapping_add(32)
                            < 64
                        && self
                            .game
                            .get_u16(at::CUR_SPRITE_Y)
                            .wrapping_sub(self.sprite_y(j))
                            .wrapping_add(32)
                            < 64
                    {
                        self.game.set_sprite_ai_state(k, 1);
                        self.game.set_sprite_main_delay(k, 255);
                        return;
                    }
                }
            }
            1 => {
                let j = self.game.sprite(k).main_delay();
                if j == 0 {
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_sprite_main_delay(k, 255);
                    self.game.set_u16(at::BG1_X_OFFSET, 0);
                    self.game.set_u8(at::SOUND_EFFECT_AMBIENT, 5);
                    self.game.set_sprite_velocity_z(k, 48);
                    self.game.set_sprite_velocity_x(k, 0);
                    does(self, k, GreatFish::Plops);
                } else if j < 0xc0 {
                    if j == 0xbf {
                        self.game.set_u8(at::SOUND_EFFECT_AMBIENT, 7);
                    }
                    self.game
                        .set_u16(at::BG1_X_OFFSET, if j & 1 != 0 { u16::MAX } else { 1 });
                    self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 1);
                }
            }
            2 => {
                const G: [u8; 16] = [1, 2, 2, 2, 2, 3, 3, 3, 4, 4, 4, 5, 0, 0, 0, 0];
                let s = self.game.sprite(k).subtype2().wrapping_add(1);
                self.game.set_sprite_subtype2(k, s);
                self.move_xyz(k);
                let z = self.game.sprite(k).velocity_z().wrapping_sub(2);
                self.game.set_sprite_velocity_z(k, z);
                if z == (-48i8) as u8 {
                    does(self, k, GreatFish::Plops);
                }
                if (self.game.sprite(k).z() as i8) < 0 {
                    self.game.set_sprite_z(k, 0);
                    self.game.set_sprite_ai_state(k, 3);
                    self.game.set_sprite_main_delay(k, 255);
                }
                self.game.set_sprite_graphics(k, G[(s >> 2) as usize]);
            }
            3 => {
                const G: [u8; 20] = [0, 6, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 6, 6];
                let j = self.game.sprite(k).main_delay();
                if j == 0 {
                    self.game.set_sprite_state(k, 0);
                } else {
                    if j == 160 || j == 252 || j == 4 {
                        does(self, k, GreatFish::Splashes);
                    } else if j == 10 {
                        does(self, k, GreatFish::Plops);
                    } else if j == 96 {
                        self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 0);
                        self.says(says[usize::from(has_given)]);
                        return;
                    } else if j == 80 {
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
                    if j < 160 {
                        self.game.set_sprite_graphics(k, G[(j >> 3) as usize]);
                    }
                }
            }
            _ => {}
        }
    }
}
