//! How characters burst, fall, burn and drown, and what they leave.

use super::*;

impl<'a, 'h, H: SpriteHooks> Sprite<'a, 'h, H> {
    pub fn sprite_func8(&mut self, slot: usize) {
        self.game.set_sprite_state(slot, 1);
        self.game.set_sprite_main_delay(slot, 0x1f);
        self.game.sounds_mut().effect_a = 0;
        self.hooks.sprite_sfx2_with_pan(&mut self.game, slot, 0x20);
    }

    pub fn sprite_func22(&mut self, slot: usize) {
        let sound = SoundRequest::at_world_x(&self.game, 0x28, self.sprite_get_x(slot));
        SoundPort::EffectsA.overwrite(&mut self.game, sound);
        self.game.set_sprite_state(slot, 3);
        self.game.set_sprite_main_delay(slot, 15);
        self.game.set_sprite_ai_state(slot, 0);
        self.hooks.random_u8(&mut self.game);
        self.game.set_sprite_flags2(slot, 3);
    }

    pub fn sprite_handle_absorption_by_player(&mut self, slot: usize) {
        self.game.set_sprite_state(slot, 0);
        let item = self
            .game
            .sprite(slot)
            .kind()
            .wrapping_sub(props::FIRST_PICKUP);
        self.hooks
            .sprite_sfx3_with_pan(&mut self.game, slot, ABSORPTION_SFX[usize::from(item)]);
        match item {
            0 => self.game.add_amount(Amount::HealthRefill, 8),
            1..=3 => self.game.add_amount(
                Amount::Money,
                i64::from(RUPEES_ABSORPTION[usize::from(item - 1)]),
            ),
            4..=6 => self.game.add_amount(
                Amount::BombRefill,
                i64::from(BOMBS_ABSORPTION[usize::from(item - 4)]),
            ),
            7 => self.game.add_amount(Amount::MagicRefill, 0x10),
            8 => self.game.set_amount(Amount::MagicRefill, 0x80),
            9 => self.game.add_amount(
                Amount::ArrowRefill,
                i64::from(if self.game.sprite(slot).head_direction() == 0 {
                    5
                } else {
                    self.game.sprite(slot).head_direction()
                }),
            ),
            10 => self.game.add_amount(Amount::ArrowRefill, 10),
            11 => {
                self.hooks.sprite_sfx2_with_pan(&mut self.game, slot, 0x31);
                self.game.add_amount(Amount::HealthRefill, 56);
            }
            12 | 13 => {
                if item == 12 {
                    self.game.add_amount(Amount::Keys, 1);
                } else {
                    self.game.hero_mut().receipt_method = 0;
                    SpriteHooks::link_receive_item(self.hooks, &mut self.game, 0x32, 0);
                }
                self.game
                    .set_sprite_scratch_n(slot, self.game.sprite(slot).subtype());
                let flag =
                    u16::from(ABSORB_BIG_KEY[usize::from(self.game.sprite(slot).death_action())])
                        << 8;
                self.game.room_mut().progress |= flag;
                self.sprite_manually_set_death_flag_uw(slot);
            }
            14 => {
                self.game.pack_mut().shield = self.game.sprite(slot).subtype();
                if self.hooks.enhanced_features0() & 4096 != 0 {
                    self.hooks.palette_load_shield(&mut self.game);
                }
            }
            _ => unreachable!("invalid absorbable sprite type"),
        }
    }

    pub fn sprite_check_absorption_by_player(&mut self, slot: usize) {
        if self.game.sprite(slot).aux4_delay() == 0 && self.sprite_check_damage_to_player_1(slot) {
            self.sprite_handle_absorption_by_player(slot);
        }
    }

