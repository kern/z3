//! Blows: who hits whom, and how hard.

use super::*;

impl<'a, 'h, H: SpriteHooks> Sprite<'a, 'h, H> {
    /// The health that a character's present hit takes.
    pub(super) fn hit_strength(&self, slot: usize) -> i64 {
        let damage = self.game.sprite(slot).damage();
        let quest = self.game.quest();
        quest.hit_strength(self.game.memory(), slot, damage)
    }

    pub fn sprite_segment_recoil(&mut self, slot: usize) {
        if self.game.sprite(slot).state() < 9 {
            return;
        }
        let previous_state = self.game.sprite(slot).state();
        self.game.cast_mut().counter = previous_state;
        let damage = self.game.sprite(slot).damage();
        if damage == 253 {
            self.game.set_sprite_damage(slot, 0);
            self.hooks.sprite_sfx3_with_pan(&mut self.game, slot, 9);
            self.game.set_sprite_state(slot, 7);
            self.game.set_sprite_main_delay(slot, 0x70);
            self.game
                .set_sprite_flags2(slot, self.game.sprite(slot).flags2().wrapping_add(2));
            self.game.set_sprite_damage(slot, 0);
            return;
        }
        if damage >= 251 {
            self.game.set_sprite_damage(slot, 0);
            if previous_state == 11 {
                return;
            }
            let frozen = u8::from(damage == 254);
            self.game.set_sprite_unknown5(slot, frozen);
            if frozen != 0 {
                self.game
                    .set_sprite_deflection_bits(slot, self.game.sprite(slot).deflection_bits() | 8);
                self.game
                    .set_sprite_flags5(slot, self.game.sprite(slot).flags5() & !0x80);
                self.hooks.sprite_sfx2_with_pan(&mut self.game, slot, 15);
                self.game.set_sprite_velocity_z(slot, 24);
                self.game
                    .set_sprite_bump_damage(slot, self.game.sprite(slot).bump_damage() & !0x80);
                self.sprite_zero_velocity_xy(slot);
            }
            self.game.set_sprite_state(slot, 11);
            self.game.set_sprite_main_delay(slot, 64);
            const STUN: [u8; 5] = [0x20, 0x80, 0, 0, 0xff];
            self.game
                .set_sprite_stunned(slot, STUN[usize::from(damage.wrapping_add(5))]);
            if let Some(form) = self.game.character_rules(slot).stunned_form {
                self.game.set_sprite_kind(slot, form);
            }
            return;
        }
        let left = Amount::CharacterHealth(slot as u8);
        let health = self.game.amount(left) - self.hit_strength(slot);
        self.game.set_amount(left, health);
        self.game.set_sprite_damage(slot, 0);
        if health > 0 {
            return;
        }
        if self.game.sprite(slot).death_action() == 0 {
            if previous_state == 11 {
                self.game.set_sprite_death_action(slot, 3);
            }
            if self.game.sprite(slot).unknown1() != 0 {
                self.game.set_sprite_unknown1(slot, 0);
                self.game.set_sprite_flags5(slot, 0);
            }
        }
        let kind = self.game.sprite(slot).kind();
        if kind != props::STUCK_ARROW {
            self.hooks.sprite_sfx3_with_pan(&mut self.game, slot, 9);
        }
        if self.game.character_rules(slot).blocks_the_way {
            let screen = usize::from(self.game.area().number.to_le_bytes()[0]);
            self.game.history_mut().take_prize(screen);
        } else if kind == props::SCENERY {
            if self.game.sprite(slot).scratch_c() == 2 {
                self.throwable_scenery_transmute_to_debris(slot);
            }
            return;
        }
        if previous_state == 10 {
            self.game.hero_mut().carries = 0;
            self.game.hero_mut().lift_state = 0;
        }
        self.game.set_sprite_state(slot, 6);
        let mut common = false;
        let mut clear_sound = false;
        match self.hooks.begin_sprite_death(&mut self.game, slot, kind) {
            DeathStart::Handled => {}
            DeathStart::Silences => clear_sound = true,
            DeathStart::EndsBossFight => common = true,
            DeathStart::Ordinary if self.game.sprite(slot).flags() & 2 == 0 => {
                self.game.set_sprite_main_delay(
                    slot,
                    if self.game.sprite(slot).hit_timer() & 0x80 != 0 {
                        31
                    } else {
                        15
                    },
                );
                self.game
                    .set_sprite_flags2(slot, self.game.sprite(slot).flags2().wrapping_add(4));
                if previous_state == 11 {
                    self.game.set_sprite_flags5(slot, 1);
                }
            }
            DeathStart::Ordinary => {
                if !self.game.character_rules(slot).shares_boss_fight {
                    self.sprite_kill_friends();
                }
                self.game.set_sprite_state(slot, 4);
                self.game.set_sprite_scratch_a(slot, 0);
                self.game.set_sprite_main_delay(slot, 0xff);
                self.game.set_sprite_hit_timer(slot, 0xff);
                common = true;
            }
        }
        if common {
            self.game.menu_mut().is_blocked = self.game.menu().is_blocked.wrapping_add(1);
            clear_sound = true;
        }
        if clear_sound {
            self.game.sounds_mut().effect_b = 0;
            self.hooks.sprite_sfx3_with_pan(&mut self.game, slot, 0x22);
        }
    }

