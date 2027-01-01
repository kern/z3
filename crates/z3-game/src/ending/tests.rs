use super::*;
use z3_engine::drawing::solid::Solid;

struct Rt;
impl EndingRuntime for Rt {}
#[test]
fn typed_overworld_scene_calls_preserve_order_and_immediate_ram_effects() {
    struct Spy(Vec<(EndingCall, u8)>);
    impl EndingRuntime for Spy {
        fn call(&mut self, call: EndingCall, game: &mut Game<'_>) {
            self.0.push((call, game.display().blend_control));
            if matches!(
                call,
                EndingCall::LoadOverworldFromDungeon | EndingCall::OverworldEnterSpecialArea
            ) {
                // Later palette routing must observe the area loaded by
                // this call in the same scene, before it advances.
                at::put_low(128, &mut game.area_mut().number);
            }
        }
    }
    for (submodule, load) in [
        (0, EndingCall::LoadOverworldFromDungeon),
        (12, EndingCall::OverworldEnterSpecialArea),
        (30, EndingCall::OverworldEnterSpecialArea),
    ] {
        let mut bytes = crate::new_memory();
        let mut game = Game::new(&mut bytes);
        game.scene_mut().step = submodule;
        let mut spy = Spy(Vec::new());
        Ending {
            game: &mut game,
            runtime: &mut spy,
        }
        .credits_load_scene_overworld_prep_gfx();
        let mut expected = vec![
            (EndingCall::EnableForceBlank, 0),
            (EndingCall::EraseTileMapsNormal, 0),
            (load, 0x82),
            (EndingCall::InitializeTilesets, 0x82),
            (EndingCall::OverworldLoadScreensPaletteSet, 0x82),
            (EndingCall::PaletteLoadHud, 0x82),
        ];
        if submodule == 0 {
            expected.push((EndingCall::TransferFontToCanvas, 0x82));
        }
        expected.extend([
            (EndingCall::OverworldLoadPalettesInner, 0x82),
            (EndingCall::OverworldSetFixedColAndScroll, 0x82),
            (EndingCall::PaletteSetOwBgColor, 0x82),
        ]);
        assert_eq!(spy.0, expected);
        assert_eq!(game.scene().substep, 1);
    }
}

