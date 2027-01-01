//! Creatures of fields, deserts and caves.

use super::*;

impl<R: FolkRuntime> Folk<'_, '_, R> {
    pub fn giant_moldorm_draw_segment_ab(&mut self, slot: usize, lookback: u8) {
        let subtype = self.game.sprite(slot).subtype2();
        let history = usize::from(subtype.wrapping_sub(lookback) & 0x7f);
        let (x, y) = trails::WORMS.spot(self.game, history);
        self.game.cast_mut().x = x;
        self.game.cast_mut().y = y;
        self.game.drawing_mut().cursor = self.game.drawing().cursor.wrapping_add(0x10);
        self.game.drawing_mut().size_cursor = self.game.drawing().size_cursor.wrapping_add(4);
        let offset = usize::from((subtype >> 1 & 1) * 4);
        let pieces: &[DrawMultipleData; 4] = GIANT_MOLDORM_SEGMENT[offset..offset + 4]
            .try_into()
            .expect("fixed four-piece moldorm frame");
        self.runtime.draw_moldorm_segment(self.game, slot, pieces);
    }

    pub fn giant_moldorm_draw_segment_c_or_tail(&mut self, slot: usize, lookback: u8) {
        const CEL_FLAGS: [u8; 4] = [0, 0x40, 0xc0, 0x80];
        let subtype = self.game.sprite(slot).subtype2();
        let history = usize::from(subtype.wrapping_sub(lookback) & 0x7f);
        let (x, y) = trails::WORMS.spot(self.game, history);
        self.game.cast_mut().x = x;
        self.game.cast_mut().y = y;
        let saved = self.game.sprite(slot).cel_flags();
        self.game.set_sprite_cel_flags(
            slot,
            (saved & 0x3f) | CEL_FLAGS[usize::from(subtype >> 1 & 3)],
        );
        self.body().sprite_draw_single_large(slot);
        self.game.set_sprite_cel_flags(slot, saved);
    }

    pub fn chicken_incr_subtype2(&mut self, slot: usize, amount: u8) {
        let subtype = self.game.sprite(slot).subtype2().wrapping_add(amount);
        self.game.set_sprite_subtype2(slot, subtype);
        self.game.set_sprite_graphics(slot, subtype >> 4 & 1);
        self.body().sprite_return_if_lifted(slot);
    }

    #[must_use]
    pub fn octoballoon_find(&self) -> bool {
        (0..16).rev().any(|slot| {
            self.game.sprite(slot).state() != 0 && self.game.sprite(slot).kind() == 0x10
        })
    }

    pub fn sprite_wizzbeam(&mut self, slot: usize) {
        self.runtime.wizzbeam_draw(self.game, slot);
        Mind::new(self.game, self.runtime).beam(slot);
    }

    #[must_use]
    pub fn chain_chomp_one_mult(a: u8, b: u8) -> i32 {
        let magnitude = if (a as i8) < 0 {
            0_u8.wrapping_sub(a)
        } else {
            a
        };
        let product = ((u16::from(magnitude) * u16::from(b)) >> 8) as u8;
        if (a as i8) < 0 {
            !i32::from(product)
        } else {
            i32::from(product)
        }
    }

    #[must_use]
    pub fn trinexx_mult(a: u8, b: u8) -> u8 {
        let magnitude = if (a as i8) < 0 {
            0_u8.wrapping_sub(a)
        } else {
            a
        };
        let product = u16::from(magnitude) * u16::from(b);
        let result = ((product >> 8) + (product >> 7 & 1)) as u8;
        if (a as i8) < 0 {
            0_u8.wrapping_sub(result)
        } else {
            result
        }
    }

    pub fn sprite_cc(&mut self, slot: usize) {
        if self.game.sprite(slot).scratch_e() == 0 {
            self.runtime.sprite_sidenexx(self.game, slot);
            return;
        }
        self.runtime.prep_cel_coord(self.game, slot);
        if self.body().sprite_return_if_inactive(slot) {
            return;
        }
        self.body().sprite_move_xy(slot);
        self.runtime.trinexx_fire_add_fire_garnish(self.game, slot);
        self.runtime.sprite_cc_cd_common(self.game, slot);
    }

    pub fn sprite_cd(&mut self, slot: usize) {
        if self.game.sprite(slot).scratch_e() == 0 {
            self.runtime.sprite_sidenexx(self.game, slot);
            return;
        }
        self.runtime.prep_cel_coord(self.game, slot);
        if self.body().sprite_return_if_inactive(slot) {
            return;
        }
        let saved_x_velocity = self.game.sprite(slot).velocity_x();
        self.game.set_sprite_velocity_x(
            slot,
            saved_x_velocity.wrapping_add(self.game.sprite(slot).scratch_c()),
        );
        self.body().sprite_move_xy(slot);
        self.game.set_sprite_velocity_x(slot, saved_x_velocity);
        self.runtime.sprite_cd_spawn_garnish(self.game, slot);
        self.runtime.sprite_cc_cd_common(self.game, slot);
    }

    pub fn landmine_check_detonation_from_hammer(&mut self, slot: usize) -> bool {
        if self.game.hero().item_in_hand & 10 == 0 || self.game.hero().sword_y == Hero::NO_REACH {
            return false;
        }
        self.runtime.landmine_hitboxes_overlap(self.game, slot)
    }

    pub fn sprite_70_king_helmasaur_fireball(&mut self, slot: usize) {
        const CHARACTER: [u8; 3] = [0xcc, 0xcc, 0xca];
        const FLAGS: [u8; 2] = [0x33, 0x73];
        let subtype = self.game.sprite(slot).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(slot, subtype);
        let flags = FLAGS[usize::from(subtype >> 2 & 1)];
        let index = crate::cel::current_index(self.game);
        let screen_x = self
            .game
            .sprite(slot)
            .x_low()
            .wrapping_sub(self.game.camera().back_x.to_le_bytes()[0]);
        crate::cel::change(self.game, index, |piece| piece.x = screen_x);
        if screen_x.wrapping_add(32) < 64 {
            self.game.set_sprite_state(slot, 0);
            return;
        }
        let screen_y = self
            .game
            .sprite(slot)
            .y_low()
            .wrapping_sub(self.game.camera().back_y.to_le_bytes()[0]);
        crate::cel::change(self.game, index, |piece| piece.y = screen_y);
        if screen_y.wrapping_add(16) < 32 {
            self.game.set_sprite_state(slot, 0);
            return;
        }
        let graphics = usize::from(self.game.sprite(slot).graphics());
        crate::cel::change(self.game, index, |piece| {
            piece.charnum = CHARACTER[graphics];
            piece.flags = flags;
        });
        crate::cel::set_size(self.game, index, 2);
        Mind::new(self.game, self.runtime).splitting_fireball(
            slot,
            &mut |mind, slot| FolkRuntime::helmasaur_fireball_tri_split(mind.host, mind.game, slot),
            &mut |mind, slot| {
                FolkRuntime::helmasaur_fireball_quad_split(mind.host, mind.game, slot)
            },
        );
    }

