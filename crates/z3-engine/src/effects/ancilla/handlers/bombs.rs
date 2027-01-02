//! Bombs, walls that burst and doors that fly apart.

use super::super::BOMB_FRAME_DELAYS;
use super::*;

/// What is drawn in each step of a blast, and of how many parts it is. The first is the bomb.
const PICTURES: [u8; 12] = [0, 1, 2, 3, 2, 3, 4, 5, 6, 7, 8, 9];
const PARTS: [u8; STEPS as usize] = [1, 4, 4, 4, 4, 4, 5, 4, 6, 6, 6];
/// The steps of a blast, and the bytes of its cels.
const STEPS: u8 = 11;
const MOST_PARTS: usize = 6;
const BYTES: u8 = (MOST_PARTS * size_of::<cel::CelEnt>()) as u8;
const COLORS: u8 = shown::bits::colors(1);
const IN_FRONT: u8 = shown::bits::LAYER | COLORS;
/// Turns of each step of lifting one.
const LIFT_TURNS: [u8; IS_CARRIED as usize] = [16, 8, 9];
/// Explosions beside each other at a wall, and how far apart.
const BLASTS: usize = 4;
/// Walls that burst at the left or right have smaller numbers than this.
const UP_OR_DOWN: u8 = 4;
/// Turns of each step of a wall that bursts.
const WALL_TURNS: u8 = 3;
/// Turns of each picture of a door that flies apart.
const DEBRIS_TURNS: u8 = 7;

/// The noise of a blast so far from the left of the screen.
fn blast_noise(screen_x: u16) -> u8 {
    side_noise(screen_x) | act::EARTH_SHAKES
}

impl<R: AncillaRuntime> Ancilla<'_, '_, R> {
    pub fn ancilla07_bomb(&mut self, k: usize) {
        self.bomb(k);
    }

    /// Exact port of `Bomb_ProjectSpeedTowardsPlayer`. Sprite slot zero is
    /// restored after the genuine cross-unit projection call.
    pub fn bomb_project_speed_towards_player(
        &mut self,
        _k: usize,
        x: u16,
        y: u16,
        velocity: u8,
    ) -> ProjectSpeed {
        let old_x = u16::from_le_bytes([
            self.game.get_u8(at::SPRITE_X_LO),
            self.game.get_u8(at::SPRITE_X_HI),
        ]);
        let old_y = u16::from_le_bytes([
            self.game.get_u8(at::SPRITE_Y_LO),
            self.game.get_u8(at::SPRITE_Y_HI),
        ]);
        let old_z = self.game.get_u8(at::SPRITE_Z);
        self.game.set_u8(at::SPRITE_X_LO, x as u8);
        self.game.set_u8(at::SPRITE_X_HI, x.to_le_bytes()[1]);
        self.game.set_u8(at::SPRITE_Y_LO, y as u8);
        self.game.set_u8(at::SPRITE_Y_HI, y.to_le_bytes()[1]);
        self.game.set_u8(at::SPRITE_Z, 0);
        let result = self
            .runtime
            .sprite_project_speed_towards_link(self.game, 0, velocity);
        self.game.set_u8(at::SPRITE_Z, old_z);
        self.game.set_u8(at::SPRITE_X_LO, old_x as u8);
        self.game.set_u8(at::SPRITE_X_HI, old_x.to_le_bytes()[1]);
        self.game.set_u8(at::SPRITE_Y_LO, old_y as u8);
        self.game.set_u8(at::SPRITE_Y_HI, old_y.to_le_bytes()[1]);
        result
    }

    pub fn bomb_check_sprite_damage(&mut self, k: usize) {
        /// Half of the box that a blast reaches.
        const REACH: u8 = 24;
        const RECOIL: u8 = 64;
        for number in 0..self.game.group_count() {
            let group = self.game.enter_group(number);
            for sprite in (0..SPRITE_CAPACITY).rev() {
                if !((sprite as u8) ^ self.game.scene().frame).is_multiple_of(TAKE_TURNS)
                    || self.game.sprite(sprite).hit_timer() != 0
                    || self.game.sprite(sprite).ignore_projectile() != 0
                {
                    continue;
                }
                if self.game.sprite(sprite).floor() != self.floor(k)
                    || self.game.sprite(sprite).state() < IS_THERE
                {
                    continue;
                }
                let hitbox = AncillaHitBox {
                    x: self.get_x(k).wrapping_sub(REACH.into()),
                    y: self
                        .get_y(k)
                        .wrapping_sub(REACH.into())
                        .wrapping_sub(u16::from(self.height(k))),
                    width: 2 * REACH,
                    height: 2 * REACH,
                };
                if !self
                    .runtime
                    .sprite_hitbox_overlaps(self.game, sprite, hitbox)
                {
                    continue;
                }
                if self.game.character_rules(sprite).armor_stages != 0
                    && !self.game.is_armored(sprite)
                {
                    continue;
                }
                self.check_damage_to_sprite(sprite, self.kind(k));
                let speed = self.project_reflexive_speed_onto_sprite(
                    sprite,
                    self.get_x(k),
                    self.get_y(k),
                    RECOIL,
                );
                self.game
                    .set_sprite_recoil_x(sprite, speed.x.wrapping_neg());
                self.game
                    .set_sprite_recoil_y(sprite, speed.y.wrapping_neg());
            }
            self.game.leave_group(group);
        }
    }

    pub fn add_bomb(&mut self, kind: u8, limit: u8) -> Option<usize> {
        /// Turns before it can sink, and of each picture of splinters.
        const FLOATS: u8 = 8;
        const X0: [i8; towards::COUNT] = [8, 8, 0, 16];
        const Y0: [i8; towards::COUNT] = [0, 24, 12, 12];
        const X1: [i8; towards::COUNT] = [8, 8, -6, 22];
        const Y1: [i8; towards::COUNT] = [4, 28, 12, 12];
        let k = self.add_ancilla(kind, limit)?;
        let bombs = self.game.amount(Amount::Bombs);
        if bombs == 0 {
            self.clear(k);
            return Some(k);
        }
        self.game.set_amount(Amount::Bombs, bombs - 1);
        if bombs == 1 {
            self.runtime.hud_refresh_icon(self.game);
        }
        self.set_state_r(k, 0);
        self.set_step(k, 0);
        self.set_item_to_link(k, 0);
        self.set_state_l(k, 0);
        self.set_arr3(k, BOMB_FRAME_DELAYS[0]);
        self.set_arr25(k, 0);
        self.set_arr26(k, DEBRIS_TURNS);
        self.set_height(k, 0);
        self.set_timer(k, FLOATS);
        let direction = usize::from(self.game.hero().facing >> 1);
        self.set_direction(k, direction as u8);
        self.set_state_t(k, 0);
        self.set_arr23(k, 0);
        self.set_arr22(k, 0);
        let collision = self.check_initial_tile_collision_class2(k);
        let (x, y) = if collision {
            (X0[direction], Y0[direction])
        } else {
            (X1[direction], Y1[direction])
        };
        self.set_xy(
            k,
            self.game.hero().x.wrapping_add(i16::from(x) as u16),
            self.game.hero().y.wrapping_add(i16::from(y) as u16),
        );
        self.game.sounds_mut().effect_a =
            frame_support::calculate_sfx_pan(self.game, self.game.hero().x) | act::PUTS_DOWN;
        Some(k)
    }

