use super::*;
use crate::game::Game;
use crate::game_state::GameState;

#[derive(Default)]
struct Runtime {
    projected_from: Option<(u16, u16, u8, u8)>,
    damages: Vec<(usize, u8)>,
    swim_checks: usize,
    interactions: Vec<&'static str>,
    refunds: Vec<u8>,
    decoded_graphics: Vec<u8>,
    map_updates: usize,
    dungeon_probes: Vec<(u8, u16, u16)>,
    transit_at: Option<(u16, u16)>,
}

impl AncillaRuntime for Runtime {
    fn sprite_project_speed_towards_link(
        &mut self,
        game: &mut Game<'_>,
        k: usize,
        velocity: u8,
    ) -> ProjectSpeed {
        self.projected_from = Some((
            u16::from_le_bytes([game.sprite(k).x_low(), game.sprite(k).x_high()]),
            u16::from_le_bytes([game.sprite(k).y_low(), game.sprite(k).y_high()]),
            game.sprite(k).z(),
            velocity,
        ));
        ProjectSpeed {
            x: 0x22,
            y: 0xdd,
            xdiff: 1,
            ydiff: 2,
        }
    }

    fn check_damage_to_sprite_preset(&mut self, _game: &mut Game<'_>, sprite: usize, damage: u8) {
        self.damages.push((sprite, damage));
    }

    fn check_ability_to_swim(&mut self, _game: &mut Game<'_>) {
        self.swim_checks += 1;
    }

    fn terminate_sparkle_objects(&mut self, game: &mut Game<'_>) {
        self.interactions.push("Ancilla_TerminateSparkleObjects");
        for slot in 0..5 {
            if matches!(
                game.ancilla(slot).kind(),
                0x2a | 0x2b | 0x30 | 0x31 | 0x18 | 0x19 | 0x0c
            ) {
                game.set_ancilla_kind(slot, 0);
            }
        }
    }

    fn player_tile_detect_nearby(&mut self, _game: &mut Game<'_>) {
        self.interactions.push("Player_TileDetectNearby");
    }

    fn refund_magic(&mut self, _game: &mut Game<'_>, amount: u8) {
        self.refunds.push(amount);
    }

    fn decode_animated_sprite_tile(&mut self, _game: &mut Game<'_>, graphics: u8) {
        self.decoded_graphics.push(graphics);
    }

    fn overworld_do_map_update_32x32_b(&mut self, _game: &mut Game<'_>) {
        self.map_updates += 1;
    }

    fn dungeon_tile_attribute(
        &mut self,
        _game: &mut Game<'_>,
        floor: u8,
        x: u16,
        y: u16,
    ) -> (u8, u16) {
        self.dungeon_probes.push((floor, x, y));
        (
            if self.transit_at == Some((x, y)) {
                0xb6
            } else {
                0
            },
            x,
        )
    }
}

fn fixture(f: impl FnOnce(&mut Ancilla<'_, '_, Runtime>)) {
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    game.drawing_mut().cursor = 0x800;
    let mut runtime = Runtime::default();
    f(&mut Ancilla {
        game: &mut game,
        runtime: &mut runtime,
    });
}

#[test]
fn somaria_empty_check_preserves_group_scan_quirk() {
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    let mut runtime = Runtime::default();
    for i in 0..4 {
        cel::set_plain(&mut game, i, 0, 0xf0, 0, 0, 0);
    }
    let ctx = Ancilla {
        game: &mut game,
        runtime: &mut runtime,
    };
    assert!(somarian_block_check_empty(&ctx, 0));
    cel::set_plain(ctx.game, 0, 0, 10, 0, 0, 0);
    assert!(!somarian_block_check_empty(&ctx, 0));
    for i in 0..4 {
        cel::set_size(ctx.game, i, 1);
    }
    assert!(somarian_block_check_empty(&ctx, 0));
}

