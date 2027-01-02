//! Blocks made by the cane.

use super::*;

/// How far around a block rails are looked for, as points in front of it each way.
const PROBES: usize = 3 * towards::COUNT;
/// Turns of each picture as it goes away.
const BURST_TURNS: u8 = 3;
const RED: u8 = shown::bits::colors(1);
/// Its noise as it bursts.
const BURSTS: u8 = 1;

impl<R: AncillaRuntime> Ancilla<'_, '_, R> {
    pub fn somarian_blast_draw(&mut self, k: usize) {
        self.somaria_blast_draw(k);
    }

    /// Nothing is under it but the ground, or it just touched that.
    fn is_on_ground(&self, k: usize) -> bool {
        matches!(self.height(k), 0 | ON_GROUND)
    }

    /// The hero pushes it no longer.
    fn end_push(&mut self) {
        if self.game.hero().gait == gait::PUSHES {
            self.game.hero_mut().pushes = 0;
            self.game.hero_mut().gait = gait::WALKS;
        }
    }

    /// A wall throws back a block that flies, once.
    fn block_hits_wall(&mut self, k: usize, old_priority: u8) {
        /// It falls off a wall with this speed.
        const FALLS: i8 = -4;
        if old_priority != 0 || self.arr4(k) != 0 || self.height(k) == 0 {
            return;
        }
        self.bounce_off_wall(k);
        if self.direction(k) == towards::DOWN {
            self.set_y_velocity(k, FALLS.cast_unsigned());
            self.set_state_l(k, 2);
        }
    }

    /// Exact port of `SomariaBlock_CheckForTransitTile`. The reverse scan is
    /// observable when more than one probe touches a transit line.
    pub fn somaria_block_check_for_transit_tile(&mut self, k: usize) {
        const X: [i8; PROBES] = [-8, 0, 8, -8, 0, 8, -16, -16, -16, 16, 16, 16];
        const Y: [i8; PROBES] = [-16, -16, -16, 16, 16, 16, -8, 0, 8, -8, 0, 8];
        if self.game.room().has_rails == 0 {
            return;
        }
        for j in (0..PROBES).rev() {
            let x = self.get_x(k).wrapping_add(i16::from(X[j]) as u16);
            let y = self.get_y(k).wrapping_add(i16::from(Y[j]) as u16);
            let priority = self.object_priority(k);
            self.check_tile_collision_targeted(k, x, y);
            self.set_object_priority(k, priority);
            if ground::RAIL_ENDS.contains(&self.tile_attribute(k)) {
                self.set_xy(k, x, y);
                self.add_somaria_platform_poof(k);
                return;
            }
        }
    }

    #[must_use]
    pub fn somarian_block_check_empty(&self, first: usize) -> bool {
        somarian_block_check_empty(self, first)
    }

    /// Exact port of `AncillaAdd_ExplodingSomariaBlock`.
    pub fn add_exploding_somaria_block(&mut self, k: usize) {
        self.set_kind(k, effect::BLOCK_BURSTS);
        self.set_sprite_count(k, PFLAGS[usize::from(effect::BLOCK_BURSTS)]);
        self.set_aux_timer(k, BURST_TURNS);
        self.set_step(k, 0);
        self.set_item_to_link(k, 0);
        self.set_arr3(k, 0);
        self.set_arr1(k, 0);
        self.set_state_r(k, 0);
        self.set_object_priority(k, 0);
        self.game.room_mut().block_on_switch = 0;
        self.game.sounds_mut().effect_b =
            frame_support::calculate_sfx_pan(self.game, self.get_x(k)) | BURSTS;
    }

