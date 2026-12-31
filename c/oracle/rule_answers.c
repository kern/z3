#include "src/types.h"
#include "src/load_gfx.h"

// Arriving outdoors also unpacks pictures, which no rule depends on. The kind
// of animated ground is noted instead.
static int g_animated_tiles;
#define DecompressAnimatedOverworldTiles(tiles) (g_animated_tiles = (tiles))
#define InitializeTilesets() ((void)0)

// Includes the original file, to reach what is private to it.
#include "src/overworld.c"
#include "src/hud.h"
#include "oracle/c_oracle.h"
#include "oracle/rule_answers.h"

static void empty(void) {
  memset(g_ram, 0, 0x20000);
}

static void answer_layout(void) {
#define LIST(name, table, count) \
  for (int i = 0; i < count; i++) \
    printf("world_layout\t\t\t" name ".%d\t0x%x\n", i, (uint16)table[i])
  LIST("heads", kOverworldAreaHeads, 64);
  LIST("origin_x", kOverworld_OffsetBaseX, 64);
  LIST("origin_y", kOverworld_OffsetBaseY, 64);
  LIST("scroll_x", kOverworld_LeftRightScrollTarget, 64);
  LIST("scroll_y", kOverworld_UpDownScrollTarget, 64);
  LIST("edge_offsets", kSwitchAreaTab1, 256);
  LIST("bombed_entrances", kSecondaryOverlayPerOw, 128);
}

static void answer_colors(void) {
  for (int screen = 0; screen < 0x82; screen++) {
    for (int area = 0x17f; area < 0x190; area++) {
      empty();
      overworld_screen_index = screen;
      dungeon_room_index = area == 0x17f ? 0 : area;
      printf("backdrop_color\t%x %x\t\t\t0x%x\n", screen, dungeon_room_index, Palette_GetOwBgColor());
    }
  }
}

static void answer_lasting_changes(void) {
  // The other screens have none; the original game stops there.
  static const uint8 none[] = {114, 115, 116, 117, 118, 122, 124, 125, 126, 127};
  for (int screen = 0; screen < 128; screen++) {
    if (memchr(none, screen, sizeof(none)))
      continue;
    static uint8 before[0x20000];
    memset(g_ram, 0xa5, sizeof(before));
    overworld_screen_index = screen;
    memcpy(before, g_ram, sizeof(before));
    Overworld_LoadEventOverlay();
    printf("draw_lasting_change\t%x\t\teffect\t", screen);
    for (int i = 0; i < 0x20000; i++) {
      if (g_ram[i] != before[i])
        printf("%x=%02x ", i, g_ram[i]);
    }
    printf("\n");
  }
}

static void answer_arrivals(void) {
  static const uint8 rooms[] = {0, 1, 4, 0xd, 0x12, 0x18, 0x1f, 0x2f, 0xe1, 0xe3};
  static const uint8 progress[] = {0, 1, 2, 3};
  for (int screen = 0; screen < 0x80; screen++) {
    for (int story = 0; story < 64; story++) {
      for (int i = 0; i < sizeof(rooms); i++) {
        empty();
        uint8 stage = progress[story & 3], sword = story & 4 ? 0x40 : 0;
        uint8 dark = story & 8 ? 0x40 : 0, pearl = story >> 4 & 1;
        uint8 song = story & 32 ? 0xf2 : 0;
        // Coming back from a special area leads to whatever screen was left.
        main_module_index = 9;
        overworld_screen_index_spexit = overworld_area_index_spexit = screen;
        dungeon_room_index = rooms[i];
        sram_progress_indicator = stage;
        savegame_has_master_sword_flags = sword;
        savegame_is_darkworld = dark;
        link_item_moon_pearl = pearl;
        queued_music_control = song;
        PreOverworld_LoadProperties();
        for (int part = 0; part < 2; part++)
          printf("outdoor_arrival\t%x %x\tf3c5=%x,f300=%x,f3ca=%x,f357=%x,132=%x\t%s\t0x%x\n",
                 screen, rooms[i], stage, sword, dark, pearl, song,
                 part ? "animated_tiles" : "song", part ? g_animated_tiles : queued_music_control);
      }
    }
  }
}

