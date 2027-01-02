//! The places of the swimming state against those in C, and the methods that
//! the tests of swimming compare with.

use std::collections::BTreeMap;

use crate::fields::Fields;
use crate::source::{
    Report, Result, Tree, bare, block, digest, ensure, notices, number, part, parts, regex, rows,
    swap, swap_pattern,
};

const FIELDS: [(&str, &str); 6] = [
    ("acceleration_latch", "swimcoll_var1"),
    ("hold_timer", "swimcoll_var3"),
    ("acceleration_mode", "swimcoll_var5"),
    ("speed", "swimcoll_var7"),
    ("speed_limit", "swimcoll_var9"),
    ("direction_selector", "swimcoll_var11"),
];

/// The methods in the reference.
const FROZEN: [&str; 12] = [
    "link_flag_max_accels",
    "link_set_ice_max_accel",
    "link_set_momentum",
    "link_set_the_max_accel",
    "link_handle_swim_accels",
    "handle_swim_stroke_and_subpixels",
    "link_reset_swimming_state",
    "reset_all_acceleration",
    "player_something_with_velocity_tired_or_swim",
    "save_safe_return_coordinates",
    "link_handle_velocity_and_sand_drag",
    "link_apply_moving_floor_velocity",
];

pub fn check(tree: &Tree, report: &mut Report) -> Result {
    let own = tree.read("crates/z3-engine/src/hero/swim_state.rs")?;
    let sources = [
        tree.read("c/src/variables.h")?,
        Fields::read(tree)?.resolve(&own)?,
    ];
    let add = |source: &str| format!("{source}\n#define swimcoll_var13 ((uint16*)(g_ram+0x340))\n");
    notices(
        "Swimming",
        &sources,
        compare,
        &[
            (
                0,
                &swap("swimcoll_var1 ((uint16*", "swimcoll_var1 ((uint8*"),
            ),
            (0, &swap("g_ram+0x32F", "g_ram+0x330")),
            (0, &add),
            (
                1,
                &swap_pattern(
                    r"(?i)acceleration_latch,([^\n]*=>\s*)0x32f",
                    "acceleration_latch,${1} 0x330",
                ),
            ),
            (1, &swap_pattern(r"(?m)^\s*hold_timer,[^\n]*\n", "")),
        ],
    )?;
    report.say(
        "Swimming schema matches all six original C uint16 pointer aliases; drift probes rejected",
    );
    frozen(tree)?;
    report.say("Frozen swimming methods match independently audited 2dc8f79 reference");
    Ok(())
}

/// Each name once, with its address.
fn once(
    rows: Vec<(String, i64)>,
    names: [&str; FIELDS.len()],
    changed: &str,
) -> Result<BTreeMap<String, i64>> {
    let count = rows.len();
    let all: BTreeMap<_, _> = rows.into_iter().collect();
    let same = count == names.len() && names.iter().all(|name| all.contains_key(*name));
    ensure!(same, "{changed} changed or duplicated");
    Ok(all)
}

fn compare([c, rust]: &[String; 2]) -> Result {
    let (any, alias) = (
        regex(r"^#define swimcoll_var\d+\b"),
        regex(r"^#define (swimcoll_var\d+) \(\(uint16\*\)\(g_ram\+(0x[0-9a-fA-F]+)\)\)\s*$"),
    );
    let mut originals = Vec::new();
    for line in c.lines().filter(|line| any.is_match(line)) {
        let found = alias
            .captures(line)
            .ok_or_else(|| format!("unparsed C swimming alias: {line:?}"))?;
        originals.push((found[1].to_string(), number(&found[2])?));
    }
    let originals = once(originals, FIELDS.map(|field| field.1), "C swimming aliases")?;
    let body = part(rust, r"(?s)\bfields!\s*\{(.*?)\}").ok_or("missing Rust swimming schema")?;
    let row = regex(r"^\s*(\w+),\s*(\w+),\s*(\w+)\s*=>\s*(0x[0-9a-fA-F]+);\s*$");
    let mut own = Vec::new();
    for line in rows(body) {
        let found = row
            .captures(line)
            .ok_or_else(|| format!("unparsed Rust swimming row: {line:?}"))?;
        own.push((found[1].to_string(), number(&found[4])?));
    }
    let own = once(own, FIELDS.map(|field| field.0), "Rust swimming fields")?;
    for (field, name) in FIELDS {
        let (expected, address) = (originals[name], own[field]);
        ensure!(
            address == expected,
            "{field}: C={expected:x}, Rust={address:x}"
        );
    }
    Ok(())
}

/// The methods of 2dc8f79, which the tests compare with.
fn frozen(tree: &Tree) -> Result {
    const DIGEST: &str = "41fde8d33e453128f1c6ba4f76986cb5da6185f48fff50c951d31cc23b84a7f3";
    let source = tree.read("crates/z3-verify/src/engine_tests/swim_state_frozen.rs")?;
    ensure!(
        parts(&source, r"(?m)^    (?:pub )?fn (\w+)") == FROZEN,
        "frozen swimming method set/order changed"
    );
    let mut methods = String::new();
    for name in FROZEN {
        let start = regex(&format!(r"(?m)^    (?:pub )?fn {name}\b"));
        let start = start
            .find(&source)
            .ok_or_else(|| format!("missing frozen method {name}"))?;
        methods += &bare(block(&source, start.start(), name)?);
    }
    ensure!(
        digest(&methods) == DIGEST,
        "frozen swimming methods differ from independently audited 2dc8f79 reference"
    );
    ensure!(
        !regex(r"(?s)use[^;]*SWIMMING_TAB2").is_match(&source),
        "frozen swimming table must not use the production constant"
    );
    ensure!(
        regex(r"const SWIMMING_TAB2:\s*\[u8;\s*2\]\s*=\s*\[32,\s*8\];").is_match(&source),
        "frozen swimming table changed"
    );
    Ok(())
}