    pub fn sprite_draw_absorbable_transient(&mut self, slot: usize, transient: bool) -> bool {
        if transient && self.sprite_return_if_phasing_out(slot) {
            return false;
        }
        if self.game.drawing().sorts == 0 && self.game.scene().indoors != 0 {
            self.game.set_sprite_object_priority(slot, 0x30);
        }
        if self.game.look().loaded_characters >= 3 {
            return false;
        }
        if self.game.sprite(slot).aux2_delay() != 0 {
            self.cel_allocate_from_region_c(12);
        }
        if self.game.sprite(slot).scratch_e() != 0 {
            if self.hooks.enhanced_features0() & 4096 != 0 {
                self.game.set_sprite_scratch_b(slot, 0);
            }
            return true;
        }
        let kind = self.game.sprite(slot).kind();
        assert!((props::FIRST_PICKUP..props::FIRST_PICKUP + 19).contains(&kind));
        let numbered = ABSORBABLE_TAB2[usize::from(kind - props::FIRST_PICKUP)];
        if numbered != 0 {
            self.sprite_draw_numbered_absorbable(slot, numbered);
            return false;
        }
        match ABSORBABLE_TAB1[usize::from(kind - props::FIRST_PICKUP)] {
            0 => self.sprite_draw_single_small(slot),
            2 if kind == props::SHIELD && self.game.sprite(slot).subtype() == 1 => {
                self.sprite_draw_thin_and_tall(slot)
            }
            2 => {
                if kind == props::SHIELD {
                    self.game.set_sprite_graphics(slot, 1);
                }
                self.sprite_draw_single_large(slot);
            }
            _ => self.sprite_draw_thin_and_tall(slot),
        }
        false
    }

    pub fn sprite_draw_numbered_absorbable(&mut self, slot: usize, number: u8) {
        let base = usize::from(number - 1) * 3;
        let mut info = PrepCelCoordsRet::default();
        if self.sprite_prep_cel_coord_or_double_ret(slot, &mut info) {
            return;
        }
        let count = if self.game.sprite(slot).head_direction() < 1 {
            3
        } else {
            2
        };
        let cel = self.current_cel_index();
        for output in 0..count {
            let i = count - 1 - output;
            let j = base + i;
            cel::set_helper0(
                &mut self.game,
                cel + output,
                info.x.wrapping_add_signed(NUMBERED_ABSORBABLE_X[j]),
                info.y.wrapping_add_signed(NUMBERED_ABSORBABLE_Y[j]),
                NUMBERED_ABSORBABLE_CHAR[j],
                info.flags,
                NUMBERED_ABSORBABLE_EXT[j],
            );
        }
        self.sprite_draw_shadow(slot, &mut info);
    }

    pub fn sprite_explode_spawn_ea(&mut self, slot: usize) {
        let kind = self.game.sprite(slot).kind();
        self.game.cast_mut().counter = kind;
        let mut info = SpriteSpawnInfo::default();
        let spawned = self.sprite_spawn_dynamically_ex(slot, props::HEART_CONTAINER, &mut info, 14);
        if spawned < 0 {
            return;
        }
        let spawned = spawned as usize;
        self.sprite_set_spawned_coordinates(spawned, info);
        self.game.set_sprite_velocity_z(spawned, 32);
        self.game.set_sprite_floor(spawned, self.game.hero().layer);
        self.game
            .set_sprite_scratch_a(spawned, if spawned == 9 { 2 } else { 6 });
        // The original adds 3 first and 16 instead for one boss; only the last
        // position counts.
        let place = self.game.quest().character_rules(kind).heart;
        let below = match place {
            HeartPlace::Below(pixels) => pixels,
            HeartPlace::RoomCenter => 3,
        };
        self.sprite_set_y(spawned, info.r2_y.wrapping_add(below));
        if place == HeartPlace::RoomCenter {
            self.game.set_sprite_x_low(spawned, 0x78);
            self.game.set_sprite_y_low(spawned, 0x78);
            self.game
                .set_sprite_x_high(spawned, (self.game.hero().x >> 8) as u8);
            self.game
                .set_sprite_y_high(spawned, (self.game.hero().y >> 8) as u8);
        }
    }

    pub fn sprite_kill_friends(&mut self) {
        let current = usize::from(self.game.cast().slot);
        self.in_every_group(|sprites, number| {
            for slot in SpriteSlot::all().rev() {
                let slot = slot.index();
                if (slot != current || number > 0)
                    && sprites.game.sprite(slot).state() != 0
                    && sprites.game.sprite(slot).deflection_bits() & 2 == 0
                    && !sprites.game.character_rules(slot).outlives_leader
                {
                    sprites.game.set_sprite_state(slot, 6);
                    sprites.game.set_sprite_main_delay(slot, 15);
                    sprites.game.set_sprite_flags3(slot, 0);
                    sprites.game.set_sprite_flags5(slot, 0);
                    sprites.game.set_sprite_flags2(slot, 3);
                }
            }
        });
    }

