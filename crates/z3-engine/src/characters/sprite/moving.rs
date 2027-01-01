//! How characters move, and which way the hero is.

use super::*;

impl<'a, 'h, H: SpriteHooks> Sprite<'a, 'h, H> {
    #[must_use]
    pub fn sprite_get_x(&self, slot: usize) -> u16 {
        self.game.sprite(slot).x()
    }
    #[must_use]
    pub fn sprite_get_y(&self, slot: usize) -> u16 {
        self.game.sprite(slot).y()
    }
    pub fn sprite_set_x(&mut self, slot: usize, value: u16) {
        self.game.set_sprite_x(slot, value);
    }
    pub fn sprite_set_y(&mut self, slot: usize, value: u16) {
        self.game.set_sprite_y(slot, value);
    }
    pub fn sprite_approach_target_speed(&mut self, slot: usize, x: u8, y: u8) {
        self.game.sprite_mut(slot).approach_velocity(x, y);
    }
    pub fn sprite_add_xy(&mut self, slot: usize, x: i16, y: i16) {
        self.sprite_set_x(slot, self.sprite_get_x(slot).wrapping_add_signed(x));
        self.sprite_set_y(slot, self.sprite_get_y(slot).wrapping_add_signed(y));
    }
    pub fn sprite_invert_xy_speeds(&mut self, slot: usize) {
        self.game.set_sprite_velocity_x(
            slot,
            VelocityByte::from_bits(self.game.sprite(slot).velocity_x())
                .negated()
                .bits(),
        );
        self.game.set_sprite_velocity_y(
            slot,
            VelocityByte::from_bits(self.game.sprite(slot).velocity_y())
                .negated()
                .bits(),
        );
    }
    pub fn sprite_invert_speed_xy(&mut self, slot: usize) {
        self.sprite_invert_xy_speeds(slot);
    }
    pub fn sprite_move_x(&mut self, slot: usize) {
        self.game.move_sprite_x(slot);
    }
    pub fn sprite_move_y(&mut self, slot: usize) {
        self.game.move_sprite_y(slot);
    }
    pub fn sprite_move_z(&mut self, slot: usize) {
        self.game.move_sprite_z(slot);
    }
    pub fn sprite_move_xy(&mut self, slot: usize) {
        self.sprite_move_x(slot);
        self.sprite_move_y(slot);
    }
    pub fn sprite_move_xyz(&mut self, slot: usize) {
        self.sprite_move_z(slot);
        self.sprite_move_x(slot);
        self.sprite_move_y(slot);
    }
    pub fn sprite_zero_velocity_xy(&mut self, slot: usize) {
        self.game.set_sprite_velocity_x(slot, 0);
        self.game.set_sprite_velocity_y(slot, 0);
    }
    pub fn sprite_halve_speed_xy(&mut self, slot: usize) {
        self.game.set_sprite_velocity_x(
            slot,
            VelocityByte::from_bits(self.game.sprite(slot).velocity_x())
                .arithmetic_half()
                .bits(),
        );
        self.game.set_sprite_velocity_y(
            slot,
            VelocityByte::from_bits(self.game.sprite(slot).velocity_y())
                .arithmetic_half()
                .bits(),
        );
    }
    pub fn sprite_bounce_off_wall(&mut self, slot: usize) {
        let collision = self.game.sprite(slot).wall_collision();
        if collision & 3 != 0 {
            self.game.set_sprite_velocity_x(
                slot,
                VelocityByte::from_bits(self.game.sprite(slot).velocity_x())
                    .negated()
                    .bits(),
            );
        }
        if collision & 12 != 0 {
            self.game.set_sprite_velocity_y(
                slot,
                VelocityByte::from_bits(self.game.sprite(slot).velocity_y())
                    .negated()
                    .bits(),
            );
        }
    }
    pub(super) fn project_speed(right: PairU8, below: PairU8, mut velocity: u8) -> ProjectSpeedRet {
        if velocity == 0 {
            return ProjectSpeedRet::default();
        }
        let mut minor = (below.b as i8).unsigned_abs();
        let mut major = (right.b as i8).unsigned_abs();
        let mut swapped = false;
        if major < minor {
            core::mem::swap(&mut minor, &mut major);
            swapped = true;
        }
        let mut xvel = velocity;
        let mut yvel = 0u8;
        let mut accumulator = 0u8;
        loop {
            accumulator = accumulator.wrapping_add(minor);
            if accumulator >= major {
                accumulator = accumulator.wrapping_sub(major);
                yvel = yvel.wrapping_add(1);
            }
            velocity = velocity.wrapping_sub(1);
            if velocity == 0 {
                break;
            }
        }
        if swapped {
            core::mem::swap(&mut xvel, &mut yvel);
        }
        ProjectSpeedRet {
            x: if right.a != 0 {
                VelocityByte::from_bits(xvel).negated().bits()
            } else {
                xvel
            },
            y: if below.a != 0 {
                VelocityByte::from_bits(yvel).negated().bits()
            } else {
                yvel
            },
            xdiff: right.b,
            ydiff: below.b,
        }
    }
    pub fn sprite_is_right_of_location(&self, slot: usize, x: u16) -> PairU8 {
        let delta = x.wrapping_sub(self.sprite_get_x(slot));
        PairU8 {
            a: u8::from((delta as i16) < 0),
            b: delta as u8,
        }
    }
    pub fn sprite_is_below_location(&self, slot: usize, y: u16) -> PairU8 {
        let delta = y.wrapping_sub(self.sprite_get_y(slot));
        PairU8 {
            a: u8::from((delta as i16) < 0),
            b: delta as u8,
        }
    }
    pub fn sprite_is_right_of_link(&self, slot: usize) -> PairU8 {
        self.sprite_is_right_of_location(slot, self.game.hero().x)
    }
    pub fn sprite_is_below_link(&self, slot: usize) -> PairU8 {
        let t = i32::from(self.game.hero().y_low()) + 8;
        let u = (t & 0xff) + i32::from(self.game.sprite(slot).z());
        let v = (u & 0xff) - i32::from(self.game.sprite(slot).y_low());
        let w = i32::from(self.game.hero().y_high())
            - i32::from(self.game.sprite(slot).y_high())
            - i32::from(v < 0);
        let high = (w & 0xff) + (t >> 8) + (u >> 8);
        PairU8 {
            a: u8::from(((high as u8) as i8) < 0),
            b: v as u8,
        }
    }
    pub fn sprite_project_speed_towards_link(&self, slot: usize, velocity: u8) -> ProjectSpeedRet {
        Self::project_speed(
            self.sprite_is_right_of_link(slot),
            self.sprite_is_below_link(slot),
            velocity,
        )
    }
    pub fn sprite_project_speed_towards_location(
        &self,
        slot: usize,
        x: u16,
        y: u16,
        velocity: u8,
    ) -> ProjectSpeedRet {
        Self::project_speed(
            self.sprite_is_right_of_location(slot, x),
            self.sprite_is_below_location(slot, y),
            velocity,
        )
    }
    pub fn sprite_apply_speed_towards_link(&mut self, slot: usize, velocity: u8) {
        let speed = self.sprite_project_speed_towards_link(slot, velocity);
        self.game.set_sprite_velocity_x(slot, speed.x);
        self.game.set_sprite_velocity_y(slot, speed.y);
    }
    pub fn sprite_direction_to_face_location(&mut self, slot: usize, x: u16, y: u16) -> u8 {
        let below = self.sprite_is_below_location(slot, y);
        let right = self.sprite_is_right_of_location(slot, x);
        let ym = (below.b as i8).unsigned_abs();
        self.game.cast_mut().counter = ym;
        let xm = (right.b as i8).unsigned_abs();
        if xm >= ym { right.a } else { below.a + 2 }
    }
    pub fn sprite_direction_to_face_link(&mut self, slot: usize) -> (u8, PairU8) {
        let below = self.sprite_is_below_link(slot);
        let right = self.sprite_is_right_of_link(slot);
        let ym = (below.b as i8).unsigned_abs();
        self.game.cast_mut().counter = ym;
        let xm = (right.b as i8).unsigned_abs();
        (
            if xm >= ym { right.a } else { below.a + 2 },
            PairU8 {
                a: right.b,
                b: below.b,
            },
        )
    }
    pub fn sprite_track_body_to_head(&mut self, slot: usize) -> bool {
        let head = self.game.sprite(slot).head_direction();
        if head != self.game.sprite(slot).scratch_d() {
            if self.game.scene().frame & 0x1f != 0 {
                return false;
            }
            if (head ^ self.game.sprite(slot).scratch_d()) & 2 == 0 {
                let direction =
                    ((((slot as u8 ^ self.game.scene().frame) >> 5) | 2) & 3) ^ (head & 2);
                self.game.set_sprite_scratch_d(slot, direction);
                return false;
            }
        }
        self.game.set_sprite_scratch_d(slot, head);
        true
    }
    pub fn sprite_convert_velocity_to_angle(mut x: u8, mut y: u8) -> u8 {
        const A: [u8; 32] = [
            0, 0, 1, 1, 1, 2, 2, 2, 0, 0, 15, 15, 15, 14, 14, 14, 8, 8, 7, 7, 7, 6, 6, 6, 8, 8, 9,
            9, 9, 10, 10, 10,
        ];
        const B: [u8; 32] = [
            4, 4, 3, 3, 3, 2, 2, 2, 12, 12, 13, 13, 13, 14, 14, 14, 4, 4, 5, 5, 5, 6, 6, 6, 12, 12,
            11, 11, 11, 10, 10, 10,
        ];
        let sign = usize::from((y >> 7) + (x >> 7) * 2) * 8;
        if (x as i8) < 0 {
            x = VelocityByte::from_bits(x).negated().bits();
        }
        if (y as i8) < 0 {
            y = VelocityByte::from_bits(y).negated().bits();
        }
        if x >= y {
            A[usize::from(y >> 2) + sign]
        } else {
            B[usize::from(x >> 2) + sign]
        }
    }
    pub fn sprite_apply_conveyor(&mut self, slot: usize, tile: u8) {
        if self.game.scene().frame & 1 == 0 {
            return;
        }
        let i = usize::from(tile - 0x68);
        self.sprite_add_xy(slot, [0, 0, -1, 1][i], [-1, 1, 0, 0][i]);
    }

    pub fn sprite_apply_ricochet(&mut self, slot: usize) {
        self.sprite_invert_xy_speeds(slot);
        self.sprite_halve_speed_xy(slot);
        self.throwable_scenery_transmute_if_valid(slot);
    }

    pub fn sprite_halt_all_movement(&mut self) {
        self.sprite_nullify_hookshot_drag();
        self.game.hero_mut().gait = 0;
        SpriteHooks::link_cancel_dash(self.hooks, &mut self.game);
    }
}
