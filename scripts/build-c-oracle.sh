#!/bin/sh
# Builds the C version, and the small programs that answer the parity check's
# questions from it.
set -eu

out=build/c-oracle
mkdir -p $out
CFLAGS="-O2 -Werror -Wno-deprecated-non-prototype" make -C c -j8 CC=clang zelda3

flags="-O2 -Werror -Wno-deprecated-non-prototype -fPIC -I c $(sdl2-config --cflags)"
clang -c $flags c/oracle/c_oracle.c -o $out/c_oracle.o
clang -dynamiclib -o $out/libz3c_oracle.dylib $out/c_oracle.o \
  c/src/ancilla.o c/src/attract.o c/src/audio.o c/src/dungeon.o c/src/ending.o \
  c/src/hud.o c/src/load_gfx.o c/src/messaging.o c/src/misc.o c/src/nmi.o \
  c/src/overlord.o c/src/overworld.o c/src/player.o c/src/player_oam.o c/src/poly.o \
  c/src/select_file.o c/src/spc_player.o c/src/sprite.o c/src/sprite_main.o \
  c/src/tagalong.o c/src/tile_detect.o c/src/util.o c/src/zelda_rtl.o \
  c/snes/dma.o c/snes/dsp.o c/snes/ppu.o \
  c/third_party/opus-1.3.1-stripped/opus_decoder_amalgam.o \
  $(sdl2-config --libs) -lm

# Programs that ask the whole game.
for name in smoke_oracle \
  stream_oracle \
  replay_fingerprints \
  audio_passive_oracle \
  recorder_file_oracle \
  recorder_replay_oracle \
  swim_state_oracle \
  inventory_receipt_oracle \
  garnish_oracle \
  position_oracle \
  stripe_oracle \
  sprite_state_oracle \
  tile_map_oracle \
  oam_allocator_oracle \
  ancilla_oam_oracle \
  overlord_state_oracle \
  select_file_oracle \
  hud_oracle \
  misc_oracle \
  overworld_decompress_oracle; do
  clang $flags c/oracle/$name.c -L$out -lz3c_oracle -Wl,-rpath,@loader_path -lm -o $out/$name
done

# Programs that ask single files of it.
alone() {
  name=$1
  shift
  clang $flags c/oracle/$name.c "$@" -lm -o $out/$name
}
alone spc_oracle c/snes/spc.o
alone cpu_oracle c/snes/cpu.o
alone spc_player_oracle c/src/spc_player.o c/snes/dsp.o
alone sound_book_oracle c/src/spc_player.o c/snes/dsp.o
alone spc_phrase_oracle c/snes/dsp.o
alone spc_pattern_oracle c/snes/dsp.o
alone spc_sfx_oracle c/snes/dsp.o
alone spc_data_oracle c/snes/dsp.o
alone poly_oracle c/src/poly.o
alone player_oam_oracle c/src/player_oam.o
alone player_oam_main_oracle c/src/player_oam.o
alone tile_detect_oracle c/src/tile_detect.o
alone overlord_oracle c/src/overlord.o
alone tagalong_oracle c/src/tagalong.o