    pub fn sprite_66_wall_cannon_vertical_left(&mut self, slot: usize) {
        const GRAPHICS: [u8; 4] = [0, 0, 2, 2];
        const CEL_FLAGS: [u8; 4] = [0x40, 0, 0, 0x80];
        let direction = usize::from(self.game.sprite(slot).scratch_d());
        self.game.set_sprite_graphics(
            slot,
            GRAPHICS[direction] + u8::from(self.game.sprite(slot).aux2_delay() != 0),
        );
        self.game.set_sprite_cel_flags(
            slot,
            (self.game.sprite(slot).cel_flags() & !0x40) | CEL_FLAGS[direction],
        );
        self.body().sprite_draw_single_large(slot);
        Mind::new(self.game, self.runtime).cannon(slot, &mut |mind, parent, limit| {
            FolkRuntime::sprite_spawn_dynamically_ex(mind.host, mind.game, parent, 0x6b, limit)
        });
    }

    pub fn sprite_63_debirando_pit(&mut self, slot: usize) {
        let (x_difference, y_difference) =
            self.runtime.sprite_direction_to_face_link(self.game, slot);
        if y_difference.wrapping_add(0x20) < 0x40 && x_difference.wrapping_add(0x20) < 0x40 {
            self.body().cel_allocate_from_region_b(16);
        }
        self.debirando_pit_draw(slot);
        Mind::new(self.game, self.runtime).sand_pit(slot);
    }

    pub fn debirando_pit_draw(&mut self, slot: usize) {
        const X: [i16; 24] = [
            -8, 8, -8, 8, -8, 8, -8, 8, -8, 8, -8, 8, 0, 8, 0, 8, 0, 8, 0, 8, -8, 8, -8, 8,
        ];
        const Y: [i16; 24] = [
            -8, -8, 8, 8, -8, -8, 8, 8, -8, -8, 8, 8, 0, 0, 8, 8, 0, 0, 8, 8, -8, -8, 8, 8,
        ];
        const CHARACTER: [u8; 24] = [
            4, 4, 4, 4, 0x22, 0x22, 0x22, 0x22, 2, 2, 2, 2, 0x29, 0x29, 0x29, 0x29, 0x39, 0x39,
            0x39, 0x39, 0x2a, 0x2a, 0x2a, 0x2a,
        ];
        const FLAGS: [u8; 24] = [
            0, 0x40, 0x80, 0xc0, 0, 0x40, 0x80, 0xc0, 0, 0x40, 0x80, 0xc0, 0, 0x40, 0x80, 0xc0, 0,
            0x40, 0x80, 0xc0, 0, 0x40, 0x80, 0xc0,
        ];
        const BIG: [u8; 6] = [2, 2, 2, 0, 0, 2];
        let Some(info) = self.runtime.prep_cel_coord_or_double_ret(self.game, slot) else {
            return;
        };
        let graphics = usize::from(self.game.sprite(slot).graphics());
        if graphics == 6 {
            return;
        }
        let first_cel = crate::cel::current_index(self.game);
        for (entry, piece) in (0..4).rev().enumerate() {
            let index = graphics * 4 + piece;
            crate::cel::set_helper0(
                self.game,
                first_cel + entry,
                info.x.wrapping_add(X[index] as u16),
                info.y.wrapping_add(Y[index] as u16),
                CHARACTER[index],
                FLAGS[index] | info.flags,
                BIG[graphics],
            );
        }
    }

    pub fn sprite_64_debirando(&mut self, slot: usize) {
        self.debirando_draw(slot);
        Mind::new(self.game, self.runtime).sand_dweller(slot, &mut |mind, slot| {
            FolkRuntime::sprite_spawn_fireball(mind.host, mind.game, slot)
        });
    }

    pub fn debirando_draw(&mut self, slot: usize) {
        const X: [i8; 16] = [0, 8, 0, 8, 0, 0, 0, 8, 0, 0, 0, 0, 0, 0, 0, 0];
        const Y: [i8; 16] = [2, 2, 6, 6, -2, -2, 6, 6, -4, -4, -4, -4, -4, -4, -4, -4];
        const CHARACTER: [u8; 16] = [
            0, 0, 0xd8, 0xd8, 0, 0, 0xd9, 0xd9, 0, 0, 0, 0, 0x20, 0x20, 0x20, 0x20,
        ];
        const FLAGS: [u8; 16] = [1, 0x41, 0, 0x40, 1, 1, 0, 0x40, 1, 1, 1, 1, 1, 1, 1, 1];
        const BIG: [u8; 16] = [0, 0, 0, 0, 2, 2, 0, 0, 2, 2, 2, 2, 2, 2, 2, 2];
        if self.game.sprite(slot).ai_state() == 0 {
            return;
        }
        let Some(info) = self.runtime.prep_cel_coord_or_double_ret(self.game, slot) else {
            return;
        };
        let first_cel = crate::cel::current_index(self.game);
        let base = usize::from(self.game.sprite(slot).graphics()) * 4;
        for (entry, piece) in (0..4).rev().enumerate() {
            let index = base + piece;
            let flags = FLAGS[index];
            crate::cel::set_helper0(
                self.game,
                first_cel + entry,
                info.x.wrapping_add(X[index] as i16 as u16),
                info.y.wrapping_add(Y[index] as i16 as u16),
                CHARACTER[index],
                (flags ^ info.flags) & if flags & 0xf == 0 { 0xf0 } else { 0xff },
                BIG[index],
            );
        }
    }

    pub fn sprite_5d_roller_vertical_down_first(&mut self, slot: usize) {
        self.game.set_sprite_graphics(
            slot,
            (self.game.sprite(slot).subtype2() >> 1 & 1) | (self.game.sprite(slot).scratch_d() & 2),
        );
        self.spike_roller_draw(slot);
        Mind::new(self.game, self.runtime).roller(slot);
    }

