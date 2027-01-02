//! Torches and the dark.

use super::names::*;
use super::shapes::tiles;
use super::*;
use crate::words::{act, faces, ground, noise};

/// The bit of the button that swings the sword.
const SWORD: u8 = 0x80;

impl<'a, 'h, H: DungeonHooks> Dungeon<'a, 'h, H> {
    pub fn dungeon_extinguish_torch(&mut self) {
        /// With fewer torches a room becomes darker.
        const BRIGHTEST: u8 = 3;
        /// A torch's place without what else the list says.
        const PLACES: u16 = 0x4000;
        let torch = usize::from(self.game.movables().torch & ground::WHICH);
        let object_x2 = self
            .game
            .room()
            .torches_start
            .wrapping_add((torch as u16).wrapping_mul(2));
        let object = usize::from(object_x2 >> 1);
        let mut position = self.game.movables().places[object] % IS_LIT;
        self.game.movables_mut().places[object] = position;
        let torch_data = usize::from(self.game.movables().sources[object].to_le_bytes()[0] >> 1);
        self.game.lists_mut().set_torch(torch_data, position);
        position %= PLACES;
        self.hooks.room_draw_adjust_torch_lighting_change(
            &mut self.game,
            position,
            tiles::TORCH as u16,
            position,
        );
        self.game.display_mut().pending_tile_edits = 1;

        if self.game.room().is_dark != 0 && self.game.room().lit_torches != 0 {
            let lit = self.game.room().lit_torches.wrapping_sub(1);
            self.game.room_mut().lit_torches = lit;
            if lit < BRIGHTEST {
                if lit == 0 {
                    self.game.display_mut().blend_layers = 1;
                }
                self.game.look_mut().tint_change = LIT_TORCHES_COLOR_PLUS[usize::from(lit)];
                self.game.scene_mut().step = busy::CHANGES_LIGHT;
                self.game.scene_mut().substep = 0;
            }
        }
        self.game.movables_mut().torch_timers[torch] = 0;
        self.game.movables_mut().torch = 0;
    }

    /// Counts down how long the torches burn that the hero has lit.
    fn burn_torches_down(&mut self) {
        /// They count in some turns only.
        const EVERY: u8 = 4;
        if self.game.scene().frame.is_multiple_of(EVERY) && self.game.hero().casts_spell == 0 {
            for torch in 0..self.game.movables().torch_timers.len() {
                let timer = self.game.movables().torch_timers[torch];
                if timer != 0 {
                    self.game.movables_mut().torch_timers[torch] = timer.wrapping_sub(1);
                    if timer == 1 {
                        self.game.movables_mut().torch = ground::TORCH + torch as u8;
                        self.dungeon_extinguish_torch();
                    }
                }
            }
        }
    }

    /// Opens the door that the hero walks into, if they can. Says whether it moves now.
    fn push_door(&mut self) -> bool {
        /// Where the door is that the hero faces: up, down, left and right of them, and
        /// how far it is to the other tile of the way.
        const X: [i16; 4] = [0, 0, -1, 17];
        const Y: [i16; 4] = [7, 24, 8, 8];
        const NEXT: [u16; 4] = [2, 2, DOWN as u16 * 2, DOWN as u16 * 2];
        /// The hero runs fast enough to break a wall once this is left of the start.
        const RUNS_FAST: u8 = 63;
        /// Doors that one key opens.
        const LOCKED: core::ops::RangeInclusive<u8> = door::LOCKED..=door::LAST_STAIRS;
        let direction = usize::from(self.game.hero().facing >> 1);
        let mut position = Self::tile_at(
            self.game.hero().x.wrapping_add_signed(X[direction]),
            self.game.hero().y.wrapping_add_signed(Y[direction]),
        );
        if self.game.hero().layer != 0 {
            position |= ON_FRONT;
        }
        let is_door = |kind: u8| kind & ground::GROUP == ground::DOOR;
        let mut kind = self.collision_attribute(TileWordIndex::new(usize::from(position)));
        if !is_door(kind) {
            position = position.wrapping_add(NEXT[direction]);
            kind = self.collision_attribute(TileWordIndex::new(usize::from(position)));
        }
        if !is_door(kind) {
            self.game.room_mut().told_of_big_key = 0;
            return false;
        }
        let door = usize::from(kind & ground::WHICH);
        self.game.room_mut().opening_door = (door as u16) * 2;
        if usize::from(self.game.doors().directions[door] % door::WAYS) != direction {
            return false;
        }
        let kind = self.door_kind(door);
        if kind == door::CRACKED {
            if self.game.hero().is_running != 0 && self.game.hero().dash_count < RUNS_FAST {
                self.game.room_mut().door_position = position;
                let debris = self.hooks.ancilla_add_door_debris(&mut self.game);
                if let Ok(debris) = usize::try_from(debris) {
                    self.door_falls_apart(door, debris);
                }
                self.game.sounds_mut().effect_b = noise::SECRET;
                self.game.scene_mut().step = busy::BREAKS_WALL;
                self.hooks.sprite_repel_dash(&mut self.game);
                return true;
            }
        } else if kind == door::BIG_LOCK {
            self.game.room_mut().door_step = 0;
            self.game.room_mut().door_position = position;
            let palace = usize::from(self.game.room().dungeon >> 1);
            if self.game.pack().big_keys & UPPER_BITMASKS[palace] != 0 {
                self.open_key_door(door, position);
                return true;
            }
            if self.game.room().told_of_big_key == 0 {
                self.game.room_mut().told_of_big_key = 1;
                let message = self
                    .game
                    .quest()
                    .system_message(SystemMessage::BigKeyNeeded);
                self.game.dialogue_mut().number = message;
                self.hooks.main_show_text_message(&mut self.game);
            }
        } else if LOCKED.contains(&kind) && self.game.use_key() {
            self.open_key_door(door, position);
            return true;
        }
        false
    }

