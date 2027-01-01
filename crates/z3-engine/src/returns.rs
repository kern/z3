//! Places that the hero comes back to.

use crate::fields as at;
use crate::fields::store::stored;
use crate::game::Game;

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Returns {
    /// Outside of the house or dungeon that the hero is in.
    pub from_room: WayBack,
    /// Outside of the special area that the hero is in. The map of the world
    /// also uses it, for the place that it shows.
    pub from_special_area: WayBack,
    pub checkpoint: Checkpoint,
    /// The area itself, while what lies over it is loaded in its place.
    pub under_overlay: UnderOverlay,
    /// What a map or another screen covers.
    pub covered: Covered,
}

/// Where the hero left an outdoor area, and how it looked.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct WayBack {
    pub region: u16,
    /// Which layers are shown, and which are blended.
    pub layers: u16,
    /// How far the view has scrolled.
    pub view_y: u16,
    pub view_x: u16,
    /// Where the hero stood.
    pub y: u16,
    pub x: u16,
    pub area: u16,
    /// Where the part of the map begins that is loaded.
    pub map_source: u16,
    /// Where the hero starts to move the view.
    pub follow_y: u16,
    pub follow_x: u16,
    pub bounds: [u16; 4],
    pub targets: [u16; 4],
    pub theme: u8,
    pub main_tiles: u8,
    pub more_tiles: u8,
    pub characters: u8,
    /// How the view moves on from this area.
    pub shifts: [u16; 4],
}

