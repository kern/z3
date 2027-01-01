//! The map of the world, and travelling by bird.

use super::*;

impl<R: MessagingRuntime> Messaging<'_, '_, '_, '_, R> {
    pub fn overworld_map(&mut self) {
        match self.game.area().load_step {
            0 => self.world_map_fade_out(),
            1 => self.runtime.world_map_load_light(self.game),
            2 => self.runtime.world_map_load_dark(self.game),
            3 => self.runtime.world_map_load_sprite_gfx(self.game),
            4 => self.world_map_brighten(),
            5 => self.world_map_player_control(),
            6 => self.runtime.world_map_restore_gfx(self.game),
            7 => self.runtime.world_map_exit(self.game),
            _ => {}
        }
    }
    pub fn world_map_fade_out(&mut self) {
        let brightness = self.game.display().brightness.wrapping_sub(1);
        self.game.display_mut().brightness = brightness;
        if brightness != 0 {
            return;
        }
        self.game.returns_mut().covered.raster_effects = self.game.display().raster_effects;
        self.runtime.enable_force_blank(self.game);
        self.game.display_mut().mosaic = 3;
        self.game.area_mut().load_step = 1;
        self.game
            .set_u16(at::MAPBAK_TM, self.game.get_u16(at::VISIBLE_LAYERS));
        self.game.cover_view();
        self.game.returns_mut().covered.blend = self.game.get_u16(at::BLEND_CONTROL);
        self.game.drawing_mut().hero_picture = 0x1fc;
        if self.game.area().number.to_le_bytes()[0] < 0x80 {
            self.game.returns_mut().from_special_area.y = self.game.hero().y;
            self.game.returns_mut().from_special_area.x = self.game.hero().x;
        }
        if self.game.quest().is_raining(self.game.memory()) {
            self.game.display_mut().blend_control = 0x80;
            self.game.display_mut().blend_mode = 0x61;
        }
        self.game.sounds_mut().effect_b = 16;
        self.game.sounds_mut().ambient = 5;
        self.game.sounds_mut().song = 0xf2;
        self.game.display_mut().layer_mode = 7;
    }
    pub fn world_map_brighten(&mut self) {
        let a = self.game.display().brightness.wrapping_add(1);
        self.game.display_mut().brightness = a;
        if a == 15 {
            self.game.area_mut().load_step = self.game.area().load_step + 1
        }
    }
    pub fn did_press_button_for_map(&self) -> bool {
        if self.game.status().item_x != 0 {
            self.game.buttons().pressed & 0x20 != 0
        } else {
            self.game.buttons().pressed_more & 0x40 != 0
        }
    }
    pub fn world_map_player_control(&mut self) {
        if self.game.maps().zoom & 0x80 != 0 {
            self.game.maps_mut().zoom &= !0x80;
            self.overworld_map_setup_raster();
        }
        if self.game.maps().zoom == 0 && self.did_press_button_for_map() {
            self.game.area_mut().load_step = 6;
            return;
        }
        let wait = self.game.room().object_width.to_le_bytes()[0];
        if wait != 0 {
            at::put_low(wait - 1, &mut self.game.room_mut().object_width)
        } else if self.game.buttons().pressed_more & 0x30 != 0 || self.did_press_button_for_map() {
            self.game.sounds_mut().effect_b = 36;
            at::put_low(8, &mut self.game.room_mut().object_width);
            let zoom = usize::from(self.game.maps().zoom ^ 1);
            self.game.maps_mut().zoom = zoom as u8 | 0x80;
            self.game.maps_mut().zoom_timer = [33, 12][zoom];
            if zoom == 1 {
                let y = ((self.game.returns().from_special_area.y >> 4).wrapping_sub(0x48)) & !1;
                self.game.camera_mut().front_y = y;
                self.game.maps_mut().center_y = y.wrapping_add(0x100);
                let x = (self.game.returns().from_special_area.x >> 4).wrapping_sub(0x80) as i16;
                let scaled = ((5 * x.unsigned_abs()) >> 1) as i16;
                let x = (if x < 0 { -scaled } else { scaled } as u16).wrapping_add(0x80) & !1;
                self.game.camera_mut().front_x = x;
            } else {
                self.game.camera_mut().front_y = 200;
                self.game.maps_mut().center_y = 456;
                self.game.camera_mut().front_x = 128;
            }
        }
        if self.game.maps().zoom != 0 {
            let k = usize::from((self.game.buttons().held & 12) >> 1);
            let cur = self.game.camera().front_y.cast_signed();
            if cur != MAP_SCROLL_TARGET[k] {
                self.game.camera_mut().front_y =
                    (cur.wrapping_add(MAP_SCROLL_STEP[k])).cast_unsigned();
                self.game.maps_mut().center_y = self.game.camera().front_y.wrapping_add(0x100);
            }
            let k = usize::from((self.game.buttons().held & 3) * 2 + 1);
            let cur = self.game.camera().front_x.cast_signed();
            if cur != MAP_SCROLL_TARGET[k] {
                self.game.camera_mut().front_x =
                    (cur.wrapping_add(MAP_SCROLL_STEP[k])).cast_unsigned();
            }
        }
        self.world_map_handle_sprites();
    }

