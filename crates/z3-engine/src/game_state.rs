//! All live game state: Rust-owned domains plus the fields not migrated yet.
//!
//! Each domain is ordinary Rust data and the only authority for what it holds.
//! [`Memory`] keeps the remaining fields. To migrate a domain,
//! implement [`Stored`], add a field to [`GameState`], and list it in `owners`
//! and `split`.

use std::sync::OnceLock;

use crate::characters::cast::Cast;
use crate::characters::garnish_state::GarnishPool;
use crate::characters::groups::CharacterGroup;
use crate::characters::overlord_state::Controllers;
use crate::characters::residents::Residents;
use crate::characters::sprite_state::Characters;
use crate::drawing::Drawing;
use crate::drawing::artwork::Placed;
use crate::drawing::camera::Camera;
use crate::drawing::cels::Cels;
use crate::drawing::colors::Colors;
use crate::drawing::display::Display;
use crate::drawing::edits::Edits;
use crate::drawing::look::Look;
use crate::drawing::motion::Motion;
use crate::drawing::picture_store::PictureStore;
use crate::drawing::reach::{Places, Reach, Spot};
use crate::drawing::solid::Solid;
use crate::drawing::window::Window;
use crate::effects::ancilla_state::Effects;
use crate::effects::spark::Spark;
use crate::fields::store::{Directory, Memory, Stored, owner_of};
use crate::fields::{Field, Place};
use crate::hero::Hero;
use crate::hero::companion::Companion;
use crate::hero::ground::Ground;
use crate::hero::pack::Pack;
use crate::menus::dialogue::Dialogue;
use crate::menus::maps::Maps;
use crate::menus::menu::Menu;
use crate::menus::status::Status;
use crate::overworld::area::Area;
use crate::overworld::land::Lands;
use crate::overworld::outdoors::Outdoors;
use crate::overworld::returns::Returns;
use crate::overworld::strip::Strip;
use crate::overworld::world_state::WorldState;
use crate::overworld::worlds::Worlds;
use crate::quest::{ActiveQuest, Quest, QuestState};
use crate::rooms::doors::Doors;
use crate::rooms::movables::Movables;
use crate::rooms::room::Room;
use crate::rooms::stairs::Stairs;
use crate::rooms::tile_map::Tiles;
use crate::saves::Saves;
use crate::sound::cues::Cue;
use crate::sound::sounds::Sounds;
use crate::state::delays::LargeDelays;
use crate::state::facts::Facts;
use crate::state::history::History;
use crate::state::lists::Lists;
use crate::state::numbers::LargeAmounts;
use crate::state::scene::Scene;
use crate::state::sequence::Sequence;
use crate::state::settings::Settings;
use crate::state::work::Work;
use crate::turn::buttons::Buttons;

