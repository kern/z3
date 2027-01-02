//! The hookshot.

use super::*;

/// The bit of the way that says that it flies across.
const ACROSS: u8 = towards::LEFT;
/// Two of the points in front of it are looked at.
const AHEAD: u16 = points::PAIR;

impl<R: AncillaRuntime> Ancilla<'_, '_, R> {
    #[must_use]
    pub fn hookshot_should_i_even_bother_with_tiles(&mut self, k: usize) -> bool {
        self.hookshot_should_bother_with_tiles(k)
    }

    pub fn add_hookshot_wall_clink_from(&mut self, source: usize) {
        self.add_hookshot_wall_clink(source);
    }

    pub(super) fn hookshot_should_bother_with_tiles(&mut self, k: usize) -> bool {
        /// It may not come closer to the edge than this.
        const TOP: u16 = 4;
        const LEFT: u16 = 6;
        const BOTTOM_INDOORS: u16 = 0x1e8;
        const RIGHT_INDOORS: u16 = 0x1f0;
        /// Both are in the same room, as a bit of a place.
        const ROOM: u16 = ROOM_DOTS;
        let x = self.get_x(k);
        let y = self.get_y(k);
        if self.game.scene().indoors == 0 {
            let area = self.game.area().under_hero.to_le_bytes()[0] >> 1;
            let (base_x, base_y) = self.runtime.overworld_offset_base(self.game, area);
            if self.direction(k) & ACROSS == 0 {
                let offset = y.wrapping_sub(base_y);
                return offset < TOP || offset >= self.game.area().size;
            }
            let offset = x.wrapping_sub(base_x);
            return offset < LEFT || offset >= self.game.area().size;
        }
        if self.direction(k) & ACROSS == 0 {
            let offset = y % ROOM_DOTS;
            !(TOP..BOTTOM_INDOORS).contains(&offset) || y & ROOM != self.game.hero().y & ROOM
        } else {
            let offset = x % ROOM_DOTS;
            !(TOP..RIGHT_INDOORS).contains(&offset) || x & ROOM != self.game.hero().x & ROOM
        }
    }

    pub(super) fn hookshot_check_proximity_to_link(&self, x: u16, y: u16) -> bool {
        const NEAR: u16 = 12;
        self.game
            .hero()
            .y
            .wrapping_sub(self.game.camera().back_y)
            .wrapping_add(HALF_HERO)
            .wrapping_sub(y)
            .cast_signed()
            .unsigned_abs()
            < NEAR
            && self
                .game
                .hero()
                .x
                .wrapping_sub(self.game.camera().back_x)
                .wrapping_add(TILE / 2)
                .wrapping_sub(x)
                .cast_signed()
                .unsigned_abs()
                < NEAR
    }

    pub(super) fn add_hookshot_wall_clink(&mut self, source: usize) {
        /// The ways, and the corners between them.
        const PLACES: usize = 8;
        const X: [i8; PLACES] = [8, 8, 0, 10, 12, 8, 4, 0];
        const Y: [i8; PLACES] = [0, 8, 8, 8, 4, 8, 12, 8];
        let Some(k) = self.add_ancilla(effect::WALL_HIT, 1) else {
            return;
        };
        self.set_item_to_link(k, 0);
        self.set_arr3(k, 1);
        let direction = usize::from(self.direction(source));
        self.set_xy(
            k,
            self.get_x(source)
                .wrapping_add(i16::from(X[direction]) as u16),
            self.get_y(source)
                .wrapping_add(i16::from(Y[direction]) as u16),
        );
    }

    pub(super) fn hookshot_draw(&mut self, k: usize) {
        /// The hook has three cels, and the chain up to seven links.
        const PARTS: usize = 3;
        const LINKS: usize = 7;
        const LINK: u8 = 0x19;
        const COLORS: u8 = shown::bits::colors(1);
        /// Turns before the links are mirrored.
        const TURNS: u8 = 2;
        const MOVE_X: [i8; 4] = [0, 0, 8, -8];
        const MOVE_Y: [i8; 4] = [8, -9, 0, 0];
        const FLAGS: [u8; towards::COUNT * PARTS] =
            [0, 0, 0xff, 0x80, 0x80, 0xff, 0x40, 0xff, 0x40, 0, 0xff, 0];
        const CHAR: [u8; towards::COUNT * PARTS] =
            [9, 0x0a, 0xff, 9, 0x0a, 0xff, 9, 0xff, 0x0a, 9, 0xff, 0x0a];
        let (x0, y0) = self.prep_cel_coord(k);
        if self.state_l(k) != 0 {
            self.game.drawing_mut().priority = shown::LAYER;
        }
        let mut index = self.current_cel_index();
        let direction = usize::from(self.direction(k));
        let mut frame = direction * PARTS;
        let mut x = x0;
        let mut y = y0;
        for i in (0..PARTS).rev() {
            if CHAR[frame] != NO_PICTURE {
                self.set_cel(
                    index,
                    x,
                    y,
                    CHAR[frame],
                    FLAGS[frame] | COLORS | self.layer_bits(),
                    0,
                );
                index += 1;
            }
            if i == 1 {
                x = x.wrapping_sub(TILE);
                y = y.wrapping_add(TILE);
            } else {
                x = x.wrapping_add(TILE);
            }
            frame += 1;
        }
        let mut remainder = 0_i16;
        let mut count = usize::from(self.item_to_link(k) >> 1);
        if count >= LINKS {
            remainder = (count - LINKS) as i16;
            count = LINKS - 1;
        }
        if count == 0 {
            return;
        }
        if self.direction(k) & 1 != 0 {
            remainder = -remainder;
        }
        x = x0;
        y = y0;
        if MOVE_Y[direction] == 0 {
            y = y.wrapping_add(TILE / 2);
        }
        if MOVE_X[direction] == 0 {
            x = x.wrapping_add(TILE / 2);
        }
        loop {
            if MOVE_Y[direction] != 0 {
                y = y.wrapping_add((i16::from(MOVE_Y[direction]) + remainder) as u16);
            }
            if MOVE_X[direction] != 0 {
                x = x.wrapping_add((i16::from(MOVE_X[direction]) + remainder) as u16);
            }
            if !self.hookshot_check_proximity_to_link(x, y) {
                self.set_cel(
                    index,
                    x,
                    y,
                    LINK,
                    if self.game.scene().frame & TURNS != 0 {
                        shown::bits::UPSIDE_DOWN
                    } else {
                        0
                    } | COLORS
                        | self.layer_bits(),
                    0,
                );
                index += 1;
            }
            if count == 0 {
                break;
            }
            count -= 1;
        }
    }