    pub fn sprite_module_fall1(&mut self, slot: usize) {
        if self.game.sprite(slot).main_delay() == 0 {
            self.game.set_sprite_state(slot, 0);
            self.sprite_manually_set_death_flag_uw(slot);
            return;
        }
        let mut info = PrepCelCoordsRet::default();
        if !self.sprite_prep_cel_coord_or_double_ret(slot, &mut info) {
            self.sprite_fall_draw(slot, &info);
        }
    }

    pub fn sprite_module_fall2(&mut self, slot: usize) {
        let mut delay = self.game.sprite(slot).main_delay();
        if delay == 0 {
            self.game.set_sprite_state(slot, 0);
            self.sprite_manually_set_death_flag_uw(slot);
            return;
        }
        if delay >= 0x40 {
            if self.game.sprite(slot).cel_flags() != 5 {
                if delay & 7 | self.game.scene().step | self.game.cast().are_paused == 0 {
                    self.hooks.sprite_sfx3_with_pan(&mut self.game, slot, 0x31);
                }
                self.run_sprite_active_main(slot);
                let mut info = PrepCelCoordsRet::default();
                if self.sprite_prep_cel_coord_or_double_ret(slot, &mut info) {
                    return;
                }
                self.sprite_draw_distress_custom(
                    info.x,
                    info.y.wrapping_sub(8),
                    delay.wrapping_add(20),
                );
                return;
            }
            delay = 63;
            self.game.set_sprite_main_delay(slot, delay);
        }
        if delay == 61 {
            self.hooks.sprite_sfx2_with_pan(&mut self.game, slot, 0x20);
        }
        let frame = usize::from(delay >> 1);
        if self.game.character_rules(slot).fall_pictures.is_some() {
            self.game.set_sprite_graphics(slot, SPRITE_FALL_TAB2[frame]);
            self.sprite_draw_falling_helma_beetle(slot);
        } else {
            let mut graphics = SPRITE_FALL_TAB1[frame];
            if graphics < 12 {
                graphics = graphics.wrapping_add(
                    SPRITE_FALL_TAB4[usize::from(self.game.sprite(slot).scratch_d())] as u8,
                );
            }
            self.game.set_sprite_graphics(slot, graphics);
            self.sprite_draw_falling_humanoid(slot);
        }
        if self.game.scene().frame
            & SPRITE_FALL_TAB3[usize::from(self.game.sprite(slot).main_delay() >> 3)]
            | self.game.scene().step
            != 0
        {
            return;
        }
        self.sprite_check_tile_property(slot, 0x68);
        if self.game.cast().tile_kind != 0x20 {
            self.game.set_sprite_recoil_y(slot, 0);
            self.game.set_sprite_recoil_x(slot, 0);
        }
        self.game
            .set_sprite_velocity_y(slot, ((self.game.sprite(slot).recoil_y() as i8) >> 2) as u8);
        self.game
            .set_sprite_velocity_x(slot, ((self.game.sprite(slot).recoil_x() as i8) >> 2) as u8);
        self.sprite_move_xy(slot);
    }

    pub fn force_prize_drop(&mut self, slot: usize, prize: u8, sequence: usize) {
        let place = &mut self.game.cast_mut().prize_places[sequence];
        let index = prize.wrapping_mul(8) | *place;
        *place = place.wrapping_add(1) & 7;
        self.prepare_enemy_drop(slot, PRIZE_ITEMS[usize::from(index)]);
    }