    pub fn spike_roller_draw(&mut self, slot: usize) {
        const X: [u8; 32] = [
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x10, 0x20, 0x30, 0x40, 0x50, 0x60,
            0x70, 0, 0x10, 0x20, 0x30, 0x40, 0x50, 0x60, 0x70,
        ];
        const Y: [u8; 32] = [
            0, 0x10, 0x20, 0x30, 0x40, 0x50, 0x60, 0x70, 0, 0x10, 0x20, 0x30, 0x40, 0x50, 0x60,
            0x70, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ];
        const CHARACTER: [u8; 32] = [
            0x8e, 0x9e, 0x9e, 0x9e, 0x9e, 0x9e, 0x9e, 0x8e, 0x8e, 0x9e, 0x9e, 0x9e, 0x9e, 0x9e,
            0x9e, 0x8e, 0x88, 0x89, 0x89, 0x89, 0x89, 0x89, 0x89, 0x88, 0x88, 0x89, 0x89, 0x89,
            0x89, 0x89, 0x89, 0x88,
        ];
        const FLAGS: [u8; 32] = [
            0, 0, 0, 0x80, 0, 0, 0, 0x80, 0x40, 0x40, 0x40, 0xc0, 0x40, 0x40, 0x40, 0xc0, 0, 0, 0,
            0x40, 0, 0, 0, 0x40, 0x80, 0x80, 0x80, 0xc0, 0x80, 0x80, 0x80, 0xc0,
        ];
        let Some(info) = self.runtime.prep_cel_coord_or_double_ret(self.game, slot) else {
            return;
        };
        let graphics = usize::from(self.game.sprite(slot).graphics());
        let mut first_character = CHARACTER[graphics * 8];
        let last_piece = if self.game.sprite(slot).ai_state() != 0 {
            7
        } else {
            3
        };
        let first_cel = crate::cel::current_index(self.game);
        for (entry, piece) in (0..=last_piece).rev().enumerate() {
            let index = graphics * 8 + piece;
            crate::cel::set_helper0(
                self.game,
                first_cel + entry,
                info.x.wrapping_add(u16::from(X[index])),
                info.y.wrapping_add(u16::from(Y[index])),
                if first_character != 0 {
                    first_character
                } else {
                    CHARACTER[index]
                },
                FLAGS[index] | info.flags,
                2,
            );
            first_character = 0;
        }
    }

    pub fn sprite_61_beamos(&mut self, slot: usize) {
        match self.game.sprite(slot).scratch_c() {
            1 => {
                self.sprite_beamos_laser(slot);
                return;
            }
            value if value != 0 => {
                self.sprite_beamos_laser_hit(slot);
                return;
            }
            _ => {}
        }
        self.beamos_draw(slot);
        Mind::new(self.game, self.runtime).watcher(
            slot,
            &mut |mind, slot, angle| {
                FolkRuntime::sprite_spawn_probe_always(mind.host, mind.game, slot, angle)
            },
            &mut |mind, slot| Folk::of(mind).beamos_fire_laser(slot),
        );
    }

    pub fn beamos_fire_laser(&mut self, slot: usize) {
        let instance = self.game.cast().limited;
        if instance >= 4 {
            return;
        }
        let Some((spawned, info)) = self.runtime.sprite_spawn_dynamically(self.game, slot, 0x61)
        else {
            return;
        };
        self.runtime.queue_sfx3_with_pan(self.game, slot, 0x19);
        let x_offset = self.game.work().drawn_at[0].cast_signed() as i16 as u16;
        let y_offset = self.game.work().drawn_at[1].cast_signed() as i16 as u16;
        self.set_sprite_x(spawned, info.r0_x.wrapping_add(x_offset));
        self.set_sprite_y(spawned, info.r2_y.wrapping_add(y_offset));
        self.body().sprite_apply_speed_towards_link(spawned, 0x20);
        self.game.set_sprite_flags2(spawned, 0x3f);
        self.game.set_sprite_flags4(spawned, 0x54);
        self.game.set_sprite_scratch_c(spawned, 1);
        self.game.set_sprite_deflection_bits(spawned, 0x48);
        self.game.set_sprite_cel_flags(spawned, 3);
        self.game.set_sprite_bump_damage(spawned, 4);
        self.game.set_sprite_aux1_delay(spawned, 12);
        self.game.set_sprite_graphics(spawned, instance);
        self.game.cast_mut().limited = instance.wrapping_add(1);
        let history_base = usize::from(instance) * 32;
        for history in history_base..history_base + 32 {
            trails::BEAMS.keep_sprite(self.game, history, spawned);
        }
    }

    pub fn beamos_draw(&mut self, slot: usize) {
        const Y: [i8; 2] = [-16, 0];
        const CHARACTER: [u8; 2] = [0x48, 0x68];
        let Some(info) = self.runtime.prep_cel_coord_or_double_ret(self.game, slot) else {
            return;
        };
        let sprite_offset = if self.game.sprite(slot).scratch_d() < 0x20 {
            self.body().cel_allocate_from_region_b(12);
            1
        } else {
            self.body().cel_allocate_from_region_c(12);
            0
        };
        let first_cel = crate::cel::current_index(self.game) + sprite_offset;
        for (entry, piece) in (0..2).rev().enumerate() {
            crate::cel::set_helper0(
                self.game,
                first_cel + entry,
                info.x,
                info.y.wrapping_add(Y[piece] as i16 as u16),
                CHARACTER[piece],
                info.flags,
                2,
            );
        }
        self.sprite_draw_beamos_eyeball(slot, &info);
    }

    pub fn sprite_draw_beamos_eyeball(&mut self, slot: usize, info: &PrepCelCoordsRet) {
        const X: [i8; 32] = [
            -1, 0, 1, 2, 3, 4, 5, 7, 8, 10, 11, 12, 13, 14, 15, 16, 17, 15, 14, 13, 12, 11, 10, 8,
            7, 5, 4, 3, 2, 1, 0, -2,
        ];
        const Y: [i8; 32] = [
            11, 12, 13, 14, 14, 15, 15, 15, 15, 15, 15, 14, 14, 13, 12, 11, 10, 9, 8, 7, 7, 6, 6,
            6, 6, 6, 6, 7, 7, 8, 9, 10,
        ];
        const CHARACTER: [u8; 32] = [
            0x5b, 0x5b, 0x5a, 0x5a, 0x4b, 0x4b, 0x4a, 0x4a, 0x4a, 0x4a, 0x4b, 0x4b, 0x5a, 0x5a,
            0x5b, 0x5b, 0x5b, 0x5b, 0x4c, 0x4c, 0x4c, 0x4c, 0x4c, 0x4c, 0x5b, 0x5b, 0x4c, 0x4c,
            0x4c, 0x4c, 0x4c, 0x4c,
        ];
        const FLAGS: [u8; 32] = [
            0, 0, 0, 0, 0, 0, 0, 0, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40,
            0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0, 0, 0, 0, 0, 0, 0, 0,
        ];
        let cel_offset = if self.game.sprite(slot).scratch_d() < 0x20 {
            0
        } else {
            2
        };
        let cel_index = crate::cel::current_index(self.game) + cel_offset;
        let angle = usize::from(self.game.sprite(slot).scratch_d() >> 1);
        let x_offset = X[angle].wrapping_sub(3) as u8;
        let y_offset = Y[angle].wrapping_sub(18) as u8;
        self.game.work_mut().drawn_at[0] = x_offset;
        self.game.work_mut().drawn_at[1] = y_offset;
        crate::cel::write(
            self.game,
            cel_index,
            z3_engine::drawing::cel::CelEnt {
                x: x_offset.wrapping_add(info.x as u8),
                y: y_offset.wrapping_add(info.y as u8),
                charnum: CHARACTER[angle],
                flags: (info.flags & 0x31) | 0xa | FLAGS[angle],
            },
        );
        self.game.drawing_mut().cursor = self
            .game
            .drawing()
            .cursor
            .wrapping_add((cel_offset * 4) as u16);
        self.game.drawing_mut().size_cursor = self
            .game
            .drawing()
            .size_cursor
            .wrapping_add(cel_offset as u16);
        self.body().sprite_correct_cel_entries(slot, 0, 0);
    }

