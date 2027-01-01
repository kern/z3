//! The hero: where they are, how they move and what they do.

use crate::fields::store::stored;

/// Where the hero is, how they move and what they do.
///
/// Flags are numbers: some have more than two values, and a saved state may
/// hold any.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Hero {
    pub x: u16,
    pub y: u16,
    /// Height above the ground, all bits set when on it.
    pub z: u16,
    /// Speeds, in sixteenths of a dot each turn.
    pub speed_x: i8,
    pub speed_y: i8,
    pub speed_z: i8,
    /// Parts of a dot, which add up until the hero moves by a whole one.
    pub fraction_x: u8,
    pub fraction_y: u8,
    pub fraction_z: u8,
    /// Dots moved in this turn.
    pub step_x: i8,
    pub step_y: i8,
    /// 0 up, 2 down, 4 left, 6 right.
    pub facing: u8,
    /// Where they walk: 8 up, 4 down, 2 left, 1 right.
    pub direction: u8,
    /// The same, in the turn before.
    pub last_direction: u8,
    /// 0 up, 1 down, 2 left, 3 right.
    pub moves_towards: u8,
    /// Where running, swimming or sliding carries them.
    pub carried_direction: u8,
    /// 0 when they walk straight; at a slant 1 facing up or down, 2 sideways.
    pub slants: u8,
    /// The ways a slanted wall leads them.
    pub slides_along: u8,
    /// Ways that nothing blocks.
    pub open_ways_a: u8,
    pub open_ways_b: u8,
    /// Where their picture faces.
    pub drawn_facing: u8,
    /// Set bits keep them facing one way.
    pub keeps_facing: u8,
    /// Screens moved in this turn.
    pub screen_step_y: u8,
    pub screen_step_x: u8,
    /// Which speed from the table they walk at.
    pub gait: u8,
    /// Other than 0, changes that speed, as near a pit.
    pub gait_change: u8,
    /// 1 or 2 on ice, by its kind.
    pub on_ice: u8,
    /// How far the picture of their movement is.
    pub pose_step: u8,
    /// Turns since the picture changed.
    pub pose_delay: u8,
    /// What they do; see `PlayerState`.
    pub action: u8,
    /// How far that is.
    pub action_step: u8,
    /// 1 knocked back; other numbers for jumps and throws.
    pub recoil: u8,
    /// Turns until they can act again.
    pub knocked_back_for: u8,
    pub recoil_bounces: u8,
    /// The upward speed of a jump, as first set.
    pub recoil_speed_z: u8,
    /// Height and speeds while hopping off a ledge.
    pub jump_speed_z: u8,
    pub jump_speed_z_first: u8,
    pub jump_z: u16,
    /// Turns until the swing's next picture.
    pub swing_delay: u8,
    pub spin_step: u8,
    pub sword_delay: u8,
    pub holds_sword_up: u8,
    /// 12 while nobody sees them.
    pub hidden: u8,
    /// Turns in which nothing hurts them.
    pub blinks_for: u8,
    pub untouchable: u8,
    /// What the last hit costs.
    pub damage: u8,
    pub electrocuted: u8,
    pub is_bunny: u8,
    pub looks_like_bunny: u8,
    pub is_transforming: u8,
    pub transforms_for: u8,
    /// Turns a spell keeps them a bunny.
    pub bunny_for: u16,
    pub wants_poof: u8,
    pub wears_cape: u8,
    pub cape_cost_delay: u8,
    pub in_deep_water: u8,
    pub swim_stroke: u8,
    pub swims_hard: u8,
    pub on_conveyor_belt: u8,
    pub is_running: u8,
    /// Turns until they start to run.
    pub dash_delay: u8,
    /// Falls from 64 to 32 while they run.
    pub dash_count: u8,
    pub push_delay: u8,
    /// Turns to push at a ledge before they jump.
    pub ledge_delay: u8,
    pub grabs_wall: u8,
    /// What they push against, one bit each.
    pub pushes: u8,
    /// Picking up, or throwing.
    pub lift_state: u8,
    /// 128 something over their head, 2 praying.
    pub carries: u8,
    /// The tool in use, one bit each.
    pub item_in_hand: u8,
    /// The stance that a tool needs, one bit each.
    pub item_pose: u8,
    /// How far using a tool is.
    pub item_step: u8,
    pub item_picture: u8,
    /// 1 one hand up, 2 both.
    pub receive_pose: u8,
    pub bed_pose: u8,
    pub bed_state: u8,
    /// 1 at the edge, 2 falling, 3 gone.
    pub pit_state: u8,
    pub fall_delay: u8,
    pub fall_step: u8,
    /// Something else moves them.
    pub is_held: u8,
    /// 1 on the lower of a room's two floors.
    pub layer: u8,
    /// The floor whose walls stop them.
    pub collision_layer: u8,
    pub on_platform: u8,
    /// Buttons that are doing something.
    pub tool_buttons: u8,
    /// What the action button is doing.
    pub act_buttons: u8,
    /// How long the sword is out.
    pub sword_step: u8,
    /// The reach of the sword, or 128 for none.
    pub sword_y: i8,
    pub sword_x: i8,
    pub recoils_from_hit: u8,
    pub forced_direction: u16,
    pub door_edge: u8,
    /// 1 in one that leads up or down, 2 in one to the side.
    pub in_doorway: u8,
    /// The slot of an effect to lift, counted from 1.
    pub near_effect: u8,
    /// The slot of a character to lift, counted from 1.
    pub near_character: u8,
    pub receipt_method: u8,
    pub received_item: u8,
    pub tool_step: u8,
    pub tool_timer: u8,
    pub spell_frame: u8,
    pub spell_step: u8,
    pub medallion_runs: u8,
    pub boomerang_is_out: u8,
    pub raised_sword_pose: u8,
    pub is_on_hookshot: u8,
    pub hookshot_effect: u8,
    /// 1 is water, 2 grass.
    pub wades_in: u8,
    pub tile_layers: u8,
    pub move_checks: u8,
    pub stairs_delay: u8,
    pub item_in_use: u8,
    pub active_item: u8,
    pub palette_bits: u16,
    pub previous_x: u16,
    pub previous_y: u16,
    /// The last place where the hero could stand.
    pub safe_y_low: u8,
    pub safe_y_high: u8,
    pub safe_x_low: u8,
    pub safe_x_high: u8,
    pub dash_sound_step: u8,
    pub stuck_on_slant: u8,
    pub grave_push_delay: u8,
    pub casts_spell: u8,
    pub tile_below: u8,
    pub recoil_z: u8,
    pub swim_delay: u8,
    pub swim_arm_step: u8,
    pub caught_by_whirlpool: u8,
    pub dash_makes_noise: u8,
    pub near_statue: u8,
    pub spin_pose: u8,
    pub cannot_lift: u8,
    /// What the action button does with what is in front.
    pub tile_action: u8,
    pub pulls_character: u8,
    /// Whether an archery or digging game is on.
    pub plays_game: u8,
    pub cannot_move: u8,
    /// How far a character or the floor moves the hero along.
    pub dragged_x: u16,
    pub dragged_y: u16,
    /// Where a jump from a ledge ends.
    pub landing_y: u16,
    pub slid_from_x: u16,
    pub slid_from_y: u16,
    pub receive_delay: u8,
    /// Which way a pit pulls the hero.
    pub drawn_into_pit: u8,
    /// Whether a wall stopped the hero.
    pub bumps: u8,
    pub bump_step: u8,
    pub lifted_character: u8,
    pub last_tile_action: u8,
    pub arrow_mark: u8,
    pub rod: u8,
    /// Where the hero stood before the floor moved.
    pub ride_start_x: u16,
    pub ride_start_y: u16,
    pub medallion_mark: u8,
    pub closed_menu_with: u8,
    pub tool_mark: u8,
    pub rod_is_out: u8,
    pub keeps_priority: u8,
    pub pose_kind: u8,
    pub splash_picture: u8,
    pub splash_delay: u8,
    /// What the hero would lift.
    pub lift_kind: u8,
    pub diagonal_lift_kind: u8,
    /// The same as the probes found it, times 2.
    pub found_lift_kind: u8,
    pub travels_by_map: u8,
    pub walks_through_walls: u8,
    pub boomerang_goal_x: u16,
    pub boomerang_goal_y: u16,
    pub moves_grave: u8,
    pub flute_delay: u8,
    pub hookshot_ledge_delay: u8,
    pub is_left_of_screen: u16,
    pub bird_came_indoors: u8,
    pub can_pray: u8,
    /// Whether a jump ends on the other layer.
    pub changes_layer: u8,
    pub touched_character: u8,
    pub first_item_picture: u16,
    pub second_item_picture: u16,
}

