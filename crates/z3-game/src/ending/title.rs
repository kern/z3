//! The title: the falling pieces, the sword and the name.

use super::*;

impl<R: EndingRuntime> Ending<'_, '_, R> {
    pub fn intro_initialize_background_settings(&mut self) {
        self.game.display_mut().layer_mode = 9;
        self.game.display_mut().mosaic = 0;
        self.runtime
            .set_layer_map(Layer::Front, LayerMap::large(0x1000));
        self.runtime.set_layer_map(Layer::Back, LayerMap::large(0));
        self.runtime
            .set_layer_map(Layer::Text, LayerMap::large(0x6000));
        self.game.display_mut().blend_mode = 32;
        self.game.display_mut().tint_red = 32;
        self.game.set_u8(at::TINT_RED + 1, 64);
        self.game.set_u8(at::TINT_RED + 2, 128);
    }
    pub fn intro_init_gfx_helper(&mut self) {
        self.polyhedral_initialize_thread();
        self.load_triforce_sprite_palette();
        self.game.display_mut().split_line = 0x90;
        self.game.solid_mut().distance = 255;
        self.game.solid_mut().x = 32;
        self.game.solid_mut().y = 32;
        at::put_low(32, &mut self.game.solid_mut().depth);
        self.game.solid_mut().turn_a = 0xa0;
        self.game.solid_mut().turn_b = 0x60;
        self.game.solid_mut().color_mode = 1;
        self.game.solid_mut().shape = 1;
        self.game.solid_mut().is_shown = 1;
        self.game.solid_mut().is_due = 1;
        self.game.bytes_mut().fill_field(at::TITLE_SCRATCH, 112, 0);
    }
    pub fn intro_setup_screen(&mut self) {
        self.game.display_mut().hold_updates = 0x80;
        self.external(EndingCall::EnableForceBlank);
        self.game.display_mut().visible_layers = 16;
        self.game.display_mut().blend_layers = 0;
        self.intro_initialize_background_settings();
        self.game.display_mut().blend_control = 0x20;
        self.game.look_mut().half_slot = 20;
        self.external(EndingCall::GraphicsLoadChrHalfSlot);
        self.game.look_mut().half_slot = 0;
        self.external(EndingCall::LoadOwMusicIfNeeded);
        for i in 0..17 {
            self.game.colors_mut().shown[144 + i] = 0x7fff;
        }
        for i in 0..17 {
            self.runtime.canvas_write_word(0x27f0 + i, 0);
        }
        self.game.sequence_mut().counter = 0x1ffe;
        self.game.sequence_mut().timer = 0x1bfe;
    }
    pub fn intro_load_text_pointers_and_palettes(&mut self) {
        self.external(EndingCall::TextGenerateMessagePointers);
        self.external(EndingCall::OverworldLoadAllPalettes);
    }
    pub fn module00_intro(&mut self, enhanced_features0: u32) {
        let skip = if enhanced_features0 & 128 != 0 { 4 } else { 8 };
        let sm = self.game.scene().step;
        if sm >= skip && self.joy_skip() {
            self.fade_music_and_reset_save_file_mirror();
            return;
        }
        match sm {
            0 => self.intro_init(),
            1 => self.intro_init_continue(),
            2 | 10 => self.intro_initialize_triforce_poly_thread(),
            3 | 4 | 9 | 11 => self.intro_handle_all_triforce_animations(),
            5 => self.intro_zelda_fadein(),
            6 => self.intro_sword_coming_down(0),
            7 => self.intro_fade_in_bg(enhanced_features0),
            8 => self.intro_wait_player(enhanced_features0),
            _ => {}
        }
    }
    pub fn intro_init(&mut self) {
        self.intro_setup_screen();
        self.game.display_mut().brightness = 15;
        self.game.scene_mut().substep = 0;
        at::count(&mut self.game.display_mut().colors_changed);
        at::count(&mut self.game.scene_mut().step);
        self.game.sounds_mut().effect_b = 10;
        self.intro_init_continue();
    }
    pub fn intro_init_continue(&mut self) {
        self.intro_display_logo();
        let t = self.game.scene().substep;
        at::count(&mut self.game.scene_mut().substep);
        if t >= 11 {
            if at::count_down(&mut self.game.display_mut().brightness) == 0 {
                self.intro_initialize_memory_darken();
            }
            return;
        }
        match t {
            0..=7 => self.intro_clear_startup_blocks(),
            8 => self.intro_load_text_pointers_and_palettes(),
            9 => self.external(EndingCall::LoadItemGfxIntoMemory4BppBuffer),
            10 => self.external(EndingCall::LoadFollowerGraphics),
            _ => {}
        }
    }
    pub fn intro_clear_startup_blocks(&mut self) {
        let mut i = self.game.sequence().counter;
        let stop = self.game.sequence().timer;
        loop {
            for j in 0..15 {
                self.game.clear_startup_block(j, i);
            }
            i = i.wrapping_sub(2);
            if i == stop {
                break;
            }
        }
        self.game.sequence_mut().counter = i;
        self.game.sequence_mut().timer = i.wrapping_sub(0x400);
    }
    pub fn intro_initialize_memory_darken(&mut self) {
        self.external(EndingCall::EnableForceBlank);
        self.external(EndingCall::EraseTileMapsNormal);
        self.game.look_mut().main_tiles = 35;
        self.game.look_mut().characters = 125;
        self.game.look_mut().more_tiles = 81;
        self.game.look_mut().more_characters = 8;
        self.external(EndingCall::LoadDefaultGraphics);
        self.external(EndingCall::InitializeTilesets);
        self.runtime
            .decompress_animated_dungeon_tiles(self.game, 0x5d);
        self.game.motion_mut().tiles_delay = 2;
        at::put_low(0, &mut self.game.area_mut().number);
        self.game.look_mut().room_colors = 0;
        self.game.look_mut().last_colors = 0;
        self.game.sequence_mut().counter = 0;
        self.game.sequence_mut().timer = 0;
        self.game.look_mut().direction = 2;
        self.game.look_mut().countdown = 31;
        self.game.look_mut().target = 0;
        at::count(&mut self.game.scene_mut().step);
    }
    pub fn intro_zelda_fadein(&mut self) {
        self.intro_handle_all_triforce_animations();
        if self.game.scene().frame & 1 == 0 {
            return;
        }
        self.external(EndingCall::PaletteFadeIntroOneStep);
        let p = self.game.look().countdown.to_le_bytes()[0];
        if p == 0 {
            self.game.scene_mut().substep = 42;
            at::count(&mut self.game.scene_mut().step);
            self.intro_setup_sword_and_intro_flash();
        } else if p == 13 {
            self.game.display_mut().visible_layers = 0x15;
            self.game.display_mut().blend_layers = 0
        }
    }
    pub fn intro_fade_in_bg(&mut self, features: u32) {
        self.intro_periodic_sword_and_intro_flash(features);
        self.intro_handle_all_triforce_animations();
        if self.game.look().countdown.to_le_bytes()[0] != 0 {
            if self.game.scene().frame & 1 != 0 {
                self.external(EndingCall::PaletteFadeIntro2)
            }
        } else if self.joy_skip() {
            self.fade_music_and_reset_save_file_mirror()
        } else if at::count_down(&mut self.game.scene_mut().substep) == 0 {
            at::count(&mut self.game.scene_mut().step);
        }
    }
    pub fn intro_sword_coming_down(&mut self, features: u32) {
        self.intro_handle_all_triforce_animations();
        self.game.solid_mut().is_due = 0;
        self.game.solid_mut().is_shown = 0;
        self.intro_periodic_sword_and_intro_flash(features);
        if at::count_down(&mut self.game.scene_mut().substep) == 0 {
            at::count(&mut self.game.scene_mut().step);
            self.game.display_mut().blend_control = 2;
            self.game.display_mut().blend_mode = 0x22;
            self.game.look_mut().countdown = 31;
            self.game.display_mut().blend_layers = 2
        }
    }
    pub fn intro_wait_player(&mut self, features: u32) {
        self.intro_handle_all_triforce_animations();
        self.game.solid_mut().is_due = 0;
        self.game.solid_mut().is_shown = 0;
        self.intro_periodic_sword_and_intro_flash(features);
        if at::count_down(&mut self.game.scene_mut().substep) == 0 {
            at::count(&mut self.game.scene_mut().step);
            self.game.scene_mut().module = 20;
            self.game.scene_mut().step = 0;
            self.game.hero_mut().set_x_low(0)
        }
    }
    pub fn fade_music_and_reset_save_file_mirror(&mut self) {
        self.game.display_mut().split_line_flag = 255;
        self.game.display_mut().visible_layers = 0x15;
        self.game.display_mut().blend_layers = 0;
        self.game.scene_mut().indoors = 0;
        self.game.sounds_mut().song = 0xf1;
        self.external(EndingCall::SetBackdropcolorBlack);
        self.game.clear_hero_working_state();
        self.game.bytes_mut().clear_save_block();
        self.game.scene_mut().module = 1;
        at::put_low(1, &mut self.game.scene_mut().quits);
        self.game.scene_mut().step = 0;
    }
    pub fn intro_initialize_triforce_poly_thread(&mut self) {
        self.external(EndingCall::LoadCommonSprites);
        self.intro_init_gfx_helper();
        for k in 0..3 {
            self.change_title(|data| data.stages[k] = 1);
            self.change_title(|data| data.kinds[k] = 0)
        }
        self.change_title(|data| {
            data.stages[4] = 1;
            data.kinds[4] = 2;
        });
        self.game.display_mut().brightness = 15;
        at::count(&mut self.game.scene_mut().step);
    }
    pub fn intro_handle_all_triforce_animations(&mut self) {
        self.change_title(|data| at::count(&mut data.frame));
        self.intro_animate_triforce();
        self.scene_animate_every_sprite();
    }
    pub fn intro_animate_triforce(&mut self) {
        self.game.solid_mut().is_shown = 1;
        if self.game.solid().is_due == 0 {
            self.intro_run_step();
            self.game.solid_mut().is_due = 1
        }
    }
    pub fn intro_run_step(&mut self) {
        match self.title().step {
            0 => {
                if self.change_title(|data| at::count(&mut data.step_time)) == 64 {
                    self.change_title(|data| at::count(&mut data.step));
                }
                at::add(&mut self.game.solid_mut().turn_b, 5);
                at::add(&mut self.game.solid_mut().turn_a, 3)
            }
            1 => {
                if self.game.solid().distance < 2 {
                    self.game.solid_mut().distance = 0;
                    self.change_title(|data| {
                        at::count(&mut data.step);
                        data.step_time = 64;
                    });
                    return;
                }
                at::add(&mut self.game.solid_mut().distance, 254);
                at::add(&mut self.game.solid_mut().turn_b, 5);
                at::add(&mut self.game.solid_mut().turn_a, 3);
                let p = self.game.solid().distance;
                if p < 225 {
                    self.game.scene_mut().step = 4
                }
                if p == 113 {
                    self.game.sounds_mut().song = 1
                }
            }
            2 => {
                if self.change_title(|data| at::count_down(&mut data.step_time)) == 0 {
                    self.change_title(|data| at::count(&mut data.step));
                } else {
                    at::add(&mut self.game.solid_mut().turn_b, 5);
                    at::add(&mut self.game.solid_mut().turn_a, 3)
                }
            }
            3 => {
                if self.game.solid().turn_b >= 250 && self.game.solid().turn_a >= 252 {
                    self.change_title(|data| at::count(&mut data.step));
                    self.change_title(|data| data.step_time = 32)
                } else {
                    at::add(&mut self.game.solid_mut().turn_b, 5);
                    at::add(&mut self.game.solid_mut().turn_a, 3)
                }
            }
            4 => {
                self.game.solid_mut().turn_b = 0;
                self.game.solid_mut().turn_a = 0;
                if self.change_title(|data| at::count_down(&mut data.step_time)) == 0 {
                    self.change_title(|data| {
                        at::count(&mut data.step);
                        data.stages[5] = 1;
                        data.kinds[5] = 3;
                    });
                    self.game.display_mut().visible_layers = 0x10;
                    self.game.display_mut().blend_layers = 5;
                    self.game.display_mut().blend_control = 2;
                    self.game.display_mut().blend_mode = 0x31;
                    self.game.scene_mut().substep = 0;
                    at::count(&mut self.game.display_mut().colors_changed);
                    self.game.display_mut().pending_map_stripes = 3;
                    at::count(&mut self.game.scene_mut().step);
                }
            }
            _ => {}
        }
    }
    pub fn intro_anim_one_obj(&mut self, k: usize) {
        match (self.title().stages[k], self.title().kinds[k]) {
            (1, 0) => self.intro_sprite_type_a_0(k),
            (1, 2) => self.initialize_scene_sprite_copyright(k),
            (1, 3) => self.initialize_scene_sprite_sparkle(k),
            (1, 4..=6) => self.initialize_scene_sprite_triforce_room_triangle(k),
            (1, 7) => self.initialize_scene_sprite_credits_triangle(k),
            (2, 0) => self.intro_sprite_type_b_0(k),
            (2, 2) => self.animate_scene_sprite_copyright(k),
            (2, 3) => self.animate_scene_sprite_sparkle(k),
            (2, 4..=6) => self.intro_sprite_type_b_456(k),
            (2, 7) => self.animate_scene_sprite_credits_triangle(k),
            _ => {}
        }
    }
    pub fn intro_sprite_type_a_0(&mut self, k: usize) {
        const X: [i16; 3] = [-38, 95, 230];
        const Y: [i16; 3] = [200, -67, 200];
        const XV: [i8; 3] = [1, 0, -1];
        const YV: [i8; 3] = [-1, 1, -1];
        self.change_title(|data| {
            data.x.low[k] = X[k] as u8;
            data.x.high[k] = (X[k] >> 8) as u8;
            data.y.low[k] = Y[k] as u8;
            data.y.high[k] = (Y[k] >> 8) as u8;
            data.x.speed[k] = (XV[k]) as u8;
            data.y.speed[k] = (YV[k]) as u8;
            at::count(&mut data.stages[k]);
        });
    }
    pub fn intro_sprite_type_b_0(&mut self, k: usize) {
        const XL: [u8; 3] = [75, 95, 117];
        const YL: [u8; 3] = [88, 48, 88];
        self.animate_scene_sprite_draw_triangle(k);
        self.animate_scene_sprite_move_triangle(k);
        if self.title().step != 5 {
            if self.title().frame & 31 == 0 {
                self.change_title(|data| at::add(&mut data.x.speed[k], [1, 0, 255][k]));
                self.change_title(|data| at::add(&mut data.y.speed[k], [255, 1, 255][k]))
            }
            if self.title().x.low[k] == XL[k] {
                self.change_title(|data| data.x.speed[k] = 0)
            }
            if self.title().y.low[k] == YL[k] {
                self.change_title(|data| data.y.speed[k] = 0)
            }
        } else {
            self.change_title(|data| data.x.speed[k] = 0);
            self.change_title(|data| data.y.speed[k] = 0)
        }
    }
    pub fn exit_0cca90(&mut self, _k: usize) {}
    pub fn intro_copy_sprite_type4_to_cel(&mut self, k: usize) {
        self.draw_triangle(k, true)
    }
    pub fn initialize_scene_sprite_copyright(&mut self, k: usize) {
        self.change_title(|data| {
            data.x.low[k] = 76;
            data.x.high[k] = 0;
            data.y.low[k] = 184;
            data.y.high[k] = 0;
            at::count(&mut data.stages[k]);
        });
    }
    pub fn animate_scene_sprite_copyright(&mut self, k: usize) {
        const C: [u8; 13] = [
            0x40, 0x41, 0x42, 0x68, 0x41, 0x42, 0x43, 0x44, 0x50, 0x51, 0x52, 0x53, 0x54,
        ];
        let x = self.title().x.low[k];
        let y = self.title().y.low[k];
        let allocation = self.title().next_picture;
        let base = cel::index_of(allocation);
        for (n, &c) in C.iter().enumerate() {
            cel::set_helper0(
                self.game,
                base + n,
                x.wrapping_add((n * 8) as u8) as u16,
                y as u16,
                c,
                0x0a,
                0,
            )
        }
        self.change_title(|data| data.next_picture = allocation + 13 * 4)
    }
    pub fn initialize_scene_sprite_sparkle(&mut self, k: usize) {
        const X: [u8; 4] = [0xc2, 0x98, 0x6f, 0x34];
        const Y: [u8; 4] = [0x7c, 0x54, 0x7c, 0x57];
        let j = (self.title().frame >> 5 & 3) as usize;
        self.change_title(|data| {
            data.x.low[k] = X[j];
            data.x.high[k] = 0;
            data.y.low[k] = Y[j];
            data.y.high[k] = 0;
            at::count(&mut data.stages[k]);
        });
    }
    pub fn animate_scene_sprite_sparkle(&mut self, k: usize) {
        const ST: [u8; 8] = [0, 1, 2, 3, 2, 1, 255, 255];
        let s = self.title().states[k];
        if s < 4 {
            let d = [
                (0, 0, 0x80, 0x34, 0),
                (0, 0, 0xb7, 0x34, 0),
                (-4i8, -3i8, 0x64, 0x38, 2),
                (-4, -3, 0x62, 0x34, 2),
            ][s as usize];
            let allocation = self.title().next_picture;
            let i = cel::index_of(allocation);
            cel::set_helper0(
                self.game,
                i,
                self.title().x.low[k].wrapping_add(d.0 as u8) as u16,
                self.title().y.low[k].wrapping_add(d.1 as u8) as u16,
                d.2,
                d.3,
                d.4,
            );
            self.change_title(|data| data.next_picture = allocation + 4)
        }
        let f = self.title().frame;
        self.change_title(|data| data.states[k] = ST[(f >> 2 & 7) as usize]);
        let j = (f >> 5 & 3) as usize;
        self.change_title(|data| {
            data.x.low[k] = [0xc2, 0x98, 0x6f, 0x34][j];
            data.y.low[k] = [0x7c, 0x54, 0x7c, 0x57][j];
        });
    }
    pub fn intro_sprite_type_b_456(&mut self, k: usize) {
        self.intro_copy_sprite_type4_to_cel(k);
        if self.title().ends_turn != 0 {
            return;
        }
        self.animate_scene_sprite_move_triangle(k);
        match self.title().step {
            0 => {
                if self.title().frame & 7 == 0 {
                    self.change_title(|data| at::add(&mut data.x.speed[k], [255, 0, 1][k]))
                }
                if self.title().frame & 3 == 0 {
                    self.change_title(|data| at::add(&mut data.y.speed[k], 255))
                }
            }
            1 => {
                self.change_title(|data| data.x.speed[k] = 0);
                self.change_title(|data| data.y.speed[k] = 0)
            }
            2 => {
                if self.title().frame & 3 == 0 {
                    self.animate_triforce_room_triangle_handle_contracting(k)
                }
                if self.title().x.low[k] == [0x59, 0x5f, 0x67][k] {
                    self.change_title(|data| data.x.speed[k] = 0)
                }
                if self.title().y.low[k] == [0x74, 0x68, 0x74][k] {
                    self.change_title(|data| data.y.speed[k] = 0)
                }
            }
            3 | 4 => {
                let t = self.title().wait;
                if t == 0 {
                    self.change_title(|data| data.y.low[k] = [0x72, 0x66, 0x72][k])
                } else {
                    self.change_title(|data| data.wait = t - 1)
                }
            }
            _ => {}
        }
    }
    pub fn intro_display_logo(&mut self) {
        for (i, (&x, &c)) in [0x60, 0x70, 0x80, 0x88]
            .iter()
            .zip([0x69, 0x6b, 0x6d, 0x6e].iter())
            .enumerate()
        {
            cel::set_plain(self.game, i, x, 0x68, c, 0x32, 2)
        }
    }
    pub fn intro_setup_sword_and_intro_flash(&mut self) {
        at::put_high(7, &mut self.game.sequence_mut().timer);
        self.game.change(|data: &mut TitleSword| {
            data.step = 0;
            data.place = 0;
        });
        self.game.sequence_mut().counter = (-130i16) as u16;
        self.intro_periodic_sword_and_intro_flash(0)
    }
    pub fn intro_periodic_sword_and_intro_flash(&mut self, features: u32) {
        if self.game.sequence().timer.to_le_bytes()[0] != 0 {
            at::count_low_down(&mut self.game.sequence_mut().timer);
        }
        self.external(EndingCall::SetBackdropcolorBlack);
        let flashes = self.game.look().flashes;
        if flashes != 0 {
            if flashes & 3 != 0 {
                let i = self.game.shared::<TitleSword>().sparkle.to_le_bytes()[0] as usize;
                self.game.set_u8(
                    at::TINT_RED + i,
                    self.game.get_u8(at::TINT_RED + i)
                        | if features & 65536 != 0 { 5 } else { 0x1f },
                );
                self.game.change(|data: &mut TitleSword| {
                    at::put_low(if i == 2 { 0 } else { i as u8 + 1 }, &mut data.sparkle)
                })
            }
            at::count_down(&mut self.game.look_mut().flashes);
        }
        let yp = self.game.sequence().counter;
        const CH: [u8; 10] = [0, 2, 0x20, 0x22, 4, 6, 8, 0xa, 0xc, 0xe];
        const X: [u8; 10] = [0x40, 0x40, 0x30, 0x50, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40];
        const Y: [u16; 10] = [0x10, 0x20, 0x28, 0x28, 0x30, 0x40, 0x50, 0x60, 0x70, 0x80];
        for j in (0..10).rev() {
            let y = yp.wrapping_add(Y[j]);
            cel::set_plain(
                self.game,
                0x52 + j,
                X[j],
                (if y & 0xff00 != 0 { 0xf8 } else { y as u8 }).wrapping_sub(8),
                CH[j],
                0x21,
                2,
            )
        }
        if yp != 30 {
            if yp == 0xffbe {
                self.game.sounds_mut().effect_a = 1
            } else if yp == 14 {
                self.game.change(|data: &mut TitleSword| data.sparkle = 0);
                self.game.look_mut().flashes = 0x20;
                self.game.sounds_mut().effect_a = 0x2c
            }
            self.game.sequence_mut().counter = yp.wrapping_add(16)
        }
        match self.game.shared::<TitleSword>().step >> 1 {
            0 => {
                if self.game.look().flashes == 0 && self.game.sequence().counter == 30 {
                    self.game
                        .change(|data: &mut TitleSword| at::add(&mut data.step, 2));
                }
            }
            1 => {
                const WAIT: [u8; 7] = [4, 4, 6, 6, 6, 4, 4];
                const TILE: [u8; 7] = [0x28, 0x37, 0x27, 0x36, 0x27, 0x37, 0x28];
                if self.game.sequence().timer.to_le_bytes()[0] == 0 {
                    let k = self.game.sequence().timer.to_le_bytes()[1].wrapping_sub(1);
                    at::put_high(k, &mut self.game.sequence_mut().timer);
                    if (k as i8) < 0 {
                        at::put_high(0, &mut self.game.sequence_mut().timer);
                        at::put_low(2, &mut self.game.sequence_mut().timer);
                        self.game
                            .change(|data: &mut TitleSword| at::add(&mut data.step, 2));
                        return;
                    }
                    at::put_low(WAIT[k as usize], &mut self.game.sequence_mut().timer)
                }
                let k = self.game.sequence().timer.to_le_bytes()[1] as usize;
                cel::set_plain(self.game, 0x50, 0x44, 0x43, TILE[k], 0x25, 0)
            }
            2 => {
                const TILE: [u8; 8] = [0x26, 0x20, 0x24, 0x34, 0x25, 0x20, 0x35, 0x20];
                let k = self.game.sequence().timer.to_le_bytes()[1] as usize;
                if k >= 7 {
                    return;
                }
                let y = self
                    .game
                    .shared::<TitleSword>()
                    .place
                    .min(0x4f)
                    .wrapping_add(self.game.sequence().counter as u8)
                    .wrapping_add(0x31);
                cel::set_plain(self.game, 0x50, 0x42, y, TILE[k], 0x23, 0);
                cel::set_plain(
                    self.game,
                    0x51,
                    0x42,
                    y.wrapping_add(8),
                    TILE[k + 1],
                    0x23,
                    0,
                );
                if self.game.sequence().timer.to_le_bytes()[0] == 0 {
                    let p = self.game.shared::<TitleSword>().place.wrapping_add(4);
                    self.game.change(|data: &mut TitleSword| data.place = p);
                    if matches!(p, 4 | 0x48 | 0x4c | 0x58) {
                        self.game.sequence_mut().timer =
                            self.game.sequence().timer.wrapping_add(0x200);
                    }
                }
            }
            _ => {}
        }
    }
}
