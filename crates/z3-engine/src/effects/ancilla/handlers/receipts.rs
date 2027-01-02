//! New items held up, prizes that fall, and what brings the hero back to life.

use super::*;

/// Turns of each ring on water below a prize, and how many there are.
const RING_TURNS: u8 = 9;
const RINGS: u8 = 3;
/// The fairy's wings beat once in so many turns.
const WING_TURNS: u8 = 5;
const POWDER_TURNS: u8 = 3;
/// The effects of one who comes back to life: the fairy, the hero and the powder.
const FAIRY: usize = 0;
const HERO: usize = 1;
const POWDER: usize = 2;
const POWDER_FIRST: usize = towards::RIGHT as usize * POWDER_PICTURES;

impl<R: AncillaRuntime> Ancilla<'_, '_, R> {
    /// Exact port of `AncillaAdd_FallingPrize`.
    pub fn add_falling_prize(&mut self, kind: u8, prize_index: u8, limit: u8) -> Option<usize> {
        /// What falls where the hero stands: the first spell and a heart.
        const AT_HERO: [u8; 2] = [0, 5];
        const KINDS: usize = 7;
        const SPEED: i8 = -48;
        /// The middle of a room, which is four screens large.
        const MIDDLE: u16 = HALF_ROOM;
        const G: [i8; KINDS] = [0x40, 0, 0, 0, 0, -1, 0];
        const X: [u16; KINDS] = [0x78, 0x78, 0x78, 0x78, 0x78, 0x80, 0x78];
        const Y: [u16; KINDS] = [0x48, 0x78, 0x78, 0x78, 0x78, 0x68, 0x78];
        const SPRITE_Z: [u8; KINDS] = [0x60, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80];
        let prize = usize::from(prize_index);
        self.game.hero_mut().received_item = prize_index;
        let k = self.add_ancilla(kind, limit)?;
        let item = self.game.quest().falling_item(prize_index);
        self.set_item_to_link(k, item);
        if falls_from_sky(item) {
            self.runtime
                .decode_animated_sprite_tile(self.game, RECEIVE_ITEM_GFX[usize::from(item)]);
        }
        self.set_z_velocity(k, SPEED.cast_unsigned());
        self.set_y_velocity(k, 0);
        self.set_x_velocity(k, 0);
        self.set_step(k, 0);
        self.set_height(k, SPRITE_Z[prize]);
        self.set_aux_timer(k, RING_TURNS);
        self.set_arr3(k, 0);
        self.set_state_l(k, 0);
        self.set_state_g(k, G[prize] as u8);
        self.game.hero_mut().received_item = item;
        let (x, y) = if !AT_HERO.contains(&prize_index) {
            if self
                .game
                .quest()
                .prize_lands_mid_quadrant(self.game.room().dungeon.to_le_bytes()[0])
            {
                (
                    (self.game.hero().x / MIDDLE * MIDDLE) | MIDDLE,
                    (self.game.hero().y / MIDDLE * MIDDLE) | MIDDLE,
                )
            } else {
                (
                    X[prize].wrapping_add(self.game.camera().back_x),
                    Y[prize].wrapping_add(self.game.camera().back_y),
                )
            }
        } else {
            (
                self.game.hero().x,
                Y[prize].wrapping_add(self.game.camera().back_y),
            )
        };
        self.set_xy(k, x, y);
        Some(k)
    }

