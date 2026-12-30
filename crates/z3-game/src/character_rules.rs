//! How the original adventure's characters depart from ordinary ones.

use crate::characters::{
    CharacterRules, DeathStart, HeartPlace, HiddenFind, OverlordStart, Parry, PowderEffect,
    ShieldContact, Shock, SwordContact, Victory, WaterRule, props,
};
use crate::fields as at;
use crate::game::Game;
use crate::game_state::GameState;
use crate::sprite::{Sprite, SpriteHooks};

mod kind {
    pub const STALFOS_HEAD: u8 = 0x02;
    pub const MOLDORM: u8 = 0x09;
    pub const CUCCO: u8 = 0x0b;
    pub const OCTOROK_STONE: u8 = 0x0c;
    pub const BUZZBLOB: u8 = 0x0d;
    pub const OCTOBALLOON: u8 = 0x0f;
    pub const MINI_HELMASAUR: u8 = 0x13;
    pub const MINI_MOLDORM: u8 = 0x18;
    pub const CRYSTAL_SWITCH: u8 = 0x1e;
    pub const RED_BARI: u8 = 0x23;
    pub const SMALL_BARI: u8 = 0x24;
    pub const HARDHAT_BEETLE: u8 = 0x26;
    pub const ROCK_CRAB: u8 = 0x3e;
    pub const TUTORIAL_GUARD: u8 = 0x3f;
    pub const ELECTRIC_BARRIER: u8 = 0x40;
    pub const BLUE_GUARD: u8 = 0x41;
    pub const GREEN_GUARD: u8 = 0x42;
    pub const ARMOS_KNIGHT: u8 = 0x53;
    pub const LANMOLAS: u8 = 0x54;
    pub const BEAMOS: u8 = 0x61;
    pub const ARCHERY_GAME: u8 = 0x65;
    pub const BALL_AND_CHAIN: u8 = 0x6a;
    pub const BEE: u8 = 0x79;
    pub const AGAHNIM: u8 = 0x7a;
    pub const AGAHNIM_BALLS: u8 = 0x7b;
    pub const FIRESNAKE: u8 = 0x80;
    pub const HOVER: u8 = 0x81;
    pub const MOTHULA: u8 = 0x88;
    pub const SPIKE_BLOCK: u8 = 0x8a;
    pub const ARRGHUS: u8 = 0x8c;
    pub const ARRGHI: u8 = 0x8d;
    pub const BLOB: u8 = 0x8f;
    pub const WALLMASTER: u8 = 0x90;
    pub const HELMASAUR_KING: u8 = 0x92;
    pub const PIROGUSU: u8 = 0x94;
    pub const LASER_EYE: u8 = 0x95;
    pub const KYAMERON: u8 = 0x9a;
    pub const WIZZROBE: u8 = 0x9b;
    pub const KHOLDSTARE: u8 = 0xa2;
    pub const PIKIT: u8 = 0xaa;
    pub const VITREOUS_EYE: u8 = 0xbe;
    pub const TRINEXX_ROCK_HEAD: u8 = 0xcb;
    pub const TRINEXX_FIRE_HEAD: u8 = 0xcc;
    pub const TRINEXX_ICE_HEAD: u8 = 0xcd;
    pub const BLIND: u8 = 0xce;
    pub const GANON: u8 = 0xd6;
    pub const GANON_BEATEN_BACK: u8 = 0xd7;
    pub const FAKE_SWORD: u8 = 0xe8;
}