    pub fn sprite_beamos_laser(&mut self, slot: usize) {
        if self.game.sprite(slot).aux1_delay() != 0 {
            return;
        }
        self.beamos_laser_draw(slot);
        if self.game.sprite(slot).state() == 0 {
            self.game.cast_mut().limited = self.game.cast().limited.wrapping_sub(1);
            return;
        }
        if self.body().sprite_return_if_inactive(slot) {
            return;
        }
        for _ in 0..4 {
            let subtype = self.game.sprite(slot).subtype2();
            self.game.set_sprite_subtype2(slot, subtype.wrapping_add(1));
            let history =
                usize::from(subtype & 31) + usize::from(self.game.sprite(slot).graphics()) * 32;
            trails::BEAMS.keep_sprite(self.game, history, slot);
            self.body().sprite_move_xy(slot);
        }
        let delay = self.game.sprite(slot).main_delay();
        if delay != 0 {
            if delay == 1 {
                self.game.set_sprite_state(slot, 0);
                self.game.cast_mut().limited = self.game.cast().limited.wrapping_sub(1);
            }
            return;
        }
        if !self.body().sprite_check_damage_to_link_same_layer(slot)
            && self.body().sprite_check_tile_collision(slot) == 0
        {
            return;
        }
        self.runtime.queue_sfx3_with_pan(self.game, slot, 0x26);
        self.game.set_sprite_main_delay(slot, 16);
        self.game.set_sprite_velocity_x(slot, 0);
        self.game.set_sprite_velocity_y(slot, 0);
        if let Some((spawned, info)) = self.runtime.sprite_spawn_dynamically(self.game, slot, 0x61)
        {
            self.set_spawned_coordinates(spawned, &info);
            self.game.set_sprite_main_delay(spawned, 16);
            self.game.set_sprite_flags2(spawned, 3);
            self.game.set_sprite_scratch_c(spawned, 2);
            self.game.set_sprite_flags3(spawned, 0x40);
        }
        self.game.set_sprite_y_high(slot, 128);
    }

    pub fn beamos_laser_draw(&mut self, slot: usize) {
        let info = self.runtime.prep_cel_coord(self.game, slot);
        let graphics = usize::from(self.game.sprite(slot).graphics());
        let first_cel = crate::cel::current_index(self.game);
        for (entry, piece) in (0..32).rev().enumerate() {
            let history = graphics * 32 + piece;
            let (x, y) = trails::BEAMS.spot(self.game, history);
            let x = x.wrapping_sub(self.game.camera().back_x);
            let y = y.wrapping_sub(self.game.camera().back_y);
            crate::cel::set_helper0(self.game, first_cel + entry, x, y, 0x5c, info.flags, 0);
        }
    }

    pub fn sprite_beamos_laser_hit(&mut self, slot: usize) {
        const X: [i8; 4] = [-4, 4, -4, 4];
        const Y: [i8; 4] = [-4, -4, 4, 4];
        const FLAGS: [u8; 4] = [6, 0x46, 0x86, 0xc6];
        if self.game.sprite(slot).main_delay() == 0 {
            self.game.set_sprite_state(slot, 0);
        }
        let Some(info) = self.runtime.prep_cel_coord_or_double_ret(self.game, slot) else {
            return;
        };
        let first_cel = crate::cel::current_index(self.game);
        for (entry, piece) in (0..4).rev().enumerate() {
            crate::cel::set_helper0(
                self.game,
                first_cel + entry,
                info.x.wrapping_add(X[piece] as i16 as u16),
                info.y.wrapping_add(Y[piece] as i16 as u16),
                0xd6,
                FLAGS[piece] | (info.flags & 0x30),
                0,
            );
        }
    }

    pub fn sprite_5b_spark_clockwise(&mut self, slot: usize) {
        self.body().sprite_draw_single_large(slot);
        let right = self.game.sprite(slot).kind() != 0x5c;
        Mind::new(self.game, self.runtime).spark(slot, right);
    }

    pub fn sprite_59_lost_woods_bird(&mut self, slot: usize) {
        if self.game.sprite(slot).aux1_delay() != 0 {
            return;
        }
        let horizontal_flip = if self.game.sprite(slot).signed_field(SpriteField::VelocityX) < 0 {
            0
        } else {
            0x40
        };
        self.game.set_sprite_cel_flags(
            slot,
            (self.game.sprite(slot).cel_flags() & !0x40) | horizontal_flip,
        );
        self.body().sprite_draw_single_large(slot);
        Mind::new(self.game, self.runtime).bird(slot);
    }

    pub fn sprite_5a_lost_woods_squirrel(&mut self, slot: usize) {
        if self.game.sprite(slot).aux1_delay() != 0 {
            return;
        }
        let horizontal_flip = if self.game.sprite(slot).signed_field(SpriteField::VelocityX) < 0 {
            0
        } else {
            0x40
        };
        self.game.set_sprite_cel_flags(
            slot,
            (self.game.sprite(slot).cel_flags() & !0x40) | horizontal_flip,
        );
        self.body().sprite_draw_single_large(slot);
        Mind::new(self.game, self.runtime).squirrel(slot);
    }

    pub fn sprite_58_crab(&mut self, slot: usize) {
        self.crab_draw(slot);
        Mind::new(self.game, self.runtime).crab(slot);
    }

    pub fn crab_draw(&mut self, slot: usize) {
        const X: [i16; 4] = [-8, 8, -8, 8];
        const CHARACTER: [u8; 4] = [0x8e, 0x8e, 0xae, 0xae];
        const FLAGS: [u8; 4] = [0, 0x40, 0, 0x40];
        let Some(info) = self.runtime.prep_cel_coord_or_double_ret(self.game, slot) else {
            return;
        };
        let first_cel = crate::cel::current_index(self.game);
        let base = usize::from(self.game.sprite(slot).graphics()) * 2;
        for (entry, piece) in (0..2).rev().enumerate() {
            let index = base + piece;
            crate::cel::set_helper0(
                self.game,
                first_cel + entry,
                info.x.wrapping_add(X[index] as u16),
                info.y,
                CHARACTER[index],
                FLAGS[index] | info.flags,
                2,
            );
        }
        self.runtime.sprite_draw_shadow(self.game, slot, &info);
    }