    /// Exact port of `AncillaAdd_SomariaBlock`. This constructor was hidden by
    /// the old suffix-based audit because the exploding-block constructor had
    /// a similar name.
    pub fn ancilla_add_somaria_block(&mut self, kind: u8, limit: u8) -> Option<usize> {
        /// Turns before it is there, before pits matter, and before it hurts.
        const WAITS: u8 = 12;
        const SAFE_FROM_PITS: u8 = 18;
        const HURTS_AFTER: u8 = 9;
        /// Where it is if the place in front is taken.
        const DOWN: u16 = 16;
        const X: [i8; 4] = [8, 8, -8, 23];
        const Y: [i8; 4] = [-8, 31, 17, 17];
        let k = self.add_ancilla(kind, limit)?;
        for j in (0..effect::COUNT).rev() {
            if j == k || self.kind(j) != effect::BLOCK {
                continue;
            }
            if usize::from(self.game.hero().near_effect) == j + 1 {
                self.game.hero_mut().near_effect = 0;
            }
            self.add_exploding_somaria_block(j);
            self.clear(k);
            self.game.room_mut().block_on_switch = 0;
            self.end_push();
            return Some(k);
        }

        frame_support::ancilla_sfx3_near(self.game, noise::SPARKS_TURN);
        self.set_step(k, 0);
        self.set_y_velocity(k, 0);
        self.set_x_velocity(k, 0);
        self.set_item_to_link(k, 0);
        self.set_aux_timer(k, 0);
        self.set_arr3(k, 0);
        self.set_arr1(k, 0);
        self.set_state_h(k, 0);
        self.set_state_g(k, WAITS);
        self.set_timer(k, SAFE_FROM_PITS);
        self.set_state_l(k, 0);
        self.set_height(k, 0);
        self.set_state_k(k, 0);
        self.set_state_r(k, 0);
        self.set_arr4(k, 0);
        self.set_state_s(k, HURTS_AFTER);
        self.set_state_t(k, 0);
        let direction = usize::from(self.game.hero().facing >> 1);
        self.set_direction(k, direction as u8);
        let link_x = self.game.hero().x;
        let link_y = self.game.hero().y;
        if self.check_initial_tile_collision_class2(k) {
            self.set_xy(k, link_x.wrapping_add(HALF_HERO), link_y.wrapping_add(DOWN));
        } else {
            self.set_xy(
                k,
                link_x.wrapping_add(i16::from(X[direction]) as u16),
                link_y.wrapping_add(i16::from(Y[direction]) as u16),
            );
            self.somaria_block_check_for_transit_tile(k);
        }
        Some(k)
    }

    pub fn somaria_block_spawn_bullets(&mut self, k: usize) {
        /// They are large from the start.
        const FIRST: u8 = 4;
        /// No creature is meant, as the one that is counted.
        const NOBODY: u8 = u8::MAX;
        const X: [i8; 4] = [-8, -8, -9, -4];
        const Y: [i8; 4] = [-15, -4, -8, -8];
        const X_VEL: [i8; 4] = [0, 0, -40, 40];
        const Y_VEL: [i8; 4] = [-40, 40, 0, 0];
        let z = match self.height(k) {
            ON_GROUND => 0,
            z => z,
        };
        let x = self.get_x(k);
        let y = self.get_y(k).wrapping_sub(u16::from(z));
        for direction in (0..towards::COUNT).rev() {
            if let Some(j) = self.alloc_init(effect::BLOCK_SHOT, effect::ANY) {
                self.set_kind(j, effect::BLOCK_SHOT);
                self.set_sprite_count(j, PFLAGS[usize::from(effect::BLOCK_SHOT)]);
                self.set_step(j, FIRST);
                self.set_item_to_link(j, 0);
                self.set_object_priority(j, 0);
                self.set_direction(j, direction as u8);
                self.set_xy(
                    j,
                    x.wrapping_add(i16::from(X[direction]) as u16),
                    y.wrapping_add(i16::from(Y[direction]) as u16),
                );
                self.terminate_if_offscreen(j);
                self.set_x_velocity(j, X_VEL[direction] as u8);
                self.set_y_velocity(j, Y_VEL[direction] as u8);
                self.set_floor(j, self.floor(k));
                self.set_floor2(j, self.game.hero().collision_layer);
            }
        }
        self.game.cast_mut().counter = NOBODY;
    }