    pub fn sprite_nullify_hookshot_drag(&mut self) {
        for slot in (0..5).rev() {
            if self.game.ancilla(slot).kind() & 0x1f == 0 && self.game.hero().is_on_hookshot != 0 {
                self.game.hero_mut().is_on_hookshot = 0;
                break;
            }
        }
        self.game.hero_mut().safe_x_high = (self.game.hero().x >> 8) as u8;
        self.game.hero_mut().safe_y_high = (self.game.hero().y >> 8) as u8;
        self.game.hero_mut().x = self.game.hero().previous_x;
        self.game.hero_mut().y = self.game.hero().previous_y;
        SpriteHooks::handle_indoor_camera_and_doors(self.hooks, &mut self.game);
    }

    pub fn sprite_behave_as_barrier(&mut self, slot: usize) {
        let flags = self.game.sprite(slot).flags4();
        self.game.set_sprite_flags4(slot, 0);
        if self.sprite_check_damage_to_link_same_layer(slot) {
            self.sprite_halt_all_movement();
        }
        self.game.set_sprite_flags4(slot, flags);
    }
    pub fn link_setup_hit_box(&self, hitbox: &mut SpriteHitBox) {
        hitbox.r2 = 8;
        hitbox.r3 = 8;
        let x = self.game.hero().x.wrapping_add(4);
        hitbox.r0_xlo = x as u8;
        hitbox.r8_xhi = (x >> 8) as u8;
        let y = self.game.hero().y.wrapping_add(8);
        hitbox.r1_ylo = y as u8;
        hitbox.r9_yhi = (y >> 8) as u8;
    }
    pub fn link_setup_hit_box_conditional(&self, hitbox: &mut SpriteHitBox) {
        if self.game.hero().untouchable != 0 {
            hitbox.r9_yhi = 0x80;
        } else {
            self.link_setup_hit_box(hitbox);
        }
    }
    pub fn sprite_setup_hit_box(&self, slot: usize, hitbox: &mut SpriteHitBox) {
        if (self.game.sprite(slot).z() as i8) < 0 {
            hitbox.r10_spr_xhi = 0x80;
            return;
        }
        let index = usize::from(self.game.sprite(slot).flags4() & 0x1f);
        let xlow = u16::from(self.game.sprite(slot).x_low())
            .wrapping_add(u16::from(SPRITE_HITBOX_X_LO[index] as u8));
        hitbox.r4_spr_xlo = xlow as u8;
        hitbox.r10_spr_xhi = self
            .game
            .sprite(slot)
            .x_high()
            .wrapping_add(SPRITE_HITBOX_X_HI[index] as u8)
            .wrapping_add((xlow >> 8) as u8);
        let ylow = u16::from(self.game.sprite(slot).y_low())
            .wrapping_add(u16::from(SPRITE_HITBOX_Y_LO[index] as u8));
        let borrow_source = (ylow as u8).wrapping_sub(self.game.sprite(slot).z());
        hitbox.r5_spr_ylo = borrow_source;
        hitbox.r11_spr_yhi = self
            .game
            .sprite(slot)
            .y_high()
            .wrapping_sub(u8::from((ylow as u8) < self.game.sprite(slot).z()))
            .wrapping_add((ylow >> 8) as u8)
            .wrapping_add(SPRITE_HITBOX_Y_HI[index] as u8);
        hitbox.r6_spr_xsize = SPRITE_HITBOX_X_SIZE[index];
        hitbox.r7_spr_ysize = SPRITE_HITBOX_Y_SIZE[index];
    }
    pub fn sprite_setup_hit_box00(&self, slot: usize) -> bool {
        self.game
            .hero()
            .x
            .wrapping_sub(self.game.cast().x)
            .wrapping_add(11)
            < 23
            && self
                .game
                .hero()
                .y
                .wrapping_sub(self.game.cast().y)
                .wrapping_add(u16::from(self.game.sprite(slot).z()))
                .wrapping_add(16)
                < 24
    }

