use crate::mapping::{OriginalAccess, OriginalImage, OriginalPlace};
use z3_engine::characters::sprite::{Sprite, SpriteHooks};
use z3_engine::characters::sprite_state::layout::*;
use z3_engine::game::Game;
use z3_engine::game_state::GameState;
use z3_engine::quest::{ActiveQuest, Quest};

const DEFEATED: core::ops::Range<usize> = 0x1df80..0x1e200;

const INDOORS: usize = 0x1b;

const CEL_START: usize = 0x800;

const EXTENDED_START: usize = 0xa20;

struct Crowded;

impl Quest for Crowded {
    fn name(&self) -> &'static str {
        "crowded"
    }
    fn character_groups(&self) -> u8 {
        3
    }
}

/// Serves one room.
struct Hooks {
    room: Vec<u8>,
}

impl SpriteHooks for Hooks {
    fn dungeon_sprite_data(&self, _room: u16) -> &[u8] {
        &self.room
    }
}

const KIND: usize = 0xe20;

fn crowd(count: u8) -> (GameState, Hooks) {
    let mut memory = GameState::filled_for(ActiveQuest::new(&Crowded), 0);
    memory.legacy_write(INDOORS, 1);
    let mut hooks = Hooks { room: vec![0] };
    for number in 0..count {
        hooks.room.extend([number % 28, number % 28, 1 + number]);
    }
    hooks.room.push(0xff);
    (memory, hooks)
}

fn kinds(memory: &mut GameState) -> Vec<Vec<u8>> {
    let mut game = Game::new(memory);
    (0..game.group_count())
        .map(|number| {
            let group = game.enter_group(number);
            let kinds = (0..16)
                .filter(|&slot| game.read_u8((SPRITE_STATE + slot).address()) != 0)
                .map(|slot| game.read_u8(KIND + slot))
                .collect();
            game.leave_group(group);
            kinds
        })
        .collect()
}

#[test]
fn a_crowded_room_fills_one_group_after_another() {
    let (mut memory, mut hooks) = crowd(40);
    Sprite::new(&mut memory, &mut hooks).dungeon_load_sprites();
    let expected = [(1..=14), (15..=28), (29..=40)].map(Iterator::collect::<Vec<_>>);
    assert_eq!(kinds(&mut memory), expected);

    // Whoever is defeated stays away, in every group.
    for number in 0..3 {
        let mut game = Game::new(&mut memory);
        let group = game.enter_group(number);
        let mut sprites = Sprite::new(game.bytes_mut(), &mut hooks);
        sprites.sprite_manually_set_death_flag_uw(3);
        game.leave_group(group);
    }
    let mut sprites = Sprite::new(&mut memory, &mut hooks);
    sprites.sprite_disable_all();
    sprites.dungeon_load_sprites();
    let left = kinds(&mut memory).concat();
    let expected: Vec<_> = (1..=40)
        .filter(|kind| ![4, 18, 32].contains(kind))
        .collect();
    assert_eq!(left, expected);
}

#[test]
fn a_room_is_clear_only_when_every_group_is_gone() {
    let (mut memory, mut hooks) = crowd(15);
    let mut sprites = Sprite::new(&mut memory, &mut hooks);
    sprites.dungeon_load_sprites();
    for slot in 0..16 {
        sprites.game.set_sprite_state(slot, 0);
    }
    assert!(!sprites.sprite_check_if_room_is_clear());
    sprites.sprite_disable_all();
    assert!(sprites.sprite_check_if_room_is_clear());
    assert_eq!(kinds(&mut memory).concat(), []);
}

#[test]
fn entering_and_exchanging_restores_everything() {
    let (mut memory, mut hooks) = crowd(40);
    Sprite::new(&mut memory, &mut hooks).dungeon_load_sprites();
    let before = memory.clone();
    let mut game = Game::new(&mut memory);
    for number in 1..3 {
        let group = game.enter_group(number);
        game.exchange_pictures(group);
        game.exchange_with_group(4, number, 3);
        // Slot 3 of the first group now stands in slot 4 of this one.
        assert_eq!(game.read_u8(KIND + 4), 4);
        assert_eq!(usize::from(game.read_u8(KIND + 5)), number * 14 + 6);
        game.exchange_with_group(4, number, 3);
        game.exchange_pictures(group);
        game.leave_group(group);
    }
    assert_eq!(memory, before);
}

#[test]
fn groups_survive_a_save_state() {
    let (mut memory, mut hooks) = crowd(40);
    Sprite::new(&mut memory, &mut hooks).dungeon_load_sprites();
    let image = memory.to_image();
    let saved = memory.export_groups();
    let mut loaded = GameState::filled_for(ActiveQuest::new(&Crowded), 7);
    loaded.load_image(&image);
    assert_eq!(kinds(&mut loaded)[1..], [[0_u8; 0]; 2]);
    loaded.import_groups(&saved);
    assert_eq!(loaded, memory);
    // The original's states are unchanged.
    assert!(GameState::filled(0).export_groups().is_empty());
}

