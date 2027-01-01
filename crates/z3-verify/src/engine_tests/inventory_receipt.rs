use crate::mapping::{OriginalAccess, OriginalImage};
use z3_engine::game_state::GameState;
use z3_engine::quest::Celebration;
use z3_engine::{
    game::Game,
    hero::player::{Player, PlayerRuntime},
    turn::misc::{self, MiscCall, MiscHooks},
};

/// The original adventure's story items, which the frozen reference still
/// inlines.
struct StoryItems;
impl z3_engine::quest::Quest for StoryItems {
    fn name(&self) -> &'static str {
        "story items"
    }
    fn song_for(&self, _moment: z3_engine::quest::Moment) -> u8 {
        0x13
    }
    fn celebration(&self, item: u8) -> Celebration {
        match item {
            0x37..=0x39 => Celebration::Prize,
            0x20 => Celebration::GrandPrize,
            _ => Celebration::Ordinary,
        }
    }
    fn receipt_is_scene(&self, item: u8) -> bool {
        item == 1
    }
    fn on_story_item(&self, memory: &mut GameState, item: u8) -> bool {
        match item {
            0x0d => memory.legacy_write(0xf344, 2),
            0x1f => {
                memory.legacy_write(0xf357, 1);
                memory.legacy_write(0x56, 0);
            }
            0x29 if memory.legacy_read(0xf344) != 2 => {
                memory.legacy_write(0xf344, 1);
                return true;
            }
            0x37..=0x39 => {
                memory.legacy_write(
                    0xf374,
                    memory.legacy_read(0xf374) | ([4, 1, 2][usize::from(item - 0x37)]),
                );
                // Owning all three moves the map marker.
                if memory.legacy_read(0xf374) & 7 == 7 {
                    memory.legacy_write(0xf3c7, 4);
                }
            }
            _ => {}
        }
        false
    }
}

fn memory(value: u8) -> GameState {
    GameState::filled_for(z3_engine::quest::ActiveQuest::new(&StoryItems), value)
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Event {
    Allocate(u8, u8, Vec<u8>),
    Call(MiscCall, Vec<u8>),
    Position(usize, u16, u16, Vec<u8>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Hooks {
    allocation: i32,
    replace_item: Option<u8>,
    mutate: bool,
    events: Vec<Event>,
}
impl Hooks {
    fn snapshot(game: &Game<'_>) -> Vec<u8> {
        game.memory().to_image().to_vec()
    }
}
impl MiscHooks for Hooks {
    fn call(&mut self, game: &mut Game<'_>, call: MiscCall) {
        self.events.push(Event::Call(call, Self::snapshot(game)));
        if self.mutate {
            game.write_u8(0x2e9, game.read_u8(0x2e9).wrapping_add(1) & 3);
            game.write_u8(0x2d8, game.read_u8(0x2d8) ^ 0xff);
            game.write_u16(0x22, game.read_u16(0x22).wrapping_add(17));
            game.write_u16(0x20, game.read_u16(0x20).wrapping_sub(9));
            game.write_u8(0xf340, game.read_u8(0xf340).wrapping_add(1));
        }
    }
    // The original adventure's sword scene, which the reference still inlines.
    fn begin_receipt_scene(&mut self, game: &mut Game<'_>, slot: usize, item: u8) -> bool {
        let begins = item == 1 && game.read_u8(0x2e9) != 2;
        if begins {
            game.write_u8(0xc68 + slot, 160);
            game.write_u8(0x11, 43);
            game.write_u8(0xc007, 0);
            self.call(game, MiscCall::MsCutscene(0x35, 4));
        }
        begins
    }
    fn add_ancilla(&mut self, game: &mut Game<'_>, a: u8, y: u8) -> i32 {
        self.events
            .push(Event::Allocate(a, y, Self::snapshot(game)));
        game.write_u8(0x1000, 0x5a);
        if let Some(item) = self.replace_item {
            game.write_u8(0x2d8, item);
        }
        self.allocation
    }
    fn set_ancilla_xy(&mut self, game: &mut Game<'_>, k: usize, x: u16, y: u16) {
        self.events
            .push(Event::Position(k, x, y, Self::snapshot(game)));
    }
    fn route_main_module(&mut self, _: &mut Game<'_>, _: u8) {
        unreachable!()
    }
    fn load_song_bank(&mut self, _: &mut Game<'_>, _: u8) {
        unreachable!()
    }
    fn predefined_tile_word(&self, _: usize) -> u16 {
        unreachable!()
    }
    fn refill_magic(&mut self, _: &mut Game<'_>) -> bool {
        unreachable!()
    }
    fn refill_health(&mut self, _: &mut Game<'_>) -> bool {
        unreachable!()
    }
    fn sprite_x(&self, _: &Game<'_>, _: usize) -> u16 {
        unreachable!()
    }
    fn dungeon_item_tile_action(&mut self, _: &mut Game<'_>, _: u16, _: u16) -> u8 {
        unreachable!()
    }
    fn overworld_item_tile_action(&mut self, _: &mut Game<'_>, _: u16, _: u16) -> u8 {
        unreachable!()
    }
}

fn image(item: u8, method: u8, seed: u8) -> GameState {
    let mut bytes = memory(seed);
    bytes.legacy_write(0x2d8, item);
    bytes.legacy_write(0x2e9, method);
    bytes.legacy_write(0x40c, item & 31);
    bytes
}
fn compare(initial: GameState, hooks: Hooks) {
    let mut old = initial.clone();
    let mut new = initial;
    let mut old_hooks = hooks.clone();
    let mut new_hooks = hooks;
    let a = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        super::receipt_frozen::ancilla_add_item_receipt(
            &mut Game::new(&mut old),
            &mut old_hooks,
            0x22,
            4,
            -1,
        )
    }));
    let b = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        misc::ancilla_add_item_receipt(&mut Game::new(&mut new), &mut new_hooks, 0x22, 4, -1)
    }));
    assert_eq!(a.is_err(), b.is_err());
    assert!(new.to_image() == old.to_image());
    assert_eq!(new_hooks, old_hooks);
}

