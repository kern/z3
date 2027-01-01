//! Concrete cross-translation-unit routing for the native gameplay service.
//!
//! These implementations are the shared production surface for both the native
//! host and the direct parity verifier. Keeping the routing on
//! `NativeGameServices` ensures that verification exercises the same callback
//! composition as the shipped runtime.

use crate::scenes::QuestScenes;
use crate::{
    characters::sprite::{Sprite, SpriteHitBox, SpriteHooks, SpriteSpawnInfo},
    effects::ancilla::{AncillaHitBox, AncillaRuntime},
    game::Game,
    hero::player::PlayerRuntime,
    turn::integration::NativeGameServices,
};

pub fn with_gfx<Q: QuestScenes>(
    services: &mut NativeGameServices<'_, Q>,
    game: &mut Game<'_>,
    action: impl FnOnce(
        &mut crate::drawing::load_gfx::GraphicsCpu<
            '_,
            crate::content::assets::RuntimeAssets<'_>,
            NativeGameServices<'_, Q>,
        >,
    ),
) {
    services.with_load_gfx(game, action);
}

pub fn with_dungeon<Q: QuestScenes>(
    services: &mut NativeGameServices<'_, Q>,
    game: &mut Game<'_>,
    action: impl FnOnce(&mut crate::rooms::dungeon::Dungeon<'_, '_, NativeGameServices<'_, Q>>),
) {
    let mut dungeon = crate::rooms::dungeon::Dungeon {
        game: Game::new(game.bytes_mut()),
        hooks: services,
    };
    action(&mut dungeon);
}

impl<Q: QuestScenes> crate::hero::tile_detect::TileDetectHooks for NativeGameServices<'_, Q> {
    fn map16_to_map8(&self, index: usize) -> u16 {
        crate::overworld::OverworldAssets::map16_to_map8(self.assets)[index]
    }

    fn map8_to_tile_attr(&self, index: usize) -> u8 {
        crate::overworld::OverworldAssets::map8_tile_attributes(self.assets)[index]
    }

    fn ancilla_x(&self, game: &Game<'_>, index: usize) -> u16 {
        u16::from(game.ancilla(index).x_low()) | (u16::from(game.ancilla(index).x_high()) << 8)
    }

    fn ancilla_y(&self, game: &Game<'_>, index: usize) -> u16 {
        u16::from(game.ancilla(index).y_low()) | (u16::from(game.ancilla(index).y_high()) << 8)
    }
}

// These are the concrete production cross-bank routes. The seam inventory test
// below guards against accidentally inheriting a default callback when these
// runtime traits evolve.
use crate::characters::DeathStart;

