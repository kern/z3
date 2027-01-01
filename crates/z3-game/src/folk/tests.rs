use super::*;
use z3_verify::mapping::OriginalPlace;

#[derive(Default)]
struct Hooks {
    calls: Vec<(&'static str, usize)>,
    moldorm_frame: Option<[DrawMultipleData; 4]>,
    pond_items: Vec<u8>,
    prep: Option<PrepCelCoordsRet>,
    active_cross: Vec<(usize, u8)>,
    prep_cross: Vec<(usize, u8)>,
}

impl z3_engine::characters::sprite::SpriteHooks for Hooks {}
impl FolkRuntime for Hooks {
    fn sprite_active_cross_bank(&mut self, _game: &mut Game<'_>, slot: usize, kind: u8) {
        self.active_cross.push((slot, kind));
    }

    fn draw_moldorm_segment(
        &mut self,
        _game: &mut Game<'_>,
        _slot: usize,
        pieces: &[DrawMultipleData; 4],
    ) {
        self.moldorm_frame = Some(*pieces);
    }

    fn add_tossed_pond_item(&mut self, _game: &mut Game<'_>, item: u8) {
        self.pond_items.push(item);
    }

    fn prep_cel_coord_or_double_ret(
        &mut self,
        _game: &mut Game<'_>,
        _slot: usize,
    ) -> Option<PrepCelCoordsRet> {
        self.prep
    }
}
impl crate::rulers::RulersRuntime for Hooks {}

impl crate::dwellers::DwellersRuntime for Hooks {}

impl crate::creatures::CreaturesRuntime for Hooks {
    fn active_cross_bank(&mut self, _game: &mut Game<'_>, k: usize, kind: u8) {
        self.active_cross.push((k, kind));
    }