    pub fn sprite_57_desert_statue(&mut self, slot: usize) {
        const NEXT_DIRECTION: [u8; 4] = [3, 2, 0, 1];
        self.desert_barrier_draw(slot);
        if self.body().sprite_return_if_inactive(slot) {
            return;
        }
        let damages_link = self.body().sprite_check_damage_to_link_same_layer(slot);
        if damages_link {
            self.body().sprite_nullify_hookshot_drag();
            self.runtime.sprite_repel_dash(self.game);
        }
        if self.game.sprite(slot).main_delay() != 0
            || self.game.sprite(slot).signed_field(SpriteField::AiState) < 0
        {
            return;
        }
        if self.game.sprite(slot).ai_state() == 0 {
            let activation = self.game.cast().switch_was_pulled;
            if activation == 0 {
                return;
            }
            self.game.set_sprite_ai_state(slot, activation);
            self.game.set_sprite_main_delay(slot, 128);
            self.game.sounds_mut().ambient = 7;
        }
        if damages_link && self.game.hero().knocked_back_for == 0 {
            self.game.hero_mut().knocked_back_for = 16;
            self.body().sprite_apply_speed_towards_link(slot, 32);
        }
        let direction = usize::from(self.game.sprite(slot).scratch_d());
        self.game.set_sprite_signed_field(
            slot,
            SpriteField::VelocityX,
            DESERT_BARRIER_X_VELOCITY[direction],
        );
        self.game.set_sprite_signed_field(
            slot,
            SpriteField::VelocityY,
            DESERT_BARRIER_Y_VELOCITY[direction],
        );
        self.body().sprite_move_xy(slot);
        if self.body().sprite_check_tile_collision(slot) != 0 {
            self.game
                .set_sprite_scratch_d(slot, NEXT_DIRECTION[direction]);
        }
        self.game.hero_mut().is_held = 1;
        let subtype = self.game.sprite(slot).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(slot, subtype);
        if subtype & 1 == 0 {
            let progress = self.game.sprite(slot).scratch_g().wrapping_add(1);
            self.game.set_sprite_scratch_g(slot, progress);
            if progress == 130 {
                self.game.set_sprite_ai_state(slot, 128);
                self.game.hero_mut().is_held = 0;
            }
        }
    }

    pub fn desert_barrier_draw(&mut self, slot: usize) {
        const DATA: [DrawMultipleData; 4] = [
            DrawMultipleData {
                x: -8,
                y: -8,
                char_flags: 0x008e,
                ext: 2,
            },
            DrawMultipleData {
                x: 8,
                y: -8,
                char_flags: 0x408e,
                ext: 2,
            },
            DrawMultipleData {
                x: -8,
                y: 8,
                char_flags: 0x00ae,
                ext: 2,
            },
            DrawMultipleData {
                x: 8,
                y: 8,
                char_flags: 0x40ae,
                ext: 2,
            },
        ];
        let delay = self.game.sprite(slot).main_delay();
        if delay == 1 {
            self.game.sounds_mut().effect_b = 0x1b;
            self.game.sounds_mut().ambient = 5;
        }
        at::put_low(
            self.game.cast().x.to_le_bytes()[0].wrapping_add(delay >> 1 & 1),
            &mut self.game.cast_mut().x,
        );
        let (x_difference, y_difference) =
            self.runtime.sprite_direction_to_face_link(self.game, slot);
        if x_difference.wrapping_add(0x20) < 0x40 && y_difference.wrapping_add(0x20) < 0x40 {
            self.body().cel_allocate_from_region_b(16);
        }
        self.runtime.draw_multiple(self.game, slot, &DATA);
    }

    pub fn sprite_fireball(&mut self, slot: usize) {
        self.game
            .set_sprite_ignore_projectile(slot, self.game.sprite(slot).scratch_e());
        if self.game.sprite(slot).main_delay() != 0 {
            self.body().cel_allocate_from_region_c(4);
        }
        self.body().sprite_draw_single_small(slot);
        Mind::new(self.game, self.runtime).fireball(
            slot,
            &mut |mind, slot| FolkRuntime::fireball_spawn_trail_garnish(mind.host, mind.game, slot),
            &mut |mind, slot, x, y, width, height| {
                FolkRuntime::zora_fireball_shield_overlap(
                    mind.host, mind.game, slot, x, y, width, height,
                )
            },
        );
    }

    pub(super) fn armos_leaves_prize(&mut self, slot: usize) {
        let (spawned, info) = self
            .runtime
            .sprite_spawn_dynamically(self.game, slot, 0xea)
            .expect("Armos reward spawn must succeed");
        self.set_spawned_coordinates(spawned, &info);
        self.game.set_sprite_velocity_z(spawned, 32);
        self.game.set_sprite_scratch_a(spawned, 1);
    }

    pub fn sprite_53_armos_knight(&mut self, slot: usize) {
        self.game
            .set_sprite_object_priority(slot, self.game.sprite(slot).object_priority() | 0x30);
        self.armos_knight_draw(slot);
        Mind::new(self.game, self.runtime).ring_knight(
            slot,
            &mut |mind, _| mind.host.sprite_repel_dash(mind.game),
            &mut |mind, slot| Folk::of(mind).armos_leaves_prize(slot),
        );
    }

    pub fn armos_knight_draw(&mut self, slot: usize) {
        const X: [i8; 24] = [
            -8, 8, -8, 8, -10, 10, -10, 10, -10, 10, -10, 10, -12, 12, -12, 12, -14, 14, -14, 14,
            -16, 24, -16, 24,
        ];
        const Y: [i8; 24] = [
            -8, -8, 8, 8, -10, -10, 10, 10, -10, -10, 10, 10, -12, -12, 12, 12, -14, -14, 14, 14,
            -16, -16, 24, 24,
        ];
        const CHARACTER: [u8; 24] = [
            0xc0, 0xc2, 0xe0, 0xe2, 0xc0, 0xc2, 0xe0, 0xe2, 0xc4, 0xc4, 0xc4, 0xc4, 0xc6, 0xc6,
            0xc6, 0xc6, 0xc8, 0xc8, 0xc8, 0xc8, 0xd8, 0xd8, 0xd8, 0xd8,
        ];
        const FLAGS: [u8; 24] = [
            0, 0, 0, 0, 0, 0, 0, 0, 0x40, 0, 0xc0, 0x80, 0x40, 0, 0xc0, 0x80, 0x40, 0, 0xc0, 0x80,
            0x40, 0, 0xc0, 0x80,
        ];
        const BIG: [u8; 24] = [
            2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 0, 0, 0, 0,
        ];
        let Some(info) = self.runtime.prep_cel_coord_or_double_ret(self.game, slot) else {
            return;
        };
        if self.game.sprite(slot).scratch_a() == 0 && self.game.scene().step != 7 {
            self.body().cel_allocate_defer_to_player(slot);
        }
        let first_cel = crate::cel::current_index(self.game);
        let graphics = usize::from(self.game.sprite(slot).graphics());
        for (entry, piece) in (0..4).rev().enumerate() {
            let index = graphics * 4 + piece;
            crate::cel::set_helper0(
                self.game,
                first_cel + entry,
                info.x.wrapping_add(X[index] as i16 as u16),
                info.y.wrapping_add(Y[index] as i16 as u16),
                CHARACTER[index],
                FLAGS[index] | info.flags,
                BIG[index],
            );
        }
        if graphics != 0 {
            return;
        }
        if self.game.sprite(slot).scratch_a() != 0 {
            let sprite_index = 76 + slot * 2;
            crate::cel::set_current_index(self.game, sprite_index);
            crate::cel::set_current_size_index(self.game, sprite_index);
        }
        let first_cel = crate::cel::current_index(self.game);
        let spread = u16::from(self.game.sprite(slot).z().min(32) >> 3);
        let y = self.sprite_y(slot).wrapping_sub(self.game.camera().back_y);
        crate::cel::set_helper0(
            self.game,
            first_cel + 4,
            info.x.wrapping_sub(8).wrapping_add(spread),
            y.wrapping_add(12),
            0xe4,
            0x25,
            2,
        );
        crate::cel::set_helper0(
            self.game,
            first_cel + 5,
            info.x.wrapping_add(8).wrapping_sub(spread),
            y.wrapping_add(12),
            0xe4,
            0x65,
            2,
        );
    }

