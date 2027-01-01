//! Effects that are part of scripted scenes of the original adventure.

use crate::ancilla::*;
use crate::cel;
use crate::fields as at;
use crate::frame_support;
use crate::player::{Player, PlayerRuntime};
use crate::pond_scenes::PondScenes;
use crate::scene_data::{TowerSeal, Weathervane, WoodsFire};

pub trait AncillaScenes {
    fn weathervane_explosion(&mut self, k: usize);
    fn ganons_tower_cutscene(&mut self, k: usize);
    fn master_sword_receipt(&mut self, k: usize);
    fn dwarf_poof(&mut self, k: usize);
    fn rising_crystal(&mut self, k: usize);
    fn transmute_to_rising_crystal(&mut self, k: usize);
    fn add_ganons_tower_cutscene(&mut self) -> Option<usize>;
    fn add_master_sword_cutscene(&mut self, kind: u8, limit: u8) -> Option<usize>;
    fn add_exploding_weathervane(&mut self, kind: u8, limit: u8) -> Option<usize>;
    fn add_dwarf_poof(&mut self, kind: u8, limit: u8) -> Option<usize>;
    fn cutscene_duck(&mut self, k: usize);
    fn skull_woods_fire(&mut self, k: usize);
    fn draw_weathervane_debris(&mut self, k: usize);
    fn gt_cutscene_draw_crystal(&mut self, index: usize, x: u16, y: u16);
    fn gt_cutscene_activate_sparkle(&mut self);
    fn gt_cutscene_sparkle_a_lot(&mut self, index: usize) -> usize;
    fn gt_cutscene_advance_radius(&mut self, k: usize, velocity: u8) -> u8;
    fn animate_story_receipt(&mut self, k: usize, item: u8) -> bool;
    fn add_gravestone(&mut self, kind: u8, limit: u8) -> Option<usize>;
    fn gravestone(&mut self, k: usize);
    fn flute(&mut self, k: usize);
    fn fire_rod_shot_become_skull_woods_fire(&mut self);
    fn waterfall_splash(&mut self, k: usize);
    fn stands_in_waterfall(&self, indoors: bool) -> bool;
}

impl<R: AncillaRuntime> AncillaScenes for Ancilla<'_, '_, R> {
    fn waterfall_splash(&mut self, k: usize) {
        const X: [i8; 8] = [0, 0, -4, 4, -7, 7, -9, 17];
        const Y: [i8; 8] = [-4, 0, -5, -5, -3, -3, 12, 12];
        const CHAR: [u8; 8] = [0xc0, 0xff, 0xac, 0xac, 0xae, 0xae, 0xbf, 0xbf];
        const FLAGS: [u8; 8] = [0x84, 0xff, 0x84, 0xc4, 0x84, 0xc4, 0x84, 0xc4];
        const EXT: [u8; 8] = [2, 0xff, 2, 2, 2, 2, 0, 0];
        let indoors = self.game.scene().indoors != 0;
        if !self.stands_in_waterfall(indoors) {
            self.clear(k);
            return;
        }
        if self.game.scene().step == 0 && self.game.scene().frame & 7 == 0 {
            frame_support::ancilla_sfx2_near(self.game, 0x1c);
        }
        self.game.hero_mut().wades_in = 1;
        let animation = self.game.hero().pose_step;
        if (animation.wrapping_sub(6) as i8) >= 0 {
            self.game.hero_mut().pose_step = animation - 6;
        }
        if self.timer(k) == 0 {
            self.set_timer(k, 2);
            self.set_item_to_link(k, self.item_to_link(k).wrapping_add(1) & 3);
        }
        let link_y = self.game.hero().y;
        self.set_y(
            k,
            if indoors && (link_y as u8) < 0x38 {
                0xd38
            } else {
                link_y
            },
        );
        self.set_x(k, self.game.hero().x);
        let (x, mut y) = self.prep_adjusted_cel_coord(k);
        let link_z = self.game.hero().z_low();
        if (link_z as i8) >= 0 {
            y = y.wrapping_sub(u16::from(link_z));
        }
        let mut j = usize::from(self.item_to_link(k)) * 2;
        let mut index = self.current_cel_index();
        for _ in 0..2 {
            if CHAR[j] != 0xff {
                self.set_cel(
                    index,
                    x.wrapping_add(i16::from(X[j]) as u16),
                    y.wrapping_add(i16::from(Y[j]) as u16),
                    CHAR[j],
                    FLAGS[j] | 0x30,
                    EXT[j],
                );
            }
            index += 1;
            j += 1;
        }
    }

    fn stands_in_waterfall(&self, indoors: bool) -> bool {
        let (left, top, reach) = if indoors {
            (0xd80_u16, 0xd40_u16, 11)
        } else {
            (0xe68, 0x210, 32)
        };
        let distance = |from: u16, to: u16| from.wrapping_sub(to).cast_signed().unsigned_abs();
        distance(self.game.hero().y.wrapping_add(12), top) < reach
            && distance(self.game.hero().x.wrapping_add(8), left) < 16
    }

