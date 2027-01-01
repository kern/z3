//! Platforms on tracks, and pipes.

use super::*;

impl<R: DwellersRuntime> Dwellers<'_, '_, R> {
    pub fn somaria_platform_locate_path(&mut self, k: usize) {
        loop {
            let tile = self.somaria_platform_and_pipe_check_tile(k);
            self.game.set_sprite_scratch_e(k, tile);
            if (0xb0..0xbf).contains(&tile) {
                break;
            }
            self.set_sprite_x(k, self.sprite_x(k).wrapping_add(8));
            self.set_sprite_y(k, self.sprite_y(k).wrapping_add(8));
        }
        self.game
            .set_sprite_x_low(k, (self.game.sprite(k).x_low() & !7).wrapping_add(4));
        self.game
            .set_sprite_y_low(k, (self.game.sprite(k).y_low() & !7).wrapping_add(4));
        self.game
            .set_sprite_head_direction(k, self.game.sprite(k).scratch_d());
        self.somaria_platform_and_pipe_handle_movement(k);
        self.game.set_sprite_ignore_projectile(
            k,
            self.game.sprite(k).ignore_projectile().wrapping_add(1),
        );
        self.game.hero_mut().on_platform = 0;
        self.game.set_sprite_aux4_delay(k, 14);
        self.game
            .set_sprite_graphics(k, self.game.sprite(k).graphics().wrapping_add(1));
    }

    pub fn sprite_ed_somaria_platform(&mut self, k: usize) {
        match self.game.sprite(k).graphics() {
            0 => {
                self.somaria_platform_locate_path(k);
                if let Some(j) = self.runtime.spawn_superficial_bomb_blast(self.game, k) {
                    self.set_sprite_x(j, self.sprite_x(j).wrapping_sub(8));
                    self.set_sprite_y(j, self.sprite_y(j).wrapping_sub(8));
                }
            }
            1 => {
                const DX: [i8; 8] = [0, 0, -1, 1, -1, 1, 1, -1];
                const DY: [i8; 8] = [-1, 1, 0, 0, -1, 1, -1, 1];
                self.somaria_platform_draw(k);
                if self.body().sprite_return_if_inactive(k) {
                    return;
                }
                let no_drag = self.game.hero().dragged_x == 0 && self.game.hero().dragged_y == 0;
                if no_drag
                    && (self.game.hero().pit_state.wrapping_sub(2) as i8) < 0
                    && self.body().sprite_check_damage_to_link_ignore_layer(k)
                {
                    self.game.set_sprite_scratch_c(k, 1);
                    self.runtime.link_cancel_dash(self.game);
                    let state = self.game.hero().action;
                    if state != 19 && state != 3 {
                        if self.game.sprite(k).ai_state() != 0 {
                            self.somaria_platform_and_pipe_handle_movement(k);
                            return;
                        }
                        self.game.set_sprite_scratch_a(
                            k,
                            self.game.sprite(k).scratch_a().wrapping_add(1),
                        );
                        self.game.hero_mut().on_platform = 2;
                        if self.game.sprite(k).scratch_a() & 7 == 0 {
                            let tile = self.somaria_platform_and_pipe_check_tile(k);
                            if tile != self.game.sprite(k).scratch_e() {
                                self.game.set_sprite_scratch_e(k, tile);
                                self.game
                                    .set_sprite_head_direction(k, self.game.sprite(k).scratch_d());
                                self.somaria_platform_and_pipe_handle_movement(k);
                                self.somaria_platform_handle_drag(k);
                            }
                        }
                        if self.game.room().number.to_le_bytes()[0] != 36 {
                            let d = self.game.sprite(k).scratch_d() as usize;
                            self.game.hero_mut().dragged_x =
                                self.game.hero().dragged_x.wrapping_add_signed(DX[d] as i16);
                            self.game.hero_mut().dragged_y =
                                self.game.hero().dragged_y.wrapping_add_signed(DY[d] as i16);
                            self.body().sprite_move_xy(k);
                            self.somaria_platform_drag_link(k);
                        } else {
                            self.game.hero_mut().on_platform = 1;
                        }
                        return;
                    }
                }
                if self.game.sprite(k).scratch_c() != 0 {
                    self.game.hero_mut().on_platform = 0;
                    self.game.set_sprite_scratch_c(k, 0);
                }
            }
            _ => {}
        }
    }