    pub fn player_setup_action_hit_box(&self, hitbox: &mut SpriteHitBox) {
        if self.game.hero().is_running != 0 {
            let direction = usize::from(self.game.hero().facing >> 1);
            let x_offset = u16::from(PLAYER_ACTION_BOX_RUN_X_LO[direction])
                | u16::from(PLAYER_ACTION_BOX_RUN_X_HI[direction]) << 8;
            let y_offset = u16::from(PLAYER_ACTION_BOX_RUN_Y_LO[direction])
                | u16::from(PLAYER_ACTION_BOX_RUN_Y_HI[direction]) << 8;
            let x = self.game.hero().x.wrapping_add(x_offset);
            let y = self.game.hero().y.wrapping_add(y_offset);
            hitbox.r0_xlo = x as u8;
            hitbox.r8_xhi = (x >> 8) as u8;
            hitbox.r1_ylo = y as u8;
            hitbox.r9_yhi = (y >> 8) as u8;
            hitbox.r2 = 16;
            hitbox.r3 = 16;
            return;
        }
        let mut frame = 0usize;
        if self.game.hero().item_in_hand & 10 == 0 && self.game.hero().item_pose & 0x10 == 0 {
            let sword_frame = self.game.hero().sword_step;
            if (sword_frame as i8) < 0 {
                let x = self.game.hero().x.wrapping_sub(14);
                let y = self.game.hero().y.wrapping_sub(10);
                hitbox.r0_xlo = x as u8;
                hitbox.r8_xhi = (x >> 8) as u8;
                hitbox.r1_ylo = y as u8;
                hitbox.r9_yhi = (y >> 8) as u8;
                hitbox.r2 = 44;
                hitbox.r3 = 45;
                return;
            }
            if PLAYER_SETUP_ACTION_HIT_BOX_TAB4[usize::from(sword_frame)] != 0 {
                hitbox.r8_xhi = 0x80;
                return;
            }
            frame = usize::from(self.game.hero().facing) * 8 + usize::from(sword_frame) + 1;
        }
        let x_offset = PLAYER_SETUP_ACTION_HIT_BOX_X[frame].wrapping_add(self.game.hero().sword_x)
            as i16 as u16;
        let y_offset = PLAYER_SETUP_ACTION_HIT_BOX_Y[frame].wrapping_add(self.game.hero().sword_y)
            as i16 as u16;
        let x = self.game.hero().x.wrapping_add(x_offset);
        let y = self.game.hero().y.wrapping_add(y_offset);
        hitbox.r0_xlo = x as u8;
        hitbox.r8_xhi = (x >> 8) as u8;
        hitbox.r1_ylo = y as u8;
        hitbox.r9_yhi = (y >> 8) as u8;
        hitbox.r2 = PLAYER_SETUP_ACTION_HIT_BOX_W[frame] as u8;
        hitbox.r3 = PLAYER_SETUP_ACTION_HIT_BOX_H[frame] as u8;
    }

    pub fn link_update_hit_box_with_sword(&self, hitbox: &mut SpriteHitBox) {
        let sword_frame = self.game.hero().sword_step;
        if self.game.hero().spin_step != 0
            || (sword_frame as i8) < 0
            || PLAYER_SETUP_ACTION_HIT_BOX_TAB4[usize::from(sword_frame)] != 0
        {
            return;
        }
        let frame = usize::from(self.game.hero().facing) * 8 + usize::from(sword_frame) + 1;
        let mut x = self.game.hero().x.wrapping_add(
            PLAYER_SETUP_ACTION_HIT_BOX_X[frame].wrapping_add(self.game.hero().sword_x) as i16
                as u16,
        );
        let mut y = self.game.hero().y.wrapping_add(
            PLAYER_SETUP_ACTION_HIT_BOX_Y[frame].wrapping_add(self.game.hero().sword_y) as i16
                as u16,
        );
        hitbox.r2 = PLAYER_SETUP_ACTION_HIT_BOX_W[frame] as u8;
        let shrink_x = 6.min(hitbox.r2.saturating_sub(2));
        hitbox.r2 = hitbox.r2.wrapping_sub(shrink_x);
        x = x.wrapping_add(u16::from(shrink_x >> 1));
        hitbox.r3 = PLAYER_SETUP_ACTION_HIT_BOX_H[frame] as u8;
        let shrink_y = 6.min(hitbox.r3.saturating_sub(2));
        hitbox.r3 = hitbox.r3.wrapping_sub(shrink_y);
        y = y.wrapping_add(u16::from(shrink_y >> 1));
        hitbox.r0_xlo = x as u8;
        hitbox.r8_xhi = (x >> 8) as u8;
        hitbox.r1_ylo = y as u8;
        hitbox.r9_yhi = (y >> 8) as u8;
    }