    fn weathervane_explosion(&mut self, k: usize) {
        let master_timer = self.game.shared::<Weathervane>().time.wrapping_sub(1);
        self.game.put(
            |weathervane: &mut Weathervane| &mut weathervane.time,
            master_timer,
        );
        if master_timer != 0 {
            return;
        }
        self.game
            .put(|weathervane: &mut Weathervane| &mut weathervane.time, 1);
        if self.game.shared::<Weathervane>().has_burst == 0 {
            self.game.put(
                |weathervane: &mut Weathervane| &mut weathervane.has_burst,
                1,
            );
            self.game.sounds_mut().song = 0xf3;
        }
        let cycle = self.state_g(k).wrapping_sub(1);
        self.set_state_g(k, cycle);
        if cycle != 0 {
            return;
        }
        self.set_state_g(k, 1);
        if self.arr3(k) == 0 {
            self.set_arr3(k, 1);
            frame_support::ancilla_sfx2_near(self.game, 0x0c);
        }
        if self.step(k) == 0 {
            let timer = self.aux_timer(k).wrapping_sub(1);
            self.set_aux_timer(k, timer);
            if (timer as i8) < 0 {
                self.set_step(k, 1);
                self.runtime.overworld_change_landmark(self.game);
                self.add_cutscene_duck(0x38, 0);
            }
        }
        self.game.put(
            |weathervane: &mut Weathervane| &mut weathervane.slot,
            k as u8,
        );
        self.game.put(
            |weathervane: &mut Weathervane| &mut weathervane.next_picture,
            0,
        );
        for i in (0..12).rev() {
            let state = self.game.shared::<Weathervane>().frames[i];
            if state == 0xff {
                continue;
            }
            let timer = self.game.shared::<Weathervane>().delays[i].wrapping_sub(1);
            self.game.put(
                |weathervane: &mut Weathervane| &mut weathervane.delays[i],
                timer,
            );
            if (timer as i8) < 0 {
                self.game.put(
                    |weathervane: &mut Weathervane| &mut weathervane.delays[i],
                    1,
                );
                self.game.put(
                    |weathervane: &mut Weathervane| &mut weathervane.frames[i],
                    state ^ 1,
                );
            }
            self.set_item_to_link(k, self.game.shared::<Weathervane>().frames[i]);
            self.set_y_low(k, self.game.shared::<Weathervane>().y_low[i]);
            self.set_y_high(k, self.game.shared::<Weathervane>().y_high[i]);
            self.set_x_low(k, self.game.shared::<Weathervane>().x_low[i]);
            self.set_x_high(k, self.game.shared::<Weathervane>().x_high[i]);
            self.set_height(k, self.game.shared::<Weathervane>().heights[i]);
            self.set_y_velocity(k, self.game.shared::<Weathervane>().y_velocities[i]);
            self.set_x_velocity(k, self.game.shared::<Weathervane>().x_velocities[i]);
            let z_velocity = self.game.shared::<Weathervane>().z_velocities[i].wrapping_sub(1);
            self.game.put(
                |weathervane: &mut Weathervane| &mut weathervane.z_velocities[i],
                z_velocity,
            );
            self.set_z_velocity(k, z_velocity);
            self.move_y(k);
            self.move_x(k);
            self.move_z(k);
            let dead = self.height(k) >= 0xf0;
            self.draw_weathervane_debris(k);
            if dead {
                self.game.put(
                    |weathervane: &mut Weathervane| &mut weathervane.frames[i],
                    0xff,
                );
            }
            self.game.put(
                |weathervane: &mut Weathervane| &mut weathervane.y_low[i],
                self.y_low(k),
            );
            self.game.put(
                |weathervane: &mut Weathervane| &mut weathervane.y_high[i],
                self.y_high(k),
            );
            self.game.put(
                |weathervane: &mut Weathervane| &mut weathervane.x_low[i],
                self.x_low(k),
            );
            self.game.put(
                |weathervane: &mut Weathervane| &mut weathervane.x_high[i],
                self.x_high(k),
            );
            self.game.put(
                |weathervane: &mut Weathervane| &mut weathervane.heights[i],
                self.height(k),
            );
        }
        if (0..12).all(|i| self.game.shared::<Weathervane>().frames[i] == 0xff) {
            self.clear(k);
        }
    }

    fn ganons_tower_cutscene(&mut self, k: usize) {
        let mut index = self.current_cel_index();
        let mut central_only = false;
        if self.step(k) == 0 {
            let velocity = self.y_velocity(k).wrapping_sub(1);
            self.set_y_velocity(k, if velocity < 0xf0 { 0xf0 } else { velocity });
            self.move_y(k);
            let x = self.get_x(k);
            let y = self.get_y(k);
            if y.wrapping_sub(self.game.camera().back_y) < 0x38 {
                self.game.put(
                    |seal: &mut TowerSeal| &mut seal.y,
                    self.game.camera().back_y.wrapping_add(0x40),
                );
                self.game
                    .put(|seal: &mut TowerSeal| &mut seal.x, x.wrapping_add(8));
                self.set_y(k, self.game.camera().back_y.wrapping_add(0x38));
                self.set_step(k, self.step(k).wrapping_add(1));
                self.game.sounds_mut().ambient = 5;
                self.game.sounds_mut().song = 0xf1;
                self.game.dialogue_mut().number = 0x13b;
                self.runtime.main_show_text_message(self.game);
                central_only = true;
            }
        }
        if !central_only {
            if self.step(k) == 1 && self.game.scene().step == 0 {
                let radius = self.gt_cutscene_advance_radius(k, 16);
                if radius >= 48 {
                    self.game.put(|seal: &mut TowerSeal| &mut seal.radius, 48);
                    self.set_step(k, self.step(k).wrapping_add(1));
                }
            }
            if self.game.scene().step == 0 {
                match self.step(k) {
                    0 => central_only = true,
                    1 => {}
                    2 => {
                        let timer = self.game.shared::<TowerSeal>().time.wrapping_sub(1);
                        self.game.put(|seal: &mut TowerSeal| &mut seal.time, timer);
                        if timer == 0 {
                            self.game.area_mut().special_entrance = 5;
                            self.game.scene_mut().substep = 0;
                            at::put_low(0, &mut self.game.sequence_mut().counter);
                            self.set_step(k, self.step(k).wrapping_add(1));
                        }
                    }
                    _ => {
                        let radius = self.gt_cutscene_advance_radius(k, 48);
                        if radius >= 240 {
                            self.game.look_mut().character_colors_6_indoors = 0;
                            self.game.look_mut().palette_target = 0x200;
                            self.runtime
                                .palette_load_sprite_environment_dungeon(self.game);
                            self.game.display_mut().colors_changed =
                                self.game.display().colors_changed.wrapping_add(1);
                            self.clear(k);
                            return;
                        }
                    }
                }
            }
            if !central_only {
                let step = self.step(k);
                if step != 0 {
                    index = self.gt_cutscene_sparkle_a_lot(index);
                }
                for slot in (0..7).rev() {
                    if self.game.scene().step == 0 && step != 1 && self.game.scene().frame & 1 == 0
                    {
                        self.game.put(
                            |seal: &mut TowerSeal| &mut seal.angles[slot],
                            self.game.shared::<TowerSeal>().angles[slot].wrapping_add(1) & 0x3f,
                        );
                    }
                    let radial = Self::radial_projection(
                        self.game.shared::<TowerSeal>().angles[slot],
                        self.game.shared::<TowerSeal>().radius,
                    );
                    let x_offset = if radial.r6 != 0 {
                        -i16::from(radial.r4)
                    } else {
                        i16::from(radial.r4)
                    };
                    let y_offset = if radial.r2 != 0 {
                        -i16::from(radial.r0)
                    } else {
                        i16::from(radial.r0)
                    };
                    let x = self
                        .game
                        .shared::<TowerSeal>()
                        .x
                        .wrapping_add(x_offset as u16)
                        .wrapping_sub(8)
                        .wrapping_sub(self.game.camera().back_x);
                    let y = self
                        .game
                        .shared::<TowerSeal>()
                        .y
                        .wrapping_add(y_offset as u16)
                        .wrapping_sub(8)
                        .wrapping_sub(self.game.camera().back_y);
                    let [x_lo, x_hi] = x.to_le_bytes();
                    let [y_lo, y_hi] = y.to_le_bytes();
                    self.game
                        .put(|seal: &mut TowerSeal| &mut seal.x_low[slot], x_lo);
                    self.game
                        .put(|seal: &mut TowerSeal| &mut seal.x_high[slot], x_hi);
                    self.game
                        .put(|seal: &mut TowerSeal| &mut seal.y_low[slot], y_lo);
                    self.game
                        .put(|seal: &mut TowerSeal| &mut seal.y_high[slot], y_hi);
                    self.gt_cutscene_draw_crystal(index, x, y);
                    index += 1;
                }
            }
        }
        let (x, y) = self.prep_adjusted_cel_coord(k);
        let [x_lo, x_hi] = x.to_le_bytes();
        let [y_lo, y_hi] = y.to_le_bytes();
        self.game
            .put(|seal: &mut TowerSeal| &mut seal.x_low[7], x_lo);
        self.game
            .put(|seal: &mut TowerSeal| &mut seal.x_high[7], x_hi);
        self.game
            .put(|seal: &mut TowerSeal| &mut seal.y_low[7], y_lo);
        self.game
            .put(|seal: &mut TowerSeal| &mut seal.y_high[7], y_hi);
        self.gt_cutscene_draw_crystal(index, x, y);
        if self.step(k) == 0 {
            self.add_occasional_sparkle(k);
        } else if self.game.scene().step == 0 {
            self.gt_cutscene_activate_sparkle();
        }
    }

