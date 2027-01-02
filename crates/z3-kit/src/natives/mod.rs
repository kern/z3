//! What creatures and rulers of dungeons do, as the original adventure has it.
//!
//! The original runs its characters with these routines, and the check against
//! the C version covers them there. Every other quest can give the same life to
//! its own characters: only how someone looks, what they throw and what they
//! leave are up to the quest.
//!
//! Each routine is one turn of one character, after they were drawn. They keep
//! their plans in the character's own fields, so a quest that notes something
//! about a character does so elsewhere.

mod bosses;
mod creatures;
mod lives;
pub mod orbit;
mod people;
pub mod places;
mod props;
pub mod rooms;
pub mod trails;
pub mod words;

pub use bosses::{Head, Hooded, King, KingsCast, Warlock};
pub use creatures::Cover;
pub use lives::{Native, Thrower};
pub use people::{companion, gifts, minigames, ponds, trades};
pub use props::{PULLED_OUT, Reader, SwordPart, Tube, track};

use z3_engine::characters::sprite::{
    PairU8, ProjectSpeedRet, Sprite, SpriteHitBox, SpriteHooks, SpriteSpawnInfo,
};
use z3_engine::fields as at;
use z3_engine::game::Game;
use z3_engine::sound::{SoundPort, SoundRequest};

/// Speeds in 16 ways, clockwise from up. One of them is a dot off, as in the
/// original.
pub const RING_X: [i8; 16] = [
    0, 8, 11, 14, 16, 14, 11, 8, 0, -8, -11, -14, -16, -14, -11, -8,
];
pub const RING_Y: [i8; 16] = [
    -16, -14, -11, -8, 0, 8, 11, 14, 16, 14, 11, 8, 0, -9, -11, -14,
];

/// Where the serpents are going, six of each: across and down, low and high.
pub const SERPENT_AIMS: [at::Field; 4] = [
    at::TRAIL_SCRATCH.at(0x300),
    at::TRAIL_SCRATCH.at(0x306),
    at::TRAIL_SCRATCH.at(0x30c),
    at::TRAIL_SCRATCH.at(0x312),
];

/// Someone's mind for a turn: the game and what the quest answers the engine.
pub struct Mind<'a, 'r, H> {
    pub game: &'a mut Game<'r>,
    pub host: &'a mut H,
}

/// What every character can do.
impl<'a, 'r, H: SpriteHooks> Mind<'a, 'r, H> {
    pub const fn new(game: &'a mut Game<'r>, host: &'a mut H) -> Self {
        Self { game, host }
    }

    fn body(&mut self) -> Sprite<'_, '_, H> {
        Sprite::new(self.game.bytes_mut(), self.host)
    }

    /// A number by chance.
    pub fn random(&mut self) -> u8 {
        z3_engine::turn::misc::get_random_number(self.game)
    }

    /// So many turns by chance: at least some, and less than so many longer.
    pub fn some_turns(&mut self, least: u8, longer: u8) -> u8 {
        least.wrapping_add(self.random() % longer)
    }

    /// Whether it is the turn of this one, once in so many of them. Others have
    /// their turns at other times.
    #[must_use]
    pub fn is_turn_of(&self, slot: usize, every: u8) -> bool {
        (slot as u8 ^ self.game.scene().frame).is_multiple_of(every)
    }

    /// Whether the hero is not farther than this from who acts now.
    #[must_use]
    pub fn is_hero_within(&self, (across, down): (u16, u16)) -> bool {
        let near = |own: u16, hero: u16, reach: u16| {
            hero.wrapping_sub(own).wrapping_add(reach) < reach * 2
        };
        let (own, hero) = (self.game.cast(), self.game.hero());
        near(own.x, hero.x, across) && near(own.y, hero.y, down)
    }

    /// Whether someone does nothing now.
    pub fn return_if_inactive(&mut self, slot: usize) -> bool {
        self.body().sprite_return_if_inactive(slot)
    }

    /// Whether someone is thrown back now. Moves them if so.
    pub fn return_if_recoiling(&mut self, slot: usize) -> bool {
        self.body().sprite_return_if_recoiling(slot)
    }

    pub fn move_x(&mut self, slot: usize) {
        self.body().sprite_move_x(slot);
    }

    pub fn move_xy(&mut self, slot: usize) {
        self.body().sprite_move_xy(slot);
    }

