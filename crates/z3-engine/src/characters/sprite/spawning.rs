//! New characters, and what they start with.

use super::*;

impl<'a, 'h, H: SpriteHooks> Sprite<'a, 'h, H> {
    pub fn sprite_set_spawned_coordinates(&mut self, slot: usize, info: SpriteSpawnInfo) {
        self.sprite_set_x(slot, info.r0_x);
        self.sprite_set_y(slot, info.r2_y);
        self.game.set_sprite_z(slot, info.r4_z);
    }
    pub fn sprite_prep_reset_properties(&mut self, slot: usize) {
        self.game.sprite_mut(slot).reset_transient();
    }
    pub fn sprite_prep_load_properties(&mut self, slot: usize) {
        self.sprite_prep_reset_properties(slot);
        let stats = self
            .game
            .quest()
            .sprite_stats(self.game.sprite(slot).kind());
        self.game.sprite_mut(slot).apply_initial_properties(stats);
        let kind = self.game.sprite(slot).kind();
        if let Some(health) = self.game.quest().character_health(kind) {
            assert!(
                health <= 0xff || self.game.memory().limits().is_some(),
                "a quest with this much health needs limits"
            );
            let amount = Amount::CharacterHealth(slot as u8);
            self.game.set_amount(amount, health);
        }
        let room = if self.game.scene().indoors != 0 {
            self.game.room().shown.to_le_bytes()[0]
        } else {
            self.game.area().region.to_le_bytes()[0]
        };
        self.game.set_sprite_room(slot, room);
    }
    pub fn sprite_prep_load_palette(&mut self, slot: usize) {
        let flags = self
            .game
            .quest()
            .sprite_stats(self.game.sprite(slot).kind())
            .flags3;
        self.game.set_sprite_flags3(slot, flags);
        self.game.set_sprite_cel_flags(slot, flags & 15);
    }
    pub fn sprite_spawn_dynamically_ex(
        &mut self,
        parent: usize,
        kind: u8,
        info: &mut SpriteSpawnInfo,
        mut candidate: i32,
    ) -> i32 {
        while candidate >= 0 {
            let slot = candidate as usize;
            if self.game.sprite(slot).state() == 0 {
                self.game.set_sprite_kind(slot, kind);
                self.game.set_sprite_state(slot, 9);
                info.r0_x = self.sprite_get_x(parent);
                info.r2_y = self.sprite_get_y(parent);
                info.r4_z = self.game.sprite(parent).z();
                info.r5_overlord_x = u16::from(self.game.controller_x_low(parent))
                    | u16::from(self.game.controller_x_high(parent)) << 8;
                info.r7_overlord_y = u16::from(self.game.controller_y_low(parent))
                    | u16::from(self.game.controller_y_high(parent)) << 8;
                self.sprite_prep_load_properties(slot);
                if self.game.scene().indoors == 0 {
                    self.game.set_sprite_scratch_n_word(slot, 0xffff);
                } else {
                    self.game.set_sprite_scratch_n(slot, 0xff);
                }
                self.game
                    .set_sprite_floor(slot, self.game.sprite(parent).floor());
                self.game
                    .set_sprite_scratch_d(slot, self.game.sprite(parent).scratch_d());
                self.game.set_sprite_death_action(slot, 0);
                self.game.set_sprite_subtype(slot, 0);
                return candidate;
            }
            candidate -= 1;
        }
        -1
    }
    pub fn sprite_spawn_dynamically(
        &mut self,
        parent: usize,
        kind: u8,
        info: &mut SpriteSpawnInfo,
    ) -> i32 {
        self.sprite_spawn_dynamically_ex(parent, kind, info, 15)
    }
    pub fn sprite_kill_self(&mut self, slot: usize) {
        if self.game.sprite(slot).deflection_bits() & 0x40 == 0 && self.game.scene().indoors != 0 {
            return;
        }
        self.game.set_sprite_state(slot, 0);
        let block = self.game.sprite(slot).scratch_n_word();
        at::put_low(block as u8, &mut self.game.work_mut().first);
        let [low, high] = ((block >> 3).wrapping_add(0xef80)).to_le_bytes();
        let work = self.game.work_mut();
        at::put_high(low, &mut work.first);
        at::put_low(high, &mut work.second);
        if block != 0xffff {
            self.game.set_is_here(block, false);
        }
        if self.game.scene().indoors == 0 {
            self.game.set_sprite_scratch_n_word(slot, 0xffff);
        } else {
            self.game.set_sprite_scratch_n(slot, 0xff);
        }
    }