    fn master_sword_receipt(&mut self, k: usize) {
        const X: [i8; 8] = [-1, 8, -1, 8, 0, 7, 0, 7];
        const Y: [i8; 8] = [1, 1, 9, 9, 1, 1, 9, 9];
        const CHAR: [u8; 8] = [0x86, 0x86, 0x96, 0x96, 0x87, 0x87, 0x97, 0x97];
        const FLAGS: [u8; 8] = [1, 0x41, 1, 0x41, 1, 0x41, 1, 0x41];
        if self.timer(k) == 0 {
            self.clear(k);
            return;
        }
        let delay = self.aux_timer(k).wrapping_sub(1);
        self.set_aux_timer(k, delay);
        if (delay as i8) < 0 {
            self.set_item_to_link(
                k,
                if self.item_to_link(k) == 2 {
                    0
                } else {
                    self.item_to_link(k).wrapping_add(1)
                },
            );
        }
        let (x, y) = self.prep_cel_coord(k);
        let frame = i16::from(self.item_to_link(k)) - 1;
        if frame < 0 {
            return;
        }
        let mut frame = frame as usize * 4;
        let index = self.current_cel_index();
        for i in 0..4 {
            self.set_cel(
                index + i,
                x.wrapping_add(i16::from(X[frame]) as u16),
                y.wrapping_add(i16::from(Y[frame]) as u16),
                CHAR[frame],
                (FLAGS[frame] & !0x30) | 4 | (self.game.drawing().priority >> 8) as u8,
                0,
            );
            frame += 1;
        }
    }

    fn dwarf_poof(&mut self, k: usize) {
        let timer = self.aux_timer(k).wrapping_sub(1);
        self.set_aux_timer(k, timer);
        if (timer as i8) < 0 {
            self.set_aux_timer(k, 7);
            let frame = self.item_to_link(k).wrapping_add(1);
            self.set_item_to_link(k, frame);
            if frame == 3 {
                self.clear(k);
                self.game.companion_mut().waits = 0;
                return;
            }
        }
        self.morph_poof_draw(k);
    }

    fn rising_crystal(&mut self, k: usize) {
        const CRYSTAL_BITS: [u8; 13] = [0, 0, 4, 2, 0, 16, 2, 1, 64, 4, 1, 32, 8];
        self.set_height(k, 0);
        self.add_occasional_sparkle(k);
        let mut velocity = self.y_velocity(k).wrapping_sub(1);
        if velocity < 0xf0 {
            velocity = 0xf0;
        }
        self.set_y_velocity(k, velocity);
        self.move_y(k);
        let scroll = self.game.camera().back_y;
        if self.get_y(k).wrapping_sub(scroll) < 0x49 {
            self.set_y(k, scroll.wrapping_add(0x49));
            if self.game.scene().step == 0 {
                let palace = usize::from(self.game.room().dungeon.to_le_bytes()[0] >> 1);
                self.game.pack_mut().crystals |= CRYSTAL_BITS[palace];
                self.game.scene_mut().step = 0x18;
                self.game.scene_mut().substep = 0;
                self.game.colors_mut().goal[0x20..0x80].fill(0);
                self.game.look_mut().countdown = 0;
                self.game.look_mut().direction = 0;
            }
        }
        let (x, y) = self.prep_adjusted_cel_coord(k);
        self.receive_item_draw(k, x, y);
    }

    fn transmute_to_rising_crystal(&mut self, k: usize) {
        self.set_kind(k, 0x3e);
        self.set_y_velocity(k, 0);
        self.set_x_velocity(k, 0);
        self.set_y_fraction(k, 0);
        self.rising_crystal(k);
    }

    /// Exact port of `AncillaAdd_GTCutscene`.
    fn add_ganons_tower_cutscene(&mut self) -> Option<usize> {
        if ((self.game.hero().carries & 0x80) | self.game.hero().recoil) != 0
            || self.game.pack().crystals & 0x7f != 0x7f
            || self.game.history().has_changed(0x43)
        {
            return None;
        }

        self.runtime.terminate_sparkle_objects(self.game);
        if (0..=5).any(|slot| self.kind(slot) == 0x43) {
            return None;
        }
        let k = self.add_ancilla(0x43, 4)?;

        for i in (0..16).rev() {
            if self.game.sprite(i).kind() == 0x37 {
                self.game.set_sprite_state(i, 0);
            }
        }
        for i in (0..=0x17).rev() {
            self.game
                .put(|seal: &mut TowerSeal| &mut seal.sparkle_frames[i], 0xff);
        }
        self.runtime.decode_animated_sprite_tile(self.game, 0x28);
        self.game.look_mut().character_colors_6_indoors = 4;
        self.game.look_mut().palette_target = 0x200;
        self.runtime
            .palette_load_sprite_environment_dungeon(self.game);
        self.game.display_mut().colors_changed = self.game.display().colors_changed.wrapping_add(1);
        self.game.hero_mut().is_held = 1;
        self.set_y_fraction(k, 0);
        self.set_x_fraction(k, 0);
        self.set_step(k, 0);
        self.game.put(|seal: &mut TowerSeal| &mut seal.time, 240);
        self.game.put(|seal: &mut TowerSeal| &mut seal.radius, 0);
        for (i, angle) in [0, 10, 22, 32, 42, 54].into_iter().enumerate() {
            self.game
                .put(|seal: &mut TowerSeal| &mut seal.angles[i], angle);
        }
        self.set_xy(k, self.game.hero().x, self.game.hero().y.wrapping_sub(16));
        Some(k)
    }