/// While they receive a medal, two numbers that swinging needs otherwise are
/// one long countdown.
impl Hero {
    /// The reach of a sword that is not out.
    pub const NO_REACH: i8 = i8::MIN;

    pub fn put_sword_away(&mut self) {
        self.sword_x = Self::NO_REACH;
        self.sword_y = Self::NO_REACH;
    }

    #[must_use]
    pub const fn medal_timer(&self) -> u16 {
        u16::from_le_bytes([self.sword_step, self.swing_delay])
    }

    pub const fn set_medal_timer(&mut self, turns: u16) {
        [self.sword_step, self.swing_delay] = turns.to_le_bytes();
    }
}

/// One of the two ways along the ground: down (and up), or across.
impl Hero {
    #[must_use]
    pub const fn place(&self, down: bool) -> u16 {
        if down { self.y } else { self.x }
    }

    pub const fn place_mut(&mut self, down: bool) -> &mut u16 {
        if down { &mut self.y } else { &mut self.x }
    }

    pub const fn step_mut(&mut self, down: bool) -> &mut i8 {
        if down {
            &mut self.step_y
        } else {
            &mut self.step_x
        }
    }
}

macro_rules! halves {
    ($($whole:ident: $low:ident, $set_low:ident, $high:ident, $set_high:ident;)*) => {
        /// Rules that know places only within a screen of 256 dots.
        impl Hero {
            $(#[must_use]
            pub const fn $low(&self) -> u8 {
                self.$whole.to_le_bytes()[0]
            }

            #[must_use]
            pub const fn $high(&self) -> u8 {
                self.$whole.to_le_bytes()[1]
            }

            pub const fn $set_low(&mut self, value: u8) {
                self.$whole = u16::from_le_bytes([value, self.$high()]);
            }

            pub const fn $set_high(&mut self, value: u8) {
                self.$whole = u16::from_le_bytes([self.$low(), value]);
            })*
        }
    };
}