    pub fn somaria_block_fizz(&mut self, k: usize) {
        const PICTURES: usize = 3;
        const PARTS: usize = 2;
        const X: [i8; PICTURES * PARTS] = [-4, -1, -8, 0, -6, -2];
        const Y: [i8; PICTURES * PARTS] = [-4, -1, -4, -4, -4, -4];
        const CHAR: [u8; PICTURES * PARTS] = [0x92, 0xff, 0xf9, 0xf9, 0xf9, 0xf9];
        const FLAGS: [u8; PICTURES * PARTS] = [6, 0xff, 0x86, 0xc6, 0x86, 0xc6];
        let timer = self.aux_timer(k).wrapping_sub(1);
        self.set_aux_timer(k, timer);
        if (timer as i8) < 0 {
            self.set_aux_timer(k, BURST_TURNS);
            let frame = self.item_to_link(k).wrapping_add(1);
            self.set_item_to_link(k, frame);
            if usize::from(frame) == PICTURES {
                self.clear(k);
                return;
            }
        }
        let (x, y) = self.prep_adjusted_cel_coord(k);
        let mut z = self.height(k);
        if z == ON_GROUND {
            z = 0;
        }
        let y = y.wrapping_sub(i16::from(z as i8) as u16);
        let mut j = usize::from(self.item_to_link(k)) * PARTS;
        let mut index = self.current_cel_index();
        for _ in 0..PARTS {
            if CHAR[j] != NO_PICTURE {
                self.set_cel(
                    index,
                    x.wrapping_add(i16::from(X[j]) as u16),
                    y.wrapping_add(i16::from(Y[j]) as u16),
                    CHAR[j],
                    FLAGS[j] & !shown::bits::LAYER | self.layer_bits(),
                    0,
                );
            }
            index += 1;
            j += 1;
        }
    }

    pub fn somaria_block_fission(&mut self, k: usize) {
        const PICTURES: usize = 2;
        const PARTS: usize = 8;
        const X: [i8; PICTURES * PARTS] =
            [-8, 0, -8, 0, -10, -10, 2, 2, -8, 0, -8, 0, -12, -12, 4, 4];
        const Y: [i8; PICTURES * PARTS] =
            [-10, -10, 2, 2, -8, 0, -8, 0, -12, -12, 4, 4, -8, 0, -8, 0];
        const CHAR: [u8; PICTURES * PARTS] = [
            0xc6, 0xc6, 0xc6, 0xc6, 0xc4, 0xc4, 0xc4, 0xc4, 0xd2, 0xd2, 0xd2, 0xd2, 0xc5, 0xc5,
            0xc5, 0xc5,
        ];
        const FLAGS: [u8; PICTURES * PARTS] = [
            0xc6, 0x86, 0x46, 6, 0x46, 0xc6, 6, 0x86, 0xc6, 0x86, 0x46, 6, 0x46, 0xc6, 6, 0x86,
        ];
        let timer = self.aux_timer(k).wrapping_sub(1);
        self.set_aux_timer(k, timer);
        if (timer as i8) < 0 {
            self.set_aux_timer(k, BURST_TURNS);
            let frame = self.item_to_link(k).wrapping_add(1);
            self.set_item_to_link(k, frame);
            if frame == 2 {
                self.clear(k);
                self.somaria_block_spawn_bullets(k);
                return;
            }
        }
        let (x, y) = self.prep_adjusted_cel_coord(k);
        let mut z = self.height(k);
        if self.state_k(k) == IS_CARRIED && self.game.hero().z_low() != ON_GROUND {
            z = z.wrapping_add(self.game.hero().z_low());
        }
        let mut j = usize::from(self.item_to_link(k)) * PARTS;
        let mut index = self.current_cel_index();
        for _ in 0..PARTS {
            self.set_cel(
                index,
                x.wrapping_add(i16::from(X[j]) as u16),
                y.wrapping_add(i16::from(Y[j]) as u16)
                    .wrapping_sub(i16::from(z as i8) as u16),
                CHAR[j],
                FLAGS[j] & !shown::bits::LAYER | self.layer_bits(),
                0,
            );
            index += 1;
            j += 1;
        }
    }

    pub fn add_somaria_platform_poof(&mut self, k: usize) {
        const TURNS: u8 = 7;
        self.set_kind(k, effect::PLATFORM_POOF);
        self.set_aux_timer(k, TURNS);
        for number in 0..self.game.group_count() {
            let group = self.game.enter_group(number);
            for sprite in (0..SPRITE_CAPACITY).rev() {
                if self.game.sprite(sprite).kind() == props::PLATFORM {
                    self.game.set_sprite_state(sprite, 0);
                    self.game.hero_mut().on_platform = 0;
                }
            }
            self.game.leave_group(group);
        }
        self.runtime.player_tile_detect_nearby(self.game);
    }

