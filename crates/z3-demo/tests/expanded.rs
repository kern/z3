//! A quest with a thousand worlds and 64-bit amounts.

use std::collections::BTreeMap;

use z3_demo::content;
use z3_engine::assets::RuntimeAssets;
use z3_engine::content::{ContentPack, Placement, Room};
use z3_engine::dungeon::DungeonEntrance;
use z3_engine::fields as at;
use z3_engine::game::Game;
use z3_engine::game_state::GameState;
use z3_engine::hud::{Hud, HudRenderOp, HudRuntime};
use z3_engine::integration::{IntegratedGame, NativeGameServices};
use z3_engine::messaging::Messaging;
use z3_engine::numbers::{Amount, Limits};
use z3_engine::quest::{ActiveQuest, Quest};
use z3_engine::scenes::QuestScenes;
use z3_engine::screen::Margins;
use z3_engine::worlds::Journey;
use z3_play::picture::Picture;
use z3_play::player::Player;
use z3_play::sound::SoundBook;

const BILLION: i64 = 1_000_000_000;
const LIMITS: Limits = Limits {
    money: i64::MAX,
    health: 80 * BILLION,
    magic: 5_000,
    bombs: 100_000,
    arrows: 100_000,
};
/// Worlds are numbered this far apart.
const APART: u64 = 1 << 50;
const WORLDS: u64 = 1_000;
const IN_ROOM: u8 = 7;

struct Wanderer;
struct Dim;

impl Quest for Wanderer {
    fn name(&self) -> &'static str {
        "The Wanderer"
    }
    fn limits(&self, _memory: &GameState) -> Option<Limits> {
        Some(LIMITS)
    }
    fn room_is_lit(&self, _memory: &GameState, _room: u16) -> bool {
        true
    }
    fn in_world(&self, world: u64) -> Option<ActiveQuest> {
        (world / APART % 2 == 1).then_some(ActiveQuest::new(&Dim))
    }
}

/// The rules of every other world.
impl Quest for Dim {
    fn name(&self) -> &'static str {
        "The Wanderer, dimly lit"
    }
    fn limits(&self, _memory: &GameState) -> Option<Limits> {
        Some(LIMITS)
    }
}

#[derive(Debug, Default)]
struct Scenes;
type Host<'a> = NativeGameServices<'a, Scenes>;

impl QuestScenes for Scenes {
    type Action = core::convert::Infallible;

    fn run_module(runner: &mut IntegratedGame<'_, '_, Host<'_>>, game: &mut Game<'_>, _: u8) {
        runner.prepare_session(game);
        game.bytes_mut().clear_save_block();
        game.set_amount(Amount::MaxHealth, 60 * BILLION);
        game.set_amount(Amount::Health, 30 * BILLION);
        game.set_u8(at::MAIN_MODULE_INDEX, 5);
        game.set_u8(at::SUBMODULE_INDEX, 0);
    }
}

fn room_of(world: u64) -> u16 {
    0x100 + (world / APART % 16) as u16
}

/// Leads to the lower right quarter of a room. The camera stays in it.
fn entrance_to(room: u16) -> DungeonEntrance {
    let column = room & 15;
    let left = (column * 2) as u8;
    DungeonEntrance {
        entrance: 0,
        room,
        scroll_y: 0x2110,
        scroll_x: column << 9 | 0x100,
        player_y: 0x2178,
        player_x: column << 9 | 0x178,
        camera_y: 0x17f,
        camera_x: 0x17f,
        door_settings: 0,
        relative_coords: [
            0x21,
            0x20,
            0x21,
            0x21,
            left + 1,
            left + 1,
            left + 1,
            left + 2,
        ],
        blockset: 0,
        floor: 0,
        palace: 0,
        doorway_orientation: 0,
        starting_bg: 0,
        quadrant1: 0,
        quadrant2: 2,
        music: 0,
    }
}

