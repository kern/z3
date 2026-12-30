// Plays single songs and effects with the original's sound driver.
// Usage: sound_book_oracle ASSETS
// Reads requests of five 32-bit numbers: bank, port, value, frames and how
// long the request is held. Answers with 16-bit stereo samples.
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "src/types.h"
#include "src/spc_player.h"

enum { kAssetCount = 165, kFrame = 534 * 2 };

static uint32_t read_u32(const uint8_t *p) {
  return (uint32_t)p[0] | (uint32_t)p[1] << 8 | (uint32_t)p[2] << 16 |
         (uint32_t)p[3] << 24;
}

int main(int argc, char **argv) {
  FILE *f = argc == 2 ? fopen(argv[1], "rb") : NULL;
  if (f == NULL || fseek(f, 0, SEEK_END) != 0)
    return 2;
  long size = ftell(f);
  uint8_t *assets = size > 0 ? malloc((size_t)size) : NULL;
  if (assets == NULL || fseek(f, 0, SEEK_SET) != 0 ||
      fread(assets, (size_t)size, 1, f) != 1)
    return 2;
  fclose(f);
  // The song banks are the first three assets.
  const uint8_t *banks[3];
  size_t offset = 88 + kAssetCount * 4 + read_u32(assets + 84);
  for (int i = 0; i < 3; i++) {
    offset = (offset + 3) & ~(size_t)3;
    banks[i] = assets + offset;
    offset += read_u32(assets + 88 + i * 4);
  }

  uint32_t request[5];
  while (fread(request, sizeof(request), 1, stdin) == 1) {
    if (request[0] >= 3 || request[1] >= 4)
      return 2;
    SpcPlayer *player = SpcPlayer_Create();
    SpcPlayer_Initialize(player);
    SpcPlayer_Upload(player, banks[0]);
    if (request[0] != 0)
      SpcPlayer_Upload(player, banks[request[0]]);
    for (uint32_t frame = 0; frame < request[3]; frame++) {
      int16_t samples[kFrame];
      player->input_ports[request[1]] = frame < request[4] ? request[2] : 0;
      SpcPlayer_GenerateSamples(player);
      dsp_getSamples(player->dsp, samples, 534, 2);
      if (fwrite(samples, sizeof(samples), 1, stdout) != 1)
        return 1;
    }
    fflush(stdout);
    dsp_free(player->dsp);
    free(player);
  }
  return 0;
}
