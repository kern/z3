//! Torches and the dark.

use super::*;

impl<'a, 'h, H: DungeonHooks> Dungeon<'a, 'h, H> {
    pub fn dungeon_extinguish_torch(&mut self) {
        let torch = usize::from(self.game.movables().torch & 0xf);
        let object_x2 = self
            .game
            .room()
            .torches_start
            .wrapping_add((torch as u16).wrapping_mul(2));
        let object = usize::from(object_x2 >> 1);
        let mut position = self.game.movables().places[object] & 0x7fff;
        self.game.movables_mut().places[object] = position;
        let torch_data = usize::from((self.game.movables().sources[object] & 0xff) >> 1);
        self.game.lists_mut().set_torch(torch_data, position);
        position &= 0x3fff;
        self.hooks.room_draw_adjust_torch_lighting_change(
            &mut self.game,
            position,
            0xec2,
            position,
        );
        self.game.display_mut().pending_tile_edits = 1;

        if self.game.room().is_dark != 0 && self.game.room().lit_torches != 0 {
            let lit = self.game.room().lit_torches.wrapping_sub(1);
            self.game.room_mut().lit_torches = lit;
            if lit < 3 {
                if lit == 0 {
                    self.game.display_mut().blend_layers = 1;
                }
                self.game.look_mut().tint_change = LIT_TORCHES_COLOR_PLUS[usize::from(lit)];
                self.game.scene_mut().step = 10;
                self.game.scene_mut().substep = 0;
            }
        }
        self.game.movables_mut().torch_timers[torch] = 0;
        self.game.movables_mut().torch = 0;
    }

