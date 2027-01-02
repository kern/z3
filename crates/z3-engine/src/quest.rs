//! The boundary between the engine and the adventure running on it.
//!
//! The engine knows how rooms, screens, doors, stairs and music work. Which
//! room or screen behaves specially is the quest's business: engine code asks
//! the active [`Quest`] and never compares against a location itself. Every
//! default is neutral, so a quest states only its own exceptions.

use core::fmt;

use core::any::Any;

use crate::characters::bodies::Gait;
use crate::characters::{CharacterRules, HiddenFind, OverlordStart, PowderEffect};
pub use crate::fields::store::Stored;
use crate::game_state::GameState;
use crate::overworld::land::{Arrival, Inhabitant, Land, Tile};
use crate::state::numbers::Limits;

use crate::characters::sprite_state::SpriteInitialProperties;
use crate::fields::Place;

/// One auxiliary sprite palette and where it goes in color memory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ApparitionPalette {
    pub source: usize,
    pub destination: usize,
}

/// Location-specific behavior supplied by an adventure.
///
/// Answers must depend only on the arguments. Live state belongs in
/// [`GameState`], where saves and parity checks see it.
pub trait Quest: Sync {
    fn name(&self) -> &'static str;

    /// How much of everything there can be. With `None` every amount has the
    /// original's one or two bytes; otherwise it has 64 bits.
    fn limits(&self, _memory: &GameState) -> Option<Limits> {
        None
    }

    /// The health a kind of character starts with, if more than
    /// [`Self::sprite_stats`] has room for. Needs [`Self::limits`].
    fn character_health(&self, _kind: u8) -> Option<i64> {
        None
    }

    /// The health that a hit takes from the character in a slot. `damage` is
    /// what the engine's table says, up to 250.
    fn hit_strength(&self, _memory: &GameState, _slot: usize, damage: u8) -> i64 {
        i64::from(damage)
    }

