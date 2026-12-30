//! Concrete cross-translation-unit routing for the native gameplay service.
//!
//! These implementations are the shared production surface for both the native
//! host and the direct parity verifier. Keeping the routing on
//! `NativeGameServices` ensures that verification exercises the same callback
//! composition as the shipped runtime.

use crate::ancilla_scenes::AncillaScenes;
use crate::dungeon_scenes::DungeonScenes;
use crate::fields as at;
use crate::palette_scenes::PaletteScenes;
use crate::pond_scenes::PondScenes;
use crate::swim_state::SwimAxis;
use crate::{
    game::Game,
    integration::NativeGameServices,
    sprite::{
        DrawMultipleData, PrepCelCoordsRet, ProjectSpeedRet, Sprite, SpriteHitBox, SpriteSpawnInfo,
    },
    sprite_main_bank0::SpriteMainBank0Runtime,
};
use z3_engine::native_gameplay_services::{with_dungeon, with_gfx};

impl crate::sprite_main_bank1::SpriteMainBank1Runtime for NativeGameServices<'_> {
    fn draw_single_large(&mut self, game: &mut Game<'_>, k: usize) {
        let mut s = Sprite::new(game.bytes_mut(), self);
        s.sprite_draw_single_large(k);
    }
    fn check_damage_to_link_same_layer(&mut self, game: &mut Game<'_>, k: usize) -> bool {
        Sprite::new(game.bytes_mut(), self).sprite_check_damage_to_link_same_layer(k)
    }
    fn move_y(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_move_y(k);
    }
    fn move_x(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_move_x(k);
    }
    fn sfx2_with_pan(&mut self, game: &mut Game<'_>, k: usize, sound: u8) {
        crate::misc::sprite_sfx2_with_pan(game, self, k, sound);
    }
    fn link_cancel_dash(&mut self, game: &mut Game<'_>) {
        crate::sprite_main_bank2a::SpriteMainBank2aRuntime::link_cancel_dash(self, game);
    }
    fn link_receive_item(&mut self, game: &mut Game<'_>, item: u8, method: i32) {
        game.set_u8(at::ITEM_RECEIPT_METHOD, method as u8);
        crate::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .link_receive_item(item, -1);
    }
    fn prep_cel(&mut self, game: &mut Game<'_>, k: usize) -> Option<(u8, u8)> {
        let mut v = PrepCelCoordsRet::default();
        let mut s = Sprite::new(game.bytes_mut(), self);
        (!s.sprite_prep_cel_coord_or_double_ret(k, &mut v)).then_some((v.x as u8, v.y as u8))
    }
    fn prep_cel_wide(&mut self, game: &mut Game<'_>, k: usize) -> Option<(u16, u16)> {
        let mut v = PrepCelCoordsRet::default();
        let mut s = Sprite::new(game.bytes_mut(), self);
        (!s.sprite_prep_cel_coord_or_double_ret(k, &mut v)).then_some((v.x, v.y))
    }
    fn prep_cel_with_flags(&mut self, game: &mut Game<'_>, k: usize) -> Option<(u8, u8, u8)> {
        let mut v = PrepCelCoordsRet::default();
        let mut s = Sprite::new(game.bytes_mut(), self);
        s.sprite_get_16_bit_coords(k);
        let visible = !s.sprite_prep_cel_coord_or_double_ret(k, &mut v);
        self.scenes.last_sprite_cel = v;
        visible.then_some((v.x as u8, v.y as u8, v.flags))
    }
    fn nullify_hookshot_drag(&mut self, game: &mut Game<'_>) {
        Sprite::new(game.bytes_mut(), self).sprite_nullify_hookshot_drag();
    }
    fn repel_dash(&mut self, game: &mut Game<'_>) {
        crate::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .sprite_repel_dash();
    }
    fn behave_as_barrier(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_behave_as_barrier(k);
    }
    fn track_body_to_head(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_track_body_to_head(k);
    }
    fn show_solicited_message(&mut self, game: &mut Game<'_>, k: usize, msg: u16) -> u16 {
        Sprite::new(game.bytes_mut(), self).sprite_show_solicited_message(k, msg)
    }
    fn show_unconditional_message(&mut self, game: &mut Game<'_>, msg: u16) {
        Sprite::new(game.bytes_mut(), self).sprite_show_message_unconditional(msg);
    }
    fn fish_overlaps_merchant(
        &mut self,
        game: &mut Game<'_>,
        merchant: usize,
        fish: usize,
    ) -> bool {
        let mut hitbox = SpriteHitBox {
            r0_xlo: game.get_u8(at::SPRITE_X_LO + merchant),
            r8_xhi: game.get_u8(at::SPRITE_X_HI + merchant),
            r1_ylo: game.get_u8(at::SPRITE_Y_LO + merchant),
            r9_yhi: game.get_u8(at::SPRITE_Y_HI + merchant),
            r2: 16,
            r3: 16,
            ..SpriteHitBox::default()
        };
        let sprite = Sprite::new(game.bytes_mut(), self);
        sprite.sprite_setup_hit_box(fish, &mut hitbox);
        Sprite::<Self>::check_if_hit_boxes_overlap(&hitbox)
    }
    fn sfx3_with_pan(&mut self, game: &mut Game<'_>, k: usize, sound: u8) {
        crate::misc::sprite_sfx3_with_pan(game, self, k, sound);
    }
    fn decode_animated_sprite_tile(&mut self, game: &mut Game<'_>, tile: u8) {
        with_gfx(self, game, |g| g.decode_animated_sprite_tile_variable(tile));
    }
    fn sprite_init_bump_damage(&mut self, kind: u8) -> u8 {
        crate::world_data::SPRITE_INIT_BUMP_DAMAGE[usize::from(kind)]
    }
    fn load_properties(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_prep_load_properties(k);
    }
    fn load_follower_graphics(&mut self, game: &mut Game<'_>) {
        with_gfx(self, game, |g| g.load_follower_graphics());
    }
    fn follower_initialize(&mut self, game: &mut Game<'_>) {
        crate::tagalong::initialize(game, self);
    }
    fn active_cross_bank(&mut self, game: &mut Game<'_>, k: usize, kind: u8) {
        if (crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        })
        .dispatch_active_local(k, kind)
        {
            return;
        }
        if (crate::sprite_main_bank2b::SpriteMainBank2b {
            game,
            runtime: self,
        })
        .dispatch_active(k, kind)
        {
            return;
        }
        let is_known = (crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        })
        .dispatch_active(k, kind);
        assert!(is_known, "no routine for characters of kind {kind:#x}");
    }
    fn prep_cross_bank(&mut self, game: &mut Game<'_>, k: usize, kind: u8) {
        if (crate::sprite_main_bank2b::SpriteMainBank2b {
            game,
            runtime: self,
        })
        .dispatch_prep(k, kind)
        {
            return;
        }
        let _ = (crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        })
        .dispatch_prep(k, kind);
    }
    fn return_if_paused(&mut self, game: &mut Game<'_>, k: usize) -> bool {
        Sprite::new(game.bytes_mut(), self).sprite_return_if_paused(k)
    }
    fn apply_ricochet(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_apply_ricochet(k);
    }
    fn place_weapon_tink(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_place_weapon_tink(k);
    }
    fn garnish_spawn_sparkle(&mut self, game: &mut Game<'_>, k: usize, a: u8, b: u8) {
        let _ = Sprite::new(game.bytes_mut(), self).sprite_garnish_spawn_sparkle(
            k,
            u16::from(a),
            u16::from(b),
        );
    }
    fn check_if_link_is_busy(&mut self, game: &mut Game<'_>) -> bool {
        Sprite::new(game.bytes_mut(), self).sprite_check_if_link_is_busy()
    }
    fn get_16bit_coords(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_get_16_bit_coords(k);
    }
    fn show_message_on_contact(&mut self, game: &mut Game<'_>, k: usize, msg: u16) -> u16 {
        Sprite::new(game.bytes_mut(), self).sprite_show_message_on_contact(k, msg)
    }
    fn draw_single_small(&mut self, game: &mut Game<'_>, k: usize) {
        let mut s = Sprite::new(game.bytes_mut(), self);
        s.sprite_get_16_bit_coords(k);
        s.sprite_draw_single_small(k);
    }
    fn link_reset_properties_a(&mut self, game: &mut Game<'_>) {
        crate::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .link_reset_properties_a();
    }
    fn palette_assert_translucency_swap(&mut self, game: &mut Game<'_>) {
        with_gfx(self, game, |g| g.palette_assert_translucency_swap());
    }
    fn palette_filter_sp5f(&mut self, game: &mut Game<'_>) {
        with_gfx(self, game, |g| g.palette_filter_sp5f());
    }
    fn palette_filter_restore_sp5f(&mut self, game: &mut Game<'_>) {
        with_gfx(self, game, |g| g.palette_filter_restore_sp5f());
    }
    fn palette_revert_translucency_swap(&mut self, game: &mut Game<'_>) {
        with_gfx(self, game, |g| g.palette_revert_translucency_swap());
    }
    fn palette_restore_bg_and_hud(&mut self, game: &mut Game<'_>) {
        with_gfx(self, game, |g| g.palette_restore_bg_and_hud());
    }
    fn hud_refresh_icon(&mut self, game: &mut Game<'_>) {
        crate::hud::Hud {
            game,
            runtime: self,
        }
        .refresh_icon();
    }
    fn check_player_hitbox_overlap(
        &mut self,
        game: &mut Game<'_>,
        x: u16,
        y: u16,
        width: u8,
        height: u8,
    ) -> bool {
        let mut hitbox = SpriteHitBox {
            r4_spr_xlo: x as u8,
            r10_spr_xhi: (x >> 8) as u8,
            r5_spr_ylo: y as u8,
            r11_spr_yhi: (y >> 8) as u8,
            r6_spr_xsize: width,
            r7_spr_ysize: height,
            ..SpriteHitBox::default()
        };
        let sprite = Sprite::new(game.bytes_mut(), self);
        sprite.link_setup_hit_box(&mut hitbox);
        Sprite::<Self>::check_if_hit_boxes_overlap(&hitbox)
    }
    fn get_tile_attribute(&mut self, game: &mut Game<'_>, floor: u8, x: u16, y: u16) -> u8 {
        let mut x = x;
        Sprite::new(game.bytes_mut(), self).get_tile_attribute(floor, &mut x, y)
    }
    fn overworld_read_tile_attribute(&mut self, game: &mut Game<'_>, x: u16, y: u16) -> u8 {
        crate::overworld::read_tile_attribute(game, self.assets.bytes(164), x, y)
    }
    fn project_speed_towards_location(
        &mut self,
        game: &mut Game<'_>,
        k: usize,
        x: u16,
        y: u16,
        speed: u8,
    ) -> (i8, i8) {
        let v = Sprite::new(game.bytes_mut(), self)
            .sprite_project_speed_towards_location(k, x, y, speed);
        (v.x as i8, v.y as i8)
    }
    fn thrown_sprite_tile_and_sprite_interaction(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).thrown_sprite_tile_and_sprite_interaction(k);
    }
    fn palette_filter_wish_ponds(&mut self, game: &mut Game<'_>) {
        with_gfx(self, game, |g| g.palette_filter_wish_ponds());
    }
    fn wish_pond_item_cel_flag(&mut self, graphics: u8) -> u8 {
        crate::sprite_main_bank0::WISH_POND_CEL_FLAGS[usize::from(graphics)]
    }
    fn receive_item_draw_kind(&mut self, graphics: u8) -> u8 {
        crate::misc::RECEIVE_ITEM_TAB1[usize::from(graphics)]
    }
    fn initialized_segmented(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        }
        .sprite_initialized_segmented(k);
    }
    fn swamola_initialize_segments(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        }
        .sprite_prep_swamola_initialize_segments(k);
    }
    fn blind_prepare_battle(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        }
        .sprite_prep_blind_prepare_battle(k);
    }
    fn ganon_animation_idle(&mut self, game: &mut Game<'_>, k: usize) {
        let direction = usize::from(game.get_u8(at::SPRITE_D + k));
        game.set_u8(at::SPRITE_G + k, [9, 10][direction]);
        game.set_u8(at::SPRITE_GRAPHICS + k, [2, 10][direction]);
    }
    fn cutscene_agahnim_spawn_zelda(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        }
        .cutscene_agahnim_spawn_zelda_on_altar(k);
    }
    fn vitreous_spawn_smaller_eyes(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        }
        .vitreous_spawn_smaller_eyes(k);
    }
    fn spawn_bully(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank2b::SpriteMainBank2b {
            game,
            runtime: self,
        }
        .spawn_bully(k);
    }
    fn trinexx_components_initialize(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        }
        .trinexx_components_initialize(k);
    }
    fn helmasaur_king_initialize(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        }
        .helmasaur_king_initialize(k);
    }
    fn prep_snitches(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .sprite_prep_snitches(k);
    }
    fn heart_upgrade_check_obtained(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .heart_upgrade_check_if_already_obtained(k);
    }
    fn arrghus_handle_puffs(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank2b::SpriteMainBank2b {
            game,
            runtime: self,
        }
        .arrghus_handle_puffs(k);
    }
    fn talking_tree_spawn_eyeball(&mut self, game: &mut Game<'_>, k: usize, direction: u8) {
        crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        }
        .sprite_prep_talking_tree_spawn_eyeball(k, usize::from(direction));
    }
    fn shopkeeper_spawn_item(&mut self, game: &mut Game<'_>, k: usize, position: u8, what: u8) {
        const X: [i8; 3] = [-44, 8, 60];
        let mut info = SpriteSpawnInfo::default();
        let spawned =
            Sprite::new(game.bytes_mut(), self).sprite_spawn_dynamically_ex(k, 0xbb, &mut info, 12);
        assert!(spawned >= 0, "shop item slot must be available");
        let spawned = spawned as usize;
        game.set_u8(at::SPRITE_IGNORE_PROJECTILE + spawned, what);
        game.set_u8(at::SPRITE_SUBTYPE2 + spawned, what);
        let x = info
            .r0_x
            .wrapping_add_signed(i16::from(X[usize::from(position)]));
        let y = info.r2_y.wrapping_add(0x27);
        game.set_u8(at::SPRITE_X_LO + spawned, x as u8);
        game.set_u8(at::SPRITE_X_HI + spawned, (x >> 8) as u8);
        game.set_u8(at::SPRITE_Y_LO + spawned, y as u8);
        game.set_u8(at::SPRITE_Y_HI + spawned, (y >> 8) as u8);
        game.set_u8(
            at::SPRITE_FLAGS2 + spawned,
            game.get_u8(at::SPRITE_FLAGS2 + spawned) | 4,
        );
    }
    fn priest_spawn_mantle(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .priest_spawn_mantle(k);
    }
    fn vulture_draw(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        }
        .vulture_draw(k);
    }
    fn project_speed_towards_link(
        &mut self,
        game: &mut Game<'_>,
        k: usize,
        speed: u8,
    ) -> (i8, i8, i16, i16) {
        let v = Sprite::new(game.bytes_mut(), self).sprite_project_speed_towards_link(k, speed);
        (
            v.x as i8,
            v.y as i8,
            i16::from(v.xdiff as i8),
            i16::from(v.ydiff as i8),
        )
    }
    fn spawn_dynamic_ex(
        &mut self,
        game: &mut Game<'_>,
        source: usize,
        kind: u8,
        slot: usize,
    ) -> Option<usize> {
        let mut info = SpriteSpawnInfo::default();
        let v = Sprite::new(game.bytes_mut(), self).sprite_spawn_dynamically_ex(
            source,
            kind,
            &mut info,
            slot as i32,
        );
        self.scenes.last_bank1_spawn = (v >= 0).then_some((v as usize, info));
        (v >= 0).then_some(v as usize)
    }
    fn moldorm_draw(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        }
        .moldorm_draw(k);
    }
    fn convert_velocity_to_angle(&mut self, x: u8, y: u8) -> u8 {
        Sprite::<Self>::sprite_convert_velocity_to_angle(x, y)
    }
    fn giant_moldorm_draw(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        }
        .giant_moldorm_draw(k);
    }
    fn check_damage_from_link(&mut self, game: &mut Game<'_>, k: usize) -> u8 {
        Sprite::new(game.bytes_mut(), self).sprite_check_damage_from_link(k)
    }
    fn check_damage_to_link(&mut self, game: &mut Game<'_>, k: usize) -> bool {
        Sprite::new(game.bytes_mut(), self).sprite_check_damage_to_link(k)
    }
    fn calculate_sfx_pan(&mut self, game: &mut Game<'_>, k: usize) -> u8 {
        crate::misc::sprite_calculate_sfx_pan(game, self, k)
    }
    fn misc_bug_fixes_enabled(&self) -> bool {
        self.enhanced_features0 & z3_core::config::FEATURE_MISC_BUG_FIXES != 0
    }
    fn antfairy_draw(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        }
        .sprite_draw_antfairy(k);
    }
    fn bounce_from_tile_collision(&mut self, game: &mut Game<'_>, k: usize) -> u8 {
        Sprite::new(game.bytes_mut(), self).sprite_bounce_from_tile_collision(k)
    }
    fn chicken_incr_subtype2(&mut self, game: &mut Game<'_>, k: usize, amount: u8) {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .chicken_incr_subtype2(k, amount);
    }
    fn return_if_lifted(&mut self, game: &mut Game<'_>, k: usize) -> bool {
        Sprite::new(game.bytes_mut(), self).sprite_return_if_lifted(k);
        game.get_u8(at::SPRITE_STATE + k) == 0
    }
    fn draw_distress(&mut self, game: &mut Game<'_>, x: u16, y: u16, time: u8) {
        Sprite::new(game.bytes_mut(), self).sprite_draw_distress_custom(x, y, time);
    }
    fn direction_to_face_link_with_differences(
        &mut self,
        game: &mut Game<'_>,
        k: usize,
    ) -> (u8, i8, i8) {
        let v = Sprite::new(game.bytes_mut(), self).sprite_direction_to_face_link(k);
        (v.0, v.1.a as i8, v.1.b as i8)
    }
    fn return_if_lifted_permissive(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_return_if_lifted_permissive(k);
    }
    fn set_cel_piece_character_and_low_flags(
        &mut self,
        game: &mut Game<'_>,
        piece: usize,
        character: u8,
        low_flags: u8,
        flag_mask: u8,
    ) {
        let current = crate::cel::current_index(game);
        let piece = current + piece;
        let mut entry = crate::cel::read(game, piece);
        entry.charnum = character;
        entry.flags = entry.flags & !flag_mask | low_flags;
        crate::cel::write(game, piece, entry);
    }
    fn throwable_scenery_interact(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).throwable_scenery_interact_with_sprites_and_tiles(k);
    }
    fn cel_allocate_region_a(&mut self, game: &mut Game<'_>, bytes: u8) {
        Sprite::new(game.bytes_mut(), self).cel_allocate_from_region_a(bytes);
    }
    fn cel_allocate_region_b(&mut self, game: &mut Game<'_>, bytes: u8) {
        Sprite::new(game.bytes_mut(), self).cel_allocate_from_region_b(bytes);
    }
    fn schedule_for_breakage(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_schedule_for_breakage(k);
    }
    fn draw_multiple_player_deferred(
        &mut self,
        game: &mut Game<'_>,
        k: usize,
        pieces: &[(i8, i8, u16, u8)],
    ) {
        let p = pieces
            .iter()
            .map(|&(x, y, char_flags, ext)| DrawMultipleData {
                x,
                y,
                char_flags,
                ext,
            })
            .collect::<Vec<_>>();
        let mut v = PrepCelCoordsRet::default();
        {
            let mut s = Sprite::new(game.bytes_mut(), self);
            // Preserve cur_sprite_x/y: some callers (Crystal Maiden) adjust
            // them before the deferred draw, as the C routine does.
            s.sprite_draw_multiple_player_deferred(k, &p, Some(&mut v));
        }
        self.scenes.last_sprite_cel = v;
    }
    fn draw_multiple_and_get_offscreen(
        &mut self,
        game: &mut Game<'_>,
        k: usize,
        pieces: &[(i8, i8, u16, u8)],
    ) -> u8 {
        let pieces = pieces
            .iter()
            .map(|&(x, y, char_flags, ext)| DrawMultipleData {
                x,
                y,
                char_flags,
                ext,
            })
            .collect::<Vec<_>>();
        let mut info = PrepCelCoordsRet::default();
        let mut sprite = Sprite::new(game.bytes_mut(), self);
        sprite.sprite_get_16_bit_coords(k);
        sprite.sprite_draw_multiple(k, &pieces, Some(&mut info));
        ((info.x | info.y) >> 8) as u8
    }
    fn flute_boy_check_if_player_close(&mut self, game: &mut Game<'_>, k: usize) -> bool {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .flute_boy_check_if_player_close(k)
    }
    fn become_follower(&mut self, game: &mut Game<'_>, k: usize) {
        crate::tagalong::sprite_become_follower(game, self, k);
    }
    fn hobo_draw(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .hobo_draw(k);
    }
    fn elder_wife_draw(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .elder_wife_draw(k);
    }
    fn elder_draw(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .elder_draw(k);
    }
    fn sprite_sahasrahla(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .sprite_sahasrahla(k);
    }
    fn sprite_aginah(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .sprite_aginah(k);
    }
    fn emit_cel_sized(
        &mut self,
        game: &mut Game<'_>,
        _: usize,
        (x, y, character, flags, size): (u8, u8, u8, u8, u8),
    ) {
        let entry = crate::cel::current_index(game);
        crate::cel::set_plain(game, entry, x, y, character, flags, size);
        game.set_u16(
            at::CEL_CUR_PTR,
            game.get_u16(at::CEL_CUR_PTR).wrapping_add(4),
        );
        game.set_u16(
            at::CEL_EXT_CUR_PTR,
            game.get_u16(at::CEL_EXT_CUR_PTR).wrapping_add(1),
        );
    }
    fn correct_cel_entries(&mut self, game: &mut Game<'_>, k: usize, last_entry: usize, size: u8) {
        Sprite::new(game.bytes_mut(), self).sprite_correct_cel_entries(k, last_entry, size);
    }
    fn draw_absorbable_transient(&mut self, game: &mut Game<'_>, k: usize, shadow: bool) -> bool {
        Sprite::new(game.bytes_mut(), self).sprite_draw_absorbable_transient(k, shadow)
    }
    fn check_absorption_by_player(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_check_absorption_by_player(k);
    }
    fn handle_dragging_by_ancilla(&mut self, game: &mut Game<'_>, k: usize) -> bool {
        Sprite::new(game.bytes_mut(), self).sprite_handle_dragging_by_ancilla(k)
    }
    fn draw_ripple_if_in_water(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_draw_ripple_if_in_water(k);
    }
    fn bounce_off_wall(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_bounce_off_wall(k);
    }
    fn spawn_small_splash(&mut self, game: &mut Game<'_>, k: usize) -> Option<usize> {
        let v = crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .sprite_spawn_small_splash(k);
        (v >= 0).then_some(v as usize)
    }
    fn garnish_alloc(&mut self, game: &mut Game<'_>) -> usize {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .garnish_alloc()
        .max(0) as usize
    }
    fn garnish_alloc_force(&mut self, game: &mut Game<'_>) -> usize {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .garnish_alloc_force()
    }
    fn link_reset_properties_c(&mut self, game: &mut Game<'_>) {
        crate::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .link_reset_properties_c();
    }
    fn landmine_check_detonation_from_hammer(&mut self, game: &mut Game<'_>, k: usize) -> bool {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .landmine_check_detonation_from_hammer(k)
    }
    fn spawn_bomb(&mut self, game: &mut Game<'_>, k: usize) -> Option<usize> {
        crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        }
        .sprite_spawn_bomb(k)
    }
    fn move_xyz(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_move_xyz(k);
    }
    fn show_message_minimal(&mut self, game: &mut Game<'_>) {
        Sprite::new(game.bytes_mut(), self).sprite_show_message_minimal();
    }
    fn overworld_draw_map16_persist(&mut self, game: &mut Game<'_>, pos: u16, tile: u16) {
        crate::overworld::draw_map16_persist(game, self.assets, pos, tile);
    }
    fn thief_draw(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        }
        .thief_draw(k);
    }
    fn fortune_teller_light_or_dark_world(&mut self, game: &mut Game<'_>, k: usize, dark: bool) {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .fortune_teller_light_or_dark_world(k, dark);
    }
    fn prep_and_draw_single_large_no_prep(
        &mut self,
        game: &mut Game<'_>,
        k: usize,
        x: u16,
        y: u16,
        flags: u8,
    ) {
        let v = PrepCelCoordsRet { x, y, flags, r4: 0 };
        Sprite::new(game.bytes_mut(), self).sprite_prep_and_draw_single_large_no_prep(k, &v);
    }
    fn sprite_func3(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_func3(k);
    }
    fn octoballoon_find(&mut self, game: &mut Game<'_>) -> bool {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .octoballoon_find()
    }
    fn apply_recoil_to_link(&mut self, game: &mut Game<'_>, k: usize, speed: u8) {
        Sprite::new(game.bytes_mut(), self).sprite_apply_recoil_to_link(k, speed);
    }
    fn invert_speed_xy(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_invert_speed_xy(k);
    }
    fn sprite_uncle(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .sprite_uncle(k);
    }
    fn sprite_priest(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .sprite_priest(k);
    }
    fn sprite_sanctuary_mantle(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .sprite_sanctuary_mantle(k);
    }
    fn sprite_evil_barrier(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        }
        .sprite_evil_barrier(k);
    }
    fn tutorial_soldier_draw(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .tutorial_soldier_draw(k);
    }
    fn tutorial_guard_show_message_on_contact(
        &mut self,
        game: &mut Game<'_>,
        k: usize,
        msg: u16,
    ) -> bool {
        Sprite::new(game.bytes_mut(), self).sprite_tutorial_guard_show_message_on_contact(k, msg)
    }
    fn medallion_tablet_main(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .medallion_tablet_main(k);
    }
    fn sprite_dust_cloud(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .sprite_dust_cloud(k);
    }
    fn rupee_pull_spawn_prize(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        }
        .rupee_pull_spawn_prize(k);
    }
    fn spawn_poof_garnish(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .sprite_spawn_poof_garnish(k);
    }
    fn open_gargoyles_domain(&mut self, game: &mut Game<'_>) {
        crate::overworld_scenes::open_gargoyles_domain(game, self.assets);
    }
    fn spawn_dust_cloud(&mut self, game: &mut Game<'_>, k: usize) -> Option<usize> {
        let v = crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .sprite_spawn_dust_cloud(k);
        (v >= 0).then_some(v as usize)
    }
    fn talking_tree_mouth(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        }
        .talking_tree_mouth(k);
    }
    fn talking_tree_eye(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        }
        .talking_tree_eye(k);
    }
    fn sprite_mad_batter_bolt(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        }
        .sprite_mad_batter_bolt(k);
    }
    fn ancilla_add_gt_cutscene(&mut self, game: &mut Game<'_>) {
        let _ = crate::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .add_ganons_tower_cutscene();
    }
    fn ancilla_add_waterfall_splash(&mut self, game: &mut Game<'_>) {
        let _ = crate::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .add_waterfall_splash();
    }
    fn create_pyramid_hole(&mut self, game: &mut Game<'_>) {
        crate::overworld_scenes::create_pyramid_hole(game, self.assets);
    }
    fn garnish_spawn_pyramid_debris(&mut self, game: &mut Game<'_>, x: i8, y: i8, xv: i8, yv: i8) {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .garnish_spawn_pyramid_debris(x, y, xv, yv);
    }
    fn emit_absolute_cel(
        &mut self,
        game: &mut Game<'_>,
        index: usize,
        (x, y, character, flags, size): (i8, i8, u8, u8, u8),
    ) {
        crate::cel::set_plain(game, index, x as u8, y as u8, character, flags, size);
    }
    fn handle_absorption_by_player(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_handle_absorption_by_player(k);
    }
    fn faerie_handle_movement(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank2b::SpriteMainBank2b {
            game,
            runtime: self,
        }
        .faerie_handle_movement(k);
    }
    fn find_empty_bottle(&mut self, game: &mut Game<'_>) -> Option<usize> {
        let v = crate::sprite_main_bank2b::SpriteMainBank2b {
            game,
            runtime: self,
        }
        .sprite_find_empty_bottle();
        (v >= 0).then_some(v as usize)
    }
    fn ancilla_check_damage_to_sprite_preset(&mut self, game: &mut Game<'_>, j: usize, preset: u8) {
        Sprite::new(game.bytes_mut(), self).ancilla_check_damage_to_sprite_preset(j, preset);
    }
    fn fish_draw(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        }
        .fish_draw(k);
    }
    fn sprite_wish_pond3(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .sprite_wish_pond3(k);
    }
    fn ancilla_terminate_sparkle_objects(&mut self, game: &mut Game<'_>) {
        crate::ancilla::AncillaRuntime::terminate_sparkle_objects(self, game);
    }
    fn add_happiness_pond_rupees(&mut self, game: &mut Game<'_>, choice: u8) {
        let _ = crate::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .add_happiness_pond_rupees(choice);
    }
    fn spawn_dynamic(&mut self, game: &mut Game<'_>, source: usize, kind: u8) -> Option<usize> {
        self.scenes.last_bank1_spawn = None;
        let mut info = SpriteSpawnInfo::default();
        let mut sprite = Sprite::new(game.bytes_mut(), self);
        let slot = sprite.sprite_spawn_dynamically(source, kind, &mut info);
        if slot < 0 {
            None
        } else {
            self.scenes.last_bank1_spawn = Some((slot as usize, info));
            Some(slot as usize)
        }
    }

    fn spawn_dynamic_xy(&mut self, game: &mut Game<'_>, source: usize, kind: u8) -> Option<usize> {
        self.scenes.last_bank1_spawn = None;
        let mut info = SpriteSpawnInfo::default();
        let mut sprite = Sprite::new(game.bytes_mut(), self);
        let slot = sprite.sprite_spawn_dynamically(source, kind, &mut info);
        if slot < 0 {
            None
        } else {
            sprite.sprite_set_x(slot as usize, info.r0_x);
            sprite.sprite_set_y(slot as usize, info.r2_y);
            Some(slot as usize)
        }
    }

    fn set_spawned_coordinates(&mut self, game: &mut Game<'_>, slot: usize) {
        if self
            .scenes
            .last_bank1_spawn
            .as_ref()
            .is_some_and(|(spawned, _)| *spawned == slot)
        {
            let (_, info) = self.scenes.last_bank1_spawn.take().unwrap();
            Sprite::new(game.bytes_mut(), self).sprite_set_spawned_coordinates(slot, info);
        }
    }

    fn prep_cel_with_flags_wide(
        &mut self,
        game: &mut Game<'_>,
        slot: usize,
    ) -> Option<(u16, u16, u8)> {
        let mut result = PrepCelCoordsRet::default();
        let mut sprite = Sprite::new(game.bytes_mut(), self);
        sprite.sprite_get_16_bit_coords(slot);
        let visible = !sprite.sprite_prep_cel_coord_or_double_ret(slot, &mut result);
        self.scenes.last_sprite_cel = result;
        visible.then_some((result.x, result.y, result.flags))
    }

    fn emit_cel_wide(
        &mut self,
        game: &mut Game<'_>,
        _: usize,
        x: u16,
        y: u16,
        character: u8,
        flags: u8,
    ) {
        let entry = crate::cel::current_index(game);
        crate::cel::set_helper0(game, entry, x, y, character, flags, 0);
        game.set_u16(
            at::CEL_CUR_PTR,
            game.get_u16(at::CEL_CUR_PTR).wrapping_add(4),
        );
        game.set_u16(
            at::CEL_EXT_CUR_PTR,
            game.get_u16(at::CEL_EXT_CUR_PTR).wrapping_add(1),
        );
    }

    fn emit_cel(&mut self, game: &mut Game<'_>, _: usize, x: u8, y: u8, character: u8, flags: u8) {
        let entry = crate::cel::current_index(game);
        crate::cel::set_helper0(game, entry, u16::from(x), u16::from(y), character, flags, 0);
        game.set_u16(
            at::CEL_CUR_PTR,
            game.get_u16(at::CEL_CUR_PTR).wrapping_add(4),
        );
        game.set_u16(
            at::CEL_EXT_CUR_PTR,
            game.get_u16(at::CEL_EXT_CUR_PTR).wrapping_add(1),
        );
    }

    fn return_if_inactive(&mut self, game: &mut Game<'_>, slot: usize) -> bool {
        Sprite::new(game.bytes_mut(), self).sprite_return_if_inactive(slot)
    }

    fn return_if_recoiling(&mut self, game: &mut Game<'_>, slot: usize) -> bool {
        Sprite::new(game.bytes_mut(), self).sprite_return_if_recoiling(slot)
    }

    fn check_damage_to_and_from_link(&mut self, game: &mut Game<'_>, slot: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_check_damage_to_and_from_link(slot);
    }

    fn apply_speed_towards_link(&mut self, game: &mut Game<'_>, slot: usize, speed: u8) {
        Sprite::new(game.bytes_mut(), self).sprite_apply_speed_towards_link(slot, speed);
    }

    fn random_number(&mut self, game: &mut Game<'_>) -> u8 {
        crate::misc::get_random_number(game)
    }

    fn move_xy(&mut self, game: &mut Game<'_>, slot: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_move_xy(slot);
    }

    fn move_z(&mut self, game: &mut Game<'_>, slot: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_move_z(slot);
    }

    fn check_tile_collision(&mut self, game: &mut Game<'_>, slot: usize) -> bool {
        Sprite::new(game.bytes_mut(), self).sprite_check_tile_collision(slot) != 0
    }

    fn check_tile_collision2(&mut self, game: &mut Game<'_>, slot: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_check_tile_collision2(slot);
    }

    fn is_below_link(&mut self, game: &mut Game<'_>, slot: usize) -> bool {
        Sprite::new(game.bytes_mut(), self)
            .sprite_is_below_link(slot)
            .a
            != 0
    }

    fn is_right_of_link(&mut self, game: &mut Game<'_>, slot: usize) -> bool {
        Sprite::new(game.bytes_mut(), self)
            .sprite_is_right_of_link(slot)
            .a
            != 0
    }

    fn direction_to_face_link(&mut self, game: &mut Game<'_>, slot: usize) -> u8 {
        Sprite::new(game.bytes_mut(), self)
            .sprite_direction_to_face_link(slot)
            .0
    }

    fn draw_multiple(&mut self, game: &mut Game<'_>, slot: usize, pieces: &[(i8, i8, u16, u8)]) {
        let pieces = pieces
            .iter()
            .map(|&(x, y, char_flags, ext)| DrawMultipleData {
                x,
                y,
                char_flags,
                ext,
            })
            .collect::<Vec<_>>();
        let mut result = PrepCelCoordsRet::default();
        let mut sprite = Sprite::new(game.bytes_mut(), self);
        sprite.sprite_get_16_bit_coords(slot);
        sprite.sprite_draw_multiple(slot, &pieces, Some(&mut result));
        self.scenes.last_sprite_cel = result;
    }

    fn draw_shadow(&mut self, game: &mut Game<'_>, slot: usize) {
        let mut info = self.scenes.last_sprite_cel;
        Sprite::new(game.bytes_mut(), self).sprite_draw_shadow(slot, &mut info);
    }

    fn hide_cel_piece_if_small(&mut self, game: &mut Game<'_>, piece: usize) {
        let base = crate::cel::current_index(game);
        let entry = base + piece;
        if game.get_u8(at::BYTEWISE_EXTENDED_CEL + entry) & 2 == 0 {
            game.set_u8(at::CEL_BUF + entry * 4 + 1, 0xf0);
        }
    }

    fn set_cel_piece_char_and_hflip(
        &mut self,
        game: &mut Game<'_>,
        piece: usize,
        character: u8,
        hflip: u8,
    ) {
        let base = crate::cel::current_index(game);
        let mut entry = crate::cel::read(game, base + piece);
        entry.charnum = character;
        entry.flags = entry.flags & !0x40 | hflip;
        crate::cel::write(game, base + piece, entry);
    }

    fn cel_allocate_defer_to_player(&mut self, game: &mut Game<'_>, slot: usize) {
        Sprite::new(game.bytes_mut(), self).cel_allocate_defer_to_player(slot);
    }

    fn cel_allocate_region_c(&mut self, game: &mut Game<'_>, bytes: u8) {
        Sprite::new(game.bytes_mut(), self).cel_allocate_from_region_c(bytes);
    }
}

