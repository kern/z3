//! Location rules of the original adventure.
//!
//! Some original checks compare only the low byte of a room number. Those keep
//! doing so here, because the difference is observable for rooms past 255.

use crate::character_rules;
use crate::characters::{CharacterRules, HiddenFind, OverlordStart, PowderEffect};
use crate::fields as at;
use crate::game::Game;
use crate::game_state::GameState;
use crate::quest::{
    ApparitionPalette, ApproachSong, BossExit, BossExitSequence, Celebration, ChestGame,
    Destination, Drift, DungeonFacts, EmberColors, Embers, FloorChange, FollowerArtwork, Haze,
    HiddenPassage, ItemMessage, MapIcon, MirroredFollower, Moment, OutdoorArrival, Overlay,
    OverlayLook, OverworldSongs, PanelTile, Quest, QuestState, ReceiptSound, ScreenLook, Spell,
    SystemMessage, Veil, WorldLayout,
};
use crate::sprite_state::SpriteInitialProperties;
use crate::story_state::{StoryAccess, StoryState};
use crate::world_data::*;

const MASTER_SWORD: u8 = 0x01;
const POWDER_MUSHROOM: u8 = 0x0d;
const MOON_PEARL: u8 = 0x1f;
const CRYSTAL: u8 = 0x20;
const MUSHROOM: u8 = 0x29;
const PENDANT_OF_COURAGE: u8 = 0x37;
const PENDANT_OF_POWER: u8 = 0x38;
const PENDANT_OF_WISDOM: u8 = 0x39;

const ENDING_CHAMBER_ROOM: u16 = 0x00;
const SPECIAL_AREA_ROOM_ALIAS: u16 = 0x1010;

#[derive(Clone, Copy, Debug, Default)]
pub struct OriginalQuest;

const DW_PALETTE_ANIM: [u16; 35] = [
    0x884, 0xcc7, 0x150a, 0x154d, 0x7ff6, 0x5944, 0x7ad1, 0x884, 0xcc7, 0x150a, 0x154d, 0x5bff,
    0x7ad1, 0x21af, 0x1084, 0x48c0, 0x6186, 0x7e6d, 0x7fe0, 0x5944, 0x7e20, 0x1084, 0x000e, 0x1059,
    0x291f, 0x7fe0, 0x5944, 0x7e20, 0x1084, 0x1508, 0x196c, 0x21af, 0x7ff6, 0x1d4c, 0x7ad1,
];

const DW_PALETTE_ANIM2: [u16; 40] = [
    0x7fff, 0x884, 0x1cc8, 0x1dce, 0x3694, 0x4718, 0x1d4a, 0x18ac, 0x7fff, 0x1908, 0x2d2f, 0x3614,
    0x4eda, 0x471f, 0x1d4a, 0x390f, 0x7fff, 0x34cd, 0x5971, 0x5635, 0x7f1b, 0x7fff, 0x1d4a, 0x3d54,
    0x7fff, 0x1908, 0x2d2f, 0x3614, 0x4eda, 0x471f, 0x1d4a, 0x390f, 0x7fff, 0x884, 0x52a, 0x21ef,
    0x3ab5, 0x4b39, 0x1d4c, 0x18ac,
];

