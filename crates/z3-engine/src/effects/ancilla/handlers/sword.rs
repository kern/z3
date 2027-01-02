//! Sparks and beams of the sword, and the circling spark.

use super::*;

/// The cels of each picture of sparks.
const PARTS: usize = 4;
/// The sparks that go around: the brightest is in front.
const SPARK_PICTURES: [u8; PARTS] = [0xd7, 0xb7, 0x80, 0x83];
/// What is left behind them, and when it is not seen.
const TRAIL_PICTURES: [u8; 3] = [0xb7, 0x80, 0x83];
const NO_TRAIL: u8 = 3;
/// Before the first of these pictures.
const NO_TRAIL_YET: u8 = u8::MAX;
/// The ring's spark that leaves the trail. It comes after all others.
const TRAIL: usize = PARTS;
/// Turns before there is a trail.
const TRAIL_AFTER: u8 = 8;
/// Sparks are blue, and red now and then.
const BLUE: u8 = shown::bits::colors(1);
const RED: u8 = shown::bits::colors(2);
const RED_AFTER: u8 = 2;
/// How far out sparks go around the sword, and around the hero.
const NEAR_RING: u8 = 14;
const FAR_RING: u8 = 20;
/// The ring around the hero shrinks from this size on.
const RING_SHRINKS_FROM: u8 = 0x4c;
/// The middle of the hero, for what goes around it.
const MIDDLE_X: u16 = 8;
const MIDDLE_Y: u16 = 12;
/// Turns of each picture of a small sparkle, and how many there are.
const SPARKLE_TURNS: u8 = 4;
const SPARKLE_PICTURES: u8 = 3;
/// Turns that one sees where a beam hit.
const BEAM_HIT_TURNS: u8 = 7;
/// Turns that the cane hums for.
const CANE_HUM_TURNS: u8 = 21;
/// Angles of the sparks, each way.
type Angles = [u8; PARTS * towards::COUNT];

impl<R: AncillaRuntime> Ancilla<'_, '_, R> {
    pub fn byrna_windup_spark_transmute_to_normal(&mut self, k: usize) {
        self.byrna_windup_transmute(k);
    }

    pub fn spin_attack_sparkle_a_transmute_to_next_spark(&mut self, k: usize) {
        self.spin_attack_sparkle_a_transmute(k);
    }

    /// Exact port of `SpinSpark_Draw`, including its deliberately mismatched
    /// 32-entry character table and 29-entry companion tables. The `0xff`
    /// character sentinel prevents the three out-of-bounds companion reads.
    pub fn spin_spark_draw(&mut self, k: usize, offs: i32) {
        let (x, y) = self.prep_cel_coord(k);
        let mut cel_index = self.current_cel_index();
        let base = (i32::from(self.item_to_link(k)) + offs) * PARTS as i32;
        assert!((0..SPIN_CHAR.len() as i32).contains(&base));
        for i in 0..PARTS {
            let t = base as usize + i;
            let charnum = SPIN_CHAR[t];
            if charnum != NO_PICTURE {
                let flags = (SPIN_FLAGS[t] & !shown::bits::LAYER) | self.layer_bits();
                self.set_cel(
                    cel_index,
                    x.wrapping_add(SPIN_X[t] as u16),
                    y.wrapping_add(i16::from(SPIN_Y[t]) as u16),
                    charnum,
                    flags,
                    0,
                );
                cel_index += 1;
            }
        }
    }

    /// Exact port of `AncillaAdd_ChargedSpinAttackSparkle`.
    pub fn add_charged_spin_attack_sparkle(&mut self) -> Option<usize> {
        const TURNS: u8 = 6;
        let k = (0..ANCILLA_COUNT)
            .rev()
            .find(|&slot| matches!(self.kind(slot), 0 | effect::CHARGE_SPARKLE))?;
        self.set_kind(k, effect::CHARGED_SPARK);
        self.set_floor(k, self.game.hero().layer);
        self.set_timer(k, TURNS);
        Some(k)
    }

    pub fn add_sword_charge_sparkle_from(&mut self, source: usize) {
        self.add_sword_charge_sparkle(source);
    }

    /// Exact port of `AncillaSpawn_SwordChargeSparkle`.
    pub fn spawn_sword_charge_sparkle(&mut self) -> Option<usize> {
        /// Places of it for a sword that does not glow yet, each way.
        const X: [u16; towards::COUNT] = [0, 3, 4, 5];
        const Y: [u16; towards::COUNT] = [5, 12, 8, 8];
        /// It creeps along the sword by a dot in so many steps.
        const STEPS: u8 = 4;
        /// How far it may be beside the sword. The other way is random on its own.
        const BESIDE: u8 = 8;
        const OTHER: u8 = 16;
        let k = self.alloc_high()?;
        self.set_kind(k, effect::CHARGE_SPARKLE);
        self.set_item_to_link(k, 0);
        self.set_timer(k, SPARKLE_TURNS);
        self.set_floor(k, self.game.hero().layer);
        let direction = self.game.hero().facing >> 1;
        let along = u16::from(self.game.hero().spin_step / STEPS);
        let random = frame_support::get_random_number(self.game);
        let across = u16::from(random / OTHER % BESIDE);
        let down = u16::from(random % BESIDE);
        let (x, y) = match direction {
            towards::UP => (across, along.wrapping_neg()),
            towards::DOWN => (across, along),
            towards::LEFT => (along.wrapping_neg(), down),
            _ => (along, down),
        };
        let hero = self.game.hero();
        let (x, y) = (hero.x.wrapping_add(x), hero.y.wrapping_add(y));
        let direction = usize::from(direction);
        self.set_xy(
            k,
            x.wrapping_add(X[direction]),
            y.wrapping_add(Y[direction]),
        );
        Some(k)
    }