    pub fn prepare_enemy_drop(&mut self, slot: usize, item: u8) {
        self.game.set_sprite_kind(slot, item);
        if item == props::BIG_KEY {
            self.hooks
                .sprite_prep_big_key_load_graphics(&mut self.game, slot);
        } else if item == props::KEY {
            self.hooks
                .sprite_prep_key_set_item_drop(&mut self.game, slot);
        }
        self.game.set_sprite_state(slot, 9);
        let saved_z = self.game.sprite(slot).z();
        self.sprite_prep_load_properties(slot);
        self.game.set_sprite_ignore_projectile(
            slot,
            self.game.sprite(slot).ignore_projectile().wrapping_add(1),
        );
        let prize_index = usize::from(
            self.game
                .sprite(slot)
                .kind()
                .wrapping_sub(props::FIRST_PICKUP),
        );
        let z = if prize_index < PRIZE_Z.len() {
            PRIZE_Z[prize_index]
        } else if prize_index < PRIZE_Z.len() + PERISH_OVERLAY_X.len() {
            PERISH_OVERLAY_X[prize_index - PRIZE_Z.len()] as u8
        } else {
            // Preserve the C port's intentional out-of-bounds table read used
            // by the pulverized Buzz Blob path. These arrays are adjacent.
            PERISH_OVERLAY_Y[prize_index - PRIZE_Z.len() - PERISH_OVERLAY_X.len()] as u8
        };
        self.game.set_sprite_velocity_z(slot, z & 0xf0);
        self.sprite_set_x(
            slot,
            self.sprite_get_x(slot).wrapping_add(u16::from(z & 0x0f)),
        );
        self.game.set_sprite_z(slot, saved_z);
        self.game.set_sprite_aux4_delay(slot, 21);
        self.game.set_sprite_stunned(slot, 0xff);
        self.sprite_death_func4(slot);
    }

    pub fn sprite_death_func4(&mut self, slot: usize) {
        if self.game.character_rules(slot).shares_boss_fight
            && self.sprite_check_if_screen_is_clear()
        {
            self.hooks.ancilla_spawn_falling_prize(&mut self.game, 4);
        }
        self.sprite_manually_set_death_flag_uw(slot);
        self.game.cast_mut().kills = self.game.cast().kills.wrapping_add(1);
        if self.game.character_rules(slot).blocks_the_way {
            self.game.set_sprite_state(slot, 9);
            self.game.set_sprite_graphics(slot, 4);
            // The second-entry death animation is invoked by SpriteDeath_MainEx.
            self.sprite_death_main_ex(slot, true);
        }
    }

    pub fn sprite_do_the_death(&mut self, slot: usize) {
        let kind = self.game.sprite(slot).kind();
        if self.hooks.finish_sprite_death(&mut self.game, slot, kind) {
            return;
        }
        if let Some(song) = self.game.quest().song_after_death_of(
            self.game.memory(),
            kind,
            self.game.area().region.to_le_bytes()[0],
        ) {
            self.game.sounds_mut().song = song;
        }
        let drop = self.game.sprite(slot).death_action();
        if drop != 0 {
            self.game
                .set_sprite_subtype(slot, self.game.sprite(slot).scratch_n());
            self.game.set_sprite_scratch_n(slot, 0xff);
            self.prepare_enemy_drop(
                slot,
                if drop == 1 {
                    props::KEY
                } else if drop == 3 {
                    props::GREEN_RUPEE
                } else {
                    props::BIG_KEY
                },
            );
            return;
        }
        let raw_prize = self.game.sprite(slot).flags5() & 0x0f;
        if raw_prize != 0 {
            let prize = raw_prize.wrapping_sub(1);
            let luck = self.game.cast().luck;
            if luck != 0 {
                let counter = self.game.cast().lucky_kills.wrapping_add(1);
                self.game.cast_mut().lucky_kills = counter;
                if counter >= 10 {
                    self.game.cast_mut().luck = 0;
                }
                if luck == 1 {
                    self.force_prize_drop(slot, prize, 1);
                    return;
                }
            } else if self.hooks.random_u8(&mut self.game) & PRIZE_MASKS[usize::from(prize)] == 0 {
                self.force_prize_drop(slot, prize, usize::from(prize));
                return;
            }
        }
        self.game.set_sprite_state(slot, 0);
        self.sprite_death_func4(slot);
    }

