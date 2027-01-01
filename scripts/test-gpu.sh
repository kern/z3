#!/bin/sh
# Draws with the graphics card and compares every dot. A machine without one
# skips this, and the last line says so.
set -eu
cd "$(dirname "$0")/.."

test=gpu_blit_and_multipass_history_readback_matches_generated_pixels
log=$(Z3_GPU_OPTIONAL=1 cargo test --profile parity -p z3-host --lib -- \
  --ignored --nocapture "$test" 2>&1) || {
  echo "$log"
  exit 1
}
echo "$log"
case $log in
*"no graphics card to test"*) echo "SKIPPED: this machine has no graphics card" ;;
*"1 passed"*) echo "the graphics card draws every dot as expected" ;;
*)
  echo "the test did not run"
  exit 1
  ;;
esac
