// Includes the original file, to reach what is private to it.
#include "src/zelda_rtl.h"
#include "src/sprite_main.h"

// Characters do not act here; that they would is noted.
static int g_acted;
#define SpriteActive_Main(slot) (g_acted++)

// For a creature coming back from dust, this reads the height of its jump from
// before the start of a list. Only that it comes back matters here.
__attribute__((no_sanitize("bounds"))) void PrepareEnemyDrop(int k, uint8 item);

#include "src/sprite.c"
#include "src/ancilla.h"
#include "oracle/rule_answers.h"

enum { K = 4, OTHER = 8 };

static void meet(int kind) {
  memset(g_ram, 0, 0x20000);
  g_acted = 0;
  cur_object_index = K;
  sprite_type[K] = kind;
  sprite_state[K] = 9;
  Sprite_SetX(K, 0x140);
  Sprite_SetY(K, 0x140);
  cur_sprite_x = cur_sprite_y = 0x140;
  link_x_coord = link_y_coord = 0x140;
  link_sword_type = 1;
}

// Swings the sword or hammer from all around until it hits.
static uint8 swing(uint8 frames, uint8 hammer) {
  for (int at = 0; at < 1024; at++) {
    link_x_coord = 0x100 + at % 32 * 4;
    link_y_coord = 0x100 + at / 32 * 4;
    button_b_frames = frames;
    link_item_in_hand = hammer;
    SpriteHitBox box;
    Player_SetupActionHitBox(&box);
    Sprite_SetupHitBox(K, &box);
    if (CheckIfHitBoxesOverlap(&box))
      return Sprite_CheckDamageFromLink(K);
  }
  fprintf(stderr, "nothing to hit with %d, %d\n", frames, hammer);
  exit(1);
}

static const char *sword_contact(int kind) {
  meet(kind);
  if (swing(9, 0) == 0 && set_when_damaging_enemies == 0)
    return "SwingsOnly";
  meet(kind);
  sprite_defl_bits[K] = 4;
  sprite_hit_timer[K] = 1;
  if (swing(3, 0) == 0) {
    int parried = 0;
    for (int facing = 0; facing < 8; facing += 2) {
      meet(kind);
      link_direction_facing = facing;
      swing(3, 0);
      parried += repulsespark_timer != 0;
    }
    return parried == 4 ? "Bumps(Always)" : parried == 1 ? "Bumps(WhenFacing)" :
           parried == 0 ? "Bumps(Never)" : "?";
  }
  bool repels = set_when_damaging_enemies == 144;
  meet(kind);
  sprite_defl_bits[K] = 4;
  sprite_A[K] = 1;
  sprite_C[K] = 3;
  swing(3, 0);
  bool still = set_when_damaging_enemies == 144;
  return repels ? (still ? "Repels" : "TailOnly") : still ? "Armored" : "Ordinary";
}

static bool shocks(int kind, uint8 sword, uint8 charge) {
  meet(kind);
  link_sword_type = sword;
  sprite_delay_main[K] = charge;
  Sprite_AttemptZapDamage(K);
  return sprite_delay_aux1[K] == 64;
}

static bool walks_on(int kind, uint8 tile, uint8 roused) {
  meet(kind);
  player_is_indoors = 1;
  sprite_flags5[K] = 0x40;
  sprite_E[K] = roused;
  memset(dung_bg2_attr_table, tile, 0x2000);
  return !Sprite_CheckTileProperty(K, 0x68);
}