static void answer_item_names(void) {
  for (int item = 1; item <= 20; item++) {
    for (int level = 1; level <= 8; level++) {
      if (level > (item == 16 ? 8 : item == 1 ? 4 : item == 13 ? 3 : item == 5 || item == 20 ? 2 : 1))
        continue;
      empty();
      hud_cur_item = item;
      link_item_bow = link_item_mushroom = link_item_flute = link_item_mirror = level;
      link_item_bottle_index = 1;
      link_bottle_info[0] = level;
      Hud_DrawSelectedYButtonItem();
      for (int i = 0; i < 16; i++)
        printf("item_name\t%x %x\t\t%d\t0x%x\n", item, level, i,
               uvram_screen.row[8 + i / 8].col[22 + i % 8]);
    }
  }
}

// With the feature that puts an item on each button, and none on this one.
static void answer_unassigned_button(void) {
  empty();
  enhanced_features0 = kFeatures0_SwitchLR;
  joypad1L_last = kJoypadL_X;
  Hud_DrawSelectedYButtonItem();
  for (int i = 0; i < 16; i++)
    printf("unassigned_button_name\t\t\t%d\t0x%x\n", i, uvram_screen.row[8 + i / 8].col[22 + i % 8]);
}

static void answer_passages(void) {
  static const uint16 tiles[] = {0x105, 0x1e4, 0xad, 0xb9, 0x17c, 0x20};
  const uint16 *pieces = GetMap16toMap8Table();
  for (int i = 0; i < 0x82 * 6; i++) {
    int screen = i / 6, tile = tiles[i % 6], block = 0;
    while ((pieces[block * 4] & 0x1ff) != tile)
      block++;
    empty();
    overworld_screen_index = screen;
    for (int at = 0; at < 0x1000; at++)
      dung_bg2[at] = block;
    Overworld_CheckSpecialSwitchArea();
    bool given = main_module_index == 11;
    printf("hidden_passage\t%x %x\t\tgiven\t%s\n", screen, tile, given ? "true" : "false");
    if (given) {
      printf("hidden_passage\t%x %x\t\t.direction\t0x%x\n", screen, tile, link_direction);
      printf("hidden_passage\t%x %x\t\t.area\t0x%x\n", screen, tile, dungeon_room_index);
    }
  }
}

static void answer_drift(void) {
  static const uint8 layers[] = {0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9a, 0x9b, 0x9c, 0x9d, 0x9e, 0x9f, 0xb5, 0xbe};
  for (int i = 0; i < sizeof(layers); i++) {
    empty();
    overlay_index = layers[i];
    overworld_screen_index = 0x47;  // where nothing else moves the layer
    link_x_vel = link_y_vel = 4;
    ow_scroll_vars0.yend = ow_scroll_vars0.xend = 0x400;
    Overworld_OperateCameraScroll();
    static const char *const drifts[] = {"Own", "Quarter", "Half", "?", "?"};
    printf("overlay_look\t%x\t\tdrift_x\t%s\n", layers[i], drifts[BG1HOFS_copy2]);
    printf("overlay_look\t%x\t\tdrift_y\t%s\n", layers[i], drifts[BG1VOFS_copy2]);
  }
}

static void answer_doorways(void) {
  for (int i = 0; i < 0x85 * 5; i++) {
    int entrance = i / 5, progress = i % 5, song = ZeldaGetEntranceMusicTrack(entrance);
    empty();
    player_is_indoors = 1;
    which_entrance = entrance;
    sram_progress_indicator = progress;
    Dungeon_PrepExitWithSpotlight();
    printf("doorway_song_change\t%x\tf3c5=%x\tgiven\t%s\n", song, progress, music_control ? "true" : "false");
    if (music_control)
      printf("doorway_song_change\t%x\tf3c5=%x\t\t0x%x\n", song, progress, music_control);
  }
}

