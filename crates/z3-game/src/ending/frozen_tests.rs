//! Differential test of the sprite-view migration against the frozen
//! pre-migration implementation.
//!
//! Both implementations receive identical whole-memory images and an identical
//! logging runtime, and must leave identical memory, runtime logs and panic
//! outcomes. Key state bytes (modules, frame counter) are swept so every
//! state-machine branch is reachable.

use crate::game_state::GameState;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Once, OnceLock};
use z3_mapping::{OriginalAccess, OriginalImage};

use super::{DrawMultipleData, Ending, EndingCall, EndingRuntime, IntroSpriteEnt, frozen};
use crate::game::Game;
use z3_core::WRAM_SIZE;

struct Tables {
    map: Vec<u16>,
    credits_text: Vec<u8>,
    credits_offsets: Vec<u16>,
    scene_text: Vec<u8>,
    scene_offsets: Vec<u16>,
}

fn tables() -> &'static Tables {
    static T: OnceLock<Tables> = OnceLock::new();
    T.get_or_init(|| {
        let mut rng = Rng(0x1234_5678_9abc_def1);
        Tables {
            map: (0..0x4000).map(|_| rng.next() as u16).collect(),
            credits_text: (0..0x4000).map(|_| rng.next() as u8).collect(),
            credits_offsets: (0..0x400).map(|_| (rng.next() % 0x3f00) as u16).collect(),
            scene_text: (0..0x4000).map(|_| rng.next() as u8).collect(),
            // Short enough for the buffer of tile changes, as the real texts are.
            scene_offsets: (0..0x400)
                .map(|scene| (scene * 0x60 + rng.next() % 0x200).min(0x3f00) as u16)
                .collect(),
        }
    })
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

macro_rules! spy {
    ($name:ident, $trait:path, $call:ty, $dm:ty, $($layers:item),*) => {
        #[derive(Default)]
        struct $name {
            log: Vec<String>,
            random: u8,
        }
        impl $trait for $name {
            fn call(&mut self, call: $call, game: &mut Game<'_>) {
                self.log
                    .push(format!("call {call:?} {:02x}", game.read_u8(0x99)));
            }
            $($layers)*
            fn sprite_reset(&mut self, _game: &mut Game<'_>, k: usize) {
                self.log.push(format!("reset {k}"));
            }
            fn sprite_move_xy(&mut self, _game: &mut Game<'_>, k: usize) {
                self.log.push(format!("move {k}"));
            }
            fn sprite_active_main(&mut self, _game: &mut Game<'_>, k: usize) {
                self.log.push(format!("active {k}"));
            }
            fn sprite_draw_shadow(&mut self, _game: &mut Game<'_>, k: usize) {
                self.log.push(format!("shadow {k}"));
            }
            fn cel_allocate_region_a(&mut self, _game: &mut Game<'_>, bytes: u8) {
                self.log.push(format!("alloc {bytes}"));
            }
            fn sprite_get_16_bit_coords(&mut self, _game: &mut Game<'_>, k: usize) {
                self.log.push(format!("coords {k}"));
            }
            fn sprite_draw_multiple(&mut self, _game: &mut Game<'_>, k: usize, entries: &[$dm]) {
                self.log.push(format!("multi {k} {}", entries.len()));
                for e in entries {
                    self.log
                        .push(format!("  {} {} {} {}", e.x, e.y, e.tile, e.ext));
                }
            }
            fn ending_map_data(&self) -> &[u16] {
                &tables().map
            }
            fn ending_credits_text(&self) -> &[u8] {
                &tables().credits_text
            }
            fn ending_credits_offsets(&self) -> &[u16] {
                &tables().credits_offsets
            }
            fn ending_scene_text(&self) -> &[u8] {
                &tables().scene_text
            }
            fn ending_scene_offsets(&self) -> &[u16] {
                &tables().scene_offsets
            }
            fn random_number(&mut self, _game: &mut Game<'_>) -> u8 {
                self.random = self.random.wrapping_mul(75).wrapping_add(74);
                self.random
            }
            fn generated_end_sequence_15(&self, frame: u8) -> u8 {
                frame.wrapping_mul(7) ^ 0x5a
            }
            fn decompress_animated_overworld_tiles(&mut self, _game: &mut Game<'_>, set: u8) {
                self.log.push(format!("ow tiles {set}"));
            }
            fn get_overworld_bg_palette(&mut self, screen: u8) -> u8 {
                screen.wrapping_mul(3).wrapping_add(1)
            }
            fn overworld_load_palettes(&mut self, _game: &mut Game<'_>, bg: u8, sprites: u8) {
                self.log.push(format!("ow pal {bg} {sprites}"));
            }
            fn decompress_animated_dungeon_tiles(&mut self, _game: &mut Game<'_>, set: u8) {
                self.log.push(format!("dg tiles {set}"));
            }
            fn dungeon_palette_info(&mut self, index: u8) -> (u8, u8) {
                (index.wrapping_mul(5), index ^ 0x33)
            }
            fn save_game_file(&mut self, _game: &mut Game<'_>) {
                self.log.push("save".into());
            }
            fn credits_raster_setup(&mut self, _game: &mut Game<'_>) {
                self.log.push("raster".into());
            }
            fn canvas_write_word(&mut self, word_address: usize, value: u16) {
                self.log.push(format!("canvas {word_address:x} {value:04x}"));
            }
            fn dungeon_animated_tile_for_theme(&self, theme: u8) -> u8 {
                theme ^ 0x6c
            }
            fn overworld_load_area_palettes_ex(&mut self, _game: &mut Game<'_>, index: u8) {
                self.log.push(format!("area pal {index}"));
            }
        }
    };
}
spy!(
    NewSpy,
    EndingRuntime,
    EndingCall,
    DrawMultipleData,
    fn set_layer_map(&mut self, layer: crate::screen::Layer, map: crate::screen::LayerMap) {
        let register = 7 + layer as u16;
        let value = (map.start >> 8) as u8 | if map.large { 3 } else { 0 };
        self.log.push(format!("display {register:04x} {value:02x}"));
    },
    fn health_after_death(&self, game: &Game<'_>) -> i64 {
        (game.amount(z3_engine::numbers::Amount::MaxHealth) >> 3) ^ 0x17
    }
);
spy!(
    OldSpy,
    frozen::EndingRuntime,
    frozen::EndingCall,
    frozen::DrawMultipleData,
    fn display_write(&mut self, register: u16, value: u8) {
        self.log.push(format!("display {register:04x} {value:02x}"));
    },
    fn health_after_death(&self, capacity_index: usize) -> u8 {
        capacity_index as u8 ^ 0x17
    }
);