#[test]
fn frozen_receipts_preserve_all_ids_alloc_failure_partial_panics_and_live_hooks() {
    for item in 0..=255 {
        for allocation in [-1, 0, 9] {
            for mutate in [false, true] {
                compare(
                    image(item, item & 3, 0xa5),
                    Hooks {
                        allocation,
                        replace_item: None,
                        mutate,
                        events: Vec::new(),
                    },
                );
            }
        }
    }
    for item in 0..76 {
        for method in 0..4 {
            for seed in [0, 1, 99, 255] {
                for mutate in [false, true] {
                    compare(
                        image(item, method, seed),
                        Hooks {
                            allocation: 0,
                            replace_item: None,
                            mutate,
                            events: Vec::new(),
                        },
                    );
                }
            }
        }
    }
    for replacement in [Some(0), Some(0x25), Some(255)] {
        for allocation in [-1, 0] {
            compare(
                image(255, 1, 0),
                Hooks {
                    allocation,
                    replace_item: replacement,
                    mutate: true,
                    events: Vec::new(),
                },
            );
        }
    }
}

/// Outside every palace C shifts by more than its 32 bits. Compiled C then uses
/// the lowest five bits of the shift, so palace bytes repeat after 64, and those
/// below 64 are compared with C itself.
#[test]
fn receipts_outside_every_palace_shift_like_compiled_c() {
    let receive = |item: u8, palace: u8| {
        let mut bytes = image(item, 0, 0xa5);
        bytes.legacy_write(0x40c, palace);
        let mut hooks = Hooks {
            allocation: 0,
            replace_item: None,
            mutate: false,
            events: Vec::new(),
        };
        misc::ancilla_add_item_receipt(&mut Game::new(&mut bytes), &mut hooks, 0x22, 4, -1);
        bytes.legacy_write(0x40c, 0);
        bytes.to_image()
    };
    for item in [0x25, 0x32, 0x33] {
        for palace in 64..=255 {
            assert!(receive(item, palace) == receive(item, palace & 63));
        }
    }
}

