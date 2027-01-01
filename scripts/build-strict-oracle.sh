#!/bin/sh
# A copy of the C reference that stops when it reads or writes outside an array.
# It tells impossible made-up states from real differences.
set -eu

out=build/c-strict
mkdir -p $out
flags="-O1 -fno-common -Wno-everything -Wno-deprecated-non-prototype -I c $(sdl2-config --cflags) -DZ3_STRICT_ASSETS -fsanitize=address,bounds,shift -ftrivial-auto-var-init=pattern -fno-sanitize-recover=all"
objects=
files=
for file in c/oracle/c_oracle.c c/oracle/stream_oracle.c c/src/ancilla.c c/src/attract.c \
  c/src/audio.c c/src/dungeon.c c/src/ending.c c/src/hud.c c/src/load_gfx.c \
  c/src/messaging.c c/src/misc.c c/src/nmi.c c/src/overlord.c c/src/overworld.c \
  c/src/player.c c/src/player_oam.c c/src/poly.c c/src/select_file.c c/src/spc_player.c \
  c/src/sprite.c c/src/sprite_main.c c/src/tagalong.c c/src/tile_detect.c c/src/util.c \
  c/src/zelda_rtl.c c/snes/dma.c c/snes/dsp.c c/snes/ppu.c \
  c/third_party/opus-1.3.1-stripped/opus_decoder_amalgam.c; do
  object=$out/$(basename "$file" .c).o
  files="$files $file"
  objects="$objects $object"
done
cores=$(getconf _NPROCESSORS_ONLN 2>/dev/null || echo 4)
# shellcheck disable=SC2016
printf '%s\n' $files | xargs -P "$cores" -I '{}' sh -c \
  'clang $1 -c "$2" -o "$3/$(basename "$2" .c).o"' compile "$flags" '{}' "$out"
clang -fsanitize=address,bounds,shift $objects -lm -o $out/stream_oracle