    /// It hit something, or the chain is as long as it gets.
    fn hookshot_returns(&mut self, k: usize) {
        self.set_step(k, 1);
        self.set_x_velocity(k, self.x_velocity(k).wrapping_neg());
        self.set_y_velocity(k, self.y_velocity(k).wrapping_neg());
    }

    pub fn hookshot(&mut self, k: usize) {
        const NOISE_EVERY: u8 = 7;
        /// How long the chain gets, and how long it must be to pull the hero.
        const LONGEST: u8 = 32;
        const PULLS_FROM: u8 = 4;
        if self.game.scene().step != 0 {
            self.hookshot_draw(k);
            return;
        }
        if self.timer(k) == 0 {
            self.set_timer(k, NOISE_EVERY);
            self.sfx2_pan(k, act::CHAIN_RUNS);
        }
        if self.game.hero().is_on_hookshot != 0 {
            self.hookshot_draw(k);
            return;
        }
        self.move_y(k);
        self.move_x(k);
        if self.step(k) != 0 {
            let length = self.item_to_link(k).wrapping_sub(1);
            self.set_item_to_link(k, length);
            if (length as i8) < 0 {
                self.clear(k);
                return;
            }
            self.hookshot_draw(k);
            return;
        }
        let length = self.item_to_link(k).wrapping_add(1);
        self.set_item_to_link(k, length);
        if length == LONGEST {
            self.hookshot_returns(k);
        }
        if self.hookshot_should_bother_with_tiles(k) {
            self.hookshot_draw(k);
            return;
        }
        if self.state_l(k) == 0
            && self.step(k) == 0
            && self.check_sprite_collision(k).is_some()
            && self.step(k) == 0
        {
            self.hookshot_returns(k);
        }
        self.runtime.hookshot_check_tile_collision(self.game, k);
        let ledge = if self.game.scene().indoors != 0 {
            if self.direction(k) & ACROSS == 0 {
                points::either(self.game.ground().ledge_across) & AHEAD
            } else {
                u16::from(self.game.ground().ledge_up) & AHEAD
            }
        } else {
            0
        };
        let detected = if self.game.scene().indoors != 0 {
            ledge != 0
        } else {
            ((u16::from(self.game.ground().ledge_up) & AHEAD
                | u16::from(self.game.ground().ledge_across)
                | u16::from(self.game.ground().ledge_corner))
                & (AHEAD | points::as_second(AHEAD)))
                != 0
        };
        if detected {
            let delay = self.state_g(k).wrapping_sub(1);
            self.set_state_g(k, delay);
            if (delay as i8) < 0 {
                if self.state_k(k) != 0
                    && (ledge & AHEAD != 0
                        || self.state_k(k) != self.game.ground().number.to_le_bytes()[0])
                {
                    self.set_state_g(k, 2);
                    let l = self.state_l(k).wrapping_sub(1);
                    self.set_state_l(k, l);
                    if (l as i8) < 0 {
                        self.set_state_l(k, 0);
                    }
                } else {
                    self.set_state_l(k, self.state_l(k).wrapping_add(1));
                    self.set_state_k(k, self.game.ground().number.to_le_bytes()[0]);
                    self.set_state_g(k, 1);
                }
            }
        }
        if self.state_l(k) != 0 {
            self.hookshot_draw(k);
            return;
        }
        if (self.state_g(k) as i8) >= 0 {
            self.set_state_g(k, self.state_g(k).wrapping_sub(1));
            self.hookshot_draw(k);
            return;
        }
        let obstacle = (points::either(self.game.work().walls)
            | u16::from(self.game.ground().stairs)
            | self.game.work().slopes)
            & AHEAD
            != 0;
        if obstacle && self.step(k) == 0 {
            self.hookshot_returns(k);
            if self.game.ground().misc & AHEAD == 0 {
                self.add_hookshot_wall_clink(k);
                self.sfx2_pan(
                    k,
                    if self.game.ground().misc & points::as_second(AHEAD) != 0 {
                        act::TAPS_HOLLOW
                    } else {
                        act::TAPS
                    },
                );
            }
        }
        if self.game.ground().misc & AHEAD != 0 {
            if self.item_to_link(k) < PULLS_FROM {
                self.clear(k);
                return;
            }
            self.game.hero_mut().is_on_hookshot = 1;
            self.game.hero_mut().hookshot_effect = k as u8;
        }
        self.hookshot_draw(k);
    }
}