    pub fn move_z(&mut self, slot: usize) {
        self.body().sprite_move_z(slot);
    }

    pub fn move_xyz(&mut self, slot: usize) {
        self.body().sprite_move_xyz(slot);
    }

    /// Lets the two hurt each other. Whether they touched.
    pub fn check_damage_to_and_from_link(&mut self, slot: usize) -> bool {
        self.body().sprite_check_damage_to_and_from_link(slot)
    }

    pub fn check_damage_from_link(&mut self, slot: usize) -> u8 {
        self.body().sprite_check_damage_from_link(slot)
    }

    pub fn check_damage_to_link(&mut self, slot: usize) -> bool {
        self.body().sprite_check_damage_to_link(slot)
    }

    pub fn check_damage_same_layer(&mut self, slot: usize) -> bool {
        self.body().sprite_check_damage_to_link_same_layer(slot)
    }

    /// The walls that someone touches, a bit for each side.
    pub fn check_tile_collision(&mut self, slot: usize) -> u8 {
        self.body().sprite_check_tile_collision(slot)
    }

    pub fn check_tile_collision2(&mut self, slot: usize) {
        self.body().sprite_check_tile_collision2(slot);
    }

    /// Turns around at walls. Which ones were hit.
    pub fn bounce_from_tile_collision(&mut self, slot: usize) -> u8 {
        self.body().sprite_bounce_from_tile_collision(slot)
    }

    /// Turns around at the walls already found.
    pub fn bounce_off_wall(&mut self, slot: usize) {
        self.body().sprite_bounce_off_wall(slot);
    }

    /// The way to the hero: 0 right, 1 left, 2 down, 3 up.
    pub fn direction_to_face_link(&mut self, slot: usize) -> u8 {
        self.direction_and_deltas(slot).0
    }

    /// The way to the hero, and how far that is to the right and down.
    pub fn direction_and_deltas(&mut self, slot: usize) -> (u8, u8, u8) {
        let (way, PairU8 { a, b }) = self.body().sprite_direction_to_face_link(slot);
        (way, a, b)
    }

    /// 1 when the hero is to the left of someone.
    pub fn is_right_of_link(&mut self, slot: usize) -> u8 {
        self.body().sprite_is_right_of_link(slot).a
    }

    /// The same, and how far to the right of someone the hero is.
    pub fn beside_link(&mut self, slot: usize) -> (u8, u8) {
        let PairU8 { a, b } = self.body().sprite_is_right_of_link(slot);
        (a, b)
    }

    /// 1 when the hero is above someone.
    pub fn is_below_link(&mut self, slot: usize) -> u8 {
        self.body().sprite_is_below_link(slot).a
    }

    pub fn apply_speed_towards_link(&mut self, slot: usize, speed: u8) {
        self.body().sprite_apply_speed_towards_link(slot, speed);
    }

    /// The speed across and down that takes someone to the hero.
    pub fn aim(&mut self, slot: usize, speed: u8) -> (u8, u8) {
        let ProjectSpeedRet { x, y, .. } =
            self.body().sprite_project_speed_towards_link(slot, speed);
        (x, y)
    }

    /// The same, down and to the right being more than 0.
    pub fn aim_signed(&mut self, slot: usize, speed: u8) -> (i8, i8) {
        let (across, down) = self.aim(slot, speed);
        (across.cast_signed(), down.cast_signed())
    }

    /// Changes how much a kind loses by a kind of blow.
    pub fn set_enemy_damage(&mut self, place: usize, class: u8) {
        self.game.cast_mut().set_damage_class(place, class);
    }

    /// One of 16 ways of a movement.
    #[must_use]
    pub fn convert_velocity_to_angle(x: u8, y: u8) -> u8 {
        Sprite::<H>::sprite_convert_velocity_to_angle(x, y)
    }

    /// Whether nobody is left who keeps the room shut.
    pub fn check_if_room_is_clear(&mut self) -> bool {
        self.body().sprite_check_if_room_is_clear()
    }

    pub fn nullify_hookshot_drag(&mut self) {
        self.body().sprite_nullify_hookshot_drag();
    }

    /// A sound that goes on, heard from where someone is.
    pub fn sfx1(&mut self, slot: usize, sound: u8) {
        let x = self.sprite_x(slot);
        SoundPort::Ambient
            .queue_if_idle_with(self.game, |game| SoundRequest::at_world_x(game, sound, x));
    }