#[test]
fn bomb_projection_restores_sprite_zero_after_callback() {
    fixture(|ctx| {
        ctx.game.set_u8(at::SPRITE_X_LO, 0x34);
        ctx.game.set_u8(at::SPRITE_X_HI, 0x12);
        ctx.game.set_u8(at::SPRITE_Y_LO, 0x78);
        ctx.game.set_u8(at::SPRITE_Y_HI, 0x56);
        ctx.game.set_u8(at::SPRITE_Z, 9);
        let speed = ctx.bomb_project_speed_towards_player(7, 0xabcd, 0xef01, 64);
        assert_eq!(speed.x, 0x22);
        assert_eq!(ctx.runtime.projected_from, Some((0xabcd, 0xef01, 0, 64)));
        assert_eq!(ctx.game.get_u8(at::SPRITE_X_LO), 0x34);
        assert_eq!(ctx.game.get_u8(at::SPRITE_X_HI), 0x12);
        assert_eq!(ctx.game.get_u8(at::SPRITE_Y_LO), 0x78);
        assert_eq!(ctx.game.get_u8(at::SPRITE_Y_HI), 0x56);
        assert_eq!(ctx.game.get_u8(at::SPRITE_Z), 9);
    });
}

#[test]
fn dash_dust_uses_facing_offsets_and_initializes_lifetime() {
    fixture(|ctx| {
        ctx.game.hero_mut().x = 0x1000;
        ctx.game.hero_mut().y = 0x2000;
        ctx.game.hero_mut().facing = 4;
        let k = ctx.add_dashing_dust_ex(0x1e, 1, 1).unwrap();
        assert_eq!(k, 4);
        assert_eq!(ctx.get_x(k), 0x1006);
        assert_eq!(ctx.get_y(k), 0x2010);
        assert_eq!(ctx.step(k), 1);
        assert_eq!(ctx.game.ancilla(k).timer(), 3);
    });
}

#[test]
fn spin_draw_skips_ff_entries_without_consuming_cel() {
    fixture(|ctx| {
        ctx.set_xy(0, 0x1010, 0x2020);
        ctx.game.camera_mut().back_x = 0x1000;
        ctx.game.camera_mut().back_y = 0x2000;
        ctx.game.set_ancilla_item_to_link(0, 1);
        ctx.spin_spark_draw(0, -1);
        assert_eq!(cel::read(ctx.game, 0).charnum, 0x92);
        assert_eq!(cel::read(ctx.game, 1).charnum, 0);
    });
}

#[test]
fn upgraded_bow_remaps_arrow_damage_and_marks_d7_sprite() {
    fixture(|ctx| {
        struct Held;
        impl crate::quest::Quest for Held {
            fn name(&self) -> &'static str {
                "held"
            }
            fn character_rules(&self, kind: u8) -> crate::characters::CharacterRules {
                crate::characters::CharacterRules {
                    held_by_best_arrows: kind == 0xd7,
                    ..crate::characters::CharacterRules::ORDINARY
                }
            }
        }
        ctx.game
            .bytes_mut()
            .set_quest(crate::quest::ActiveQuest::new(&Held));
        ctx.game.pack_mut().bow = 3;
        ctx.game.set_sprite_kind(6, 0xd7);
        ctx.check_damage_to_sprite_aggressive(6, 0);
        assert_eq!(ctx.game.sprite(6).aux4_delay(), 32);
        assert_eq!(ctx.runtime.damages, vec![(6, 9)]);
    });
}

#[test]
fn fire_rod_creation_uses_initial_probe_then_facing_velocity() {
    fixture(|ctx| {
        ctx.game.hero_mut().x = 0x100;
        ctx.game.hero_mut().y = 0x100;
        ctx.game.camera_mut().back_x = 0x80;
        ctx.game.camera_mut().back_y = 0x80;
        ctx.game.hero_mut().facing = 0;
        let k = ctx.add_fire_rod_shot(2, 9).unwrap();
        assert_eq!(k, 4);
        assert_eq!(ctx.get_x(k), 0x100);
        assert_eq!(ctx.get_y(k), 0xf8);
        assert_eq!(ctx.game.ancilla(k).x_velocity(), 0);
        assert_eq!(ctx.game.ancilla(k).y_velocity(), (-64_i8) as u8);
        assert_eq!(ctx.game.ancilla(k).timer(), 3);
    });
}