/// Where the hero last came in. They start here again after a fall into the
/// deep or under water.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Checkpoint {
    pub view_x: u16,
    pub view_y: u16,
    pub y: u16,
    pub x: u16,
    pub bounds: [u16; 4],
    pub targets: [u16; 4],
    pub follow_y: u16,
    pub follow_x: u16,
    pub is_wide: u8,
    pub is_tall: u8,
    pub quadrant_x: u8,
    pub quadrant_y: u8,
    pub facing: u8,
    pub layer: u8,
    pub collision_layer: u8,
    pub in_doorway: u8,
    pub floor: u8,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct UnderOverlay {
    pub area: u16,
    pub map_source: u16,
    pub map_position: u16,
    pub map_target: u16,
    pub transition: u8,
    pub leaves_towards: u16,
    pub scrolls_towards: u16,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Covered {
    pub front_x: u16,
    pub back_x: u16,
    pub front_y: u16,
    pub back_y: u16,
    pub main_tiles: u8,
    pub characters: u8,
    pub more_tiles: u8,
    pub visible_layers: u8,
    pub blend_layers: u8,
    /// The shaking, or the steps and direction of a fade.
    pub shake_x: u16,
    pub shake_y: u16,
    pub blend: u16,
    pub raster_effects: u8,
}

stored! { Returns, "returns";
    OVERWORLD_SCREEN_INDEX_PREV: under_overlay.area, u16;
    OVERWORLD_SCREEN_INDEX_PREV + 2: under_overlay.map_source, u16;
    OVERWORLD_SCREEN_INDEX_PREV + 4: under_overlay.map_position, u16;
    OVERWORLD_SCREEN_INDEX_PREV + 6: under_overlay.map_target, u16;
    OVERWORLD_SCREEN_INDEX_PREV + 8: under_overlay.transition, u8;
    OVERWORLD_SCREEN_INDEX_PREV + 10: under_overlay.leaves_towards, u16;
    OVERWORLD_SCREEN_INDEX_PREV + 12: under_overlay.scrolls_towards, u16;
    MAPBAK_FRONT_SCROLL_X: covered.front_x, u16;
    MAPBAK_BACK_SCROLL_X: covered.back_x, u16;
    MAPBAK_FRONT_SCROLL_Y: covered.front_y, u16;
    MAPBAK_BACK_SCROLL_Y: covered.back_y, u16;
    MAPBAK_MAIN_TILE_THEME_INDEX: covered.main_tiles, u8;
    MAPBAK_SPRITE_GRAPHICS_INDEX: covered.characters, u8;
    MAPBAK_AUX_TILE_THEME_INDEX: covered.more_tiles, u8;
    MAPBAK_TM: covered.visible_layers, u8;
    MAPBAK_TS: covered.blend_layers, u8;
    MAPBAK_BG1_X_OFFSET: covered.shake_x, u16;
    MAPBAK_BG1_Y_OFFSET: covered.shake_y, u16;
    MAPBAK_BLEND_CONTROL: covered.blend, u16;
    MAPBAK_RASTER_EFFECTS: covered.raster_effects, u8;
    OVERWORLD_AREA_INDEX_EXIT: from_room.region, u16;
    OVERWORLD_AREA_INDEX_EXIT + 2: from_room.layers, u16;
    OVERWORLD_AREA_INDEX_EXIT + 4: from_room.view_y, u16;
    OVERWORLD_AREA_INDEX_EXIT + 6: from_room.view_x, u16;
    OVERWORLD_AREA_INDEX_EXIT + 8: from_room.y, u16;
    OVERWORLD_AREA_INDEX_EXIT + 10: from_room.x, u16;
    OVERWORLD_AREA_INDEX_EXIT + 12: from_room.area, u16;
    OVERWORLD_AREA_INDEX_EXIT + 14: from_room.map_source, u16;
    OVERWORLD_AREA_INDEX_EXIT + 16: from_room.follow_y, u16;
    OVERWORLD_AREA_INDEX_EXIT + 18: from_room.follow_x, u16;
    OVERWORLD_AREA_INDEX_EXIT + 20: from_room.bounds, [u16; 4];
    OVERWORLD_AREA_INDEX_EXIT + 28: from_room.targets, [u16; 4];
    OVERWORLD_AREA_INDEX_EXIT + 36: from_room.theme, u8;
    OVERWORLD_AREA_INDEX_EXIT + 37: from_room.main_tiles, u8;
    OVERWORLD_AREA_INDEX_EXIT + 38: from_room.more_tiles, u8;
    OVERWORLD_AREA_INDEX_EXIT + 39: from_room.characters, u8;
    OVERWORLD_AREA_INDEX_EXIT + 42: from_room.shifts, [u16; 4];
    OVERWORLD_AREA_INDEX_SPEXIT: from_special_area.region, u16;
    OVERWORLD_AREA_INDEX_SPEXIT + 2: from_special_area.layers, u16;
    OVERWORLD_AREA_INDEX_SPEXIT + 4: from_special_area.view_y, u16;
    OVERWORLD_AREA_INDEX_SPEXIT + 6: from_special_area.view_x, u16;
    OVERWORLD_AREA_INDEX_SPEXIT + 8: from_special_area.y, u16;
    OVERWORLD_AREA_INDEX_SPEXIT + 10: from_special_area.x, u16;
    OVERWORLD_AREA_INDEX_SPEXIT + 12: from_special_area.area, u16;
    OVERWORLD_AREA_INDEX_SPEXIT + 14: from_special_area.map_source, u16;
    OVERWORLD_AREA_INDEX_SPEXIT + 16: from_special_area.follow_y, u16;
    OVERWORLD_AREA_INDEX_SPEXIT + 18: from_special_area.follow_x, u16;
    OVERWORLD_AREA_INDEX_SPEXIT + 20: from_special_area.bounds, [u16; 4];
    OVERWORLD_AREA_INDEX_SPEXIT + 28: from_special_area.targets, [u16; 4];
    OVERWORLD_AREA_INDEX_SPEXIT + 36: from_special_area.theme, u8;
    OVERWORLD_AREA_INDEX_SPEXIT + 37: from_special_area.main_tiles, u8;
    OVERWORLD_AREA_INDEX_SPEXIT + 38: from_special_area.more_tiles, u8;
    OVERWORLD_AREA_INDEX_SPEXIT + 39: from_special_area.characters, u8;
    OVERWORLD_AREA_INDEX_SPEXIT + 42: from_special_area.shifts, [u16; 4];
    BACK_SCROLL_X_CACHED: checkpoint.view_x, u16;
    BACK_SCROLL_Y_CACHED: checkpoint.view_y, u16;
    LINK_Y_COORD_CACHED: checkpoint.y, u16;
    LINK_X_COORD_CACHED: checkpoint.x, u16;
    ROOM_SCROLL_VARS_Y_FRONT_CACHED: checkpoint.bounds, [u16; 4];
    UP_DOWN_SCROLL_TARGET_CACHED: checkpoint.targets, [u16; 4];
    CAMERA_Y_COORD_SCROLL_LOW_CACHED: checkpoint.follow_y, u16;
    CAMERA_X_COORD_SCROLL_LOW_CACHED: checkpoint.follow_x, u16;
    QUADRANT_FULLSIZE_X_CACHED: checkpoint.is_wide, u8;
    QUADRANT_FULLSIZE_Y_CACHED: checkpoint.is_tall, u8;
    LINK_QUADRANT_X_CACHED: checkpoint.quadrant_x, u8;
    LINK_QUADRANT_Y_CACHED: checkpoint.quadrant_y, u8;
    LINK_DIRECTION_FACING_CACHED: checkpoint.facing, u8;
    LINK_IS_ON_LOWER_LEVEL_CACHED: checkpoint.layer, u8;
    LINK_IS_ON_LOWER_LEVEL_MIRROR_CACHED: checkpoint.collision_layer, u8;
    IS_STANDING_IN_DOORWAY_CAHED: checkpoint.in_doorway, u8;
    DUNG_CUR_FLOOR_CACHED: checkpoint.floor, u8;
}

impl Game<'_> {
    /// How to come back to the outdoor area that the hero is in.
    #[must_use]
    pub fn way_back(&self) -> WayBack {
        let (camera, area, look) = (self.camera(), self.area(), self.look());
        WayBack {
            region: area.region,
            layers: self.get_u16(at::VISIBLE_LAYERS),
            view_y: camera.back_y,
            view_x: camera.back_x,
            y: self.hero().y,
            x: self.hero().x,
            area: area.number,
            map_source: self.strip().source,
            follow_y: camera.follow_y_low,
            follow_x: camera.follow_x_low,
            bounds: camera.bounds_y,
            targets: camera.targets,
            theme: self.get_u8(at::AUX_TILE_THEME),
            main_tiles: look.main_tiles,
            more_tiles: look.more_tiles,
            characters: look.characters,
            shifts: [0, 2, 4, 6].map(|offset| self.get_u16(at::OVERWORLD_UNK1 + offset)),
        }
    }

    pub fn go_back(&mut self, way: &WayBack) {
        self.area_mut().region = way.region;
        self.area_mut().number = way.area;
        self.set_u16(at::VISIBLE_LAYERS, way.layers);
        (self.hero_mut().y, self.hero_mut().x) = (way.y, way.x);
        let strip = self.strip_mut();
        strip.source = way.map_source;
        strip.position = (way.map_source.wrapping_sub(0x400) & 0xf80) >> 7;
        strip.target = (way.map_source.wrapping_sub(0x10) & 0x3e) >> 1;
        let camera = self.camera_mut();
        camera.show_all_at(way.view_x, way.view_y);
        camera.follow_y_low = way.follow_y;
        camera.follow_y_high = way.follow_y.wrapping_sub(2);
        camera.follow_x_low = way.follow_x;
        camera.follow_x_high = way.follow_x.wrapping_sub(2);
        camera.bounds_y = way.bounds;
        camera.targets = way.targets;
        for (index, &shift) in way.shifts.iter().enumerate() {
            self.set_u16(at::OVERWORLD_UNK1 + index * 2, shift);
        }
        self.set_u8(at::AUX_TILE_THEME, way.theme);
        let look = self.look_mut();
        look.main_tiles = way.main_tiles;
        look.more_tiles = way.more_tiles;
        look.characters = way.characters;
    }

    /// Puts aside how far everything has scrolled, for a screen that covers it
    /// and starts unscrolled.
    pub fn cover_view(&mut self) {
        let camera = self.camera().clone();
        let covered = &mut self.returns_mut().covered;
        (covered.front_x, covered.front_y) = (camera.front_x, camera.front_y);
        (covered.back_x, covered.back_y) = (camera.back_x, camera.back_y);
        let camera = self.camera_mut();
        (camera.front_x, camera.front_y) = (0, 0);
        (camera.back_x, camera.back_y) = (0, 0);
        (camera.text_x, camera.text_y) = (0, 0);
    }

    pub fn uncover_view(&mut self) {
        let covered = self.returns().covered.clone();
        let camera = self.camera_mut();
        (camera.front_x, camera.front_y) = (covered.front_x, covered.front_y);
        (camera.back_x, camera.back_y) = (covered.back_x, covered.back_y);
    }
}

