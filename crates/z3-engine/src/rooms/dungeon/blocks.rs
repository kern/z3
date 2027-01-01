//! Blocks to push, pots to lift and the places that they uncover.

use super::*;

impl<'a, 'h, H: DungeonHooks> Dungeon<'a, 'h, H> {
    pub fn push_block_handle_falling(&mut self, mut object_x2: u8) {
        object_x2 >>= 1;
        let timeout = self.game.movables().fall_timer.wrapping_sub(1);
        self.game.movables_mut().fall_timer = timeout;
        if timeout & 0x80 == 0 {
            return;
        }
        self.game.movables_mut().fall_timer = 9;
        let animation = self.game.movables().fall_step.wrapping_add(1);
        self.game.movables_mut().fall_step = animation;
        if animation == 4 {
            let states = &mut self.game.movables_mut().states;
            at::put_low(0, &mut states[usize::from(object_x2)]);
            self.game.movables_mut().fall_step = 0;
            let pushed = self.game.movables().held[0x1].wrapping_sub(1);
            let index = usize::from(pushed == object_x2);
            self.game.movables_mut().held[index] = 0;
        }
    }

    pub fn sprite_handle_pushed_blocks_one(&mut self, index: usize) {
        assert!(index < 2);
        let (cel, ext) = self.hooks.cel_allocate_from_region_b(&mut self.game, 4);
        self.game.drawing_mut().cursor = cel;
        self.game.drawing_mut().size_cursor = ext;
        let y = self.game.movables().pushed_y(index);
        let x = self.game.movables().pushed_x(index);
        let y = y.wrapping_sub(self.game.camera().back_y.wrapping_add(1));
        let x = x.wrapping_sub(self.game.camera().back_x);
        if self.game.movables().fall_step < 3 {
            let block = CelEnt {
                x: x as u8,
                y: y as u8,
                charnum: 12,
                flags: 0x20,
            };
            cel::change(&mut self.game, cel::index_of(cel), |entry| *entry = block);
            let size = cel::current_size_index(&self.game);
            cel::set_size(&mut self.game, size, 2);
        }
    }

    pub fn sprite_dungeon_draw_all_push_blocks(&mut self) {
        for index in (0..=1).rev() {
            if self.game.movables().held[index] != 0 {
                self.sprite_handle_pushed_blocks_one(index);
            }
        }
    }

    pub fn push_block_apply_velocity(&mut self, index: usize) {
        assert!(index < 2);
        let facing = self.game.movables().push_facings[index] as u8;
        let direction = usize::from(facing >> 1);
        let mask = PUSHED_BLOCK_DIR_MASK[direction];
        self.game.hero_mut().speed_x = 0;
        self.game.hero_mut().speed_y = 0;
        let (across, velocity) = if mask & 3 != 0 {
            let velocity = if mask & 2 != 0 { -12i8 } else { 12i8 };
            self.game.hero_mut().speed_x = (velocity as u8).cast_signed();
            (true, velocity)
        } else {
            let velocity = if mask & 8 != 0 { -12i8 } else { 12i8 };
            self.game.hero_mut().speed_y = (velocity as u8).cast_signed();
            (false, velocity)
        };
        let movables = self.game.movables_mut();
        let pushed = if across {
            &mut movables.pushed_x
        } else {
            &mut movables.pushed_y
        };
        let coordinate = pushed.advance(index, i32::from(velocity) * 16, &mut movables.fractions);
        if coordinate as u8 & 0xf == movables.push_ends[index] as u8 {
            let object = usize::from(self.game.movables().held[index].wrapping_sub(1));
            self.game.movables_mut().states[object] =
                self.game.movables().states[object].wrapping_add(1);
            self.game.hero_mut().keeps_facing &= !4;
            self.game.hero_mut().pushes &= !4;
        }
        let x = self.game.movables().pushed_x(index);
        let y = self.game.movables().pushed_y(index);
        for number in 0..self.game.group_count() {
            let group = self.game.enter_group(number);
            for sprite in (0..16).rev() {
                if self.game.sprite(sprite).state() >= 9 {
                    let sprite_x = self.game.sprite(sprite).x();
                    let sprite_y = self.game.sprite(sprite).y();
                    if x.wrapping_sub(sprite_x).wrapping_add(0x10) < 0x20
                        && y.wrapping_sub(sprite_y).wrapping_add(0x10) < 0x20
                    {
                        self.game.set_sprite_scratch_f(sprite, 8);
                        self.game
                            .set_sprite_recoil_x(sprite, PUSH_BLOCK_TAB1[direction]);
                        self.game
                            .set_sprite_recoil_y(sprite, PUSH_BLOCK_TAB2[direction]);
                    }
                }
            }
            self.game.leave_group(group);
        }
    }