    /// Two kinds of sounds, each heard from where someone is.
    pub fn sfx2(&mut self, slot: usize, sound: u8) {
        self.host.sprite_sfx2_with_pan(self.game, slot, sound);
    }

    pub fn sfx3(&mut self, slot: usize, sound: u8) {
        self.host.sprite_sfx3_with_pan(self.game, slot, sound);
    }

    fn sprite_x(&self, slot: usize) -> u16 {
        let sprite = self.game.sprite(slot);
        u16::from_le_bytes([sprite.x_low(), sprite.x_high()])
    }

    fn sprite_y(&self, slot: usize) -> u16 {
        let sprite = self.game.sprite(slot);
        u16::from_le_bytes([sprite.y_low(), sprite.y_high()])
    }

    fn set_sprite_x(&mut self, slot: usize, value: u16) {
        self.body().sprite_set_x(slot, value);
    }

    fn set_sprite_y(&mut self, slot: usize, value: u16) {
        self.body().sprite_set_y(slot, value);
    }

    pub fn move_y(&mut self, slot: usize) {
        self.body().sprite_move_y(slot);
    }

    /// Notes where someone is for the routines that use the current place.
    pub fn get_16bit_coords(&mut self, slot: usize) {
        self.body().sprite_get_16_bit_coords(slot);
    }

    /// Gets a little closer to a speed.
    pub fn approach_target_speed(&mut self, slot: usize, x: u8, y: u8) {
        self.body().sprite_approach_target_speed(slot, x, y);
    }

    pub fn attempt_damage_to_link_plus_recoil(&mut self, slot: usize) {
        self.body().sprite_attempt_damage_to_link_plus_recoil(slot);
    }

    /// Turns blows away with a weapon of their own.
    pub fn guard_parry_sword_attacks(&mut self, slot: usize) {
        self.body().guard_parry_sword_attacks(slot);
    }

    /// Whether nobody moves now.
    pub fn return_if_paused(&mut self, slot: usize) -> bool {
        self.body().sprite_return_if_paused(slot)
    }

    /// Lets something that was thrown break.
    pub fn func3(&mut self, slot: usize) {
        self.body().sprite_func3(slot);
    }

    pub fn give_damage(&mut self, slot: usize, damage: u8, hit_timer: u8) {
        self.body().sprite_give_damage(slot, damage, hit_timer);
    }

    pub fn kill_self(&mut self, slot: usize) {
        self.body().sprite_kill_self(slot);
    }

    /// A spark where a weapon was turned away.
    pub fn place_repulse_spark_2(&mut self, slot: usize) {
        self.body().sprite_place_rupulse_spark_2(slot);
    }

    /// Lets the hookshot or the boomerang carry something to the hero.
    pub fn handle_dragging_by_ancilla(&mut self, slot: usize) -> bool {
        self.body().sprite_handle_dragging_by_ancilla(slot)
    }

    /// Lets the hero pick something up.
    pub fn check_absorption_by_player(&mut self, slot: usize) {
        self.body().sprite_check_absorption_by_player(slot);
    }

    /// Lets the hero take it by touch.
    pub fn handle_absorption_by_player(&mut self, slot: usize) {
        self.body().sprite_handle_absorption_by_player(slot);
    }

    pub fn show_message_minimal(&mut self) {
        self.body().sprite_show_message_minimal();
    }

    pub fn show_message(&mut self, message: u16) {
        self.body().sprite_show_message_unconditional(message);
    }

    pub fn thrown_sprite_tile_and_sprite_interaction(&mut self, slot: usize) {
        self.body().thrown_sprite_tile_and_sprite_interaction(slot);
    }

    pub fn throwable_scenery_interact(&mut self, slot: usize) {
        self.body()
            .throwable_scenery_interact_with_sprites_and_tiles(slot);
    }

    /// Whether the hero carries it now.
    pub fn return_if_lifted_permissive(&mut self, slot: usize) -> bool {
        self.body().sprite_return_if_lifted_permissive(slot)
    }

    /// The same, with its sound.
    pub fn place_weapon_tink(&mut self, slot: usize) {
        self.body().sprite_place_weapon_tink(slot);
    }

