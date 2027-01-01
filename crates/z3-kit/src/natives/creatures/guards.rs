//! Soldiers, who walk their rounds and chase the hero.

use crate::natives::Mind;
use z3_engine::characters::sprite::SpriteHooks;
use z3_engine::characters::sprite_state::SpriteField;

impl<H: SpriteHooks> Mind<'_, '_, H> {
    /// Walks its rounds with a knife, and chases whom it sees.
    pub fn knife_guard(&mut self, slot: usize, walks: &mut impl FnMut(&mut Self, usize)) {
        const X_VELOCITY: [i8; 8] = [12, -12, 0, 0, 18, -18, 0, 0];
        const Y_VELOCITY: [i8; 8] = [0, 0, 12, -12, 0, 0, 18, -18];
        if self.return_if_inactive(slot) || self.return_if_recoiling(slot) {
            return;
        }
        self.check_damage_to_and_from_link(slot);
        self.move_xy(slot);
        let _ = self.check_tile_collision(slot);
        if self.game.sprite(slot).ai_state() != 0 {
            walks(self, slot);
            return;
        }
        if self.game.sprite(slot).main_delay() != 0 {
            return;
        }
        let random_delay = (self.random() & 0x3f).wrapping_add(0x30);
        self.game.set_sprite_main_delay(slot, random_delay);
        self.game
            .set_sprite_ai_state(slot, self.game.sprite(slot).ai_state().wrapping_add(1));
        let facing = self.game.sprite(slot).head_direction();
        self.game.set_sprite_scratch_d(slot, facing);
        let (link_direction, x_difference, y_difference) = self.direction_and_deltas(slot);
        let mut velocity = usize::from(facing);
        if facing == link_direction
            && (x_difference.wrapping_add(0x10) < 0x20 || y_difference.wrapping_add(0x10) < 0x20)
        {
            velocity += 4;
            self.game.set_sprite_main_delay(slot, 128);
        }
        self.game
            .set_sprite_signed_field(slot, SpriteField::VelocityX, X_VELOCITY[velocity]);
        self.game
            .set_sprite_signed_field(slot, SpriteField::VelocityY, Y_VELOCITY[velocity]);
    }