    pub(super) fn lanmola_spawn_shrapnel(&mut self, slot: usize) {
        const X_VELOCITY: [i8; 8] = [-28, -28, 28, 28, -36, 0, 36, 0];
        const Y_VELOCITY: [i8; 8] = [28, -28, 28, -28, 0, 36, 0, -36];
        let mut counter = if (0..3)
            .map(|i| self.game.sprite(i).state())
            .fold(0_u8, u8::wrapping_add)
            < 10
        {
            7
        } else {
            3
        };
        loop {
            self.game.cast_mut().counter = counter;
            if let Some((spawned, info)) =
                self.runtime.sprite_spawn_dynamically(self.game, slot, 0xc2)
            {
                self.set_spawned_coordinates(spawned, &info);
                self.game
                    .set_sprite_x_low(spawned, info.r0_x.wrapping_add(4) as u8);
                self.game
                    .set_sprite_y_low(spawned, info.r2_y.wrapping_add(4) as u8);
                self.game.set_sprite_ignore_projectile(spawned, 1);
                self.game.set_sprite_bump_damage(spawned, 1);
                self.game.set_sprite_flags4(spawned, 1);
                self.game.set_sprite_z(spawned, 0);
                self.game.set_sprite_flags2(spawned, 0x20);
                self.game.set_sprite_signed_field(
                    spawned,
                    SpriteField::VelocityX,
                    X_VELOCITY[usize::from(counter)],
                );
                self.game.set_sprite_signed_field(
                    spawned,
                    SpriteField::VelocityY,
                    Y_VELOCITY[usize::from(counter)],
                );
                let graphics = crate::misc::get_random_number(self.game) & 1;
                self.game.set_sprite_graphics(spawned, graphics);
            }
            counter = counter.wrapping_sub(1);
            self.game.cast_mut().counter = counter;
            if (counter as i8) < 0 {
                break;
            }
        }
    }

    pub(super) fn lanmola_falls_apart(&mut self, slot: usize) {
        let delay = self.game.sprite(slot).main_delay();
        if delay == 0 {
            self.game.set_sprite_state(slot, 0);
            if self.body().sprite_check_if_screen_is_clear() {
                let (spawned, info) = self
                    .runtime
                    .sprite_spawn_dynamically(self.game, slot, 0xea)
                    .expect("Lanmola reward spawn must succeed");
                self.set_spawned_coordinates(spawned, &info);
                self.game.set_sprite_velocity_z(spawned, 32);
                self.game.set_sprite_scratch_a(spawned, 3);
            }
        }
        if (32..160).contains(&delay) && delay & 15 == 0 {
            let history = usize::from(
                self.game
                    .sprite(slot)
                    .subtype2()
                    .wrapping_sub(self.game.garnish_y_low(slot).wrapping_mul(8))
                    & 0x3f,
            ) + slot * 0x40;
            let [x, y, height, _] = trails::SAND_WORMS.get(self.game, history);
            let x_low = x.wrapping_sub(self.game.camera().back_x.to_le_bytes()[0]);
            let y_low = y
                .wrapping_sub(height)
                .wrapping_sub(self.game.camera().back_y.to_le_bytes()[0]);
            if let Some((spawned, _)) = self.runtime.sprite_spawn_dynamically(self.game, slot, 0) {
                self.game.look_mut().half_slot = 11;
                self.game.set_sprite_state(spawned, 4);
                self.game.set_sprite_main_delay(spawned, 31);
                self.game.set_sprite_scratch_a(spawned, 31);
                self.set_sprite_x(
                    spawned,
                    self.game.camera().back_x.wrapping_add(u16::from(x_low)),
                );
                self.set_sprite_y(
                    spawned,
                    self.game.camera().back_y.wrapping_add(u16::from(y_low)),
                );
                self.game.set_sprite_flags2(spawned, 3);
                self.game.set_sprite_cel_flags(spawned, 0xc);
                self.runtime.queue_sfx2_with_pan(self.game, slot, 0xc);
                let segments = self.game.garnish_y_low(slot);
                if (segments as i8) >= 0 {
                    self.game.set_garnish_y_low(slot, segments.wrapping_sub(1));
                }
            }
        }
    }

    pub fn sprite_54_lanmolas(&mut self, slot: usize) {
        self.runtime.prep_cel_coord(self.game, slot);
        self.lanmola_draw(slot);
        Mind::new(self.game, self.runtime).desert_worm(
            slot,
            &mut |mind, slot| Folk::of(mind).lanmola_spawn_shrapnel(slot),
            &mut |mind, slot| Folk::of(mind).lanmola_falls_apart(slot),
        );
    }

