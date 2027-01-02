//! Splashes, dust, smoke and stars.

use super::*;

const BLUE: u8 = shown::bits::colors(2);
/// Turns of each picture of the dust of one who runs, and of smoke.
const DUST_TURNS: u8 = 3;
const SMOKE_TURNS: u8 = 7;
const SMOKE_PICTURES: usize = 3;
/// Smoke is a bit below the hero.
const SMOKE_DOWN: u16 = 4;
/// Turns of each picture of a splash, and how many it has.
const SPLASH_TURNS: u8 = 6;
const SPLASH_PICTURES: usize = 5;

impl<R: AncillaRuntime> Ancilla<'_, '_, R> {
    pub fn ancilla_add_dash_dust_charging(&mut self, kind: u8, limit: u8) -> Option<usize> {
        self.add_dashing_dust_ex(kind, limit, 0)
    }

    /// Exact port of `AddDashingDustEx`.
    pub fn add_dashing_dust_ex(&mut self, kind: u8, limit: u8, flag: u8) -> Option<usize> {
        const DOWN: u16 = 20;
        const X: [i8; 4] = [4, 4, 6, 0];
        const Y: [i8; 4] = [20, 4, 16, 16];
        let k = self.add_ancilla(kind, limit)?;
        self.set_step(k, flag);
        self.set_item_to_link(k, 0);
        self.set_timer(k, DUST_TURNS);
        let direction = usize::from(self.game.hero().facing >> 1);
        self.set_direction(k, direction as u8);
        let link_x = self.game.hero().x;
        let link_y = self.game.hero().y;
        if flag == 0 {
            self.set_xy(k, link_x, link_y.wrapping_add(DOWN));
        } else {
            self.set_xy(
                k,
                link_x.wrapping_add(i16::from(X[direction]) as u16),
                link_y.wrapping_add(i16::from(Y[direction]) as u16),
            );
        }
        Some(k)
    }

    pub fn add_hit_stars(&mut self, kind: u8, limit: u8) -> Option<usize> {
        /// Who digs up or taps something makes them in different places: two with a tool held
        /// out, one each way with something in the hand.
        const STEPS: usize = 2 + towards::COUNT;
        const XY: [i8; 2 * STEPS] = [21, -11, 21, 11, 3, -6, 21, 5, 16, -14, 16, 14];
        const X2: [i8; STEPS] = [-3, 19, 2, 13, -6, 22];
        let k = self.add_ancilla(kind, limit)?;
        self.set_item_to_link(k, 0);
        self.set_aux_timer(k, 2);
        self.set_arr3(k, 1);
        self.set_y_velocity(k, 0);
        self.set_x_velocity(k, 0);
        let step = if self.game.hero().item_in_hand != 0 {
            usize::from(self.game.hero().facing >> 1) + 2
        } else if self.game.hero().item_pose != 0 {
            usize::from(u8::from(self.game.hero().facing != faces::LEFT))
        } else {
            usize::from(kind)
        };
        self.set_step(k, step as u8);
        let x2 = self.game.hero().x.wrapping_add(i16::from(X2[step]) as u16);
        let [low, high] = x2.to_le_bytes();
        self.set_state_a(k, low);
        self.set_state_b(k, high);
        self.set_xy(
            k,
            self.game
                .hero()
                .x
                .wrapping_add(i16::from(XY[step * 2 + 1]) as u16),
            self.game
                .hero()
                .y
                .wrapping_add(i16::from(XY[step * 2]) as u16),
        );
        Some(k)
    }

    pub fn add_bunny_poof(&mut self, kind: u8, limit: u8) -> Option<usize> {
        let k = self.add_ancilla(kind, limit)?;
        self.game.hero_mut().hidden = HIDDEN;
        self.set_step(k, 0);
        self.game.sounds_mut().effect_a =
            frame_support::calculate_sfx_pan(self.game, self.game.hero().x)
                | if self.game.hero().looks_like_bunny == 0 {
                    act::IS_CHANGED
                } else {
                    act::CHANGES_SHAPE
                };
        self.set_item_to_link(k, 0);
        self.set_aux_timer(k, SMOKE_TURNS);
        self.set_xy(
            k,
            self.game.hero().x,
            self.game.hero().y.wrapping_add(SMOKE_DOWN),
        );
        Some(k)
    }

    pub fn add_cape_poof(&mut self, kind: u8, limit: u8) -> Option<usize> {
        let k = self.add_ancilla(kind, limit)?;
        self.set_step(k, 1);
        self.game.hero_mut().is_transforming = 1;
        self.game.hero_mut().keeps_facing |= 1;
        self.game.hero_mut().direction = 0;
        self.game.hero_mut().last_direction = 0;
        self.set_item_to_link(k, 0);
        self.set_aux_timer(k, SMOKE_TURNS);
        self.set_xy(
            k,
            self.game.hero().x,
            self.game.hero().y.wrapping_add(SMOKE_DOWN),
        );
        Some(k)
    }