    /// Shows a door to whoever looks away from it. Says whether it changes now.
    fn see_invisible_door(&mut self) -> bool {
        /// The bit of a number that stands for no door.
        const IS_NONE: u16 = 0x80;
        /// Only rooms in this column have such doors.
        const COLUMN: u8 = 0x0c;
        let invisible = self.game.room().invisible_door;
        let [_, column] = self.game.hero().x.to_le_bytes();
        if invisible & IS_NONE != 0 || self.game.hero().in_doorway != 0 || column != COLUMN {
            return false;
        }
        let [direction, door] = invisible.to_le_bytes();
        let door = usize::from(door >> 1);
        let facing = self.game.hero().facing;
        let mut opened = self.game.room().open_doors_around;
        if direction ^ faces::DOWN == facing {
            opened |= UPPER_BITMASKS[door];
        } else {
            opened &= !UPPER_BITMASKS[door];
        }
        if opened == self.game.room().open_doors_around {
            return false;
        }
        self.game.room_mut().open_doors_around = opened;
        self.draw_eye_watch_door(door);
        let position = self.game.doors().places[door];
        self.hooks
            .dungeon_prep_overlay_transfer_next(&mut self.game, 0, position);
        self.dungeon_load_toggle_door_attr_other_entry(door);
        self.game.display_mut().pending_map_stripes = 1;
        self.game.sounds_mut().effect_b = noise::DOOR_OPENS;
        true
    }

    pub fn dungeon_process_torches_and_doors(&mut self) {
        /// How a curtain looks that was cut, in the list of doors.
        const CUT_CURTAIN: usize = 43;
        self.burn_torches_down();
        if self.game.hero().is_held == 0 && self.push_door() {
            return;
        }
        if self.see_invisible_door() {
            return;
        }
        /// The step of a swing in which the sword cuts.
        const CUTS: u8 = 4;
        if self.game.hero().tool_buttons & SWORD == 0 || self.game.hero().sword_step != CUTS {
            return;
        }
        let hero = self.game.hero();
        let mut position = Self::tile_at(
            hero.x.wrapping_add_signed(i16::from(hero.sword_x)),
            hero.y.wrapping_add_signed(i16::from(hero.sword_y)),
        );
        /// The sword cuts one of four tiles. Something can begin above or to the left.
        const PROBES: [(bool, bool, u16); 4] = [
            (true, true, 0),
            (true, false, 1),
            (false, true, DOWN as u16 - 1),
            (false, false, 1),
        ];
        /// There are four kinds of what can be cut.
        const KINDS: u8 = 4;
        let mut found = None;
        for (above, left, delta) in PROBES {
            position = position.wrapping_add(delta);
            let kind = self.collision_attribute(TileWordIndex::new(usize::from(position)));
            let kind = kind / KINDS * KINDS;
            if kind == ground::CUTTABLE || kind & ground::GROUP == ground::DOOR {
                found = Some(((above, left), kind));
                break;
            }
        }
        let Some(((above, left), attribute)) = found else {
            return;
        };
        let address;
        if attribute == ground::CUTTABLE {
            let is_cuttable = |this: &Self, position: u16| {
                let kind = this.collision_attribute(TileWordIndex::new(usize::from(position)));
                kind / KINDS * KINDS == ground::CUTTABLE
            };
            for (looks, step) in [(above, DOWN as u16), (left, 1)] {
                let before = position.wrapping_sub(step);
                if looks && is_cuttable(self, before) {
                    position = before;
                }
            }
            let kind = self.collision_attribute(TileWordIndex::new(usize::from(position))) % KINDS;
            self.write_attr2(usize::from(position), ground::both(ground::THING));
            self.write_attr2(usize::from(position) + DOWN, ground::both(ground::THING));
            let source = self.tiles(tiles::CUT[usize::from(kind)]);
            address = position.wrapping_sub(DOWN_RIGHT as u16).wrapping_mul(2);
            self.room_draw_object_nx4(BLOCK, &source, usize::from(address / 2));
        } else {
            self.game.room_mut().door_position = position;
            let door = usize::from(attribute & ground::WHICH);
            if self.game.doors().kinds[door] as u8 != door::CURTAIN {
                return;
            }
            self.game.sounds_mut().effect_b = noise::SECRET;
            address = self.game.doors().places[door];
            self.game.room_mut().open_doors_around |= UPPER_BITMASKS[door];
            self.game.room_mut().open_doors |= UPPER_BITMASKS[door];
            self.game.room_mut().door_counter = 0;
            self.game.room_mut().door = (door as u16) * 2;
            self.game.room_mut().opening_door = (door as u16) * 2;
            let source =
                self.object_data::<{ BLOCK * BLOCK }>(DOOR_TYPE_SRC_DATA[CUT_CURTAIN].into());
            self.room_draw_object_nx4(BLOCK, &source, usize::from(address / 2));
            self.dungeon_load_toggle_door_attr_other_entry(door);
        }
        self.hooks
            .dungeon_prep_overlay_transfer_next(&mut self.game, 0, address);
        let pan = self
            .hooks
            .dungeon_calculate_sfx_pan(&self.game, address % (DOWN as u16 * 2) * 2);
        SoundPort::EffectsA.overwrite(&mut self.game, SoundRequest::with_pan(act::SWORD_CUTS, pan));
        self.game.display_mut().pending_tile_edits = 1;
    }
}
