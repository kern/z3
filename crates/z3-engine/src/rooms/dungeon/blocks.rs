//! Blocks to push, pots to lift and the places that they uncover.

use super::names::*;
use super::shapes::tiles;
use super::*;
use crate::words::{BELOW_ZERO, GROUP_SIZE, NOWHERE, act, ground, noise, way};

/// What a block that can be pushed is doing.
mod block {
    pub const STARTS: u16 = 1;
    pub const SLIDES: u16 = 2;
    pub const ARRIVED: u16 = 3;
    pub const FALLS: u16 = 4;
}

/// Turns between the pictures of a block that falls, and how many there are.
const FALLS_EVERY: u8 = 9;
const PICTURES: u8 = 4;
/// The hero pushes something that moves, among what they push.
const MOVES: u8 = 4;
/// Things that can be lifted say here what they are, and in both digits what part.
const WHAT: u16 = 0xf0f0;
const PART: u16 = 0x000f;
/// What the hero lifts when it is a large stone.
const LARGE_STONE: u8 = 0x55;

impl<'a, 'h, H: DungeonHooks> Dungeon<'a, 'h, H> {
    pub fn push_block_handle_falling(&mut self, mut object_x2: u8) {
        object_x2 >>= 1;
        let timeout = self.game.movables().fall_timer.wrapping_sub(1);
        self.game.movables_mut().fall_timer = timeout;
        if timeout & BELOW_ZERO == 0 {
            return;
        }
        self.game.movables_mut().fall_timer = FALLS_EVERY;
        let animation = self.game.movables().fall_step.wrapping_add(1);
        self.game.movables_mut().fall_step = animation;
        if animation == PICTURES {
            let states = &mut self.game.movables_mut().states;
            at::put_low(0, &mut states[usize::from(object_x2)]);
            self.game.movables_mut().fall_step = 0;
            let pushed = self.game.movables().held[0x1].wrapping_sub(1);
            let index = usize::from(pushed == object_x2);
            self.game.movables_mut().held[index] = 0;
        }
    }