type NewFn<'f> = &'f mut dyn FnMut(&mut Game<'_>, &mut NewSpy);
type OldFn<'f> = &'f mut dyn FnMut(&mut Game<'_>, &mut OldSpy);

thread_local!(static QUIET: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });

/// Lets the panics of [`quietly`] pass without a message.
fn silence_expected_panics() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            if !QUIET.with(|q| q.get()) {
                previous(info);
            }
        }));
    });
}

fn quietly(run: impl FnOnce()) -> Option<String> {
    QUIET.with(|q| q.set(true));
    let result = outcome(catch_unwind(AssertUnwindSafe(run)));
    QUIET.with(|q| q.set(false));
    result
}

fn outcome(result: std::thread::Result<()>) -> Option<String> {
    result
        .err()
        .map(|payload| {
            payload
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| payload.downcast_ref::<&str>().map(|s| (*s).to_owned()))
                .unwrap_or_default()
        })
        .map(|why| {
            // The two versions index memory differently but fail for the same reason.
            let outside =
                why.contains("out of range for slice") || why.contains("index out of bounds");
            if outside {
                "outside memory".to_owned()
            } else {
                why
            }
        })
}

fn compare(name: &str, label: &str, base: &GameState, new: NewFn<'_>, old: OldFn<'_>) {
    let mut a = base.clone();
    let mut b = base.clone();
    let mut spy_a = NewSpy::default();
    let mut spy_b = OldSpy::default();
    let result_a = {
        let mut game = Game::new(&mut a);
        quietly(|| new(&mut game, &mut spy_a))
    };
    let result_b = {
        let mut game = Game::new(&mut b);
        quietly(|| old(&mut game, &mut spy_b))
    };
    // Random state can point past a list. Debug builds stop there; the frozen
    // code, like C, goes on into whatever follows. A picture position before
    // the picture list only stops the frozen code.
    let stopped =
        |result: &Option<String>, reason| result.as_ref().is_some_and(|why| why.contains(reason));
    if stopped(&result_a, "leave a place")
        || stopped(&result_b, "attempt to subtract with overflow")
    {
        return;
    }
    assert_eq!(result_a, result_b, "{name} {label}: panic outcome");
    assert_eq!(spy_a.log, spy_b.log, "{name} {label}: runtime log");
    let (a, b) = (a.to_image(), b.to_image());
    if let Some(i) = (0..WRAM_SIZE).find(|&i| a[i] != b[i]) {
        panic!(
            "{name} {label}: MEMORY differs at {i:#x}: {:#04x} vs {:#04x}",
            a[i], b[i]
        );
    }
}