/// The content of a world is made when the hero first comes there.
fn world_content(world: u64) -> Vec<u8> {
    let mut pack = ContentPack::blank();
    let room = room_of(world);
    let entrance = entrance_to(room);
    pack.set_entrance(0, &entrance);
    pack.set_entrance(3, &entrance);
    pack.set_room(usize::from(room), &Room::default());
    pack.build()
}

fn play(player: &mut Player, contents: &mut BTreeMap<u64, Vec<u8>>, turns: usize) {
    for _ in 0..turns {
        let world = player.world();
        let bytes = contents
            .entry(world)
            .or_insert_with(|| world_content(world));
        let assets = RuntimeAssets::parse(bytes).expect("valid content");
        let messages = assets.messaging(None);
        let mut services = Host::new(&assets);
        player.turn(&assets, &messages.as_assets(), &mut services, 0);
    }
}

fn play_until_in_room(player: &mut Player, contents: &mut BTreeMap<u64, Vec<u8>>) {
    for _ in 0..200 {
        play(player, contents, 1);
        let ready = [at::MAIN_MODULE_INDEX, at::SUBMODULE_INDEX].map(|at| player.state.get_u8(at));
        if ready == [IN_ROOM, 0] {
            return;
        }
    }
    panic!("the hero never arrived");
}

fn start() -> (Player, BTreeMap<u64, Vec<u8>>) {
    let quest = ActiveQuest::new(&Wanderer);
    let mut player = Player::new(quest, SoundBook::default(), Margins::default());
    let mut contents = BTreeMap::new();
    play_until_in_room(&mut player, &mut contents);
    (player, contents)
}

/// The flags of a room no entrance leads to.
const FLAGS: usize = 0x120 * 2;

#[test]
fn a_thousand_worlds_keep_their_own_past() {
    let (mut player, mut contents) = start();
    assert_eq!(player.world(), 0);
    for number in 0..WORLDS {
        let world = number * APART;
        player.state.travel(Journey { world, entrance: 3 });
        play_until_in_room(&mut player, &mut contents);
        assert_eq!(player.world(), world);
        assert_eq!(
            player.state.get_u16(at::DUNGEON_ROOM_INDEX),
            room_of(world),
            "each world has its own rooms"
        );
        let state = &mut player.state;
        assert_eq!(
            state.quest().room_is_lit(state, 0),
            number % 2 == 0,
            "and its own rules"
        );
        if number > 0 {
            assert_eq!(state.get_u16(at::SAVE_DUNG_INFO + FLAGS), 0);
        }
        // Something happens here, and the hero takes some money along.
        state.set_u16(at::SAVE_DUNG_INFO + FLAGS, number as u16 + 1);
        state.set_amount(Amount::DungeonKeys(0), BILLION + number as i64);
        state.add_amount(Amount::Money, 3 * BILLION);
        // Everything needed is made again on demand.
        contents.clear();
    }
    assert_eq!(player.state.other_worlds().count() as u64, WORLDS - 1);
    assert_eq!(
        player.state.amount(Amount::Money),
        WORLDS as i64 * 3 * BILLION
    );
    for number in [0, 1, 499, WORLDS - 1] {
        let world = number * APART;
        player.state.travel(Journey { world, entrance: 0 });
        play(&mut player, &mut contents, 1);
        let happened = player.state.get_u16(at::SAVE_DUNG_INFO + FLAGS);
        assert_eq!(u64::from(happened), number + 1);
        let keys = player.state.amount(Amount::Keys);
        assert_eq!(keys, BILLION + number as i64, "taken up at the entrance");
    }
}