impl Quest for OriginalQuest {
    fn name(&self) -> &'static str {
        "original"
    }
    fn new_state(&self) -> Box<dyn QuestState> {
        Box::new(StoryState::default())
    }
    fn bombed_floor_flag(&self, room: u16) -> Option<u16> {
        (room == 0x65).then_some(0x1000)
    }
    fn rain_is_loud_on_entry(&self, room: u16) -> bool {
        matches!(room, 2 | 18)
    }
    fn rain_is_muffled_indoors(&self, room: u16) -> bool {
        room != 2
    }
    fn shutters_stay_open(&self, room: u16, room_state: u16) -> bool {
        room as u8 == 172 && room_state & 0x3000 == 0
    }
    fn follower_leaves_on_stairs(&self, follower: u8, room: u16) -> bool {
        follower == 6 && room as u8 == 100
    }
    fn north_exit_module(&self, room: u16) -> Option<u8> {
        (room == ENDING_CHAMBER_ROOM).then_some(25)
    }
    fn staircase_song(&self, room: u16) -> Option<u8> {
        match room {
            48 => Some(0x1c),
            64 => Some(0x10),
            _ => None,
        }
    }
    fn staircase_floor(&self, room: u16) -> Option<u8> {
        (room == 0x17).then_some(4)
    }
    fn apparition_palettes(&self, room: u16) -> &'static [ApparitionPalette] {
        const fn palette(source: usize, destination: usize) -> ApparitionPalette {
            ApparitionPalette {
                source,
                destination,
            }
        }
        const WIZARD: [ApparitionPalette; 4] = [
            palette(14, 0x162),
            palette(14, 0x182),
            palette(14, 0x1a2),
            palette(21, 0x1c2),
        ];
        if room as u8 == 13 { &WIZARD } else { &[] }
    }
    fn special_area_room(&self, room: u16) -> u16 {
        if room == SPECIAL_AREA_ROOM_ALIAS {
            0x182
        } else {
            room
        }
    }
    fn exits_without_walking(&self, room: u16) -> bool {
        room == 0x20
    }
    fn has_fixed_backdrop(&self, room: u16) -> bool {
        room == 0x181
    }
    fn has_waterfall_entrance(&self, screen: u8) -> bool {
        screen == 0x0f
    }
    fn has_buried_item(&self, screen: u16, position: u16) -> bool {
        screen == 0x2a && position == 0x492
    }
    fn has_static_overlay(&self, screen: u8) -> bool {
        screen == 0x47
    }
    fn has_distant_backdrop(&self, screen: u8) -> bool {
        matches!(screen, 0x1b | 0x5b)
    }
    fn warp_clears_backdrop(&self, screen: u16) -> bool {
        screen == 0x5b
    }
    fn white_fade_clears_backdrop(&self, screen: u16) -> bool {
        screen == 0x1b
    }
    fn is_raining(&self, memory: &GameState) -> bool {
        memory.story().progress < 2
    }
    fn hero_is_armed(&self, memory: &GameState) -> bool {
        memory.story().progress != 0
    }
    fn wakes_in_bed(&self, memory: &GameState) -> bool {
        memory.story().progress == 0 && memory.story().events & 0x10 == 0
    }
    fn has_begun(&self, memory: &GameState) -> bool {
        memory.story().progress != 0 || memory.story().events != 0
    }
    fn big_doors_are_sealed(&self, memory: &GameState) -> bool {
        memory.story().progress & 0x0f < 3
    }
    fn resets_world_on_death(&self, memory: &GameState) -> bool {
        memory.story().progress < 3
    }
    fn overworld_sprite_stage(&self, memory: &GameState) -> usize {
        match memory.story().progress {
            3 => 2,
            2 => 1,
            _ => 0,
        }
    }
    fn overworld_graphics_stage(&self, memory: &GameState) -> usize {
        match memory.story().progress {
            0 | 1 => 0,
            3 => 2,
            _ => 1,
        }
    }
    fn room_is_lit(&self, memory: &GameState, room: u16) -> bool {
        room == 0x104 && memory.story().events & 0x10 != 0
    }
    fn entrance_song(&self, memory: &GameState, song: u8) -> u8 {
        if song == 3 && memory.story().progress >= 2 {
            18
        } else {
            song
        }
    }
    fn resume_song(&self, memory: &GameState, starting_point: usize, song: u8) -> u8 {
        if starting_point == 0 && memory.story().progress == 0 {
            0xff
        } else {
            song
        }
    }
    fn falling_entrance_fades_song(&self, memory: &GameState, song: u8) -> bool {
        song != 3 || memory.story().progress >= 2
    }
    fn song_for(&self, moment: Moment) -> u8 {
        match moment {
            Moment::InFirstWorld => 2,
            Moment::InOtherWorld => 9,
            Moment::ChangingWorlds => 8,
            Moment::PrizeWon => 0x13,
            Moment::GameOver => 11,
        }
    }
    fn after_receipt(&self, item: u8) -> Option<ReceiptSound> {
        (item == MASTER_SWORD).then_some(ReceiptSound {
            ambience: 5,
            song: 2,
        })
    }
    fn ember_colors(&self) -> EmberColors {
        EmberColors {
            flash: &DW_PALETTE_ANIM,
            glow: &DW_PALETTE_ANIM2,
        }
    }
    fn overworld_songs(&self, memory: &GameState) -> OverworldSongs {
        let progress = memory.story().progress;
        let (special_area, set) = if progress >= 3 {
            (2, 3)
        } else if memory.get_u8(at::LINK_SWORD_TYPE) >= 2 {
            (2, 2)
        } else if progress >= 2 {
            (5, 1)
        } else {
            (5, 0)
        };
        OverworldSongs { set, special_area }
    }
    fn outdoor_arrival(&self, memory: &GameState, screen: u8, room: u8) -> OutdoorArrival {
        const KEEP_FADED_SONG: u8 = 0xf3;
        let progress = memory.story().progress;
        let faded = memory.get_u8(at::QUEUED_MUSIC_CONTROL) == 0xf2;
        let from_house = room != 0 && room != 0xe1;
        let (light_song, animated_tiles) = match screen {
            3 | 5 | 7 => (2, 0x58),
            0x43 | 0x45 | 0x47 => (9, 0x58),
            _ => {
                let song = if screen >= 0x40 {
                    if faded {
                        KEEP_FADED_SONG
                    } else if progress < 2 {
                        3
                    } else {
                        2
                    }
                } else if matches!(room, 0xe3 | 0x18 | 0x2f) || room == 0x1f && screen == 0x18 {
                    if progress < 3 { 7 } else { 2 }
                } else if from_house && faded {
                    KEEP_FADED_SONG
                } else if from_house && progress < 2 {
                    3
                } else if from_house
                    || memory.get_u8(at::SAVEGAME_HAS_MASTER_SWORD_FLAGS) & 0x40 != 0
                {
                    2
                } else {
                    5
                };
                (song, 0x5a)
            }
        };
        let song = if light_song == KEEP_FADED_SONG || memory.world_state().world == 0 {
            light_song
        } else if memory.get_u8(at::LINK_ITEM_MOON_PEARL) == 0 {
            4
        } else if matches!(screen, 0x40 | 0x43 | 0x45 | 0x47) {
            13
        } else {
            9
        };
        OutdoorArrival {
            song,
            animated_tiles,
        }
    }
    fn doorway_song_change(&self, memory: &GameState, entrance_song: u8) -> Option<u8> {
        // The original reuses the progress value as the song number here.
        let progress = memory.story().progress;
        if entrance_song == 3 {
            (progress >= 2).then_some(progress)
        } else {
            Some(entrance_song)
        }
    }
    fn song_after_death_of(&self, memory: &GameState, kind: u8, screen: u8) -> Option<u8> {
        (kind == 0x45 && memory.story().progress == 2 && screen == 0x18).then_some(7)
    }
    fn keeps_death_count_after(&self, dungeon: u8) -> bool {
        dungeon == 8
    }
    fn key_slot(&self, dungeon: u8) -> usize {
        // The first two dungeon numbers are one building with shared keys.
        if dungeon == 2 {
            0
        } else {
            usize::from(dungeon >> 1)
        }
    }
    fn keeps_layers_on_arrival(&self, room: u16) -> bool {
        matches!(room, 54 | 56)
    }
    fn floor_after_fall(&self, room: u8) -> FloorChange {
        match room {
            0x89 | 0x4f => FloorChange::Keep,
            0xa7 => FloorChange::Set(1),
            _ => FloorChange::Down,
        }
    }
    fn approach_song(&self, memory: &GameState, room: u16) -> Option<ApproachSong> {
        let cleared = Some(memory.get_u8(at::LINK_WHICH_PENDANTS) & 1 != 0);
        let (song, keep_if_playing, cleared) = match room {
            7 => (0x15, false, cleared),
            16 => (0x1c, false, None),
            23 => (0x11, true, cleared),
            _ => return None,
        };
        Some(ApproachSong {
            song,
            keep_if_playing,
            cleared,
        })
    }
    fn door_song(&self, room: u16) -> Option<u8> {
        match room {
            18 => Some(0x14),
            2 => Some(0x10),
            _ => None,
        }
    }
    fn follower_may_enter(&self, follower: u8, entrance: i32) -> bool {
        matches!(follower, 0 | 1 | 5 | 14) || matches!(follower, 7 | 8) && entrance >= 59
    }
    fn mosaic_exit_keeps_song(&self, screen: u8) -> bool {
        screen == 0x80
    }
    fn mosaic_arrival_keeps_song(&self, screen: u8) -> bool {
        matches!(screen, 0x80 | 0x2a)
    }
    fn leaving_silences_ambience(&self, screen: u8) -> bool {
        screen == 0x2a
    }
    fn remembers_its_entrance(&self, room: u16) -> bool {
        room != 0x104 && (0x100..0x180).contains(&room)
    }
    fn entrance_is_walked_down_into(&self, entrance: u16) -> bool {
        entrance == 0x43
    }
    fn map_patch(&self, screen: u16) -> Option<(usize, u16)> {
        match screen {
            0x33 => Some((340, 0x20f)),
            0x2f => Some((1497, 0x20f)),
            _ => None,
        }
    }
    fn bomb_follower(&self, follower: u8) -> bool {
        follower == 13
    }
    fn exploding_follower(&self) -> u8 {
        13
    }
    fn voice_after_sword(&self) -> Option<u8> {
        Some(14)
    }
    fn follower_artwork(&self, follower: u8) -> FollowerArtwork {
        FollowerArtwork {
            pack: match follower {
                1 => 0x64,
                12.. => 0x58,
                9.. => 0x59,
                _ => 0x66,
            },
            offset: FOLLOWER_ARTWORK[usize::from(follower)],
        }
    }
    fn light_falls_from_above(&self, memory: &GameState) -> bool {
        const ATTIC: usize = 101;
        memory.get_u8(at::SAVE_DUNG_INFO + ATTIC * 2 + 1) & 1 != 0
    }
    fn secret_needs_bomb_follower(&self, screen: usize) -> bool {
        screen == 0x5b
    }
    fn rain_falls_on(&self, memory: &GameState, screen: u8) -> bool {
        (screen == 0x70 || self.is_raining(memory))
            && memory.get_u8(at::SAVE_OW_EVENT_INFO + 0x70) & 0x20 == 0
    }
    fn overlay(&self, memory: &GameState, screen: u16, room: u16) -> Overlay {
        let area_events = memory.get_u8(at::SAVEGAME_HAS_MASTER_SWORD_FLAGS);
        let fog_lifted = area_events & 0x40 != 0;
        let shown = if screen >= 0x80 {
            match room {
                0x180 if !fog_lifted => 0x97,
                0x181 => 0x94,
                0x189 => 0x93,
                0x182 | 0x183 => return Overlay::Hidden { ambience: Some(1) },
                _ => return Overlay::Hidden { ambience: None },
            }
        } else if screen & 0x3f == 0 {
            if screen & 0x40 == 0 && fog_lifted {
                0x9e
            } else {
                0x9d
            }
        } else {
            match screen {
                3 | 5 | 7 => 0x95,
                0x43 | 0x45 | 0x47 => 0x9c,
                0x70 if memory.get_u8(at::SAVE_OW_EVENT_INFO + 0x70) & 0x20 == 0 => 0x9f,
                // The C assignment in the preceding test leaves 0x9c behind
                // even when none of its screen tests match.
                0x70 => 0x9c,
                _ if self.is_raining(memory) => 0x9f,
                _ => 0x96,
            }
        };
        Overlay::Shown(shown)
    }
    fn overlay_look(&self, overlay: u16) -> OverlayLook {
        let overlay = overlay as u8;
        let drift = |quarter| match overlay {
            0x97 | 0x9d => Drift::Own,
            _ if quarter => Drift::Quarter,
            _ => Drift::Half,
        };
        OverlayLook {
            veil: match overlay {
                0x93 | 0x94 | 0x97 | 0x9d | 0x9e | 0x9f => Veil::Translucent,
                0x95 | 0x9c => Veil::Behind,
                _ => Veil::Unseen,
            },
            drift_x: drift(matches!(overlay, 0x95 | 0x9e)),
            drift_y: drift(matches!(overlay, 0xb5 | 0xbe)),
            starts_lower: overlay == 0x94,
        }
    }
    fn shows_every_overlay(&self, screen: u8, by_mirror: bool) -> bool {
        screen == 0x5b || screen == 0x1b && by_mirror
    }
    fn bed(&self) -> (u16, u16) {
        (0x940, 0x215a)
    }
    fn boss_exit(&self, room: u8) -> Option<BossExit> {
        use BossExitSequence::{ChangeWorlds, FinalBattle, GrandPrize, Prize};
        let (destination, sequence) = match room {
            200 => (201, Prize),
            51 => (99, Prize),
            7 => (119, Prize),
            32 => (32, ChangeWorlds),
            6 => (40, GrandPrize),
            90 => (74, GrandPrize),
            41 => (89, GrandPrize),
            144 => (152, GrandPrize),
            222 => (14, GrandPrize),
            164 => (214, GrandPrize),
            172 => (219, GrandPrize),
            13 => (13, FinalBattle),
            _ => return None,
        };
        Some(BossExit {
            destination,
            sequence,
        })
    }
    fn on_boss_changed_worlds(&self, memory: &mut GameState) {
        memory.story_mut().progress = 3;
        memory.set_u8(
            at::SAVE_OW_EVENT_INFO + 0x2,
            memory.get_u8(at::SAVE_OW_EVENT_INFO + 0x2) | 0x20,
        );
    }
    fn follower_resumes_at_starting_point(&self, follower: u8) -> bool {
        follower == 4
    }
    fn follower_leaves_outdoors(&self, follower: u8) -> bool {
        follower == 6
    }
    fn follower_leaves_on_death(&self, follower: u8) -> bool {
        matches!(follower, 6 | 9 | 10 | 13)
    }
    fn follower_restarts_outside(&self, follower: u8) -> bool {
        follower == 1
    }
    fn follower_waits_when_dropped(&self, follower: u8) -> bool {
        matches!(follower, 12 | 13)
    }
    fn follower_leaves_in_flight(&self, follower: u8) -> bool {
        follower == 9
    }
    fn is_credits(&self, module: u8) -> bool {
        module == 26
    }
    fn is_prologue(&self, module: u8) -> bool {
        module == 20
    }
    fn follower_shaken_off_by_dash(&self, follower: u8) -> Option<u8> {
        (follower == 2).then_some(3)
    }
    fn follower_is_waiting(&self, follower: u8) -> bool {
        follower == 3
    }
    fn mirror_refusal(&self, follower: u8) -> Option<u16> {
        (follower == 10).then_some(289)
    }
    fn follower_after_mirror(&self, follower: u8) -> MirroredFollower {
        match follower {
            7 => MirroredFollower::Becomes(8),
            8 => MirroredFollower::Becomes(7),
            9 | 10 => MirroredFollower::Leaves,
            12 | 13 => MirroredFollower::LeavesIfSetDown,
            _ => MirroredFollower::Same,
        }
    }
    fn flute_opens_landmark(&self, screen: u16, x: u16, y: u16) -> bool {
        screen == 0x18 && (0x760..0x7e0).contains(&y) && (0x1cf..0x230).contains(&x)
    }
    fn is_swamp(&self, screen: u8) -> bool {
        screen == 0x70
    }
    fn pits_only_hurt(&self, screen: u8) -> bool {
        screen == 5
    }
    fn animated_tiles(&self, screen: u8) -> u8 {
        if matches!(screen & 0xbf, 3 | 5 | 7) {
            0x58
        } else {
            0x5a
        }
    }
    fn screen_look(&self, screen: u16, room: u16) -> ScreenLook {
        let backdrop = match screen {
            0x80 if room == 0x181 => 0x2669,
            0x80 | 0x81 => 0x19c6,
            0x5b => 0,
            _ if matches!(screen & 0xbf, 3 | 5 | 7) => 0,
            _ if screen & 0x40 != 0 => 0x2a32,
            _ => 0x2669,
        };
        let haze = match screen {
            0 | 0x40 | 0x5b => Haze::Layer,
            0x70 => Haze::Rain,
            3 | 5 | 7 => Haze::Color([0x26, 0x4c, 0x8c]),
            0x43 | 0x45 => Haze::Color([0x26, 0x4a, 0x87]),
            _ => Haze::None,
        };
        ScreenLook {
            backdrop,
            backdrop_on_sub_screen: screen == 0x80 && room == 0x181,
            haze,
        }
    }
    fn embers(&self, memory: &GameState, screen: u8) -> Option<Embers> {
        match screen {
            0x43 | 0x45 if memory.get_u8(at::SAVE_OW_EVENT_INFO + 0x43) & 0x20 != 0 => {
                Some(Embers::Out)
            }
            0x43 | 0x45 => Some(Embers::Pulsing),
            0x47 => Some(Embers::Steady),
            _ => None,
        }
    }
    fn second_world_room(&self) -> u16 {
        32
    }
    fn start_choice_message(&self, memory: &GameState) -> Option<u16> {
        const RESCUING: u8 = 5;
        if self.is_raining(memory) || memory.world_state().starting_point == RESCUING {
            None
        } else if memory.get_u8(at::LINK_ITEM_MIRROR) == 2 {
            Some(0x185)
        } else {
            Some(0x184)
        }
    }
    fn start_points(&self) -> &'static [u8] {
        &[0, 1, 6]
    }
    fn celebration(&self, item: u8) -> Celebration {
        match item {
            PENDANT_OF_COURAGE | PENDANT_OF_POWER | PENDANT_OF_WISDOM => Celebration::Prize,
            CRYSTAL => Celebration::GrandPrize,
            _ => Celebration::Ordinary,
        }
    }
    fn on_story_item(&self, memory: &mut GameState, item: u8) -> bool {
        let pendant = match item {
            POWDER_MUSHROOM => {
                memory.set_u8(at::LINK_ITEM_MUSHROOM, 2);
                return false;
            }
            MUSHROOM => {
                let is_new = memory.get_u8(at::LINK_ITEM_MUSHROOM) != 2;
                if is_new {
                    memory.set_u8(at::LINK_ITEM_MUSHROOM, 1);
                }
                return is_new;
            }
            MOON_PEARL => {
                memory.set_u8(at::LINK_ITEM_MOON_PEARL, 1);
                memory.set_u8(at::LINK_IS_BUNNY, 0);
                return false;
            }
            PENDANT_OF_COURAGE => 4,
            PENDANT_OF_POWER => 1,
            PENDANT_OF_WISDOM => 2,
            _ => return false,
        };
        let owned = memory.get_u8(at::LINK_WHICH_PENDANTS) | pendant;
        memory.set_u8(at::LINK_WHICH_PENDANTS, owned);
        if owned & 7 == 7 {
            memory.story_mut().map_marker = 4;
        }
        false
    }
    fn has_story_item(&self, memory: &GameState, item: u8) -> bool {
        let place = match item {
            POWDER_MUSHROOM | MUSHROOM => at::LINK_ITEM_MUSHROOM,
            MOON_PEARL => at::LINK_ITEM_MOON_PEARL,
            CRYSTAL => at::LINK_HAS_CRYSTALS,
            _ => at::LINK_WHICH_PENDANTS,
        };
        memory.get_u8(place) != 0
    }
    fn receipt_is_scene(&self, item: u8) -> bool {
        item == MASTER_SWORD
    }
    fn falling_item(&self, prize: u8) -> u8 {
        [
            0x10,
            PENDANT_OF_COURAGE,
            PENDANT_OF_WISDOM,
            PENDANT_OF_POWER,
            0x26,
            0x0f,
            CRYSTAL,
        ][usize::from(prize)]
    }
    fn prize_picture(&self, item: u8) -> u8 {
        if item == CRYSTAL { 0x28 } else { 0x23 }
    }
    fn hero_keeps_shape(&self, memory: &GameState) -> bool {
        memory.get_u8(at::LINK_ITEM_MOON_PEARL) != 0
    }
    fn world_layout(&self) -> &'static WorldLayout {
        &WORLD_LAYOUT
    }
    fn draw_lasting_change(&self, memory: &mut GameState, screen: u16) {
        draw_lasting_change(&mut Game::new(memory), screen);
    }
    fn hidden_passage(&self, screen: u16, tile: u16) -> Option<HiddenPassage> {
        let index = (0..4).rposition(|i| PASSAGE_MAP8[i] == tile && PASSAGE_SCREEN[i] == screen)?;
        Some(HiddenPassage {
            direction: PASSAGE_DIRECTION[index],
            area: PASSAGE_EXIT[index],
        })
    }
    fn hidden_area_exit(&self, screen: u16, tile: u16) -> Option<u8> {
        (0..3)
            .rposition(|i| AREA_EXIT_MAP8[i] == tile && AREA_EXIT_SCREEN[i] == screen)
            .map(|index| AREA_EXIT_DIRECTION[index])
    }
    fn on_screen_change(&self, memory: &mut GameState) {
        // The dam and the drained pool behind it fill up again.
        memory.set_u8(
            at::SAVE_OW_EVENT_INFO + 0x3b,
            memory.get_u8(at::SAVE_OW_EVENT_INFO + 0x3b) & !0x20,
        );
        memory.set_u8(
            at::SAVE_OW_EVENT_INFO + 0x7b,
            memory.get_u8(at::SAVE_OW_EVENT_INFO + 0x7b) & !0x20,
        );
        memory.set_u8(
            at::SAVE_DUNG_INFO + 267 * 2,
            memory.get_u8(at::SAVE_DUNG_INFO + 267 * 2) & !0x80,
        );
        memory.set_u8(
            at::SAVE_DUNG_INFO + 40 * 2 + 1,
            memory.get_u8(at::SAVE_DUNG_INFO + 40 * 2 + 1) & !1,
        );
    }
    fn on_dam_opened(&self, memory: &mut GameState) {
        memory.set_u8(
            at::SAVE_OW_EVENT_INFO + 0x3b,
            memory.get_u8(at::SAVE_OW_EVENT_INFO + 0x3b) | 0x20,
        );
        memory.set_u8(
            at::SAVE_OW_EVENT_INFO + 0x7b,
            memory.get_u8(at::SAVE_OW_EVENT_INFO + 0x7b) | 0x20,
        );
        memory.set_u8(
            at::SAVE_DUNG_INFO + 40 * 2 + 1,
            memory.get_u8(at::SAVE_DUNG_INFO + 40 * 2 + 1) | 1,
        );
    }
    fn song_when_mist_clears(&self, screen: u8) -> Option<u8> {
        (screen < 0x80).then_some(if screen & 0x3f != 0 { 2 } else { 5 })
    }
    fn song_on_landing(&self, memory: &GameState, screen: u8) -> Option<u8> {
        (screen >= 0x40 && memory.get_u8(at::LINK_ITEM_MOON_PEARL) == 0).then_some(4)
    }
    fn screen_picture(&self, screen: u8) -> Option<u8> {
        (screen & 0x3f == 0).then_some(0x1e)
    }
    fn entrance_below_unlisted_holes(&self) -> u8 {
        130
    }
    fn is_final_arena(&self, room: u16) -> bool {
        room == 0
    }
    fn exit_is_above_doorstep(&self, room: u16) -> bool {
        room < 0x124
    }
    fn is_highland(&self, screen: u8) -> bool {
        matches!(screen & 0x3f, 3 | 5 | 7)
    }
    fn backdrop_color(&self, screen: u16, area: u16) -> u16 {
        match (screen, area) {
            (0..0x80, _) if screen & 0x40 != 0 => 0x2a32,
            (0..0x80, _) => 0x2669,
            (_, 0x180 | 0x182 | 0x183) => 0x19c6,
            _ => 0x2669,
        }
    }
    fn arrival_tint(&self, screen: u8) -> Option<[u8; 3]> {
        match screen {
            3 | 5 | 7 => Some([0x26, 0x4c, 0x8c]),
            0x43 | 0x45 | 0x47 => Some([0x26, 0x4a, 0x87]),
            _ => None,
        }
    }
    fn resting_tint(&self, screen: u8) -> [u8; 3] {
        match screen {
            0x5b => [0x33, 0x4f, 0x89],
            _ => self.arrival_tint(screen).unwrap_or([0x20, 0x40, 0x80]),
        }
    }
    fn ordinary_secrets(&self, screen: u8) -> u8 {
        ORDINARY_SECRETS[usize::from(screen)]
    }
    fn travel_destinations(&self) -> &'static [Destination; 8] {
        static BIRD_STOPS: [Destination; 8] = {
            let mut stops = [Destination { x: 0, y: 0 }; 8];
            let mut i = 0;
            while i < 8 {
                stops[i] = Destination {
                    x: u16::from_le_bytes([BIRD_X_LO[i], BIRD_X_HI[i]]),
                    y: u16::from_le_bytes([BIRD_Y_LO[i], BIRD_Y_HI[i]]),
                };
                i += 1;
            }
            stops
        };
        &BIRD_STOPS
    }
    fn map_icon(&self, memory: &GameState, icon: usize, second_world: bool) -> Option<MapIcon> {
        let marker = usize::from(memory.story().map_marker);
        let hole_is_open = memory.get_u8(at::SAVE_OW_EVENT_INFO + 0x5b) & 0x20 != 0;
        if hole_is_open || (marker >= 6) != second_world || marker >= 9 {
            return None;
        }
        let owned = match marker {
            3 => icon < 3 && memory.get_u8(at::LINK_WHICH_PENDANTS) & PENDANT_MASK[icon] != 0,
            7 => memory.get_u8(at::LINK_HAS_CRYSTALS) & CRYSTAL_MASK[icon] != 0,
            _ => false,
        };
        let x = OW_MAP_X[icon][marker];
        (!owned && x & 0x8000 == 0).then(|| MapIcon {
            x,
            y: OW_MAP_Y[icon][marker],
            look: OW_MAP_INFO[icon][marker],
        })
    }
    fn dungeon_facts(&self, dungeon: usize) -> DungeonFacts {
        DungeonFacts {
            floors: DUNGEON_FLOORS[dungeon],
            name_icon: DUNGEON_NAME_ICONS[dungeon] >> 1,
            boss_room: MAP_BOSS_ROOMS[dungeon],
            boss_floor: BOSS_FLOORS[dungeon],
            boss_offset: BOSS_OFFSETS[dungeon],
        }
    }
    fn room_on_map(&self, room: u16) -> u16 {
        SPLIT_ROOMS
            .iter()
            .position(|&split| split == room)
            .map_or(room, |index| SPLIT_ROOMS_ON_MAP[index])
    }
    fn is_boss_room(&self, room: u16) -> bool {
        BOSS_ROOMS.contains(&room)
    }
    fn has_dungeon_prize(&self, memory: &GameState, dungeon: usize) -> bool {
        let prizes = if memory.world_state().world != 0 {
            at::LINK_HAS_CRYSTALS
        } else {
            at::LINK_WHICH_PENDANTS
        };
        // No dungeon, no prize.
        PRIZE_BITS
            .get(dungeon)
            .is_some_and(|prize| memory.get_u8(prizes) & prize != 0)
    }
    fn dungeon_prize(&self, dungeon: usize) -> u8 {
        PRIZE_ITEMS[dungeon]
    }
    fn has_dungeon_treasure(&self, memory: &GameState, dungeon: usize) -> bool {
        match dungeon {
            2 => memory.get_u8(at::LINK_ITEM_BOW) != 0,
            3 => memory.get_u8(at::LINK_ITEM_GLOVES) != 0,
            5 => memory.get_u8(at::LINK_ITEM_HOOKSHOT) != 0,
            6 => memory.get_u8(at::LINK_ITEM_HAMMER) != 0,
            7 => memory.get_u8(at::LINK_ITEM_CANE_SOMARIA) != 0,
            8 => memory.get_u8(at::LINK_ITEM_FIRE_ROD) != 0,
            9 => memory.get_u8(at::LINK_ARMOR) != 0,
            10 => memory.get_u8(at::LINK_ITEM_MOON_PEARL) != 0,
            11 => memory.get_u8(at::LINK_ITEM_GLOVES) != 1,
            12 => memory.get_u8(at::LINK_SHIELD_TYPE) == 3,
            13 => memory.get_u8(at::LINK_ARMOR) == 2,
            _ => false,
        }
    }
    fn prize_lands_mid_quadrant(&self, dungeon: u8) -> bool {
        dungeon == 20
    }
    fn prize_floats(&self, room: u16) -> bool {
        room == 6
    }
    fn prize_ends_dungeon(&self, item: u8) -> bool {
        !matches!(item, 0x10 | 0x26 | 0x0f | 0x20)
    }
    fn chest_game(&self, room: u8) -> ChestGame {
        let first = match room {
            0 => 0,
            0x18 => 0x10,
            _ => {
                return ChestGame::OneGrandPrize {
                    prizes: &GRAND_PRIZE_CHESTS,
                };
            }
        };
        ChestGame::Drawn {
            first,
            prizes: &DRAWN_CHESTS,
        }
    }
    fn spell_opens_entrance(&self, memory: &GameState, spell: Spell) -> Option<u8> {
        let (screen, x, y, reach, scene) = match spell {
            Spell::Ether => (0x70, 0x130, 0xcfc, 16, 3),
            Spell::Quake => (0x47, 0xf10, 0x100, 12, 4),
        };
        let word = |address: at::Field| memory.get_u16(address);
        let distance = |from: u16, to: u16| from.wrapping_sub(to).cast_signed().unsigned_abs();
        (memory.get_u8(at::OVERWORLD_SCREEN_INDEX) == screen
            && memory.get_u8(at::SAVE_OW_EVENT_INFO + usize::from(screen)) & 0x20 == 0
            && distance(word(at::LINK_Y_COORD).wrapping_add(12), y) < reach
            && distance(word(at::LINK_X_COORD).wrapping_add(8), x) < 16)
            .then_some(scene)
    }
    fn fire_can_open_entrance(&self, screen: u8) -> bool {
        screen == 0x40
    }
    fn sprite_stats(&self, kind: u8) -> SpriteInitialProperties {
        let kind = usize::from(kind);
        SpriteInitialProperties {
            flags2: SPRITE_INIT_FLAGS2[kind],
            health: SPRITE_INIT_HEALTH[kind],
            flags4: SPRITE_INIT_FLAGS4[kind],
            flags5: SPRITE_INIT_FLAGS5[kind],
            deflection_bits: SPRITE_INIT_DEFL_BITS[kind],
            bump_damage: SPRITE_INIT_BUMP_DAMAGE[kind],
            flags: SPRITE_INIT_FLAGS[kind],
            flags3: SPRITE_INIT_FLAGS3[kind],
            cel_flags: SPRITE_INIT_FLAGS3[kind] & 15,
        }
    }
    fn character_rules(&self, kind: u8) -> CharacterRules {
        character_rules::rules(kind)
    }
    fn last_words(&self, memory: &GameState, kind: u8) -> Option<u16> {
        character_rules::last_words(memory, kind)
    }
    fn harmless_form(&self) -> u8 {
        character_rules::HARMLESS_FORM
    }
    fn powder_effect(&self, memory: &GameState, kind: u8) -> PowderEffect {
        character_rules::powder_effect(memory, kind)
    }
    fn hidden_find(&self, secret: u8) -> HiddenFind {
        character_rules::hidden_find(secret)
    }
    fn overlord_start(&self, kind: u8) -> OverlordStart {
        character_rules::overlord_start(kind)
    }
    fn lightning_tiles_are_low(&self, room: u8) -> bool {
        room == 0x20
    }
    fn system_message(&self, message: SystemMessage) -> u16 {
        match message {
            SystemMessage::ChestGameUnpaid => 0x163,
            SystemMessage::ChestGameFinished => 0x162,
            SystemMessage::BigKeyNeeded => 0x7a,
            SystemMessage::NoMagic => 123,
            SystemMessage::WetSign => 0x3a,
            SystemMessage::PauseMenu => 0x186,
            SystemMessage::AfterDeathMenu => 3,
            SystemMessage::FollowerCannotEnter => 5,
        }
    }
    fn receipt_message(&self, memory: &GameState, item: u8, source: u8) -> Option<ItemMessage> {
        const LETTER_SOUND: u8 = 9;
        let room = memory.get_u16(at::DUNGEON_ROOM_INDEX);
        let in_shop = matches!(room, 0xff | 0x10f | 0x110 | 0x112 | 0x11f);
        if memory.get_u8(at::PLAYER_IS_INDOORS) != 0 && in_shop {
            return None;
        }
        let text = match item {
            0x38 | 0x39 if memory.get_u8(at::LINK_WHICH_PENDANTS) & 7 == 7 => {
                [0x5b, 0x83][usize::from(item - 0x38)]
            }
            0x38 | 0x39 => RECEIPT_MESSAGES[usize::from(item)],
            _ if source == 2 => return None,
            0x17 => [-1, 0x155, 0x156, 0x157][usize::from(memory.get_u8(at::LINK_HEART_PIECES))],
            _ => RECEIPT_MESSAGES[usize::from(item)],
        };
        (text >= 0).then_some(ItemMessage {
            text: text as u16,
            sound: (text == 0x70).then_some(LETTER_SOUND),
        })
    }
    fn item_name(&self, item: u8, level: u8) -> &'static [u16] {
        let row = |names: &'static [u16], index: u8| &names[usize::from(index) * 16..][..16];
        match (item, level) {
            (16, 1..) => row(&BOTTLE_TEXT, (level - 1).min(7)),
            (5, 0 | 2..) => &MUSHROOM_TEXT,
            (20, 0 | 2..) => &MIRROR_TEXT,
            (13, 0 | 2..) => row(&FLUTE_TEXT, level.saturating_sub(2).min(1)),
            (1, 0 | 2..) => row(&BOW_TEXT, level.saturating_sub(2).min(2)),
            (0, _) => row(&ITEM_TEXT, 19),
            _ => row(&ITEM_TEXT, (item - 1).min(19)),
        }
    }
    fn unassigned_button_name(&self) -> &'static [u16] {
        &NOT_ASSIGNED
    }
    fn charm_icon(&self, memory: &GameState) -> Option<[u16; 4]> {
        self.hero_keeps_shape(memory)
            .then_some([0x2433, 0x2434, 0x2435, 0x2436])
    }
    fn progress_panel(&self, memory: &GameState) -> Vec<PanelTile> {
        let crystals = memory.story().progress >= 3;
        let background = if crystals {
            &CRYSTAL_PANEL
        } else {
            &PENDANT_PANEL
        };
        let mut tiles: Vec<_> = (0..90)
            .map(|i| PanelTile {
                x: i % 10,
                y: i / 10,
                tile: background[i],
            })
            .collect();
        let mut put = |x, y, tile| tiles.push(PanelTile { x, y, tile });
        if crystals {
            let places = [(3, 3), (5, 3), (2, 5), (4, 5), (6, 5), (3, 7), (5, 7)];
            for (i, (x, y)) in places.into_iter().enumerate() {
                if memory.get_u8(at::LINK_HAS_CRYSTALS) >> i & 1 != 0 {
                    put(x, y, 0x2d44);
                    put(x + 1, y, 0x2d45);
                }
            }
        } else {
            let places = [(4, 3, 0x252b), (2, 6, 0x2d2b), (6, 6, 0x3d2b)];
            for (i, (x, y, owned)) in places.into_iter().enumerate() {
                let tile = if memory.get_u8(at::LINK_WHICH_PENDANTS) >> i & 1 != 0 {
                    owned
                } else {
                    0x313b
                };
                put(x, y, tile);
                put(x + 1, y, tile + 1);
                put(x, y + 1, tile + 2);
                put(x + 1, y + 1, tile + 3);
            }
        }
        tiles
    }
    fn chapter_save(&self, chapter: usize) -> Option<&'static str> {
        REFERENCE_SAVES.get(chapter).copied()
    }
    fn peg_hammered(&self, memory: &mut GameState, position: u16) -> bool {
        handle_peg_puzzles(&mut Game::new(memory), position)
    }
}