    pub fn sprite_do_hit_boxes_fast(&self, slot: usize, hitbox: &mut SpriteHitBox) {
        if self.game.work().part_offset[1] == 0x80 {
            hitbox.r10_spr_xhi = 0x80;
            return;
        }
        let x = self
            .sprite_get_x(slot)
            .wrapping_add((self.game.work().part_offset[1] as i8) as i16 as u16);
        let y = self
            .sprite_get_y(slot)
            .wrapping_add((self.game.work().part_offset[0] as i8) as i16 as u16);
        hitbox.r4_spr_xlo = x as u8;
        hitbox.r10_spr_xhi = (x >> 8) as u8;
        hitbox.r5_spr_ylo = y as u8;
        hitbox.r11_spr_yhi = (y >> 8) as u8;
        let size = if self.game.character_rules(slot).swings_wide {
            16
        } else {
            3
        };
        hitbox.r6_spr_xsize = size;
        hitbox.r7_spr_ysize = size;
    }

    pub fn sprite_apply_recoil_to_link(&mut self, slot: usize, velocity: u8) {
        let projected = self.sprite_project_speed_towards_link(slot, velocity);
        self.game.hero_mut().speed_x = projected.x.cast_signed();
        self.game.hero_mut().speed_y = projected.y.cast_signed();
        self.game.hero_mut().speed_z = (velocity >> 1).cast_signed();
        self.game.sequence_mut().thrown_up = velocity >> 1;
        self.game.hero_mut().z = 0;
    }

    pub fn sprite_attempt_damage_to_link_plus_recoil(&mut self, slot: usize) {
        if self.game.hero().blinks_for | self.game.hero().untouchable != 0 {
            return;
        }
        self.game.hero_mut().knocked_back_for = 19;
        self.sprite_apply_recoil_to_link(slot, 24);
        self.game.hero_mut().recoil = 1;
        let damage_class = self.game.sprite(slot).bump_damage() & 0x0f;
        let armor = self.game.pack().armor;
        let damage = PLAYER_DAMAGES[usize::from(damage_class) * 3 + usize::from(armor)];
        self.game.hero_mut().damage = damage as u8;
        if self.game.character_rules(slot).pushes_when_charged
            && self.game.sprite(slot).scratch_c() != 0
        {
            self.game.hero_mut().speed_x = self
                .game
                .sprite(slot)
                .velocity_x()
                .wrapping_mul(2)
                .cast_signed();
            self.game.hero_mut().speed_y = self
                .game
                .sprite(slot)
                .velocity_y()
                .wrapping_mul(2)
                .cast_signed();
        }
    }

    pub fn sprite_attempt_damage_to_link_with_collision_check(&mut self, slot: usize) {
        if (slot as u8 ^ self.game.scene().frame) & 1 != 0 {
            return;
        }
        let mut hitbox = SpriteHitBox::default();
        self.sprite_do_hit_boxes_fast(slot, &mut hitbox);
        self.link_setup_hit_box_conditional(&mut hitbox);
        if Self::check_if_hit_boxes_overlap(&hitbox) {
            self.sprite_attempt_damage_to_link_plus_recoil(slot);
        }
    }
    pub fn sprite_check_damage_to_link(&mut self, slot: usize) -> bool {
        self.game.hero().untouchable == 0 && self.sprite_check_damage_to_player_1(slot)
    }

    pub fn sprite_check_damage_to_player_1(&mut self, slot: usize) -> bool {
        if ((slot as u8 ^ self.game.scene().frame) & 3) | self.game.sprite(slot).hit_timer() != 0 {
            false
        } else {
            self.sprite_check_damage_to_link_same_layer(slot)
        }
    }

    pub fn sprite_check_damage_to_link_same_layer(&mut self, slot: usize) -> bool {
        self.game.sprite(slot).floor() == self.game.hero().layer
            && self.sprite_check_damage_to_link_ignore_layer(slot)
    }