    pub fn add_super_bomb_explosion(&mut self, kind: u8, limit: u8) -> Option<usize> {
        /// The middle of the bomb.
        const DOWN: u16 = 16;
        let k = self.add_ancilla(kind, limit)?;
        self.set_state_r(k, 0);
        self.set_step(k, 0);
        self.set_arr25(k, 0);
        self.set_state_l(k, 0);
        self.set_arr3(k, BOMB_FRAME_DELAYS[1]);
        self.set_item_to_link(k, 1);
        let history = usize::from(self.game.get_u16(at::FOLLOWER_VAR2));
        let (x, y) = self.game.trail_place(history);
        self.set_xy(k, x.wrapping_add(TILE), y.wrapping_add(DOWN));
        Some(k)
    }

    pub fn add_blast_wall_fireball_from(&mut self, source: usize) {
        self.add_blast_wall_fireball(source);
    }

    /// Exact port of `AncillaAdd_BlastWall`.
    pub fn add_blast_wall(&mut self) {
        const DELTA_X: [i8; towards::COUNT] = [-16, 16, 0, 0];
        const DELTA_Y: [i8; towards::COUNT] = [0, 0, -16, 16];
        /// The blasts, down and across: of walls up or down, and at a side.
        const OFFSETS: [(i8, i8); 2 * BLASTS] = [
            (-8, 0),
            (-8, 16),
            (16, 0),
            (16, 16),
            (0, -8),
            (16, -8),
            (0, 16),
            (16, 16),
        ];
        self.set_kind(0, effect::WALL_BURSTS);
        self.set_kind(1, effect::WALL_BURSTS);
        for k in 2..effect::SLOTS {
            self.clear(k);
        }
        self.set_item_to_link(0, 0);
        self.game.hero_mut().near_effect = 0;
        self.game.hero_mut().carries = 0;
        self.game.hero_mut().keeps_facing = 0;
        self.set_state_k(0, 0);
        self.set_floor(0, self.game.hero().layer);
        self.game.set_ancilla_floor(1, self.game.hero().layer);
        self.set_floor2(0, self.game.hero().collision_layer);
        self.game
            .put(|blast: &mut WallBlast| blast.unused_mut(), [0; 2]);
        self.game
            .put(|blast: &mut WallBlast| &mut blast.delays[1], 0);
        self.game
            .put(|blast: &mut WallBlast| &mut blast.frames[1], 0);
        self.game
            .put(|blast: &mut WallBlast| &mut blast.frames[0], 1);
        self.game.hero_mut().casts_spell = 1;
        self.game
            .put(|blast: &mut WallBlast| &mut blast.delays[0], WALL_TURNS);

        let direction = usize::from(self.game.shared::<WallBlast>().direction as u8);
        self.game.put(
            |blast: &mut WallBlast| &mut blast.center_y,
            self.game
                .shared::<WallBlast>()
                .center_y
                .wrapping_add(i16::from(DELTA_X[direction]) as u16),
        );
        self.game.put(
            |blast: &mut WallBlast| &mut blast.center_x,
            self.game
                .shared::<WallBlast>()
                .center_x
                .wrapping_add(i16::from(DELTA_Y[direction]) as u16),
        );
        let mut table = if direction < usize::from(UP_OR_DOWN) {
            BLASTS
        } else {
            0
        };
        for k in (0..BLASTS).rev() {
            let (down, across) = OFFSETS[table];
            let y = self
                .game
                .shared::<WallBlast>()
                .center_y
                .wrapping_add(i16::from(down) as u16);
            let x = self
                .game
                .shared::<WallBlast>()
                .center_x
                .wrapping_add(i16::from(across) as u16);
            self.game.put(|blast: &mut WallBlast| &mut blast.y[k], y);
            self.game.put(|blast: &mut WallBlast| &mut blast.x[k], x);
            let screen_x = x.wrapping_sub(self.game.camera().back_x);
            if screen_x < HALF_ROOM {
                self.game.sounds_mut().effect_a = blast_noise(screen_x);
            }
            table += 1;
        }
    }

    /// Exact port of `AncillaAdd_DoorDebris`.
    pub fn add_door_debris(&mut self) -> Option<usize> {
        let k = self.add_ancilla(effect::DOOR_DEBRIS, 1)?;
        self.set_arr25(k, 0);
        self.set_arr26(k, DEBRIS_TURNS);
        Some(k)
    }

    /// Pictures of a door that flies apart.
    const DEBRIS_PICTURES: u8 = 4;

    pub fn door_debris_draw(&mut self, k: usize) {
        const XY: [u16; 64] = [
            4, 7, 3, 17, 8, 8, 7, 17, 11, 7, 10, 16, 16, 7, 17, 17, 20, 7, 21, 17, 16, 8, 17, 17,
            13, 7, 14, 16, 8, 7, 7, 17, 7, 4, 17, 3, 8, 8, 17, 7, 7, 11, 16, 10, 7, 16, 17, 17, 7,
            20, 17, 21, 8, 16, 17, 17, 7, 13, 16, 14, 7, 8, 17, 7,
        ];
        const CHAR_FLAGS: [u16; 32] = [
            0x205e, 0xe05e, 0xa05e, 0x605e, 0x204f, 0x204f, 0x204f, 0x204f, 0x605e, 0x605e, 0x205e,
            0xe05e, 0x604f, 0x604f, 0x604f, 0x604f, 0x205e, 0xe05e, 0xa05e, 0x605e, 0x204f, 0xe04f,
            0x204f, 0x204f, 0x605e, 0x605e, 0x205e, 0xe05e, 0x604f, 0x604f, 0x604f, 0x604f,
        ];
        self.prep_adjusted_cel_coord(k);
        let y = self.game.doors().debris_y[k].wrapping_sub(self.game.camera().back_y);
        let x = self.game.doors().debris_x[k].wrapping_sub(self.game.camera().back_x);
        let frame = usize::from(self.arr25(k))
            + usize::from(self.game.doors().debris_directions[k])
                * usize::from(Self::DEBRIS_PICTURES);
        let mut index = self.current_cel_index();
        for i in 0..2 {
            let t = frame * 2 + i;
            let [picture, flags] = CHAR_FLAGS[t].to_le_bytes();
            self.set_cel(
                index,
                x.wrapping_add(XY[t * 2 + 1]),
                y.wrapping_add(XY[t * 2]),
                picture,
                (flags & shown::bits::TURNS) | self.layer_bits(),
                0,
            );
            index = self.allocate_cel_from_custom_region(index + 1);
        }
    }

