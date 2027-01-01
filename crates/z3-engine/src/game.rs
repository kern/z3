//! The engine's view of the state it is working on.

use crate::characters::cast::Cast;
use crate::characters::residents::Residents;
use crate::drawing::Drawing;
use crate::drawing::camera::Camera;
use crate::drawing::cels::Cels;
use crate::drawing::colors::Colors;
use crate::drawing::display::Display;
use crate::drawing::edits::Edits;
use crate::drawing::look::Look;
use crate::drawing::motion::Motion;
use crate::drawing::picture_store::PictureStore;
use crate::drawing::solid::Solid;
use crate::drawing::window::Window;
use crate::effects::ancilla_state::{AncillaMut, AncillaRef};
use crate::effects::spark::Spark;
use crate::fields as at;
use crate::game_state::GameState;
use crate::hero::Hero;
use crate::hero::companion::Companion;
use crate::hero::ground::Ground;
use crate::hero::pack::Pack;
use crate::menus::dialogue::Dialogue;
use crate::menus::maps::Maps;
use crate::menus::menu::Menu;
use crate::menus::status::Status;
use crate::overworld::area::Area;
use crate::overworld::outdoors::Outdoors;
use crate::overworld::returns::Returns;
use crate::overworld::strip::Strip;
use crate::rooms::doors::Doors;
use crate::rooms::movables::Movables;
use crate::rooms::room::Room;
use crate::rooms::stairs::Stairs;
use crate::rooms::tile_map::Tiles;
use crate::sound::sounds::Sounds;
use crate::state::history::History;
use crate::state::lists::Lists;
use crate::state::scene::Scene;
use crate::state::sequence::Sequence;
use crate::state::settings::Settings;
use crate::state::work::Work;
use crate::turn::buttons::Buttons;

pub struct Game<'a> {
    bytes: &'a mut GameState,
}

impl<'a> Game<'a> {
    #[must_use]
    pub fn new(bytes: &'a mut GameState) -> Self {
        Self { bytes }
    }

    /// Borrows all live game memory, including Rust-owned domains.
    #[must_use]
    pub fn memory(&self) -> &GameState {
        self.bytes
    }

    #[must_use]
    pub fn world_state(&self) -> &crate::overworld::world_state::WorldState {
        self.bytes.world_state()
    }

    pub fn world_state_mut(&mut self) -> &mut crate::overworld::world_state::WorldState {
        self.bytes.world_state_mut()
    }

