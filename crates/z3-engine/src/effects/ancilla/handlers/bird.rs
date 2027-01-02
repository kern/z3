//! The travel bird.

use super::*;

/// Turns before the bird comes.
const WAITS: u8 = 0x78;
/// It has the hero with it, as a step.
const CARRIES: u8 = 2;

impl<R: AncillaRuntime> Ancilla<'_, '_, R> {
    // C-spelling entry points below intentionally retain the translation-unit
    // ownership in their names.  They delegate only to concrete local ports;
    // none of them crosses `AncillaRuntime` unless the C function itself does.
    pub fn add_bird_travel_something(&mut self, kind: u8, limit: u8) {
        let _ = self.add_bird_travel(kind, limit);
    }

    pub fn ancilla27_duck(&mut self, k: usize) {
        self.duck(k);
    }

    pub fn add_bird_common(&mut self, k: usize) {
        add_bird_common(self, k);
    }

    pub fn call_for_duck_indoors(&mut self) {
        frame_support::ancilla_sfx2_near(self.game, act::FLUTE);
        self.add_duck_take_off(effect::BIRD, effect::ANY);
    }

    pub fn add_duck_take_off(&mut self, kind: u8, limit: u8) -> Option<usize> {
        if (0..effect::SLOTS).any(|slot| self.kind(slot) == kind) {
            return None;
        }
        let k = self.add_ancilla(kind, limit)?;
        self.set_timer(k, WAITS);
        self.set_state_l(k, 0);
        self.set_z_velocity(k, 0);
        self.set_height(k, 0);
        self.set_step(k, 0);
        self.add_bird_common(k);
        Some(k)
    }

    pub fn add_bird_travel(&mut self, kind: u8, limit: u8) -> Option<usize> {
        /// How high it comes from, and how fast it falls. With more to see it comes from higher up.
        const FALLS: u8 = 40;
        const HEIGHT: i8 = -51;
        const FALLS_FAR: u8 = 58;
        const HEIGHT_FAR: i8 = -105;
        if (0..effect::SLOTS).any(|slot| self.kind(slot) == kind) {
            return None;
        }
        let k = self.add_ancilla(kind, limit)?;
        self.game.hero_mut().action = doing::STANDS;
        self.game.hero_mut().gait = gait::WALKS;
        self.game.hero_mut().tool_buttons &= !(button::SWORD | 1);
        self.game.hero_mut().sword_step = 0;
        self.game.hero_mut().swing_delay = 0;
        self.game.hero_mut().keeps_facing &= !1;
        self.set_state_l(k, 1);
        let features = self.game.settings().features;
        if features & FEATURE_EXTEND_SCREEN_64 != 0 {
            self.set_z_velocity(k, FALLS_FAR);
            self.set_height(k, HEIGHT_FAR.cast_unsigned());
        } else {
            self.set_z_velocity(k, FALLS);
            self.set_height(k, HEIGHT.cast_unsigned());
        }
        self.set_step(k, CARRIES);
        self.add_bird_common(k);
        Some(k)
    }