    pub fn direction_to_face_location(&mut self, slot: usize, x: u16, y: u16) -> u8 {
        self.body().sprite_direction_to_face_location(slot, x, y)
    }

    pub fn load_properties(&mut self, slot: usize) {
        self.body().sprite_prep_load_properties(slot);
    }

    pub fn prep_load_palette(&mut self, slot: usize) {
        self.body().sprite_prep_load_palette(slot);
    }

    /// Ends everyone else in the room.
    pub fn kill_friends(&mut self) {
        self.body().sprite_kill_friends();
    }

    pub fn check_if_screen_is_clear(&mut self) -> bool {
        self.body().sprite_check_if_screen_is_clear()
    }

    pub fn manually_set_death_flag_uw(&mut self, slot: usize) {
        self.body().sprite_manually_set_death_flag_uw(slot);
    }

    pub fn check_damage_ignore_layer(&mut self, slot: usize) -> bool {
        self.body().sprite_check_damage_to_link_ignore_layer(slot)
    }

    pub fn setup_sprite_hit_box(&mut self, slot: usize, hitbox: &mut SpriteHitBox) {
        self.body().sprite_setup_hit_box(slot, hitbox);
    }

    pub fn project_speed_towards_location(
        &mut self,
        slot: usize,
        x: u16,
        y: u16,
        speed: u8,
    ) -> ProjectSpeedRet {
        self.body()
            .sprite_project_speed_towards_location(slot, x, y, speed)
    }

    /// The speed across and down that takes someone to a place.
    pub fn aim_at(&mut self, slot: usize, (x, y): (u16, u16), speed: u8) -> (u8, u8) {
        let speed = self.project_speed_towards_location(slot, x, y, speed);
        (speed.x, speed.y)
    }

    /// The same, down and to the right being more than 0.
    pub fn aim_at_signed(&mut self, slot: usize, x: u16, y: u16, speed: u8) -> (i8, i8) {
        let (across, down) = self.aim_at(slot, (x, y), speed);
        (across.cast_signed(), down.cast_signed())
    }

    /// Lets someone of a kind appear, and says where who made them stands.
    pub fn spawn_from(&mut self, slot: usize, kind: u8) -> Option<(usize, SpriteSpawnInfo)> {
        let mut info = SpriteSpawnInfo::default();
        let new = self.body().sprite_spawn_dynamically(slot, kind, &mut info);
        Some((usize::try_from(new).ok()?, info))
    }

    /// Lets someone of a kind appear at the place of who makes them, but on the
    /// ground, however high that one is.
    pub fn spawn_on_ground(&mut self, slot: usize, kind: u8) -> Option<usize> {
        let (new, info) = self.spawn_from(slot, kind)?;
        self.set_sprite_x(new, info.r0_x);
        self.set_sprite_y(new, info.r2_y);
        Some(new)
    }

    /// Lets someone of a kind appear where who makes them stands, as high.
    pub fn spawn(&mut self, slot: usize, kind: u8) -> Option<usize> {
        const HIGHEST: i32 = 15;
        self.spawn_below(slot, kind, HIGHEST)
    }

    /// The same, with a slot no higher than some.
    pub fn spawn_below(&mut self, slot: usize, kind: u8, highest: i32) -> Option<usize> {
        let mut info = SpriteSpawnInfo::default();
        let new = self
            .body()
            .sprite_spawn_dynamically_ex(slot, kind, &mut info, highest);
        let new = usize::try_from(new).ok()?;
        self.body().sprite_set_spawned_coordinates(new, info);
        Some(new)
    }

    /// Lets something glitter near someone.
    pub fn spawn_sparkle(&mut self, slot: usize, x: i8, y: i8) {
        let _ = self
            .body()
            .sprite_garnish_spawn_sparkle(slot, x as u16, y as u16);
    }

    /// The side a sound comes from.
    pub fn sound_pan(&mut self, slot: usize) -> u8 {
        z3_engine::turn::misc::calculate_sfx_pan(self.game, self.sprite_x(slot))
    }

    fn misc_bug_fixes_enabled(&self) -> bool {
        self.host.enhanced_features0() & z3_engine::features::FEATURE_MISC_BUG_FIXES != 0
    }

    /// Stops a hero who dashes.
    pub fn link_cancel_dash(&mut self) {
        self.host.link_cancel_dash(self.game);
    }
}
