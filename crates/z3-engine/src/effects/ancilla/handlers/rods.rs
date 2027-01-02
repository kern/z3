//! What the rods shoot, and flames.

use super::*;

/// The cels of each picture of ice.
const ICE_PARTS: usize = 4;
/// Turns of each picture of a shot of ice.
const ICE_TURNS: u8 = 3;
/// Turns of each picture of flames, and how long they burn.
const FLAME_TURNS: u8 = 8;
const FLAMES_FOR: u8 = 31;
const RED: u8 = shown::bits::colors(1);
const BLUE: u8 = shown::bits::colors(2);
/// The fire's pictures, from the last one on.
const FLAME_PICTURES: [u8; 3] = [0xa2, 0xa0, 0x8e];

impl<R: AncillaRuntime> Ancilla<'_, '_, R> {
    pub fn add_lamp_flame(&mut self, kind: u8, limit: u8) -> Option<usize> {
        const BURNS_FOR: u8 = 23;
        const X: [i8; 4] = [0, 0, -20, 18];
        const Y: [i8; 4] = [-16, 24, 4, 4];
        let k = self.add_ancilla(kind, limit)?;
        self.set_item_to_link(k, 0);
        self.set_aux_timer(k, 0);
        self.set_timer(k, BURNS_FOR);
        let direction = usize::from(self.game.hero().facing >> 1);
        self.set_direction(k, direction as u8);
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
        self.game.sounds_mut().effect_a =
            frame_support::calculate_sfx_pan(self.game, self.get_x(k)) | act::BURNS;
        Some(k)
    }

    /// A shot of fire becomes flames.
    fn catch_fire(&mut self, k: usize) {
        self.set_step(k, 1);
        self.set_timer(k, FLAMES_FOR);
        self.set_sprite_count(k, PFLAGS[usize::from(effect::ARROW)]);
    }

    /// A shot of ice breaks.
    fn break_ice(&mut self, k: usize) {
        const TURNS: u8 = 4;
        self.set_kind(k, effect::ICE_HIT);
        self.set_sprite_count(k, PFLAGS[usize::from(effect::ICE_HIT)]);
        self.set_item_to_link(k, 0);
        self.set_aux_timer(k, TURNS);
    }

    pub fn add_fire_rod_shot(&mut self, kind: u8, _limit: u8) -> Option<usize> {
        /// A shot of a block or a sword is faster, the better the sword.
        const SWORDS: usize = 3;
        const TURNS: u8 = 3;
        const X: [i8; 4] = [0, 0, -8, 16];
        const Y: [i8; 4] = [-8, 16, 3, 3];
        const X_VEL: [i8; 4] = [0, 0, -64, 64];
        const Y_VEL: [i8; 4] = [-64, 64, 0, 0];
        const X_VEL2: [i8; SWORDS * towards::COUNT] = [0, 0, -40, 40, 0, 0, -48, 48, 0, 0, -64, 64];
        const Y_VEL2: [i8; SWORDS * towards::COUNT] = [-40, 40, 0, 0, -48, 48, 0, 0, -64, 64, 0, 0];

        let Some(mut k) = self.alloc_init(kind, 1) else {
            if kind != effect::BLOCK_SHOT {
                self.runtime.refund_magic(self.game, 0);
            }
            return None;
        };
        let allocated_k = k;
        if kind != effect::BLOCK_SHOT {
            frame_support::ancilla_sfx2_near(self.game, act::SHOOTS_FIRE);
        }
        self.set_kind(k, kind);
        self.set_sprite_count(k, PFLAGS[usize::from(kind)]);
        self.set_timer(k, TURNS);
        self.set_step(k, 0);
        self.set_item_to_link(k, 0);
        self.set_object_priority(k, 0);
        self.set_state_u(k, 0);
        let mut direction = usize::from(self.game.hero().facing >> 1);
        self.set_direction(k, direction as u8);
        if self.check_initial_tile_a(k) < 0 {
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
            if kind != effect::BLOCK_SHOT {
                self.set_x_velocity(k, X_VEL[direction] as u8);
                self.set_y_velocity(k, Y_VEL[direction] as u8);
            } else {
                direction += usize::from(self.game.pack().sword.wrapping_sub(2)) * towards::COUNT;
                self.set_x_velocity(k, X_VEL2[direction] as u8);
                self.set_y_velocity(k, Y_VEL2[direction] as u8);
            }
            self.set_floor(k, self.game.hero().layer);
            self.set_floor2(k, self.game.hero().collision_layer);
        } else if kind == effect::BLOCK_SHOT {
            self.show_beam_hit(k);
        } else {
            self.catch_fire(k);
            k = usize::from(self.game.hero().facing >> 1);
            self.sfx2_pan(k, act::BURNS);
        }
        Some(allocated_k)
    }