    pub(super) fn revival_fairy_dust(&mut self) {
        const WAITS: u8 = 32;
        const LAST: u8 = POWDER_PICTURES as u8 - 1;
        let k = POWDER;
        if self.step(FAIRY) == 0 || self.step(k) == 2 {
            return;
        }
        let timer = self.arr3(k).wrapping_sub(1);
        self.set_arr3(k, timer);
        if (timer as i8) >= 0 {
            return;
        }
        self.set_arr3(k, 0);
        self.runtime.allocate_cel_region(
            self.game,
            if self.game.drawing().sorts == 0 {
                b'A'
            } else {
                b'D'
            },
            QUARTERS as u8 * CEL,
        );
        let auxiliary = self.aux_timer(k).wrapping_sub(1);
        self.set_aux_timer(k, auxiliary);
        if (auxiliary as i8) < 0 {
            self.set_aux_timer(k, POWDER_TURNS);
            if self.item_to_link(k) == LAST {
                self.set_arr3(k, WAITS);
                self.set_step(k, self.step(k).wrapping_add(1));
                self.set_item_to_link(k, 2);
                return;
            }
            let frame = self.item_to_link(k).wrapping_add(1);
            self.set_item_to_link(k, frame);
            self.set_arr25(k, POWDER_FRAMES[POWDER_FIRST + usize::from(frame)]);
        }
        self.magic_powder_draw(k);
    }

    pub(super) fn revival_fairy_monitor_hp(&mut self) {
        /// The fairy does not give more hearts than this.
        const HEARTS: u8 = 7;
        /// The hero rises to this height, and then floats up and down.
        const RISES: u8 = 4;
        const HEIGHT: u8 = 16;
        const FLOATS: u8 = 2;
        const TURNS: u8 = 32;
        let health = self.game.amount(Amount::Health);
        if (health == self.game.amount(Amount::MaxHealth) || health == i64::from(HEARTS * HEART))
            && self.game.menu().heart_is_filling == 0
        {
            if self.game.hero().in_deep_water != 0 {
                self.game.hero_mut().carried_direction = way::DOWN;
                self.game.hero_mut().action = doing::SWIMS;
            } else if self.game.hero().is_bunny != 0 {
                self.game.hero_mut().action = doing::IS_BUNNY;
                self.game.hero_mut().looks_like_bunny = 1;
                let features = self.game.settings().features;
                if features & FEATURE_MISC_BUG_FIXES != 0 {
                    self.runtime.load_gear_palettes_bunny(self.game);
                }
            } else {
                self.game.hero_mut().action = doing::STANDS;
            }
            self.game.hero_mut().recoil = 0;
            self.game.hero_mut().travels_by_map = 0;
            self.game.hero_mut().item_step = 0;
            self.game.hero_mut().tool_step = 0;
            self.game.hero_mut().set_z_low(0);
            self.game.hero_mut().knocked_back_for = 0;
            for k in 0..effect::COUNT {
                self.clear(k);
            }
            return;
        }
        let k = HERO;
        if self.step(k) == 0 {
            let timer = self.arr3(k).wrapping_sub(1);
            self.set_arr3(k, timer);
            if timer == 0 {
                self.set_arr3(k, timer.wrapping_add(1));
                self.set_z_velocity(k, RISES);
                self.move_z(k);
                if self.height(k) >= HEIGHT {
                    self.set_step(k, self.step(k).wrapping_add(1));
                    self.set_z_velocity(k, FLOATS);
                }
            }
        } else {
            let timer = self.state_k(k).wrapping_sub(1);
            self.set_state_k(k, timer);
            if (timer as i8) < 0 {
                self.set_state_k(k, TURNS);
                self.set_z_velocity(k, self.z_velocity(k).wrapping_neg());
            }
            self.move_z(k);
        }
        let height = self.height(k);
        self.game.hero_mut().set_z_low(height);
    }

