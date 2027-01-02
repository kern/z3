//! Traps, turrets, and what follows the walls.

use crate::natives::Mind;
use crate::natives::words::{
    ANY_WAY, BACK, COLORS, DIES, GLOWS, GONE, LIVES, OFTEN, REGULARLY, SELDOM, SHIELD_STOPS,
    SOMETIMES, TURNED, UNTOUCHABLE, WAYS, noise, voice,
};
use z3_engine::characters::sprite::SpriteHooks;
use z3_engine::characters::sprite::SpriteSpawnInfo;
use z3_engine::characters::sprite_state::SpriteField;

impl<H: SpriteHooks> Mind<'_, '_, H> {
    /// Rolls to and fro across the room.
    pub fn roller(&mut self, slot: usize) {
        /// Turns that they take.
        const PAUSE: u8 = 112;
        const XY_VELOCITY: [i8; 6] = [-16, 16, 0, 0, -16, 16];
        if self.return_if_inactive(slot) {
            return;
        }
        self.check_damage_to_and_from_link(slot);
        if self.game.sprite(slot).main_delay() == 0 {
            self.game.set_sprite_main_delay(slot, PAUSE);
            self.game
                .set_sprite_scratch_d(slot, self.game.sprite(slot).scratch_d() ^ BACK);
        }
        let direction = usize::from(self.game.sprite(slot).scratch_d());
        self.game
            .set_sprite_signed_field(slot, SpriteField::VelocityX, XY_VELOCITY[direction]);
        self.game
            .set_sprite_signed_field(slot, SpriteField::VelocityY, XY_VELOCITY[direction + 2]);
        self.move_xy(slot);
        self.game
            .set_sprite_subtype2(slot, self.game.sprite(slot).subtype2().wrapping_add(1));
    }

