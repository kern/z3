use super::Mind;
use z3_engine::fields as at;
use z3_engine::sprite::SpriteHooks;
use z3_engine::sprite_state::SpriteField;

impl<H: SpriteHooks> Mind<'_, '_, H> {
    /// Flies straight and bursts at a wall.
    pub fn cannonball(&mut self, slot: usize) {
        if self.return_if_inactive(slot) {
            return;
        }
        let phase = self.game.sprite(slot).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(slot, phase);
        self.game.set_sprite_graphics(slot, phase >> 2 & 1);
        self.move_xy(slot);
        let delay = self.game.sprite(slot).main_delay();
        if delay != 0 {
            if delay == 1 {
                self.game.set_sprite_state(slot, 0);
            }
            return;
        }
        self.check_damage_to_and_from_link(slot);
        if self.game.sprite(slot).aux2_delay() == 0 && self.check_tile_collision(slot) != 0 {
            self.game.set_sprite_main_delay(slot, 16);
        }
    }

    /// A ray that flies straight.
    pub fn beam(&mut self, slot: usize) {
        if self.return_if_inactive(slot) {
            return;
        }
        self.game
            .set_sprite_cel_flags(slot, self.game.sprite(slot).cel_flags() ^ 6);
        self.game
            .set_sprite_subtype2(slot, self.game.sprite(slot).subtype2().wrapping_add(1));
        if self.game.sprite(slot).ai_state() == 0 {
            let _ = self.check_damage_to_link(slot);
        }
        self.move_xy(slot);
        if self.check_tile_collision(slot) != 0 {
            self.game.set_sprite_state(slot, 0);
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
            self.game.set_sprite_state(k, 0);
            self.sfx3(k, 0x26);
        }
    }