#[test]
fn frozen_bottle_helper_keeps_all_raw_ids_and_slot_order() {
    let contents = [0, 1, 2, 3, 255];
    for item in 0..=255 {
        for code in 0..625 {
            let mut old = memory(0xa5);
            let mut value = code;
            for slot in 0..4 {
                old.legacy_write(0xf35c + slot, contents[value % 5]);
                value /= 5;
            }
            let mut new = old.clone();
            super::receipt_frozen::item_receipt_give_bottled_item(&mut Game::new(&mut old), item);
            z3_engine::hero::inventory_receipt::give_bottled_receipt(
                &mut Game::new(&mut new),
                item,
            );
            assert_eq!(new, old, "item{item} bottlepattern{code}");
        }
    }
}

#[derive(Default)]
struct Chest {
    item: u8,
    received: Option<u8>,
}
impl PlayerRuntime for Chest {
    fn open_chest(&mut self, game: &mut Game<'_>, _: u8) -> Option<(u8, i32)> {
        game.write_u8(0x1000, 0x55);
        Some((self.item, 0))
    }
    fn ancilla_add_item_receipt(&mut self, game: &mut Game<'_>, _: u8, _: u8, _: i32) {
        self.received = Some(game.read_u8(0x2d8));
    }
}

#[test]
fn chest_default_query_retains_legacy_ram_zero_semantics() {
    for (item, alternate, target) in [(12, 68, 0xf341), (18, 53, 0xf34a), (42, 70, 0xf341)] {
        for byte in 0..=255 {
            let mut bytes = memory(0);
            bytes.legacy_write(0, byte);
            bytes.legacy_write(target, u8::from(byte == 0));
            let mut game = Game::new(&mut bytes);
            let mut runtime = Chest {
                item,
                ..Chest::default()
            };
            Player {
                game: &mut game,
                runtime: &mut runtime,
                applied_movement_to_camera: false,
            }
            .link_perform_open_chest();
            assert_eq!(
                runtime.received,
                Some(if byte == 0 { item } else { alternate })
            );
            assert_eq!(game.read_u8(0x1000), 0x55);
        }
    }
}

struct CustomChest {
    chest: Chest,
    accepted: bool,
    queries: std::cell::RefCell<Vec<(u8, u8)>>,
}
impl PlayerRuntime for CustomChest {
    fn open_chest(&mut self, game: &mut Game<'_>, tile: u8) -> Option<(u8, i32)> {
        self.chest.open_chest(game, tile)
    }
    fn receipt_item_present(&self, game: &Game<'_>, item: u8) -> bool {
        self.queries.borrow_mut().push((item, game.read_u8(0x2e9)));
        self.accepted
    }
    fn ancilla_add_item_receipt(&mut self, game: &mut Game<'_>, a: u8, y: u8, pos: i32) {
        self.chest.ancilla_add_item_receipt(game, a, y, pos);
    }
}

#[test]
fn semantic_chest_query_keeps_custom_callback_control_and_short_circuit_order() {
    for item in 0..76 {
        for accepted in [false, true] {
            let mut bytes = memory(0);
            bytes.legacy_write(0, u8::from(!accepted));
            let mut game = Game::new(&mut bytes);
            let mut runtime = CustomChest {
                chest: Chest {
                    item,
                    ..Chest::default()
                },
                accepted,
                queries: std::cell::RefCell::new(Vec::new()),
            };
            Player {
                game: &mut game,
                runtime: &mut runtime,
                applied_movement_to_camera: false,
            }
            .link_perform_open_chest();
            let alternate = match item {
                12 => Some(68),
                18 => Some(53),
                42 => Some(70),
                _ => None,
            };
            assert_eq!(
                runtime.chest.received,
                Some(if accepted {
                    alternate.unwrap_or(item)
                } else {
                    item
                })
            );
            assert_eq!(
                *runtime.queries.borrow(),
                if alternate.is_some() {
                    vec![(item, 1)]
                } else {
                    vec![]
                }
            );
        }
    }
}