    pub fn door_debris(&mut self, k: usize) {
        self.door_debris_draw(k);
        let countdown = self.arr26(k).wrapping_sub(1);
        self.set_arr26(k, countdown);
        if (countdown as i8) < 0 {
            self.set_arr26(k, DEBRIS_TURNS);
            let frame = self.arr25(k).wrapping_add(1);
            self.set_arr25(k, frame);
            if frame == Self::DEBRIS_PICTURES {
                self.clear(k);
            }
        }
    }

    pub fn big_bomb_explosion(&mut self, k: usize) {
        /// The smaller blasts of it.
        const COUNT: usize = 9;
        /// It opens what it can in this step.
        const OPENS: u8 = 3;
        const X: [i8; COUNT] = [0, -16, 0, 16, -24, 24, -16, 0, 16];
        const Y: [i8; COUNT] = [0, -16, -24, -16, 0, 0, 16, 24, 16];
        if self.game.scene().step == 0 {
            let timer = self.arr3(k).wrapping_sub(1);
            self.set_arr3(k, timer);
            if timer == 0 {
                let state = self.item_to_link(k).wrapping_add(1);
                self.set_item_to_link(k, state);
                if state == 2 {
                    self.sfx2_pan(k, act::EARTH_SHAKES);
                }
                if state == STEPS {
                    self.clear(k);
                    return;
                }
                self.set_arr3(k, BOMB_FRAME_DELAYS[usize::from(state)]);
            }
        }
        self.game.drawing_mut().priority = shown::LAYER;
        let state = usize::from(self.item_to_link(k));
        let count = usize::from(PARTS[state]);
        let frame = usize::from(PICTURES[state]) * MOST_PARTS;
        self.set_step(k, (frame * 2) as u8);
        let mut drawn = 0;
        for i in (0..COUNT).rev() {
            let x = self
                .get_x(k)
                .wrapping_add(i16::from(X[i]) as u16)
                .wrapping_sub(self.game.camera().back_x);
            let y = self
                .get_y(k)
                .wrapping_add(i16::from(Y[i]) as u16)
                .wrapping_sub(self.game.camera().back_y);
            if x < HALF_ROOM && y < HALF_ROOM {
                self.allocate_cel_from_region_a_d_f(frame * 2, BYTES);
                let start = self.current_cel_index() + drawn;
                let end = self.draw_explosion(start, frame, 0, count, IN_FRONT, (x, y));
                drawn += end - start;
            }
        }
        if self.item_to_link(k) == OPENS && self.arr3(k) == 1 {
            let features = self.game.settings().features;
            let old = if features & FEATURE_MISC_BUG_FIXES != 0 {
                self.game.companion().kind
            } else {
                0
            };
            let bomb = self.game.quest().exploding_follower();
            self.game.companion_mut().kind = bomb;
            self.runtime
                .bomb_check_for_destructibles(self.game, self.get_x(k), self.get_y(k), 0);
            self.game.companion_mut().kind = old;
        }
    }

    pub(super) fn bomb_get_displacement_from_link(&self, k: usize) -> usize {
        /// The middle of the hero.
        const DOWN: u16 = 12;
        /// Distances are counted in steps of so many dots, up to a number.
        const STEP: u16 = 4;
        const STEPS: u16 = 64;
        let x = self
            .game
            .hero()
            .x
            .wrapping_add(TILE)
            .wrapping_sub(self.get_x(k));
        let y = self
            .game
            .hero()
            .y
            .wrapping_add(DOWN)
            .wrapping_sub(self.get_y(k));
        usize::from(
            (x.cast_signed()
                .unsigned_abs()
                .wrapping_add(y.cast_signed().unsigned_abs())
                / STEP)
                % STEPS,
        )
    }

    pub(super) fn apply_conveyor(&mut self, k: usize) {
        const X_VEL: [i8; towards::COUNT] = [0, 0, -8, 8];
        const Y_VEL: [i8; towards::COUNT] = [-8, 8, 0, 0];
        let belt = usize::from(self.tile_attribute(k) - ground::BELTS);
        self.set_y_velocity(k, Y_VEL[belt] as u8);
        self.set_x_velocity(k, X_VEL[belt] as u8);
        self.move_y(k);
        self.move_x(k);
    }

    pub(super) fn bomb_check_sprite_and_player_damage(&mut self, k: usize) {
        /// Distances from which it throws the hero back.
        const BANDS: usize = 16;
        /// The step from which it hurts no more.
        const IS_OVER: u8 = 9;
        /// Half of its box, and the box of the hero.
        const REACH: u8 = 16;
        const WIDE: u8 = 16;
        const TALL: u8 = 24;
        /// Where it throws from, as it was first.
        const ACROSS: u16 = 8;
        const DOWN: u16 = 12;
        const SPEED: [u8; BANDS] = [
            32, 32, 32, 32, 32, 32, 28, 28, 28, 28, 28, 28, 24, 24, 24, 24,
        ];
        const Z_VEL: [u8; BANDS] = [16, 16, 16, 16, 16, 16, 12, 12, 12, 12, 8, 8, 8, 8, 8, 8];
        const DELAY: [u8; BANDS] = [
            32, 32, 32, 32, 32, 32, 24, 24, 24, 24, 24, 24, 16, 16, 16, 16,
        ];
        const DAMAGE: [u8; 3] = [8, 4, 2];
        let state = self.item_to_link(k);
        if state == 0 || state >= IS_OVER {
            return;
        }
        self.bomb_check_sprite_damage(k);
        if self.game.hero().untouchable != 0 {
            if self.is_near_hero(k) && self.is_overhead() {
                self.game.hero_mut().carries &= !OVERHEAD;
                self.game.hero_mut().keeps_facing = 0;
            }
            return;
        }
        if self.game.hero().recoil != 0
            || self.game.hero().knocked_back_for != 0
            || self.floor(k) != self.game.hero().layer
        {
            return;
        }
        let link_x = self.game.hero().x;
        let link_y = self.game.hero().y;
        let bomb_x = self.get_x(k).wrapping_sub(REACH.into());
        let bomb_y = self.get_y(k).wrapping_sub(REACH.into());
        fn axis(a: u16, a_size: u8, b: u16, b_size: u8) -> bool {
            const BYTE: i32 = 1 << u8::BITS;
            let [a_low, a_high] = a.to_le_bytes();
            let [b_low, b_high] = b.to_le_bytes();
            if a_high == BELOW_ZERO || b_high == BELOW_ZERO {
                return false;
            }
            let mut t = i32::from(b_low) - i32::from(a_low);
            let extent = (t + i32::from(b_size)) as u8;
            let page = b_high.wrapping_sub(a_high).wrapping_sub(u8::from(t < 0));
            t = i32::from(page) + (t.rem_euclid(BYTE) + BYTE / 2) / BYTE;
            if t % BYTE != 0 {
                return t >= BYTE;
            }
            a_size.wrapping_add(b_size) >= extent
        }
        if !axis(link_x, WIDE, bomb_x, 2 * REACH) || !axis(link_y, TALL, bomb_y, 2 * REACH) {
            return;
        }
        let x = self.get_x(k).wrapping_sub(ACROSS);
        let y = self.get_y(k).wrapping_sub(DOWN);
        let displacement = self.bomb_get_displacement_from_link(k);
        let speed = self.bomb_project_speed_towards_player(k, x, y, SPEED[displacement]);
        if self.game.hero().blinks_for != 0 || self.game.menu().is_blocked == 2 {
            return;
        }
        self.game.hero_mut().speed_x = speed.x.cast_signed();
        self.game.hero_mut().speed_y = speed.y.cast_signed();
        self.game.hero_mut().speed_z = Z_VEL[displacement].cast_signed();
        self.game.hero_mut().recoil_speed_z = Z_VEL[displacement];
        self.game.hero_mut().knocked_back_for = DELAY[displacement];
        self.game.hero_mut().recoil = recoil::THROWN_BACK;
        self.game.hero_mut().blinks_for = SAFE_FOR;
        if self.game.room().progress & RULER_GONE == 0 {
            self.game.hero_mut().damage = DAMAGE[usize::from(self.game.pack().armor)];
        }
    }