    /// Exact port of `AncillaAdd_IceRodShot`.
    pub fn add_ice_rod_shot(&mut self, kind: u8, limit: u8) -> Option<usize> {
        /// Before the first picture.
        const NONE_YET: u8 = u8::MAX;
        const DELAY: u8 = 6;
        const X: [i8; 4] = [0, 0, -20, 20];
        const Y: [i8; 4] = [-16, 24, 8, 8];
        const X_VEL: [i8; 4] = [0, 0, -48, 48];
        const Y_VEL: [i8; 4] = [-48, 48, 0, 0];

        let Some(k) = self.add_ancilla(kind, limit) else {
            self.runtime.refund_magic(self.game, 0);
            return None;
        };
        self.game.sounds_mut().effect_a =
            frame_support::link_calculate_sfx_pan(self.game) | act::SHOOTS_ICE;
        self.set_step(k, 0);
        self.set_arr25(k, 0);
        self.set_item_to_link(k, NONE_YET);
        self.set_state_l(k, 1);
        self.set_aux_timer(k, ICE_TURNS);
        self.set_arr3(k, DELAY);
        let direction = usize::from(self.game.hero().facing >> 1);
        self.set_direction(k, direction as u8);
        self.set_y_velocity(k, Y_VEL[direction] as u8);
        self.set_x_velocity(k, X_VEL[direction] as u8);

        if self.check_initial_tile_a(k) < 0 {
            let x = self
                .game
                .hero()
                .x
                .wrapping_add(i16::from(X[direction]) as u16);
            let y = self
                .game
                .hero()
                .y
                .wrapping_add(i16::from(Y[direction]) as u16);
            if x.wrapping_sub(self.game.camera().back_x) >= HALF_ROOM
                || y.wrapping_sub(self.game.camera().back_y) >= HALF_ROOM
            {
                self.clear(k);
                return None;
            }
            self.set_xy(k, x, y);
        } else {
            self.break_ice(k);
        }
        Some(k)
    }

