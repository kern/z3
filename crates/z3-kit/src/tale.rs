//! A whole quest: what it consists of, and the little that only it does.
//!
//! [`Tale`] is all that a quest has to write besides its lists, and [`Told`]
//! answers the engine for it.

use std::fmt::Debug;
use std::marker::PhantomData;

use z3_engine::characters::CharacterRules;
use z3_engine::characters::bodies::Gait;
use z3_engine::characters::sprite_state::SpriteInitialProperties;
use z3_engine::game::Game;
use z3_engine::game_state::GameState;
use z3_engine::overworld::land::{Arrival, Inhabitant, Land, TILE_SIZE, Tile, WidePlace};
use z3_engine::quest::{ActiveQuest, Quest};
use z3_engine::scenes::QuestScenes;
use z3_engine::state::numbers::Limits;
use z3_engine::turn::integration::IntegratedGame;

use crate::adventure::Adventure;
use crate::cast::{Actor, Fall, Kind, Look};
use crate::sounds;
use crate::stage::{self, Host};
use crate::things::{self, What};

/// A quest. Only its [`Adventure`] is needed; everything else is for what no
/// list can say.
pub trait Tale: Debug + Sized + 'static {
    fn adventure() -> &'static Adventure;

    /// Runs someone whose [act](crate::cast::Act) is the quest's own, and says
    /// how they look, if not just the way they go.
    fn act(_host: &mut Host<'_, Told<Self>>, _game: &mut Game<'_>, _actor: &Actor) -> Option<Look> {
        None
    }

    /// Runs what there is on the land outdoors, while the hero is free to go.
    fn run(_game: &mut Game<'_>) {}

    /// Shows something above everything else.
    fn show(_state: &mut GameState) {}

    /// The hero cut, lifted or broke a tile.
    fn on_tile_worked(_state: &mut GameState, _place: Arrival, _tile: Tile) {}

    /// A ruler fell in a place.
    fn on_ruler_fallen(_state: &mut GameState, _ruler: &'static Kind, _place: WidePlace) {}
}

/// What the engine asks a quest, answered from its [`Adventure`].
pub struct Told<T>(PhantomData<fn() -> T>);

impl<T: Tale> Told<T> {
    /// The quest for the engine.
    pub const QUEST: ActiveQuest = ActiveQuest::new(&Self(PhantomData));

    /// Its content: the words.
    #[must_use]
    pub fn content() -> Vec<u8> {
        let texts = T::adventure().words.iter().map(|text| stage::lines(text));
        let texts: Vec<_> = texts.collect();
        let texts: Vec<_> = texts.iter().map(String::as_str).collect();
        stage::content(&texts)
    }

    /// The buttons to press now to win.
    #[must_use]
    pub fn autopilot(state: &GameState, turn: u64) -> u16 {
        T::adventure().autopilot(state, turn)
    }
}

impl<T> Default for Told<T> {
    fn default() -> Self {
        Self(PhantomData)
    }
}

impl<T> Debug for Told<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(std::any::type_name::<T>())
    }
}

impl<T: Tale> Quest for Told<T> {
    fn name(&self) -> &'static str {
        T::adventure().name
    }
    fn land(&self, land: u64) -> Option<&'static dyn Land> {
        T::adventure().land(land)
    }
    fn room_is_lit(&self, _memory: &GameState, _room: u16) -> bool {
        true
    }
    fn sprite_stats(&self, kind: u8) -> SpriteInitialProperties {
        T::adventure().cast.stats(kind)
    }
    fn character_rules(&self, kind: u8) -> CharacterRules {
        T::adventure().cast.rules(kind)
    }
    fn pit_damage(&self) -> i64 {
        T::adventure().pit_damage
    }
    fn is_solid(&self, kind: u8) -> bool {
        T::adventure().cast.is_solid(kind)
    }
    fn gait(&self, kind: u8) -> Option<&'static Gait> {
        T::adventure().cast.get(kind)?.gait()
    }
    fn limits(&self, _memory: &GameState) -> Option<Limits> {
        Some(T::adventure().limits())
    }
    fn character_health(&self, kind: u8) -> Option<i64> {
        T::adventure().cast.health(kind)
    }
    fn hit_strength(&self, memory: &GameState, slot: usize, _damage: u8) -> i64 {
        T::adventure().cast.hit_strength(memory, slot)
    }
    fn is_about(&self, memory: &GameState, one: &Inhabitant) -> bool {
        T::adventure().is_about(memory, one)
    }
    fn on_tile_worked(&self, memory: &mut GameState, place: Arrival, tile: Tile) {
        stage::play(memory, sounds::CUT);
        T::on_tile_worked(memory, place, tile);
    }
}

impl<T: Tale> QuestScenes for Told<T> {
    type Action = core::convert::Infallible;

    fn run_module(
        runner: &mut IntegratedGame<'_, '_, Host<'_, Self>>,
        game: &mut Game<'_>,
        _module: u8,
    ) {
        T::adventure().begin(runner, game);
    }

    fn prepare_sprite(_host: &mut Host<'_, Self>, game: &mut Game<'_>, slot: usize, _kind: u8) {
        T::adventure().cast.prepare(game, slot);
    }

    fn run_sprite(host: &mut Host<'_, Self>, game: &mut Game<'_>, slot: usize, kind: u8) {
        if T::adventure().leaves(game.memory(), kind) {
            let (x, y) = game.memory().character_place(slot);
            let half = TILE_SIZE / 2;
            things::add(game.bytes_mut(), What::Puff, (x + half, y + half), (0, 0));
            game.set_sprite_state(slot, 0);
            return;
        }
        T::adventure().cast.run(host, game, (slot, kind), T::act);
    }

    fn run_follower(host: &mut Host<'_, Self>, game: &mut Game<'_>) {
        if let Some(partner) = T::adventure().cast.partner() {
            partner.run(host, game);
        }
    }

    fn finish_sprite_death(
        _host: &mut Host<'_, Self>,
        game: &mut Game<'_>,
        slot: usize,
        kind: u8,
    ) -> bool {
        match T::adventure().cast.fall(game, slot, kind) {
            Fall::Gone => false,
            Fall::Changed => true,
            Fall::Ruler(ruler, place) => {
                T::on_ruler_fallen(game.bytes_mut(), ruler, place);
                false
            }
        }
    }

    fn end_turn(_host: &mut Host<'_, Self>, game: &mut Game<'_>) {
        T::adventure().end_turn::<T>(game);
    }
}