    pub fn push_block_handle_collision(&mut self, index: usize, x: u16, y: u16) {
        assert!(index < 2);
        self.game.hero_mut().safe_y_high = (self.game.hero().y >> 8) as u8;
        self.game.hero_mut().safe_x_high = (self.game.hero().x >> 8) as u8;
        let mut direction = 3usize;
        let mut mask = self.game.hero().direction & 0xf;
        while mask & 1 == 0 {
            mask >>= 1;
            if direction == 0 {
                return;
            }
            direction -= 1;
        }
        let link_axis = if direction < 2 {
            self.game.hero().x
        } else {
            self.game.hero().y
        };
        let block_axis = if direction < 2 { x } else { y };
        let r0 = link_axis.wrapping_add(PUSH_BLOCK_A[direction]);
        let r2 = link_axis.wrapping_add(PUSH_BLOCK_B[direction]);
        let r4 = block_axis.wrapping_add(PUSH_BLOCK_C[direction]);
        let r6 = block_axis.wrapping_add(PUSH_BLOCK_D[direction]);
        let down = direction < 2;
        let r8 = self
            .game
            .hero()
            .place(down)
            .wrapping_add(PUSH_BLOCK_E[direction]);
        let r10 = (if direction < 2 { y } else { x }).wrapping_add(PUSH_BLOCK_F[direction]);
        self.game.hero_mut().pushes &= !4;
        if (r0 >= r4 && r0 < r6) || (r2 >= r4 && r2 < r6) {
            if self.game.hero().facing == self.game.movables().push_facings[index] as u8 {
                self.game.hero_mut().pushes = self.game.hero().pushes
                    | if self.game.movables().held[index] != 0 {
                        4
                    } else {
                        1
                    };
            }
            let difference = r8.wrapping_sub(r10);
            let collides = if direction & 1 != 0 {
                r8 >= r10 && difference < 8
            } else {
                difference >= 0xfff8
            };
            if collides {
                let hero = self.game.hero_mut();
                let place = hero.place_mut(down);
                *place = place.wrapping_sub(difference);
                let step = hero.step_mut(down);
                *step = step.wrapping_sub(difference as i8);
            }
        }
        self.hooks.handle_indoor_camera_and_doors(&mut self.game);
    }

    pub fn push_block_slide(&mut self, object_x2: u8) {
        if self.game.scene().step != 0 {
            return;
        }
        let index = usize::from(
            self.game.movables().held[0x1]
                .wrapping_sub(1)
                .wrapping_mul(2)
                == object_x2,
        );
        self.game.movables_mut().fall_timer = 9;
        self.game.movables_mut().fall_step = 0;
        self.push_block_apply_velocity(index);
        let y = self.game.movables().pushed_y(index);
        let x = self.game.movables().pushed_x(index);
        self.push_block_handle_collision(index, x, y);
    }

    pub fn dungeon_check_for_and_id_liftable_tile(&self) -> u16 {
        let index = usize::from(self.game.hero().facing >> 1);
        let x = self
            .game
            .hero()
            .x
            .wrapping_add_signed(i16::from(DUNGEON_QUERY_IF_TILE_LIFTABLE_X[index]))
            & 0x1f8;
        let y = self
            .game
            .hero()
            .y
            .wrapping_add_signed(i16::from(DUNGEON_QUERY_IF_TILE_LIFTABLE_Y[index]))
            & 0x1f8;
        let position = usize::from(
            (y << 3)
                | (x >> 3)
                | if self.game.hero().layer != 0 {
                    0x1000
                } else {
                    0
                },
        );
        let attribute = self.collision_attribute(TileWordIndex::new(position));
        if attribute & 0xf0 != 0x70 {
            return 0xffff;
        }
        let replacement = self.game.movables().states[usize::from(attribute & 0xf)];
        if replacement == 0 {
            0xffff
        } else if replacement & 0xf0f0 == 0x2020 {
            0x55
        } else {
            DUNGEON_QUERY_IF_TILE_LIFTABLE_RV[usize::from(replacement & 0xf)]
        }
    }