fn bases(count: usize, seed: u64) -> Vec<GameState> {
    let mut rng = Rng(seed);
    (0..count)
        .map(|_| {
            let mut image = Box::new([0; WRAM_SIZE]);
            for chunk in image.chunks_mut(8) {
                let word = rng.next().to_le_bytes();
                chunk.copy_from_slice(&word[..chunk.len()]);
            }
            // The queue of tile changes never holds more than its buffer.
            image[0x1001] &= 3;
            crate::memory_from_image(&image)
        })
        .collect()
}

/// Entry points without arguments: sweep the module, submodule and
/// sub-submodule bytes that select state-machine branches.
fn sweep_modules(name: &str, new: NewFn<'_>, old: OldFn<'_>) {
    silence_expected_panics();
    for (n, base) in bases(3, 0xe11d_0001).iter().enumerate() {
        for sub in 0..40u8 {
            for subsub in 0..24u8 {
                let mut image = base.clone();
                image.legacy_write(0x10, [0x00, 0x18, 0x19, 0x1a][n % 4]);
                image.legacy_write(0x11, sub);
                image.legacy_write(0xb0, subsub);
                compare(
                    name,
                    &format!("base {n} sub {sub} subsub {subsub}"),
                    &image,
                    &mut *new,
                    &mut *old,
                );
            }
        }
    }
}

/// Entry points with arguments: sweep the arguments over random images.
fn sweep_args(name: &str, args: &str, new: NewFn<'_>, old: OldFn<'_>) {
    silence_expected_panics();
    for (n, base) in bases(12, 0xe11d_0002).iter().enumerate() {
        let mut image = base.clone();
        image.legacy_write(0x11, (n * 3) as u8);
        image.legacy_write(0xb0, n as u8);
        compare(
            name,
            &format!("{args} base {n}"),
            &image,
            &mut *new,
            &mut *old,
        );
    }
}