    pub fn ice_rod_sparkle(&mut self, k: usize) {
        /// As many pictures as it lasts turns of four.
        const PICTURES: usize = 4;
        const X: [u8; PICTURES * ICE_PARTS] = [2, 7, 6, 1, 1, 7, 7, 1, 0, 7, 8, 1, 4, 9, 4, 0xff];
        const Y: [u8; PICTURES * ICE_PARTS] = [2, 3, 8, 7, 1, 1, 7, 7, 1, 0, 7, 8, 0xff, 4, 9, 4];
        const CHAR: [u8; PICTURES * ICE_PARTS] = [
            0x83, 0x83, 0x83, 0x83, 0xb6, 0x80, 0xb6, 0x80, 0xb7, 0xb6, 0xb7, 0xb6, 0xb7, 0xb6,
            0xb7, 0xb6,
        ];
        if self.timer(k) == 0 {
            self.clear(k);
        }
        if self.game.scene().step == 0 {
            self.move_x(k);
            self.move_y(k);
        }
        let Some(mut info) = self.return_if_outside_bounds(k) else {
            return;
        };
        if let Some(j) = (0..effect::COUNT)
            .rev()
            .find(|&j| self.kind(j) == effect::ICE_SHOT)
            && self.object_priority(j) != 0
        {
            info.flags = shown::bits::LAYER;
        }
        let region = if self.game.drawing().sorts != 0 {
            if self.floor(k) != 0 { b'E' } else { b'D' }
        } else {
            b'A'
        };
        self.runtime
            .allocate_cel_region(self.game, region, ICE_PARTS as u8 * CEL);
        let index = self.current_cel_index();
        let frame = usize::from(self.timer(k)) / ICE_PARTS * ICE_PARTS;
        for (cel_offset, i) in (0..ICE_PARTS).rev().enumerate() {
            cel::set_plain(
                self.game,
                index + cel_offset,
                info.x.wrapping_add(X[frame + i]),
                info.y.wrapping_add(Y[frame + i]),
                CHAR[frame + i],
                info.flags | BLUE,
                0,
            );
        }
    }

    pub fn add_ice_rod_sparkle(&mut self, k: usize) {
        const EVERY: u8 = 5;
        const TURNS: u8 = 15;
        const X_VEL: [i8; 4] = [0, 0, -4, 4];
        const Y_VEL: [i8; 4] = [-4, 4, 0, 0];
        if self.game.scene().step != 0 {
            return;
        }
        let counter = self.arr4(k).wrapping_sub(1);
        self.set_arr4(k, counter);
        if (counter as i8) >= 0 {
            return;
        }
        self.set_arr4(k, EVERY);
        if let Some(j) = self.alloc_high() {
            self.set_kind(j, effect::ICE_SPARKLE);
            self.set_timer(j, TURNS);
            let direction = usize::from(self.direction(k));
            self.set_x_velocity(j, X_VEL[direction] as u8);
            self.set_y_velocity(j, Y_VEL[direction] as u8);
            self.set_x_low(j, self.x_low(k));
            self.set_y_low(j, self.y_low(k));
            self.set_floor(j, self.floor(k));
            self.set_sprite_count(j, 0);
        }
    }

    pub fn fire_shot_draw(&mut self, k: usize) {
        const PICTURES: usize = 4;
        /// Turns of each picture. There is room for a cel more in each than it has.
        const TURNS: usize = 4;
        const PARTS: usize = 4;
        const X: [u8; PICTURES * PARTS] = [7, 0, 8, 0, 8, 4, 0, 0, 2, 8, 0, 0, 1, 4, 9, 0];
        const Y: [u8; PICTURES * PARTS] = [1, 4, 9, 0, 7, 0, 8, 0, 8, 4, 0, 0, 2, 8, 0, 0];
        const CHAR: [u8; 3] = [0x8d, 0x9d, 0x9c];
        let Some(mut info) = self.return_if_outside_bounds(k) else {
            return;
        };
        if self.object_priority(k) != 0 {
            info.flags |= shown::bits::LAYER;
        }
        let index = self.current_cel_index();
        let frame = usize::from(self.item_to_link(k)) / TURNS % PICTURES * PARTS;
        for (cel_offset, i) in (0..CHAR.len()).rev().enumerate() {
            cel::set_plain(
                self.game,
                index + cel_offset,
                info.x.wrapping_add(X[frame + i]),
                info.y.wrapping_add(Y[frame + i]),
                CHAR[i],
                info.flags | RED,
                0,
            );
        }
    }