impl crate::sprite_main_bank2a::SpriteMainBank2aRuntime for NativeGameServices<'_> {
    fn direction_to_face_link_with_differences(
        &mut self,
        game: &mut Game<'_>,
        k: usize,
    ) -> (u8, u8) {
        let pair = Sprite::new(game.bytes_mut(), self)
            .sprite_direction_to_face_link(k)
            .1;
        (pair.a, pair.b)
    }
    fn approach_target_speed(&mut self, game: &mut Game<'_>, k: usize, x: u8, y: u8) {
        Sprite::new(game.bytes_mut(), self).sprite_approach_target_speed(k, x, y);
    }
    fn spawn_dynamic(&mut self, game: &mut Game<'_>, source: usize, kind: u8) -> Option<usize> {
        let mut info = SpriteSpawnInfo::default();
        let slot =
            Sprite::new(game.bytes_mut(), self).sprite_spawn_dynamically(source, kind, &mut info);
        self.scenes.last_bank2a_spawn = (slot >= 0).then_some((slot as usize, info));
        (slot >= 0).then_some(slot as usize)
    }
    fn spawn_dynamic_ex(
        &mut self,
        game: &mut Game<'_>,
        source: usize,
        kind: u8,
        slot: usize,
    ) -> Option<usize> {
        let mut info = SpriteSpawnInfo::default();
        let spawned = Sprite::new(game.bytes_mut(), self).sprite_spawn_dynamically_ex(
            source,
            kind,
            &mut info,
            slot as i32,
        );
        self.scenes.last_bank2a_spawn = (spawned >= 0).then_some((spawned as usize, info));
        (spawned >= 0).then_some(spawned as usize)
    }
    fn set_spawned_coordinates(&mut self, game: &mut Game<'_>, slot: usize) {
        let info = self
            .scenes
            .last_bank2a_spawn
            .take()
            .filter(|(spawned, _)| *spawned == slot)
            .map(|(_, info)| info)
            .expect("bank2a spawn info must match coordinate-copy slot");
        Sprite::new(game.bytes_mut(), self).sprite_set_spawned_coordinates(slot, info);
    }
    fn spawn_fire_phlegm(&mut self, game: &mut Game<'_>, k: usize) -> Option<usize> {
        let slot = crate::sprite_main_bank2b::SpriteMainBank2b {
            game,
            runtime: self,
        }
        .sprite_spawn_fire_phlegm(k);
        (slot >= 0).then_some(slot as usize)
    }
    fn spawn_boss_poof(&mut self, game: &mut Game<'_>, k: usize) -> Option<usize> {
        crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        }
        .spawn_boss_poof(k)
    }
    fn spawn_poof_garnish(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .sprite_spawn_poof_garnish(k);
    }
    fn garnish_flame_trail(&mut self, game: &mut Game<'_>, k: usize, low: bool) -> usize {
        crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        }
        .garnish_flame_trail(k, low)
    }
    fn sfx1_with_pan(&mut self, game: &mut Game<'_>, k: usize, sound: u8) {
        crate::misc::sprite_sfx1_with_pan(game, self, k, sound);
    }
    fn kill_friends(&mut self, game: &mut Game<'_>) {
        Sprite::new(game.bytes_mut(), self).sprite_kill_friends();
    }
    fn spawn_probe_always(&mut self, game: &mut Game<'_>, k: usize, direction: u8) {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .sprite_spawn_probe_always(k, direction);
    }
    fn sfx2_with_pan(&mut self, game: &mut Game<'_>, k: usize, sound: u8) {
        crate::misc::sprite_sfx2_with_pan(game, self, k, sound);
    }
    fn sfx3_with_pan(&mut self, game: &mut Game<'_>, k: usize, sound: u8) {
        crate::misc::sprite_sfx3_with_pan(game, self, k, sound);
    }
    fn return_if_inactive(&mut self, game: &mut Game<'_>, k: usize) -> bool {
        Sprite::new(game.bytes_mut(), self).sprite_return_if_inactive(k)
    }
    fn return_if_recoiling(&mut self, game: &mut Game<'_>, k: usize) -> bool {
        Sprite::new(game.bytes_mut(), self).sprite_return_if_recoiling(k)
    }
    fn move_xy(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_move_xy(k);
    }
    fn move_y(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_move_y(k);
    }
    fn move_x(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_move_x(k);
    }
    fn move_z(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_move_z(k);
    }
    fn move_xyz(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_move_xyz(k);
    }
    fn check_tile_collision(&mut self, game: &mut Game<'_>, k: usize) -> bool {
        Sprite::new(game.bytes_mut(), self).sprite_check_tile_collision(k) != 0
    }
    fn check_damage_to_link(&mut self, game: &mut Game<'_>, k: usize) -> bool {
        Sprite::new(game.bytes_mut(), self).sprite_check_damage_to_link(k)
    }
    fn check_damage_to_link_same_layer(&mut self, game: &mut Game<'_>, k: usize) -> bool {
        Sprite::new(game.bytes_mut(), self).sprite_check_damage_to_link_same_layer(k)
    }
    fn check_damage_to_and_from_link(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_check_damage_to_and_from_link(k);
    }
    fn check_damage_from_link(&mut self, game: &mut Game<'_>, k: usize) -> bool {
        Sprite::new(game.bytes_mut(), self).sprite_check_damage_from_link(k) != 0
    }
    fn direction_to_face_link(&mut self, game: &mut Game<'_>, k: usize) -> u8 {
        Sprite::new(game.bytes_mut(), self)
            .sprite_direction_to_face_link(k)
            .0
    }
    fn direction_to_face_location(&mut self, game: &mut Game<'_>, k: usize, x: u16, y: u16) -> u8 {
        Sprite::new(game.bytes_mut(), self).sprite_direction_to_face_location(k, x, y)
    }
    fn apply_speed_towards_link(&mut self, game: &mut Game<'_>, k: usize, speed: u8) {
        Sprite::new(game.bytes_mut(), self).sprite_apply_speed_towards_link(k, speed);
    }
    fn project_speed_towards_link(&mut self, game: &mut Game<'_>, k: usize, speed: u8) -> (u8, u8) {
        let speed = Sprite::new(game.bytes_mut(), self).sprite_project_speed_towards_link(k, speed);
        (speed.x, speed.y)
    }
    fn project_speed_towards_location(
        &mut self,
        game: &mut Game<'_>,
        k: usize,
        x: u16,
        y: u16,
        speed: u8,
    ) -> (u8, u8) {
        let speed = Sprite::new(game.bytes_mut(), self)
            .sprite_project_speed_towards_location(k, x, y, speed);
        (speed.x, speed.y)
    }
    fn random_number(&mut self, game: &mut Game<'_>) -> u8 {
        crate::misc::get_random_number(game)
    }
    fn prep_cel(&mut self, game: &mut Game<'_>, k: usize) {
        let mut result = PrepCelCoordsRet::default();
        let mut sprite = Sprite::new(game.bytes_mut(), self);
        sprite.sprite_get_16_bit_coords(k);
        sprite.sprite_prep_cel_coord(k, &mut result);
        self.scenes.last_sprite_cel = result;
    }
    fn prep_cel_or_double_ret(&mut self, game: &mut Game<'_>, k: usize) -> Option<(u8, u8, u8)> {
        let mut result = PrepCelCoordsRet::default();
        let mut sprite = Sprite::new(game.bytes_mut(), self);
        sprite.sprite_get_16_bit_coords(k);
        let visible = !sprite.sprite_prep_cel_coord_or_double_ret(k, &mut result);
        self.scenes.last_sprite_cel = result;
        visible.then_some((result.x as u8, result.y as u8, result.flags))
    }
    fn prep_cel_or_double_ret_wide(
        &mut self,
        game: &mut Game<'_>,
        k: usize,
    ) -> Option<(u16, u16, u8)> {
        let mut result = PrepCelCoordsRet::default();
        let visible = !Sprite::new(game.bytes_mut(), self)
            .sprite_prep_cel_coord_or_double_ret(k, &mut result);
        self.scenes.last_sprite_cel = result;
        visible.then_some((result.x, result.y, result.flags))
    }
    fn draw_shadow(&mut self, game: &mut Game<'_>, k: usize) {
        // Preparing the position again would remove a character that is
        // outside of the picture twice.
        let mut info = self.scenes.last_sprite_cel;
        Sprite::new(game.bytes_mut(), self).sprite_draw_shadow(k, &mut info);
    }
    fn draw_shadow_custom(&mut self, game: &mut Game<'_>, k: usize, size: u8) {
        let mut v = self.scenes.last_sprite_cel;
        let mut s = Sprite::new(game.bytes_mut(), self);
        s.sprite_draw_shadow_custom(k, &mut v, size);
        self.scenes.last_sprite_cel = v;
    }
    fn antfairy_draw(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        }
        .sprite_draw_antfairy(k);
    }
    fn antfairy_retile(&mut self, game: &mut Game<'_>, character: u8) {
        let base = crate::cel::current_index(game);
        for entry in base..base + 5 {
            let mut cel = crate::cel::read(game, entry);
            cel.charnum = character;
            cel.flags = (cel.flags & 0xf0) | 2;
            crate::cel::write(game, entry, cel);
        }
    }
    fn show_message_minimal(&mut self, game: &mut Game<'_>) {
        Sprite::new(game.bytes_mut(), self).sprite_show_message_minimal();
    }
    fn extinguish_torch(&mut self, game: &mut Game<'_>, adjust: bool) {
        with_dungeon(self, game, |d| {
            if adjust {
                d.ganon_extinguish_torch_adjust_translucency()
            } else {
                d.ganon_extinguish_torch()
            }
        });
    }
    fn convert_velocity_to_angle(&mut self, x: u8, y: u8) -> u8 {
        Sprite::<Self>::sprite_convert_velocity_to_angle(x, y)
    }
    fn ganon_draw(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        }
        .ganon_draw(k);
    }
    fn garnish_alloc_overwrite_old(&mut self, game: &mut Game<'_>) -> usize {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .garnish_alloc_overwrite_old()
    }
    fn garnish_alloc_overwrite_old_low(&mut self, game: &mut Game<'_>) -> usize {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .garnish_alloc_overwrite_old_low()
    }
    fn spawn_fireball(&mut self, game: &mut Game<'_>, k: usize) -> Option<usize> {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .sprite_spawn_fireball(k)
    }
    fn calculate_sfx_pan(&mut self, game: &mut Game<'_>, k: usize) -> u8 {
        crate::misc::sprite_calculate_sfx_pan(game, self, k)
    }
    fn set_current_cel_char_flags(&mut self, game: &mut Game<'_>, character: u8, high_flags: u8) {
        let e = crate::cel::current_index(game);
        let mut o = crate::cel::read(game, e);
        o.charnum = character;
        o.flags = (o.flags & !0x40) | high_flags;
        crate::cel::write(game, e, o);
    }
    fn set_cel_char_flags(
        &mut self,
        game: &mut Game<'_>,
        entry: usize,
        character: u8,
        high_flags: u8,
    ) {
        let base = crate::cel::current_index(game);
        let mut o = crate::cel::read(game, base + entry);
        o.charnum = character;
        o.flags = (o.flags & 0x3f) | high_flags;
        crate::cel::write(game, base + entry, o);
    }
    fn set_current_cel_y(&mut self, game: &mut Game<'_>, entry: usize, y: u8) {
        let base = crate::cel::current_index(game);
        let mut o = crate::cel::read(game, base + entry);
        o.y = y;
        crate::cel::write(game, base + entry, o);
    }
    fn bounce_from_tile_collision(&mut self, game: &mut Game<'_>, k: usize) -> bool {
        Sprite::new(game.bytes_mut(), self).sprite_bounce_from_tile_collision(k) != 0
    }
    fn attempt_damage_to_link_plus_recoil(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_attempt_damage_to_link_plus_recoil(k);
    }
    fn draw_big_shadow(&mut self, game: &mut Game<'_>, k: usize, animation: u8) {
        const SHADOW: [DrawMultipleData; 15] = [
            DrawMultipleData {
                x: -6,
                y: 19,
                char_flags: 0x086c,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 19,
                char_flags: 0x086c,
                ext: 2,
            },
            DrawMultipleData {
                x: 6,
                y: 19,
                char_flags: 0x086c,
                ext: 2,
            },
            DrawMultipleData {
                x: -5,
                y: 19,
                char_flags: 0x086c,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 19,
                char_flags: 0x086c,
                ext: 2,
            },
            DrawMultipleData {
                x: 5,
                y: 19,
                char_flags: 0x086c,
                ext: 2,
            },
            DrawMultipleData {
                x: -4,
                y: 19,
                char_flags: 0x086c,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 19,
                char_flags: 0x086c,
                ext: 2,
            },
            DrawMultipleData {
                x: 4,
                y: 19,
                char_flags: 0x086c,
                ext: 2,
            },
            DrawMultipleData {
                x: -3,
                y: 19,
                char_flags: 0x086c,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 19,
                char_flags: 0x086c,
                ext: 2,
            },
            DrawMultipleData {
                x: 3,
                y: 19,
                char_flags: 0x086c,
                ext: 2,
            },
            DrawMultipleData {
                x: -2,
                y: 19,
                char_flags: 0x086c,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 19,
                char_flags: 0x086c,
                ext: 2,
            },
            DrawMultipleData {
                x: 2,
                y: 19,
                char_flags: 0x086c,
                ext: 2,
            },
        ];
        let start = usize::from(animation.min(4)) * 3;
        Sprite::new(game.bytes_mut(), self).sprite_draw_multiple(
            k,
            &SHADOW[start..start + 3],
            None,
        );
    }
    fn load_properties(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_prep_load_properties(k);
    }
    fn transmute_to_bomb(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .sprite_transmute_to_bomb(k);
    }
    fn decode_animated_sprite_tile(&mut self, game: &mut Game<'_>, tile: u8) {
        with_gfx(self, game, |g| g.decode_animated_sprite_tile_variable(tile));
    }
    fn draw_multiple_player_deferred(
        &mut self,
        game: &mut Game<'_>,
        k: usize,
        pieces: &[(i8, i8, u16, u8)],
    ) {
        let p = pieces
            .iter()
            .map(|&(x, y, char_flags, ext)| DrawMultipleData {
                x,
                y,
                char_flags,
                ext,
            })
            .collect::<Vec<_>>();
        let mut v = PrepCelCoordsRet::default();
        let mut s = Sprite::new(game.bytes_mut(), self);
        s.sprite_get_16_bit_coords(k);
        s.sprite_draw_multiple_player_deferred(k, &p, Some(&mut v));
        self.scenes.last_sprite_cel = v;
    }
    fn garnish_spawn_sparkle(&mut self, game: &mut Game<'_>, k: usize, x: i8, y: i8) -> usize {
        Sprite::new(game.bytes_mut(), self)
            .sprite_garnish_spawn_sparkle(k, x as u16, y as u16)
            .max(0) as usize
    }
    fn link_cancel_dash(&mut self, game: &mut Game<'_>) {
        if game.get_u8(at::LINK_IS_RUNNING) != 0 {
            for slot in 0..5 {
                if game.get_u8(at::ANCILLA_TYPE + slot) == 0x1e {
                    game.set_u8(at::ANCILLA_TYPE + slot, 0);
                }
            }
            game.set_u8(at::LINK_COUNTDOWN_FOR_DASH, 0);
            game.set_u8(at::LINK_SPEED_SETTING, 0);
            game.set_u8(at::LINK_IS_RUNNING, 0);
            game.set_u8(at::LINK_CANT_CHANGE_DIRECTION, 0);
            game.set_swim_acceleration_mode(SwimAxis::Vertical, 0);
        }
    }
    fn force_prize_drop(&mut self, game: &mut Game<'_>, k: usize, a: u8, b: u8) {
        Sprite::new(game.bytes_mut(), self).force_prize_drop(k, a, usize::from(b));
    }
    fn show_solicited_message(&mut self, game: &mut Game<'_>, k: usize, msg: u16) -> u16 {
        Sprite::new(game.bytes_mut(), self).sprite_show_solicited_message(k, msg)
    }
    fn show_message_unconditional(&mut self, game: &mut Game<'_>, msg: u16) {
        Sprite::new(game.bytes_mut(), self).sprite_show_message_unconditional(msg);
    }
    fn giant_moldorm_draw_segment(&mut self, game: &mut Game<'_>, k: usize, offset: u8) {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .giant_moldorm_draw_segment_c_or_tail(k, offset);
    }
    fn giant_moldorm_draw_segment_ab(&mut self, game: &mut Game<'_>, k: usize, lookback: u8) {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .giant_moldorm_draw_segment_ab(k, lookback);
    }
    fn draw_water_ripple_with_cel_adjust(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .sprite_draw_water_ripple_with_cel_adjust(k);
    }
    fn link_receive_item(&mut self, game: &mut Game<'_>, item: u8, method: u8) {
        game.set_u8(at::ITEM_RECEIPT_METHOD, method);
        crate::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .link_receive_item(item, -1);
    }
    fn behave_as_barrier(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_behave_as_barrier(k);
    }
    fn initialize_secondary_item_minigame(&mut self, game: &mut Game<'_>, which: u8) {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .sprite_initialize_secondary_item_minigame(which);
    }
    fn helmasaur_hammer_overlap(&mut self, game: &mut Game<'_>, k: usize) -> bool {
        let mut hitbox = crate::sprite::SpriteHitBox::default();
        let sprite = Sprite::new(game.bytes_mut(), self);
        sprite.player_setup_action_hit_box(&mut hitbox);
        let old_y = game.get_u8(at::SPRITE_Y_LO + k);
        game.set_u8(at::SPRITE_Y_LO + k, old_y.wrapping_add(8));
        Sprite::new(game.bytes_mut(), self).sprite_setup_hit_box(k, &mut hitbox);
        game.set_u8(at::SPRITE_Y_LO + k, old_y);
        Sprite::<Self>::check_if_hit_boxes_overlap(&hitbox)
    }
    fn helmasaur_bomb_overlap(&mut self, game: &mut Game<'_>, k: usize, j: usize) -> bool {
        let mut hitbox = crate::sprite::SpriteHitBox::default();
        Sprite::new(game.bytes_mut(), self).sprite_setup_hit_box(k, &mut hitbox);
        let x = (u16::from(game.get_u8(at::ANCILLA_X_LO + j))
            | u16::from(game.get_u8(at::ANCILLA_X_HI + j)) << 8)
            .wrapping_sub(6);
        let y = (u16::from(game.get_u8(at::ANCILLA_Y_LO + j))
            | u16::from(game.get_u8(at::ANCILLA_Y_HI + j)) << 8)
            .wrapping_sub(u16::from(game.get_u8(at::ANCILLA_Z + j)));
        [hitbox.r0_xlo, hitbox.r8_xhi] = x.to_le_bytes();
        [hitbox.r1_ylo, hitbox.r9_yhi] = y.to_le_bytes();
        hitbox.r2 = 2;
        hitbox.r3 = 15;
        Sprite::<Self>::check_if_hit_boxes_overlap(&hitbox)
    }
    fn manually_set_death_flag_uw(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_manually_set_death_flag_uw(k);
    }
    fn trinexx_flash_shell_palette(&mut self, game: &mut Game<'_>, blue: bool, flash: bool) {
        with_gfx(self, game, |g| match (blue, flash) {
            (true, true) => g.trinexx_flash_shell_palette_blue(),
            (true, false) => g.trinexx_unflash_shell_palette_blue(),
            (false, true) => g.trinexx_flash_shell_palette_red(),
            (false, false) => g.trinexx_unflash_shell_palette_red(),
        });
    }
    fn draw_multiple(&mut self, game: &mut Game<'_>, k: usize, pieces: &[(i8, i8, u16, u8)]) {
        let pieces = pieces
            .iter()
            .map(|&(x, y, char_flags, ext)| DrawMultipleData {
                x,
                y,
                char_flags,
                ext,
            })
            .collect::<Vec<_>>();
        let mut result = PrepCelCoordsRet::default();
        let mut sprite = Sprite::new(game.bytes_mut(), self);
        sprite.sprite_draw_multiple(k, &pieces, Some(&mut result));
        self.scenes.last_sprite_cel = result;
    }
    fn correct_cel_entries(&mut self, game: &mut Game<'_>, k: usize, count: usize, size: u8) {
        Sprite::new(game.bytes_mut(), self).sprite_correct_cel_entries(k, count, size);
    }
    fn last_draw_info(&self) -> PrepCelCoordsRet {
        self.scenes.last_sprite_cel
    }
    fn draw_single_large(&mut self, game: &mut Game<'_>, k: usize) {
        let mut sprite = Sprite::new(game.bytes_mut(), self);
        sprite.sprite_draw_single_large(k);
    }
    fn draw_single_small(&mut self, game: &mut Game<'_>, k: usize) {
        let mut sprite = Sprite::new(game.bytes_mut(), self);
        sprite.sprite_get_16_bit_coords(k);
        sprite.sprite_draw_single_small(k);
    }
    fn get_16bit_coords(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_get_16_bit_coords(k);
    }
    fn is_right_of_link(&mut self, game: &mut Game<'_>, k: usize) -> (u8, i8) {
        let v = Sprite::new(game.bytes_mut(), self).sprite_is_right_of_link(k);
        (v.a, v.b as i8)
    }
    fn is_below_link(&mut self, game: &mut Game<'_>, k: usize) -> u8 {
        Sprite::new(game.bytes_mut(), self)
            .sprite_is_below_link(k)
            .a
    }
    fn cel_allocate_region_a(&mut self, game: &mut Game<'_>, bytes: u8) {
        Sprite::new(game.bytes_mut(), self).cel_allocate_from_region_a(bytes);
    }
    fn cel_allocate_region_b(&mut self, game: &mut Game<'_>, bytes: u8) {
        Sprite::new(game.bytes_mut(), self).cel_allocate_from_region_b(bytes);
    }
    fn cel_allocate_region_c(&mut self, game: &mut Game<'_>, bytes: u8) {
        Sprite::new(game.bytes_mut(), self).cel_allocate_from_region_c(bytes);
    }
    fn pikit_draw(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .pikit_draw(k);
    }
    fn bomber_draw(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .bomber_draw(k);
    }
    fn draw_zirro_bomb(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .sprite_draw_zirro_bomb(k);
    }
    fn zirro_drop_bomb(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank2b::SpriteMainBank2b {
            game,
            runtime: self,
        }
        .zirro_drop_bomb(k);
    }
}