    fn add_master_sword_cutscene(&mut self, kind: u8, limit: u8) -> Option<usize> {
        let k = self.add_ancilla(kind, limit)?;
        self.set_item_to_link(k, 0);
        self.set_aux_timer(k, 2);
        self.set_timer(k, 64);
        self.set_xy(
            k,
            self.game.hero().x.wrapping_add(8),
            self.game.hero().y.wrapping_sub(8),
        );
        Some(k)
    }

    /// Exact port of `AncillaAdd_ExplodingWeatherVane`.
    fn add_exploding_weathervane(&mut self, kind: u8, limit: u8) -> Option<usize> {
        const ARR4: [i8; 12] = [8, 10, 9, 4, 11, 12, -10, -8, 4, -6, -10, -4];
        const ARR5: [u8; 12] = [20, 22, 20, 20, 22, 20, 20, 22, 20, 22, 20, 20];
        const ARR6: [u8; 12] = [
            0xb0, 0xa3, 0xa0, 0xa2, 0xa0, 0xa8, 0xa0, 0xa0, 0xa8, 0xa1, 0xb0, 0xa0,
        ];
        const ARR8: [u8; 12] = [0, 2, 4, 6, 3, 8, 14, 8, 12, 7, 10, 8];
        const ARR10: [u8; 12] = [48, 18, 32, 20, 22, 24, 32, 20, 24, 22, 20, 32];

        let k = self.add_ancilla(kind, limit)?;
        self.set_aux_timer(k, 10);
        self.set_state_g(k, 128);
        self.set_step(k, 0);
        self.set_arr3(k, 0);
        self.game.sounds_mut().effect_a = 0;
        self.game.sounds_mut().song = 0xf2;
        self.game.sounds_mut().ambient = 0x17;
        self.game.put(
            |weathervane: &mut Weathervane| &mut weathervane.has_burst,
            0,
        );
        self.game
            .put(|weathervane: &mut Weathervane| &mut weathervane.time, 0x280);
        for i in (0..12).rev() {
            self.game.put(
                |weathervane: &mut Weathervane| &mut weathervane.y_velocities[i],
                0,
            );
            self.game.put(
                |weathervane: &mut Weathervane| &mut weathervane.x_velocities[i],
                ARR4[i] as u8,
            );
            self.game.put(
                |weathervane: &mut Weathervane| &mut weathervane.z_velocities[i],
                ARR5[i],
            );
            self.game.put(
                |weathervane: &mut Weathervane| &mut weathervane.y_low[i],
                ARR6[i],
            );
            self.game.put(
                |weathervane: &mut Weathervane| &mut weathervane.y_high[i],
                7,
            );
            self.game.put(
                |weathervane: &mut Weathervane| &mut weathervane.x_low[i],
                ARR8[i],
            );
            self.game.put(
                |weathervane: &mut Weathervane| &mut weathervane.x_high[i],
                2,
            );
            self.game.put(
                |weathervane: &mut Weathervane| &mut weathervane.heights[i],
                ARR10[i],
            );
            self.game.put(
                |weathervane: &mut Weathervane| &mut weathervane.delays[i],
                1,
            );
            self.game.put(
                |weathervane: &mut Weathervane| &mut weathervane.frames[i],
                (i & 1) as u8,
            );
        }
        Some(k)
    }

    fn add_dwarf_poof(&mut self, kind: u8, limit: u8) -> Option<usize> {
        let k = self.add_ancilla(kind, limit)?;
        self.game.sounds_mut().effect_a =
            frame_support::calculate_sfx_pan(self.game, self.game.hero().x)
                | if self.game.companion().kind == 8 {
                    0x14
                } else {
                    0x15
                };
        self.set_item_to_link(k, 0);
        self.set_step(k, 0);
        self.set_aux_timer(k, 7);
        self.game.companion_mut().waits = 1;
        let history = usize::from(self.game.companion().step);
        let (x, y) = self.game.trail_place(history);
        self.set_xy(k, x, y.wrapping_add(4));
        Some(k)
    }

    fn cutscene_duck(&mut self, k: usize) {
        const DIRECTION_FLAGS: [u8; 2] = [0x40, 0];
        const LIMIT: [u8; 2] = [28, 60];
        const TRANSFER: [u8; 4] = [0, 0x20, 0x40, 0xe0];
        if self.game.scene().frame & 31 == 0 {
            self.sfx3_pan(k, 0x1e);
        }
        let animation_timer = self.arr3(k).wrapping_sub(1);
        self.set_arr3(k, animation_timer);
        if (animation_timer as i8) < 0 {
            self.set_arr3(k, 3);
            self.set_state_k(k, self.state_k(k) ^ 1);
        }
        let timer = self.aux_timer(k).wrapping_sub(1);
        self.set_aux_timer(k, timer);
        if timer == 0 {
            self.set_aux_timer(k, 1);
            if self.state_l(k) == 0 {
                let phase = self.item_to_link(k).wrapping_sub(1);
                self.set_item_to_link(k, phase);
                if (phase as i8) >= 0 {
                    let velocity = if self.step(k) != 0 {
                        self.z_velocity(k).wrapping_add(1)
                    } else {
                        self.z_velocity(k).wrapping_sub(1)
                    };
                    self.set_z_velocity(k, velocity);
                    if (velocity as i8).unsigned_abs() >= 12 {
                        self.set_step(k, self.step(k) ^ 1);
                    }
                } else {
                    self.set_item_to_link(k, 0);
                    self.set_step(k, 0);
                    self.set_x_velocity(k, LIMIT[0]);
                    self.set_z_velocity(k, (-16_i8) as u8);
                    self.set_state_l(k, 1);
                    self.set_step(k, 3);
                }
            }
            if self.state_l(k) != 0 {
                let x_velocity = if self.step(k) & 1 == 0 {
                    self.x_velocity(k).wrapping_add(1)
                } else {
                    self.x_velocity(k).wrapping_sub(1)
                };
                self.set_x_velocity(k, x_velocity);
                let abs_x = (x_velocity as i8).unsigned_abs();
                if abs_x == 0 {
                    let phase = self.state_l(k).wrapping_add(1);
                    self.set_state_l(k, phase);
                    if phase == 7 {
                        self.set_state_s(k, 1);
                    }
                }
                let speed_index = usize::from(self.state_s(k));
                if abs_x >= LIMIT[speed_index] {
                    self.set_step(k, self.step(k) ^ 3);
                }
                self.set_direction(k, if (x_velocity as i8) < 0 { 2 } else { 3 });
                let vertical = LIMIT[speed_index].wrapping_sub(abs_x) >> 1;
                self.set_z_velocity(
                    k,
                    if self.step(k) & 2 != 0 {
                        vertical.wrapping_neg()
                    } else {
                        vertical
                    },
                );
            }
        }
        self.move_x(k);
        self.move_z(k);
        at::put_low(
            TRANSFER[usize::from(self.state_k(k)) + 1],
            &mut self.game.motion_mut().bird_picture,
        );
        let (x, y) = self.prep_cel_coord(k);
        let index = self.current_cel_index();
        self.set_cel(
            index,
            x,
            y.wrapping_add(i16::from(self.height(k) as i8) as u16),
            0x0e,
            0x22 | 0x30 | DIRECTION_FLAGS[usize::from(self.direction(k) & 1)],
            2,
        );
        self.draw_shadow(index + 1, 1, x, y.wrapping_add(48), 0x30);
        if (x as i16) >= 0 && x >= 248 {
            self.clear(k);
            self.game.scene_mut().step = 0;
            self.game.pack_mut().flute = 3;
        }
    }