    fn prep_cross_bank(&mut self, _game: &mut Game<'_>, k: usize, kind: u8) {
        self.prep_cross.push((k, kind));
    }
}

#[test]
fn first_handlers_match_source_state_and_callback_ordering() {
    let mut bytes = crate::new_memory();
    let mut hooks = Hooks::default();
    let mut game = Game::new(&mut bytes);
    game.set_sprite_kind(2, 7);
    game.set_sprite_subtype2(2, 3);
    trails::WORMS.keep(&mut game, 0x7f, [0x34, 0x12, 0x78, 0x56]);
    game.drawing_mut().cursor = 0x800;
    game.drawing_mut().size_cursor = 0xa20;

    let mut bank = Folk {
        game: &mut game,
        runtime: &mut hooks,
    };
    bank.pull_switch_bounce(2);
    bank.giant_moldorm_draw_segment_ab(2, 4);
    bank.chicken_incr_subtype2(2, 0x0d);

    assert_eq!(bank.game.cast().x, 0x1234);
    assert_eq!(bank.game.cast().y, 0x5678);
    assert_eq!(bank.game.drawing().cursor, 0x810);
    assert_eq!(bank.game.drawing().size_cursor, 0xa24);
    assert_eq!(bank.game.sprite(2).subtype2(), 0x10);
    assert_eq!(bank.game.sprite(2).graphics(), 1);
    assert_eq!(
        hooks.moldorm_frame,
        Some(GIANT_MOLDORM_SEGMENT[4..8].try_into().unwrap())
    );
}

#[test]
fn moldorm_tail_restores_cel_flags_after_draw() {
    let mut bytes = crate::new_memory();
    let mut hooks = Hooks::default();
    let mut game = Game::new(&mut bytes);
    game.set_sprite_subtype2(5, 6);
    game.set_sprite_cel_flags(5, 0x35);
    game.drawing_mut().cursor = 0x800;
    game.drawing_mut().size_cursor = 0xa20;
    {
        let mut bank = Folk {
            game: &mut game,
            runtime: &mut hooks,
        };
        bank.giant_moldorm_draw_segment_c_or_tail(5, 0);
        assert_eq!(bank.game.sprite(5).cel_flags(), 0x35);
    }
    // It was drawn turned over.
    assert_eq!(crate::cel::read(&game, 0).flags & 0xc0, 0x80);
}

#[test]
fn octoballoon_and_flute_boy_queries_preserve_c_wrapping() {
    let mut bytes = crate::new_memory();
    let mut hooks = Hooks::default();
    let mut game = Game::new(&mut bytes);
    game.set_sprite_state(15, 1);
    game.set_sprite_kind(15, 0x10);
    game.set_sprite_x_low(1, 0x10);
    game.set_sprite_x_high(1, 1);
    game.set_sprite_y_low(1, 0x20);
    game.set_sprite_y_high(1, 1);
    game.hero_mut().x = 0x120;
    game.hero_mut().y = 0x120;
    let bank = Folk {
        game: &mut game,
        runtime: &mut hooks,
    };
    assert!(bank.octoballoon_find());
    assert!(bank.flute_boy_check_if_player_close(1));
}

#[test]
fn fortune_teller_formats_price_then_deducts_with_c_wrapping() {
    let mut bytes = crate::new_memory();
    let mut hooks = Hooks::default();
    let mut game = Game::new(&mut bytes);
    game.set_sprite_ai_state(3, 5);
    game.set_sprite_scratch_a(3, 6);
    game.set_sprite_graphics(3, 9);
    game.pack_mut().money = 25;
    let mut bank = Folk {
        game: &mut game,
        runtime: &mut hooks,
    };
    bank.fortune_teller_light_or_dark_world(3, false);
    assert_eq!(bank.game.dialogue().digits[0], 3);
    assert_eq!(bank.game.dialogue().digits[1], 0);
    assert_eq!(bank.game.sprite(3).graphics(), 0);
    assert_eq!(bank.game.sprite(3).ai_state(), 6);
    bank.fortune_teller_light_or_dark_world(3, false);
    assert_eq!(bank.game.pack().money, 0xfffb);
    assert_eq!(bank.game.sprite(3).ai_state(), 7);
    assert_eq!(bank.game.pack().health_refill, 160);
    assert_eq!(bank.game.dialogue().number, 0xf4);
}

#[test]
fn garnish_allocators_scan_backwards_and_rotate_when_full() {
    let mut bytes = crate::new_memory();
    let mut hooks = Hooks::default();
    let mut game = Game::new(&mut bytes);
    for slot in 0..crate::garnish_state::SLOT_COUNT {
        game.set_garnish_kind(slot, 1);
    }
    game.set_garnish_kind(9, 0);
    let mut bank = Folk {
        game: &mut game,
        runtime: &mut hooks,
    };
    assert_eq!(bank.garnish_alloc(), 9);
    assert_eq!(bank.garnish_alloc_low(), 9);
    bank.game.set_garnish_kind(9, 1);
    assert_eq!(bank.garnish_alloc(), -1);
    assert_eq!(bank.garnish_alloc_force(), 0);
    bank.game.cast_mut().next_garnish = 0;
    assert_eq!(bank.garnish_alloc_overwrite_old_low(), 14);
    assert_eq!(bank.garnish_alloc_overwrite_old_low(), 13);
    bank.garnish_set_x(4, 0xabcd);
    bank.garnish_set_y(4, 0x1234);
    assert_eq!(bank.game.garnish_x_low(4), 0xcd);
    assert_eq!(bank.game.garnish_x_high(4), 0xab);
    assert_eq!(bank.game.garnish_y_low(4), 0x34);
    assert_eq!(bank.game.garnish_y_high(4), 0x12);
}

#[test]
fn garnish_y_low_remains_lanmolas_signed_segment_scratch() {
    let mut bytes = crate::memory_from_image(&std::array::from_fn(|i| (i * 23) as u8));
    let mut game = Game::new(&mut bytes);
    let slot = 1;
    game.set_sprite_state(slot, 9);
    game.set_sprite_subtype2(slot, 3);
    game.scene_mut().step = 0;
    game.cast_mut().are_paused = 0;
    // This is a signed "no body" sentinel, not a world-coordinate Y byte
    // to be normalized or cleared when its Garnish kind is inactive.
    game.set_garnish_kind(slot, 0);
    game.set_garnish_y_low(slot, 0x80);
    let mut expected = game.memory().clone();
    let history = slot * 64 + 3;
    {
        let mut expected_ram = Game::new(&mut expected);
        expected_ram.drawing_mut().cursor = 0x8f0;
        expected_ram.drawing_mut().size_cursor = 0xa5c;
        expected_ram.set_sprite_graphics(slot, 0);
        expected_ram.set_sprite_subtype2(slot, 4);
        let sprite = game.sprite(slot);
        let now = [sprite.x_low(), sprite.y_low(), sprite.z(), 0];
        trails::SAND_WORMS.keep(&mut expected_ram, history, now);
    }
    let mut hooks = Hooks::default();
    Folk {
        game: &mut game,
        runtime: &mut hooks,
    }
    .lanmola_draw(slot);
    assert_eq!(game.bytes_mut(), &mut expected);
}

#[test]
fn wish_pond_removes_and_restores_bow_slot_in_source_order() {
    let mut bytes = crate::new_memory();
    let mut hooks = Hooks::default();
    let mut game = Game::new(&mut bytes);
    game.set_sprite_ai_state(2, 2);
    game.dialogue_mut().choice = 3;
    game.set_u8(at::LINK_ITEM_BOW + 3, 9);
    let mut bank = Folk {
        game: &mut game,
        runtime: &mut hooks,
    };
    bank.sprite_wish_pond3(2);
    assert_eq!(bank.game.sprite(2).ai_state(), 3);
    assert_eq!(bank.game.sprite(2).scratch_c(), 3);
    assert_eq!(bank.game.sprite(2).scratch_d(), 9);
    assert_eq!(bank.game.sprite(2).graphics(), 0x27);
    assert_eq!(bank.game.get_u8(at::LINK_ITEM_BOW + 3), 0);
    assert_eq!(bank.runtime.pond_items, [0x27]);

    bank.game.set_sprite_ai_state(2, 7);
    bank.sprite_wish_pond3(2);
    assert_eq!(bank.game.get_u8(at::LINK_ITEM_BOW + 3), 9);
    assert_eq!(bank.game.display().blend_layers, 2);
    assert_eq!(bank.game.display().blend_mode, 0x30);
    assert_eq!(bank.game.sprite(2).ai_state(), 8);
}

#[test]
fn fixed_point_helpers_keep_c_rounding_and_complement_rules() {
    assert_eq!(orbit::part(256, 37), 37);
    assert_eq!(orbit::part(255, 255), 254);
    assert_eq!(orbit::swing(0x180, 16), -16);
    assert_eq!(Folk::<Hooks>::chain_chomp_one_mult(0x80, 255), -128);
    assert_eq!(Folk::<Hooks>::trinexx_mult((-64_i8) as u8, 255), 0xc0);
    assert_eq!(orbit::SINE[0x80], 256);
}

#[test]
fn medallion_prep_changes_only_low_coordinate_and_owned_state() {
    let mut bytes = crate::new_memory();
    let mut hooks = Hooks::default();
    let mut game = Game::new(&mut bytes);
    at::put_low(2, &mut game.area_mut().number);
    game.set_sprite_x_low(4, 0xfc);
    game.set_sprite_x_high(4, 0x55);
    game.pack_mut().bombos = 1;
    let mut bank = Folk {
        game: &mut game,
        runtime: &mut hooks,
    };
    bank.sprite_prep_medallion_table(4);
    assert_eq!(bank.game.sprite(4).ignore_projectile(), 1);
    assert_eq!(bank.game.sprite(4).x_low(), 4);
    assert_eq!(bank.game.sprite(4).x_high(), 0x55);
    assert_eq!(bank.game.sprite(4).graphics(), 4);
    assert_eq!(bank.game.sprite(4).ai_state(), 3);
}

#[test]
fn beamos_hit_cel_matches_reverse_source_iteration() {
    let mut bytes = crate::new_memory();
    let mut hooks = Hooks {
        prep: Some(PrepCelCoordsRet {
            x: 100,
            y: 80,
            r4: 0,
            flags: 0x31,
        }),
        ..Hooks::default()
    };
    let mut game = Game::new(&mut bytes);
    game.drawing_mut().cursor = at::CEL_BUF.address() as u16;
    game.set_sprite_state(2, 9);
    let mut bank = Folk {
        game: &mut game,
        runtime: &mut hooks,
    };
    bank.sprite_beamos_laser_hit(2);
    assert_eq!(bank.game.sprite(2).state(), 0);
    assert_eq!(crate::cel::read(bank.game, 0).x, 104);
    assert_eq!(crate::cel::read(bank.game, 0).y, 84);
    assert_eq!(crate::cel::read(bank.game, 0).flags, 0xf6);
    assert_eq!(crate::cel::read(bank.game, 3).x, 96);
    assert_eq!(crate::cel::read(bank.game, 3).y, 76);
    assert_eq!(crate::cel::read(bank.game, 3).flags, 0x36);
}

#[test]
fn ball_n_chain_attack_common_does_not_fall_through_state_three() {
    let mut bytes = crate::new_memory();
    let mut hooks = Hooks {
        prep: Some(PrepCelCoordsRet {
            x: 80,
            y: 64,
            r4: 0,
            flags: 0x31,
        }),
        ..Hooks::default()
    };
    let mut game = Game::new(&mut bytes);
    game.drawing_mut().cursor = at::CEL_BUF.address() as u16;
    game.set_sprite_state(1, 9);
    game.set_sprite_ai_state(1, 3);
    game.set_sprite_aux2_delay(1, 16);
    game.set_sprite_scratch_d(1, 0);
    let mut bank = Folk {
        game: &mut game,
        runtime: &mut hooks,
    };
    bank.sprite_6a_ball_n_chain(1);
    assert_eq!(bank.game.sprite(1).subtype2(), 2);
    assert_eq!(bank.game.sprite(1).graphics(), 0x10);
}

#[test]
fn local_dispatch_preserves_active_and_prep_table_indices() {
    let mut bytes = crate::new_memory();
    let mut hooks = Hooks::default();
    let mut game = Game::new(&mut bytes);
    game.set_sprite_kind(2, 5);
    let mut bank = Folk {
        game: &mut game,
        runtime: &mut hooks,
    };
    assert!(bank.dispatch_active_local(2, 0x04));
    assert!(bank.runtime.calls.is_empty());
    assert!(!bank.dispatch_active_local(2, 0x03));

    assert!(bank.dispatch_prep_local(2, 0xe9));
    assert_eq!(bank.game.sprite(2).ignore_projectile(), 1);
    assert!(!bank.dispatch_prep_local(2, 0x00));

    bank.game.set_sprite_kind(2, 0);
    bank.dispatch_active(2, 0x00);
    bank.dispatch_prep(2, 0x00);
    assert!(bank.runtime.active_cross.is_empty());
    assert!(bank.runtime.prep_cross.is_empty());
}

#[test]
fn pull_switch_dispatch_runs_the_translated_c_handler() {
    let mut bytes = crate::new_memory();
    let mut hooks = Hooks::default();
    let mut game = Game::new(&mut bytes);
    let slot = 2;
    game.set_sprite_kind(slot, 7);
    game.set_sprite_graphics(slot, 10);
    game.set_sprite_main_delay(slot, 0);
    game.set_sprite_x_low(slot, 0x34);
    game.set_sprite_x_high(slot, 0x12);
    game.set_sprite_y_low(slot, 0x78);
    game.set_sprite_y_high(slot, 0x56);

    let mut bank = Folk {
        game: &mut game,
        runtime: &mut hooks,
    };
    bank.pull_switch_bounce(slot);

    assert_eq!(bank.game.sprite(slot).graphics(), 11);
    assert_eq!(bank.game.sprite(slot).main_delay(), 10);
    assert_eq!(bank.game.hero().x, 0x1234);
    assert_eq!(bank.game.hero().y, 0x5678 - 19);
    assert_eq!(bank.game.sounds().effect_b, 0x1b);
    assert_eq!(bank.game.room().water_puzzle, 1);
}

#[test]
fn potion_bottle_or_and_bonk_key_save_flags_match_c_widths() {
    let mut bytes = crate::new_memory();
    let mut hooks = Hooks::default();
    let mut game = Game::new(&mut bytes);
    game.set_sprite_state(1, 9);
    game.pack_mut().bottles[3] = 2;
    game.set_sprite_ai_state(1, 3);
    game.set_sprite_death_action(1, 1);
    game.pack_mut().keys = 0xff;
    game.room_mut().progress = 0x0010;
    let mut bank = Folk {
        game: &mut game,
        runtime: &mut hooks,
    };
    assert!(bank.potion_cauldron_check_bottles());
    bank.sprite_bonk_key(1);
    assert_eq!(bank.game.pack().keys, 0);
    assert_eq!(bank.game.sprite(1).state(), 0);
    assert_eq!(bank.game.room().progress, 0x2010);
}