/// Runs `action` with the quest's saving code.
fn with_saves(player: &mut Player, action: impl FnOnce(&mut Messaging<'_, '_, '_, '_, Host<'_>>)) {
    let bytes = content();
    let assets = RuntimeAssets::parse(&bytes).expect("valid content");
    let mut services = Host::new(&assets);
    let mut save_file = player.save_file.clone();
    action(&mut Messaging {
        game: &mut Game::new(&mut player.state),
        save_file: &mut *save_file,
        assets: &assets.messaging(None).as_assets(),
        runtime: &mut services,
    });
    player.save_file = save_file;
}

#[test]
fn worlds_and_large_amounts_are_saved() {
    const FAR: u64 = u64::MAX;
    let (mut player, mut contents) = start();
    player.save_file[0x1ffe] = 2;
    player.state.set_u16(at::SAVE_DUNG_INFO + FLAGS, 0x1234);
    player.state.set_amount(Amount::Money, i64::MAX - 7);
    player.state.travel(Journey {
        world: FAR,
        entrance: 0,
    });
    play_until_in_room(&mut player, &mut contents);
    player.state.set_u16(at::SAVE_DUNG_INFO + FLAGS, 0x4321);
    with_saves(&mut player, |saves| saves.save_game_file());
    let kept = player.saved_games();

    let quest = ActiveQuest::new(&Wanderer);
    let mut later = Player::new(quest, SoundBook::default(), Margins::default());
    assert!(later.load_saved_games(&kept));
    assert!(!later.clone().load_saved_games(&kept[..kept.len() - 1]));
    with_saves(&mut later, |saves| saves.copy_save_to_memory(0));
    assert_eq!(later.world(), FAR);
    assert_eq!(later.state.amount(Amount::Money), i64::MAX - 7);
    assert_eq!(later.state.amount(Amount::MaxHealth), 60 * BILLION);
    assert_eq!(later.state.get_u16(at::SAVE_DUNG_INFO + FLAGS), 0x4321);
    later.state.travel(Journey {
        world: 0,
        entrance: 0,
    });
    later.world();
    assert_eq!(later.state.get_u16(at::SAVE_DUNG_INFO + FLAGS), 0x1234);
    assert_eq!(later.state.amount(Amount::Money), i64::MAX - 7);
}

struct NoPictures;
impl HudRuntime for NoPictures {
    fn render(&mut self, _operation: HudRenderOp, _game: &mut Game<'_>) {}
    fn display_select_menu(&mut self, _game: &mut Game<'_>) {}
}

#[test]
fn the_hero_uses_and_sees_large_amounts() {
    let (mut player, mut contents) = start();
    let state = &mut player.state;
    // Displayed health climbs by a part of what was found, not by one heart.
    state.set_amount(Amount::HealthRefill, 40 * BILLION);
    state.set_amount(Amount::Money, 123_456_789_012);
    state.set_amount(Amount::BombRefill, 70_000);
    state.set_amount(Amount::Magic, 5_000);
    assert!(!state.pay(BILLION * 200));
    assert!(state.pay(BILLION));
    assert_eq!(state.lose_health(BILLION), 29 * BILLION);
    assert!(state.use_magic(16));
    play(&mut player, &mut contents, 3_000);
    let state = &mut player.state;
    assert_eq!(state.amount(Amount::Health), 60 * BILLION);
    assert_eq!(state.amount(Amount::ShownMoney), 122_456_789_012);
    assert_eq!(state.amount(Amount::Bombs), 70_000);
    assert_eq!(state.amount(Amount::Magic), 4_984);
    Hud {
        game: &mut Game::new(state),
        runtime: &mut NoPictures,
    }
    .rebuild();
    let line = |y: usize| -> String {
        let tiles = (8..27).map(|x| state.get_u16(at::HUD_TILE_INDICES_BUFFER + (y * 32 + x) * 2));
        let digits = tiles
            .filter_map(|tile| u32::from(tile & 0xff).checked_sub(0x90))
            .filter_map(|digit| char::from_digit(digit, 10));
        digits.collect()
    };
    assert_eq!(line(2), "122456789012");
    assert_eq!(line(3), "70000");
    // Nothing goes below zero.
    assert_eq!(state.lose_health(i64::MAX), 0);
    state.add_amount(Amount::Money, -i64::MAX);
    assert_eq!(state.amount(Amount::Money), 0);
}

/// The same calls on the original's bytes wrap as they always did.
#[test]
fn the_original_layout_still_wraps() {
    let mut state = GameState::filled(0);
    state.set_amount(Amount::Money, 0x1_0005);
    assert_eq!(state.amount(Amount::Money), 5);
    state.add_amount(Amount::Money, -6);
    assert_eq!(state.amount(Amount::Money), 0xffff);
    state.set_amount(Amount::Bombs, 0x105);
    assert_eq!(state.amount(Amount::Bombs), 5);
    state.set_amount(Amount::Health, 8);
    assert_eq!(state.lose_health(16), 0);
    assert!(state.export_beyond().is_empty());
}

/// Draws the demo quest's room, with one character far to the left of what the
/// original could show, or without it.
fn draw_workshop(margins: Margins, far_character: bool) -> (Picture, bool) {
    const WORKSHOP: usize = 0x104;
    let mut pack = ContentPack::new(&content()).expect("valid content");
    let keeper = Placement {
        x: 0x1a,
        y: 0x18,
        kind: 0,
    };
    let far = Placement {
        x: 2,
        y: 0x16,
        kind: 1,
    };
    let characters = [keeper, far];
    pack.set_characters(WORKSHOP, &characters[..1 + usize::from(far_character)]);
    // The camera may show all of the room, not only a quarter.
    let mut entrance = entrance_to(WORKSHOP as u16);
    entrance.palace = 0xff;
    entrance.quadrant1 = 0x20;
    entrance.relative_coords[5] -= 1;
    pack.set_entrance(0, &entrance);
    let bytes = pack.build();
    let assets = RuntimeAssets::parse(&bytes).expect("valid content");
    let mut services = z3_demo::Host::new(&assets);
    let mut player = Player::new(z3_demo::LAMP_KEEPER, SoundBook::default(), margins);
    for _ in 0..200 {
        z3_demo::run_frame(&mut player, &mut services, &assets, 0);
    }
    assert_eq!(player.state.get_u8(at::MAIN_MODULE_INDEX), IN_ROOM);
    let spots = player.canvas.spots.iter().flatten().flatten();
    let is_far = spots.into_iter().any(|(x, _)| (-240..-200).contains(x));
    (player.draw().clone(), is_far)
}

#[test]
fn a_larger_picture_shows_who_is_far_away() {
    const LARGE: Margins = Margins {
        left: 400,
        right: 300,
        bottom: 200,
        top: 180,
    };
    let (usual, _) = draw_workshop(Margins::default(), true);
    let (large, is_far) = draw_workshop(LARGE, true);
    let (without, nobody) = draw_workshop(LARGE, false);
    assert!(is_far && !nobody);
    assert_eq!(large.width, 400 + 256 + 300);
    assert_eq!(large.dots.len() / large.width, 180 + 224 + 200);
    for (y, row) in usual.dots.chunks(usual.width).enumerate() {
        let same = &large.dots[(LARGE.top + y) * large.width + LARGE.left..][..usual.width];
        assert!(row == same, "row {y} differs in the larger picture");
    }
    // The room's column 2 is 0x20 dots from its left; the view starts at 0x100.
    let differs = (0..large.dots.len()).filter(|&dot| large.dots[dot] != without.dots[dot]);
    let places: Vec<_> = differs
        .map(|dot| (dot % large.width, dot / large.width))
        .collect();
    assert!(places.len() > 50, "the far character is not drawn");
    let left = LARGE.left + 0x20 - 0x100;
    for (x, y) in places {
        assert!((left - 8..left + 24).contains(&x), "{x},{y}");
        let top = LARGE.top + 0x160 - 0x110;
        assert!((top - 16..top + 32).contains(&y), "{x},{y}");
    }
}