    fn skull_woods_fire(&mut self, k: usize) {
        const PAN: [u8; 8] = [0x80, 0x80, 0x80, 0, 0, 0x40, 0x40, 0x40];
        const Y: [i8; 4] = [0, 0, 0, -3];
        const CHAR: [u8; 4] = [0x8e, 0xa0, 0xa2, 0xa4];
        const EXT: [u8; 4] = [2, 2, 2, 0];
        const OVERLAY_X: [i8; 24] = [
            -13, -21, -10, -1, -1, -1, -16, -27, -4, -16, -6, -25, -16, -27, -4, -16, -6, -25, -13,
            -5, -27, -11, -22, -3,
        ];
        const OVERLAY_Y: [i8; 24] = [
            -31, -24, -22, -1, -1, -1, -37, -32, -32, -23, -16, -14, -37, -32, -32, -23, -16, -14,
            -35, -29, -28, -20, -13, -11,
        ];
        const OVERLAY_CHAR: [u8; 24] = [
            0x86, 0x86, 0x86, 0xff, 0xff, 0xff, 0x86, 0x86, 0x86, 0x86, 0x86, 0x86, 0x8a, 0x8a,
            0x8a, 0x8a, 0x8a, 0x8a, 0x9b, 0x9b, 0x9b, 0x9b, 0x9b, 0x9b,
        ];
        const OVERLAY_FLAGS: [u8; 24] = [
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x80, 0x40, 0x40, 0x80, 0x40, 0,
        ];
        const OVERLAY_EXT: [u8; 24] = [
            2, 2, 2, 2, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 0, 0, 0, 0, 0, 0,
        ];
        if self.game.shared::<WoodsFire>().reached_end != 0 && self.item_to_link(k) != 4 {
            let timer = self.aux_timer(k).wrapping_sub(1);
            self.set_aux_timer(k, timer);
            if (timer as i8) < 0 {
                self.set_aux_timer(k, 5);
                self.set_item_to_link(k, self.item_to_link(k).wrapping_add(1));
            }
        }
        let mut index = self.current_cel_index();
        for slot in (0..4).rev() {
            let timer = self.game.shared::<WoodsFire>().delays[slot].wrapping_sub(1);
            self.game
                .put(|fire: &mut WoodsFire| &mut fire.delays[slot], timer);
            if (timer as i8) < 0 {
                self.game
                    .put(|fire: &mut WoodsFire| &mut fire.delays[slot], 5);
                let mut frame = self.game.shared::<WoodsFire>().frames[slot];
                if frame != 128 {
                    frame = frame.wrapping_add(1);
                    self.game
                        .put(|fire: &mut WoodsFire| &mut fire.frames[slot], frame);
                    if frame == 0 || frame == 4 {
                        if frame == 4 {
                            self.game
                                .put(|fire: &mut WoodsFire| &mut fire.frames[slot], 0);
                        }
                        let y = self.game.shared::<WoodsFire>().y.wrapping_sub(8);
                        self.game.put(|fire: &mut WoodsFire| &mut fire.y, y);
                        if y < 200 && self.game.shared::<WoodsFire>().reached_end != 1 {
                            self.game
                                .put(|fire: &mut WoodsFire| &mut fire.reached_end, 1);
                            let pan = usize::from(
                                0x98_u8.wrapping_sub(self.game.camera().back_x.to_le_bytes()[0])
                                    >> 5,
                            );
                            self.game.sounds_mut().effect_a = PAN[pan] | 0x0c;
                        }
                        if y < 168 {
                            self.game
                                .put(|fire: &mut WoodsFire| &mut fire.frames[slot], 128);
                        }
                        let x = self.game.shared::<WoodsFire>().x;
                        self.game
                            .put(|fire: &mut WoodsFire| &mut fire.flames_x[slot], x);
                        self.game
                            .put(|fire: &mut WoodsFire| &mut fire.flames_y[slot], y);
                        if self.game.sounds().effect_a == 0 {
                            let pan =
                                usize::from(x.wrapping_sub(self.game.camera().back_x) as u8 >> 5);
                            self.game.sounds_mut().effect_a = PAN[pan] | 0x2a;
                        }
                    }
                }
            }
            let frame = self.game.shared::<WoodsFire>().frames[slot];
            if (frame as i8) >= 0 {
                let frame = usize::from(frame);
                let x = self.game.shared::<WoodsFire>().flames_x[slot]
                    .wrapping_sub(self.game.camera().back_x);
                let y = self.game.shared::<WoodsFire>().flames_y[slot]
                    .wrapping_sub(self.game.camera().back_y)
                    .wrapping_add(i16::from(Y[frame]) as u16);
                self.set_cel(index, x, y, CHAR[frame], 0x32, EXT[frame]);
                index += 1;
                if EXT[frame] != 2 {
                    self.set_cel(
                        index,
                        x.wrapping_add(8),
                        y,
                        CHAR[frame] + 1,
                        0x32,
                        EXT[frame],
                    );
                    index += 1;
                }
            }
        }
        if (0..4).all(|slot| (self.game.shared::<WoodsFire>().frames[slot] as i8) < 0) {
            self.clear(k);
            return;
        }
        if self.game.shared::<WoodsFire>().reached_end == 0 || self.item_to_link(k) == 4 {
            return;
        }
        let mut table = usize::from(self.item_to_link(k)) * 6;
        for _ in 0..6 {
            if OVERLAY_CHAR[table] != 0xff {
                self.set_cel(
                    index,
                    168_u16
                        .wrapping_sub(self.game.camera().back_x)
                        .wrapping_add(i16::from(OVERLAY_X[table]) as u16),
                    200_u16
                        .wrapping_sub(self.game.camera().back_y)
                        .wrapping_add(i16::from(OVERLAY_Y[table]) as u16),
                    OVERLAY_CHAR[table],
                    OVERLAY_FLAGS[table] | 0x32,
                    OVERLAY_EXT[table],
                );
                index += 1;
            }
            table += 1;
        }
    }