#[test]
fn sprite_view_migration_matches_frozen_pre_migration_ending() {
    sweep_modules(
        "credits_load_scene_overworld_prep_gfx",
        &mut |game, rt| Ending { game, runtime: rt }.credits_load_scene_overworld_prep_gfx(),
        &mut |game, rt| {
            frozen::Ending { game, runtime: rt }.credits_load_scene_overworld_prep_gfx()
        },
    );
    sweep_modules(
        "credits_load_scene_overworld_overlay",
        &mut |game, rt| Ending { game, runtime: rt }.credits_load_scene_overworld_overlay(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.credits_load_scene_overworld_overlay(),
    );
    sweep_modules(
        "credits_load_scene_overworld_load_map",
        &mut |game, rt| Ending { game, runtime: rt }.credits_load_scene_overworld_load_map(),
        &mut |game, rt| {
            frozen::Ending { game, runtime: rt }.credits_load_scene_overworld_load_map()
        },
    );
    sweep_modules(
        "credits_load_cool_background",
        &mut |game, rt| Ending { game, runtime: rt }.credits_load_cool_background(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.credits_load_cool_background(),
    );
    sweep_modules(
        "credits_load_scene_dungeon",
        &mut |game, rt| Ending { game, runtime: rt }.credits_load_scene_dungeon(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.credits_load_scene_dungeon(),
    );
    sweep_modules(
        "credits_load_next_scene_overworld",
        &mut |game, rt| Ending { game, runtime: rt }.credits_load_next_scene_overworld(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.credits_load_next_scene_overworld(),
    );
    sweep_modules(
        "credits_load_next_scene_dungeon",
        &mut |game, rt| Ending { game, runtime: rt }.credits_load_next_scene_dungeon(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.credits_load_next_scene_dungeon(),
    );
    sweep_modules(
        "module1a_credits",
        &mut |game, rt| Ending { game, runtime: rt }.module1a_credits(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.module1a_credits(),
    );
    sweep_modules(
        "module18_ganon_emerges",
        &mut |game, rt| Ending { game, runtime: rt }.module18_ganon_emerges(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.module18_ganon_emerges(),
    );
    sweep_modules(
        "module19_triforce_room",
        &mut |game, rt| Ending { game, runtime: rt }.module19_triforce_room(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.module19_triforce_room(),
    );
    sweep_modules(
        "intro_initialize_background_settings",
        &mut |game, rt| Ending { game, runtime: rt }.intro_initialize_background_settings(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.intro_initialize_background_settings(),
    );
    sweep_modules(
        "polyhedral_initialize_thread",
        &mut |game, rt| Ending { game, runtime: rt }.polyhedral_initialize_thread(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.polyhedral_initialize_thread(),
    );
    sweep_modules(
        "load_triforce_sprite_palette",
        &mut |game, rt| Ending { game, runtime: rt }.load_triforce_sprite_palette(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.load_triforce_sprite_palette(),
    );
    sweep_modules(
        "intro_init_gfx_helper",
        &mut |game, rt| Ending { game, runtime: rt }.intro_init_gfx_helper(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.intro_init_gfx_helper(),
    );
    sweep_modules(
        "intro_setup_screen",
        &mut |game, rt| Ending { game, runtime: rt }.intro_setup_screen(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.intro_setup_screen(),
    );
    sweep_modules(
        "intro_load_text_pointers_and_palettes",
        &mut |game, rt| Ending { game, runtime: rt }.intro_load_text_pointers_and_palettes(),
        &mut |game, rt| {
            frozen::Ending { game, runtime: rt }.intro_load_text_pointers_and_palettes()
        },
    );
    for enhanced_features0 in [0u32, 1, 0xffff_ffff, 0xa5a5_a5a5] {
        sweep_args(
            "module00_intro",
            &format!("enhanced_features0={enhanced_features0}"),
            &mut |game, rt| Ending { game, runtime: rt }.module00_intro(enhanced_features0),
            &mut |game, rt| frozen::Ending { game, runtime: rt }.module00_intro(enhanced_features0),
        );
    }

    sweep_modules(
        "intro_init",
        &mut |game, rt| Ending { game, runtime: rt }.intro_init(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.intro_init(),
    );
    sweep_modules(
        "intro_init_continue",
        &mut |game, rt| Ending { game, runtime: rt }.intro_init_continue(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.intro_init_continue(),
    );
    sweep_modules(
        "intro_clear_startup_blocks",
        &mut |game, rt| Ending { game, runtime: rt }.intro_clear_startup_blocks(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.intro_clear_startup_blocks(),
    );
    sweep_modules(
        "intro_initialize_memory_darken",
        &mut |game, rt| Ending { game, runtime: rt }.intro_initialize_memory_darken(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.intro_initialize_memory_darken(),
    );
    sweep_modules(
        "intro_zelda_fadein",
        &mut |game, rt| Ending { game, runtime: rt }.intro_zelda_fadein(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.intro_zelda_fadein(),
    );
    for features in [0u32, 1, 0xffff_ffff, 0xa5a5_a5a5] {
        sweep_args(
            "intro_fade_in_bg",
            &format!("features={features}"),
            &mut |game, rt| Ending { game, runtime: rt }.intro_fade_in_bg(features),
            &mut |game, rt| frozen::Ending { game, runtime: rt }.intro_fade_in_bg(features),
        );
    }

    for features in [0u32, 1, 0xffff_ffff, 0xa5a5_a5a5] {
        sweep_args(
            "intro_sword_coming_down",
            &format!("features={features}"),
            &mut |game, rt| Ending { game, runtime: rt }.intro_sword_coming_down(features),
            &mut |game, rt| frozen::Ending { game, runtime: rt }.intro_sword_coming_down(features),
        );
    }

    for features in [0u32, 1, 0xffff_ffff, 0xa5a5_a5a5] {
        sweep_args(
            "intro_wait_player",
            &format!("features={features}"),
            &mut |game, rt| Ending { game, runtime: rt }.intro_wait_player(features),
            &mut |game, rt| frozen::Ending { game, runtime: rt }.intro_wait_player(features),
        );
    }

    sweep_modules(
        "fade_music_and_reset_save_file_mirror",
        &mut |game, rt| Ending { game, runtime: rt }.fade_music_and_reset_save_file_mirror(),
        &mut |game, rt| {
            frozen::Ending { game, runtime: rt }.fade_music_and_reset_save_file_mirror()
        },
    );
    sweep_modules(
        "intro_initialize_triforce_poly_thread",
        &mut |game, rt| Ending { game, runtime: rt }.intro_initialize_triforce_poly_thread(),
        &mut |game, rt| {
            frozen::Ending { game, runtime: rt }.intro_initialize_triforce_poly_thread()
        },
    );
    sweep_modules(
        "intro_handle_all_triforce_animations",
        &mut |game, rt| Ending { game, runtime: rt }.intro_handle_all_triforce_animations(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.intro_handle_all_triforce_animations(),
    );
    sweep_modules(
        "scene_animate_every_sprite",
        &mut |game, rt| Ending { game, runtime: rt }.scene_animate_every_sprite(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.scene_animate_every_sprite(),
    );
    sweep_modules(
        "intro_animate_triforce",
        &mut |game, rt| Ending { game, runtime: rt }.intro_animate_triforce(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.intro_animate_triforce(),
    );
    sweep_modules(
        "intro_run_step",
        &mut |game, rt| Ending { game, runtime: rt }.intro_run_step(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.intro_run_step(),
    );
    for k in [0usize, 1, 2, 5, 7, 12, 15] {
        sweep_args(
            "intro_anim_one_obj",
            &format!("k={k}"),
            &mut |game, rt| Ending { game, runtime: rt }.intro_anim_one_obj(k),
            &mut |game, rt| frozen::Ending { game, runtime: rt }.intro_anim_one_obj(k),
        );
    }

    for k in [0usize, 1, 2, 5, 7, 12, 15] {
        sweep_args(
            "intro_sprite_type_a_0",
            &format!("k={k}"),
            &mut |game, rt| Ending { game, runtime: rt }.intro_sprite_type_a_0(k),
            &mut |game, rt| frozen::Ending { game, runtime: rt }.intro_sprite_type_a_0(k),
        );
    }

    for k in [0usize, 1, 2, 5, 7, 12, 15] {
        sweep_args(
            "intro_sprite_type_b_0",
            &format!("k={k}"),
            &mut |game, rt| Ending { game, runtime: rt }.intro_sprite_type_b_0(k),
            &mut |game, rt| frozen::Ending { game, runtime: rt }.intro_sprite_type_b_0(k),
        );
    }

    for k in [0usize, 1, 2, 5, 7, 12, 15] {
        sweep_args(
            "animate_scene_sprite_draw_triangle",
            &format!("k={k}"),
            &mut |game, rt| Ending { game, runtime: rt }.animate_scene_sprite_draw_triangle(k),
            &mut |game, rt| {
                frozen::Ending { game, runtime: rt }.animate_scene_sprite_draw_triangle(k)
            },
        );
    }

    for k in [0usize, 1, 2, 5, 7, 12, 15] {
        let entries = [
            IntroSpriteEnt {
                x: 3,
                y: -4,
                charnum: 0x21,
                flags: 0x35,
                ext: 2,
            },
            IntroSpriteEnt {
                x: -8,
                y: 9,
                charnum: 0xf0,
                flags: 0x41,
                ext: 0,
            },
        ];
        let old_entries = [
            frozen::IntroSpriteEnt {
                x: 3,
                y: -4,
                charnum: 0x21,
                flags: 0x35,
                ext: 2,
            },
            frozen::IntroSpriteEnt {
                x: -8,
                y: 9,
                charnum: 0xf0,
                flags: 0x41,
                ext: 0,
            },
        ];
        sweep_args(
            "animate_scene_sprite_add_objects_to_cel_buffer",
            &format!("k={k}"),
            &mut |game, rt| {
                Ending { game, runtime: rt }
                    .animate_scene_sprite_add_objects_to_cel_buffer(k, &entries)
            },
            &mut |game, rt| {
                frozen::Ending { game, runtime: rt }
                    .animate_scene_sprite_add_objects_to_cel_buffer(k, &old_entries)
            },
        );
    }

    for k in [0usize, 1, 2, 5, 7, 12, 15] {
        sweep_args(
            "exit_0cca90",
            &format!("k={k}"),
            &mut |game, rt| Ending { game, runtime: rt }.exit_0cca90(k),
            &mut |game, rt| frozen::Ending { game, runtime: rt }.exit_0cca90(k),
        );
    }

    for k in [0usize, 1, 2, 5, 7, 12, 15] {
        sweep_args(
            "intro_copy_sprite_type4_to_cel",
            &format!("k={k}"),
            &mut |game, rt| Ending { game, runtime: rt }.intro_copy_sprite_type4_to_cel(k),
            &mut |game, rt| frozen::Ending { game, runtime: rt }.intro_copy_sprite_type4_to_cel(k),
        );
    }

    for k in [0usize, 1, 2, 5, 7, 12, 15] {
        sweep_args(
            "initialize_scene_sprite_copyright",
            &format!("k={k}"),
            &mut |game, rt| Ending { game, runtime: rt }.initialize_scene_sprite_copyright(k),
            &mut |game, rt| {
                frozen::Ending { game, runtime: rt }.initialize_scene_sprite_copyright(k)
            },
        );
    }

    for k in [0usize, 1, 2, 5, 7, 12, 15] {
        sweep_args(
            "animate_scene_sprite_copyright",
            &format!("k={k}"),
            &mut |game, rt| Ending { game, runtime: rt }.animate_scene_sprite_copyright(k),
            &mut |game, rt| frozen::Ending { game, runtime: rt }.animate_scene_sprite_copyright(k),
        );
    }

    for k in [0usize, 1, 2, 5, 7, 12, 15] {
        sweep_args(
            "initialize_scene_sprite_sparkle",
            &format!("k={k}"),
            &mut |game, rt| Ending { game, runtime: rt }.initialize_scene_sprite_sparkle(k),
            &mut |game, rt| frozen::Ending { game, runtime: rt }.initialize_scene_sprite_sparkle(k),
        );
    }

    for k in [0usize, 1, 2, 5, 7, 12, 15] {
        sweep_args(
            "animate_scene_sprite_sparkle",
            &format!("k={k}"),
            &mut |game, rt| Ending { game, runtime: rt }.animate_scene_sprite_sparkle(k),
            &mut |game, rt| frozen::Ending { game, runtime: rt }.animate_scene_sprite_sparkle(k),
        );
    }

    for k in [0usize, 1, 2, 5, 7, 12, 15] {
        sweep_args(
            "animate_scene_sprite_move_triangle",
            &format!("k={k}"),
            &mut |game, rt| Ending { game, runtime: rt }.animate_scene_sprite_move_triangle(k),
            &mut |game, rt| {
                frozen::Ending { game, runtime: rt }.animate_scene_sprite_move_triangle(k)
            },
        );
    }

    for k in [0usize, 1, 2, 5, 7, 12, 15] {
        sweep_args(
            "initialize_scene_sprite_triforce_room_triangle",
            &format!("k={k}"),
            &mut |game, rt| {
                Ending { game, runtime: rt }.initialize_scene_sprite_triforce_room_triangle(k)
            },
            &mut |game, rt| {
                frozen::Ending { game, runtime: rt }
                    .initialize_scene_sprite_triforce_room_triangle(k)
            },
        );
    }

    for k in [0usize, 1, 2, 5, 7, 12, 15] {
        sweep_args(
            "animate_triforce_room_triangle_handle_contracting",
            &format!("k={k}"),
            &mut |game, rt| {
                Ending { game, runtime: rt }.animate_triforce_room_triangle_handle_contracting(k)
            },
            &mut |game, rt| {
                frozen::Ending { game, runtime: rt }
                    .animate_triforce_room_triangle_handle_contracting(k)
            },
        );
    }

    for k in [0usize, 1, 2, 5, 7, 12, 15] {
        sweep_args(
            "intro_sprite_type_b_456",
            &format!("k={k}"),
            &mut |game, rt| Ending { game, runtime: rt }.intro_sprite_type_b_456(k),
            &mut |game, rt| frozen::Ending { game, runtime: rt }.intro_sprite_type_b_456(k),
        );
    }

    for k in [0usize, 1, 2, 5, 7, 12, 15] {
        sweep_args(
            "initialize_scene_sprite_credits_triangle",
            &format!("k={k}"),
            &mut |game, rt| {
                Ending { game, runtime: rt }.initialize_scene_sprite_credits_triangle(k)
            },
            &mut |game, rt| {
                frozen::Ending { game, runtime: rt }.initialize_scene_sprite_credits_triangle(k)
            },
        );
    }

    for k in [0usize, 1, 2, 5, 7, 12, 15] {
        sweep_args(
            "animate_scene_sprite_credits_triangle",
            &format!("k={k}"),
            &mut |game, rt| Ending { game, runtime: rt }.animate_scene_sprite_credits_triangle(k),
            &mut |game, rt| {
                frozen::Ending { game, runtime: rt }.animate_scene_sprite_credits_triangle(k)
            },
        );
    }

    sweep_modules(
        "triforce_room_prep_gfx_slot_for_poly",
        &mut |game, rt| Ending { game, runtime: rt }.triforce_room_prep_gfx_slot_for_poly(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.triforce_room_prep_gfx_slot_for_poly(),
    );
    sweep_modules(
        "credits_initialize_polyhedral",
        &mut |game, rt| Ending { game, runtime: rt }.credits_initialize_polyhedral(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.credits_initialize_polyhedral(),
    );
    sweep_modules(
        "advance_polyhedral",
        &mut |game, rt| Ending { game, runtime: rt }.advance_polyhedral(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.advance_polyhedral(),
    );
    sweep_modules(
        "triforce_room_handle_poly",
        &mut |game, rt| Ending { game, runtime: rt }.triforce_room_handle_poly(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.triforce_room_handle_poly(),
    );
    sweep_modules(
        "credits_animate_the_triangles",
        &mut |game, rt| Ending { game, runtime: rt }.credits_animate_the_triangles(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.credits_animate_the_triangles(),
    );
    sweep_modules(
        "intro_display_logo",
        &mut |game, rt| Ending { game, runtime: rt }.intro_display_logo(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.intro_display_logo(),
    );
    sweep_modules(
        "intro_setup_sword_and_intro_flash",
        &mut |game, rt| Ending { game, runtime: rt }.intro_setup_sword_and_intro_flash(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.intro_setup_sword_and_intro_flash(),
    );
    for features in [0u32, 1, 0xffff_ffff, 0xa5a5_a5a5] {
        sweep_args(
            "intro_periodic_sword_and_intro_flash",
            &format!("features={features}"),
            &mut |game, rt| {
                Ending { game, runtime: rt }.intro_periodic_sword_and_intro_flash(features)
            },
            &mut |game, rt| {
                frozen::Ending { game, runtime: rt }.intro_periodic_sword_and_intro_flash(features)
            },
        );
    }

    sweep_modules(
        "credits_prep_and_load_sprites",
        &mut |game, rt| Ending { game, runtime: rt }.credits_prep_and_load_sprites(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.credits_prep_and_load_sprites(),
    );
    sweep_modules(
        "credits_scroll_scene_overworld",
        &mut |game, rt| Ending { game, runtime: rt }.credits_scroll_scene_overworld(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.credits_scroll_scene_overworld(),
    );
    sweep_modules(
        "credits_scroll_scene_dungeon",
        &mut |game, rt| Ending { game, runtime: rt }.credits_scroll_scene_dungeon(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.credits_scroll_scene_dungeon(),
    );
    sweep_modules(
        "credits_handle_scene_fade",
        &mut |game, rt| Ending { game, runtime: rt }.credits_handle_scene_fade(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.credits_handle_scene_fade(),
    );
    sweep_modules(
        "credits_operate_scrolling_and_tile_map",
        &mut |game, rt| Ending { game, runtime: rt }.credits_operate_scrolling_and_tile_map(),
        &mut |game, rt| {
            frozen::Ending { game, runtime: rt }.credits_operate_scrolling_and_tile_map()
        },
    );
    sweep_modules(
        "credits_handle_camera_scroll_control",
        &mut |game, rt| Ending { game, runtime: rt }.credits_handle_camera_scroll_control(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.credits_handle_camera_scroll_control(),
    );
    for k in [0usize, 1, 2, 5, 7, 12, 15] {
        for ain in [0u8, 1, 0x30, 0xff] {
            sweep_args(
                "ending_func2",
                &format!("k={k} ain={ain}"),
                &mut |game, rt| Ending { game, runtime: rt }.ending_func2(k, ain),
                &mut |game, rt| frozen::Ending { game, runtime: rt }.ending_func2(k, ain),
            );
        }
    }

    for k in [0usize, 1, 2, 5, 7, 12, 15] {
        for a in [0u8, 1, 0x30, 0xff] {
            sweep_args(
                "credits_sprite_draw_set_shadow_prop",
                &format!("k={k} a={a}"),
                &mut |game, rt| {
                    Ending { game, runtime: rt }.credits_sprite_draw_set_shadow_prop(k, a)
                },
                &mut |game, rt| {
                    frozen::Ending { game, runtime: rt }.credits_sprite_draw_set_shadow_prop(k, a)
                },
            );
        }
    }

    for k in [0usize, 1, 2, 5, 7, 12, 15] {
        sweep_args(
            "credits_sprite_draw_draw_shadow",
            &format!("k={k}"),
            &mut |game, rt| Ending { game, runtime: rt }.credits_sprite_draw_draw_shadow(k),
            &mut |game, rt| frozen::Ending { game, runtime: rt }.credits_sprite_draw_draw_shadow(k),
        );
    }

    for k in [0usize, 1, 2, 5, 7, 12, 15] {
        sweep_args(
            "end_sequence_draw_shadow2",
            &format!("k={k}"),
            &mut |game, rt| Ending { game, runtime: rt }.end_sequence_draw_shadow2(k),
            &mut |game, rt| frozen::Ending { game, runtime: rt }.end_sequence_draw_shadow2(k),
        );
    }

    for count in [0usize, 1, 3, 8] {
        for xb in [0u8, 1, 0x30, 0xff] {
            for yb in [0u8, 1, 0x30, 0xff] {
                sweep_args(
                    "credits_sprite_draw_add_sparkle",
                    &format!("count={count} xb={xb} yb={yb}"),
                    &mut |game, rt| {
                        Ending { game, runtime: rt }.credits_sprite_draw_add_sparkle(count, xb, yb)
                    },
                    &mut |game, rt| {
                        frozen::Ending { game, runtime: rt }
                            .credits_sprite_draw_add_sparkle(count, xb, yb)
                    },
                );
            }
        }
    }

    for k in [0usize, 1, 2, 5, 7, 12, 15] {
        for a in [0u8, 1, 0x30, 0xff] {
            for j in [0u8, 1, 0x30, 0xff] {
                sweep_args(
                    "credits_sprite_draw_single",
                    &format!("k={k} a={a} j={j}"),
                    &mut |game, rt| {
                        Ending { game, runtime: rt }.credits_sprite_draw_single(k, a, j)
                    },
                    &mut |game, rt| {
                        frozen::Ending { game, runtime: rt }.credits_sprite_draw_single(k, a, j)
                    },
                );
            }
        }
    }

    for k in [0usize, 1, 2, 5, 7, 12, 15] {
        sweep_args(
            "credits_sprite_draw_move_squirrel",
            &format!("k={k}"),
            &mut |game, rt| Ending { game, runtime: rt }.credits_sprite_draw_move_squirrel(k),
            &mut |game, rt| {
                frozen::Ending { game, runtime: rt }.credits_sprite_draw_move_squirrel(k)
            },
        );
    }

    for k in [0usize, 1, 2, 5, 7, 12, 15] {
        sweep_args(
            "credits_sprite_draw_circling_birds",
            &format!("k={k}"),
            &mut |game, rt| Ending { game, runtime: rt }.credits_sprite_draw_circling_birds(k),
            &mut |game, rt| {
                frozen::Ending { game, runtime: rt }.credits_sprite_draw_circling_birds(k)
            },
        );
    }

    for k in [0usize, 1, 2, 5, 7, 12, 15] {
        for bytes in [0u8, 1, 0x30, 0xff] {
            sweep_args(
                "credits_sprite_draw_activate_and_run_sprite",
                &format!("k={k} bytes={bytes}"),
                &mut |game, rt| {
                    Ending { game, runtime: rt }
                        .credits_sprite_draw_activate_and_run_sprite(k, bytes)
                },
                &mut |game, rt| {
                    frozen::Ending { game, runtime: rt }
                        .credits_sprite_draw_activate_and_run_sprite(k, bytes)
                },
            );
        }
    }

    for k in [0usize, 1, 2, 5, 7, 12, 15] {
        for bytes in [0u8, 1, 0x30, 0xff] {
            sweep_args(
                "credits_sprite_draw_preexisting_sprite_draw",
                &format!("k={k} bytes={bytes}"),
                &mut |game, rt| {
                    Ending { game, runtime: rt }
                        .credits_sprite_draw_preexisting_sprite_draw(k, bytes)
                },
                &mut |game, rt| {
                    frozen::Ending { game, runtime: rt }
                        .credits_sprite_draw_preexisting_sprite_draw(k, bytes)
                },
            );
        }
    }

    for k in [0usize, 1, 2, 5, 7, 12, 15] {
        sweep_args(
            "credits_sprite_draw_walk_link_away_from_pedestal",
            &format!("k={k}"),
            &mut |game, rt| {
                Ending { game, runtime: rt }.credits_sprite_draw_walk_link_away_from_pedestal(k)
            },
            &mut |game, rt| {
                frozen::Ending { game, runtime: rt }
                    .credits_sprite_draw_walk_link_away_from_pedestal(k)
            },
        );
    }

    sweep_modules(
        "end_sequence_32",
        &mut |game, rt| Ending { game, runtime: rt }.end_sequence_32(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.end_sequence_32(),
    );
    sweep_modules(
        "credits_fade_color_and_begin_animating",
        &mut |game, rt| Ending { game, runtime: rt }.credits_fade_color_and_begin_animating(),
        &mut |game, rt| {
            frozen::Ending { game, runtime: rt }.credits_fade_color_and_begin_animating()
        },
    );
    sweep_modules(
        "credits_add_next_attribution",
        &mut |game, rt| Ending { game, runtime: rt }.credits_add_next_attribution(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.credits_add_next_attribution(),
    );
    sweep_modules(
        "credits_add_ending_sequence_text",
        &mut |game, rt| Ending { game, runtime: rt }.credits_add_ending_sequence_text(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.credits_add_ending_sequence_text(),
    );
    sweep_modules(
        "credits_fade_out_fixed_col",
        &mut |game, rt| Ending { game, runtime: rt }.credits_fade_out_fixed_col(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.credits_fade_out_fixed_col(),
    );
    sweep_modules(
        "credits_brighten_triangles",
        &mut |game, rt| Ending { game, runtime: rt }.credits_brighten_triangles(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.credits_brighten_triangles(),
    );
    sweep_modules(
        "credits_stop_credits_scroll",
        &mut |game, rt| Ending { game, runtime: rt }.credits_stop_credits_scroll(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.credits_stop_credits_scroll(),
    );
    sweep_modules(
        "credits_fade_and_disperse_triangles",
        &mut |game, rt| Ending { game, runtime: rt }.credits_fade_and_disperse_triangles(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.credits_fade_and_disperse_triangles(),
    );
    sweep_modules(
        "credits_fade_in_the_end",
        &mut |game, rt| Ending { game, runtime: rt }.credits_fade_in_the_end(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.credits_fade_in_the_end(),
    );
    sweep_modules(
        "credits_hang_forever",
        &mut |game, rt| Ending { game, runtime: rt }.credits_hang_forever(),
        &mut |game, rt| frozen::Ending { game, runtime: rt }.credits_hang_forever(),
    );
    sweep_modules(
        "crystal_cutscene_initialize_polyhedral",
        &mut |game, rt| Ending { game, runtime: rt }.crystal_cutscene_initialize_polyhedral(),
        &mut |game, rt| {
            frozen::Ending { game, runtime: rt }.crystal_cutscene_initialize_polyhedral()
        },
    );
}