    pub fn sprite_death_draw_poof(&mut self, slot: usize) {
        if self.game.room().collision == 4 {
            self.game.set_sprite_object_priority(slot, 0x30);
        }
        let mut info = PrepCelCoordsRet::default();
        if self.sprite_prep_cel_coord_or_double_ret(slot, &mut info) {
            return;
        }
        let offset = (self.game.sprite(slot).flags3() & 0x20) >> 3;
        let mut frame = usize::from((self.game.sprite(slot).main_delay() & 0x1c) ^ 0x1c) + 3;
        let first = self.current_cel_index();
        for output in 0..4 {
            if PERISH_OVERLAY_CHAR[frame] != 0 {
                self.set_cel_plain(
                    first + output,
                    u16::from(
                        self.game.work().drawn_at[0]
                            .wrapping_sub(offset)
                            .wrapping_add(PERISH_OVERLAY_X[frame] as u8),
                    ),
                    u16::from(
                        self.game.work().drawn_at[1]
                            .wrapping_sub(offset)
                            .wrapping_add(PERISH_OVERLAY_Y[frame] as u8),
                    ),
                    PERISH_OVERLAY_CHAR[frame],
                    info.flags & 0x30 | PERISH_OVERLAY_FLAGS[frame],
                    cel::size(&self.game, first + output),
                );
            }
            // Not used again when it was the first.
            frame = frame.wrapping_sub(1);
        }
        self.sprite_correct_cel_entries(slot, 3, 0);
    }

    pub fn sprite_death_main_ex(&mut self, slot: usize, second_entry: bool) {
        if !second_entry {
            let kind = self.game.sprite(slot).kind();
            if kind == props::SCENERY {
                self.hooks
                    .throwable_scenery_scatter_into_debris(&mut self.game, slot);
                return;
            }
            if self.game.character_rules(slot).animates_death
                || kind == props::BOMB && self.game.sprite(slot).scratch_c() >= 2
            {
                self.run_sprite_active_main(slot);
                return;
            }
            if self.game.sprite(slot).main_delay() == 0 {
                self.sprite_do_the_death(slot);
                return;
            }
        }
        if (self.game.sprite(slot).flags3() as i8) < 0 {
            self.run_sprite_active_main(slot);
            return;
        }
        if (self.game.scene().frame & 3) | self.game.scene().step | self.game.cast().are_paused == 0
        {
            self.game
                .set_sprite_main_delay(slot, self.game.sprite(slot).main_delay().wrapping_add(1));
        }
        self.sprite_death_draw_poof(slot);
        if !self.game.character_rules(slot).blocks_the_way
            && self.game.sprite(slot).main_delay() < 10
        {
            return;
        }
        cel::CelPointers::advance_entries(&mut self.game, 4);
        let flags = self.game.sprite(slot).flags2();
        self.game.set_sprite_flags2(slot, flags.wrapping_sub(4));
        self.run_sprite_active_main(slot);
        self.game.set_sprite_flags2(slot, flags);
    }

    pub fn sprite_module_die(&mut self, slot: usize) {
        self.sprite_death_main_ex(slot, false);
    }

    pub fn sprite_module_burn(&mut self, slot: usize) {
        const FLAME_GRAPHICS: [u8; 32] = [
            5, 4, 3, 1, 2, 0, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1,
            2, 3, 0,
        ];
        self.game.set_sprite_hit_timer(slot, 0);
        let frame = self.game.sprite(slot).main_delay().wrapping_sub(1);
        if frame == 0 {
            self.sprite_do_the_death(slot);
            return;
        }
        let graphics = self.game.sprite(slot).graphics();
        let cel_flags = self.game.sprite(slot).cel_flags();
        self.game
            .set_sprite_graphics(slot, FLAME_GRAPHICS[usize::from(frame >> 3)]);
        self.game.set_sprite_cel_flags(slot, 3);
        self.hooks.flame_draw(&mut self.game, slot);
        self.game.set_sprite_cel_flags(slot, cel_flags);
        self.game.set_sprite_graphics(slot, graphics);
        cel::CelPointers::advance_entries(&mut self.game, 2);
        if self.game.sprite(slot).main_delay() >= 0x10 {
            let flags = self.game.sprite(slot).flags2();
            self.game.set_sprite_flags2(slot, flags.wrapping_sub(2));
            self.run_sprite_active_main(slot);
            self.game.set_sprite_flags2(slot, flags);
        }
    }

