//! Trees that burst when they are shaken, and trees with a face.

use crate::natives::Mind;
use z3_engine::characters::sprite::SpriteHooks;

/// Turns that each picture of the leaves is there.
const LEAVES_STAY: u8 = 8;

impl<H: SpriteHooks> Mind<'_, '_, H> {
    /// The crown of a tree: a shake throws it off, and it bursts into `leaves`,
    /// which are of its own kind.
    pub fn bursting_tree(
        &mut self,
        k: usize,
        leaves: u8,
        stops_dash: &mut impl FnMut(&mut Self),
        falls: &mut impl FnMut(&mut Self),
    ) {
        const STANDS: u8 = 0;
        const FALLS: u8 = 1;
        const BURSTS: u8 = 2;
        /// How far from it a shake still throws it off, across and down.
        const NEAR: (u16, u16) = (24, 32);
        const TILE: u16 = 16;
        const JUMPS: u8 = 20;
        /// It comes back up with a fourth of its speed.
        const WEAKER: u8 = 4;
        const DRIFTS: i8 = -4;
        /// So many pictures come after the first.
        const LAST: u8 = 6;
        if self.return_if_inactive(k) {
            return;
        }
        if self.check_damage_same_layer(k) {
            self.nullify_hookshot_drag();
            self.game.hero_mut().gait = 0;
            stops_dash(self);
        }
        self.move_xy(k);
        let falling = self.game.sprite(k).velocity_z().wrapping_sub(1);
        self.game.set_sprite_velocity_z(k, falling);
        self.move_z(k);
        if (self.game.sprite(k).z() as i8) < 0 {
            self.game.set_sprite_z(k, 0);
            self.game
                .set_sprite_velocity_z(k, falling.wrapping_neg() / WEAKER);
        }
        match self.game.sprite(k).ai_state() {
            STANDS => {
                self.game.set_sprite_subtype2(k, 0);
                let (x, y) = (self.sprite_x(k), self.sprite_y(k));
                let hero = self.game.hero();
                let camera = self.game.camera();
                if x.wrapping_sub(hero.x).wrapping_add(NEAR.0) <= NEAR.0 * 2 + TILE
                    && y.wrapping_sub(hero.y).wrapping_add(NEAR.1) <= NEAR.1 * 2 + TILE
                    && (camera.shake_x | camera.shake_y) as u8 != 0
                {
                    self.game.set_sprite_velocity_z(k, JUMPS);
                    self.game.set_sprite_ai_state(k, FALLS);
                }
            }
            FALLS if self.game.sprite(k).z() == 0 => {
                const APART: [(i8, i8); 3] = [(5, 5), (5, -4), (-4, 4)];
                self.game.set_sprite_ai_state(k, BURSTS);
                falls(self);
                self.game.set_sprite_velocity_x(k, DRIFTS.cast_unsigned());
                self.game.set_sprite_velocity_y(k, DRIFTS.cast_unsigned());
                for (across, down) in APART {
                    if let Some(j) = self.scatters_leaves(k, leaves) {
                        self.game.set_sprite_velocity_x(j, across.cast_unsigned());
                        self.game.set_sprite_velocity_y(j, down.cast_unsigned());
                    }
                }
            }
            BURSTS if self.game.sprite(k).main_delay() == 0 => {
                self.game.set_sprite_main_delay(k, LEAVES_STAY);
                let step = self.game.sprite(k).subtype2();
                if step == LAST {
                    self.game.set_sprite_state(k, 0);
                }
                self.game.set_sprite_subtype2(k, step.wrapping_add(1));
            }
            _ => {}
        }
    }

    fn scatters_leaves(&mut self, k: usize, leaves: u8) -> Option<usize> {
        let (j, info) = self.spawn_from(k, leaves)?;
        self.game.set_sprite_graphics(j, 2);
        self.game
            .set_sprite_velocity_z(j, self.game.sprite(k).velocity_z());
        self.game.set_sprite_subtype2(j, 1);
        self.game.set_sprite_ai_state(j, 2);
        self.game.set_sprite_main_delay(j, LEAVES_STAY);
        self.body().sprite_set_spawned_coordinates(j, info);
        Some(j)
    }