    /// One of the quest's lands: outdoors of any size, instead of the
    /// original's areas. The hero comes there with [`GameState::enter_land`].
    fn land(&self, _land: u64) -> Option<&'static dyn Land> {
        None
    }

    /// Where the hero comes out when they leave this room, if that is a land.
    fn land_outside(&self, _memory: &GameState, _room: u16) -> Option<Arrival> {
        None
    }

    /// Whether someone who lives on a land would be out now. Who is not does not
    /// appear when the hero comes close.
    fn is_about(&self, _memory: &GameState, _one: &Inhabitant) -> bool {
        true
    }

    /// A tool or a blow changed a tile, which was `tile` until now. The place
    /// counts in tiles.
    fn on_tile_worked(&self, _memory: &mut GameState, _place: Arrival, _tile: Tile) {}

    /// The health that falling into a pit takes on a land. The hero comes out
    /// where they last stood firmly.
    fn pit_damage(&self) -> i64 {
        8
    }

    /// Whether the hero cannot walk through characters of a kind on a land.
    fn is_solid(&self, _kind: u8) -> bool {
        false
    }

    /// The pictures of a kind for each way they can go. With it
    /// [`Game::face_ahead`](crate::game::Game::face_ahead) chooses them.
    fn gait(&self, _kind: u8) -> Option<&'static Gait> {
        None
    }

    /// The rules of one of the quest's worlds, if they differ from these.
    fn in_world(&self, _world: u64) -> Option<ActiveQuest> {
        None
    }

    /// Fresh persistent state, saved and compared with everything else.
    fn new_state(&self) -> Box<dyn QuestState> {
        Box::new(NoState)
    }

    /// Room-state bit recording that this room's cracked floor was bombed open.
    fn bombed_floor_flag(&self, _room: u16) -> Option<u16> {
        None
    }
    /// Whether rain is heard at full volume when entering through a door.
    fn rain_is_loud_on_entry(&self, _room: u16) -> bool {
        false
    }
    /// Whether the floor indicator switches rain to its indoor sound.
    fn rain_is_muffled_indoors(&self, _room: u16) -> bool {
        true
    }
    /// Whether shutters stay open on arrival, given the live room state bits.
    fn shutters_stay_open(&self, _room: u16, _room_state: u16) -> bool {
        false
    }
    /// Whether the follower leaves the party on this room's spiral stairs.
    fn follower_leaves_on_stairs(&self, _follower: u8, _room: u16) -> bool {
        false
    }
    /// Main module started by walking north out of the room, if not a room.
    fn north_exit_module(&self, _room: u16) -> Option<u8> {
        None
    }
    /// Song started by arriving here on a staircase. The old one fades first.
    fn staircase_song(&self, _room: u16) -> Option<u8> {
        None
    }
    /// Floor number forced when arriving here on a staircase.
    fn staircase_floor(&self, _room: u16) -> Option<u8> {
        None
    }
    /// Palettes to load for a see-through character that appears in this room.
    fn apparition_palettes(&self, _room: u16) -> &'static [ApparitionPalette] {
        &[]
    }
    /// Replaces the room number used to look up a special outdoor area.
    fn special_area_room(&self, room: u16) -> u16 {
        room
    }
    /// Whether leaving this room skips the walk out of the doorway.
    fn exits_without_walking(&self, _room: u16) -> bool {
        false
    }
    /// Whether the special area reached from this room shows a fixed backdrop.
    fn has_fixed_backdrop(&self, _room: u16) -> bool {
        false
    }
    /// Whether entrances on this screen are behind a waterfall.
    fn has_waterfall_entrance(&self, _screen: u8) -> bool {
        false
    }
    /// Whether digging at this map position uncovers a buried item.
    fn has_buried_item(&self, _screen: u16, _position: u16) -> bool {
        false
    }
    /// Whether the screen's overlay stays still while the camera scrolls.
    fn has_static_overlay(&self, _screen: u8) -> bool {
        false
    }
    /// Whether a distant view, not a weather layer, fills this screen's backdrop.
    fn has_distant_backdrop(&self, _screen: u8) -> bool {
        false
    }
    /// Whether a warp to this screen clears the backdrop color to black.
    fn warp_clears_backdrop(&self, _screen: u16) -> bool {
        false
    }
    /// Whether the white fade on this screen starts from a black backdrop.
    fn white_fade_clears_backdrop(&self, _screen: u16) -> bool {
        false
    }
    /// Whether the opening storm is still going on.
    fn is_raining(&self, _memory: &GameState) -> bool {
        false
    }
    /// Whether the hero can fight, save and use the select menu yet.
    fn hero_is_armed(&self, _memory: &GameState) -> bool {
        true
    }
    /// Whether entering the starting room begins with the hero asleep.
    fn wakes_in_bed(&self, _memory: &GameState) -> bool {
        false
    }
    /// Whether anything has happened yet; before that, arrival keeps the hero in place.
    fn has_begun(&self, _memory: &GameState) -> bool {
        true
    }
    /// Whether the large overworld doors still open as ordinary big doors.
    fn big_doors_are_sealed(&self, _memory: &GameState) -> bool {
        true
    }
    /// Whether dying returns the hero to the first world.
    fn resets_world_on_death(&self, _memory: &GameState) -> bool {
        false
    }
    /// Which of the overworld sprite placements is active.
    fn overworld_sprite_stage(&self, _memory: &GameState) -> usize {
        0
    }
    /// Which of the overworld sprite graphics sets is active.
    fn overworld_graphics_stage(&self, _memory: &GameState) -> usize {
        0
    }
    /// Whether this room is lit even though its own data calls it dark.
    fn room_is_lit(&self, _memory: &GameState, _room: u16) -> bool {
        false
    }
    /// Song for arriving indoors, given the entrance's own song.
    fn entrance_song(&self, _memory: &GameState, song: u8) -> u8 {
        song
    }
    /// Song for resuming at a starting point, given that point's own song.
    fn resume_song(&self, _memory: &GameState, _starting_point: usize, song: u8) -> u8 {
        song
    }
    /// Whether falling into an entrance with this song fades the current one.
    fn falling_entrance_fades_song(&self, _memory: &GameState, _song: u8) -> bool {
        true
    }
    /// Song for a moment that every quest has. 0 leaves the music alone.
    fn song_for(&self, _moment: Moment) -> u8 {
        0
    }
    /// What is heard once the hero has finished admiring a new item.
    fn after_receipt(&self, _item: u8) -> Option<ReceiptSound> {
        None
    }
    /// Colors of the glowing ground.
    fn ember_colors(&self) -> EmberColors {
        EmberColors {
            flash: &[0; 35],
            glow: &[0; 40],
        }
    }
    /// Music used while walking the overworld.
    fn overworld_songs(&self, _memory: &GameState) -> OverworldSongs {
        OverworldSongs::default()
    }
    /// Song and animated tiles on arriving outdoors from `room`.
    fn outdoor_arrival(&self, _memory: &GameState, _screen: u8, _room: u8) -> OutdoorArrival {
        OutdoorArrival::default()
    }
    /// Song command for walking through a doorway, before the engine turns it
    /// into a fade. `None` keeps the current song playing.
    fn doorway_song_change(&self, _memory: &GameState, entrance_song: u8) -> Option<u8> {
        Some(entrance_song)
    }
    /// Song started when a sprite of this kind dies on this screen.
    fn song_after_death_of(&self, _memory: &GameState, _kind: u8, _screen: u8) -> Option<u8> {
        None
    }
    /// Whether deaths keep adding up after this dungeon is finished.
    fn keeps_death_count_after(&self, _dungeon: u8) -> bool {
        false
    }
    /// Which saved key counter this dungeon uses.
    fn key_slot(&self, dungeon: u8) -> usize {
        usize::from(dungeon >> 1)
    }
    /// Whether scrolling into this room keeps the previous layer setup.
    fn keeps_layers_on_arrival(&self, _room: u16) -> bool {
        false
    }
    /// What falling into this room does to the floor number.
    fn floor_after_fall(&self, _room: u8) -> FloorChange {
        FloorChange::Down
    }
    /// Song that takes over on reaching this room by stairs or by falling.
    fn approach_song(&self, _memory: &GameState, _room: u16) -> Option<ApproachSong> {
        None
    }
    /// Song that takes over on walking into this room.
    fn door_song(&self, _room: u16) -> Option<u8> {
        None
    }
    /// Whether the hero can use this entrance with this follower.
    fn follower_may_enter(&self, follower: u8, _entrance: i32) -> bool {
        follower == 0
    }
    /// Whether the song keeps playing through a mosaic exit from this screen.
    fn mosaic_exit_keeps_song(&self, _screen: u8) -> bool {
        false
    }
    /// Whether the song keeps playing on a mosaic arrival at this screen.
    fn mosaic_arrival_keeps_song(&self, _screen: u8) -> bool {
        false
    }
    /// Whether this screen has an ambient sound that stops on leaving.
    fn leaving_silences_ambience(&self, _screen: u8) -> bool {
        false
    }
    /// Whether leaving this room returns to the doorway used to enter it.
    fn remembers_its_entrance(&self, room: u16) -> bool {
        (0x100..0x180).contains(&room)
    }
    /// Whether the hero walks down, not up, into this overworld entrance.
    fn entrance_is_walked_down_into(&self, _entrance: u16) -> bool {
        false
    }
    /// A map block replaced every time this screen loads: position and block.
    fn map_patch(&self, _screen: u16) -> Option<(usize, u16)> {
        None
    }
    /// Whether this follower is a bomb being carried along.
    fn bomb_follower(&self, _follower: u8) -> bool {
        false
    }
    /// The follower whose blast the engine imitates when a carried bomb goes off.
    fn exploding_follower(&self) -> u8 {
        0
    }
    /// The unseen speaker who follows the hero after the story sword is drawn.
    fn voice_after_sword(&self) -> Option<u8> {
        None
    }
    /// Where this follower's pictures are in the asset file.
    fn follower_artwork(&self, _follower: u8) -> FollowerArtwork {
        FollowerArtwork {
            pack: 0x66,
            offset: 0,
        }
    }
    /// Whether light from the floor above falls into the room that has a
    /// drawing for it.
    fn light_falls_from_above(&self, _memory: &GameState) -> bool {
        false
    }
    /// Whether the wall on this screen only opens for the bomb follower.
    fn secret_needs_bomb_follower(&self, _screen: usize) -> bool {
        false
    }
    /// Whether rain is animated on this screen.
    fn rain_falls_on(&self, _memory: &GameState, _screen: u8) -> bool {
        false
    }
    /// Weather or backdrop layer drawn over this screen.
    fn overlay(&self, _memory: &GameState, _screen: u16, _room: u16) -> Overlay {
        Overlay::Shown(0x96)
    }
    /// How that layer moves and blends with the screen.
    fn overlay_look(&self, _overlay: u16) -> OverlayLook {
        OverlayLook::default()
    }
    /// Whether this screen shows even layers that are otherwise unseen until
    /// the camera moves.
    fn shows_every_overlay(&self, _screen: u8, _by_mirror: bool) -> bool {
        false
    }
    /// Where the hero lies when the adventure starts asleep.
    fn bed(&self) -> (u16, u16) {
        (0, 0)
    }
    /// Where the hero goes, and how, after beating the boss of this room.
    fn boss_exit(&self, _room: u8) -> Option<BossExit> {
        None
    }
    /// Records a boss exit of the kind [`BossExitSequence::ChangeWorlds`].
    fn on_boss_changed_worlds(&self, _memory: &mut GameState) {}
    /// Whether loading with this follower uses the saved starting point.
    fn follower_resumes_at_starting_point(&self, _follower: u8) -> bool {
        false
    }
    /// Whether this follower is gone once the hero is outside.
    fn follower_leaves_outdoors(&self, _follower: u8) -> bool {
        false
    }
    /// Whether this follower is lost when the hero dies.
    fn follower_leaves_on_death(&self, _follower: u8) -> bool {
        false
    }
    /// Whether dying with this follower abandons the current dungeon.
    fn follower_restarts_outside(&self, _follower: u8) -> bool {
        false
    }
    /// Whether this follower, once left behind, stays there when the hero is
    /// set down by the bird.
    fn follower_waits_when_dropped(&self, _follower: u8) -> bool {
        false
    }
    /// Whether this follower is lost when the bird picks the hero up.
    fn follower_leaves_in_flight(&self, _follower: u8) -> bool {
        false
    }
    /// What this follower becomes when a dash leaves it behind.
    fn follower_shaken_off_by_dash(&self, _follower: u8) -> Option<u8> {
        None
    }
    /// Whether this follower is waiting to be picked up again.
    fn follower_is_waiting(&self, _follower: u8) -> bool {
        false
    }
    /// Message shown instead of using the mirror with this follower.
    fn mirror_refusal(&self, _follower: u8) -> Option<u16> {
        None
    }
    /// What travelling between worlds does to this follower.
    fn follower_after_mirror(&self, _follower: u8) -> MirroredFollower {
        MirroredFollower::Same
    }
    /// Whether playing the flute here breaks a landmark open.
    fn flute_opens_landmark(&self, _screen: u16, _x: u16, _y: u16) -> bool {
        false
    }
    /// Whether shallow water on this screen sounds like a swamp.
    fn is_swamp(&self, _screen: u8) -> bool {
        false
    }
    /// Whether pits on this screen hurt instead of leading somewhere.
    fn pits_only_hurt(&self, _screen: u8) -> bool {
        false
    }
    /// Animated tile set used by this screen.
    fn animated_tiles(&self, _screen: u8) -> u8 {
        0x5a
    }
    /// Backdrop and haze of an overworld screen.
    fn screen_look(&self, _screen: u16, _room: u16) -> ScreenLook {
        ScreenLook::default()
    }
    /// Volcanic palette animation of this screen.
    fn embers(&self, _memory: &GameState, _screen: u8) -> Option<Embers> {
        None
    }
    /// Runs when a peg on the overworld is hammered down. Returns whether the
    /// map changed and has to be redrawn.
    fn peg_hammered(&self, _memory: &mut GameState, _position: u16) -> bool {
        false
    }

    // World map

    /// Room that stands for the second world when the game is continued there.
    fn second_world_room(&self) -> u16 {
        0
    }
    /// Question asked on loading a save, or `None` to start without asking.
    fn start_choice_message(&self, _memory: &GameState) -> Option<u16> {
        None
    }
    /// Starting points offered by that question, in order.
    fn start_points(&self) -> &'static [u8] {
        &[0]
    }
    /// How the overworld is divided into screens.
    fn world_layout(&self) -> &'static WorldLayout {
        &WorldLayout::SMALL_SCREENS
    }
    /// Draws a change that stays once the screen's lasting event has happened.
    fn draw_lasting_change(&self, _memory: &mut GameState, _screen: u16) {}
    /// A way into a hidden area for a player standing on this tile.
    fn hidden_passage(&self, _screen: u16, _tile: u16) -> Option<HiddenPassage> {
        None
    }
    /// Direction walked when leaving a hidden area from this tile.
    fn hidden_area_exit(&self, _screen: u16, _tile: u16) -> Option<u8> {
        None
    }
    /// Runs whenever a new overworld screen loads.
    fn on_screen_change(&self, _memory: &mut GameState) {}
    fn song_when_mist_clears(&self, _screen: u8) -> Option<u8> {
        None
    }
    /// Song that replaces the screen's own after flying there.
    fn song_on_landing(&self, _memory: &GameState, _screen: u8) -> Option<u8> {
        None
    }
    /// Whether the player leaves this room above, not on, the doorstep.
    fn exit_is_above_doorstep(&self, _room: u16) -> bool {
        true
    }
    /// Item picture that must be ready whenever this screen is entered.
    fn screen_picture(&self, _screen: u8) -> Option<u8> {
        None
    }
    /// Where the hero lands after falling into a hole with no listed target.
    fn entrance_below_unlisted_holes(&self) -> u8 {
        0
    }
    /// The last battle's room: no map, torches that die sooner, and death
    /// returns the hero outdoors.
    fn is_final_arena(&self, _room: u16) -> bool {
        false
    }
    /// Highland screens have their own animated tiles and colors.
    fn is_highland(&self, _screen: u8) -> bool {
        false
    }
    fn backdrop_color(&self, _screen: u16, _area: u16) -> u16 {
        0x2669
    }
    /// Fixed color set on arrival, as raw red, green and blue values.
    fn arrival_tint(&self, _screen: u8) -> Option<[u8; 3]> {
        None
    }
    /// Fixed color restored after a flash.
    fn resting_tint(&self, _screen: u8) -> [u8; 3] {
        [0x20, 0x40, 0x80]
    }
    /// Which substitute secrets this screen never uses, as slot bits.
    fn ordinary_secrets(&self, _screen: u8) -> u8 {
        0
    }
    fn travel_destinations(&self) -> &'static [Destination; 8] {
        &[Destination { x: 0, y: 0 }; 8]
    }
    fn map_icon(&self, _memory: &GameState, _icon: usize, _second_world: bool) -> Option<MapIcon> {
        None
    }

    // Dungeons

    fn dungeon_facts(&self, _dungeon: usize) -> DungeonFacts {
        DungeonFacts::default()
    }
    /// Room shown on the map for one that shares its place with another.
    fn room_on_map(&self, room: u16) -> u16 {
        room
    }
    fn is_boss_room(&self, _room: u16) -> bool {
        false
    }
    fn has_dungeon_prize(&self, _memory: &GameState, _dungeon: usize) -> bool {
        false
    }
    /// Item that falls when the dungeon's boss is beaten.
    fn dungeon_prize(&self, _dungeon: usize) -> u8 {
        0
    }
    /// Whether the player already has what the dungeon's big chest held.
    fn has_dungeon_treasure(&self, _memory: &GameState, _dungeon: usize) -> bool {
        false
    }
    fn prize_lands_mid_quadrant(&self, _dungeon: u8) -> bool {
        false
    }
    fn prize_floats(&self, _room: u16) -> bool {
        false
    }
    /// Whether picking up this prize finishes the dungeon.
    fn prize_ends_dungeon(&self, _item: u8) -> bool {
        true
    }
    fn chest_game(&self, _room: u8) -> ChestGame {
        const RUPEES: [u8; 16] = [0x34; 16];
        ChestGame::Drawn {
            first: 0,
            prizes: &RUPEES,
        }
    }
    fn on_dam_opened(&self, _memory: &mut GameState) {}
    /// Entrance scene started by casting this spell where the player stands.
    fn spell_opens_entrance(&self, _memory: &GameState, _spell: Spell) -> Option<u8> {
        None
    }
    fn fire_can_open_entrance(&self, _screen: u8) -> bool {
        false
    }

    // Characters

    /// Starting properties of a kind of sprite.
    fn sprite_stats(&self, _kind: u8) -> SpriteInitialProperties {
        SpriteInitialProperties::default()
    }
    /// How a kind departs from an ordinary character.
    fn character_rules(&self, _kind: u8) -> CharacterRules {
        CharacterRules::ORDINARY
    }
    /// Message shown when a character of this kind is about to fall.
    fn last_words(&self, _memory: &GameState, _kind: u8) -> Option<u16> {
        None
    }
    /// What the strongest dust turns characters into.
    fn harmless_form(&self) -> u8 {
        0
    }
    fn powder_effect(&self, _memory: &GameState, _kind: u8) -> PowderEffect {
        PowderEffect::Damage
    }
    /// What a pot, bush or stone with this number, counting from 1, hides.
    fn hidden_find(&self, _secret: u8) -> HiddenFind {
        HiddenFind::default()
    }
    fn overlord_start(&self, _kind: u8) -> OverlordStart {
        OverlordStart::default()
    }
    fn lightning_tiles_are_low(&self, _room: u8) -> bool {
        false
    }

    // The quest's own main modules

    /// Whether this main module replays rooms for the credits.
    fn is_credits(&self, _module: u8) -> bool {
        false
    }
    /// Whether this main module tells the opening story.
    fn is_prologue(&self, _module: u8) -> bool {
        false
    }

    // Items

    /// Describes an item the quest adds. Numbers up to
    /// [`LAST_ENGINE_ITEM`](crate::hero::inventory_receipt::LAST_ENGINE_ITEM) belong
    /// to the engine and are never asked about.
    fn new_item(&self, _item: u8) -> Option<NewItem> {
        None
    }
    /// How receiving this item is celebrated.
    fn celebration(&self, _item: u8) -> Celebration {
        Celebration::Ordinary
    }
    /// Keeps one of the numbers that the engine's item list leaves to the
    /// quest. Returns whether the chosen tool's icon may have changed.
    fn on_story_item(&self, _memory: &mut GameState, _item: u8) -> bool {
        false
    }
    fn has_story_item(&self, _memory: &GameState, _item: u8) -> bool {
        false
    }
    /// Whether the quest plays a scene for this item that has its own length
    /// and may change the songs of the overworld.
    fn receipt_is_scene(&self, _item: u8) -> bool {
        false
    }
    /// The item behind number `prize` of the things that fall from above.
    fn falling_item(&self, _prize: u8) -> u8 {
        0x26
    }
    /// Picture of a boss's prize while it falls.
    fn prize_picture(&self, _item: u8) -> u8 {
        3
    }
    /// Whether the hero keeps the usual shape in the second world.
    fn hero_keeps_shape(&self, _memory: &GameState) -> bool {
        true
    }
    /// Records that the hero received one of the quest's own items.
    fn on_new_item(&self, _memory: &mut GameState, _item: u8) {}

    /// How many groups of sixteen characters can be about at once, up to
    /// [`MAX_CHARACTER_GROUPS`](crate::characters::groups::MAX_CHARACTER_GROUPS). Each can
    /// draw 128 pictures.
    fn character_groups(&self) -> u8 {
        1
    }
    /// How many pages of 20 cells the item menu has, up to [`MAX_MENU_PAGES`].
    /// The engine's own tools are on the first.
    fn menu_pages(&self) -> u8 {
        1
    }
    /// Puts the quest's own tool in a menu cell, in place of the engine's.
    /// Cells of the first page count from 1; [`menu_cell`] gives the others.
    /// The tool's name comes from [`Quest::item_name`] and its use from
    /// [`QuestScenes::use_tool`](crate::scenes::QuestScenes::use_tool), which
    /// is given the cell's number for tools on later pages.
    fn menu_tool(&self, _memory: &GameState, _cell: u8) -> Option<MenuTool> {
        None
    }

    // Words and pictures

    fn system_message(&self, _message: SystemMessage) -> u16 {
        0
    }
    /// Text for receiving an item, given the item and how it was received.
    fn receipt_message(&self, _memory: &GameState, _item: u8, _source: u8) -> Option<ItemMessage> {
        None
    }
    /// Name of an equipped item, as two rows of eight menu tiles.
    fn item_name(&self, _item: u8, _level: u8) -> &'static [u16] {
        &BLANK_NAME
    }
    fn unassigned_button_name(&self) -> &'static [u16] {
        &BLANK_NAME
    }
    /// The charm the hero carries, as four menu tiles.
    fn charm_icon(&self, _memory: &GameState) -> Option<[u16; 4]> {
        None
    }
    /// The status screen's progress panel, relative to its corner.
    fn progress_panel(&self, _memory: &GameState) -> Vec<PanelTile> {
        Vec::new()
    }
    /// File name of a saved chapter shipped with the quest.
    fn chapter_save(&self, _chapter: usize) -> Option<&'static str> {
        None
    }
}

