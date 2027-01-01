//! Octoroks, moblins, and the other common foes.

use super::*;

impl<R: CreaturesRuntime> Creatures<'_, '_, R> {
    pub fn sprite_08_octorok(&mut self, k: usize) {
        const DIR: [u8; 4] = [3, 2, 0, 1];
        const FL: [u8; 4] = [0x40, 0, 0, 0];
        let d = self.game.sprite(k).scratch_d();
        if self.game.sprite(k).aux1_delay() != 0 {
            self.game.set_sprite_scratch_d(k, DIR[usize::from(d)]);
        }
        self.game.set_sprite_cel_flags(
            k,
            (self.game.sprite(k).cel_flags() & !0x40)
                | FL[usize::from(d)]
                | if self.game.sprite(k).graphics() == 7 {
                    0x40
                } else {
                    0
                },
        );
        self.octorock_draw(k);
        self.game.set_sprite_scratch_d(k, d);
        let spins = self.game.sprite(k).kind() != 8;
        Mind::new(self.game, self.runtime).spitter(k, spins, &mut |mind, k| {
            Creatures::of(mind).octorok_fire_loogie(k)
        });
    }

    pub fn octorok_fire_loogie(&mut self, k: usize) {
        const X: [i8; 4] = [12, -12, 0, 0];
        const Y: [i8; 4] = [4, 4, 12, -12];
        const XV: [i8; 4] = [44, -44, 0, 0];
        const YV: [i8; 4] = [0, 0, 44, -44];
        self.runtime.sfx2_with_pan(self.game, k, 7);
        if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0x0c) {
            let i = usize::from(self.game.sprite(k).scratch_d());
            let x = self.sprite_x(k).wrapping_add(X[i] as i16 as u16);
            let y = self.sprite_y(k).wrapping_add(Y[i] as i16 as u16);
            self.set_sprite_x(j, x);
            self.set_sprite_y(j, y);
            self.game.set_sprite_velocity_x(j, XV[i] as u8);
            self.game.set_sprite_velocity_y(j, YV[i] as u8);
        }
    }

    pub fn octorock_draw(&mut self, k: usize) {
        const X: [i8; 9] = [8, 0, 4, 8, 0, 4, 9, -1, 4];
        const Y: [i8; 9] = [6, 6, 9, 6, 6, 9, 6, 6, 9];
        const CH: [u8; 9] = [0xbb, 0xbb, 0xba, 0xab, 0xab, 0xaa, 0xa9, 0xa9, 0xb9];
        const FL: [u8; 9] = [0x65, 0x25, 0x25, 0x65, 0x25, 0x25, 0x65, 0x25, 0x25];
        let Some((x, y, flags)) = self.runtime.prep_cel_with_flags_wide(self.game, k) else {
            return;
        };
        let d = usize::from(self.game.sprite(k).scratch_d());
        if d != 3 {
            let j = usize::from(self.game.sprite(k).scratch_c()) * 3 + d;
            self.runtime.emit_cel_wide(
                self.game,
                k,
                x.wrapping_add(X[j] as i16 as u16),
                y.wrapping_add(Y[j] as i16 as u16),
                CH[j],
                FL[j] | flags,
            );
        } else {
            self.game.drawing_mut().cursor = self.game.drawing().cursor.wrapping_add(4);
            self.game.drawing_mut().size_cursor = self.game.drawing().size_cursor.wrapping_add(1);
        }
        let f = self.game.sprite(k).flags2();
        self.game.set_sprite_flags2(k, f.wrapping_sub(1));
        self.runtime
            .prep_and_draw_single_large_no_prep(self.game, k, x, y, flags);
        self.game.set_sprite_flags2(k, f);
    }

    pub fn sprite_02_stalfos_head(&mut self, k: usize) {
        const FL: [u8; 4] = [0, 0, 0, 0x40];
        const GFX: [u8; 4] = [0, 1, 2, 1];
        self.game.set_sprite_floor(k, self.game.hero().layer);
        if self.game.sprite(k).aux1_delay() != 0 {
            self.body().cel_allocate_from_region_c(8);
        }
        let j = usize::from(self.game.sprite(k).subtype2() >> 3 & 3);
        self.game
            .set_sprite_cel_flags(k, (self.game.sprite(k).cel_flags() & !0x40) | FL[j]);
        self.game.set_sprite_graphics(k, GFX[j]);
        self.game.set_sprite_object_priority(k, 0x30);
        self.runtime.draw_single_large(self.game, k);
        Mind::new(self.game, self.runtime).flying_skull(k);
    }

    pub fn sprite_0d_buzzblob(&mut self, k: usize) {
        const GFX: [u8; 4] = [0, 1, 0, 2];
        const PRIO: [u8; 4] = [10, 2, 8, 2];
        let aux = self.game.sprite(k).aux1_delay();
        if aux != 0 {
            self.game.set_sprite_object_priority(
                k,
                (self.game.sprite(k).object_priority() & 0xf1) | PRIO[usize::from(aux >> 1 & 3)],
            );
        }
        self.sprite_cukeman(k);
        self.buzz_blob_draw(k);
        let phase = usize::from(self.game.sprite(k).subtype2() >> 3 & 3);
        self.game
            .set_sprite_graphics(k, GFX[phase] + u8::from(aux != 0) * 3);
        Mind::new(self.game, self.runtime).blob(k);
    }

    pub fn buzz_blob_draw(&mut self, k: usize) {
        const X: [i8; 3] = [0, 8, 0];
        const Y: [i8; 3] = [-8, -8, 0];
        const CH: [u8; 18] = [
            0xf0, 0xf0, 0xe1, 0, 0, 0xce, 0, 0, 0xce, 0xe3, 0xe3, 0xca, 0xe4, 0xe5, 0xcc, 0xe5,
            0xe4, 0xcc,
        ];
        const FL: [u8; 18] = [
            0, 0x40, 0, 0, 0, 0, 0, 0, 0x40, 0, 0x40, 0, 0, 0, 0, 0x40, 0x40, 0x40,
        ];
        const SIZE: [u8; 3] = [0, 0, 2];
        let Some((x, y, flags)) = self.runtime.prep_cel_with_flags_wide(self.game, k) else {
            return;
        };
        let g = usize::from(self.game.sprite(k).graphics());
        let cel_base = crate::cel::current_index(self.game);
        for (piece, i) in (0..3).rev().enumerate() {
            let ch = CH[g * 3 + i];
            crate::cel::set_helper0(
                self.game,
                cel_base + piece,
                x.wrapping_add(X[i] as u16),
                y.wrapping_add(Y[i] as u16),
                ch,
                FL[g * 3 + i] | flags,
                SIZE[i],
            );
            if ch == 0 {
                crate::cel::change(self.game, cel_base + piece, |piece| piece.y = 240);
            }
        }
        self.runtime.draw_shadow(self.game, k);
    }

    pub fn sprite_cukeman(&mut self, k: usize) {
        if self.game.sprite(k).head_direction() == 0 {
            return;
        }
        let x = self.sprite_x(k);
        let y = self.sprite_y(k);
        if self.game.sprite(k).state() == 9
            && (self.game.scene().step | self.game.cast().are_paused) == 0
            && x.wrapping_sub(self.game.hero().x).wrapping_add(0x18) < 0x30
            && self.game.hero().y.wrapping_sub(y).wrapping_add(0x20) < 0x30
            && self.game.buttons().pressed_more & 0x80 != 0
        {
            let subtype = self.game.sprite(k).subtype();
            self.game.dialogue_mut().number = 0x17a + u16::from(subtype & 1);
            self.game.set_sprite_subtype(k, subtype.wrapping_add(1));
            self.body().sprite_show_message_minimal();
        }
        let old = self.game.sprite(k).cel_flags() & 0xf0;
        self.game.set_sprite_cel_flags(k, old | 8);
        self.cukeman_draw(k);
        self.game.set_sprite_cel_flags(k, old | 0xd);
        self.body().cel_allocate_from_region_a(0x10);
    }

    pub fn cukeman_draw(&mut self, k: usize) {
        const D: [(i8, i8, u16, u8); 18] = [
            (0, 0, 0x01f3, 0),
            (7, 0, 0x41f3, 0),
            (4, 7, 0x07e0, 0),
            (-1, 2, 0x01f3, 0),
            (6, 1, 0x41f3, 0),
            (4, 8, 0x07e0, 0),
            (1, 1, 0x01f3, 0),
            (8, 2, 0x41f3, 0),
            (4, 8, 0x07e0, 0),
            (-2, 0, 0x01f3, 0),
            (10, 0, 0x41f3, 0),
            (4, 7, 0x07e0, 0),
            (0, 0, 0x01f3, 0),
            (8, 0, 0x41f3, 0),
            (4, 6, 0x07e0, 0),
            (-5, 0, 0x01f3, 0),
            (16, 0, 0x41f3, 0),
            (4, 8, 0x07e0, 0),
        ];
        let g = usize::from(self.game.sprite(k).graphics()) * 3;
        self.runtime.draw_multiple(self.game, k, &D[g..g + 3]);
    }

    pub fn sprite_0f_octoballoon(&mut self, k: usize) {
        const Z: [u8; 8] = [16, 17, 18, 19, 20, 19, 18, 17];
        let phase = usize::from(self.game.sprite(k).subtype2() >> 3 & 7);
        self.game.set_sprite_z(k, Z[phase]);
        self.octoballoon_draw(k);
        Mind::new(self.game, self.runtime).balloon(
            k,
            &mut |mind| CreaturesRuntime::octoballoon_find(mind.host, mind.game),
            &mut |mind, k| Creatures::of(mind).octoballoon_recoil_link(k),
        );
    }

    pub fn octoballoon_draw(&mut self, k: usize) {
        const X: [i8; 12] = [-4, 4, -4, 4, -8, 8, -8, 8, -4, 4, -4, 4];
        const Y: [i8; 12] = [-4, -4, 4, 4, -8, -8, 8, 8, -4, -4, 4, 4];
        const CH: [u8; 12] = [
            0x8c, 0x8c, 0x9c, 0x9c, 0x86, 0x86, 0x86, 0x86, 0x86, 0x86, 0x86, 0x86,
        ];
        const FL: [u8; 12] = [0, 0x40, 0, 0x40, 0, 0x40, 0x80, 0xc0, 0, 0x40, 0x80, 0xc0];
        let mut d = 0;
        if self.game.sprite(k).state() == 6 {
            let delay = self.game.sprite(k).main_delay();
            if delay == 6 && self.game.scene().step == 0 {
                self.octoballoon_form_babby(k);
            }
            d = usize::from((delay >> 1 & 4) + 4);
        }
        let Some((_, _, flags)) = self.runtime.prep_cel_with_flags(self.game, k) else {
            return;
        };
        // The C loop advances a local cel pointer, leaving the global cel
        // pointer unchanged for SpriteDraw_Shadow. Its coordinates are 16-bit.
        let x = self.game.work().first;
        let y = self.game.work().second;
        let base = crate::cel::current_index(self.game);
        for i in (0..4).rev() {
            let j = d + i;
            crate::cel::set_helper0(
                self.game,
                base + (3 - i),
                x.wrapping_add_signed(i16::from(X[j])),
                y.wrapping_add_signed(i16::from(Y[j])),
                CH[j],
                FL[j] | flags,
                2,
            );
        }
        self.runtime.draw_shadow(self.game, k);
    }

    pub fn sprite_01_vulture_bounce(&mut self, k: usize) {
        self.game
            .set_sprite_object_priority(k, self.game.sprite(k).object_priority() | 0x30);
        self.runtime.vulture_draw(self.game, k);
        Mind::new(self.game, self.runtime).vulture(k, &mut |mind, k, speed| {
            CreaturesRuntime::project_speed_towards_link(mind.host, mind.game, k, speed)
        });
    }

    pub fn sprite_20_sluggula(&mut self, k: usize) {
        const GRAPHICS: [u8; 8] = [0, 1, 0, 1, 2, 3, 4, 5];
        const CEL_FLAGS: [u8; 8] = [0x40, 0x40, 0, 0, 0, 0, 0, 0];
        let j = usize::from(
            (self.game.sprite(k).scratch_d() << 1) | ((self.game.sprite(k).subtype2() & 8) >> 3),
        );
        self.game.set_sprite_graphics(k, GRAPHICS[j]);
        self.game
            .set_sprite_cel_flags(k, (self.game.sprite(k).cel_flags() & 191) | CEL_FLAGS[j]);
        self.runtime.draw_single_large(self.game, k);
        Mind::new(self.game, self.runtime)
            .slug(k, &mut |mind, k| Creatures::of(mind).sluggula_drop_bomb(k));
    }

    pub fn sluggula_drop_bomb(&mut self, k: usize) {
        if let Some(j) = self.runtime.spawn_dynamic_ex(self.game, k, 0x4a, 11) {
            self.runtime.set_spawned_coordinates(self.game, j);
            self.sprite_transmute_to_bomb(j);
        }
    }

    pub fn sprite_18_mini_moldorm(&mut self, k: usize) {
        self.runtime.moldorm_draw(self.game, k);
        Mind::new(self.game, self.runtime).worm(k, &mut |mind, k| {
            Creatures::of(mind).sprite_prep_mini_moldorm_bounce(k)
        });
    }

    pub fn sprite_09_giant_moldorm(&mut self, k: usize) {
        self.runtime.giant_moldorm_draw(self.game, k);
        Mind::new(self.game, self.runtime).great_worm(k);
    }

    pub fn sprite_27_deadrock(&mut self, k: usize) {
        const GRAPHICS: [u8; 9] = [0, 1, 0, 1, 2, 2, 3, 3, 4];
        const CEL_FLAGS: [u8; 9] = [0x40, 0x40, 0, 0, 0, 0x40, 0, 0x40, 0];
        let aux2 = self.game.sprite(k).aux2_delay();
        let index = if if aux2 != 0 {
            aux2 & 4 != 0
        } else {
            self.game.sprite(k).ai_state() != 2
        } {
            usize::from(self.game.sprite(k).scratch_a())
        } else {
            8
        };
        self.game.set_sprite_graphics(k, GRAPHICS[index]);
        self.game.set_sprite_cel_flags(
            k,
            (self.game.sprite(k).cel_flags() & !0x40) | CEL_FLAGS[index],
        );
        self.runtime.draw_single_large(self.game, k);
        Mind::new(self.game, self.runtime)
            .rock_beast(k, &mut |mind| mind.host.repel_dash(mind.game));
    }

    pub fn sprite_19_poe(&mut self, k: usize) {
        const CEL_FLAGS: [u8; 2] = [0x40, 0];
        let direction = usize::from(self.game.sprite(k).velocity_x() >> 7);
        self.game.set_sprite_scratch_d(k, direction as u8);
        self.game.set_sprite_cel_flags(
            k,
            (self.game.sprite(k).cel_flags() & !0x40) | CEL_FLAGS[direction],
        );
        if self.game.sprite(k).scratch_e() == 0 {
            self.game
                .set_sprite_object_priority(k, self.game.sprite(k).object_priority() | 0x30);
        }
        self.poe_draw(k);
        self.game.drawing_mut().cursor = self.game.drawing().cursor.wrapping_add(4);
        self.game.drawing_mut().size_cursor = self.game.drawing().size_cursor.wrapping_add(1);
        self.game
            .set_sprite_flags2(k, self.game.sprite(k).flags2().wrapping_sub(1));
        self.runtime.draw_single_large(self.game, k);
        self.game
            .set_sprite_flags2(k, self.game.sprite(k).flags2().wrapping_add(1));
        Mind::new(self.game, self.runtime).ghost(k);
    }

    pub fn poe_draw(&mut self, k: usize) {
        const X: [i8; 2] = [9, -1];
        const CHARACTER: [u8; 4] = [0x7c, 0x80, 0xb7, 0x80];
        let Some((x, y, flags)) = self.runtime.prep_cel_with_flags_wide(self.game, k) else {
            return;
        };
        let direction = usize::from(self.game.sprite(k).scratch_d());
        let character = CHARACTER[usize::from((self.game.sprite(k).subtype2() >> 3) & 3)];
        let cel_ptr = self.game.drawing().cursor;
        let cel_ext_ptr = self.game.drawing().size_cursor;
        self.runtime.emit_cel_wide(
            self.game,
            k,
            x.wrapping_add_signed(i16::from(X[direction])),
            y.wrapping_add(9),
            character,
            (flags & 0xf0) | 2,
        );
        // C's `Poe_Draw` writes through `GetCelCurPtr()` without advancing
        // either global cursor; the caller advances exactly one entry.
        self.game.drawing_mut().cursor = cel_ptr;
        self.game.drawing_mut().size_cursor = cel_ext_ptr;
    }

    pub fn moblin_materialize_spear(&mut self, k: usize) {
        const X: [i8; 4] = [11, -2, -3, 11];
        const Y: [i8; 4] = [-3, -3, 3, -11];
        const X_VELOCITY: [i8; 4] = [32, -32, 0, 0];
        const Y_VELOCITY: [i8; 4] = [0, 0, 32, -32];
        let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0x1b) else {
            return;
        };
        self.runtime.set_spawned_coordinates(self.game, j);
        self.game.set_sprite_z(j, 0);
        self.game.set_sprite_scratch_a(j, 3);
        let direction = self.game.sprite(k).scratch_d();
        self.game.set_sprite_scratch_d(j, direction);
        let i = usize::from(direction);
        let x = u16::from_le_bytes([self.game.sprite(j).x_low(), self.game.sprite(j).x_high()])
            .wrapping_add(X[i] as u16);
        let y = u16::from_le_bytes([self.game.sprite(j).y_low(), self.game.sprite(j).y_high()])
            .wrapping_add(Y[i] as u16);
        self.set_sprite_x(j, x);
        self.set_sprite_y(j, y);
        self.game.set_sprite_velocity_x(j, X_VELOCITY[i] as u8);
        self.game.set_sprite_velocity_y(j, Y_VELOCITY[i] as u8);
    }

    pub fn sprite_12_moblin(&mut self, k: usize) {
        self.moblin_draw(k);
        Mind::new(self.game, self.runtime).spearman(k, &mut |mind, k| {
            Creatures::of(mind).moblin_materialize_spear(k)
        });
    }

    pub fn moblin_draw(&mut self, k: usize) {
        const OBJECT_OFFSET: [usize; 12] = [2, 2, 0, 0, 2, 2, 2, 2, 2, 2, 2, 2];
        const HEAD_CHARACTER: [u8; 4] = [0x88, 0x88, 0x86, 0x84];
        const HEAD_HFLIP: [u8; 4] = [0x40, 0, 0, 0];
        let graphics = usize::from(self.game.sprite(k).graphics());
        let start = graphics * 4;
        self.runtime
            .draw_multiple(self.game, k, &MOBLIN_DRAW[start..start + 4]);
        if self.game.sprite(k).pause() != 0 {
            return;
        }
        if self.game.sprite(k).aux1_delay() != 0 {
            for piece in 0..4 {
                self.runtime.hide_cel_piece_if_small(self.game, piece);
            }
        }
        let direction = usize::from(self.game.sprite(k).head_direction());
        self.runtime.set_cel_piece_char_and_hflip(
            self.game,
            OBJECT_OFFSET[graphics],
            HEAD_CHARACTER[direction],
            HEAD_HFLIP[direction],
        );
        self.runtime.draw_shadow(self.game, k);
    }

    pub fn sprite_0e_snapdragon(&mut self, k: usize) {
        const GRAPHICS: [u8; 4] = [4, 0, 6, 2];
        let direction = usize::from(self.game.sprite(k).scratch_d());
        self.game
            .set_sprite_graphics(k, self.game.sprite(k).scratch_b() + GRAPHICS[direction]);
        self.snapdragon_draw(k);
        Mind::new(self.game, self.runtime).snapper(k);
    }

    pub fn snapdragon_draw(&mut self, k: usize) {
        let start = usize::from(self.game.sprite(k).graphics()) * 4;
        self.runtime
            .draw_multiple(self.game, k, &SNAPDRAGON_DRAW[start..start + 4]);
        self.runtime.draw_shadow(self.game, k);
    }

    pub(super) fn hinox_throws(&mut self, k: usize) {
        const BOMB_X: [i8; 4] = [8, -8, -13, 13];
        const BOMB_Y: [i8; 4] = [-11, -11, -16, -16];
        const BOMB_X_VELOCITY: [i8; 4] = [24, -24, 0, 0];
        const BOMB_Y_VELOCITY: [i8; 4] = [0, 0, 24, -24];
        let direction = usize::from(self.game.sprite(k).scratch_d());
        if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0x4a) {
            self.runtime.set_spawned_coordinates(self.game, j);
            self.game.set_sprite_z(j, 0);
            self.sprite_transmute_to_bomb(j);
            self.game.set_sprite_aux1_delay(j, 64);
            let x = u16::from_le_bytes([self.game.sprite(j).x_low(), self.game.sprite(j).x_high()])
                .wrapping_add(BOMB_X[direction] as u16);
            let y = u16::from_le_bytes([self.game.sprite(j).y_low(), self.game.sprite(j).y_high()])
                .wrapping_add(BOMB_Y[direction] as u16);
            self.set_sprite_x(j, x);
            self.set_sprite_y(j, y);
            self.game
                .set_sprite_velocity_x(j, BOMB_X_VELOCITY[direction] as u8);
            self.game
                .set_sprite_velocity_y(j, BOMB_Y_VELOCITY[direction] as u8);
            self.game.set_sprite_velocity_z(j, 40);
        }
    }

    pub fn sprite_11_hinox(&mut self, k: usize) {
        self.hinox_draw(k);
        Mind::new(self.game, self.runtime)
            .bomber(k, &mut |mind, k| Creatures::of(mind).hinox_throws(k));
    }

    pub fn hinox_draw(&mut self, k: usize) {
        const COUNT: [usize; 12] = [4, 4, 4, 4, 3, 3, 3, 3, 5, 5, 4, 4];
        const OFFSET: [usize; 12] = [0, 4, 8, 12, 16, 19, 22, 25, 28, 33, 38, 42];
        let graphics = usize::from(self.game.sprite(k).graphics());
        let start = OFFSET[graphics];
        self.runtime
            .draw_multiple(self.game, k, &HINOX_DRAW[start..start + COUNT[graphics]]);
        self.runtime.draw_shadow(self.game, k);
    }

    pub fn sprite_23_red_bari(&mut self, k: usize) {
        let c = self.game.sprite(k).scratch_c();
        if (c as i8) < 0 {
            let h = self.game.sprite(k).head_direction();
            if h != 16 {
                self.game.set_sprite_head_direction(k, h.wrapping_add(1));
            } else {
                self.game.set_sprite_velocity_x(k, 255);
                self.game.set_sprite_subtype(k, 255);
                self.body().sprite_check_tile_collision2(k);
                self.game.set_sprite_subtype(k, 0);
                let t = self.game.cast().tile_kind;
                if t == 0 {
                    self.game.set_sprite_scratch_c(k, 0);
                    self.game.set_sprite_ignore_projectile(k, 0);
                    let delay = (self.runtime.random_number(self.game) & 63).wrapping_add(128);
                    self.game.set_sprite_aux1_delay(k, delay);
                } else {
                    self.game.set_sprite_ignore_projectile(k, t);
                }
            }
            return;
        }
        if c != 0 {
            self.runtime.draw_single_small(self.game, k);
        } else if self.game.sprite(k).graphics() >= 2 {
            self.runtime.draw_single_large(self.game, k);
        } else {
            self.red_bari_draw(k);
        }
        Mind::new(self.game, self.runtime).jellyfish(k, &mut |mind, k| {
            Creatures::of(mind).red_bari_split(k);
        });
    }

    pub fn red_bari_split(&mut self, k: usize) {
        const X: [i8; 2] = [0, 8];
        const X_VELOCITY: [i8; 2] = [-32, 32];
        for index in (0..=1).rev() {
            self.game.cast_mut().counter = index as u8;
            let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0x23) else {
                continue;
            };
            self.runtime.set_spawned_coordinates(self.game, j);
            self.game.set_sprite_flags3(j, 0x33);
            self.game.set_sprite_cel_flags(j, 3);
            self.game.set_sprite_flags4(j, 1);
            self.game.set_sprite_scratch_c(j, 1);
            let x = u16::from_le_bytes([self.game.sprite(j).x_low(), self.game.sprite(j).x_high()])
                .wrapping_add(X[index] as u16);
            self.set_sprite_x(j, x);
            self.game.set_sprite_velocity_x(j, X_VELOCITY[index] as u8);
            self.game.set_sprite_aux2_delay(j, 8);
            self.game.set_sprite_aux1_delay(j, 64);
        }
        self.game.cast_mut().counter = 0xff;
    }

    pub fn red_bari_draw(&mut self, k: usize) {
        const PIECES: [(i8, i8, u16, u8); 8] = [
            (0, 0, 0x0022, 0),
            (8, 0, 0x4022, 0),
            (0, 8, 0x0032, 0),
            (8, 8, 0x4032, 0),
            (0, 0, 0x0023, 0),
            (8, 0, 0x4023, 0),
            (0, 8, 0x0033, 0),
            (8, 8, 0x4033, 0),
        ];
        let start = usize::from(self.game.sprite(k).graphics()) * 4;
        self.runtime
            .draw_multiple(self.game, k, &PIECES[start..start + 4]);
        self.runtime.draw_shadow(self.game, k);
    }

    pub fn sprite_13_mini_helmasaur(&mut self, k: usize) {
        const GRAPHICS: [u8; 8] = [3, 4, 3, 4, 2, 2, 5, 5];
        const CEL_FLAGS: [u8; 8] = [0x40, 0x40, 0, 0, 0, 0x40, 0x40, 0];
        let mut index = usize::from(
            ((self.game.sprite(k).subtype2() >> 2) & 1) | (self.game.sprite(k).scratch_d() << 1),
        );
        self.game.set_sprite_graphics(k, GRAPHICS[index]);
        self.game.set_sprite_cel_flags(
            k,
            (self.game.sprite(k).cel_flags() & !0x40) | CEL_FLAGS[index],
        );
        if ((k as u8) ^ self.game.scene().frame) & 15 == 0 {
            let x_velocity = self.game.sprite(k).velocity_x();
            let y_velocity = self.game.sprite(k).velocity_y();
            let abs_x = (x_velocity as i8).unsigned_abs();
            let abs_y = (y_velocity as i8).unsigned_abs();
            index = usize::from(if abs_x >= abs_y {
                x_velocity >> 7
            } else {
                (y_velocity >> 7) + 2
            });
            self.game.set_sprite_scratch_d(k, index as u8);
        }
        self.runtime.draw_single_large(self.game, k);
        self.helmasaur_hardhat_beetle_common(k);
    }

    pub fn sprite_26_hardhat_beetle(&mut self, k: usize) {
        self.game
            .set_sprite_graphics(k, (self.game.sprite(k).subtype2() >> 2) & 1);
        self.hardhat_beetle_draw(k);
        self.helmasaur_hardhat_beetle_common(k);
    }

    pub fn helmasaur_hardhat_beetle_common(&mut self, k: usize) {
        Mind::new(self.game, self.runtime).beetle(k);
    }

    pub fn hardhat_beetle_draw(&mut self, k: usize) {
        const PIECES: [(i8, i8, u16, u8); 4] = [
            (0, -4, 0x0140, 2),
            (0, 2, 0x0142, 2),
            (0, -5, 0x0140, 2),
            (0, 2, 0x0144, 2),
        ];
        let start = usize::from(self.game.sprite(k).graphics()) * 2;
        self.runtime
            .draw_multiple(self.game, k, &PIECES[start..start + 2]);
        if self.game.sprite(k).flags3() & 0x10 != 0 {
            self.runtime.draw_shadow(self.game, k);
        }
    }

    pub fn sprite_71_leever(&mut self, k: usize) {
        if self.game.sprite(k).ai_state() != 0 {
            self.leever_draw(k);
        } else {
            let _ = self.runtime.prep_cel(self.game, k);
        }
        if self.game.sprite(k).pause() != 0 {
            self.game.set_sprite_state(k, 8);
        }
        Mind::new(self.game, self.runtime).digger(k);
    }

    pub fn leever_draw(&mut self, k: usize) {
        const NUM: [u8; 14] = [1, 1, 1, 3, 3, 3, 3, 3, 3, 1, 1, 1, 1, 1];
        const X: [i8; 56] = [
            2, 6, 6, 6, 0, 8, 8, 8, 0, 8, 8, 8, 0, 8, 0, 8, 0, 8, 0, 8, 0, 0, 0, 8, 0, 0, 0, 8, 0,
            0, 0, 8, 0, 0, 0, 8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ];
        const Y: [i8; 56] = [
            8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 5, 5, 8, 8, 5, 5, 8, 8, 2, 2, 8, 8, 1, 1, 8, 8, 0,
            0, 8, 8, -1, -1, 8, 8, 8, -2, -2, 0, 8, -2, -2, 0, 8, -2, -2, 0, 8, -2, -2, 0, 8, -2,
            -2, 0,
        ];
        const CH: [u8; 56] = [
            0x28, 0x28, 0x28, 0x28, 0x28, 0x28, 0x28, 0x28, 0x38, 0x38, 0x38, 0x38, 8, 9, 0x28,
            0x28, 8, 9, 0xd9, 0xd9, 8, 8, 0xd8, 0xd8, 8, 8, 0xda, 0xda, 6, 6, 0xd9, 0xd9, 0x26,
            0x26, 0xd8, 0xd8, 0x6c, 6, 6, 0, 0x6c, 0x26, 0x26, 0, 0x6c, 6, 6, 0, 0x6c, 0x26, 0x26,
            0, 0x6c, 8, 8, 0,
        ];
        const FL: [u8; 56] = [
            1, 0x41, 0x41, 0x41, 1, 0x41, 0x41, 0x41, 1, 0x41, 0x41, 0x41, 1, 1, 1, 0x41, 1, 1, 0,
            0x40, 1, 1, 0, 0x40, 1, 1, 0, 0x40, 1, 1, 0, 0x40, 0, 1, 0, 0x40, 6, 0x41, 0x41, 0, 6,
            0x41, 0x41, 0, 6, 1, 1, 0, 6, 1, 1, 0, 6, 1, 1, 0,
        ];
        const BIG: [u8; 56] = [
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 2, 0, 0, 2, 2, 0, 0, 2,
            2, 0, 0, 2, 2, 0, 0, 2, 2, 2, 0, 2, 2, 2, 0, 2, 2, 2, 0, 2, 2, 2, 0, 2, 2, 2, 0,
        ];
        let Some((x, y, base_flags)) = self.runtime.prep_cel_with_flags_wide(self.game, k) else {
            return;
        };
        let d = usize::from(self.game.sprite(k).graphics());
        let cel_base = crate::cel::current_index(self.game);
        for i in (0..=usize::from(NUM[d])).rev() {
            let j = d * 4 + i;
            let mut f = base_flags;
            if CH[j] >= 0x60 || CH[j] == 0x28 || CH[j] == 0x38 {
                f &= 0xf0;
            }
            crate::cel::set_helper0(
                self.game,
                cel_base + usize::from(NUM[d]) - i,
                x.wrapping_add_signed(i16::from(X[j])),
                y.wrapping_add_signed(i16::from(Y[j])),
                CH[j],
                FL[j] | f,
                BIG[j],
            );
        }
    }

    pub fn sprite_d3_stal(&mut self, k: usize) {
        if self.game.look().loaded_characters < 3 {
            if self.game.sprite(k).ai_state() == 0 {
                self.body().cel_allocate_from_region_b(4);
            }
            self.stal_draw(k);
        }
        Mind::new(self.game, self.runtime).skull(k, &mut |mind, _| mind.host.repel_dash(mind.game));
    }

    pub fn stal_draw(&mut self, k: usize) {
        const P: [(i8, i8, u16, u8); 6] = [
            (0, 0, 0x0044, 2),
            (4, 11, 0x0070, 0),
            (0, 0, 0x0044, 2),
            (4, 12, 0x0070, 0),
            (0, 0, 0x0044, 2),
            (4, 13, 0x0070, 0),
        ];
        let n = if self.game.sprite(k).ai_state() != 0 {
            2
        } else {
            1
        };
        let start = usize::from(self.game.sprite(k).graphics()) * 2;
        self.runtime
            .draw_multiple(self.game, k, &P[start..start + n]);
        if n == 2 {
            self.runtime.draw_shadow(self.game, k);
        }
    }

    pub fn sprite_10_octoballoon_baby(&mut self, k: usize) {
        let subtype = self.game.sprite(k).subtype2();
        if subtype == 0 {
            self.game.set_sprite_state(k, 0);
        }
        if subtype >= 64 || subtype & 1 == 0 {
            self.runtime.draw_single_small(self.game, k);
        }
        Mind::new(self.game, self.runtime).small_balloon(k);
    }

    pub fn buzzblob_select_new_direction(&mut self, k: usize) {
        Mind::new(self.game, self.runtime).wander(k);
    }

    pub fn sprite_0c_octorok_stone(&mut self, k: usize) {
        Mind::new(self.game, self.runtime).stone(
            k,
            &mut |mind, k| Creatures::of(mind).sprite_draw_octorok_stone_crumbling(k),
            &mut |mind, k| CreaturesRuntime::draw_single_large(mind.host, mind.game, k),
        );
    }

    pub fn sprite_draw_octorok_stone_crumbling(&mut self, k: usize) {
        const X: [i8; 16] = [
            0, 8, 0, 8, -8, 16, -8, 16, -12, 20, -12, 20, -14, 22, -14, 22,
        ];
        const Y: [i8; 16] = [
            0, 0, 8, 8, -8, -8, 16, 16, -12, -12, 20, 20, -14, -14, 22, 22,
        ];
        const FL: [u8; 16] = [
            0, 0x40, 0x80, 0xc0, 0, 0x40, 0x80, 0xc0, 0, 0x40, 0x80, 0xc0, 0, 0x40, 0x80, 0xc0,
        ];
        let Some((x, y, _)) = self.runtime.prep_cel_with_flags_wide(self.game, k) else {
            return;
        };
        let cel_pointer = self.game.drawing().cursor;
        let extended_pointer = self.game.drawing().size_cursor;
        let g = usize::from((self.game.sprite(k).main_delay() >> 1 & 0xc) ^ 0xc);
        for i in (0..4).rev() {
            let j = g + i;
            self.runtime.emit_cel_wide(
                self.game,
                k,
                x.wrapping_add_signed(i16::from(X[j])),
                y.wrapping_add_signed(i16::from(Y[j])),
                0xbc,
                FL[j] | 0x2d,
            );
        }
        self.game.drawing_mut().cursor = cel_pointer;
        self.game.drawing_mut().size_cursor = extended_pointer;
    }

    pub fn octoballoon_recoil_link(&mut self, k: usize) {
        if self.game.hero().knocked_back_for == 0 {
            self.game.hero_mut().knocked_back_for = 4;
            self.body().sprite_apply_recoil_to_link(k, 16);
            self.body().sprite_invert_speed_xy(k);
        }
    }

    pub fn octoballoon_form_babby(&mut self, k: usize) {
        const XV: [i8; 6] = [16, 11, -11, -16, -11, 11];
        const YV: [i8; 6] = [0, 11, 11, 0, -11, -11];
        self.runtime.sfx2_with_pan(self.game, k, 12);
        for i in (0..6).rev() {
            if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0x10) {
                self.runtime.set_spawned_coordinates(self.game, j);
                self.game.set_sprite_velocity_x(j, XV[i] as u8);
                self.game.set_sprite_velocity_y(j, YV[i] as u8);
                self.game.set_sprite_velocity_z(j, 48);
                self.game.set_sprite_subtype2(j, 255);
            }
        }
    }

    pub fn sprite_22_ropa(&mut self, k: usize) {
        self.ropa_draw(k);
        Mind::new(self.game, self.runtime).hopper(k);
    }

    pub fn ropa_draw(&mut self, k: usize) {
        const PIECES: [(i8, i8, u16, u8); 12] = [
            (0, -8, 0x0026, 0),
            (8, -8, 0x0027, 0),
            (0, 0, 0x0008, 2),
            (0, -8, 0x0036, 0),
            (8, -8, 0x0037, 0),
            (0, 0, 0x000a, 2),
            (0, -8, 0x4027, 0),
            (8, -8, 0x4026, 0),
            (0, 0, 0x4008, 2),
            (0, -8, 0x4037, 0),
            (8, -8, 0x4036, 0),
            (0, 0, 0x4008, 2),
        ];
        let start = usize::from(self.game.sprite(k).graphics()) * 3;
        self.runtime
            .draw_multiple(self.game, k, &PIECES[start..start + 3]);
        self.runtime.draw_shadow(self.game, k);
    }

    pub fn hinox_throw_bomb(&mut self, _k: usize) {}

    pub fn hinox_face_link(&mut self, k: usize) {
        Mind::new(self.game, self.runtime).bomber_looks(k);
    }

    pub fn hinox_set_direction(&mut self, k: usize, direction: u8) {
        Mind::new(self.game, self.runtime).bomber_goes(k, direction);
    }
}