impl crate::sprite_main_bank2b::SpriteMainBank2bRuntime for NativeGameServices<'_> {
    fn move_xyz(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_move_xyz(k);
    }
    fn check_if_link_is_busy(&mut self, game: &mut Game<'_>) -> bool {
        Sprite::new(game.bytes_mut(), self).sprite_check_if_link_is_busy()
    }
    fn check_if_room_is_clear(&mut self, game: &mut Game<'_>) -> bool {
        Sprite::new(game.bytes_mut(), self).sprite_check_if_room_is_clear()
    }
    fn check_if_screen_is_clear(&mut self, game: &mut Game<'_>) -> bool {
        Sprite::new(game.bytes_mut(), self).sprite_check_if_screen_is_clear()
    }
    fn player_setup_action_hit_box(
        &mut self,
        game: &mut Game<'_>,
        hb: &mut crate::sprite::SpriteHitBox,
    ) {
        Sprite::new(game.bytes_mut(), self).player_setup_action_hit_box(hb);
    }
    fn hit_boxes_overlap(&mut self, hb: &crate::sprite::SpriteHitBox) -> bool {
        Sprite::<Self>::check_if_hit_boxes_overlap(hb)
    }
    fn setup_sprite_hit_box(
        &mut self,
        game: &mut Game<'_>,
        k: usize,
        hb: &mut crate::sprite::SpriteHitBox,
    ) {
        Sprite::new(game.bytes_mut(), self).sprite_setup_hit_box(k, hb);
    }
    fn give_damage(&mut self, game: &mut Game<'_>, k: usize, damage: u8, hit_timer: u8) {
        Sprite::new(game.bytes_mut(), self).sprite_give_damage(k, damage, hit_timer);
    }
    fn player_bee_hone_in_on_target(&mut self, game: &mut Game<'_>, target: usize, bee: usize) {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .player_bee_hone_in_on_target(target, bee);
    }
    fn spawn_sparkle(&mut self, game: &mut Game<'_>, k: usize, x: i8, y: i8) {
        let _ =
            Sprite::new(game.bytes_mut(), self).sprite_garnish_spawn_sparkle(k, x as u16, y as u16);
    }
    fn spawn_bee_sparkle(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .sprite_spawn_sparkle_garnish(k);
    }
    fn spawn_sparkle_limited(&mut self, game: &mut Game<'_>, k: usize, x: i8, y: i8) {
        Sprite::new(game.bytes_mut(), self)
            .sprite_garnish_spawn_sparkle_limited(k, x as u16, y as u16);
    }
    fn spawn_poof_garnish(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .sprite_spawn_poof_garnish(k);
    }
    fn get_tile_attribute(&mut self, game: &mut Game<'_>, x: &mut u16, y: u16) -> u8 {
        Sprite::new(game.bytes_mut(), self).get_tile_attribute(0, x, y)
    }
    fn draw_distress(&mut self, game: &mut Game<'_>, k: usize) {
        let frame = game.get_u8(at::FRAME_COUNTER);
        let mut info = PrepCelCoordsRet::default();
        let mut sprite = Sprite::new(game.bytes_mut(), self);
        // PinkBall_Distress in C reuses cur_sprite_x/y from the earlier
        // Sprite_TimersAndCel call, even after Sprite_MoveXYZ changed its
        // stored coordinates this frame.
        if !sprite.sprite_prep_cel_coord_or_double_ret(k, &mut info) {
            sprite.sprite_draw_distress_custom(info.x, info.y, frame);
        }
    }
    fn guruguru_bar_sin(&mut self, angle: u16, radius: u8) -> i8 {
        crate::sprite_main_bank0::SpriteMainBank0::<Self>::guruguru_bar_sin(angle, radius)
    }
    fn convert_velocity_to_angle(&mut self, x: i8, y: i8) -> u8 {
        Sprite::<Self>::sprite_convert_velocity_to_angle(x as u8, y as u8)
    }
    fn arrgi_sin(&mut self, angle: u16, radius: u8) -> i8 {
        crate::sprite_main_bank0::SpriteMainBank0::<Self>::arrgi_sin(angle, radius)
    }
    fn draw_large_shadow2(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        }
        .sprite_draw_large_shadow2(k);
    }
    fn show_message(&mut self, game: &mut Game<'_>, message: u16) {
        Sprite::new(game.bytes_mut(), self).sprite_show_message_unconditional(message);
    }
    fn show_message_quietly(&mut self, game: &mut Game<'_>, message: u16) {
        game.set_u16(at::DIALOGUE_MESSAGE_INDEX, message);
        Sprite::new(game.bytes_mut(), self).sprite_show_message_minimal();
    }
    fn queue_sfx2(&mut self, game: &mut Game<'_>, k: usize, sfx: u8) {
        crate::misc::sprite_sfx2_with_pan(game, self, k, sfx);
    }
    fn queue_sfx3(&mut self, game: &mut Game<'_>, k: usize, sfx: u8) {
        crate::misc::sprite_sfx3_with_pan(game, self, k, sfx);
    }
    fn link_receive_item(&mut self, game: &mut Game<'_>, item: u8) {
        crate::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .link_receive_item(item, -1);
    }
    fn rapid_terminate_receive_item(&mut self, game: &mut Game<'_>) {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .shop_keeper_rapid_terminate_receive_item();
    }
    fn link_handle_velocity(&mut self, game: &mut Game<'_>) {
        crate::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .link_handle_velocity();
    }
    fn link_handle_moving_animation(&mut self, game: &mut Game<'_>) {
        crate::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .link_handle_moving_animation_full_long_entry();
    }
    fn handle_indoor_camera_and_doors(&mut self, game: &mut Game<'_>) {
        crate::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .handle_indoor_camera_and_doors();
    }
    fn link_reset_properties_a(&mut self, game: &mut Game<'_>) {
        crate::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .link_reset_properties_a();
    }
    fn halt_all_movement(&mut self, game: &mut Game<'_>) {
        Sprite::new(game.bytes_mut(), self).sprite_halt_all_movement();
    }
    fn load_follower_graphics(&mut self, game: &mut Game<'_>) {
        with_gfx(self, game, |gfx| gfx.load_follower_graphics());
    }
    fn become_follower(&mut self, game: &mut Game<'_>, k: usize) {
        crate::tagalong::sprite_become_follower(game, self, k);
    }
    fn track_body_to_head(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_track_body_to_head(k);
    }
    fn set_enemy_damage(&mut self, game: &mut Game<'_>, index: usize, value: u8) {
        game.set_u8(at::ENEMY_DAMAGE_DATA + index, value);
    }
    fn update_common_tile(&mut self, game: &mut Game<'_>, x: u16, y: u16, tile: u8) {
        with_dungeon(self, game, |dungeon| {
            dungeon.dungeon_update_tile_map_with_common_tile(x, y, tile);
        });
    }
    fn garnish_alloc_low(&mut self, game: &mut Game<'_>) -> Option<usize> {
        let v = crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .garnish_alloc_low();
        (v >= 0).then_some(v as usize)
    }
    fn garnish_alloc(&mut self, game: &mut Game<'_>) -> Option<usize> {
        let v = crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .garnish_alloc();
        (v >= 0).then_some(v as usize)
    }
    fn garnish_alloc_with_limit(&mut self, game: &mut Game<'_>, limit: usize) -> Option<usize> {
        let v = crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .garnish_alloc_limit(limit as i32);
        (v >= 0).then_some(v as usize)
    }
    fn garnish_alloc_overwrite_old(&mut self, game: &mut Game<'_>) -> usize {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .garnish_alloc_overwrite_old()
    }
    fn spawn_dynamic_ex(
        &mut self,
        game: &mut Game<'_>,
        parent: usize,
        kind: u8,
        slots: usize,
    ) -> Option<(usize, u16, u16, u8)> {
        let mut info = SpriteSpawnInfo::default();
        let slot = Sprite::new(game.bytes_mut(), self).sprite_spawn_dynamically_ex(
            parent,
            kind,
            &mut info,
            slots as i32,
        );
        (slot >= 0).then_some((slot as usize, info.r0_x, info.r2_y, info.r4_z))
    }
    fn place_weapon_tink(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_place_weapon_tink(k);
    }
    fn apply_speed_towards_link(&mut self, game: &mut Game<'_>, k: usize, speed: u8) {
        Sprite::new(game.bytes_mut(), self).sprite_apply_speed_towards_link(k, speed);
    }
    fn approach_target_speed(&mut self, game: &mut Game<'_>, k: usize, x: i8, y: i8) {
        Sprite::new(game.bytes_mut(), self).sprite_approach_target_speed(k, x as u8, y as u8);
    }
    fn link_cancel_dash(&mut self, game: &mut Game<'_>) {
        crate::sprite_main_bank2a::SpriteMainBank2aRuntime::link_cancel_dash(self, game);
    }
    fn link_reset_swimming(&mut self, game: &mut Game<'_>) {
        crate::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .link_reset_swimming_state();
    }
    fn spawn_superficial_bomb_blast(&mut self, game: &mut Game<'_>, k: usize) -> Option<usize> {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .sprite_spawn_superficial_bomb_blast(k)
    }
    fn pipe_validate_entry(&mut self, game: &mut Game<'_>) -> bool {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .pipe_validate_entry()
    }
    fn agahnim_warp_shadow_filter(&mut self, game: &mut Game<'_>, index: usize) {
        with_gfx(self, game, |gfx| {
            gfx.agahnim_warp_shadow_filter(index, at::SCENE_PALETTE_SETTING)
        });
    }
    fn agahnim_apply_motion_blur(&mut self, game: &mut Game<'_>, k: usize) -> Option<usize> {
        let slot = crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        }
        .sprite_agahnim_apply_motion_blur(k);
        (slot >= 0).then_some(slot as usize)
    }
    fn spawn_phantom_ganon(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        }
        .sprite_spawn_phantom_ganon(k);
    }
    fn bank2b_prepare_dungeon_exit_from_boss_fight(&mut self, game: &mut Game<'_>) {
        with_dungeon(self, game, |dungeon| {
            dungeon.prepare_dungeon_exit_from_boss_fight()
        });
    }
    fn palette_filter_sp5f(&mut self, game: &mut Game<'_>) {
        with_gfx(self, game, |gfx| gfx.palette_filter_sp5f());
    }
    fn bank2b_place_rupulse_spark(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_place_rupulse_spark_2(k);
    }
    fn bank2b_spawn_big_splash(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .sprite_spawn_big_splash(k);
    }
    fn bank2b_old_mountain_man_draw(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        }
        .old_mountain_man_draw(k);
    }
    fn bank2b_cache_camera_properties(&mut self, game: &mut Game<'_>) {
        crate::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .cache_camera_properties();
    }
    fn draw_big_shadow(&mut self, game: &mut Game<'_>, k: usize) {
        const SHADOW: [DrawMultipleData; 3] = [
            DrawMultipleData {
                x: -6,
                y: 19,
                char_flags: 0x086c,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 19,
                char_flags: 0x086c,
                ext: 2,
            },
            DrawMultipleData {
                x: 6,
                y: 19,
                char_flags: 0x086c,
                ext: 2,
            },
        ];
        let z = u16::from(game.get_u8(at::SPRITE_Z + k));
        game.set_u16(
            at::CUR_SPRITE_Y,
            game.get_u16(at::CUR_SPRITE_Y).wrapping_add(z),
        );
        game.set_u16(
            at::CEL_CUR_PTR,
            game.get_u16(at::CEL_CUR_PTR).wrapping_add(16),
        );
        game.set_u16(
            at::CEL_EXT_CUR_PTR,
            game.get_u16(at::CEL_EXT_CUR_PTR).wrapping_add(4),
        );
        Sprite::new(game.bytes_mut(), self).sprite_draw_multiple(k, &SHADOW, None);
        Sprite::new(game.bytes_mut(), self).sprite_get_16_bit_coords(k);
    }
    fn kholdstare_shell_palette_filtering(&mut self, game: &mut Game<'_>) {
        with_gfx(self, game, |gfx| gfx.kholdstare_shell_palette_filtering());
    }
    fn spawn_lightning(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        }
        .sprite_spawn_lightning(k);
    }
    fn spike_trap_draw(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank2b::SpriteMainBank2b {
            game,
            runtime: self,
        }
        .spike_trap_draw(k);
    }
    fn shopkeeper_draw(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .shopkeeper_draw(k);
    }
    fn maze_game_guy_draw(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .maze_game_guy_draw(k);
    }
    fn babusu_draw(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .babusu_draw(k);
    }
    fn draw_antifairy(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        }
        .sprite_draw_antfairy(k);
    }
    fn add_sword_charge_sparkle(&mut self, game: &mut Game<'_>, k: usize) {
        crate::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .add_sword_charge_sparkle_from(k);
    }
    fn flute_boy_ostrich_draw(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank2b::SpriteMainBank2b {
            game,
            runtime: self,
        }
        .flute_boy_ostrich_draw(k);
    }
    fn wizzbeam(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .sprite_wizzbeam(k);
    }
    fn wizzrobe_draw(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .wizzrobe_draw(k);
    }
    fn laser_beam_build_up_garnish(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank2b::SpriteMainBank2b {
            game,
            runtime: self,
        }
        .laser_beam_build_up_garnish(k);
    }
    fn wallmaster_send_player_to_last_entrance(&mut self, game: &mut Game<'_>) {
        crate::misc::wallmaster_send_player_to_last_entrance(game, self);
    }
    fn link_initialize(&mut self, game: &mut Game<'_>) {
        crate::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .link_initialize();
    }
    fn bee_put_in_bottle(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .bee_put_in_bottle(k);
    }
    fn thief_draw(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        }
        .thief_draw(k);
    }
    fn drinking_guy_draw(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .drinking_guy_draw(k);
    }
    fn goriya_draw(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        }
        .goriya_draw(k);
    }
    fn sprite_94_tile(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank2b::SpriteMainBank2b {
            game,
            runtime: self,
        }
        .sprite_94_tile(k);
    }
    fn spawn_small_splash(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .sprite_spawn_small_splash(k);
    }
    fn spawn_dynamic(
        &mut self,
        game: &mut Game<'_>,
        parent: usize,
        kind: u8,
    ) -> Option<(usize, u16, u16, u8)> {
        let mut info = SpriteSpawnInfo::default();
        let slot =
            Sprite::new(game.bytes_mut(), self).sprite_spawn_dynamically(parent, kind, &mut info);
        (slot >= 0).then_some((slot as usize, info.r0_x, info.r2_y, info.r4_z))
    }
    fn return_if_inactive(&mut self, game: &mut Game<'_>, k: usize) -> bool {
        Sprite::new(game.bytes_mut(), self).sprite_return_if_inactive(k)
    }
    fn return_if_recoiling(&mut self, game: &mut Game<'_>, k: usize) -> bool {
        Sprite::new(game.bytes_mut(), self).sprite_return_if_recoiling(k)
    }
    fn return_if_paused(&mut self, game: &mut Game<'_>, k: usize) -> bool {
        Sprite::new(game.bytes_mut(), self).sprite_return_if_paused(k)
    }
    fn move_xy(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_move_xy(k);
    }
    fn move_x(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_move_x(k);
    }
    fn move_z(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_move_z(k);
    }
    fn check_tile_collision(&mut self, game: &mut Game<'_>, k: usize) -> u8 {
        Sprite::new(game.bytes_mut(), self).sprite_check_tile_collision(k)
    }
    fn random(&mut self, game: &mut Game<'_>) -> u8 {
        crate::misc::get_random_number(game)
    }
    fn project_speed(
        &mut self,
        game: &mut Game<'_>,
        k: usize,
        x: u16,
        y: u16,
        speed: u8,
    ) -> (i8, i8) {
        let v = Sprite::new(game.bytes_mut(), self)
            .sprite_project_speed_towards_location(k, x, y, speed);
        (v.y as i8, v.x as i8)
    }
    fn project_speed_towards_link(&mut self, game: &mut Game<'_>, k: usize, speed: u8) -> (i8, i8) {
        let v = Sprite::new(game.bytes_mut(), self).sprite_project_speed_towards_link(k, speed);
        (v.y as i8, v.x as i8)
    }
    fn check_damage_to_link(&mut self, game: &mut Game<'_>, k: usize) -> bool {
        Sprite::new(game.bytes_mut(), self).sprite_check_damage_to_link(k)
    }
    fn check_damage_same_layer(&mut self, game: &mut Game<'_>, k: usize) -> bool {
        Sprite::new(game.bytes_mut(), self).sprite_check_damage_to_link_same_layer(k)
    }
    fn check_damage_ignore_layer(&mut self, game: &mut Game<'_>, k: usize) -> bool {
        Sprite::new(game.bytes_mut(), self).sprite_check_damage_to_link_ignore_layer(k)
    }
    fn check_damage_to_and_from_link(&mut self, game: &mut Game<'_>, k: usize) -> bool {
        Sprite::new(game.bytes_mut(), self).sprite_check_damage_to_and_from_link(k)
    }
    fn check_damage_from_link(&mut self, game: &mut Game<'_>, k: usize) -> u8 {
        Sprite::new(game.bytes_mut(), self).sprite_check_damage_from_link(k)
    }
    fn direction_to_face_link(&mut self, game: &mut Game<'_>, k: usize) -> u8 {
        Sprite::new(game.bytes_mut(), self)
            .sprite_direction_to_face_link(k)
            .0
    }
    fn is_below_link(&mut self, game: &mut Game<'_>, k: usize) -> u8 {
        Sprite::new(game.bytes_mut(), self)
            .sprite_is_below_link(k)
            .a
    }
    fn is_right_of_link(&mut self, game: &mut Game<'_>, k: usize) -> u8 {
        Sprite::new(game.bytes_mut(), self)
            .sprite_is_right_of_link(k)
            .a
    }
    fn prep_cel(&mut self, game: &mut Game<'_>, k: usize) {
        let mut v = PrepCelCoordsRet::default();
        Sprite::new(game.bytes_mut(), self).sprite_prep_cel_coord(k, &mut v);
    }
    fn firebar_prep_cel(&mut self, game: &mut Game<'_>, k: usize) -> Option<(u16, u16, u8)> {
        let mut v = PrepCelCoordsRet::default();
        let visible =
            !Sprite::new(game.bytes_mut(), self).sprite_prep_cel_coord_or_double_ret(k, &mut v);
        visible.then_some((v.x, v.y, v.flags))
    }
    fn prep_cel_coords(&mut self, game: &mut Game<'_>, k: usize) -> Option<(u16, u16, u8)> {
        let mut v = PrepCelCoordsRet::default();
        let visible =
            !Sprite::new(game.bytes_mut(), self).sprite_prep_cel_coord_or_double_ret(k, &mut v);
        self.scenes.last_sprite_cel = v;
        visible.then_some((v.x, v.y, v.flags))
    }
    fn draw_multiple(
        &mut self,
        game: &mut Game<'_>,
        k: usize,
        pieces: &[crate::sprite_main_bank2b::DrawPiece],
    ) {
        let p = pieces
            .iter()
            .map(|&(x, y, char_flags, ext)| DrawMultipleData {
                x,
                y,
                char_flags,
                ext,
            })
            .collect::<Vec<_>>();
        let mut s = Sprite::new(game.bytes_mut(), self);
        s.sprite_get_16_bit_coords(k);
        let mut info = PrepCelCoordsRet::default();
        s.sprite_draw_multiple(k, &p, Some(&mut info));
        self.scenes.last_sprite_cel = info;
    }
    fn draw_multiple_player_deferred_with_shadow(
        &mut self,
        game: &mut Game<'_>,
        k: usize,
        pieces: &[crate::sprite_main_bank2b::DrawPiece],
    ) {
        let p = pieces
            .iter()
            .map(|&(x, y, char_flags, ext)| DrawMultipleData {
                x,
                y,
                char_flags,
                ext,
            })
            .collect::<Vec<_>>();
        let mut info = PrepCelCoordsRet::default();
        let mut sprite = Sprite::new(game.bytes_mut(), self);
        sprite.sprite_get_16_bit_coords(k);
        sprite.sprite_draw_multiple_player_deferred(k, &p, Some(&mut info));
        sprite.sprite_draw_shadow(k, &mut info);
    }
    fn draw_single_large(&mut self, game: &mut Game<'_>, k: usize) {
        let mut s = Sprite::new(game.bytes_mut(), self);
        s.sprite_draw_single_large(k);
    }
    fn draw_single_small(&mut self, game: &mut Game<'_>, k: usize) {
        let mut s = Sprite::new(game.bytes_mut(), self);
        s.sprite_draw_single_small(k);
    }
    fn allocate_cel_region_b(&mut self, game: &mut Game<'_>, bytes: u8) {
        Sprite::new(game.bytes_mut(), self).cel_allocate_from_region_b(bytes);
    }
    fn allocate_cel_region_c(&mut self, game: &mut Game<'_>, bytes: u8) {
        Sprite::new(game.bytes_mut(), self).cel_allocate_from_region_c(bytes);
    }
    fn allocate_cel_defer_to_player(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).cel_allocate_defer_to_player(k);
    }
    fn get_16bit_coords(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_get_16_bit_coords(k);
    }
    fn draw_shadow(&mut self, game: &mut Game<'_>, k: usize) {
        let mut info = self.scenes.last_sprite_cel;
        Sprite::new(game.bytes_mut(), self).sprite_draw_shadow(k, &mut info);
    }
    fn draw_shadow_custom(&mut self, game: &mut Game<'_>, k: usize, y: u8) {
        let mut info = self.scenes.last_sprite_cel;
        Sprite::new(game.bytes_mut(), self).sprite_draw_shadow_custom(k, &mut info, y);
    }
    fn correct_cel_entries(&mut self, game: &mut Game<'_>, k: usize, count: u8, value: u8) {
        Sprite::new(game.bytes_mut(), self).sprite_correct_cel_entries(
            k,
            usize::from(count),
            value,
        );
    }
    fn behave_as_barrier(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_behave_as_barrier(k);
    }
    fn show_solicited_message(&mut self, game: &mut Game<'_>, k: usize, msg: u16) -> u16 {
        Sprite::new(game.bytes_mut(), self).sprite_show_solicited_message(k, msg)
    }
    fn show_message_on_contact(&mut self, game: &mut Game<'_>, k: usize, msg: u16) -> u16 {
        Sprite::new(game.bytes_mut(), self).sprite_show_message_on_contact(k, msg)
    }
    fn attempt_damage_to_link_plus_recoil(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_attempt_damage_to_link_plus_recoil(k);
    }
    fn manually_set_death_flag_uw(&mut self, game: &mut Game<'_>, k: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_manually_set_death_flag_uw(k);
    }
    fn nullify_hookshot_drag(&mut self, game: &mut Game<'_>, _: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_nullify_hookshot_drag();
    }
    fn repel_dash(&mut self, game: &mut Game<'_>, _: usize) {
        crate::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .sprite_repel_dash();
    }
    fn draw_large_water_turbulence(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .sprite_draw_large_water_turbulence(k);
    }
    fn kiki_lying_in_wait(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .kiki_lying_in_wait(k);
    }
    fn bank2b_stalfos_draw(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .stalfos_draw(k);
    }
    fn bank2b_zazak_draw(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .zazak_draw(k);
    }
    fn freezor_draw(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .freezor_draw(k);
    }
    fn crystal_maiden_draw(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .crystal_maiden_draw(k);
    }
    fn mothula_draw(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .mothula_draw(k);
    }
    fn kholdstare_draw(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .kholdstare_draw(k);
    }
}

