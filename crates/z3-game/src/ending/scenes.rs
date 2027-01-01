//! The places that the ending looks back on.

use super::*;

impl<R: EndingRuntime> Ending<'_, '_, R> {
    pub fn credits_load_scene_overworld_prep_gfx(&mut self) {
        self.external(EndingCall::EnableForceBlank);
        self.external(EndingCall::EraseTileMapsNormal);
        self.game.display_mut().blend_control = 0x82;
        let k = (self.game.scene().step >> 1) as usize;
        self.game.room_mut().number = ENDING_TAB1[k];
        self.external(if k == 6 || k == 15 {
            EndingCall::OverworldEnterSpecialArea
        } else {
            EndingCall::LoadOverworldFromDungeon
        });
        self.game.sounds_mut().song = 0;
        self.game.sounds_mut().ambient = 0;
        let screen = self.game.area().number.to_le_bytes()[0] & !0x40;
        self.runtime.decompress_animated_overworld_tiles(
            self.game,
            if screen == 3 || screen == 5 || screen == 7 {
                0x58
            } else {
                0x5a
            },
        );
        self.game.look_mut().characters = ENDING_SPRITE_PACK[k];
        self.external(EndingCall::InitializeTilesets);
        self.external(EndingCall::OverworldLoadScreensPaletteSet);
        let bg = self
            .runtime
            .get_overworld_bg_palette(self.game.area().number.to_le_bytes()[0]);
        self.runtime
            .overworld_load_palettes(self.game, bg, ENDING_SPRITE_PAL[k]);
        self.game.look_mut().hud_colors = 1;
        self.external(EndingCall::PaletteLoadHud);
        if self.game.scene().step == 0 {
            self.external(EndingCall::TransferFontToCanvas)
        }
        self.external(EndingCall::OverworldLoadPalettesInner);
        self.external(EndingCall::OverworldSetFixedColAndScroll);
        if self.game.area().number.to_le_bytes()[0] >= 128 {
            self.external(EndingCall::PaletteSetOwBgColor)
        }
        self.game.display_mut().layer_mode = 9;
        at::count(&mut self.game.scene_mut().substep);
    }

    pub fn credits_load_scene_overworld_overlay(&mut self) {
        self.external(EndingCall::OverworldLoadOverlays2);
        self.game.sounds_mut().song = 0;
        self.game.sounds_mut().ambient = 0;
        at::count_down(&mut self.game.scene_mut().step);
        at::count(&mut self.game.scene_mut().substep);
    }

    pub fn credits_load_scene_overworld_load_map(&mut self) {
        self.external(EndingCall::OverworldLoadAndBuildScreen);
        self.credits_prep_and_load_sprites();
        self.game.sequence_mut().counter = 0;
        self.game.scene_mut().substep = 0;
    }

    pub fn credits_load_cool_background(&mut self) {
        self.game.look_mut().main_tiles = 33;
        self.game.look_mut().more_tiles = 59;
        self.game.look_mut().characters = 45;
        self.external(EndingCall::InitializeTilesets);
        at::put_low(0x5b, &mut self.game.area_mut().number);
        let bg = self.runtime.get_overworld_bg_palette(0x5b);
        self.runtime.overworld_load_palettes(self.game, bg, 0x13);
        self.game.look_mut().lower_colors = 3;
        self.external(EndingCall::PaletteLoadOwbg2);
        self.external(EndingCall::OverworldCopyPalettesToCache);
        self.external(EndingCall::OverworldLoadOverlays2);
        self.game.camera_mut().front_y = 0;
        self.game.camera_mut().front_x = 0;
        at::count_down(&mut self.game.scene_mut().step);
    }

    pub fn credits_load_scene_dungeon(&mut self) {
        self.external(EndingCall::EnableForceBlank);
        self.external(EndingCall::EraseTileMapsNormal);
        let k = (self.game.scene().step >> 1) as usize;
        self.game.area_mut().entrance = ENDING_TAB1[k];
        self.external(EndingCall::DungeonLoadEntrance);
        self.game.room_mut().lit_torches = 0;
        self.game.room_mut().needs_lamp = 0;
        self.external(EndingCall::DungeonLoadAndDrawRoom);
        let anim = self
            .runtime
            .dungeon_animated_tile_for_theme(self.game.look().main_tiles);
        self.runtime
            .decompress_animated_dungeon_tiles(self.game, anim);
        self.game.look_mut().characters = ENDING_SPRITE_PACK[k];
        let (p5, p6) = self
            .runtime
            .dungeon_palette_info(ENDING_SPRITE_PAL[k] & 0x3f);
        self.game.look_mut().character_colors_5 = p5;
        self.game.look_mut().character_colors_6 = p6;
        self.game.look_mut().more_characters = 10;
        self.external(EndingCall::InitializeTilesets);
        self.game.look_mut().character_colors_6_indoors = 10;
        self.external(EndingCall::DungeonLoadPalettes);
        self.game.display_mut().layer_mode = 9;
        self.game.sequence_mut().counter = 0;
        self.game.display_mut().brightness = 0;
        at::count(&mut self.game.scene_mut().step);
        self.credits_prep_and_load_sprites();
    }

    pub fn credits_load_next_scene_overworld(&mut self) {
        match self.game.scene().substep {
            0 => self.credits_load_scene_overworld_prep_gfx(),
            1 => self.credits_load_scene_overworld_overlay(),
            2 => self.credits_load_scene_overworld_load_map(),
            _ => {}
        }
        self.credits_add_ending_sequence_text();
    }