    pub fn revival_fairy_main(&mut self) {
        /// The steps of the fairy. The last is for one who is gone.
        const RISES: u8 = 0;
        const SPRINKLES: u8 = 1;
        const LEAVES: u8 = 2;
        const IS_GONE: u8 = 3;
        /// It waves its wand at these times.
        const WAVES_AT: [u8; 2] = [0x8f, 0x4f];
        const WAND_PICTURES: u8 = 3;
        /// It floats up and down at most this fast, and leaves no faster than this.
        const FLOATS: u8 = 8;
        const LEAVES_UP: u8 = 24;
        const LEAVES_ACROSS: u8 = 16;
        const WING_BEATS: u8 = 4;
        const BYTES: u8 = 3 * CEL;
        const FLAGS: u8 = shown::bits::MIRRORED | shown::bits::LAYER | shown::bits::colors(2);
        const DELAY: [u8; 2] = [0, 0x90];
        const CHAR: [u8; 5] = [0x4b, 0x4d, 0x49, 0x47, 0x49];
        let k = FAIRY;
        let mut draw = true;
        match self.step(k) {
            RISES => {
                let timer = self.arr3(k).wrapping_sub(1);
                self.set_arr3(k, timer);
                if timer == 0 {
                    let step = self.step(k).wrapping_add(1);
                    self.set_step(k, step);
                    self.set_arr3(k, DELAY[usize::from(step)]);
                    self.set_state_k(k, 0);
                    self.set_z_velocity(k, 0);
                } else {
                    self.move_z(k);
                }
            }
            SPRINKLES => {
                let timer = self.arr3(k).wrapping_sub(1);
                self.set_arr3(k, timer);
                if timer == 0 {
                    self.set_step(k, self.step(k).wrapping_add(1));
                    self.set_z_velocity(k, 0);
                    self.set_x_velocity(k, 0);
                } else {
                    if WAVES_AT.contains(&timer) {
                        self.set_state_l(k, self.state_l(k).wrapping_add(1));
                        self.sfx2_pan(k, act::WINGS);
                    }
                    if self.state_l(k) != 0 {
                        let animation = self.state_g(k).wrapping_sub(1);
                        self.set_state_g(k, animation);
                        if (animation as i8) < 0 {
                            self.set_state_g(k, WING_TURNS);
                            let frame = self.item_to_link(k).wrapping_add(1);
                            if frame == WAND_PICTURES {
                                self.set_item_to_link(k, 0);
                                self.set_state_l(k, 0);
                            } else {
                                self.set_item_to_link(k, frame);
                            }
                        }
                    }
                    self.set_z_velocity(
                        k,
                        if self.state_k(k) != 0 {
                            self.z_velocity(k).wrapping_add(1)
                        } else {
                            self.z_velocity(k).wrapping_sub(1)
                        },
                    );
                    if (self.z_velocity(k) as i8).unsigned_abs() == FLOATS {
                        self.set_state_k(k, self.state_k(k) ^ 1);
                    }
                    self.move_z(k);
                }
            }
            LEAVES => {
                if self.z_velocity(k) < LEAVES_UP {
                    self.set_z_velocity(k, self.z_velocity(k).wrapping_add(1));
                }
                if self.x_velocity(k) < LEAVES_ACROSS {
                    self.set_x_velocity(k, self.x_velocity(k).wrapping_add(1));
                }
                self.move_x(k);
                self.move_z(k);
            }
            IS_GONE => draw = false,
            _ => unreachable!(),
        }
        if draw {
            self.runtime.allocate_cel_region(self.game, b'C', BYTES);
            let (x, y) = self.prep_cel_coord(k);
            let mut frame = if self.step(k) == SPRINKLES && self.state_l(k) != 0 {
                self.item_to_link(k).wrapping_add(1)
            } else {
                0
            };
            if frame != 0 {
                frame = frame.wrapping_add(1);
            } else {
                frame = self.game.scene().frame / WING_BEATS % 2;
            }
            let index = self.current_cel_index();
            self.set_cel(
                index,
                x,
                y.wrapping_sub(i16::from(self.height(k) as i8) as u16),
                CHAR[usize::from(frame)],
                FLAGS,
                LARGE,
            );
            if cel::read(self.game, index).y == cel::GONE {
                self.set_step(k, IS_GONE);
                self.game.scene_mut().step = self.game.scene().step.wrapping_add(1);
                self.game.display_mut().visible_layers = self.game.returns().covered.visible_layers;
            }
        }
        self.revival_fairy_dust();
        self.revival_fairy_monitor_hp();
    }