/// Eight by two empty menu tiles.
static BLANK_NAME: [u16; 16] = [0x24f5; 16];

/// How the 8 by 8 overworld grid is divided. Large areas span four grid cells
/// and share the entry of their top-left cell.
#[derive(Debug)]
pub struct WorldLayout {
    pub heads: [u8; 64],
    pub origin_x: [u16; 64],
    pub origin_y: [u16; 64],
    pub scroll_x: [u16; 64],
    pub scroll_y: [u16; 64],
    /// Map-loading offsets for leaving up, down, left and right, by new cell.
    pub edge_offsets: [u16; 256],
    /// Where a bombed-open entrance is drawn, by screen of either world.
    pub bombed_entrances: [u16; 128],
    /// Two for a small and four for a large area, by screen.
    pub sprite_sizes: [u8; 192],
}

impl WorldLayout {
    /// Sixty-four separate small screens.
    pub const SMALL_SCREENS: Self = {
        let mut layout = Self {
            heads: [0; 64],
            origin_x: [0; 64],
            origin_y: [0; 64],
            scroll_x: [0; 64],
            scroll_y: [0; 64],
            edge_offsets: [0; 256],
            bombed_entrances: [0; 128],
            sprite_sizes: [2; 192],
        };
        let mut cell = 0;
        while cell < 64 {
            let (x, y) = ((cell % 8) as u16 * 0x200, (cell / 8) as u16 * 0x200);
            layout.heads[cell] = cell as u8;
            layout.origin_x[cell] = x;
            layout.origin_y[cell] = y;
            layout.scroll_x[cell] = x.wrapping_sub(0x100);
            layout.scroll_y[cell] = y.wrapping_sub(0xe0);
            layout.edge_offsets[cell] = 0x60;
            layout.edge_offsets[64 + cell] = 0x40;
            layout.edge_offsets[128 + cell] = 0x1800;
            layout.edge_offsets[192 + cell] = 0x1000;
            cell += 1;
        }
        layout
    };
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HiddenPassage {
    pub direction: u8,
    pub area: u16,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Destination {
    pub x: u16,
    pub y: u16,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MapIcon {
    pub x: u16,
    pub y: u16,
    /// Tile in the high byte and attributes in the low one, or zero for a dot.
    pub look: u16,
}

/// What the dungeon map screen shows for one dungeon.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DungeonFacts {
    /// Floors above ground, below ground, and map layout flags.
    pub floors: u16,
    pub name_icon: i8,
    pub boss_room: u16,
    pub boss_floor: i16,
    pub boss_offset: i16,
}

impl Default for DungeonFacts {
    fn default() -> Self {
        Self {
            floors: 0x10,
            name_icon: -1,
            boss_room: 15,
            boss_floor: -1,
            boss_offset: -1,
        }
    }
}

/// Prizes of a pay-to-open chest room, as item numbers.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChestGame {
    /// Each chest draws one of sixteen prizes, counting from `first`.
    Drawn { first: u8, prizes: &'static [u8] },
    /// Eight prizes, the last of which can be won only once.
    OneGrandPrize { prizes: &'static [u8] },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Spell {
    Ether,
    Quake,
}

pub const MENU_PAGE_CELLS: u8 = 20;
pub const MAX_MENU_PAGES: u8 = 8;
/// Distance between the numbers of cells on neighboring pages. It leaves room
/// for the numbers after 20 that the engine uses for bottles.
const MENU_PAGE_STEP: u8 = 32;

/// The number of a menu cell. Pages and positions count from 0.
///
/// # Panics
/// Panics if the menu cannot have such a cell.
#[must_use]
pub const fn menu_cell(page: u8, position: u8) -> u8 {
    assert!(page < MAX_MENU_PAGES && position < MENU_PAGE_CELLS);
    page * MENU_PAGE_STEP + position + 1
}

/// The page and position of a cell after the first page.
pub(crate) const fn later_menu_cell(cell: u8) -> Option<(u8, u8)> {
    if cell <= MENU_PAGE_STEP {
        return None;
    }
    let (page, position) = (cell / MENU_PAGE_STEP, cell % MENU_PAGE_STEP);
    if position == 0 || position > MENU_PAGE_CELLS {
        return None;
    }
    Some((page, position - 1))
}

/// A quest's own tool in the item menu.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MenuTool {
    /// Whether the hero has it. Others are left blank and cannot be chosen.
    pub owned: bool,
    /// Tiles from left to right, top row first.
    pub icon: [u16; 4],
}

/// How an item the quest adds looks when it is held up.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NewItem {
    /// Number of the picture among the item pictures.
    pub picture: u8,
    /// Whether the picture is 16 pixels wide rather than 8.
    pub wide: bool,
    pub palette: u8,
}

/// A sprite graphics pack and an offset in the decoded follower sheet.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FollowerArtwork {
    pub pack: usize,
    pub offset: u16,
}