    pub fn dungeon_push_block_handler(&mut self) {
        while self.game.room().objects_end != self.game.room().torches_start {
            let object_x2 = self.game.room().objects_end;
            let index = usize::from(object_x2 >> 1);
            match self.game.movables().states[index] {
                1 => {
                    self.room_draw_16x16_single(object_x2 as u8);
                    let direction = usize::from(self.game.movables().push_direction >> 1);
                    self.game.movables_mut().places[index] = self.game.movables().places[index]
                        .wrapping_add_signed(PUSH_BLOCK_MOVE_DISTANCES[direction]);
                    self.game.movables_mut().states[index] = 2;
                }
                2 => {
                    self.push_block_slide(object_x2 as u8);
                    if self.game.movables().states[usize::from(self.game.room().objects_end >> 1)]
                        == 3
                    {
                        self.push_block_check_for_pit(self.game.room().objects_end as u8);
                        let state = at::DUNG_REPLACEMENT_TILE_STATE
                            + usize::from(self.game.room().objects_end >> 1) * 2;
                        self.w16(state, self.r16(state).wrapping_add(1));
                    }
                }
                4 => self.push_block_handle_falling(object_x2 as u8),
                _ => {}
            }
            self.game.room_mut().objects_end = self.game.room().objects_end.wrapping_add(2);
        }
    }

    pub fn push_block_check_for_pit(&mut self, object_x2: u8) {
        let index = usize::from(object_x2 >> 1);
        let tilemap = self.game.movables().places[index];
        if tilemap & 0x4000 == 0 {
            self.game.movables_mut().was_pushed ^= 1;
        }
        let position = usize::from((tilemap & 0x3fff) >> 1);
        let attribute = self.collision_attribute(TileWordIndex::new(position));
        if attribute == 0x20 {
            self.game.sounds_mut().effect_a = 0x20;
            let movable = usize::from(self.game.movables().sources[index] >> 2);
            let block = Block {
                room: u16::from(self.game.room().destinations[0]),
                place: tilemap,
            };
            self.game.lists_mut().set_block(movable, block);
            return;
        }
        let changable = usize::from(self.game.movables().held[0x1].wrapping_sub(1) == index as u8);
        self.game.movables_mut().held[changable] = 0;
        if attribute == 0x23 {
            self.game.room_mut().trapdoors_after_push = self.game.room().trapdoors_down ^ 1;
            self.game.movables_mut().states[index] = 4;
        } else {
            self.game.movables_mut().states[index] = 0xffff;
        }
        self.dungeon_store_2x2(position as u16, [0x922, 0x932, 0x923, 0x933], 0x27);
    }

    pub fn dungeon_lift_and_replace_liftable(&mut self, point: &mut (u16, u16)) -> u8 {
        let direction = usize::from(self.game.hero().facing >> 1);
        let x = self
            .game
            .hero()
            .x
            .wrapping_add_signed(i16::from(DUNGEON_QUERY_IF_TILE_LIFTABLE_X[direction]));
        let y = self
            .game
            .hero()
            .y
            .wrapping_add_signed(i16::from(DUNGEON_QUERY_IF_TILE_LIFTABLE_Y[direction]));
        *point = (x, y);
        self.game.sequence_mut().counter = y;
        self.game.sequence_mut().timer = x;
        let position = usize::from(
            ((y & 0x1f8) << 3)
                | ((x & 0x1f8) >> 3)
                | if self.game.hero().layer != 0 {
                    0x1000
                } else {
                    0
                },
        );
        let attribute = self.collision_attribute(TileWordIndex::new(position));
        assert_eq!(attribute & 0x70, 0x70);
        let index = usize::from(attribute & 0xf);
        let replacement = self.game.movables().states[index];
        if replacement & 0xf0f0 == 0x1010 {
            self.game.room_mut().objects_end = (index * 2) as u16;
            self.reveal_pot_item(position as u16, self.game.movables().places[index]);
            self.room_draw_16x16_single(self.game.room().objects_end as u8);
            *point = self.manip_block_something();
            DUNGEON_QUERY_IF_TILE_LIFTABLE_RV[usize::from(replacement & 0xf)] as u8
        } else if replacement & 0xf0f0 == 0x2020 {
            self.draw_lightened_hole(
                position as u16,
                (index as u16)
                    .wrapping_sub(replacement & 0xf)
                    .wrapping_mul(2),
                point,
            )
        } else {
            0
        }
    }