    pub fn add_bush_poof(&mut self, x: u16, y: u16) -> Option<usize> {
        if self.game.hero().item_in_hand & holds::POWDER == 0 {
            return None;
        }
        let k = self.add_ancilla(effect::BUSH_POOF, effect::ANY)?;
        self.set_item_to_link(k, 0);
        self.set_timer(k, SMOKE_TURNS);
        self.game.sounds_mut().effect_a =
            frame_support::calculate_sfx_pan(self.game, self.game.hero().x) | act::CHANGES_SHAPE;
        self.set_xy(k, x, y.wrapping_sub(2));
        Some(k)
    }

    pub fn add_magic_powder(&mut self, kind: u8, limit: u8) -> Option<usize> {
        const X: [i8; 4] = [-2, -2, -12, 12];
        const Y: [i8; 4] = [0, 20, 16, 16];
        const X1: [i8; 4] = [10, 10, -8, 28];
        const Y1: [i8; 4] = [1, 40, 22, 22];
        let k = self.add_ancilla(kind, limit)?;
        self.set_item_to_link(k, 0);
        self.set_height(k, 0);
        self.set_aux_timer(k, 1);
        self.game.drawing_mut().item_picture = POWDER_PICTURE;
        let direction = usize::from(self.game.hero().facing >> 1);
        self.set_direction(k, direction as u8);
        self.set_arr25(k, POWDER_FRAMES[direction * POWDER_PICTURES]);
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
        self.check_tile_collision(k);
        self.game.movables_mut().torch = self.tile_attribute(k);
        if self.game.hero().active_item == tool::LAMP {
            self.clear(k);
            return Some(k);
        }
        self.game.sounds_mut().effect_a =
            frame_support::calculate_sfx_pan(self.game, self.game.hero().x) | act::POWDER;
        self.set_xy(
            k,
            self.game
                .hero()
                .x
                .wrapping_add(i16::from(X1[direction]) as u16),
            self.game
                .hero()
                .y
                .wrapping_add(i16::from(Y1[direction]) as u16),
        );
        Some(k)
    }

