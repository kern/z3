//! Soldiers, who walk their rounds and chase the hero.

use crate::natives::Mind;
use crate::natives::words::{ACROSS, ANY_WAY, BACK, FALLS, OFTEN, SELDOM, SOMETIMES, WAYS, voice};
use z3_engine::characters::sprite::SpriteHooks;
use z3_engine::characters::sprite_state::SpriteField;

/// So many pictures show someone who hides again.
pub const HIDING: usize = 16;

/// What the kind of a guard says about its rounds, in the lowest three bits: from
/// this number on it follows the walls.
const ROUNDS: u8 = 8;
const FOLLOWS_WALL: u8 = 5;

impl<H: SpriteHooks> Mind<'_, '_, H> {
    /// Walks its rounds with a knife, and chases whom it sees.
    pub fn knife_guard(&mut self, slot: usize, walks: &mut impl FnMut(&mut Self, usize)) {
        /// Where the faster speeds begin.
        const FAST: usize = 4;
        /// What it does, in this order.
        const LOOKS: u8 = 0;
        /// Turns that they take.
        const PAUSE: u8 = 128;
        /// How far away it still notices someone.
        const NEAR_X: u8 = 0x10;
        const NEAR_Y: u8 = 0x10;
        const LEAST: u8 = 0x30;
        const LONGER: u8 = 64;
        const X_VELOCITY: [i8; 8] = [12, -12, 0, 0, 18, -18, 0, 0];
        const Y_VELOCITY: [i8; 8] = [0, 0, 12, -12, 0, 0, 18, -18];
        if self.return_if_inactive(slot) || self.return_if_recoiling(slot) {
            return;
        }
        self.check_damage_to_and_from_link(slot);
        self.move_xy(slot);
        let _ = self.check_tile_collision(slot);
        if self.game.sprite(slot).ai_state() != LOOKS {
            walks(self, slot);
            return;
        }
        if self.game.sprite(slot).main_delay() != 0 {
            return;
        }
        let random_delay = self.some_turns(LEAST, LONGER);
        self.game.set_sprite_main_delay(slot, random_delay);
        self.game
            .set_sprite_ai_state(slot, self.game.sprite(slot).ai_state().wrapping_add(1));
        let facing = self.game.sprite(slot).head_direction();
        self.game.set_sprite_scratch_d(slot, facing);
        let (link_direction, x_difference, y_difference) = self.direction_and_deltas(slot);
        let mut velocity = usize::from(facing);
        if facing == link_direction
            && (x_difference.wrapping_add(NEAR_X) < NEAR_X * 2
                || y_difference.wrapping_add(NEAR_Y) < NEAR_Y * 2)
        {
            velocity += FAST;
            self.game.set_sprite_main_delay(slot, PAUSE);
        }
        self.game
            .set_sprite_signed_field(slot, SpriteField::VelocityX, X_VELOCITY[velocity]);
        self.game
            .set_sprite_signed_field(slot, SpriteField::VelocityY, Y_VELOCITY[velocity]);
    }

    /// Stands high up and throws bombs.
    pub fn bomb_guard(&mut self, slot: usize, throws: &mut impl FnMut(&mut Self, usize)) {
        /// So many pictures for each way, after those of an archer.
        const EACH: u8 = 8;
        const THROWING: usize = 32;
        const STAYS: u8 = 16;
        /// What it does, in this order.
        const WAITS: u8 = 0;
        const THROWS: u8 = 1;
        /// Turns that they take.
        const THROWS_FOR: u8 = 112;
        const WAITS_FOR: u8 = 32;
        const THROWS_AT: u8 = 32;
        const UNTIL: u8 = 80;
        if self.return_if_inactive(slot) {
            return;
        }
        self.check_damage_to_and_from_link(slot);
        let direction = self.direction_to_face_link(slot);
        self.game.set_sprite_head_direction(slot, direction);
        self.game.set_sprite_scratch_d(slot, direction);
        if self.game.sprite(slot).ai_state() == WAITS {
            if self.game.sprite(slot).main_delay() == 0 {
                self.game.set_sprite_ai_state(slot, THROWS);
                self.game.set_sprite_main_delay(slot, THROWS_FOR);
            }
        } else {
            let delay = self.game.sprite(slot).main_delay();
            if delay == 0 {
                self.game.set_sprite_ai_state(slot, WAITS);
                self.game.set_sprite_main_delay(slot, WAITS_FOR);
                return;
            }
            self.game
                .set_sprite_subtype2(slot, u8::from(delay >= UNTIL));
            if delay == THROWS_AT {
                throws(self, slot);
            }
            const GRAPHICS: [u8; 64] = [
                25, 25, 24, 24, 23, 23, 23, 23, 19, 19, 18, 18, 17, 17, 17, 17, 16, 16, 15, 15, 14,
                14, 14, 14, 22, 22, 21, 21, 20, 20, 20, 20, 20, 20, 18, 18, 18, 16, 16, 16, 21, 21,
                8, 8, 8, 6, 6, 6, 22, 22, 4, 4, 4, 3, 3, 3, 23, 23, 15, 15, 15, 11, 11, 11,
            ];
            let index = usize::from(direction * EACH + delay / STAYS) + THROWING;
            self.game.set_sprite_graphics(slot, GRAPHICS[index]);
        }
    }