    pub fn draw_lightened_hole(
        &mut self,
        position: u16,
        object_x2: u16,
        point: &mut (u16, u16),
    ) -> u8 {
        self.game.room_mut().objects_end = object_x2;
        self.reveal_pot_item(
            position,
            self.game.movables().places[usize::from(object_x2 >> 1)],
        );
        for offset in [0u8, 2, 4, 6] {
            self.room_draw_16x16_single((object_x2 as u8).wrapping_add(offset));
        }
        *point = self.manip_block_something();
        0x55
    }

    pub fn handle_item_tile_action_dungeon(&mut self, x: u16, y: u16) -> u8 {
        let hammer = self.game.hero().item_in_hand & 2 != 0;
        if !hammer
            && (!self.hooks.break_pots_with_sword_enabled()
                || self.game.hero().sword_step == 0
                || self.game.pack().sword == 1)
        {
            return 0;
        }
        let position = usize::from(
            (y & 0x1f8).wrapping_mul(8)
                + x
                + if self.game.hero().layer != 0 {
                    0x1000
                } else {
                    0
                },
        );
        let tile = self.collision_attribute(TileWordIndex::new(position));
        if tile & 0xf0 != 0x70 {
            return 0;
        }
        let index = usize::from(tile & 0xf);
        let replacement = self.game.movables().states[index];
        if replacement & 0xf0f0 == 0x4040 {
            if !hammer {
                return 0;
            }
            self.game.room_mut().objects_end = (index * 2) as u16;
            self.room_draw_16x16_single(self.game.room().objects_end as u8);
            self.game.sounds_mut().effect_a = 0x11;
        } else if replacement & 0xf0f0 == 0x1010 {
            self.game.room_mut().objects_end = (index * 2) as u16;
            self.reveal_pot_item(position as u16, self.game.movables().places[index]);
            self.room_draw_16x16_single(self.game.room().objects_end as u8);
            let point = self.manip_block_something();
            at::put_low(
                self.game.ground().secret.to_le_bytes()[0] | 0x80,
                &mut self.game.ground_mut().secret,
            );
            self.hooks.sprite_spawn_immediately_smashed_terrain(
                &mut self.game,
                1,
                point.0,
                point.1,
            );
            self.hooks
                .ancilla_add_bush_poof(&mut self.game, point.0, point.1);
        }
        0
    }

    pub fn reveal_pot_item(&mut self, position: u16, object_position: u16) {
        at::put_low(0, &mut self.game.ground_mut().secret);
        let secrets = self.hooks.dungeon_secrets().to_vec();
        let room = usize::from(self.game.room().number);
        assert!(secrets.len() >= room * 2 + 2);
        let mut cursor = usize::from(u16::from_le_bytes([
            secrets[room * 2],
            secrets[room * 2 + 1],
        ]));
        let mut index = 0usize;
        let data = loop {
            assert!(secrets.len() >= cursor + 2);
            let test = u16::from_le_bytes([secrets[cursor], secrets[cursor + 1]]);
            if test == 0xffff {
                return;
            }
            assert!(secrets.len() >= cursor + 3);
            assert_eq!(test & 0x8000, 0);
            if test == object_position {
                break secrets[cursor + 2];
            }
            cursor += 3;
            index += 1;
        };
        if data == 0 {
            return;
        }
        if data < 0x80 {
            if data != 8 {
                let mask = 1u16 << index;
                let broken = &mut self.game.history_mut().pots[room];
                if *broken & mask != 0 {
                    return;
                }
                *broken |= mask;
            }
            at::put_low(
                self.game.ground().secret.to_le_bytes()[0] | data,
                &mut self.game.ground_mut().secret,
            );
        } else if data != 0x88 {
            let tile_index = usize::from(
                self.collision_attribute(TileWordIndex::new(usize::from(position))) & 0xf,
            );
            let first =
                tile_index.wrapping_sub(usize::from(self.game.movables().states[tile_index] & 0xf));
            self.game.room_mut().objects_end = (first * 2) as u16;
            self.game.sounds_mut().effect_b = 0x1b;
            let source = self.object_data::<16>(0x5ba);
            for i in 0..4 {
                let below = std::array::from_fn(|tile| source[i * 4 + tile]);
                self.game.movables_mut().set_tiles_below(first + i, below);
            }
        } else {
            let index = usize::from(self.game.room().objects_end >> 1);
            let below = [0xd0b, 0xd1b, 0x4d0b, 0x4d1b];
            self.game.movables_mut().set_tiles_below(index, below);
        }
    }
}