    /// Shoots across when the hero crosses its line.
    pub fn spike(&mut self, k: usize) {
        /// What it does, in this order.
        const WAITS: u8 = 0;
        const SHOOTS: u8 = 1;
        const COMES_BACK: u8 = 2;
        /// Turns that they take.
        const COMES_BACK_FOR: u8 = 96;
        /// How far away it still notices someone.
        const NEAR_X: u8 = 16;
        const NEAR_Y: u8 = 16;
        const BELOW: u8 = 8;
        const XV: [i8; 4] = [32, -32, 0, 0];
        const YV: [i8; 4] = [0, 0, 32, -32];
        const RX: [i8; 4] = [-16, 16, 0, 0];
        const RY: [i8; 4] = [0, 0, -16, 16];
        const DELAY: [u8; 4] = [0x40, 0x40, 0x38, 0x38];
        if self.return_if_inactive(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        match self.game.sprite(k).ai_state() {
            WAITS => {
                let d = self.direction_to_face_link(k) as usize;
                self.game.set_sprite_scratch_d(k, d as u8);
                let dx = self
                    .game
                    .hero()
                    .x_low()
                    .wrapping_sub(self.game.sprite(k).x_low());
                let dy = self
                    .game
                    .hero()
                    .y_low()
                    .wrapping_add(BELOW)
                    .wrapping_add(self.game.sprite(k).z())
                    .wrapping_sub(self.game.sprite(k).y_low());
                if dx.wrapping_add(NEAR_X) < NEAR_X * 2 || dy.wrapping_add(NEAR_Y) < NEAR_Y * 2 {
                    self.game.set_sprite_main_delay(k, DELAY[d]);
                    self.game.set_sprite_ai_state(k, SHOOTS);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, XV[d]);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, YV[d]);
                }
            }
            SHOOTS => {
                let collided = self.check_tile_collision(k) != 0;
                if collided || self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, COMES_BACK);
                    self.game.set_sprite_main_delay(k, COMES_BACK_FOR);
                }
                self.move_xy(k);
            }
            _ => {
                if self.game.sprite(k).main_delay() == 0 {
                    let d = self.game.sprite(k).scratch_d() as usize;
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, RX[d]);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, RY[d]);
                    self.move_xy(k);
                    if self.game.sprite(k).x_low() == self.game.sprite(k).scratch_a()
                        && self.game.sprite(k).y_low() == self.game.sprite(k).scratch_c()
                    {
                        self.game.set_sprite_ai_state(k, WAITS);
                    }
                }
            }
        }
    }

    /// Flies in circles until the room is clear, and then straight on as another
    /// kind, `freed`.
    pub fn circler(&mut self, k: usize, freed: u8) {
        const SWINGS: i8 = 16;
        const STEP: [i8; 2] = [1, -1];
        const TARGET: [u8; 2] = [18, (-18i8) as u8];
        if self.return_if_inactive(k) {
            return;
        }
        let a = (self.game.sprite(k).scratch_a() & 1) as usize;
        let xv = self
            .game
            .sprite(k)
            .signed_field(SpriteField::VelocityX)
            .wrapping_add(STEP[a]);
        self.game
            .set_sprite_signed_field(k, SpriteField::VelocityX, xv);
        if xv as u8 == TARGET[a] {
            self.game
                .set_sprite_scratch_a(k, self.game.sprite(k).scratch_a().wrapping_add(1));
        }
        let b = (self.game.sprite(k).scratch_b() & 1) as usize;
        let yv = self
            .game
            .sprite(k)
            .signed_field(SpriteField::VelocityY)
            .wrapping_add(STEP[b]);
        self.game
            .set_sprite_signed_field(k, SpriteField::VelocityY, yv);
        if yv as u8 == TARGET[b] {
            self.game
                .set_sprite_scratch_b(k, self.game.sprite(k).scratch_b().wrapping_add(1));
        }
        self.move_xy(k);
        if xv != 0 && yv != 0 && self.check_if_room_is_clear() {
            self.game.set_sprite_kind(k, freed);
            self.game.set_sprite_signed_field(
                k,
                SpriteField::VelocityX,
                if xv < 0 { -SWINGS } else { SWINGS },
            );
            self.game.set_sprite_signed_field(
                k,
                SpriteField::VelocityY,
                if yv < 0 { -SWINGS } else { SWINGS },
            );
        }
        self.check_damage_to_link(k);
    }

    /// Runs along the walls, on its left or its `right` side.
    pub fn spark(&mut self, slot: usize, right: bool) {
        /// The side that is blocked below.
        const DOWN_BIT: u8 = 4;
        /// What it does, in this order.
        const BEGINS: u8 = 0;
        const RUNS: u8 = 1;
        /// Turns that they take.
        const ROUNDS_CORNER_FOR: u8 = 10;
        /// Turns that each picture stays.
        const STAYS: u8 = 4;
        const LOOKS: u8 = 4;
        const ROUNDS_CORNER_AT: u8 = 6;
        const CEL_FLAGS: [u8; 4] = [0, 0x40, 0x80, 0xc0];
        const DIRECTIONS: [u8; 8] = [1, 3, 2, 0, 7, 5, 6, 4];
        const X_VELOCITY: [i8; 8] = [1, 1, -1, -1, -1, -1, 1, 1];
        const Y_VELOCITY: [i8; 8] = [-1, 1, 1, -1, -1, 1, 1, -1];
        const X_VELOCITY_2: [i8; 8] = [8, 0, -8, 0, -8, 0, 8, 0];
        const Y_VELOCITY_2: [i8; 8] = [0, 8, 0, -8, 0, 8, 0, -8];
        const MASK_2: [u8; 8] = [1, 4, 2, 8, 2, 4, 1, 8];
        const MASK: [u8; 8] = [8, 1, 4, 2, 8, 2, 4, 1];
        const NEXT_2: [u8; 8] = [1, 2, 3, 0, 5, 6, 7, 4];
        const NEXT: [u8; 8] = [3, 0, 1, 2, 7, 4, 5, 6];
        if self.return_if_inactive(slot) {
            return;
        }
        if self.game.scene().frame & 1 == 0 {
            self.game
                .set_sprite_cel_flags(slot, self.game.sprite(slot).cel_flags() ^ GLOWS);
        }
        if self.game.sprite(slot).ai_state() == BEGINS {
            self.game.set_sprite_ai_state(slot, RUNS);
            self.game.set_sprite_velocity_x(slot, 1);
            self.game.set_sprite_velocity_y(slot, 1);
            let mut collision = self.check_tile_collision(slot);
            self.game
                .set_sprite_signed_field(slot, SpriteField::VelocityX, -1);
            self.game
                .set_sprite_signed_field(slot, SpriteField::VelocityY, -1);
            collision |= self.check_tile_collision(slot);
            let direction = if collision < DOWN_BIT {
                usize::from(if collision & 1 != 0 { 0_u8 } else { 1 })
            } else {
                2 + usize::from(collision & DOWN_BIT == 0)
            };
            let kind_offset = usize::from(right) * usize::from(WAYS);
            self.game
                .set_sprite_scratch_d(slot, DIRECTIONS[kind_offset + direction]);
        }
        self.game.set_sprite_cel_flags(
            slot,
            (self.game.sprite(slot).cel_flags() & !TURNED)
                | CEL_FLAGS[usize::from(self.game.scene().frame / STAYS % LOOKS)],
        );
        self.move_xy(slot);
        let _ = self.check_damage_to_link(slot);
        let mut direction = usize::from(self.game.sprite(slot).scratch_d());
        self.game
            .set_sprite_signed_field(slot, SpriteField::VelocityX, X_VELOCITY[direction]);
        self.game
            .set_sprite_signed_field(slot, SpriteField::VelocityY, Y_VELOCITY[direction]);
        self.check_tile_collision(slot);
        direction = usize::from(self.game.sprite(slot).scratch_d());
        let aux2 = self.game.sprite(slot).aux2_delay();
        if aux2 != 0 {
            if aux2 == ROUNDS_CORNER_AT {
                direction = usize::from(NEXT[direction]);
            }
        } else if self.game.sprite(slot).wall_collision() & MASK[direction] == 0 {
            self.game.set_sprite_aux2_delay(slot, ROUNDS_CORNER_FOR);
        }
        if self.game.sprite(slot).wall_collision() & MASK_2[direction] != 0 {
            direction = usize::from(NEXT_2[direction]);
        }
        self.game.set_sprite_scratch_d(slot, direction as u8);
        self.game.set_sprite_signed_field(
            slot,
            SpriteField::VelocityX,
            X_VELOCITY_2[direction].wrapping_mul(2),
        );
        self.game.set_sprite_signed_field(
            slot,
            SpriteField::VelocityY,
            Y_VELOCITY_2[direction].wrapping_mul(2),
        );
    }

    /// Is pulled by the hero.
    pub fn lever(&mut self, k: usize) {
        /// What it does, in this order.
        const IS_IN: u8 = 0;
        const MOVES: u8 = 1;
        const IS_OUT: u8 = 2;
        const RESTS_TURNS: u8 = 48;
        /// After so many times something else happens.
        const TIMES: u8 = 10;
        const DELAY: [u8; 10] = [40, 6, 3, 3, 3, 5, 1, 1, 3, 12];
        const DIR: [u8; 10] = [0, 1, 2, 3, 4, 5, 5, 6, 7, 6];
        if self.return_if_inactive(k) {
            return;
        }
        match self.game.sprite(k).ai_state() {
            IS_IN => {
                if self.game.sprite(k).scratch_c() != 0 {
                    let b = self.game.sprite(k).scratch_b().wrapping_sub(1);
                    self.game.set_sprite_scratch_b(k, b);
                    if b == 0 {
                        self.game.set_sprite_ai_state(k, MOVES);
                    }
                    if self.game.scene().frame.is_multiple_of(OFTEN) {
                        self.sfx2(k, noise::GRINDS);
                    }
                } else {
                    self.game.set_sprite_scratch_b(k, RESTS_TURNS);
                }
            }
            MOVES if self.game.sprite(k).main_delay() == 0 => {
                let a = self.game.sprite(k).scratch_a().wrapping_add(1);
                self.game.set_sprite_scratch_a(k, a);
                if a == TIMES {
                    self.game.set_sprite_ai_state(k, IS_OUT);
                    self.game.room_mut().water_puzzle =
                        self.game.room().water_puzzle.wrapping_add(1);
                    self.sfx3(k, voice::CLICKS);
                } else {
                    self.game.set_sprite_main_delay(k, DELAY[usize::from(a)]);
                    self.game.set_sprite_scratch_d(k, DIR[usize::from(a)]);
                    self.sfx2(k, noise::GRINDS);
                }
            }
            _ => {}
        }
    }

    /// Fires at a hero who looks its way or stands before it.
    pub fn laser_eye(&mut self, k: usize, fires: &mut impl FnMut(&mut Self, usize)) {
        /// What it does, in this order.
        const LOOKS: u8 = 0;
        const FIRES: u8 = 1;
        /// Turns that they take.
        const FIRES_FOR: u8 = 32;
        const LOOKS_FOR: u8 = 12;
        /// How far away it still notices someone.
        const NEAR: u16 = 16;
        const DIRS: [u8; 4] = [2, 3, 0, 1];
        if self.return_if_inactive(k) {
            return;
        }
        match self.game.sprite(k).ai_state() {
            LOOKS => {
                let d = self.game.sprite(k).scratch_d();
                if self.game.sprite(k).head_direction() == 0
                    && d != DIRS[(self.game.hero().facing >> 1) as usize]
                {
                    self.game.set_sprite_graphics(k, 0)
                } else {
                    let delta = if d < 2 {
                        self.game.hero().y.wrapping_sub(self.game.cast().y)
                    } else {
                        self.game.hero().x.wrapping_sub(self.game.cast().x)
                    };
                    if delta.wrapping_add(NEAR) < NEAR * 2 {
                        self.game.set_sprite_main_delay(k, FIRES_FOR);
                        self.game.set_sprite_ai_state(k, FIRES)
                    } else {
                        self.game.set_sprite_graphics(k, 0)
                    }
                }
            }
            FIRES => {
                self.game.set_sprite_graphics(k, 1);
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, LOOKS);
                    fires(self, k);
                    self.game.set_sprite_aux4_delay(k, LOOKS_FOR)
                }
            }
            _ => {}
        }
    }

    /// Fires that turn around a middle, by so many of 512 steps at a time.
    pub fn firebar(&mut self, k: usize, steps: i16) {
        const CIRCLE: u16 = 0x200;
        if self.return_if_inactive(k) {
            return;
        }
        self.game
            .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
        let angle = u16::from_le_bytes([
            self.game.sprite(k).scratch_a(),
            self.game.sprite(k).scratch_b(),
        ])
        .wrapping_add_signed(steps)
            % CIRCLE;
        self.game.set_sprite_scratch_a(k, angle as u8);
        self.game.set_sprite_scratch_b(k, angle.to_le_bytes()[1]);
    }

    /// Moves along its wall and fires.
    pub fn cannon(
        &mut self,
        slot: usize,
        spawns: &mut impl FnMut(&mut Self, usize, usize) -> Option<(usize, SpriteSpawnInfo)>,
    ) {
        /// The highest place that a ball may take.
        const HIGHEST: usize = 13;
        /// Of its parts: one picture.
        const BALL: u8 = 1;
        const OTHERS: u8 = 0xf0;
        const BALL_FLAGS: u8 = 0x47;
        const BALL_BOUNCES: u8 = 0x44;
        /// Turns that they take.
        const PAUSE: u8 = 128;
        const NEXT_PAUSE: u8 = 32;
        const FIRES_FOR: u8 = 16;
        const X_VELOCITY: [i8; 4] = [0, 0, -16, 16];
        const Y_VELOCITY: [i8; 4] = [-16, 16, 0, 0];
        const SPAWN_X: [i8; 4] = [8, -8, 0, 0];
        const SPAWN_Y: [i8; 4] = [0, 0, 8, -8];
        const SPAWN_X_VELOCITY: [i8; 4] = [24, -24, 0, 0];
        const SPAWN_Y_VELOCITY: [i8; 4] = [0, 0, 24, -24];
        let direction = usize::from(self.game.sprite(slot).scratch_d());
        if self.return_if_inactive(slot) {
            return;
        }
        if self.game.sprite(slot).main_delay() == 0 {
            self.game.set_sprite_main_delay(slot, PAUSE);
            self.game
                .set_sprite_scratch_a(slot, self.game.sprite(slot).scratch_a() ^ 1);
        }
        let movement = usize::from(self.game.sprite(slot).scratch_a());
        self.game
            .set_sprite_signed_field(slot, SpriteField::VelocityX, X_VELOCITY[movement]);
        self.game
            .set_sprite_signed_field(slot, SpriteField::VelocityY, Y_VELOCITY[movement]);
        self.move_xy(slot);
        if (slot * usize::from(OFTEN) + usize::from(self.game.scene().frame))
            .is_multiple_of(SELDOM.into())
        {
            self.game.set_sprite_aux2_delay(slot, FIRES_FOR);
        }
        if self.game.sprite(slot).aux2_delay() != 1 || self.game.sprite(slot).pause() != 0 {
            return;
        }
        if let Some((spawned, info)) = spawns(self, slot, HIGHEST) {
            self.sfx3(slot, voice::FIRES);
            self.game.set_sprite_scratch_c(spawned, 1);
            self.game.set_sprite_graphics(spawned, 1);
            self.set_sprite_x(
                spawned,
                info.r0_x.wrapping_add(SPAWN_X[direction] as i16 as u16),
            );
            self.set_sprite_y(
                spawned,
                info.r2_y.wrapping_add(SPAWN_Y[direction] as i16 as u16),
            );
            self.game.set_sprite_signed_field(
                spawned,
                SpriteField::VelocityX,
                SPAWN_X_VELOCITY[direction],
            );
            self.game.set_sprite_signed_field(
                spawned,
                SpriteField::VelocityY,
                SPAWN_Y_VELOCITY[direction],
            );
            self.game.set_sprite_flags2(
                spawned,
                (self.game.sprite(spawned).flags2() & OTHERS) | BALL,
            );
            self.game
                .set_sprite_flags3(spawned, self.game.sprite(spawned).flags3() | BALL_FLAGS);
            self.game.set_sprite_deflection_bits(
                spawned,
                self.game.sprite(spawned).deflection_bits() | BALL_BOUNCES,
            );
            self.game.set_sprite_main_delay(spawned, NEXT_PAUSE);
        }
    }

    /// Draws in whoever comes near.
    pub fn sand_pit(&mut self, slot: usize) {
        /// So many pictures show it open.
        const OPEN: u8 = 3;
        const START: u8 = 16;
        /// The hero is drawn in by a dot each time that so much has come together.
        const DOT: u16 = 256;
        /// What it does, in this order.
        const IS_SHUT: u8 = 0;
        const OPENS: u8 = 1;
        const PULLS: u8 = 2;
        const SHUTS: u8 = 3;
        /// Turns that they take.
        const OPENS_FOR: u8 = 63;
        const SHUTS_FOR: u8 = 63;
        const IS_SHUT_FOR: u8 = 32;
        /// Turns that each picture stays.
        const STAYS: u8 = 16;
        const LOOK: u8 = 6;
        const SPEED: u8 = 16;
        const MORE_PARTS: u8 = 4;
        const OPENING_GRAPHICS: [u8; 4] = [5, 4, 3, 3];
        const CLOSING_GRAPHICS: [u8; 4] = [3, 3, 4, 5];
        if self.return_if_inactive(slot) {
            return;
        }
        let paired = usize::from(self.game.sprite(slot).head_direction());
        if self.game.sprite(paired).state() == DIES {
            self.game
                .set_sprite_state(slot, self.game.sprite(paired).state());
            self.game
                .set_sprite_main_delay(slot, self.game.sprite(paired).main_delay());
            self.game.set_sprite_flags2(
                slot,
                self.game.sprite(slot).flags2().wrapping_add(MORE_PARTS),
            );
            return;
        }
        if self.game.sprite(slot).graphics() < OPEN && self.check_damage_same_layer(slot) {
            self.link_cancel_dash();
            if self.game.buttons().pressed_more & START == 0 {
                self.game.hero_mut().cannot_move = 1;
            }
            self.apply_speed_towards_link(slot, SPEED);
            let y_velocity = self.game.sprite(slot).velocity_y();
            let y_magnitude = if (y_velocity as i8) < 0 {
                0_u8.wrapping_sub(y_velocity)
            } else {
                y_velocity
            };
            let y_total = u16::from(y_magnitude) + u16::from(self.game.sprite(slot).scratch_a());
            self.game.set_sprite_scratch_a(slot, y_total as u8);
            if y_total >= DOT {
                self.game.hero_mut().dragged_y = if (y_velocity as i8) < 0 { 1 } else { u16::MAX };
            }
            let x_velocity = self.game.sprite(slot).velocity_x();
            let x_magnitude = if (x_velocity as i8) < 0 {
                0_u8.wrapping_sub(x_velocity)
            } else {
                x_velocity
            };
            let x_total = u16::from(x_magnitude) + u16::from(self.game.sprite(slot).scratch_b());
            self.game.set_sprite_scratch_b(slot, x_total as u8);
            if x_total >= DOT {
                self.game.hero_mut().dragged_x = if (x_velocity as i8) < 0 { 1 } else { u16::MAX };
            }
        }
        match self.game.sprite(slot).ai_state() {
            IS_SHUT => {
                self.game.set_sprite_graphics(slot, LOOK);
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.set_sprite_ai_state(slot, OPENS);
                    self.game.set_sprite_main_delay(slot, OPENS_FOR);
                }
            }
            OPENS => {
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(slot, PULLS);
                    self.game.set_sprite_main_delay(slot, u8::MAX);
                } else {
                    self.game
                        .set_sprite_graphics(slot, OPENING_GRAPHICS[usize::from(delay / STAYS)]);
                }
            }
            PULLS => {
                if self.game.scene().frame.is_multiple_of(SOMETIMES) {
                    let graphics = self.game.sprite(slot).graphics().wrapping_add(1);
                    self.game
                        .set_sprite_graphics(slot, if graphics >= OPEN { 0 } else { graphics });
                }
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.set_sprite_main_delay(slot, SHUTS_FOR);
                    self.game.set_sprite_ai_state(slot, SHUTS);
                }
            }
            SHUTS => {
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(slot, IS_SHUT);
                    self.game.set_sprite_main_delay(slot, IS_SHUT_FOR);
                } else {
                    self.game
                        .set_sprite_graphics(slot, CLOSING_GRAPHICS[usize::from(delay / STAYS)]);
                }
            }
            _ => {}
        }
    }

    /// Turns its eye around and fires at whom it sees.
    pub fn watcher(
        &mut self,
        slot: usize,
        looks_out: &mut impl FnMut(&mut Self, usize, u8),
        fires: &mut impl FnMut(&mut Self, usize),
    ) {
        const CIRCLE: u8 = 64;
        /// What it does, in this order.
        const LOOKS: u8 = 0;
        const FIRES: u8 = 3;
        const RESTS: u8 = 4;
        /// Turns that they take.
        const RESTS_FOR: u8 = 80;
        const FIRES_AT: u8 = 15;
        if self.return_if_inactive(slot) {
            return;
        }
        self.check_tile_collision(slot);
        let _ = self.check_damage_to_link(slot);
        match self.game.sprite(slot).ai_state() {
            LOOKS => {
                if self.is_turn_of(slot, OFTEN) {
                    looks_out(self, slot, self.game.sprite(slot).scratch_d());
                    self.game.set_sprite_scratch_d(
                        slot,
                        self.game.sprite(slot).scratch_d().wrapping_add(1),
                    );
                }
                self.game
                    .set_sprite_scratch_d(slot, self.game.sprite(slot).scratch_d() % CIRCLE);
            }
            FIRES => {
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(slot, RESTS);
                    self.game.set_sprite_main_delay(slot, RESTS_FOR);
                    self.prep_load_palette(slot);
                } else {
                    if delay == FIRES_AT {
                        fires(self, slot);
                    }
                    self.game.set_sprite_cel_flags(
                        slot,
                        self.game.sprite(slot).cel_flags() ^ (delay >> 1 & COLORS),
                    );
                }
            }
            _ => {
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.set_sprite_ai_state(slot, LOOKS);
                }
            }
        }
    }

    /// Bursts when someone steps on it.
    pub fn mine(
        &mut self,
        k: usize,
        is_hammered: &mut impl FnMut(&mut Self, usize) -> bool,
        becomes_bomb: &mut impl FnMut(&mut Self, usize) -> Option<usize>,
        hears_from: &mut impl FnMut(&mut Self, usize) -> u8,
    ) {
        /// Turns that they take.
        const PAUSE: u8 = 8;
        const BURSTS_FOR: u8 = 31;
        const COLOR: u8 = 4;
        const REACH: u8 = 9;
        const PARTS: u8 = 3;
        const LOOKS: u8 = 4;
        const FLAGS: [u8; 4] = [4, 2, 8, 2];
        if self.return_if_inactive(k) {
            return;
        }
        if !is_hammered(self, k) {
            let delay = self.game.sprite(k).main_delay();
            if delay == 0 {
                self.game.set_sprite_cel_flags(k, COLOR);
                if self.check_damage_to_link(k) {
                    self.game.set_sprite_main_delay(k, PAUSE);
                }
                return;
            }
            if delay != 1 {
                self.game
                    .set_sprite_cel_flags(k, FLAGS[usize::from(delay / 2 % LOOKS)]);
                return;
            }
        }
        self.game.set_sprite_state(k, GONE);
        if let Some(j) = becomes_bomb(self, k) {
            self.game.set_sprite_state(j, DIES);
            self.game.set_sprite_scratch_c(j, 2);
            self.game.set_sprite_cel_flags(j, 2);
            self.game.set_sprite_flags4(j, REACH);
            self.game.set_sprite_aux1_delay(j, BURSTS_FOR);
            self.game.set_sprite_flags2(j, PARTS);
            let pan = hears_from(self, k);
            self.game.sounds_mut().effect_a = pan | noise::BURSTS;
        }
    }

    /// Is hit to change the pegs.
    pub fn switch(
        &mut self,
        k: usize,
        stops_dash: &mut impl FnMut(&mut Self),
        sparkles: &mut impl FnMut(&mut Self, usize, u8, u8),
    ) {
        /// It sparkles somewhere in such a square.
        const WIDE: u8 = 8;
        /// The step of the engine that moves the pegs.
        const MOVES_PEGS: u8 = 22;
        /// Turns that they take.
        const PAUSE: u8 = 31;
        const ROOM_MUT_AT: u8 = 11;
        /// From this step of the sword on, the hero strikes no more.
        const STRIKES: u8 = 9;
        if self.return_if_inactive(k) {
            return;
        }
        if self.check_damage_same_layer(k) {
            self.nullify_hookshot_drag();
            self.game.hero_mut().gait = 0;
            stops_dash(self);
        }
        if self.game.sprite(k).main_delay() == 0 {
            let a = self.game.scene().frame % WIDE;
            let b = self.random() % WIDE;
            sparkles(self, k, a, b);
            self.game.set_sprite_main_delay(k, PAUSE);
        }
        let f = self.game.sprite(k).scratch_f();
        if f == 0 {
            if (self.game.hero().sword_step.wrapping_sub(STRIKES) as i8) < 0 {
                self.check_damage_from_link(k);
            }
        } else {
            self.game.set_sprite_scratch_f(k, f.wrapping_sub(1));
            if f == ROOM_MUT_AT {
                self.game.room_mut().barriers ^= 1;
                self.game.scene_mut().step = MOVES_PEGS;
                self.sfx3(k, voice::CLICKS);
            }
        }
    }

    /// Can be pushed onto a switch.
    pub fn push_statue(
        &mut self,
        k: usize,
        blocks_others: &mut impl FnMut(&mut Self, usize),
        is_on_switch: &mut impl FnMut(&mut Self, usize) -> bool,
        stops_dash: &mut impl FnMut(&mut Self),
    ) {
        /// Turns that they take.
        const PAUSE: u8 = 7;
        const PUSHED_FOR: u8 = 13;
        const GRINDS_FOR: u8 = 8;
        /// How far away it still notices someone.
        const FROM_X: u16 = 16;
        const WITHIN_X: u16 = 35;
        const FROM_Y: u16 = 12;
        const WITHIN_Y: u16 = 36;
        const DIR: [u8; 4] = [4, 6, 0, 2];
        const JOY: [u8; 4] = [1, 2, 4, 8];
        const XV: [i8; 4] = [-16, 16, 0, 0];
        const YV: [i8; 4] = [0, 0, -16, 16];
        if self.return_if_inactive(k) {
            return;
        }
        blocks_others(self, k);
        let on_switch = is_on_switch(self, k);
        self.game.room_mut().water_puzzle = u8::from(on_switch);
        self.move_xy(k);
        self.get_16bit_coords(k);
        self.check_tile_collision2(k);
        self.game.set_sprite_velocity_x(k, 0);
        self.game.set_sprite_velocity_y(k, 0);
        let mut j;
        if self.check_damage_same_layer(k) {
            self.game.set_sprite_main_delay(k, PAUSE);
            stops_dash(self);
            if self.game.sprite(k).aux1_delay() != 0 {
                self.nullify_hookshot_drag();
                return;
            }
            j = usize::from(self.direction_to_face_link(k));
            self.game.set_sprite_velocity_x(k, XV[j] as u8);
            self.game.set_sprite_velocity_y(k, YV[j] as u8);
        } else {
            let x = self.sprite_x(k);
            let y = self.sprite_y(k);
            if self.game.sprite(k).main_delay() == 0 {
                self.game.set_sprite_aux1_delay(k, PUSHED_FOR);
            }
            let near = x.wrapping_sub(self.game.hero().x).wrapping_add(FROM_X) < WITHIN_X
                && y.wrapping_sub(self.game.hero().y).wrapping_add(FROM_Y) < WITHIN_Y;
            // The C expression short-circuits before direction_to_face_link,
            // which also writes tmp_counter in memory.
            j = if near {
                usize::from(self.direction_to_face_link(k))
            } else {
                0
            };
            if near && self.game.hero().facing == DIR[j] && self.game.hero().is_running == 0 {
                self.game.hero_mut().near_statue = 1;
                self.game.set_sprite_scratch_a(k, 1);
                if self.game.hero().grabs_wall & 2 == 0
                    || JOY[j] & self.game.buttons().held == 0
                    || self.game.hero().step_y | self.game.hero().step_x == 0
                {
                    return;
                }
                j ^= 1;
                self.game.set_sprite_velocity_x(k, XV[j] as u8);
                self.game.set_sprite_velocity_y(k, YV[j] as u8);
            } else {
                if self.game.sprite(k).scratch_a() != 0 {
                    self.game.set_sprite_scratch_a(k, 0);
                    self.game.hero_mut().gait = 0;
                    self.game.hero_mut().grabs_wall = 0;
                    self.game.hero_mut().near_statue = 0;
                    self.game.hero_mut().keeps_facing &= !1;
                }
                return;
            }
        }
        if self.game.hero().grabs_wall & 2 == 0 {
            self.nullify_hookshot_drag();
        }
        if self.game.sprite(k).wall_collision() & ANY_WAY == 0
            && self.game.sprite(k).aux4_delay() == 0
        {
            self.sfx2(k, noise::GRINDS);
            self.game.set_sprite_aux4_delay(k, GRINDS_FOR);
        }
    }

    /// A head of stone that spits. Outdoors it comes alive as another kind,
    /// `awake`, when it is thrown against something.
    pub fn gorgon(
        &mut self,
        k: usize,
        awake: u8,
        spits: &mut impl FnMut(&mut Self, usize) -> Option<usize>,
    ) {
        const STAYS_ALIVE: u8 = 0x80;
        const HURTS: u8 = 4;
        /// Once in so many turns.
        const EVERY: u8 = 128;
        const ASIDE: u8 = 8;
        const ABOVE: u8 = 8;
        if self.game.scene().indoors == 0 {
            self.game.set_sprite_velocity_x(k, u8::MAX);
            self.game.set_sprite_subtype(k, u8::MAX);
            if !(self.check_tile_collision(k) != 0) || self.return_if_inactive(k) {
                return;
            }
            self.game.set_sprite_kind(k, awake);
            self.load_properties(k);
            self.game
                .set_sprite_scratch_e(k, self.game.sprite(k).scratch_e().wrapping_add(1));
            self.game
                .set_sprite_x_low(k, self.game.sprite(k).x_low().wrapping_add(ASIDE));
            self.game
                .set_sprite_y_low(k, self.game.sprite(k).y_low().wrapping_sub(ABOVE));
            self.sfx3(k, voice::SPITS);
            self.game.set_sprite_deflection_bits(k, STAYS_ALIVE);
        } else {
            if self.return_if_inactive(k) {
                return;
            }
            let s = self.game.sprite(k).subtype2().wrapping_add(1);
            self.game.set_sprite_subtype2(k, s);
            if s.is_multiple_of(EVERY)
                && self.game.sprite(k).floor() == self.game.hero().layer
                && let Some(j) = spits(self, k)
            {
                self.game.set_sprite_deflection_bits(
                    j,
                    self.game.sprite(j).deflection_bits() | SHIELD_STOPS,
                );
                self.game.set_sprite_bump_damage(j, HURTS);
            }
        }
    }

    /// Spits towards the hero, from a face on each side.
    pub fn four_way_shooter(
        &mut self,
        k: usize,
        spits: &mut impl FnMut(&mut Self, usize) -> Option<usize>,
    ) {
        /// Turns that they take.
        const PAUSE: u8 = 32;
        const HURTS: u8 = 4;
        const SPITS_AT: u8 = 24;
        const XO: [i8; 4] = [12, -12, 0, 0];
        const YO: [i8; 4] = [0, 0, 12, -12];
        const V: [i8; 6] = [0, 0, 40, -40, 0, 0];
        if self.return_if_inactive(k) {
            return;
        }
        let delay = self.game.sprite(k).main_delay();
        if delay == SPITS_AT {
            if let Some(j) = spits(self, k) {
                self.game.set_sprite_deflection_bits(
                    j,
                    self.game.sprite(j).deflection_bits() | SHIELD_STOPS,
                );
                self.game.set_sprite_bump_damage(j, HURTS);
                let i = self.direction_to_face_link(j) as usize;
                self.game.set_sprite_velocity_x(j, V[i + 2] as u8);
                self.game.set_sprite_velocity_y(j, V[i] as u8);
                self.set_sprite_x(j, self.sprite_x(j).wrapping_add_signed(XO[i] as i16));
                self.set_sprite_y(j, self.sprite_y(j).wrapping_add_signed(YO[i] as i16));
            }
        } else if delay == 0
            && self.game.hero().sword_step != 0
            && self.game.sprite(k).floor() == self.game.hero().layer
        {
            self.game.set_sprite_main_delay(k, PAUSE);
        }
    }

    /// Rises to close a way.
    pub fn barrier(&mut self, k: usize) {
        const THROWS_BACK: i8 = 48;
        /// How far away it still notices someone.
        const FROM_Y: u16 = 8;
        const WITHIN_Y: u16 = 24;
        const NEAR_X: u16 = 32;
        const THROWN_FOR: u8 = 12;
        const SHOCKED_FOR: u8 = 64;
        if self.return_if_inactive(k) {
            return;
        }
        if (self.check_damage_from_link(k) != 0) && self.game.pack().sword < 2 {
            self.game.set_sprite_hit_timer(k, 0);
            self.attempt_damage_to_link_plus_recoil(k);
            if self.game.hero().blinks_for == 0 {
                self.game.hero_mut().electrocuted = SHOCKED_FOR;
            }
        }
        if self
            .game
            .hero()
            .y
            .wrapping_sub(self.game.cast().y)
            .wrapping_add(FROM_Y)
            < WITHIN_Y
            && self
                .game
                .hero()
                .x
                .wrapping_sub(self.game.cast().x)
                .wrapping_add(NEAR_X)
                < NEAR_X * 2
            && (self.game.hero().speed_y.cast_unsigned().wrapping_sub(1) as i8) < 0
        {
            self.game.hero_mut().electrocuted = SHOCKED_FOR;
            self.game.hero_mut().knocked_back_for = THROWN_FOR;
            self.game.hero_mut().recoil = 1;
            self.game.hero_mut().damage = 2;
            self.game.hero_mut().speed_x = 0;
            self.game.hero_mut().speed_y = THROWS_BACK;
        }
    }

    /// Throws back whoever touches it.
    pub fn bumper(&mut self, k: usize, ends_swim: &mut impl FnMut(&mut Self)) {
        /// Turns that they take.
        const PAUSE: u8 = 32;
        /// Turns that each picture stays.
        const STAYS: u8 = 4;
        /// How far away it still notices someone.
        const NEAR_X: u16 = 16;
        const NEAR_Y: u16 = 16;
        const SPEED: u8 = 0x30;
        const THROWS_BACK: u8 = 0x40;
        const RECOILS: u8 = 15;
        const THROWN_FOR: u8 = 20;
        const LOOKS: u8 = 4;
        const V: [i8; 4] = [0, 2, -2, 0];
        if self.return_if_inactive(k) {
            return;
        }
        self.check_tile_collision(k);
        if self.game.hero().wears_cape == 0 && self.check_damage_same_layer(k) {
            self.link_cancel_dash();
            self.game.set_sprite_main_delay(k, PAUSE);
            let (x, y) = self.aim_signed(k, SPEED);
            let joy = self.game.buttons().held;
            self.game.hero_mut().speed_y = y.wrapping_add(V[(joy / STAYS % LOOKS) as usize]);
            self.game.hero_mut().speed_x = x.wrapping_add(V[usize::from(joy) % V.len()]);
            self.game.hero_mut().knocked_back_for = THROWN_FOR;
            ends_swim(self);
            self.sfx3(k, voice::BOUNCES)
        }
        for j in (0..16).rev() {
            if !self.is_turn_of(j, OFTEN)
                || self.game.sprite(j).z() != 0
                || self.game.sprite(j).state() < LIVES
                || (self.game.sprite(j).flags3() | self.game.sprite(j).flags4()) & UNTOUCHABLE != 0
            {
                continue;
            }
            let x = self.sprite_x(j);
            let y = self.sprite_y(j);
            if self.game.cast().x.wrapping_sub(x).wrapping_add(NEAR_X) < NEAR_X * 2
                && self.game.cast().y.wrapping_sub(y).wrapping_add(NEAR_Y) < NEAR_Y * 2
            {
                self.game.set_sprite_scratch_f(j, RECOILS);
                let (rx, ry) = self.aim_at_signed(k, x, y, THROWS_BACK);
                self.game
                    .set_sprite_signed_field(j, SpriteField::RecoilY, ry);
                self.game
                    .set_sprite_signed_field(j, SpriteField::RecoilX, rx);
                self.game.set_sprite_main_delay(k, PAUSE);
                self.sfx3(k, voice::BOUNCES)
            }
        }
    }

    /// Carries a swimmer to another place.
    pub fn whirlpool(
        &mut self,
        k: usize,
        begins_drawing: &mut impl FnMut(&mut Self, usize),
        makes_room: &mut impl FnMut(&mut Self, u8),
        is_shown: &mut impl FnMut(&mut Self, usize),
    ) {
        /// The place where one leads to the other world, and how near the hero has to be.
        const WATERFALL: u8 = 0x1b;
        const REACH: (u16, u16) = (0x51, 0x12);
        /// The engine's steps and numbers of a hero who is caught.
        const WARPS: u8 = 35;
        const IS_CAUGHT: u8 = 20;
        const SECOND_WORLD: u8 = 0x40;
        const PARTS_OF_IT: u8 = 4;
        const CARRIES: u8 = 46;
        /// Turns that each picture stays.
        const STAYS: u8 = 8;
        const LOOKS: u8 = 4;
        const ASIDE: u16 = 0x40;
        const BELOW: u16 = 0xf;
        const FARTHER_ASIDE: u16 = 5;
        const FLAGS: [u8; 4] = [0, 0x40, 0xc0, 0x80];
        let screen = self.game.area().number.to_le_bytes()[0];
        if screen == WATERFALL {
            begins_drawing(self, k);
            if self.return_if_inactive(k) {
                return;
            }
            let x = self
                .game
                .cast()
                .x
                .wrapping_sub(self.game.hero().x)
                .wrapping_add(ASIDE);
            let y = self
                .game
                .cast()
                .y
                .wrapping_sub(self.game.hero().y)
                .wrapping_add(BELOW);
            if x < REACH.0 && y < REACH.1 {
                self.game.scene_mut().step = WARPS;
                self.game.hero_mut().caught_by_whirlpool = 1;
                self.game.scene_mut().substep = 0;
                self.game.hero_mut().speed_y = 0;
                self.game.hero_mut().speed_x = 0;
                self.game.hero_mut().action = IS_CAUGHT;
                self.game.area_mut().last_world =
                    self.game.area().number.to_le_bytes()[0] & SECOND_WORLD
            }
        } else {
            self.game.set_sprite_cel_flags(
                k,
                self.game.sprite(k).cel_flags() & !TURNED
                    | FLAGS[(self.game.scene().frame / STAYS % LOOKS) as usize],
            );
            makes_room(self, PARTS_OF_IT);
            self.game.cast_mut().x = self.game.cast().x.wrapping_sub(FARTHER_ASIDE);
            is_shown(self, k);
            if self.return_if_inactive(k) {
                return;
            }
            if self.check_damage_same_layer(k) {
                if self.game.sprite(k).scratch_a() == 0 {
                    self.game.scene_mut().step = CARRIES;
                    self.game.scene_mut().substep = 0
                }
            } else {
                self.game.set_sprite_scratch_a(k, 0)
            }
        }
    }

    /// A tile of the floor gets up, spins, flies at the hero and breaks on
    /// whatever it meets. `gets_up` leaves a gap in the floor.
    pub fn loose_tile(
        &mut self,
        k: usize,
        gets_up: &mut impl FnMut(&mut Self, usize),
        breaks: &mut impl FnMut(&mut Self, usize),
    ) {
        /// What it does, in this order.
        const LIES: u8 = 0;
        const SPINS: u8 = 1;
        const FLIES: u8 = 2;
        /// Turns that they take.
        const SPINS_FOR: u8 = 128;
        const FLIES_FOR: u8 = 16;
        const SPEED: u8 = 32;
        const SPINS_UNTIL: u8 = 0x40;
        /// Once in so many turns.
        const EVERY: u8 = 4;
        const RISES: i8 = 4;
        if self.return_if_paused(k) {
            return;
        }
        let mut shatter = self.game.sprite(k).hit_timer() != 0;
        if !shatter {
            self.game.set_sprite_ignore_projectile(k, 1);
            match self.game.sprite(k).ai_state() {
                LIES => {
                    gets_up(self, k);
                    self.game.set_sprite_ai_state(k, SPINS);
                    self.game.set_sprite_main_delay(k, SPINS_FOR)
                }
                SPINS => {
                    let delay = self.game.sprite(k).main_delay();
                    if delay == 0 {
                        self.game.set_sprite_ai_state(k, FLIES);
                        self.game.set_sprite_main_delay(k, FLIES_FOR);
                        self.apply_speed_towards_link(k, SPEED)
                    } else {
                        if delay >= SPINS_UNTIL {
                            self.game
                                .set_sprite_signed_field(k, SpriteField::VelocityZ, RISES);
                            self.move_z(k)
                        }
                        self.tile_spins(k)
                    }
                }
                FLIES => {
                    self.game.set_sprite_ignore_projectile(k, 0);
                    let delay = self.game.sprite(k).main_delay();
                    if delay != 0 && delay.is_multiple_of(EVERY) {
                        self.apply_speed_towards_link(k, SPEED)
                    }
                    if !self.check_damage_to_and_from_link(k) {
                        self.move_xy(k);
                        self.game.cast_mut().y = self
                            .game
                            .cast()
                            .y
                            .wrapping_sub(self.game.sprite(k).z() as u16);
                        if self.check_tile_collision(k) == 0 {
                            self.tile_spins(k);
                            return;
                        }
                    }
                    shatter = true
                }
                _ => {}
            }
        }
        if shatter {
            breaks(self, k);
        }
    }

    fn tile_spins(&mut self, k: usize) {
        /// Turns that each picture stays.
        const STAYS: u8 = 4;
        let s = self.game.sprite(k).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(k, s);
        self.game.set_sprite_graphics(k, s / STAYS % 2);
        if self.is_turn_of(k, REGULARLY) {
            self.sfx2(k, noise::WHIRRS)
        }
    }

    /// Slides to and fro between walls and statues.
    pub fn sliding_block(
        &mut self,
        k: usize,
        meets_statue: &mut impl FnMut(&mut Self, usize) -> bool,
    ) {
        /// Turns that they take.
        const PAUSE: u8 = 4;
        if self.return_if_inactive(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        self.move_xy(k);
        self.check_tile_collision(k);
        if self.game.sprite(k).main_delay() == 0
            && (!meets_statue(self, k) || self.game.sprite(k).wall_collision() & ANY_WAY != 0)
        {
            self.game.set_sprite_main_delay(k, PAUSE);
            self.game.set_sprite_signed_field(
                k,
                SpriteField::VelocityX,
                self.game
                    .sprite(k)
                    .signed_field(SpriteField::VelocityX)
                    .wrapping_neg(),
            );
            self.sfx2(k, noise::TINKLES)
        }
    }

    /// A block of the floor that trembles, shoots at the hero and comes back.
    pub fn loose_block(&mut self, k: usize, changes_tile: &mut impl FnMut(&mut Self, usize, u8)) {
        /// What it does, in this order.
        const SHOOTS: u8 = 1;
        const COMES_BACK: u8 = 2;
        /// Turns that they take.
        const SHOOTS_FOR: u8 = 64;
        const SHOOTS_AGAIN_FOR: u8 = 105;
        const COMES_BACK_FOR: u8 = 64;
        const SWINGS: i8 = 8;
        if self.return_if_inactive(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        let state = self.game.sprite(k).ai_state();
        let delay = self.game.sprite(k).main_delay();
        if state == 0 {
            changes_tile(self, k, 0);
            self.game.set_sprite_ai_state(k, SHOOTS);
            self.game.set_sprite_main_delay(k, SHOOTS_FOR);
            self.game.set_sprite_aux1_delay(k, SHOOTS_AGAIN_FOR)
        } else if delay != 0 {
            if delay == 1 {
                self.game
                    .set_sprite_x_low(k, self.game.sprite(k).scratch_a());
                self.game
                    .set_sprite_y_low(k, self.game.sprite(k).scratch_b())
            } else {
                self.game.set_sprite_signed_field(
                    k,
                    SpriteField::VelocityX,
                    if delay / 2 % 2 != 0 { -SWINGS } else { SWINGS },
                );
                self.move_x(k);
                self.game.set_sprite_velocity_x(k, 0)
            }
        } else if state == 1 {
            const XT: [i8; 4] = [32, -32, 0, 0];
            const YT: [i8; 4] = [0, 0, 32, -32];
            const XD: [i8; 4] = [1, -1, 0, 0];
            const YD: [i8; 4] = [0, 0, 1, -1];
            let d = self.game.sprite(k).scratch_d() as usize;
            let x = self.game.sprite(k).signed_field(SpriteField::VelocityX);
            if x != XT[d] {
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityX, x.wrapping_add(XD[d]))
            }
            let y = self.game.sprite(k).signed_field(SpriteField::VelocityY);
            if y != YT[d] {
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityY, y.wrapping_add(YD[d]))
            }
            self.move_xy(k);
            if self.game.sprite(k).aux1_delay() == 0 {
                self.get_16bit_coords(k);
                if self.check_tile_collision(k) != 0 {
                    self.game.set_sprite_ai_state(k, COMES_BACK);
                    self.game.set_sprite_aux1_delay(k, COMES_BACK_FOR)
                }
            }
        } else if self.game.sprite(k).aux1_delay() == 0 {
            const X: [i8; 4] = [-16, 16, 0, 0];
            const Y: [i8; 4] = [0, 0, -16, 16];
            let d = self.game.sprite(k).scratch_d() as usize;
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityX, X[d]);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityY, Y[d]);
            self.move_xy(k);
            if self.game.sprite(k).x_low() == self.game.sprite(k).scratch_a()
                && self.game.sprite(k).y_low() == self.game.sprite(k).scratch_b()
            {
                self.game.set_sprite_state(k, GONE);
                changes_tile(self, k, 2)
            }
        }
    }
}