    pub fn sprite_check_damage_to_link_ignore_layer(&mut self, slot: usize) -> bool {
        let collision = if self.game.sprite(slot).flags4() != 0 {
            let mut hitbox = SpriteHitBox::default();
            self.link_setup_hit_box(&mut hitbox);
            let kind = self.game.sprite(slot).kind();
            if (props::FIRST_PICKUP..=props::LAST_PICKUP).contains(&kind)
                && self.hooks.enhanced_features0() & 16 != 0
            {
                self.link_update_hit_box_with_sword(&mut hitbox);
            }
            self.sprite_setup_hit_box(slot, &mut hitbox);
            Self::check_if_hit_boxes_overlap(&hitbox)
        } else {
            self.sprite_setup_hit_box00(slot)
        };
        if (self.game.sprite(slot).flags2() as i8) < 0 {
            return collision;
        }
        if !collision || self.game.hero().recoil != 0 {
            return false;
        }
        let shield_failure = self.game.hero().looks_like_bunny != 0
            || (self.game.hero().carries as i8) < 0
            || self.game.sprite(slot).flags5() & 0x20 == 0
            || self.game.pack().shield == 0;
        if !shield_failure {
            self.game.set_sprite_state(slot, 0);
            let direction = if self.game.hero().sword_step != 0 {
                SPRITE_DAMAGE_TAB2[usize::from(self.game.hero().facing >> 1)]
            } else {
                self.game.hero().facing
            };
            if direction == SPRITE_DAMAGE_TAB3[usize::from(self.game.sprite(slot).scratch_d())] {
                self.hooks.sprite_sfx2_with_pan(&mut self.game, slot, 6);
                self.sprite_place_rupulse_spark_2(slot);
                if self.game.sprite(slot).kind() == props::STUCK_ARROW {
                    self.sprite_schedule_for_breakage(slot);
                    return false;
                }
                let rules = self.game.character_rules(slot);
                if rules.bursts_on_contact {
                    self.sprite_func3(slot);
                    return true;
                }
                match rules.shield {
                    ShieldContact::VanishesLoudly => {
                        self.hooks.sprite_sfx3_with_pan(&mut self.game, slot, 0x26);
                        return false;
                    }
                    ShieldContact::BouncesBack => {
                        self.sprite_invert_xy_speeds(slot);
                        self.game
                            .set_sprite_scratch_d(slot, self.game.sprite(slot).scratch_d() ^ 1);
                        self.game.set_sprite_ai_state(
                            slot,
                            self.game.sprite(slot).ai_state().wrapping_add(1),
                        );
                        self.game.set_sprite_state(slot, 9);
                        return false;
                    }
                    ShieldContact::Vanishes => return false,
                }
            }
        }
        self.sprite_attempt_damage_to_link_plus_recoil(slot);
        if self.game.character_rules(slot).bursts_on_contact {
            self.sprite_func3(slot);
        }
        true
    }

    pub fn sprite_check_damage_from_link(&mut self, slot: usize) -> u8 {
        if self.game.sprite(slot).hit_timer() & 0x80 != 0
            || self.game.sprite(slot).floor() != self.game.hero().layer
            || self.game.hero().sword_y == Hero::NO_REACH
        {
            return 0;
        }
        let mut hitbox = SpriteHitBox::default();
        self.player_setup_action_hit_box(&mut hitbox);
        self.sprite_setup_hit_box(slot, &mut hitbox);
        if !Self::check_if_hit_boxes_overlap(&hitbox) {
            return 0;
        }
        self.game.hero_mut().recoils_from_hit = 0;
        if self.game.hero().item_pose & 0x10 != 0 {
            return 3;
        }
        if self.game.hero().item_in_hand & 10 != 0 {
            if self.game.character_rules(slot).ignores_hammer {
                return 0;
            }
            if self.game.sprite(slot).state() == 11 && self.game.sprite(slot).unknown5() != 0 {
                self.game.set_sprite_state(slot, 2);
                self.game.set_sprite_main_delay(slot, 32);
                self.game
                    .set_sprite_flags2(slot, (self.game.sprite(slot).flags2() & 0xe0) | 3);
                self.hooks.sprite_sfx2_with_pan(&mut self.game, slot, 0x1f);
                return 3;
            }
        }
        let sword = self.game.character_rules(slot).sword;
        if sword == SwordContact::SwingsOnly {
            if self.game.hero().sword_step.wrapping_sub(9) as i8 >= 0 {
                return 0;
            }
        } else if sword == SwordContact::TailOnly {
            if self.game.sprite(slot).scratch_a() == 0 {
                self.sprite_apply_recoil_to_link(slot, 48);
                self.game.hero_mut().recoils_from_hit = 144;
                self.game.hero_mut().knocked_back_for = 16;
                self.hooks.sprite_sfx2_with_pan(&mut self.game, slot, 0x21);
                self.game.set_sprite_aux1_delay(slot, 48);
                let effect = if self.hooks.enhanced_features0() & 4096 != 0 {
                    0x32
                } else {
                    0
                };
                let sound = SoundRequest::at_world_x(&self.game, effect, self.sprite_get_x(slot));
                SoundPort::EffectsB.overwrite(&mut self.game, sound);
                self.link_place_weapon_tink();
                return 1;
            }
        } else if sword == SwordContact::Armored {
            if self.game.is_armored(slot) {
                if self.game.hero().recoils_from_hit == 0 {
                    self.sprite_apply_recoil_to_link(slot, 4);
                    self.game.hero_mut().knocked_back_for = 16;
                    self.game.hero_mut().recoils_from_hit = 16;
                }
                self.link_place_weapon_tink();
                return 1;
            }
            self.sprite_apply_recoil_to_link(slot, 32);
            self.game.hero_mut().recoils_from_hit = 144;
            self.game.hero_mut().knocked_back_for = 16;
        } else if let SwordContact::Bumps(parry) = sword {
            let parry = match parry {
                Parry::Never => false,
                Parry::Always => true,
                Parry::WhenFacing => {
                    SPRITE_DAMAGE_TAB3[usize::from(self.game.sprite(slot).scratch_d())]
                        == self.game.hero().facing
                }
            };
            self.sprite_attempt_zap_damage(slot);
            self.sprite_apply_recoil_to_link(slot, 32);
            self.game.hero_mut().recoils_from_hit = 16;
            self.game.hero_mut().knocked_back_for = 16;
            if parry {
                self.game.set_sprite_hit_timer(slot, 0);
                self.link_place_weapon_tink();
            }
            return 0;
        } else if sword == SwordContact::Repels {
            self.sprite_apply_recoil_to_link(slot, 32);
            self.game.hero_mut().recoils_from_hit = 144;
            self.game.hero_mut().knocked_back_for = 16;
        }
        if self.game.sprite(slot).deflection_bits() & 4 == 0 {
            self.sprite_attempt_zap_damage(slot);
            return 1;
        }
        if self.game.hero().recoils_from_hit == 0 {
            self.sprite_apply_recoil_to_link(slot, 4);
            self.game.hero_mut().knocked_back_for = 16;
            self.game.hero_mut().recoils_from_hit = 16;
        }
        self.link_place_weapon_tink();
        1
    }