    pub fn add_victory_spin(&mut self) -> Option<usize> {
        /// Turns before it gleams.
        const WAITS: u8 = 34;
        if matches!(self.game.pack().sword, 0 | NONE) {
            return None;
        }
        let k = self.add_ancilla(effect::SWORD_GLEAMS, 0)?;
        self.set_item_to_link(k, 0);
        self.set_arr3(k, 1);
        self.set_aux_timer(k, WAITS);
        Some(k)
    }

    pub fn add_sword_swing_sparkle(&mut self, kind: u8, limit: u8) -> Option<usize> {
        let k = self.add_ancilla(kind, limit)?;
        self.set_item_to_link(k, 0);
        self.set_aux_timer(k, 1);
        self.set_direction(k, self.game.hero().facing >> 1);
        self.set_xy(k, self.game.hero().x, self.game.hero().y);
        Some(k)
    }

    pub fn add_spin_attack_init_spark(&mut self, kind: u8, step: u8, limit: u8) -> Option<usize> {
        const TURNS: u8 = 4;
        const DELAY: u8 = 3;
        const Y: [i8; 4] = [32, -8, 10, 20];
        const X: [i8; 4] = [10, 7, 28, -10];
        let k = self.add_ancilla(kind, limit)?;
        for slot in (0..effect::COUNT).rev() {
            if self.kind(slot) == effect::CANE_SPARKS {
                self.clear(slot);
            }
        }
        self.set_item_to_link(k, 0);
        self.set_step(k, step);
        self.set_timer(k, TURNS);
        self.set_aux_timer(k, DELAY);
        let direction = usize::from(self.game.hero().facing >> 1);
        self.set_xy(
            k,
            self.game
                .hero()
                .x
                .wrapping_add(i16::from(X[direction]) as u16),
            self.game
                .hero()
                .y
                .wrapping_add(i16::from(Y[direction]) as u16),
        );
        Some(k)
    }

    pub fn beam_hit(&mut self, k: usize) {
        /// As many pictures as it has pairs of turns.
        const PICTURES: usize = BEAM_HIT_TURNS as usize / 2 + 1;
        /// A cel that is so far above the screen is still seen in part.
        const ABOVE: u16 = 16;
        const X: [i8; PICTURES * PARTS] =
            [-12, 20, -12, 20, -8, 16, -8, 16, -4, 12, -4, 12, 0, 8, 0, 8];
        const Y: [i8; PICTURES * PARTS] =
            [-12, -12, 20, 20, -8, -8, 16, 16, -4, -4, 12, 12, 0, 0, 8, 8];
        const CHAR: [u8; PICTURES * PARTS] = [
            0xd5, 0xd5, 0xd5, 0xd5, 0xd5, 0xd5, 0xd5, 0xd5, 0xd5, 0xd5, 0xd5, 0xd5, 0xd6, 0xd6,
            0xd6, 0xd6,
        ];
        const FLAGS: [u8; PICTURES * PARTS] = [
            0x40, 0, 0xc0, 0x80, 0x40, 0, 0xc0, 0x80, 0x40, 0, 0xc0, 0x80, 0, 0x40, 0x80, 0xc0,
        ];
        let Some(info) = self.return_if_outside_bounds(k) else {
            return;
        };
        if self.timer(k) == 0 {
            self.clear(k);
            return;
        }
        let index = self.current_cel_index();
        let frame = usize::from(self.timer(k) >> 1) * PARTS;
        let ancilla_x = self.get_x(k);
        let ancilla_y = self.get_y(k);
        let r7 = ancilla_x.wrapping_sub(self.game.camera().back_x) as u8;
        let r6 = ancilla_y.wrapping_sub(self.game.camera().back_y) as u8;
        for (cel_offset, i) in (0..PARTS).rev().enumerate() {
            let m = frame + i;
            let x = info.x.wrapping_add(X[m] as u8);
            let y = info.y.wrapping_add(Y[m] as u8);
            let x_adjusted = ancilla_x
                .wrapping_add(i16::from(x.wrapping_sub(r7) as i8) as u16)
                .wrapping_sub(self.game.camera().back_x);
            let y_adjusted = ancilla_y
                .wrapping_add(i16::from(y.wrapping_sub(r6) as i8) as u16)
                .wrapping_sub(self.game.camera().back_y)
                .wrapping_add(ABOVE);
            cel::set_plain(
                self.game,
                index + cel_offset,
                x,
                if y_adjusted >= HALF_ROOM {
                    cel::GONE
                } else {
                    y
                },
                CHAR[m],
                FLAGS[m] | BLUE | info.flags,
                u8::from(x_adjusted >= HALF_ROOM),
            );
        }
    }

