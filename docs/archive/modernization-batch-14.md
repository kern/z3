# Modernization batch 14: state mapping layer and Rust-owned garnish pool

> Since [the boundary work](../quest-engine-boundary.md): `GameMemory` is `GameState`,
> `LegacyMapped` is `Stored` and works with field names, and the bytes are in
> the engine's `fields/store.rs`; `z3-mapping` only pairs them with addresses.

Parent baseline: `22d91f1` (batch 13).

## Scope

This is the first batch in which gameplay state leaves the WRAM image. It adds
the mapping layer that later domains will use and moves one domain, the garnish
effect pool, onto it. Gameplay behavior and pool capacity are unchanged.

`GameMemory` (`game_memory.rs`, in `z3-engine` since [batch 15](modernization-batch-15.md)) replaces `[u8; WRAM_SIZE]` as the live state
that all game code borrows. It holds the unmigrated WRAM bytes plus each
Rust-owned domain. A domain implements `LegacyMapped`, which maps every one of
its SNES addresses to a field and back. There is one authority per field: the
128 KiB image is produced on demand by `to_image` and consumed by `load_image`,
and is never kept as a second live copy.

`GarnishPool` holds thirty `Garnish` structs. The `byte_fields!` table remains
the only place its addresses appear, and still drives the C schema audit. Raw
slot indices beyond the pool (the overwrite cursor can yield 127) keep reaching
whatever the original layout places there.

Three operations are address-based by nature and go through `legacy_write`:
the title screen's blanket WRAM clear, recorded replay patches, and those
out-of-pool slots.

## Detecting code that bypasses a domain

Vacated WRAM bytes hold a marker (`VACATED`).

- A raw write changes the marker. `NativeRuntime::canonical_state`, which every
  replay frame uses, reports the address and owner.
- A raw read sees the marker instead of a plausible stale value.
- Debug builds also reject raw `Ram` accesses to an owned address at the call.

Limits: a raw write of the marker value itself is not detected in release
builds. `Ram::stream_from` and whole-image borrows are exempt from the debug
check because their extent is only known while decoding.

## Moving the next domain

1. Implement `LegacyMapped` for the new type.
2. Add it to `GameMemory`, `domains` and `domains_mut`.
3. Run the debug tests, then the recordings. Both name any address that is
   still accessed directly.

## Verification

- Checkers exchange complete images with C through `ImageSession`, so whole-WRAM
  comparisons stay unmasked and also run the marker check.
- Tests that compared the raw array now compare complete images.
- The frozen ending reference has one storage-only change: its copy of the
  blanket clear uses `legacy_write_u16`.
- Two deliberate faults were rejected: a wrong mapped countdown value (chapter 1,
  frame 3639, WRAM `0x1f92b`) and a raw write to a vacated byte.

Results on the final source:

| Gate | Result |
| --- | --- |
| Full recordings: state, pixels and PCM | All 13 passed, 1,073,092 frames |
| Workspace tests (debug assertions on) | 675 passed |
| C-backed ignored tests | 12 passed |
| C checkers from `test-parity.sh` | All passed, including 47,359 garnish cases |
| Audit scripts, `cargo fmt --check` | Passed |
| Clippy, with the batch 11 allow-list | Same 43 diagnostics as the parent |
| Native host, dummy SDL, 600 frames | Exited cleanly |

The gates were run individually in a separate copy of the tree, not through
`scripts/test-parity.sh`. The two additional audio-observer sweeps and the GPU
readback test were not run.
