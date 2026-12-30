#!/bin/sh
# A C program that puts questions about the quest's rules to the original game.
set -eu

out=build/c-rules
mkdir -p $out
# This list is private to a function, so its text is copied.
sed -n '/kSecretSubst_Tab0\[64\]/,/};/p' src/sprite.c >$out/secrets.inc
flags='-O1 -Wno-everything -I . -I/opt/homebrew/include/SDL2 -D_THREAD_SAFE -DSYSTEM_VOLUME_MIXER_AVAILABLE=0 -fsanitize=bounds -fno-sanitize-recover=all'
objects=
# The files with answers include overworld.c, sprite.c, dungeon.c and messaging.c.
for file in oracle/rule_answers.c oracle/rule_answers_sprites.c \
  oracle/rule_answers_rooms.c oracle/rule_answers_story.c \
  oracle/c_oracle.c src/ancilla.c src/attract.c src/audio.c \
  src/ending.c src/hud.c src/load_gfx.c src/misc.c src/nmi.c \
  src/overlord.c src/player.c src/player_oam.c src/poly.c src/select_file.c \
  src/spc_player.c src/sprite_main.c src/tagalong.c src/tile_detect.c \
  src/util.c src/zelda_rtl.c snes/dma.c snes/dsp.c snes/ppu.c \
  third_party/opus-1.3.1-stripped/opus_decoder_amalgam.c; do
  object=$out/$(basename "$file" .c).o
  clang $flags -c "$file" -o "$object" &
  objects="$objects $object"
done
wait
clang -fsanitize=bounds $objects -lm -o $out/rule_answers