impl<Q: QuestScenes> SpriteHooks for NativeGameServices<'_, Q> {
    fn run_scene_garnish(&mut self, game: &mut Game<'_>, slot: usize, effect: u8) {
        Q::run_garnish(self, game, slot, effect);
    }
    fn load_sprite_properties(&mut self, game: &mut Game<'_>, slot: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_prep_load_properties(slot);
    }
    fn prepare_sprite(&mut self, game: &mut Game<'_>, slot: usize, kind: u8) {
        Q::prepare_sprite(self, game, slot, kind);
    }
    fn run_sprite(&mut self, game: &mut Game<'_>, slot: usize, kind: u8) {
        Q::run_sprite(self, game, slot, kind);
    }
    fn uncover_sprite(&mut self, game: &mut Game<'_>, slot: usize, kind: u8) -> bool {
        Q::uncover_sprite(self, game, slot, kind)
    }
    fn begin_sprite_death(&mut self, game: &mut Game<'_>, slot: usize, kind: u8) -> DeathStart {
        Q::begin_sprite_death(self, game, slot, kind)
    }
    fn finish_sprite_death(&mut self, game: &mut Game<'_>, slot: usize, kind: u8) -> bool {
        Q::finish_sprite_death(self, game, slot, kind)
    }
    fn garnish_alloc_limit(&mut self, game: &mut Game<'_>, limit: usize) -> Option<usize> {
        usize::try_from(game.garnish_find_free(limit as i32)).ok()
    }

    fn random_u8(&mut self, game: &mut Game<'_>) -> u8 {
        crate::turn::misc::get_random_number(game)
    }

    fn ancilla_spawn_falling_prize(&mut self, game: &mut Game<'_>, item: u8) -> i32 {
        crate::effects::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .add_falling_prize(0x29, item, 4)
        .map_or(-1, |slot| slot as i32)
    }

    fn tile_attribute(&mut self, game: &mut Game<'_>, _: u8, x: &mut u16, y: u16) -> u8 {
        crate::hero::tile_detect::overworld_tile_attribute(game, self, *x, y)
    }

    fn handle_indoor_camera_and_doors(&mut self, game: &mut Game<'_>) {
        crate::hero::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .handle_indoor_camera_and_doors();
    }

    fn link_cancel_dash(&mut self, game: &mut Game<'_>) {
        crate::characters::sprite_effects::cancel_dash(game);
    }

    fn enhanced_features0(&self) -> u32 {
        self.enhanced_features0
    }

    fn sprite_prep_small_key(&mut self, game: &mut Game<'_>, slot: usize) {
        crate::characters::sprite_effects::prepare_small_key(game, slot);
    }

    fn throwable_scenery_flags(&self, kind: u8) -> u8 {
        crate::characters::sprite_effects::THROWABLE_SCENERY_FLAGS[usize::from(kind)]
    }

    fn link_calculate_sfx_pan(&self, game: &Game<'_>) -> u8 {
        crate::turn::misc::link_calculate_sfx_pan(game)
    }

    fn sprite_sfx2_with_pan(&mut self, game: &mut Game<'_>, slot: usize, sfx: u8) {
        crate::turn::misc::sprite_sfx2_with_pan(game, self, slot, sfx);
    }

    fn sprite_sfx3_with_pan(&mut self, game: &mut Game<'_>, slot: usize, sfx: u8) {
        crate::turn::misc::sprite_sfx3_with_pan(game, self, slot, sfx);
    }

    fn link_receive_item(&mut self, game: &mut Game<'_>, item: u8, method: u8) {
        game.hero_mut().receipt_method = method;
        crate::hero::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .link_receive_item(item, -1);
    }

    fn palette_load_shield(&mut self, game: &mut Game<'_>) {
        with_gfx(self, game, |gfx| gfx.palette_load_shield());
    }

    fn sprite_transmute_to_bomb(&mut self, game: &mut Game<'_>, slot: usize) {
        crate::characters::sprite_effects::turn_into_bomb(game, slot);
    }

    fn sprite_draw_water_ripple(&mut self, game: &mut Game<'_>, slot: usize) {
        Sprite::new(game.bytes_mut(), self).draw_water_ripple(slot);
    }

    fn dungeon_update_tilemap_with_common_tile(
        &mut self,
        game: &mut Game<'_>,
        x: u16,
        y: u16,
        tile: u8,
    ) {
        with_dungeon(self, game, |dungeon| {
            dungeon.dungeon_update_tile_map_with_common_tile(x, y, tile);
        });
    }

    fn overworld_sprite_data(&self, game: &Game<'_>, area: u16) -> &[u8] {
        let stage = game.quest().overworld_sprite_stage(game.memory());
        let offset = usize::from(self.assets.words(159)[usize::from(area) + stage * 144]);
        &self.assets.bytes(160)[offset..]
    }

    fn dungeon_sprite_data(&self, room: u16) -> &[u8] {
        let offset = usize::from(self.assets.words(59)[usize::from(room)]);
        &self.assets.bytes(58)[offset..]
    }

    fn sprite_prep_big_key_load_graphics(&mut self, game: &mut Game<'_>, slot: usize) {
        with_gfx(self, game, |gfx| {
            gfx.decode_animated_sprite_tile_variable(0x22)
        });
        crate::characters::sprite_effects::prepare_key(game, slot);
    }

    fn sprite_prep_key_set_item_drop(&mut self, game: &mut Game<'_>, slot: usize) {
        crate::characters::sprite_effects::prepare_key(game, slot);
    }

    fn throwable_scenery_scatter_into_debris(&mut self, game: &mut Game<'_>, slot: usize) {
        Sprite::new(game.bytes_mut(), self).scatter_scenery(slot);
    }

    fn flame_draw(&mut self, game: &mut Game<'_>, slot: usize) {
        Sprite::new(game.bytes_mut(), self).draw_flame(slot);
    }

    fn prepare_dungeon_exit_from_boss_fight(&mut self, game: &mut Game<'_>) {
        with_dungeon(self, game, |dungeon| {
            dungeon.prepare_dungeon_exit_from_boss_fight();
        });
    }

    fn sprite_spawn_poof_garnish(&mut self, game: &mut Game<'_>, slot: usize) {
        crate::characters::sprite_effects::spawn_poof(game, slot);
    }

    fn handle_screen_flash(&mut self, game: &mut Game<'_>) {
        with_gfx(self, game, |gfx| gfx.handle_screen_flash());
    }

    fn follower_main(&mut self, game: &mut Game<'_>) {
        Q::run_follower(self, game);
    }

    fn ancilla_main(&mut self, game: &mut Game<'_>) {
        crate::effects::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .main();
    }

    fn overlord_main(&mut self, game: &mut Game<'_>) {
        Q::run_overlords(self, game);
    }
}