    pub fn duck(&mut self, k: usize) {
        const PICTURES: usize = 3;
        /// The picture before it sets the hero down, and how near it then is.
        const LANDS: usize = PICTURES;
        const LANDS_NEAR: u16 = 48;
        /// It comes from so far beside the screen, or from farther if more is seen, and goes on
        /// until it is so far on the other side.
        const BESIDE: u16 = 16;
        const FARTHER: u16 = 0x40;
        const GONE_AT: u16 = 0x130;
        const NOISE_EVERY: u8 = 40;
        const PICTURE_TURNS: u8 = 3;
        const SAFE: u8 = 144;
        const DOWN: u16 = 28;
        /// The shadow of the hero below it.
        const LEFT: u16 = 7;
        const SHADOW: usize = 1;
        const TRANSFER: [u8; PICTURES + 1] = [0, 0x20, 0x40, 0xe0];
        const X: [i8; 3] = [0, -9, -9];
        const Y: [i8; 3] = [0, 12, 20];
        const CHAR: [u8; 3] = [0x0e, 0, 2];
        const FLAGS: [u8; 3] = [0x22, 0x2e, 0x2e];
        let mut forced_frame = None;
        if self.game.scene().step == 0 {
            if self.timer(k) != 0 {
                let features = self.game.settings().features;
                self.set_xy(
                    k,
                    self.game.camera().back_x.wrapping_sub(
                        BESIDE
                            + if features & FEATURE_EXTEND_SCREEN_64 != 0 {
                                FARTHER
                            } else {
                                0
                            },
                    ),
                    self.game.hero().y.wrapping_sub(HALF_HERO),
                );
                return;
            }
            let timer = self.state_g(k).wrapping_sub(1);
            self.set_state_g(k, timer);
            if (timer as i8) < 0 {
                self.set_state_g(k, NOISE_EVERY);
                self.sfx3_pan(k, noise::WINGS_BEAT);
            }
            if self.state_l(k) != 0 {
                self.set_z_velocity(k, self.z_velocity(k).wrapping_sub(1));
                self.move_z(k);
            } else if self.step(k) != 0 {
                self.game.cast_mut().are_paused = self.game.cast().are_paused.wrapping_add(1);
                self.set_z_velocity(k, self.z_velocity(k).wrapping_sub(1));
                self.move_z(k);
            }
            self.move_x(k);
            if self.state_l(k) != 0 {
                let x = self.get_x(k);
                if self.step(k) != 0 {
                    self.game.cast_mut().are_paused = self.game.cast().are_paused.wrapping_add(1);
                }
                if (x as i16) >= 0 && x >= self.game.hero().x {
                    if self.step(k) != 0 {
                        self.set_step(k, 0);
                        self.game.hero_mut().hidden = 0;
                        self.game.companion_mut().waits = 0;
                        self.game.hero_mut().receive_pose = 0;
                        self.set_y_velocity(k, 0);
                        self.game.hero_mut().is_held = 0;
                        self.game.hero_mut().untouchable = 0;
                        self.game.hero_mut().bird_came_indoors = 0;
                        self.game.hero_mut().blinks_for = SAFE;
                        let follower = self.game.companion().kind;
                        let waits = self.game.quest().follower_waits_when_dropped(follower);
                        if !waits || self.game.companion().was_left == 0 {
                            self.runtime.follower_initialize(self.game);
                        }
                    }
                } else if self.game.hero().x.wrapping_sub(x) < LANDS_NEAR {
                    forced_frame = Some(LANDS);
                }
            } else if self.check_link_collision(k, 1).is_some()
                && self.game.scene().module != scene::DARKENS
            {
                let indoors = self.game.scene().indoors != 0;
                let blocked_outdoors = !indoors
                    && (matches!(
                        self.game.hero().action,
                        doing::CASTS_ETHER..=doing::CASTS_QUAKE
                    ) || self.game.hero().pit_state == 2
                        || (self.game.hero().receive_pose
                            | self.game.hero().is_on_hookshot
                            | self.game.hero().holds_sword_up
                            | self.game.hero().untouchable)
                            != 0
                        || self.game.hero().carries & OVERHEAD != 0);
                if !blocked_outdoors {
                    if !indoors {
                        for slot in (0..effect::COUNT).rev() {
                            if matches!(
                                self.kind(slot),
                                effect::SPIN_SPARKS
                                    | effect::HOOKSHOT
                                    | effect::CANE_WAKES
                                    | effect::CANE_SPARKS
                                    | effect::FALL_SPLASH
                            ) {
                                self.clear(slot);
                            }
                        }
                        let follower = self.game.companion().kind;
                        if self.game.quest().follower_leaves_in_flight(follower) {
                            self.game.companion_mut().kind = 0;
                            self.game.companion_mut().waits = 0;
                        }
                    }
                    self.game.hero_mut().carries = 0;
                    self.game.hero_mut().lift_state = 0;
                    self.game.camera_mut().shake_x = 0;
                    self.game.camera_mut().shake_y = 0;
                    self.runtime.link_reset_properties_a(self.game);
                    self.game.hero_mut().in_deep_water = 0;
                    self.game.hero_mut().pulls_character = 0;
                    self.game.hero_mut().hidden = HIDDEN;
                    self.game.hero_mut().action = doing::STANDS;
                    self.game.hero_mut().receive_pose = 1;
                    self.game.hero_mut().is_held = 1;
                    self.game.hero_mut().untouchable = 1;
                    self.game.companion_mut().waits = 1;
                    self.set_step(k, CARRIES);
                    self.game.cast_mut().are_paused = self.game.cast().are_paused.wrapping_add(1);
                    self.game.hero_mut().damage = 0;
                    if indoors {
                        self.game.hero_mut().bird_came_indoors = self.game.scene().indoors;
                    }
                }
            }
        }
        let frame = if let Some(frame) = forced_frame {
            frame
        } else {
            let timer = self.arr3(k).wrapping_sub(1);
            self.set_arr3(k, timer);
            if (timer as i8) < 0 {
                self.set_arr3(k, PICTURE_TURNS);
                let frame = self.state_k(k).wrapping_add(1);
                self.set_state_k(
                    k,
                    if usize::from(frame) == PICTURES {
                        0
                    } else {
                        frame
                    },
                );
            }
            usize::from(self.state_k(k))
        };
        at::put_low(TRANSFER[frame], &mut self.game.motion_mut().bird_picture);
        let (x, y) = self.prep_cel_coord(k);
        let z = if self.height(k) != 0 {
            i16::from(self.height(k)) - (u8::MAX as i16 + 1)
        } else {
            0
        };
        let original = self.current_cel_index();
        for i in 0..=usize::from(self.step(k)) {
            self.set_cel(
                original + i,
                x.wrapping_add(i16::from(X[i]) as u16),
                y.wrapping_add(z as u16)
                    .wrapping_add(i16::from(Y[i]) as u16),
                CHAR[i],
                FLAGS[i] | shown::bits::LAYER,
                LARGE,
            );
        }
        let shadow = original + usize::from(self.step(k)) + 1;
        self.draw_shadow(shadow, SHADOW, x, y.wrapping_add(DOWN), shown::bits::LAYER);
        if self.step(k) != 0 {
            self.draw_shadow(
                shadow + 2,
                SHADOW,
                x.wrapping_sub(LEFT),
                y.wrapping_add(DOWN),
                shown::bits::LAYER,
            );
        }
        if (x as i16) >= 0 && x >= GONE_AT {
            self.clear(k);
            if self.state_l(k) == 0 && self.step(k) != 0 {
                self.game.scene_mut().step = opens::BIRD_MAP;
                self.game.scene_mut().interrupted = self.game.scene().module;
                self.game.scene_mut().module = scene::MENU;
            }
        }
    }
}