    pub(super) fn add_sword_charge_sparkle(&mut self, source: usize) {
        /// How far it is strewn: across an eighth of the random numbers, down the last of its bits.
        const ACROSS: u8 = 32;
        const DOWN: u8 = 16;
        /// A height just below the ground counts as on it.
        const LOW: u8 = 0xf8;
        let Some(k) = (0..ANCILLA_COUNT).rev().find(|&slot| self.kind(slot) == 0) else {
            return;
        };
        self.set_kind(k, effect::CHARGE_SPARKLE);
        self.set_floor(k, self.game.hero().layer);
        self.set_item_to_link(k, 0);
        self.set_timer(k, SPARKLE_TURNS);
        let random = frame_support::get_random_number(self.game);
        let mut z = self.height(source);
        if z >= LOW {
            z = 0;
        }
        self.set_xy(
            k,
            self.get_x(source)
                .wrapping_add(2 + u16::from(random / ACROSS)),
            self.get_y(source)
                .wrapping_sub(2)
                .wrapping_sub(u16::from(z))
                .wrapping_add(u16::from(random % DOWN)),
        );
    }

    pub fn sword_wall_hit(&mut self, k: usize) {
        const PICTURES: u8 = 8;
        self.game.cast_mut().are_alert = HEARD;
        let countdown = self.aux_timer(k).wrapping_sub(1);
        self.set_aux_timer(k, countdown);
        if (countdown as i8) < 0 {
            let frame = self.item_to_link(k).wrapping_add(1);
            if frame == PICTURES {
                self.clear(k);
                return;
            }
            self.set_item_to_link(k, frame);
            self.set_aux_timer(k, 1);
        }
        self.wall_hit_draw(k);
    }

    pub fn sword_swing_sparkle(&mut self, k: usize) {
        const PICTURES: usize = 4;
        const SPARKS: usize = 3;
        const ALL: usize = towards::COUNT * PICTURES * SPARKS;
        const X: [i8; ALL] = [
            5, 10, -1, 5, 10, -4, 5, 10, -4, -4, -1, -1, 0, 5, -1, 0, 5, 14, 0, 5, 14, 14, -1, -1,
            -23, -27, -1, -23, -27, -22, -23, -27, -22, -22, -1, -1, 32, 35, -1, 32, 35, 30, 32,
            35, 30, 30, -1, -1,
        ];
        const Y: [i8; ALL] = [
            -22, -18, -1, -22, -18, -17, -22, -18, -17, -17, -1, -1, 35, 40, -1, 35, 40, 37, 35,
            40, 37, 37, -1, -1, 2, 7, -1, 2, 7, 19, 2, 7, 19, 19, -1, -1, 2, 7, -1, 2, 7, 19, 2, 7,
            19, 19, -1, -1,
        ];
        const CHAR: [u8; ALL] = [
            0xb7, 0xb7, 0xff, 0x80, 0x80, 0xb7, 0x83, 0x83, 0x80, 0x83, 0xff, 0xff, 0xb7, 0xb7,
            0xff, 0x80, 0x80, 0xb7, 0x83, 0x83, 0x80, 0x83, 0xff, 0xff, 0xb7, 0xb7, 0xff, 0x80,
            0x80, 0xb7, 0x83, 0x83, 0x80, 0x83, 0xff, 0xff, 0xb7, 0xb7, 0xff, 0x80, 0x80, 0xb7,
            0x83, 0x83, 0x80, 0x83, 0xff, 0xff,
        ];
        const FLAGS: [u8; ALL] = [
            0, 0, 0xff, 0, 0, 0, 0x80, 0x80, 0, 0x80, 0xff, 0xff, 0, 0, 0xff, 0, 0, 0, 0x80, 0x80,
            0, 0x80, 0xff, 0xff, 0, 0, 0xff, 0, 0, 0, 0x80, 0x80, 0, 0x80, 0xff, 0xff, 0, 0, 0xff,
            0, 0, 0, 0x80, 0x80, 0, 0x80, 0xff, 0xff,
        ];
        let timer = self.aux_timer(k).wrapping_sub(1);
        self.set_aux_timer(k, timer);
        if (timer as i8) < 0 {
            self.set_aux_timer(k, 0);
            let frame = self.item_to_link(k).wrapping_add(1);
            self.set_item_to_link(k, frame);
            if usize::from(frame) == PICTURES {
                self.clear(k);
                return;
            }
        }
        self.set_xy(k, self.game.hero().x, self.game.hero().y);
        let (x, y) = self.prep_cel_coord(k);
        let mut table_index = usize::from(self.item_to_link(k)) * SPARKS
            + usize::from(self.direction(k)) * PICTURES * SPARKS;
        let mut cel_index = self.current_cel_index();
        for _ in 0..SPARKS {
            if CHAR[table_index] != NO_PICTURE {
                self.set_cel(
                    cel_index,
                    x.wrapping_add(i16::from(X[table_index]) as u16),
                    y.wrapping_add(i16::from(Y[table_index]) as u16),
                    CHAR[table_index],
                    FLAGS[table_index] | RED | self.layer_bits(),
                    0,
                );
            }
            table_index += 1;
            cel_index += 1;
        }
    }