    /// An eye of a tree, which follows the hero. Fields A to C and E hold where
    /// it is at home, and its head direction says which eye it is.
    pub fn tree_eye(&mut self, k: usize) {
        const MIDDLE: u8 = 2;
        /// How far each eye is from the middle of the face, and how far it moves
        /// for each way that it looks.
        const EYES: [i16; 2] = [9, -9];
        const ACROSS: [i16; 5] = [-2, -1, 0, 1, 2];
        const DOWN: [i16; 5] = [-1, 0, 0, 0, -1];
        if self.return_if_inactive(k) {
            return;
        }
        let sprite = self.game.sprite(k);
        let side = usize::from(sprite.head_direction());
        let x = u16::from_le_bytes([sprite.scratch_a(), sprite.scratch_b()]);
        let y = u16::from_le_bytes([sprite.scratch_c(), sprite.scratch_e()]);
        self.set_sprite_x(k, x.wrapping_add_signed(EYES[side]));
        self.set_sprite_y(k, y);
        let (across, down) = self.aim(k, 2);
        let look = self.game.sprite(k).scratch_d();
        let look = if down as i8 >= 0 {
            across.wrapping_add(MIDDLE)
        } else {
            match look.cmp(&MIDDLE) {
                std::cmp::Ordering::Less => look + 1,
                std::cmp::Ordering::Equal => look,
                std::cmp::Ordering::Greater => look - 1,
            }
        };
        self.game.set_sprite_scratch_d(k, look);
        let look = usize::from(look);
        self.set_sprite_x(k, x.wrapping_add_signed(ACROSS[look]));
        self.set_sprite_y(k, y.wrapping_add_signed(DOWN[look]));
    }

    /// A tree that throws back whoever touches it, `spits` once, and `talks`
    /// from then on.
    pub fn tree_mouth(
        &mut self,
        k: usize,
        spits: &mut impl FnMut(&mut Self, usize),
        talks: &mut impl FnMut(&mut Self, usize),
    ) {
        const WAITS: u8 = 0;
        const CHEWS: u8 = 1;
        const SPITS: u8 = 2;
        const TALKS: u8 = 3;
        /// How it throws the hero back.
        const SPEED: u8 = 48;
        const TURNS: u8 = 16;
        const SOUND: u8 = 0x32;
        const CHEWING: u8 = 48;
        const CHEWING_LOOKS: u8 = 4;
        const SPITTING: u8 = 8;
        /// The engine's number of the box in which it can be talked to.
        const REACH: u8 = 7;
        if self.return_if_inactive(k) {
            return;
        }
        self.game.set_sprite_flags4(k, 0);
        match self.game.sprite(k).ai_state() {
            WAITS => {
                self.game.set_sprite_graphics(k, 0);
                if self.check_damage_same_layer(k) {
                    self.link_cancel_dash();
                    self.game.hero_mut().knocked_back_for = TURNS;
                    let (across, down) = self.aim(k, SPEED);
                    self.game.hero_mut().speed_y = down.cast_signed();
                    self.game.hero_mut().speed_x = across.cast_signed();
                    self.sfx3(k, SOUND);
                    self.game.set_sprite_ai_state(k, CHEWS);
                    self.game.set_sprite_main_delay(k, CHEWING);
                }
            }
            CHEWS => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, SPITS);
                    self.game.set_sprite_main_delay(k, SPITTING);
                }
                self.game
                    .set_sprite_graphics(k, self.game.sprite(k).main_delay() / 2 % CHEWING_LOOKS);
            }
            SPITS => {
                const OPENS: [u8; 4] = [0, 2, 3, 1];
                let left = self.game.sprite(k).main_delay();
                self.game
                    .set_sprite_graphics(k, OPENS[usize::from(left >> 1)]);
                if left == SPITTING - 1 {
                    spits(self, k);
                }
                if left == 0 {
                    self.game.set_sprite_ai_state(k, TALKS);
                }
            }
            TALKS => {
                self.game.set_sprite_flags4(k, REACH);
                talks(self, k);
                if self.game.sprite(k).main_delay() == 0 {
                    const SAYS: [(u8, u8); 8] = [
                        (1, 13),
                        (2, 13),
                        (3, 13),
                        (1, 11),
                        (3, 11),
                        (1, 6),
                        (2, 16),
                        (3, 8),
                    ];
                    let next = self.game.sprite(k).scratch_b().wrapping_add(1) % SAYS.len() as u8;
                    let (look, turns) = SAYS[usize::from(next)];
                    self.game.set_sprite_scratch_b(k, next);
                    self.game.set_sprite_graphics(k, look);
                    self.game.set_sprite_main_delay(k, turns);
                }
            }
            _ => {}
        }
    }
}