    fn draw_weathervane_debris(&mut self, k: usize) {
        const CHAR: [u8; 2] = [0x4e, 0x4f];
        let (x, y) = self.prep_cel_coord(k);
        let y = y.wrapping_sub(i16::from(self.height(k) as i8) as u16);
        let frame = self.item_to_link(k);
        if (frame as i8) < 0 {
            return;
        }
        self.set_cel(
            self.current_cel_index()
                + usize::from(self.game.shared::<Weathervane>().next_picture >> 2),
            x,
            y,
            CHAR[usize::from(frame)],
            0x3c,
            0,
        );
        self.game.put(
            |weathervane: &mut Weathervane| &mut weathervane.next_picture,
            self.game
                .shared::<Weathervane>()
                .next_picture
                .wrapping_add(4),
        );
    }

    fn gt_cutscene_draw_crystal(&mut self, index: usize, x: u16, y: u16) {
        self.set_cel_safe(index, x, y, 0x24, 0x3c, 2);
    }

    fn gt_cutscene_activate_sparkle(&mut self) {
        for slot in (0..24).rev() {
            if self.game.shared::<TowerSeal>().sparkle_frames[slot] == 0xff {
                self.game
                    .put(|seal: &mut TowerSeal| &mut seal.sparkle_frames[slot], 0);
                self.game
                    .put(|seal: &mut TowerSeal| &mut seal.sparkle_delays[slot], 4);
                let random = frame_support::get_random_number(self.game);
                let base = slot & 7;
                let x = u16::from_le_bytes([
                    self.game.shared::<TowerSeal>().x_low[base],
                    self.game.shared::<TowerSeal>().x_high[base],
                ])
                .wrapping_add(u16::from(random >> 4));
                let y = u16::from_le_bytes([
                    self.game.shared::<TowerSeal>().y_low[base],
                    self.game.shared::<TowerSeal>().y_high[base],
                ])
                .wrapping_add(u16::from(random & 0x0f));
                let [x_lo, x_hi] = x.to_le_bytes();
                let [y_lo, y_hi] = y.to_le_bytes();
                self.game
                    .put(|seal: &mut TowerSeal| &mut seal.sparkle_x_low[slot], x_lo);
                self.game
                    .put(|seal: &mut TowerSeal| &mut seal.sparkle_x_high[slot], x_hi);
                self.game
                    .put(|seal: &mut TowerSeal| &mut seal.sparkle_y_low[slot], y_lo);
                self.game
                    .put(|seal: &mut TowerSeal| &mut seal.sparkle_y_high[slot], y_hi);
                return;
            }
        }
    }

    fn gt_cutscene_sparkle_a_lot(&mut self, mut index: usize) -> usize {
        const CHAR: [u8; 3] = [0xb7, 0x80, 0x83];
        const FLAGS: [u8; 3] = [4, 4, 0x84];
        for slot in (0..24).rev() {
            let frame = self.game.shared::<TowerSeal>().sparkle_frames[slot];
            if frame == 0xff {
                continue;
            }
            let timer = self.game.shared::<TowerSeal>().sparkle_delays[slot].wrapping_sub(1);
            self.game
                .put(|seal: &mut TowerSeal| &mut seal.sparkle_delays[slot], timer);
            let frame = if (timer as i8) < 0 {
                self.game
                    .put(|seal: &mut TowerSeal| &mut seal.sparkle_delays[slot], 4);
                let frame = frame.wrapping_add(1);
                self.game
                    .put(|seal: &mut TowerSeal| &mut seal.sparkle_frames[slot], frame);
                if frame == 3 {
                    self.game
                        .put(|seal: &mut TowerSeal| &mut seal.sparkle_frames[slot], 0xff);
                    continue;
                }
                frame
            } else {
                frame
            };
            let x = u16::from_le_bytes([
                self.game.shared::<TowerSeal>().sparkle_x_low[slot],
                self.game.shared::<TowerSeal>().sparkle_x_high[slot],
            ]);
            let y = u16::from_le_bytes([
                self.game.shared::<TowerSeal>().sparkle_y_low[slot],
                self.game.shared::<TowerSeal>().sparkle_y_high[slot],
            ]);
            self.set_cel(
                index,
                x,
                y,
                CHAR[usize::from(frame)],
                FLAGS[usize::from(frame)] | 0x30,
                0,
            );
            index += 1;
        }
        index
    }

    fn gt_cutscene_advance_radius(&mut self, k: usize, velocity: u8) -> u8 {
        let old_x = self.get_x(k);
        self.set_x_velocity(k, velocity);
        self.set_x(k, u16::from(self.game.shared::<TowerSeal>().radius));
        self.move_x(k);
        let radius = self.get_x(k) as u8;
        self.game
            .put(|seal: &mut TowerSeal| &mut seal.radius, radius);
        self.set_x(k, old_x);
        radius
    }

    fn animate_story_receipt(&mut self, k: usize, item: u8) -> bool {
        if item == 0x20 {
            self.set_height(k, 0);
            self.add_occasional_sparkle(k);
            if self.runtime.audio_port0() == 0 {
                self.game.sounds_mut().song = 0x1a;
                self.transmute_to_rising_crystal(k);
                return true;
            }
        } else if item == 1 {
            const FLAGS: [u8; 3] = [5, 1, 4];
            self.set_arr4(k, FLAGS[0]);
            if self.step(k) != 2 {
                if self.timer(k) < 16 {
                    self.set_arr1(k, 0);
                    self.set_arr4(k, FLAGS[0]);
                } else {
                    let timer = self.arr3(k).wrapping_sub(1);
                    self.set_arr3(k, timer);
                    if (timer as i8) < 0 {
                        self.set_arr3(k, 2);
                        let frame = self.arr1(k).wrapping_add(1);
                        let frame = if frame == 3 { 0 } else { frame };
                        self.set_arr1(k, frame);
                        self.set_arr4(k, FLAGS[usize::from(frame)]);
                    }
                }
            }
        }
        if matches!(item, 0x34..=0x36) {
            let timer = self.arr3(k).wrapping_sub(1);
            self.set_arr3(k, timer);
            if (timer as i8) < 0 {
                const DELAY: [u8; 3] = [9, 5, 5];
                const TILE: [u8; 3] = [0x24, 0x25, 0x26];
                let frame = self.arr1(k).wrapping_add(1);
                let frame = if frame == 3 { 0 } else { frame };
                self.set_arr1(k, frame);
                self.set_arr3(k, DELAY[usize::from(frame)]);
                self.runtime
                    .write_to_4bpp_buffer(self.game, TILE[usize::from(frame)]);
            }
        }
        false
    }