    pub fn sprite_handle_pushed_blocks_one(&mut self, index: usize) {
        /// Bytes of one picture, and the picture of a block.
        const PICTURE_SIZE: u8 = 4;
        const BLOCK_PICTURE: u8 = 12;
        const COLORS: u8 = 0x20;
        /// A block that falls is seen for so many of its pictures.
        const IS_SEEN: u8 = 3;
        assert!(index < 2);
        let (cel, ext) = self
            .hooks
            .cel_allocate_from_region_b(&mut self.game, PICTURE_SIZE);
        self.game.drawing_mut().cursor = cel;
        self.game.drawing_mut().size_cursor = ext;
        let y = self.game.movables().pushed_y(index);
        let x = self.game.movables().pushed_x(index);
        let y = y.wrapping_sub(self.game.camera().back_y.wrapping_add(1));
        let x = x.wrapping_sub(self.game.camera().back_x);
        if self.game.movables().fall_step < IS_SEEN {
            let block = CelEnt {
                x: x as u8,
                y: y as u8,
                charnum: BLOCK_PICTURE,
                flags: COLORS,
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
        /// In sixteenths of a dot.
        const SPEED: i8 = 12;
        const PARTS: i32 = 16;
        /// Blocks stop at a place in a block of the land.
        const BLOCK_DOTS: u8 = 16;
        /// Creatures closer than this are pushed away, for so many turns.
        const NEAR: u16 = 16;
        const PUSHED_FOR: u8 = 8;
        const IS_ALIVE: u8 = 9;
        assert!(index < 2);
        let facing = self.game.movables().push_facings[index] as u8;
        let direction = usize::from(facing >> 1);
        let mask = PUSHED_BLOCK_DIR_MASK[direction];
        self.game.hero_mut().speed_x = 0;
        self.game.hero_mut().speed_y = 0;
        let (across, velocity) = if mask & way::ACROSS != 0 {
            let velocity = if mask & way::LEFT != 0 { -SPEED } else { SPEED };
            self.game.hero_mut().speed_x = velocity;
            (true, velocity)
        } else {
            let velocity = if mask & way::UP != 0 { -SPEED } else { SPEED };
            self.game.hero_mut().speed_y = velocity;
            (false, velocity)
        };
        let movables = self.game.movables_mut();
        let pushed = if across {
            &mut movables.pushed_x
        } else {
            &mut movables.pushed_y
        };
        let coordinate =
            pushed.advance(index, i32::from(velocity) * PARTS, &mut movables.fractions);
        if coordinate as u8 % BLOCK_DOTS == movables.push_ends[index] as u8 {
            let object = usize::from(self.game.movables().held[index].wrapping_sub(1));
            self.game.movables_mut().states[object] =
                self.game.movables().states[object].wrapping_add(1);
            self.game.hero_mut().keeps_facing &= !MOVES;
            self.game.hero_mut().pushes &= !MOVES;
        }
        let x = self.game.movables().pushed_x(index);
        let y = self.game.movables().pushed_y(index);
        for number in 0..self.game.group_count() {
            let group = self.game.enter_group(number);
            for sprite in (0..GROUP_SIZE).rev() {
                if self.game.sprite(sprite).state() >= IS_ALIVE {
                    let sprite_x = self.game.sprite(sprite).x();
                    let sprite_y = self.game.sprite(sprite).y();
                    if x.wrapping_sub(sprite_x).wrapping_add(NEAR) < NEAR * 2
                        && y.wrapping_sub(sprite_y).wrapping_add(NEAR) < NEAR * 2
                    {
                        self.game.set_sprite_scratch_f(sprite, PUSHED_FOR);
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
        /// The hero cannot be deeper in a block than this.
        const DEEPEST: u16 = 8;
        assert!(index < 2);
        self.game.hero_mut().safe_y_high = self.game.hero().y.to_le_bytes()[1];
        self.game.hero_mut().safe_x_high = self.game.hero().x.to_le_bytes()[1];
        const WAYS: [u8; 4] = [way::UP, way::DOWN, way::LEFT, way::RIGHT];
        let goes = self.game.hero().direction;
        let Some(direction) = WAYS.iter().rposition(|way| goes & way != 0) else {
            return;
        };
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
        self.game.hero_mut().pushes &= !MOVES;
        if (r0 >= r4 && r0 < r6) || (r2 >= r4 && r2 < r6) {
            if self.game.hero().facing == self.game.movables().push_facings[index] as u8 {
                self.game.hero_mut().pushes = self.game.hero().pushes
                    | if self.game.movables().held[index] != 0 {
                        MOVES
                    } else {
                        1
                    };
            }
            let difference = r8.wrapping_sub(r10);
            let collides = if direction & 1 != 0 {
                r8 >= r10 && difference < DEEPEST
            } else {
                difference >= DEEPEST.wrapping_neg()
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
        self.game.movables_mut().fall_timer = FALLS_EVERY;
        self.game.movables_mut().fall_step = 0;
        self.push_block_apply_velocity(index);
        let y = self.game.movables().pushed_y(index);
        let x = self.game.movables().pushed_x(index);
        self.push_block_handle_collision(index, x, y);
    }

    /// The place before the hero where they can lift something.
    fn place_to_lift(&self) -> (u16, u16) {
        let index = usize::from(self.game.hero().facing >> 1);
        let hero = self.game.hero();
        (
            hero.x
                .wrapping_add_signed(i16::from(DUNGEON_QUERY_IF_TILE_LIFTABLE_X[index])),
            hero.y
                .wrapping_add_signed(i16::from(DUNGEON_QUERY_IF_TILE_LIFTABLE_Y[index])),
        )
    }

    /// The tile at a place of the layer that the hero is on.
    fn tile_on_layer(&self, x: u16, y: u16) -> usize {
        let layer = if self.game.hero().layer != 0 {
            Tiles::FRONT
        } else {
            0
        };
        usize::from(Self::tile_at(x, y)) + layer
    }

    pub fn dungeon_check_for_and_id_liftable_tile(&self) -> u16 {
        let (x, y) = self.place_to_lift();
        let kind = self.collision_attribute(TileWordIndex::new(self.tile_on_layer(x, y)));
        if kind & ground::GROUP != ground::MOVABLE {
            return NOWHERE;
        }
        let what = self.game.movables().states[usize::from(kind & ground::WHICH)];
        if what == 0 {
            NOWHERE
        } else if what & WHAT == movable::LARGE_STONE[0] {
            LARGE_STONE.into()
        } else {
            DUNGEON_QUERY_IF_TILE_LIFTABLE_RV[usize::from(what & PART)]
        }
    }

    pub fn dungeon_push_block_handler(&mut self) {
        while self.game.room().objects_end != self.game.room().torches_start {
            let object_x2 = self.game.room().objects_end;
            let index = usize::from(object_x2 >> 1);
            match self.game.movables().states[index] {
                block::STARTS => {
                    self.room_draw_16x16_single(object_x2 as u8);
                    let direction = usize::from(self.game.movables().push_direction >> 1);
                    self.game.movables_mut().places[index] = self.game.movables().places[index]
                        .wrapping_add_signed(PUSH_BLOCK_MOVE_DISTANCES[direction]);
                    self.game.movables_mut().states[index] = block::SLIDES;
                }
                block::SLIDES => {
                    self.push_block_slide(object_x2 as u8);
                    if self.game.movables().states[usize::from(self.game.room().objects_end >> 1)]
                        == block::ARRIVED
                    {
                        self.push_block_check_for_pit(self.game.room().objects_end as u8);
                        let state = at::DUNG_REPLACEMENT_TILE_STATE
                            + usize::from(self.game.room().objects_end >> 1) * 2;
                        self.w16(state, self.r16(state).wrapping_add(1));
                    }
                }
                block::FALLS => self.push_block_handle_falling(object_x2 as u8),
                _ => {}
            }
            self.game.room_mut().objects_end = self.game.room().objects_end.wrapping_add(2);
        }
    }

    pub fn push_block_check_for_pit(&mut self, object_x2: u8) {
        /// The bit of a block that does not count as pushed.
        const COUNTS_NOT: u16 = 0x4000;
        let index = usize::from(object_x2 >> 1);
        let tilemap = self.game.movables().places[index];
        if tilemap & COUNTS_NOT == 0 {
            self.game.movables_mut().was_pushed ^= 1;
        }
        let position = usize::from(tilemap / 2 % Tiles::COUNT as u16);
        let attribute = self.collision_attribute(TileWordIndex::new(position));
        if attribute == ground::PIT {
            self.game.sounds_mut().effect_a = act::FALLS;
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
        if attribute == ground::PLATE {
            self.game.room_mut().trapdoors_after_push = self.game.room().trapdoors_down ^ 1;
            self.game.movables_mut().states[index] = block::FALLS;
        } else {
            self.game.movables_mut().states[index] = NOWHERE;
        }
        self.dungeon_store_2x2(position as u16, tiles::STUCK_BLOCK, ground::FURNITURE);
    }

    pub fn dungeon_lift_and_replace_liftable(&mut self, point: &mut (u16, u16)) -> u8 {
        let (x, y) = self.place_to_lift();
        *point = (x, y);
        self.game.sequence_mut().counter = y;
        self.game.sequence_mut().timer = x;
        let position = self.tile_on_layer(x, y);
        let kind = self.collision_attribute(TileWordIndex::new(position));
        assert_eq!(kind & ground::MOVABLE, ground::MOVABLE);
        let index = usize::from(kind & ground::WHICH);
        let replacement = self.game.movables().states[index];
        if replacement & WHAT == movable::STONE {
            self.game.room_mut().objects_end = (index * 2) as u16;
            self.reveal_pot_item(position as u16, self.game.movables().places[index]);
            self.room_draw_16x16_single(self.game.room().objects_end as u8);
            *point = self.manip_block_something();
            DUNGEON_QUERY_IF_TILE_LIFTABLE_RV[usize::from(replacement & PART)] as u8
        } else if replacement & WHAT == movable::LARGE_STONE[0] {
            self.draw_lightened_hole(
                position as u16,
                (index as u16)
                    .wrapping_sub(replacement & PART)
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
        for offset in (0..BLOCK as u8 * 2).step_by(2) {
            self.room_draw_16x16_single((object_x2 as u8).wrapping_add(offset));
        }
        *point = self.manip_block_something();
        LARGE_STONE
    }

    pub fn handle_item_tile_action_dungeon(&mut self, x: u16, y: u16) -> u8 {
        /// The bit of what broke that says it was not lifted.
        const WAS_BROKEN: u8 = 0x80;
        let hammer = self.game.hero().item_in_hand & 2 != 0;
        if !hammer
            && (!self.hooks.break_pots_with_sword_enabled()
                || self.game.hero().sword_step == 0
                || self.game.pack().sword == 1)
        {
            return 0;
        }
        let position = usize::from(
            Self::tile_at(0, y)
                + x
                + if self.game.hero().layer != 0 {
                    ON_FRONT
                } else {
                    0
                },
        );
        let tile = self.collision_attribute(TileWordIndex::new(position));
        if tile & ground::GROUP != ground::MOVABLE {
            return 0;
        }
        let index = usize::from(tile & ground::WHICH);
        let replacement = self.game.movables().states[index];
        if replacement & WHAT == movable::PEG {
            if !hammer {
                return 0;
            }
            self.game.room_mut().objects_end = (index * 2) as u16;
            self.room_draw_16x16_single(self.game.room().objects_end as u8);
            self.game.sounds_mut().effect_a = act::PEG_SINKS;
        } else if replacement & WHAT == movable::STONE {
            self.game.room_mut().objects_end = (index * 2) as u16;
            self.reveal_pot_item(position as u16, self.game.movables().places[index]);
            self.room_draw_16x16_single(self.game.room().objects_end as u8);
            let point = self.manip_block_something();
            at::put_low(
                self.game.ground().secret.to_le_bytes()[0] | WAS_BROKEN,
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
        /// Each secret has a place, and what is there.
        const SECRET: usize = 3;
        /// From here on it is a change of the floor, and this one is a switch.
        const CHANGES: u8 = 0x80;
        const SWITCH: u8 = 0x88;
        /// A key is there again until it was taken.
        const KEY: u8 = 8;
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
            if test == NOWHERE {
                return;
            }
            assert!(secrets.len() >= cursor + SECRET);
            if test == object_position {
                break secrets[cursor + 2];
            }
            cursor += SECRET;
            index += 1;
        };
        if data == 0 {
            return;
        }
        if data < CHANGES {
            if data != KEY {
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
        } else if data != SWITCH {
            let tile_index = usize::from(
                self.collision_attribute(TileWordIndex::new(usize::from(position))) & ground::WHICH,
            );
            let first = tile_index
                .wrapping_sub(usize::from(self.game.movables().states[tile_index] & PART));
            self.game.room_mut().objects_end = (first * 2) as u16;
            self.game.sounds_mut().effect_b = noise::SECRET;
            let source = self.object_data::<{ BLOCK * BLOCK }>(tiles::STAIRS_BELOW);
            for i in 0..BLOCK {
                let below = std::array::from_fn(|tile| source[i * BLOCK + tile]);
                self.game.movables_mut().set_tiles_below(first + i, below);
            }
        } else {
            let index = usize::from(self.game.room().objects_end >> 1);
            self.game
                .movables_mut()
                .set_tiles_below(index, tiles::SWITCH_BELOW);
        }
    }
}