// A hole that is not on the list, because no area has this number.
static void answer_unlisted_hole(void) {
  memset(g_ram, 0, 0x20000);
  overworld_area_index = 0xffff;
  Overworld_GetPitDestination();
  printf("entrance_below_unlisted_holes\t\t\t\t0x%x\n", which_entrance);
}

static void answer_overworld_rest(void) {
  answer_unlisted_hole();
  answer_doorways();
  answer_drift();
  empty();
  savegame_is_darkworld = 0x40;
  subsubmodule_index = 12;
  Module09_2E_Whirlpool();
  printf("song_for\t1\t\t\t0x%x\n", music_control);
  // A door that the hero may not enter, wherever one is.
  const uint16 *pieces = GetMap16toMap8Table();
  int door = 0;
  while (!LookupInOwEntranceTab(pieces[door * 4 + 2] & 0x1ff, pieces[door * 4 + 3] & 0x1ff))
    door++;
  empty();
  for (int i = 0; i < 0x80 * 0x1000 && !dialogue_message_index; i++) {
    overworld_screen_index = overworld_area_index = i >> 12;
    overworld_offset_mask_y = 0x1f0;
    overworld_offset_mask_x = 0x3e;
    link_x_coord = (i & 31) * 16;
    link_y_coord = (i >> 5 & 31) * 16;
    link_direction_facing = 2;
    link_pose_for_item = 1;
    dung_bg2[(link_y_coord + 7 & 0x1f0) * 4 + (link_x_coord >> 4)] = door;
    Overworld_UseEntrance();
  }
  printf("system_message\t7\t\t\t0x%x\n", dialogue_message_index);

  for (int room = 0; room < 0x18a; room++) {
    if (room >= 0x128 && room < 0x180)
      continue;
    empty();
    link_y_coord_exit = 0x100;
    dungeon_room_index = room;
    LoadCachedEntranceProperties();
    printf("exit_is_above_doorstep\t%x\t\t\t%s\n", room, link_y_coord == 0xf0 ? "true" : "false");
  }
  for (int screen = 0; screen < 0x80; screen++) {
    for (int by_mirror = 0; by_mirror < 2; by_mirror++) {
      // On misty screens the layer always shows, and nobody asks.
      empty();
      overworld_screen_index = screen;
      sram_progress_indicator = 2;
      submodule_index = by_mirror ? 35 : 0;
      Overworld_LoadOverlays2();
      if (BYTE(overlay_index) == 0x96)
        printf("shows_every_overlay\t%x %x\t\t\t%s\n", screen, by_mirror, TS_copy ? "true" : "false");
    }
  }
  for (int screen = 0; screen < 0x80; screen++) {
    bool needed = false;
    for (int pos = 0; pos < 0x2000 && !needed; pos += 2) {
      uint8 sounds[2];
      for (int bomb = 0; bomb < 2; bomb++) {
        empty();
        overworld_screen_index = screen;
        follower_indicator = bomb ? 13 : 0;
        Overworld_RevealSecret(pos);
        sounds[bomb] = sound_effect_2;
      }
      needed = sounds[0] != sounds[1];
    }
    printf("secret_needs_bomb_follower\t%x\t\t\t%s\n", screen, needed ? "true" : "false");
  }
}

void answer_from_overworld(void) {
  answer_layout();
  answer_colors();
  answer_lasting_changes();
  answer_arrivals();
  answer_item_names();
  answer_unassigned_button();
  answer_passages();
  answer_overworld_rest();
}

int main(int argc, char **argv) {
  FILE *file = argc == 2 ? fopen(argv[1], "rb") : NULL;
  static uint8 assets[16 << 20];
  size_t size = file ? fread(assets, 1, sizeof(assets), file) : 0;
  if (!z3c_initialize(assets, size))
    return 1;
  answer_from_overworld();
  answer_from_sprites();
  answer_from_rooms();
  answer_from_story();
  return fflush(stdout) != 0;
}