#[test]
fn ice_rod_creation_preserves_directional_offsets_and_state() {
    fixture(|ctx| {
        ctx.game.hero_mut().x = 0x180;
        ctx.game.hero_mut().y = 0x190;
        ctx.game.camera_mut().back_x = 0x100;
        ctx.game.camera_mut().back_y = 0x100;
        ctx.game.hero_mut().facing = 4;
        let k = ctx.add_ice_rod_shot(2, 1).unwrap();
        assert_eq!(ctx.get_x(k), 0x16c);
        assert_eq!(ctx.get_y(k), 0x198);
        assert_eq!(ctx.direction(k), 2);
        assert_eq!(ctx.game.ancilla(k).x_velocity(), (-48_i8) as u8);
        assert_eq!(ctx.game.ancilla(k).y_velocity(), 0);
        assert_eq!(ctx.item_to_link(k), 0xff);
    });
}

#[test]
fn splash_preserves_inverted_result_and_indoor_floor_side_effect() {
    fixture(|ctx| {
        ctx.game.hero_mut().x = 0x100;
        ctx.game.hero_mut().y = 0x200;
        ctx.game.scene_mut().indoors = 1;
        ctx.game.hero_mut().in_deep_water = 0;
        ctx.game.hero_mut().layer = 1;
        assert!(!ctx.add_splash(0x17, 4));
        assert_eq!(ctx.get_x(4), 0xf5);
        assert_eq!(ctx.get_y(4), 0x208);
        assert_eq!(ctx.game.hero().layer, 0);
    });
}

#[test]
fn boomerang_constructor_preserves_clear_path_uint8_result() {
    fixture(|ctx| {
        ctx.game.hero_mut().x = 0x180;
        ctx.game.hero_mut().y = 0x190;
        ctx.game.pack_mut().boomerang = 1;
        ctx.game.hero_mut().facing = 0;
        assert_eq!(ctx.add_boomerang(5, 4), 0xff);
        assert_eq!(ctx.get_x(4), 0x176);
        assert_eq!(ctx.get_y(4), 0x18e);
        assert_eq!(ctx.game.ancilla(4).y_velocity(), (-32_i8) as u8);
        assert_eq!(ctx.game.hero().boomerang_is_out, 1);
    });
}

#[test]
fn blast_wall_constructor_initializes_paired_explosions() {
    fixture(|ctx| {
        ctx.game
            .put(|blast: &mut WallBlast| &mut blast.center_y, 0x500);
        ctx.game
            .put(|blast: &mut WallBlast| &mut blast.center_x, 0x600);
        ctx.game
            .put(|blast: &mut WallBlast| &mut blast.direction, 0);
        ctx.add_blast_wall();
        assert_eq!(ctx.kind(0), 0x33);
        assert_eq!(ctx.kind(1), 0x33);
        assert_eq!(ctx.game.shared::<WallBlast>().center_y, 0x4f0);
        assert_eq!(ctx.game.shared::<WallBlast>().y[0], 0x500);
        assert_eq!(ctx.game.shared::<WallBlast>().x[0], 0x610);
        assert_eq!(ctx.game.shared::<WallBlast>().frames[0], 1);
        assert_eq!(ctx.game.shared::<WallBlast>().delays[0], 3);
    });
}

#[test]
fn somaria_block_spawns_quad_in_descending_free_slots() {
    fixture(|ctx| {
        ctx.set_xy(5, 0x180, 0x190);
        ctx.game.set_ancilla_floor(5, 1);
        ctx.game.camera_mut().back_x = 0x100;
        ctx.game.camera_mut().back_y = 0x100;
        ctx.somaria_block_spawn_bullets(5);
        for k in 1..=4 {
            assert_eq!(ctx.kind(k), 1);
            assert_eq!(ctx.step(k), 4);
            assert_eq!(ctx.floor(k), 1);
        }
        assert_eq!(ctx.direction(4), 3);
        assert_eq!(ctx.direction(1), 0);
        assert_eq!(ctx.game.cast().counter, 0xff);
    });
}

#[test]
fn radial_projection_preserves_c_rounding_and_quadrant_bits() {
    assert_eq!(
        Ancilla::<Runtime>::radial_projection(0, 40),
        super::super::AncillaRadialProjection {
            r0: 40,
            r2: 1,
            r4: 0,
            r6: 0
        }
    );
    assert_eq!(
        Ancilla::<Runtime>::radial_projection(16, 40),
        super::super::AncillaRadialProjection {
            r0: 0,
            r2: 0,
            r4: 40,
            r6: 0
        }
    );
    assert_eq!(
        Ancilla::<Runtime>::radial_projection(48, 40),
        super::super::AncillaRadialProjection {
            r0: 0,
            r2: 1,
            r4: 40,
            r6: 1
        }
    );
}

