//! What is remembered of a room.

use super::names::*;
use super::*;
use crate::words::{act, blend, scene, song};

/// A dungeon that is none: the hero is in a cave.
const NO_DUNGEON: u8 = 0xff;

impl<'a, 'h, H: DungeonHooks> Dungeon<'a, 'h, H> {
    pub fn save_palace_deaths(&mut self) {
        let palace = usize::from(self.game.room().dungeon as u8);
        self.game.history_mut().keep_deaths(palace >> 1);
        if !self.game.quest().keeps_death_count_after(palace as u8) {
            self.game.history_mut().recent_deaths = 0;
        }
    }

    pub fn prepare_dungeon_exit_from_boss_fight(&mut self) {
        /// What each of the next scenes begins with.
        const FIRST_STEP: u8 = 8;
        /// The bit that is the other world.
        const OTHER_WORLD: u8 = 0x40;
        self.save_palace_deaths();
        self.hooks.save_dungeon_keys(&mut self.game);
        self.game.room_mut().progress |= RULER_GONE;
        self.dungeon_flag_room_data_quadrants();
        let room = self.game.room().number.to_le_bytes()[0];
        let quest = self.game.quest();
        let exit = quest.boss_exit(room).expect("boss room exit mapping");
        at::put_low(exit.destination, &mut self.game.room_mut().number);
        if exit.sequence == BossExitSequence::ChangeWorlds {
            quest.on_boss_changed_worlds(self.game.bytes_mut());
            self.game.world_state_mut().world ^= OTHER_WORLD;
            self.hooks
                .sprite_load_graphics_properties_light_world_only(&mut self.game);
            self.hooks
                .ancilla_terminate_select_interactives(&mut self.game, 0);
            self.game.hero_mut().untouchable = 0;
            self.game.hero_mut().sword_step = 0;
            self.game.hero_mut().tool_buttons = 0;
            self.game.hero_mut().holds_sword_up = 0;
            self.game.hero_mut().is_held = 1;
            self.game.scene_mut().interrupted = FIRST_STEP;
            self.game.scene_mut().module = scene::CHANGES_WORLDS;
            self.game.scene_mut().step = 0;
            self.game.scene_mut().substep = 0;
        } else if exit.sequence == BossExitSequence::FinalBattle {
            self.game.scene_mut().module = scene::LAST_RULER_FLEES;
            self.game.scene_mut().step = 0;
            self.game.area_mut().load_step = 0;
            self.game.display_mut().blend_mode = blend::BACKDROP;
        } else {
            if exit.sequence == BossExitSequence::GrandPrize {
                self.game.sounds_mut().song = song::FADES;
                self.game.sounds_mut().playing = song::FADES;
                self.game.scene_mut().module = scene::WON_CRYSTAL;
            } else {
                self.game.scene_mut().module = scene::WON_PENDANT;
            }
            self.game.scene_mut().interrupted = FIRST_STEP;
            self.game.scene_mut().step = 0;
            self.game.scene_mut().substep = 0;
        }
    }

    pub fn save_dungeon_keys(&mut self) {
        let index = self.game.room().dungeon.to_le_bytes()[0];
        if index == NO_DUNGEON {
            return;
        }
        let slot = self.game.quest().key_slot(index);
        leave_keys(&mut self.game, slot);
    }

    pub fn mirror_save_room_data(&mut self) {
        if self.game.room().dungeon.to_le_bytes()[0] == NO_DUNGEON {
            self.game.sounds_mut().effect_a = act::REFUSED;
            return;
        }
        self.game.scene_mut().step = busy::LEAVES_BY_MIRROR;
        self.game.scene_mut().substep = 0;
        self.game.sounds_mut().effect_a = act::MIRROR;
        self.dungeon_flag_room_data_quadrants();
        self.save_dungeon_keys();
    }
}