    /// Rules of the active adventure.
    #[must_use]
    pub fn quest(&self) -> &'static dyn crate::quest::Quest {
        self.bytes.quest()
    }

    #[must_use]
    pub fn hero(&self) -> &Hero {
        self.bytes.hero()
    }

    pub fn hero_mut(&mut self) -> &mut Hero {
        self.bytes.hero_mut()
    }

    /// What the hero owns.
    #[must_use]
    pub fn camera(&self) -> &Camera {
        self.bytes.camera()
    }

    pub fn camera_mut(&mut self) -> &mut Camera {
        self.bytes.camera_mut()
    }

    #[must_use]
    pub fn scene(&self) -> &Scene {
        self.bytes.scene()
    }

    pub fn scene_mut(&mut self) -> &mut Scene {
        self.bytes.scene_mut()
    }

    #[must_use]
    pub fn buttons(&self) -> &Buttons {
        self.bytes.buttons()
    }

    pub fn buttons_mut(&mut self) -> &mut Buttons {
        self.bytes.buttons_mut()
    }

    #[must_use]
    pub fn sounds(&self) -> &Sounds {
        self.bytes.sounds()
    }

    pub fn sounds_mut(&mut self) -> &mut Sounds {
        self.bytes.sounds_mut()
    }

    #[must_use]
    pub fn display(&self) -> &Display {
        self.bytes.display()
    }

    pub fn display_mut(&mut self) -> &mut Display {
        self.bytes.display_mut()
    }

    #[must_use]
    pub fn room(&self) -> &Room {
        self.bytes.room()
    }

    pub fn room_mut(&mut self) -> &mut Room {
        self.bytes.room_mut()
    }

    #[must_use]
    pub fn area(&self) -> &Area {
        self.bytes.area()
    }

    pub fn area_mut(&mut self) -> &mut Area {
        self.bytes.area_mut()
    }

    #[must_use]
    pub fn companion(&self) -> &Companion {
        self.bytes.companion()
    }

    pub fn companion_mut(&mut self) -> &mut Companion {
        self.bytes.companion_mut()
    }

    #[must_use]
    pub fn ground(&self) -> &Ground {
        self.bytes.ground()
    }

    pub fn ground_mut(&mut self) -> &mut Ground {
        self.bytes.ground_mut()
    }

    #[must_use]
    pub fn look(&self) -> &Look {
        self.bytes.look()
    }

    pub fn look_mut(&mut self) -> &mut Look {
        self.bytes.look_mut()
    }

    #[must_use]
    pub fn drawing(&self) -> &Drawing {
        self.bytes.drawing()
    }

    pub fn drawing_mut(&mut self) -> &mut Drawing {
        self.bytes.drawing_mut()
    }

    #[must_use]
    pub fn cast(&self) -> &Cast {
        self.bytes.cast()
    }

    pub fn cast_mut(&mut self) -> &mut Cast {
        self.bytes.cast_mut()
    }

    #[must_use]
    pub fn menu(&self) -> &Menu {
        self.bytes.menu()
    }

    pub fn menu_mut(&mut self) -> &mut Menu {
        self.bytes.menu_mut()
    }

    #[must_use]
    pub fn dialogue(&self) -> &Dialogue {
        self.bytes.dialogue()
    }

    pub fn dialogue_mut(&mut self) -> &mut Dialogue {
        self.bytes.dialogue_mut()
    }

    #[must_use]
    pub fn strip(&self) -> &Strip {
        self.bytes.strip()
    }

    pub fn strip_mut(&mut self) -> &mut Strip {
        self.bytes.strip_mut()
    }

    #[must_use]
    pub fn solid(&self) -> &Solid {
        self.bytes.solid()
    }

    pub fn solid_mut(&mut self) -> &mut Solid {
        self.bytes.solid_mut()
    }

    #[must_use]
    pub fn window(&self) -> &Window {
        self.bytes.window()
    }

    pub fn window_mut(&mut self) -> &mut Window {
        self.bytes.window_mut()
    }

    #[must_use]
    pub fn stairs(&self) -> &Stairs {
        self.bytes.stairs()
    }

    pub fn stairs_mut(&mut self) -> &mut Stairs {
        self.bytes.stairs_mut()
    }

    #[must_use]
    pub fn doors(&self) -> &Doors {
        self.bytes.doors()
    }

    pub fn doors_mut(&mut self) -> &mut Doors {
        self.bytes.doors_mut()
    }

    #[must_use]
    pub fn movables(&self) -> &Movables {
        self.bytes.movables()
    }

    pub fn movables_mut(&mut self) -> &mut Movables {
        self.bytes.movables_mut()
    }

    #[must_use]
    pub fn returns(&self) -> &Returns {
        self.bytes.returns()
    }

    pub fn returns_mut(&mut self) -> &mut Returns {
        self.bytes.returns_mut()
    }

    #[must_use]
    pub fn maps(&self) -> &Maps {
        self.bytes.maps()
    }

    pub fn maps_mut(&mut self) -> &mut Maps {
        self.bytes.maps_mut()
    }

    #[must_use]
    pub fn spark(&self) -> &Spark {
        self.bytes.spark()
    }

    pub fn spark_mut(&mut self) -> &mut Spark {
        self.bytes.spark_mut()
    }

    #[must_use]
    pub fn colors(&self) -> &Colors {
        self.bytes.colors()
    }

    pub fn colors_mut(&mut self) -> &mut Colors {
        self.bytes.colors_mut()
    }

    #[must_use]
    pub fn edits(&self) -> &Edits {
        self.bytes.edits()
    }

    pub fn edits_mut(&mut self) -> &mut Edits {
        self.bytes.edits_mut()
    }

    #[must_use]
    pub fn history(&self) -> &History {
        self.bytes.history()
    }

    pub fn history_mut(&mut self) -> &mut History {
        self.bytes.history_mut()
    }

    #[must_use]
    pub fn outdoors(&self) -> &Outdoors {
        self.bytes.outdoors()
    }

    pub fn outdoors_mut(&mut self) -> &mut Outdoors {
        self.bytes.outdoors_mut()
    }

    #[must_use]
    pub fn lists(&self) -> &Lists {
        self.bytes.lists()
    }

    pub fn lists_mut(&mut self) -> &mut Lists {
        self.bytes.lists_mut()
    }

    #[must_use]
    pub fn tiles(&self) -> &Tiles {
        self.bytes.tiles()
    }

    pub fn tiles_mut(&mut self) -> &mut Tiles {
        self.bytes.tiles_mut()
    }

    #[must_use]
    pub fn motion(&self) -> &Motion {
        self.bytes.motion()
    }

    pub fn motion_mut(&mut self) -> &mut Motion {
        self.bytes.motion_mut()
    }

    #[must_use]
    pub fn work(&self) -> &Work {
        self.bytes.work()
    }

    pub fn work_mut(&mut self) -> &mut Work {
        self.bytes.work_mut()
    }

    #[must_use]
    pub fn picture_store(&self) -> &PictureStore {
        self.bytes.picture_store()
    }

    pub fn picture_store_mut(&mut self) -> &mut PictureStore {
        self.bytes.picture_store_mut()
    }

    #[must_use]
    pub fn cels(&self) -> &Cels {
        self.bytes.cels()
    }

    pub fn cels_mut(&mut self) -> &mut Cels {
        self.bytes.cels_mut()
    }

    #[must_use]
    pub fn residents(&self) -> &Residents {
        self.bytes.residents()
    }

    pub fn residents_mut(&mut self) -> &mut Residents {
        self.bytes.residents_mut()
    }

    #[must_use]
    pub fn settings(&self) -> &Settings {
        self.bytes.settings()
    }

    pub fn settings_mut(&mut self) -> &mut Settings {
        self.bytes.settings_mut()
    }

    #[must_use]
    pub fn status(&self) -> &Status {
        self.bytes.status()
    }

    pub fn status_mut(&mut self) -> &mut Status {
        self.bytes.status_mut()
    }

    #[must_use]
    pub fn sequence(&self) -> &Sequence {
        self.bytes.sequence()
    }

    pub fn sequence_mut(&mut self) -> &mut Sequence {
        self.bytes.sequence_mut()
    }

    #[must_use]
    pub fn pack(&self) -> &Pack {
        self.bytes.pack()
    }

    pub fn pack_mut(&mut self) -> &mut Pack {
        self.bytes.pack_mut()
    }

    /// Borrows an effect slot without copying it.
    #[must_use]
    pub fn ancilla(&self, slot: usize) -> AncillaRef<'_> {
        AncillaRef::new(self.bytes, slot)
    }

    #[must_use]
    pub fn ancilla_mut(&mut self, slot: usize) -> AncillaMut<'_> {
        AncillaMut::new(self.bytes, slot)
    }

    /// Clears the hero's coordinates, speed and other working state.
    pub fn clear_hero_working_state(&mut self) {
        self.bytes.clear_between(at::LINK_Y_COORD, at::CEL_CUR_PTR);
    }

    /// The title screen clears all state from the room tiles on, two bytes in
    /// each of fifteen blocks at a time.
    pub fn clear_startup_block(&mut self, block: usize, offset: u16) {
        // Where pictures end, and where text and effects lie. Some turns have
        // less to clear, and take as long.
        const PICTURES: core::ops::Range<usize> = 0..0x16000;
        const TEXT: core::ops::Range<usize> = 0x1a000..0x1e000;
        let place = block * 0x2000 + usize::from(offset);
        let areas = [(PICTURES, at::DUNG_BG2), (TEXT, at::DIALOGUE_OFFSETS)];
        let Some((area, first)) = areas.into_iter().find(|(area, _)| area.contains(&place)) else {
            return;
        };
        let start = first.unbounded() + (place - area.start);
        self.bytes.set_u16(start, 0);
    }

    /// Reborrows all game memory for translated units whose C entrypoints own
    /// their `Game` wrapper internally.
    pub fn bytes_mut(&mut self) -> &mut GameState {
        self.bytes
    }
}