pub(crate) const fn rules(kind: u8) -> CharacterRules {
    let mut rules = CharacterRules::ORDINARY;
    rules.ignores_hammer = kind >= kind::GANON;
    if kind >= kind::GANON {
        rules.victory = Victory::Song(0x13);
    }
    match kind {
        kind::STALFOS_HEAD => rules.sword = SwordContact::Bumps(Parry::Always),
        kind::MOLDORM => {
            rules.sword = SwordContact::TailOnly;
            rules.knockback = 20;
        }
        kind::CUCCO => rules.lifted_while_moving = true,
        kind::OCTOROK_STONE => rules.bursts_on_contact = true,
        kind::BUZZBLOB => {
            rules.shock = Shock::WeakSwords;
            rules.returns_from_dust = true;
        }
        kind::MINI_HELMASAUR => {
            rules.sword = SwordContact::Bumps(Parry::WhenFacing);
            rules.fall_pictures = Some(6);
        }
        kind::HARDHAT_BEETLE => {
            rules.sword = SwordContact::Bumps(Parry::Never);
            rules.fall_pictures = Some(0);
        }
        kind::MINI_MOLDORM => rules.knockback = 11,
        kind::CRYSTAL_SWITCH | kind::WALLMASTER => rules.ignores_magic_block = true,
        kind::RED_BARI => {
            rules.shock = Shock::WhileCharged;
            rules.stunned_form = Some(kind::SMALL_BARI);
        }
        kind::SMALL_BARI => rules.shock = Shock::WhileCharged,
        kind::TUTORIAL_GUARD => rules.deflects_throws = true,
        kind::ELECTRIC_BARRIER => rules.blocks_the_way = true,
        kind::BLUE_GUARD => rules.yields_slot = true,
        kind::ARMOS_KNIGHT => {
            rules.knockback = 11;
            rules.animates_death = true;
        }
        kind::LANMOLAS => {
            rules.sword = SwordContact::Repels;
            rules.animates_death = true;
        }
        kind::BEAMOS => rules.pushes_when_charged = true,
        kind::BALL_AND_CHAIN => rules.swings_wide = true,
        kind::AGAHNIM => {
            rules.shock = Shock::Always;
            rules.acts_while_recoiling = true;
            rules.outlives_leader = true;
            rules.victory = Victory::LeaveDungeon;
        }
        kind::AGAHNIM_BALLS => rules.sword = SwordContact::SwingsOnly,
        kind::FIRESNAKE => rules.turns_when_shot = true,
        kind::HOVER | kind::ARRGHUS | props::FAIRY => rules.water = WaterRule::StaysIn,
        kind::KYAMERON => {
            rules.water = WaterRule::StaysIn;
            rules.breaks_when_hit = true;
        }
        kind::PIROGUSU => rules.water = WaterRule::StaysInUntilRoused,
        kind::SPIKE_BLOCK | props::FISH => rules.water = WaterRule::CrossesShallows,
        kind::MOTHULA => rules.fears_spikes = true,
        kind::ARRGHI => rules.hookshot_pulls = true,
        kind::HELMASAUR_KING => {
            rules.sword = SwordContact::Armored;
            rules.armor_stages = 3;
            rules.huge = true;
            rules.animates_death = true;
        }
        kind::LASER_EYE => rules.shield = ShieldContact::VanishesLoudly,
        kind::WIZZROBE => rules.shield = ShieldContact::BouncesBack,
        kind::KHOLDSTARE => rules.shares_boss_fight = true,
        kind::TRINEXX_ROCK_HEAD => {
            rules.sword = SwordContact::Repels;
            rules.heart = HeartPlace::RoomCenter;
        }
        kind::TRINEXX_FIRE_HEAD | kind::TRINEXX_ICE_HEAD | kind::GANON => {
            rules.sword = SwordContact::Repels;
        }
        kind::GANON_BEATEN_BACK => {
            rules.sword = SwordContact::Repels;
            rules.held_by_best_arrows = true;
        }
        kind::BLIND => {
            rules.sword = SwordContact::Repels;
            rules.heart = HeartPlace::Below(16);
        }
        kind::FAKE_SWORD => rules.breaks_when_dropped = true,
        _ => {}
    }
    // The original compares the number in the screen's list, which is one more
    // than the kind, so these are the neighbors of the kinds it had in mind.
    rules.last_outdoor_slot = match kind {
        0x57 => 4,
        0xcf => 5,
        0xea | 0x52 | 0xf2 => 14,
        _ => 13,
    };
    rules
}

pub(crate) const HARMLESS_FORM: u8 = kind::BLOB;

pub(crate) fn last_words(memory: &GameState, kind: u8) -> Option<u16> {
    (kind == kind::AGAHNIM && memory.get_u8(at::IS_IN_DARK_WORLD) == 0).then_some(0x140)
}

pub(crate) fn powder_effect(memory: &GameState, kind: u8) -> PowderEffect {
    if kind == kind::BUZZBLOB {
        return PowderEffect::TransformsOnce;
    }
    if kind != kind::CUCCO || memory.get_u8(at::PLAYER_IS_INDOORS) == 0 {
        return PowderEffect::Damage;
    }
    match memory.get_u16(at::DUNGEON_ROOM_INDEX2) as u8 {
        1 => PowderEffect::Transforms,
        // The original reuses the register that held the kind for the room
        // number, so a cucco in room 14 passes for a buzzblob.
        14 => PowderEffect::TransformsOnce,
        _ => PowderEffect::Damage,
    }
}