/// How much is made of receiving an item.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Celebration {
    Ordinary,
    /// A boss's prize.
    Prize,
    /// A boss's prize that starts a scene, for which the hero drops everything.
    GrandPrize,
}

/// Messages the engine itself shows.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SystemMessage {
    ChestGameUnpaid,
    ChestGameFinished,
    BigKeyNeeded,
    NoMagic,
    WetSign,
    PauseMenu,
    AfterDeathMenu,
    FollowerCannotEnter,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ItemMessage {
    pub text: u16,
    pub sound: Option<u8>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PanelTile {
    pub x: usize,
    pub y: usize,
    pub tile: u16,
}

/// State a quest keeps in saves. The engine stores and maps it without knowing
/// its type; the quest gets it back by downcasting.
pub trait QuestState: Stored + Any + fmt::Debug + Send + Sync {
    fn clone_box(&self) -> Box<dyn QuestState>;
}

impl<T: Stored + Any + Clone + fmt::Debug + Send + Sync> QuestState for T {
    fn clone_box(&self) -> Box<dyn QuestState> {
        Box::new(self.clone())
    }
}

impl Clone for Box<dyn QuestState> {
    fn clone(&self) -> Self {
        (**self).clone_box()
    }
}

impl PartialEq for dyn QuestState {
    fn eq(&self, other: &Self) -> bool {
        self.places() == other.places()
            && self.places().iter().enumerate().all(|(index, place)| {
                (0..place.length).all(|i| self.byte(index, i) == other.byte(index, i))
            })
    }
}

impl Eq for dyn QuestState {}

/// State of a quest that remembers nothing of its own.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoState;

impl Stored for NoState {
    fn name(&self) -> &'static str {
        "empty quest"
    }
    fn places(&self) -> &'static [Place] {
        &[]
    }
    fn byte(&self, _place: usize, _offset: usize) -> u8 {
        unreachable!("owns nothing")
    }
    fn set_byte(&mut self, _place: usize, _offset: usize, _value: u8) {
        unreachable!("owns nothing")
    }
}