    pub fn sprite_spawn_secret(&mut self, slot: usize) {
        if self.game.scene().indoors == 0
            && self.game.memory().current_land().is_none()
            && self.hooks.random_u8(&mut self.game) & 8 != 0
        {
            return;
        }
        let mut secret = self.game.ground().secret.to_le_bytes()[0];
        if secret == 0 {
            return;
        }
        if secret == 4 {
            secret = 19 + (self.hooks.random_u8(&mut self.game) & 3);
        }
        let find = self.game.quest().hidden_find(secret);
        let kind = find.kind;
        if kind == 0 {
            return;
        }
        let mut info = SpriteSpawnInfo::default();
        let spawned = self.sprite_spawn_dynamically(slot, kind, &mut info);
        if spawned < 0 {
            return;
        }
        let spawned = spawned as usize;
        self.game.set_sprite_ai_state(spawned, find.ai_state);
        self.game
            .set_sprite_ignore_projectile(spawned, find.ignores_projectiles);
        self.game.set_sprite_velocity_z(spawned, find.rise);
        self.sprite_set_x(spawned, info.r0_x.wrapping_add(u16::from(find.x_offset)));
        self.sprite_set_y(spawned, info.r2_y);
        self.game.set_sprite_z(spawned, info.r4_z);
        self.game.set_sprite_graphics(spawned, 0);
        self.game.set_sprite_aux4_delay(spawned, 32);
        self.game.set_sprite_aux2_delay(spawned, 48);
        if kind == props::KEY {
            self.hooks.sprite_prep_small_key(&mut self.game, spawned);
        }
        if !self.hooks.uncover_sprite(&mut self.game, spawned, kind) {
            self.game.set_sprite_stunned(spawned, 0xff);
        }
    }

    pub fn sprite_spawn_throwable_terrain_silently(&mut self, what: u8, x: u16, y: u16) -> i32 {
        let Some(slot) = self
            .game
            .sprites()
            .find_inactive_rev()
            .map(SpriteSlot::index)
        else {
            return -1;
        };
        self.game.set_sprite_state(slot, 10);
        self.game.set_sprite_kind(slot, props::SCENERY);
        self.sprite_set_x(slot, x);
        self.sprite_set_y(slot, y);
        self.sprite_prep_load_properties(slot);
        self.game.set_sprite_floor(slot, self.game.hero().layer);
        self.game.set_sprite_scratch_c(slot, what);
        if what >= 6 {
            self.game.set_sprite_flags2(slot, 0xa6);
        }
        let mut flags = self.hooks.throwable_scenery_flags(what);
        if what == 2 && self.game.scene().indoors != 0 {
            self.game.set_sprite_cel_flags(slot, 0x80);
            flags = 0x50;
        }
        self.game.set_sprite_cel_flags(slot, flags);
        self.game.set_sprite_unknown4(slot, 9);
        self.game.hero_mut().near_character = 2;
        self.game.hero_mut().touched_character = 2;
        self.game.set_sprite_main_delay(slot, 16);
        self.game.set_sprite_floor(slot, self.game.hero().layer);
        self.game.set_sprite_graphics(slot, 0);
        if self.game.ground().secret.to_le_bytes()[0] != 0xff {
            if self.game.ground().secret.to_le_bytes()[0] | self.game.scene().indoors == 0
                && self.game.sprite(slot).scratch_c().wrapping_sub(2) < 2
            {
                self.overworld_substitute_alternate_secret();
            }
            if self.game.ground().secret & 0x80 != 0 {
                self.game
                    .set_sprite_graphics(slot, self.game.ground().secret.to_le_bytes()[0] & 0x7f);
                at::put_low(0, &mut self.game.ground_mut().secret);
            }
            self.sprite_spawn_secret(slot);
        }
        slot as i32
    }