    pub fn dungeon_process_torches_and_doors(&mut self) {
        const X_OFFSETS: [i16; 4] = [0, 0, -1, 17];
        const Y_OFFSETS: [i16; 4] = [7, 24, 8, 8];
        const POS_OFFSETS: [u16; 4] = [2, 2, 0x80, 0x80];
        if self.game.scene().frame & 3 == 0 && self.game.hero().casts_spell == 0 {
            for torch in 0..16 {
                let timer = self.game.movables().torch_timers[torch];
                if timer != 0 {
                    self.game.movables_mut().torch_timers[torch] = timer.wrapping_sub(1);
                    if timer == 1 {
                        self.game.movables_mut().torch = 0xc0 + torch as u8;
                        self.dungeon_extinguish_torch();
                    }
                }
            }
        }
        if self.game.hero().is_held == 0 {
            let direction = usize::from(self.game.hero().facing >> 1);
            let mut position =
                (self.game.hero().y.wrapping_add_signed(Y_OFFSETS[direction]) & 0x1f8) << 3;
            position |= (self.game.hero().x.wrapping_add_signed(X_OFFSETS[direction]) & 0x1f8) >> 3;
            if self.game.hero().layer != 0 {
                position |= 0x1000;
            }
            let mut attribute = self.collision_attribute(TileWordIndex::new(usize::from(position)));
            if attribute & 0xf0 != 0xf0 {
                position = position.wrapping_add(POS_OFFSETS[direction]);
                attribute = self.collision_attribute(TileWordIndex::new(usize::from(position)));
            }
            if attribute & 0xf0 == 0xf0 {
                let door = usize::from(attribute & 0xf);
                self.game.room_mut().opening_door = (door as u16) * 2;
                if self.game.doors().directions[door] as usize & 3 == direction {
                    let door_type = self.game.doors().kinds[door] as u8 & 0xfe;
                    if door_type == 0x28 {
                        if self.game.hero().is_running != 0 && self.game.hero().dash_count < 63 {
                            self.game.room_mut().door_position = position;
                            let debris = self.hooks.ancilla_add_door_debris(&mut self.game);
                            if debris >= 0 {
                                let debris = debris as usize;
                                let address = self.game.doors().places[door];
                                self.game.doors_mut().debris_directions[debris] =
                                    self.game.doors().directions[door] as u8 & 3;
                                self.game.doors_mut().debris_x[debris] =
                                    self.game.room().corner_x.wrapping_add((address & 0x7e) * 4);
                                self.game.doors_mut().debris_y[debris] = self
                                    .game
                                    .room()
                                    .corner_y
                                    .wrapping_add((address & 0x1f80) >> 4);
                            }
                            self.game.sounds_mut().effect_b = 27;
                            self.game.scene_mut().step = 9;
                            self.hooks.sprite_repel_dash(&mut self.game);
                            return;
                        }
                    } else if door_type == 0x1e {
                        self.game.room_mut().door_step = 0;
                        self.game.room_mut().door_position = position;
                        let palace = usize::from(self.game.room().dungeon >> 1);
                        if self.game.pack().big_keys & UPPER_BITMASKS[palace] != 0 {
                            self.open_key_door(door, position);
                            return;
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
                    } else if (0x1c..0x2c).contains(&door_type)
                        && door_type != 0x2a
                        && self.game.use_key()
                    {
                        self.open_key_door(door, position);
                        return;
                    }
                }
            } else {
                self.game.room_mut().told_of_big_key = 0;
            }
        }

        let invisible = self.game.room().invisible_door;
        if invisible & 0x80 == 0
            && self.game.hero().in_doorway == 0
            && self.game.hero().x >> 8 == 0x0c
        {
            let direction = invisible as u8;
            let door = usize::from((invisible >> 8) >> 1);
            let mut opened = self.game.room().open_doors_around;
            if direction != self.game.hero().facing && direction ^ 2 == self.game.hero().facing {
                opened |= UPPER_BITMASKS[door];
            } else {
                opened &= !UPPER_BITMASKS[door];
            }
            if opened != self.game.room().open_doors_around {
                self.game.room_mut().open_doors_around = opened;
                self.draw_eye_watch_door(door);
                let position = self.game.doors().places[door];
                self.hooks
                    .dungeon_prep_overlay_transfer_next(&mut self.game, 0, position);
                self.dungeon_load_toggle_door_attr_other_entry(door);
                self.game.display_mut().pending_map_stripes = 1;
                self.game.sounds_mut().effect_b = 21;
                return;
            }
        }
        if self.game.hero().tool_buttons & 0x80 == 0 || self.game.hero().sword_step != 4 {
            return;
        }
        let mut position = (self
            .game
            .hero()
            .y
            .wrapping_add_signed(i16::from(self.game.hero().sword_y))
            & 0x1f8)
            << 3;
        position |= (self
            .game
            .hero()
            .x
            .wrapping_add_signed(i16::from(self.game.hero().sword_x))
            & 0x1f8)
            >> 3;
        let probes = [(0x41u8, 0u16), (0x40, 1), (1, 63), (0, 1)];
        let mut found = None;
        for (marker, delta) in probes {
            position = position.wrapping_add(delta);
            let attribute =
                self.collision_attribute(TileWordIndex::new(usize::from(position))) & 0xfc;
            if attribute == 0x6c || attribute & 0xf0 == 0xf0 {
                found = Some((marker, attribute));
                break;
            }
        }
        let Some((marker, attribute)) = found else {
            return;
        };
        let address;
        if attribute == 0x6c {
            if marker & 0x40 != 0 {
                position = position.wrapping_sub(64);
                if self.collision_attribute(TileWordIndex::new(usize::from(position))) & 0xfc
                    != 0x6c
                {
                    position = position.wrapping_add(64);
                }
            }
            if marker & 1 != 0 {
                position = position.wrapping_sub(1);
                if self.collision_attribute(TileWordIndex::new(usize::from(position))) & 0xfc
                    != 0x6c
                {
                    position = position.wrapping_add(1);
                }
            }
            let kind = self.collision_attribute(TileWordIndex::new(usize::from(position))) & 3;
            self.write_attr2(usize::from(position), 0x202);
            self.write_attr2(usize::from(position) + xy(0, 1), 0x202);
            let tiles: [u16; 4] = [0x7ea, 0x80a, 0x80a, 0x82a];
            let source = self
                .hooks
                .dungeon_object_data(usize::from(tiles[usize::from(kind)]) / 2)
                .to_vec();
            address = position.wrapping_sub(xy(1, 1) as u16).wrapping_mul(2);
            self.room_draw_object_nx4(4, &source, usize::from(address / 2));
        } else {
            self.game.room_mut().door_position = position;
            let door = usize::from(attribute & 0xf);
            if self.game.doors().kinds[door] as u8 != 0x32 {
                return;
            }
            self.game.sounds_mut().effect_b = 27;
            address = self.game.doors().places[door];
            self.game.room_mut().open_doors_around |= UPPER_BITMASKS[door];
            self.game.room_mut().open_doors |= UPPER_BITMASKS[door];
            self.game.room_mut().door_counter = 0;
            self.game.room_mut().door = (door as u16) * 2;
            self.game.room_mut().opening_door = (door as u16) * 2;
            let source = self.object_data::<16>(DOOR_TYPE_SRC_DATA[0x56 / 2] as usize);
            self.room_draw_object_nx4(4, &source, usize::from(address / 2));
            self.dungeon_load_toggle_door_attr_other_entry(door);
        }
        self.hooks
            .dungeon_prep_overlay_transfer_next(&mut self.game, 0, address);
        let pan = self
            .hooks
            .dungeon_calculate_sfx_pan(&self.game, (address & 0x7f) * 2);
        SoundPort::EffectsA.overwrite(&mut self.game, SoundRequest::with_pan(30, pan));
        self.game.display_mut().pending_tile_edits = 1;
    }
}
