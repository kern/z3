//! Trees that burst or talk.

use super::*;

impl<R: CreaturesRuntime> Creatures<'_, '_, R> {
    pub fn sprite_lumberjack_tree(&mut self, k: usize) {
        self.game.set_sprite_flags2(k, 0x8f);
        self.game.set_sprite_flags4(k, 0x47);
        self.dash_tree_top_draw(k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        if self.body().sprite_check_damage_to_link_same_layer(k) {
            self.body().sprite_nullify_hookshot_drag();
            self.game.hero_mut().gait = 0;
            self.runtime.repel_dash(self.game);
        }
        self.body().sprite_move_xy(k);
        self.game
            .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(1));
        self.body().sprite_move_z(k);
        if (self.game.sprite(k).z() as i8) < 0 {
            self.game.set_sprite_z(k, 0);
            self.game
                .set_sprite_velocity_z(k, 0u8.wrapping_sub(self.game.sprite(k).velocity_z()) >> 2);
        }
        match self.game.sprite(k).ai_state() {
            0 => {
                self.game.set_sprite_subtype2(k, 0);
                let x =
                    u16::from_le_bytes([self.game.sprite(k).x_low(), self.game.sprite(k).x_high()]);
                let y =
                    u16::from_le_bytes([self.game.sprite(k).y_low(), self.game.sprite(k).y_high()]);
                if x.wrapping_sub(self.game.hero().x).wrapping_add(24) < 65
                    && y.wrapping_sub(self.game.hero().y).wrapping_add(32) < 81
                    && (self.game.camera().shake_x | self.game.camera().shake_y) as u8 != 0
                {
                    self.game.set_sprite_velocity_z(k, 20);
                    self.game.set_sprite_ai_state(k, 1);
                }
            }
            1 if self.game.sprite(k).z() == 0 => {
                self.game.set_sprite_ai_state(k, 2);
                self.game.sounds_mut().effect_b = 0x1b;
                self.game.set_sprite_velocity_x(k, (-4i8) as u8);
                self.game.set_sprite_velocity_y(k, (-4i8) as u8);
                for (xv, yv) in [(5i8, 5i8), (5, -4), (-4, 4)] {
                    if let Some(j) = self.lumberjack_tree_spawn_leaves(k) {
                        self.game.set_sprite_velocity_x(j, xv as u8);
                        self.game.set_sprite_velocity_y(j, yv as u8);
                    }
                }
            }
            2 if self.game.sprite(k).main_delay() == 0 => {
                self.game.set_sprite_main_delay(k, 8);
                let s = self.game.sprite(k).subtype2();
                if s == 6 {
                    self.game.set_sprite_state(k, 0);
                }
                self.game.set_sprite_subtype2(k, s.wrapping_add(1));
            }
            _ => {}
        }
    }

    pub fn lumberjack_tree_spawn_leaves(&mut self, k: usize) -> Option<usize> {
        let j = self.runtime.spawn_dynamic(self.game, k, 0x3b)?;
        self.game.set_sprite_graphics(j, 2);
        self.game
            .set_sprite_velocity_z(j, self.game.sprite(k).velocity_z());
        self.game.set_sprite_subtype2(j, 1);
        self.game.set_sprite_ai_state(j, 2);
        self.game.set_sprite_main_delay(j, 8);
        self.runtime.set_spawned_coordinates(self.game, j);
        Some(j)
    }

    pub fn dash_tree_top_draw(&mut self, k: usize) {
        const CH: [u8; 6] = [8, 8, 0x28, 0x28, 0x2a, 0x2a];
        const FL: [u8; 6] = [0x31, 0x71, 0x31, 0x71, 0x31, 0x71];
        let Some((x, y)) = self.runtime.prep_cel(self.game, k) else {
            return;
        };
        let x = x.wrapping_sub(0x20);
        let y = y.wrapping_sub(0x20);
        self.game.work_mut().drawn_at[0] = x;
        self.game.work_mut().drawn_at[1] = y;
        let phase = self.game.sprite(k).subtype2();
        let first = crate::cel::current_index(self.game);
        for offset in 0..16 {
            let i = if phase == 0 { offset } else { 15 - offset };
            let (ox, oy, ch, fl) = if phase == 0 {
                let word = DASH_TREE_TOP_CHAR_FLAGS[i];
                (
                    ((i & 3) * 16) as u8,
                    ((i >> 2) * 16) as u8,
                    word as u8,
                    (word >> 8) as u8,
                )
            } else {
                let j = usize::from(phase - 1);
                (
                    DASH_TREE_TOP_X[i] as u8,
                    DASH_TREE_TOP_Y[i] as u8,
                    CH[j],
                    FL[j],
                )
            };
            crate::cel::write(
                self.game,
                first + offset,
                z3_engine::drawing::cel::CelEnt {
                    x: x.wrapping_add(ox),
                    y: y.wrapping_add(oy),
                    charnum: ch,
                    flags: fl,
                },
            );
        }
        self.body().sprite_correct_cel_entries(k, 15, 2);
    }

    pub fn sprite_25_talking_tree(&mut self, k: usize) {
        match self.game.sprite(k).subtype2() {
            0 => self.runtime.talking_tree_mouth(self.game, k),
            1 => self.runtime.talking_tree_eye(self.game, k),
            _ => {}
        }
    }
}