impl crate::tagalong::TagalongHooks for NativeGameServices<'_> {
    fn enhanced_features0(&self) -> u32 {
        self.enhanced_features0
    }

    fn project_speed_towards_player(
        &mut self,
        game: &mut Game<'_>,
        ancilla: usize,
        speed: u8,
    ) -> crate::tagalong::ProjectSpeed {
        let value = crate::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .project_speed_towards_player(ancilla, speed);
        crate::tagalong::ProjectSpeed {
            x: value.x,
            y: value.y,
        }
    }

    fn ancilla_move_y(&mut self, game: &mut Game<'_>, ancilla: usize) {
        crate::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .move_y(ancilla);
    }

    fn ancilla_move_x(&mut self, game: &mut Game<'_>, ancilla: usize) {
        crate::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .move_x(ancilla);
    }

    fn show_text_message(&mut self, game: &mut Game<'_>) {
        crate::misc::main_show_text_message(game);
    }

    fn add_super_bomb_explosion(&mut self, game: &mut Game<'_>, kind: u8, arg: u8) -> i32 {
        crate::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .add_super_bomb_explosion(kind, arg)
        .map_or(-1, |slot| slot as i32)
    }

    fn old_man_revert_to_sprite(&mut self, game: &mut Game<'_>, history: usize) {
        crate::sprite_main_bank2b::SpriteMainBank2b {
            game,
            runtime: self,
        }
        .old_man_revert_to_sprite(history);
    }

    fn sprite_spawn_dynamically(&mut self, game: &mut Game<'_>, source: usize, kind: u8) -> i32 {
        let mut info = SpriteSpawnInfo::default();
        Sprite::new(game.bytes_mut(), self).sprite_spawn_dynamically(source, kind, &mut info)
    }

    fn sprite_prep_load_properties(&mut self, game: &mut Game<'_>, sprite: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_prep_load_properties(sprite);
    }
}