    pub fn fire_rod_shot(&mut self, k: usize) {
        /// The last flames are two small ones, a bit higher.
        const HIGHER: u8 = 3;
        const SMALL: [u8; 2] = [0xa4, 0xa5];
        if self.step(k) == 0 {
            if self.game.scene().step == 0 {
                self.set_state_l(k, 0);
                self.move_x(k);
                self.move_y(k);
                let mut collided = self.check_sprite_collision(k).is_some();
                if !collided {
                    self.set_direction(k, self.direction(k) | SECOND_POINTS);
                    collided = self.check_tile_collision(k) != 0;
                    self.set_state_l(k, self.tile_attribute(k));
                    if !collided {
                        self.set_direction(k, self.direction(k) | THIRD_POINTS);
                        let saved = self.state_u(k);
                        collided = self.check_tile_collision(k) != 0;
                        self.set_state_u(k, saved);
                    }
                }
                if collided {
                    self.catch_fire(k);
                    self.sfx2_pan(k, act::BURNS);
                }
                self.set_item_to_link(k, self.item_to_link(k).wrapping_add(1));
                self.set_direction(k, self.direction(k) & !(SECOND_POINTS | THIRD_POINTS));
                let attr_l = self.state_l(k);
                self.game.movables_mut().torch = attr_l;
                let mut torch = attr_l & ground::GROUP == ground::TORCH;
                if !torch {
                    let attr = self.tile_attribute(k);
                    self.game.movables_mut().torch = attr;
                    torch = attr & ground::GROUP == ground::TORCH;
                }
                if torch {
                    self.runtime.dungeon_light_torch(self.game);
                }
            }
            self.fire_shot_draw(k);
            return;
        }
        self.check_basic_sprite_collision(k);
        let Some(info) = self.return_if_outside_bounds(k) else {
            return;
        };
        let index = self.current_cel_index();
        if self.timer(k) == 0 {
            let old_type = self.kind(k);
            self.clear(k);
            if old_type != effect::LAMP_FLAME
                && self
                    .game
                    .quest()
                    .fire_can_open_entrance(self.game.area().number.to_le_bytes()[0])
            {
                let tile = self.tile_attribute(k);
                self.runtime.burn_scenery(self.game, tile);
            }
            return;
        }
        let frame = self.timer(k) / FLAME_TURNS;
        if frame != 0 {
            cel::set_plain(
                self.game,
                index,
                info.x,
                info.y,
                FLAME_PICTURES[usize::from(frame - 1)],
                info.flags | RED,
                LARGE,
            );
        } else {
            cel::set_plain(
                self.game,
                index,
                info.x,
                info.y.wrapping_sub(HIGHER),
                SMALL[0],
                info.flags | RED,
                0,
            );
            cel::set_plain(
                self.game,
                index + 1,
                info.x.wrapping_add(TILE as u8),
                info.y.wrapping_sub(HIGHER),
                SMALL[1],
                info.flags | RED,
                0,
            );
        }
    }

    pub fn ice_rod_shot(&mut self, k: usize) {
        /// It grows in the first two pictures. It flies in the second half of all of them.
        const PICTURES: u8 = 8;
        const FLIES: u8 = PICTURES / 2;
        if self.game.scene().step == 0 {
            let countdown = self.aux_timer(k).wrapping_sub(1);
            self.set_aux_timer(k, countdown);
            if (countdown as i8) < 0 {
                let animation = self.item_to_link(k).wrapping_add(1);
                self.set_item_to_link(k, animation);
                if animation > 1 {
                    self.set_step(k, 1);
                    self.set_item_to_link(k, (animation % PICTURES) | FLIES);
                }
                self.set_aux_timer(k, ICE_TURNS);
            }
            if self.step(k) != 0 {
                if self.return_if_outside_bounds(k).is_none() {
                    return;
                }
                self.move_y(k);
                self.move_x(k);
                if self.check_sprite_collision(k).is_some() || self.check_tile_collision(k) != 0 {
                    self.break_ice(k);
                }
            }
        }
        self.add_ice_rod_sparkle(k);
    }