impl<Q: QuestScenes> AncillaRuntime for NativeGameServices<'_, Q> {
    fn arrow_landed(&mut self, game: &mut Game<'_>, character: Option<usize>) {
        Q::arrow_landed(self, game, character);
    }
    fn burn_scenery(&mut self, game: &mut Game<'_>, tile: u8) {
        Q::burn_scenery(self, game, tile);
    }
    fn run_scene_ancilla(&mut self, game: &mut Game<'_>, slot: usize, kind: u8) {
        Q::run_ancilla(self, game, slot, kind);
    }
    fn animate_receipt(&mut self, game: &mut Game<'_>, slot: usize, item: u8) -> bool {
        Q::animate_receipt(self, game, slot, item)
    }
    fn allocate_cel(&mut self, game: &mut Game<'_>, k: usize, size: u8) -> u8 {
        let sorted = game.drawing().sorts != 0;
        let floor = game.ancilla(k).floor();
        let mut sprite = Sprite::new(game.bytes_mut(), self);
        if sorted {
            if floor != 0 {
                sprite.cel_allocate_from_region_f(size)
            } else {
                sprite.cel_allocate_from_region_d(size)
            }
        } else {
            sprite.cel_allocate_from_region_a(size)
        }
    }

    fn hud_refresh_icon(&mut self, game: &mut Game<'_>) {
        crate::menus::hud::Hud {
            game,
            runtime: self,
        }
        .refresh_icon();
    }

    fn load_gear_palettes_bunny(&mut self, game: &mut Game<'_>) {
        with_gfx(self, game, |gfx| gfx.load_gear_palettes_bunny());
    }

    fn palette_load_sprite_environment_dungeon(&mut self, game: &mut Game<'_>) {
        with_gfx(self, game, |gfx| {
            gfx.palette_load_sprite_environment_dungeon()
        });
    }

    fn load_actual_gear_palettes(&mut self, game: &mut Game<'_>) {
        with_gfx(self, game, |gfx| gfx.load_actual_gear_palettes());
    }

    fn terminate_sparkle_objects(&mut self, game: &mut Game<'_>) {
        for slot in 0..5 {
            if matches!(
                game.ancilla(slot).kind(),
                0x2a | 0x2b | 0x30 | 0x31 | 0x18 | 0x19 | 0x0c
            ) {
                game.set_ancilla_kind(slot, 0);
            }
        }
    }

    fn link_receive_item(&mut self, game: &mut Game<'_>, item: u8) {
        crate::hero::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .link_receive_item(item, 0);
    }

    fn follower_initialize(&mut self, game: &mut Game<'_>) {
        Q::prepare_follower(self, game);
    }

    fn link_reset_properties_a(&mut self, game: &mut Game<'_>) {
        crate::hero::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .link_reset_properties_a();
    }

    fn palette_load_link_armor_and_gloves(&mut self, game: &mut Game<'_>) {
        with_gfx(self, game, |gfx| gfx.palette_load_link_armor_and_gloves());
    }

    fn prepare_dungeon_exit_from_boss_fight(&mut self, game: &mut Game<'_>) {
        crate::rooms::dungeon::Dungeon::new(game.bytes_mut(), self)
            .prepare_dungeon_exit_from_boss_fight();
    }

    fn main_show_text_message(&mut self, game: &mut Game<'_>) {
        crate::turn::misc::main_show_text_message(game);
    }

    fn write_to_4bpp_buffer(&mut self, game: &mut Game<'_>, tile: u8) {
        with_gfx(self, game, |gfx| gfx.write_unpacked_pictures(tile));
    }

    fn decode_animated_sprite_tile(&mut self, game: &mut Game<'_>, graphics: u8) {
        with_gfx(self, game, |gfx| {
            gfx.decode_animated_sprite_tile_variable(graphics)
        });
    }

    fn decode_animated_sprite_tile_variable(&mut self, game: &mut Game<'_>, tile: u8) {
        with_gfx(self, game, |gfx| {
            gfx.decode_animated_sprite_tile_variable(tile)
        });
    }

    fn player_tile_detect_nearby(&mut self, game: &mut Game<'_>) {
        crate::hero::tile_detect::detect_nearby(game, self);
    }

    fn overworld_change_landmark(&mut self, game: &mut Game<'_>) {
        Q::change_landmark(self, game);
    }

    fn palette_restore_bg_and_hud(&mut self, game: &mut Game<'_>) {
        with_gfx(self, game, |gfx| gfx.palette_restore_bg_and_hud());
    }

    fn palette_electro_themed_gear(&mut self, game: &mut Game<'_>) {
        with_gfx(self, game, |gfx| gfx.palette_electro_themed_gear());
    }

    fn filter_majorly_whiten_bg(&mut self, game: &mut Game<'_>) {
        with_gfx(self, game, |gfx| gfx.filter_majorly_whiten_bg());
    }

    fn palette_restore_bg_from_flash(&mut self, game: &mut Game<'_>) {
        with_gfx(self, game, |gfx| gfx.palette_restore_bg_from_flash());
    }

    fn sprite_project_speed_towards_link(
        &mut self,
        game: &mut Game<'_>,
        sprite: usize,
        velocity: u8,
    ) -> crate::effects::ancilla::ProjectSpeed {
        let value =
            Sprite::new(game.bytes_mut(), self).sprite_project_speed_towards_link(sprite, velocity);
        crate::effects::ancilla::ProjectSpeed {
            x: value.x,
            y: value.y,
            xdiff: value.xdiff,
            ydiff: value.ydiff,
        }
    }

    fn sprite_project_speed_towards_location(
        &mut self,
        game: &mut Game<'_>,
        sprite: usize,
        x: u16,
        y: u16,
        velocity: u8,
    ) -> crate::effects::ancilla::ProjectSpeed {
        let value = Sprite::new(game.bytes_mut(), self)
            .sprite_project_speed_towards_location(sprite, x, y, velocity);
        crate::effects::ancilla::ProjectSpeed {
            x: value.x,
            y: value.y,
            xdiff: value.xdiff,
            ydiff: value.ydiff,
        }
    }

    fn sprite_hitbox_overlaps(
        &mut self,
        game: &mut Game<'_>,
        sprite: usize,
        ancilla: AncillaHitBox,
    ) -> bool {
        let mut hitbox = SpriteHitBox {
            r0_xlo: ancilla.x as u8,
            r8_xhi: (ancilla.x >> 8) as u8,
            r1_ylo: ancilla.y as u8,
            r9_yhi: (ancilla.y >> 8) as u8,
            r2: ancilla.width,
            r3: ancilla.height,
            ..SpriteHitBox::default()
        };
        let sprites = Sprite::new(game.bytes_mut(), self);
        sprites.sprite_setup_hit_box(sprite, &mut hitbox);
        Sprite::<Self>::check_if_hit_boxes_overlap(&hitbox)
    }

    fn sprite_create_deflected_arrow(&mut self, game: &mut Game<'_>, ancilla: usize) {
        game.set_ancilla_kind(ancilla, 0);
        let mut info = SpriteSpawnInfo::default();
        let slot = Sprite::new(game.bytes_mut(), self).sprite_spawn_dynamically(
            ancilla,
            crate::characters::props::STUCK_ARROW,
            &mut info,
        );
        if slot < 0 {
            return;
        }
        let slot = slot as usize;
        let effect = game.ancilla(ancilla);
        let x = u16::from_le_bytes([effect.x_low(), effect.x_high()]);
        let y = u16::from_le_bytes([effect.y_low(), effect.y_high()]);
        let (velocity_x, velocity_y) = (effect.x_velocity(), effect.y_velocity());
        let mut character = game.sprite_mut(slot);
        character.set_x(x);
        character.set_y(y);
        character.set_velocity_x(velocity_x);
        character.set_velocity_y(velocity_y);
        game.set_sprite_state(slot, 6);
        game.set_sprite_main_delay(slot, 31);
        game.set_sprite_floor(slot, game.hero().layer);
        Sprite::new(game.bytes_mut(), self).sprite_place_weapon_tink(slot);
    }

    fn check_damage_to_sprite_preset(&mut self, game: &mut Game<'_>, sprite: usize, damage: u8) {
        Sprite::new(game.bytes_mut(), self).ancilla_check_damage_to_sprite_preset(sprite, damage);
    }

    fn refund_magic(&mut self, game: &mut Game<'_>, amount: u8) {
        crate::hero::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .refund_magic(amount);
    }

    fn dungeon_light_torch(&mut self, game: &mut Game<'_>) {
        crate::turn::misc::dungeon_light_torch(game, self);
    }

    fn check_ability_to_swim(&mut self, game: &mut Game<'_>) {
        crate::hero::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .check_ability_to_swim();
    }

    fn bomb_check_for_destructibles(
        &mut self,
        game: &mut Game<'_>,
        x: u16,
        y: u16,
        ancilla: usize,
    ) {
        crate::rooms::dungeon::Dungeon::new(game.bytes_mut(), self).bomb_check_for_destructibles(
            x,
            y,
            ancilla as u8,
        );
    }

    fn generated_bombos_position(&mut self, frame: u8) -> u8 {
        self.assets.bytes(72)[usize::from(frame)]
    }

    fn generated_wish_pond_item(&mut self, item: u8) -> u8 {
        self.assets.bytes(71)[usize::from(item)]
    }

    fn sprite_spawn_poof_garnish(&mut self, game: &mut Game<'_>, sprite: usize) {
        crate::characters::sprite_effects::spawn_poof(game, sprite);
    }

    fn hookshot_check_tile_collision(&mut self, game: &mut Game<'_>, ancilla: usize) {
        crate::hero::tile_detect::hookshot_collision(game, self, ancilla);
    }

    fn overworld_offset_base(&mut self, game: &Game<'_>, area: u8) -> (u16, u16) {
        crate::overworld::offset_base(game, usize::from(area))
    }

    fn prepare_apply_rumble_to_sprites(&mut self, game: &mut Game<'_>) {
        Sprite::new(game.bytes_mut(), self).prepare_apply_rumble_to_sprites();
    }

    fn receive_item(&mut self, game: &mut Game<'_>, item: u8) {
        AncillaRuntime::link_receive_item(self, game, item);
    }

    fn audio_port0(&mut self) -> u8 {
        self.audio_port0
    }

    fn spawn_sprite_dynamically(
        &mut self,
        game: &mut Game<'_>,
        source: usize,
        kind: u8,
    ) -> Option<usize> {
        let mut info = SpriteSpawnInfo::default();
        let slot =
            Sprite::new(game.bytes_mut(), self).sprite_spawn_dynamically(source, kind, &mut info);
        (slot >= 0).then_some(slot as usize)
    }

    fn decompress_shield_graphics(&mut self, game: &mut Game<'_>) {
        with_gfx(self, game, |gfx| gfx.decompress_shield_graphics());
    }

    fn decompress_sword_graphics(&mut self, game: &mut Game<'_>) {
        with_gfx(self, game, |gfx| gfx.decompress_sword_graphics());
    }

    fn overworld_do_map_update_32x32_b(&mut self, game: &mut Game<'_>) {
        crate::overworld::overworld_do_map_update32x32_b(game, self.assets);
    }

    fn overworld_tile_attribute(&mut self, game: &mut Game<'_>, x: u16, y: u16) -> u8 {
        crate::hero::tile_detect::overworld_tile_attribute(game, self, x, y)
    }

    fn dungeon_tile_attribute(
        &mut self,
        game: &mut Game<'_>,
        floor: u8,
        mut x: u16,
        y: u16,
    ) -> (u8, u16) {
        let attribute = Sprite::new(game.bytes_mut(), self).get_tile_attribute(floor, &mut x, y);
        (attribute, x)
    }

    fn sloped_tile_collision(&mut self, game: &mut Game<'_>, x: u16, y: u16) -> bool {
        Sprite::new(game.bytes_mut(), self).entity_check_sloped_tile_collision(x, y)
    }

    fn allocate_cel_region(&mut self, game: &mut Game<'_>, region: u8, size: u8) {
        let mut sprite = Sprite::new(game.bytes_mut(), self);
        match region {
            b'A' => {
                sprite.cel_allocate_from_region_a(size);
            }
            b'B' => {
                sprite.cel_allocate_from_region_b(size);
            }
            b'C' => {
                sprite.cel_allocate_from_region_c(size);
            }
            b'D' => {
                sprite.cel_allocate_from_region_d(size);
            }
            b'E' => {
                sprite.cel_allocate_from_region_e(size);
            }
            b'F' => {
                sprite.cel_allocate_from_region_f(size);
            }
            _ => unreachable!("ancilla CEL region is A through F"),
        }
    }
}

