//! What a quest runs itself: characters, followers, scripted scenes and whole
//! story modules.
//!
//! [`Quest`](crate::quest::Quest) answers questions with plain data. This trait
//! acts, with the running game in hand. Every method does nothing by default,
//! so a quest only writes the ones it needs.

use crate::characters::DeathStart;
use crate::fields::{self as at, Field};
use crate::game::Game;
use crate::integration::{IntegratedGame, NativeGameServices};

pub trait QuestScenes: Default + Sized + 'static {
    /// Work queued until the picture and sound hardware can be reached.
    type Action: std::fmt::Debug;

    /// Runs a main module the engine does not own, such as a title screen,
    /// file selection or an ending.
    fn run_module(
        runner: &mut IntegratedGame<'_, '_, NativeGameServices<'_, Self>>,
        game: &mut Game<'_>,
        module: u8,
    );
    fn run_action(
        _runner: &mut IntegratedGame<'_, '_, NativeGameServices<'_, Self>>,
        _game: &mut Game<'_>,
        _action: Self::Action,
    ) {
    }

    /// Runs at the end of every turn, whatever is going on.
    fn end_turn(_host: &mut NativeGameServices<'_, Self>, _game: &mut Game<'_>) {}

    /// Sets up the quest's title module after saving and quitting.
    fn return_to_title(_host: &mut NativeGameServices<'_, Self>, game: &mut Game<'_>) {
        game.set_u8(at::MAIN_MODULE_INDEX, 0);
        game.set_u8(at::SUBMODULE_INDEX, 0);
    }
    /// Runs overworld state 43, 45 or 47.
    fn run_overworld_submodule(
        _host: &mut NativeGameServices<'_, Self>,
        _game: &mut Game<'_>,
        _submodule: u8,
    ) {
    }
    /// Puts the follower beside the player after a change of place.
    fn prepare_follower(_host: &mut NativeGameServices<'_, Self>, _game: &mut Game<'_>) {}
    fn run_follower(_host: &mut NativeGameServices<'_, Self>, _game: &mut Game<'_>) {}
    fn remove_follower(_game: &mut Game<'_>) {}
    /// Runs the unseen objects that spawn characters and traps.
    fn run_overlords(_host: &mut NativeGameServices<'_, Self>, _game: &mut Game<'_>) {}
    /// Starts a scene in place of the usual pose for an item just received.
    /// False leaves it to the engine.
    fn begin_receipt_scene(
        _host: &mut NativeGameServices<'_, Self>,
        _game: &mut Game<'_>,
        _slot: usize,
        _item: u8,
    ) -> bool {
        false
    }
    /// Draws a room object numbered as a scene: 0x2d, 0x2e, 0x3c or 0x54.
    fn draw_scene_object(
        _host: &mut NativeGameServices<'_, Self>,
        _game: &mut Game<'_>,
        _object: u8,
        _tiles: &[u16],
        _address: Field,
        _position: u16,
    ) {
    }
    /// Runs room layer effect 4, 5 or 7.
    fn run_layer_effect(
        _host: &mut NativeGameServices<'_, Self>,
        _game: &mut Game<'_>,
        _effect: u8,
    ) {
    }
    /// Runs room rule 56 or 61.
    fn run_room_tag(
        _host: &mut NativeGameServices<'_, Self>,
        _game: &mut Game<'_>,
        _tag: u8,
        _slot: usize,
    ) {
    }
    /// Runs dungeon state 24 or 26.
    fn run_dungeon_submodule(
        _host: &mut NativeGameServices<'_, Self>,
        _game: &mut Game<'_>,
        _submodule: u8,
    ) {
    }
    /// Advances the entrance scene that is playing.
    fn animate_entrance(_host: &mut NativeGameServices<'_, Self>, _game: &mut Game<'_>) {}
    /// Runs small effect 2, 8, 12, 14 to 17, 19 or 21.
    fn run_garnish(
        _host: &mut NativeGameServices<'_, Self>,
        _game: &mut Game<'_>,
        _slot: usize,
        _effect: u8,
    ) {
    }
    /// Sets up a character that just appeared.
    fn prepare_sprite(
        _host: &mut NativeGameServices<'_, Self>,
        _game: &mut Game<'_>,
        _slot: usize,
        _kind: u8,
    ) {
    }
    /// Moves, draws and fights as an active character.
    fn run_sprite(
        _host: &mut NativeGameServices<'_, Self>,
        _game: &mut Game<'_>,
        _slot: usize,
        _kind: u8,
    ) {
    }
    /// Sets up a character just found under a pot, bush or stone. False leaves
    /// it to the engine, which makes it last a while.
    fn uncover_sprite(
        _host: &mut NativeGameServices<'_, Self>,
        _game: &mut Game<'_>,
        _slot: usize,
        _kind: u8,
    ) -> bool {
        false
    }
    /// Starts the death of a character that has its own.
    fn begin_sprite_death(
        _host: &mut NativeGameServices<'_, Self>,
        _game: &mut Game<'_>,
        _slot: usize,
        _kind: u8,
    ) -> DeathStart {
        DeathStart::Ordinary
    }
    /// Runs as a dead character is about to drop its prize. True means that it
    /// turned into something else instead.
    fn finish_sprite_death(
        _host: &mut NativeGameServices<'_, Self>,
        _game: &mut Game<'_>,
        _slot: usize,
        _kind: u8,
    ) -> bool {
        false
    }
    /// An arrow landed: in this character, or somewhere else.
    fn arrow_landed(
        _host: &mut NativeGameServices<'_, Self>,
        _game: &mut Game<'_>,
        _character: Option<usize>,
    ) {
    }
    /// Runs an object the engine has no rules for.
    fn run_ancilla(
        _host: &mut NativeGameServices<'_, Self>,
        _game: &mut Game<'_>,
        _slot: usize,
        _kind: u8,
    ) {
    }
    /// Animates an item held up by the player. False leaves it to the engine.
    fn animate_receipt(
        _host: &mut NativeGameServices<'_, Self>,
        _game: &mut Game<'_>,
        _slot: usize,
        _item: u8,
    ) -> bool {
        false
    }
    /// Redraws a landmark that a scene has just changed.
    fn change_landmark(_host: &mut NativeGameServices<'_, Self>, _game: &mut Game<'_>) {}
    /// Fire hit an entrance that can burn.
    fn burn_scenery(_host: &mut NativeGameServices<'_, Self>, _game: &mut Game<'_>, _tile: u8) {}
    /// The player dug with the shovel borrowed for a game.
    fn dig_for_prize(_host: &mut NativeGameServices<'_, Self>, _game: &mut Game<'_>) {}
    /// The player dug at the spot that hides an item.
    fn dig_up_buried_item(_host: &mut NativeGameServices<'_, Self>, _game: &mut Game<'_>) {}
    /// Adds object 0x20 (the blanket), 0x21 (a snore), 0x24 (a gravestone being pushed), 0x37 (the landmark hiding
    /// the travel bird breaking open) or 0x40 (a smith vanishing).
    fn add_ancilla(
        _host: &mut NativeGameServices<'_, Self>,
        _game: &mut Game<'_>,
        _kind: u8,
        _limit: u8,
    ) {
    }
    /// Uses the tool the player has chosen, every frame it is chosen. A new
    /// press sets bit 6 of 0xf4. False leaves the tool to the engine.
    fn use_tool(_host: &mut NativeGameServices<'_, Self>, _game: &mut Game<'_>, _tool: u8) -> bool {
        false
    }
    /// Lets a bee out of a bottle. False if there was no room.
    fn release_bee(
        _host: &mut NativeGameServices<'_, Self>,
        _game: &mut Game<'_>,
        _index: usize,
    ) -> bool {
        false
    }
}
