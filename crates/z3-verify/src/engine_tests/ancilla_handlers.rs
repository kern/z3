use crate::mapping::OriginalImage;
use z3_engine::drawing::cel;
use z3_engine::effects::ancilla::{Ancilla, AncillaRuntime, ProjectSpeed};
use z3_engine::fields::{self as at};
use z3_engine::game::Game;
use z3_engine::game_state::GameState;
use z3_engine::state::shared::{Earthquake, Ring};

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
fn beam_hit_expires_when_timer_reaches_zero() {
    let mut bytes = GameState::default();
    let mut game = Game::new(&mut bytes);
    let mut runtime = Runtime::default();
    let mut ctx = Ancilla {
        game: &mut game,
        runtime: &mut runtime,
    };
    ctx.write(at::ANCILLA_TYPE + 0, 4);
    ctx.dispatch(4, 0);
    assert_eq!(ctx.kind(0), 0);
}

#[test]
fn boomerang_screen_edge_short_circuits_step_decrement() {
    fixture(|ctx| {
        ctx.write(at::ANCILLA_TYPE + 0, 5);
        ctx.game.set_ancilla_aux_timer(0, 1);
        ctx.game.set_ancilla_step(0, 7);
        ctx.game.hero_mut().hookshot_effect = 1;
        ctx.set_xy(0, 0x200, 0x80);
        ctx.boomerang(0);
        assert_eq!(ctx.item_to_link(0), 1);
        assert_eq!(ctx.step(0), 7);
    });
}

#[test]
fn jump_splash_runs_swim_recovery_on_terminal_velocity() {
    fixture(|ctx| {
        ctx.write(at::ANCILLA_TYPE + 0, 0x15);
        ctx.game.set_ancilla_item_to_link(0, 1);
        ctx.game.set_ancilla_y_velocity(0, 232);
        ctx.game.hero_mut().looks_like_bunny = 1;
        ctx.game.hero_mut().in_deep_water = 1;
        ctx.jump_splash(0);
        assert_eq!(ctx.kind(0), 0);
        assert_eq!(ctx.runtime.swim_checks, 1);
    });
}

#[test]
fn ether_step_two_transitions_to_radial_spin() {
    fixture(|ctx| {
        ctx.write(at::ANCILLA_TYPE + 0, 0x18);
        ctx.game.set_ancilla_step(0, 2);
        ctx.game.set_ancilla_item_to_link(0, 1);
        ctx.game.set_ancilla_aux_timer(0, 0);
        ctx.game.set_ancilla_x_velocity(0, 1);
        ctx.game.put(|ring: &mut Ring| &mut ring.radius, 40);
        for i in 0..8 {
            ctx.game
                .put(|ring: &mut Ring| &mut ring.angles[i], (i * 8) as u8);
        }
        ctx.ether_spell(0);
        assert_eq!(ctx.step(0), 3);
        assert_eq!(ctx.item_to_link(0), 1);
        assert_eq!(ctx.game.ancilla(0).x_velocity(), 17);
    });
}

#[test]
fn quake_hidden_piece_retains_x_and_advances_independent_extended_pointer() {
    fixture(|ctx| {
        cel::CelPointers {
            entry: 0x80c,
            extended: 0xffff,
        }
        .publish_entry_first(ctx.game);
        ctx.game
            .put(|earthquake: &mut Earthquake| &mut earthquake.frames[0], 0);
        ctx.game
            .put(|earthquake: &mut Earthquake| &mut earthquake.y, 0);
        ctx.game
            .put(|earthquake: &mut Earthquake| &mut earthquake.x, 0x100);
        cel::change(ctx.game, 3, |piece| piece.x = 0x47);
        let mut expected = ctx.game.memory().to_image();
        ctx.draw_quake_initial_bolts(0);
        expected[0x80c..0x810].copy_from_slice(&[0x47, 0xf0, 0x40, 0x3c]);
        expected[0xa23] = 2;
        expected[0x90..0x94].copy_from_slice(&[0x10, 8, 0, 0]);
        assert_eq!(ctx.game.memory().to_image(), expected);
    });
}