    pub fn sprite_module_explode(&mut self, slot: usize) {
        const DRAW: [DrawMultipleData; 32] = [
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x0060,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x0060,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x0060,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x0060,
                ext: 2,
            },
            DrawMultipleData {
                x: -5,
                y: -5,
                char_flags: 0x0062,
                ext: 2,
            },
            DrawMultipleData {
                x: 5,
                y: -5,
                char_flags: 0x4062,
                ext: 2,
            },
            DrawMultipleData {
                x: -5,
                y: 5,
                char_flags: 0x8062,
                ext: 2,
            },
            DrawMultipleData {
                x: 5,
                y: 5,
                char_flags: 0xc062,
                ext: 2,
            },
            DrawMultipleData {
                x: -8,
                y: -8,
                char_flags: 0x0062,
                ext: 2,
            },
            DrawMultipleData {
                x: 8,
                y: -8,
                char_flags: 0x4062,
                ext: 2,
            },
            DrawMultipleData {
                x: -8,
                y: 8,
                char_flags: 0x8062,
                ext: 2,
            },
            DrawMultipleData {
                x: 8,
                y: 8,
                char_flags: 0xc062,
                ext: 2,
            },
            DrawMultipleData {
                x: -8,
                y: -8,
                char_flags: 0x0064,
                ext: 2,
            },
            DrawMultipleData {
                x: 8,
                y: -8,
                char_flags: 0x4064,
                ext: 2,
            },
            DrawMultipleData {
                x: -8,
                y: 8,
                char_flags: 0x8064,
                ext: 2,
            },
            DrawMultipleData {
                x: 8,
                y: 8,
                char_flags: 0xc064,
                ext: 2,
            },
            DrawMultipleData {
                x: -8,
                y: -8,
                char_flags: 0x0066,
                ext: 2,
            },
            DrawMultipleData {
                x: 8,
                y: -8,
                char_flags: 0x4066,
                ext: 2,
            },
            DrawMultipleData {
                x: -8,
                y: 8,
                char_flags: 0x8066,
                ext: 2,
            },
            DrawMultipleData {
                x: 8,
                y: 8,
                char_flags: 0xc066,
                ext: 2,
            },
            DrawMultipleData {
                x: -8,
                y: -8,
                char_flags: 0x0068,
                ext: 2,
            },
            DrawMultipleData {
                x: 8,
                y: -8,
                char_flags: 0x0068,
                ext: 2,
            },
            DrawMultipleData {
                x: -8,
                y: 8,
                char_flags: 0x0068,
                ext: 2,
            },
            DrawMultipleData {
                x: 8,
                y: 8,
                char_flags: 0x0068,
                ext: 2,
            },
            DrawMultipleData {
                x: -8,
                y: -8,
                char_flags: 0x006a,
                ext: 2,
            },
            DrawMultipleData {
                x: 8,
                y: -8,
                char_flags: 0x406a,
                ext: 2,
            },
            DrawMultipleData {
                x: -8,
                y: 8,
                char_flags: 0x806a,
                ext: 2,
            },
            DrawMultipleData {
                x: 8,
                y: 8,
                char_flags: 0xc06a,
                ext: 2,
            },
            DrawMultipleData {
                x: -8,
                y: -8,
                char_flags: 0x004e,
                ext: 2,
            },
            DrawMultipleData {
                x: 8,
                y: -8,
                char_flags: 0x404e,
                ext: 2,
            },
            DrawMultipleData {
                x: -8,
                y: 8,
                char_flags: 0x804e,
                ext: 2,
            },
            DrawMultipleData {
                x: 8,
                y: 8,
                char_flags: 0xc04e,
                ext: 2,
            },
        ];
        if self.game.sprite(slot).scratch_a() != 0 {
            if self.game.sprite(slot).main_delay() == 0 {
                self.game.set_sprite_state(slot, 0);
                if (0..16)
                    .rev()
                    .any(|other| self.game.sprite(other).state() == 4)
                    || self
                        .game
                        .any_in_other_groups(|group, other| group.state(other) == 4)
                {
                    return;
                }
                self.game.look_mut().half_slot = 1;
                if !self.sprite_check_if_screen_is_clear() {
                    self.game.menu_mut().is_blocked = 0;
                }
            } else {
                let frame = usize::from((self.game.sprite(slot).main_delay() >> 2) ^ 7) * 4;
                self.sprite_draw_multiple(slot, &DRAW[frame..frame + 4], None);
            }
            return;
        }
        self.game.set_sprite_floor(slot, 2);
        let delay = self.game.sprite(slot).main_delay();
        if delay == 32 {
            self.game.set_sprite_state(slot, 0);
            self.game.hero_mut().is_held = 0;
            if self.game.hero().pit_state != 2 && self.sprite_check_if_screen_is_clear() {
                match self.game.character_rules(slot).victory {
                    Victory::Song(song) => self.game.sounds_mut().song = song,
                    Victory::LeaveDungeon => self
                        .hooks
                        .prepare_dungeon_exit_from_boss_fight(&mut self.game),
                    Victory::HeartContainer => {
                        self.sprite_explode_spawn_ea(slot);
                        return;
                    }
                }
            }
        }
        if delay >= 64 && (delay >= 0x70 || delay & 1 == 0) {
            self.run_sprite_active_main(slot);
        }
        let huge = self.game.character_rules(slot).huge;
        if delay >= 0xc0 {
            return;
        }
        if delay & 3 == 0 {
            self.hooks.sprite_sfx2_with_pan(&mut self.game, slot, 0x0c);
        }
        if delay & if huge { 3 } else { 7 } != 0 {
            return;
        }
        let mut info = SpriteSpawnInfo::default();
        let spawned = self.sprite_spawn_dynamically(slot, props::EXPLOSION, &mut info);
        if spawned < 0 {
            return;
        }
        let spawned = spawned as usize;
        self.game.look_mut().half_slot = 11;
        self.game.set_sprite_state(spawned, 4);
        self.game.set_sprite_flags2(spawned, 3);
        self.game.set_sprite_cel_flags(spawned, 0x0c);
        const RANDOM_XY: [i8; 16] = [0, 4, 8, 12, -4, -8, -12, 0, 0, 8, 16, 24, -24, -16, -8, 0];
        let bank = if huge { 8 } else { 0 };
        let x = RANDOM_XY[usize::from(self.hooks.random_u8(&mut self.game) & 7) | bank];
        let y = RANDOM_XY[usize::from(self.hooks.random_u8(&mut self.game) & 7) | bank];
        self.sprite_set_x(spawned, info.r0_x.wrapping_add(x as i16 as u16));
        self.sprite_set_y(
            spawned,
            info.r2_y
                .wrapping_add(y as i16 as u16)
                .wrapping_sub(u16::from(info.r4_z)),
        );
        self.game.set_sprite_main_delay(spawned, 31);
        self.game.set_sprite_scratch_a(spawned, 31);
    }

    pub fn sprite_module_drown(&mut self, slot: usize) {
        const DRAW: [DrawMultipleData; 8] = [
            DrawMultipleData {
                x: -7,
                y: -7,
                char_flags: 0x0480,
                ext: 0,
            },
            DrawMultipleData {
                x: 14,
                y: -6,
                char_flags: 0x0483,
                ext: 0,
            },
            DrawMultipleData {
                x: -6,
                y: -6,
                char_flags: 0x04cf,
                ext: 0,
            },
            DrawMultipleData {
                x: 13,
                y: -5,
                char_flags: 0x04df,
                ext: 0,
            },
            DrawMultipleData {
                x: -4,
                y: -4,
                char_flags: 0x04ae,
                ext: 0,
            },
            DrawMultipleData {
                x: 12,
                y: -4,
                char_flags: 0x44af,
                ext: 0,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x04e7,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x04e7,
                ext: 2,
            },
        ];
        const FLAGS: [u8; 4] = [0, 0x40, 0xc0, 0x80];
        const CHAR: [u8; 11] = [
            0xc0, 0xc0, 0xc0, 0xc0, 0xcd, 0xcd, 0xcd, 0xcb, 0xcb, 0xcb, 0xcb,
        ];
        if self.game.sprite(slot).ai_state() != 0 {
            if self.game.sprite(slot).scratch_a() == 6 {
                self.cel_allocate_from_region_c(8);
            }
            self.game
                .set_sprite_flags3(slot, self.game.sprite(slot).flags3() ^ 16);
            self.sprite_draw_single_large(slot);
            let index = self.current_cel_index();
            let delay = self.game.sprite(slot).main_delay();
            if delay == 1 {
                self.game.set_sprite_state(slot, 0);
            }
            let mut entry = cel::read(&self.game, index);
            if delay != 0 {
                entry.charnum = CHAR[usize::from(delay >> 1)];
                entry.flags = 0x24;
                cel::write(&mut self.game, index, entry);
                return;
            }
            entry.charnum = 0x8a;
            entry.flags = FLAGS[usize::from((self.game.sprite(slot).subtype2() >> 2) & 3)] | 0x24;
            cel::write(&mut self.game, index, entry);
            if self.sprite_return_if_paused(slot) {
                return;
            }
            self.game
                .set_sprite_subtype2(slot, self.game.sprite(slot).subtype2().wrapping_add(1));
            self.sprite_move_xy(slot);
            self.sprite_move_z(slot);
            self.game
                .set_sprite_velocity_z(slot, self.game.sprite(slot).velocity_z().wrapping_sub(2));
            if (self.game.sprite(slot).z() as i8) < 0 {
                self.game.set_sprite_z(slot, 0);
                self.game.set_sprite_main_delay(slot, 18);
                self.game
                    .set_sprite_flags3(slot, self.game.sprite(slot).flags3() & !0x10);
            }
        } else {
            if self.sprite_return_if_paused(slot) {
                return;
            }
            if self.game.scene().frame & 1 == 0 {
                self.game.set_sprite_main_delay(
                    slot,
                    self.game.sprite(slot).main_delay().wrapping_add(1),
                );
            }
            self.game.set_sprite_cel_flags(slot, 0);
            self.game.set_sprite_hit_timer(slot, 0);
            if self.game.sprite(slot).main_delay() == 0 {
                self.game.set_sprite_state(slot, 0);
            }
            let frame = usize::from((self.game.sprite(slot).main_delay() << 1 & 0xf8) >> 2);
            self.sprite_draw_multiple(slot, &DRAW[frame..frame + 2], None);
        }
    }

    pub fn sprite_module_poof(&mut self, slot: usize) {
        const X: [i8; 16] = [-6, 10, 1, 13, -6, 10, 1, 13, -7, 4, -5, 6, -1, 1, -2, 0];
        const Y: [i8; 16] = [-6, -4, 10, 9, -6, -4, 10, 9, -8, -10, 4, 3, -1, -2, 0, 1];
        const CHAR: [u8; 16] = [
            0x9b, 0x9b, 0x9b, 0x9b, 0xb3, 0xb3, 0xb3, 0xb3, 0x8a, 0x8a, 0x8a, 0x8a, 0x8a, 0x8a,
            0x8a, 0x8a,
        ];
        const FLAGS: [u8; 16] = [
            0x24, 0xa4, 0x24, 0xa4, 0xe4, 0x64, 0xa4, 0x24, 0x24, 0xe4, 0xe4, 0xe4, 0x24, 0xe4,
            0xe4, 0xe4,
        ];
        const EXT: [u8; 16] = [0, 0, 0, 0, 0, 0, 0, 0, 2, 2, 2, 2, 2, 2, 2, 2];
        if self.game.sprite(slot).main_delay() == 0 {
            if self.game.character_rules(slot).returns_from_dust
                && self.game.sprite(slot).head_direction() != 0
            {
                let kind = self.game.sprite(slot).kind();
                let x = self.sprite_get_x(slot);
                self.prepare_enemy_drop(slot, kind);
                self.sprite_set_x(slot, x);
                self.game.set_sprite_velocity_z(slot, 0);
                self.game.set_sprite_ignore_projectile(slot, 0);
            } else if self.game.sprite(slot).death_action() == 0 {
                self.force_prize_drop(slot, 2, 2);
            } else {
                self.sprite_do_the_death(slot);
            }
            return;
        }
        let mut info = PrepCelCoordsRet::default();
        if self.sprite_prep_cel_coord_or_double_ret(slot, &mut info) {
            return;
        }
        let mut frame = usize::from((self.game.sprite(slot).main_delay() >> 1) & !3) + 3;
        let first = self.current_cel_index();
        for output in 0..4 {
            self.set_cel_plain(
                first + output,
                u16::from(self.game.work().drawn_at[0]).wrapping_add(X[frame] as i16 as u16),
                u16::from(self.game.work().drawn_at[1]).wrapping_add(Y[frame] as i16 as u16),
                CHAR[frame],
                FLAGS[frame],
                EXT[frame],
            );
            frame -= 1;
        }
        self.sprite_correct_cel_entries(slot, 3, 0xff);
    }
}
