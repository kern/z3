# New engine and lockstep oracle

Two crates start a hardware-independent engine that must recreate the game
frame for frame, checked against the parity-verified port:

| Crate | Depends on | Role |
| --- | --- | --- |
| `z3-engine` | nothing | The new engine: owned, typed state; limits as settings |
| `z3-oracle` | `z3-engine`, `z3-game` | Maps legacy WRAM to engine state; runs both in lockstep |

`z3-game` is unchanged apart from one read-only observation point (below). It
stays the oracle: it matches the C implementation on all 13 reference
recordings, so matching it means matching the original.

## The engine

`z3-engine` has no SNES memory map, no addresses and no emulated devices.
State is ordinary Rust (`GameState`, `Controller`, `ActorPool`, `WorldCoord`).
Limits that shape observable gameplay are in a `Profile`:

| Setting | `Profile::VANILLA` | `Profile::UNLIMITED` |
| --- | --- | --- |
| Actor capacity | 16 slots, spawn fails when full | grows on demand |
| World coordinates | wrap at 16 bits | 64-bit |
| Height | wraps at 8 bits | 64-bit |
| Slot search | highest free slot first | lowest free slot |

Only `VANILLA` promises frame-exact equivalence. New quests and shared worlds
use other profiles with the same code.

`Engine::run_frame` owns the frame pipeline. Its order is the original's:
input normalization, host patches, scheduler, boot, 3D renderer, frame
counter, game logic, vblank latch, vblank work, controller sample. Phases not
yet ported are methods of the `Subsystems` trait.

### Owned so far

- Frame scheduling between gameplay and the 3D renderer, including both the
  original yield rule and the accumulator rule of later recordings.
- Lag frames: vblank skips its commit when logic has not finished.
- Controller sampling, edge detection against the previous raw sample, and
  cancellation of opposing directions.
- The frame counter.
- Actor movement (x, y, height with sub-pixel carries) and slot allocation.

## How the oracle compares

The oracle runs each frame first and snapshots WRAM at every phase boundary
(`FrameCheckpoint`). Then the engine runs the same frame. At each phase it
delegates, the harness:

1. compares every engine field with the snapshot taken **before** that phase,
   which verifies everything the engine computed; and
2. adopts the snapshot taken **after** the phase, standing in for gameplay the
   engine does not implement yet.

The phases visited must match too, so boot, poly and lag decisions are
verified. The first difference stops the run and names the frame, phase and
fields. For example (illustrative output):

```
frame 115 at BeforePoly: phase mismatch, engine expected Some(BeforePoly), oracle reached Some(BeforeGameLogic)
frame 8 at End: 1 field(s) differ
  controller.pressed
    oracle: {A}
    engine: {A, B}
```

Phase-level comparison matters because unported code writes engine-owned
fields mid-frame: overworld transitions reset the frame counter, auto-walk
overrides held buttons, menus consume presses, dungeon transitions force lag.
Comparing only whole frames would report those writes as divergences.

The vblank span is the one place where the engine works alongside a
delegated phase: it keeps its own controller and vblank latch while adopting
everything else. That is sound because only the controller-read code in
`nmi.rs` writes those fields during vblank; every other writer runs in
gameplay modules. Re-check this when adding fields to that span.

### The observation point in `z3-game`

`run_integrated_core_frame` now calls `run_integrated_core_frame_observed`
with `NoFrameObserver`. `ObservedFrameHooks` forwards every `FrameHooks` call
unchanged and in order; observers receive `&Ram` and cannot change the frame.

## Running it

Without assets (part of `cargo test --workspace`):

```sh
cargo test -p z3-oracle --release
```

- 120,000 frames of lockstep across six seeds against the real legacy frame
  loop, scheduler, boot and NMI. Randomized stand-in modules write the same
  owned fields the real modules write. The test asserts the run reached
  poly frames, lag frames and repeated boots.
- Two planted oracle faults, which must be reported at the right phase.
- Actor movement against legacy sprite movement for every velocity byte at
  carry and wrap boundaries, and slot search against legacy for all 65,536
  occupancy patterns.

Each owned rule was also mutated by hand (edge detection, accumulator
overflow, direction cancellation, lag-frame sampling); every mutation was
caught at the frame where it first mattered.

With `zelda3_assets.dat` (whole game):

```sh
cargo run --release -p z3-oracle --bin z3-lockstep -- zelda3_assets.dat --frames 2000
for chapter in $(seq 1 13); do
  cargo run --release -p z3-oracle --bin z3-lockstep -- zelda3_assets.dat --chapter $chapter
done
```

Neither has been run yet: the session that wrote this had no assets. The
power-on run is in `scripts/test-parity.sh`. Add the chapter sweep there once
it has passed locally.

## Porting the next phase

1. Add the fields the phase reads and writes to `GameState`, and map them in
   `z3_oracle::schema` (prefer `z3-game`'s typed views over raw addresses).
2. Implement the phase in `z3-engine` with ordinary types. Quirks the original
   depends on become explicit, named rules, not memory layout.
3. Split the matching `Subsystems` method (and, if needed, add a
   `FrameCheckpoint`) so the oracle checks the new results.
4. Add function-level oracle tests for branches the recordings miss, then run
   the chapter sweep.

Good next slices are sub-phases of game logic with little shared state:
ancilla (effect) movement, actor timers, then whole actor behaviors kind by
kind.

## Limits of the guarantee

- Faithful means faithful to the legacy port, which already has no CPU-timing
  lag.
- Glitches that depend on memory layout (out-of-range table reads, storage
  shared between systems) must be modeled one by one as named rules, or the
  engine is faithful only for play that does not trigger them.
- Recordings do not reach every branch; ported phases need focused vectors.
