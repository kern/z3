use super::*;
use crate::boss_state::*;

struct Rt;
impl z3_engine::characters::sprite::SpriteHooks for Rt {}
impl DwellersRuntime for Rt {}
fn with_bank(f: impl FnOnce(&mut Dwellers<'_, '_, Rt>)) {
    let mut bytes = crate::new_memory();
    let mut game = Game::new(&mut bytes);
    let mut rt = Rt;
    let mut bank = Dwellers {
        game: &mut game,
        runtime: &mut rt,
    };
    f(&mut bank);
}
#[test]
fn arrghus_phase_adds_only_low_byte_of_step() {
    with_bank(|b| {
        b.game.set_boss_orbit_phase(0x0800);
        b.game.set_boss_orbit_speed(0xa0);
        b.game.set_controller_x_low(5, 0xe0);
        b.arrghus_handle_puffs(0);
        assert_eq!(b.game.boss_orbit_phase(), 0x08a0);
    });
}
#[test]
fn shop_cost_is_atomic_and_16_bit() {
    with_bank(|b| {
        b.game.pack_mut().money = 149;
        assert!(!b.shop_item_handle_cost(150));
        assert_eq!(b.game.pack().money, 149);
        b.game.pack_mut().money = 150;
        assert!(b.shop_item_handle_cost(150));
        assert_eq!(b.game.pack().money, 0);
    });
}
#[test]
fn somaria_corner_preserves_c_xor_rules() {
    with_bank(|b| {
        b.game.set_sprite_scratch_d(0, 1);
        b.game.set_sprite_scratch_e(0, 0xb2);
        Mind::new(b.game, b.runtime).follows_track(0);
        assert_eq!(b.game.sprite(0).scratch_d(), 2);
        assert_eq!(b.game.sprite(0).signed_field(SpriteField::VelocityX), -16);
        assert_eq!(b.game.sprite(0).signed_field(SpriteField::VelocityY), 0);
    });
}
#[test]
fn drag_alignment_uses_wrapping_byte_delta() {
    with_bank(|b| {
        b.game.set_sprite_scratch_d(0, 2);
        b.game.set_sprite_head_direction(0, 0);
        b.game.set_sprite_x_low(0, 7);
        Mind::new(b.game, b.runtime).straightens_across(0);
        assert_eq!(b.game.sprite(0).x_low(), 4);
        assert_eq!(b.game.get_i8(at::DRAG_PLAYER_X), -3);
    });
}
#[test]
fn old_man_entering_home_grants_mirror_and_starts_cutscene() {
    with_bank(|b| {
        b.game.set_sprite_state(0, 9);
        b.game.set_sprite_subtype2(0, 1);
        b.sprite_ad_old_man(0);
        assert_eq!(b.game.sprite(0).ai_state(), 1);
        assert_eq!(b.game.world_state().starting_point, 1);
        assert_eq!(b.game.hero().is_held, 1);
        assert_eq!(b.game.sprite(0).signed_field(SpriteField::VelocityX), 8);
        assert_eq!(b.game.sprite(0).signed_field(SpriteField::VelocityY), 4);
    });
}
#[test]
fn yellow_stalfos_first_tick_preserves_c_initialization() {
    with_bank(|b| {
        b.game.set_sprite_state(0, 9);
        // Open floor all around.
        b.game.scene_mut().indoors = 1;
        b.sprite_85_yellow_stalfos(0);
        assert_eq!(b.game.sprite(0).scratch_a(), 1);
        assert_eq!(b.game.sprite(0).scratch_c(), 10);
        assert_eq!(b.game.sprite(0).flags3(), 0x40);
        assert_eq!(b.game.sprite(0).head_direction(), 2);
    });
}
#[test]
fn agahnim_direction_table_uses_signed_velocity_components() {
    with_bank(|b| {
        b.game.set_sprite_ai_state(0, 3);
        b.game.set_sprite_main_delay(0, 128);
        b.game
            .set_sprite_signed_field(0, SpriteField::VelocityX, -2);
        b.game
            .set_sprite_signed_field(0, SpriteField::VelocityY, -2);
        b.sprite_7a_agahnim(0);
        assert_eq!(b.game.sprite(0).scratch_d(), 0);
    });
}