/// Advances either overworld peg puzzle. The return value represents the C
/// call to `Overworld_DoMapUpdate32x32_B`, allowing the caller to perform that
/// translated map update without hiding an external gameplay dependency.
#[must_use]
pub fn handle_peg_puzzles(game: &mut Game<'_>, position: u16) -> bool {
    match game.get_u16(at::OVERWORLD_SCREEN_INDEX) {
        7 => {
            if game.get_u8(at::SAVE_OW_EVENT_INFO + 7) & 0x20 != 0 {
                return false;
            }
            let progress = game.get_u16(at::AREA_PUZZLE_PROGRESS);
            let expected = if progress == 0xffff {
                None
            } else {
                LW_TURTLE_ROCK_PEG_POSITIONS.get(usize::from(progress >> 1))
            };
            if expected.copied() == Some(position) {
                game.set_u16(at::SOUND_EFFECT_1, 0x2d00);
                let progress = progress.wrapping_add(2);
                game.set_u16(at::AREA_PUZZLE_PROGRESS, progress);
                if progress == 6 {
                    game.set_u16(at::SOUND_EFFECT_1, 0x1b00);
                    let event = game.get_u8(at::SAVE_OW_EVENT_INFO + 7) | 0x20;
                    game.set_u8(at::SAVE_OW_EVENT_INFO + 7, event);
                    game.set_u8(at::SUBMODULE_INDEX, 47);
                }
            } else {
                game.set_u16(at::SOUND_EFFECT_1, 0x003c);
                game.set_u16(at::AREA_PUZZLE_PROGRESS, 0xffff);
            }
        }
        98 => {
            let progress = game.get_u16(at::AREA_PUZZLE_PROGRESS).wrapping_add(1);
            game.set_u16(at::AREA_PUZZLE_PROGRESS, progress);
            if progress == 22 {
                let event = game.get_u8(at::SAVE_OW_EVENT_INFO + 0x62) | 0x20;
                game.set_u8(at::SAVE_OW_EVENT_INFO + 0x62, event);
                game.set_u8(at::SOUND_EFFECT_2, 27);
                game.set_u16(at::DOOR_OPEN_CLOSED_COUNTER, 0x50);
                game.set_u16(at::BIG_ROCK_STARTING_ADDRESS, 0xd20);
                return true;
            }
        }
        _ => {}
    }
    false
}

const LW_TURTLE_ROCK_PEG_POSITIONS: [u16; 3] = [0x826, 0x5a0, 0x81a];