    pub fn add_wall_tap_spark(&mut self, kind: u8, limit: u8) -> Option<usize> {
        const PICTURES: u8 = 5;
        const X: [i8; 4] = [11, 10, -12, 29];
        const Y: [i8; 4] = [-4, 32, 17, 17];
        let k = self.add_ancilla(kind, limit)?;
        self.set_item_to_link(k, PICTURES);
        self.set_aux_timer(k, 1);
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

    pub fn add_dash_tremor(&mut self, kind: u8, limit: u8) -> Option<usize> {
        const SHAKES: u8 = 16;
        /// It begins away from the nearer side of the screen.
        const FAR: i16 = 3;
        const DIRECTION: [u8; towards::COUNT] = [2, 2, 0, 0];
        const EDGE: [u8; 2] = [0x80, 0x78];
        if (0..ANCILLA_COUNT).any(|slot| self.kind(slot) == kind) {
            return None;
        }
        let k = self.add_ancilla(kind, limit)?;
        self.set_item_to_link(k, SHAKES);
        self.set_state_l(k, 0);
        let direction = DIRECTION[usize::from(self.game.hero().facing >> 1)];
        self.set_direction(k, direction);
        let screen_y = self.game.hero().y.wrapping_sub(self.game.camera().back_y) as u8;
        let screen_x = self.game.hero().x.wrapping_sub(self.game.camera().back_x) as u8;
        self.set_y(
            k,
            if (if direction != 0 { screen_y } else { screen_x })
                < EDGE[usize::from(direction >> 1)]
            {
                FAR.cast_unsigned()
            } else {
                (-FAR).cast_unsigned()
            },
        );
        Some(k)
    }

    /// Exact port of `AncillaAdd_Splash`; the return value is true only when
    /// allocation failed, matching the inverted C result.
    pub fn add_splash(&mut self, kind: u8, limit: u8) -> bool {
        const LEFT: u16 = 11;
        let Some(k) = self.add_ancilla(kind, limit) else {
            return true;
        };
        self.game.sounds_mut().effect_a =
            frame_support::link_calculate_sfx_pan(self.game) | act::SPLASHES;
        self.set_item_to_link(k, 0);
        self.set_aux_timer(k, 2);
        if self.game.scene().indoors != 0 && self.game.hero().in_deep_water == 0 {
            self.game.hero_mut().layer = 0;
        }
        self.set_xy(
            k,
            self.game.hero().x.wrapping_sub(LEFT),
            self.game.hero().y.wrapping_add(HALF_HERO),
        );
        false
    }

    /// Exact port of `AncillaAdd_WaterfallSplash`.
    pub fn add_waterfall_splash(&mut self) -> Option<usize> {
        if (0..effect::SLOTS).any(|k| self.kind(k) == effect::FALL_SPLASH) {
            return None;
        }
        let k = self.add_ancilla(effect::FALL_SPLASH, effect::ANY)?;
        self.set_timer(k, 2);
        self.set_item_to_link(k, 0);
        Some(k)
    }

    pub fn dash_tremor_twiddle_offset_from(&mut self, k: usize) -> u16 {
        self.dash_tremor_twiddle_offset(k)
    }

    pub fn wall_hit_draw(&mut self, k: usize) {
        const PICTURES: usize = 8;
        const X: [i8; PICTURES * QUARTERS] = [
            -4, 0, 0, 0, -4, 0, 0, 0, -8, 0, -8, 0, -8, 0, -8, 0, -8, 0, -8, 0, -4, 0, 0, 0, -4, 0,
            0, 0, -8, 0, 0, 0,
        ];
        const Y: [i8; PICTURES * QUARTERS] = [
            -4, 0, 0, 0, -4, 0, 0, 0, -8, -8, 0, 0, -8, -8, 0, 0, -8, -8, 0, 0, -4, 0, 0, 0, -4, 0,
            0, 0, -8, 0, 0, 0,
        ];
        const CHAR: [u8; PICTURES * QUARTERS] = [
            0x80, 0, 0, 0, 0x92, 0, 0, 0, 0x81, 0x81, 0x81, 0x81, 0x82, 0x82, 0x82, 0x82, 0x93,
            0x93, 0x93, 0x93, 0x92, 0, 0, 0, 0xb9, 0, 0, 0, 0x90, 0x90, 0, 0,
        ];
        const FLAGS: [u8; PICTURES * QUARTERS] = [
            0x32, 0, 0, 0, 0x32, 0, 0, 0, 0x32, 0x72, 0xb2, 0xf2, 0x32, 0x72, 0xb2, 0xf2, 0x32,
            0x72, 0xb2, 0xf2, 0x32, 0, 0, 0, 0x72, 0, 0, 0, 0x32, 0xf2, 0, 0,
        ];
        let (x, y) = self.prep_cel_coord(k);
        let mut frame = usize::from(self.item_to_link(k)) * QUARTERS;
        let mut index = self.current_cel_index();
        for _ in (0..QUARTERS).rev() {
            if CHAR[frame] != 0 {
                self.set_cel(
                    index,
                    x.wrapping_add(i16::from(X[frame]) as u16),
                    y.wrapping_add(i16::from(Y[frame]) as u16),
                    CHAR[frame],
                    (FLAGS[frame] & !shown::bits::LAYER) | self.layer_bits(),
                    0,
                );
                index += 1;
            }
            index = self.allocate_cel_from_custom_region(index);
            frame += 1;
        }
    }

    pub fn wall_hit(&mut self, k: usize) {
        /// The last pictures are for a sword only.
        const PICTURES: u8 = 5;
        let countdown = self.arr3(k).wrapping_sub(1);
        self.set_arr3(k, countdown);
        if (countdown as i8) < 0 {
            let frame = self.item_to_link(k).wrapping_add(1);
            if frame == PICTURES {
                self.clear(k);
                return;
            }
            self.set_item_to_link(k, frame);
            self.set_arr3(k, 1);
        }
        self.wall_hit_draw(k);
    }

    pub fn transmute_to_splash(&mut self, k: usize) {
        const LEFT: u16 = 8;
        const DOWN: u16 = 12;
        self.set_kind(k, effect::ITEM_SPLASH);
        self.set_item_to_link(k, 0);
        self.set_timer(k, SPLASH_TURNS);
        self.set_xy(
            k,
            self.get_x(k).wrapping_sub(LEFT),
            self.get_y(k).wrapping_add(DOWN),
        );
        self.sfx2_pan(k, act::ITEM_SPLASHES);
        self.item_splash(k);
    }

    pub fn object_splash_draw(&mut self, k: usize) {
        const PARTS: usize = 2;
        const FRONT: u8 = shown::bits::layer(2) | BLUE;
        const X: [i8; SPLASH_PICTURES * PARTS] = [0, 0, 0, 0, 11, -3, 15, -7, 15, -7];
        const Y: [i8; SPLASH_PICTURES * PARTS] = [0, 0, -6, 0, -13, -8, -17, -4, -17, -4];
        const CHAR: [u8; SPLASH_PICTURES * PARTS] =
            [0xc0, 0xff, 0xe7, 0xff, 0xaf, 0xbf, 0x80, 0x80, 0x83, 0x83];
        const FLAGS: [u8; SPLASH_PICTURES * PARTS] =
            [0, 0xff, 0, 0xff, 0x40, 0, 0x40, 0, 0xc0, 0x80];
        const EXT: [u8; SPLASH_PICTURES * PARTS] = [2, 0, 2, 0, 0, 0, 0, 0, 0, 0];
        let (x, y) = self.prep_cel_coord(k);
        let mut frame = usize::from(self.item_to_link(k)) * PARTS;
        let mut index = self.current_cel_index();
        for _ in 0..PARTS {
            if CHAR[frame] != NO_PICTURE {
                self.set_cel(
                    index,
                    x.wrapping_add(i16::from(X[frame]) as u16),
                    y.wrapping_add(i16::from(Y[frame]) as u16),
                    CHAR[frame],
                    FLAGS[frame] | FRONT,
                    EXT[frame],
                );
                index += 1;
            }
            frame += 1;
        }
    }

    pub fn item_splash(&mut self, k: usize) {
        self.allocate_cel_from_region_a_d_f(k, 2 * CEL);
        if self.game.scene().step == 0 && self.timer(k) == 0 {
            self.set_timer(k, SPLASH_TURNS);
            let frame = self.item_to_link(k).wrapping_add(1);
            self.set_item_to_link(k, frame);
            if usize::from(frame) == SPLASH_PICTURES {
                self.clear(k);
                return;
            }
        }
        self.object_splash_draw(k);
    }

    pub fn morph_poof_draw(&mut self, k: usize) {
        const X: [i8; SMOKE_PICTURES * QUARTERS] = [0, 0, 0, 0, 0, 8, 0, 8, -4, 12, -4, 12];
        const Y: [i8; SMOKE_PICTURES * QUARTERS] = [0, 0, 0, 0, 0, 0, 8, 8, -4, -4, 12, 12];
        const FLAGS: [u8; SMOKE_PICTURES * QUARTERS] = [
            0, 0xff, 0xff, 0xff, 0x40, 0, 0xc0, 0x80, 0, 0x40, 0x80, 0xc0,
        ];
        const CHAR: [u8; SMOKE_PICTURES] = [0x86, 0xa9, 0x9b];
        const EXT: [u8; SMOKE_PICTURES] = [2, 0, 0];
        if self.game.drawing().sorts != 0
            && self.floor(k) != 0
            && (self.game.hero().boomerang_is_out == 0 || self.game.scene().frame & 1 != 0)
        {
            cel::CelPointers::for_cursor(cel::CelCursor::from_index(IN_FRONT_AT))
                .publish_entry_first(self.game);
        }
        let (x, y) = self.prep_cel_coord(k);
        let frame = usize::from(self.item_to_link(k));
        let ext = EXT[frame];
        let mut index = self.current_cel_index();
        for i in 0..QUARTERS {
            let j = frame * QUARTERS + i;
            self.set_cel(
                index,
                x.wrapping_add(i16::from(X[j]) as u16),
                y.wrapping_add(i16::from(Y[j]) as u16),
                CHAR[frame],
                FLAGS[j] | BLUE | self.layer_bits(),
                ext,
            );
            index += 1;
            if ext == LARGE {
                break;
            }
        }
    }

    pub fn link_poof(&mut self, k: usize) {
        let timer = self.aux_timer(k).wrapping_sub(1);
        self.set_aux_timer(k, timer);
        if (timer as i8) < 0 {
            self.set_aux_timer(k, SMOKE_TURNS);
            let frame = self.item_to_link(k).wrapping_add(1);
            self.set_item_to_link(k, frame);
            if usize::from(frame) == SMOKE_PICTURES {
                self.clear(k);
                self.game.hero_mut().is_transforming = 0;
                self.game.hero_mut().keeps_facing = 0;
                if self.step(k) == 0 {
                    self.game.hero_mut().pose_step = 0;
                    self.game.hero_mut().hidden = 0;
                    let bunny = u8::from(self.game.area().number & OTHER_WORLD != 0);
                    self.game.hero_mut().is_bunny = bunny;
                    self.game.hero_mut().looks_like_bunny = bunny;
                    if bunny != 0 {
                        self.runtime.load_gear_palettes_bunny(self.game);
                    } else {
                        self.runtime.load_actual_gear_palettes(self.game);
                    }
                }
                return;
            }
        }
        self.morph_poof_draw(k);
    }

    pub fn bush_poof(&mut self, k: usize) {
        const PICTURES: usize = 4;
        const X: [i8; PICTURES * QUARTERS] = [0, 8, 0, 8, 0, 8, 0, 8, 0, 8, 0, 8, -2, 10, -2, 10];
        const Y: [i8; PICTURES * QUARTERS] = [0, 0, 8, 8, 0, 0, 8, 8, 0, 0, 8, 8, -2, -2, 10, 10];
        const CHAR: [u8; PICTURES * QUARTERS] = [
            0x86, 0x87, 0x96, 0x97, 0xa9, 0xa9, 0xa9, 0xa9, 0x8a, 0x8b, 0x9a, 0x9b, 0x9b, 0x9b,
            0x9b, 0x9b,
        ];
        const FLAGS: [u8; PICTURES * QUARTERS] = [
            0, 0, 0, 0, 0, 0x40, 0x80, 0xc0, 0, 0, 0, 0, 0xc0, 0x80, 0x40, 0,
        ];
        if self.timer(k) == 0 {
            self.set_timer(k, SMOKE_TURNS);
            let frame = self.item_to_link(k).wrapping_add(1);
            self.set_item_to_link(k, frame);
            if usize::from(frame) == PICTURES {
                self.clear(k);
                return;
            }
        }
        self.runtime
            .allocate_cel_region(self.game, b'C', QUARTERS as u8 * CEL);
        let (x, y) = self.prep_cel_coord(k);
        let mut index = self.current_cel_index();
        let mut j = usize::from(self.item_to_link(k)) * QUARTERS;
        for _ in 0..QUARTERS {
            self.set_cel(
                index,
                x.wrapping_add(i16::from(X[j]) as u16),
                y.wrapping_add(i16::from(Y[j]) as u16),
                CHAR[j],
                FLAGS[j] | BLUE | self.layer_bits(),
                0,
            );
            index += 1;
            j += 1;
        }
    }

    pub fn jump_splash(&mut self, k: usize) {
        /// A drop in the middle of it.
        const DROP: u8 = 0xc0;
        const RIGHT: u16 = 12;
        const FRONT: u8 = shown::bits::layer(2) | BLUE;
        const CHAR: [u8; 2] = [0xac, 0xae];
        if self.game.scene().step == 0 {
            let delay = self.aux_timer(k).wrapping_sub(1);
            self.set_aux_timer(k, delay);
            if (delay as i8) < 0 {
                self.set_aux_timer(k, 0);
                self.set_item_to_link(k, 1);
            }
            if self.item_to_link(k) != 0 {
                let velocity = self.y_velocity(k).wrapping_sub(PARTS_BY);
                self.set_y_velocity(k, velocity);
                self.set_x_velocity(k, velocity);
                if velocity < TOO_FAST {
                    self.clear(k);
                    if (self.game.hero().looks_like_bunny != 0
                        || self.game.hero().action == doing::SWIMS)
                        && self.game.hero().in_deep_water != 0
                    {
                        self.runtime.check_ability_to_swim(self.game);
                    }
                    return;
                }
                self.move_x(k);
                self.move_y(k);
            }
        }
        let (mut x, y) = self.prep_cel_coord(k);
        let reflected_x = self
            .game
            .hero()
            .x
            .wrapping_mul(2)
            .wrapping_sub(self.get_x(k))
            .wrapping_sub(self.game.camera().back_x);
        let third_x = self
            .get_x(k)
            .wrapping_add(RIGHT)
            .wrapping_sub(self.game.camera().back_x);
        let frame = usize::from(self.item_to_link(k));
        let mut flags = 0;
        let mut index = self.current_cel_index();
        for _ in 0..2 {
            self.set_cel(index, x, y, CHAR[frame], FRONT | flags, LARGE);
            index = self.allocate_cel_from_custom_region(index + 1);
            x = reflected_x;
            flags = shown::bits::MIRRORED;
        }
        self.set_cel(
            index,
            third_x,
            y,
            DROP,
            FRONT,
            if frame == 1 { 1 } else { LARGE },
        );
    }

    /// Compatibility entry point for `HitStars_UpdateCelBufferPosition`.
    pub fn hit_stars_update_cel_buffer_position(&mut self, index: usize) -> usize {
        cel::EffectCelLayout::from_sort_setting(self.game.drawing().sorts)
            .wrap_hit_stars_cursor(self.game, cel::CelCursor::from_index(index))
            .index()
    }

    pub fn hit_stars(&mut self, k: usize) {
        const CHAR: [u8; 2] = [0x90, 0x91];
        let divider = self.arr3(k).wrapping_sub(1);
        self.set_arr3(k, divider);
        if (divider as i8) >= 0 {
            return;
        }
        self.set_arr3(k, 0);
        if self.game.scene().step == 0 {
            let delay = self.aux_timer(k).wrapping_sub(1);
            self.set_aux_timer(k, delay);
            if (delay as i8) < 0 {
                self.set_aux_timer(k, 0);
                self.set_item_to_link(k, 1);
            }
            if self.item_to_link(k) != 0 {
                let velocity = self.y_velocity(k).wrapping_sub(PARTS_BY);
                self.set_y_velocity(k, velocity);
                self.set_x_velocity(k, velocity);
                if velocity < TOO_FAST {
                    self.clear(k);
                    return;
                }
                self.move_y(k);
                self.move_x(k);
            }
        }
        let (mut x, y) = self.prep_cel_coord(k);
        let anchor = u16::from_le_bytes([self.state_a(k), self.state_b(k)]);
        let reflected_x = anchor
            .wrapping_mul(2)
            .wrapping_sub(self.get_x(k))
            .wrapping_sub(TILE)
            .wrapping_sub(self.game.camera().back_x);
        if self.step(k) == 2 {
            self.runtime.allocate_cel_region(
                self.game,
                if self.game.drawing().sorts == 0 {
                    b'B'
                } else {
                    b'E'
                },
                2 * CEL,
            );
        }
        let mut index = self.current_cel_index();
        let mut flags = 0;
        for _ in (0..2).rev() {
            self.set_cel(
                index,
                x,
                y,
                CHAR[usize::from(self.item_to_link(k))],
                self.layer_bits() | BLUE | flags,
                0,
            );
            flags = shown::bits::MIRRORED;
            x = u16::from_le_bytes([reflected_x.to_le_bytes()[0], x.to_le_bytes()[1]]);
            index = self.hit_stars_update_cel_buffer_position(index + 1);
        }
    }

    pub fn shovel_dirt(&mut self, k: usize) {
        const TURNS: u8 = 8;
        const PICTURES: usize = 2;
        const XY: [i8; 2 * PICTURES * 2] = [18, -13, -9, 4, 18, 13, -9, -11];
        const CHAR: [u8; PICTURES] = [0x40, 0x50];
        let (mut x, mut y) = self.prep_cel_coord(k);
        if self.timer(k) == 0 {
            self.set_timer(k, TURNS);
            let frame = self.item_to_link(k).wrapping_add(1);
            self.set_item_to_link(k, frame);
            if frame == 2 {
                self.clear(k);
                return;
            }
        }
        let frame = usize::from(self.item_to_link(k));
        let direction = frame
            + if self.game.hero().facing == faces::LEFT {
                0
            } else {
                2
            };
        x = x.wrapping_add(i16::from(XY[direction * 2 + 1]) as u16);
        y = y.wrapping_add(i16::from(XY[direction * 2]) as u16);
        let mut index = self.current_cel_index();
        for i in 0..2 {
            self.set_cel(
                index,
                x.wrapping_add(i * TILE),
                y,
                CHAR[frame].wrapping_add(i as u8),
                BLUE | self.layer_bits(),
                0,
            );
            index = self.allocate_cel_from_custom_region(index + 1);
        }
    }

    pub(super) fn magic_powder_draw(&mut self, k: usize) {
        /// Pictures of it: some for the beginning each way, the others for all.
        const PICTURES: usize = 19;
        const X: [i8; PICTURES * QUARTERS] = [
            -5, -12, 2, -9, -7, -10, -6, -2, -6, -12, 1, -6, -6, -12, 1, -6, -6, -12, 1, -6, -6,
            -12, 1, -6, -6, -12, 1, -6, -17, -23, -14, -19, -11, -18, -9, -13, -4, -13, -1, -8, -3,
            -9, 0, -5, -3, -10, -1, -5, -4, -13, -1, -8, -3, -9, 0, -5, -3, -10, -1, -5, -3, -13,
            -1, -8, 9, 15, 6, 11, 3, 10, 1, 5, -4, 5, -7, 0,
        ];
        const Y: [i8; PICTURES * QUARTERS] = [
            -20, -15, -13, -7, -18, -13, -13, -13, -20, -13, -13, -8, -20, -13, -13, -8, -19, -12,
            -12, -7, -18, -11, -11, -6, -17, -10, -10, -5, -16, -14, -12, -9, -17, -14, -12, -8,
            -18, -14, -13, -6, -33, -31, -29, -26, -28, -25, -23, -19, -22, -18, -17, -10, -2, 0,
            2, 5, -9, -6, -4, 0, -16, -12, -11, -4, -16, -14, -12, -9, -17, -14, -12, -8, -18, -14,
            -13, -6,
        ];
        const CHAR: [u8; PICTURES] = [9, 10, 10, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9];
        const FLAGS: [u8; PICTURES * QUARTERS] = [
            0x68, 0x24, 0xa2, 0x28, 0x68, 0xe2, 0x28, 0xa4, 0x68, 0xe2, 0xa4, 0x28, 0x22, 0xa4,
            0xe8, 0x62, 0x24, 0xa8, 0xe2, 0x64, 0x28, 0xa2, 0xe4, 0x68, 0x22, 0xa4, 0xe8, 0x62,
            0xe2, 0xa4, 0xe8, 0x64, 0xe8, 0xa8, 0xe4, 0x62, 0xe4, 0xa8, 0xe2, 0x68, 0xe2, 0xa4,
            0xe8, 0x64, 0xe8, 0xa8, 0xe4, 0x62, 0xe4, 0xa8, 0xe2, 0x68, 0xe2, 0xa4, 0xe8, 0x64,
            0xe8, 0xa8, 0xe4, 0x62, 0xe4, 0xa8, 0xe2, 0x68, 0xe2, 0xa4, 0xe8, 0x64, 0xe8, 0xa8,
            0xe4, 0x62, 0xe4, 0xa8, 0xe2, 0x68,
        ];
        let (x, y) = self.prep_cel_coord(k);
        let frame = usize::from(self.arr25(k));
        let index = self.current_cel_index();
        for i in 0..QUARTERS {
            let table = frame * QUARTERS + i;
            self.set_cel(
                index + i,
                x.wrapping_add(i16::from(X[table]) as u16),
                y.wrapping_add(i16::from(Y[table]) as u16),
                CHAR[frame],
                (FLAGS[table] & !shown::bits::LAYER) | self.layer_bits(),
                0,
            );
        }
    }

    pub(super) fn powder_apply_damage_to_sprites(&mut self, k: usize) {
        /// Powder as a kind of damage, and the bit of those who do not care.
        const POWDER: u8 = 10;
        const SAFE: u8 = 0x20;
        for number in 0..self.game.group_count() {
            let group = self.game.enter_group(number);
            for sprite in (0..SPRITE_CAPACITY).rev() {
                if !(self.game.scene().frame ^ sprite as u8).is_multiple_of(TAKE_TURNS)
                    || self.game.sprite(sprite).state() != IS_THERE
                    || self.game.sprite(sprite).bump_damage() & SAFE != 0
                {
                    continue;
                }
                let hitbox = self.setup_basic_hitbox(k);
                if !self
                    .runtime
                    .sprite_hitbox_overlaps(self.game, sprite, hitbox)
                {
                    continue;
                }
                let kind = self.game.sprite(sprite).kind();
                match self.game.quest().powder_effect(self.game.memory(), kind) {
                    PowderEffect::Damage => {
                        self.runtime
                            .check_damage_to_sprite_preset(self.game, sprite, POWDER);
                        continue;
                    }
                    PowderEffect::TransformsOnce
                        if self.game.sprite(sprite).head_direction() != 0 =>
                    {
                        continue;
                    }
                    _ => {}
                }
                self.game.set_sprite_head_direction(sprite, 1);
                self.runtime.sprite_spawn_poof_garnish(self.game, sprite);
            }
            self.game.leave_group(group);
        }
    }

    pub fn powder_dust(&mut self, k: usize) {
        const LAST: u8 = POWDER_PICTURES as u8 - 1;
        if self.game.scene().step == 0 {
            self.powder_apply_damage_to_sprites(k);
            let delay = self.aux_timer(k).wrapping_sub(1);
            self.set_aux_timer(k, delay);
            if (delay as i8) < 0 {
                self.set_aux_timer(k, 1);
                let direction = usize::from(self.direction(k));
                if self.item_to_link(k) == LAST {
                    self.clear(k);
                    self.game.movables_mut().torch = 0;
                    return;
                }
                let frame = self.item_to_link(k).wrapping_add(1);
                self.set_item_to_link(k, frame);
                self.set_arr25(
                    k,
                    POWDER_FRAMES[usize::from(frame) + direction * POWDER_PICTURES],
                );
            }
        }
        self.runtime.allocate_cel_region(
            self.game,
            if self.game.drawing().sorts == 0 {
                b'B'
            } else {
                b'E'
            },
            self.sprite_count(k),
        );
        self.magic_powder_draw(k);
    }

    pub(super) fn dash_tremor_twiddle_offset(&mut self, k: usize) -> u16 {
        /// The edges of the area, in the order of ways.
        const LEFT: usize = towards::LEFT as usize;
        const RIGHT: usize = towards::RIGHT as usize;
        let direction = self.direction(k);
        let value = self.get_y(k).wrapping_neg();
        self.set_y(k, value);
        if self.game.scene().indoors != 0 {
            return value;
        }
        let (start, end, scroll) = if direction == 2 {
            (
                self.game.camera().bounds_y[0].wrapping_add(1),
                self.game.camera().bounds_y[1].wrapping_sub(1),
                self.game.camera().back_y,
            )
        } else {
            (
                self.game.camera().bounds_y[LEFT].wrapping_add(1),
                self.game.camera().bounds_y[RIGHT].wrapping_sub(1),
                self.game.camera().back_x,
            )
        };
        let absolute = value.wrapping_add(scroll);
        if absolute <= start || absolute >= end {
            0
        } else {
            value
        }
    }

    pub fn screen_shake(&mut self, k: usize) {
        if self.game.scene().step == 0 {
            let timer = self.item_to_link(k).wrapping_sub(1);
            self.set_item_to_link(k, timer);
            if (timer as i8) < 0 {
                self.game.camera_mut().shake_x = 0;
                self.game.camera_mut().shake_y = 0;
                self.clear(k);
                return;
            }
            let offset = self.dash_tremor_twiddle_offset(k);
            if self.direction(k) == 0 {
                self.game.camera_mut().shake_x = offset;
                self.game.hero_mut().step_x = (self
                    .game
                    .hero()
                    .step_x
                    .cast_unsigned()
                    .wrapping_add(offset as u8))
                .cast_signed();
            } else {
                self.game.camera_mut().shake_y = offset;
                self.game.hero_mut().step_y = (self
                    .game
                    .hero()
                    .step_y
                    .cast_unsigned()
                    .wrapping_add(offset as u8))
                .cast_signed();
            }
        }
        self.game.cast_mut().are_alert = HEARD;
    }

    pub(super) fn dash_dust_motive(&mut self, k: usize) {
        const PICTURES: usize = 3;
        const CHAR: [u8; PICTURES] = [0xa9, 0xcf, 0xdf];
        if self.timer(k) == 0 {
            self.set_timer(k, DUST_TURNS);
            let frame = self.item_to_link(k).wrapping_add(1);
            self.set_item_to_link(k, frame);
            if usize::from(frame) == PICTURES {
                self.clear(k);
                return;
            }
        }
        if self.game.hero().facing == 2 {
            self.runtime.allocate_cel_region(self.game, b'B', CEL);
        }
        let (x, y) = self.prep_cel_coord(k);
        self.set_cel(
            self.current_cel_index(),
            x,
            y,
            CHAR[usize::from(self.item_to_link(k))],
            BLUE | self.layer_bits(),
            0,
        );
    }

    pub fn dash_dust(&mut self, k: usize) {
        /// Each picture has three parts. There are others for water.
        const PICTURES: usize = 5;
        const PARTS: usize = 3;
        const X_ADJUST: [i8; 4] = [0, 0, 4, -4];
        const X: [i16; 2 * PICTURES * PARTS] = [
            10, 5, -1, 0, 10, 5, 0, 5, -1, 0, -1, -1, 9, -1, -1, 10, 5, -1, 0, 10, 5, 0, 5, -1, 0,
            -1, -1, 9, -1, -1,
        ];
        const Y: [i16; 2 * PICTURES * PARTS] = [
            -2, 0, -1, -3, -2, 0, -3, 0, -1, -3, -1, -1, -2, -1, -1, -2, 0, -1, -3, -2, 0, -3, 0,
            -1, -3, -1, -1, -2, -1, -1,
        ];
        const CHAR: [u8; 2 * PICTURES * PARTS] = [
            0xcf, 0xa9, 0xff, 0xa9, 0xdf, 0xcf, 0xcf, 0xdf, 0xff, 0xdf, 0xff, 0xff, 0xa9, 0xff,
            0xff, 0xcf, 0xcf, 0xff, 0xcf, 0xdf, 0xcf, 0xcf, 0xdf, 0xff, 0xdf, 0xff, 0xff, 0xcf,
            0xff, 0xff,
        ];
        if self.step(k) != 0 {
            self.dash_dust_motive(k);
            return;
        }
        if self.timer(k) == 0 {
            self.set_timer(k, DUST_TURNS);
            let frame = self.item_to_link(k).wrapping_add(1);
            self.set_item_to_link(k, frame);
            if usize::from(frame) == PICTURES {
                return;
            }
            if usize::from(frame) == PICTURES + 1 {
                self.clear(k);
                return;
            }
        }
        if usize::from(self.item_to_link(k)) == PICTURES {
            return;
        }
        let (x, y) = self.prep_cel_coord(k);
        let adjustment = i16::from(X_ADJUST[usize::from(self.game.hero().facing >> 1)]);
        let mut frame = PARTS
            * (usize::from(self.item_to_link(k))
                + if self.game.hero().wades_in == 1 {
                    PICTURES
                } else {
                    0
                });
        let mut index = self.current_cel_index();
        for _ in (0..PARTS).rev() {
            if CHAR[frame] != NO_PICTURE {
                self.set_cel(
                    index,
                    x.wrapping_add(adjustment.wrapping_add(X[frame]) as u16),
                    y.wrapping_add(Y[frame] as u16),
                    CHAR[frame],
                    BLUE | self.layer_bits(),
                    0,
                );
                index += 1;
            }
            frame += 1;
        }
    }
}