/// Which of the overworld song tables is active.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct OverworldSongs {
    pub set: usize,
    pub special_area: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OutdoorArrival {
    pub song: u8,
    pub animated_tiles: u8,
}

impl Default for OutdoorArrival {
    fn default() -> Self {
        Self {
            song: 2,
            animated_tiles: 0x5a,
        }
    }
}

/// No adventure at all: every place is ordinary and nothing is remembered.
#[derive(Clone, Copy, Debug, Default)]
pub struct BlankQuest;

impl Quest for BlankQuest {
    fn name(&self) -> &'static str {
        "blank"
    }
}

/// The quest attached to live memory. Rules are immutable and are not part of
/// the legacy image.
#[derive(Clone, Copy)]
pub struct ActiveQuest(&'static dyn Quest);

impl ActiveQuest {
    #[must_use]
    pub const fn new(quest: &'static dyn Quest) -> Self {
        Self(quest)
    }

    #[must_use]
    pub fn rules(self) -> &'static dyn Quest {
        self.0
    }
}

impl Default for ActiveQuest {
    fn default() -> Self {
        Self(&BlankQuest)
    }
}

impl fmt::Debug for ActiveQuest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("ActiveQuest").field(&self.0.name()).finish()
    }
}

impl PartialEq for ActiveQuest {
    fn eq(&self, other: &Self) -> bool {
        self.0.name() == other.0.name()
    }
}

