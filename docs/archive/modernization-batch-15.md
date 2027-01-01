# Modernization batch 15: the engine and the quest are separate crates

> Continued in [the boundary index](../quest-engine-boundary.md), which describes the
> crates as they are now. The numbers under Verification are from this batch.

Parent baseline: [batch 14](modernization-batch-14.md).

| Crate | Holds |
| --- | --- |
| `z3-engine` | Movement, combat, items, rooms, map, menus, text, graphics |
| `z3-console` | Picture and sound chips, saves, recordings, the frame loop |
| `z3-game` | The original quest: characters, bosses, followers, cutscenes, title, file select, credits, story state, story tables |
| `z3-demo` | "The Lamp Keeper", a tiny second quest that proves the boundary |

`z3-game` and `z3-demo` depend on `z3-engine`. The reverse is impossible: Cargo
rejects the cycle. The engine's tests do not use the original quest either:
those that check its rules live in `z3-game/src/original_rules_tests/`.

## The two interfaces

- `Quest` (`z3-engine/src/quest.rs`) answers questions with plain data: which
  song a room plays, what an item's message is, whether a follower may enter.
  Every method has a neutral default. Answers depend only on the arguments.
- `QuestScenes` (`z3-engine/src/scenes.rs`) runs code: characters, followers,
  scenes and the quest's own main modules. Only `run_module` is required.

A quest keeps its progress in a type implementing `QuestState`, which maps each
field to its place in the original. It is therefore part of saves, snapshots and the
comparison with C, like the engine's own state.

## Writing a quest

`crates/z3-demo/src/lib.rs` is the worked example.

1. Implement `QuestState` for your progress type, through `Stored`.
2. Implement `Quest`, returning that state from `new_state`.
3. Implement `QuestScenes`. Module 0 runs first: call `prepare_session`, set up
   the save block, then switch to module 5 to load the game.
4. Build the quest's asset file with `ContentPack` (`z3-engine/src/content.rs`):
   rooms, who is in them, chests, messages, graphics sheets, and outdoor screens
   and blocks. `replace` swaps any other table whole.
5. Create the runtime with `NativeRuntime::for_quest` and the host with
   `NativeGameServices::<YourScenes>::new`.

To look at a frame of the demo, run from the repository root:

    cargo run -p z3-demo --example snapshot -- 200 frame.ppm

## What stays in the engine, and why

- **Item mechanics.** Swords, bottles, medallions, equipment and the receipt
  table are the engine's toolbox, including the pendant and crystal prizes. A
  quest adds items of its own with `new_item` (numbers from 76) and takes over
  what any tool does with `use_tool`.
- **The asset format.** The engine defines how rooms, graphics and text are
  stored; each quest supplies the file. Numbers of shared pictures, palettes and
  the cursor variants of text menus are part of that format.

Function names that came from places or characters of the original were replaced
by neutral ones; `scripts/audit-rust-port.rb` lists each with its C name.

## Going past the original's limits

Each is a rule with the original's value as its default, so the original quest
and its comparison with C are unaffected.

- **Characters.** `character_groups` asks for up to 8 groups of sixteen
  (`z3-engine/src/groups.rs`). All character code works on sixteen fixed slots,
  so the other groups are swapped into those slots while they run. Each draws on
  its own list of 128 cels. Rooms and outdoor areas fill one group after
  another, and weapons, thrown objects, "room is clear" checks and save states
  cover them all. Code of a quest that compares characters with each other sees
  only its own group unless it calls `enter_group`.
- **Item menu.** `menu_pages` asks for up to 8 pages of 20 cells; `menu_cell`
  numbers them. Only the first page can be rearranged by the player.

## Limits

- Still as on the SNES, for every quest: effect pools (10 weapon effects, 8
  controllers), 256 kinds of character, 320 rooms, 160 outdoor screens, 8-bit
  counters, video memory, and the size of the picture.
- A group's defeated characters are remembered per room for the last four
  rooms, as in the original.
- The demo has its own room, characters, words, item, menu page and tool, but
  borrows pictures and sounds from `zelda3_assets.dat`. There is no graphical
  editor; `ContentPack` is used from code.
- `z3-game` keeps its own copies of a few character helpers that also exist in
  the engine's `sprite_effects.rs`.

## Verification

These are the results of that batch. The present checks, which also cover the
27 rules listed below, are described in `quest-engine-boundary.md`.

| Gate | Result |
| --- | --- |
| Workspace tests, including the demo playthrough | 692 passed |
| C-backed ignored tests | 13 passed |
| C checkers from `test-parity.sh` | All 27 passed |
| Audit scripts, `cargo fmt --check` | Passed; all 3,366 C functions accounted for |
| Clippy | Same 83 diagnostics as the parent commit |
| Native host, dummy SDL, 600 frames | Exited cleanly |
| Full recordings: state, pixels and PCM | All 13 passed, 1,073,092 frames |

Deliberate faults: a wrong story-state mapping was rejected on the first frame
and a wrong `is_raining` rule at chapter 1, frame 7108.

**What the recordings cannot show.** Three other rule faults went unnoticed, so
the rules were measured with a recording wrapper. Of the 117 rules the original
answers, 90 give an
answer in the recordings that differs from a blank quest; those are covered.
All five event hooks run. The other 27 are asked only in situations where the
answer is neutral, or never. They were compared with the C source by hand:

`big_doors_are_sealed`, `chapter_save`, `entrance_below_unlisted_holes`,
`entrance_song`, `exit_is_above_doorstep`, `follower_is_waiting`,
`follower_leaves_in_flight`, `follower_leaves_on_death`,
`follower_leaves_on_stairs`, `follower_leaves_outdoors`,
`follower_restarts_outside`, `follower_resumes_at_starting_point`,
`follower_shaken_off_by_dash`, `hides_talking_bird`, `is_prologue`,
`mirror_refusal`, `mosaic_arrival_keeps_song`, `pits_only_hurt`,
`rain_is_loud_on_entry`, `raster_tables`, `resets_world_on_death`,
`room_is_lit`, `room_on_map`, `song_when_mist_clears`, `start_choice_message`,
`start_points`, `unassigned_button_name`.

A covered rule can still hold a wrong value for a case the recordings skip.

The gates were run individually in a separate copy of the tree, not through
`scripts/test-parity.sh`. The two additional audio-observer sweeps were not run,
and no one has played either quest by hand on this build.
