//! What is thrown, and how it flies.

use crate::natives::Mind;
use crate::natives::words::{
    DIES, GLOWS, GONE, HAS_SHADOW, LIVES, OFTEN, TURNED, UPSIDE_DOWN, noise, voice,
};
use z3_engine::characters::sprite::SpriteHooks;
use z3_engine::characters::sprite_state::SpriteField;

impl<H: SpriteHooks> Mind<'_, '_, H> {
    /// Flies straight and bursts at a wall.
    pub fn cannonball(&mut self, slot: usize) {
        /// Turns that they take.
        const PAUSE: u8 = 16;
        /// Turns that each picture stays.
        const STAYS: u8 = 4;
        if self.return_if_inactive(slot) {
            return;
        }
        let phase = self.game.sprite(slot).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(slot, phase);
        self.game.set_sprite_graphics(slot, phase / STAYS % 2);
        self.move_xy(slot);
        let delay = self.game.sprite(slot).main_delay();
        if delay != 0 {
            if delay == 1 {
                self.game.set_sprite_state(slot, GONE);
            }
            return;
        }
        self.check_damage_to_and_from_link(slot);
        if self.game.sprite(slot).aux2_delay() == 0 && self.check_tile_collision(slot) != 0 {
            self.game.set_sprite_main_delay(slot, PAUSE);
        }
    }

    /// A ray that flies straight.
    pub fn beam(&mut self, slot: usize) {
        if self.return_if_inactive(slot) {
            return;
        }
        self.game
            .set_sprite_cel_flags(slot, self.game.sprite(slot).cel_flags() ^ GLOWS);
        self.game
            .set_sprite_subtype2(slot, self.game.sprite(slot).subtype2().wrapping_add(1));
        if self.game.sprite(slot).ai_state() == 0 {
            let _ = self.check_damage_to_link(slot);
        }
        self.move_xy(slot);
        if self.check_tile_collision(slot) != 0 {
            self.game.set_sprite_state(slot, GONE);
        }
    }

    /// A short ray that leaves a trail.
    pub fn laser(&mut self, k: usize, leaves_trail: &mut impl FnMut(&mut Self, usize)) {
        if self.return_if_inactive(k) {
            return;
        }
        leaves_trail(self, k);
        self.move_xy(k);
        self.check_damage_same_layer(k);
        if self.game.sprite(k).main_delay() == 0 && self.check_tile_collision(k) != 0 {
            self.game.set_sprite_state(k, GONE);
            self.sfx3(k, voice::BLAZES);
        }
    }

    /// A ray from a ruler's eye.
    pub fn eye_beam(&mut self, k: usize, leaves_trail: &mut impl FnMut(&mut Self, usize)) {
        /// Turns that they take.
        const PAUSE: u8 = 12;
        if self.return_if_inactive(k) {
            return;
        }
        let d = self.game.sprite(k).main_delay();
        if d != 0 {
            if d == 1 {
                self.game.set_sprite_state(k, GONE);
            }
            return;
        }
        self.check_damage_same_layer(k);
        self.set_sprite_x(
            k,
            self.sprite_x(k)
                .wrapping_add_signed(self.game.sprite(k).velocity_x() as i8 as i16),
        );
        self.set_sprite_y(
            k,
            self.sprite_y(k)
                .wrapping_add_signed(self.game.sprite(k).velocity_y() as i8 as i16),
        );
        if self.check_tile_collision(k) != 0 {
            self.game.set_sprite_main_delay(k, PAUSE);
        }
        leaves_trail(self, k);
    }