/// Named fields are read and written through [`crate::fields`].
#[derive(Clone, Debug)]
pub struct GameState {
    memory: Memory,
    pub(crate) hero: Hero,
    pub(crate) pack: Pack,
    pub(crate) characters: Characters,
    pub(crate) effects: Effects,
    pub(crate) controllers: Controllers,
    pub(crate) camera: Camera,
    pub(crate) scene: Scene,
    pub(crate) buttons: Buttons,
    pub(crate) sounds: Sounds,
    pub(crate) display: Display,
    pub(crate) room: Room,
    pub(crate) area: Area,
    pub(crate) companion: Companion,
    pub(crate) ground: Ground,
    pub(crate) look: Look,
    pub(crate) drawing: Drawing,
    pub(crate) cast: Cast,
    pub(crate) menu: Menu,
    pub(crate) dialogue: Dialogue,
    pub(crate) strip: Strip,
    pub(crate) solid: Solid,
    pub(crate) window: Window,
    pub(crate) stairs: Stairs,
    pub(crate) doors: Doors,
    pub(crate) movables: Movables,
    pub(crate) returns: Returns,
    pub(crate) maps: Maps,
    pub(crate) spark: Spark,
    pub(crate) colors: Colors,
    pub(crate) edits: Edits,
    pub(crate) history: History,
    pub(crate) outdoors: Outdoors,
    pub(crate) lists: Lists,
    pub(crate) tiles: Tiles,
    pub(crate) motion: Motion,
    pub(crate) work: Work,
    pub(crate) picture_store: PictureStore,
    pub(crate) cels: Cels,
    pub(crate) residents: Residents,
    pub(crate) settings: Settings,
    pub(crate) status: Status,
    pub(crate) sequence: Sequence,
    pub(crate) garnish: GarnishPool,
    quest_state: Box<dyn QuestState>,
    pub(crate) world: WorldState,
    pub(crate) groups: Vec<CharacterGroup>,
    pub(crate) artwork: Vec<Placed>,
    pub(crate) cues: Vec<Cue>,
    pub(crate) large_amounts: LargeAmounts,
    pub(crate) large_delays: LargeDelays,
    pub(crate) facts: Facts,
    pub(crate) lands: Lands,
    quest: ActiveQuest,
    /// The rules of the world the hero is in.
    rules: ActiveQuest,
    pub(crate) worlds: Worlds,
    pub(crate) reach: Option<Reach>,
    pub(crate) drawing_near: Option<Spot>,
    pub(crate) cel_places: Places,
    pub(crate) saves: Saves,
}

impl PartialEq for GameState {
    fn eq(&self, other: &Self) -> bool {
        self.memory == other.memory
            && self.hero == other.hero
            && self.pack == other.pack
            && self.characters == other.characters
            && self.effects == other.effects
            && self.controllers == other.controllers
            && self.camera == other.camera
            && self.scene == other.scene
            && self.buttons == other.buttons
            && self.sounds == other.sounds
            && self.display == other.display
            && self.room == other.room
            && self.area == other.area
            && self.companion == other.companion
            && self.ground == other.ground
            && self.look == other.look
            && self.drawing == other.drawing
            && self.cast == other.cast
            && self.menu == other.menu
            && self.dialogue == other.dialogue
            && self.strip == other.strip
            && self.solid == other.solid
            && self.window == other.window
            && self.stairs == other.stairs
            && self.doors == other.doors
            && self.movables == other.movables
            && self.returns == other.returns
            && self.maps == other.maps
            && self.spark == other.spark
            && self.colors == other.colors
            && self.edits == other.edits
            && self.history == other.history
            && self.outdoors == other.outdoors
            && self.lists == other.lists
            && self.tiles == other.tiles
            && self.motion == other.motion
            && self.work == other.work
            && self.picture_store == other.picture_store
            && self.cels == other.cels
            && self.residents == other.residents
            && self.settings == other.settings
            && self.status == other.status
            && self.sequence == other.sequence
            && self.garnish == other.garnish
            && self.world == other.world
            && self.groups == other.groups
            && self.artwork == other.artwork
            && self.cues == other.cues
            && self.large_amounts == other.large_amounts
            && self.large_delays == other.large_delays
            && self.facts == other.facts
            && self.lands == other.lands
            && self.worlds == other.worlds
            && self.reach == other.reach
            && self.cel_places == other.cel_places
            && self.saves == other.saves
            && *self.quest_state == *other.quest_state
            && self.quest == other.quest
    }
}

impl Eq for GameState {}

impl Default for GameState {
    fn default() -> Self {
        Self::filled(0)
    }
}

impl GameState {
    /// The state in which every stored byte is `value`.
    #[must_use]
    pub fn filled(value: u8) -> Self {
        Self::filled_for(ActiveQuest::default(), value)
    }

    /// [`Self::filled`] with a chosen quest.
    #[must_use]
    pub fn filled_for(quest: ActiveQuest, value: u8) -> Self {
        Self::adopting(quest, Memory::filled(value))
    }