    pub fn lanmola_draw(&mut self, slot: usize) {
        const SPRITE_OFFSET: [usize; 4] = [76, 60, 44, 28];
        const CHARACTER_1: [u8; 16] = [
            0xc4, 0xe2, 0xc2, 0xe0, 0xc0, 0xe0, 0xc2, 0xe2, 0xc4, 0xe2, 0xc2, 0xe0, 0xc0, 0xe0,
            0xc2, 0xe2,
        ];
        const CHARACTER_0: [u8; 16] = [
            0xcc, 0xe4, 0xca, 0xe6, 0xc8, 0xe6, 0xca, 0xe4, 0xcc, 0xe4, 0xca, 0xe6, 0xc8, 0xe6,
            0xca, 0xe4,
        ];
        const FLAGS: [u8; 16] = [
            0xc0, 0xc0, 0xc0, 0xc0, 0x80, 0x80, 0x80, 0x80, 0, 0, 0, 0, 0x40, 0x40, 0x40, 0x40,
        ];
        let sprite_offset = SPRITE_OFFSET[slot];
        crate::cel::set_current_index(self.game, sprite_offset);
        crate::cel::set_current_size_index(self.game, sprite_offset);
        let angle = self.runtime.sprite_convert_velocity_to_angle(
            self.game.sprite(slot).velocity_x(),
            self.game
                .sprite(slot)
                .velocity_y()
                .wrapping_sub(self.game.sprite(slot).velocity_z()),
        );
        self.game.set_sprite_graphics(slot, angle);
        let mut history_head = self.game.sprite(slot).subtype2();
        let mut shadow_head = history_head;
        let history = slot * 64 + usize::from(history_head);
        let sprite = self.game.sprite(slot);
        let now = [sprite.x_low(), sprite.y_low(), sprite.z(), angle];
        trails::SAND_WORMS.keep(self.game, history, now);
        if self.game.sprite(slot).state() == 9
            && self.game.scene().step | self.game.cast().are_paused == 0
        {
            self.game
                .set_sprite_subtype2(slot, history_head.wrapping_add(1) & 63);
        }
        let sprite_flags =
            self.game.sprite(slot).cel_flags() | self.game.sprite(slot).object_priority();
        let segment_count = self.game.garnish_y_low(slot);
        if (segment_count as i8) < 0 {
            return;
        }
        let reverse = self.game.sprite(slot).signed_field(SpriteField::VelocityY) < 0;
        let mut cel_index = sprite_offset as isize + if reverse { 7 } else { 0 };
        for segment in (0..=usize::from(segment_count)).rev() {
            let history = slot * 64 + usize::from(history_head);
            history_head = history_head.wrapping_sub(8) & 63;
            let index = cel_index as usize;
            let mut cel = crate::cel::read(self.game, index);
            let [x, y, height, angle] = trails::SAND_WORMS.get(self.game, history);
            cel.x = x.wrapping_sub(self.game.camera().back_x.to_le_bytes()[0]);
            if height < 128 {
                cel.y = y
                    .wrapping_sub(height)
                    .wrapping_sub(self.game.camera().back_y.to_le_bytes()[0]);
            }
            let angle = usize::from(angle);
            cel.charnum = if segment_count != 7 || segment != 0 {
                if usize::from(segment_count) == segment {
                    CHARACTER_1[angle]
                } else {
                    0xc6
                }
            } else {
                CHARACTER_0[angle]
            };
            cel.flags = FLAGS[angle] | sprite_flags;
            crate::cel::write(self.game, index, cel);
            crate::cel::set_size(self.game, index, 2);
            cel_index += if reverse { -1 } else { 1 };
        }
        for entry in 0..=usize::from(segment_count) {
            let history = slot * 64 + usize::from(shadow_head);
            shadow_head = shadow_head.wrapping_sub(8) & 63;
            let index = sprite_offset + 8 + entry;
            let mut cel = crate::cel::read(self.game, index);
            let [x, y, height, _] = trails::SAND_WORMS.get(self.game, history);
            cel.x = x.wrapping_sub(self.game.camera().back_x.to_le_bytes()[0]);
            if height < 128 {
                cel.y = y
                    .wrapping_add(10)
                    .wrapping_sub(self.game.camera().back_y.to_le_bytes()[0]);
            }
            cel.charnum = 0x6c;
            cel.flags = 0x34;
            crate::cel::write(self.game, index, cel);
            crate::cel::set_size(self.game, index, 2);
        }
        let state = self.game.sprite(slot).ai_state();
        if state == 1 {
            const INDEX: [usize; 16] = [4, 5, 4, 5, 4, 5, 4, 5, 4, 3, 2, 2, 1, 1, 0, 0];
            const CHARACTER: [u8; 6] = [0xee, 0xee, 0xec, 0xec, 0xce, 0xce];
            const FLAGS: [u8; 6] = [0, 0x40, 0, 0x40, 0, 0x40];
            self.body().cel_allocate_from_region_b(4);
            let cel = crate::cel::current_index(self.game);
            let frame = INDEX[usize::from(self.game.sprite(slot).main_delay() >> 3)];
            crate::cel::set_plain(
                self.game,
                cel,
                self.game
                    .sprite(slot)
                    .x_low()
                    .wrapping_sub(self.game.camera().back_x.to_le_bytes()[0]),
                self.game
                    .sprite(slot)
                    .y_low()
                    .wrapping_sub(self.game.camera().back_y.to_le_bytes()[0]),
                CHARACTER[frame],
                FLAGS[frame] | 0x31,
                2,
            );
        } else if state != 5 && self.game.sprite(slot).aux1_delay() != 0 {
            const X: [i8; 8] = [-8, 8, -10, 10, -16, 16, -24, 32];
            const Y: [i8; 8] = [0, 0, -1, -1, -1, -1, 3, 3];
            const CHARACTER: [u8; 8] = [0xe8, 0xe8, 0xe8, 0xe8, 0xea, 0xea, 0xea, 0xea];
            const FLAGS: [u8; 8] = [0, 0x40, 0, 0x40, 0, 0x40, 0, 0x40];
            const BIG: [u8; 8] = [2, 2, 2, 2, 2, 2, 0, 0];
            if ((self.game.sprite(slot).velocity_y() >> 6) ^ state) & 2 != 0 {
                self.body().cel_allocate_from_region_b(8);
            } else {
                self.body().cel_allocate_from_region_c(8);
            }
            let first_cel = crate::cel::current_index(self.game);
            let base = usize::from(((self.game.sprite(slot).aux1_delay() >> 2 & 3) ^ 3) * 2);
            let x = self
                .game
                .sprite(slot)
                .scratch_d()
                .wrapping_sub(self.game.camera().back_x.to_le_bytes()[0]);
            let y = self
                .game
                .sprite(slot)
                .wall_collision()
                .wrapping_sub(self.game.camera().back_y.to_le_bytes()[0]);
            for (entry, piece) in (0..2).rev().enumerate() {
                let index = base + piece;
                crate::cel::set_plain(
                    self.game,
                    first_cel + entry,
                    x.wrapping_add(X[index] as u8),
                    y.wrapping_add(Y[index] as u8),
                    CHARACTER[index],
                    FLAGS[index] | 0x31,
                    BIG[index],
                );
            }
        }
    }

    pub fn sprite_6d_rat(&mut self, slot: usize) {
        const GRAPHICS: [u8; 16] = [0, 0, 3, 3, 1, 2, 4, 5, 1, 2, 4, 5, 0, 0, 3, 3];
        const FLAGS: [u8; 16] = [
            0, 0x40, 0, 0x40, 0, 0, 0, 0, 0x40, 0x40, 0x40, 0x40, 0x80, 0xc0, 0x80, 0xc0,
        ];
        let animation = usize::from(self.game.sprite(slot).scratch_a());
        self.game.set_sprite_graphics(slot, GRAPHICS[animation]);
        self.game.set_sprite_cel_flags(
            slot,
            (self.game.sprite(slot).cel_flags() & 0x3f) | FLAGS[animation],
        );
        self.body().sprite_draw_single_large(slot);
        Mind::new(self.game, self.runtime).rat(slot);
    }

    pub fn sprite_6e_rope(&mut self, slot: usize) {
        const GRAPHICS: [i8; 8] = [0, 0, 2, 3, 2, 3, 1, 1];
        const FLAGS: [u8; 8] = [0, 0x40, 0, 0, 0x40, 0x40, 0, 0x40];
        let animation = usize::from(self.game.sprite(slot).scratch_a());
        self.game
            .set_sprite_graphics(slot, GRAPHICS[animation] as u8);
        self.game.set_sprite_cel_flags(
            slot,
            (self.game.sprite(slot).cel_flags() & 0x3f) | FLAGS[animation],
        );
        self.body().sprite_draw_single_large(slot);
        Mind::new(self.game, self.runtime).snake(slot);
    }

