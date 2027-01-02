//! The places of the unseen controllers, and the names that the largest
//! creatures have for them, against those in C.

use crate::fields::Fields;
use crate::source::{
    Report, Result, Tree, bare, block, digest, ensure, notices, number, part, parts, regex, rows,
    swap,
};

const CONTROLLERS: [(&str, &str); 10] = [
    ("kind", "overlord_type"),
    ("x_low", "overlord_x_lo"),
    ("x_high", "overlord_x_hi"),
    ("y_low", "overlord_y_lo"),
    ("y_high", "overlord_y_hi"),
    ("scratch_a", "overlord_gen1"),
    ("timer", "overlord_gen2"),
    ("scratch_c", "overlord_gen3"),
    ("floor", "overlord_floor"),
    ("spawned_area", "overlord_spawned_in_area"),
];
/// The one of two bytes, and its place among the others.
const SOURCE_PLACE: &str = "overlord_offset_sprite_pos";
const SOURCE_PLACE_AT: usize = 9;

/// A name, and the C array and index that it stands for.
type Names = &'static [(&'static str, &'static str, i64)];

const INDEXED: Names = &[
    ("orbit_x_low", "overlord_x_hi", 0),
    ("orbit_x_high", "overlord_y_hi", 0),
    ("orbit_y_low", "overlord_gen2", 0),
    ("orbit_y_high", "overlord_floor", 0),
    ("arrghi_x_low", "overlord_x_lo", 0),
    ("arrghi_x_high", "overlord_y_lo", 0),
    ("arrghi_y_low", "overlord_gen1", 0),
    ("arrghi_y_high", "overlord_gen3", 0),
    ("helmasaur_leg_frame", "overlord_x_lo", 0),
    ("helmasaur_tail_x", "overlord_x_lo", 5),
    ("helmasaur_tail_y", "overlord_y_lo", 5),
    ("trinexx_control", "overlord_x_lo", 0),
];
const BYTES: Names = &[
    ("orbit_phase_low", "overlord_x_lo", 0),
    ("orbit_phase_high", "overlord_x_lo", 1),
    ("orbit_radius", "overlord_x_lo", 2),
    ("orbit_count", "overlord_x_lo", 3),
    ("orbit_speed", "overlord_x_lo", 4),
    ("helmasaur_animation_clock", "overlord_x_lo", 4),
    ("helmasaur_phase_low", "overlord_gen1", 5),
    ("helmasaur_turn", "overlord_gen1", 6),
    ("helmasaur_radius", "overlord_gen1", 7),
    ("helmasaur_swing_state", "overlord_gen2", 0),
    ("helmasaur_velocity_low", "overlord_gen2", 1),
    ("helmasaur_velocity_high", "overlord_gen2", 2),
    ("helmasaur_next_tail", "overlord_gen2", 3),
    ("trinexx_target_x_low", "overlord_x_lo", 0),
    ("trinexx_target_y_low", "overlord_x_lo", 1),
    ("trinexx_bend", "overlord_x_lo", 2),
    ("trinexx_direction", "overlord_x_lo", 3),
    ("trinexx_clock", "overlord_x_lo", 4),
    ("trinexx_delay", "overlord_x_lo", 5),
    ("trinexx_startup_delay", "overlord_x_lo", 6),
    ("trinexx_tail_phase_low", "overlord_x_lo", 7),
    ("trinexx_ready", "overlord_x_hi", 0),
];
const WORDS: Names = &[
    ("orbit_phase", "overlord_x_lo", 0),
    ("helmasaur_phase", "overlord_gen1", 5),
    ("helmasaur_velocity", "overlord_gen2", 1),
    ("trinexx_tail_phase", "overlord_x_lo", 7),
];