    /// Swings a ball on a chain.
    pub fn flail_guard(
        &mut self,
        slot: usize,
        walks: &mut impl FnMut(&mut Self, usize),
        swings: &mut impl FnMut(&mut Self, usize, bool),
    ) {
        /// What it does, in this order.
        const WALKS: u8 = 0;
        const STOPS: u8 = 1;
        const SWINGS: u8 = 2;
        const LETS_GO: u8 = 3;
        /// Turns that they take.
        const STOPS_FOR: u8 = 24;
        const SWINGS_FOR: u8 = 48;
        const LETS_GO_FOR: u8 = 31;
        /// Turns that each picture stays.
        const STAYS: u8 = 128;
        /// How far away it still notices someone.
        const FROM_Y: u8 = 0x40;
        const WITHIN_Y: u8 = 0x68;
        const NEAR_X: u8 = 0x30;
        const SPEED: u8 = 8;
        const LETS_GO_UNTIL: u8 = 0x10;
        const ANGLE_STEP: [u8; 4] = [0x0d, 0x60, 0x22, 0x10];
        const ATTACK_DIRECTION: [u8; 4] = [3, 1, 2, 0];
        let state = self.game.sprite(slot).ai_state();
        if self.return_if_inactive(slot) {
            return;
        }
        self.guard_parry_sword_attacks(slot);
        let angle = u16::from_le_bytes([
            self.game.sprite(slot).scratch_a(),
            self.game.sprite(slot).scratch_b(),
        ]);
        let angle = angle.wrapping_add(u16::from(ANGLE_STEP[usize::from(state)]));
        self.game.set_sprite_scratch_a(slot, angle as u8);
        self.game
            .set_sprite_scratch_b(slot, angle.to_le_bytes()[1] % 2);
        if self.return_if_recoiling(slot) {
            return;
        }
        let _ = self.check_tile_collision(slot);
        self.move_xy(slot);
        let _ = self.check_damage_to_link(slot);

        let frame_matches = self.is_turn_of(slot, SOMETIMES);
        let mut x_difference = 0;
        let mut y_difference = 0;
        if frame_matches {
            let (direction, x, y) = self.direction_and_deltas(slot);
            self.game.set_sprite_head_direction(slot, direction);
            x_difference = x;
            y_difference = y;
        }
        match state {
            WALKS => {
                if frame_matches {
                    let direction = self.game.sprite(slot).head_direction();
                    self.game.set_sprite_scratch_d(slot, direction);
                    if y_difference.wrapping_add(FROM_Y) < WITHIN_Y
                        && x_difference.wrapping_add(NEAR_X) < NEAR_X * 2
                    {
                        self.game.set_sprite_ai_state(slot, STOPS);
                        self.game.set_sprite_main_delay(slot, STOPS_FOR);
                        return;
                    }
                    self.apply_speed_towards_link(slot, SPEED);
                }
                walks(self, slot);
            }
            STOPS => {
                self.game.set_sprite_velocity_x(slot, 0);
                self.game.set_sprite_velocity_y(slot, 0);
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.set_sprite_main_delay(slot, SWINGS_FOR);
                    self.game.set_sprite_ai_state(slot, SWINGS);
                }
            }
            SWINGS => {
                let attack_index = usize::from(
                    (self.game.sprite(slot).scratch_a() / STAYS % 2)
                        + self.game.sprite(slot).scratch_b() * 2,
                );
                if self.game.sprite(slot).main_delay() == 0
                    && self.game.sprite(slot).head_direction() == ATTACK_DIRECTION[attack_index]
                {
                    self.game.set_sprite_ai_state(slot, LETS_GO);
                    self.game.set_sprite_aux2_delay(slot, LETS_GO_FOR);
                }
                swings(self, slot, frame_matches);
            }
            LETS_GO => {
                self.game.set_sprite_velocity_x(slot, 0);
                self.game.set_sprite_velocity_y(slot, 0);
                let delay = self.game.sprite(slot).aux2_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(slot, WALKS);
                } else if delay >= LETS_GO_UNTIL {
                    swings(self, slot, frame_matches);
                    return;
                }
                self.game
                    .set_sprite_subtype2(slot, self.game.sprite(slot).subtype2().wrapping_add(1));
                walks(self, slot);
            }
            _ => {}
        }
    }

    /// Walks its rounds, and calls out before it chases.
    pub fn sword_guard(
        &mut self,
        slot: usize,
        calls_out: &mut impl FnMut(&mut Self, usize),
        goes: &mut impl FnMut(&mut Self, usize),
    ) {
        /// So many pictures for each way.
        const ROW: usize = 8;
        const SPEED: u8 = 18;
        const LOOKS: u8 = 8;
        const GRAPHICS: [u8; 32] = [
            0x10, 0x11, 0x12, 0x13, 0x10, 0x11, 0x12, 0x13, 6, 7, 8, 9, 6, 7, 8, 9, 0, 1, 2, 3, 0,
            1, 4, 5, 0xa, 0xb, 0xc, 0xd, 0xa, 0xb, 0xe, 0xf,
        ];
        if self.return_if_inactive(slot) {
            return;
        }
        calls_out(self, slot);
        self.guard_parry_sword_attacks(slot);
        if self.return_if_recoiling(slot) {
            return;
        }
        if self.game.sprite(slot).wall_collision() == 0 {
            self.move_xy(slot);
        }
        let _ = self.check_tile_collision(slot);
        let _ = self.check_damage_to_link(slot);
        if self.is_turn_of(slot, SOMETIMES) {
            let direction = self.direction_to_face_link(slot);
            self.game.set_sprite_scratch_d(slot, direction);
            self.game.set_sprite_head_direction(slot, direction);
            self.apply_speed_towards_link(slot, SPEED);
            goes(self, slot);
        }
        let phase = self.game.sprite(slot).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(slot, phase);
        let index =
            usize::from(phase / 2 % LOOKS) + usize::from(self.game.sprite(slot).scratch_d()) * ROW;
        self.game.set_sprite_graphics(slot, GRAPHICS[index]);
    }

    /// Leaps up from a bush, shoots and hides again. `row` is the first of its
    /// pictures for shooting: 0, or 32 for the other weapon.
    pub fn bush_guard(
        &mut self,
        slot: usize,
        row: usize,
        scatters_leaves: &mut impl FnMut(&mut Self, usize),
        hides: &mut impl FnMut(&mut Self, usize, &[u8; HIDING]),
        shoots: &mut impl FnMut(&mut Self, usize),
    ) {
        /// So many pictures for each way, and the turns that each stays.
        const ROW: usize = 8;
        const SHOOTING_STAYS: u8 = 8;
        /// What it does, in this order.
        const WAITS: u8 = 0;
        const LOOKS_OUT: u8 = 1;
        const SHOOTS: u8 = 2;
        const HIDES: u8 = 3;
        /// Turns that they take.
        const LOOKS_OUT_FOR: u8 = 64;
        const SHOOTS_FOR: u8 = 48;
        const HIDES_FOR: u8 = 48;
        /// Turns that each picture stays.
        const STAYS: u8 = 4;
        const SCATTERS_LEAVES_AT: u8 = 0x20;
        const SHOOTS_AT: u8 = 16;
        const SHOOTS_UNTIL: u8 = 40;
        const GRAPHICS: [u8; 32] = [
            4, 4, 4, 4, 4, 4, 4, 4, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0,
            1, 0, 1,
        ];
        const RETREAT_GRAPHICS: [u8; 16] = [0, 1, 0, 1, 0, 1, 0, 1, 0, 2, 3, 4, 4, 4, 4, 4];
        const ATTACK_GRAPHICS: [u8; 64] = [
            25, 25, 24, 24, 23, 23, 23, 23, 19, 19, 18, 18, 17, 17, 17, 17, 16, 16, 15, 15, 14, 14,
            14, 14, 22, 22, 21, 21, 20, 20, 20, 20, 20, 20, 18, 18, 18, 16, 16, 16, 21, 21, 8, 8,
            8, 6, 6, 6, 22, 22, 4, 4, 4, 3, 3, 3, 23, 23, 15, 15, 15, 11, 11, 11,
        ];
        if self.return_if_inactive(slot) {
            return;
        }
        self.game.set_sprite_ignore_projectile(slot, 1);
        match self.game.sprite(slot).ai_state() {
            WAITS => {
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.set_sprite_ai_state(slot, LOOKS_OUT);
                    self.game.set_sprite_main_delay(slot, LOOKS_OUT_FOR);
                }
            }
            LOOKS_OUT => {
                self.check_damage_from_link(slot);
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(slot, SHOOTS);
                    self.game.set_sprite_main_delay(slot, SHOOTS_FOR);
                    let direction = self.direction_to_face_link(slot);
                    self.game.set_sprite_head_direction(slot, direction);
                    self.game.set_sprite_scratch_d(slot, direction);
                } else {
                    if delay == SCATTERS_LEAVES_AT {
                        scatters_leaves(self, slot);
                    }
                    self.game
                        .set_sprite_graphics(slot, GRAPHICS[usize::from(delay / STAYS)]);
                }
            }
            SHOOTS => {
                self.game.set_sprite_ignore_projectile(slot, 0);
                self.check_damage_to_and_from_link(slot);
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(slot, HIDES);
                    self.game.set_sprite_main_delay(slot, HIDES_FOR);
                    hides(self, slot, &RETREAT_GRAPHICS);
                    return;
                }
                self.game
                    .set_sprite_scratch_a(slot, if delay < SHOOTS_UNTIL { u8::MAX } else { 0 });
                if delay == SHOOTS_AT {
                    shoots(self, slot);
                }
                let table = usize::from(self.game.sprite(slot).scratch_d()) * ROW
                    + usize::from(delay / SHOOTING_STAYS)
                    + row;
                self.game.set_sprite_graphics(slot, ATTACK_GRAPHICS[table]);
            }
            HIDES => hides(self, slot, &RETREAT_GRAPHICS),
            _ => {}
        }
    }

    /// Walks up and down or along a wall, looks around, and chases the hero once it sees them.
    /// `looks` sends its look out at an angle of 64 steps; it chases in stage 3.
    pub fn guard(&mut self, slot: usize, looks: &mut impl FnMut(&mut Self, usize, u8)) {
        /// Turns until it goes after the hero: when it sees them, when it is hit, and when it is sure.
        const SEES_FOR: u8 = 0x20;
        const HURT_FOR: u8 = 0x80;
        /// From this recoil on it was hit.
        const IS_HIT: u8 = 4;
        const TURNS_HEAD: u8 = 8;
        /// What it does, in this order.
        const STANDS: u8 = 0;
        const WALKS: u8 = 1;
        const LOOKS: u8 = 2;
        const WAKES: u8 = 3;
        const CHASES: u8 = 4;
        /// Turns that they take.
        const LOOKS_FOR: u8 = 160;
        const STANDS_FOR: u8 = 0x20;
        const TURNS_FOR: u8 = 12;
        const TURNS_BACK_FOR: u8 = 12;
        /// Turns that each picture stays.
        const STAYS: u8 = 8;
        const LOOKS_UNTIL: u8 = 0x80;
        const HEADS: u8 = 8;
        const DELAYS: u8 = 4;
        const STANDS_LEAST: u8 = 0x28;
        const STANDS_LONGER: u8 = 64;
        const ANIMATION_CLOCK: [u8; 4] = [13, 13, 12, 12];
        const HEAD_DIRECTIONS: [u8; 32] = [
            0, 2, 2, 2, 0, 3, 3, 3, 1, 3, 3, 3, 1, 2, 2, 2, 2, 0, 0, 0, 2, 1, 1, 1, 3, 1, 1, 1, 3,
            0, 0, 0,
        ];
        const Y_VELOCITY: [i8; 4] = [0, 0, 8, -8];
        const X_VELOCITY: [i8; 4] = [8, -8, 0, 0];
        const PATROL_DELAY: [u8; 4] = [0x60, 0xc0, 0xff, 0x40];
        if self.game.sprite(slot).state() == FALLS {
            if self.game.scene().step == 0 {
                self.game
                    .set_sprite_subtype2(slot, self.game.sprite(slot).subtype2().wrapping_add(1));
                self.guard_steps(slot);
                self.game
                    .set_sprite_subtype2(slot, self.game.sprite(slot).subtype2().wrapping_add(1));
                self.guard_steps(slot);
            }
            return;
        }
        if self.return_if_inactive(slot) {
            return;
        }
        self.guard_parry_sword_attacks(slot);
        if (self.check_damage_to_link(slot) || self.game.cast().are_alert != 0)
            && self.game.sprite(slot).ai_state() < WAKES
        {
            self.game.set_sprite_ai_state(slot, WAKES);
            self.guard_wakes(slot, SEES_FOR);
        } else if self.game.sprite(slot).scratch_f() >= IS_HIT {
            self.game.set_sprite_ai_state(slot, CHASES);
            self.guard_wakes(slot, HURT_FOR);
        }
        if self.return_if_recoiling(slot) {
            return;
        }
        if self.game.sprite(slot).subtype() % ROUNDS < FOLLOWS_WALL {
            if self.game.sprite(slot).wall_collision() == 0 {
                self.move_xy(slot);
            }
            let _ = self.check_tile_collision(slot);
        } else {
            self.move_xy(slot);
        }
        if self.game.sprite(slot).ai_state() != CHASES {
            self.game.set_sprite_scratch_g(slot, 0);
        }
        match self.game.sprite(slot).ai_state() {
            STANDS => {
                self.game.set_sprite_velocity_x(slot, 0);
                self.game.set_sprite_velocity_y(slot, 0);
                if self.game.sprite(slot).main_delay() != 0 {
                    return;
                }
                self.game
                    .set_sprite_ai_state(slot, self.game.sprite(slot).ai_state().wrapping_add(1));
                let subtype = self.game.sprite(slot).subtype();
                if subtype != 0 && subtype % ROUNDS < FOLLOWS_WALL {
                    self.game.set_sprite_main_delay(
                        slot,
                        PATROL_DELAY[usize::from(subtype / STAYS % DELAYS)],
                    );
                    self.game
                        .set_sprite_scratch_d(slot, self.game.sprite(slot).scratch_d() ^ BACK);
                    self.game.set_sprite_subtype2(slot, 0);
                } else {
                    let random_delay = self.some_turns(STANDS_LEAST, STANDS_LONGER);
                    self.game.set_sprite_main_delay(slot, random_delay);
                    let old = self.game.sprite(slot).scratch_d();
                    let new_direction = self.random() % WAYS;
                    self.game.set_sprite_scratch_d(slot, new_direction);
                    if old == new_direction || (old ^ new_direction) & 2 != 0 {
                        return;
                    }
                }
                self.game.set_sprite_aux1_delay(slot, TURNS_FOR);
            }
            WALKS => {
                self.guard_looks(slot, looks);
                if self.game.sprite(slot).subtype() % ROUNDS >= FOLLOWS_WALL {
                    self.guard_follows_wall(slot);
                    return;
                }
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.set_sprite_velocity_x(slot, 0);
                    self.game.set_sprite_velocity_y(slot, 0);
                    self.game.set_sprite_ai_state(slot, LOOKS);
                    self.game.set_sprite_main_delay(slot, LOOKS_FOR);
                    return;
                }
                if self.game.sprite(slot).subtype2() & 1 == 0 {
                    self.game.set_sprite_main_delay(
                        slot,
                        self.game.sprite(slot).main_delay().wrapping_add(1),
                    );
                }
                if self.game.sprite(slot).wall_collision() & ANY_WAY != 0 {
                    self.game
                        .set_sprite_scratch_d(slot, self.game.sprite(slot).scratch_d() ^ BACK);
                    self.game.set_sprite_aux1_delay(slot, TURNS_BACK_FOR);
                }
                let direction = usize::from(self.game.sprite(slot).scratch_d());
                self.game.set_sprite_signed_field(
                    slot,
                    SpriteField::VelocityX,
                    X_VELOCITY[direction],
                );
                self.game.set_sprite_signed_field(
                    slot,
                    SpriteField::VelocityY,
                    Y_VELOCITY[direction],
                );
                self.game.set_sprite_head_direction(slot, direction as u8);
                self.guard_steps(slot);
            }
            LOOKS => {
                self.game.set_sprite_velocity_x(slot, 0);
                self.game.set_sprite_velocity_y(slot, 0);
                self.guard_looks(slot, looks);
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_main_delay(slot, STANDS_FOR);
                    self.game.set_sprite_ai_state(slot, STANDS);
                } else if delay < LOOKS_UNTIL {
                    let index = usize::from(
                        (self.game.sprite(slot).scratch_d() * TURNS_HEAD) | (delay / STAYS % HEADS),
                    );
                    self.game
                        .set_sprite_head_direction(slot, HEAD_DIRECTIONS[index]);
                }
            }
            WAKES => {
                self.game.set_sprite_velocity_x(slot, 0);
                self.game.set_sprite_velocity_y(slot, 0);
                let direction = self.direction_to_face_link(slot);
                self.game.set_sprite_head_direction(slot, direction);
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.set_sprite_ai_state(slot, CHASES);
                    self.guard_wakes(slot, u8::MAX);
                }
            }
            CHASES => {
                if self.game.sprite(slot).main_delay() != 0 {
                    self.guard_chases(slot);
                } else {
                    let direction = usize::from(self.game.sprite(slot).scratch_d());
                    self.game
                        .set_sprite_animation_clock(slot, ANIMATION_CLOCK[direction]);
                    self.game.set_sprite_velocity_x(slot, 0);
                    self.game.set_sprite_velocity_y(slot, 0);
                    self.game.set_sprite_ai_state(slot, LOOKS);
                    self.game.set_sprite_main_delay(slot, LOOKS_FOR);
                }
            }
            _ => {}
        }
    }

    /// Takes a step.
    pub fn guard_steps(&mut self, slot: usize) {
        /// So many pictures for each way.
        const ROW: usize = 4;
        /// Turns that each picture stays.
        const STAYS: u8 = 8;
        const LOOKS: u8 = 4;
        const GRAPHICS: [u8; 32] = [
            11, 12, 13, 12, 4, 5, 6, 5, 0, 1, 2, 3, 7, 8, 9, 10, 17, 18, 17, 18, 7, 8, 7, 8, 3, 4,
            3, 4, 13, 14, 13, 14,
        ];
        let phase = self.game.sprite(slot).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(slot, phase);
        let index = usize::from(self.game.sprite(slot).scratch_d()) * ROW
            + usize::from(phase / STAYS % LOOKS);
        self.game.set_sprite_graphics(slot, GRAPHICS[index]);
    }

    /// Runs after the hero, and around what is in the way.
    pub fn guard_chases(&mut self, slot: usize) {
        const SPEED: u8 = 16;
        if self.is_turn_of(slot, SELDOM) {
            if self.game.sprite(slot).scratch_g() == 0 {
                self.game.set_sprite_scratch_g(slot, 1);
                self.sfx3(slot, voice::ALARMS);
            }
            self.apply_speed_towards_link(slot, SPEED);
            let direction = self.direction_to_face_link(slot);
            self.game.set_sprite_scratch_d(slot, direction);
            self.game.set_sprite_head_direction(slot, direction);
        }
        self.guard_goes_around(slot);
        self.game
            .set_sprite_subtype2(slot, self.game.sprite(slot).subtype2().wrapping_add(1));
        self.guard_steps(slot);
    }

    /// Goes along a wall towards the hero.
    pub fn guard_goes_around(&mut self, slot: usize) {
        const VELOCITY: [i8; 6] = [14, -14, 0, 0, 14, -14];
        if self.game.sprite(slot).wall_collision() == 0 {
            return;
        }
        let index = if self.game.sprite(slot).wall_collision() & ACROSS != 0 {
            2 + usize::from(self.is_below_link(slot))
        } else {
            usize::from(self.is_right_of_link(slot))
        };
        self.game
            .set_sprite_signed_field(slot, SpriteField::VelocityX, VELOCITY[index]);
        self.game
            .set_sprite_signed_field(slot, SpriteField::VelocityY, VELOCITY[index + 2]);
    }

    /// Sends a look out now and then, to and fro.
    pub fn guard_looks(&mut self, slot: usize, looks: &mut impl FnMut(&mut Self, usize, u8)) {
        /// It looks over half of a circle of so many steps.
        const TO_AND_FRO: u8 = 32;
        const CIRCLE: u8 = 64;
        const STAGGER: [u8; 4] = [0x10, 0x30, 0, 0x20];
        if ((((slot as u8).wrapping_add(self.game.scene().frame)) % OFTEN)
            | self.game.sprite(slot).pause())
            != 0
        {
            return;
        }
        let animation = self.game.sprite(slot).animation_clock();
        self.game
            .set_sprite_animation_clock(slot, animation.wrapping_add(1));
        let direction = usize::from(self.game.sprite(slot).scratch_d());
        let angle = ((animation % TO_AND_FRO).wrapping_add(STAGGER[direction])) % CIRCLE;
        looks(self, slot, angle);
    }

    fn guard_wakes(&mut self, slot: usize, delay: u8) {
        /// What stays of the engine's flags, and what is new.
        const KEEPS: u8 = 0xf;
        const CHASES: u8 = 0x60;
        self.game.set_sprite_main_delay(slot, delay);
        self.game.set_sprite_subtype(slot, 0);
        self.game
            .set_sprite_flags(slot, (self.game.sprite(slot).flags() & KEEPS) | CHASES);
    }

    fn guard_follows_wall(&mut self, slot: usize) {
        /// Turns that they take.
        const ROUNDS_CORNER_FOR: u8 = 88;
        const ROUNDS_CORNER_AT: u8 = 44;
        const X_STEP: [i8; 8] = [1, 1, -1, -1, -1, -1, 1, 1];
        const Y_STEP: [i8; 8] = [-1, 1, 1, -1, -1, 1, 1, -1];
        const X_VELOCITY: [i8; 8] = [8, 0, -8, 0, -8, 0, 8, 0];
        const Y_VELOCITY: [i8; 8] = [0, 8, 0, -8, 0, 8, 0, -8];
        const DIRECTION: [u8; 8] = [0, 2, 1, 3, 1, 2, 0, 3];
        const MASK2: [u8; 8] = [1, 4, 2, 8, 2, 4, 1, 8];
        const MASK: [u8; 8] = [8, 1, 4, 2, 8, 2, 4, 1];
        const NEXT2: [u8; 8] = [1, 2, 3, 0, 5, 6, 7, 4];
        const NEXT: [u8; 8] = [3, 0, 1, 2, 7, 4, 5, 6];
        let mut index = usize::from(self.game.sprite(slot).scratch_b());
        self.game
            .set_sprite_signed_field(slot, SpriteField::VelocityX, X_STEP[index]);
        self.game
            .set_sprite_signed_field(slot, SpriteField::VelocityY, Y_STEP[index]);
        let _ = self.check_tile_collision(slot);
        let aux = self.game.sprite(slot).aux2_delay();
        if aux != 0 {
            if aux == ROUNDS_CORNER_AT {
                index = usize::from(NEXT[index]);
                self.game.set_sprite_scratch_b(slot, index as u8);
            }
        } else if self.game.sprite(slot).wall_collision() & MASK[index] == 0 {
            self.game.set_sprite_aux2_delay(slot, ROUNDS_CORNER_FOR);
        }
        if self.game.sprite(slot).wall_collision() & MASK2[index] != 0 {
            index = usize::from(NEXT2[index]);
            self.game.set_sprite_scratch_b(slot, index as u8);
        }
        self.game
            .set_sprite_signed_field(slot, SpriteField::VelocityX, X_VELOCITY[index]);
        self.game
            .set_sprite_signed_field(slot, SpriteField::VelocityY, Y_VELOCITY[index]);
        self.game.set_sprite_head_direction(slot, DIRECTION[index]);
        self.game.set_sprite_scratch_d(slot, DIRECTION[index]);
        self.guard_steps(slot);
    }
}
