//! The three triangles that turn.

use super::*;

impl<R: EndingRuntime> Ending<'_, '_, R> {
    pub fn module19_triforce_room(&mut self) {
        match self.game.scene().substep {
            0 => {
                self.external(EndingCall::LinkResetPropertiesA);
                self.game.hero_mut().moves_towards = 0;
                self.game.sounds_mut().song = 0xf1;
                self.external(EndingCall::ResetTransitionPropsAndAdvanceResetInterface)
            }
            1 => {
                self.external(EndingCall::ConditionalMosaicControl);
                self.external(EndingCall::ApplyPaletteFilterBounce)
            }
            2 => {
                self.external(EndingCall::EnableForceBlank);
                self.external(EndingCall::LoadCreditsSongs);
                self.game.room_mut().number = 0x189;
                self.external(EndingCall::EraseTileMapsNormal);
                self.external(EndingCall::PaletteRevertTranslucencySwap);
                self.external(EndingCall::OverworldEnterSpecialArea);
                self.external(EndingCall::OverworldLoadOverlays2);
                at::count(&mut self.game.scene_mut().substep);
                self.game.scene_mut().module = 25;
                self.game.scene_mut().step = 0
            }
            3 => {
                self.game.look_mut().main_tiles = 36;
                self.game.look_mut().characters = 125;
                self.game.look_mut().more_tiles = 81;
                self.external(EndingCall::InitializeTilesets);
                self.runtime.overworld_load_area_palettes_ex(self.game, 4);
                self.runtime.overworld_load_palettes(self.game, 14, 0);
                self.external(EndingCall::SpecialOverworldCopyPalettesToCache);
                at::count(&mut self.game.scene_mut().substep);
            }
            4 => {
                let s = self.game.scene().substep;
                self.external(EndingCall::Module0802LoadAndAdvance);
                self.game.scene_mut().substep = s + 1;
                self.game.display_mut().brightness = 15;
                self.game.look_mut().countdown = 31;
                self.game.look_mut().target = 0;
                self.game.display_mut().blend_control = 2;
                self.game.display_mut().blend_mode = 50;
                self.game.display_mut().mosaic_level = 240;
                self.game.set_u8(at::FRONT_SCROLL_X + 1, 1);
                self.game.hero_mut().set_y_low(236);
                self.game.hero_mut().set_x_low(120);
                self.game.hero_mut().layer = 2;
                self.game.sounds_mut().song = 32;
                self.game.scene_mut().module = 25;
                self.game.scene_mut().step = 0
            }
            5 => {
                self.game.hero_mut().direction = 8;
                self.game.hero_mut().last_direction = 8;
                self.game.hero_mut().facing = 0;
                if self.game.hero().y_low() < 192 {
                    self.game.hero_mut().direction = 0;
                    self.game.hero_mut().last_direction = 0;
                    self.game.hero_mut().pose_step = 0;
                    at::count(&mut self.game.scene_mut().substep);
                }
            }
            6 => {
                if self.game.look().countdown.to_le_bytes()[0] & 1 == 0
                    && self.game.display().mosaic_level != 0
                {
                    self.add8(at::MOSAIC_LEVEL, 0xf0)
                }
                self.game.display_mut().layer_mode = 9;
                self.game.display_mut().mosaic = self.game.display().mosaic_level | 7;
                self.external(EndingCall::ApplyPaletteFilterBounce)
            }
            7 => {
                self.triforce_room_prep_gfx_slot_for_poly();
                self.game.dialogue_mut().number = 0x173;
                self.external(EndingCall::MainShowTextMessage);
                self.external(EndingCall::RenderText);
                at::put_low(0x80, &mut self.game.sequence_mut().counter);
                self.game.scene_mut().module = 25;
                at::count(&mut self.game.scene_mut().substep);
            }
            8 | 10 => {
                self.advance_polyhedral();
                if self.game.scene().substep == 11 {
                    self.game.sounds_mut().song = 33;
                    self.game.scene_mut().module = 25;
                    self.game.hero_mut().direction = 0;
                    self.game.hero_mut().last_direction = 0;
                    at::count(&mut self.game.scene_mut().step);
                }
            }
            9 => {
                self.advance_polyhedral();
                self.external(EndingCall::RenderText);
                if self.game.scene().step == 0 {
                    self.game.area_mut().load_step = 0;
                    self.game.scene_mut().module = 25;
                    at::count(&mut self.game.scene_mut().substep);
                }
            }
            11 => {
                self.advance_polyhedral();
                self.external(EndingCall::TriforceRoomLinkApproachTriforce);
                if self.game.scene().substep == 12 {
                    self.game.hero_mut().direction = 0;
                    self.game.hero_mut().last_direction = 0
                }
            }
            12 => {
                self.advance_polyhedral();
                if at::count_low_down(&mut self.game.sequence_mut().counter) == 0 {
                    self.external(EndingCall::PaletteAnimGetMasterSword2);
                    at::count(&mut self.game.scene_mut().step);
                }
            }
            13 => {
                self.advance_polyhedral();
                self.external(EndingCall::PaletteFilterBlindingWhiteTriforce);
                if self.game.look().direction.to_le_bytes()[0] == 255 {
                    at::count(&mut self.game.scene_mut().substep);
                }
            }
            14 => {
                if at::count_down(&mut self.game.display_mut().brightness) == 0 {
                    self.game.scene_mut().module = 26;
                    self.game.scene_mut().step = 0;
                    self.game.scene_mut().substep = 0;
                    self.game.display_mut().split_line_flag = 255;
                    self.game.solid_mut().is_shown = 0;
                    self.game.solid_mut().has_changed = 0;
                    self.game.world_state_mut().world = 0
                }
            }
            _ => {}
        }
        self.copy_scroll();
        let s = self.game.scene().substep;
        if !(7..11).contains(&s) {
            self.external(EndingCall::LinkHandleVelocity);
            self.external(EndingCall::LinkHandleMovingAnimationFullLongEntry)
        }
        self.external(EndingCall::LinkCelMain);
    }
    pub fn polyhedral_initialize_thread(&mut self) {
        self.game
            .bytes_mut()
            .fill_field(at::INTRO_DID_RUN_STEP.unbounded(), 256, 0);
        self.game.solid_mut().resume_point = 0x1f31;
        self.game
            .bytes_at_mut(at::POLYHEDRAL_CHANGED + 0x26, 13)
            .copy_from_slice(&[9, 0, 0x1f, 0, 0, 0, 0, 0, 0, 0x30, 0x1d, 0xf8, 9]);
    }
    pub fn load_triforce_sprite_palette(&mut self) {
        self.game.colors_mut().shown[0xd0..][..POLYHEDRAL_PALETTE.len()]
            .copy_from_slice(&POLYHEDRAL_PALETTE);
        at::count(&mut self.game.display_mut().colors_changed);
    }
    pub fn animate_scene_sprite_draw_triangle(&mut self, k: usize) {
        self.draw_triangle(k, false)
    }
    pub(super) fn draw_triangle(&mut self, k: usize, pal4: bool) {
        let base = self.title().next_picture;
        let x = self.title().x.place(k);
        let y = self.title().y.place(k);
        for n in 0..16 {
            let col = if k == 2 { 3 - n % 4 } else { n % 4 };
            let row = n / 4;
            let chr = [
                0x80, 0x82, 0x84, 0x86, 0xa0, 0xa2, 0xa4, 0xa6, 0x88, 0x8a, 0x8c, 0x8e, 0xa8, 0xaa,
                0xac, 0xae,
            ][n];
            let flags = if k == 2 {
                if pal4 { 0x6b } else { 0x5b }
            } else if pal4 {
                0x2b
            } else {
                0x1b
            };
            cel::set_helper0(
                self.game,
                cel::index_of(base) + n,
                x.wrapping_add((col * 16) as u16),
                y.wrapping_add((row * 16) as u16),
                chr,
                flags,
                2,
            )
        }
        self.change_title(|data| data.next_picture = base + 64)
    }
    pub fn animate_scene_sprite_move_triangle(&mut self, k: usize) {
        self.change_title(|data| {
            data.x.go_on(k);
            data.y.go_on(k);
        });
    }
    pub fn initialize_scene_sprite_triforce_room_triangle(&mut self, k: usize) {
        self.change_title(|data| {
            data.x.low[k] = [0x4e, 0x5f, 0x72][k];
            data.x.high[k] = 0;
            data.y.low[k] = 0x9c;
            data.y.high[k] = 0;
            data.x.speed[k] = [254, 0, 2][k];
            data.y.speed[k] = [4, 252, 4][k];
            at::count(&mut data.stages[k]);
        });
    }
    pub fn animate_triforce_room_triangle_handle_contracting(&mut self, k: usize) {
        const X: [u8; 3] = [0x59, 0x5f, 0x67];
        const Y: [u8; 3] = [0x74, 0x68, 0x74];
        self.change_title(|data| {
            for (way, goal) in [(&mut data.x, X[k]), (&mut data.y, Y[k])] {
                way.speed_up(k, if way.low[k] <= goal { 1 } else { 255 });
                way.speed[k] = match way.speed[k] {
                    0x11 => 0x10,
                    0xef => 0xf0,
                    speed => speed,
                };
            }
        });
    }
    pub fn initialize_scene_sprite_credits_triangle(&mut self, k: usize) {
        self.change_title(|data| {
            data.x.low[k] = [0x29, 0x5f, 0x97][k];
            data.x.high[k] = 0;
            data.y.low[k] = [0x70, 0x20, 0x70][k];
            data.y.high[k] = 0;
            at::count(&mut data.stages[k]);
        });
    }
    pub fn animate_scene_sprite_credits_triangle(&mut self, k: usize) {
        self.load_triforce_sprite_palette();
        self.intro_copy_sprite_type4_to_cel(k);
        self.animate_scene_sprite_move_triangle(k);
        if self.game.scene().step != 36 {
            self.change_title(|data| data.states[k] = 0)
        } else if self.title().states[k] != 80 {
            self.change_title(|data| {
                at::count(&mut data.states[k]);
                at::add(&mut data.x.speed[k], [255, 0, 1][k]);
            });
            self.change_title(|data| at::add(&mut data.y.speed[k], [1, 255, 1][k]))
        }
    }
    pub fn triforce_room_prep_gfx_slot_for_poly(&mut self) {
        self.game.look_mut().more_characters = 8;
        self.external(EndingCall::LoadCommonSprites);
        self.intro_init_gfx_helper();
        for k in 0..3 {
            self.change_title(|data| data.stages[k] = 1);
            self.change_title(|data| data.kinds[k] = (4 + k) as u8)
        }
        self.game.display_mut().brightness = 15;
        at::count(&mut self.game.scene_mut().step);
    }
    pub fn credits_initialize_polyhedral(&mut self) {
        self.game.look_mut().more_characters = 8;
        self.external(EndingCall::LoadCommonSprites);
        self.intro_init_gfx_helper();
        self.game.solid_mut().distance = 0;
        for k in 0..3 {
            self.change_title(|data| data.stages[k] = 1);
            self.change_title(|data| data.kinds[k] = 7)
        }
        self.game.display_mut().brightness = 15;
        at::count(&mut self.game.scene_mut().step);
    }
    pub fn advance_polyhedral(&mut self) {
        self.triforce_room_handle_poly();
        self.scene_animate_every_sprite()
    }
    pub fn triforce_room_handle_poly(&mut self) {
        self.game.solid_mut().is_shown = 1;
        self.change_title(|data| data.ends_turn = 1);
        if self.game.solid().is_due != 0 {
            return;
        }
        match self.title().step {
            0 => {
                at::add(&mut self.game.solid_mut().distance, 254);
                if self.game.solid().distance < 2 {
                    self.game.solid_mut().distance = 0;
                    self.change_title(|data| at::count(&mut data.step));
                    at::count(&mut self.game.scene_mut().substep);
                }
                at::add(&mut self.game.solid_mut().turn_b, 2);
                at::add(&mut self.game.solid_mut().turn_a, 1)
            }
            1 => {
                if self.game.scene().substep >= 10 {
                    self.change_title(|data| at::count(&mut data.step));
                    self.change_title(|data| data.y.speed[1] = 5)
                }
                at::add(&mut self.game.solid_mut().turn_b, 2);
                at::add(&mut self.game.solid_mut().turn_a, 1)
            }
            2 => {
                self.change_title(|data| data.wait = 0x1c0);
                let mut finished = false;
                if self.game.solid().distance < 128 {
                    at::count(&mut self.game.solid_mut().distance);
                } else if self.game.solid().turn_b.wrapping_sub(10) & 0x7f >= 92
                    && self.game.solid().turn_a.wrapping_sub(11) >= 220
                {
                    self.game.solid_mut().turn_a = 0;
                    self.game.solid_mut().turn_b = 0;
                    at::count(&mut self.game.scene_mut().substep);
                    self.change_title(|data| at::count(&mut data.step));
                    self.game.sounds_mut().effect_a = 44;
                    self.game.colors_mut().shown[215] = 0x7fff;
                    at::count(&mut self.game.display_mut().colors_changed);
                    self.change_title(|data| data.step_time = 6);
                    finished = true;
                }
                if !finished {
                    at::add(&mut self.game.solid_mut().turn_b, 5);
                    at::add(&mut self.game.solid_mut().turn_a, 3);
                }
            }
            3 => {
                if self.change_title(|data| at::count_down(&mut data.step_time)) == 0 {
                    self.game.colors_mut().shown[215] = POLYHEDRAL_PALETTE[7];
                    at::count(&mut self.game.display_mut().colors_changed);
                    self.change_title(|data| at::count(&mut data.step));
                }
            }
            _ => {}
        }
        self.game.solid_mut().is_due = 1;
        self.change_title(|data| {
            data.ends_turn = 0;
            at::count(&mut data.frame);
        });
    }
    pub fn credits_animate_the_triangles(&mut self) {
        self.change_title(|data| at::count(&mut data.frame));
        self.game.solid_mut().is_shown = 1;
        if self.game.solid().is_due == 0 {
            at::add(&mut self.game.solid_mut().turn_b, 3);
            at::add(&mut self.game.solid_mut().turn_a, 1);
            self.game.solid_mut().is_due = 1
        }
        self.scene_animate_every_sprite()
    }
    pub fn credits_brighten_triangles(&mut self) {
        if self.game.scene().frame & 15 == 0
            && at::count(&mut self.game.display_mut().brightness) == 15
        {
            at::count(&mut self.game.scene_mut().step);
        }
        self.credits_animate_the_triangles()
    }
    pub fn credits_fade_and_disperse_triangles(&mut self) {
        at::count_low_down(&mut self.game.sequence_mut().counter);
        if self.game.sequence().timer.to_le_bytes()[0] == 0 {
            self.external(EndingCall::ApplyPaletteFilterBounce);
            if self.game.look().countdown.to_le_bytes()[0] != 0 {
                self.credits_animate_the_triangles();
                return;
            }
            at::count_low(&mut self.game.sequence_mut().timer);
        }
        if self.game.sequence().counter.to_le_bytes()[0] != 0 {
            self.credits_animate_the_triangles();
            return;
        }
        at::count(&mut self.game.scene_mut().step);
        self.external(EndingCall::PaletteFilterWishPondsInner)
    }
    pub fn crystal_cutscene_initialize_polyhedral(&mut self) {
        self.game.solid_mut().distance = 156;
        self.game.solid_mut().color_mode = 1;
        self.game.solid_mut().is_shown = 1;
        self.game.solid_mut().is_due = 1;
        self.game.solid_mut().x = 32;
        self.game.solid_mut().y = 32;
        at::put_low(32, &mut self.game.solid_mut().depth);
        self.game.solid_mut().shape = 0;
        self.game.solid_mut().turn_a = 16;
        self.game.display_mut().blend_layers = 0;
        self.game.display_mut().visible_layers = 0x16
    }
}
