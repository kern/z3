// Includes the original file, to reach what is private to it.
#include "src/messaging.c"
#include "src/player.h"
#include "oracle/rule_answers.h"

#define TRUTH(value) ((value) ? "true" : "false")
#define ADDRESS(field) ((int)((uint8 *)&(field) - g_ram))

static void empty(void) {
  memset(g_ram, 0, 0x20000);
}

static void answer_maps(void) {
  for (int room = 0; room < 0x128; room++) {
    int shown = room;
    for (int i = 0; i != 3; i++) {
      if (shown == kDungMap_Tab21[i])
        shown = kDungMap_Tab22[i];
    }
    printf("room_on_map\t%x\t\t\t0x%x\n", room, shown);
  }
  for (int i = 0; i < 14; i++)
    printf("dungeon_facts\t%x\t\tboss_offset\t0x%x\n", i, (uint16)kDungMap_Tab37[i]);
  for (int i = 0; i < 3; i++)
    printf("start_points\t\t\t%d\t0x%x\n", i, kLocationMenuStartPos[i]);
  printf("start_points\t\t\tlength\t%d\n", (int)countof(kLocationMenuStartPos));

  static const uint16 *const all_x[] = {kOwMapCrystal0_x, kOwMapCrystal1_x, kOwMapCrystal2_x, kOwMapCrystal3_x,
                                        kOwMapCrystal4_x, kOwMapCrystal5_x, kOwMapCrystal6_x};
  static const uint16 *const all_y[] = {kOwMapCrystal0_y, kOwMapCrystal1_y, kOwMapCrystal2_y, kOwMapCrystal3_y,
                                        kOwMapCrystal4_y, kOwMapCrystal5_y, kOwMapCrystal6_y};
  static const uint16 *const all_looks[] = {kOwMapCrystal0_tab, kOwMapCrystal1_tab, kOwMapCrystal2_tab, kOwMapCrystal3_tab,
                                            kOwMapCrystal4_tab, kOwMapCrystal5_tab, kOwMapCrystal6_tab};
  for (int i = 0; i < 7 * 9 * 9; i++) {
    int icon = i % 7, marker = i / 7 % 9, prize = i / 63;
    empty();
    savegame_map_icons_indicator = marker;
    link_which_pendants = link_has_crystals = prize ? 1 << (prize - 1) : 0;
    bool owned = icon < 3 && OverworldMap_CheckForPendant(icon) || OverworldMap_CheckForCrystal(icon);
    bool given = !owned && !sign16(all_x[icon][marker]);
#define ICON(name, format, value) \
    printf("map_icon\t%x %x\t%x=%x,%x=%x,%x=%x\t%s\t" format "\n", icon, marker >= 6, \
           ADDRESS(savegame_map_icons_indicator), marker, ADDRESS(link_which_pendants), link_which_pendants, \
           ADDRESS(link_has_crystals), link_has_crystals, name, value)
    ICON("given", "%s", TRUTH(given));
    if (given) {
      ICON(".x", "0x%x", all_x[icon][marker]);
      ICON(".y", "0x%x", all_y[icon][marker]);
      ICON(".look", "0x%x", all_looks[icon][marker]);
    }
  }
}

// The finished picture: some of its background is always drawn over.
static void answer_progress(void) {
  for (int i = 0; i < 2 * 128; i++) {
    empty();
    sram_progress_indicator = i & 128 ? 3 : 0;
    link_which_pendants = i & 128 ? 0 : i & 7;
    link_has_crystals = i & 128 ? i & 127 : 0;
    Hud_DrawProgressIcons();
    int left = uvram_screen.row[11].col[21] == 0x28fb ? 21 : 22;
    printf("progress_panel\t\t%x=%x,%x=%x,%x=%x\tpicture\t", ADDRESS(sram_progress_indicator), sram_progress_indicator,
           ADDRESS(link_which_pendants), link_which_pendants, ADDRESS(link_has_crystals), link_has_crystals);
    for (int at = 0; at < 90; at++)
      printf("%x ", uvram_screen.row[11 + at / 10].col[left + at % 10]);
    printf("\n");
  }
}

static void answer_death(void) {
  for (int progress = 1; progress < 5; progress++) {
    empty();
    sram_progress_indicator = progress;
    savegame_is_darkworld = 0x40;
    subsubmodule_index = 2;  // without saving
    Death_Func15(true);
    printf("resets_world_on_death\t\t%x=%x\t\t%s\n", ADDRESS(sram_progress_indicator), progress, TRUTH(!savegame_is_darkworld));
  }
  for (int progress = 0; progress < 5; progress++) {
    empty();
    sram_progress_indicator = progress;
    srm_var1 = 4;
    subsubmodule_index = 2;
    Death_Func15(true);
    printf("hero_is_armed\t\t%x=%x\t\t%s\n", ADDRESS(sram_progress_indicator), progress, TRUTH(!WORD(g_ram[0])));
  }
  for (int follower = 0; follower < 15; follower++) {
    empty();
    sram_progress_indicator = 3;
    subsubmodule_index = 2;
    player_is_indoors = 1;
    dungeon_room_index = 1;
    follower_indicator = follower;
    Death_Func15(true);
    printf("follower_restarts_outside\t%x\t\t\t%s\n", follower, TRUTH(!player_is_indoors));
  }
  empty();
  GameOver_Finalize_GAMEOVR();
  printf("song_for\t4\t\t\t0x%x\n", music_control);
  empty();
  RenderText_PostDeathSaveOptions();
  printf("system_message\t6\t\t\t0x%x\n", dialogue_message_index);
  empty();
  Link_PerformRead();
  printf("system_message\t4\t\t\t0x%x\n", dialogue_message_index);
}