    pub fn somaria_platform_and_pipe_handle_movement(&mut self, k: usize) {
        const XV: [i8; 8] = [0, 0, -16, 16, -16, 16, 16, -16];
        const YV: [i8; 8] = [-16, 16, 0, 0, -16, 16, -16, 16];
        self.somaria_platform_handle_junctions(k);
        let d = self.game.sprite(k).scratch_d() as usize;
        self.game
            .set_sprite_signed_field(k, SpriteField::VelocityX, XV[d]);
        self.game
            .set_sprite_signed_field(k, SpriteField::VelocityY, YV[d]);
    }

    pub fn somaria_platform_and_pipe_check_tile(&mut self, k: usize) -> u8 {
        let mut x = self.sprite_x(k);
        let y = self.sprite_y(k);
        self.body().get_tile_attribute(0, &mut x, y)
    }

    pub fn somaria_platform_draw(&mut self, k: usize) {
        const D: [DrawPiece; 16] = [
            (-16, -16, 0x00ac, 2),
            (0, -16, 0x40ac, 2),
            (-16, 0, 0x80ac, 2),
            (0, 0, 0xc0ac, 2),
            (-13, -13, 0x00ac, 2),
            (-3, -13, 0x40ac, 2),
            (-13, -3, 0x80ac, 2),
            (-3, -3, 0xc0ac, 2),
            (-10, -10, 0x00ac, 2),
            (-6, -10, 0x40ac, 2),
            (-10, -6, 0x80ac, 2),
            (-6, -6, 0xc0ac, 2),
            (-8, -8, 0x00ac, 2),
            (-8, -8, 0x40ac, 2),
            (-8, -8, 0x80ac, 2),
            (-8, -8, 0xc0ac, 2),
        ];
        self.runtime.allocate_cel_region_b(self.game, 0x10);
        let i = (self.game.sprite(k).aux4_delay() & 12) as usize;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 4]);
    }

    pub fn somaria_platform_handle_junctions(&mut self, k: usize) {
        let e = self.game.sprite(k).scratch_e();
        let mut d = self.game.sprite(k).scratch_d();
        let keys = self.game.buttons().held;
        let mut ai = 0;
        match e {
            0xb2 | 0xb5 => d ^= 3,
            0xb3 | 0xb4 => d ^= 2,
            0xb6 => {
                const MASK: [u8; 4] = [4, 8, 1, 2];
                ai = 1;
                if keys & MASK[d as usize] != 0 {
                    ai = 0;
                    d ^= 1;
                }
                self.game.hero_mut().hidden = 0;
                self.game.hero_mut().on_platform = 1;
            }
            0xb7..=0xbb => {
                const MASKS: [[u8; 4]; 5] = [
                    [3, 7, 6, 5],
                    [11, 3, 10, 9],
                    [9, 5, 12, 13],
                    [10, 6, 14, 12],
                    [11, 7, 14, 13],
                ];
                let t = keys & MASKS[(e - 0xb7) as usize][d as usize];
                if t & 8 != 0 {
                    d = 0
                } else if t & 4 != 0 {
                    d = 1
                } else if t & 2 != 0 {
                    d = 2
                } else if t & 1 != 0 {
                    d = 3
                } else if matches!((e, d), (0xb7, 0) | (0xb8, 1)) {
                    d = 2
                } else if matches!((e, d), (0xb9, 2) | (0xba, 3)) {
                    d = 0
                }
            }
            0xbc => {
                const MASK: [u8; 4] = [12, 12, 3, 3];
                ai = 1;
                let t = keys & MASK[d as usize];
                if t != 0 {
                    d = if t & 8 != 0 {
                        0
                    } else if t & 4 != 0 {
                        1
                    } else if t & 2 != 0 {
                        2
                    } else {
                        3
                    };
                    ai = 0;
                }
                self.game.hero_mut().on_platform = 1;
            }
            0xbe => {
                d ^= 1;
                self.game.hero_mut().hidden = 0;
                self.game.hero_mut().on_platform = 1;
            }
            _ => return,
        }
        self.game.set_sprite_scratch_d(k, d);
        self.game.set_sprite_ai_state(k, ai);
    }

    pub fn somaria_platform_handle_drag_x(&mut self, k: usize) {
        if (self.game.sprite(k).scratch_d() ^ self.game.sprite(k).head_direction()) & 2 != 0 {
            let old = self.game.sprite(k).x_low();
            let x = (old & !7).wrapping_add(4);
            let t = x.wrapping_sub(old);
            if t != 0 {
                self.game.hero_mut().dragged_x = (t as i8 as i16) as u16;
                self.game.set_sprite_x_low(k, x);
            }
        }
    }
    pub fn somaria_platform_handle_drag_y(&mut self, k: usize) {
        if (self.game.sprite(k).scratch_d() ^ self.game.sprite(k).head_direction()) & 2 != 0 {
            let old = self.game.sprite(k).y_low();
            let y = (old & !7).wrapping_add(4);
            let t = y.wrapping_sub(old);
            if t != 0 {
                self.game.hero_mut().dragged_y = (t as i8 as i16) as u16;
                self.game.set_sprite_y_low(k, y);
            }
        }
    }
    pub fn somaria_platform_handle_drag(&mut self, k: usize) {
        self.somaria_platform_handle_drag_x(k);
        self.somaria_platform_handle_drag_y(k);
    }

    pub fn somaria_platform_drag_link(&mut self, _k: usize) {
        let x = self
            .game
            .cast()
            .x
            .wrapping_sub(8)
            .wrapping_sub(self.game.hero().x);
        if x != 0 {
            let d = if x & 0x8000 != 0 { -1 } else { 1 };
            self.game.hero_mut().dragged_x =
                self.game.hero().dragged_x.wrapping_add_signed(d as i16);
        }
        let y = self
            .game
            .cast()
            .y
            .wrapping_sub(16)
            .wrapping_sub(self.game.hero().y);
        if y != 0 {
            let d = if y & 0x8000 != 0 { -1 } else { 1 };
            self.game.hero_mut().dragged_y =
                self.game.hero().dragged_y.wrapping_add_signed(d as i16);
        }
    }

    pub fn sprite_ae_pipe_down(&mut self, k: usize) {
        const DIRS: [u8; 4] = [8, 4, 2, 1];
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        match self.game.sprite(k).graphics() {
            0 => {
                self.game.set_u8(at::ALT_SPRITE_SPAWNED_FLAG, 0xff);
                self.game
                    .set_sprite_scratch_d(k, self.game.sprite(k).kind().wrapping_sub(0xae));
                self.somaria_platform_locate_path(k);
            }
            1 => {
                let mut tile = self.somaria_platform_and_pipe_check_tile(k);
                if tile == 0xbe {
                    self.game
                        .set_sprite_graphics(k, self.game.sprite(k).graphics().wrapping_add(1));
                    tile = self.game.sprite(k).scratch_d() ^ 1;
                    self.game.set_sprite_scratch_d(k, tile);
                }
                self.game.set_sprite_scratch_e(k, tile);
                self.game
                    .set_sprite_head_direction(k, self.game.sprite(k).scratch_d());
                self.somaria_platform_and_pipe_handle_movement(k);
                self.body().sprite_move_xy(k);
            }
            2 => {
                if self.game.get_u8(at::ALT_SPRITE_SPAWNED_FLAG) == 0xff
                    && self.body().sprite_check_damage_to_link_ignore_layer(k)
                {
                    if !self.runtime.pipe_validate_entry(self.game) {
                        self.game
                            .set_sprite_graphics(k, self.game.sprite(k).graphics().wrapping_add(1));
                        self.game.set_sprite_aux1_delay(k, 4);
                        self.runtime.link_reset_properties_a(self.game);
                        self.game.hero_mut().is_held = 1;
                        self.game.hero_mut().untouchable = 1;
                        self.game.set_u8(at::ALT_SPRITE_SPAWNED_FLAG, k as u8);
                    } else {
                        self.body().sprite_halt_all_movement();
                    }
                }
            }
            3 => {
                if self.game.sprite(k).aux1_delay() == 0 {
                    self.game
                        .set_sprite_graphics(k, self.game.sprite(k).graphics().wrapping_add(1));
                    self.game.hero_mut().hidden = 12;
                } else {
                    self.game.hero_mut().is_held = 1;
                    self.game.hero_mut().untouchable = 1;
                    let d = self.game.sprite(k).scratch_d() as usize;
                    self.pipe_handle_player_movement(DIRS[d]);
                }
            }
            4 => {
                self.game.set_sprite_subtype2(k, 3);
                let lx = self.game.hero().x;
                let ly = self.game.hero().y;
                let [xl, xh] = lx.to_le_bytes();
                let [yl, yh] = ly.to_le_bytes();
                self.game.hero_mut().safe_x_low = xl;
                self.game.hero_mut().safe_x_high = xh;
                self.game.hero_mut().safe_y_low = yl;
                self.game.hero_mut().safe_y_high = yh;
                loop {
                    self.game
                        .set_sprite_scratch_a(k, self.game.sprite(k).scratch_a().wrapping_add(1));
                    if self.game.sprite(k).scratch_a() & 7 == 0 {
                        let tile = self.somaria_platform_and_pipe_check_tile(k);
                        if (0xb2..0xb6).contains(&tile) {
                            self.runtime.queue_sfx2(self.game, k, 0x0b);
                        }
                        if tile != self.game.sprite(k).scratch_e() {
                            self.game.set_sprite_scratch_e(k, tile);
                            if tile == 0xbe {
                                self.game.set_sprite_graphics(
                                    k,
                                    self.game.sprite(k).graphics().wrapping_add(1),
                                );
                                self.game.set_sprite_aux1_delay(k, 24);
                            }
                            self.game
                                .set_sprite_head_direction(k, self.game.sprite(k).scratch_d());
                            self.somaria_platform_and_pipe_handle_movement(k);
                            self.somaria_platform_handle_drag(k);
                        }
                    }
                    self.body().sprite_move_xy(k);
                    let x = self.sprite_x(k).wrapping_sub(8);
                    let y = self.sprite_y(k).wrapping_sub(14);
                    let lx = self.game.hero().x;
                    let ly = self.game.hero().y;
                    if x != lx {
                        self.game.hero_mut().x = lx.wrapping_add(if x < lx { u16::MAX } else { 1 });
                    }
                    if y != ly {
                        self.game.hero_mut().y = ly.wrapping_add(if y < ly { u16::MAX } else { 1 });
                    }
                    let n = self.game.sprite(k).subtype2().wrapping_sub(1);
                    self.game.set_sprite_subtype2(k, n);
                    if n == 0 {
                        break;
                    }
                }
                self.game.hero_mut().step_x = self
                    .game
                    .hero()
                    .x_low()
                    .wrapping_sub(self.game.hero().safe_x_low)
                    .cast_signed();
                self.game.hero_mut().step_y = self
                    .game
                    .hero()
                    .y_low()
                    .wrapping_sub(self.game.hero().safe_y_low)
                    .cast_signed();
                let d = self.game.sprite(k).scratch_d() as usize;
                self.game.hero_mut().last_direction = DIRS[d];
                self.runtime.link_handle_moving_animation(self.game);
                self.runtime.handle_indoor_camera_and_doors(self.game);
                self.runtime.link_cancel_dash(self.game);
            }
            5 => {
                if self.game.sprite(k).aux1_delay() == 0 {
                    self.game.hero_mut().is_held = 0;
                    self.game.hero_mut().on_platform = 0;
                    self.game.hero_mut().untouchable = 0;
                    self.game.hero_mut().hidden = 0;
                    self.game.hero_mut().step_x = 0;
                    self.game.hero_mut().step_y = 0;
                    self.game.set_u8(at::ALT_SPRITE_SPAWNED_FLAG, 0xff);
                    self.game.set_sprite_graphics(k, 2);
                } else {
                    let d = (self.game.sprite(k).scratch_d() ^ 1) as usize;
                    self.pipe_handle_player_movement(DIRS[d]);
                }
            }
            _ => {}
        }
    }

    pub fn pipe_handle_player_movement(&mut self, direction: u8) {
        self.game.hero_mut().last_direction = direction;
        self.game.hero_mut().direction = direction;
        self.runtime.link_handle_velocity(self.game);
        self.runtime.link_handle_moving_animation(self.game);
        self.runtime.handle_indoor_camera_and_doors(self.game);
    }
}