    pub fn spin_attack_full_charge_spark(&mut self, k: usize) {
        const Y: [i8; 4] = [-8, 27, 12, 12];
        const X: [i8; 4] = [4, 4, -13, 20];
        self.allocate_cel_from_region_a_d_f(k, CEL);
        self.set_cel_index(k, cel::CelPointers::legacy_primary_low_byte(self.game));
        if self.timer(k) == 0 {
            self.clear(k);
            return;
        }
        let direction = usize::from(self.game.hero().facing >> 1);
        let x = self
            .game
            .hero()
            .x
            .wrapping_add(i16::from(X[direction]) as u16)
            .wrapping_sub(self.game.camera().back_x);
        let y = self
            .game
            .hero()
            .y
            .wrapping_add(i16::from(Y[direction]) as u16)
            .wrapping_sub(self.game.camera().back_y);
        let priority = shown::bits::LAYERS[usize::from(self.floor(k))];
        self.game.drawing_mut().priority = u16::from_be_bytes([priority, 0]);
        self.set_cel(
            self.current_cel_index(),
            x,
            y,
            SPARK_PICTURES[0],
            priority | BLUE,
            0,
        );
    }

    pub(super) fn sparkle_prep_cel_from_radial(
        &self,
        radial: super::super::AncillaRadialProjection,
    ) -> (u16, u16) {
        let ring: Ring = self.game.shared();
        let (x, y) = radial.from(ring.center_x, ring.center_y);
        let camera = self.game.camera();
        (
            x.wrapping_sub(TILE / 2).wrapping_sub(camera.back_x),
            y.wrapping_sub(TILE / 2).wrapping_sub(camera.back_y),
        )
    }

    /// What a shot of the sword or a beam becomes where it hits.
    pub(super) fn show_beam_hit(&mut self, k: usize) {
        self.set_kind(k, effect::BEAM_HIT);
        self.set_timer(k, BEAM_HIT_TURNS);
        self.set_sprite_count(k, PFLAGS[usize::from(effect::BEAM_HIT)]);
    }

    /// Puts four sparks on the ring, for the way that the hero faces.
    fn spread_sparks(&mut self, angles: &Angles) {
        let first = usize::from(self.game.hero().facing >> 1) * PARTS;
        self.game.change(|ring: &mut Ring| {
            ring.angles[..PARTS].copy_from_slice(&angles[first..first + PARTS]);
        });
    }

    /// And the trail behind them.
    fn begin_trail(&mut self, k: usize, at_first: u8) {
        self.game
            .change(|ring: &mut Ring| ring.angles[TRAIL] = ring.angles[TRAIL - 1]);
        self.set_aux_timer(k, RED_AFTER);
        self.set_item_to_link(k, RING_SHRINKS_FROM);
        self.set_arr3(k, TRAIL_AFTER);
        self.set_step(k, 0);
        self.set_state_l(k, 0);
        self.set_arr1(k, at_first);
    }

    /// Moves a spark around.
    fn turn_spark(&mut self, spark: usize, by: u8) {
        self.game.change(|ring: &mut Ring| {
            ring.angles[spark] = ring.angles[spark].wrapping_add(by) % ROUND;
        });
    }

    /// Where a spark of the ring is on the screen.
    fn spark_place(&self, spark: usize) -> (u16, u16) {
        let ring: Ring = self.game.shared();
        self.sparkle_prep_cel_from_radial(Self::radial_projection(ring.angles[spark], ring.radius))
    }

    /// Draws what follows the sparks. It moves on by so much each time it has faded.
    fn draw_trail(&mut self, k: usize, index: usize, by: u8) {
        if self.game.scene().step == 0 {
            let timer = self.arr3(k).wrapping_sub(1);
            self.set_arr3(k, timer);
            if (timer as i8) >= 0 {
                return;
            }
            self.set_arr3(k, 0);
            let trail = self.arr1(k).wrapping_add(1) % (NO_TRAIL + 1);
            self.set_arr1(k, trail);
            if trail == NO_TRAIL {
                self.turn_spark(TRAIL, by);
            }
        }
        let trail = self.arr1(k);
        if trail != NO_TRAIL {
            let (x, y) = self.spark_place(TRAIL);
            let flags = RED | self.layer_bits();
            self.set_cel(index, x, y, TRAIL_PICTURES[usize::from(trail)], flags, 0);
        }
    }