    pub(super) fn somaria_block_check_for_switch(&mut self, k: usize) -> bool {
        const X: [i8; 4] = [0, 0, -4, 4];
        const Y: [i8; 4] = [-4, 4, 0, 0];
        self.game.room_mut().block_on_switch = 0;
        self.set_arr24(k, 0);
        for j in (0..towards::COUNT).rev() {
            let x = self.get_x(k).wrapping_add(i16::from(X[j]) as u16);
            let y = self.get_y(k).wrapping_add(i16::from(Y[j]) as u16);
            let priority = self.object_priority(k);
            self.check_tile_collision_targeted(k, x, y);
            self.set_object_priority(k, priority);
            if matches!(
                self.tile_attribute(k),
                ground::PLATE | ground::SWITCH | ground::OTHER_SWITCH | ground::STAR
            ) {
                self.set_arr24(k, self.arr24(k).wrapping_add(1));
            }
        }
        usize::from(self.arr24(k)) != towards::COUNT
    }

    pub(super) fn somaria_block_fizzle_away(&mut self, k: usize) {
        self.end_push();
        self.game.room_mut().block_on_switch = 0;
        self.set_kind(k, effect::BLOCK_FIZZES);
        self.set_aux_timer(k, 0);
        self.set_step(k, 0);
        self.set_item_to_link(k, 0);
        self.set_arr3(k, 0);
        self.set_arr1(k, 0);
        self.set_state_r(k, 0);
        if self.is_near_hero(k) {
            self.game.hero_mut().near_effect = 0;
            self.game.hero_mut().carries &= OVERHEAD;
        }
        self.somaria_block_fizz(k);
    }