    pub(super) fn latch_altitude_above_link(&mut self, k: usize) {
        const HIGH: u8 = 17;
        self.set_height(k, HIGH);
        self.set_y(k, self.get_y(k).wrapping_add(HIGH.into()));
        self.set_object_priority(k, 0);
    }

    pub(super) fn latch_link_coordinates(&mut self, k: usize, phase: usize) {
        /// Places for the phases of lifting, and the one overhead, each way.
        const PLACES: usize = (IS_CARRIED as usize) * towards::COUNT;
        const X: [i8; PLACES] = [8, 8, -4, 20, 8, 8, 8, 8, 8, 8, 8, 8];
        const Y: [i8; PLACES] = [16, 8, 4, 4, 8, 2, -1, -1, 2, 2, -1, -1];
        let i = phase * towards::COUNT + usize::from(self.game.hero().facing >> 1);
        self.set_xy(
            k,
            self.game.hero().x.wrapping_add(i16::from(X[i]) as u16),
            self.game.hero().y.wrapping_add(i16::from(Y[i]) as u16),
        );
    }

    pub(super) fn latch_carried_position(&mut self, k: usize) {
        const DOWN: u16 = 18;
        const Y: [i8; RUN_PICTURES as usize] = [-2, -1, 0, -2, -1, 0];
        self.game.hero_mut().gait = gait::SLOWED;
        self.set_floor(k, self.game.hero().layer);
        self.set_floor2(k, self.game.hero().collision_layer);
        let mut z = self.game.hero().z;
        if z == Hero::ON_GROUND {
            z = 0;
        }
        self.set_xy(
            k,
            self.game.hero().x.wrapping_add(TILE),
            self.game
                .hero()
                .y
                .wrapping_sub(z)
                .wrapping_add(DOWN)
                .wrapping_add(i16::from(Y[usize::from(self.game.hero().pose_step)]) as u16),
        );
    }

    pub(super) fn latch_y_coord_to_z(&mut self, k: usize) -> u16 {
        let y = self.get_y(k);
        let z = self.height(k) as i8;
        if self.direction(k) == towards::DOWN && z != -1 {
            self.set_y(k, y.wrapping_sub(i16::from(z) as u16));
        }
        y
    }

    pub(super) fn clear_pickup_item_and_check(&mut self, k: usize) {
        /// So near, the hero may look elsewhere.
        const NEAR_DOWN: u16 = 16;
        const NEAR_ACROSS: u16 = 12;
        const TURNS: u8 = LIFT_TURNS[0];
        self.game.hero_mut().near_effect = 0;
        if self.item_to_link(k) != 0
            || self.game.hero().carries != 0
            || self.floor(k) != self.game.hero().layer
        {
            return;
        }
        let Some(collision) = self.check_link_collision(k, near::BLAST) else {
            return;
        };
        if collision.r8 >= NEAR_DOWN || collision.r10 >= NEAR_ACROSS {
            let facing = if collision.r8 >= collision.r10 {
                if (collision.r4 as i16) < 0 {
                    towards::DOWN
                } else {
                    towards::UP
                }
            } else if (collision.r6 as i16) < 0 {
                towards::RIGHT
            } else {
                towards::LEFT
            };
            if facing * 2 != self.game.hero().facing {
                return;
            }
        }
        self.game.hero_mut().near_effect = (k + 1) as u8;
        self.set_state_k(k, 0);
        self.set_aux_timer(k, TURNS);
        self.set_state_l(k, 0);
        self.set_height(k, 0);
    }