pub fn check(tree: &Tree, report: &mut Report) -> Result {
    let fields = Fields::read(tree)?;
    // The engine owns the controllers; the original quest names the rest, from
    // the start of the area that it may lay out.
    let engine =
        fields.resolve(&tree.read("crates/z3-engine/src/characters/overlord_state.rs")?)?;
    let area = fields.address("CONTROLLER_SCRATCH")?;
    let boss = tree.read("crates/z3-game/src/boss_state.rs")?;
    let boss = regex("=> (0x[0-9a-fA-F]+);").replace_all(&boss, |found: &regex::Captures<'_>| {
        format!("=> {:#x};", area + number(&found[1]).unwrap_or_default())
    });
    let sources = [
        tree.read("c/src/variables.h")?,
        tree.read("c/src/overlord.c")?,
        tree.read("c/src/sprite.c")?,
        tree.read("c/src/sprite_main.c")?,
        [&*engine, &*boss].join("\n"),
    ];
    notices(
        "Controllers",
        &sources,
        compare,
        &[
            (
                0,
                &swap("overlord_type ((uint8*", "overlord_type ((uint16*"),
            ),
            (4, &swap("(whole kind) = 0xb00;", "(whole kind) = 0xb01;")),
            (4, &swap("(low x) =", "(low y) =")),
            (4, &swap("SLOT_COUNT: usize = 8", "SLOT_COUNT: usize = 16")),
            (
                4,
                &swap(
                    "0xb48.unbounded() + self.index * 2",
                    "0xb48.unbounded() + self.index * 1",
                ),
            ),
            (
                4,
                &swap(
                    "set_boss_helmasaur_phase => 0xb2d",
                    "set_boss_helmasaur_phase => 0xb2e",
                ),
            ),
            (4, &swap("20 | 24", "20 | 23")),
        ],
    )?;
    report.say("Controller/boss schemas: 10 controller lanes, source words, 38 live boss aliases and nominal C traversal/room predicates match; drift probes rejected");
    frozen(tree)?;
    report.say("Four frozen boss helpers and five constants match independently audited dc325d5");
    Ok(())
}

fn c_address(variables: &str, name: &str, kind: &str) -> Result<i64> {
    let row = format!(r"(?m)^#define {name} \(\({kind}\*\)\(g_ram\+(0x[0-9a-fA-F]+)\)\)\s*$");
    number(part(variables, &row).ok_or_else(|| format!("missing/wrong-width C alias {name}"))?)
}

/// Compares a table of fields with the names and addresses it has to have.
fn schema(
    source: &str,
    table: &str,
    expected: &[(&str, i64)],
    prefix: &str,
    in_halves: bool,
) -> Result {
    let body = part(source, &format!(r"(?ms)^{table}!\s*\{{(.*?)\n\}}"))
        .ok_or_else(|| format!("missing schema {table}"))?;
    let row = regex(
        r"^\s*(\w+),\s*(\w+),\s*(\w+),\s*(\w+)\s*=>\s*(?:(\(\w+ \w+\)) =\s*)?(0x[0-9a-fA-F]+);\s*$",
    );
    let half = regex(r"^([xy])_(low|high)$");
    let mut own = Vec::new();
    for line in rows(body) {
        let found = row
            .captures(line)
            .ok_or_else(|| format!("unparsed schema row {line:?}"))?;
        let name = &found[1];
        ensure!(
            found[2] == format!("set_{name}")
                && found[3] == format!("{prefix}_{name}")
                && found[4] == format!("set_{prefix}_{name}"),
            "schema forwarding changed {name}"
        );
        let wanted = in_halves.then(|| match half.captures(name) {
            Some(half) => format!("({} {})", &half[2], &half[1]),
            None => format!("(whole {name})"),
        });
        ensure!(
            found.get(5).map(|part| part.as_str()) == wanted.as_deref(),
            "schema part changed {name}"
        );
        own.push((name.to_string(), number(&found[6])?));
    }
    ensure!(
        own.iter()
            .map(|row| &*row.0)
            .eq(expected.iter().map(|row| row.0)),
        "schema field set/order changed {table}"
    );
    ensure!(
        own.iter()
            .map(|row| row.1)
            .eq(expected.iter().map(|row| row.1)),
        "schema address differs {table}"
    );
    Ok(())
}