impl Eq for ActiveQuest {}

/// Effect of a fall on the floor number.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FloorChange {
    Down,
    Keep,
    Set(u8),
}

/// A song tied to approaching a room, usually a boss.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ApproachSong {
    pub song: u8,
    /// Do not restart the song if it is already playing.
    pub keep_if_playing: bool,
    /// Whether the boss is beaten, or `None` if beating it changes nothing.
    pub cleared: Option<bool>,
}

/// Layer drawn over an overworld screen.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Overlay {
    /// Map number whose tiles make up the layer.
    Shown(u16),
    Hidden {
        ambience: Option<u8>,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OverlayLook {
    pub veil: Veil,
    pub drift_x: Drift,
    pub drift_y: Drift,
    /// Starts one screen further down.
    pub starts_lower: bool,
}

impl Default for OverlayLook {
    fn default() -> Self {
        Self {
            veil: Veil::Unseen,
            drift_x: Drift::Half,
            drift_y: Drift::Half,
            starts_lower: false,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Veil {
    /// Mixed with the screen, half and half.
    Translucent,
    /// Drawn behind the screen.
    Behind,
    Unseen,
}

/// How far a layer moves when the camera does.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Drift {
    Half,
    Quarter,
    /// It moves by itself.
    Own,
}

/// What happens after a boss is beaten.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BossExit {
    pub destination: u8,
    pub sequence: BossExitSequence,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BossExitSequence {
    Prize,
    GrandPrize,
    ChangeWorlds,
    FinalBattle,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MirroredFollower {
    Same,
    Becomes(u8),
    Leaves,
    LeavesIfSetDown,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ScreenLook {
    pub backdrop: u16,
    pub backdrop_on_sub_screen: bool,
    pub haze: Haze,
}

impl Default for ScreenLook {
    fn default() -> Self {
        Self {
            backdrop: 0x2669,
            backdrop_on_sub_screen: false,
            haze: Haze::None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Haze {
    None,
    Rain,
    /// Fixed red, green and blue register values.
    Color([u8; 3]),
    /// No fixed color: the screen scrolls its own backdrop layer.
    Layer,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Moment {
    InFirstWorld,
    InOtherWorld,
    ChangingWorlds,
    PrizeWon,
    GameOver,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReceiptSound {
    pub ambience: u8,
    pub song: u8,
}

#[derive(Clone, Copy, Debug)]
pub struct EmberColors {
    /// Lightning: five palettes of seven colors.
    pub flash: &'static [u16; 35],
    /// Four palettes of eight for the pulse, then the steady one.
    pub glow: &'static [u16; 40],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Embers {
    Steady,
    Pulsing,
    Out,
}