    /// Rolls towards its side of the room.
    pub fn rolling_boulder(&mut self, k: usize) {
        const Z: [u8; 2] = [32, 48];
        const Y: [u8; 2] = [8, 32];
        const X: [u8; 4] = [24, 16, (-24i8) as u8, (-16i8) as u8];
        if self.return_if_inactive(k) {
            return;
        }
        self.game.set_sprite_subtype2(
            k,
            self.game
                .sprite(k)
                .subtype2()
                .wrapping_sub(self.game.sprite(k).scratch_d()),
        );
        self.check_damage_to_and_from_link(k);
        self.move_xyz(k);
        self.game
            .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(2));
        if (self.game.sprite(k).z() as i8) < 0 {
            self.game.set_sprite_z(k, 0);
            let collision = usize::from(self.check_tile_collision(k) != 0);
            self.game.set_sprite_velocity_z(k, Z[collision]);
            self.game.set_sprite_velocity_y(k, Y[collision]);
            let j = collision + ((self.random() & 1) as usize) * 2;
            self.game.set_sprite_velocity_x(k, X[j]);
            self.game
                .set_sprite_scratch_d(k, ((j & 2) as u8).wrapping_sub(1));
            self.sfx2(k, noise::KNOCKS);
        }
    }

    /// Flies straight; the best shield stops it.
    pub fn fireball(
        &mut self,
        slot: usize,
        leaves_trail: &mut impl FnMut(&mut Self, usize),
        meets_shield: &mut impl FnMut(&mut Self, usize, u16, u16, u8, u8) -> bool,
    ) {
        /// The hero lifts something, and has no shield up.
        const LIFTS: u8 = 0x80;
        const OFFSETS: [u8; 4] = [3, 2, 0, 0];
        const X: [i8; 4] = [4, 4, -4, 16];
        const Y: [i8; 4] = [0, 16, 8, 8];
        const WIDTH: [u8; 4] = [8, 8, 4, 4];
        const HEIGHT: [u8; 4] = [4, 4, 8, 8];
        if self.return_if_inactive(slot) {
            return;
        }
        leaves_trail(self, slot);
        if self.check_damage_to_link(slot) {
            self.game.set_sprite_state(slot, GONE);
            return;
        }
        self.move_xy(slot);
        if self.game.scene().indoors != 0
            && self.game.sprite(slot).aux1_delay() == 0
            && self.is_turn_of(slot, OFTEN)
            && self.check_tile_collision(slot) != 0
        {
            self.game.set_sprite_state(slot, GONE);
            return;
        }
        if self.game.hero().looks_like_bunny | self.game.hero().untouchable != 0
            || self.game.hero().carries & LIFTS != 0
            || self.game.pack().shield < 2
            || self.game.hero().layer != self.game.sprite(slot).floor()
        {
            return;
        }
        let facing = usize::from(self.game.hero().facing >> 1);
        let hitbox = if self.game.hero().sword_step != 0 {
            usize::from(OFFSETS[facing])
        } else {
            facing
        };
        let x = self.game.hero().x.wrapping_add(X[hitbox] as i16 as u16);
        let y = self.game.hero().y.wrapping_add(Y[hitbox] as i16 as u16);
        if meets_shield(self, slot, x, y, WIDTH[hitbox], HEIGHT[hitbox]) {
            self.place_repulse_spark_2(slot);
            self.game.set_sprite_state(slot, GONE);
            self.sfx2(slot, noise::WARDS_OFF);
        }
    }

    /// Bursts into more of its kind.
    pub fn splitting_fireball(
        &mut self,
        slot: usize,
        splits_in_three: &mut impl FnMut(&mut Self, usize),
        splits_in_four: &mut impl FnMut(&mut Self, usize),
    ) {
        const RISES_FAST: u8 = 36;
        const SPREADS_FOR: u8 = 20;
        /// What it does, in this order.
        const HANGS: u8 = 0;
        const RISES_UP: u8 = 1;
        const GROWS: u8 = 2;
        const SPREADS: u8 = 3;
        const FLIES: u8 = 4;
        /// Turns that they take.
        const RISES_UP_FOR: u8 = 18;
        const GROWS_FOR: u8 = 31;
        /// Turns that each picture stays.
        const STAYS: u8 = 8;
        /// How far away it still notices someone.
        const NEAR_X: u16 = 8;
        const FROM_Y: u16 = 16;
        const WITHIN_Y: u16 = 16;
        const GRAPHICS: [u8; 4] = [2, 2, 1, 0];

        if self.return_if_inactive(slot) {
            return;
        }
        if self.is_turn_of(slot, OFTEN)
            && self
                .game
                .hero()
                .x
                .wrapping_sub(self.game.cast().x)
                .wrapping_add(NEAR_X)
                < NEAR_X * 2
            && self
                .game
                .hero()
                .y
                .wrapping_sub(self.game.cast().y)
                .wrapping_add(FROM_Y)
                < WITHIN_Y
        {
            self.attempt_damage_to_link_plus_recoil(slot);
        }
        match self.game.sprite(slot).ai_state() {
            HANGS => {
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.set_sprite_main_delay(slot, RISES_UP_FOR);
                    self.game.set_sprite_ai_state(slot, RISES_UP);
                    self.game.set_sprite_velocity_y(slot, RISES_FAST);
                }
            }
            RISES_UP => {
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.set_sprite_ai_state(slot, GROWS);
                    self.game.set_sprite_main_delay(slot, GROWS_FOR);
                }
                self.game.set_sprite_velocity_y(
                    slot,
                    self.game.sprite(slot).velocity_y().wrapping_sub(2),
                );
                self.move_y(slot);
            }
            GROWS => {
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    splits_in_three(self, slot);
                } else {
                    self.game
                        .set_sprite_graphics(slot, GRAPHICS[usize::from(delay / STAYS)]);
                }
            }
            SPREADS => {
                if self.game.sprite(slot).main_delay() == 0 {
                    splits_in_four(self, slot);
                } else if self.game.sprite(slot).head_direction() < SPREADS_FOR {
                    self.game.set_sprite_head_direction(
                        slot,
                        self.game.sprite(slot).head_direction().wrapping_add(1),
                    );
                    self.move_xy(slot);
                }
            }
            FLIES => self.move_xy(slot),
            _ => {}
        }
    }

    /// What was lifted or thrown, until it lands and crumbles.
    pub fn stone(
        &mut self,
        k: usize,
        crumbles: &mut impl FnMut(&mut Self, usize),
        is_shown: &mut impl FnMut(&mut Self, usize),
    ) {
        const SHATTERS_AT: u8 = 30;
        if self.game.sprite(k).state() == DIES {
            crumbles(self, k);
            if self.return_if_paused(k) {
                return;
            }
            if self.game.sprite(k).main_delay() == SHATTERS_AT {
                self.sfx2(k, noise::SHATTERS);
            }
        } else {
            is_shown(self, k);
            if self.return_if_inactive(k) {
                return;
            }
            self.check_damage_to_link(k);
            self.move_xy(k);
            if self.is_turn_of(k, OFTEN) && (self.check_tile_collision(k) != 0) {
                self.func3(k);
            }
        }
    }

    /// Flies out turning, and back to the one who threw it.
    pub fn trident(
        &mut self,
        k: usize,
        swishes: &mut impl FnMut(&mut Self, usize),
        is_caught: &mut impl FnMut(&mut Self, u16, u16) -> bool,
    ) {
        /// Where the hand of the one who threw it is.
        const LEFT_HAND: i16 = -16;
        const RIGHT_HAND: i16 = 24;
        /// The stage of one who has it again.
        const CATCHES: u8 = 3;
        /// Turns that they take.
        const PAUSE: u8 = 16;
        /// Turns that each picture stays.
        const STAYS: u8 = 4;
        const SPEED: u8 = 32;
        const LOOKS: u8 = 8;
        const ABOVE: u16 = 16;
        const GF: [u8; 8] = [8, 7, 6, 5, 4, 3, 2, 1];
        if self.return_if_inactive(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        swishes(self, k);
        self.move_xy(k);
        let s = self.game.sprite(k).subtype2().wrapping_sub(1);
        self.game.set_sprite_subtype2(k, s);
        self.game
            .set_sprite_scratch_g(k, GF[(s / STAYS % LOOKS) as usize]);
        if self.game.sprite(k).main_delay() != 0 {
            if self.game.sprite(k).main_delay() & 1 != 0 {
                return;
            }
            let (x, y) = self.aim(k, SPEED);
            self.approach_target_speed(k, x, y);
        } else {
            let x = self
                .sprite_x(0)
                .wrapping_add_signed(if self.game.sprite(0).scratch_d() != 0 {
                    LEFT_HAND
                } else {
                    RIGHT_HAND
                });
            let y = self.sprite_y(0).wrapping_sub(ABOVE);
            if is_caught(self, x, y) {
                self.game.set_sprite_state(k, GONE);
                self.game.set_sprite_ai_state(0, CATCHES);
                self.game.set_sprite_main_delay(0, PAUSE);
            }
            let (xv, yv) = self.aim_at(k, (x, y), SPEED);
            self.approach_target_speed(k, xv, yv);
        }
    }

    /// Tumbles down a slope.
    pub fn boulder(&mut self, k: usize) {
        /// It turns around in so many parts of the clock.
        const TUMBLES: u32 = 2;
        const TALL: u16 = 12;
        /// How far away it still notices someone.
        const FROM_X: u16 = 4;
        const WITHIN_X: u16 = 16;
        const ABOVE: u16 = 4;
        if self.return_if_inactive(k) {
            return;
        }
        self.game
            .set_sprite_cel_flags(k, self.game.scene().frame << TUMBLES & TURNED);
        self.move_xyz(k);
        if !self.is_turn_of(k, OFTEN) {
            return;
        }
        if self
            .game
            .cast()
            .x
            .wrapping_sub(self.game.hero().x)
            .wrapping_add(FROM_X)
            < WITHIN_X
            && self
                .game
                .cast()
                .y
                .wrapping_sub(self.game.hero().y)
                .wrapping_sub(ABOVE)
                < TALL
        {
            self.attempt_damage_to_link_plus_recoil(k);
        }
        if self.check_tile_collision(k) != 0 {
            self.game.set_sprite_state(k, GONE);
        }
    }

    /// Strikes down and runs along the floor.
    pub fn lightning(&mut self, k: usize, flashes: &mut impl FnMut(&mut Self, usize)) {
        const SCREEN: u8 = 0xd0;
        /// It goes on in one of so many ways.
        const PATHS: u8 = 8;
        const BELOW: u16 = 16;
        const XO: [i8; 64] = [
            -15, 0, 0, -15, 0, -15, -15, 0, -15, 0, 0, -15, 0, -15, -15, 0, 0, 15, 15, 0, 15, 0, 0,
            15, 0, 15, 15, 0, 15, 0, 0, 15, 0, 15, 15, 0, 15, 0, 0, 15, 0, 15, 15, 0, 15, 0, 0, 15,
            -15, 0, 0, -15, 0, -15, -15, 0, -15, 0, 0, -15, 0, -15, -15, 0,
        ];
        let j = self.game.sprite(k).scratch_a() as usize;
        if self.return_if_inactive(k) || self.game.sprite(k).main_delay() != 0 {
            return;
        }
        flashes(self, k);
        self.game.set_sprite_main_delay(k, 2);
        self.set_sprite_y(k, self.sprite_y(k).wrapping_add(BELOW));
        if self
            .game
            .sprite(k)
            .y_low()
            .wrapping_sub(self.game.camera().back_y.to_le_bytes()[0])
            >= SCREEN
        {
            self.game.set_sprite_state(k, GONE);
            return;
        }
        let rr = self.random() % PATHS;
        self.set_sprite_x(
            k,
            self.sprite_x(k)
                .wrapping_add_signed(XO[j * usize::from(PATHS) + rr as usize] as i16),
        );
        self.game.set_sprite_scratch_a(k, rr);
    }

    /// Turns as it flies.
    pub fn bone(&mut self, k: usize) {
        if self.return_if_inactive(k) {
            return;
        }
        self.check_damage_to_link(k);
        self.game
            .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
        self.move_xy(k);
        if self.game.sprite(k).main_delay() == 0 && self.check_tile_collision(k) != 0 {
            self.game.set_sprite_state(k, GONE);
            self.place_weapon_tink(k);
        }
    }

    /// Burns where it lands.
    pub fn flame(
        &mut self,
        k: usize,
        is_shown: &mut impl FnMut(&mut Self, usize),
        burns: &mut impl FnMut(&mut Self, usize),
    ) {
        /// Turns that they take.
        const PAUSE: u8 = 127;
        /// Turns that each picture stays.
        const STAYS: u8 = 4;
        const ALSO_STAYS: u8 = 8;
        const LOOKS: u8 = 4;
        const FLAGS: [u8; 4] = [0, 0x40, 0xc0, 0x80];
        const G: [u8; 32] = [
            5, 4, 3, 1, 2, 0, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1,
            2, 3, 0,
        ];
        let mut delay = self.game.sprite(k).main_delay();
        if delay == 0 {
            is_shown(self, k);
            if self.return_if_inactive(k) {
                return;
            }
            self.game.set_sprite_cel_flags(
                k,
                self.game.sprite(k).cel_flags() & !TURNED
                    | FLAGS[(self.game.scene().frame / STAYS % LOOKS) as usize],
            );
            if !self.check_damage_to_link(k) {
                self.move_xy(k);
                if self.check_tile_collision(k) == 0 {
                    return;
                }
            }
            self.game.set_sprite_main_delay(k, PAUSE);
            self.game
                .set_sprite_cel_flags(k, self.game.sprite(k).cel_flags() & !TURNED);
            self.sfx2(k, noise::BURNS)
        } else {
            if self.check_damage_from_link(k) & 1 != 0 {
                delay = delay.wrapping_sub(1);
                self.game.set_sprite_main_delay(k, delay);
                if delay == 0 {
                    self.game.set_sprite_state(k, GONE)
                }
            }
            if self.game.sprite(k).main_delay() == 1 {
                self.game.set_sprite_state(k, GONE)
            }
            self.game.set_sprite_graphics(
                k,
                G[(self.game.sprite(k).main_delay() / ALSO_STAYS) as usize],
            );
            burns(self, k);
            self.check_damage_to_link(k);
        }
    }

    /// A ring of fire around its ruler.
    pub fn ring(
        &mut self,
        k: usize,
        puts_across: &mut impl FnMut(&mut Self, usize, u16),
        puts_down: &mut impl FnMut(&mut Self, usize, u16),
    ) {
        const GLOWS_FOR: u8 = 16;
        if self.return_if_inactive(k) {
            return;
        }
        self.check_damage_to_link(k);
        if self.game.scene().frame & 1 == 0 {
            self.game
                .set_sprite_cel_flags(k, self.game.sprite(k).cel_flags() ^ UPSIDE_DOWN);
        }
        self.move_xy(k);
        if self.game.sprite(k).main_delay() == 0 && self.check_tile_collision(k) != 0 {
            self.game.set_sprite_state(k, GONE);
        }
        if !self.is_turn_of(k, OFTEN) {
            return;
        }
        for j in (0..15).rev() {
            if self.game.garnish_kind(j) == 0 {
                self.game.set_garnish_kind(j, 2);
                self.game.set_garnish_active_marker(2);
                puts_across(self, j, self.sprite_x(k));
                puts_down(self, j, self.sprite_y(k));
                self.game.set_garnish_countdown(j, GLOWS_FOR);
                self.game.set_garnish_source_sprite(j, k as u8);
                self.game.set_garnish_floor(j, self.game.sprite(k).floor());
                break;
            }
        }
    }

    /// Falls, and splits on the floor.
    pub fn icicle(
        &mut self,
        k: usize,
        sends_ice: &mut impl FnMut(&mut Self, usize),
        is_shown: &mut impl FnMut(&mut Self, usize),
        splits: &mut impl FnMut(&mut Self, usize),
    ) {
        /// Where its rulers are. It is gone once all of them are.
        const RULERS: [usize; 3] = [2, 3, 4];
        const IN_FRONT: u8 = 0x30;
        const SHARDS_STAY: u8 = 8;
        /// Turns that they take.
        const PAUSE: u8 = 15;
        const LOOK: u8 = 3;
        const COLOR: u8 = 4;
        /// How fast it falls or rises at most.
        const FASTEST: i8 = -64;
        const HEAVY: i8 = 3;
        if self.game.sprite(k).scratch_c() == 0 {
            if self.return_if_inactive(k) {
                return;
            }
            if RULERS
                .iter()
                .all(|&ruler| self.game.sprite(ruler).state() < LIVES)
            {
                self.game.set_sprite_state(k, GONE);
            }
            sends_ice(self, k);
            return;
        }
        self.game.set_sprite_ignore_projectile(k, 1);
        self.game.set_sprite_object_priority(k, IN_FRONT);
        is_shown(self, k);
        if self.game.sprite(k).ai_state() == 0 {
            self.game
                .set_sprite_flags3(k, self.game.sprite(k).flags3() ^ HAS_SHADOW);
        }
        if self.return_if_inactive(k) {
            return;
        }
        let delay = self.game.sprite(k).main_delay();
        if delay != 0 {
            if delay == 1 {
                self.game.set_sprite_state(k, GONE);
            }
            self.game.set_sprite_graphics(k, (delay / SHARDS_STAY) + 2);
            return;
        }
        self.move_xy(k);
        let ai = self.game.sprite(k).ai_state();
        let continue_fall = if ai == 0 {
            true
        } else {
            self.check_damage_to_link(k);
            self.check_tile_collision(k) == 0
        };
        if continue_fall {
            let old = self.game.sprite(k).z();
            self.move_z(k);
            let zv = self.game.sprite(k).signed_field(SpriteField::VelocityZ);
            if zv >= FASTEST {
                self.game.set_sprite_signed_field(
                    k,
                    SpriteField::VelocityZ,
                    zv.wrapping_sub(HEAVY),
                );
            }
            let z = self.game.sprite(k).z();
            if !(((old ^ z) as i8) < 0 && (z as i8) < 0) {
                return;
            }
            self.game.set_sprite_z(k, 0);
            if ai == 0 {
                self.game.set_sprite_state(k, GONE);
                splits(self, k);
                return;
            }
        }
        self.game.set_sprite_main_delay(k, PAUSE);
        self.game.set_sprite_cel_flags(k, COLOR);
        if self.game.sounds().effect_a == 0 {
            self.sfx2(k, noise::CRACKS);
            self.game.set_sprite_graphics(k, LOOK);
        }
    }

    /// Flies, and breaks on what it hits.
    pub fn thrown(&mut self, k: usize) {
        if self.game.sprite(k).state() == LIVES {
            if self.return_if_inactive(k) {
                return;
            }
            self.throwable_scenery_interact(k);
        }
    }
}