    pub(crate) fn adopting(quest: ActiveQuest, memory: Memory) -> Self {
        let mut state = Self {
            memory,
            hero: Hero::default(),
            pack: Pack::default(),
            characters: Characters::default(),
            effects: Effects::default(),
            controllers: Controllers::default(),
            camera: Camera::default(),
            scene: Scene::default(),
            buttons: Buttons::default(),
            sounds: Sounds::default(),
            display: Display::default(),
            room: Room::default(),
            area: Area::default(),
            companion: Companion::default(),
            ground: Ground::default(),
            look: Look::default(),
            drawing: Drawing::default(),
            cast: Cast::default(),
            menu: Menu::default(),
            dialogue: Dialogue::default(),
            strip: Strip::default(),
            solid: Solid::default(),
            window: Window::default(),
            stairs: Stairs::default(),
            doors: Doors::default(),
            movables: Movables::default(),
            returns: Returns::default(),
            maps: Maps::default(),
            spark: Spark::default(),
            colors: Colors::default(),
            edits: Edits::default(),
            history: History::default(),
            outdoors: Outdoors::default(),
            lists: Lists::default(),
            tiles: Tiles::default(),
            motion: Motion::default(),
            work: Work::default(),
            picture_store: PictureStore::default(),
            cels: Cels::default(),
            residents: Residents::default(),
            settings: Settings::default(),
            status: Status::default(),
            sequence: Sequence::default(),
            garnish: GarnishPool::default(),
            quest_state: quest.rules().new_state(),
            world: WorldState::default(),
            groups: Vec::new(),
            artwork: Vec::new(),
            cues: Vec::new(),
            large_amounts: LargeAmounts::new(),
            large_delays: LargeDelays::new(),
            facts: Facts::default(),
            lands: Lands::default(),
            quest,
            rules: quest,
            worlds: Worlds::default(),
            reach: None,
            drawing_near: None,
            cel_places: Places::default(),
            saves: Saves::default(),
        };
        state.hand_over();
        state
    }

    pub(crate) fn hand_over(&mut self) {
        let (memory, owners) = self.split();
        memory.hand_over(owners);
        self.reset_groups();
    }

    /// The quest this state was created for or switched to.
    #[must_use]
    pub fn active_quest(&self) -> ActiveQuest {
        self.quest
    }