    /// Exact port of `AncillaAdd_GraveStone`.
    fn add_gravestone(&mut self, kind: u8, limit: u8) -> Option<usize> {
        const ROW_Y: [u16; 8] = [0x550, 0x540, 0x530, 0x520, 0x500, 0x4e0, 0x4c0, 0x4b0];
        const X: [u16; 15] = [
            0x8b0, 0x8f0, 0x910, 0x950, 0x970, 0x9a0, 0x850, 0x870, 0x8b0, 0x8f0, 0x920, 0x950,
            0x880, 0x990, 0x840,
        ];
        const Y1: [u16; 15] = [
            0x540, 0x530, 0x530, 0x530, 0x520, 0x520, 0x510, 0x510, 0x4f0, 0x4f0, 0x4f0, 0x4f0,
            0x4d0, 0x4b0, 0x4a0,
        ];
        const X1: [u16; 15] = X;
        const POSITION: [u16; 15] = [
            0xa16, 0x99e, 0x9a2, 0x9aa, 0x92e, 0x934, 0x88a, 0x88e, 0x796, 0x79e, 0x7a4, 0x7aa,
            0x690, 0x5b2, 0x508,
        ];
        const COUNTER: [u8; 15] = [
            0x30, 0x30, 0x30, 0x30, 0x30, 0x30, 0x30, 0x30, 0x30, 0x30, 0x30, 0x30, 0x30, 0x38,
            0x58,
        ];
        const ROW_INDEX: [u8; 9] = [0, 1, 4, 6, 8, 12, 13, 14, 15];

        let k = self.add_ancilla(kind, limit)?;
        let link_y = self.game.hero().y;
        let row_y = (if link_y & 0x0f < 7 {
            link_y
        } else {
            link_y.wrapping_add(16)
        }) & !0x0f;
        let Some(row) = (0..8).rev().find(|&i| ROW_Y[i] == row_y) else {
            self.clear(k);
            return None;
        };
        let mut j = usize::from(ROW_INDEX[row]);
        let end = usize::from(ROW_INDEX[row + 1]);
        loop {
            let x = X[j];
            if x < self.game.hero().x && x.wrapping_add(15) >= self.game.hero().x {
                let rejected = if j == 13 {
                    self.game.hero().is_running == 0
                } else {
                    self.game.hero().is_running != 0
                };
                if rejected {
                    break;
                }
                let position = POSITION[j];
                self.game.area_mut().changed_place = position;
                self.game.room_mut().door_counter = u16::from(COUNTER[j]);
                if COUNTER[j] == 0x58 {
                    self.game.sounds_mut().effect_b =
                        frame_support::link_calculate_sfx_pan(self.game) | 0x1b;
                } else if COUNTER[j] == 0x38 {
                    let screen = usize::from(self.game.area().number.to_le_bytes()[0]);
                    self.game.history_mut().change(screen);
                    self.game.sounds_mut().effect_b =
                        frame_support::link_calculate_sfx_pan(self.game) | 0x1b;
                }
                let debris = position.wrapping_sub(0x80);
                self.game.doors_mut().set_grave(k, debris);
                self.runtime.overworld_do_map_update_32x32_b(self.game);
                if self.game.sounds().effect_b & 0x3f != 0x1b {
                    self.game.sounds_mut().effect_a =
                        frame_support::link_calculate_sfx_pan(self.game) | 0x22;
                }
                let y = Y1[j];
                self.game.hero_mut().pushes = 4;
                self.game.hero_mut().moves_grave = 1;
                let lifted_y = y.wrapping_sub(18);
                self.set_state_a(k, lifted_y as u8);
                self.set_state_b(k, (lifted_y >> 8) as u8);
                self.set_xy(k, X1[j], y.wrapping_sub(2));
                return Some(k);
            }
            j += 1;
            if j == end {
                break;
            }
        }
        self.clear(k);
        None
    }

    fn gravestone(&mut self, k: usize) {
        const CHAR: [u8; 4] = [0xc8, 0xc8, 0xd8, 0xd8];
        const FLAGS: [u8; 4] = [0, 0x40, 0, 0x40];
        let (mut x, mut y) = self.prep_adjusted_cel_coord(k);
        self.runtime.allocate_cel_region(self.game, b'B', 16);
        let mut index = self.current_cel_index();
        for i in 0..4 {
            self.set_cel(index, x, y, CHAR[i], FLAGS[i] | 0x3d, 2);
            index += 1;
            x = x.wrapping_add(16);
            if i == 1 {
                x = x.wrapping_sub(32);
                y = y.wrapping_add(8);
            }
        }
    }

    fn flute(&mut self, k: usize) {
        const Z_VELOCITY: [u8; 4] = [0x18, 0x10, 0x0a, 0];
        if self.game.scene().step == 0 {
            if self.step(k) != 3 {
                self.set_z_velocity(k, self.z_velocity(k).wrapping_sub(2));
                self.move_x(k);
                self.move_z(k);
                let z = self.height(k);
                if (z as i8) < 0 || z >= 0xf0 {
                    let step = self.step(k).wrapping_add(1);
                    self.set_step(k, step);
                    self.set_z_velocity(k, Z_VELOCITY[usize::from(step)]);
                    self.set_height(k, 0);
                }
            } else if self.check_link_collision(k, 2).is_some()
                && self.game.hero().is_on_hookshot == 0
                && self.game.hero().recoil == 0
            {
                self.clear(k);
                self.game.hero_mut().receipt_method = 0;
                self.runtime.link_receive_item(self.game, 0x14);
                return;
            }
        }
        let (x, y) = self.prep_adjusted_cel_coord(k);
        let index = self.current_cel_index();
        self.set_cel(
            index,
            x,
            y.wrapping_sub(i16::from(self.height(k) as i8) as u16),
            0x24,
            (self.game.drawing().priority >> 8) as u8 | 4,
            2,
        );
        if cel::read(self.game, index).y == 0xf0 {
            self.clear(k);
        }
    }

    fn fire_rod_shot_become_skull_woods_fire(&mut self) {
        if self.game.scene().indoors != 0 || self.game.area().number.to_le_bytes()[0] & 0x40 == 0 {
            return;
        }
        self.set_kind(0, 0x34);
        for slot in 1..=5 {
            self.clear(slot);
        }
        self.game.hero_mut().boomerang_is_out = 0;
        self.set_sprite_count(0, PFLAGS[0x34]);
        for (i, value) in [253, 254, 255, 0].into_iter().enumerate() {
            self.game
                .put(|fire: &mut WoodsFire| &mut fire.frames[i], value);
            self.game.put(|fire: &mut WoodsFire| &mut fire.delays[i], 5);
        }
        self.game
            .put(|fire: &mut WoodsFire| &mut fire.reached_end, 0);
        self.set_aux_timer(0, 5);
        self.game.put(|fire: &mut WoodsFire| &mut fire.y, 0x100);
        self.game
            .put(|fire: &mut WoodsFire| &mut fire.flames_y[3], 0x100);
        self.game.put(|fire: &mut WoodsFire| &mut fire.x, 0x98);
        self.game
            .put(|fire: &mut WoodsFire| &mut fire.flames_x[3], 0x98);
        self.game.area_mut().special_entrance = 2;
        self.game.scene_mut().substep = 0;
        at::put_low(0, &mut self.game.sequence_mut().counter);
        self.set_floor(0, self.game.hero().layer);
        self.set_floor2(0, self.game.hero().collision_layer);
        self.set_item_to_link(0, 0);
        self.set_step(0, 0);
    }
}

