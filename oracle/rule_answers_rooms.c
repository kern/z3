#include "src/zelda_rtl.h"
#include "src/audio.h"
#include "src/misc.h"

static bool g_song_is_playing;
static uint8 g_random;
#define GetRandomNumber() (g_random)
#define fprintf(...) ((void)0)
#define ZeldaIsPlayingMusicTrack(song) (g_song_is_playing)

// Includes the original file, to reach what is private to it.
#include "src/dungeon.c"
#include "oracle/rule_answers.h"

#define TRUTH(value) ((value) ? "true" : "false")
#define ADDRESS(field) ((int)((uint8 *)&(field) - g_ram))

static void empty(void) {
  memset(g_ram, 0, 0x20000);
  g_song_is_playing = false;
}

static uint8 boss_song(int room, uint8 pendants, bool playing) {
  empty();
  dungeon_room_index = room;
  link_which_pendants = pendants;
  g_song_is_playing = playing;
  Dungeon_SetBossMusicUnorthodox();
  return music_control;
}

static void answer_room(int room) {
#define ROOM(rule, name, value) printf(rule "\t%x\t\t%s\t%s\n", room, name, value)
#define ROOM_NUMBER(rule, name, value) printf(rule "\t%x\t\t%s\t0x%x\n", room, name, value)
  empty();
  dungeon_room_index = room;
  Module_PreDungeon_setAmbientSfx();
  ROOM("rain_is_loud_on_entry", "", TRUTH(sound_effect_ambient == 5));

  empty();
  dungeon_room_index = room;
  overworld_map_state = 5;
  Module07_11_19_SetSongAndFilter();
  ROOM("staircase_song", "given", TRUTH(music_control));
  if (music_control)
    ROOM_NUMBER("staircase_song", "", music_control);

  uint8 song = boss_song(room, 0, false);
  ROOM("approach_song", "given", TRUTH(song));
  if (song) {
    ROOM_NUMBER("approach_song", ".song", song);
    ROOM("approach_song", ".keep_if_playing", TRUTH(!boss_song(room, 0, true)));
    bool ends = !boss_song(room, 1, false);
    ROOM("approach_song", ".cleared.given", TRUTH(ends));
  }
  ROOM("is_boss_room", "", TRUTH(FindInWordArray(kBossRooms, room, countof(kBossRooms)) >= 0));

  empty();
  main_module_index = 7;
  dungeon_room_index = room;
  memset(dung_bg2_attr_table, 0x62, 0x2000);
  Bomb_CheckForDestructibles(0x80, 0x80, 0);
  ROOM("bombed_floor_flag", "given", TRUTH(dung_savegame_state_bits));
  if (dung_savegame_state_bits)
    ROOM_NUMBER("bombed_floor_flag", "", dung_savegame_state_bits);

  static const uint16 states[] = {0, 0x1000, 0x2000, 0x3000, 0x8000, 0xffff};
  for (int i = 0; i < 6; i++) {
    empty();
    dungeon_room_index = room;
    dung_savegame_state_bits = states[i];
    Dungeon_InterRoomTrans_State15();
    printf("shutters_stay_open\t%x %x\t\t\t%s\n", room, states[i], TRUTH(!dung_flag_trapdoors_down));
  }
}

void answer_from_rooms(void) {
  for (int room = 0; room < 0x128; room++)
    answer_room(room);
  for (int dungeon = 0; dungeon < 28; dungeon += 2) {
    empty();
    cur_palace_index_x2 = dungeon;
    death_save_counter = 5;
    SavePalaceDeaths();
    printf("keeps_death_count_after\t%x\t\t\t%s\n", dungeon, TRUTH(death_save_counter));
  }
  for (int i = 0; i < 13 * 2 * 8; i++) {
    int dungeon = i / 16, world = i & 8 ? 0x40 : 0, owned = 1 << (i & 7);
    empty();
    cur_palace_index_x2 = dungeon * 2;
    savegame_is_darkworld = world;
    link_which_pendants = world ? 0 : owned;
    link_has_crystals = world ? owned : 0;
    RoomTag_PrizeTriggerDoorDoor(0);
    printf("has_dungeon_prize\t%x\t%x=%x,%x=%x\t\t%s\n", dungeon, ADDRESS(savegame_is_darkworld), world,
           world ? ADDRESS(link_has_crystals) : ADDRESS(link_which_pendants), owned, TRUTH(submodule_index == 5));
  }
  for (int room = 0; room <= 0x18; room += 0x18) {
    printf("chest_game\t%x\t\tprizes.length\t32\n", room);
    for (int i = 0; i < 32; i++)
      printf("chest_game\t%x\t\tprizes.%d\t0x%x\n", room, i, kDungeon_RupeeChestMinigamePrizes[i]);
  }
  // In one room the last prize can be won only once.
  for (int room = 0; room <= 0x18; room += 6) {
    if (room == 12 || room == 18)
      continue;
    empty();
    dungeon_room_index = room;
    int place;
    minigame_credits = 2;
    g_random = 7;
    uint8 first = OpenMiniGameChest(&place), second = OpenMiniGameChest(&place);
    printf("chest_game\t%x\t\tkind\t%s\n", room, first == second ? "drawn" : "grand");
  }
  empty();
  int place;
  OpenMiniGameChest(&place);
  printf("system_message\t0\t\t\t0x%x\n", dialogue_message_index);
  minigame_credits = 255;
  OpenMiniGameChest(&place);
  printf("system_message\t1\t\t\t0x%x\n", dialogue_message_index);
  dung_chest_locations[0] = 0x8000;
  OpenChestForItem(0x58, &place);
  printf("system_message\t2\t\t\t0x%x\n", dialogue_message_index);
  printf("chest_game\t6\t\tprizes.length\t%d\n", (int)countof(kDungeon_MinigameChestPrizes1));
  for (int i = 0; i < 8; i++)
    printf("chest_game\t6\t\tprizes.%d\t0x%x\n", i, kDungeon_MinigameChestPrizes1[i]);
  for (int follower = 0; follower < 15; follower++) {
    empty();
    follower_indicator = follower;
    which_starting_point = 1;
    which_entrance = 0x77;
    Dungeon_LoadEntrance();
    printf("follower_resumes_at_starting_point\t%x\t\t\t%s\n", follower, TRUTH(which_entrance != 0x77));
  }
}
