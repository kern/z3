// Plays one of the recordings and writes a fingerprint of everything that can
// be seen, heard and remembered after each frame:
//
//   memory, save file and video memory; the picture; the sound; the state of the
//   sound chip; and, where the state is saved and loaded again, the saved state.
//
// The answers never change as long as this program, the assets and the recording
// do not, so `verify recordings` keeps them. It has the same function for them.
//
// With DETAILS, only the last frame is written, but all of it.
#include "oracle/c_oracle.h"

#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

enum {
  kMemory = 0x20000, kSaveFile = 0x2000, kVideo = 0x10000,
  kSnapshot = 275465,
  kFrames = 534,
};

static uint64_t rotate(uint64_t value, int by) {
  return value << by | value >> (64 - by);
}

// Eight lanes, each step of which can be undone: a difference in one place
// always changes the result of its lane.
static uint64_t fingerprint(const uint8_t *data, size_t size) {
  uint64_t lanes[8];
  for (int i = 0; i < 8; i++)
    lanes[i] = (uint64_t)(i + 1) * 0x9e3779b97f4a7c15u;
  uint8_t last[64] = { 0 };
  for (size_t at = 0; at < size; at += 64) {
    const uint8_t *from = data + at;
    if (size - at < 64)
      memcpy(last, from, size - at), from = last;
    for (int i = 0; i < 8; i++) {
      uint64_t word;
      memcpy(&word, from + i * 8, 8);
      lanes[i] = rotate((lanes[i] ^ word) * 0xff51afd7ed558ccdu, 29);
    }
  }
  uint64_t all = size;
  for (int i = 0; i < 8; i++)
    all = rotate((all ^ lanes[i]) * 0xc4ceb9fe1a85ec53u, 31);
  return all ^ all >> 32;
}

static uint64_t together(const uint64_t *parts, size_t count) {
  return fingerprint((const uint8_t *)parts, count * 8);
}

static uint64_t of_state(const uint8_t *state) {
  uint64_t parts[3] = {
    fingerprint(state, kMemory),
    fingerprint(state + kMemory, kSaveFile),
    fingerprint(state + kMemory + kSaveFile, kVideo),
  };
  return together(parts, 3);
}

// Without the bytes that the format has no use for.
static uint64_t of_snapshot(const uint8_t *bytes) {
  // Sound memory, sound chip, transfers, pictures, colors, the places of the four
  // layers, save file, memory.
  enum { kPartCount = 11 };
  static const int kParts[kPartCount][2] = {
    { 27, 65563 }, { 65603, 68627 }, { 68642, 68834 }, { 68834, 134370 },
    { 134380, 134892 }, { 135972, 135976 }, { 135984, 135988 }, { 135996, 136000 },
    { 136008, 136012 }, { 136139, 144331 }, { 144389, 275461 },
  };
  uint64_t parts[kPartCount];
  for (int i = 0; i < kPartCount; i++)
    parts[i] = fingerprint(bytes + kParts[i][0], kParts[i][1] - kParts[i][0]);
  return together(parts, kPartCount);
}

static uint8_t *read_file(const char *path, size_t *length) {
  FILE *file = fopen(path, "rb");
  if (file == NULL || fseek(file, 0, SEEK_END) != 0)
    return NULL;
  long size = ftell(file);
  rewind(file);
  uint8_t *data = size > 0 ? malloc((size_t)size) : NULL;
  if (data == NULL || fread(data, 1, (size_t)size, file) != (size_t)size)
    return NULL;
  fclose(file);
  *length = (size_t)size;
  return data;
}

int main(int argc, char **argv) {
  if (argc != 9) {
    fprintf(stderr, "usage: %s ASSETS RECORDING(1-13) FRAMES SIDE FLAGS SAVE_EVERY LIVE_SOUND DETAILS\n", argv[0]);
    return 2;
  }
  // The game itself prints to stdout.
  FILE *answers = fdopen(dup(STDOUT_FILENO), "wb");
  if (answers == NULL || dup2(STDERR_FILENO, STDOUT_FILENO) < 0)
    return 1;
  int recording = atoi(argv[2]), frames = atoi(argv[3]), side = atoi(argv[4]);
  uint32_t flags = (uint32_t)atoi(argv[5]);
  int save_every = atoi(argv[6]), live_sound = atoi(argv[7]);
  int details = atoi(argv[8]);
  size_t assets_size;
  uint8_t *assets = read_file(argv[1], &assets_size);
  if (assets == NULL || !z3c_initialize(assets, assets_size) ||
      !z3c_load_reference_replay(recording - 1)) {
    fprintf(stderr, "cannot start recording %d\n", recording);
    return 1;
  }
  z3c_configure_features(0, (uint8_t)side);

  size_t width = 256 + (size_t)side * 2, height = flags & 4 ? 240 : 224;
  size_t state_size = z3c_core_state_size();
  uint8_t *state = malloc(state_size), *pixels = malloc(width * height * 64);
  uint8_t *sound = malloc(65536 + 3024), *snapshot = malloc(kSnapshot);
  if (state == NULL || pixels == NULL || sound == NULL || snapshot == NULL)
    return 1;
  for (int frame = 1; frame <= frames; frame++) {
    uint64_t line[5] = { 0 };
    int replaying = z3c_step_replay();
    size_t scale = (size_t)z3c_render_scale(flags);
    size_t size = width * height * 4 * scale * scale;
    memset(pixels, 0, size);
    z3c_render(pixels, width * scale * 4, flags);
    z3c_export_core_state(state, state_size);
    uint64_t seen[2] = { of_state(state), (uint64_t)(replaying != 0) };
    line[0] = together(seen, 2);
    line[1] = fingerprint(pixels, size);

    int16_t samples[kFrames * 2];
    uint8_t queue[75];
    z3c_render_audio(samples);
    line[2] = fingerprint((const uint8_t *)samples, sizeof(samples));
    if (live_sound)
      z3c_export_audio_state(sound);
    else
      z3c_export_audio_state_passive(sound);
    z3c_export_audio_queue(queue);
    uint64_t heard[3] = {
      fingerprint(sound, 65536), fingerprint(sound + 65536, 3024), fingerprint(queue, 75),
    };
    line[3] = together(heard, 3);

    if (save_every != 0 && frame % save_every == 0) {
      if (z3c_save_snapshot(snapshot, kSnapshot) != kSnapshot ||
          !z3c_import_snapshot(snapshot, kSnapshot)) {
        fprintf(stderr, "cannot save and load at frame %d\n", frame);
        return 1;
      }
      line[4] = of_snapshot(snapshot);
    }
    if (!details) {
      if (fwrite(line, sizeof(line), 1, answers) != 1)
        return 1;
    } else if (frame == frames) {
      fwrite(state, state_size, 1, answers);
      fwrite(samples, sizeof(samples), 1, answers);
      fwrite(sound, 65536 + 3024, 1, answers);
      fwrite(queue, sizeof(queue), 1, answers);
      memset(snapshot, 0, line[4] != 0 ? 0 : kSnapshot);
      fwrite(snapshot, kSnapshot, 1, answers);
      fwrite(pixels, size, 1, answers);
    }
  }
  return fclose(answers) != 0;
}
