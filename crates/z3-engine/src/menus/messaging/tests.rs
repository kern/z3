use super::*;
use crate::game_state::GameState;
struct Rt;
impl MessagingRuntime for Rt {}
fn fixture(f: impl FnOnce(&mut Messaging<'_, '_, '_, '_, Rt>)) {
    let mut bytes = GameState::default();
    let mut save_file = [0; 0x2000];
    let messages: [&[u8]; 9] = [&[], &[], &[], &[], &[], &[], b"A", b"B", b"C"];
    let dict: [&[u8]; 1] = [b"HI"];
    let assets = MessagingAssets {
        dialogue_flags: 0,
        dictionary: &dict,
        messages: &messages,
        font_tiles: &[],
        font_widths: &[],
        light_overworld_tilemap: &[],
        dungeon_map_floor_layout: &[],
        dungeon_map_info: &[],
    };
    let mut game = Game::new(&mut bytes);
    let mut rt = Rt;
    let mut m = Messaging {
        game: &mut game,
        save_file: &mut save_file,
        assets: &assets,
        runtime: &mut rt,
    };
    f(&mut m)
}
#[test]
fn decoding_matches_us_and_eu_layouts() {
    assert_eq!(
        decode_command(0, b'A', 0),
        DecodedCommand::new(b'A', CMD_LETTER, false)
    );
    assert_eq!(
        decode_command(0, 0x6b, 2),
        DecodedCommand::new(2, CMD_WINDOW, true)
    );
    assert_eq!(
        decode_command(1, 0x80, 0),
        DecodedCommand::new(0, CMD_SCROLL, false)
    );
    assert_eq!(
        decode_command(1, 0x87, 0x3c),
        DecodedCommand::new(12, CMD_SPEED, true)
    );
}
#[test]
fn line_layout_builds_exact_border_packet() {
    fixture(|m| {
        m.game.dialogue_mut().box_corner = 0x6125;
        m.draw_border_initialize();
        assert_eq!(m.draw_border_row(0, 0), 26);
        assert_eq!(m.game.edits().word(0), 0x2561);
        assert_eq!(m.game.edits().word(4), 0x28f3);
        assert_eq!(m.game.edits().word(50), 0x68f3);
        assert_eq!(m.game.edits().word(52), 0xffff);
    });
}
#[test]
fn three_way_choice_wraps_and_reloads_message() {
    fixture(|m| {
        m.game.dialogue_mut().choice = 0;
        m.game.buttons_mut().pressed = 8;
        m.choose_three();
        assert_eq!(m.game.dialogue().choice, 2);
        assert_eq!(m.game.dialogue().number, 8);
        assert_eq!(m.game.picture_store().text()[..2], *b"C\x7f");
        assert_eq!(m.game.sounds().effect_b, 32);
    });
}
#[test]
fn vwf_composites_both_bitplanes_and_carries_to_next_tile() {
    let mut bytes = GameState::default();
    let mut save_file = [0; 0x2000];
    let messages: [&[u8]; 1] = [&[]];
    let dict: [&[u8]; 0] = [];
    let mut font = [0u8; 0x900];
    // Character zero uses glyph rows 0 and 16. Set both planes in the
    // first row, with an eight-pixel width beginning seven pixels in.
    font[0] = 0x80;
    font[1] = 0x80;
    font[16 * 16] = 0x80;
    let widths = [8u8];
    let assets = MessagingAssets {
        dialogue_flags: 0,
        dictionary: &dict,
        messages: &messages,
        font_tiles: &font,
        font_widths: &widths,
        light_overworld_tilemap: &[],
        dungeon_map_floor_layout: &[],
        dungeon_map_info: &[],
    };
    let mut game = Game::new(&mut bytes);
    game.dialogue_mut().letter_ends[0] = 7;
    let mut rt = Rt;
    let mut m = Messaging {
        game: &mut game,
        save_file: &mut save_file,
        assets: &assets,
        runtime: &mut rt,
    };
    m.vwf_render_single(0);
    assert_eq!(m.game.picture_store().prepared[0], 1);
    assert_eq!(m.game.picture_store().prepared[1], 1);
    assert_eq!(m.game.dialogue().letter_ends[1], 15);
    assert_eq!(m.game.picture_store().prepared[0x150], 1);
}

#[test]
fn save_game_writes_mirrors_and_subtractive_checksum() {
    fixture(|m| {
        m.save_file[0x1ffe] = 2;
        m.game.history_mut().rooms[0] = 1;
        m.game.history_mut().rooms[1] = 2;
        m.save_game_file();
        assert_eq!(&m.save_file[..4], &[1, 0, 2, 0]);
        assert_eq!(&m.save_file[0xf00..0xf04], &[1, 0, 2, 0]);
        assert_eq!(m.game.history().checksum, 0x5a57);
        assert_eq!(
            u16::from_le_bytes([m.save_file[0x4fe], m.save_file[0x4ff]]),
            0x5a57
        );
    });
}
#[test]
fn dungeon_room_quadrants_preserve_hidden_door_rules() {
    assert_eq!(
        Messaging::<Rt>::dungeon_room_quadrants(0, 0xf, false),
        [0xb61, 0x5361, 0x8b61, 0x8b62]
    );
    assert_eq!(
        Messaging::<Rt>::dungeon_room_quadrants(0, 0, false),
        [0xb00; 4]
    );
    assert_eq!(
        Messaging::<Rt>::dungeon_room_quadrants(0, 0, true),
        [0xf61, 0x4f61, 0x8f61, 0x8f62]
    );
}

#[test]
fn dungeon_floor_backdrop_emits_terminated_canvas_packet() {
    fixture(|m| {
        m.game.room_mut().dungeon = 0;
        m.dungeon_map_draw_floors_backdrop();
        let offset = usize::from(m.game.edits().length());
        assert_eq!(m.game.edits().queue()[offset], 0xff);
        assert_eq!(m.game.menu().map_step, 1);
        assert_eq!(m.game.display().pending_map_stripes, 1);
    });
}

#[test]
fn desert_iris_width_uses_the_exact_c_lookup_curves() {
    fixture(|m| {
        at::put_low(0x26, &mut m.game.window_mut().radius);
        at::put_low(1, &mut m.game.window_mut().row);
        at::put_low(0, &mut m.game.window_mut().phase);
        assert_eq!(m.prayer_calculate_iris_shape_line(), (0xff, 37));
        at::put_low(1, &mut m.game.window_mut().phase);
        assert_eq!(m.prayer_calculate_iris_shape_line(), (0xff, 74));
        at::put_low(0x26, &mut m.game.window_mut().row);
        at::put_low(0, &mut m.game.window_mut().phase);
        assert_eq!(m.prayer_calculate_iris_shape_line(), (0, 0));
    });
}

#[test]
fn save_menu_accepts_save_and_quit_like_the_c_state_machine() {
    fixture(|m| {
        m.game.scene_mut().step = 0;
        m.game.scene_mut().substep = 3;
        m.game.dialogue_mut().choice = 1;
        m.game.dialogue_mut().step = 0xff;
        m.module0e_0b_save_menu();
        assert_eq!(m.game.scene().module, 23);
        assert_eq!(m.game.scene().step, 1);
        assert_eq!(m.game.scene().substep, 0);
        assert_eq!(m.game.display().pending_map_stripes, 1);
        assert_eq!(m.game.sounds().ambient, 15);
    });
}