/// Digging up items buried in the original world.
pub trait BuriedItems {
    fn ancilla_add_dug_up_flute(&mut self, type_: u8, arg: u8);
}

impl<R: PlayerRuntime> BuriedItems for Player<'_, '_, R> {
    fn ancilla_add_dug_up_flute(&mut self, type_: u8, arg: u8) {
        let Some(k) = self.runtime.ancilla_add(self.game, type_, arg) else {
            return;
        };
        self.game.set_ancilla_step(k, 0);
        self.game.set_ancilla_height(k, 0);
        self.game.set_ancilla_z_velocity(k, 24);
        self.game.set_ancilla_x_velocity(
            k,
            if self.game.hero().facing == 4 {
                (-8i8) as u8
            } else {
                8
            },
        );
        self.runtime
            .decode_animated_sprite_tile_variable(self.game, 12);
        self.runtime.ancilla_set_xy(self.game, k, 0x490, 0xa8a)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Game;
    use crate::scene_data::PondRupees;

    #[derive(Default)]
    struct Runtime {
        projected_from: Option<(u16, u16, u8, u8)>,
        damages: Vec<(usize, u8)>,
        swim_checks: usize,
        interactions: Vec<&'static str>,
        refunds: Vec<u8>,
        decoded_graphics: Vec<u8>,
        map_updates: usize,
        dungeon_probes: Vec<(u8, u16, u16)>,
        transit_at: Option<(u16, u16)>,
    }

    fn fixture(f: impl FnOnce(&mut Ancilla<'_, '_, Runtime>)) {
        let mut bytes = crate::new_memory();
        let mut game = Game::new(&mut bytes);
        game.drawing_mut().cursor = 0x800;
        let mut runtime = Runtime::default();
        f(&mut Ancilla {
            game: &mut game,
            runtime: &mut runtime,
        });
    }

    impl AncillaRuntime for Runtime {
        fn sprite_project_speed_towards_link(
            &mut self,
            game: &mut Game<'_>,
            k: usize,
            velocity: u8,
        ) -> ProjectSpeed {
            self.projected_from = Some((
                u16::from_le_bytes([game.sprite(k).x_low(), game.sprite(k).x_high()]),
                u16::from_le_bytes([game.sprite(k).y_low(), game.sprite(k).y_high()]),
                game.sprite(k).z(),
                velocity,
            ));
            ProjectSpeed {
                x: 0x22,
                y: 0xdd,
                xdiff: 1,
                ydiff: 2,
            }
        }

        fn check_damage_to_sprite_preset(
            &mut self,
            _game: &mut Game<'_>,
            sprite: usize,
            damage: u8,
        ) {
            self.damages.push((sprite, damage));
        }

        fn check_ability_to_swim(&mut self, _game: &mut Game<'_>) {
            self.swim_checks += 1;
        }

        fn terminate_sparkle_objects(&mut self, game: &mut Game<'_>) {
            self.interactions.push("Ancilla_TerminateSparkleObjects");
            for slot in 0..5 {
                if matches!(
                    game.ancilla(slot).kind(),
                    0x2a | 0x2b | 0x30 | 0x31 | 0x18 | 0x19 | 0x0c
                ) {
                    game.set_ancilla_kind(slot, 0);
                }
            }
        }

        fn player_tile_detect_nearby(&mut self, _game: &mut Game<'_>) {
            self.interactions.push("Player_TileDetectNearby");
        }

        fn refund_magic(&mut self, _game: &mut Game<'_>, amount: u8) {
            self.refunds.push(amount);
        }

        fn decode_animated_sprite_tile(&mut self, _game: &mut Game<'_>, graphics: u8) {
            self.decoded_graphics.push(graphics);
        }

        fn overworld_do_map_update_32x32_b(&mut self, _game: &mut Game<'_>) {
            self.map_updates += 1;
        }

        fn dungeon_tile_attribute(
            &mut self,
            _game: &mut Game<'_>,
            floor: u8,
            x: u16,
            y: u16,
        ) -> (u8, u16) {
            self.dungeon_probes.push((floor, x, y));
            (
                if self.transit_at == Some((x, y)) {
                    0xb6
                } else {
                    0
                },
                x,
            )
        }
    }

    #[test]
    fn happiness_pond_ten_rupees_populates_all_parallel_slots() {
        fixture(|ctx| {
            ctx.game.hero_mut().x = 0x180;
            ctx.game.hero_mut().y = 0x190;
            crate::pond_scenes::PondScenes::add_happiness_pond_rupees(ctx, 3).unwrap();
            assert_eq!(ctx.game.shared::<PondRupees>().are_there, [1; 10]);
            assert_eq!(ctx.game.shared::<PondRupees>().x_velocities[0], 0);
            assert_eq!(
                ctx.game.shared::<PondRupees>().x_velocities[5],
                (-9_i8) as u8
            );
            assert_eq!(ctx.runtime.decoded_graphics, vec![0x24]);
        });
    }

    #[test]
    fn ganons_tower_constructor_clears_agahnim_and_sets_seal_state() {
        fixture(|ctx| {
            ctx.game.pack_mut().crystals = 0x7f;
            ctx.game.set_sprite_kind(6, 0x37);
            ctx.game.set_sprite_state(6, 9);
            ctx.game.hero_mut().x = 0x1234;
            ctx.game.hero_mut().y = 0x5678;
            let k = ctx.add_ganons_tower_cutscene().unwrap();
            assert_eq!(ctx.game.sprite(6).state(), 0);
            assert_eq!(ctx.game.shared::<TowerSeal>().time, 240);
            assert_eq!(
                ctx.game.shared::<TowerSeal>().angles[..6],
                [0, 10, 22, 32, 42, 54]
            );
            assert_eq!(ctx.get_x(k), 0x1234);
            assert_eq!(ctx.get_y(k), 0x5668);
            assert_eq!(
                ctx.runtime.interactions[0],
                "Ancilla_TerminateSparkleObjects"
            );
        });
    }

    #[test]
    fn gravestone_constructor_updates_map_and_latches_drag_state() {
        fixture(|ctx| {
            ctx.game.hero_mut().x = 0x8f1;
            ctx.game.hero_mut().y = 0x540;
            let k = ctx.add_gravestone(0x24, 4).unwrap();
            assert_eq!(ctx.game.area().changed_place, 0x99e);
            assert_eq!(ctx.game.room().door_counter, 0x30);
            assert_eq!(ctx.get_x(k), 0x8f0);
            assert_eq!(ctx.get_y(k), 0x52e);
            assert_eq!(ctx.game.hero().pushes, 4);
            assert_eq!(ctx.runtime.map_updates, 1);
        });
    }
}