    pub(super) fn world_map_cel_coordinates(&self) -> Option<(u16, u16)> {
        let world_y = self.game.returns().from_special_area.y;
        let world_x = self.game.returns().from_special_area.x;
        if self.game.maps().zoom == 0 {
            let index = -(i32::from(world_y >> 4))
                + i32::from(self.game.maps().center_y)
                + i32::from((world_y >> 3) & 1)
                - 0xc0;
            let projection = OVERWORLD_MAP_PROJECTION[index as usize];
            let y = ((13 * u16::from(projection)) >> 4) as u8;
            let mut distance = (world_x >> 4) as u8;
            let left = distance < 0x80;
            distance = distance.wrapping_sub(0x80);
            if distance & 0x80 != 0 {
                distance = !distance;
            }
            let scale = ((u16::from(if y < 224 { y } else { 0 }) * 0x54) >> 8) as u8 + 0xb2;
            let delta = ((u16::from(distance) * u16::from(scale)) >> 8) as u8;
            let projected_x = if left {
                0x80u8.wrapping_sub(delta)
            } else {
                delta.wrapping_add(0x80)
            };
            Some((
                u16::from(projected_x)
                    .wrapping_sub(self.game.camera().front_x)
                    .wrapping_add(0x80),
                u16::from(y.wrapping_add(12)),
            ))
        } else {
            let vertical = 0u16
                .wrapping_sub(world_y >> 4)
                .wrapping_add(self.game.maps().center_y)
                .wrapping_sub(0x80);
            if vertical >= 0x100 {
                return None;
            }
            let projection_index = (vertical * 37) >> 4;
            if projection_index >= 333 {
                return None;
            }
            let y = OVERWORLD_MAP_PROJECTION[usize::from(projection_index)];
            let mut distance = world_x.wrapping_sub(0x7f8);
            let left = world_x < 0x7f8;
            if distance & 0x8000 != 0 {
                distance = distance.wrapping_neg();
            }
            let scale = ((u16::from(if y < 226 { y } else { 0 }) * 84) >> 8) as u8 + 178;
            let projected = (u16::from(distance as u8) * u16::from(scale)) >> 8;
            let projected = u16::from((distance >> 8) as u8) * u16::from(scale) + projected;
            let map_x = if left {
                0x800u16.wrapping_sub(projected)
            } else {
                projected.wrapping_add(0x800)
            };
            let left = map_x < 0x800;
            let distance = if left {
                0x800u16.wrapping_sub(map_x)
            } else {
                map_x.wrapping_sub(0x800)
            };
            let projected = (u16::from(distance as u8) * 45) >> 8;
            let projected = (distance >> 8) * 45 + projected;
            let x = if left {
                0x80u16.wrapping_sub(projected)
            } else {
                projected.wrapping_add(0x80)
            }
            .wrapping_sub(self.game.camera().front_x);
            let extension = self.game.side_reach(0x48);
            if x.wrapping_add(0x80 + extension) >= 0x100 + extension * 2 {
                return None;
            }
            Some((x.wrapping_add(0x81), u16::from(y) + 16))
        }
    }