    pub fn sword_beam(&mut self, k: usize) {
        /// Turns between its noises.
        const HUMS_EVERY: u8 = 16;
        let mut flags = BLUE;
        if self.game.scene().step == 0 {
            self.set_xy(
                k,
                self.game.shared::<Ring>().center_x,
                self.game.shared::<Ring>().center_y,
            );
            self.move_x(k);
            self.move_y(k);
            self.game
                .put(|ring: &mut Ring| &mut ring.center_x, self.get_x(k));
            self.game
                .put(|ring: &mut Ring| &mut ring.center_y, self.get_y(k));
            let cycle = self.state_g(k);
            self.set_state_g(k, cycle.wrapping_add(1));
            if cycle.is_multiple_of(HUMS_EVERY) {
                let sound = SoundRequest::at_world_x(self.game, 1, self.get_x(k));
                SoundPort::EffectsB.overwrite(self.game, sound);
            }
            if self.check_sprite_collision(k).is_some() || self.check_tile_collision(k) != 0 {
                const Y_OFFSET: [i8; 4] = [0, 0, -6, -6];
                const X_OFFSET: [i8; 4] = [-8, -10, 0, 0];
                let direction = usize::from(self.direction(k));
                self.set_xy(
                    k,
                    self.get_x(k)
                        .wrapping_add(i16::from(X_OFFSET[direction]) as u16),
                    self.get_y(k)
                        .wrapping_add(i16::from(Y_OFFSET[direction]) as u16),
                );
                self.show_beam_hit(k);
                return;
            }
            let timer = self.aux_timer(k).wrapping_sub(1);
            self.set_aux_timer(k, timer);
            if (timer as i8) < 0 {
                flags = RED;
                self.set_aux_timer(k, RED_AFTER);
            }
        }
        let original = self.current_cel_index();
        let spin = self.state_s(k);
        let priority = self.layer_bits();
        for i in (0..PARTS).rev() {
            if self.game.scene().step == 0 {
                self.turn_spark(i, spin);
            }
            let (x, y) = self.spark_place(i);
            self.set_cel(
                original + PARTS - 1 - i,
                x,
                y,
                SPARK_PICTURES[i],
                flags | priority,
                0,
            );
        }
        self.draw_trail(k, original + PARTS, spin);
        if (0..PARTS).all(|i| cel::read(self.game, original + i).y == cel::GONE) {
            self.clear(k);
        }
    }

    pub(super) fn add_sword_beam(&mut self, limit: u8) {
        const X: [i8; 4] = [-8, -10, -22, 4];
        const Y: [i8; 4] = [-24, 8, -6, -6];
        const SPIN: [i8; 4] = [-8, -8, -8, 8];
        const ANGLES: Angles = [
            0x21, 0x1d, 0x19, 0x15, 3, 0x3e, 0x3a, 0x36, 0x12, 0x0e, 0x0a, 6, 0x31, 0x2d, 0x29,
            0x25,
        ];
        const Y_VELOCITY: [i8; 4] = [-64, 64, 0, 0];
        const X_VELOCITY: [i8; 4] = [0, 0, -64, 64];
        let Some(k) = self.add_ancilla(effect::SWORD_BEAM, limit) else {
            return;
        };
        let facing = usize::from(self.game.hero().facing);
        self.spread_sparks(&ANGLES);
        self.begin_trail(k, 0);
        self.set_state_g(k, 0);
        self.game.put(|ring: &mut Ring| &mut ring.radius, NEAR_RING);
        let direction = facing >> 1;
        self.set_direction(k, direction as u8);
        self.set_y_velocity(k, Y_VELOCITY[direction] as u8);
        self.set_x_velocity(k, X_VELOCITY[direction] as u8);
        self.set_state_s(k, SPIN[direction] as u8);
        self.game.put(
            |ring: &mut Ring| &mut ring.center_y,
            self.game.hero().y.wrapping_add(MIDDLE_Y),
        );
        self.game.put(
            |ring: &mut Ring| &mut ring.center_x,
            self.game.hero().x.wrapping_add(MIDDLE_X),
        );
        if self.check_initial_tile_a(k) >= 0 {
            self.set_xy(
                k,
                self.game
                    .shared::<Ring>()
                    .center_x
                    .wrapping_add(i16::from(X[direction]) as u16),
                self.game
                    .shared::<Ring>()
                    .center_y
                    .wrapping_add(i16::from(Y[direction]) as u16),
            );
            let sound = SoundRequest::at_world_x(self.game, 1, self.get_x(k));
            SoundPort::EffectsB.overwrite(self.game, sound);
            self.show_beam_hit(k);
        }
    }

    pub fn spawn_sword_beam(&mut self, limit: u8) {
        self.add_sword_beam(limit);
    }

    pub(super) fn spin_attack_sparkle_b_closer(&mut self, k: usize) {
        /// It begins after the pictures of the other one.
        const FIRST: i32 = 4;
        const PICTURES: u8 = 3;
        let timer = self.aux_timer(k).wrapping_sub(1);
        self.set_aux_timer(k, timer);
        if (timer as i8) < 0 {
            self.set_aux_timer(k, 1);
            let frame = self.item_to_link(k).wrapping_add(1);
            self.set_item_to_link(k, frame);
            if frame == PICTURES {
                self.clear(k);
            }
        }
        self.spin_spark_draw(k, FIRST);
    }

    pub(super) fn spin_attack_sparkle_a_transmute(&mut self, k: usize) {
        const ANGLES: Angles = [
            0x21, 0x20, 0x1f, 0x1e, 3, 2, 1, 0, 0x12, 0x11, 0x10, 0x0f, 0x31, 0x30, 0x2f, 0x2e,
        ];
        const X: [i8; 4] = [-3, 21, 25, -8];
        const Y: [i8; 4] = [28, -2, 24, 6];
        self.set_kind(k, effect::SPIN_SPARKS_TOO);
        let facing = usize::from(self.game.hero().facing);
        self.spread_sparks(&ANGLES);
        self.begin_trail(k, NO_TRAIL_YET);
        self.game.put(|ring: &mut Ring| &mut ring.radius, FAR_RING);
        self.game.put(
            |ring: &mut Ring| &mut ring.center_x,
            self.game.hero().x.wrapping_add(MIDDLE_X),
        );
        self.game.put(
            |ring: &mut Ring| &mut ring.center_y,
            self.game.hero().y.wrapping_add(MIDDLE_Y),
        );
        let direction = facing >> 1;
        self.set_xy(
            k,
            self.game
                .hero()
                .x
                .wrapping_add(i16::from(X[direction]) as u16),
            self.game
                .hero()
                .y
                .wrapping_add(i16::from(Y[direction]) as u16),
        );
        self.spin_attack_sparkle_b(k);
    }

