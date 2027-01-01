//! When the hero falls.

use super::*;

impl<R: MessagingRuntime> Messaging<'_, '_, '_, '_, R> {
    pub fn post_death_save_options(&mut self) {
        let menu = self
            .game
            .quest()
            .system_message(SystemMessage::AfterDeathMenu);
        self.game.dialogue_mut().number = menu;
        self.initialize_state_loop();
        self.game.dialogue_mut().box_corner = 0x61e8;
        self.game.dialogue_mut().render_step = 2;
        for _ in 0..5 {
            self.text_render();
        }
    }
    pub fn module_game_over(&mut self) {
        let state = self.game.scene().step;
        match state {
            0 => {
                self.game.scene_mut().step = 1;
                self.death_initialize()
            }
            1 => self.death_initialize(),
            2 => self.game_over_delay_before_iris(),
            3 => self.game_over_iris_wipe(),
            4 => self.death_player_swoon(),
            5 => self.game_over_splat_and_fade(),
            6 => self.death_load_game_over_gfx(),
            7 => self.animate_game_over_letters(),
            8 => self.game_over_finalize_text(),
            9 => self.game_over_save_or_continue(),
            10 => self.runtime.death_step(self.game, state),
            11 => self.runtime.death_step(self.game, 11),
            12 => self.game_over_rise_a_little(),
            13 => self.game_over_restore_0d(),
            14 => self.runtime.death_step(self.game, 14),
            15 => self.game_over_resituate_link(),
            _ => {}
        }
        if self.game.scene().step != 9 {
            self.runtime.link_cel_main(self.game);
        }
    }
    pub fn death_initialize(&mut self) {
        self.death_func1();
    }
    pub fn game_over_delay_before_iris(&mut self) {
        let n = self.game.sequence().counter.to_le_bytes()[0].wrapping_sub(1);
        at::put_low(n, &mut self.game.sequence_mut().counter);
        if n != 0 {
            return;
        }
        self.death_initialize_game_over_letters();
        self.runtime.death_step(self.game, 2);
        self.game.display_mut().sprite_window = 0x30;
        self.game.display_mut().text_window = 0;
        self.game.scene_mut().step = self.game.scene().step.wrapping_add(1);
    }
    pub fn game_over_iris_wipe(&mut self) {
        self.runtime.death_step(self.game, 3)
    }
    pub fn game_over_splat_and_fade(&mut self) {
        let n = self.game.sequence().counter.to_le_bytes()[0];
        if n != 0 {
            at::put_low(n - 1, &mut self.game.sequence_mut().counter);
            return;
        }
        self.runtime.death_step(self.game, 5);
    }
    pub fn death_load_game_over_gfx(&mut self) {
        at::put_low(12, &mut self.game.sequence_mut().counter);
        self.runtime.death_step(self.game, 6);
        self.game.scene_mut().step = 7;
        self.death_player_swoon();
    }
    pub fn game_over_finalize_text(&mut self) {
        self.animate_game_over_letters();
        let main = self.game.scene().module;
        let sub = self.game.scene().step;
        self.game.dialogue_mut().step = 2;
        self.render_text();
        self.game.scene_mut().step = sub.wrapping_add(1);
        self.game.scene_mut().module = main;
        at::put_low(2, &mut self.game.sequence_mut().counter);
        let song = self.game.quest().song_for(crate::quest::Moment::GameOver);
        self.game.sounds_mut().song = song;
    }
    pub fn game_over_rise_a_little(&mut self) {
        self.runtime.death_step(self.game, 12);
    }
    pub fn game_over_restore_0d(&mut self) {
        if self.game.menu().heart_is_filling == 0 {
            self.runtime.death_step(self.game, 13);
        } else {
            self.runtime.death_step(self.game, 0x31);
        }
    }
    pub fn game_over_resituate_link(&mut self) {
        self.runtime.death_step(self.game, 15);
        if self.game.look().countdown.to_le_bytes()[0] == 32 {
            self.game.scene_mut().module = self.game.scene().interrupted;
            self.game.scene_mut().step = 0;
            self.game.hero_mut().blinks_for = 144;
        }
    }
    pub fn death_initialize_game_over_letters(&mut self) {
        self.game.hero_mut().boomerang_is_out = 0;
        for i in 0..8 {
            self.game.set_ancilla_x_low(i, 0xb0);
            self.game.set_ancilla_x_high(i, 0);
        }
        self.game.set_ancilla_kind(0, 1);
        self.game.hero_mut().hookshot_effect = 6;
    }
    pub fn animate_game_over_letters(&mut self) {
        match self.game.ancilla(0).kind() {
            0 => self.game.scene_mut().step = self.game.scene().step.wrapping_add(1),
            1 => self.game_over_sweep_left(),
            2 => self.game_over_unfurl_right(),
            _ => self.runtime.death_step(self.game, 0x30),
        }
    }
    pub(super) fn ancilla_move_x(&mut self, k: usize) {
        let velocity = self.game.ancilla(k).x_velocity().cast_signed() as i16;
        let frac = self.game.ancilla(k).x_fraction();
        let sum = u16::from(frac).wrapping_add((velocity as u16) << 4);
        self.game.set_ancilla_x_fraction(k, sum as u8);
        let x = u16::from_le_bytes([self.game.ancilla(k).x_low(), self.game.ancilla(k).x_high()]);
        let x = x.wrapping_add(((sum as i16) >> 8) as u16);
        self.game.set_ancilla_x_low(k, x as u8);
        self.game.set_ancilla_x_high(k, (x >> 8) as u8);
    }
    pub fn game_over_sweep_left(&mut self) {
        const TARGET: [u8; 8] = [0x40, 0x50, 0x60, 0x70, 0x88, 0x98, 0xa8, 0x40];
        let mut k = usize::from(self.game.hero().boomerang_is_out);
        self.game.set_ancilla_x_velocity(k, 0x80);
        self.ancilla_move_x(k);
        if self.game.ancilla(k).x_low() < TARGET[k] {
            self.game.set_ancilla_x_low(k, TARGET[k]);
            k += 1;
            self.game.hero_mut().boomerang_is_out = k as u8;
            if k == 8 {
                self.game.hero_mut().boomerang_is_out = 7;
                self.game.set_ancilla_kind(0, 2);
                self.game.hero_mut().hookshot_effect = 0;
                self.game.sounds_mut().effect_b = 38;
                return;
            }
        }
        if k == 7 {
            let end = usize::from(self.game.hero().hookshot_effect);
            for j in (end + 1..7).rev() {
                self.game.set_ancilla_x_low(j, self.game.ancilla(7).x_low());
            }
            if self.game.ancilla(7).x_low() < TARGET[end] {
                self.game.hero_mut().hookshot_effect = end.wrapping_sub(1) as u8
            }
        }
        self.runtime.death_step(self.game, 0x30);
    }
    pub fn game_over_unfurl_right(&mut self) {
        const TARGET: [u8; 8] = [0x58, 0x60, 0x68, 0x70, 0x88, 0x90, 0x98, 0xa0];
        let k = usize::from(self.game.hero().boomerang_is_out);
        self.game.set_ancilla_x_velocity(k, 0x60);
        self.ancilla_move_x(k);
        let mut end = usize::from(self.game.hero().hookshot_effect);
        if self.game.ancilla(k).x_low() >= TARGET[end] {
            self.game.set_ancilla_x_low(end, TARGET[end]);
            end += 1;
            self.game.hero_mut().hookshot_effect = end as u8;
            if end == 8 {
                self.game.scene_mut().step = self.game.scene().step.wrapping_add(1);
                self.game.set_ancilla_kind(0, 3);
                return;
            }
        }
        for j in end..=k {
            self.game.set_ancilla_x_low(j, self.game.ancilla(k).x_low());
        }
        self.runtime.death_step(self.game, 0x30);
    }
    pub fn death_player_swoon(&mut self) {
        const FRAME: [u8; 15] = [0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 4, 5, 5];
        const DELAY: [u8; 15] = [5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 3, 3, 0x62];
        let timer = self.game.hero().tool_timer.wrapping_sub(1);
        self.game.hero_mut().tool_timer = timer;
        let mut k = usize::from(self.game.hero().item_step);
        if timer & 0x80 != 0 {
            k += 1;
            if k == 15 {
                return;
            }
            if k == 14 {
                self.game.scene_mut().step = self.game.scene().step.wrapping_add(1);
            }
            self.game.hero_mut().item_step = k as u8;
            self.game.hero_mut().tool_step = FRAME[k];
            self.game.hero_mut().tool_timer = DELAY[k];
        }
        if k == 13 && self.game.hero().hidden != 12 {
            let y = self
                .game
                .hero()
                .y
                .wrapping_add(16)
                .wrapping_sub(self.game.camera().back_y);
            let x = self
                .game
                .hero()
                .x
                .wrapping_add(7)
                .wrapping_sub(self.game.camera().back_x);
            let flags = [0x20, 0x10][usize::from(self.game.hero().layer & 1)] | 2;
            crate::drawing::cel::set_plain(self.game, 0x74, x as u8, y as u8, 0xaa, flags, 2);
        }
    }