const fn find(kind: u8, ai_state: u8, x_offset: u8, ignores: u8, rise: u8) -> HiddenFind {
    HiddenFind {
        kind,
        ai_state,
        x_offset,
        ignores_projectiles: ignores,
        rise,
    }
}

const HIDDEN_FINDS: [HiddenFind; 22] = [
    find(0xd9, 0, 4, 1, 16),
    find(kind::ROCK_CRAB, 1, 0, 0, 0),
    find(kind::BEE, 1, 4, 0, 0),
    find(0xd9, 0, 4, 1, 16),
    find(0xdc, 0, 0, 1, 0),
    find(0xd8, 0, 4, 1, 0),
    find(0xda, 0, 4, 1, 16),
    find(0xe4, 0, 4, 1, 16),
    find(0xe1, 0, 4, 1, 16),
    find(0xdc, 0, 0, 1, 16),
    find(0xd8, 3, 4, 1, 0),
    find(0xdf, 0, 4, 1, 16),
    find(0xe0, 0, 4, 1, 10),
    find(kind::CUCCO, 1, 0, 0, 16),
    find(kind::GREEN_GUARD, 0, 0, 0, 0),
    find(0xd3, 0, 0, 0, 0),
    find(kind::BLUE_GUARD, 0, 0, 0, 0),
    find(0xd4, 0, 0, 0, 0),
    find(0xd9, 0, 4, 1, 16),
    find(0xe3, 0, 0, 1, 0),
    find(0xd8, 0, 4, 1, 0),
    find(0, 0, 4, 1, 0),
];

pub(crate) fn hidden_find(secret: u8) -> HiddenFind {
    HIDDEN_FINDS[usize::from(secret - 1)]
}

pub(crate) const fn overlord_start(kind: u8) -> OverlordStart {
    let (timer, indoor_x, outdoor_x) = match kind {
        1 => (0, 0, 8),
        3 => (255, -8, 0),
        10 | 11 => (160, 0, 0),
        _ => (0, 0, 0),
    };
    OverlordStart {
        timer,
        indoor_x,
        outdoor_x,
    }
}

pub(crate) fn uncover(game: &mut Game<'_>, slot: usize, kind: u8) -> bool {
    match kind {
        kind::CUCCO => {
            game.set_u8(at::SOUND_EFFECT_1, 0x30);
            if game.get_u8(at::DUNGEON_ROOM_INDEX2) == 1 {
                game.set_sprite_subtype(slot, 1);
            }
            false
        }
        kind::BEE => {
            game.set_sprite_scratch_a(slot, 32);
            false
        }
        kind::BLUE_GUARD | kind::GREEN_GUARD => {
            game.set_u8(at::SOUND_EFFECT_2, 4);
            game.set_sprite_damage(slot, 0);
            game.set_sprite_hit_timer(slot, 160);
            true
        }
        kind::ROCK_CRAB => {
            game.set_sprite_cel_flags(slot, 9);
            true
        }
        _ => false,
    }
}