#[test]
fn ether_orbit_updates_workspace_angles_without_treating_them_as_pool_slots() {
    fixture(|ctx| {
        ctx.set_kind(2, 0x18);
        ctx.set_step(2, 4);
        ctx.set_aux_timer(2, 2);
        ctx.set_item_to_link(2, 0);
        ctx.set_x_velocity(2, 0x44);
        ctx.game.put(|ring: &mut Ring| &mut ring.radius, 40);
        ctx.game
            .put(|lightning: &mut Lightning| &mut lightning.time, 10);
        ctx.game.cast_mut().damage_classes.fill([0xa5; 16]);
        for i in 0..8 {
            ctx.game
                .put(|ring: &mut Ring| &mut ring.angles[i], 0x3f - i as u8);
        }
        ctx.ether_spell(2);
        assert_eq!(
            ctx.game.shared::<Ring>().angles,
            [0, 63, 62, 61, 60, 59, 58, 57]
        );
        assert_eq!(ctx.x_velocity(2), 0x44);
        assert_eq!(ctx.game.cast().damage_classes.0, [[0xa5; 16]; 256]);
    });
}

#[test]
fn ether_expansion_updates_slot_velocity_without_writing_low_memory_scratch() {
    fixture(|ctx| {
        ctx.set_kind(2, 0x18);
        ctx.set_step(2, 5);
        ctx.set_aux_timer(2, 2);
        ctx.set_item_to_link(2, 0);
        ctx.set_x_velocity(2, 0x78);
        ctx.game.put(|ring: &mut Ring| &mut ring.radius, 40);
        let scratch = ctx.game.work().second as u8;
        ctx.ether_spell(2);
        assert_eq!(ctx.x_velocity(2), 0x7f);
        assert_eq!((ctx.game.work().second as u8), scratch);
        assert_eq!(ctx.game.shared::<Ring>().angles, [0; 8]);
    });
}

#[test]
fn receive_item_draw_uses_dynamic_palette_for_negative_table_entry() {
    fixture(|ctx| {
        ctx.game.set_ancilla_item_to_link(0, 1);
        ctx.game.set_ancilla_arr4(0, 5);
        let end = ctx.receive_item_draw(0, 0x20, 0x30);
        assert_eq!(end, 2);
        let top = cel::read(ctx.game, 0);
        let bottom = cel::read(ctx.game, 1);
        assert_eq!((top.charnum, top.flags), (0x24, 0x3a));
        assert_eq!((bottom.charnum, bottom.flags), (0x34, 0x3a));
    });
}

#[test]
fn somaria_constructor_initializes_every_parallel_state_array() {
    fixture(|ctx| {
        ctx.game.hero_mut().x = 0x120;
        ctx.game.hero_mut().y = 0x180;
        ctx.game.hero_mut().facing = 4;

        let k = ctx.ancilla_add_somaria_block(0x2c, 1).unwrap();

        assert_eq!(ctx.kind(k), 0x2c);
        assert_eq!((ctx.get_x(k), ctx.get_y(k)), (0x118, 0x191));
        assert_eq!(ctx.direction(k), 2);
        assert_eq!(ctx.game.ancilla(k).state_g(), 12);
        assert_eq!(ctx.game.ancilla(k).timer(), 18);
        assert_eq!(ctx.game.ancilla(k).state_s(), 9);
        assert_eq!(ctx.game.sounds().effect_b & 0x3f, 0x2a);
    });
}

#[test]
fn ether_sound_preserves_the_other_sound_effect_channel() {
    fixture(|ctx| {
        ctx.game.sounds_mut().effect_a = 0x82;
        assert!(ctx.add_ether_spell(0x18, 4).is_some());
        assert_eq!(ctx.game.sounds().effect_a, 0x82);
        assert_eq!(ctx.game.sounds().effect_b & 0x3f, 0x26);
    });
}