    pub(super) fn handle_lift_logic(&mut self, k: usize) {
        /// How often it bounces, and the speed up of each.
        const BOUNCES: u8 = 3;
        const BOUNCE: u8 = 24;
        const LATER_BOUNCE: u8 = 16;
        /// It is carried for as long as the hero likes.
        const FOREVER: u8 = 0xfe;
        if self.state_r(k) != 0 {
            if self.item_to_link(k) != 0 {
                return;
            }
            if self.state_k(k) == IS_CARRIED {
                self.set_z_velocity(k, self.z_velocity(k).wrapping_sub(2));
                self.move_z(k);
                let z = self.height(k);
                if z != 0 && z < NEAR_GROUND {
                    return;
                }
                self.set_height(k, 0);
                let bounce = self.state_r(k).wrapping_add(1);
                self.set_state_r(k, bounce);
                if bounce != BOUNCES {
                    self.set_z_velocity(k, BOUNCE);
                    return;
                }
                self.set_state_k(k, 0);
            }
            self.set_state_r(k, 0);
            self.game.hero_mut().gait = 0;
            return;
        }
        if self.state_l(k) == 0 {
            if self.game.hero().near_effect == 0 {
                self.clear_pickup_item_and_check(k);
                return;
            }
            if usize::from(self.game.hero().near_effect) != k + 1 {
                return;
            }
            if (self.game.hero().untouchable == 0 && self.game.hero().knocked_back_for != 0)
                || self.game.hero().bird_came_indoors != 0
                || self.game.hero().recoil == recoil::THROWN_BACK
            {
                self.set_state_r(k, 1);
                self.set_z_velocity(k, 0);
                self.game.hero_mut().near_effect = 0;
                self.set_arr4(k, 0);
                self.handle_lift_logic(k);
                return;
            }
            if self.game.hero().carries & OVERHEAD == 0 {
                self.clear_pickup_item_and_check(k);
                return;
            }
            let mut phase = self.state_k(k);
            if self.game.hero().lift_state != 2
                && self.game.hero().near_effect != 0
                && phase != IS_CARRIED
            {
                if phase == 0 && self.aux_timer(k) == LIFT_TURNS[0] {
                    self.sfx2_pan(k, act::LIFTS);
                }
                let timer = self.aux_timer(k).wrapping_sub(1);
                self.set_aux_timer(k, timer);
                if (timer as i8) < 0 {
                    phase += 1;
                    self.set_state_k(k, phase);
                    self.set_aux_timer(
                        k,
                        LIFT_TURNS
                            .get(usize::from(phase))
                            .copied()
                            .unwrap_or(FOREVER),
                    );
                    if phase == IS_CARRIED {
                        self.latch_altitude_above_link(k);
                        return;
                    }
                }
                self.latch_link_coordinates(k, phase.into());
                return;
            }
            if phase != IS_CARRIED {
                return;
            }
            if self.game.hero().lift_state != 2
                && (self.game.scene().step != 0
                    || (self.game.buttons().pressed_more | self.game.buttons().pressed)
                        & button::ACT
                        == 0)
            {
                if self.item_to_link(k) != 0 {
                    return;
                }
                if self.game.hero().pit_state >= 2 {
                    self.game.hero_mut().gait = 0;
                    if self.is_near_hero(k) {
                        self.game.hero_mut().near_effect = 0;
                        self.clear(k);
                    }
                    return;
                }
                if (self.game.hero().in_deep_water | self.game.hero().looks_like_bunny) == 0 {
                    self.latch_carried_position(k);
                    return;
                }
                self.game.hero_mut().carries = 0;
            }
            const Y_VEL: [i8; towards::COUNT] = [-32, 32, 0, 0];
            const X_VEL: [i8; towards::COUNT] = [0, 0, -32, 32];
            let direction = usize::from(self.game.hero().facing >> 1);
            self.set_direction(k, direction as u8);
            self.set_z_velocity(k, BOUNCE);
            self.set_y_velocity(k, Y_VEL[direction] as u8);
            self.set_x_velocity(k, X_VEL[direction] as u8);
            self.game.hero_mut().lift_state = 2;
            self.set_state_l(k, 1);
            self.game.hero_mut().near_effect = 0;
            self.set_arr4(k, 0);
            self.set_state_k(k, 0);
            self.set_object_priority(k, 0);
            self.sfx3_pan(k, noise::THROWS);
        }
        if self.item_to_link(k) == 0 {
            self.set_z_velocity(k, self.z_velocity(k).wrapping_sub(2));
            self.move_y(k);
            self.move_x(k);
            let old_z = self.height(k);
            self.move_z(k);
            let z = self.height(k);
            if self.arr4(k) != 0 && self.direction(k) == towards::DOWN && (z as i8) >= 0 {
                self.set_y(
                    k,
                    self.get_y(k)
                        .wrapping_add(i16::from(z.wrapping_sub(old_z) as i8) as u16),
                );
            }
            if (z as i8) >= 0 || z == ON_GROUND {
                return;
            }
            self.set_height(k, 0);
            self.sfx2_pan(k, act::LANDS);
            let bounce = self.state_l(k).wrapping_add(1);
            self.set_state_l(k, bounce);
            if bounce != BOUNCES {
                self.set_y_velocity(k, ((self.y_velocity(k) as i8) / 2) as u8);
                self.set_x_velocity(k, ((self.x_velocity(k) as i8) / 2) as u8);
                self.set_z_velocity(k, LATER_BOUNCE);
                self.set_arr4(k, 0);
            } else {
                self.set_height(k, 0);
                self.set_state_l(k, 0);
                self.set_arr4(k, 0);
                self.game.hero_mut().gait = 0;
                self.set_y_velocity(k, 0);
                self.set_x_velocity(k, 0);
                self.set_z_velocity(k, 0);
                if self.state_t(k) != 0 {
                    self.set_floor(k, self.state_t(k));
                    self.set_state_t(k, 0);
                }
            }
        }
    }

    pub fn draw_shadow(&mut self, index: usize, kind: usize, mut x: u16, y: u16, palette: u8) {
        /// The small one is in the middle.
        const IN_MIDDLE: u16 = 4;
        const CHAR: [u8; 2 * shadow::COUNT] = [
            0x6c, 0x6c, 0x28, 0x28, 0x38, 0xff, 0xc8, 0xc8, 0xd8, 0xd8, 0xd9, 0xd9, 0xda, 0xda,
        ];
        const FLAGS: [u8; 2 * shadow::COUNT] = [
            0x28, 0x68, 0x28, 0x68, 0x28, 0xff, 0x22, 0x22, 0x24, 0x64, 0x24, 0x64, 0x24, 0x64,
        ];
        if kind == shadow::SMALL {
            x = x.wrapping_add(IN_MIDDLE);
        }
        self.set_cel_safe(
            index,
            x,
            y,
            CHAR[kind * 2],
            (FLAGS[kind * 2] & !shown::bits::LAYER) | palette,
            0,
        );
        if CHAR[kind * 2 + 1] != NO_PICTURE {
            self.set_cel_safe(
                index + 1,
                x.wrapping_add(TILE),
                y,
                CHAR[kind * 2 + 1],
                (FLAGS[kind * 2 + 1] & !shown::bits::LAYER) | palette,
                0,
            );
        }
    }

    pub(super) fn bomb_check_underside_sprite_status(
        &mut self,
        k: usize,
        position: &mut (u16, u16),
    ) -> Option<usize> {
        /// Turns of each picture of the water around it.
        const RIPPLE_TURNS: u8 = 3;
        const RIPPLES: u8 = 3;
        /// Nothing is heard of these while it lies in water.
        const DROWNED: [u8; 2] = [0x0b, 0x21];
        const WATER: u8 = 0x28;
        if self.item_to_link(k) != 0 {
            return None;
        }
        let mut shadow = shadow::LARGE;
        if self.tile_attribute(k) == ground::SHALLOW_WATER {
            let timer = self.arr22(k).wrapping_sub(1);
            self.set_arr22(k, timer);
            if (timer as i8) < 0 {
                self.set_arr22(k, RIPPLE_TURNS);
                let mut frame = self.arr23(k).wrapping_add(1);
                if frame == RIPPLES {
                    frame = 0;
                }
                self.set_arr23(k, frame);
            }
            shadow = usize::from(self.arr23(k) + shadow::IN_WATER);
            if DROWNED.contains(&(self.game.sounds().ambient & act::WHICH)) {
                let x = self.get_x(k).wrapping_sub(self.game.camera().back_x);
                let pan = if x < HALF_ROOM / 2 {
                    noise::LEFT
                } else if x < HALF_ROOM {
                    0
                } else {
                    noise::RIGHT
                };
                self.game.sounds_mut().ambient = pan | WATER;
            }
        } else if self.tile_attribute(k) == ground::GRASS {
            shadow = shadow::IN_GRASS;
        }
        let z = self.height(k);
        if (2..NEAR_GROUND).contains(&z) {
            shadow = shadow::SMALL;
        }
        if self.is_near_hero(k) && self.is_overhead() {
            return None;
        }
        position.1 = position
            .1
            .wrapping_add(i16::from(z as i8) as u16)
            .wrapping_add(2);
        position.0 = position.0.wrapping_sub(TILE);
        Some(shadow)
    }