    /// Rules of the adventure this state belongs to.
    #[must_use]
    pub fn quest(&self) -> &'static dyn Quest {
        self.rules.rules()
    }

    pub(crate) fn choose_rules(&mut self) {
        self.rules = self.rules_in(self.worlds.current);
    }

    /// The rules that this adventure has in a world.
    pub(crate) fn rules_in(&self, world: u64) -> ActiveQuest {
        self.quest.rules().in_world(world).unwrap_or(self.quest)
    }

    /// Selects the adventure. Every stored value stays: what the new quest does
    /// not own itself returns to the common store.
    pub fn set_quest(&mut self, quest: ActiveQuest) {
        let mut memory = self.memory.clone();
        memory.take_back(self.owners());
        self.memory = memory;
        self.quest = quest;
        self.quest_state = quest.rules().new_state();
        self.choose_rules();
        self.hand_over();
    }

    pub(crate) fn owners(&self) -> impl Iterator<Item = &dyn Stored> {
        let owners: [&dyn Stored; 45] = [
            &*self.quest_state,
            &self.hero,
            &self.pack,
            &self.characters,
            &self.effects,
            &self.controllers,
            &self.camera,
            &self.scene,
            &self.buttons,
            &self.sounds,
            &self.display,
            &self.room,
            &self.area,
            &self.companion,
            &self.ground,
            &self.look,
            &self.drawing,
            &self.cast,
            &self.menu,
            &self.dialogue,
            &self.strip,
            &self.solid,
            &self.window,
            &self.stairs,
            &self.doors,
            &self.movables,
            &self.returns,
            &self.maps,
            &self.spark,
            &self.colors,
            &self.edits,
            &self.history,
            &self.outdoors,
            &self.lists,
            &self.tiles,
            &self.motion,
            &self.work,
            &self.picture_store,
            &self.cels,
            &self.residents,
            &self.settings,
            &self.status,
            &self.sequence,
            &self.garnish,
            &self.world,
        ];
        owners.into_iter()
    }

    fn split(&mut self) -> (&mut Memory, impl Iterator<Item = &mut dyn Stored>) {
        let owners: [&mut dyn Stored; 45] = [
            &mut *self.quest_state,
            &mut self.hero,
            &mut self.pack,
            &mut self.characters,
            &mut self.effects,
            &mut self.controllers,
            &mut self.camera,
            &mut self.scene,
            &mut self.buttons,
            &mut self.sounds,
            &mut self.display,
            &mut self.room,
            &mut self.area,
            &mut self.companion,
            &mut self.ground,
            &mut self.look,
            &mut self.drawing,
            &mut self.cast,
            &mut self.menu,
            &mut self.dialogue,
            &mut self.strip,
            &mut self.solid,
            &mut self.window,
            &mut self.stairs,
            &mut self.doors,
            &mut self.movables,
            &mut self.returns,
            &mut self.maps,
            &mut self.spark,
            &mut self.colors,
            &mut self.edits,
            &mut self.history,
            &mut self.outdoors,
            &mut self.lists,
            &mut self.tiles,
            &mut self.motion,
            &mut self.work,
            &mut self.picture_store,
            &mut self.cels,
            &mut self.residents,
            &mut self.settings,
            &mut self.status,
            &mut self.sequence,
            &mut self.garnish,
            &mut self.world,
        ];
        (&mut self.memory, owners.into_iter())
    }

    #[must_use]
    pub fn camera(&self) -> &Camera {
        &self.camera
    }

    pub fn camera_mut(&mut self) -> &mut Camera {
        &mut self.camera
    }

    #[must_use]
    pub fn scene(&self) -> &Scene {
        &self.scene
    }

    pub fn scene_mut(&mut self) -> &mut Scene {
        &mut self.scene
    }

    #[must_use]
    pub fn buttons(&self) -> &Buttons {
        &self.buttons
    }

    pub fn buttons_mut(&mut self) -> &mut Buttons {
        &mut self.buttons
    }

    #[must_use]
    pub fn sounds(&self) -> &Sounds {
        &self.sounds
    }

    pub fn sounds_mut(&mut self) -> &mut Sounds {
        &mut self.sounds
    }

    #[must_use]
    pub fn display(&self) -> &Display {
        &self.display
    }

    pub fn display_mut(&mut self) -> &mut Display {
        &mut self.display
    }

    #[must_use]
    pub fn room(&self) -> &Room {
        &self.room
    }

    pub fn room_mut(&mut self) -> &mut Room {
        &mut self.room
    }

    #[must_use]
    pub fn area(&self) -> &Area {
        &self.area
    }

    pub fn area_mut(&mut self) -> &mut Area {
        &mut self.area
    }

    #[must_use]
    pub fn companion(&self) -> &Companion {
        &self.companion
    }

    pub fn companion_mut(&mut self) -> &mut Companion {
        &mut self.companion
    }

    #[must_use]
    pub fn ground(&self) -> &Ground {
        &self.ground
    }

    pub fn ground_mut(&mut self) -> &mut Ground {
        &mut self.ground
    }

    #[must_use]
    pub fn look(&self) -> &Look {
        &self.look
    }

    pub fn look_mut(&mut self) -> &mut Look {
        &mut self.look
    }

    #[must_use]
    pub fn drawing(&self) -> &Drawing {
        &self.drawing
    }

    pub fn drawing_mut(&mut self) -> &mut Drawing {
        &mut self.drawing
    }

    #[must_use]
    pub fn cast(&self) -> &Cast {
        &self.cast
    }

    pub fn cast_mut(&mut self) -> &mut Cast {
        &mut self.cast
    }

    #[must_use]
    pub fn menu(&self) -> &Menu {
        &self.menu
    }

    pub fn menu_mut(&mut self) -> &mut Menu {
        &mut self.menu
    }

    #[must_use]
    pub fn dialogue(&self) -> &Dialogue {
        &self.dialogue
    }

    pub fn dialogue_mut(&mut self) -> &mut Dialogue {
        &mut self.dialogue
    }

    #[must_use]
    pub fn strip(&self) -> &Strip {
        &self.strip
    }

    pub fn strip_mut(&mut self) -> &mut Strip {
        &mut self.strip
    }

    #[must_use]
    pub fn solid(&self) -> &Solid {
        &self.solid
    }

    pub fn solid_mut(&mut self) -> &mut Solid {
        &mut self.solid
    }

    #[must_use]
    pub fn window(&self) -> &Window {
        &self.window
    }

    pub fn window_mut(&mut self) -> &mut Window {
        &mut self.window
    }

    #[must_use]
    pub fn stairs(&self) -> &Stairs {
        &self.stairs
    }

    pub fn stairs_mut(&mut self) -> &mut Stairs {
        &mut self.stairs
    }

    #[must_use]
    pub fn doors(&self) -> &Doors {
        &self.doors
    }

    pub fn doors_mut(&mut self) -> &mut Doors {
        &mut self.doors
    }

    #[must_use]
    pub fn movables(&self) -> &Movables {
        &self.movables
    }

    pub fn movables_mut(&mut self) -> &mut Movables {
        &mut self.movables
    }

    #[must_use]
    pub fn returns(&self) -> &Returns {
        &self.returns
    }

    pub fn returns_mut(&mut self) -> &mut Returns {
        &mut self.returns
    }

    #[must_use]
    pub fn maps(&self) -> &Maps {
        &self.maps
    }

    pub fn maps_mut(&mut self) -> &mut Maps {
        &mut self.maps
    }

    #[must_use]
    pub fn spark(&self) -> &Spark {
        &self.spark
    }

    pub fn spark_mut(&mut self) -> &mut Spark {
        &mut self.spark
    }

    #[must_use]
    pub fn colors(&self) -> &Colors {
        &self.colors
    }

    pub fn colors_mut(&mut self) -> &mut Colors {
        &mut self.colors
    }

    #[must_use]
    pub fn edits(&self) -> &Edits {
        &self.edits
    }

    pub fn edits_mut(&mut self) -> &mut Edits {
        &mut self.edits
    }

    #[must_use]
    pub fn history(&self) -> &History {
        &self.history
    }

    pub fn history_mut(&mut self) -> &mut History {
        &mut self.history
    }

    #[must_use]
    pub fn outdoors(&self) -> &Outdoors {
        &self.outdoors
    }

    pub fn outdoors_mut(&mut self) -> &mut Outdoors {
        &mut self.outdoors
    }

    #[must_use]
    pub fn lists(&self) -> &Lists {
        &self.lists
    }

    pub fn lists_mut(&mut self) -> &mut Lists {
        &mut self.lists
    }

    #[must_use]
    pub fn tiles(&self) -> &Tiles {
        &self.tiles
    }

    pub fn tiles_mut(&mut self) -> &mut Tiles {
        &mut self.tiles
    }

    #[must_use]
    pub fn motion(&self) -> &Motion {
        &self.motion
    }

    pub fn motion_mut(&mut self) -> &mut Motion {
        &mut self.motion
    }

    #[must_use]
    pub fn work(&self) -> &Work {
        &self.work
    }

    pub fn work_mut(&mut self) -> &mut Work {
        &mut self.work
    }

    #[must_use]
    pub fn picture_store(&self) -> &PictureStore {
        &self.picture_store
    }

    pub fn picture_store_mut(&mut self) -> &mut PictureStore {
        &mut self.picture_store
    }

    #[must_use]
    pub fn cels(&self) -> &Cels {
        &self.cels
    }

    pub fn cels_mut(&mut self) -> &mut Cels {
        &mut self.cels
    }

    #[must_use]
    pub fn residents(&self) -> &Residents {
        &self.residents
    }

    pub fn residents_mut(&mut self) -> &mut Residents {
        &mut self.residents
    }

    #[must_use]
    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    pub fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }

    #[must_use]
    pub fn status(&self) -> &Status {
        &self.status
    }

    pub fn status_mut(&mut self) -> &mut Status {
        &mut self.status
    }

    #[must_use]
    pub fn sequence(&self) -> &Sequence {
        &self.sequence
    }

    pub fn sequence_mut(&mut self) -> &mut Sequence {
        &mut self.sequence
    }

    #[must_use]
    pub fn hero(&self) -> &Hero {
        &self.hero
    }

    pub fn hero_mut(&mut self) -> &mut Hero {
        &mut self.hero
    }

    /// What the hero owns.
    #[must_use]
    pub fn pack(&self) -> &Pack {
        &self.pack
    }

    pub fn pack_mut(&mut self) -> &mut Pack {
        &mut self.pack
    }

    #[must_use]
    pub fn world_state(&self) -> &WorldState {
        &self.world
    }

    pub fn world_state_mut(&mut self) -> &mut WorldState {
        &mut self.world
    }

    /// Persistent state defined by the active quest.
    #[must_use]
    pub fn quest_state(&self) -> &dyn QuestState {
        &*self.quest_state
    }

    pub fn quest_state_mut(&mut self) -> &mut dyn QuestState {
        &mut *self.quest_state
    }

    /// One byte, wherever its authority lives now.
    #[inline]
    pub fn stored_byte(&self, position: Field) -> u8 {
        self.memory
            .byte(position)
            .unwrap_or_else(|| self.owned_byte(position))
    }

    fn owned_byte(&self, position: Field) -> u8 {
        match self.directory().find(position) {
            Some(spot) => {
                let owner = self.owners().nth(1 + usize::from(spot.owner));
                let owner = owner.expect("an owner of the directory");
                owner.byte(usize::from(spot.place), usize::from(spot.offset))
            }
            None => self.memory.owned_byte(self.owners().take(1), position),
        }
    }

    /// Who has each byte, except for what the quest keeps: that is another
    /// for each quest.
    fn directory(&self) -> &'static Directory {
        static DIRECTORY: OnceLock<Directory> = OnceLock::new();
        DIRECTORY.get_or_init(|| Directory::of(self.owners().skip(1)))
    }

    #[inline]
    pub fn set_stored_byte(&mut self, position: Field, value: u8) {
        if !self.memory.set_byte(position, value) {
            self.set_owned_byte(position, value);
        }
    }

    fn set_owned_byte(&mut self, position: Field, value: u8) {
        let spot = self.directory().find(position);
        let (memory, mut owners) = self.split();
        match spot {
            Some(spot) => {
                let owner = owners.nth(1 + usize::from(spot.owner));
                let owner = owner.expect("an owner of the directory");
                owner.set_byte(usize::from(spot.place), usize::from(spot.offset), value);
            }
            None => memory.set_owned_byte(owners.take(1), position, value),
        }
    }

    /// Fields that no domain owns.
    pub(crate) fn unowned(&self) -> &Memory {
        &self.memory
    }

    #[cfg(any(test, feature = "layout"))]
    pub(crate) fn unowned_mut(&mut self) -> &mut Memory {
        &mut self.memory
    }

    /// A stored buffer. Debug builds reject one that Rust data has replaced.
    #[track_caller]
    pub(crate) fn buffer(&self, place: Place) -> &[u8] {
        self.check_buffer(place);
        self.memory.bytes(place.field, place.length)
    }

    #[track_caller]
    pub(crate) fn buffer_mut(&mut self, place: Place) -> &mut [u8] {
        self.check_buffer(place);
        self.memory.bytes_mut(place.field, place.length)
    }

    #[track_caller]
    pub(crate) fn check_buffer(&self, place: Place) {
        if cfg!(debug_assertions)
            && let Some(owner) = owner_of(self.owners(), place)
        {
            panic!("raw access to {place:?}, which the {owner} state owns");
        }
    }
}