    pub fn game_over_save_or_continue(&mut self) {
        let mut timer = self.game.sequence().counter.to_le_bytes()[0];
        if self.game.buttons().pressed & 0x20 != 0 {
            self.game.scene_mut().substep = (self.game.scene().substep + 1) % 3;
        } else {
            timer = timer.wrapping_sub(1);
            if timer == 0 {
                timer = 1;
                let input = self.game.buttons().held & 12;
                if input != 0 {
                    let choice = self.game.scene().substep;
                    self.game.scene_mut().substep = if input & 4 != 0 {
                        (choice + 1) % 3
                    } else {
                        if choice == 0 { 2 } else { choice - 1 }
                    };
                    timer = 12;
                    self.game.sounds_mut().effect_b = 32;
                }
            }
        }
        at::put_low(timer, &mut self.game.sequence_mut().counter);
    }

    pub fn game_over_text_sweep_left(&mut self) {
        self.game_over_sweep_left();
    }
    pub fn game_over_text_unfurl_right(&mut self) {
        self.game_over_unfurl_right();
    }
    pub fn module12_game_over(&mut self) {
        self.module_game_over();
    }
    pub fn game_over_advance_immediately(&mut self) {
        self.game.scene_mut().step = self.game.scene().step.wrapping_add(1);
        self.death_func1();
    }
    pub fn death_func1(&mut self) {
        self.game.sounds_mut().song_before_death = self.game.sounds().playing;
        self.game.sounds_mut().ambient_before_death = self.game.sounds().last_ambient;
        self.game.sounds_mut().song = 0xf1;
        self.game.sounds_mut().ambient = 5;
        self.game.area_mut().load_step = 5;
        self.game.hero_mut().on_conveyor_belt = 0;
        self.game.hero_mut().move_checks = 0;
        self.game.hero_mut().wears_cape = 0;
        self.game.returns_mut().covered.shake_x = self.game.look().countdown;
        self.game.returns_mut().covered.shake_y = self.game.look().direction;
        let colors = self.game.colors_mut();
        colors.kept[..0x80].copy_from_slice(&colors.goal[..0x80]);
        colors.goal[0x20..0x80].fill(0);
        self.game.look_mut().countdown = 0;
        self.game.look_mut().direction = 0;
        self.game.returns_mut().covered.blend = self.game.get_u16(at::BLEND_CONTROL);
        at::put_low(32, &mut self.game.sequence_mut().counter);
        self.game.camera_mut().shake_x = 0;
        self.game.camera_mut().shake_y = 0;
        at::put_low(0, &mut self.game.scene_mut().floor_sign_timer);
        self.runtime.hud_floor_indicator(self.game);
        self.game.display_mut().hud_changed = self.game.display().hud_changed.wrapping_add(1);
        self.game.scene_mut().step = self.game.scene().step.wrapping_add(1);
    }
    pub fn death_func6(&mut self) {
        self.death_load_game_over_gfx();
    }
    pub fn death_func4(&mut self) {
        self.death_player_swoon();
    }
    pub fn animate_game_over_letters_bounce(&mut self) {
        self.animate_game_over_letters();
    }
    pub fn game_over_finalize_gameovr(&mut self) {
        self.game_over_finalize_text();
    }
    pub fn game_over_save_and_or_continue(&mut self) {
        self.game_over_save_or_continue();
    }
    pub fn death_func15(&mut self, count_as_death: bool) {
        self.runtime
            .death_finalize_choice(self.game, self.save_file, count_as_death);
    }
    pub fn game_over_animate_choice_fairy(&mut self) {
        const Y: [u8; 3] = [0x94, 0xa4, 0xb4];
        const CH: [u8; 2] = [0x29, 0x2a];
        let choice = usize::from(self.game.scene().substep.min(2));
        let frame = usize::from((self.game.scene().frame >> 3) & 1);
        crate::drawing::cel::set_plain(self.game, 0x14, 0x34, Y[choice], CH[frame], 0x78, 2);
    }
    pub fn game_over_initialize_revival_fairy(&mut self) {
        self.game.set_amount(Amount::HealthRefill, 56);
        self.game.scene_mut().step = self.game.scene().step.wrapping_add(1);
        self.game.area_mut().load_step = 0;
        self.runtime.death_step(self.game, 10);
    }
    pub fn revival_fairy_main_bounce(&mut self) {
        self.runtime.death_step(self.game, 11);
    }
    pub fn game_over_restore0e(&mut self) {
        self.runtime.death_step(self.game, 14);
        self.game.scene_mut().step = self.game.scene().step.wrapping_add(1);
    }