    pub fn bomb_draw(&mut self, k: usize) {
        /// Before it bursts, it flashes.
        const FLASHES: u8 = 0x20;
        const BLUE: u8 = shown::bits::colors(2);
        const BOMB_BYTES: u8 = 12;
        let mut position = self.prep_adjusted_cel_coord(k);
        let z = self.height(k) as i8;
        if z != 0 && z != -1 && self.state_k(k) != IS_CARRIED && self.object_priority(k) != 0 {
            self.game.drawing_mut().priority = shown::LAYER;
        }
        position.1 = position.1.wrapping_sub(i16::from(z) as u16);
        let state = usize::from(self.item_to_link(k));
        let frame = usize::from(PICTURES[state]) * MOST_PARTS;
        let mut palette = COLORS;
        if state == 0 {
            palette = if self.arr3(k) < FLASHES {
                self.arr3(k) & shown::bits::COLORS
            } else {
                BLUE
            };
            if self.state_l(k) == 0
                && (self.game.character_rules(0).huge || self.is_near_hero(k))
                && (!self.is_overhead()
                    || self.state_k(k) != IS_CARRIED && self.game.hero().facing == faces::UP)
            {
                self.runtime.allocate_cel_region(
                    self.game,
                    if self.game.drawing().sorts == 0 {
                        b'B'
                    } else {
                        b'E'
                    },
                    BOMB_BYTES,
                );
            } else if self.game.drawing().sorts != 0
                && self.floor(k) != 0
                && (self.state_l(k) != 0 || self.is_near_hero(k) && self.is_overhead())
            {
                cel::CelPointers::for_cursor(cel::CelCursor::from_index(IN_FRONT_AT))
                    .publish_entry_first(self.game);
            }
        }
        let original = self.current_cel_index();
        let count = usize::from(PARTS[state]);
        let underwater = state == 0
            && matches!(
                self.tile_attribute(k),
                ground::SHALLOW_WATER | ground::GRASS
            );
        let explosion_index = original + if underwater { 2 } else { 0 };
        self.draw_explosion(explosion_index, frame, 0, count, palette, position);
        let shadow_index = explosion_index + count;
        if let Some(shadow) = self.bomb_check_underside_sprite_status(k, &mut position) {
            let shadow_index = if shadow_index != original + 1 {
                original
            } else {
                shadow_index
            };
            self.draw_shadow(
                shadow_index,
                shadow,
                position.0,
                position.1,
                self.layer_bits(),
            );
        }
    }

    /// What a wall leaves of the speed of a bomb. One thrown down keeps more of it.
    pub(super) fn bounce_off_wall(&mut self, k: usize) {
        const DOWN: i8 = 16;
        const ELSE: i8 = 4;
        let back = |speed: u8, left: i8| match speed.cast_signed() {
            0 => 0,
            1.. => -left,
            _ => left,
        };
        self.set_arr4(k, 1);
        let down = if self.direction(k) == towards::DOWN {
            DOWN
        } else {
            ELSE
        };
        self.set_y_velocity(k, back(self.y_velocity(k), down).cast_unsigned());
        self.set_x_velocity(k, back(self.x_velocity(k), ELSE).cast_unsigned());
    }

    pub fn bomb(&mut self, k: usize) {
        /// It falls off a wall with this speed.
        const FALLS: i8 = -4;
        /// Pits that one cannot fall into.
        const NO_HOLES: [u8; 2] = [0xb6, 0xbc];
        /// Where it sinks, above where it lies.
        const SINKS_ABOVE: u16 = 24;
        /// It opens what it can in this step.
        const OPENS: u8 = 7;
        if self.game.scene().step != 0 {
            if matches!(
                self.game.scene().step,
                busy::TAKES_STEPS_NORTH | busy::TAKES_STEPS_SOUTH
            ) {
                self.handle_lift_logic(k);
            } else if self.is_near_hero(k) && self.state_k(k) != 0 {
                if self.state_k(k) != IS_CARRIED {
                    self.latch_link_coordinates(k, IS_CARRIED.into());
                    self.latch_altitude_above_link(k);
                    self.set_state_k(k, IS_CARRIED);
                }
                self.latch_carried_position(k);
            }
            self.bomb_draw(k);
            return;
        }
        self.handle_lift_logic(k);
        let mut old_y = self.latch_y_coord_to_z(k);
        let old_direction = self.direction(k);
        let old_priority = self.object_priority(k);
        self.set_object_priority(k, 0);
        let mut collision = self.check_tile_collision_class2(k);
        if self.game.scene().indoors != 0
            && self.state_l(k) != 0
            && self.tile_attribute(k) == ground::ENTERS_WATER
        {
            self.set_state_t(k, 1);
        }
        if collision && (!self.is_overhead() || self.game.hero().lift_state != 0) {
            if old_priority == 0 && self.arr4(k) == 0 {
                self.bounce_off_wall(k);
                if self.direction(k) == towards::DOWN && self.height(k) != 0 {
                    self.set_y_velocity(k, FALLS.cast_unsigned());
                    self.set_state_l(k, 2);
                }
            }
        } else if !(self.is_near_hero(k) && self.is_overhead())
            && matches!(self.height(k), 0 | ON_GROUND)
        {
            self.set_direction(k, UNDER);
            let priority = self.object_priority(k);
            self.check_tile_collision(k);
            self.set_object_priority(k, priority);
            let attribute = self.tile_attribute(k);
            if attribute == ground::STAIR_LANDING {
                collision = true;
                if old_priority == 0 && self.arr4(k) == 0 {
                    self.bounce_off_wall(k);
                }
            } else if matches!(attribute, ground::MOVING_FLOOR | ground::ENTERS_WATER) {
                if self.game.room().collision != floors::FLOOR_MOVES {
                    if self.floor(k) == 0 && !matches!(self.height(k), 0 | ON_GROUND) {
                        self.set_floor(k, 1);
                    }
                } else {
                    old_y = self.get_y(k).wrapping_add(self.game.room().floor_speed_y);
                    self.set_x(
                        k,
                        self.get_x(k).wrapping_add(self.game.room().floor_speed_x),
                    );
                }
            } else if attribute == ground::PIT
                || attribute & ground::GROUP == ground::HOLES && !NO_HOLES.contains(&attribute)
            {
                if !self.is_overhead() {
                    if self.is_near_hero(k) {
                        self.game.hero_mut().near_effect = 0;
                    }
                    if self.timer(k) == 0 {
                        self.clear(k);
                        return;
                    }
                }
            } else if attribute == ground::DEEP_WATER {
                if self.is_near_hero(k) {
                    self.game.hero_mut().near_effect = 0;
                }
                if self.timer(k) == 0 {
                    self.set_y(k, self.get_y(k).wrapping_sub(SINKS_ABOVE));
                    self.transmute_to_splash(k);
                    return;
                }
            } else if (ground::BELTS..=ground::LAST_BELT).contains(&attribute) {
                self.apply_conveyor(k);
                old_y = self.get_y(k);
            } else {
                self.set_timer(k, if self.state_l(k) != 0 { 0 } else { 2 });
            }
        }
        let _ = collision;
        self.set_y(k, old_y);
        self.set_direction(k, old_direction);
        self.set_object_priority(k, self.object_priority(k) | old_priority);
        self.bomb_check_sprite_and_player_damage(k);
        let timer = self.arr3(k).wrapping_sub(1);
        self.set_arr3(k, timer);
        if timer == 0 {
            let state = self.item_to_link(k).wrapping_add(1);
            self.set_item_to_link(k, state);
            if state == 1 {
                self.sfx2_pan(k, act::EARTH_SHAKES);
                if self.is_near_hero(k) {
                    self.game.hero_mut().near_effect = 0;
                    if self.is_overhead() {
                        self.game.hero_mut().carries = 0;
                        self.game.hero_mut().keeps_facing = 0;
                    }
                }
            }
            if state == STEPS {
                self.set_kind(
                    k,
                    if self.step(k) != 0 {
                        effect::DOOR_DEBRIS
                    } else {
                        0
                    },
                );
                return;
            }
            self.set_arr3(k, BOMB_FRAME_DELAYS[usize::from(state)]);
        }
        if self.item_to_link(k) == OPENS && self.arr3(k) == 2 {
            self.game.doors_mut().debris_x[k] = 0;
            self.runtime
                .bomb_check_for_destructibles(self.game, self.get_x(k), self.get_y(k), k);
            if self.game.doors().debris_x[k] != 0 {
                self.set_step(k, 1);
            }
        }
        self.bomb_draw(k);
    }

