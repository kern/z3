#!/bin/sh
# A C program that puts questions about the quest's rules to the original game.
set -eu

out=build/c-rules
mkdir -p $out
# This list is private to a function, so its text is copied.
sed -n '/kSecretSubst_Tab0\[64\]/,/};/p' c/src/sprite.c >$out/secrets.inc
flags="-O1 -Wno-everything -Wno-deprecated-non-prototype -I c $(sdl2-config --cflags) -I $out -fsanitize=bounds -fno-sanitize-recover=all"
objects=
files=
# The files with answers include overworld.c, sprite.c, dungeon.c and messaging.c.
for file in c/oracle/rule_answers.c c/oracle/rule_answers_sprites.c \
  c/oracle/rule_answers_rooms.c c/oracle/rule_answers_story.c \
  c/oracle/c_oracle.c c/src/ancilla.c c/src/attract.c c/src/audio.c \
  c/src/ending.c c/src/hud.c c/src/load_gfx.c c/src/misc.c c/src/nmi.c \
  c/src/overlord.c c/src/player.c c/src/player_oam.c c/src/poly.c c/src/select_file.c \
  c/src/spc_player.c c/src/sprite_main.c c/src/tagalong.c c/src/tile_detect.c \
  c/src/util.c c/src/zelda_rtl.c c/snes/dma.c c/snes/dsp.c c/snes/ppu.c \
  c/third_party/opus-1.3.1-stripped/opus_decoder_amalgam.c; do
  object=$out/$(basename "$file" .c).o
  files="$files $file"
  objects="$objects $object"
done
cores=$(getconf _NPROCESSORS_ONLN 2>/dev/null || echo 4)
# shellcheck disable=SC2016
printf '%s\n' $files | xargs -P "$cores" -I '{}' sh -c \
  'clang $1 -c "$2" -o "$3/$(basename "$2" .c).o"' compile "$flags" '{}' "$out"
clang -fsanitize=bounds $objects -lm -o $out/rule_answers
