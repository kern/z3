# Where the engine, the quests and the original console meet

This is the index of every place where the original quest, or the original
console, had leaked into the engine, and what stands there now.
`scripts/audit-quest-boundary.rb` fails when one of them comes back.

## The crates

| Crate | Knows | Must not know |
| --- | --- | --- |
| `z3-engine` | Movement, combat, tools, rooms, screens, menus, text | Any one adventure; addresses; the console |
| `z3-player` | A player for any quest: a painter for pictures of any size, a mixer for recordings and for a synthesizer | Any one adventure; addresses; the console |
| `z3-game` | The original adventure, on `z3-kit` | Addresses; the console |
| `z3-kit` | Parts that adventures are put together from: pictures, tiles that join, isles, dungeons, foes, the original's creatures, bosses up to the very last, guards, room traps, companions, traders, gifts, minigames and ponds (`natives`), weapons, a shop, a panel, a choice of three games, credits, an autopilot | Any one adventure; addresses; the console |
| `z3-quests` | Five more adventures | `z3-game`; addresses; the console |
| `z3-play` | The program: a window for every quest, the original adventure too | Addresses; the console |
| `z3-synth` | How to play songs and effects from notes and instruments, as `z3-player` and the console both do | Any one adventure; the engine. Its snapshots keep the order of C's, and a little more |
| `z3-verify` | The console (`console/`): picture and sound chips, transfers, the per-frame update, memory images, recordings, C's save states. Where the original keeps each of the engine's fields, and how a state becomes its memory image and back (`mapping/`). And how to compare all of this, `z3-play` too, with the C version | |

Dependencies point one way: quest → kit → player → engine. A quest is a
small composition of those: what a second quest could use belongs in the engine,
as a rule with a neutral default, or in `z3-kit`. `z3-verify` stands
beside all of that, with `z3-snes`, and nothing that is played uses them.
`cargo tree -p z3-quests` shows neither. The tests that compare the engine with
the original by address are in `z3-verify` too (`engine_tests/`).

## What the engine says instead of hardware

| The engine asks for | The console's version, in `z3-verify` | Without a console, in `z3-player` |
| --- | --- | --- |
| `Screen` (`drawing/screen.rs`): a picture store, where each layer's map is, and one of nine named `LineEffect`s | `console_screen.rs`: VRAM, PPU registers, HDMA channels and their tables | `picture.rs`, `lines.rs` |
| `SoundOutput` (`sound.rs`): load a song bank, which soundtrack is audible | `audio.rs`: the sound chip in `z3-synth`, MSU and Opus playback | `sound.rs`, `sound_files.rs` |
| `Turn` (`turn/mod.rs`, `drawing/publish.rs`): run one turn and show it | `driver.rs`: also counts frames and keeps recordings | `hero/player.rs` |
| `Field` names such as `BACK_SCROLL_X`, in a layout of its own (`fields/layout.rs`) | `mapping/places.rs`: address, length and C name of each | Nothing more is needed |

- The engine does not know a single address. It lays its fields out in areas,
  and `z3-verify`, which depends on the engine, pairs each field with its
  address. The 16 KB that C has and nothing uses do not exist in the engine.
  The order within an area, and the few spare bytes at the end of some, are part
  of the rules: the original reads some lists past their end.
- A `Field` cannot be turned into a number, or back, by the engine or a quest.
  The functions that can are compiled only with the engine's `layout` feature,
  which `z3-verify` turns on. `cargo check -p z3-engine` and `-p z3-game`, each
  on its own, build without it. In a build of the whole workspace Cargo turns the
  feature on for everyone, which is why the audit runs those two builds.
- A few stored numbers are positions in a list, and C compares them with its
  own. Each such list says which number its first entry has.
- Names that came from the hardware were replaced. Hand-picked field names are
  listed with their C name in `places.rs`. For the rest each word has one fixed
  replacement: OAM is `cel`, VRAM `canvas`, HDMA `raster`, DMA `transfer`,
  NMI `refresh`, PPU `display`, SRAM `save_file`.

## Questions the engine asks a quest (155)

Each was a room, screen, item, character or chapter number, or a table, inside
the engine. They are methods of `Quest` in `z3-engine/src/quest.rs`, return
plain data, and default to something neutral. A few are not former leaks but new
abilities: `limits`, `character_health`, `hit_strength`, `in_world`, `name`, `new_state`, `new_item`, `on_new_item`, `item_name`,
`menu_pages`, `menu_tool`, `character_groups`, `land`, `land_outside`, `on_tile_worked`, `pit_damage`,
`is_solid` and `gait`.