    pub fn game_over_text_draw(&mut self) {
        /// Each letter is two tiles high.
        const TOP: u16 = 0x57;
        const LETTERS: usize = 8;
        const FLAGS: u8 = shown::bits::LAYER | shown::bits::colors(6);
        const CHAR: [u8; 2 * LETTERS] = [
            0x40, 0x50, 0x41, 0x51, 0x42, 0x52, 0x43, 0x53, 0x44, 0x54, 0x45, 0x55, 0x43, 0x53,
            0x46, 0x56,
        ];
        cel::CelPointers::for_cursor(cel::CelCursor::from_index(0)).publish_entry_first(self.game);
        let mut index = self.current_cel_index();
        let mut k = self.game.hero().boomerang_is_out as i8;
        loop {
            let slot = k as usize;
            self.set_cel(index, self.get_x(slot), TOP, CHAR[slot * 2], FLAGS, 0);
            self.set_cel(
                index + 1,
                self.get_x(slot),
                TOP + TILE,
                CHAR[slot * 2 + 1],
                FLAGS,
                0,
            );
            index += 2;
            k -= 1;
            if k < 0 {
                break;
            }
        }
    }

    pub fn configure_revival_ancillae(&mut self) {
        /// The fairy waits for this many turns, the hero and the powder for these.
        const FAIRY_WAITS: u8 = 64;
        const HERO_WAITS: u8 = 240;
        const POWDER_WAITS: u8 = 8;
        const RISES: u8 = 8;
        /// The powder is beside the hero, and begins in its third picture.
        const ACROSS: u16 = 20;
        const DOWN: u16 = 2;
        const FIRST: u8 = 2;
        self.game.drawing_mut().item_picture = POWDER_PICTURE;
        self.set_arr3(FAIRY, FAIRY_WAITS);
        self.set_step(FAIRY, 0);
        self.set_z_velocity(FAIRY, RISES);
        self.set_state_l(FAIRY, 0);
        self.set_state_g(FAIRY, WING_TURNS);
        self.set_item_to_link(FAIRY, 0);
        self.set_state_k(FAIRY, 0);
        self.set_xy(FAIRY, self.game.hero().x, self.game.hero().y);
        self.set_height(FAIRY, 0);

        self.set_height(HERO, 0);
        self.set_arr3(HERO, HERO_WAITS);
        self.set_step(HERO, 0);
        self.set_state_k(HERO, 0);

        self.set_item_to_link(POWDER, FIRST);
        self.set_aux_timer(POWDER, POWDER_TURNS);
        self.set_arr3(POWDER, POWDER_WAITS);
        self.set_step(POWDER, 0);
        self.set_direction(POWDER, towards::RIGHT);
        self.set_arr25(POWDER, POWDER_FRAMES[POWDER_FIRST + usize::from(FIRST)]);
        self.set_xy(
            POWDER,
            self.game.hero().x.wrapping_add(ACROSS),
            self.game.hero().y.wrapping_add(DOWN),
        );
    }

    pub fn add_rupees(&mut self, k: usize) -> bool {
        self.item_receipt_add_rupees(k)
    }

    pub fn receive_item_draw(&mut self, k: usize, x: u16, y: u16) -> usize {
        /// The picture of an item, and the lower half of a narrow one.
        const PICTURE: u8 = 0x24;
        const BELOW: u8 = 0x34;
        let item = self.item_to_link(k);
        let (mut flags, size) = match crate::hero::inventory_receipt::new_item(self.game, item) {
            Some(item) => (item.palette, if item.wide { LARGE } else { 0 }),
            None => (
                RECEIVE_ITEM_FLAGS[usize::from(item)],
                RECEIVE_ITEM_SIZE[usize::from(item)],
            ),
        };
        if (flags as i8) < 0 {
            flags = self.arr4(k);
        }
        let mut index = self.current_cel_index();
        self.set_cel(
            index,
            x,
            y,
            PICTURE,
            shown::bits::colors(flags) | shown::bits::LAYER,
            size,
        );
        index += 1;
        if size == 0 {
            self.set_cel(
                index,
                x,
                y.wrapping_add(TILE),
                BELOW,
                shown::bits::colors(flags) | shown::bits::LAYER,
                0,
            );
            index += 1;
        }
        index
    }