#[test]
fn credits_dungeon_scene_sets_which_entrance_word() {
    let mut b = crate::new_memory();
    let mut game = Game::new(&mut b);
    let mut rt = Rt;
    game.scene_mut().step = 2;
    game.set_u16(at::LINK_TRANSFER_VAR2 + 0x2, 0x1234);
    Ending {
        game: &mut game,
        runtime: &mut rt,
    }
    .credits_load_scene_dungeon();
    assert_eq!(game.area().entrance, ENDING_TAB1[1]);
    assert_eq!(game.get_u16(at::LINK_TRANSFER_VAR2 + 0x2), 0x1234);
}
#[test]
fn credits_dungeon_sprites_leave_room_origin_scratch() {
    let mut b = crate::new_memory();
    let mut game = Game::new(&mut b);
    let mut rt = Rt;
    game.scene_mut().step = 2;
    game.room_mut().shown = 0x12;
    Ending {
        game: &mut game,
        runtime: &mut rt,
    }
    .credits_prep_and_load_sprites();
    assert_eq!(game.cast().room_x_high, 4);
    assert_eq!(game.cast().room_y_high, 2);
}
#[test]
fn credits_preexisting_sprite_sets_current_object_index() {
    let mut b = crate::new_memory();
    let mut game = Game::new(&mut b);
    let mut rt = Rt;
    Ending {
        game: &mut game,
        runtime: &mut rt,
    }
    .credits_sprite_draw_preexisting_sprite_draw(1, 16);
    assert_eq!(game.cast().slot, 1);
}
#[test]
fn credits_birds_request_canvas_transfer_at_flag_travel_bird() {
    let mut b = crate::new_memory();
    let mut game = Game::new(&mut b);
    let mut rt = Rt;
    game.scene_mut().step = 5;
    Ending {
        game: &mut game,
        runtime: &mut rt,
    }
    .credits_draw_scene_sprites();
    assert_eq!(game.motion().bird_picture.to_le_bytes()[0], 0x20);
    assert_eq!(game.ancilla(0).floor2(), 0);
}
#[test]
fn credits_blacksmith_scene_sets_link_transfer_controls() {
    let mut b = crate::new_memory();
    let mut game = Game::new(&mut b);
    let mut rt = Rt;
    game.scene_mut().step = 11;
    game.drawing_mut().sword_picture = 3;
    game.drawing_mut().shield_picture = 2;
    Ending {
        game: &mut game,
        runtime: &mut rt,
    }
    .credits_draw_scene_sprites();
    assert_eq!(game.drawing().sword_picture, 0);
    assert_eq!(game.drawing().shield_picture, 0);
}
#[test]
fn credits_overworld_overlay_clears_ambient_sound() {
    let mut b = crate::new_memory();
    let mut game = Game::new(&mut b);
    let mut rt = Rt;
    game.scene_mut().step = 12;
    game.sounds_mut().ambient = 0x15;
    Ending {
        game: &mut game,
        runtime: &mut rt,
    }
    .credits_load_scene_overworld_overlay();
    assert_eq!(game.sounds().ambient, 0);
}
#[test]
fn credits_scene_six_updates_current_object_for_each_sprite() {
    let mut b = crate::new_memory();
    let mut game = Game::new(&mut b);
    let mut rt = Rt;
    game.scene_mut().step = 13;
    game.cast_mut().slot = 4;
    Ending {
        game: &mut game,
        runtime: &mut rt,
    }
    .credits_draw_scene_sprites();
    assert_eq!(game.cast().slot, 0);
}
#[test]
fn credits_scene_seven_allocates_and_prepares_both_sprites() {
    struct Spy(Vec<(u8, usize)>);
    impl EndingRuntime for Spy {
        fn cel_allocate_region_a(&mut self, _: &mut Game<'_>, bytes: u8) {
            self.0.push((0, usize::from(bytes)));
        }
        fn sprite_get_16_bit_coords(&mut self, _: &mut Game<'_>, k: usize) {
            self.0.push((1, k));
        }
        fn sprite_active_main(&mut self, _: &mut Game<'_>, k: usize) {
            self.0.push((2, k));
        }
    }
    let mut b = crate::new_memory();
    let mut game = Game::new(&mut b);
    game.scene_mut().step = 15;
    let mut spy = Spy(Vec::new());
    Ending {
        game: &mut game,
        runtime: &mut spy,
    }
    .credits_draw_scene_sprites();
    assert_eq!(spy.0, [(0, 12), (1, 1), (2, 1), (0, 24), (1, 0), (2, 0)]);
}
#[test]
fn credits_scene_twelve_sets_sixth_sprite_shadow_flags() {
    let mut b = crate::new_memory();
    let mut game = Game::new(&mut b);
    let mut rt = Rt;
    game.scene_mut().step = 25;
    Ending {
        game: &mut game,
        runtime: &mut rt,
    }
    .credits_draw_scene_sprites();
    assert_eq!(game.sprite(5).flags2(), 2);
    assert_eq!(game.sprite(6).flags3(), 0x30);
    assert_eq!(game.sprite(5).cel_flags(), 0x37);
}
#[test]
fn triangle_motion_sign_extends_nibbles() {
    let mut b = crate::new_memory();
    let mut game = Game::new(&mut b);
    let mut rt = Rt;
    game.change(|data: &mut Title| {
        data.x.low[0] = 0;
        data.x.speed[0] = 0xff;
    });
    {
        let mut e = Ending {
            game: &mut game,
            runtime: &mut rt,
        };
        e.animate_scene_sprite_move_triangle(0)
    }
    assert_eq!(game.shared::<Title>().x.low[0], 0xff);
    assert_eq!(game.shared::<Title>().x.fraction[0], 0xf0);
    assert_eq!(game.shared::<Title>().x.high[0], 0xff)
}
#[test]
fn contraction_clamps_at_signed_nibble_limits() {
    let mut b = crate::new_memory();
    let mut game = Game::new(&mut b);
    let mut rt = Rt;
    game.change(|data: &mut Title| {
        data.x.low[0] = 0;
        data.x.speed[0] = 0x10;
    });
    {
        let mut e = Ending {
            game: &mut game,
            runtime: &mut rt,
        };
        e.animate_triforce_room_triangle_handle_contracting(0)
    }
    assert_eq!(game.shared::<Title>().x.speed[0], 0x10);
    game.change(|data: &mut Title| {
        data.x.low[0] = 0xff;
        data.x.speed[0] = 0xf0;
    });
    {
        let mut e = Ending {
            game: &mut game,
            runtime: &mut rt,
        };
        e.animate_triforce_room_triangle_handle_contracting(0)
    }
    assert_eq!(game.shared::<Title>().x.speed[0], 0xf0)
}
#[test]
fn poly_thread_init_matches_memory_image() {
    let mut b = crate::filled_memory(0xaa);
    let mut game = Game::new(&mut b);
    let mut rt = Rt;
    {
        let mut e = Ending {
            game: &mut game,
            runtime: &mut rt,
        };
        e.polyhedral_initialize_thread()
    }
    assert_eq!(
        game.bytes_at(at::POLYHEDRAL_CHANGED + 0x26, 13),
        &[9, 0, 0x1f, 0, 0, 0, 0, 0, 0, 0x30, 0x1d, 0xf8, 9]
    );
    let expected = Solid {
        is_shown: 0xaa,
        resume_point: 0x1f31,
        time: 0xaa,
        // The last picture stays.
        picture: game.solid().picture,
        ..Solid::default()
    };
    assert_eq!(*game.solid(), expected);
    assert!(expected.picture.iter().all(|dots| *dots == 0xaaaa));
}
#[test]
fn fade_uses_wrapping_countdown() {
    let mut b = crate::new_memory();
    let mut game = Game::new(&mut b);
    let mut rt = Rt;
    game.scene_mut().substep = 1;
    game.display_mut().tint_red = 0x3f;
    {
        let mut e = Ending {
            game: &mut game,
            runtime: &mut rt,
        };
        e.credits_fade_out_fixed_col()
    }
    assert_eq!(game.scene().substep, 16);
    assert_eq!(game.display().tint_red, 0x3e)
}
#[test]
fn all_credit_draw_tables_have_exact_c_lengths() {
    let expected = [
        12, 6, 16, 12, 8, 10, 3, 10, 1, 4, 4, 6, 21, 16, 6, 6, 3, 2, 2, 8, 6, 6, 6, 6, 4, 4, 12, 6,
        8, 3, 1, 1,
    ];
    for (i, &len) in expected.iter().enumerate() {
        assert_eq!(DMD_OFFSETS[i + 1] - DMD_OFFSETS[i], len, "table {i}");
    }
    assert_eq!(DMD.len(), 219);
    assert_eq!(DMD[0], dmd(0, -8, 0x072a, 2));
    assert_eq!(DMD[218], dmd(0, 0, 0x8060, 2));
}
#[test]
fn draw_table_frame_selection_matches_pointer_arithmetic() {
    assert_eq!(draw_multiple_data(1, 3, 1), &DMD[15..18]);
    assert_eq!(draw_multiple_data(31, 1, 0), &DMD[218..219]);
}
