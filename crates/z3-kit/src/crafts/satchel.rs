//! What the screen shows of gathering and building.

use std::sync::{Arc, LazyLock};

use z3_engine::drawing::artwork::{Depth, Image};
use z3_engine::game_state::GameState;

use super::{Amount, Crafts, Makes, Recipe, own};
use crate::art::{self, Color, Dot, shade};
use crate::gear::Gear;
use crate::looks;
use crate::stage::{self, LIGHT, facts, show_on_screen, write};
use crate::wilds::Wilds;

/// The window on the screen, in dots.
mod window {
    pub const LEFT: i64 = 20;
    pub const TOP: i64 = 30;
    pub const WIDTH: i64 = 216;
    pub const HEIGHT: i64 = 178;
    /// From the edge to what is in it.
    pub const EDGE: i64 = 8;
    /// Where the lines begin below the materials, and how high each is.
    pub const LINES: i64 = 28;
    pub const LINE: i64 = 20;
    /// So many lines are seen at once.
    pub const SEEN: usize = 7;
}

/// Dots from a picture to the words beside it, and down to them.
const BESIDE: i64 = 18;
const WORDS: i64 = 5;
/// A picture and its count take so many dots.
const COUNTED: i64 = 34;
/// What is shown for a while stays so many turns.
const WHILE: i64 = 180;

const DIM: Color = [138, 132, 150];
const LACKING: Color = [236, 96, 88];
const DARK: Dot = [24, 18, 34, u8::MAX];
const GOLD: Dot = [214, 176, 96, u8::MAX];
const INSIDE: Dot = [18, 20, 44, 226];
const CHOSEN: Dot = [92, 84, 150, 150];

fn framed(width: i64, height: i64, inside: Dot) -> Arc<Image> {
    let (right, bottom) = (width as i32 - 1, height as i32 - 1);
    art::paint(width as usize, height as usize, |x, y| {
        match x.min(right - x).min(y).min(bottom - y) {
            0 => DARK,
            1 => GOLD,
            _ => inside,
        }
    })
}

static WINDOW: LazyLock<Arc<Image>> =
    LazyLock::new(|| framed(window::WIDTH, window::HEIGHT, INSIDE));
static CURSOR: LazyLock<Arc<Image>> = LazyLock::new(|| {
    let width = window::WIDTH - window::EDGE;
    framed(width, window::LINE, CHOSEN)
});

/// A build as it would look on a tile, or in red where it has no room.
fn ghost(image: &Image, has_room: bool) -> Arc<Image> {
    const PALE: u8 = 150;
    const RED: Color = [214, 60, 60];
    art::paint(image.width(), image.height(), |x, y| {
        let own = image.row(y as usize)[x as usize];
        let [red, green, blue, _] = if has_room { own } else { shade(RED, 0) };
        [red, green, blue, PALE]
    })
}

impl Crafts {
    /// The picture of what the hero builds.
    #[must_use]
    pub fn held_picture(&self, state: &GameState, wilds: &Wilds) -> Option<Arc<Image>> {
        let (_, build) = self.in_hand(state)?;
        Some(wilds.build_image(build))
    }

    /// Shows the satchel if it is open, and otherwise what was just gathered,
    /// what is missing, and where the hero would build.
    pub fn show(&self, state: &mut GameState, wilds: &Wilds, gear: Option<&Gear>) {
        if state.flag(facts::SATCHEL) {
            self.show_satchel(state, wilds, gear);
            return;
        }
        let now = stage::turns(state);
        let is_recent = |since: i64| since != 0 && now - since < WHILE;
        let hand = self.in_hand(state);
        if let Some((_, build)) = hand
            && let Some(ahead) = stage::tile_ahead(state)
        {
            let has_room = wilds.has_room(state, ahead, build);
            let image = ghost(&wilds.build_image(build), has_room);
            let (x, y) = stage::corner_of(ahead);
            stage::show(state, &image, (x, y), Depth::SHADOW);
        }
        if hand.is_some() || is_recent(self.get(state, own::CHANGED)) {
            const LEFT: i64 = 8;
            const TOP: i64 = 204;
            self.show_materials(state, (LEFT, TOP));
        }
        if is_recent(self.get(state, own::MISSED)) {
            const LEFT: i64 = 8;
            const TOP: i64 = 190;
            let missing = self.get(state, own::MISSING) - 1;
            let is_it = |recipe: &&Recipe| matches!(recipe.makes, Makes::Tool(tool) if i64::from(tool) == missing);
            if let Some(tool) = self.recipes.iter().find(is_it) {
                write(
                    state,
                    &format!("Too hard without: {}", tool.name),
                    LEFT,
                    TOP,
                    LIGHT,
                );
            }
        }
    }

    /// What the hero has of each material, if any.
    fn show_materials(&self, state: &mut GameState, (mut left, top): (i64, i64)) {
        for number in 0..self.materials.len() {
            let count = self.has(state, number);
            if count > 0 {
                self.show_amount(state, (number, count), (left, top), LIGHT);
                left += COUNTED;
            }
        }
    }

    fn show_amount(
        &self,
        state: &mut GameState,
        (material, count): Amount,
        (left, top): (i64, i64),
        color: Color,
    ) {
        let image = looks::image(self.materials[material].picture);
        show_on_screen(state, &image, left, top);
        write(
            state,
            &count.to_string(),
            left + BESIDE - 1,
            top + WORDS,
            color,
        );
    }

    fn show_satchel(&self, state: &mut GameState, wilds: &Wilds, gear: Option<&Gear>) {
        let open = self.open_recipes(state, gear);
        let (left, top) = (window::LEFT + window::EDGE, window::TOP + window::EDGE);
        show_on_screen(state, &WINDOW, window::LEFT, window::TOP);
        self.show_materials(state, (left, top - 1));
        let chosen = self.get(state, own::LINE).max(0) as usize;
        let chosen = chosen.min(open.len().saturating_sub(1));
        // The chosen line stays in the middle where it can.
        let last = open.len().saturating_sub(window::SEEN);
        let first = chosen.saturating_sub(window::SEEN / 2).min(last);
        let lines = open.iter().enumerate().skip(first).take(window::SEEN);
        for (number, recipe) in lines {
            let line = window::TOP + window::LINES + (number - first) as i64 * window::LINE;
            if number == chosen {
                let left = window::LEFT + window::EDGE / 2;
                show_on_screen(state, &CURSOR, left, line - 2);
            }
            self.show_recipe(state, wilds, recipe, (left, line));
        }
    }

    fn show_recipe(
        &self,
        state: &mut GameState,
        wilds: &Wilds,
        recipe: &Recipe,
        (left, top): (i64, i64),
    ) {
        let image = match recipe.makes {
            Makes::Build(build) => wilds.build_image(build),
            _ => looks::image(recipe.picture),
        };
        let across = (BESIDE - 2 - image.width() as i64) / 2;
        let down = (BESIDE - 2 - image.height() as i64) / 2;
        show_on_screen(state, &image, left + across, top + down);
        let can_pay = self.can_pay(state, recipe.costs);
        let color = if can_pay { LIGHT } else { DIM };
        write(state, recipe.name, left + BESIDE + 2, top + WORDS, color);
        let right = window::LEFT + window::WIDTH - window::EDGE;
        for (number, &cost) in (1..).zip(recipe.costs.iter().rev()) {
            let has_it = self.has(state, cost.0) >= cost.1;
            let color = if has_it { LIGHT } else { LACKING };
            self.show_amount(state, cost, (right - number * COUNTED, top), color);
        }
    }
}