    pub(super) fn item_receipt_add_rupees(&mut self, k: usize) -> bool {
        let item = self.item_to_link(k);
        let Some((_, amount)) = gift::MONEY.into_iter().find(|&(kind, _)| kind == item) else {
            return false;
        };
        self.game.add_amount(Amount::Money, i64::from(amount));
        true
    }

    pub(super) fn item_receipt_finish(&mut self, k: usize, reset_player: bool) {
        /// How much magic is in a small jar.
        const SMALL_JAR: i64 = 16;
        /// It fell after a guard was beaten, as a step.
        const FELL: u8 = 3;
        let item = self.item_to_link(k);
        if reset_player {
            if self.step(k) == 0
                && let Some(after) = self.game.quest().after_receipt(item)
            {
                self.game.sounds_mut().ambient = after.ambience;
                self.game.sounds_mut().song = after.song;
            }
            self.game.hero_mut().action = if self.game.hero().in_deep_water != 0 {
                doing::SWIMS
            } else {
                doing::STANDS
            };
            self.game.hero_mut().received_item = 0;
            self.game.hero_mut().receive_pose = 0;
            self.game.hero_mut().untouchable = 0;
            self.item_receipt_add_rupees(k);
        }
        self.game.hero_mut().receipt_method = 0;
        if item == gift::HEART_PIECE && self.game.pack().heart_pieces == 0 {
            self.runtime.receive_item(self.game, gift::HEART_OF_PIECES);
            self.clear(k);
            self.game.cast_mut().are_paused = 0;
            return;
        }
        if matches!(item, gift::HEART_OF_PIECES | gift::HEART_OF_FRIEND) {
            if self.game.amount(Amount::MaxHealth) != self.game.health_limit() {
                self.game.add_amount(Amount::MaxHealth, HEART.into());
                let missing =
                    self.game.amount(Amount::MaxHealth) - self.game.amount(Amount::Health);
                self.game.add_amount(Amount::HealthRefill, missing);
                frame_support::ancilla_sfx3_near(self.game, noise::HEART_FILLS);
            }
        } else if item == gift::HEART_OF_GUARD {
            self.game.hero_mut().is_held = 0;
            if self.game.amount(Amount::MaxHealth) != self.game.health_limit() {
                self.game.add_amount(Amount::MaxHealth, HEART.into());
                self.game.add_amount(Amount::HealthRefill, HEART.into());
                frame_support::ancilla_sfx3_near(self.game, noise::HEART_FILLS);
            }
        } else if item == gift::SMALL_HEART {
            self.game.add_amount(Amount::HealthRefill, HEART.into());
        } else if item == gift::SMALL_MAGIC {
            self.game.add_amount(Amount::MagicRefill, SMALL_JAR);
        } else if matches!(item, gift::ARMOR | gift::BEST_ARMOR) {
            self.runtime.palette_load_link_armor_and_gloves(self.game);
        }
        self.clear(k);
        self.game.cast_mut().are_paused = 0;
        if self.step(k) == FELL && self.game.quest().prize_ends_dungeon(item) {
            self.runtime.prepare_dungeon_exit_from_boss_fight(self.game);
        }
        if self.step(k) != 2 {
            self.game.hero_mut().is_held = 0;
        }
    }

    pub(super) fn item_receipt_show_message(&mut self, k: usize) {
        let quest = self.game.quest();
        let Some(message) =
            quest.receipt_message(self.game.memory(), self.item_to_link(k), self.step(k))
        else {
            return;
        };
        self.game.dialogue_mut().number = message.text;
        if let Some(sound) = message.sound {
            self.game.sounds_mut().ambient = sound;
        }
        self.runtime.main_show_text_message(self.game);
    }