static void answer_character(int kind) {
  char text[32];
#define SAY(name, value) printf("character_rules\t%x\t\t%s\t%s\n", kind, name, value)
#define SAY_IF(name, value) SAY(name, (value) ? "true" : "false")
#define SAY_NUMBER(name, value) (sprintf(text, "0x%x", value), SAY(name, text))

  SAY("sword", sword_contact(kind));
  SAY("shock", shocks(kind, 4, 0) ? "Always" : shocks(kind, 4, 1) ? "WhileCharged" :
      shocks(kind, 1, 0) ? "WeakSwords" : "Never");

  meet(kind);
  sprite_flags5[K] = 0x20;
  link_shield_type = 1;
  link_direction_facing = kSpriteDamage_Tab3[0];
  Sprite_CheckDamageToLink_ignore_layer(K);
  if (kind != 0x1b && kind != 0xc)  // these break, which is another matter
    SAY("shield", sprite_state[K] == 9 ? "BouncesBack" : (sound_effect_2 & 0x3f) == 0x26 ? "VanishesLoudly" : "Vanishes");

  // It falls quickly and is about to land.
  meet(kind);
  sprite_z_vel[K] = 0xc0;
  SpriteStunned_MainEx(K, true);
  SAY_IF("breaks_when_dropped", sprite_state[K] == 6 && sprite_delay_main[K] == 8 && sprite_flags2[K] == 3);

  if (walks_on(kind, 0, 1) && !walks_on(kind, 0, 0))
    SAY("water", "StaysInUntilRoused");
  else if (!walks_on(kind, 0, 0))
    SAY("water", "StaysIn");
  else
    SAY("water", walks_on(kind, 9, 0) ? "CrossesShallows" : "Ordinary");

  meet(kind);
  sprite_state[K] = 4;
  sprite_delay_main[K] = 32;
  dungeon_room_index = 13;
  SpriteModule_Explode(K);
  int heart = -1;
  for (int j = 0; j < 16; j++)
    heart = sprite_state[j] && sprite_type[j] == 0xea ? j : heart;
  if (music_control)
    sprintf(text, "Song(%d)", music_control), SAY("victory", text);
  else
    SAY("victory", heart >= 0 ? "HeartContainer" : "LeaveDungeon");

  meet(kind);
  SpriteExplode_SpawnEA(K);
  for (int j = 0; j < 16; j++) {
    if (j == K || !sprite_state[j])
      continue;
    if (sprite_x_lo[j] == 0x78 && sprite_y_lo[j] == 0x78)
      SAY("heart", "RoomCenter");
    else
      sprintf(text, "Below(%d)", Sprite_GetY(j) - 0x140), SAY("heart", text);
  }

  meet(kind);
  damage_type_determiner = 1;
  Sprite_GiveDamage(K, 1, 0);
  if (kind != 0x1b && kind != 0x9a)  // these leave earlier
    SAY_NUMBER("knockback", sprite_F[K]);
  SAY_IF("breaks_when_hit", sprite_ai_state[K] == 4);

  int stage = 0;
  for (; stage < 9; stage++) {
    meet(kind);
    sprite_C[K] = stage;
    Ancilla_SetXY(0, 0x148, 0x150);
    Ancilla_CheckBasicSpriteCollision_Single(0, K);
    if (sprite_x_recoil[K] | sprite_y_recoil[K])
      break;
  }
  SAY_NUMBER("armor_stages", stage);

  meet(kind);
  Ancilla_SetXY(0, 0x148, 0x150);
  sprite_ignore_projectile[K] = 1;
  Ancilla_CheckBasicSpriteCollision_Single(0, K);
  SAY_IF("turns_when_shot", sprite_D[K] == 1);

  meet(kind);
  Ancilla_SetXY(0, 0x148, 0x150);
  ancilla_type[0] = 0x2c;
  SAY_IF("ignores_magic_block", Ancilla_CheckBasicSpriteCollision(0) < 0);

  meet(kind);
  Ancilla_SetXY(0, 0x144, 0x144);
  ancilla_type[0] = 0x1f;
  Ancilla_CheckSpriteCollision_Single(0, K);
  SAY_IF("hookshot_pulls", sprite_B[K] == 1);

  meet(kind);
  link_item_bow = 3;
  Ancilla_CheckDamageToSprite_aggressive(K, 9);
  SAY_IF("held_by_best_arrows", sprite_delay_aux4[K] == 32);

  meet(kind);
  sprite_state[K] = 4;
  sprite_delay_main[K] = 4;
  SpriteModule_Explode(K);
  int parts = 0;
  for (int j = 0; j < 16; j++)
    parts += j != K && sprite_state[j];
  SAY_IF("huge", parts);

  meet(kind);
  sprite_state[K] = 11;
  sprite_unk5[K] = 1;
  swing(0, 2);
  SAY_IF("ignores_hammer", sprite_state[K] == 11);

  meet(1);
  sprite_type[OTHER] = kind;
  sprite_state[OTHER] = 9;
  Sprite_SetX(OTHER, 0x140);
  Sprite_SetY(OTHER, 0x140);
  ThrownSprite_CheckDamageToSingleSprite(K, OTHER);
  SAY_IF("deflects_throws", sprite_delay_aux4[K] != 16);

  meet(kind);
  sprite_C[K] = 1;
  sprite_x_vel[K] = 33;
  Sprite_AttemptDamageToLinkPlusRecoil(K);
  SAY_IF("pushes_when_charged", link_actual_vel_x == 66);

  meet(kind);
  sprite_F[K] = 5;
  sprite_bump_damage[K] = 0x80;
  SAY_IF("acts_while_recoiling", !Sprite_ReturnIfRecoiling(K));

  meet(kind);
  SpriteHitBox box;
  Sprite_DoHitBoxesFast(K, &box);
  SAY_IF("swings_wide", box.r6_spr_xsize == 16);

  meet(kind);
  enhanced_features0 = kFeatures0_MiscBugFixes;
  player_is_indoors = 1;
  sprite_F[K] = 1;
  memset(dung_bg2_attr_table, 0x44, 0x2000);
  Sprite_CheckTileProperty(K, 0x68);
  SAY_IF("fears_spikes", damage_type_determiner == 6);

  meet(kind);
  sprite_give_damage[K] = 254;
  Sprite_MiniMoldorm_Recoil(K);
  SAY_IF("stunned_form.given", sprite_type[K] != kind);
  if (sprite_type[K] != kind)
    SAY_NUMBER("stunned_form", sprite_type[K]);

  bool own = false, early = true, late = true;
  for (int time = 1; time < 0x40; time++) {
    meet(kind);
    BG2HOFS_copy2 = BG2VOFS_copy2 = 0x100;
    sprite_delay_main[K] = time;
    SpriteModule_Fall2(K);
    int usual = kSpriteFall_Tab1[time >> 1];
    own |= sprite_graphics[K] != usual + (usual < 12 ? kSpriteFall_Tab4[0] : 0);
    const DrawMultipleData *pictures = kSpriteDrawFall0Data + kSpriteFall_Tab2[time >> 1];
    early &= GetOamCurPtr()->charnum == (uint8)pictures[0].char_flags;
    late &= GetOamCurPtr()->charnum == (uint8)pictures[6].char_flags;
  }
  SAY_IF("fall_pictures.given", own);
  if (own)
    SAY("fall_pictures", early && !late ? "0x0" : late && !early ? "0x6" : "?");

  meet(1);
  sprite_type[OTHER] = kind;
  sprite_state[OTHER] = 9;
  Sprite_KillFriends();
  SAY_IF("outlives_leader", sprite_state[OTHER] == 9);

  meet(kind);
  sprite_state[K] = 0;
  SpriteDeath_Func4(K);
  int prizes = 0;
  for (int j = 0; j < 10; j++)
    prizes += ancilla_type[j] != 0;
  SAY_IF("shares_boss_fight", prizes);
  SAY_IF("blocks_the_way", sprite_graphics[K] == 4);

  if (kind != 0xec) {  // scenery only falls apart
    meet(kind);
    sprite_state[K] = 6;
    SpriteDeath_MainEx(K, false);
    SAY_IF("animates_death", g_acted && !num_sprites_killed);
  }

  meet(kind);
  sprite_head_dir[K] = 1;
  SpriteModule_Poof(K);
  SAY_IF("returns_from_dust", sprite_type[K] == 0xd);

  // The number in the list of a screen is one more than the kind.
  meet(0);
  sprite_state[K] = 0;
  SAY_NUMBER("last_outdoor_slot", Overworld_AllocSprite(kind + 1));
  memset(sprite_state, 9, 16);
  sprite_type[OTHER] = kind;
  sprite_C[OTHER] = 1;
  SAY_IF("yields_slot", Overworld_AllocSprite(1) == OTHER);
}