    pub(super) fn draw_explosion(
        &mut self,
        mut index: usize,
        mut frame: usize,
        mut item: usize,
        item_end: usize,
        palette: u8,
        position: (u16, u16),
    ) -> usize {
        const XY: [i8; 108] = [
            -8, -8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, -8, -8, -8, 0, 0, -8, 0, 0, 0, 0, 0, 0, -16, -16,
            -16, 0, 0, -16, 0, 0, 0, 0, 0, 0, -16, -16, -16, 0, 0, -16, 0, 0, 0, 0, 0, 0, -8, -8,
            -21, -22, -21, 8, 9, -22, 9, 8, 0, 0, -6, -15, 0, -1, -16, -2, -8, -7, 0, 0, 0, 0, -9,
            -4, -21, -5, -12, -18, -11, 7, 0, -15, 4, -2, -9, -4, -22, -5, -13, -20, -11, 8, 1,
            -16, 5, -2, -20, 4, -12, -19, -9, 16, -5, -2, 2, -9, 10, 6,
        ];
        let (x, y) = position;
        const CHAR_FLAGS: [u8; 108] = [
            0x6e, 0x26, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x8c, 0x22,
            0x8c, 0x62, 0x8c, 0xa2, 0x8c, 0xe2, 0xff, 0xff, 0xff, 0xff, 0x84, 0x22, 0x84, 0x62,
            0x84, 0xa2, 0x84, 0xe2, 0xff, 0xff, 0xff, 0xff, 0x88, 0x22, 0x88, 0x62, 0x88, 0xa2,
            0x88, 0xe2, 0xff, 0xff, 0xff, 0xff, 0x86, 0x22, 0x88, 0x22, 0x88, 0x62, 0x88, 0xa2,
            0x88, 0xe2, 0xff, 0xff, 0x86, 0x22, 0x86, 0x62, 0x86, 0xe2, 0x86, 0xe2, 0xff, 0xff,
            0xff, 0xff, 0x86, 0xe2, 0x86, 0x22, 0x86, 0x22, 0x86, 0x62, 0x86, 0xa2, 0x86, 0xa2,
            0x8a, 0xa2, 0x8a, 0x62, 0x8a, 0x22, 0x8a, 0x62, 0x8a, 0x62, 0x8a, 0xe2, 0x9b, 0x22,
            0x9b, 0xa2, 0x9b, 0x62, 0x9b, 0xe2, 0x9b, 0xa2, 0x9b, 0x22,
        ];
        const EXT: [u8; 54] = [
            2, 1, 1, 1, 1, 1, 0, 0, 0, 0, 1, 1, 2, 2, 2, 2, 1, 1, 2, 2, 2, 2, 1, 1, 2, 2, 2, 2, 2,
            1, 2, 2, 2, 2, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 0, 0, 0, 0, 0, 0,
        ];
        let base_frame = frame;
        loop {
            if CHAR_FLAGS[frame * 2] != NO_PICTURE {
                let i = item + base_frame;
                self.set_cel_safe(
                    index,
                    x.wrapping_add(i16::from(XY[i * 2 + 1]) as u16),
                    y.wrapping_add(i16::from(XY[i * 2]) as u16),
                    CHAR_FLAGS[frame * 2],
                    (CHAR_FLAGS[frame * 2 + 1] & !(shown::bits::LAYER | shown::bits::COLORS))
                        | self.layer_bits()
                        | palette,
                    EXT[frame],
                );
                index += 1;
            }
            frame += 1;
            item += 1;
            if item == item_end {
                break;
            }
        }
        index
    }

    pub(super) fn add_blast_wall_fireball(&mut self, source_offset: usize) {
        /// Ways that they fly, and for how long.
        const WAYS: usize = 16;
        const TURNS: u8 = 16;
        /// The middle of a blast.
        const ACROSS: u16 = 16;
        const XY: [i8; 2 * WAYS] = [
            -64, 0, -22, 42, -38, 38, -42, 22, 0, 64, 22, 42, 38, 38, 42, 22, 64, 0, 22, -42, 38,
            -38, 42, -22, 0, -64, -22, -42, -38, -38, -42, -22,
        ];
        for k in (effect::COUNT..=ANCILLA_COUNT).rev() {
            if self.kind(k) == 0 {
                self.set_kind(k, effect::WALL_FIREBALL);
                self.set_floor(k, self.game.hero().layer);
                self.game
                    .put(|blast: &mut WallBlast| &mut blast.fire_times[k], TURNS);
                let j = usize::from(self.game.scene().frame) % WAYS;
                self.set_y_velocity(k, XY[j * 2] as u8);
                self.set_x_velocity(k, XY[j * 2 + 1] as u8);
                let (x, y) = self.blast_place(source_offset);
                self.set_xy(k, x.wrapping_add(ACROSS), y.wrapping_add(TILE));
                return;
            }
        }
    }