impl<Q: QuestScenes> PlayerRuntime for NativeGameServices<'_, Q> {
    fn dig_for_prize(&mut self, game: &mut Game<'_>) {
        Q::dig_for_prize(self, game);
    }
    fn dig_up_buried_item(&mut self, game: &mut Game<'_>) {
        Q::dig_up_buried_item(self, game);
    }
    fn ancilla_check_link_collision(
        &mut self,
        game: &mut Game<'_>,
        slot: usize,
        class: u8,
    ) -> bool {
        crate::effects::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .check_link_collision_class(slot, usize::from(class))
    }

    fn overworld_do_map_update_32x32_b(&mut self, game: &mut Game<'_>) {
        crate::overworld::overworld_do_map_update32x32_b(game, self.assets);
    }

    fn handle_item_tile_action_overworld(&mut self, game: &mut Game<'_>, x: u16, y: u16) -> u8 {
        crate::turn::misc::handle_item_tile_action_overworld(game, self, x, y)
    }

    fn handle_nudging_in_a_door(&mut self, game: &mut Game<'_>, speed: i8) {
        crate::hero::tile_detect::nudge_in_door(game, self, speed);
    }

    fn set_and_save_visited_quadrant_flags(&mut self, game: &mut Game<'_>) {
        with_dungeon(self, game, |dungeon| {
            dungeon.set_and_save_visited_quadrant_flags()
        });
    }

    fn dungeon_flag_room_data_quadrants(&mut self, game: &mut Game<'_>) {
        with_dungeon(self, game, |dungeon| {
            dungeon.dungeon_flag_room_data_quadrants()
        });
    }

    fn overworld_get_pit_destination(&mut self, game: &mut Game<'_>) {
        crate::overworld::get_pit_destination(game, self.assets);
    }

    fn take_damage_from_pit(&mut self, game: &mut Game<'_>) {
        crate::overworld::take_damage_from_pit(game);
    }

    fn link_cel_main(&mut self, game: &mut Game<'_>) {
        crate::hero::player_cel::main(game, self);
    }

    fn follower_initialize(&mut self, game: &mut Game<'_>) {
        Q::prepare_follower(self, game);
    }

    fn dungeon_start_inter_room_transition(&mut self, game: &mut Game<'_>, direction: u8) {
        with_dungeon(self, game, |dungeon| match direction {
            0 => dungeon.handle_edge_transition_movement_east_right_by8(),
            1 => dungeon.dung_start_inter_room_trans_left_plus(),
            2 => dungeon.handle_edge_transition_movement_south_down_by16(),
            3 => dungeon.dungeon_start_inter_room_trans_up(),
            _ => unreachable!("dungeon transition direction is two bits"),
        });
    }

    fn adjust_quadrant_and_camera(&mut self, game: &mut Game<'_>, direction: u8) {
        with_dungeon(self, game, |dungeon| match direction {
            0 => dungeon.adjust_quadrant_and_camera_right(),
            1 => dungeon.adjust_quadrant_and_camera_left(),
            2 => dungeon.adjust_quadrant_and_camera_down(),
            3 => dungeon.adjust_quadrant_and_camera_up(),
            _ => unreachable!("camera direction is two bits"),
        });
    }

    fn load_gear_palettes_bunny(&mut self, game: &mut Game<'_>) {
        with_gfx(self, game, |gfx| gfx.load_gear_palettes_bunny());
    }

    fn ancilla_add_gravestone(&mut self, game: &mut Game<'_>) {
        Q::add_ancilla(self, game, 0x24, 1);
    }

    fn ancilla_add_dash_tremor(&mut self, game: &mut Game<'_>) {
        let _ = crate::effects::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .add_dash_tremor(29, 1);
    }

    fn prepare_apply_rumble_to_sprites(&mut self, game: &mut Game<'_>) {
        Sprite::new(game.bytes_mut(), self).prepare_apply_rumble_to_sprites();
    }

    fn mirror_save_room_data(&mut self, game: &mut Game<'_>) {
        with_dungeon(self, game, |dungeon| dungeon.mirror_save_room_data());
    }

    fn ancilla_move_y(&mut self, game: &mut Game<'_>, slot: usize) {
        crate::effects::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .move_y(slot);
    }

    fn ancilla_move_x(&mut self, game: &mut Game<'_>, slot: usize) {
        crate::effects::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .move_x(slot);
    }

    fn ancilla_move_z(&mut self, game: &mut Game<'_>, slot: usize) {
        crate::effects::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .move_z(slot);
    }

    fn ancilla_check_tile_collision_class2(&mut self, game: &mut Game<'_>, slot: usize) -> bool {
        crate::effects::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .check_tile_collision_class2(slot)
    }

    fn ancilla_sfx2_pan(&mut self, game: &mut Game<'_>, slot: usize, sound: u8) {
        crate::effects::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .sfx2_pan(slot, sound);
    }

    fn ancilla_sfx3_pan(&mut self, game: &mut Game<'_>, slot: usize, sound: u8) {
        crate::effects::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .sfx3_pan(slot, sound);
    }

    fn sprite_nullify_hookshot_drag(&mut self, game: &mut Game<'_>) {
        Sprite::new(game.bytes_mut(), self).sprite_nullify_hookshot_drag();
    }

    fn tile_detect_movement_vertical_slopes(&mut self, game: &mut Game<'_>, direction: u8) {
        crate::hero::tile_detect::movement_vertical_slopes(game, self, usize::from(direction));
    }

    fn tile_detect_movement_horizontal_slopes(&mut self, game: &mut Game<'_>, direction: u8) {
        crate::hero::tile_detect::movement_horizontal_slopes(game, self, usize::from(direction));
    }

    fn tile_detect_movement_x(&mut self, game: &mut Game<'_>, direction: u8) {
        crate::hero::tile_detect::movement_x(game, self, usize::from(direction));
    }

    fn tile_detect_movement_y(&mut self, game: &mut Game<'_>, direction: u8) {
        crate::hero::tile_detect::movement_y(game, self, usize::from(direction));
    }

    fn player_tile_detect_nearby(&mut self, game: &mut Game<'_>) {
        crate::hero::tile_detect::detect_nearby(game, self);
    }

    fn tile_detect_reset_state(&mut self, game: &mut Game<'_>) {
        crate::hero::tile_detect::reset_state(game);
    }

    fn tile_detection_execute(&mut self, game: &mut Game<'_>, x: u16, y: u16, bits: u8) {
        crate::hero::tile_detect::execute(game, self, x, y, u16::from(bits));
    }

    fn tile_detect_execute_inner(
        &mut self,
        game: &mut Game<'_>,
        tile: u8,
        offset: u8,
        bits: u8,
        indoors: bool,
    ) {
        crate::hero::tile_detect::execute_inner(
            game,
            tile,
            usize::from(offset),
            u16::from(bits),
            indoors,
        );
    }

    fn enhanced_features0(&self) -> u32 {
        self.enhanced_features0
    }

    fn ancilla_add_splash(&mut self, game: &mut Game<'_>, kind: u8, limit: u8) -> bool {
        crate::effects::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .add_splash(kind, limit)
    }

    fn dungeon_delete_rupee_tile(&mut self, game: &mut Game<'_>, x: u16, y: u16) {
        with_dungeon(self, game, |dungeon| {
            dungeon.dungeon_delete_rupee_tile(x, y)
        });
    }

    fn open_chest_for_item(&mut self, game: &mut Game<'_>, tile: u16) {
        with_dungeon(self, game, |dungeon| {
            let mut chest_position = 0;
            let _ = dungeon.open_chest_for_item(tile as u8, &mut chest_position);
        });
    }

    fn draw_push_block_cel(&mut self, game: &mut Game<'_>, x: i16, y: i16, character: u8) {
        Sprite::new(game.bytes_mut(), self).cel_allocate_from_region_b(4);
        let entry = crate::drawing::cel::current_index(game);
        crate::drawing::cel::set_helper0(game, entry, x as u16, y as u16, character, 0x20, 2);
    }

    fn overworld_smash_rock_pile(
        &mut self,
        game: &mut Game<'_>,
        second: bool,
    ) -> Option<(u8, u16, u16)> {
        // The C helper returns its Point16U output separately from scratch RAM.
        // Map updates inside smash_rock_pile overwrite RAM[0..4], so capture
        // the output coordinates before they run.
        let saved_y = game.hero().y;
        if second {
            game.hero_mut().y = saved_y.wrapping_add(8);
        }
        let (_, point) = crate::overworld::get_link_map16_coords(game);
        game.hero_mut().y = saved_y;
        let tile = crate::overworld::smash_rock_pile(game, self.assets, second, |game| {
            crate::overworld::update_map_32x32_b(game, |game| {
                crate::overworld::update_map_32x32(game, self.assets)
            })
        })?;
        Some((tile, point.x, point.y))
    }

    fn sprite_spawn_immediately_smashed_terrain(
        &mut self,
        game: &mut Game<'_>,
        kind: u8,
        x: u16,
        y: u16,
    ) {
        Sprite::new(game.bytes_mut(), self).sprite_spawn_immediately_smashed_terrain(kind, x, y);
    }

    fn ancilla_sfx2_near(&mut self, game: &mut Game<'_>, sound: u8) -> u8 {
        crate::turn::misc::ancilla_sfx2_near(game, sound)
    }

    fn ancilla_sfx3_near(&mut self, game: &mut Game<'_>, sound: u8) {
        crate::turn::misc::ancilla_sfx3_near(game, sound);
    }

    fn ancilla_add_ether_spell(&mut self, game: &mut Game<'_>, kind: u8, limit: u8) {
        let _ = crate::effects::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .add_ether_spell(kind, limit);
    }

    fn ancilla_add_bombos_spell(&mut self, game: &mut Game<'_>, kind: u8, limit: u8) {
        let _ = crate::effects::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .add_bombos_spell(kind, limit);
    }

    fn ancilla_add_quake_spell(&mut self, game: &mut Game<'_>, kind: u8, limit: u8) {
        let _ = crate::effects::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .add_quake_spell(kind, limit);
    }

    fn ancilla_add_cape_poof(&mut self, game: &mut Game<'_>, kind: u8, limit: u8) {
        let _ = crate::effects::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .add_cape_poof(kind, limit);
    }

    fn ancilla_add_item_receipt(
        &mut self,
        game: &mut Game<'_>,
        kind: u8,
        limit: u8,
        chest_position: i32,
    ) {
        crate::turn::misc::ancilla_add_item_receipt(game, self, kind, limit, chest_position);
    }

    fn link_zap_handle_mosaic(&mut self, game: &mut Game<'_>) {
        with_gfx(self, game, |gfx| gfx.link_zap_handle_mosaic());
    }

    fn palette_electro_themed_gear(&mut self, game: &mut Game<'_>) {
        with_gfx(self, game, |gfx| gfx.palette_electro_themed_gear());
    }

    fn player_set_custom_mosaic_level(&mut self, game: &mut Game<'_>, level: u8) {
        with_gfx(self, game, |gfx| gfx.player_set_custom_mosaic_level(level));
    }

    fn ancilla_add_blanket(&mut self, game: &mut Game<'_>, kind: u8) {
        Q::add_ancilla(self, game, kind, 0);
    }

    fn ancilla_add_snoring(&mut self, game: &mut Game<'_>, kind: u8, limit: u8) {
        Q::add_ancilla(self, game, kind, limit);
    }

    fn ancilla_add(&mut self, game: &mut Game<'_>, kind: u8, limit: u8) -> Option<usize> {
        crate::effects::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .ancilla_add_add_ancilla_bank08(kind, limit)
    }

    fn decode_animated_sprite_tile_variable(&mut self, game: &mut Game<'_>, tile: u8) {
        with_gfx(self, game, |gfx| {
            gfx.decode_animated_sprite_tile_variable(tile)
        });
    }

    fn ancilla_set_xy(&mut self, game: &mut Game<'_>, slot: usize, x: u16, y: u16) {
        let mut ancilla = crate::effects::ancilla::Ancilla {
            game,
            runtime: self,
        };
        ancilla.set_x(slot, x);
        ancilla.set_y(slot, y);
    }

    fn ancilla_terminate_select_interactives(&mut self, game: &mut Game<'_>, selected: u8) {
        let _ = crate::effects::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .terminate_select_interactives(selected);
    }

    fn ancilla_add_bomb(&mut self, game: &mut Game<'_>, kind: u8, limit: u8) {
        let _ = crate::effects::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .add_bomb(kind, limit);
    }

    fn release_fairy(&mut self, game: &mut Game<'_>) -> bool {
        Sprite::new(game.bytes_mut(), self).release_fairy() >= 0
    }

    fn release_bee_from_bottle(&mut self, game: &mut Game<'_>, index: usize) -> bool {
        Q::release_bee(self, game, index)
    }

    fn hud_refresh_icon(&mut self, game: &mut Game<'_>) {
        crate::menus::hud::Hud {
            game,
            runtime: self,
        }
        .refresh_icon();
    }

    fn hud_rebuild(&mut self, game: &mut Game<'_>) {
        crate::menus::hud::Hud {
            game,
            runtime: self,
        }
        .rebuild();
    }

    fn dungeon_light_torch(&mut self, game: &mut Game<'_>) {
        crate::turn::misc::dungeon_light_torch(game, self);
    }

    fn dungeon_get_tele_msg(&mut self, game: &mut Game<'_>, room: u16) -> u16 {
        let mut result = 0;
        with_dungeon(self, game, |dungeon| {
            result = dungeon.dungeon_get_tele_msg(usize::from(room));
        });
        result
    }

    fn overworld_get_sign_text(&mut self, _: &mut Game<'_>, screen: u16) -> u16 {
        crate::overworld::get_sign_text(self.assets, usize::from(screen))
    }

    fn load_follower_graphics(&mut self, game: &mut Game<'_>) {
        with_gfx(self, game, |gfx| gfx.load_follower_graphics());
    }

    fn tile_check_for_mirror_bonk(&mut self, game: &mut Game<'_>) {
        crate::hero::tile_detect::check_mirror_bonk(game, self);
    }

    fn ancilla_add_magic_powder(&mut self, game: &mut Game<'_>, kind: u8, limit: u8) {
        let _ = crate::effects::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .add_magic_powder(kind, limit);
    }

    fn ancilla_add_lamp_flame(&mut self, game: &mut Game<'_>, kind: u8, limit: u8) {
        let _ = crate::effects::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .add_lamp_flame(kind, limit);
    }

    fn ancilla_add_exploding_landmark(&mut self, game: &mut Game<'_>, kind: u8, limit: u8) {
        Q::add_ancilla(self, game, kind, limit);
    }

    fn ancilla_add_duck_take_off(&mut self, game: &mut Game<'_>, kind: u8, limit: u8) {
        let _ = crate::effects::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .add_duck_take_off(kind, limit);
    }

    fn ancilla_add_vanishing_character(&mut self, game: &mut Game<'_>, kind: u8, limit: u8) {
        Q::add_ancilla(self, game, kind, limit);
    }

    fn ancilla_add_bunny_poof(&mut self, game: &mut Game<'_>, kind: u8, limit: u8) {
        let _ = crate::effects::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .add_bunny_poof(kind, limit);
    }

    fn ancilla_add_fire_rod_shot(&mut self, game: &mut Game<'_>, kind: u8, limit: u8) {
        let _ = crate::effects::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .add_fire_rod_shot(kind, limit);
    }

    fn ancilla_add_ice_rod_shot(&mut self, game: &mut Game<'_>, kind: u8, limit: u8) {
        let _ = crate::effects::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .add_ice_rod_shot(kind, limit);
    }

    fn ancilla_add_arrow(
        &mut self,
        game: &mut Game<'_>,
        kind: u8,
        direction: u8,
        limit: u8,
        x: u16,
        y: u16,
    ) -> Option<usize> {
        crate::effects::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .add_arrow(kind, direction, limit, x, y)
    }

    fn ancilla_add_boomerang(&mut self, game: &mut Game<'_>, kind: u8, limit: u8) -> i32 {
        i32::from(
            crate::effects::ancilla::Ancilla {
                game,
                runtime: self,
            }
            .add_boomerang(kind, limit),
        )
    }

    fn ancilla_add_hit_stars(&mut self, game: &mut Game<'_>, kind: u8, limit: u8) {
        let _ = crate::effects::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .add_hit_stars(kind, limit);
    }

    fn random_number(&mut self, game: &mut Game<'_>) -> u8 {
        crate::turn::misc::get_random_number(game)
    }

    fn overworld_read_tile_attribute(&mut self, game: &mut Game<'_>, x: u16, y: u16) -> u8 {
        crate::overworld::read_tile_attribute(game, self.assets.bytes(164), x, y)
    }

    fn sprite_spawn_small_splash(&mut self, game: &mut Game<'_>, slot: u8) -> Option<usize> {
        Sprite::new(game.bytes_mut(), self).spawn_small_splash(usize::from(slot))
    }

    fn sprite_set_x(&mut self, game: &mut Game<'_>, slot: usize, x: u16) {
        Sprite::new(game.bytes_mut(), self).sprite_set_x(slot, x);
    }

    fn sprite_set_y(&mut self, game: &mut Game<'_>, slot: usize, y: u16) {
        Sprite::new(game.bytes_mut(), self).sprite_set_y(slot, y);
    }

    fn ancilla_add_somaria_block(&mut self, game: &mut Game<'_>, kind: u8, limit: u8) -> bool {
        crate::effects::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .ancilla_add_somaria_block(kind, limit)
        .is_some()
    }

    fn current_item_button_override(&mut self, _: &mut Game<'_>) -> Option<(u8, Option<u8>, bool)> {
        None
    }

    fn sprite_spawn_dynamically(
        &mut self,
        game: &mut Game<'_>,
        source: usize,
        kind: u8,
    ) -> Option<usize> {
        let mut info = SpriteSpawnInfo::default();
        let slot =
            Sprite::new(game.bytes_mut(), self).sprite_spawn_dynamically(source, kind, &mut info);
        (slot >= 0).then_some(slot as usize)
    }

    fn sprite_sfx3_with_pan(&mut self, game: &mut Game<'_>, slot: usize, sound: u8) {
        crate::turn::misc::sprite_sfx3_with_pan(game, self, slot, sound);
    }

    fn calculate_sfx_pan(&mut self, game: &mut Game<'_>) -> u8 {
        crate::turn::misc::link_calculate_sfx_pan(game)
    }

    fn calculate_sword_hit_box(&mut self, game: &mut Game<'_>) {
        crate::hero::player_cel::calculate_sword_hit_box(game);
    }

    fn add_sword_beam(&mut self, game: &mut Game<'_>, limit: u8) {
        crate::effects::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .spawn_sword_beam(limit);
    }

    fn tile_detect_sword_swing_deep_in_door(&mut self, game: &mut Game<'_>, doorway: u8) {
        crate::hero::tile_detect::sword_swing_deep_in_door(game, self, doorway);
    }

    fn ancilla_spawn_sword_charge_sparkle(&mut self, game: &mut Game<'_>) {
        let _ = crate::effects::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .spawn_sword_charge_sparkle();
    }

    fn ancilla_add_charged_spin_attack_sparkle(&mut self, game: &mut Game<'_>) {
        let _ = crate::effects::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .add_charged_spin_attack_sparkle();
    }

    fn ancilla_add_wall_tap_spark(&mut self, game: &mut Game<'_>, kind: u8, limit: u8) {
        let _ = crate::effects::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .add_wall_tap_spark(kind, limit);
    }

    fn ancilla_add_sword_swing_sparkle(&mut self, game: &mut Game<'_>, kind: u8, limit: u8) {
        let _ = crate::effects::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .add_sword_swing_sparkle(kind, limit);
    }

    fn ancilla_add_spin_attack_init_spark(&mut self, game: &mut Game<'_>, kind: u8, step: u8) {
        let _ = crate::effects::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .add_spin_attack_init_spark(kind, step, 0);
    }

    fn ancilla_add_dash_dust(&mut self, game: &mut Game<'_>, charging: bool, kind: u8, limit: u8) {
        let _ = crate::effects::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .add_dashing_dust_ex(kind, limit, u8::from(!charging));
    }

    fn ancilla_add_falling_prize(&mut self, game: &mut Game<'_>, kind: u8, arg: u8, limit: u8) {
        let _ = crate::effects::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .add_falling_prize(kind, arg, limit);
    }

    fn dungeon_is_pit_that_hurts_player(&mut self, game: &mut Game<'_>) -> bool {
        let mut result = false;
        with_dungeon(self, game, |dungeon| {
            result = dungeon.dungeon_is_pit_that_hurts_player();
        });
        result
    }

    fn dungeon_check_for_liftable_tile(&mut self, game: &mut Game<'_>) -> u8 {
        let mut result = 0xff;
        with_dungeon(self, game, |dungeon| {
            result = dungeon.dungeon_check_for_and_id_liftable_tile() as u8;
        });
        result
    }

    fn liftable_probe_offset(&self, direction: usize) -> (i8, i8) {
        (
            crate::rooms::dungeon::DUNGEON_QUERY_IF_TILE_LIFTABLE_X[direction],
            [6, 24, 12, 12][direction],
        )
    }

    fn open_chest(&mut self, game: &mut Game<'_>, tile: u8) -> Option<(u8, i32)> {
        let mut item = 0xff;
        let mut chest_position = u16::MAX;
        with_dungeon(self, game, |dungeon| {
            item = dungeon.open_chest_for_item(tile, &mut chest_position);
        });
        (item as i8 >= 0).then_some((item, i32::from(chest_position)))
    }

    fn use_quest_tool(&mut self, game: &mut Game<'_>, tool: u8) -> bool {
        Q::use_tool(self, game, tool)
    }

    fn receipt_item_present(&self, game: &Game<'_>, item: u8) -> bool {
        use crate::hero::inventory_receipt::{InventoryTarget, ReceiptItem};
        match ReceiptItem::from_raw(item).spec().target {
            InventoryTarget::Story => game.quest().has_story_item(game.memory(), item),
            target => target.byte(game) != 0,
        }
    }

    fn lift_and_replace_tile(&mut self, game: &mut Game<'_>, indoors: bool) -> (u8, u16, u16) {
        let mut point = (0, 0);
        let attribute = if indoors {
            let mut result = 0xff;
            with_dungeon(self, game, |dungeon| {
                result = dungeon.dungeon_lift_and_replace_liftable(&mut point);
            });
            result
        } else {
            let (_, lift_point) = crate::overworld::get_link_map16_coords(game);
            point = (lift_point.x, lift_point.y);
            crate::overworld::handle_liftable_tiles(game, self.assets, |game| {
                crate::overworld::update_map_32x32_b(game, |game| {
                    crate::overworld::update_map_32x32(game, self.assets)
                })
            })
        };
        (attribute, point.0, point.1)
    }

    fn sprite_spawn_throwable_terrain(&mut self, game: &mut Game<'_>, kind: usize, x: u16, y: u16) {
        Sprite::new(game.bytes_mut(), self).sprite_spawn_throwable_terrain(kind as u8, x, y);
    }

    fn load_actual_gear_palettes(&mut self, game: &mut Game<'_>) {
        with_gfx(self, game, |gfx| gfx.load_actual_gear_palettes());
    }

    fn main_show_text_message(&mut self, game: &mut Game<'_>) {
        crate::turn::misc::main_show_text_message(game);
    }
}
