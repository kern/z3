#!/bin/sh
# Compares everything with the C version. Runs from a clean checkout with
# zelda3.sfc and zelda3_assets.dat in the main folder.
#
# Checks that do not depend on each other run side by side. All of a group are
# finished before a failure ends the run, and each failure shows its output.
set -eu
cd "$(dirname "$0")/.."

root=$(pwd)
cores=$(getconf _NPROCESSORS_ONLN 2>/dev/null || echo 4)
jobs=${Z3_PARITY_JOBS:-$(((cores + 1) / 2))}
assets=zelda3_assets.dat
c=build/c-oracle
logs=$(mktemp -d "${TMPDIR:-/tmp}/z3-parity.XXXXXX")
trap 'rm -rf "$logs"' EXIT

run_one='
  log=$(mktemp "$1/check.XXXXXX")
  begun=$(date +%s)
  if sh -c "$2" >"$log" 2>&1; then
    printf "ok %4ss  %s\n" "$(($(date +%s) - begun))" "$2"
    # Checks that say what they compared are worth reading.
    case $2 in *"/check_"* | *"/export_"* | *sweeps.sh | *test-gpu.sh) tail -n 1 "$log" | cut -c1-200 | sed "s/^/          /" ;; esac
  else
    printf "FAILED     %s\n" "$2"
    tail -n 60 "$log"
    echo "$2" >>"$1/failed"
  fi'

# Runs the commands given as lines, so many at a time.
together() {
  tr '\n' '\0' | xargs -0 -n 1 -P "$1" sh -c "$run_one" check "$logs"
  if [ -f "$logs/failed" ]; then
    echo "these checks failed:" >&2
    cat "$logs/failed" >&2
    exit 1
  fi
}

echo "== C references, format and sources"
together "$jobs" <<END
scripts/test-c-oracle.sh
scripts/build-strict-oracle.sh
scripts/build-rule-oracle.sh
cargo fmt --all --check
ruby scripts/audit-rust-port.rb
ruby scripts/audit-quest-boundary.rb
ruby scripts/audit-spc-mapping.rb
ruby scripts/audit-spc-data.rb
ruby scripts/audit-swim-state.rb
ruby scripts/audit-garnish-state.rb
ruby scripts/audit-controller-state.rb
ruby scripts/audit-inventory-receipt.rb
ruby scripts/audit-recording-abi.rb
ruby scripts/audit-recorder-reference.rb
ruby scripts/test-replay-ranges.rb
ruby scripts/test-recording-sweeps.rb
END

echo "== Builds"
together 3 <<END
cargo clippy --workspace --all-targets -- -D warnings
cargo build --profile parity --workspace --all-targets
cargo build --release --workspace --all-targets
END

# The ignored tests are those that need the C references. The one that needs a
# graphics card runs on its own, so that a machine without one can say so.
gpu=gpu_blit_and_multipass_history_readback_matches_generated_pixels
bin=target/parity
fast=target/release
echo "== Tests, single parts and rules"
together "$jobs" <<END
cargo test --profile parity --workspace -- --include-ignored --skip $gpu
cargo test --release --workspace -- --include-ignored --skip $gpu
scripts/test-gpu.sh
$c/audio_passive_oracle $assets
$bin/check_runtime_snapshots
$bin/check_recording_file $c/recorder_file_oracle $assets
$bin/check_oracle $c/stream_oracle $assets
$bin/check_integrated_frame $c/stream_oracle $assets 2000
$bin/check_features $c/stream_oracle $assets
$bin/check_spc $c/spc_oracle
$bin/check_cpu $c/cpu_oracle
$bin/check_spc_player $c/spc_player_oracle $assets
$bin/check_poly $c/poly_oracle
$bin/check_player_oam $c/player_oam_oracle
$bin/check_player_oam_main $c/player_oam_main_oracle
$bin/check_positions $c/position_oracle
$bin/check_stripes $c/stripe_oracle
$bin/check_sprite_state $c/sprite_state_oracle
$bin/check_garnish
$bin/check_tile_maps $c/tile_map_oracle
$bin/check_oam_allocator $c/oam_allocator_oracle
$bin/check_ancilla_oam $c/ancilla_oam_oracle
$bin/check_tile_detect $c/tile_detect_oracle
$bin/check_overlord $c/overlord_oracle
$bin/check_overlord_state $c/overlord_state_oracle $assets
$bin/check_tagalong $c/tagalong_oracle
$bin/check_select_file $c/select_file_oracle $assets
$bin/check_hud $c/hud_oracle $assets
$bin/check_misc $c/misc_oracle $assets
$bin/check_overworld_decompress $c/overworld_decompress_oracle
$bin/inspect_rom zelda3.sfc
$fast/export_sounds $c/sound_book_oracle $assets
END

# The game itself keeps its saves in the folder it is started in, which must
# not be the one with the player's own.
play=$logs/play
mkdir "$play"
cp "$assets" zelda3.sfc "$play/"
quest="SDL_VIDEODRIVER=dummy SDL_AUDIODRIVER=dummy $root/$bin/z3-play --watch --frames 2000 --saves $play/quests"
echo "== The program that plays every quest"
together "$jobs" <<END
$quest shores
$quest garden
$quest clockwork | grep 'won: true'
$quest lamp | grep 'won: true'
$quest original --assets $play/zelda3_assets.dat
$quest garden --drawn --saves $play/drawn
$root/$bin/z3-play --saves $play --export-sprites $play/sheet.png && $quest clockwork --sprites $play/sheet.png --saves $play/sheet | grep 'won: true'
END

echo "== The game, and every quest rule against C"
# The rule check uses all processors itself.
together 1 <<END
cd $play && SDL_VIDEODRIVER=dummy SDL_AUDIODRIVER=dummy $root/$bin/z3 --config $root/scripts/parity.toml --frames 600 zelda3.sfc
$fast/check_rules $c/stream_oracle $assets
$fast/check_scenes $c/stream_oracle $assets ${Z3_SCENE_SEED:-1}
$fast/check_scenes $c/stream_oracle $assets ${Z3_SCENE_SEED:-1} 131071
END

echo "== All recordings, whole: picture, sound, memory and saved states"
# Uses all processors itself. What C has is kept in build/c-answers and made again
# when C, the assets or a recording change.
together 1 <<END
$fast/check_recordings $c/replay_fingerprints $assets
END
echo "everything is the same as in C"