halves! {
    x: x_low, set_x_low, x_high, set_x_high;
    y: y_low, set_y_low, y_high, set_y_high;
    z: z_low, set_z_low, z_high, set_z_high;
    jump_z: jump_z_low, set_jump_z_low, jump_z_high, set_jump_z_high;
}

stored! {
    Hero, "hero";
    LINK_Y_COORD: y, u16;
    LINK_X_COORD: x, u16;
    LINK_Z_COORD: z, u16;
    LINK_ACTUAL_VEL_Y: speed_y, i8;
    LINK_ACTUAL_VEL_X: speed_x, i8;
    LINK_ACTUAL_VEL_Z: speed_z, i8;
    LINK_SUBPIXEL_Y: fraction_y, u8;
    LINK_SUBPIXEL_X: fraction_x, u8;
    LINK_SUBPIXEL_Z: fraction_z, u8;
    LINK_DIRECTION_FACING: facing, u8;
    LINK_Y_VEL: step_y, i8;
    LINK_X_VEL: step_x, i8;
    LINK_DIRECTION: direction, u8;
    LINK_DIRECTION_LAST: last_direction, u8;
    LINK_LAST_DIRECTION_MOVED_TOWARDS: moves_towards, u8;
    LINK_SOME_DIRECTION_BITS: carried_direction, u8;
    LINK_NUM_ORTHOGONAL_DIRECTIONS: slants, u8;
    LINK_MOVING_AGAINST_DIAG_TILE: slides_along, u8;
    LINK_DIRECTION_MASK_A: open_ways_a, u8;
    LINK_DIRECTION_MASK_B: open_ways_b, u8;
    LINK_DIRECTION_FACING_MIRROR: drawn_facing, u8;
    LINK_CANT_CHANGE_DIRECTION: keeps_facing, u8;
    LINK_Y_PAGE_MOVEMENT_DELTA: screen_step_y, u8;
    LINK_X_PAGE_MOVEMENT_DELTA: screen_step_x, u8;
    LINK_SPEED_SETTING: gait, u8;
    LINK_SPEED_MODIFIER: gait_change, u8;
    LINK_FLAG_MOVING: on_ice, u8;
    LINK_ANIMATION_STEPS: pose_step, u8;
    LINK_COUNTER_VAR1: pose_delay, u8;
    LINK_PLAYER_HANDLER_STATE: action, u8;
    PLAYER_HANDLER_TIMER: action_step, u8;
    LINK_AUXILIARY_STATE: recoil, u8;
    LINK_INCAPACITATED_TIMER: knocked_back_for, u8;
    LINK_RECOILMODE_TIMER: recoil_bounces, u8;
    LINK_ACTUAL_VEL_Z_COPY: recoil_speed_z, u8;
    LINK_ACTUAL_VEL_Z_MIRROR: jump_speed_z, u8;
    LINK_ACTUAL_VEL_Z_COPY_MIRROR: jump_speed_z_first, u8;
    LINK_Z_COORD_MIRROR: jump_z, u16;
    LINK_DELAY_TIMER_SPIN_ATTACK: swing_delay, u8;
    LINK_SPIN_ATTACK_STEP_COUNTER: spin_step, u8;
    LINK_SWORD_DELAY_TIMER: sword_delay, u8;
    LINK_FORCE_HOLD_SWORD_UP: holds_sword_up, u8;
    LINK_VISIBILITY_STATUS: hidden, u8;
    COUNTDOWN_FOR_BLINK: blinks_for, u8;
    LINK_DISABLE_SPRITE_DAMAGE: untouchable, u8;
    LINK_GIVE_DAMAGE: damage, u8;
    LINK_ELECTROCUTE_ON_TOUCH: electrocuted, u8;
    LINK_IS_BUNNY: is_bunny, u8;
    LINK_IS_BUNNY_MIRROR: looks_like_bunny, u8;
    LINK_IS_TRANSFORMING: is_transforming, u8;
    LINK_BUNNY_TRANSFORM_TIMER: transforms_for, u8;
    LINK_TIMER_TEMPBUNNY: bunny_for, u16;
    LINK_NEED_FOR_POOF_FOR_TRANSFORM: wants_poof, u8;
    LINK_CAPE_MODE: wears_cape, u8;
    CAPE_DECREMENT_COUNTER: cape_cost_delay, u8;
    LINK_IS_IN_DEEP_WATER: in_deep_water, u8;
    LINK_MAYBE_SWIM_FASTER: swim_stroke, u8;
    LINK_SWIM_HARD_STROKE: swims_hard, u8;
    LINK_ON_CONVEYOR_BELT: on_conveyor_belt, u8;
    LINK_IS_RUNNING: is_running, u8;
    LINK_COUNTDOWN_FOR_DASH: dash_delay, u8;
    LINK_DASH_CTR: dash_count, u8;
    LINK_TIMER_PUSH_GET_TIRED: push_delay, u8;
    LINK_TIMER_JUMP_LEDGE: ledge_delay, u8;
    LINK_GRABBING_WALL: grabs_wall, u8;
    BITMASK_OF_DRAGSTATE: pushes, u8;
    LINK_PICKING_THROW_STATE: lift_state, u8;
    LINK_STATE_BITS: carries, u8;
    LINK_ITEM_IN_HAND: item_in_hand, u8;
    LINK_POSITION_MODE: item_pose, u8;
    LINK_VAR30D: item_step, u8;
    LINK_VAR30E: item_picture, u8;
    LINK_POSE_FOR_ITEM: receive_pose, u8;
    LINK_POSE_DURING_OPENING: bed_pose, u8;
    PLAYER_SLEEP_IN_BED_STATE: bed_state, u8;
    PLAYER_NEAR_PIT_STATE: pit_state, u8;
    FALL_FRAME_TIMER: fall_delay, u8;
    LINK_THIS_CONTROLS_SPRITE_CEL: fall_step, u8;
    FLAG_IS_LINK_IMMOBILIZED: is_held, u8;
    LINK_IS_ON_LOWER_LEVEL: layer, u8;
    LINK_IS_ON_LOWER_LEVEL_MIRROR: collision_layer, u8;
    PLAYER_ON_SOMARIA_PLATFORM: on_platform, u8;
    BUTTON_MASK_B_Y: tool_buttons, u8;
    BITFIELD_FOR_A_BUTTON: act_buttons, u8;
    BUTTON_B_FRAMES: sword_step, u8;
    PLAYER_CEL_Y_OFFSET: sword_y, i8;
    PLAYER_CEL_X_OFFSET: sword_x, i8;
    SET_WHEN_DAMAGING_ENEMIES: recoils_from_hit, u8;
    FORCE_MOVE_ANY_DIRECTION: forced_direction, u16;
    DOOR_EDGE: door_edge, u8;
    IS_STANDING_IN_DOORWAY: in_doorway, u8;
    FLAG_IS_ANCILLA_TO_PICK_UP: near_effect, u8;
    FLAG_IS_SPRITE_TO_PICK_UP: near_character, u8;
    ITEM_RECEIPT_METHOD: receipt_method, u8;
    LINK_RECEIVEITEM_INDEX: received_item, u8;
    SOME_ANIMATION_TIMER_STEPS: tool_step, u8;
    SOME_ANIMATION_TIMER: tool_timer, u8;
    STATE_FOR_SPIN_ATTACK: spell_frame, u8;
    STEP_COUNTER_FOR_SPIN_ATTACK: spell_step, u8;
    MEDALLION_STARTED: medallion_runs, u8;
    FLAG_FOR_BOOMERANG_IN_PLACE: boomerang_is_out, u8;
    SWORD_RAISED_POSE: raised_sword_pose, u8;
    RELATED_TO_HOOKSHOT: is_on_hookshot, u8;
    HOOKSHOT_EFFECT_INDEX: hookshot_effect, u8;
    DRAW_WATER_RIPPLES_OR_GRASS: wades_in, u8;
    TILE_COLL_FLAG: tile_layers, u8;
    MOVE_CHECK_FLAGS: move_checks, u8;
    COUNTDOWN_TIMER_FOR_STAIRCASES: stairs_delay, u8;
    CURRENT_ITEM_Y: item_in_use, u8;
    CURRENT_ITEM_ACTIVE: active_item, u8;
    LINK_PALETTE_BITS_OF_CEL: palette_bits, u16;
    LINK_X_COORD_PREV: previous_x, u16;
    LINK_Y_COORD_PREV: previous_y, u16;
    LINK_Y_COORD_SAFE_RETURN_LO: safe_y_low, u8;
    LINK_Y_COORD_SAFE_RETURN_HI: safe_y_high, u8;
    LINK_X_COORD_SAFE_RETURN_LO: safe_x_low, u8;
    LINK_X_COORD_SAFE_RETURN_HI: safe_x_high, u8;
    INDEX_OF_DASHING_SFX: dash_sound_step, u8;
    MOVING_AGAINST_DIAG_DEADLOCKED: stuck_on_slant, u8;
    GRAVESTONE_PUSH_TIMEOUT: grave_push_delay, u8;
    FLAG_CUSTOM_SPELL_ANIM_ACTIVE: casts_spell, u8;
    LINK_TILE_BELOW: tile_below, u8;
    RECOIL_START_Z: recoil_z, u8;
    SWIMMING_COUNTDOWN: swim_delay, u8;
    SWIM_ARM_FRAME: swim_arm_step, u8;
    LINK_TRIGGERED_BY_WHIRLPOOL_SPRITE: caught_by_whirlpool, u8;
    LINK_WANT_MAKE_NOISE_WHEN_DASHED: dash_makes_noise, u8;
    LINK_IS_NEAR_MOVEABLE_STATUE: near_statue, u8;
    LINK_SPIN_OFFSETS: spin_pose, u8;
    LIFT_BLOCKED: cannot_lift, u8;
    TILE_ACTION_INDEX: tile_action, u8;
    LINK_NEED_FOR_PULLFORRUPEES_SPRITE: pulls_character, u8;
    IS_ARCHER_OR_SHOVEL_GAME: plays_game, u8;
    LINK_PREVENT_FROM_MOVING: cannot_move, u8;
    DRAG_PLAYER_X: dragged_x, u16;
    DRAG_PLAYER_Y: dragged_y, u16;
    LINK_Y_COORD_ORIGINAL: landing_y, u16;
    LINK_X_COORD_COPY: slid_from_x, u16;
    LINK_Y_COORD_COPY: slid_from_y, u16;
    LINK_RECEIVEITEM_VAR1: receive_delay, u8;
    FALL_DIRECTION: drawn_into_pit, u8;
    FALLHOLE_VAR1: bumps, u8;
    FALLHOLE_VAR2: bump_step, u8;
    FLAG_IS_SPRITE_TO_PICK_UP_CACHED: lifted_character, u8;
    UNUSED_2: last_tile_action, u8;
    ARROW_MARK: arrow_mark, u8;
    EQ_SELECTED_ROD: rod, u8;
    RELATED_TO_MOVING_FLOOR_X: ride_start_x, u16;
    RELATED_TO_MOVING_FLOOR_Y: ride_start_y, u16;
    MEDALLION_MARK: medallion_mark, u8;
    EQ_DEBUG_VARIABLE: closed_menu_with, u8;
    LINK_DEBUG_VALUE_1: tool_mark, u8;
    LINK_DEBUG_VALUE_2: rod_is_out, u8;
    KEEP_DRAW_PRIORITY: keeps_priority, u8;
    VALUE_COMPUTED_FOR_PLAYER_CEL: pose_kind, u8;
    SECONDARY_WATER_GRASS_TIMER: splash_picture, u8;
    PRIMARY_WATER_GRASS_TIMER: splash_delay, u8;
    INTERACTING_WITH_LIFTABLE_TILE_X1: lift_kind, u8;
    INTERACTING_WITH_LIFTABLE_TILE_X1B: diagonal_lift_kind, u8;
    INTERACTING_WITH_LIFTABLE_TILE_X2: found_lift_kind, u8;
    PLAYER_UNK1: travels_by_map, u8;
    CHEATWALKTHROUGHWALLS: walks_through_walls, u8;
    BOOMERANG_TEMP_X: boomerang_goal_x, u16;
    BOOMERANG_TEMP_Y: boomerang_goal_y, u16;
    LINK_SOMETHING_WITH_HOOKSHOT: moves_grave, u8;
    FLUTE_COUNTDOWN: flute_delay, u8;
    HOOKSHOT_VAR1: hookshot_ledge_delay, u8;
    BIT9_OF_XCOORD: is_left_of_screen, u16;
    FLUTE_BIRD_INDOORS: bird_came_indoors, u8;
    ABOVE_CLIMBABLE: can_pray, u8;
    ABOUT_TO_JUMP_OFF_LEDGE: changes_layer, u8;
    HIT_FLASH_KIND: touched_character, u8;
    LINK_TRANSFER_VAR1: first_item_picture, u16;
    LINK_TRANSFER_VAR2: second_item_picture, u16;
}