    pub fn ice_shot_spread_draw(&mut self, k: usize) {
        const PICTURES: usize = 2;
        /// Each cel has two numbers in both tables.
        const ALL: usize = PICTURES * ICE_PARTS * 2;
        const CHAR_FLAGS: [u8; ALL] = [
            0xcf, 0x24, 0xcf, 0x24, 0xcf, 0x24, 0xcf, 0x24, 0xdf, 0x24, 0xdf, 0x24, 0xdf, 0x24,
            0xdf, 0x24,
        ];
        const XY: [u8; ALL] = [
            0, 0, 0, 8, 8, 0, 8, 8, 0xf8, 0xf8, 0xf8, 0x10, 0x10, 0xf8, 0x10, 0x10,
        ];
        let (x0, y0) = self.prep_cel_coord(k);
        self.runtime
            .allocate_cel(self.game, k, self.sprite_count(k));
        let original = self.current_cel_index();
        let mut index = original;
        let mut frame = usize::from(self.item_to_link(k)) * ICE_PARTS;
        for _ in 0..ICE_PARTS {
            let y = y0.wrapping_add(i16::from(XY[frame * 2] as i8) as u16);
            let x = x0.wrapping_add(i16::from(XY[frame * 2 + 1] as i8) as u16);
            let mut entry = cel::read(self.game, index);
            let mut visible_y = cel::GONE;
            if x < HALF_ROOM && y < HALF_ROOM {
                entry.x = x as u8;
                if y < SCREEN_DOWN {
                    visible_y = y as u8;
                }
            }
            entry.y = visible_y;
            entry.charnum = CHAR_FLAGS[frame * 2];
            entry.flags = (CHAR_FLAGS[frame * 2 + 1] & !shown::bits::LAYER) | self.layer_bits();
            cel::write(self.game, index, entry);
            cel::set_size(self.game, index, 0);
            index = self.allocate_cel_from_custom_region(index + 1);
            frame += 1;
        }
        if cel::read(self.game, original).y == cel::GONE
            && cel::read(self.game, original + 1).y == cel::GONE
        {
            self.clear(k);
        }
    }

    pub fn ice_rod_wall_hit(&mut self, k: usize) {
        const TURNS: u8 = 7;
        let countdown = self.aux_timer(k).wrapping_sub(1);
        self.set_aux_timer(k, countdown);
        if (countdown as i8) < 0 {
            self.set_aux_timer(k, TURNS);
            let frame = self.item_to_link(k).wrapping_add(1);
            self.set_item_to_link(k, frame);
            if frame == 2 {
                self.clear(k);
                return;
            }
        }
        self.ice_shot_spread_draw(k);
    }

    pub fn lamp_flame(&mut self, k: usize) {
        const PICTURES: usize = 3;
        const PARTS: usize = 4;
        const CHAR: [u8; PICTURES * PARTS] = [
            0x9c, 0x9c, 0xff, 0xff, 0xa4, 0xa5, 0xb2, 0xb3, 0xe3, 0xf3, 0xff, 0xff,
        ];
        const Y: [i8; PICTURES * PARTS] = [-3, 0, 0, 0, 0, 0, 8, 8, 0, 8, 0, 0];
        const X: [i8; PICTURES * PARTS] = [4, 10, 0, 0, 1, 9, 2, 7, 4, 4, 0, 0];
        let (x, y) = self.prep_adjusted_cel_coord(k);
        let timer = self.timer(k);
        if timer == 0 {
            self.clear(k);
            return;
        }
        let mut j = usize::from(timer / FLAME_TURNS) * PARTS;
        let mut index = self.current_cel_index();
        loop {
            if CHAR[j] != NO_PICTURE {
                self.set_cel(
                    index,
                    x.wrapping_add(i16::from(X[j]) as u16),
                    y.wrapping_add(i16::from(Y[j]) as u16),
                    CHAR[j],
                    self.layer_bits() | RED,
                    0,
                );
                index += 1;
            }
            j += 1;
            if j.is_multiple_of(PARTS) {
                break;
            }
        }
    }
}