#[test]
fn quake_spread_advances_globals_then_publishes_only_its_actual_local_wrap() {
    fixture(|ctx| {
        cel::CelPointers {
            entry: 0x98c,
            extended: 0xffff,
        }
        .publish_entry_first(ctx.game);
        ctx.set_step(2, 1);
        ctx.set_timer(2, 1);
        ctx.set_item_to_link(2, 0);
        let mut expected = ctx.game.memory().to_image();
        ctx.quake_spell_spread_bolts(2);
        expected[0x98c..0x990].copy_from_slice(&[160, 112, 0x40, 0x3c]);
        expected[0xa83] = 2;
        expected[0x90..0x94].copy_from_slice(&[0x20, 8, 0x28, 0xa]);
        assert_eq!(ctx.game.memory().to_image(), expected);
    });
}

#[test]
fn item_splash_clears_on_fifth_frame() {
    fixture(|ctx| {
        ctx.write(at::ANCILLA_TYPE + 0, 0x3d);
        ctx.game.set_ancilla_item_to_link(0, 4);
        ctx.game.set_ancilla_timer(0, 0);
        ctx.item_splash(0);
        assert_eq!(ctx.kind(0), 0);
        assert_eq!(ctx.item_to_link(0), 5);
        assert_eq!(ctx.game.ancilla(0).timer(), 6);
    });
}

#[test]
fn big_bomb_terminal_state_clears_before_drawing() {
    fixture(|ctx| {
        ctx.write(at::ANCILLA_TYPE + 0, 0x3a);
        ctx.game.set_ancilla_item_to_link(0, 10);
        ctx.game.set_ancilla_arr3(0, 1);
        ctx.big_bomb_explosion(0);
        assert_eq!(ctx.kind(0), 0);
        assert_eq!(ctx.item_to_link(0), 11);
        assert_eq!(cel::read(ctx.game, 0).charnum, 0);
    });
}

#[test]
fn somaria_transit_probe_scans_backwards_and_transmutes_on_first_match() {
    fixture(|ctx| {
        ctx.game.scene_mut().indoors = 1;
        ctx.game.room_mut().has_rails = 1;
        ctx.write(at::ANCILLA_TYPE + 2, 0x2c);
        ctx.game.set_ancilla_floor(2, 1);
        ctx.game.set_ancilla_object_priority(2, 7);
        ctx.set_xy(2, 100, 100);
        ctx.runtime.transit_at = Some((116, 108));

        ctx.somaria_block_check_for_transit_tile(2);

        assert_eq!(ctx.runtime.dungeon_probes, vec![(1, 116, 108)]);
        assert_eq!((ctx.get_x(2), ctx.get_y(2)), (116, 108));
        assert_eq!(ctx.kind(2), 0x39);
        assert_eq!(ctx.object_priority(2), 7);
        assert_eq!(ctx.runtime.interactions, vec!["Player_TileDetectNearby"]);
    });
}

#[test]
fn somaria_constructor_replaces_existing_block_and_releases_drag_state() {
    fixture(|ctx| {
        ctx.write(at::ANCILLA_TYPE + 3, 0x2c);
        ctx.game.hero_mut().near_effect = 4;
        ctx.game.hero_mut().gait = 0x12;
        ctx.game.hero_mut().pushes = 0xff;

        let new_slot = ctx.ancilla_add_somaria_block(0x2c, 1).unwrap();

        assert_eq!(new_slot, 4);
        assert_eq!(ctx.kind(3), 0x2e);
        assert_eq!(ctx.kind(4), 0);
        assert_eq!(ctx.game.hero().near_effect, 0);
        assert_eq!(ctx.game.hero().gait, 0);
        assert_eq!(ctx.game.hero().pushes, 0);
    });
}

#[test]
fn bird_presence_check_matches_the_six_c_visible_slots() {
    fixture(|ctx| {
        ctx.write(at::ANCILLA_TYPE + 9, 0x27);
        assert!(ctx.add_bird_travel(0x27, 4).is_some());
    });
}

#[test]
fn sword_beam_sound_preserves_the_simultaneous_sword_swing_channel() {
    fixture(|ctx| {
        ctx.write(at::ANCILLA_TYPE + 0, 0x0c);
        ctx.game.sounds_mut().effect_a = 0x82;
        ctx.game.put(|ring: &mut Ring| &mut ring.center_x, 0x80);
        ctx.game.put(|ring: &mut Ring| &mut ring.center_y, 0x80);

        ctx.sword_beam(0);

        assert_eq!(ctx.game.sounds().effect_a, 0x82);
        assert_eq!(ctx.game.sounds().effect_b & 0x3f, 1);
    });
}