    pub fn sprite_6f_keese(&mut self, slot: usize) {
        self.game
            .set_sprite_object_priority(slot, self.game.sprite(slot).object_priority() | 0x30);
        self.body().sprite_draw_single_large(slot);
        Mind::new(self.game, self.runtime).bat(slot);
    }

    pub fn sprite_51_armos_statue(&mut self, slot: usize) {
        self.armos_draw(slot);
        if self.game.sprite(slot).scratch_f() != 0 {
            self.game.set_sprite_velocity_x(slot, 0);
            self.game.set_sprite_velocity_y(slot, 0);
        }
        Mind::new(self.game, self.runtime).statue(slot, &mut |mind| {
            FolkRuntime::sprite_repel_dash(mind.host, mind.game)
        });
    }

    pub fn armos_draw(&mut self, slot: usize) {
        const PIECES: [DrawMultipleData; 2] = [
            DrawMultipleData {
                x: 0,
                y: -16,
                char_flags: 0x00c0,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x00e0,
                ext: 2,
            },
        ];
        let mut info = PrepCelCoordsRet::default();
        if self.game.sprite(slot).ai_state() == 0 {
            let Some(prepared) = self.runtime.prep_cel_coord_or_double_ret(self.game, slot) else {
                return;
            };
            info = prepared;
        }
        self.runtime
            .draw_multiple_with_info(self.game, slot, &PIECES, &mut info);
        self.runtime.sprite_draw_shadow(self.game, slot, &info);
    }

    pub fn sprite_4e_popo(&mut self, slot: usize) {
        self.bot_draw(slot);
        Mind::new(self.game, self.runtime).tentacles(slot);
    }

    pub fn bot_draw(&mut self, slot: usize) {
        const GRAPHICS: [u8; 4] = [0, 1, 0, 1];
        const FLAGS: [u8; 4] = [0, 0, 0x40, 0x40];
        let frame = usize::from(self.game.sprite(slot).scratch_a());
        self.game.set_sprite_graphics(slot, GRAPHICS[frame]);
        self.game.set_sprite_cel_flags(
            slot,
            (self.game.sprite(slot).cel_flags() & !0x40) | FLAGS[frame],
        );
        self.body().sprite_draw_single_large(slot);
    }

    pub fn sprite_4c_geldman(&mut self, slot: usize) {
        let state = self.game.sprite(slot).ai_state();
        if state < 2 {
            let _ = self.runtime.prep_cel_coord(self.game, slot);
        } else {
            self.gerudo_man_draw(slot);
        }
        Mind::new(self.game, self.runtime).sandman(slot);
    }

    pub fn gerudo_man_draw(&mut self, slot: usize) {
        const X: [i8; 18] = [4, 4, 4, 4, 4, 4, -8, 8, 8, -8, 8, 8, -16, 0, 16, -16, 0, 16];
        const Y: [i8; 18] = [8, 8, 8, 8, 8, 8, 4, 4, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        const CHARACTER: [u8; 18] = [
            0xb8, 0xb8, 0xb8, 0xb8, 0xb8, 0xb8, 0xa6, 0xa6, 0xa6, 0xa6, 0xa6, 0xa6, 0xa4, 0xa2,
            0xa0, 0xa0, 0xa2, 0xa4,
        ];
        const FLAGS: [u8; 18] = [
            0, 0, 0, 0x40, 0x40, 0x40, 0, 0x40, 0x40, 0, 0x40, 0x40, 0x40, 0x40, 0x40, 0, 0, 0,
        ];
        const BIG: [u8; 18] = [0, 0, 0, 0, 0, 0, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2];
        let Some(info) = self.runtime.prep_cel_coord_or_double_ret(self.game, slot) else {
            return;
        };
        let first_cel = self.cel_current_index();
        let graphics = usize::from(self.game.sprite(slot).graphics());
        for (entry, piece) in (0..3).rev().enumerate() {
            let table = graphics * 3 + piece;
            crate::cel::set_helper0(
                self.game,
                first_cel + entry,
                info.x.wrapping_add(X[table] as i16 as u16),
                info.y.wrapping_add(Y[table] as i16 as u16),
                CHARACTER[table],
                FLAGS[table] | info.flags,
                BIG[table],
            );
        }
    }

    pub fn sprite_4d_toppo(&mut self, slot: usize) {
        let state = self.game.sprite(slot).ai_state();
        if state != 0 {
            self.game
                .set_sprite_object_priority(slot, self.game.sprite(slot).object_priority() | 0x30);
            self.toppo_draw(slot);
        }
        Mind::new(self.game, self.runtime).mole(
            slot,
            &mut |mind, slot| Folk::of(mind).toppo_verify_tile(slot),
            &mut |mind, slot| FolkRuntime::toppo_flustered(mind.host, mind.game, slot),
        );
    }

    pub fn toppo_verify_tile(&mut self, slot: usize) {
        let mut x = self.sprite_x(slot);
        let y = self.sprite_y(slot);
        if self.body().get_tile_attribute(0, &mut x, y) != 0x40 {
            self.game.set_sprite_ai_state(slot, 5);
        }
    }

    pub fn toppo_draw(&mut self, slot: usize) {
        const X: [i8; 15] = [0, 8, 8, 0, 8, 8, 0, 0, 8, 0, 0, 0, 0, 0, 0];
        const Y: [i8; 15] = [8, 8, 8, 8, 8, 8, 0, 8, 8, 0, 0, 0, 0, 0, 0];
        const CHARACTER: [u8; 15] = [
            0xc8, 0xc8, 0xc8, 0xca, 0xca, 0xca, 0xc0, 0xc8, 0xc8, 0xc2, 0xc2, 0xc2, 0xc2, 0xc2,
            0xc2,
        ];
        const FLAGS: [u8; 15] = [
            0, 0x40, 0x40, 0, 0x40, 0x40, 0, 0, 0x40, 0, 0, 0, 0x40, 0x40, 0x40,
        ];
        const BIG: [u8; 15] = [0, 0, 0, 0, 0, 0, 2, 0, 0, 2, 2, 2, 2, 2, 2];
        let Some(info) = self.runtime.prep_cel_coord_or_double_ret(self.game, slot) else {
            return;
        };
        let first_cel = self.cel_current_index();
        let graphics = usize::from(self.game.sprite(slot).graphics());
        let y_base = self.sprite_y(slot).wrapping_sub(self.game.camera().back_y);
        for (entry, piece) in (0..3).rev().enumerate() {
            let table = graphics * 3 + piece;
            let big = BIG[table];
            let mut flags = FLAGS[table] | info.flags;
            if big == 0 {
                flags = (flags & !0xf) | 2;
            }
            crate::cel::set_helper0(
                self.game,
                first_cel + entry,
                info.x.wrapping_add(X[table] as i16 as u16),
                (if big != 0 { info.y } else { y_base }).wrapping_add(Y[table] as i16 as u16),
                CHARACTER[table],
                flags,
                big,
            );
        }
    }
}
