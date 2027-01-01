//! The stones that teach spells.

use super::*;

impl<R: FolkRuntime> Folk<'_, '_, R> {
    pub fn sprite_prep_medallion_table(&mut self, slot: usize) {
        self.game.set_sprite_ignore_projectile(
            slot,
            self.game.sprite(slot).ignore_projectile().wrapping_add(1),
        );
        if self.game.area().number.to_le_bytes()[0] != 3 {
            self.game
                .set_sprite_x_low(slot, self.game.sprite(slot).x_low().wrapping_add(8));
            if self.game.pack().bombos != 0 {
                self.game.set_sprite_graphics(slot, 4);
                self.game.set_sprite_ai_state(slot, 3);
            }
        } else if self.game.pack().ether != 0 {
            self.game.set_sprite_graphics(slot, 4);
            self.game.set_sprite_ai_state(slot, 3);
        }
    }

    pub fn sprite_dust_cloud(&mut self, slot: usize) {
        const GRAPHICS: [u8; 9] = [0, 1, 2, 3, 4, 5, 1, 0, 0xff];
        self.runtime.dust_cloud_draw(self.game, slot);
        if self.body().sprite_return_if_inactive(slot) || self.game.sprite(slot).main_delay() != 0 {
            return;
        }
        self.game.set_sprite_main_delay(slot, 5);
        let phase = usize::from(self.game.sprite(slot).scratch_a());
        if GRAPHICS[phase] as i8 >= 0 {
            self.game.set_sprite_graphics(slot, GRAPHICS[phase]);
            self.game.set_sprite_scratch_a(slot, phase as u8 + 1);
        } else {
            self.game.set_sprite_state(slot, 0);
        }
    }

    pub fn sprite_spawn_dust_cloud(&mut self, slot: usize) -> i32 {
        let Some((spawned, mut info)) =
            self.runtime.sprite_spawn_dynamically(self.game, slot, 0xf2)
        else {
            return -1;
        };
        info.r2_y = info
            .r2_y
            .wrapping_add(u16::from(crate::misc::get_random_number(self.game) & 15));
        let x_offset = i16::from(crate::misc::get_random_number(self.game) & 15) - 8;
        info.r0_x = info.r0_x.wrapping_add(x_offset as u16);
        self.set_spawned_coordinates(spawned, &info);
        self.game.set_sprite_subtype2(spawned, 1);
        spawned as i32
    }

    pub fn medallion_tablet_main(&mut self, slot: usize) {
        self.runtime.medallion_tablet_draw(self.game, slot);
        if self.body().sprite_return_if_inactive(slot) {
            return;
        }
        self.game.hero_mut().item_pose &= !0x20;
        self.game.set_sprite_scratch_a(slot, 0);
        if self.body().sprite_check_damage_to_link_same_layer(slot) {
            self.body().sprite_nullify_hookshot_drag();
            self.game.hero_mut().gait = 0;
            self.runtime.sprite_repel_dash(self.game);
            self.game
                .set_sprite_scratch_a(slot, self.game.sprite(slot).scratch_a().wrapping_add(1));
        }
        if self.body().sprite_check_if_link_is_busy() {
            return;
        }
        match self.game.sprite(slot).ai_state() {
            0 => {
                if self.game.area().number.to_le_bytes()[0] != 3 {
                    self.bombos_tablet(slot);
                } else {
                    self.ether_tablet(slot);
                }
            }
            1 => {
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.set_sprite_ai_state(
                        slot,
                        self.game.sprite(slot).ai_state().wrapping_add(1),
                    );
                    self.game.set_sprite_main_delay(slot, 128);
                }
            }
            2 => {
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(
                        slot,
                        self.game.sprite(slot).ai_state().wrapping_add(1),
                    );
                    self.game.set_sprite_main_delay(slot, 240);
                } else {
                    if matches!(delay, 0x20 | 0x40 | 0x60) {
                        self.game.set_sprite_graphics(
                            slot,
                            self.game.sprite(slot).graphics().wrapping_add(1),
                        );
                    }
                    if self.game.scene().frame & 7 == 0 {
                        let _ = self.sprite_spawn_dust_cloud(slot);
                    }
                }
            }
            3 => self.game.set_sprite_graphics(slot, 4),
            _ => {}
        }
    }

    pub fn bombos_tablet(&mut self, slot: usize) {
        self.medallion_tablet_interaction(slot, [0x10d, 0x10f], false);
    }

    pub fn ether_tablet(&mut self, slot: usize) {
        self.medallion_tablet_interaction(slot, [0x10d, 0x10e], true);
    }

    pub(super) fn medallion_tablet_interaction(
        &mut self,
        slot: usize,
        messages: [u16; 2],
        ether: bool,
    ) {
        if self.game.hero().facing != 0 || self.body().sprite_direction_to_face_link(slot).0 != 2 {
            return;
        }
        let too_high = if ether {
            self.game.sprite(slot).y_low().wrapping_add(16) < self.game.hero().y as u8
        } else {
            self.game.cast().y.wrapping_add(16) < self.game.hero().y
        };
        if too_high || (self.game.buttons().pressed & 0x80 != 0 && self.game.pack().sword == 2) {
            return;
        }
        let use_book = self.game.menu().item == 15 && self.game.buttons().pressed & 0x40 != 0;
        let action = usize::from(use_book);
        if !use_book && self.game.buttons().pressed_more & 0x80 == 0 {
            return;
        }
        if use_book {
            self.game.hero_mut().action_step = 0;
            self.game.hero_mut().item_pose = 32;
            self.game.sounds_mut().effect_a = 0;
            let sword = self.game.pack().sword;
            if sword as i8 >= 0 && sword >= 2 {
                self.game
                    .set_sprite_ai_state(slot, self.game.sprite(slot).ai_state().wrapping_add(1));
                if ether {
                    self.runtime.ether_tablet_start_cutscene(self.game);
                } else {
                    self.runtime.bombos_tablet_start_cutscene(self.game);
                }
                self.game.set_sprite_main_delay(slot, 64);
            }
        }
        self.body()
            .sprite_show_message_unconditional(messages[action]);
    }
}