#[test]
fn something_thrown_reaches_every_slot_of_other_groups() {
    for target in 0..16 {
        let (mut memory, mut hooks) = crowd(0);
        let place = |game: &mut Game<'_>, slot: usize| {
            game.write_u8((SPRITE_STATE + slot).address(), 9);
            game.write_u8((SPRITE_X_LO + slot).address(), 100);
            game.write_u8((SPRITE_Y_LO + slot).address(), 100);
            game.write_u8(KIND + slot, 1);
        };
        let mut game = Game::new(&mut memory);
        place(&mut game, 5);
        game.write_u8((SPRITE_X_VEL + 5).address(), 32);
        let group = game.enter_group(2);
        place(&mut game, target);
        game.leave_group(group);
        // Each slot is looked at every fourth frame.
        for frame in 0..4 {
            game.write_u8(0x1a, frame);
            game.write_u8(0xfa0, 5);
            game.write_u8((SPRITE_X_VEL + 5).address(), 32);
            Sprite::new(game.bytes_mut(), &mut hooks).thrown_sprite_check_other_groups(5);
        }
        assert_eq!(game.read_u8(0xfa0), 5);
        assert_ne!(
            game.read_u8((SPRITE_DELAY_AUX4 + 5).address()),
            0,
            "slot {target}"
        );
        assert_eq!(game.read_u8(KIND + 5), 1);
        let group = game.enter_group(2);
        assert_eq!(
            game.read_u8((SPRITE_X_RECOIL + target).address()),
            64,
            "slot {target}"
        );
        game.leave_group(group);
    }
}

#[test]
fn outdoor_characters_spill_into_other_groups_and_share_one_list() {
    let (mut memory, mut hooks) = crowd(0);
    memory.legacy_write(INDOORS, 0);
    let mut sprites = Sprite::new(&mut memory, &mut hooks);
    sprites.game.write_u16(0xfb8, 0x400);
    sprites.game.write_u16(0xfba, 0x400);
    for block in 0..20 {
        sprites
            .game
            .write_u8(DEFEATED.start + block, 0x20 + block as u8);
    }
    for _ in 0..2 {
        for block in 0..20 {
            sprites.overworld_load_proxima_sprite_if_alive(block);
        }
    }
    let found = kinds(&mut memory);
    assert_eq!(found[0].len(), 14);
    assert_eq!(found[1].len(), 6);
    let mut all = found.concat();
    all.sort_unstable();
    assert_eq!(all, (0x1f..0x1f + 20).collect::<Vec<_>>());
}

/// An arrow touches only the character of one kind.
struct Target(u8);

impl z3_engine::effects::ancilla::AncillaRuntime for Target {
    fn sprite_hitbox_overlaps(
        &mut self,
        game: &mut Game<'_>,
        sprite: usize,
        _hitbox: z3_engine::effects::ancilla::AncillaHitBox,
    ) -> bool {
        game.read_u8(KIND + sprite) == self.0
    }
}

#[test]
fn an_arrow_sticks_to_a_character_of_another_group_and_follows_it() {
    const STUCK: u8 = 0x0a;
    const SLOT: usize = 6;
    let (mut memory, _) = crowd(0);
    let mut game = Game::new(&mut memory);
    for (number, kind) in [(0, 0x30), (2, 0x31)] {
        let group = game.enter_group(number);
        game.write_u8(KIND + SLOT, kind);
        game.write_u8((SPRITE_STATE + SLOT).address(), 9);
        game.write_u8((SPRITE_X_LO + SLOT).address(), kind);
        game.leave_group(group);
    }
    game.drawing_mut().cursor = CEL_START as u16;
    game.drawing_mut().size_cursor = EXTENDED_START as u16;
    let mut runtime = Target(0x31);
    let mut effects = z3_engine::effects::ancilla::Ancilla {
        game: &mut game,
        runtime: &mut runtime,
    };
    effects.set_kind(0, 9);
    effects.set_xy(0, 0x38, 0);
    for frame in 0..4 {
        if effects.kind(0) == 9 {
            effects.game.write_u8(0x1a, frame);
            effects.arrow(0);
        }
    }
    assert_eq!(effects.kind(0), STUCK);
    let offset = effects.get_x(0).wrapping_sub(0x31);
    // The character walks; the one in the same slot of group 0 stays.
    let group = effects.game.enter_group(2);
    effects.game.write_u8((SPRITE_X_LO + SLOT).address(), 0x51);
    effects.game.leave_group(group);
    effects.arrow_in_wall(0);
    assert_eq!(effects.kind(0), STUCK);
    assert_eq!(effects.get_x(0).wrapping_sub(0x51), offset);
    // Gone with it.
    let group = effects.game.enter_group(2);
    effects.game.write_u8((SPRITE_STATE + SLOT).address(), 0);
    effects.game.leave_group(group);
    effects.arrow_in_wall(0);
    assert_eq!(effects.kind(0), 0);
    assert_eq!(effects.game.read_u8((SPRITE_STATE + SLOT).address()), 9);
}