    pub fn flute_menu(&mut self) {
        match self.game.area().load_step {
            0 => self.world_map_fade_out(),
            1 => {
                self.game.maps_mut().mark_step[0] = 0;
                self.runtime.world_map_load_light(self.game)
            }
            2 => self.runtime.world_map_load_sprite_gfx(self.game),
            3 => self.world_map_brighten(),
            4 => {
                at::put_low(0x10, &mut self.game.sequence_mut().counter);
                self.game.area_mut().load_step = 5
            }
            5 => self.flute_handle_selection(),
            6 => self.runtime.world_map_restore_gfx(self.game),
            7 => self.runtime.flute_load_selected_screen(self.game),
            8 => self.runtime.flute_load_overlay(self.game),
            9 => {
                let a = self.game.display().brightness + 1;
                self.game.display_mut().brightness = a;
                if a == 15 {
                    self.bird_travel_finish_doit();
                } else {
                    self.runtime.flute_sprite_main(self.game)
                }
            }
            _ => {}
        }
    }
    pub fn flute_handle_selection(&mut self) {
        const BIRD_CHAR: [u8; 8] = [0x7f, 0x79, 0x6c, 0x6d, 0x6e, 0x6f, 0x7c, 0x7d];
        let timer = self.game.sequence().counter.to_le_bytes()[0];
        if timer == 0 && (self.game.buttons().held_more | self.game.buttons().held) & 0xc0 != 0 {
            self.game.area_mut().load_step = 6;
            return;
        }
        if timer != 0 {
            at::put_low(timer - 1, &mut self.game.sequence_mut().counter)
        }
        let mut choice = self.game.maps().mark_step[0];
        if self.game.buttons().pressed & 10 != 0 {
            choice = choice.wrapping_sub(1);
            self.game.sounds_mut().effect_b = 32
        }
        if self.game.buttons().pressed & 5 != 0 {
            choice = choice.wrapping_add(1);
            self.game.sounds_mut().effect_b = 32
        }
        self.game.maps_mut().mark_step[0] = choice & 7;
        if self.game.scene().frame & 0x10 != 0
            && let Some((x, y)) = self.world_map_cel_coordinates()
        {
            self.world_map_add_sprite(16, 2, 0x3e, 0, x.wrapping_sub(4), y.wrapping_sub(4));
        }
        let saved_x = self.game.returns().from_special_area.x;
        let saved_y = self.game.returns().from_special_area.y;
        let birds = self.game.quest().travel_destinations();
        for i in 0..8 {
            self.game.maps_mut().set_mark(i, (birds[i].x, birds[i].y));
            self.game.returns_mut().from_special_area.x = birds[i].x;
            self.game.returns_mut().from_special_area.y = birds[i].y;
            if let Some((x, y)) = self.world_map_cel_coordinates() {
                let flags = if i == usize::from(choice & 7) {
                    0x30 + (self.game.scene().frame & 6)
                } else {
                    0x32
                };
                self.world_map_add_sprite(i, 0, flags, BIRD_CHAR[i], x, y);
            }
        }
        self.game.returns_mut().from_special_area.x = saved_x;
        self.game.returns_mut().from_special_area.y = saved_y;
    }

    pub fn world_map_add_sprite(
        &mut self,
        sprite: usize,
        mut big: u8,
        mut flags: u8,
        mut ch: u8,
        mut x: u16,
        mut y: u16,
    ) {
        if self.game.scene().frame & 0x10 == 0 && ch == 100 {
            assert!(sprite >= 8);
            ch = OVERWORLD_MAP_CHARS[sprite - 8];
            flags = 0x32;
            big = 0;
        } else {
            x = x.wrapping_sub(4);
            y = y.wrapping_sub(4);
        }
        if self.game.settings().features & 1 != 0 {
            big |= (x >> 8) as u8 & 1;
        }
        crate::drawing::cel::set_plain(self.game, sprite, x as u8, y as u8, ch, flags, big);
    }
    pub fn overworld_map_setup_raster(&mut self) {
        let zoomed = self.game.maps().zoom != 0;
        self.runtime.overworld_map_setup_raster(self.game, zoomed);
    }
    pub fn get_light_overworld_tilemap(&self) -> Option<&[u8]> {
        Some(self.assets.light_overworld_tilemap)
    }
    pub fn transfer_map_characters(&mut self) {
        self.runtime.transfer_map_characters(self.game);
    }