    pub fn render_text_post_death_save_options(&mut self) {
        self.post_death_save_options();
    }
    pub fn death_prep_faint(&mut self) {
        self.game.hero_mut().facing = 2;
        self.game.hero_mut().travels_by_map = 1;
        self.game.hero_mut().item_step = 0;
        self.game.hero_mut().tool_step = 0;
        self.game.hero_mut().tool_timer = 5;
        self.game.set_amount(Amount::HealthRefill, 0);
        self.game.set_amount(Amount::Health, 0);
        self.runtime.link_reset_properties_c(self.game);
        let hero = self.game.hero_mut();
        hero.on_platform = 0;
        hero.looks_like_bunny = 0;
        hero.pushes = 0;
        hero.recoil = 0;
        hero.knocked_back_for = 0;
        hero.damage = 0;
        hero.is_transforming = 0;
        hero.gait = 0;
        hero.wants_poof = 0;
        let hero = self.game.hero_mut();
        hero.wades_in = 0;
        hero.near_effect = 0;
        if self.game.hero_keeps_shape() {
            self.game.hero_mut().is_bunny = 0;
        }
        self.game.hero_mut().bunny_for = 0;
        let pan = self.runtime.calculate_link_sfx_pan(self.game);
        self.game.sounds_mut().effect_a = 0x27 | pan;
        if (0..4).any(|i| self.game.pack().bottles[i] == 6) {
            return;
        }
        self.game.movables_mut().held = [0; 2];
    }
}