    /// Stands high up and throws bombs.
    pub fn bomb_guard(&mut self, slot: usize, throws: &mut impl FnMut(&mut Self, usize)) {
        if self.return_if_inactive(slot) {
            return;
        }
        self.check_damage_to_and_from_link(slot);
        let direction = self.direction_to_face_link(slot);
        self.game.set_sprite_head_direction(slot, direction);
        self.game.set_sprite_scratch_d(slot, direction);
        if self.game.sprite(slot).ai_state() == 0 {
            if self.game.sprite(slot).main_delay() == 0 {
                self.game.set_sprite_ai_state(slot, 1);
                self.game.set_sprite_main_delay(slot, 112);
            }
        } else {
            let delay = self.game.sprite(slot).main_delay();
            if delay == 0 {
                self.game.set_sprite_ai_state(slot, 0);
                self.game.set_sprite_main_delay(slot, 32);
                return;
            }
            self.game.set_sprite_subtype2(slot, u8::from(delay >= 80));
            if delay == 32 {
                throws(self, slot);
            }
            const GRAPHICS: [u8; 64] = [
                25, 25, 24, 24, 23, 23, 23, 23, 19, 19, 18, 18, 17, 17, 17, 17, 16, 16, 15, 15, 14,
                14, 14, 14, 22, 22, 21, 21, 20, 20, 20, 20, 20, 20, 18, 18, 18, 16, 16, 16, 21, 21,
                8, 8, 8, 6, 6, 6, 22, 22, 4, 4, 4, 3, 3, 3, 23, 23, 15, 15, 15, 11, 11, 11,
            ];
            let index = usize::from((direction << 3) | (delay >> 4)) + 32;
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
        const ANGLE_STEP: [u8; 4] = [0x0d, 0x60, 0x22, 0x10];
        const ATTACK_DIRECTION: [u8; 4] = [3, 1, 2, 0];
        let state = usize::from(self.game.sprite(slot).ai_state());
        if self.return_if_inactive(slot) {
            return;
        }
        self.guard_parry_sword_attacks(slot);
        let angle = (u16::from(self.game.sprite(slot).scratch_b()) << 8)
            | u16::from(self.game.sprite(slot).scratch_a());
        let angle = angle.wrapping_add(u16::from(ANGLE_STEP[state]));
        self.game.set_sprite_scratch_a(slot, angle as u8);
        self.game
            .set_sprite_scratch_b(slot, ((angle >> 8) as u8) & 1);
        if self.return_if_recoiling(slot) {
            return;
        }
        let _ = self.check_tile_collision(slot);
        self.move_xy(slot);
        let _ = self.check_damage_to_link(slot);

        let frame_matches = (((slot as u8) ^ self.game.scene().frame) & 0xf) == 0;
        let mut x_difference = 0;
        let mut y_difference = 0;
        if frame_matches {
            let (direction, x, y) = self.direction_and_deltas(slot);
            self.game.set_sprite_head_direction(slot, direction);
            x_difference = x;
            y_difference = y;
        }
        match state {
            0 => {
                if frame_matches {
                    let direction = self.game.sprite(slot).head_direction();
                    self.game.set_sprite_scratch_d(slot, direction);
                    if y_difference.wrapping_add(0x40) < 0x68
                        && x_difference.wrapping_add(0x30) < 0x60
                    {
                        self.game.set_sprite_ai_state(slot, 1);
                        self.game.set_sprite_main_delay(slot, 24);
                        return;
                    }
                    self.apply_speed_towards_link(slot, 8);
                }
                walks(self, slot);
            }
            1 => {
                self.game.set_sprite_velocity_x(slot, 0);
                self.game.set_sprite_velocity_y(slot, 0);
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.set_sprite_main_delay(slot, 48);
                    self.game.set_sprite_ai_state(slot, 2);
                }
            }
            2 => {
                let attack_index = usize::from(
                    (self.game.sprite(slot).scratch_a() >> 7 & 1)
                        + self.game.sprite(slot).scratch_b() * 2,
                );
                if self.game.sprite(slot).main_delay() == 0
                    && self.game.sprite(slot).head_direction() == ATTACK_DIRECTION[attack_index]
                {
                    self.game.set_sprite_ai_state(slot, 3);
                    self.game.set_sprite_aux2_delay(slot, 31);
                }
                swings(self, slot, frame_matches);
            }
            3 => {
                self.game.set_sprite_velocity_x(slot, 0);
                self.game.set_sprite_velocity_y(slot, 0);
                let delay = self.game.sprite(slot).aux2_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(slot, 0);
                } else if delay >= 0x10 {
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
        if (((slot as u8) ^ self.game.scene().frame) & 15) == 0 {
            let direction = self.direction_to_face_link(slot);
            self.game.set_sprite_scratch_d(slot, direction);
            self.game.set_sprite_head_direction(slot, direction);
            self.apply_speed_towards_link(slot, 18);
            goes(self, slot);
        }
        let phase = self.game.sprite(slot).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(slot, phase);
        let index =
            usize::from(phase >> 1 & 7) | (usize::from(self.game.sprite(slot).scratch_d()) << 3);
        self.game.set_sprite_graphics(slot, GRAPHICS[index]);
    }

    /// Leaps up from a bush, shoots and hides again. `row` is the first of its
    /// pictures for shooting: 0, or 32 for the other weapon.
    pub fn bush_guard(
        &mut self,
        slot: usize,
        row: usize,
        scatters_leaves: &mut impl FnMut(&mut Self, usize),
        hides: &mut impl FnMut(&mut Self, usize, &[u8; 16]),
        shoots: &mut impl FnMut(&mut Self, usize),
    ) {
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
            0 => {
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.set_sprite_ai_state(slot, 1);
                    self.game.set_sprite_main_delay(slot, 64);
                }
            }
            1 => {
                self.check_damage_from_link(slot);
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(slot, 2);
                    self.game.set_sprite_main_delay(slot, 48);
                    let direction = self.direction_to_face_link(slot);
                    self.game.set_sprite_head_direction(slot, direction);
                    self.game.set_sprite_scratch_d(slot, direction);
                } else {
                    if delay == 0x20 {
                        scatters_leaves(self, slot);
                    }
                    self.game
                        .set_sprite_graphics(slot, GRAPHICS[usize::from(delay >> 2)]);
                }
            }
            2 => {
                self.game.set_sprite_ignore_projectile(slot, 0);
                self.check_damage_to_and_from_link(slot);
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(slot, 3);
                    self.game.set_sprite_main_delay(slot, 48);
                    hides(self, slot, &RETREAT_GRAPHICS);
                    return;
                }
                self.game
                    .set_sprite_scratch_a(slot, if delay < 40 { 0xff } else { 0 });
                if delay == 16 {
                    shoots(self, slot);
                }
                let table = usize::from(self.game.sprite(slot).scratch_d()) * 8
                    + usize::from(delay >> 3)
                    + row;
                self.game.set_sprite_graphics(slot, ATTACK_GRAPHICS[table]);
            }
            3 => hides(self, slot, &RETREAT_GRAPHICS),
            _ => {}
        }
    }

    /// Walks up and down or along a wall, looks around, and chases the hero once it sees them.
    /// `looks` sends its look out at an angle of 64 steps; it chases in stage 3.
    pub fn guard(&mut self, slot: usize, looks: &mut impl FnMut(&mut Self, usize, u8)) {
        const ANIMATION_CLOCK: [u8; 4] = [13, 13, 12, 12];
        const HEAD_DIRECTIONS: [u8; 32] = [
            0, 2, 2, 2, 0, 3, 3, 3, 1, 3, 3, 3, 1, 2, 2, 2, 2, 0, 0, 0, 2, 1, 1, 1, 3, 1, 1, 1, 3,
            0, 0, 0,
        ];
        const Y_VELOCITY: [i8; 4] = [0, 0, 8, -8];
        const X_VELOCITY: [i8; 4] = [8, -8, 0, 0];
        const PATROL_DELAY: [u8; 4] = [0x60, 0xc0, 0xff, 0x40];
        if self.game.sprite(slot).state() == 5 {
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
            && self.game.sprite(slot).ai_state() < 3
        {
            self.game.set_sprite_ai_state(slot, 3);
            self.guard_wakes(slot, 0x20);
        } else if self.game.sprite(slot).scratch_f() >= 4 {
            self.game.set_sprite_ai_state(slot, 4);
            self.guard_wakes(slot, 0x80);
        }
        if self.return_if_recoiling(slot) {
            return;
        }
        if self.game.sprite(slot).subtype() & 7 < 5 {
            if self.game.sprite(slot).wall_collision() == 0 {
                self.move_xy(slot);
            }
            let _ = self.check_tile_collision(slot);
        } else {
            self.move_xy(slot);
        }
        if self.game.sprite(slot).ai_state() != 4 {
            self.game.set_sprite_scratch_g(slot, 0);
        }
        match self.game.sprite(slot).ai_state() {
            0 => {
                self.game.set_sprite_velocity_x(slot, 0);
                self.game.set_sprite_velocity_y(slot, 0);
                if self.game.sprite(slot).main_delay() != 0 {
                    return;
                }
                self.game
                    .set_sprite_ai_state(slot, self.game.sprite(slot).ai_state().wrapping_add(1));
                let subtype = self.game.sprite(slot).subtype();
                if subtype != 0 && subtype & 7 < 5 {
                    self.game
                        .set_sprite_main_delay(slot, PATROL_DELAY[usize::from(subtype >> 3 & 3)]);
                    self.game
                        .set_sprite_scratch_d(slot, self.game.sprite(slot).scratch_d() ^ 1);
                    self.game.set_sprite_subtype2(slot, 0);
                } else {
                    let random_delay = (self.random() & 0x3f).wrapping_add(0x28);
                    self.game.set_sprite_main_delay(slot, random_delay);
                    let old = self.game.sprite(slot).scratch_d();
                    let new_direction = self.random() & 3;
                    self.game.set_sprite_scratch_d(slot, new_direction);
                    if old == new_direction || (old ^ new_direction) & 2 != 0 {
                        return;
                    }
                }
                self.game.set_sprite_aux1_delay(slot, 12);
            }
            1 => {
                self.guard_looks(slot, looks);
                if self.game.sprite(slot).subtype() & 7 >= 5 {
                    self.guard_follows_wall(slot);
                    return;
                }
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.set_sprite_velocity_x(slot, 0);
                    self.game.set_sprite_velocity_y(slot, 0);
                    self.game.set_sprite_ai_state(slot, 2);
                    self.game.set_sprite_main_delay(slot, 160);
                    return;
                }
                if self.game.sprite(slot).subtype2() & 1 == 0 {
                    self.game.set_sprite_main_delay(
                        slot,
                        self.game.sprite(slot).main_delay().wrapping_add(1),
                    );
                }
                if self.game.sprite(slot).wall_collision() & 0xf != 0 {
                    self.game
                        .set_sprite_scratch_d(slot, self.game.sprite(slot).scratch_d() ^ 1);
                    self.game.set_sprite_aux1_delay(slot, 12);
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
            2 => {
                self.game.set_sprite_velocity_x(slot, 0);
                self.game.set_sprite_velocity_y(slot, 0);
                self.guard_looks(slot, looks);
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_main_delay(slot, 0x20);
                    self.game.set_sprite_ai_state(slot, 0);
                } else if delay < 0x80 {
                    let index =
                        usize::from((self.game.sprite(slot).scratch_d() * 8) | (delay >> 3 & 7));
                    self.game
                        .set_sprite_head_direction(slot, HEAD_DIRECTIONS[index]);
                }
            }
            3 => {
                self.game.set_sprite_velocity_x(slot, 0);
                self.game.set_sprite_velocity_y(slot, 0);
                let direction = self.direction_to_face_link(slot);
                self.game.set_sprite_head_direction(slot, direction);
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.set_sprite_ai_state(slot, 4);
                    self.guard_wakes(slot, 255);
                }
            }
            4 => {
                if self.game.sprite(slot).main_delay() != 0 {
                    self.guard_chases(slot);
                } else {
                    let direction = usize::from(self.game.sprite(slot).scratch_d());
                    self.game
                        .set_sprite_animation_clock(slot, ANIMATION_CLOCK[direction]);
                    self.game.set_sprite_velocity_x(slot, 0);
                    self.game.set_sprite_velocity_y(slot, 0);
                    self.game.set_sprite_ai_state(slot, 2);
                    self.game.set_sprite_main_delay(slot, 160);
                }
            }
            _ => {}
        }
    }

    /// Takes a step.
    pub fn guard_steps(&mut self, slot: usize) {
        const GRAPHICS: [u8; 32] = [
            11, 12, 13, 12, 4, 5, 6, 5, 0, 1, 2, 3, 7, 8, 9, 10, 17, 18, 17, 18, 7, 8, 7, 8, 3, 4,
            3, 4, 13, 14, 13, 14,
        ];
        let phase = self.game.sprite(slot).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(slot, phase);
        let index =
            usize::from(self.game.sprite(slot).scratch_d()) * 4 + usize::from(phase >> 3 & 3);
        self.game.set_sprite_graphics(slot, GRAPHICS[index]);
    }

    /// Runs after the hero, and around what is in the way.
    pub fn guard_chases(&mut self, slot: usize) {
        if (((slot as u8) ^ self.game.scene().frame) & 0x1f) == 0 {
            if self.game.sprite(slot).scratch_g() == 0 {
                self.game.set_sprite_scratch_g(slot, 1);
                self.sfx3(slot, 4);
            }
            self.apply_speed_towards_link(slot, 16);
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
        let index = if self.game.sprite(slot).wall_collision() & 3 != 0 {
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
        const STAGGER: [u8; 4] = [0x10, 0x30, 0, 0x20];
        if ((((slot as u8).wrapping_add(self.game.scene().frame)) & 3)
            | self.game.sprite(slot).pause())
            != 0
        {
            return;
        }
        let animation = self.game.sprite(slot).animation_clock();
        self.game
            .set_sprite_animation_clock(slot, animation.wrapping_add(1));
        let direction = usize::from(self.game.sprite(slot).scratch_d());
        let angle = ((animation & 0x1f).wrapping_add(STAGGER[direction])) & 0x3f;
        looks(self, slot, angle);
    }

    fn guard_wakes(&mut self, slot: usize, delay: u8) {
        self.game.set_sprite_main_delay(slot, delay);
        self.game.set_sprite_subtype(slot, 0);
        self.game
            .set_sprite_flags(slot, (self.game.sprite(slot).flags() & 0xf) | 0x60);
    }

    fn guard_follows_wall(&mut self, slot: usize) {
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
            if aux == 44 {
                index = usize::from(NEXT[index]);
                self.game.set_sprite_scratch_b(slot, index as u8);
            }
        } else if self.game.sprite(slot).wall_collision() & MASK[index] == 0 {
            self.game.set_sprite_aux2_delay(slot, 88);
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
