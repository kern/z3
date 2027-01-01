//! The smiths and their lost partner.

use super::*;

impl<R: CreaturesRuntime> Creatures<'_, '_, R> {
    pub fn smithy_spawn_dwarf_pal(&mut self, k: usize) -> Option<usize> {
        let j = self.runtime.spawn_dynamic(self.game, k, 0x1a)?;
        self.runtime.set_spawned_coordinates(self.game, j);
        self.game.set_sprite_z(j, 0);
        self.game
            .set_sprite_x_low(j, self.game.sprite(j).x_low().wrapping_add(0x2c));
        self.game.set_sprite_scratch_d(j, 1);
        self.game.set_sprite_scratch_a(j, 4);
        self.game.set_sprite_ignore_projectile(j, 4);
        Some(j)
    }

    pub fn smithy_spawn_dumb_barrier_sprite(&mut self, k: usize) {
        let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0x31) else {
            return;
        };
        self.runtime.set_spawned_coordinates(self.game, j);
        self.game.set_sprite_z(j, 0);
        self.game.set_sprite_subtype2(j, 1);
        self.game.set_sprite_flags4(j, 0);
        self.game.set_sprite_ignore_projectile(j, 1);
    }

    pub fn sprite_1a_smithy(&mut self, k: usize) {
        match self.game.sprite(k).subtype2() {
            0 => self.smithy_main(k),
            1 => self.smithy_spark(k),
            2 => self.smithy_frog(k),
            3 => self.smithy_homecoming(k),
            _ => {}
        }
    }

    pub fn smithy_homecoming(&mut self, k: usize) {
        self.returning_smithy_draw(k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        match self.game.sprite(k).ai_state() {
            0 => {
                const DELAY: [u8; 3] = [104, 12, 0];
                const DIR: [i8; 3] = [0, 2, -1];
                const XV: [i8; 4] = [0, 0, -13, 13];
                const YV: [i8; 4] = [-13, 13, 0, 0];
                self.body().sprite_move_xy(k);
                self.game
                    .set_sprite_graphics(k, (self.game.scene().frame >> 3) & 1);
                if self.game.sprite(k).main_delay() != 0 {
                    return;
                }
                let a = self.game.sprite(k).scratch_a();
                self.game.set_sprite_scratch_a(k, a.wrapping_add(1));
                self.game.set_sprite_main_delay(k, DELAY[usize::from(a)]);
                let d = DIR[usize::from(a)];
                if d >= 0 {
                    self.game.set_sprite_scratch_d(k, d as u8);
                    self.game.set_sprite_velocity_x(k, XV[d as usize] as u8);
                    self.game.set_sprite_velocity_y(k, YV[d as usize] as u8);
                } else {
                    self.game.set_sprite_ai_state(k, 1);
                }
            }
            1 => {
                self.body().sprite_behave_as_barrier(k);
                self.body().sprite_show_solicited_message(k, 0xe3);
                self.game.hero_mut().is_held = 0;
                self.game.set_sprite_scratch_d(k, 1);
                self.game.story_mut().side_events = self.game.story().side_events | 32;
            }
            _ => {}
        }
    }

    pub fn smithy_frog(&mut self, k: usize) {
        self.smithy_frog_draw(k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        self.body().sprite_behave_as_barrier(k);
        self.game
            .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(2));
        self.body().sprite_move_z(k);
        if (self.game.sprite(k).z() as i8) < 0 {
            self.game.set_sprite_z(k, 0);
            self.game.set_sprite_velocity_z(k, 16);
        }
        if self.game.sprite(k).ai_state() == 0 {
            self.game.set_sprite_scratch_d(k, 1);
            self.mind().asks(k, 0xe1);
        } else {
            self.game.companion_mut().kind = 7;
            self.runtime.load_follower_graphics(self.game);
            self.runtime.become_follower(self.game, k);
            self.game.set_sprite_state(k, 0);
        }
    }

    pub fn returning_smithy_draw(&mut self, k: usize) {
        const P: [(i8, i8, u16, u8); 8] = [
            (0, 0, 0x4122, 2),
            (0, 0, 0x0122, 2),
            (0, 0, 0x4122, 2),
            (0, 0, 0x0122, 2),
            (0, 0, 0x0122, 2),
            (0, 0, 0x0122, 2),
            (0, 0, 0x4122, 2),
            (0, 0, 0x4122, 2),
        ];
        const TRANSFER: [u8; 8] = [0xc0, 0xc0, 0xa0, 0xa0, 0x80, 0x60, 0x80, 0x60];
        let j = usize::from(self.game.sprite(k).scratch_d() * 2 + self.game.sprite(k).graphics());
        at::put_low(
            TRANSFER[j],
            &mut self.game.motion_mut().companion_picture_below,
        );
        self.runtime
            .draw_multiple_player_deferred(self.game, k, &P[j..j + 1]);
        self.runtime.draw_shadow(self.game, k);
    }

    pub fn smithy_frog_draw(&mut self, k: usize) {
        const P: [(i8, i8, u16, u8); 1] = [(0, 0, 0x00c8, 2)];
        self.runtime.draw_multiple_player_deferred(self.game, k, &P);
        self.runtime.draw_shadow(self.game, k);
    }

    pub fn smithy_main(&mut self, k: usize) {
        self.smithy_draw(k);
        let smithy = Smithy {
            returns: self.game.companion().kind == 8,
            is_whole: self.game.story().side_events & 0x20 != 0,
            can_forge: self.game.pack().sword < 3,
        };
        self.mind()
            .smith(k, &SMITH_SAYS, smithy, &mut |mind, _, what| match what {
                Smith::TakesSword => {
                    mind.game.pack_mut().sword = 255;
                    mind.game.story_mut().side_events |= 0x80;
                }
                Smith::GivesSword => {
                    mind.gives(2);
                    mind.game.story_mut().side_events &= !0x80;
                }
                Smith::Reunites => mind.game.companion_mut().kind = 0,
            });
    }

    pub fn smithy_draw(&mut self, k: usize) {
        const P: [(i8, i8, u16, u8); 20] = [
            (1, 0, 0x4040, 2),
            (-11, -10, 0x4060, 2),
            (-1, 0, 0x0040, 2),
            (11, -10, 0x0060, 2),
            (1, 0, 0x4040, 2),
            (-3, -14, 0x4044, 2),
            (-1, 0, 0x0040, 2),
            (3, -14, 0x0044, 2),
            (1, 0, 0x4042, 2),
            (11, -10, 0x0060, 2),
            (-1, 0, 0x0042, 2),
            (-11, -10, 0x4060, 2),
            (1, 0, 0x4042, 2),
            (13, 2, 0x4062, 2),
            (-1, 0, 0x0042, 2),
            (-13, 2, 0x0062, 2),
            (0, 0, 0x4064, 2),
            (0, 0, 0x4062, 2),
            (0, 0, 0x0064, 2),
            (0, 0, 0x0064, 2),
        ];
        let start = usize::from(self.game.sprite(k).graphics()) * 4
            + usize::from(self.game.sprite(k).scratch_d()) * 2;
        self.runtime
            .draw_multiple_player_deferred(self.game, k, &P[start..start + 2]);
        self.runtime.draw_shadow(self.game, k);
    }

    pub fn smithy_spark(&mut self, k: usize) {
        self.smithy_spark_draw(k);
        self.mind().smiths_spark(k);
    }

    pub fn smithy_spark_draw(&mut self, k: usize) {
        const P: [(i8, i8, u16, u8); 6] = [
            (0, 3, 0x41aa, 2),
            (0, -1, 0x41aa, 2),
            (-4, 0, 0x0190, 0),
            (12, 0, 0x4190, 0),
            (-5, -2, 0x0191, 0),
            (13, -2, 0x0191, 0),
        ];
        self.body().cel_allocate_from_region_b(8);
        let start = usize::from(self.game.sprite(k).graphics()) * 2;
        self.runtime
            .draw_multiple(self.game, k, &P[start..start + 2]);
    }

    pub fn sprite_39_locksmith(&mut self, k: usize) {
        self.middle_aged_man_draw(k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        self.mind().secret_keeper(
            k,
            [0x107, 0x109, 0x10a, 0x10b, 0x10c],
            &mut |mind, _, what| match what {
                Secret::Follows => {
                    mind.game.companion_mut().kind = 9;
                    mind.game.companion_mut().waits = 0;
                    mind.host.load_follower_graphics(mind.game);
                    mind.host.follower_initialize(mind.game);
                    mind.game.companion_mut().speaks_in = 0x40;
                }
                Secret::Pays => {
                    mind.gives(0x16);
                    mind.game.story_mut().side_events |= 0x10;
                }
            },
        );
    }
}