static void answer_modules(void) {
  for (int module = 0; module < 28; module++) {
    empty();
    main_module_index = module;
    memset(main_palette_buffer, 0xa5, 512);
    Text_Initialize();
    bool changed = false;
    for (int i = 0; i < 256; i++)
      changed |= main_palette_buffer[i] != 0xa5a5;
    printf("is_prologue\t%x\t\t\t%s\n", module, TRUTH(changed));
  }
}

static void answer_items(void) {
  static uint8 plain[0x20000];
  for (int item = 0; item < 76; item++) {
    empty();
    link_receiveitem_index = item;
    AncillaAdd_ItemReceipt(0x22, 4, 0);
    printf("celebration\t%x\t\t\t%s\n", item, flag_is_link_immobilized == 2 ? "GrandPrize" :
           (music_control & 0x3f) == 0x13 ? "Prize" : "Ordinary");
    if (item == 0x37 || item == 0x38 || item == 0x39)
      printf("on_story_item\t%x\t\teffect\t%x=%02x \n", item, ADDRESS(link_which_pendants), link_which_pendants);
    if (item == 0x29)
      printf("on_story_item\t%x\t\t\t%s\n", item, TRUTH(flag_update_hud_in_nmi));
    // Two prizes never come this way.
    if (item == 0xf || item == 0x10)
      continue;
    static const uint8 pictures[] = {0x23, 0x28};
    for (int i = 0; i < 2; i++) {
      empty();
      DecodeAnimatedSpriteTile_variable(pictures[i]);
      memcpy(plain, g_ram, sizeof(plain));
      empty();
      cur_object_index = 0;
      ancilla_type[0] = 0x29;
      ancilla_item_to_link[0] = item;
      dung_savegame_state_bits = 0x8000;
      byte_7E04C2 = 1;
      Ancilla29_MilestoneItemReceipt(0);
      if (!memcmp(plain + 0x2000, g_ram + 0x2000, 0x1e000))
        printf("prize_picture\t%x\t\t\t0x%x\n", item, pictures[i]);
    }
  }
}

static void answer_followers(void) {
  for (int follower = 0; follower < 15; follower++) {
    empty();
    follower_indicator = follower;
    if (follower) {
      link_is_running = 1;
      joypad1L_last = 0x80;
      LinkState_Dashing();
    }
    printf("follower_shaken_off_by_dash\t%x\t\tgiven\t%s\n", follower, TRUTH(follower_indicator != follower));
    if (follower_indicator != follower)
      printf("follower_shaken_off_by_dash\t%x\t\t\t0x%x\n", follower, follower_indicator);

    empty();
    follower_indicator = follower;
    follower_dropped = 1;
    link_x_coord = link_y_coord = 0x100;
    ancilla_type[0] = 0x27;
    ancilla_L[0] = 1;
    ancilla_step[0] = 1;
    Ancilla_SetXY(0, 0x100, 0x100);
    Ancilla27_Duck(0);
    printf("follower_waits_when_dropped\t%x\t\t\t%s\n", follower, TRUTH(!tagalong_x_hi[0]));
  }
}

static void answer_ground(void) {
  static uint8 plain[0x20000];
  for (int screen = 0; screen < 0x82; screen++) {
    for (int tiles = 0x58; tiles <= 0x5a; tiles += 2) {
      empty();
      DecompressAnimatedOverworldTiles(tiles);
      memcpy(plain, g_ram, sizeof(plain));
      empty();
      overworld_screen_index = screen;
      overworld_map_state = 10;
      AnimateMirrorWarp();
      if (!memcmp(plain + 0x9000, g_ram + 0x9000, 0x3000))
        printf("animated_tiles\t%x\t\t\t0x%x\n", screen, tiles);
    }
  }
}

static void answer_start_choice(void) {
  for (int mirror = 0; mirror < 3; mirror++) {
    empty();
    sram_progress_indicator = 3;
    link_item_mirror = mirror;
    Module05_LoadFile();
    if (main_module_index == 27)
      printf("start_choice_message\t\t%x=3,%x=%x\t\t0x%x\n", ADDRESS(sram_progress_indicator),
             ADDRESS(link_item_mirror), mirror, dialogue_message_index);
  }
}

static void answer_shape(void) {
  for (int pearl = 0; pearl < 2; pearl++) {
    empty();
    link_item_moon_pearl = pearl;
    link_is_bunny = 1;
    AdjustLinkBunnyStatus();
    printf("hero_keeps_shape\t\t%x=%x\t\t%s\n", ADDRESS(link_item_moon_pearl), pearl, TRUTH(!link_is_bunny));
  }
}

void answer_from_story(void) {
  answer_start_choice();
  answer_shape();
  answer_maps();
  answer_progress();
  answer_death();
  answer_modules();
  answer_items();
  answer_followers();
  answer_ground();
}