    pub fn guard_parry_sword_attacks(&mut self, slot: usize) {
        if self.game.sprite(slot).floor() != self.game.hero().layer
            || self.game.hero().knocked_back_for | self.game.hero().recoil != 0
            || (self.game.sprite(slot).hit_timer() as i8) < 0
        {
            return;
        }
        let mut hitbox = SpriteHitBox::default();
        self.sprite_do_hit_boxes_fast(slot, &mut hitbox);
        if self.game.hero().item_pose & 0x10 != 0 || self.game.hero().sword_y == Hero::NO_REACH {
            self.sprite_attempt_damage_to_link_with_collision_check(slot);
            return;
        }
        self.player_setup_action_hit_box(&mut hitbox);
        if (self.game.hero().sword_step as i8) < 0 || !Self::check_if_hit_boxes_overlap(&hitbox) {
            self.sprite_setup_hit_box(slot, &mut hitbox);
            if !Self::check_if_hit_boxes_overlap(&hitbox) {
                self.sprite_attempt_damage_to_link_with_collision_check(slot);
            } else {
                self.sprite_attempt_zap_damage(slot);
            }
            return;
        }
        if !self.game.character_rules(slot).swings_wide {
            let random = usize::from(self.hooks.random_u8(&mut self.game) & 7);
            self.game
                .set_sprite_scratch_f(slot, SPRITE_FUNC1_TAB[random]);
        }
        let random = usize::from(self.hooks.random_u8(&mut self.game) & 7);
        self.game.hero_mut().knocked_back_for = SPRITE_FUNC1_TAB2[random];
        let velocity = if (self.game.hero().sword_step.wrapping_sub(9) as i8) < 0 {
            32
        } else {
            24
        };
        let projected = self.sprite_project_speed_towards_link(slot, velocity);
        self.game
            .set_sprite_recoil_x(slot, VelocityByte::from_bits(projected.x).negated().bits());
        self.game
            .set_sprite_recoil_y(slot, VelocityByte::from_bits(projected.y).negated().bits());
        self.sprite_apply_recoil_to_link(
            slot,
            if (self.game.hero().sword_step.wrapping_sub(9) as i8) < 0 {
                8
            } else {
                16
            },
        );
        self.link_place_weapon_tink();
        self.game.hero_mut().recoils_from_hit = 0x90;
    }

    pub fn sprite_attempt_zap_damage(&mut self, slot: usize) {
        let zaps = match self.game.character_rules(slot).shock {
            Shock::Never => false,
            Shock::Always => true,
            Shock::WeakSwords => self.game.pack().sword < 4,
            Shock::WhileCharged => self.game.sprite(slot).main_delay() != 0,
        };
        if zaps && self.game.sprite(slot).state() == 9 {
            if self.game.hero().blinks_for == 0 {
                self.game.set_sprite_aux1_delay(slot, 64);
                self.game.hero_mut().electrocuted = 64;
                self.sprite_attempt_damage_to_link_plus_recoil(slot);
            }
        } else {
            let speed = if (self.game.hero().sword_step.wrapping_sub(9) as i8) < 0 {
                0x50
            } else {
                0x40
            };
            let velocity = self.sprite_project_speed_towards_link(slot, speed);
            self.game
                .set_sprite_recoil_x(slot, VelocityByte::from_bits(velocity.x).negated().bits());
            self.game
                .set_sprite_recoil_y(slot, VelocityByte::from_bits(velocity.y).negated().bits());
            self.sprite_calculate_sword_damage(slot);
        }
    }