    pub fn spin_attack_sparkle_a(&mut self, k: usize) {
        const LAST: u8 = TIMER.len() as u8 - 1;
        const TIMER: [u8; 6] = [4, 2, 3, 3, 2, 1];
        if self.game.scene().step == 0 {
            let auxiliary = self.aux_timer(k).wrapping_sub(1);
            self.set_aux_timer(k, auxiliary);
            if (auxiliary as i8) < 0 {
                self.set_aux_timer(k, 0);
                if self.timer(k) == 0 {
                    let frame = self.item_to_link(k).wrapping_add(1);
                    self.set_item_to_link(k, frame);
                    self.set_timer(k, TIMER[usize::from(frame)]);
                    if frame == LAST {
                        if self.step(k) != 0 {
                            self.add_sword_beam(frame);
                        } else {
                            self.spin_attack_sparkle_a_transmute(k);
                        }
                        return;
                    }
                }
            }
        }
        if self.item_to_link(k) != 0 {
            self.spin_spark_draw(k, -1);
        }
    }

    pub fn spin_attack_sparkle_b(&mut self, k: usize) {
        /// The ring shrinks by this much each turn, and breaks up once it is so small.
        const SHRINKS: u8 = 3;
        const SMALL: u8 = 13;
        /// Its size when one sees two, three and all of its sparks.
        const TWO_AT: u8 = 0x46;
        const THREE_AT: u8 = 0x43;
        const ALL_BELOW: u8 = 0x42;
        const ALL: u8 = PARTS as u8 - 1;
        /// How far sparks and their trail go each turn.
        const STEP: u8 = 4;
        const TRAIL_STEP: u8 = 9;
        /// At this size, which it never has, its last spark would be large.
        const NEVER: u8 = 7;
        if self.state_l(k) != 0 {
            self.spin_attack_sparkle_b_closer(k);
            return;
        }
        let mut flags = BLUE;
        if self.game.scene().step == 0 {
            let radius = self.item_to_link(k).wrapping_sub(SHRINKS);
            self.set_item_to_link(k, radius);
            if radius < SMALL {
                self.set_aux_timer(k, 1);
                self.set_state_l(k, 1);
                self.set_item_to_link(k, 0);
                self.spin_attack_sparkle_b_closer(k);
                return;
            }
            self.set_step(
                k,
                if radius < ALL_BELOW {
                    ALL
                } else if radius == TWO_AT {
                    1
                } else if radius == THREE_AT {
                    2
                } else {
                    0
                },
            );
            let timer = self.aux_timer(k).wrapping_sub(1);
            self.set_aux_timer(k, timer);
            if (timer as i8) < 0 {
                flags = RED;
                self.set_aux_timer(k, RED_AFTER);
            }
        }
        let original = self.current_cel_index();
        let step = usize::from(self.step(k));
        let priority = self.layer_bits();
        let mut index = original;
        for i in (0..=step).rev() {
            if self.game.scene().step == 0 {
                self.turn_spark(i, STEP);
            }
            let (x, y) = self.spark_place(i);
            self.set_cel(index, x, y, SPARK_PICTURES[i], flags | priority, 0);
            index += 1;
        }
        self.draw_trail(k, index, TRAIL_STEP);
        if self.item_to_link(k) == NEVER {
            cel::set_size(self.game, original + PARTS - 1, 1);
        }
    }

    pub(super) fn byrna_windup_transmute(&mut self, k: usize) {
        const WAITS: u8 = 0x17;
        const ANGLES: Angles = [
            0x34, 0x33, 0x32, 0x31, 0x16, 0x15, 0x14, 0x13, 0x2a, 0x29, 0x28, 0x27, 0x10, 0x0f,
            0x0e, 0x0d,
        ];
        self.set_kind(k, effect::CANE_SPARKS);
        self.spread_sparks(&ANGLES);
        self.set_aux_timer(k, WAITS);
        self.set_state_g(k, 0);
        self.set_item_to_link(k, 0);
        self.set_arr3(k, TRAIL_AFTER);
        self.set_step(k, 0);
        self.set_state_l(k, 0);
        self.set_arr1(k, RED_AFTER);
        self.set_timer(k, CANE_HUM_TURNS);
        self.game.put(|ring: &mut Ring| &mut ring.radius, FAR_RING);
        frame_support::ancilla_sfx3_near(self.game, noise::CANE_HUMS);
        self.byrna_spark(k);
    }