fn compare([variables, overlord, sprite, boss, rust]: &[String; 5]) -> Result {
    let mut names = CONTROLLERS.map(|(_, name)| name).to_vec();
    names.insert(SOURCE_PLACE_AT, SOURCE_PLACE);
    ensure!(
        parts(variables, r"(?m)^#define (overlord_\w+) \(\(uint\d+\*") == names,
        "closed C controller alias set changed"
    );
    let addresses = |names: &[(&'static str, &str, i64)]| -> Result<Vec<_>> {
        let address = |&(own, name, index): &(&'static str, &str, i64)| {
            Ok((own, c_address(variables, name, "uint8")? + index))
        };
        names.iter().map(address).collect()
    };
    let lanes = CONTROLLERS.map(|(own, name)| (own, name, 0));
    schema(
        rust,
        "controller_fields",
        &addresses(&lanes)?,
        "controller",
        true,
    )?;
    for (table, names) in [
        ("boss_indexed_fields", INDEXED),
        ("boss_byte_fields", BYTES),
        ("boss_word_fields", WORDS),
    ] {
        schema(rust, table, &addresses(names)?, "boss", false)?;
    }
    for (_, name, index) in WORDS {
        let word = format!("WORD({name}[{index}])");
        ensure!(
            overlord.contains(&word) || boss.contains(&word),
            "missing original word alias {name}[{index}]"
        );
    }
    let address = format!("{:#x}", c_address(variables, SOURCE_PLACE, "uint16")?);
    let words = regex(r"[gs]et_u16\((0x[0-9a-fA-F]+)\.unbounded\(\) \+ self\.index \* (\d+)");
    let words: Vec<_> = words.captures_iter(rust).collect();
    let is_own = |found: &regex::Captures<'_>| found[1] == address && &found[2] == "2";
    // It is read and written.
    ensure!(
        words.len() == 2 && words.iter().all(is_own),
        "controller source-position address/word stride changed"
    );
    let bound = part(
        overlord,
        r"(?s)void Overlord_ExecuteAll\(\).*?for \(int i = (\d+); i >= 0; i--\)",
    );
    let slots = part(rust, r"pub const SLOT_COUNT: usize = (\d+);");
    let same = bound.zip(slots).is_some_and(|(bound, slots)| {
        matches!((number(bound), number(slots)), (Ok(bound), Ok(slots)) if bound + 1 == slots)
    });
    ensure!(same, "controller nominal traversal count changed");
    let room = part(
        sprite,
        r"(?s)(bool Sprite_CheckIfOverlordsClear\(\).*?\n\})",
    );
    ensure!(
        room.is_some_and(
            |room| room.contains("overlord_type[i] == 0x14 || overlord_type[i] == 0x18")
        ),
        "original room-clear predicate changed"
    );
    ensure!(
        rust.contains("!matches!(self.slot(i).kind(), 20 | 24)"),
        "Rust room-clear predicate changed"
    );
    Ok(())
}

/// The functions of dc325d5, which the tests compare with.
fn frozen(tree: &Tree) -> Result {
    const DIGEST: &str = "4f58eb7f3e25a6bf1bd825a1e00613d3a02c3bae24cf4d459693c8e46a99328e";
    const NAMES: [&str; 4] = [
        "helmasaur_king_initialize",
        "helmasaur_king_reinitialize",
        "helmasaur_king_swing_tail",
        "trinexx_wag_tail",
    ];
    const CONSTANTS: [(&str, i64); 5] = [
        ("OVERLORD_X_LO", 0xb08),
        ("OVERLORD_GEN1", 0xb28),
        ("OVERLORD_GEN2", 0xb30),
        ("FRAME_COUNTER", 0x1a),
        ("SOUND_EFFECT_2", 0x12f),
    ];
    let source = tree.read("crates/z3-game/src/overlord_tests/frozen_boss.rs")?;
    ensure!(
        parts(&source, r"pub fn (\w+)\(") == NAMES,
        "frozen boss helper set/order changed"
    );
    ensure!(
        !regex("boss_workspace|boss_helmasaur|boss_trinexx|controller_mut").is_match(&source),
        "frozen boss imports new workspace"
    );
    let mut blocks = String::new();
    for name in NAMES {
        let start = source
            .find(&format!("pub fn {name}("))
            .ok_or_else(|| format!("missing frozen helper {name}"))?;
        blocks += &bare(block(&source, start, name)?);
    }
    ensure!(
        digest(&blocks) == DIGEST,
        "frozen boss helpers differ from independently audited dc325d5"
    );
    let constants = regex(r"(?m)^const (\w+):\s*usize\s*=\s*(0x[0-9a-fA-F]+);");
    let constants = constants.captures_iter(&source);
    let constants = constants.map(|found| (found[1].to_string(), number(&found[2])));
    ensure!(
        constants.eq(CONSTANTS.map(|(name, address)| (name.to_string(), Ok(address)))),
        "frozen boss reference constants changed"
    );
    Ok(())
}