    pub fn sprite_calculate_sword_damage(&mut self, slot: usize) {
        if self.game.sprite(slot).flags3() & 0x40 != 0 {
            return;
        }
        self.game
            .set_sprite_unknown1(slot, self.game.hero().is_running);
        let mut index = self.game.pack().sword.wrapping_sub(1);
        if self.game.hero().is_running == 0 {
            index |= if (self.game.hero().sword_step as i8) < 0 {
                4
            } else if (self.game.hero().sword_step.wrapping_sub(9) as i8) < 0 {
                0
            } else {
                8
            };
        }
        self.game.cast_mut().damage_kind = SPRITE_FUNC14_DAMAGE[usize::from(index)];
        if self.game.hero().item_in_hand & 10 != 0 {
            self.game.cast_mut().damage_kind = 3;
        }
        self.game.hero_mut().sword_delay = 4;
        self.game.hero_mut().recoils_from_hit = 16;
        self.sprite_apply_calculated_damage(slot, 0x9d);
    }

    pub fn ancilla_check_damage_to_sprite_preset(&mut self, slot: usize, damage_type: u8) {
        if damage_type == 15 && self.game.sprite(slot).z() != 0 {
            return;
        }
        self.sprite_func15(slot, damage_type);
        if damage_type != 0 && damage_type != 7
            || self.game.sprite(slot).damage() != 0
            || self.game.spark().step != 0
        {
            return;
        }
        self.game.spark_mut().step = 5;
        let ancilla = usize::from(self.game.cast().temporary);
        self.game.spark_mut().x = self.game.ancilla(ancilla).x_low().wrapping_add(4);
        self.game.spark_mut().y = self.game.ancilla(ancilla).y_low();
        self.game.spark_mut().layer = self.game.hero().layer;
        self.game.sounds_mut().effect_a = 0;
        self.hooks.sprite_sfx2_with_pan(&mut self.game, slot, 5);
    }

    pub fn sprite_func15(&mut self, slot: usize, damage_type: u8) {
        self.game.cast_mut().damage_kind = damage_type;
        self.sprite_apply_calculated_damage(slot, if damage_type == 8 { 0x35 } else { 0x20 });
    }

    pub fn sprite_apply_calculated_damage(&mut self, slot: usize, hit_timer: u8) {
        if self.game.sprite(slot).flags3() & 0x40 != 0
            || self.game.sprite(slot).kind() >= props::FIRST_PICKUP
        {
            return;
        }
        let damage_type = self.game.cast().damage_kind;
        let enemy_class = self.game.cast().damage_classes
            [usize::from(self.game.sprite(slot).kind())][usize::from(damage_type)];
        let damage = ENEMY_DAMAGES[(usize::from(damage_type) * 8) | usize::from(enemy_class)];
        self.sprite_give_damage(slot, damage, hit_timer);
    }

    pub fn sprite_give_damage(&mut self, slot: usize, damage: u8, hit_timer: u8) {
        if damage == 249 {
            self.sprite_func18(slot, props::FAIRY);
            return;
        }
        if damage == 250 {
            let form = self.game.quest().harmless_form();
            self.sprite_func18(slot, form);
            self.game.set_sprite_ai_state(slot, 2);
            self.game.set_sprite_velocity_z(slot, 32);
            self.game.set_sprite_cel_flags(slot, 8);
            self.game.set_sprite_scratch_f(slot, 0);
            self.game.set_sprite_hit_timer(slot, 0);
            self.game.set_sprite_health(slot, 0);
            self.game.set_sprite_bump_damage(slot, 1);
            self.game.set_sprite_flags5(slot, 1);
            return;
        }
        if damage >= self.game.sprite(slot).damage() {
            self.game.set_sprite_damage(slot, damage);
        }
        if damage == 0 {
            if self.game.cast().damage_kind != 10 {
                if self.game.sprite(slot).flags() & 4 != 0 {
                    self.finish_sprite_damage(slot);
                    return;
                }
                self.game.hero_mut().sword_delay = 0;
            }
            self.game.set_sprite_hit_timer(slot, 0);
            self.game.set_sprite_damage(slot, 0);
            return;
        }
        if damage >= 254 && self.game.sprite(slot).state() == 11 {
            self.game.set_sprite_hit_timer(slot, 0);
            self.game.set_sprite_damage(slot, 0);
            return;
        }
        if self.game.character_rules(slot).breaks_when_hit && self.game.sprite(slot).damage() < 0xf0
        {
            self.game.set_sprite_state(slot, 9);
            self.game.set_sprite_ai_state(slot, 4);
            self.game.set_sprite_main_delay(slot, 15);
            self.hooks.sprite_sfx2_with_pan(&mut self.game, slot, 0x28);
            return;
        }
        if self.game.sprite(slot).kind() == props::STUCK_ARROW {
            self.hooks.sprite_sfx2_with_pan(&mut self.game, slot, 5);
            self.sprite_schedule_for_breakage(slot);
            self.sprite_place_weapon_tink(slot);
            return;
        }
        self.game.set_sprite_hit_timer(slot, hit_timer);
        if !self.game.is_armored(slot) {
            let effect = if self.game.sprite(slot).flags() & 2 != 0 {
                0x21
            } else if self.game.sprite(slot).flags5() & 0x10 != 0 {
                0x1c
            } else {
                8
            };
            let sound = SoundRequest::at_world_x(&self.game, effect, self.sprite_get_x(slot));
            SoundPort::EffectsB.overwrite(&mut self.game, sound);
        }
        self.finish_sprite_damage(slot);
    }