    pub fn byrna_windup_spark(&mut self, k: usize) {
        const PICTURES: u8 = 16;
        /// Of the kinds of pictures, the last comes at the end and two take turns before.
        const LAST_KIND: usize = 3;
        /// One who has held the cane up for a while is in the last pose.
        const HELD_UP: u8 = 2;
        const LAST_POSE: u8 = 3;
        const X: [i8; 16] = [3, 1, 0, 0, 13, 16, 12, 12, 24, 7, -4, -10, -8, 9, 22, 26];
        const Y: [i8; 16] = [5, 0, -3, -6, -8, -3, 12, 28, 5, 0, 8, 16, 5, 0, 8, 16];
        const DRAW_X: [i8; 16] = [-4, 0, 0, 0, -8, 0, -8, 0, -8, 0, -8, 0, -8, 0, -8, 0];
        const DRAW_Y: [i8; 16] = [-4, 0, 0, 0, -8, -8, 0, 0, -8, -8, 0, 0, -8, -8, 0, 0];
        const CHAR: [u8; 16] = [
            0x92, 0xff, 0xff, 0xff, 0x8c, 0x8c, 0x8c, 0x8c, 0xd6, 0xd6, 0xd6, 0xd6, 0x93, 0x93,
            0x93, 0x93,
        ];
        const FLAGS: [u8; 16] = [
            0x22, 0xff, 0xff, 0xff, 0x22, 0x62, 0xa2, 0xe2, 0x24, 0x64, 0xa4, 0xe4, 0x22, 0x62,
            0xa2, 0xe2,
        ];
        if self.game.scene().step == 0 {
            let timer = self.aux_timer(k).wrapping_sub(1);
            self.set_aux_timer(k, timer);
            if (timer as i8) < 0 {
                self.set_aux_timer(k, 1);
                let frame = self.item_to_link(k).wrapping_add(1);
                self.set_item_to_link(k, frame);
                if frame == PICTURES + 1 {
                    self.byrna_windup_transmute(k);
                    return;
                }
            }
        }
        if self.item_to_link(k) == 0 {
            return;
        }
        let mut pose = self.game.hero().action_step;
        if pose == HELD_UP {
            let value = self.arr3(k).wrapping_sub(1);
            if (value as i8) < 0 {
                self.set_arr3(k, 0);
                pose = LAST_POSE;
            } else {
                self.set_arr3(k, value);
            }
        }
        let j = usize::from(pose) + usize::from(self.game.hero().facing) * 2;
        self.set_xy(
            k,
            self.game.hero().x.wrapping_add(i16::from(X[j]) as u16),
            self.game.hero().y.wrapping_add(i16::from(Y[j]) as u16),
        );
        let (x, y) = self.prep_cel_coord(k);
        let frame = self.item_to_link(k).wrapping_sub(1) % PICTURES;
        let mut table = PARTS
            * if frame == 0 {
                0
            } else if frame == PICTURES - 1 {
                LAST_KIND
            } else {
                usize::from(frame & 1) + 1
            };
        let priority = self.layer_bits();
        let mut index = self.current_cel_index();
        for _ in 0..PARTS {
            if CHAR[table] != NO_PICTURE {
                self.set_cel(
                    index,
                    x.wrapping_add(i16::from(DRAW_X[table]) as u16),
                    y.wrapping_add(i16::from(DRAW_Y[table]) as u16),
                    CHAR[table],
                    FLAGS[table] & !shown::bits::LAYER | priority,
                    0,
                );
                index += 1;
            }
            table += 1;
        }
    }

    fn end_cane(&mut self, k: usize) {
        self.game.hero_mut().untouchable = 0;
        self.clear(k);
        self.game.hero_mut().damage = 0;
    }

    pub fn byrna_spark(&mut self, k: usize) {
        /// It takes magic after so many turns.
        const MAGIC_EVERY: u8 = 0x17;
        /// How far its sparks go each turn.
        const STEP: u8 = 3;
        const LAST: u8 = PARTS as u8 - 1;
        const MAGIC: [u8; magic::SAVINGS] = [4, 2, 1];
        let mut flags = BLUE;
        if self.game.scene().step == 0 {
            if self.game.hero().item_in_use != tool::SPARK_CANE {
                self.end_cane(k);
                return;
            }
            self.game.hero_mut().untouchable = 1;
            let timer = self.aux_timer(k).wrapping_sub(1);
            self.set_aux_timer(k, timer);
            if timer == 0 {
                self.set_aux_timer(k, 1);
                let cost = MAGIC[usize::from(self.game.pack().magic_savings)];
                let remaining = self.game.magic_after(cost);
                let Some(remaining) = remaining.filter(|_| self.game.amount(Amount::Magic) != 0)
                else {
                    self.end_cane(k);
                    return;
                };
                let magic_timer = self.state_g(k).wrapping_sub(1);
                self.set_state_g(k, magic_timer);
                if (magic_timer as i8) < 0 {
                    self.set_state_g(k, MAGIC_EVERY);
                    self.game.set_amount(Amount::Magic, remaining);
                }
                if self.game.buttons().pressed & button::TOOL != 0 {
                    self.end_cane(k);
                    return;
                }
            }
            if self.step(k) != LAST {
                let frame = self.item_to_link(k).wrapping_add(1);
                self.set_item_to_link(k, frame);
                self.set_step(
                    k,
                    if frame > LAST {
                        LAST
                    } else {
                        frame.saturating_sub(1)
                    },
                );
            }
            let draw_timer = self.arr1(k).wrapping_sub(1);
            self.set_arr1(k, draw_timer);
            if (draw_timer as i8) < 0 {
                self.set_arr1(k, RED_AFTER);
                flags = RED;
            }
        }
        let mut z = i16::from(self.game.hero().z_low() as i8);
        if z == -1 {
            z = 0;
        }
        self.game.put(
            |ring: &mut Ring| &mut ring.center_y,
            self.game
                .hero()
                .y
                .wrapping_add(MIDDLE_Y)
                .wrapping_sub(z as u16),
        );
        self.game.put(
            |ring: &mut Ring| &mut ring.center_x,
            self.game.hero().x.wrapping_add(MIDDLE_X),
        );
        if self.timer(k) == 0 {
            self.set_timer(k, CANE_HUM_TURNS);
            frame_support::ancilla_sfx3_near(self.game, noise::CANE_HUMS);
        }
        let priority = self.layer_bits();
        let mut index = self.current_cel_index();
        for i in (0..=usize::from(self.step(k))).rev() {
            if self.game.scene().step == 0 {
                self.turn_spark(i, STEP);
            }
            let (x, y) = self.spark_place(i);
            self.set_cel(index, x, y, SPARK_PICTURES[i], flags | priority, 0);
            self.set_xy(
                k,
                x.wrapping_add(self.game.camera().back_x),
                y.wrapping_add(self.game.camera().back_y),
            );
            self.set_direction(k, 0);
            self.check_sprite_collision(k);
            index += 1;
        }
    }