| Question | What the quest decides | Asked in |
| --- | --- | --- |
| `name` | Name of the adventure, shown when debugging. | `fields/store.rs`, `overworld/land.rs`, `quest.rs`, `saves/mod.rs`, `state/whole_state.rs` |
| `new_state` | Fresh persistent state, saved and compared with everything else. | `game_state.rs` |
| `limits` | How much of everything there can be. `None` keeps the original's one or two bytes; otherwise amounts have 64 bits. | `characters/sprite/spawning.rs`, `hero/player/states.rs`, `hero/player/tools.rs`, `menus/hud/counters.rs`, `menus/messaging.rs`, `saves/mod.rs`, `state/numbers.rs`, `turn/misc.rs` |
| `character_health` | Health of a kind of character, if more than a byte holds. | `characters/sprite/spawning.rs` |
| `hit_strength` | Health a hit takes, given what the engine's table says. | `characters/sprite/damage.rs`, `characters/sprite/running.rs` |
| `land` | One of the quest's lands: outdoors of any size. | `overworld/land.rs`, `saves/mod.rs` |
| `land_outside` | Where on a land the hero comes out when they leave a room. | `overworld/land.rs` |
| `on_tile_worked` | A tool or a blow changed a tile of a land. | `overworld/land.rs` |
| `pit_damage` | The health that a fall into a pit takes on a land. The hero climbs out where they last stood firmly. | `overworld/tiles.rs` |
| `is_solid` | Characters that the hero cannot walk through on a land. | `overworld/land.rs` |
| `gait` | The pictures of a kind for each way it can walk. | `characters/bodies.rs` |
| `in_world` | The rules of one of the quest's worlds, if they differ. | `game_state.rs` |
| `bombed_floor_flag` | Room-state bit recording that this room's cracked floor was bombed open. | `rooms/dungeon/doors.rs`, `rooms/dungeon/objects.rs` |
| `rain_is_loud_on_entry` | Whether rain is heard at full volume when entering through a door. | `rooms/dungeon/steps.rs` |
| `rain_is_muffled_indoors` | Whether the floor indicator switches rain to its indoor sound. | `menus/hud/counters.rs` |
| `shutters_stay_open` | Whether shutters stay open on arrival, given the live room state bits. | `rooms/dungeon/transitions.rs` |
| `follower_leaves_on_stairs` | Whether the follower leaves the party on this room's spiral stairs. | `rooms/dungeon/stairs.rs` |
| `north_exit_module` | Main module started by walking north out of the room, if not a room. | `rooms/dungeon/transitions.rs` |
| `staircase_song` | Song started by arriving here on a staircase. The old one fades first. | `rooms/dungeon/stairs.rs` |
| `staircase_floor` | Floor number forced when arriving here on a staircase. | `rooms/dungeon/steps.rs` |
| `apparition_palettes` | Palettes to load for a see-through character that appears in this room. | `drawing/load_gfx/cpu/filters.rs` |
| `special_area_room` | Replaces the room number used to look up a special outdoor area. | `overworld/entering.rs` |
| `exits_without_walking` | Whether leaving this room skips the walk out of the doorway. | `overworld/spotlight.rs` |
| `has_fixed_backdrop` | Whether the special area reached from this room shows a fixed backdrop. | `overworld/camera.rs` |
| `has_waterfall_entrance` | Whether entrances on this screen are behind a waterfall. | `overworld/spotlight.rs`, `overworld/tiles.rs` |
| `has_buried_item` | Whether digging at this map position uncovers a buried item. | `overworld/tiles.rs` |
| `has_static_overlay` | Whether the screen's overlay stays still while the camera scrolls. | `overworld/camera.rs` |
| `has_distant_backdrop` | Whether a distant view, not a weather layer, fills this screen's backdrop. | `drawing/load_gfx/cpu/pictures.rs`, `overworld/camera.rs`, `overworld/mirror.rs`, `overworld/palettes.rs`, `overworld/screens.rs` |
| `warp_clears_backdrop` | Whether a warp to this screen clears the backdrop color to black. | `overworld/mirror.rs` |
| `white_fade_clears_backdrop` | Whether the white fade on this screen starts from a black backdrop. | `drawing/load_gfx/cpu/filters.rs` |
| `is_raining` | Whether the opening storm is still going on. | `characters/sprite/loading.rs`, `hero/player/hands.rs`, `menus/hud/counters.rs`, `menus/messaging/world_map.rs`, `overworld/entering.rs`, `overworld/screens.rs`, `rooms/dungeon/steps.rs` |
| `hero_is_armed` | Whether the hero can fight, save and use the select menu yet. | `hero/player/walking.rs`, `hero/player_cel.rs`, `menus/hud/menu.rs`, `rooms/dungeon/steps.rs`, `turn/native_services.rs` |
| `wakes_in_bed` | Whether entering the starting room begins with the hero asleep. | `rooms/dungeon/steps.rs` |
| `has_begun` | Whether anything has happened yet; before that, arrival keeps the hero in place. | `rooms/dungeon/loading.rs` |
| `big_doors_are_sealed` | Whether the large overworld doors still open as ordinary big doors. | `overworld/exits.rs` |
| `resets_world_on_death` | Whether dying returns the hero to the first world. | `turn/native_services.rs` |
| `overworld_sprite_stage` | Which of the overworld sprite placements is active. | `overworld/palettes.rs`, `turn/native_gameplay_services.rs` |
| `overworld_graphics_stage` | Which of the overworld sprite graphics sets is active. | `overworld/mod.rs` |
| `room_is_lit` | Whether this room is lit even though its own data calls it dark. | `rooms/dungeon/steps.rs` |
| `entrance_song` | Song for arriving indoors, given the entrance's own song. | `rooms/dungeon/loading.rs` |
| `resume_song` | Song for resuming at a starting point, given that point's own song. | `rooms/dungeon/loading.rs` |
| `falling_entrance_fades_song` | Whether falling into an entrance with this song fades the current one. | `rooms/dungeon/steps.rs` |
| `song_for` | Song for a moment that every quest has. 0 leaves the music alone. | `menus/messaging/game_over.rs`, `overworld/mirror.rs`, `overworld/travel.rs`, `turn/misc.rs` |
| `after_receipt` | What is heard once the hero has finished admiring a new item. | `effects/ancilla/handlers/receipts.rs` |
| `ember_colors` | Colors of the glowing ground. | `overworld/palettes.rs` |
| `overworld_songs` | Music used while walking the overworld. | `overworld/entering.rs` |
| `outdoor_arrival` | Song and animated tiles on arriving outdoors from `room`. | `overworld/entering.rs` |
| `doorway_song_change` | Song command for walking through a doorway, before the engine turns it into a fade. `None` keeps the current song playing. | `overworld/spotlight.rs` |
| `song_after_death_of` | Song started when a sprite of this kind dies on this screen. | `characters/sprite/dying.rs` |
| `keeps_death_count_after` | Whether deaths keep adding up after this dungeon is finished. | `rooms/dungeon/saving.rs` |
| `key_slot` | Which saved key counter this dungeon uses. | `rooms/dungeon.rs`, `rooms/dungeon/saving.rs`, `turn/native_services.rs` |
| `keeps_layers_on_arrival` | Whether scrolling into this room keeps the previous layer setup. | `rooms/dungeon/transitions.rs` |
| `floor_after_fall` | What falling into this room does to the floor number. | `rooms/dungeon/transitions.rs` |
| `approach_song` | Song that takes over on reaching this room by stairs or by falling. | `rooms/dungeon/stairs.rs`, `rooms/dungeon/steps.rs`, `rooms/dungeon/transitions.rs` |
| `door_song` | Song that takes over on walking into this room. | `rooms/dungeon/transitions.rs` |
| `follower_may_enter` | Whether the hero can use this entrance with this follower. | `overworld/exits.rs` |
| `mosaic_exit_keeps_song` | Whether the song keeps playing through a mosaic exit from this screen. | `overworld/mosaic.rs` |
| `mosaic_arrival_keeps_song` | Whether the song keeps playing on a mosaic arrival at this screen. | `overworld/mosaic.rs` |
| `leaving_silences_ambience` | Whether this screen has an ambient sound that stops on leaving. | `overworld/screens.rs` |
| `remembers_its_entrance` | Whether leaving this room returns to the doorway used to enter it. | `overworld/entering.rs` |
| `entrance_is_walked_down_into` | Whether the hero walks down, not up, into this overworld entrance. | `overworld/spotlight.rs` |
| `map_patch` | A map block replaced every time this screen loads: position and block. | `overworld/building.rs` |
| `bomb_follower` | Whether this follower is a bomb being carried along. | `characters/sprite/loading.rs`, `hero/player/falling.rs`, `hero/player/medallions.rs`, `hero/player/states.rs`, `hero/player/tools.rs`, `overworld/secrets.rs`, `rooms/dungeon/steps.rs` |
| `exploding_follower` | The follower whose blast the engine imitates when a carried bomb goes off. | `effects/ancilla/handlers/bombs.rs` |
| `voice_after_sword` | The unseen speaker who follows the hero after the story sword is drawn. | `effects/ancilla/handlers/receipts.rs` |
| `follower_artwork` | Where this follower's pictures are in the asset file. | `drawing/load_gfx/cpu/pictures.rs` |
| `light_falls_from_above` | Whether light from the floor above falls into the room that has a drawing for it. | `rooms/dungeon/objects.rs` |
| `secret_needs_bomb_follower` | Whether the wall on this screen only opens for the bomb follower. | `overworld/secrets.rs` |
| `rain_falls_on` | Whether rain is animated on this screen. | `overworld/mod.rs` |
| `overlay` | Weather or backdrop layer drawn over this screen. | `overworld/entering.rs` |
| `overlay_look` | How that layer moves and blends with the screen. | `overworld/entering.rs`, `overworld/mod.rs` |
| `shows_every_overlay` | Whether this screen shows even layers that are otherwise unseen until the camera moves. | `overworld/entering.rs` |
| `bed` | Where the hero lies when the adventure starts asleep. | `hero/player/states.rs` |
| `boss_exit` | Where the hero goes, and how, after beating the boss of this room. | `rooms/dungeon/saving.rs` |
| `on_boss_changed_worlds` | Records a boss exit of the kind `BossExitSequence::ChangeWorlds`. | `rooms/dungeon/saving.rs` |
| `follower_resumes_at_starting_point` | Whether loading with this follower uses the saved starting point. | `rooms/dungeon/loading.rs` |
| `follower_leaves_outdoors` | Whether this follower is gone once the hero is outside. | `overworld/entering.rs` |
| `follower_leaves_on_death` | Whether this follower is lost when the hero dies. | `turn/native_services.rs` |
| `follower_restarts_outside` | Whether dying with this follower abandons the current dungeon. | `turn/native_services.rs` |
| `follower_waits_when_dropped` | Whether this follower, once left behind, stays there when the hero is set down by the bird. | `effects/ancilla/handlers/bird.rs` |
| `follower_leaves_in_flight` | Whether this follower is lost when the bird picks the hero up. | `effects/ancilla/handlers/bird.rs` |
| `follower_shaken_off_by_dash` | What this follower becomes when a dash leaves it behind. | `hero/player/walking.rs` |
| `follower_is_waiting` | Whether this follower is waiting to be picked up again. | `hero/player/falling.rs` |
| `mirror_refusal` | Message shown instead of using the mirror with this follower. | `hero/player/tools.rs` |
| `follower_after_mirror` | What travelling between worlds does to this follower. | `hero/player/states.rs` |
| `flute_opens_landmark` | Whether playing the flute here breaks a landmark open. | `hero/player/tools.rs` |
| `is_swamp` | Whether shallow water on this screen sounds like a swamp. | `hero/player/tiles.rs`, `hero/player/tools.rs` |
| `pits_only_hurt` | Whether pits on this screen hurt instead of leading somewhere. | `hero/player/falling.rs` |
| `animated_tiles` | Animated tile set used by this screen. | `turn/native_services.rs` |
| `screen_look` | Backdrop and haze of an overworld screen. | `overworld/palettes.rs` |
| `embers` | Volcanic palette animation of this screen. | `overworld/palettes.rs` |
| `peg_hammered` | Runs when a peg on the overworld is hammered down. Returns whether the map changed and has to be redrawn. | `overworld/tiles.rs` |
| `second_world_room` | Room that stands for the second world when the game is continued there. | `turn/misc.rs`, `turn/native_services.rs` |
| `start_choice_message` | Question asked on loading a save, or `None` to start without asking. | `turn/misc.rs` |
| `start_points` | Starting points offered by that question, in order. | `turn/integration.rs` |
| `world_layout` | How the overworld is divided into screens. | `characters/sprite/loading.rs`, `overworld/building.rs`, `overworld/camera.rs`, `overworld/entering.rs`, `overworld/mod.rs`, `overworld/screens.rs` |
| `draw_lasting_change` | Draws a change that stays once the screen's lasting event has happened. | `overworld/building.rs` |
| `hidden_passage` | A way into a hidden area for a player standing on this tile. | `overworld/exits.rs` |
| `hidden_area_exit` | Direction walked when leaving a hidden area from this tile. | `overworld/exits.rs` |
| `on_screen_change` | Runs whenever a new overworld screen loads. | `overworld/screens.rs`, `turn/native_services.rs` |
| `song_when_mist_clears` | Song that starts when the mist over a screen lifts. | `overworld/mosaic.rs` |
| `song_on_landing` | Song that replaces the screen's own after flying there. | `overworld/mirror.rs` |
| `exit_is_above_doorstep` | Whether the player leaves this room above, not on, the doorstep. | `overworld/entering.rs` |
| `screen_picture` | Item picture that must be ready whenever this screen is entered. | `overworld/entering.rs`, `overworld/mosaic.rs` |
| `entrance_below_unlisted_holes` | Where the hero lands after falling into a hole with no listed target. | `overworld/exits.rs` |
| `is_final_arena` | The last battle's room: no map, torches that die sooner, and death returns the hero outdoors. | `rooms/dungeon/steps.rs`, `turn/misc.rs`, `turn/native_services.rs` |
| `is_highland` | Highland screens have their own animated tiles and colors. | `drawing/load_gfx/cpu/palettes.rs`, `drawing/load_gfx/cpu/pictures.rs` |
| `backdrop_color` | Color behind an overworld screen. | `drawing/load_gfx.rs`, `drawing/load_gfx/cpu/palettes.rs` |
| `arrival_tint` | Fixed color set on arrival, as raw red, green and blue values. | `overworld/spotlight.rs` |
| `resting_tint` | Fixed color restored after a flash. | `drawing/load_gfx/cpu/palettes.rs` |
| `ordinary_secrets` | Which substitute secrets this screen never uses, as slot bits. | `characters/sprite/loading.rs` |
| `travel_destinations` | Where the bird can carry the hero. | `menus/messaging/world_map.rs` |
| `map_icon` | Marks on the world map for the current chapter. | `menus/messaging/world_map.rs` |
| `dungeon_facts` | Floors, boss and map data of a dungeon. | `menus/messaging/dungeon_map.rs` |
| `room_on_map` | Room shown on the map for one that shares its place with another. | `menus/messaging/dungeon_map.rs` |
| `is_boss_room` | Whether a boss is fought in this room. | `rooms/dungeon/transitions.rs` |
| `has_dungeon_prize` | Whether this dungeon's prize has been won. | `rooms/dungeon/tags.rs` |
| `dungeon_prize` | Item that falls when the dungeon's boss is beaten. | `rooms/dungeon/tags.rs` |
| `has_dungeon_treasure` | Whether the player already has what the dungeon's big chest held. | `menus/hud/choosing.rs` |
| `prize_lands_mid_quadrant` | Whether the falling prize lands in the middle of the view. | `effects/ancilla/handlers/receipts.rs` |
| `prize_floats` | Whether the falling prize hovers. | `effects/ancilla/handlers/receipts.rs` |
| `prize_ends_dungeon` | Whether picking up this prize finishes the dungeon. | `effects/ancilla/handlers/receipts.rs` |
| `chest_game` | The room where chests are a paid game, and its prizes. | `rooms/dungeon/chests.rs` |
| `on_dam_opened` | Records that the dam was opened. | `rooms/dungeon/tags.rs` |
| `spell_opens_entrance` | Entrance scene started by casting this spell where the player stands. | `effects/ancilla/handlers/medallions.rs` |
| `fire_can_open_entrance` | Whether fire on this screen can burn an entrance open. | `effects/ancilla/handlers/rods.rs` |
| `sprite_stats` | Starting properties of a kind of sprite. | `characters/sprite/carried.rs`, `characters/sprite/loading.rs`, `characters/sprite/spawning.rs` |
| `character_rules` | How a kind departs from an ordinary character. | `characters/mod.rs`, `characters/sprite/carried.rs`, `characters/sprite/damage.rs`, `characters/sprite/drawing.rs`, `characters/sprite/dying.rs`, `characters/sprite/loading.rs`, `characters/sprite/running.rs`, `characters/sprite/tiles.rs`, `effects/ancilla/handlers.rs`, `effects/ancilla/handlers/bombs.rs` |
| `last_words` | Message shown when a character of this kind is about to fall. | `characters/sprite/running.rs` |
| `harmless_form` | What the strongest dust turns characters into. | `characters/sprite/damage.rs` |
| `powder_effect` | What magic powder does to a kind of character. | `effects/ancilla/handlers/dust.rs` |
| `hidden_find` | What a pot, bush or stone with this number, counting from 1, hides. | `characters/sprite/spawning.rs` |
| `overlord_start` | Starting values of an unseen controller. | `characters/sprite/loading.rs` |
| `lightning_tiles_are_low` | Which picture bank the lightning uses on this screen. | `characters/sprite/garnishes.rs` |
| `is_credits` | Whether this main module replays rooms for the credits. | `rooms/dungeon/objects.rs` |
| `is_prologue` | Whether this main module tells the opening story. | `menus/messaging/text.rs`, `turn/integration.rs` |
| `new_item` | Describes an item the quest adds. Numbers up to `LAST_ENGINE_ITEM` belong to the engine and are never asked about. | `hero/inventory_receipt.rs` |
| `celebration` | How receiving this item is celebrated. | `effects/ancilla/handlers/receipts.rs`, `hero/player/states.rs`, `turn/misc.rs` |
| `on_story_item` | Keeps one of the numbers that the engine's item list leaves to the quest. Returns whether the chosen tool's icon may have changed. | `turn/misc.rs` |
| `has_story_item` | Whether the hero owns a story item. | `turn/native_gameplay_services.rs` |
| `receipt_is_scene` | Whether the quest plays a scene for this item that has its own length and may change the songs of the overworld. | `effects/ancilla/handlers/receipts.rs`, `turn/misc.rs` |
| `falling_item` | The item behind number `prize` of the things that fall from above. | `effects/ancilla/handlers/receipts.rs` |
| `prize_picture` | Picture of a boss's prize while it falls. | `effects/ancilla/handlers/receipts.rs` |
| `hero_keeps_shape` | Whether the hero keeps the usual shape in the second world. | `characters/mod.rs`, `hero/player.rs`, `hero/player/falling.rs`, `hero/player/hopping.rs`, `hero/player/setup.rs`, `hero/player/states.rs`, `hero/player/tiles.rs`, `menus/messaging/game_over.rs`, `overworld/entering.rs`, `overworld/mod.rs`, `overworld/screens.rs`, `rooms/dungeon/transitions.rs`, `turn/native_messaging_services.rs`, `turn/native_services.rs` |
| `on_new_item` | Records that the hero received one of the quest's own items. | `turn/misc.rs` |
| `character_groups` | How many groups of sixteen characters can be about at once, up to `MAX_CHARACTER_GROUPS`. Each can draw 128 pictures. | `characters/groups.rs` |
| `menu_pages` | How many pages of 20 cells the item menu has, up to `MAX_MENU_PAGES`. The engine's own tools are on the first. | `menus/hud/choosing.rs`, `menus/hud/menu_pictures.rs` |
| `menu_tool` | Puts the quest's own tool in a menu cell, in place of the engine's. Cells of the first page count from 1; `menu_cell` gives the others. The tool's name comes from `Quest::item_name` and its use from `QuestScenes::use_tool`, which is given the cell's number for tools on later pages. | `menus/hud/choosing.rs`, `menus/hud/menu_pictures.rs`, `turn/native_services.rs` |
| `system_message` | Text number for a message the engine shows. | `hero/player/hands.rs`, `hero/player/states.rs`, `hero/player/tools.rs`, `menus/messaging.rs`, `menus/messaging/game_over.rs`, `overworld/exits.rs`, `rooms/dungeon/chests.rs`, `rooms/dungeon/torches.rs` |
| `receipt_message` | Text for receiving an item, given the item and how it was received. | `effects/ancilla/handlers/receipts.rs` |
| `item_name` | Name of an equipped item, as two rows of eight menu tiles. | `menus/hud/menu_pictures.rs` |
| `unassigned_button_name` | Menu text for a button without a tool. | `menus/hud/menu_pictures.rs` |
| `charm_icon` | The charm the hero carries, as four menu tiles. | `menus/hud/menu_pictures.rs` |
| `progress_panel` | The status screen's progress panel, relative to its corner. | `menus/hud/menu_pictures.rs` |
| `chapter_save` | File name of a saved chapter shipped with the quest. | `host.rs` |