    /// A wall blast has two groups of four, which [`WallBlast`] holds. The group
    /// is the slot of an effect, though, and the original goes past them.
    pub(super) fn blast_frame(&self, group: usize) -> u8 {
        self.game.get_u8(at::BLASTWALL_VAR5.unbounded() + group)
    }

    pub(super) fn set_blast_frame(&mut self, group: usize, frame: u8) {
        let place = at::BLASTWALL_VAR5.unbounded() + group;
        self.game.set_u8(place, frame);
    }

    pub(super) fn blast_delay(&self, group: usize) -> u8 {
        self.game.get_u8(at::BLASTWALL_VAR6.unbounded() + group)
    }

    pub(super) fn set_blast_delay(&mut self, group: usize, delay: u8) {
        let place = at::BLASTWALL_VAR6.unbounded() + group;
        self.game.set_u8(place, delay);
    }

    /// Where a blast is, across and down.
    pub(super) fn blast_place(&self, blast: usize) -> (u16, u16) {
        let side = |first: Field| self.game.get_u16(first.unbounded() + blast * 2);
        (side(at::BLASTWALL_VAR11), side(at::BLASTWALL_VAR10))
    }

    pub(super) fn draw_blast_wall_blast(&mut self, k: usize, x: u16, y: u16) {
        self.game.drawing_mut().priority = shown::LAYER;
        self.runtime.allocate_cel_region(
            self.game,
            if self.game.drawing().sorts != 0 {
                b'D'
            } else {
                b'A'
            },
            BYTES,
        );
        let state = usize::from(self.blast_frame(k));
        self.draw_explosion(
            self.current_cel_index(),
            usize::from(PICTURES[state]) * MOST_PARTS,
            0,
            usize::from(PARTS[state]),
            IN_FRONT,
            (
                x.wrapping_sub(self.game.camera().back_x),
                y.wrapping_sub(self.game.camera().back_y),
            ),
        );
    }

    pub fn blast_wall_explosion(&mut self, mut k: usize) {
        /// The two groups of blasts take turns until the wall is open.
        const GROUPS: u8 = 6;
        /// The step of one at which the other begins, and the last with fire.
        const NEXT: u8 = 6;
        const HAS_FIRE: core::ops::Range<u8> = 1..9;
        /// How much farther out each group is.
        const STRIDE: i16 = 13;
        if self.game.scene().step == 0 {
            if self.blast_frame(k) != 0 {
                let delay = self.blast_delay(k).wrapping_sub(1);
                self.set_blast_delay(k, delay);
                if delay == 0 {
                    let state = self.blast_frame(k).wrapping_add(1);
                    self.set_blast_frame(k, state);
                    if HAS_FIRE.contains(&state) {
                        self.add_blast_wall_fireball(k * BLASTS);
                    }
                    if state == STEPS {
                        self.set_blast_frame(k, 0);
                        self.set_blast_delay(k, 0);
                    } else {
                        self.set_blast_delay(k, WALL_TURNS);
                    }
                }
            } else {
                k ^= 1;
                if self.blast_frame(k) == NEXT
                    && self.blast_delay(k) == 2
                    && self.item_to_link(0).wrapping_add(1) <= GROUPS
                {
                    self.set_item_to_link(0, self.item_to_link(0).wrapping_add(1));
                    self.set_blast_frame(k, 1);
                    self.set_blast_delay(k, WALL_TURNS);
                    for i in (0..BLASTS).rev() {
                        let vertical =
                            (self.game.shared::<WallBlast>().direction as u8) < UP_OR_DOWN;
                        let delta = if i & 2 != 0 { -STRIDE } else { STRIDE };
                        let j = k * BLASTS + i;
                        let side = if vertical {
                            at::BLASTWALL_VAR11
                        } else {
                            at::BLASTWALL_VAR10
                        };
                        let side = side.unbounded() + j * 2;
                        let moved = self.game.get_u16(side).wrapping_add_signed(delta);
                        self.game.set_u16(side, moved);
                        let (x, _) = self.blast_place(j);
                        let x = x.wrapping_sub(self.game.camera().back_x);
                        if x < HALF_ROOM {
                            self.game.sounds_mut().effect_a = blast_noise(x);
                        }
                    }
                }
            }
        }
        let active = usize::from(self.state_k(0));
        if self.blast_frame(active) != 0 {
            let first = if active == 1 { BLASTS } else { 0 };
            for blast in (first..first + BLASTS).rev() {
                let (x, y) = self.blast_place(blast);
                self.draw_blast_wall_blast(active, x, y);
            }
        }
        if self.item_to_link(0) == GROUPS && self.blast_frame(0) == 0 && self.blast_frame(1) == 0 {
            self.clear(0);
            self.clear(1);
            self.game.hero_mut().casts_spell = 0;
        }
    }

    pub fn blast_wall_fireball(&mut self, k: usize) {
        /// It is large until so many turns are left, and then middling.
        const LARGE: u8 = 8;
        const MIDDLING: u8 = 4;
        const BYTES: u8 = size_of::<cel::CelEnt>() as u8;
        const CHAR: [u8; 3] = [0x9d, 0x9c, 0x8d];
        if self.game.scene().step == 0 {
            let frame = self.item_to_link(k).wrapping_add(2);
            self.set_item_to_link(k, frame);
            self.set_y_velocity(k, self.y_velocity(k).wrapping_add(frame));
            self.move_y(k);
            self.move_x(k);
            let timer = self.game.shared::<WallBlast>().fire_times[k].wrapping_sub(1);
            self.game
                .put(|blast: &mut WallBlast| &mut blast.fire_times[k], timer);
            if (timer as i8) < 0 {
                self.clear(k);
                return;
            }
        }
        self.runtime.allocate_cel_region(
            self.game,
            if self.game.drawing().sorts != 0 {
                b'D'
            } else {
                b'A'
            },
            BYTES,
        );
        let (x, y) = self.prep_cel_coord(k);
        let timer = self.game.shared::<WallBlast>().fire_times[k];
        let frame = if timer & LARGE != 0 {
            0
        } else if timer & MIDDLING != 0 {
            1
        } else {
            2
        };
        self.set_cel(
            self.current_cel_index(),
            x,
            y,
            CHAR[frame],
            shown::bits::layer(2) | COLORS,
            0,
        );
    }
}