    pub fn item_receipt(&mut self, k: usize) {
        /// The screen may scroll or open a map, and it still goes on.
        const GOES_ON_DURING: [u8; 2] = [43, 9];
        /// It fell after a guard was beaten, as a step.
        const FELL: u8 = 3;
        const WAITS: u8 = 16;
        /// Turns before the end when it is heard and when someone speaks. It rises until the
        /// last of these.
        const HEARD_AT: u8 = 40;
        const SPEAKS_AT: u8 = 17;
        const RISES_UNTIL: u8 = 24;
        /// Turns before the voice speaks again.
        const SPEAKS_IN: u16 = 0xdf3;
        /// It rises at most this fast.
        const FASTEST: u8 = (-8_i8).cast_unsigned();
        enum Flow {
            Draw,
            Move,
            Message,
            Finish(bool),
        }
        let mut flow = Flow::Draw;
        if self.game.hero().is_held != 2 {
            let submodule = self.game.scene().step;
            if submodule != 0 && !GOES_ON_DURING.contains(&submodule) {
                if submodule == 2 {
                    self.set_timer(k, WAITS);
                }
            } else {
                self.game.cast_mut().are_paused = self.game.cast().are_paused.wrapping_add(1);
                if self.step(k) != 0 && self.step(k) != FELL {
                    let timer = self.aux_timer(k).wrapping_sub(1);
                    self.set_aux_timer(k, timer);
                    if (timer as i8) < 0 {
                        flow = Flow::Finish(false);
                    } else if timer == 0 {
                        flow = Flow::Message;
                    } else {
                        if timer == HEARD_AT
                            && self.step(k) != 2
                            && (self.item_receipt_add_rupees(k)
                                || self.item_to_link(k) != gift::HEART_PIECE)
                        {
                            frame_support::ancilla_sfx3_near(self.game, noise::GIFT);
                        }
                        flow = Flow::Move;
                    }
                } else if self.game.quest().receipt_is_scene(self.item_to_link(k))
                    && self.step(k) != 2
                {
                    let timer = self.timer(k);
                    if timer == 0 {
                        flow = Flow::Finish(true);
                    } else if timer == SPEAKS_AT
                        && let Some(voice) = self.game.quest().voice_after_sword()
                    {
                        self.game.companion_mut().speaks_in = SPEAKS_IN;
                        self.game.companion_mut().kind = voice;
                        flow = Flow::Message;
                    }
                } else {
                    let timer = self.aux_timer(k).wrapping_sub(1);
                    self.set_aux_timer(k, timer);
                    if timer == 0 {
                        flow = Flow::Finish(true);
                    } else if timer == 1 {
                        if self.game.quest().celebration(self.item_to_link(k)) == Celebration::Prize
                            && self.runtime.audio_port0() != 0
                        {
                            self.set_aux_timer(k, timer.wrapping_add(1));
                        } else {
                            flow = Flow::Message;
                        }
                    }
                }
            }
        }
        match flow {
            Flow::Finish(reset) => {
                self.item_receipt_finish(k, reset);
                return;
            }
            Flow::Message => self.item_receipt_show_message(k),
            Flow::Move => {
                if self.aux_timer(k) >= RISES_UNTIL {
                    let velocity = self.y_velocity(k).wrapping_sub(1);
                    if velocity >= FASTEST {
                        self.set_y_velocity(k, velocity);
                    }
                    self.move_y(k);
                }
            }
            Flow::Draw => {}
        }
        let item = self.item_to_link(k);
        if self.runtime.animate_receipt(self.game, k, item) {
            return;
        }
        let (x, y) = self.prep_adjusted_cel_coord(k);
        self.receive_item_draw(k, x, y);
    }