## Code the engine hands over (31)

Methods of `QuestScenes` in `z3-engine/src/scenes.rs`. The code behind them was
moved whole to `z3-game`: characters and bosses (`sprite_main_bank*.rs`, which
draw them and leave most of what they do to `z3-kit`'s `natives`),
followers (`tagalong.rs`), unseen controllers (`overlord.rs`), the prologue,
title, file selection, ending and credits, and the scenes in `*_scenes.rs` and
`digging_game.rs`.

| Hook | What the quest does | Called from |
| --- | --- | --- |
| `run_module` | Runs a main module the engine does not own, such as a title screen, file selection or an ending. | `turn/integration.rs`, `turn/mod.rs`, `turn/native_services.rs` |
| `run_action` | Runs the quest's own numbered scene actions. | `turn/integration.rs` |
| `end_turn` | Runs at the end of every turn, for pictures, music and the quest's own rules. | `turn/integration.rs` |
| `return_to_title` | Sets up the quest's title module after saving and quitting. | `turn/native_services.rs` |
| `run_overworld_submodule` | Runs overworld state 43, 45 or 47. | `turn/integration.rs` |
| `prepare_follower` | Puts the follower beside the player after a change of place. | `turn/native_gameplay_services.rs`, `turn/native_services.rs` |
| `run_follower` | Moves and draws the follower. | `turn/native_gameplay_services.rs` |
| `remove_follower` | Drops the current follower. | `turn/native_services.rs` |
| `run_overlords` | Runs the unseen objects that spawn characters and traps. | `turn/native_gameplay_services.rs` |
| `begin_receipt_scene` | Starts a scene in place of the usual pose for an item just received. False leaves it to the engine. | `turn/misc.rs` |
| `draw_scene_object` | Draws a room object numbered as a scene: 0x2d, 0x2e, 0x3c or 0x54. | `rooms/dungeon/objects.rs` |
| `run_layer_effect` | Runs room layer effect 4, 5 or 7. | `turn/native_services.rs` |
| `run_room_tag` | Runs room rule 56 or 61. | `rooms/dungeon/tags.rs` |
| `run_dungeon_submodule` | Runs dungeon state 24 or 26. | `turn/native_services.rs` |
| `animate_entrance` | Advances the entrance scene that is playing. | `overworld/mod.rs` |
| `run_garnish` | Runs small effect 2, 8, 12, 14 to 17, 19 or 21. | `turn/native_gameplay_services.rs` |
| `prepare_sprite` | Sets up a character that just appeared. | `characters/sprite.rs` |
| `run_sprite` | Moves, draws and fights as an active character. | `characters/sprite.rs` |
| `uncover_sprite` | Sets up a character just found under a pot, bush or stone. False leaves it to the engine, which makes it last a while. | `characters/sprite/spawning.rs` |
| `begin_sprite_death` | Starts the death of a character that has its own. | `characters/sprite/damage.rs` |
| `finish_sprite_death` | Runs as a dead character is about to drop its prize. True means that it turned into something else instead. | `characters/sprite/dying.rs` |
| `arrow_landed` | An arrow landed: in this character, or somewhere else. | `effects/ancilla/handlers/arrows.rs` |
| `run_ancilla` | Runs an object the engine has no rules for. | `turn/native_gameplay_services.rs` |
| `animate_receipt` | Animates an item held up by the player. False leaves it to the engine. | `effects/ancilla/handlers/receipts.rs` |
| `change_landmark` | Redraws a landmark that a scene has just changed. | `turn/native_gameplay_services.rs` |
| `burn_scenery` | Fire hit an entrance that can burn. | `effects/ancilla/handlers/rods.rs` |
| `dig_for_prize` | The player dug with the shovel borrowed for a game. | `hero/player/tools.rs` |
| `dig_up_buried_item` | The player dug at the spot that hides an item. | `hero/player/tools.rs` |
| `add_ancilla` | Adds object 0x20 (the blanket), 0x21 (a snore), 0x24 (a gravestone being pushed), 0x37 (the landmark hiding the travel bird breaking open) or 0x40 (a smith vanishing). | `effects/ancilla/handlers.rs`, `effects/ancilla/handlers/bird.rs`, `effects/ancilla/handlers/blocks.rs`, `effects/ancilla/handlers/bombs.rs`, `effects/ancilla/handlers/boomerang.rs`, `effects/ancilla/handlers/dust.rs`, `effects/ancilla/handlers/hookshot.rs`, `effects/ancilla/handlers/medallions.rs`, `effects/ancilla/handlers/receipts.rs`, `effects/ancilla/handlers/rods.rs`, `effects/ancilla/handlers/sword.rs`, `turn/integration.rs`, `turn/misc.rs`, `turn/native_services.rs` |
| `use_tool` | Uses the tool the player has chosen, every frame it is chosen. A new press sets bit 6 of 0xf4. False leaves the tool to the engine. | `turn/native_gameplay_services.rs` |
| `release_bee` | Lets a bee out of a bottle. False if there was no room. | `turn/native_gameplay_services.rs` |

## What stays in the engine on purpose

- **The hero and the toolbox.** Items 0 to 75, bottles, swords and medallions,
  the shape the hero takes in the second world, borrowed bow and shovel, and the
  props those need. A quest can replace any tool with `use_tool` and add its own.
- **The shape of one world**: two halves of 64 screens and 320 rooms, which the
  asset file is built around. A quest can have any number of worlds.
- **The asset file's own index** (`z3-engine/src/content/tilesets.rs`): which pictures and
  palettes make up a set. Another quest supplies another file.
- **The hero's C name.** Fields and functions still say `link`, so they can be
  matched with C. It is only a name.

## Beyond the original's sizes

All of this is off unless a quest or its host asks for it. The original's state,
pictures and sound are then exactly C's, which the gate checks.

| What | Original | Expanded | How |
| --- | --- | --- | --- |
| Money, health, magic, bombs, arrows, keys, characters' health | 8 or 16 bits | 64 bits | `Quest::limits`; `GameState::amount` and `set_amount` (`state/numbers.rs`) |
| Worlds | 1 | 2^64, each with its own content, rules and past | `GameState::travel` (`overworld/worlds.rs`), `Quest::in_world`, `Player::world` |
| Picture | up to 448 × 240 | any size | `Margins` given to `Player::new` (`drawing/reach.rs`) |
| Pictures and colors | 4-bit tiles, 256 colors | also full color, any size | `GameState::place_artwork` (`drawing/artwork.rs`) |
| Assets | a fixed list | also any number, by name | `ContentPack::blank`, `add` |
| Songs and effects | a byte's worth, sound chip | 2^64 recordings of any rate and length, any number at once | `GameState::cue` (`sound/cues.rs`), `SoundBook` |
| Places | 16 bits | 64 bits, also below zero | `Land` (`overworld/land.rs`); `hero_place`, `character_place`, `place_character`, `near_place` |
| Tiles | 16-bit blocks in 160 areas | 64-bit numbers on lands without an end, listed or made up as the hero goes | `Land::tile`, `Land::look`; `land_tile`, `set_land_tile` |
| Flags and numbers | fixed bits and bytes | any number, 64 bits each | `flag`, `number` (`state/facts.rs`) |
| Timers | a byte | 64 bits: named clocks, characters' countdowns, how long the hero is safe | `clock` (`state/facts.rs`), `Delay` (`state/delays.rs`) |
| Characters at once | 16 | 16 per group | `Quest::character_groups` |
| Save | 8 KiB | any size, the original's file first | `Player::saved_games` (`saves/mod.rs`) |

A large picture shows only the room or area the hero is in, as the original's
wide picture does. The original's own content still has one world, and its
amounts still wrap where C's do.

### The original's sounds without its sound machine

    cargo run --release -p z3-verify -- export-sounds \
      build/c-oracle/sound_book_oracle zelda3_assets.dat sounds

This writes every song and effect as WAV files for `SoundBook::read`, after
comparing each sample with C. The files, about 600 MB, are the original's music:
keep them to yourself. Where a song starts over is chosen to join smoothly, and
the console's mixing of songs with effects is not repeated, so a game played
from them sounds alike but is not compared with C.

## What this does not do

- The original adventure keeps its 8 and 16-bit positions, timers, flags and
  tiles, because C is compared on them.
- On a land, the engine's own rules still count in 16 bits, within a window that
  follows the hero. A test moves that window about while quests are played and
  finds no difference in picture, sound or place. Speeds are still bytes: at
  most eight dots a turn.
- Lands are outdoors only. Rooms keep the original's size and kinds of tile.
- Some fields keep C's unexplained names (`..._VAR3`, `..._UNK1`).
- Snapshots of the new quests last until the program ends. Only the original's state
  is known to fit in a file as a whole.

## Playing and making quests

    cargo run --release

opens a window with a list of quests. Give a name (`original`, `crown`, `shores`,
`garden`, `clockwork`, `lamp`) to start one at once, and `--help` for the keys and
options. `--watch` lets a quest play itself. Saved games go to `.z3-play` in the
home folder, or to `--saves DIR`.

### Pictures

`sheet.rs` lists every picture the quests show by name. Each comes from the
first of these that has it:

1. The player's own sheet, with `--sprites FILE`, or hero, with `--hero FILE`.
2. The original's pictures, from `zelda3_assets.dat`, if it is in this folder, a
   folder above it or the one with saved games, or given with `--assets FILE`.
   `original.rs` only says where they are in that file.
3. The program's own drawings, `art.rs`. `--drawn` shows only these.

To make a sheet, write out what is shown now, change it, and play with it:

    cargo run --release -- --export-sprites my.png
    cargo run --release -- --sprites my.png

A sheet is a PNG file of any colors. What it leaves empty comes from the next
source. The text file beside it, `my.txt`, says where each picture is: name,
left, top, width and height. Change it to use a sheet with another layout, or
characters of another size; tiles are made to fit 16 by 16. If nothing on a
sheet is see-through, the color of its top left dot is.

The hero's part has the original's layout, 128 by 448, since the engine picks
the tiles for each pose. `--hero` takes such a picture alone, or a ZSPR file.
A sheet exported with the original's pictures contains them, so keep it private.

Ground of one kind meets another along drawn borders, with corners and diagonals:
`bank-1` to `-14` between grass and water, `path` between grass and bare ground,
`shoal` between shallow and deep water. `terrain.rs` chooses among them by which
corners of a tile have the second kind. A sheet that changes the ground but has
no borders of its own gets borders made from its ground. Trees, statues and
islands (`big-tree`, `isle` and so on) are pictures of many tiles.

The `effects` picture has the small tiles of what the engine's own rules show:
leaves, splashes, sparks, and grass or water around the feet. Someone who is hit
flashes in the original's colors, or tinted ones for a sheet's own characters.

### The quests

| Quest | Shows |
| --- | --- |
| The Hollow Crown (`crown/`) | A whole adventure: an isle with a village, a shop and a smith; three drawn dungeons with maps, keys, loops, darkness, ice and cracked walls; four weapons and 18 kinds of foes, among them four rulers |
| The Endless Wilds (`endless.rs`) | A new world for each game, with six biomes that each have plants, creatures and music of their own |
| Far Shores (`shores.rs`) | An endless land made up from its places' numbers, billions of tiles from its corner |
| Slime Garden (`garden.rs`) | Fights, health in the thousands, gates that open for good |
| Clockwork Paths (`clockwork.rs`) | Clocks, plates and bridges, a platform that rides over a pit, and a switch to pull |
| The Lamp Keeper (`lamp/`) | A room, an item, the menu and a message |

To make one, start from `clockwork.rs`, the shortest: a `Cast` with everyone
there, a `Land` with the tiles, an `Adventure` that names both, and a `Tale` with
the few rules that are only its own. `tale.rs` answers the engine from those. Add it to
`SHELF` in `shelf.rs`. The parts are in `z3-kit`: `stage.rs` has the hero's picture, hearts, saving and waking
up after fainting; `terrain.rs` has borders and large pieces; `masonry.rs` draws walls, pits and water
whose edges meet at every corner; `dungeon.rs` runs dungeons that are
written as plans, with keys, doors, chests, braziers and traps, and
`architect.rs` draws such plans; `chart.rs` shows the map of one; `natives/`
has what more than a hundred of the original's creatures do, for any quest to give to its own,
and its platforms, pipes, switches, trees and stones. A `Cast` can name the creatures,
platforms (`Act::Ride`) and switches (`Act::Pull`); pipes, trees and stones are called from a
quest's own code. `rides.rs` knows where the tracks of platforms end;
`cast.rs` picks from them, and `habits.rs` has the small moves in between; `things.rs` and `looks.rs` have what flies or lies
around; `gear.rs` runs weapons, magic and potions from a list of what the hero can
find; `shop.rs` sells goods, `folk.rs` has people and signs to talk to, and `partner.rs` someone who goes
with the hero; `panel.rs` shows what the hero
carries, and darkness; `sketch.rs` has maps drawn with letters; `wilds.rs` makes
endless land from a seed and a list of what there is, with biomes by height, warmth and
wetness; `soils.rs` lets any ground meet any other, and `blocks.rs` has rocks and walls that join, and `worlds.rs` gives each new game
a seed of its own, which is part of the land's number and so of the saved game; `goals.rs` has what the
hero must do, and the gates and bridges that open for it; `pilot.rs` finds ways, and
`seeker.rs` plays a quest from its goals, so a test can play it to its end;
`session.rs` runs the turns of any quest and keeps its games.

The engine and the kit have no magic constants: a number with a meaning has a name, or the
quest supplies it. `scripts/audit-constants.rb` counts those that older files still have,
and no file may get more.

For a whole adventure like The Hollow Crown there is more, and `crown/` shows how to
fill it in: `cast.rs` takes a list of everyone, friend or foe, with their pictures,
health and habits; `rulers.rs` has six rulers of dungeons to name, and moves to put
others together from, such as looming, vanishing and spraying; `meadow.rs` has the ground outdoors, and
`island.rs` makes an isle from a small map of letters, roads and buildings;
`adventure.rs` runs the ways in and out, music, messages and the end; and `guide.rs`
plays all of it by itself. What stays in the quest is its maps, words, prices,
numbers and story.

Dungeons are drawn, not written out. A quest gives the architect a `Recipe`: a
seed, how many rooms, which weapon lies there and what it does, who lives there,
and a few rooms of its own drawn by hand. The rules are those of the original's
dungeons: rooms of one to four cells with cut corners, walls to go around, pits and
water; small keys for any door; the weapon behind a captain, the great key where
only that weapon leads, and the ruler behind the great door; and at least two
loops, some of them short ways back that open from the far side. `proof.rs` then
walks over every tile of a plan and tries every order of using the keys. A plan
where the hero could get stuck is thrown away. The same seed always gives the
same dungeon. When a later version draws another one, a saved game keeps the hero
and every ruler that fell, and forgets doors and chests that are not there any more.

Saved games know a changed tile by its name, not its number: `Looks::call` names
every tile that something turns into. New pictures may renumber tiles; a name must
stay. A place whose tile has a name nobody knows is as it was in the beginning.

## How it is checked

`scripts/test-parity.sh` runs everything below on a clean checkout with the ROM
and the asset file. It never touches the `saves` folder of the person who runs it.

| Check | What it shows |
| --- | --- |
| `verify recordings` | All 13 recordings, whole, three times: in the original's size; wide, where `z3-play`, which has no part of the console, must give the same state, picture and sound, and larger pictures must agree with it; and with the state saved, compared and loaded again every 500 frames. `z3-play` too goes on from a snapshot of its own that often. Each frame's memory, picture, sound and sound chip equal C's. Turtle Rock's entrance is excepted in the larger pictures while it opens, as the original fades it in on another layer |
| `test-recording-sweeps.sh` | Not part of `test-parity.sh`: the same recordings against a running C, slower, with every detail of a difference |
| `verify rules` | Every row of every rule table the original quest answers matters and equals C's: in play where a wrong row makes play go wrong, otherwise by asking C's own table |
| `verify scenes` | Every character, effect, controller, garnish, hero state, item, room rule, room step and land step acts as in C from random moments, for 48 turns with random buttons |
| The other `check_*` programs | Single parts, such as tile detection and the sound processor, on their own |
| `crates/z3-quests/tests` | Every example quest can be won, also from a saved game; no order of using keys closes the way through a dungeon; the engine's 16-bit window on a land cannot be noticed; whoever is left far behind falls asleep; nothing large is cut off on any land; saved tiles outlast new numbers |
| `test-gpu.sh` | The graphics card draws every dot as expected. A machine without one reports this as skipped |
| `audit-quest-boundary.rb` | No quest rule inside the engine, no console words outside the parity crates |

`verify scenes` takes a number that picks other moments (`Z3_SCENE_SEED` in the
gate), and a second one that switches on C's optional improvements; the gate
runs it both without and with all of them. It also plays each moment on a C build that stops at illegal reads. A
moment that C cannot play, or plays by luck of its memory layout, is left out;
about one in seven is. Nine kinds that are only empty stubs in C are listed in
the program. `Z3_ONLY_SCENE="Character 0x24 8"` looks into one moment.

Results of December 29, 2026: all 4,412 rule values proven; 13 recordings
(1,073,092 turns) the same; seed 1 of `verify scenes` 21,463 moments the same and
none different, 20,972 and none with the optional improvements. Before the last
correction to the hero's movement, seeds 30 to 49 had shown no difference either.

### Port mistakes this found

The recordings play the same with all of these, so only the last two checks and
a comparison of the variables used by each function showed them. Some of the
more visible ones:

- The storyteller in one cave told another cave's story.
- Several characters looked at the room entered before instead of the present one.
- The book of Mudora did not mark how it was received.
- A fairy could be caught by hits that C ignores.
- Pressing X made a swimming hero faster.
- Arrghus looked for its puffs in the whole room instead of on the screen.
- Three of C's optional fixes were missing or tied to the wrong option, and the
  check of the options never really switched them on.
- The hookshot saved and cleared the wrong speeds and used a wrong room number.
- The blast wall mixed up the hero's two coordinates.
- Moving against slopes outdoors looked at three points instead of one.
- The green Zirro ignored height when judging how near the hero is.
- Shadows were prepared twice, which removed characters at the edge.
- Stairs, the save menu and fainting cleared a neighbouring variable.

### What remains unproven

- Scenes are random samples, not a proof over every possible state.
- C's optional improvements (`enhanced_features0`) are off in the recordings.
  `verify scenes` compares them all switched on together, not in every mixture.
- Wider places, tiles, timers and flags have no counterpart in C. Only the tests of
  the example quests check them.
