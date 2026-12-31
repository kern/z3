use super::Mind;
use z3_engine::fields as at;
use z3_engine::sprite::SpriteHooks;
use z3_engine::sprite::SpriteSpawnInfo;
use z3_engine::sprite_state::SpriteField;

impl<H: SpriteHooks> Mind<'_, '_, H> {
    /// Rolls to and fro across the room.
    pub fn roller(&mut self, slot: usize) {
        const XY_VELOCITY: [i8; 6] = [-16, 16, 0, 0, -16, 16];
        if self.return_if_inactive(slot) {
            return;
        }
        self.check_damage_to_and_from_link(slot);
        if self.game.sprite(slot).main_delay() == 0 {
            self.game.set_sprite_main_delay(slot, 112);
            self.game
                .set_sprite_scratch_d(slot, self.game.sprite(slot).scratch_d() ^ 1);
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
            0 => {
                let d = self.direction_to_face_link(k) as usize;
                self.game.set_sprite_scratch_d(k, d as u8);
                let dx = self
                    .game
                    .get_u8(at::LINK_X_COORD)
                    .wrapping_sub(self.game.sprite(k).x_low());
                let dy = self
                    .game
                    .get_u8(at::LINK_Y_COORD)
                    .wrapping_add(8)
                    .wrapping_add(self.game.sprite(k).z())
                    .wrapping_sub(self.game.sprite(k).y_low());
                if dx.wrapping_add(16) < 32 || dy.wrapping_add(16) < 32 {
                    self.game.set_sprite_main_delay(k, DELAY[d]);
                    self.game.set_sprite_ai_state(k, 1);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, XV[d]);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, YV[d]);
                }
            }
            1 => {
                let collided = self.check_tile_collision(k) != 0;
                if collided || self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_sprite_main_delay(k, 96);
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
                        self.game.set_sprite_ai_state(k, 0);
                    }
                }
            }
        }
    }

    /// Follows the walls around a block.
    pub fn circler(&mut self, k: usize) {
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
            self.game.set_sprite_kind(k, 0x15);
            self.game.set_sprite_signed_field(
                k,
                SpriteField::VelocityX,
                if xv < 0 { -16 } else { 16 },
            );
            self.game.set_sprite_signed_field(
                k,
                SpriteField::VelocityY,
                if yv < 0 { -16 } else { 16 },
            );
        }
        self.check_damage_to_link(k);
    }

    /// Runs along the walls.
    pub fn spark(&mut self, slot: usize) {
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
        if self.game.get_u8(at::FRAME_COUNTER) & 1 == 0 {
            self.game
                .set_sprite_cel_flags(slot, self.game.sprite(slot).cel_flags() ^ 6);
        }
        if self.game.sprite(slot).ai_state() == 0 {
            self.game.set_sprite_ai_state(slot, 1);
            self.game.set_sprite_velocity_x(slot, 1);
            self.game.set_sprite_velocity_y(slot, 1);
            let mut collision = self.check_tile_collision(slot);
            self.game
                .set_sprite_signed_field(slot, SpriteField::VelocityX, -1);
            self.game
                .set_sprite_signed_field(slot, SpriteField::VelocityY, -1);
            collision |= self.check_tile_collision(slot);
            let direction = if collision < 4 {
                usize::from(if collision & 1 != 0 { 0_u8 } else { 1 })
            } else {
                usize::from(if collision & 4 != 0 { 2_u8 } else { 3 })
            };
            let kind_offset = usize::from(self.game.sprite(slot).kind() != 0x5c) * 4;
            self.game
                .set_sprite_scratch_d(slot, DIRECTIONS[kind_offset + direction]);
        }
        self.game.set_sprite_cel_flags(
            slot,
            (self.game.sprite(slot).cel_flags() & 0x3f)
                | CEL_FLAGS[usize::from(self.game.get_u8(at::FRAME_COUNTER) >> 2 & 3)],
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
            if aux2 == 6 {
                direction = usize::from(NEXT[direction]);
            }
        } else if self.game.sprite(slot).wall_collision() & MASK[direction] == 0 {
            self.game.set_sprite_aux2_delay(slot, 10);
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
        const DELAY: [u8; 10] = [40, 6, 3, 3, 3, 5, 1, 1, 3, 12];
        const DIR: [u8; 10] = [0, 1, 2, 3, 4, 5, 5, 6, 7, 6];
        if self.return_if_inactive(k) {
            return;
        }
        match self.game.sprite(k).ai_state() {
            0 => {
                if self.game.sprite(k).scratch_c() != 0 {
                    let b = self.game.sprite(k).scratch_b().wrapping_sub(1);
                    self.game.set_sprite_scratch_b(k, b);
                    if b == 0 {
                        self.game.set_sprite_ai_state(k, 1);
                    }
                    if self.game.get_u8(at::FRAME_COUNTER) & 3 == 0 {
                        self.sfx2(k, 0x22);
                    }
                } else {
                    self.game.set_sprite_scratch_b(k, 48);
                }
            }
            1 if self.game.sprite(k).main_delay() == 0 => {
                let a = self.game.sprite(k).scratch_a().wrapping_add(1);
                self.game.set_sprite_scratch_a(k, a);
                if a == 10 {
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_u8(
                        at::DUNG_FLAG_STATECHANGE_WATERPUZZLE,
                        self.game
                            .get_u8(at::DUNG_FLAG_STATECHANGE_WATERPUZZLE)
                            .wrapping_add(1),
                    );
                    self.sfx3(k, 0x25);
                } else {
                    self.game.set_sprite_main_delay(k, DELAY[usize::from(a)]);
                    self.game.set_sprite_scratch_d(k, DIR[usize::from(a)]);
                    self.sfx2(k, 0x22);
                }
            }
            _ => {}
        }
    }

    /// Fires at a hero who looks its way or stands before it.
    pub fn laser_eye(&mut self, k: usize, fires: &mut impl FnMut(&mut Self, usize)) {
        const DIRS: [u8; 4] = [2, 3, 0, 1];
        if self.return_if_inactive(k) {
            return;
        }
        match self.game.sprite(k).ai_state() {
            0 => {
                let d = self.game.sprite(k).scratch_d();
                if self.game.sprite(k).head_direction() == 0
                    && d != DIRS[(self.game.get_u8(at::LINK_DIRECTION_FACING) >> 1) as usize]
                {
                    self.game.set_sprite_graphics(k, 0)
                } else {
                    let delta = if d < 2 {
                        self.game
                            .get_u16(at::LINK_Y_COORD)
                            .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_Y))
                    } else {
                        self.game
                            .get_u16(at::LINK_X_COORD)
                            .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_X))
                    };
                    if delta.wrapping_add(16) < 32 {
                        self.game.set_sprite_main_delay(k, 32);
                        self.game.set_sprite_ai_state(k, 1)
                    } else {
                        self.game.set_sprite_graphics(k, 0)
                    }
                }
            }
            1 => {
                self.game.set_sprite_graphics(k, 1);
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 0);
                    fires(self, k);
                    self.game.set_sprite_aux4_delay(k, 12)
                }
            }
            _ => {}
        }
    }

    /// Fires that turn around a middle.
    pub fn firebar(&mut self, k: usize) {
        const INC: [i16; 4] = [-2, 2, -1, 1];
        if self.return_if_inactive(k) {
            return;
        }
        self.game
            .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
        let j = (self.game.sprite(k).kind() - 0x7e) as usize
            + usize::from(self.game.get_u8(at::CUR_PALACE_INDEX_X2) == 18) * 2;
        let angle = (self.game.sprite(k).scratch_a() as i16
            | (self.game.sprite(k).scratch_b() as i16) << 8)
            .wrapping_add(INC[j])
            & 0x1ff;
        self.game.set_sprite_scratch_a(k, angle as u8);
        self.game.set_sprite_scratch_b(k, (angle >> 8) as u8);
    }

    /// Moves along its wall and fires.
    pub fn cannon(
        &mut self,
        slot: usize,
        spawns: &mut impl FnMut(&mut Self, usize, u8, usize) -> Option<(usize, SpriteSpawnInfo)>,
    ) {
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
            self.game.set_sprite_main_delay(slot, 128);
            self.game
                .set_sprite_scratch_a(slot, self.game.sprite(slot).scratch_a() ^ 1);
        }
        let movement = usize::from(self.game.sprite(slot).scratch_a());
        self.game
            .set_sprite_signed_field(slot, SpriteField::VelocityX, X_VELOCITY[movement]);
        self.game
            .set_sprite_signed_field(slot, SpriteField::VelocityY, Y_VELOCITY[movement]);
        self.move_xy(slot);
        if ((slot << 2).wrapping_add(usize::from(self.game.get_u8(at::FRAME_COUNTER)))) & 31 == 0 {
            self.game.set_sprite_aux2_delay(slot, 16);
        }
        if self.game.sprite(slot).aux2_delay() != 1 || self.game.sprite(slot).pause() != 0 {
            return;
        }
        if let Some((spawned, info)) = spawns(self, slot, 0x6b, 13) {
            self.sfx3(slot, 7);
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
            self.game
                .set_sprite_flags2(spawned, (self.game.sprite(spawned).flags2() & 0xf0) | 1);
            self.game
                .set_sprite_flags3(spawned, self.game.sprite(spawned).flags3() | 0x47);
            self.game.set_sprite_deflection_bits(
                spawned,
                self.game.sprite(spawned).deflection_bits() | 0x44,
            );
            self.game.set_sprite_main_delay(spawned, 32);
        }
    }

    /// Draws in whoever comes near.
    pub fn sand_pit(&mut self, slot: usize) {
        const OPENING_GRAPHICS: [u8; 4] = [5, 4, 3, 3];
        const CLOSING_GRAPHICS: [u8; 4] = [3, 3, 4, 5];
        if self.return_if_inactive(slot) {
            return;
        }
        let paired = usize::from(self.game.sprite(slot).head_direction());
        if self.game.sprite(paired).state() == 6 {
            self.game
                .set_sprite_state(slot, self.game.sprite(paired).state());
            self.game
                .set_sprite_main_delay(slot, self.game.sprite(paired).main_delay());
            self.game
                .set_sprite_flags2(slot, self.game.sprite(slot).flags2().wrapping_add(4));
            return;
        }
        if self.game.sprite(slot).graphics() < 3 && self.check_damage_same_layer(slot) {
            self.link_cancel_dash();
            if self.game.get_u8(at::BUTTONS_PRESSED_2) & 16 == 0 {
                self.game.set_u8(at::LINK_PREVENT_FROM_MOVING, 1);
            }
            self.apply_speed_towards_link(slot, 16);
            let y_velocity = self.game.sprite(slot).velocity_y();
            let y_magnitude = if (y_velocity as i8) < 0 {
                0_u8.wrapping_sub(y_velocity)
            } else {
                y_velocity
            };
            let y_total = u16::from(y_magnitude) + u16::from(self.game.sprite(slot).scratch_a());
            self.game.set_sprite_scratch_a(slot, y_total as u8);
            if y_total >= 256 {
                self.game.set_u16(
                    at::DRAG_PLAYER_Y,
                    if (y_velocity as i8) < 0 { 1 } else { 0xffff },
                );
            }
            let x_velocity = self.game.sprite(slot).velocity_x();
            let x_magnitude = if (x_velocity as i8) < 0 {
                0_u8.wrapping_sub(x_velocity)
            } else {
                x_velocity
            };
            let x_total = u16::from(x_magnitude) + u16::from(self.game.sprite(slot).scratch_b());
            self.game.set_sprite_scratch_b(slot, x_total as u8);
            if x_total >= 256 {
                self.game.set_u16(
                    at::DRAG_PLAYER_X,
                    if (x_velocity as i8) < 0 { 1 } else { 0xffff },
                );
            }
        }
        match self.game.sprite(slot).ai_state() {
            0 => {
                self.game.set_sprite_graphics(slot, 6);
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.set_sprite_ai_state(slot, 1);
                    self.game.set_sprite_main_delay(slot, 63);
                }
            }
            1 => {
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(slot, 2);
                    self.game.set_sprite_main_delay(slot, 0xff);
                } else {
                    self.game
                        .set_sprite_graphics(slot, OPENING_GRAPHICS[usize::from(delay >> 4)]);
                }
            }
            2 => {
                if self.game.get_u8(at::FRAME_COUNTER) & 15 == 0 {
                    let graphics = self.game.sprite(slot).graphics().wrapping_add(1);
                    self.game
                        .set_sprite_graphics(slot, if graphics >= 3 { 0 } else { graphics });
                }
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.set_sprite_main_delay(slot, 63);
                    self.game.set_sprite_ai_state(slot, 3);
                }
            }
            3 => {
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(slot, 0);
                    self.game.set_sprite_main_delay(slot, 32);
                } else {
                    self.game
                        .set_sprite_graphics(slot, CLOSING_GRAPHICS[usize::from(delay >> 4)]);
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
        if self.return_if_inactive(slot) {
            return;
        }
        self.check_tile_collision(slot);
        let _ = self.check_damage_to_link(slot);
        match self.game.sprite(slot).ai_state() {
            0 => {
                if ((slot as u8) ^ self.game.get_u8(at::FRAME_COUNTER)) & 3 == 0 {
                    looks_out(self, slot, self.game.sprite(slot).scratch_d());
                    self.game.set_sprite_scratch_d(
                        slot,
                        self.game.sprite(slot).scratch_d().wrapping_add(1),
                    );
                }
                self.game
                    .set_sprite_scratch_d(slot, self.game.sprite(slot).scratch_d() & 63);
            }
            3 => {
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(slot, 4);
                    self.game.set_sprite_main_delay(slot, 80);
                    self.prep_load_palette(slot);
                } else {
                    if delay == 15 {
                        fires(self, slot);
                    }
                    self.game.set_sprite_cel_flags(
                        slot,
                        self.game.sprite(slot).cel_flags() ^ (delay >> 1 & 0xe),
                    );
                }
            }
            _ => {
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.set_sprite_ai_state(slot, 0);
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
        const FLAGS: [u8; 4] = [4, 2, 8, 2];
        if self.return_if_inactive(k) {
            return;
        }
        if !is_hammered(self, k) {
            let delay = self.game.sprite(k).main_delay();
            if delay == 0 {
                self.game.set_sprite_cel_flags(k, 4);
                if self.check_damage_to_link(k) {
                    self.game.set_sprite_main_delay(k, 8);
                }
                return;
            }
            if delay != 1 {
                self.game
                    .set_sprite_cel_flags(k, FLAGS[usize::from((delay >> 1) & 3)]);
                return;
            }
        }
        self.game.set_sprite_state(k, 0);
        if let Some(j) = becomes_bomb(self, k) {
            self.game.set_sprite_state(j, 6);
            self.game.set_sprite_scratch_c(j, 2);
            self.game.set_sprite_cel_flags(j, 2);
            self.game.set_sprite_flags4(j, 9);
            self.game.set_sprite_aux1_delay(j, 31);
            self.game.set_sprite_flags2(j, 3);
            let pan = hears_from(self, k);
            self.game.set_u8(at::SOUND_EFFECT_1, pan | 12);
        }
    }

    /// Is hit to change the pegs.
    pub fn switch(
        &mut self,
        k: usize,
        stops_dash: &mut impl FnMut(&mut Self),
        sparkles: &mut impl FnMut(&mut Self, usize, u8, u8),
    ) {
        if self.return_if_inactive(k) {
            return;
        }
        if self.check_damage_same_layer(k) {
            self.nullify_hookshot_drag();
            self.game.set_u8(at::LINK_SPEED_SETTING, 0);
            stops_dash(self);
        }
        if self.game.sprite(k).main_delay() == 0 {
            let a = self.game.get_u8(at::FRAME_COUNTER) & 7;
            let b = self.random() & 7;
            sparkles(self, k, a, b);
            self.game.set_sprite_main_delay(k, 31);
        }
        let f = self.game.sprite(k).scratch_f();
        if f == 0 {
            if (self.game.get_u8(at::BUTTON_B_FRAMES).wrapping_sub(9) as i8) < 0 {
                self.check_damage_from_link(k);
            }
        } else {
            self.game.set_sprite_scratch_f(k, f.wrapping_sub(1));
            if f == 11 {
                self.game.set_u16(
                    at::ORANGE_BLUE_BARRIER_STATE,
                    self.game.get_u16(at::ORANGE_BLUE_BARRIER_STATE) ^ 1,
                );
                self.game.set_u8(at::SUBMODULE_INDEX, 22);
                self.sfx3(k, 0x25);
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
        const DIR: [u8; 4] = [4, 6, 0, 2];
        const JOY: [u8; 4] = [1, 2, 4, 8];
        const XV: [i8; 4] = [-16, 16, 0, 0];
        const YV: [i8; 4] = [0, 0, -16, 16];
        if self.return_if_inactive(k) {
            return;
        }
        blocks_others(self, k);
        let on_switch = is_on_switch(self, k);
        self.game
            .set_u8(at::DUNG_FLAG_STATECHANGE_WATERPUZZLE, u8::from(on_switch));
        self.move_xy(k);
        self.get_16bit_coords(k);
        self.check_tile_collision2(k);
        self.game.set_sprite_velocity_x(k, 0);
        self.game.set_sprite_velocity_y(k, 0);
        let mut j;
        if self.check_damage_same_layer(k) {
            self.game.set_sprite_main_delay(k, 7);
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
                self.game.set_sprite_aux1_delay(k, 13);
            }
            let near = x
                .wrapping_sub(self.game.get_u16(at::LINK_X_COORD))
                .wrapping_add(16)
                < 35
                && y.wrapping_sub(self.game.get_u16(at::LINK_Y_COORD))
                    .wrapping_add(12)
                    < 36;
            // The C expression short-circuits before direction_to_face_link,
            // which also writes tmp_counter in memory.
            j = if near {
                usize::from(self.direction_to_face_link(k))
            } else {
                0
            };
            if near
                && self.game.get_u8(at::LINK_DIRECTION_FACING) == DIR[j]
                && self.game.get_u8(at::LINK_IS_RUNNING) == 0
            {
                self.game.set_u8(at::LINK_IS_NEAR_MOVEABLE_STATUE, 1);
                self.game.set_sprite_scratch_a(k, 1);
                if self.game.get_u8(at::LINK_GRABBING_WALL) & 2 == 0
                    || JOY[j] & self.game.get_u8(at::BUTTONS_HELD) == 0
                    || self.game.get_u8(at::LINK_Y_VEL) | self.game.get_u8(at::LINK_X_VEL) == 0
                {
                    return;
                }
                j ^= 1;
                self.game.set_sprite_velocity_x(k, XV[j] as u8);
                self.game.set_sprite_velocity_y(k, YV[j] as u8);
            } else {
                if self.game.sprite(k).scratch_a() != 0 {
                    self.game.set_sprite_scratch_a(k, 0);
                    self.game.set_u8(at::LINK_SPEED_SETTING, 0);
                    self.game.set_u8(at::LINK_GRABBING_WALL, 0);
                    self.game.set_u8(at::LINK_IS_NEAR_MOVEABLE_STATUE, 0);
                    self.game.set_u8(
                        at::LINK_CANT_CHANGE_DIRECTION,
                        self.game.get_u8(at::LINK_CANT_CHANGE_DIRECTION) & !1,
                    );
                }
                return;
            }
        }
        if self.game.get_u8(at::LINK_GRABBING_WALL) & 2 == 0 {
            self.nullify_hookshot_drag();
        }
        if self.game.sprite(k).wall_collision() & 15 == 0 && self.game.sprite(k).aux4_delay() == 0 {
            self.sfx2(k, 0x22);
            self.game.set_sprite_aux4_delay(k, 8);
        }
    }

    /// A head of stone that spits.
    pub fn gorgon(&mut self, k: usize, spits: &mut impl FnMut(&mut Self, usize) -> Option<usize>) {
        if self.game.get_u8(at::PLAYER_IS_INDOORS) == 0 {
            self.game.set_sprite_velocity_x(k, 255);
            self.game.set_sprite_subtype(k, 255);
            if !(self.check_tile_collision(k) != 0) || self.return_if_inactive(k) {
                return;
            }
            self.game.set_sprite_kind(k, 0x19);
            self.load_properties(k);
            self.game
                .set_sprite_scratch_e(k, self.game.sprite(k).scratch_e().wrapping_add(1));
            self.game
                .set_sprite_x_low(k, self.game.sprite(k).x_low().wrapping_add(8));
            self.game
                .set_sprite_y_low(k, self.game.sprite(k).y_low().wrapping_sub(8));
            self.sfx3(k, 0x19);
            self.game.set_sprite_deflection_bits(k, 0x80);
        } else {
            if self.return_if_inactive(k) {
                return;
            }
            let s = self.game.sprite(k).subtype2().wrapping_add(1);
            self.game.set_sprite_subtype2(k, s);
            if s & 0x7f == 0
                && self.game.sprite(k).floor() == self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL)
                && let Some(j) = spits(self, k)
            {
                self.game
                    .set_sprite_deflection_bits(j, self.game.sprite(j).deflection_bits() | 8);
                self.game.set_sprite_bump_damage(j, 4);
            }
        }
    }

    /// Spits towards the hero, from a face on each side.
    pub fn four_way_shooter(
        &mut self,
        k: usize,
        spits: &mut impl FnMut(&mut Self, usize) -> Option<usize>,
    ) {
        const XO: [i8; 4] = [12, -12, 0, 0];
        const YO: [i8; 4] = [0, 0, 12, -12];
        const V: [i8; 6] = [0, 0, 40, -40, 0, 0];
        if self.return_if_inactive(k) {
            return;
        }
        let delay = self.game.sprite(k).main_delay();
        if delay == 24 {
            if let Some(j) = spits(self, k) {
                self.game
                    .set_sprite_deflection_bits(j, self.game.sprite(j).deflection_bits() | 8);
                self.game.set_sprite_bump_damage(j, 4);
                let i = self.direction_to_face_link(j) as usize;
                self.game.set_sprite_velocity_x(j, V[i + 2] as u8);
                self.game.set_sprite_velocity_y(j, V[i] as u8);
                self.set_sprite_x(j, self.sprite_x(j).wrapping_add_signed(XO[i] as i16));
                self.set_sprite_y(j, self.sprite_y(j).wrapping_add_signed(YO[i] as i16));
            }
        } else if delay == 0
            && self.game.get_u8(at::BUTTON_B_FRAMES) != 0
            && self.game.sprite(k).floor() == self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL)
        {
            self.game.set_sprite_main_delay(k, 32);
        }
    }

    /// Rises to close a way.
    pub fn barrier(&mut self, k: usize) {
        if self.return_if_inactive(k) {
            return;
        }
        if (self.check_damage_from_link(k) != 0) && self.game.get_u8(at::LINK_SWORD_TYPE) < 2 {
            self.game.set_sprite_hit_timer(k, 0);
            self.attempt_damage_to_link_plus_recoil(k);
            if self.game.get_u8(at::COUNTDOWN_FOR_BLINK) == 0 {
                self.game.set_u8(at::LINK_ELECTROCUTE_ON_TOUCH, 64);
            }
        }
        if self
            .game
            .get_u16(at::LINK_Y_COORD)
            .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_Y))
            .wrapping_add(8)
            < 24
            && self
                .game
                .get_u16(at::LINK_X_COORD)
                .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_X))
                .wrapping_add(32)
                < 64
            && (self.game.get_u8(at::LINK_ACTUAL_VEL_Y).wrapping_sub(1) as i8) < 0
        {
            self.game.set_u8(at::LINK_ELECTROCUTE_ON_TOUCH, 64);
            self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 12);
            self.game.set_u8(at::LINK_AUXILIARY_STATE, 1);
            self.game.set_u8(at::LINK_GIVE_DAMAGE, 2);
            self.game.set_u8(at::LINK_ACTUAL_VEL_X, 0);
            self.game.set_u8(at::LINK_ACTUAL_VEL_Y, 48);
        }
    }

    /// Throws back whoever touches it.
    pub fn bumper(&mut self, k: usize, ends_swim: &mut impl FnMut(&mut Self)) {
        const V: [i8; 4] = [0, 2, -2, 0];
        if self.return_if_inactive(k) {
            return;
        }
        self.check_tile_collision(k);
        if self.game.get_u8(at::LINK_CAPE_MODE) == 0 && self.check_damage_same_layer(k) {
            self.link_cancel_dash();
            self.game.set_sprite_main_delay(k, 32);
            let (x, y) = self.aim_signed(k, 0x30);
            let joy = self.game.get_u8(at::BUTTONS_HELD);
            self.game.set_i8(
                at::LINK_ACTUAL_VEL_Y,
                y.wrapping_add(V[(joy >> 2 & 3) as usize]),
            );
            self.game
                .set_i8(at::LINK_ACTUAL_VEL_X, x.wrapping_add(V[(joy & 3) as usize]));
            self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 20);
            ends_swim(self);
            self.sfx3(k, 0x32)
        }
        for j in (0..16).rev() {
            if (j ^ self.game.get_u8(at::FRAME_COUNTER) as usize) & 3 != 0
                || self.game.sprite(j).z() != 0
                || self.game.sprite(j).state() < 9
                || (self.game.sprite(j).flags3() | self.game.sprite(j).flags4()) & 0x40 != 0
            {
                continue;
            }
            let x = self.sprite_x(j);
            let y = self.sprite_y(j);
            if self
                .game
                .get_u16(at::CUR_SPRITE_X)
                .wrapping_sub(x)
                .wrapping_add(16)
                < 32
                && self
                    .game
                    .get_u16(at::CUR_SPRITE_Y)
                    .wrapping_sub(y)
                    .wrapping_add(16)
                    < 32
            {
                self.game.set_sprite_scratch_f(j, 15);
                let (rx, ry) = self.aim_at_signed(k, x, y, 0x40);
                self.game
                    .set_sprite_signed_field(j, SpriteField::RecoilY, ry);
                self.game
                    .set_sprite_signed_field(j, SpriteField::RecoilX, rx);
                self.game.set_sprite_main_delay(k, 32);
                self.sfx3(k, 0x32)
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
        const FLAGS: [u8; 4] = [0, 0x40, 0xc0, 0x80];
        let screen = self.game.get_u8(at::OVERWORLD_SCREEN_INDEX);
        if screen == 0x1b {
            begins_drawing(self, k);
            if self.return_if_inactive(k) {
                return;
            }
            let x = self
                .game
                .get_u16(at::CUR_SPRITE_X)
                .wrapping_sub(self.game.get_u16(at::LINK_X_COORD))
                .wrapping_add(0x40);
            let y = self
                .game
                .get_u16(at::CUR_SPRITE_Y)
                .wrapping_sub(self.game.get_u16(at::LINK_Y_COORD))
                .wrapping_add(0xf);
            if x < 0x51 && y < 0x12 {
                self.game.set_u8(at::SUBMODULE_INDEX, 35);
                self.game.set_u8(at::LINK_TRIGGERED_BY_WHIRLPOOL_SPRITE, 1);
                self.game.set_u8(at::SUBSUBMODULE_INDEX, 0);
                self.game.set_u8(at::LINK_ACTUAL_VEL_Y, 0);
                self.game.set_u8(at::LINK_ACTUAL_VEL_X, 0);
                self.game.set_u8(at::LINK_PLAYER_HANDLER_STATE, 20);
                self.game.set_u8(
                    at::LAST_LIGHT_VS_DARK_WORLD,
                    self.game.get_u8(at::OVERWORLD_SCREEN_INDEX) & 0x40,
                )
            }
        } else {
            self.game.set_sprite_cel_flags(
                k,
                self.game.sprite(k).cel_flags() & 0x3f
                    | FLAGS[(self.game.get_u8(at::FRAME_COUNTER) >> 3 & 3) as usize],
            );
            makes_room(self, 4);
            self.game.set_u16(
                at::CUR_SPRITE_X,
                self.game.get_u16(at::CUR_SPRITE_X).wrapping_sub(5),
            );
            is_shown(self, k);
            if self.return_if_inactive(k) {
                return;
            }
            if self.check_damage_same_layer(k) {
                if self.game.sprite(k).scratch_a() == 0 {
                    self.game.set_u8(at::SUBMODULE_INDEX, 46);
                    self.game.set_u8(at::SUBSUBMODULE_INDEX, 0)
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
        if self.return_if_paused(k) {
            return;
        }
        let mut shatter = self.game.sprite(k).hit_timer() != 0;
        if !shatter {
            self.game.set_sprite_ignore_projectile(k, 1);
            match self.game.sprite(k).ai_state() {
                0 => {
                    gets_up(self, k);
                    self.game.set_sprite_ai_state(k, 1);
                    self.game.set_sprite_main_delay(k, 128)
                }
                1 => {
                    let delay = self.game.sprite(k).main_delay();
                    if delay == 0 {
                        self.game.set_sprite_ai_state(k, 2);
                        self.game.set_sprite_main_delay(k, 16);
                        self.apply_speed_towards_link(k, 32)
                    } else {
                        if delay >= 0x40 {
                            self.game
                                .set_sprite_signed_field(k, SpriteField::VelocityZ, 4);
                            self.move_z(k)
                        }
                        self.tile_spins(k)
                    }
                }
                2 => {
                    self.game.set_sprite_ignore_projectile(k, 0);
                    let delay = self.game.sprite(k).main_delay();
                    if delay != 0 && delay & 3 == 0 {
                        self.apply_speed_towards_link(k, 32)
                    }
                    if !self.check_damage_to_and_from_link(k) {
                        self.move_xy(k);
                        self.game.set_u16(
                            at::CUR_SPRITE_Y,
                            self.game
                                .get_u16(at::CUR_SPRITE_Y)
                                .wrapping_sub(self.game.sprite(k).z() as u16),
                        );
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
        let s = self.game.sprite(k).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(k, s);
        self.game.set_sprite_graphics(k, s >> 2 & 1);
        if (k ^ self.game.get_u8(at::FRAME_COUNTER) as usize) & 7 == 0 {
            self.sfx2(k, 7)
        }
    }

    /// Slides to and fro between walls and statues.
    pub fn sliding_block(
        &mut self,
        k: usize,
        meets_statue: &mut impl FnMut(&mut Self, usize) -> bool,
    ) {
        if self.return_if_inactive(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        self.move_xy(k);
        self.check_tile_collision(k);
        if self.game.sprite(k).main_delay() == 0
            && (!meets_statue(self, k) || self.game.sprite(k).wall_collision() & 15 != 0)
        {
            self.game.set_sprite_main_delay(k, 4);
            self.game.set_sprite_signed_field(
                k,
                SpriteField::VelocityX,
                self.game
                    .sprite(k)
                    .signed_field(SpriteField::VelocityX)
                    .wrapping_neg(),
            );
            self.sfx2(k, 5)
        }
    }

    /// A block of the floor that trembles, shoots at the hero and comes back.
    pub fn loose_block(&mut self, k: usize, changes_tile: &mut impl FnMut(&mut Self, usize, u8)) {
        if self.return_if_inactive(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        let state = self.game.sprite(k).ai_state();
        let delay = self.game.sprite(k).main_delay();
        if state == 0 {
            changes_tile(self, k, 0);
            self.game.set_sprite_ai_state(k, 1);
            self.game.set_sprite_main_delay(k, 64);
            self.game.set_sprite_aux1_delay(k, 105)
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
                    if delay >> 1 & 1 != 0 { -8 } else { 8 },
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
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_sprite_aux1_delay(k, 64)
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
                self.game.set_sprite_state(k, 0);
                changes_tile(self, k, 2)
            }
        }
    }
}