    pub fn milestone_item_receipt(&mut self, k: usize) {
        /// It was taken already, as a bit of the room's progress.
        const IS_TAKEN: u16 = 0x4000;
        /// The colours of a crystal: a set of characters, and where sets for indoors begin.
        const CRYSTAL_COLORS: u8 = 4;
        const INDOORS: u16 = 0x200;
        /// One can take it up to this height.
        const REACH: u8 = 24;
        /// It is below the ground from this height on, and then bounces.
        const BELOW: u8 = 0xf8;
        const BOUNCE: u8 = 0x18;
        /// Its shadow is small at first.
        const HIGH: u8 = 0x20;
        const DOWN: u16 = 12;
        let item = self.item_to_link(k);
        let is_grand = self.game.quest().celebration(item) == Celebration::GrandPrize;
        if !falls_from_sky(item) {
            let room_state = self.game.room().progress;
            if room_state & IS_TAKEN != 0 {
                self.clear(k);
                return;
            }
            if room_state & RULER_GONE == 0 {
                return;
            }
            let decode_timer = self.game.room().maiden_timer;
            if decode_timer != 0 {
                if decode_timer == 1 {
                    if is_grand {
                        self.game.sounds_mut().ambient = noise::GIFT;
                    }
                    let picture = self.game.quest().prize_picture(item);
                    self.runtime
                        .decode_animated_sprite_tile_variable(self.game, picture);
                }
                self.game.room_mut().maiden_timer = decode_timer - 1;
                return;
            }
            if self.arr3(k) == 0 && is_grand {
                self.set_arr3(k, 1);
                self.game.look_mut().character_colors_6_indoors = CRYSTAL_COLORS;
                self.game.look_mut().palette_target = INDOORS;
                self.runtime
                    .palette_load_sprite_environment_dungeon(self.game);
                self.game.display_mut().colors_changed =
                    self.game.display().colors_changed.wrapping_add(1);
            }
        } else if self.state_g(k) != 0 {
            self.set_state_g(k, self.state_g(k) - 1);
            return;
        }
        if is_grand {
            self.add_occasional_sparkle(k);
        }
        if self.game.scene().step == 0 {
            if self.height(k) < REACH
                && self.check_link_collision(k, 2).is_some()
                && self.game.hero().is_on_hookshot == 0
                && self.game.hero().recoil == 0
            {
                self.clear(k);
                if matches!(
                    self.game.hero().action,
                    doing::LEARNS_ETHER | doing::LEARNS_BOMBOS
                ) {
                    self.game.hero_mut().casts_spell = 0;
                    self.game.hero_mut().holds_sword_up = 0;
                    self.game.hero_mut().action = doing::STANDS;
                }
                self.game.hero_mut().receipt_method = receipt::AFTER_TEXT;
                self.runtime.receive_item(self.game, item);
                return;
            }
            if self.step(k) != 2 {
                if self.step(k) != 0 {
                    self.set_z_velocity(k, self.z_velocity(k).wrapping_sub(1));
                }
                self.move_z(k);
                if self.height(k) >= BELOW {
                    self.set_step(k, self.step(k).wrapping_add(1));
                    self.set_z_velocity(k, BOUNCE);
                    self.set_height(k, 0);
                }
            }
        }
        let (x, y) = self.prep_adjusted_cel_coord(k);
        let index = self.receive_item_draw(k, x, y.wrapping_sub(u16::from(self.height(k))));
        let timer = self.aux_timer(k).wrapping_sub(1);
        self.set_aux_timer(k, timer);
        if (timer as i8) < 0 {
            self.set_aux_timer(k, RING_TURNS);
            let frame = self.state_l(k).wrapping_add(1);
            self.set_state_l(k, if frame == RINGS { 0 } else { frame });
        }
        let shadow = if self.height(k) == 0 {
            if self.game.quest().prize_floats(self.game.room().number) {
                usize::from(self.state_l(k) + shadow::IN_WATER)
            } else {
                0
            }
        } else if self.height(k) < HIGH {
            1
        } else {
            2
        };
        self.draw_shadow(
            index,
            shadow,
            x,
            y.wrapping_add(DOWN),
            shown::bits::layer(2),
        );
    }
}