    pub(super) fn somaria_block_draw(&mut self, k: usize) {
        /// The block is one picture, turned in each quarter. The others are never drawn.
        const PICTURE: u8 = 0xe9;
        const PICTURES: usize = 3;
        const X: [i8; PICTURES * QUARTERS] = [-8, 0, -8, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        const Y: [i8; PICTURES * QUARTERS] = [-8, -8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        const FLAGS: [u8; PICTURES * QUARTERS] = [
            0, 0x40, 0x80, 0xc0, 0, 0x40, 0x80, 0xc0, 0, 0x40, 0x80, 0xc0,
        ];
        let picked = self.is_near_hero(k);
        if picked
            && self.is_overhead()
            && self.state_k(k) != IS_CARRIED
            && self.game.hero().facing == 0
        {
            self.runtime.allocate_cel_region(
                self.game,
                if self.game.drawing().sorts == 0 {
                    b'B'
                } else {
                    b'E'
                },
                self.sprite_count(k),
            );
        } else if self.game.drawing().sorts != 0
            && self.floor(k) != 0
            && (self.state_l(k) != 0 || picked && self.is_overhead())
        {
            cel::CelPointers::for_cursor(cel::CelCursor::from_index(IN_FRONT_AT))
                .publish_entry_first(self.game);
        }
        let (x, mut y) = self.prep_adjusted_cel_coord(k);
        let z = self.height(k) as i8;
        if z != 0 && z != -1 && self.state_k(k) != IS_CARRIED && self.object_priority(k) != 0 {
            self.game.drawing_mut().priority = shown::LAYER;
        }
        y = y.wrapping_sub(i16::from(z) as u16);
        let original = self.current_cel_index();
        let mut table = usize::from(self.arr1(k)) * QUARTERS;
        let priority = self.layer_bits();
        for i in 0..QUARTERS {
            self.set_cel_safe(
                original + i,
                x.wrapping_add(i16::from(X[table]) as u16),
                y.wrapping_add(i16::from(Y[table]) as u16),
                PICTURE,
                FLAGS[table] & !shown::bits::LAYER | RED | priority,
                0,
            );
            table += 1;
        }
        if self.somarian_block_check_empty(original) {
            self.game.room_mut().block_on_switch = 0;
            self.clear(k);
            if picked {
                self.game.hero_mut().near_effect = 0;
                if self.is_overhead() {
                    self.game.hero_mut().carries = 0;
                }
            }
        }
    }

    pub fn somaria_block(&mut self, k: usize) {
        /// Where it sinks, above where it lies.
        const SINKS_ABOVE: u16 = 24;
        /// It can hurt so often, with so many turns between.
        const HURTS: u8 = 5;
        const HURTS_EVERY: u8 = 7;
        const COLLISION_X: [i8; PROBES] = [0, 0, -8, 8, 0, 0, 0, 0, 8, -8, -8, 8];
        const COLLISION_Y: [i8; PROBES] = [-8, 8, 0, 0, 0, 0, 0, 0, -8, 8, -8, 8];
        let cycle = self.state_g(k).wrapping_sub(1);
        self.set_state_g(k, cycle);
        if (cycle as i8) >= 0 {
            return;
        }
        self.set_state_g(k, 0);
        let mut picked = self.is_near_hero(k);
        if self.state_h(k) == 0 {
            if matches!(
                self.game.scene().step,
                0 | busy::TAKES_STEPS_NORTH | busy::TAKES_STEPS_SOUTH
            ) {
                self.handle_lift_logic(k);
                picked = self.is_near_hero(k);
            } else if picked && self.state_k(k) != 0 {
                if self.state_k(k) != IS_CARRIED {
                    self.latch_link_coordinates(k, IS_CARRIED.into());
                    self.latch_altitude_above_link(k);
                    self.set_state_k(k, IS_CARRIED);
                }
                self.latch_carried_position(k);
            }
            if self.game.scene().indoors != 0 {
                if self.state_k(k) == 0 && !self.is_overhead() && self.is_on_ground(k) {
                    if self.game.room().has_rails != 0 {
                        let mut j = usize::from(self.game.scene().frame) % towards::COUNT;
                        while j < PROBES {
                            let priority = self.object_priority(k);
                            let x = self.get_x(k).wrapping_add(i16::from(COLLISION_X[j]) as u16);
                            let y = self.get_y(k).wrapping_add(i16::from(COLLISION_Y[j]) as u16);
                            self.check_tile_collision_targeted(k, x, y);
                            self.set_object_priority(k, priority);
                            if ground::RAIL_ENDS.contains(&self.tile_attribute(k)) {
                                self.set_xy(k, x, y);
                                self.add_somaria_platform_poof(k);
                                if picked {
                                    self.game.hero_mut().near_effect = 0;
                                }
                                return;
                            }
                            j += towards::COUNT;
                        }
                    } else if !self.somaria_block_check_for_switch(k) && self.is_on_ground(k) {
                        self.game.room_mut().block_on_switch =
                            self.game.room().block_on_switch.wrapping_add(1);
                    }
                } else if picked {
                    self.game.room_mut().block_on_switch = 0;
                }
            }
        } else if picked {
            self.game.room_mut().block_on_switch = 0;
        }
        let mut old_y = self.latch_y_coord_to_z(k);
        let old_direction = self.direction(k);
        let mut old_priority = self.object_priority(k);
        self.set_object_priority(k, 0);
        let collision = self.check_tile_collision_class2(k);
        if self.game.scene().indoors != 0
            && self.state_l(k) != 0
            && self.tile_attribute(k) == ground::ENTERS_WATER
        {
            self.set_state_t(k, 1);
        }
        if collision && (!self.is_overhead() || self.game.hero().lift_state != 0) {
            self.block_hits_wall(k, old_priority);
        } else if !self.is_overhead() && self.is_on_ground(k) {
            self.set_direction(k, UNDER);
            let priority = self.object_priority(k);
            self.check_tile_collision(k);
            self.set_object_priority(k, priority);
            let attribute = self.tile_attribute(k);
            if attribute == ground::STAIR_LANDING {
                self.block_hits_wall(k, old_priority);
            } else if matches!(attribute, ground::MOVING_FLOOR | ground::ENTERS_WATER) {
                if self.game.room().collision != floors::FLOOR_MOVES {
                    if self.floor(k) == 0 && !self.is_on_ground(k) {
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
                || attribute & ground::GROUP == ground::HOLES
                    && !ground::RAIL_ENDS.contains(&attribute)
            {
                if !self.is_overhead() {
                    if picked {
                        self.game.hero_mut().near_effect = 0;
                    }
                    if self.timer(k) == 0 {
                        self.end_push();
                        self.clear(k);
                        return;
                    }
                }
            } else if attribute == ground::DEEP_WATER {
                if picked {
                    self.game.hero_mut().near_effect = 0;
                }
                if self.timer(k) == 0 {
                    self.set_y(k, self.get_y(k).wrapping_sub(SINKS_ABOVE));
                    self.transmute_to_splash(k);
                    return;
                }
            } else if matches!(attribute, ground::BELTS..=ground::LAST_BELT) {
                self.apply_conveyor(k);
                old_y = self.get_y(k);
            } else {
                self.set_timer(
                    k,
                    if self.state_l(k) | self.state_h(k) != 0 {
                        0
                    } else {
                        2
                    },
                );
            }
        }
        old_priority |= self.object_priority(k);
        if !self.is_overhead() {
            let timer = self.state_s(k).wrapping_sub(1);
            self.set_state_s(k, timer);
            if timer == 0 {
                self.set_state_s(k, 1);
                self.set_object_priority(k, 0);
                if self.check_basic_sprite_collision(k).is_some() {
                    self.set_state_s(k, HURTS_EVERY);
                    let step = self.step(k).wrapping_add(1);
                    self.set_step(k, step);
                    if step == HURTS {
                        self.somaria_block_fizzle_away(k);
                        return;
                    }
                }
            }
        }
        self.set_y(k, old_y);
        self.set_direction(k, old_direction);
        self.set_object_priority(k, old_priority);
        self.somaria_block_draw(k);
    }

    pub fn somaria_platform_poof(&mut self, k: usize) {
        /// The middle of a tile.
        const MIDDLE: u16 = TILE / 2;
        /// The tiles of both layers of a room are in one row.
        const ROW: usize = ROOM_TILES as usize;
        const LAYER: usize = ROW * ROW;
        const DIRECTION: [u8; 4] = [1, 0, 3, 2];
        let timer = self.aux_timer(k).wrapping_sub(1);
        self.set_aux_timer(k, timer);
        if (timer as i8) >= 0 {
            return;
        }
        self.clear(k);
        let x = self.get_x(k) / TILE * TILE + MIDDLE;
        let y = self.get_y(k) / TILE * TILE + MIDDLE;
        let floor = self.floor(k);
        if let Some(sprite) = self
            .runtime
            .spawn_sprite_dynamically(self.game, k, props::PLATFORM)
        {
            self.game.hero_mut().on_platform = 0;
            let [x_lo, x_hi] = x.to_le_bytes();
            let [y_lo, y_hi] = y.to_le_bytes();
            self.game.set_sprite_x_low(sprite, x_lo);
            self.game.set_sprite_x_high(sprite, x_hi);
            self.game.set_sprite_y_low(sprite, y_lo);
            self.game.set_sprite_y_high(sprite, y_hi);
            let position = usize::from(x % ROOM_DOTS / TILE)
                + usize::from(y % ROOM_DOTS / TILE) * ROW
                + if floor >= 1 { LAYER } else { 0 };
            let has_rail =
                |place: usize| self.game.tiles().kinds[place] & ground::GROUP == ground::RAILS;
            let mut direction = 0;
            if !has_rail(position - ROW) {
                direction += 1;
                if !has_rail(position + ROW) {
                    direction += 1;
                    if !has_rail(position - 1) {
                        direction += 1;
                    }
                }
            }
            self.game.set_sprite_scratch_d(sprite, DIRECTION[direction]);
            self.game.set_sprite_floor(sprite, 0);
        } else {
            self.somaria_block_draw(k);
        }
    }

    pub fn somaria_bullet(&mut self, k: usize) {
        /// It is small and slow at first. The last two pictures are then shown in turns.
        const STEPS: u8 = MASK.len() as u8;
        const TURNS: u8 = 3;
        const MASK: [u8; 6] = [7, 3, 1, 0, 0, 0];
        if self.game.scene().step == 0 {
            if self.game.scene().frame & MASK[usize::from(self.step(k))] == 0 {
                self.move_x(k);
                self.move_y(k);
            }
            if self.timer(k) == 0 {
                self.set_timer(k, TURNS);
                let mut step = self.step(k).wrapping_add(1);
                if step >= STEPS {
                    step = STEPS - 2;
                }
                self.set_step(k, step);
            }
            let sprite_hit = self.check_sprite_collision(k).is_some();
            let tile_hit =
                ((self.game.scene().frame ^ k as u8) & 1) != 0 && self.check_tile_collision(k) != 0;
            if sprite_hit || tile_hit {
                self.show_beam_hit(k);
            }
        }
        self.somaria_blast_draw(k);
    }

    pub(super) fn somaria_blast_draw(&mut self, k: usize) {
        const STEPS: usize = 6;
        /// A part that is not drawn, as a place.
        const NOT_THERE: u8 = BELOW_ZERO;
        /// The colours of the shot of a block, and of a guard's.
        const COLORS: [u8; 2] = [RED, shown::bits::colors(3)];
        const X0: [i8; STEPS * towards::COUNT] = [
            0, 0, 0, 0, 4, 4, 0, 0, 0, 0, 4, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ];
        const X1: [i8; STEPS * towards::COUNT] = [
            8, 8, 8, 8, 4, 4, 8, 8, 8, 8, 4, 4, 0, 0, 0, 0, 8, 8, 0, 0, 0, 0, 8, 8,
        ];
        const Y0: [u8; STEPS * towards::COUNT] = [
            0x80, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4, 4, 0, 0, 0, 0, 4, 4,
        ];
        const Y1: [u8; STEPS * towards::COUNT] = [
            0, 0, 0, 0, 8, 8, 0x80, 0, 0, 0, 8, 8, 0x80, 8, 8, 8, 4, 4, 0x80, 8, 8, 8, 4, 4,
        ];
        const FLAGS0: [u8; STEPS * towards::COUNT] = [
            0xc0, 0xc0, 0xc0, 0xc0, 0x80, 0xc0, 0x40, 0x40, 0x40, 0x40, 0, 0x40, 0x40, 0x40, 0x40,
            0x40, 0x40, 0xc0, 0, 0, 0, 0, 0, 0x80,
        ];
        const FLAGS1: [u8; STEPS * towards::COUNT] = [
            0x80, 0x80, 0x80, 0x80, 0x80, 0xc0, 0, 0, 0, 0, 0, 0x40, 0xc0, 0xc0, 0xc0, 0xc0, 0x40,
            0xc0, 0x80, 0x80, 0x80, 0x80, 0, 0x80,
        ];
        const CHAR0: [u8; STEPS * towards::COUNT] = [
            0xd2, 0xd2, 0xc6, 0xc6, 0xd4, 0xd4, 0xd2, 0xd2, 0xc6, 0xc6, 0xd3, 0xd3, 0xc5, 0xc5,
            0xc4, 0xc4, 0xc3, 0xc3, 0xc5, 0xc5, 0xc4, 0xc4, 0xc2, 0xc2,
        ];
        const CHAR1: [u8; STEPS * towards::COUNT] = [
            0xd2, 0xd2, 0xc6, 0xc6, 0xd3, 0xd3, 0xd2, 0xd2, 0xc6, 0xc6, 0xd4, 0xd4, 0xc5, 0xc5,
            0xc4, 0xc4, 0xc2, 0xc2, 0xc5, 0xc5, 0xc4, 0xc4, 0xc3, 0xc3,
        ];
        let Some(mut info) = self.return_if_outside_bounds(k) else {
            return;
        };
        info.flags |= COLORS[usize::from(self.item_to_link(k))];
        if self.object_priority(k) != 0 {
            info.flags |= shown::bits::LAYER;
        }
        let frame = usize::from(self.direction(k)) * STEPS + usize::from(self.step(k));
        let index = self.current_cel_index();
        cel::set_plain(
            self.game,
            index,
            info.x.wrapping_add(X0[frame] as u8),
            if Y0[frame] == NOT_THERE {
                cel::GONE
            } else {
                info.y.wrapping_add(Y0[frame])
            },
            CHAR0[frame],
            info.flags | FLAGS0[frame],
            0,
        );
        cel::set_plain(
            self.game,
            index + 1,
            info.x.wrapping_add(X1[frame] as u8),
            if Y1[frame] == NOT_THERE {
                cel::GONE
            } else {
                info.y.wrapping_add(Y1[frame])
            },
            CHAR1[frame],
            info.flags | FLAGS1[frame],
            0,
        );
    }
}
