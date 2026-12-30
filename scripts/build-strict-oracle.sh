#!/bin/sh
# A copy of the C reference that stops when it reads or writes outside an array.
# It tells impossible made-up states from real differences.
set -eu

out=build/c-strict
mkdir -p $out
flags='-O1 -fno-common -Wno-everything -I . -I/opt/homebrew/include/SDL2 -D_THREAD_SAFE -DSYSTEM_VOLUME_MIXER_AVAILABLE=0 -DZ3_STRICT_ASSETS -fsanitize=address,bounds,shift -ftrivial-auto-var-init=pattern -fno-sanitize-recover=all'
objects=
for file in oracle/c_oracle.c oracle/stream_oracle.c src/ancilla.c src/attract.c \
  src/audio.c src/dungeon.c src/ending.c src/hud.c src/load_gfx.c \
  src/messaging.c src/misc.c src/nmi.c src/overlord.c src/overworld.c \
  src/player.c src/player_oam.c src/poly.c src/select_file.c src/spc_player.c \
  src/sprite.c src/sprite_main.c src/tagalong.c src/tile_detect.c src/util.c \
  src/zelda_rtl.c snes/dma.c snes/dsp.c snes/ppu.c \
  third_party/opus-1.3.1-stripped/opus_decoder_amalgam.c; do
  object=$out/$(basename "$file" .c).o
  clang $flags -c "$file" -o "$object" &
  objects="$objects $object"
done
wait
clang -fsanitize=address,bounds,shift $objects -lm -o $out/stream_oracle