    pub fn sprite_spawn_throwable_terrain(&mut self, what: u8, x: u16, y: u16) {
        let sound = self.hooks.link_calculate_sfx_pan(&self.game) | 29;
        self.game.sounds_mut().effect_a = sound;
        self.sprite_spawn_throwable_terrain_silently(what, x, y);
    }

    pub fn sprite_spawn_immediately_smashed_terrain(&mut self, what: u8, x: u16, y: u16) {
        let pickup = self.game.hero().near_character;
        let cached_pickup = self.game.hero().touched_character;
        let slot = self.sprite_spawn_throwable_terrain_silently(what, x, y);
        if slot >= 0 {
            self.throwable_scenery_transmute_to_debris(slot as usize);
        }
        self.game.hero_mut().touched_character = cached_pickup;
        self.game.hero_mut().near_character = pickup;
    }

    pub fn sprite_spawn_leaping_fish(&mut self, slot: usize) {
        let mut info = SpriteSpawnInfo::default();
        let spawned = self.sprite_spawn_dynamically(slot, props::FISH, &mut info);
        if spawned < 0 {
            return;
        }
        let spawned = spawned as usize;
        self.sprite_set_spawned_coordinates(spawned, info);
        self.game.set_sprite_ai_state(spawned, 2);
        self.game.set_sprite_main_delay(spawned, 48);
        if self.game.sprite(slot).kind() == props::FISH {
            self.game.set_sprite_scratch_a(spawned, props::FISH);
        }
    }

    pub fn prepare_apply_rumble_to_sprites(&mut self) {
        const X: [i8; 4] = [-32, -32, -32, 16];
        const Y: [i8; 4] = [-32, 32, -24, -24];
        const WH: [u8; 6] = [0x50, 0x50, 0x20, 0x20, 0x50, 0x50];
        let direction = usize::from(self.game.hero().facing >> 1);
        let x = self.game.hero().x.wrapping_add(X[direction] as i16 as u16);
        let y = self.game.hero().y.wrapping_add(Y[direction] as i16 as u16);
        let mut hitbox = SpriteHitBox {
            r0_xlo: x as u8,
            r8_xhi: (x >> 8) as u8,
            r1_ylo: y as u8,
            r9_yhi: (y >> 8) as u8,
            r2: WH[direction],
            r3: WH[direction + 2],
            ..SpriteHitBox::default()
        };
        self.entity_apply_rumble_to_sprites(&mut hitbox);
    }

    pub fn entity_apply_rumble_to_sprites(&mut self, hitbox: &mut SpriteHitBox) {
        self.in_every_group(|sprites, _| {
            for slot in SpriteSlot::all().rev() {
                let slot = slot.index();
                if sprites.game.sprite(slot).deflection_bits() & 2 == 0
                    || sprites.game.sprite(slot).scratch_e() == 0
                {
                    continue;
                }
                if sprites.game.look().loaded_characters != 0x0e {
                    sprites.sprite_setup_hit_box(slot, hitbox);
                    if !Self::check_if_hit_boxes_overlap(hitbox) {
                        continue;
                    }
                }
                sprites.game.set_sprite_scratch_e(slot, 0);
                sprites.game.sounds_mut().effect_b = 0x30;
                sprites.game.set_sprite_velocity_z(slot, 0x30);
                sprites.game.set_sprite_velocity_x(slot, 0x10);
                sprites.game.set_sprite_aux3_delay(slot, 0x30);
                sprites.game.set_sprite_stunned(slot, 0xff);
                if sprites.game.sprite(slot).kind() == props::HEART {
                    sprites
                        .hooks
                        .sprite_transmute_to_bomb(&mut sprites.game, slot);
                }
            }
        });
    }

    pub fn release_fairy(&mut self) -> i32 {
        let mut info = SpriteSpawnInfo::default();
        let spawned = self.sprite_spawn_dynamically(0, props::FAIRY, &mut info);
        if spawned >= 0 {
            let slot = spawned as usize;
            self.game.set_sprite_floor(slot, self.game.hero().layer);
            self.sprite_set_x(slot, self.game.hero().x.wrapping_add(8));
            self.sprite_set_y(slot, self.game.hero().y.wrapping_add(16));
            self.game.set_sprite_scratch_d(slot, 0);
            self.game.set_sprite_aux4_delay(slot, 96);
        }
        spawned
    }
}