impl crate::overlord::OverlordHooks for NativeGameServices<'_> {
    fn random_number(&mut self, game: &mut Game<'_>) -> u8 {
        crate::misc::get_random_number(game)
    }

    fn spawn_sprite(
        &mut self,
        game: &mut Game<'_>,
        source: usize,
        sprite_type: u8,
        highest_slot: usize,
    ) -> Option<(usize, crate::overlord::SpawnInfo)> {
        let mut info = SpriteSpawnInfo::default();
        let slot = Sprite::new(game.bytes_mut(), self).sprite_spawn_dynamically_ex(
            source,
            sprite_type,
            &mut info,
            highest_slot as i32,
        );
        (slot >= 0).then_some((
            slot as usize,
            crate::overlord::SpawnInfo {
                overlord_x: info.r5_overlord_x,
                overlord_y: info.r7_overlord_y,
            },
        ))
    }

    fn tile_attribute(&mut self, game: &mut Game<'_>, floor: u8, x: &mut u16, y: u16) -> u8 {
        SpriteMainBank0Runtime::get_tile_attribute(self, game, floor, x, y)
    }

    fn garnish_alloc(&mut self, game: &mut Game<'_>) -> Option<usize> {
        game.garnishes().find_free_slot()
    }

    fn calculate_sfx_pan(&mut self, game: &mut Game<'_>, x: u8) -> u8 {
        crate::misc::calculate_sfx_pan_arbitrary(game, x)
    }

    fn queue_sfx2_with_pan(&mut self, game: &mut Game<'_>, sprite: usize, sfx: u8) {
        SpriteMainBank0Runtime::queue_sfx2_with_pan(self, game, sprite, sfx);
    }

    fn queue_sfx3_with_pan(&mut self, game: &mut Game<'_>, sprite: usize, sfx: u8) {
        SpriteMainBank0Runtime::queue_sfx3_with_pan(self, game, sprite, sfx);
    }

    fn transmute_to_bomb(&mut self, game: &mut Game<'_>, sprite: usize) {
        game.set_u8(at::SPRITE_TYPE + sprite, 0x4a);
        game.set_u8(at::SPRITE_C + sprite, 1);
        game.set_u8(at::SPRITE_DELAY_AUX1 + sprite, 0xff);
        game.set_u8(at::SPRITE_FLAGS3 + sprite, 0x18);
        game.set_u8(at::SPRITE_CEL_FLAGS + sprite, 8);
        game.set_u8(at::SPRITE_HEALTH + sprite, 0);
    }

    fn sinus_lookup(&self, angle: u8) -> u16 {
        crate::sprite_main_bank0::SINUS_LOOKUP_TABLE[usize::from(angle)]
    }
}