    /// A ray from a ruler's eye.
    pub fn eye_beam(&mut self, k: usize, leaves_trail: &mut impl FnMut(&mut Self, usize)) {
        if self.return_if_inactive(k) {
            return;
        }
        let d = self.game.sprite(k).main_delay();
        if d != 0 {
            if d == 1 {
                self.game.set_sprite_state(k, 0);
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
            self.game.set_sprite_main_delay(k, 12);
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
            self.sfx2(k, 0xb);
        }
    }

    /// Flies straight; the best shield stops it.
    pub fn fireball(
        &mut self,
        slot: usize,
        leaves_trail: &mut impl FnMut(&mut Self, usize),
        meets_shield: &mut impl FnMut(&mut Self, usize, u16, u16, u8, u8) -> bool,
    ) {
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
            self.game.set_sprite_state(slot, 0);
            return;
        }
        self.move_xy(slot);
        if self.game.get_u8(at::PLAYER_IS_INDOORS) != 0
            && self.game.sprite(slot).aux1_delay() == 0
            && ((slot as u8) ^ self.game.get_u8(at::FRAME_COUNTER)) & 3 == 0
            && self.check_tile_collision(slot) != 0
        {
            self.game.set_sprite_state(slot, 0);
            return;
        }
        if self.game.get_u8(at::LINK_IS_BUNNY_MIRROR)
            | self.game.get_u8(at::LINK_DISABLE_SPRITE_DAMAGE)
            != 0
            || self.game.get_i8(at::LINK_STATE_BITS) < 0
            || self.game.get_u8(at::LINK_SHIELD_TYPE) < 2
            || self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL) != self.game.sprite(slot).floor()
        {
            return;
        }
        let facing = usize::from(self.game.get_u8(at::LINK_DIRECTION_FACING) >> 1);
        let hitbox = if self.game.get_u8(at::BUTTON_B_FRAMES) != 0 {
            usize::from(OFFSETS[facing])
        } else {
            facing
        };
        let x = self
            .game
            .get_u16(at::LINK_X_COORD)
            .wrapping_add(X[hitbox] as i16 as u16);
        let y = self
            .game
            .get_u16(at::LINK_Y_COORD)
            .wrapping_add(Y[hitbox] as i16 as u16);
        if meets_shield(self, slot, x, y, WIDTH[hitbox], HEIGHT[hitbox]) {
            self.place_repulse_spark_2(slot);
            self.game.set_sprite_state(slot, 0);
            self.sfx2(slot, 6);
        }
    }

    /// Bursts into more of its kind.
    pub fn splitting_fireball(
        &mut self,
        slot: usize,
        splits_in_three: &mut impl FnMut(&mut Self, usize),
        splits_in_four: &mut impl FnMut(&mut Self, usize),
    ) {
        const GRAPHICS: [u8; 4] = [2, 2, 1, 0];

        if self.return_if_inactive(slot) {
            return;
        }
        if ((slot as u8) ^ self.game.get_u8(at::FRAME_COUNTER)) & 3 == 0
            && self
                .game
                .get_u16(at::LINK_X_COORD)
                .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_X))
                .wrapping_add(8)
                < 16
            && self
                .game
                .get_u16(at::LINK_Y_COORD)
                .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_Y))
                .wrapping_add(16)
                < 16
        {
            self.attempt_damage_to_link_plus_recoil(slot);
        }
        match self.game.sprite(slot).ai_state() {
            0 => {
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.set_sprite_main_delay(slot, 18);
                    self.game.set_sprite_ai_state(slot, 1);
                    self.game.set_sprite_velocity_y(slot, 36);
                }
            }
            1 => {
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.set_sprite_ai_state(slot, 2);
                    self.game.set_sprite_main_delay(slot, 31);
                }
                self.game.set_sprite_velocity_y(
                    slot,
                    self.game.sprite(slot).velocity_y().wrapping_sub(2),
                );
                self.move_y(slot);
            }
            2 => {
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    splits_in_three(self, slot);
                } else {
                    self.game
                        .set_sprite_graphics(slot, GRAPHICS[usize::from(delay >> 3)]);
                }
            }
            3 => {
                if self.game.sprite(slot).main_delay() == 0 {
                    splits_in_four(self, slot);
                } else if self.game.sprite(slot).head_direction() < 20 {
                    self.game.set_sprite_head_direction(
                        slot,
                        self.game.sprite(slot).head_direction().wrapping_add(1),
                    );
                    self.move_xy(slot);
                }
            }
            4 => self.move_xy(slot),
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
        if self.game.sprite(k).state() == 6 {
            crumbles(self, k);
            if self.return_if_paused(k) {
                return;
            }
            if self.game.sprite(k).main_delay() == 30 {
                self.sfx2(k, 0x1f);
            }
        } else {
            is_shown(self, k);
            if self.return_if_inactive(k) {
                return;
            }
            self.check_damage_to_link(k);
            self.move_xy(k);
            if (k as u8 ^ self.game.get_u8(at::FRAME_COUNTER)) & 3 == 0
                && (self.check_tile_collision(k) != 0)
            {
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
        const GF: [u8; 8] = [8, 7, 6, 5, 4, 3, 2, 1];
        if self.return_if_inactive(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        swishes(self, k);
        self.move_xy(k);
        let s = self.game.sprite(k).subtype2().wrapping_sub(1);
        self.game.set_sprite_subtype2(k, s);
        self.game.set_sprite_scratch_g(k, GF[(s >> 2 & 7) as usize]);
        if self.game.sprite(k).main_delay() != 0 {
            if self.game.sprite(k).main_delay() & 1 != 0 {
                return;
            }
            let (x, y) = self.aim(k, 32);
            self.approach_target_speed(k, x, y);
        } else {
            let x = self
                .sprite_x(0)
                .wrapping_add_signed(if self.game.sprite(0).scratch_d() != 0 {
                    -16
                } else {
                    24
                });
            let y = self.sprite_y(0).wrapping_sub(16);
            if is_caught(self, x, y) {
                self.game.set_sprite_state(k, 0);
                self.game.set_sprite_ai_state(0, 3);
                self.game.set_sprite_main_delay(0, 16);
            }
            let (xv, yv) = self.aim_at(k, (x, y), 32);
            self.approach_target_speed(k, xv, yv);
        }
    }

    /// Tumbles down a slope.
    pub fn boulder(&mut self, k: usize) {
        if self.return_if_inactive(k) {
            return;
        }
        self.game
            .set_sprite_cel_flags(k, self.game.get_u8(at::FRAME_COUNTER) << 2 & 0xc0);
        self.move_xyz(k);
        if ((k as u8) ^ self.game.get_u8(at::FRAME_COUNTER)) & 3 != 0 {
            return;
        }
        if self
            .game
            .get_u16(at::CUR_SPRITE_X)
            .wrapping_sub(self.game.get_u16(at::LINK_X_COORD))
            .wrapping_add(4)
            < 16
            && self
                .game
                .get_u16(at::CUR_SPRITE_Y)
                .wrapping_sub(self.game.get_u16(at::LINK_Y_COORD))
                .wrapping_sub(4)
                < 12
        {
            self.attempt_damage_to_link_plus_recoil(k);
        }
        if self.check_tile_collision(k) != 0 {
            self.game.set_sprite_state(k, 0);
        }
    }

    /// Strikes down and runs along the floor.
    pub fn lightning(&mut self, k: usize, flashes: &mut impl FnMut(&mut Self, usize)) {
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
        self.set_sprite_y(k, self.sprite_y(k).wrapping_add(16));
        if self
            .game
            .sprite(k)
            .y_low()
            .wrapping_sub(self.game.get_u8(at::BACK_SCROLL_Y))
            >= 0xd0
        {
            self.game.set_sprite_state(k, 0);
            return;
        }
        let rr = self.random() & 7;
        self.set_sprite_x(
            k,
            self.sprite_x(k)
                .wrapping_add_signed(XO[j * 8 + rr as usize] as i16),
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
            self.game.set_sprite_state(k, 0);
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
                self.game.sprite(k).cel_flags() & 0x3f
                    | FLAGS[(self.game.get_u8(at::FRAME_COUNTER) >> 2 & 3) as usize],
            );
            if !self.check_damage_to_link(k) {
                self.move_xy(k);
                if self.check_tile_collision(k) == 0 {
                    return;
                }
            }
            self.game.set_sprite_main_delay(k, 127);
            self.game
                .set_sprite_cel_flags(k, self.game.sprite(k).cel_flags() & 63);
            self.sfx2(k, 0x2a)
        } else {
            if self.check_damage_from_link(k) & 1 != 0 {
                delay = delay.wrapping_sub(1);
                self.game.set_sprite_main_delay(k, delay);
                if delay == 0 {
                    self.game.set_sprite_state(k, 0)
                }
            }
            if self.game.sprite(k).main_delay() == 1 {
                self.game.set_sprite_state(k, 0)
            }
            self.game
                .set_sprite_graphics(k, G[(self.game.sprite(k).main_delay() >> 3) as usize]);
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
        if self.return_if_inactive(k) {
            return;
        }
        self.check_damage_to_link(k);
        if self.game.get_u8(at::FRAME_COUNTER) & 1 == 0 {
            self.game
                .set_sprite_cel_flags(k, self.game.sprite(k).cel_flags() ^ 0x80);
        }
        self.move_xy(k);
        if self.game.sprite(k).main_delay() == 0 && self.check_tile_collision(k) != 0 {
            self.game.set_sprite_state(k, 0);
        }
        if (k ^ self.game.get_u8(at::FRAME_COUNTER) as usize) & 3 != 0 {
            return;
        }
        for j in (0..15).rev() {
            if self.game.garnish_kind(j) == 0 {
                self.game.set_garnish_kind(j, 2);
                self.game.set_garnish_active_marker(2);
                puts_across(self, j, self.sprite_x(k));
                puts_down(self, j, self.sprite_y(k));
                self.game.set_garnish_countdown(j, 16);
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
        if self.game.sprite(k).scratch_c() == 0 {
            if self.return_if_inactive(k) {
                return;
            }
            if self.game.sprite(2).state() < 9
                && self.game.sprite(3).state() < 9
                && self.game.sprite(4).state() < 9
            {
                self.game.set_sprite_state(k, 0);
            }
            sends_ice(self, k);
            return;
        }
        self.game.set_sprite_ignore_projectile(k, 1);
        self.game.set_sprite_object_priority(k, 0x30);
        is_shown(self, k);
        if self.game.sprite(k).ai_state() == 0 {
            self.game
                .set_sprite_flags3(k, self.game.sprite(k).flags3() ^ 16);
        }
        if self.return_if_inactive(k) {
            return;
        }
        let delay = self.game.sprite(k).main_delay();
        if delay != 0 {
            if delay == 1 {
                self.game.set_sprite_state(k, 0);
            }
            self.game.set_sprite_graphics(k, (delay >> 3) + 2);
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
            if zv >= -64 {
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityZ, zv.wrapping_sub(3));
            }
            let z = self.game.sprite(k).z();
            if !(((old ^ z) as i8) < 0 && (z as i8) < 0) {
                return;
            }
            self.game.set_sprite_z(k, 0);
            if ai == 0 {
                self.game.set_sprite_state(k, 0);
                splits(self, k);
                return;
            }
        }
        self.game.set_sprite_main_delay(k, 15);
        self.game.set_sprite_cel_flags(k, 4);
        if self.game.get_u8(at::SOUND_EFFECT_1) == 0 {
            self.sfx2(k, 0x1e);
            self.game.set_sprite_graphics(k, 3);
        }
    }

    /// Flies, and breaks on what it hits.
    pub fn thrown(&mut self, k: usize) {
        if self.game.sprite(k).state() == 9 {
            if self.return_if_inactive(k) {
                return;
            }
            self.throwable_scenery_interact(k);
        }
    }
}