pub(crate) fn begin_death<H: SpriteHooks>(
    game: &mut Game<'_>,
    hooks: &mut H,
    slot: usize,
    kind: u8,
) -> DeathStart {
    match kind {
        kind::OCTOROK_STONE => {
            Sprite::new(game.bytes_mut(), hooks).sprite_func3(slot);
            DeathStart::Handled
        }
        kind::HELMASAUR_KING => {
            Sprite::new(game.bytes_mut(), hooks).sprite_kill_friends();
            game.set_sprite_main_delay(slot, 0xff);
            DeathStart::EndsBossFight
        }
        kind::TRINEXX_ROCK_HEAD | kind::TRINEXX_FIRE_HEAD | kind::TRINEXX_ICE_HEAD => {
            let delay = if kind == kind::TRINEXX_ROCK_HEAD {
                128
            } else {
                96
            };
            game.set_sprite_ai_state(slot, 128);
            game.set_sprite_main_delay(slot, delay);
            game.set_sprite_state(slot, 9);
            DeathStart::EndsBossFight
        }
        kind::ARMOS_KNIGHT => {
            game.set_sprite_main_delay(slot, 35);
            game.set_sprite_hit_timer(slot, 0);
            DeathStart::Silences
        }
        kind::LANMOLAS => {
            game.set_sprite_ai_state(slot, 5);
            game.set_sprite_main_delay(slot, 0xc0);
            game.set_sprite_hit_timer(slot, 0xc0);
            DeathStart::EndsBossFight
        }
        kind::MOLDORM => {
            game.set_sprite_ai_state(slot, 3);
            game.set_sprite_aux4_delay(slot, 160);
            game.set_sprite_state(slot, 9);
            DeathStart::EndsBossFight
        }
        kind::AGAHNIM => {
            Sprite::new(game.bytes_mut(), hooks).sprite_kill_friends();
            game.set_sprite_state(slot, 9);
            game.set_sprite_ignore_projectile(slot, 9);
            game.set_sprite_main_delay(slot, 0xff);
            if game.get_u8(at::IS_IN_DARK_WORLD) == 0 {
                game.set_sprite_ai_state(slot, 10);
                game.set_sprite_velocity_z(slot, 32);
            } else {
                game.set_sprite_ai_state(slot, 8);
                for phantom in [1, 2] {
                    game.set_sprite_ai_state(phantom, 9);
                    game.set_sprite_graphics(phantom, 0);
                }
            }
            DeathStart::EndsBossFight
        }
        kind::RED_BARI if game.sprite(slot).scratch_c() == 0 => {
            game.set_sprite_ai_state(slot, 2);
            game.set_sprite_main_delay(slot, 32);
            game.set_sprite_state(slot, 9);
            game.set_sprite_hit_timer(slot, 0);
            DeathStart::Handled
        }
        kind::OCTOBALLOON => {
            game.set_sprite_hit_timer(slot, 0);
            game.set_sprite_main_delay(slot, 15);
            DeathStart::Handled
        }
        _ => DeathStart::Ordinary,
    }
}

pub(crate) fn finish_death<H: SpriteHooks>(
    game: &mut Game<'_>,
    hooks: &mut H,
    slot: usize,
    kind: u8,
) -> bool {
    /// What a pikit gives back, by what it swallowed.
    const SWALLOWED: [u8; 4] = [0xdc, 0xe1, 0xd9, props::SHIELD];
    if kind == kind::VITREOUS_EYE {
        game.set_sprite_scratch_g(0, game.sprite(0).scratch_g().wrapping_sub(1));
    }
    let swallowed = game.sprite(slot).scratch_e();
    if kind != kind::PIKIT || swallowed == 0 {
        return false;
    }
    let subtype = game.sprite(slot).subtype();
    Sprite::new(game.bytes_mut(), hooks)
        .prepare_enemy_drop(slot, SWALLOWED[usize::from(swallowed - 1)]);
    game.set_sprite_subtype(slot, subtype);
    if subtype == 1 {
        game.set_sprite_cel_flags(slot, 9);
        game.set_sprite_flags3(slot, 0xf0);
    }
    game.set_sprite_head_direction(slot, game.sprite(slot).head_direction().wrapping_add(1));
    true
}

/// Counts the hits in a row at the archery game.
pub(crate) fn arrow_landed(game: &mut Game<'_>, character: Option<usize>) {
    let target = character.filter(|&slot| game.sprite(slot).kind() == kind::ARCHERY_GAME);
    let Some(slot) = target else {
        game.set_u8(at::HIT_STREAK, 0);
        return;
    };
    if game.sprite(slot).scratch_a() != 1 {
        game.set_sprite_aux3_delay(slot, 4);
        game.set_u8(at::HIT_STREAK, 0);
        return;
    }
    game.set_u8(at::SOUND_EFFECT_2, 0x2d);
    game.set_sprite_aux2_delay(slot, 0x80);
    game.set_sprite_aux4_delay(0, 128);
    let row = game.get_u8(at::HIT_STREAK);
    let row = if row < 9 { row + 1 } else { row };
    game.set_u8(at::HIT_STREAK, row);
    game.set_sprite_scratch_b(slot, row);
    game.set_sprite_scratch_g(slot, game.sprite(slot).scratch_g().wrapping_add(1));
}