/// Names that the frozen references from before this struct use.
#[cfg(test)]
mod old_names {
    use super::Hero;
    use crate::game::Game;

    pub struct PlayerRef<'a>(&'a Hero);

    impl Game<'_> {
        pub fn player(&self) -> PlayerRef<'_> {
            PlayerRef(self.hero())
        }
    }

    macro_rules! old_names {
        ($($get:ident, $set:ident: $field:ident, $kind:ty;)*) => {
            impl PlayerRef<'_> {
                $(pub fn $get(&self) -> $kind {
                    self.0.$field as $kind
                })*
            }
            impl Game<'_> {
                $(pub fn $set(&mut self, value: $kind) {
                    self.hero_mut().$field = value as _;
                })*
            }
        };
    }

    old_names! {
        x, set_player_x: x, u16;
        y, set_player_y: y, u16;
        subpixel_x, set_player_subpixel_x: fraction_x, u8;
        subpixel_y, set_player_subpixel_y: fraction_y, u8;
        actual_velocity_x, set_player_actual_velocity_x: speed_x, u8;
        actual_velocity_y, set_player_actual_velocity_y: speed_y, u8;
        velocity_x, set_player_velocity_x: step_x, u8;
        velocity_y, set_player_velocity_y: step_y, u8;
        action_state, set_player_action_state: action, u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fields::store::Stored;
    use crate::game::Game;

    #[test]
    fn every_byte_comes_back_and_has_its_own_place() {
        let mut hero = Hero::default();
        let all = || {
            let places = Hero::default().places().iter().enumerate();
            places.flat_map(|(place, of)| (0..of.length).map(move |offset| (place, offset)))
        };
        for (number, (place, offset)) in all().enumerate() {
            hero.set_byte(place, offset, (number as u8).wrapping_add(0xf5));
        }
        for (number, (place, offset)) in all().enumerate() {
            assert_eq!(hero.byte(place, offset), (number as u8).wrapping_add(0xf5));
        }
    }

    /// Values chosen so that a swapped pair or half shows.
    #[test]
    fn places_of_the_original_reach_the_right_fields() {
        use crate::game_state::GameState;
        use crate::z3_mapping::OriginalAccess;
        let mut state = GameState::default();
        let mut game = Game::new(&mut state);
        for (address, value) in [(0x20, 0xfffe), (0x22, 0x12cd), (0x24, 0x8000)] {
            game.write_u16(address, value);
        }
        let bytes = [
            (0x2a, 0x78),
            (0x2b, 0x56),
            (0x2f, 6),
            (0x30, 0xfe),
            (0x31, 2),
        ];
        let owned = [
            (0xf359, 4),
            (0xf35a, 3),
            (0xf36c, 160),
            (0xf36d, 152),
            (0xf36e, 128),
        ];
        for (address, value) in bytes.into_iter().chain(owned) {
            game.write_u8(address, value);
        }
        game.write_u8(0x5d, 0xff);
        game.write_u16(0xf360, 999);
        let hero = game.hero();
        assert_eq!((hero.y, hero.x, hero.z), (0xfffe, 0x12cd, 0x8000));
        assert_eq!((hero.fraction_y, hero.fraction_x), (0x78, 0x56));
        assert_eq!((hero.facing, hero.step_y, hero.step_x), (6, -2, 2));
        assert_eq!(hero.action, 0xff);
        let pack = game.pack();
        assert_eq!((pack.sword, pack.shield, pack.money), (4, 3, 999));
        assert_eq!((pack.max_health, pack.health, pack.magic), (160, 152, 128));
    }
}