static void answer_finds(void) {
#include "build/c-rules/secrets.inc"
  for (int i = 0; i < 64; i++)
    printf("ordinary_secrets\t%x\t\t\t0x%x\n", i, kSecretSubst_Tab0[i]);
  for (int i = 0; i < 22; i++) {
    printf("hidden_find\t%x\t\tkind\t0x%x\n", i + 1, kSpawnSecretItems[i]);
    printf("hidden_find\t%x\t\tai_state\t0x%x\n", i + 1, kSpawnSecretItem_SpawnFlag[i]);
    printf("hidden_find\t%x\t\tx_offset\t0x%x\n", i + 1, kSpawnSecretItem_XLo[i]);
    printf("hidden_find\t%x\t\tignores_projectiles\t0x%x\n", i + 1, kSpawnSecretItem_IgnoreProj[i]);
    printf("hidden_find\t%x\t\trise\t0x%x\n", i + 1, kSpawnSecretItem_ZVel[i]);
  }
}

void answer_from_sprites(void) {
  answer_finds();
  for (int kind = 0; kind < 243; kind++)
    answer_character(kind);
  for (int kind = 0; kind < 243; kind++) {
    memset(g_ram, 0, 0x20000);
    sprite_type[0] = kind;
    SpritePrep_LoadProperties(0);
    const struct { const char *name; uint8 value; } parts[] = {
      {"flags2", sprite_flags2[0]}, {"health", sprite_health[0]},
      {"flags4", sprite_flags4[0]}, {"flags5", sprite_flags5[0]},
      {"deflection_bits", sprite_defl_bits[0]},
      {"bump_damage", sprite_bump_damage[0]}, {"flags", sprite_flags[0]},
      {"flags3", sprite_flags3[0]}, {"cel_flags", sprite_oam_flags[0]},
    };
    for (int i = 0; i < 9; i++)
      printf("sprite_stats\t%x\t\t%s\t0x%x\n", kind, parts[i].name, parts[i].value);
  }
  for (int i = 0; i < 192; i++)
    printf("world_layout\t\t\tsprite_sizes.%d\t0x%x\n", i, kOverworldAreaSprcollSizes[i]);
}