    pub(super) fn finish_sprite_damage(&mut self, slot: usize) {
        let value = if self.game.cast().damage_kind >= 13 {
            0
        } else {
            self.game.character_rules(slot).knockback
        };
        self.game.set_sprite_scratch_f(slot, value);
    }

    pub fn sprite_check_damage_to_and_from_link(&mut self, slot: usize) -> bool {
        self.sprite_check_damage_from_link(slot);
        self.sprite_check_damage_to_link(slot)
    }

    pub fn link_place_weapon_tink(&mut self) {
        if self.game.spark().step != 0 {
            return;
        }
        self.game.spark_mut().step = 5;
        let x = u16::from(self.game.hero().x as u8)
            + u16::from(self.game.hero().sword_x.cast_unsigned());
        self.game.spark_mut().x = x as u8;
        let y = u16::from(self.game.hero().y as u8)
            + u16::from(self.game.hero().sword_y.cast_unsigned())
            + (x >> 8);
        self.game.spark_mut().y = y as u8;
        self.game.spark_mut().layer = self.game.hero().layer;
        let sound = self.hooks.link_calculate_sfx_pan(&self.game) | 5;
        self.game.sounds_mut().effect_a = sound;
    }

    pub fn sprite_place_rupulse_spark_2(&mut self, slot: usize) {
        let x = self
            .sprite_get_x(slot)
            .wrapping_sub(self.game.camera().back_x);
        let y = self
            .sprite_get_y(slot)
            .wrapping_sub(self.game.camera().back_y);
        if x & !0xff != 0 || y & !0xff != 0 {
            return;
        }
        self.game.spark_mut().x = self.game.sprite(slot).x_low();
        self.game.spark_mut().y = self.game.sprite(slot).y_low();
        self.game.spark_mut().step = 5;
        self.game.spark_mut().layer = self.game.sprite(slot).floor();
    }

    pub fn sprite_place_weapon_tink(&mut self, slot: usize) {
        if self.game.spark().step == 0 {
            self.hooks.sprite_sfx2_with_pan(&mut self.game, slot, 5);
            self.sprite_place_rupulse_spark_2(slot);
        }
    }
    pub fn check_if_hit_boxes_overlap(hitbox: &SpriteHitBox) -> bool {
        if hitbox.r8_xhi == 0x80 || hitbox.r10_spr_xhi == 0x80 {
            return false;
        }
        fn axis(a_low: u8, a_high: u8, a_size: u8, b_low: u8, b_high: u8, b_size: u8) -> bool {
            let mut t = i32::from(b_low) - i32::from(a_low);
            let r15 = (t + i32::from(b_size)) as u8;
            let r12 = b_high.wrapping_sub(a_high).wrapping_sub(u8::from(t < 0));
            t = i32::from(r12) + (((t & 0xff) + 0x80) >> 8);
            if t & 0xff != 0 {
                return t >= 0x100;
            }
            a_size.wrapping_add(b_size) >= r15
        }
        axis(
            hitbox.r1_ylo,
            hitbox.r9_yhi,
            hitbox.r3,
            hitbox.r5_spr_ylo,
            hitbox.r11_spr_yhi,
            hitbox.r7_spr_ysize,
        ) && axis(
            hitbox.r0_xlo,
            hitbox.r8_xhi,
            hitbox.r2,
            hitbox.r4_spr_xlo,
            hitbox.r10_spr_xhi,
            hitbox.r6_spr_xsize,
        )
    }
}