    pub fn add_occasional_sparkle(&mut self, k: usize) {
        const TURNS: u8 = 8;
        if self.game.scene().frame.is_multiple_of(TURNS) {
            self.add_sword_charge_sparkle(k);
        }
    }

    pub fn sword_up_sparkle(&mut self, k: usize) {
        const PICTURES: usize = 4;
        const X: [i8; PICTURES * PARTS] = [16, 0, 0, 0, 8, 16, 8, 16, 9, 15, 0, 0, 12, 0, 0, 0];
        const Y: [i8; PICTURES * PARTS] =
            [-7, 0, 0, 0, -11, -11, -3, -3, -7, -7, 0, 0, -7, 0, 0, 0];
        const CHAR: [u8; PICTURES * PARTS] = [
            0x92, 0xff, 0xff, 0xff, 0x93, 0x93, 0x93, 0x93, 0xf9, 0xf9, 0xff, 0xff, 0x80, 0xff,
            0xff, 0xff,
        ];
        const FLAGS: [u8; PICTURES * PARTS] = [
            0, 0xff, 0xff, 0xff, 0, 0x40, 0x80, 0xc0, 0, 0x40, 0xff, 0xff, 0, 0xff, 0xff, 0xff,
        ];
        if self.aux_timer(k) != 0 {
            self.set_aux_timer(k, self.aux_timer(k).wrapping_sub(1));
            return;
        }
        let delay = self.arr3(k).wrapping_sub(1);
        self.set_arr3(k, delay);
        if (delay as i8) < 0 {
            self.set_arr3(k, 1);
            let frame = self.item_to_link(k).wrapping_add(1);
            self.set_item_to_link(k, frame);
            if usize::from(frame) == PICTURES {
                self.clear(k);
                self.set_aux_timer(k, self.aux_timer(k).wrapping_sub(1));
                return;
            }
        }
        self.prep_cel_coord(k);
        let mut frame = usize::from(self.item_to_link(k)) * PARTS;
        let mut index = self.current_cel_index();
        for _ in 0..PARTS {
            if CHAR[frame] != NO_PICTURE {
                self.set_cel(
                    index,
                    self.game
                        .hero()
                        .x
                        .wrapping_add(i16::from(X[frame]) as u16)
                        .wrapping_sub(self.game.camera().back_x),
                    self.game
                        .hero()
                        .y
                        .wrapping_add(i16::from(Y[frame]) as u16)
                        .wrapping_sub(self.game.camera().back_y),
                    CHAR[frame],
                    FLAGS[frame] | RED | self.layer_bits(),
                    0,
                );
                index += 1;
            }
            frame += 1;
        }
    }

    pub fn spin_attack_charge_sparkle(&mut self, k: usize) {
        /// The last picture stands on its head.
        const FLAGS: [u8; SPARKLE_PICTURES as usize] = [RED, RED, RED | shown::bits::UPSIDE_DOWN];
        if self.game.scene().step == 0 && self.timer(k) == 0 {
            self.set_timer(k, SPARKLE_TURNS);
            let frame = self.item_to_link(k).wrapping_add(1);
            self.set_item_to_link(k, frame);
            if frame == SPARKLE_PICTURES {
                self.clear(k);
                return;
            }
        }
        self.allocate_cel_from_region_a_d_f(k, CEL);
        self.set_cel_index(k, cel::CelPointers::legacy_primary_low_byte(self.game));
        let (x, y) = self.prep_cel_coord(k);
        let frame = usize::from(self.item_to_link(k));
        self.set_cel(
            self.current_cel_index(),
            x,
            y,
            TRAIL_PICTURES[frame],
            FLAGS[frame] | self.layer_bits(),
            0,
        );
    }
}