impl SpriteMainBank0Runtime for NativeGameServices<'_> {
    fn sprite_active_cross_bank(&mut self, game: &mut Game<'_>, slot: usize, kind: u8) {
        if (crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        })
        .dispatch_active_local(slot, kind)
        {
            return;
        }
        if (crate::sprite_main_bank2b::SpriteMainBank2b {
            game,
            runtime: self,
        })
        .dispatch_active(slot, kind)
        {
            return;
        }
        let is_known = (crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        })
        .dispatch_active(slot, kind);
        assert!(is_known, "no routine for characters of kind {kind:#x}");
    }
    fn sprite_prep_cross_bank(&mut self, game: &mut Game<'_>, slot: usize, kind: u8) {
        let _ = kind;
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .sprite_module_initialize_after_properties(slot);
    }
    fn draw_moldorm_segment(
        &mut self,
        game: &mut Game<'_>,
        slot: usize,
        pieces: &[DrawMultipleData; 4],
    ) {
        self.draw_multiple(game, slot, pieces);
    }
    fn show_solicited_message(&mut self, game: &mut Game<'_>, slot: usize, message: u16) -> u16 {
        Sprite::new(game.bytes_mut(), self).sprite_show_solicited_message(slot, message)
    }
    fn show_message_unconditional(&mut self, game: &mut Game<'_>, message: u16) {
        Sprite::new(game.bytes_mut(), self).sprite_show_message_unconditional(message);
    }
    fn fortune_teller_perform_pseudo_science(&mut self, game: &mut Game<'_>, slot: usize) {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .fortune_teller_perform_pseudo_science(slot);
    }
    fn show_message_on_contact(&mut self, game: &mut Game<'_>, slot: usize, message: u16) -> u16 {
        Sprite::new(game.bytes_mut(), self).sprite_show_message_on_contact(slot, message)
    }
    fn link_reset_properties_a(&mut self, game: &mut Game<'_>) {
        crate::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .link_reset_properties_a();
    }
    fn add_tossed_pond_item(&mut self, game: &mut Game<'_>, item: u8) {
        let _ = crate::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .add_tossed_pond_item(0x28, item, 5);
    }
    fn hud_refresh_icon(&mut self, game: &mut Game<'_>) {
        crate::hud::Hud {
            game,
            runtime: self,
        }
        .refresh_icon();
    }
    fn palette_assert_translucency_swap(&mut self, game: &mut Game<'_>) {
        with_gfx(self, game, |g| g.palette_assert_translucency_swap());
    }
    fn palette_filter_wish_ponds(&mut self, game: &mut Game<'_>) {
        with_gfx(self, game, |g| g.palette_filter_wish_ponds());
    }
    fn palette_filter_sp5f(&mut self, game: &mut Game<'_>) {
        with_gfx(self, game, |g| g.palette_filter_sp5f());
    }
    fn palette_revert_translucency_swap(&mut self, game: &mut Game<'_>) {
        with_gfx(self, game, |g| g.palette_revert_translucency_swap());
    }
    fn palette_filter_restore_sp5f(&mut self, game: &mut Game<'_>) {
        with_gfx(self, game, |g| g.palette_filter_restore_sp5f());
    }
    fn link_receive_item(&mut self, game: &mut Game<'_>, item: u8, arg: u8) {
        game.set_u8(at::ITEM_RECEIPT_METHOD, arg);
        crate::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .link_receive_item(item, -1);
    }
    fn queue_sfx1_with_pan(&mut self, game: &mut Game<'_>, slot: usize, sound: u8) {
        crate::misc::sprite_sfx1_with_pan(game, self, slot, sound);
    }
    fn movable_mantle_draw(&mut self, game: &mut Game<'_>, slot: usize) {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .movable_mantle_draw(slot);
    }
    fn sprite_repel_dash(&mut self, game: &mut Game<'_>) {
        crate::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .sprite_repel_dash();
    }
    fn draw_guard_head(
        &mut self,
        game: &mut Game<'_>,
        slot: usize,
        info: &PrepCelCoordsRet,
        cel_offset: usize,
    ) {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .sprite_draw_guard_head(slot, info, cel_offset);
    }
    fn draw_bnc_body(
        &mut self,
        game: &mut Game<'_>,
        slot: usize,
        info: &PrepCelCoordsRet,
        cel_offset: usize,
    ) {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .sprite_draw_bnc_body(slot, info, cel_offset);
    }
    fn draw_bnc_flail(&mut self, game: &mut Game<'_>, slot: usize, info: &PrepCelCoordsRet) {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .sprite_draw_bnc_flail(slot, info);
    }
    fn draw_shadow_custom(
        &mut self,
        game: &mut Game<'_>,
        slot: usize,
        info: &PrepCelCoordsRet,
        size: u8,
    ) {
        let mut info = *info;
        Sprite::new(game.bytes_mut(), self).sprite_draw_shadow_custom(slot, &mut info, size);
    }
    fn sprite_cannonball(&mut self, game: &mut Game<'_>, slot: usize) {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .sprite_cannonball(slot);
    }
    fn bee_handle_interactions(&mut self, game: &mut Game<'_>, slot: usize) {
        crate::sprite_main_bank2b::SpriteMainBank2b {
            game,
            runtime: self,
        }
        .bee_handle_interactions(slot);
    }
    fn sprite_find_empty_bottle(&mut self, game: &mut Game<'_>) -> i32 {
        crate::sprite_main_bank2b::SpriteMainBank2b {
            game,
            runtime: self,
        }
        .sprite_find_empty_bottle()
    }
    fn wizzbeam_draw(&mut self, game: &mut Game<'_>, slot: usize) {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .wizzbeam_draw(slot);
    }
    fn load_follower_graphics(&mut self, game: &mut Game<'_>) {
        with_gfx(self, game, |g| g.load_follower_graphics());
    }
    fn follower_initialize(&mut self, game: &mut Game<'_>) {
        crate::tagalong::initialize(game, self);
    }
    fn sprite_sidenexx(&mut self, game: &mut Game<'_>, slot: usize) {
        crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        }
        .sprite_sidenexx(slot);
    }
    fn trinexx_fire_add_fire_garnish(&mut self, game: &mut Game<'_>, slot: usize) {
        crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        }
        .sprite_trinexx_fire_add_fire_garnish(slot);
    }
    fn sprite_cc_cd_common(&mut self, game: &mut Game<'_>, slot: usize) {
        crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        }
        .sprite_cc_cd_common(slot);
    }
    fn sprite_cd_spawn_garnish(&mut self, game: &mut Game<'_>, slot: usize) {
        crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        }
        .sprite_cd_spawn_garnish(slot);
    }
    fn draw_multiple_player_deferred(
        &mut self,
        game: &mut Game<'_>,
        slot: usize,
        pieces: &[DrawMultipleData; 4],
    ) {
        let mut info = PrepCelCoordsRet::default();
        let mut sprite = Sprite::new(game.bytes_mut(), self);
        sprite.sprite_get_16_bit_coords(slot);
        sprite.sprite_draw_multiple_player_deferred(slot, pieces, Some(&mut info));
    }
    fn helmasaur_fireball_tri_split(&mut self, game: &mut Game<'_>, slot: usize) {
        crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        }
        .helmasaur_fireball_tri_split(slot);
    }
    fn helmasaur_fireball_quad_split(&mut self, game: &mut Game<'_>, slot: usize) {
        crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        }
        .helmasaur_fireball_quad_split(slot);
    }
    fn archery_game_guy_draw(&mut self, game: &mut Game<'_>, slot: usize) {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .archery_game_guy_draw(slot);
    }
    fn link_cancel_dash(&mut self, game: &mut Game<'_>) {
        crate::sprite_main_bank2a::SpriteMainBank2aRuntime::link_cancel_dash(self, game);
    }
    fn sprite_show_message_minimal(&mut self, game: &mut Game<'_>) {
        Sprite::new(game.bytes_mut(), self).sprite_show_message_minimal();
    }
    fn sprite_initialize_secondary_item_minigame(&mut self, game: &mut Game<'_>, kind: u8) {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .sprite_initialize_secondary_item_minigame(kind);
    }
    fn sprite_direction_and_deltas(&mut self, game: &mut Game<'_>, slot: usize) -> (u8, u8, u8) {
        let result = Sprite::new(game.bytes_mut(), self).sprite_direction_to_face_link(slot);
        (result.0, result.1.a, result.1.b)
    }
    fn sprite_check_damage_to_and_from_link_result(
        &mut self,
        game: &mut Game<'_>,
        slot: usize,
    ) -> bool {
        Sprite::new(game.bytes_mut(), self).sprite_check_damage_to_and_from_link(slot)
    }
    fn sprite_spawn_fireball(&mut self, game: &mut Game<'_>, slot: usize) {
        let _ = crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .sprite_spawn_fireball(slot);
    }
    fn sprite_spawn_probe_always(&mut self, game: &mut Game<'_>, slot: usize, angle: u8) {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .sprite_spawn_probe_always(slot, angle);
    }
    fn sprite_book_of_mudora(&mut self, game: &mut Game<'_>, slot: usize) {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .sprite_book_of_mudora(slot);
    }
    fn sprite_lumberjack_tree(&mut self, game: &mut Game<'_>, slot: usize) {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .sprite_lumberjack_tree(slot);
    }
    fn fireball_spawn_trail_garnish(&mut self, game: &mut Game<'_>, slot: usize) {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .fireball_spawn_trail_garnish(slot);
    }
    fn sprite_place_repulse_spark_2(&mut self, game: &mut Game<'_>, slot: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_place_rupulse_spark_2(slot);
    }
    fn sprite_zora_regurgitate_flippers(&mut self, game: &mut Game<'_>, slot: usize) {
        crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        }
        .sprite_zora_regurgitate_flippers(slot);
    }
    fn toppo_flustered(&mut self, game: &mut Game<'_>, slot: usize) {
        crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        }
        .toppo_flustered(slot);
    }
    fn probe_check_tile_solidity(&mut self, game: &mut Game<'_>, slot: usize) -> bool {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .probe_check_tile_solidity(slot)
    }
    fn priest_draw(&mut self, game: &mut Game<'_>, slot: usize) {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .priest_draw(slot);
    }
    fn uncle_draw(&mut self, game: &mut Game<'_>, slot: usize) {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .uncle_draw(slot);
    }
    fn draw_multiple_player_deferred_slice(
        &mut self,
        game: &mut Game<'_>,
        slot: usize,
        pieces: &[DrawMultipleData],
    ) -> PrepCelCoordsRet {
        let mut info = PrepCelCoordsRet::default();
        let mut sprite = Sprite::new(game.bytes_mut(), self);
        sprite.sprite_get_16_bit_coords(slot);
        sprite.sprite_draw_multiple_player_deferred(slot, pieces, Some(&mut info));
        info
    }
    fn lady_draw(&mut self, game: &mut Game<'_>, slot: usize) {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .lady_draw(slot);
    }
    fn sprite_chicken_lady(&mut self, game: &mut Game<'_>, slot: usize) {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .sprite_chicken_lady(slot);
    }
    fn snitch_spawn_guard(&mut self, game: &mut Game<'_>, slot: usize) {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .snitch_spawn_guard(slot);
    }
    fn overworld_draw_wooden_door(&mut self, game: &mut Game<'_>, position: u16, open: bool) {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .overworld_draw_wooden_door(position, open);
    }
    fn running_boy_spawn_dust_garnish(&mut self, game: &mut Game<'_>, slot: usize) {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .running_boy_spawn_dust_garnish(slot);
    }
    fn bottle_merchant_detect_fish(&mut self, game: &mut Game<'_>, slot: usize) {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .bottle_merchant_detect_fish(slot);
    }
    fn bottle_merchant_buy_bee(&mut self, game: &mut Game<'_>, slot: usize) {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .bottle_merchant_buy_bee(slot);
    }
    fn bottle_merchant_buy_fish(&mut self, game: &mut Game<'_>, slot: usize) {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .bottle_merchant_buy_fish(slot);
    }
    fn crystal_maiden_draw(&mut self, game: &mut Game<'_>, slot: usize) {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .crystal_maiden_draw(slot);
    }
    fn save_palace_deaths(&mut self, game: &mut Game<'_>) {
        with_dungeon(self, game, |d| d.save_palace_deaths());
    }
    fn dungeon_flag_room_data_quadrants(&mut self, game: &mut Game<'_>) {
        with_dungeon(self, game, |d| d.dungeon_flag_room_data_quadrants());
    }
    fn sprite_become_follower(&mut self, game: &mut Game<'_>, slot: usize) {
        crate::tagalong::sprite_become_follower(game, self, slot);
    }
    fn sprite_load_graphics_properties_light_world_only(&mut self, game: &mut Game<'_>) {
        crate::overworld::sprite_load_graphics_properties_light_world_only(game, self.assets);
    }
    fn decode_animated_sprite_tile_variable(&mut self, game: &mut Game<'_>, index: u8) {
        with_gfx(self, game, |g| {
            g.decode_animated_sprite_tile_variable(index)
        });
    }
    fn sprite_draw_water_ripple_with_cel_adjust(&mut self, game: &mut Game<'_>, slot: usize) {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .sprite_draw_water_ripple_with_cel_adjust(slot);
    }
    fn sprite_spawn_water_splash(&mut self, game: &mut Game<'_>, slot: usize) {
        let _ = crate::sprite_main_bank2a::SpriteMainBank2a {
            game,
            runtime: self,
        }
        .sprite_spawn_water_splash(slot);
    }
    fn dust_cloud_draw(&mut self, game: &mut Game<'_>, slot: usize) {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .dust_cloud_draw(slot);
    }
    fn medallion_tablet_draw(&mut self, game: &mut Game<'_>, slot: usize) {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .medallion_tablet_draw(slot);
    }
    fn bombos_tablet_start_cutscene(&mut self, game: &mut Game<'_>) {
        crate::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .bombos_tablet_start_cutscene();
    }
    fn ether_tablet_start_cutscene(&mut self, game: &mut Game<'_>) {
        crate::player::Player {
            game,
            runtime: self,
            applied_movement_to_camera: false,
        }
        .ether_tablet_start_cutscene();
    }
    fn landmine_hitboxes_overlap(&mut self, game: &mut Game<'_>, slot: usize) -> bool {
        let mut hitbox = crate::sprite::SpriteHitBox::default();
        let sprite = Sprite::new(game.bytes_mut(), self);
        sprite.player_setup_action_hit_box(&mut hitbox);
        sprite.sprite_setup_hit_box(slot, &mut hitbox);
        Sprite::<Self>::check_if_hit_boxes_overlap(&hitbox)
    }
    fn zora_fireball_shield_overlap(
        &mut self,
        game: &mut Game<'_>,
        slot: usize,
        x: u16,
        y: u16,
        width: u8,
        height: u8,
    ) -> bool {
        let mut hitbox = crate::sprite::SpriteHitBox::default();
        Sprite::new(game.bytes_mut(), self).sprite_setup_hit_box(slot, &mut hitbox);
        [hitbox.r0_xlo, hitbox.r8_xhi] = x.to_le_bytes();
        [hitbox.r1_ylo, hitbox.r9_yhi] = y.to_le_bytes();
        hitbox.r2 = width;
        hitbox.r3 = height;
        Sprite::<Self>::check_if_hit_boxes_overlap(&hitbox)
    }
    fn sprite_bomb_hitbox_overlaps(
        &mut self,
        game: &mut Game<'_>,
        slot: usize,
        x: u16,
        y: u16,
        size: u8,
    ) -> bool {
        let mut hitbox = crate::sprite::SpriteHitBox::default();
        [hitbox.r0_xlo, hitbox.r8_xhi] = x.to_le_bytes();
        [hitbox.r1_ylo, hitbox.r9_yhi] = y.to_le_bytes();
        hitbox.r2 = size;
        hitbox.r3 = size;
        Sprite::new(game.bytes_mut(), self).sprite_setup_hit_box(slot, &mut hitbox);
        Sprite::<Self>::check_if_hit_boxes_overlap(&hitbox)
    }
    fn sprite_return_if_lifted(&mut self, game: &mut Game<'_>, slot: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_return_if_lifted(slot);
    }

    fn draw_single_large(&mut self, game: &mut Game<'_>, slot: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_draw_single_large(slot);
    }

    fn draw_single_small(&mut self, game: &mut Game<'_>, slot: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_draw_single_small(slot);
    }

    fn queue_sfx2_with_pan(&mut self, game: &mut Game<'_>, slot: usize, sound: u8) {
        let x = u16::from(game.get_u8(at::SPRITE_X_LO + slot))
            | (u16::from(game.get_u8(at::SPRITE_X_HI + slot)) << 8);
        crate::sound::SoundPort::EffectsA.queue_if_idle_with(game, |game| {
            crate::sound::SoundRequest::at_world_x(game, sound, x)
        });
    }

    fn queue_sfx3_with_pan(&mut self, game: &mut Game<'_>, slot: usize, sound: u8) {
        let x = u16::from(game.get_u8(at::SPRITE_X_LO + slot))
            | (u16::from(game.get_u8(at::SPRITE_X_HI + slot)) << 8);
        crate::sound::SoundPort::EffectsB.queue_if_idle_with(game, |game| {
            crate::sound::SoundRequest::at_world_x(game, sound, x)
        });
    }

    fn sprite_return_if_inactive(&mut self, game: &mut Game<'_>, slot: usize) -> bool {
        Sprite::new(game.bytes_mut(), self).sprite_return_if_inactive(slot)
    }

    fn sprite_return_if_paused(&mut self, game: &mut Game<'_>, slot: usize) -> bool {
        Sprite::new(game.bytes_mut(), self).sprite_return_if_paused(slot)
    }

    fn sprite_return_if_recoiling(&mut self, game: &mut Game<'_>, slot: usize) -> bool {
        Sprite::new(game.bytes_mut(), self).sprite_return_if_recoiling(slot)
    }

    fn sprite_check_if_screen_is_clear(&mut self, game: &mut Game<'_>) -> bool {
        Sprite::new(game.bytes_mut(), self).sprite_check_if_screen_is_clear()
    }

    fn sprite_check_if_link_is_busy(&mut self, game: &mut Game<'_>) -> bool {
        Sprite::new(game.bytes_mut(), self).sprite_check_if_link_is_busy()
    }

    fn sprite_move_x(&mut self, game: &mut Game<'_>, slot: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_move_x(slot);
    }

    fn sprite_move_y(&mut self, game: &mut Game<'_>, slot: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_move_y(slot);
    }

    fn sprite_move_xy(&mut self, game: &mut Game<'_>, slot: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_move_xy(slot);
    }

    fn sprite_move_z(&mut self, game: &mut Game<'_>, slot: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_move_z(slot);
    }

    fn sprite_attempt_damage_to_link_plus_recoil(&mut self, game: &mut Game<'_>, slot: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_attempt_damage_to_link_plus_recoil(slot);
    }

    fn sprite_nullify_hookshot_drag(&mut self, game: &mut Game<'_>) {
        Sprite::new(game.bytes_mut(), self).sprite_nullify_hookshot_drag();
    }

    fn sprite_check_damage_to_link_same_layer(&mut self, game: &mut Game<'_>, slot: usize) -> bool {
        Sprite::new(game.bytes_mut(), self).sprite_check_damage_to_link_same_layer(slot)
    }

    fn sprite_check_damage_to_link(&mut self, game: &mut Game<'_>, slot: usize) -> bool {
        Sprite::new(game.bytes_mut(), self).sprite_check_damage_to_link(slot)
    }

    fn sprite_check_damage_from_link(&mut self, game: &mut Game<'_>, slot: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_check_damage_from_link(slot);
    }

    fn sprite_check_damage_to_and_from_link(&mut self, game: &mut Game<'_>, slot: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_check_damage_to_and_from_link(slot);
    }

    fn sprite_check_tile_collision(&mut self, game: &mut Game<'_>, slot: usize) -> u8 {
        Sprite::new(game.bytes_mut(), self).sprite_check_tile_collision(slot)
    }

    fn sprite_kill_self(&mut self, game: &mut Game<'_>, slot: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_kill_self(slot);
    }

    fn thrown_sprite_tile_and_sprite_interaction(&mut self, game: &mut Game<'_>, slot: usize) {
        Sprite::new(game.bytes_mut(), self).thrown_sprite_tile_and_sprite_interaction(slot);
    }

    fn sprite_apply_speed_towards_link(&mut self, game: &mut Game<'_>, slot: usize, speed: u8) {
        Sprite::new(game.bytes_mut(), self).sprite_apply_speed_towards_link(slot, speed);
    }

    fn sprite_project_speed_towards_location(
        &mut self,
        game: &mut Game<'_>,
        slot: usize,
        x: u16,
        y: u16,
        speed: u8,
    ) -> ProjectSpeedRet {
        Sprite::new(game.bytes_mut(), self).sprite_project_speed_towards_location(slot, x, y, speed)
    }

    fn sprite_get_16_bit_coords(&mut self, game: &mut Game<'_>, slot: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_get_16_bit_coords(slot);
    }

    fn sprite_prep_load_palette(&mut self, game: &mut Game<'_>, slot: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_prep_load_palette(slot);
    }

    fn sprite_correct_cel_entries(
        &mut self,
        game: &mut Game<'_>,
        slot: usize,
        last_entry: usize,
        big: u8,
    ) {
        Sprite::new(game.bytes_mut(), self).sprite_correct_cel_entries(slot, last_entry, big);
    }

    fn sprite_draw_distress_custom(&mut self, game: &mut Game<'_>, x: u16, y: u16, frame: u8) {
        Sprite::new(game.bytes_mut(), self).sprite_draw_distress_custom(x, y, frame);
    }

    fn sprite_draw_thin_and_tall(&mut self, game: &mut Game<'_>, slot: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_draw_thin_and_tall(slot);
    }

    fn sprite_draw_shadow(&mut self, game: &mut Game<'_>, slot: usize, info: &PrepCelCoordsRet) {
        let mut info = *info;
        Sprite::new(game.bytes_mut(), self).sprite_draw_shadow(slot, &mut info);
    }

    fn sprite_draw_shadow_with_info(
        &mut self,
        game: &mut Game<'_>,
        slot: usize,
        info: &mut PrepCelCoordsRet,
    ) {
        Sprite::new(game.bytes_mut(), self).sprite_draw_shadow(slot, info);
    }

    fn sprite_direction_to_face_link(&mut self, game: &mut Game<'_>, slot: usize) -> (u8, u8) {
        let result = Sprite::new(game.bytes_mut(), self).sprite_direction_to_face_link(slot);
        (result.1.a, result.1.b)
    }

    fn sprite_direction_to_face_link_direction(&mut self, game: &mut Game<'_>, slot: usize) -> u8 {
        Sprite::new(game.bytes_mut(), self)
            .sprite_direction_to_face_link(slot)
            .0
    }

    fn sprite_is_below_link(&mut self, game: &mut Game<'_>, slot: usize) -> bool {
        Sprite::new(game.bytes_mut(), self)
            .sprite_is_below_link(slot)
            .a
            != 0
    }

    fn sprite_is_right_of_link(&mut self, game: &mut Game<'_>, slot: usize) -> bool {
        Sprite::new(game.bytes_mut(), self)
            .sprite_is_right_of_link(slot)
            .a
            != 0
    }

    fn sprite_add_xy(&mut self, game: &mut Game<'_>, slot: usize, x: i8, y: i8) {
        Sprite::new(game.bytes_mut(), self).sprite_add_xy(slot, i16::from(x), i16::from(y));
    }

    fn sprite_behave_as_barrier(&mut self, game: &mut Game<'_>, slot: usize) {
        Sprite::new(game.bytes_mut(), self).sprite_behave_as_barrier(slot);
    }

    fn sprite_track_body_to_head(&mut self, game: &mut Game<'_>, slot: usize) -> bool {
        Sprite::new(game.bytes_mut(), self).sprite_track_body_to_head(slot)
    }

    fn guard_parry_sword_attacks(&mut self, game: &mut Game<'_>, slot: usize) {
        Sprite::new(game.bytes_mut(), self).guard_parry_sword_attacks(slot);
    }

    fn get_tile_attribute(&mut self, game: &mut Game<'_>, floor: u8, x: &mut u16, y: u16) -> u8 {
        Sprite::new(game.bytes_mut(), self).get_tile_attribute(floor, x, y)
    }

    fn ancilla_check_damage_to_sprite_preset(
        &mut self,
        game: &mut Game<'_>,
        slot: usize,
        damage: u8,
    ) {
        Sprite::new(game.bytes_mut(), self).ancilla_check_damage_to_sprite_preset(slot, damage);
    }

    fn prep_cel_coord(&mut self, game: &mut Game<'_>, slot: usize) -> PrepCelCoordsRet {
        let mut result = PrepCelCoordsRet::default();
        Sprite::new(game.bytes_mut(), self).sprite_prep_cel_coord(slot, &mut result);
        result
    }

    fn prep_cel_coord_or_double_ret(
        &mut self,
        game: &mut Game<'_>,
        slot: usize,
    ) -> Option<PrepCelCoordsRet> {
        let mut result = PrepCelCoordsRet::default();
        let mut sprite = Sprite::new(game.bytes_mut(), self);
        (!sprite.sprite_prep_cel_coord_or_double_ret(slot, &mut result)).then_some(result)
    }

    fn cel_allocate_from_region_a(&mut self, game: &mut Game<'_>, bytes: u8) {
        Sprite::new(game.bytes_mut(), self).cel_allocate_from_region_a(bytes);
    }

    fn cel_allocate_from_region_b(&mut self, game: &mut Game<'_>, bytes: u8) {
        Sprite::new(game.bytes_mut(), self).cel_allocate_from_region_b(bytes);
    }

    fn cel_allocate_from_region_c(&mut self, game: &mut Game<'_>, priority: u8) {
        Sprite::new(game.bytes_mut(), self).cel_allocate_from_region_c(priority);
    }

    fn cel_allocate_defer_to_player(&mut self, game: &mut Game<'_>, slot: usize) {
        Sprite::new(game.bytes_mut(), self).cel_allocate_defer_to_player(slot);
    }

    fn draw_multiple(&mut self, game: &mut Game<'_>, slot: usize, pieces: &[DrawMultipleData]) {
        let mut sprite = Sprite::new(game.bytes_mut(), self);
        sprite.sprite_draw_multiple(slot, pieces, None);
    }

    fn draw_multiple_with_info(
        &mut self,
        game: &mut Game<'_>,
        slot: usize,
        pieces: &[DrawMultipleData],
        info: &mut PrepCelCoordsRet,
    ) {
        let mut sprite = Sprite::new(game.bytes_mut(), self);
        sprite.sprite_draw_multiple(slot, pieces, Some(info));
    }

    fn sprite_spawn_dynamically(
        &mut self,
        game: &mut Game<'_>,
        parent: usize,
        kind: u8,
    ) -> Option<(usize, SpriteSpawnInfo)> {
        let mut info = SpriteSpawnInfo::default();
        let slot =
            Sprite::new(game.bytes_mut(), self).sprite_spawn_dynamically(parent, kind, &mut info);
        (slot >= 0).then_some((slot as usize, info))
    }

    fn sprite_spawn_dynamically_ex(
        &mut self,
        game: &mut Game<'_>,
        parent: usize,
        kind: u8,
        limit: usize,
    ) -> Option<(usize, SpriteSpawnInfo)> {
        let mut info = SpriteSpawnInfo::default();
        let slot = Sprite::new(game.bytes_mut(), self).sprite_spawn_dynamically_ex(
            parent,
            kind,
            &mut info,
            limit as i32,
        );
        (slot >= 0).then_some((slot as usize, info))
    }

    fn sprite_convert_velocity_to_angle(&mut self, x_velocity: u8, y_velocity: u8) -> u8 {
        Sprite::<Self>::sprite_convert_velocity_to_angle(x_velocity, y_velocity)
    }
}