#[cfg(test)]
mod tests {
    use crate::game::Game;
    use crate::game_state::GameState;

    #[test]
    fn a_covering_screen_starts_unscrolled_and_gives_the_view_back() {
        let mut state = GameState::default();
        let mut game = Game::new(&mut state);
        let camera = game.camera_mut();
        (camera.front_x, camera.front_y) = (0x101, 0x202);
        (camera.back_x, camera.back_y) = (0x303, 0x404);
        let before = game.camera().clone();

        game.cover_view();
        let camera = game.camera();
        assert_eq!((camera.front_x, camera.front_y), (0, 0));
        assert_eq!((camera.back_x, camera.back_y), (0, 0));

        game.uncover_view();
        assert_eq!(*game.camera(), before);
    }

    #[test]
    fn going_back_restores_what_was_saved() {
        let mut state = GameState::default();
        let mut game = Game::new(&mut state);
        game.hero_mut().x = 0x1234;
        game.area_mut().number = 0x1b;
        game.camera_mut().back_y = 0x567;
        let way = game.way_back();

        game.hero_mut().x = 0;
        game.area_mut().number = 0;
        game.camera_mut().back_y = 0;
        game.go_back(&way);
        assert_eq!(game.way_back(), way);
        assert_eq!(game.camera().shown_front_y, 0x567);
    }
}