    pub fn credits_load_next_scene_dungeon(&mut self) {
        self.credits_load_scene_dungeon();
        self.credits_add_ending_sequence_text();
    }
    pub fn scene_animate_every_sprite(&mut self) {
        self.change_title(|data| data.next_picture = 0x800);
        for k in (0..8).rev() {
            self.intro_anim_one_obj(k)
        }
    }
    pub fn animate_scene_sprite_add_objects_to_cel_buffer(
        &mut self,
        k: usize,
        entries: &[IntroSpriteEnt],
    ) {
        let x = self.title().x.place(k);
        let y = self.title().y.place(k);
        let allocation = self.title().next_picture;
        let base = cel::index_of(allocation);
        for (i, e) in entries.iter().enumerate() {
            cel::set_helper0(
                self.game,
                base + i,
                x.wrapping_add_signed(e.x as i16),
                y.wrapping_add_signed(e.y as i16),
                e.charnum,
                e.flags,
                e.ext,
            );
        }
        self.change_title(|data| data.next_picture = allocation + entries.len() as u16 * 4);
    }
    pub fn credits_scroll_scene_overworld(&mut self) {
        for k in (0..16).rev() {
            if self.game.sprite(k).main_delay() != 0 {
                self.dec8_sprite(SpriteField::MainDelay, k);
            }
        }
        let i = (self.game.scene().step >> 1) as usize;
        self.game.hero_mut().step_x = 0;
        self.game.hero_mut().step_y = 0;
        let r = self.game.sequence().counter;
        if r >= 0x40 && r & 1 == 0 {
            if self.game.camera().back_y != ENDING_TARGET_Y[i] {
                self.game.hero_mut().step_y = ENDING_Y_VEL[i]
            }
            if self.game.camera().back_x != ENDING_TARGET_X[i] {
                self.game.hero_mut().step_x = ENDING_X_VEL[i]
            }
        }
        self.credits_operate_scrolling_and_tile_map();
        self.credits_handle_scene_fade()
    }
    pub fn credits_scroll_scene_dungeon(&mut self) {
        for k in (0..16).rev() {
            if self.game.sprite(k).main_delay() != 0 {
                self.dec8_sprite(SpriteField::MainDelay, k);
            }
        }
        let i = (self.game.scene().step >> 1) as usize;
        let r = self.game.sequence().counter;
        if r >= 0x40 && r & 1 == 0 {
            if self.game.camera().back_y != ENDING_TARGET_Y[i] {
                self.game.camera_mut().back_y = self
                    .game
                    .camera()
                    .back_y
                    .wrapping_add_signed(ENDING_Y_VEL[i] as i16)
            }
            if self.game.camera().back_x != ENDING_TARGET_X[i] {
                self.game.camera_mut().back_x = self
                    .game
                    .camera()
                    .back_x
                    .wrapping_add_signed(ENDING_X_VEL[i] as i16)
            }
        }
        self.credits_handle_scene_fade()
    }
    pub fn credits_handle_scene_fade(&mut self) {
        const LIMIT: [u16; 16] = [
            0x300, 0x280, 0x250, 0x2e0, 0x280, 0x250, 0x2c0, 0x2c0, 0x250, 0x250, 0x280, 0x250,
            0x480, 0x400, 0x250, 0x500,
        ];
        self.credits_draw_scene_sprites();
        let k = (self.game.scene().step >> 1) as usize;
        let r = self.game.sequence().counter;
        if r >= LIMIT[k] {
            if r & 1 == 0 && at::count_down(&mut self.game.display_mut().brightness) == 0 {
                at::count(&mut self.game.scene_mut().step);
            } else {
                self.game.sequence_mut().counter = r.wrapping_add(1)
            }
        } else {
            if r & 1 == 0 && self.game.display().brightness != 15 {
                at::count(&mut self.game.display_mut().brightness);
            }
            self.game.sequence_mut().counter = r.wrapping_add(1)
        }
        self.copy_scroll()
    }
    pub(super) fn credits_draw_scene_sprites(&mut self) {
        let scene = (self.game.scene().step >> 1) as usize;
        let frame = self.game.scene().frame;
        let r = self.game.sequence().counter;
        match scene {
            0 => {
                const F: [u8; 12] = [
                    0x3b, 0x31, 0x3d, 0x3f, 0x39, 0x3b, 0x37, 0x3d, 0x39, 0x37, 0x37, 0x39,
                ];
                const N: [u8; 12] = [6, 3, 2, 2, 2, 2, 2, 2, 6, 6, 6, 6];
                const J: [u8; 12] = [
                    0x1e, 0x20, 0x22, 0x22, 0x22, 0x22, 0x22, 0x22, 0x16, 0x16, 0x16, 0x16,
                ];
                for k in (0..12).rev() {
                    self.game.set_sprite_cel_flags(
                        k,
                        F[k] | if (2..=7).contains(&k) {
                            frame << 2 & 0x40
                        } else {
                            0
                        },
                    );
                    self.credits_sprite_draw_single(k, N[k], J[k]);
                }
            }
            1 => {
                self.credits_sprite_draw_single(0, 3, 12);
                self.credits_sprite_draw_draw_shadow(0);
                self.game.set_sprite_kind(1, 0x73);
                self.game.set_sprite_cel_flags(1, 0x27);
                self.game.set_sprite_scratch_e(1, 2);
                self.credits_sprite_draw_preexisting_sprite_draw(1, 16)
            }
            2 => {
                at::put_low(
                    [0x20, 0x40][(frame >> 2 & 1) as usize],
                    &mut self.game.motion_mut().bird_picture,
                );
                let k = 6;
                let j = (self.game.sprite(k).velocity_x() >> 7) as usize;
                self.game.set_sprite_cel_flags(
                    k,
                    (self
                        .game
                        .sprite(k)
                        .velocity_x()
                        .wrapping_add([16u8, 240][j])
                        >> 1
                        & 0x40)
                        | 0x32,
                );
                self.credits_sprite_draw_single(k, 2, 0x24);
                self.credits_sprite_draw_circling_birds(k);
                let k = 5;
                self.game.set_sprite_cel_flags(k, 0x31);
                if self.game.sprite(k).main_delay() == 0 {
                    let j = self.game.sprite(k).scratch_a();
                    self.game.set_sprite_scratch_a(k, j ^ 1);
                    self.game.set_sprite_main_delay(k, [0x30, 0x10][j as usize]);
                    self.game
                        .set_sprite_graphics(k, self.game.sprite(k).graphics().wrapping_add(1) & 3)
                }
                self.credits_sprite_draw_single(k, 2, 0x26);
                for k in (0..5).rev() {
                    if frame & 15 == 0 {
                        self.game
                            .set_sprite_graphics(k, self.game.sprite(k).graphics() ^ 1)
                    }
                    self.game.set_sprite_cel_flags(k, 0x31);
                    self.credits_sprite_draw_single(k, 3, [0x28, 0x2a, 0x2c, 0x2e, 0x2c][k]);
                    self.end_sequence_draw_shadow2(k)
                }
            }
            3 => {
                const G: [u8; 4] = [1, 2, 3, 2];
                for k in 0..5 {
                    if k < 2 {
                        self.game.set_sprite_kind(k, 1);
                        self.game.set_sprite_cel_flags(k, 0xb);
                        self.credits_sprite_draw_set_shadow_prop(k, 2);
                        self.game.set_sprite_z(k, 48);
                        self.game.set_sprite_graphics(
                            k,
                            G[((frame.wrapping_add(if k != 0 { 0x5f } else { 0x7d })) >> 2 & 3)
                                as usize],
                        );
                        self.credits_sprite_draw_circling_birds(k);
                        self.credits_sprite_draw_preexisting_sprite_draw(k, 12)
                    } else {
                        self.credits_sprite_draw_preexisting_sprite_draw(k, 16)
                    }
                }
                self.credits_sprite_draw_single(5, 2, 0x38);
                self.ending_func2(5, 0x30);
                self.credits_sprite_draw_single(6, 3, 0x3a)
            }
            4 => {
                const V: [i8; 10] = [0, -12, -16, -12, 0, 12, 16, 12, 0, -12];
                const DV: [u8; 24] = [
                    0x3b, 0x14, 0x1e, 0x1d, 0x2c, 0x2b, 0x42, 0x20, 0x27, 0x28, 0x2e, 0x38, 0x3a,
                    0x4c, 0x32, 0x44, 0x2e, 0x2f, 0x1e, 0x28, 0x47, 0x35, 0x32, 0x30,
                ];
                self.game.set_sprite_cel_flags(2, 0x35);
                self.credits_sprite_draw_single(2, 1, 0x3c);
                for k in (0..2).rev() {
                    self.game.set_sprite_cel_flags(
                        k,
                        (self.game.sprite(k).velocity_x().wrapping_sub(1) >> 1 & 0x40) ^ 0x71,
                    );
                    self.game.set_sprite_graphics(k, frame >> 3 & 1);
                    if r >= [0x20, 0][k] && self.game.sprite(k).main_delay() == 0 {
                        let a = DV[self.game.sprite(k).scratch_a() as usize];
                        self.game.set_sprite_main_delay(k, a & 0xf8);
                        self.game
                            .sprite_mut(k)
                            .set_signed_field(SpriteField::VelocityY, V[(a & 7) as usize + 2]);
                        self.game
                            .sprite_mut(k)
                            .set_signed_field(SpriteField::VelocityX, V[(a & 7) as usize]);
                        self.inc8_sprite(SpriteField::ScratchA, k);
                    }
                    self.credits_sprite_draw_single(k, 2, [0x30, 0x32][k]);
                    self.end_sequence_draw_shadow2(k);
                    self.runtime.sprite_move_xy(self.game, k)
                }
            }
            5 => {
                if r == 0x200 {
                    self.game.sounds_mut().effect_a = 1
                } else if r == 0x208 {
                    self.game.sounds_mut().effect_a = 0x2c
                }
                if r.wrapping_sub(0x208) < 0x30 {
                    self.credits_sprite_draw_add_sparkle(2, 10, r.wrapping_sub(0x208) as u8)
                }
                let j = if r >= 0x200 {
                    self.game.set_sprite_graphics(3, 1);
                    1
                } else {
                    self.game.sprite(3).graphics()
                };
                self.game.set_sprite_cel_flags(3, 0x31);
                self.credits_sprite_draw_single(3, 4, 8);
                self.end_sequence_draw_shadow2(3);
                self.game.set_sprite_graphics(2, j);
                self.game.drawing_mut().sword_picture = 0;
                self.game.drawing_mut().shield_picture = [0, 4][j as usize];
                self.game.set_sprite_cel_flags(2, 0x30);
                self.game.drawing_mut().hero_picture = [0xa, 0x224][j as usize];
                self.credits_sprite_draw_single(2, 5, [10, 14][j as usize]);
                self.end_sequence_draw_shadow2(2)
            }
            6 => {
                let idx = ENDING_SPRITES_IDX[scene] as usize;
                let n = ENDING_SPRITES_IDX[scene + 1] as usize - idx;
                for k in (0..n).rev() {
                    self.game.cast_mut().slot = k as u8;
                    self.game.set_sprite_kind(k, [0x52, 0x55, 0x55][k]);
                    self.runtime
                        .cel_allocate_region_a(self.game, [0x20, 8, 8][k]);
                    self.game.set_sprite_ai_state(k, [3, 1, 1][k]);
                    let j = if r >= 0x26f { k + 3 } else { k };
                    if r == 0x26f {
                        self.game.sounds_mut().effect_b = 0x21
                    }
                    self.game.set_sprite_graphics(k, [0, 5, 5, 1, 6, 6][j]);
                    self.game.set_sprite_cel_flags(k, 0x33);
                    self.runtime.sprite_get_16_bit_coords(self.game, k);
                    self.runtime.sprite_active_main(self.game, k)
                }
            }
            7 => {
                let k = 1;
                self.credits_sprite_draw_set_shadow_prop(k, 2);
                self.game.set_sprite_kind(k, 0xe9);
                self.runtime.cel_allocate_region_a(self.game, 12);
                self.game.set_sprite_cel_flags(k, 0x37);
                self.runtime.sprite_get_16_bit_coords(self.game, k);
                if frame & 15 == 0 {
                    self.game
                        .set_sprite_graphics(k, self.game.sprite(k).graphics() ^ 1)
                }
                self.runtime.sprite_active_main(self.game, k);
                if r >= 0x180 {
                    self.game.set_sprite_velocity_y(k, 4);
                    if self.game.sprite(k).y_low() != 0x7c {
                        self.runtime.sprite_move_xy(self.game, k)
                    }
                }
                let k = 0;
                self.game.set_sprite_kind(k, 0x36);
                self.runtime.cel_allocate_region_a(self.game, 0x18);
                self.game.set_sprite_cel_flags(k, 0x39);
                self.runtime.sprite_get_16_bit_coords(self.game, k);
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_main_delay(k, 4);
                    self.game.set_sprite_graphics(
                        k,
                        self.game
                            .sprite(k)
                            .graphics()
                            .wrapping_add(if r >> 9 & 1 != 0 { 255 } else { 1 })
                            & 7,
                    )
                }
                self.runtime.sprite_active_main(self.game, k)
            }
            8 => {
                self.game.set_sprite_kind(0, 0x2c);
                self.runtime.cel_allocate_region_a(self.game, 0x2c);
                self.game.set_sprite_cel_flags(0, 0x3b);
                self.runtime.sprite_get_16_bit_coords(self.game, 0);
                self.game
                    .set_sprite_graphics(0, if r < 0x1c0 { (r >> 5 & 1) as u8 } else { 2 });
                self.runtime.sprite_active_main(self.game, 0)
            }
            9 => {
                for k in 0..5 {
                    if self.game.sprite(k).main_delay() == 0 {
                        self.game.set_sprite_main_delay(k, 96);
                        self.game.set_sprite_state(k, 96);
                        self.game.set_sprite_velocity_x(k, 0);
                        self.game.set_sprite_x_low(k, 238);
                        self.game.set_sprite_x_high(k, 4);
                        self.game.set_sprite_y_low(k, 24);
                        self.game.set_sprite_y_high(k, 11)
                    }
                    if self.game.sprite(k).state() != 0 {
                        self.game
                            .sprite_mut(k)
                            .set_signed_field(SpriteField::VelocityY, -8);
                        self.runtime.sprite_move_xy(self.game, k);
                        if frame & 1 == 0 {
                            self.add8_sprite(
                                SpriteField::VelocityX,
                                k,
                                if ((frame >> 5) ^ k as u8) & 1 != 0 {
                                    255
                                } else {
                                    1
                                },
                            )
                        }
                        self.credits_sprite_draw_single(k, 1, 0x10)
                    }
                }
                for k in 5..7 {
                    if self.game.sprite(k).main_delay() == 0 {
                        let a = self.game.sprite(k).scratch_a() as usize;
                        self.game.set_sprite_main_delay(
                            k,
                            if k == 5 {
                                [16, 14, 16, 18][a]
                            } else {
                                [20, 48, 20, 20][a]
                            },
                        );
                        self.game.set_sprite_scratch_a(k, (a as u8 + 1) & 3);
                        self.game
                            .set_sprite_graphics(k, self.game.sprite(k).graphics() ^ 1)
                    }
                    if k == 5 {
                        self.game.set_sprite_cel_flags(k, 0x31);
                        self.credits_sprite_draw_preexisting_sprite_draw(k, 16)
                    } else {
                        self.credits_sprite_draw_single(k, 2, 0x12)
                    }
                }
                for k in 7..11 {
                    self.game.set_sprite_cel_flags(k, [55, 55, 59, 61][k - 7]);
                    self.game.set_sprite_scratch_d(k, [0, 1, 0, 1][k - 7]);
                    self.credits_sprite_draw_activate_and_run_sprite(k, [8, 8, 12, 12][k - 7])
                }
            }
            10 => {
                let k = 5;
                self.runtime.sprite_get_16_bit_coords(self.game, k);
                if self.game.sprite(k).pause() == 0 {
                    let rx = (self.runtime.random_number(self.game) & 7) as usize;
                    let ry = (self.runtime.random_number(self.game) & 7) as usize;
                    let xb = self
                        .game
                        .sprite(k)
                        .x_low()
                        .wrapping_add([0, 4, 8, 12, 16, 20, 24, 0][rx]);
                    let yb = self
                        .game
                        .sprite(k)
                        .y_low()
                        .wrapping_add([0, 8, 16, 24, 32, 40, 4, 36][ry]);
                    self.credits_sprite_draw_add_sparkle(3, xb, yb)
                }
                for k in 3..5 {
                    if self.game.sprite(k).aux1_delay() != 0 {
                        self.dec8_sprite(SpriteField::Aux1Delay, k);
                    }
                    self.game.set_sprite_kind(k, 0xe3);
                    self.credits_sprite_draw_set_shadow_prop(k, 1);
                    self.credits_sprite_draw_activate_and_run_sprite(k, 8)
                }
                self.game.set_sprite_kind(5, 0x72);
                self.game.set_sprite_cel_flags(5, 0x3b);
                self.game.set_sprite_state(5, 9);
                self.game.set_sprite_scratch_b(5, 9);
                self.credits_sprite_draw_preexisting_sprite_draw(5, 0x30)
            }
            11 => {
                if r >= 0x170 {
                    for k in 4..6 {
                        self.credits_sprite_draw_single(k, 1, 0x3e)
                    }
                    self.game.set_sprite_cel_flags(0, 0x39);
                    if r < 0x1c0 {
                        self.game.set_sprite_graphics(0, 2)
                    } else if self.game.sprite(0).main_delay() == 0 {
                        self.game.set_sprite_main_delay(0, 0x20);
                        self.game
                            .set_sprite_graphics(0, (self.game.sprite(0).graphics() ^ 1) & 1)
                    }
                    self.credits_sprite_draw_single(0, 4, 6)
                } else {
                    const G: [u8; 16] = [1, 1, 2, 2, 1, 1, 1, 1, 2, 2, 2, 2, 0, 0, 0, 0];
                    for k in 0..2 {
                        self.game.set_sprite_kind(k, 0x1a);
                        self.game.set_sprite_cel_flags(k, 0x39);
                        self.credits_sprite_draw_set_shadow_prop(k, 2);
                        self.credits_sprite_draw_activate_and_run_sprite(k, 12);
                        if self.game.sprite(k).scratch_b() == 15
                            && self.game.sprite(k).scratch_a() == 4
                        {
                            self.game.set_sprite_main_delay(k + 2, 15)
                        }
                        let j = self.game.sprite(k + 2).main_delay();
                        if j != 0 {
                            self.game.set_sprite_cel_flags(k + 2, 2);
                            self.game.set_sprite_graphics(k + 2, G[j as usize]);
                            self.credits_sprite_draw_single(k + 2, 2, 0x36)
                        }
                    }
                }
            }
            12 => {
                let k = 6;
                self.game.set_sprite_graphics(k, frame & 1);
                if frame & 1 == 0 {
                    self.add8_sprite(
                        SpriteField::VelocityX,
                        k,
                        if (self.game.sprite(k).x_low().wrapping_sub(0x80) as i8) < 0 {
                            1
                        } else {
                            255
                        },
                    );
                    self.add8_sprite(
                        SpriteField::VelocityY,
                        k,
                        if (self.game.sprite(k).y_low().wrapping_sub(0xb0) as i8) < 0 {
                            1
                        } else {
                            255
                        },
                    );
                    self.runtime.sprite_move_xy(self.game, k)
                }
                self.game
                    .set_sprite_cel_flags(k, (self.game.sprite(k).velocity_x() >> 1 & 0x40) ^ 0x7e);
                self.game.set_sprite_flags2(k, 1);
                self.game.set_sprite_flags3(k, 0x30);
                self.game.set_sprite_z(k, 16);
                self.credits_sprite_draw_preexisting_sprite_draw(k, 8);
                self.game.set_sprite_cel_flags(5, 0x37);
                self.credits_sprite_draw_set_shadow_prop(5, 2);
                for (k, a) in [(5, 12), (4, 8), (3, 8)] {
                    self.credits_sprite_draw_activate_and_run_sprite(k, a)
                }
                for k in (0..3).rev() {
                    self.credits_sprite_draw_single(k, [3, 3, 8][k], (k * 2) as u8);
                    if k == 0 {
                        self.ending_func2(k, 0x30)
                    } else if k == 2 {
                        self.game.set_sprite_graphics(k, frame >> 3 & 1)
                    } else {
                        const Z: [u8; 15] = [2, 4, 5, 6, 6, 7, 7, 7, 7, 6, 6, 5, 4, 2, 0];
                        let j = (frame & 0x1f) as usize;
                        if j < 15 {
                            self.game.set_sprite_z(k, Z[j])
                        }
                        self.game.set_sprite_graphics(k, if j < 15 { 1 } else { 0 });
                        self.credits_sprite_draw_draw_shadow(k)
                    }
                }
            }
            13 => {
                if r == 0x200 {
                    self.game
                        .sprite_mut(0)
                        .set_signed_field(SpriteField::VelocityX, -4)
                }
                self.game.set_sprite_graphics(0, frame >> 4 & 1);
                if self.game.sprite(0).x_low() == 56 {
                    self.game.set_sprite_velocity_x(0, 0);
                    self.add8_sprite(SpriteField::Graphics, 0, 2)
                }
                self.credits_sprite_draw_single(0, 3, 0x34);
                self.runtime.sprite_move_xy(self.game, 0)
            }
            14 => {
                for k in (1..7).rev() {
                    if k >= 5 {
                        self.game.set_sprite_kind(k, 0);
                        self.credits_sprite_draw_set_shadow_prop(k, 1);
                        self.game
                            .set_sprite_graphics(k, (frame.wrapping_add(0x4a) & 8) >> 3);
                        self.game.set_sprite_z(k, 32);
                        self.credits_sprite_draw_circling_birds(k);
                        self.game.set_sprite_cel_flags(
                            k,
                            (self.game.sprite(k).velocity_x() >> 1 & 0x40) ^ 0xf,
                        );
                        self.credits_sprite_draw_preexisting_sprite_draw(k, 8)
                    } else {
                        self.game.set_sprite_kind(k, 0xd);
                        if k == 1 {
                            self.game.set_sprite_head_direction(k, 0xd)
                        }
                        self.credits_sprite_draw_set_shadow_prop(k, 3);
                        self.game.set_sprite_cel_flags(k, 0x2b);
                        let mut a = self.game.sprite(k).main_delay();
                        if a == 0 {
                            a = 0xc0;
                            self.game.set_sprite_main_delay(k, a)
                        }
                        a >>= 1;
                        if a == 0 {
                            self.game.set_sprite_velocity_y(k, 0);
                            self.game.set_sprite_velocity_x(k, 0)
                        } else if a < [2, 8, 32, 32, 8][k] && frame & 3 == 0 {
                            let mut v = self.game.sprite(k).velocity_y();
                            if v != 0 {
                                v = v.wrapping_sub(1);
                                self.game.set_sprite_velocity_y(k, v);
                                let mut x = v.wrapping_sub(4);
                                if k < 3 {
                                    x = 0u8.wrapping_sub(x)
                                }
                                self.game.set_sprite_velocity_x(k, x)
                            }
                        }
                        self.runtime.sprite_move_xy(self.game, k);
                        self.game
                            .set_sprite_graphics(k, [0, 1, 0, 2][(frame >> 3 & 3) as usize]);
                        self.credits_sprite_draw_preexisting_sprite_draw(k, 16)
                    }
                }
                self.credits_sprite_draw_single(0, 3, 0x18);
                self.ending_func2(0, 0x20)
            }
            15 => {
                let j = (self.runtime.generated_end_sequence_15(frame) & 3) as usize;
                self.credits_sprite_draw_add_sparkle(
                    2,
                    [0x76, 0x73, 0x71, 0x78][j],
                    [0x8b, 0x83, 0x8d, 0x85][j],
                );
                self.game.set_sprite_kind(2, 0x62);
                self.game.set_sprite_cel_flags(2, 0x39);
                self.credits_sprite_draw_preexisting_sprite_draw(2, 0x18);
                for (j, k) in [(1usize, 3usize), (0, 4)] {
                    if self.game.sprite(k).aux1_delay() != 0 {
                        self.dec8_sprite(SpriteField::Aux1Delay, k);
                    }
                    self.game.set_sprite_cel_flags(
                        k,
                        (self.game.sprite(k).velocity_x() >> 1 & 0x40)
                            ^ [0x61, 0x61, 0x3b, 0x39][j],
                    );
                    if self.game.sprite(k).main_delay() == 0 {
                        self.game.set_sprite_main_delay(k, 128);
                        self.game.set_sprite_scratch_a(k, 0)
                    }
                    if self.game.sprite(k).scratch_a() == 0 {
                        self.game.set_sprite_graphics(k, (frame >> 2 & 1) + 2);
                        self.credits_sprite_draw_move_squirrel(k)
                    } else if self.game.sprite(k).aux1_delay() == 0 {
                        if self.game.sprite(k).scratch_b() == 8 {
                            self.game.set_sprite_scratch_b(k, 0)
                        }
                        self.game.set_sprite_aux1_delay(
                            k,
                            [6, 6, 6, 6, 6, 6, 10, 8]
                                [(self.game.sprite(k).scratch_b() & 7) as usize],
                        );
                        self.game
                            .set_sprite_graphics(k, (self.game.sprite(k).graphics() & 1) ^ 1);
                        self.inc8_sprite(SpriteField::ScratchB, k);
                    }
                    self.credits_sprite_draw_single(k, 1, 20);
                    self.end_sequence_draw_shadow2(k)
                }
                self.credits_sprite_draw_walk_link_away_from_pedestal(5)
            }
            _ => {}
        }
    }
    pub fn credits_handle_camera_scroll_control(&mut self) {
        self.scroll_axis(
            self.game.hero().step_y,
            at::BACK_SCROLL_Y,
            at::OVERWORLD_UNK1,
            at::OVERWORLD_UNK1_NEG,
            at::FRONT_SCROLL_Y,
            at::FRONT_SCROLL_Y_FRACTION,
            8,
            4,
            true,
        );
        self.scroll_axis(
            self.game.hero().step_x,
            at::BACK_SCROLL_X,
            at::OVERWORLD_UNK3,
            at::OVERWORLD_UNK3_NEG,
            at::FRONT_SCROLL_X,
            at::FRONT_SCROLL_X_FRACTION,
            2,
            1,
            false,
        );
        let oi = self.game.area().overlay.to_le_bytes()[0];
        if oi == 0x9c {
            let t = (u32::from(self.game.camera().front_y) << 16
                | u32::from(self.game.camera().front_y_fraction))
            .wrapping_sub(0x2000);
            self.game.camera_mut().front_y_fraction = t as u16;
            self.game.camera_mut().front_y =
                ((t >> 16) as u16).wrapping_add(self.game.camera().last_steps());
            self.game.camera_mut().front_x = self.game.camera().back_x
        } else if oi == 0x97 || oi == 0x9d {
            for (a, s) in [
                (at::FRONT_SCROLL_Y, at::FRONT_SCROLL_Y_FRACTION),
                (at::FRONT_SCROLL_X, at::FRONT_SCROLL_X_FRACTION),
            ] {
                let t = (u32::from(self.game.get_u16(a)) << 16 | u32::from(self.game.get_u16(s)))
                    .wrapping_add(0x2000);
                self.game.set_u16(s, t as u16);
                self.game.set_u16(a, (t >> 16) as u16)
            }
        }
        if self.game.room().number == 0x181 {
            self.game.camera_mut().front_y = self.game.camera().back_y | 0x100;
            self.game.camera_mut().front_x = self.game.camera().back_x
        }
    }
    // Kept scalar to mirror the two C branches and make each memory alias auditable.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn scroll_axis(
        &mut self,
        vel: i8,
        bg2: Field,
        pos: Field,
        neg: Field,
        bg1: Field,
        sub: Field,
        negbit: u16,
        posbit: u16,
        vertical: bool,
    ) {
        if vel == 0 {
            return;
        }
        self.game
            .set_u16(bg2, self.game.get_u16(bg2).wrapping_add_signed(vel as i16));
        let (w, other) = if vel < 0 { (pos, neg) } else { (neg, pos) };
        let n = self.game.get_u16(w).wrapping_add(vel.unsigned_abs() as u16);
        let n2 = if (n.wrapping_sub(0x10) as i16) >= 0 {
            self.game.area_mut().scrolls_towards |= if vel < 0 { negbit } else { posbit };
            n - 0x10
        } else {
            n
        };
        self.game.set_u16(w, n2);
        self.game.set_u16(other, 0u16.wrapping_sub(n2));
        let rv = vel as i16 as u16;
        if vertical {
            self.game.camera_mut().last_step = rv.to_le_bytes();
        } else {
            crate::overworld::note_step_across(self.game, rv);
        }
        let oi = self.game.area().overlay.to_le_bytes()[0];
        if oi == 0x97 || oi == 0x9d {
            return;
        }
        let quarter = if vertical {
            oi == 0xb5 || oi == 0xbe
        } else {
            oi == 0x95 || oi == 0x9e
        };
        let (sh, sp) = if quarter {
            (2, (rv & 3) << 14)
        } else {
            (1, (rv & 1) << 15)
        };
        let hi = ((rv >> sh) | if rv >> (sh + 12) != 0 { 0xf000 } else { 0 }) as u32;
        let t = (u32::from(self.game.get_u16(bg1)) << 16 | u32::from(self.game.get_u16(sub)))
            .wrapping_add((hi << 16) | u32::from(sp));
        self.game.set_u16(sub, t as u16);
        self.game.set_u16(bg1, (t >> 16) as u16)
    }
    pub fn ending_func2(&mut self, k: usize, ain: u8) {
        const D: [u8; 27] = [
            10, 10, 10, 10, 20, 8, 8, 0, 255, 12, 12, 12, 12, 12, 12, 30, 8, 4, 4, 4, 0, 0, 255,
            255, 144, 4, 0,
        ];
        const G: [i8; 28] = [
            0, 0, 1, 0, 1, 0, 2, 3, 0, 2, 0, 1, 0, 1, 0, 1, 2, 3, 4, 5, 6, 3, 0, -1, -1, -1, 2, 3,
        ];
        self.game.set_sprite_cel_flags(k, ain);
        self.end_sequence_draw_shadow2(k);
        let mut j = self.game.sprite(k).scratch_a();
        if self.game.sprite(k).main_delay() == 0 {
            j = j.wrapping_add(1);
            if j == 8 {
                j = 6
            } else if j == 22 {
                j = 21
            } else if j == 28 {
                j = 27
            }
            self.game.set_sprite_scratch_a(k, j);
            self.game.set_sprite_main_delay(k, D[j as usize - 1])
        }
        let a = G[j as usize] as u8;
        self.game.set_sprite_graphics(
            k,
            if a == 255 {
                self.game.scene().frame >> 3 & 1
            } else {
                a
            },
        );
        if (j < 5 || (10..15).contains(&j)) && self.game.scene().frame & 1 == 0 {
            self.inc8_sprite(SpriteField::YLow, k);
        }
    }
    pub fn credits_sprite_draw_set_shadow_prop(&mut self, k: usize, a: u8) {
        self.game.set_sprite_flags2(k, a);
        self.game.set_sprite_flags3(k, 16)
    }
    pub fn credits_sprite_draw_draw_shadow(&mut self, k: usize) {
        self.game.set_sprite_cel_flags(k, 0x30);
        self.credits_sprite_draw_set_shadow_prop(k, 0);
        self.runtime.cel_allocate_region_a(self.game, 4);
        self.runtime.sprite_draw_shadow(self.game, k)
    }
    pub fn end_sequence_draw_shadow2(&mut self, k: usize) {
        self.credits_sprite_draw_set_shadow_prop(k, 0);
        self.runtime.cel_allocate_region_a(self.game, 4);
        self.runtime.sprite_draw_shadow(self.game, k)
    }
    pub fn credits_sprite_draw_add_sparkle(&mut self, count: usize, xb: u8, yb: u8) {
        const D: [u8; 6] = [32, 4, 4, 4, 5, 6];
        self.game.set_sprite_scratch_c(0, count as u8);
        for k in 0..count {
            let mut j = self.game.sprite(k).graphics();
            if self.game.sprite(k).main_delay() == 0 {
                j = j.wrapping_add(1);
                if j >= 6 {
                    self.game.set_sprite_x_low(k, xb);
                    self.game.set_sprite_y_low(k, yb);
                    j = 0
                }
                self.game.set_sprite_graphics(k, j);
                self.game.set_sprite_main_delay(k, D[j as usize])
            }
            if j != 0 {
                self.credits_sprite_draw_single(k, 1, 0x1c)
            }
        }
    }
    pub fn credits_sprite_draw_single(&mut self, k: usize, a: u8, j: u8) {
        self.runtime
            .cel_allocate_region_a(self.game, a.wrapping_mul(4));
        self.runtime.sprite_get_16_bit_coords(self.game, k);
        self.runtime.sprite_draw_multiple(
            self.game,
            k,
            draw_multiple_data(j >> 1, a, self.game.sprite(k).graphics()),
        )
    }
    pub fn credits_sprite_draw_move_squirrel(&mut self, k: usize) {
        if self.game.sprite(k).main_delay() < 64 {
            self.game
                .set_sprite_scratch_c(k, self.game.sprite(k).scratch_c().wrapping_add(1) & 3);
            self.inc8_sprite(SpriteField::ScratchA, k);
        } else {
            let j = (self.game.sprite(k).scratch_c() & 3) as usize;
            self.game
                .sprite_mut(k)
                .set_signed_field(SpriteField::VelocityX, [32, 24, -32, -24][j]);
            self.game
                .sprite_mut(k)
                .set_signed_field(SpriteField::VelocityY, [8, -8, -8, 8][j]);
            self.runtime.sprite_move_xy(self.game, k)
        }
    }
    pub fn credits_sprite_draw_circling_birds(&mut self, k: usize) {
        let j = (self.game.sprite(k).scratch_d() & 1) as usize;
        self.add8_sprite(SpriteField::VelocityX, k, if j != 0 { 255 } else { 1 });
        if self.game.sprite(k).velocity_x() == [0x20, 0xe0][j] {
            self.inc8_sprite(SpriteField::ScratchD, k);
        }
        if self.game.scene().frame & 1 == 0 {
            let j = (self.game.sprite(k).head_direction() & 1) as usize;
            self.add8_sprite(SpriteField::VelocityY, k, if j != 0 { 255 } else { 1 });
            if self.game.sprite(k).velocity_y() == [0x10, 0xf0][j] {
                self.inc8_sprite(SpriteField::HeadDirection, k);
            }
        }
        self.runtime.sprite_move_xy(self.game, k)
    }
    pub fn credits_sprite_draw_activate_and_run_sprite(&mut self, k: usize, bytes: u8) {
        self.game.cast_mut().slot = k as u8;
        self.runtime.cel_allocate_region_a(self.game, bytes);
        self.runtime.sprite_get_16_bit_coords(self.game, k);
        let saved = self.game.scene().step;
        self.game.scene_mut().step = 0;
        self.game.set_sprite_state(k, 9);
        self.runtime.sprite_active_main(self.game, k);
        self.game.scene_mut().step = saved;
    }
    pub fn credits_sprite_draw_preexisting_sprite_draw(&mut self, k: usize, bytes: u8) {
        self.runtime.cel_allocate_region_a(self.game, bytes);
        self.game.cast_mut().slot = k as u8;
        self.runtime.sprite_get_16_bit_coords(self.game, k);
        self.runtime.sprite_active_main(self.game, k);
    }
    pub fn credits_sprite_draw_walk_link_away_from_pedestal(&mut self, k: usize) {
        const TRANSFER: [u16; 8] = [0x16c, 0x16e, 0x170, 0x172, 0x16c, 0x174, 0x176, 0x178];
        if self.game.sprite(k).main_delay() == 0 {
            self.game
                .set_sprite_graphics(k, self.game.sprite(k).graphics().wrapping_add(1) & 7);
            self.game.set_sprite_main_delay(k, 4);
        }
        self.game.drawing_mut().hero_picture = TRANSFER[self.game.sprite(k).graphics() as usize];
        self.game.set_sprite_cel_flags(k, 32);
        self.credits_sprite_draw_single(k, 2, 26);
        self.end_sequence_draw_shadow2(k);
        self.runtime.sprite_move_xy(self.game, k);
    }
    pub fn end_sequence_32(&mut self) {
        self.external(EndingCall::EnableForceBlank);
        self.external(EndingCall::EraseTileMapsTriforce);
        self.external(EndingCall::TransferFontToCanvas);
        self.credits_load_cool_background();
        self.credits_initialize_polyhedral();
        self.game.display_mut().brightness = 128;
        self.game.look_mut().palette_target = 0x200;
        self.game.look_mut().hud_colors = 1;
        self.external(EndingCall::PaletteLoadHud);
        at::count(&mut self.game.display_mut().colors_changed);
        self.game.history_mut().deaths[4] = 0;
        let ds = self.game.history().recent_deaths;
        self.game.history_mut().deaths[13] = self.game.history().deaths[13].wrapping_add(ds);
        let mut sum = 0u16;
        for i in 0..14 {
            sum = sum.wrapping_add(self.game.history().deaths[i]);
        }
        self.game.history_mut().all_deaths = sum;
        self.game.history_mut().recent_deaths = 0;
        let health = self.runtime.health_after_death(self.game);
        self.game.set_amount(Amount::Health, health);
        self.game.world_state_mut().world = 0x40;
        self.runtime.save_game_file(self.game);
        self.game.colors_mut().set(38, 0);
        self.game.colors_mut().set(0, 0);
        self.game.display_mut().visible_layers = 0x16;
        self.game.display_mut().blend_layers = 0;
        self.game.sequence_mut().counter = 0x6800;
        self.game.sequence_mut().timer = 0;
        self.game.change(|data: &mut DeathList| data.palace = 0);
        self.game.camera_mut().back_y = (-0x48i16) as u16;
        self.game.camera_mut().back_x = 0x90;
        self.game.camera_mut().text_y = 0;
        self.game.camera_mut().text_x = 0;
        self.credits_add_next_attribution();
        self.game.sounds_mut().song = 0x22;
        self.game.display_mut().blend_control = 0;
        self.game.display_mut().blend_mode = 162;
        self.runtime
            .set_layer_map(Layer::Back, LayerMap::large(0x1000));
        self.game.display_mut().tint_red = 0x3f;
        self.game.set_u8(at::TINT_RED + 1, 0x5f);
        self.game.set_u8(at::TINT_RED + 2, 0x9f);
        self.game.scene_mut().substep = 64;
        self.game.display_mut().brightness = 0;
        self.runtime.credits_raster_setup(self.game);
        self.game.display_mut().raster_effects = 0x80;
        self.copy_scroll();
    }
}