#[cfg(test)]
mod tests {

    use std::collections::BTreeSet;

    use super::*;
    use crate::assets::RuntimeAssets;
    use crate::sprite::SpriteHooks;

    fn with_native_services(test: impl FnOnce(&mut NativeGameServices<'_>)) {
        let asset_bytes = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../zelda3_assets.dat"
        ))
        .expect("compiled assets");
        let assets = RuntimeAssets::parse(&asset_bytes).expect("valid compiled assets");
        test(&mut NativeGameServices::new(&assets));
    }

    fn method_names(source: &str, marker: &str) -> BTreeSet<String> {
        let start = source.find(marker).expect("runtime block marker");
        let block = &source[start..];
        let mut depth = 0usize;
        let mut entered = false;
        let mut body = String::new();
        for character in block.chars() {
            if character == '{' {
                depth += 1;
                entered = true;
            }
            if entered {
                body.push(character);
            }
            if character == '}' {
                depth -= 1;
                if entered && depth == 0 {
                    break;
                }
            }
        }
        body.lines()
            .filter_map(|line| {
                line.trim_start()
                    .strip_prefix("fn ")
                    .and_then(|rest| rest.split_once('('))
                    .map(|(name, _)| name.trim().to_owned())
            })
            .collect()
    }

    #[test]
    fn production_sprite_bank_runtimes_override_every_trait_method() {
        let production = concat!(
            include_str!("../../z3-engine/src/native_gameplay_services.rs"),
            include_str!("native_gameplay_services.rs")
        );
        for (trait_source, trait_marker, impl_marker) in [
            (
                include_str!("../../z3-engine/src/sprite.rs"),
                "pub trait SpriteHooks",
                "SpriteHooks for NativeGameServices",
            ),
            (
                include_str!("sprite_main_bank0.rs"),
                "pub trait SpriteMainBank0Runtime",
                "SpriteMainBank0Runtime for NativeGameServices",
            ),
            (
                include_str!("sprite_main_bank1.rs"),
                "pub trait SpriteMainBank1Runtime",
                "crate::sprite_main_bank1::SpriteMainBank1Runtime for NativeGameServices",
            ),
            (
                include_str!("sprite_main_bank2a.rs"),
                "pub trait SpriteMainBank2aRuntime",
                "crate::sprite_main_bank2a::SpriteMainBank2aRuntime for NativeGameServices",
            ),
            (
                include_str!("sprite_main_bank2b.rs"),
                "pub trait SpriteMainBank2bRuntime",
                "crate::sprite_main_bank2b::SpriteMainBank2bRuntime for NativeGameServices",
            ),
            (
                include_str!("../../z3-engine/src/ancilla.rs"),
                "pub trait AncillaRuntime",
                "AncillaRuntime for NativeGameServices",
            ),
            (
                include_str!("../../z3-engine/src/player.rs"),
                "pub trait PlayerRuntime",
                "PlayerRuntime for NativeGameServices",
            ),
            (
                include_str!("../../z3-engine/src/tile_detect.rs"),
                "pub trait TileDetectHooks",
                "crate::tile_detect::TileDetectHooks for NativeGameServices",
            ),
            (
                include_str!("tagalong.rs"),
                "pub trait TagalongHooks",
                "crate::tagalong::TagalongHooks for NativeGameServices",
            ),
            (
                include_str!("overlord.rs"),
                "pub trait OverlordHooks",
                "crate::overlord::OverlordHooks for NativeGameServices",
            ),
        ] {
            let required = method_names(trait_source, trait_marker);
            let implemented = method_names(production, impl_marker);
            let missing = required.difference(&implemented).collect::<Vec<_>>();
            assert!(
                missing.is_empty(),
                "inherited production defaults: {missing:?}"
            );
        }
    }

    #[test]
    fn production_graphics_hooks_are_concrete_in_their_resource_owners() {
        let trait_source = include_str!("../../z3-engine/src/load_gfx.rs");
        let production = concat!(
            include_str!("../../z3-engine/src/native_services.rs"),
            include_str!("native_services.rs")
        );
        let mut gameplay_required = method_names(trait_source, "pub trait LoadGfxHooks");
        // Save-slot equipment lives in save file, which NativeGameServices does not
        // own. FileSelectGfxHooks is the concrete resource-aware owner.
        gameplay_required.remove("file_select_gear");
        let gameplay = method_names(production, "LoadGfxHooks for NativeGameServices");
        assert_eq!(gameplay, gameplay_required);

        let file_select = method_names(production, "LoadGfxHooks for FileSelectGfxHooks");
        assert_eq!(file_select, BTreeSet::from(["file_select_gear".to_owned()]));
    }

    #[test]
    fn bank1_ganon_idle_matches_the_c_state_writes() {
        with_native_services(|services| {
            let mut bytes = crate::new_memory();
            let mut game = Game::new(&mut bytes);
            game.set_u8(at::SPRITE_D + 3, 1);
            crate::sprite_main_bank1::SpriteMainBank1Runtime::ganon_animation_idle(
                services, &mut game, 3,
            );
            assert_eq!(game.get_u8(at::SPRITE_G + 3), 10);
            assert_eq!(game.get_u8(at::SPRITE_GRAPHICS + 3), 10);
        });
    }

    #[test]
    fn bank1_sized_cel_emit_matches_c_buffers_and_pointer_advance() {
        with_native_services(|services| {
            let mut bytes = crate::new_memory();
            let mut game = Game::new(&mut bytes);
            game.set_u16(at::CEL_CUR_PTR, at::CEL_BUF.address() as u16);
            game.set_u16(
                at::CEL_EXT_CUR_PTR,
                at::BYTEWISE_EXTENDED_CEL.address() as u16,
            );
            crate::sprite_main_bank1::SpriteMainBank1Runtime::emit_cel_sized(
                services,
                &mut game,
                0,
                (0x81, 0x72, 0x53, 0x34, 2),
            );
            assert_eq!(crate::cel::read(&game, 0).x, 0x81);
            assert_eq!(crate::cel::read(&game, 0).y, 0x72);
            assert_eq!(crate::cel::read(&game, 0).charnum, 0x53);
            assert_eq!(crate::cel::read(&game, 0).flags, 0x34);
            assert_eq!(game.get_u8(at::BYTEWISE_EXTENDED_CEL), 2);
            assert_eq!(
                game.get_u16(at::CEL_CUR_PTR),
                at::CEL_BUF.address() as u16 + 4
            );
            assert_eq!(
                game.get_u16(at::CEL_EXT_CUR_PTR),
                at::BYTEWISE_EXTENDED_CEL.address() as u16 + 1
            );
        });
    }

    #[test]
    fn bank1_cel_retile_preserves_the_c_high_flag_nibble() {
        with_native_services(|services| {
            let mut bytes = crate::new_memory();
            let mut game = Game::new(&mut bytes);
            crate::cel::set_plain(&mut game, 7, 1, 2, 3, 0xb6, 0);
            crate::sprite_main_bank1::SpriteMainBank1Runtime::set_cel_piece_character_and_low_flags(
                services, &mut game, 7, 0x9a, 5, 0x0f,
            );
            let entry = crate::cel::read(&game, 7);
            assert_eq!(entry.charnum, 0x9a);
            assert_eq!(entry.flags, 0xb5);
        });
    }

    #[test]
    fn sprite_hooks_random_route_updates_the_exact_c_rng_byte() {
        with_native_services(|services| {
            let mut bytes = crate::new_memory();
            let mut game = Game::new(&mut bytes);
            game.set_u8(at::RANDOM_STATE, 0xfe);
            game.set_u8(at::FRAME_COUNTER, 3);
            assert_eq!(SpriteHooks::random_u8(services, &mut game), 0);
            assert_eq!(game.get_u8(at::RANDOM_STATE), 0);
            game.set_u8(at::FRAME_COUNTER, 0);
            assert_eq!(SpriteHooks::random_u8(services, &mut game), 0xb8);
            assert_eq!(game.get_u8(at::RANDOM_STATE), 0xb8);
        });
    }

    #[test]
    fn sprite_hooks_ancilla_main_runs_weapon_tink_before_ancilla_slots() {
        with_native_services(|services| {
            let mut bytes = crate::new_memory();
            let mut game = Game::new(&mut bytes);
            // Region A starts at byte 0x30 after Cel_ResetRegionBases.  Weapon
            // tink reserves four cel entries even when no ancilla slots exist.
            game.set_u16(at::CEL_REGION_BASE, 0x30);
            game.set_u8(at::REPULSESPARK_TIMER, 3); // repulsespark_timer
            game.set_u8(at::REPULSESPARK_ANIM_DELAY, 1); // repulsespark_anim_delay
            game.set_u8(at::REPULSESPARK_X_LO, 0x40); // repulsespark_x_lo
            game.set_u8(at::REPULSESPARK_Y_LO, 0x50); // repulsespark_y_lo

            SpriteHooks::ancilla_main(services, &mut game);

            assert_eq!(game.get_u16(at::CEL_REGION_BASE), 0x40);
            assert_eq!(
                game.get_u16(at::CEL_CUR_PTR),
                at::CEL_BUF.address() as u16 + 0x30
            );
            assert_eq!(crate::cel::read(&game, 12).charnum, 0x92);
        });
    }
}