    pub fn module0e_0a_flute_menu(&mut self) {
        self.flute_menu();
    }
    pub fn flute_menu_handle_selection(&mut self) {
        self.flute_handle_selection();
    }
    pub fn flute_menu_load_selected_screen(&mut self) {
        self.runtime.flute_load_selected_screen(self.game);
    }
    pub fn overworld_load_overlay_and_map(&mut self) {
        self.runtime.flute_load_overlay(self.game);
    }
    pub fn flute_menu_fade_in_and_quack(&mut self) {
        let value = self.game.display().brightness.wrapping_add(1);
        self.game.display_mut().brightness = value;
        if value == 15 {
            self.bird_travel_finish_doit();
        } else {
            self.runtime.flute_sprite_main(self.game);
        }
    }
    pub fn bird_travel_finish_doit(&mut self) {
        self.game.area_mut().load_step = 0;
        self.game.scene_mut().substep = 0;
        self.game.scene_mut().module = self.game.scene().interrupted;
        self.game.scene_mut().step = 0;
        self.game.display_mut().raster_effects = self.game.returns().covered.raster_effects;
        self.runtime.flute_finish(self.game);
    }
    pub fn messaging_overworld_map(&mut self) {
        self.overworld_map();
    }
    pub fn world_map_load_light_world_map(&mut self) {
        self.runtime.world_map_load_light(self.game);
    }
    pub fn world_map_load_dark_world_map(&mut self) {
        self.runtime.world_map_load_dark(self.game);
    }
    pub fn world_map_restore_graphics(&mut self) {
        self.runtime.world_map_restore_gfx(self.game);
    }
    pub fn attract_set_up_conclusion_raster(&mut self) {
        self.runtime.overworld_map_setup_raster(self.game, false);
        self.game.display_mut().raster_effects = 0x80;
        self.game.display_mut().layer_mode = 9;
        self.game.display_mut().hold_updates = 0;
    }
    pub fn world_map_exit_map(&mut self) {
        self.runtime.world_map_exit(self.game);
    }
    pub fn world_map_set_up_raster(&mut self) {
        self.overworld_map_setup_raster();
    }
    pub fn world_map_fill_tilemap_with_ef(&mut self) {
        self.runtime.transfer_map_characters(self.game);
    }
    pub fn world_map_handle_sprites(&mut self) {
        let frame = self.game.scene().frame;
        if frame & 0x10 != 0
            && let Some((x, y)) = self.world_map_cel_coordinates()
        {
            self.world_map_add_sprite(0, 2, 0x3e, 0, x.wrapping_sub(4), y.wrapping_sub(4));
        }
        let saved_y = self.game.returns().from_special_area.y;
        let saved_x = self.game.returns().from_special_area.x;
        let portal = self.game.maps().mark(Maps::PORTAL);
        if self.game.area().number.to_le_bytes()[0] < 0x40 && portal != (0, 0) {
            if frame == 0 {
                at::count(&mut self.game.maps_mut().mark_step[Maps::PORTAL]);
            }
            let shown = &mut self.game.returns_mut().from_special_area;
            (shown.x, shown.y) = portal;
            if let Some((x, y)) = self.world_map_cel_coordinates() {
                const BIRD_FLAGS: [u8; 4] = [0x34, 0x74, 0xf4, 0xb4];
                self.world_map_add_sprite(
                    15,
                    2,
                    BIRD_FLAGS[usize::from(frame >> 1 & 3)],
                    0x6a,
                    x,
                    y,
                );
            }
        }
        let quest = self.game.quest();
        let second_world = self.game.cast().in_second_world & 1 != 0;
        for icon in 0..7 {
            let Some(MapIcon { x, mut y, look }) =
                quest.map_icon(self.game.memory(), icon, second_world)
            else {
                continue;
            };
            let character = (look >> 8) as u8;
            let mut x = x;
            if character != 0 {
                if character != 100 && frame & 0x10 != 0 {
                    continue;
                }
                x = x.wrapping_sub(4);
                y = y.wrapping_sub(4);
            }
            self.game.returns_mut().from_special_area.x = x;
            self.game.returns_mut().from_special_area.y = y;
            if let Some((x, y)) = self.world_map_cel_coordinates() {
                let (big, flags, character) = if character == 0 {
                    (
                        0,
                        0x32,
                        [0x68, 0x69, 0x78, 0x69][usize::from(frame >> 3 & 3)],
                    )
                } else {
                    (2, look as u8, character)
                };
                self.world_map_add_sprite(14 - icon, big, flags, character, x, y);
            }
        }
        self.game.returns_mut().from_special_area.x = saved_x;
        self.game.returns_mut().from_special_area.y = saved_y;
    }
    pub fn world_map_calculate_cel_coordinates(&mut self) -> bool {
        if let Some((x, y)) = self.world_map_cel_coordinates() {
            self.game.work_mut().first = x;
            self.game.work_mut().second = y;
            true
        } else {
            false
        }
    }
}
