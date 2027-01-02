//! The places of small effects against those in C, and how many there are
//! against the loops of C.

use crate::fields::Fields;
use crate::source::{
    Report, Result, Tree, ensure, notices, number, part, parts, regex, rows, swap, swap_pattern,
};

const FIELDS: [(&str, &str); 14] = [
    ("kind", "garnish_type"),
    ("y_low", "garnish_y_lo"),
    ("x_low", "garnish_x_lo"),
    ("y_high", "garnish_y_hi"),
    ("x_high", "garnish_x_hi"),
    ("y_velocity", "garnish_y_vel"),
    ("x_velocity", "garnish_x_vel"),
    ("y_fraction", "garnish_y_subpixel"),
    ("x_fraction", "garnish_x_subpixel"),
    ("countdown", "garnish_countdown"),
    ("source_sprite", "garnish_sprite"),
    ("animation5", "garnish_anim_5"),
    ("floor", "garnish_floor"),
    ("cel_flags", "garnish_oam_flags"),
];
const SINGLE: [(&str, &str); 2] = [
    ("ACTIVE_MARKER", "garnish_active"),
    ("SHARED_OVERWRITE_CURSOR", "byte_7E0FF8"),
];

pub fn check(tree: &Tree, report: &mut Report) -> Result {
    let own = tree.read("crates/z3-engine/src/characters/garnish_state.rs")?;
    let sources = [
        tree.read("c/src/variables.h")?,
        tree.read("c/src/sprite.c")?,
        Fields::read(tree)?.resolve(&own)?,
    ];
    notices(
        "Garnish",
        &sources,
        compare,
        &[
            (0, &swap("garnish_type ((uint8*", "garnish_type ((uint16*")),
            (0, &swap("g_ram+0x1F800", "g_ram+0x1F801")),
            (
                0,
                &swap("garnish_active (*(uint8*", "garnish_active (*(uint16*"),
            ),
            (2, &swap_pattern(r"(?m)^\s*animation5,[^\n]*=>[^\n]*\n", "")),
            (
                2,
                &swap(
                    "ACTIVE_MARKER: Field = 0xfb4",
                    "ACTIVE_MARKER: Field = 0xfb5",
                ),
            ),
            (2, &swap("SLOT_COUNT: usize = 30", "SLOT_COUNT: usize = 29")),
        ],
    )?;
    report.say(
        "Garnish: all fourteen byte fields, shared scalars and C traversal bounds match; drift probes rejected",
    );
    Ok(())
}

fn constant(source: &str, name: &str) -> Result<i64> {
    let row = format!(r"(?m)^pub const {name}:\s*(?:usize|Field)\s*=\s*(0x[0-9a-fA-F]+|\d+);$");
    number(part(source, &row).ok_or_else(|| format!("missing/unparsed Rust {name}"))?)
}

fn compare([variables, sprites, rust]: &[String; 3]) -> Result {
    ensure!(
        parts(variables, r"(?m)^#define (garnish_\w+) \(\(uint\d+\*")
            .into_iter()
            .eq(FIELDS.map(|field| field.1)),
        "C Garnish pointer-field set/order changed"
    );
    let body =
        part(rust, r"(?s)\bbyte_fields!\s*\{(.*?)\}").ok_or("missing Rust Garnish schema")?;
    let row = regex(r"^\s*(\w+),\s*(\w+)\s*=>\s*(0x[0-9a-fA-F]+);\s*$");
    let mut own = Vec::new();
    for line in rows(body) {
        let found = row
            .captures(line)
            .ok_or_else(|| format!("unparsed Garnish schema row {line:?}"))?;
        own.push((found[1].to_string(), number(&found[3])?));
    }
    ensure!(
        own.iter()
            .map(|row| &*row.0)
            .eq(FIELDS.map(|field| field.0)),
        "Garnish field set/order/duplicates changed"
    );
    for ((field, address), (_, name)) in own.iter().zip(FIELDS) {
        let row = format!(r"(?m)^#define {name} \(\(uint8\*\)\(g_ram\+(0x[0-9a-fA-F]+)\)\)\s*$");
        let original =
            part(variables, &row).ok_or_else(|| format!("missing/unparsed C byte alias {name}"))?;
        ensure!(
            *address == number(original)?,
            "Garnish address mismatch {field}"
        );
    }
    for (own, name) in SINGLE {
        let row = format!(r"(?m)^#define {name} \(\*\(uint8\*\)\(g_ram\+(0x[0-9a-fA-F]+)\)\)\s*$");
        let original =
            part(variables, &row).ok_or_else(|| format!("missing/unparsed C scalar {name}"))?;
        ensure!(
            constant(rust, own)? == number(original)?,
            "Garnish scalar mismatch {name}"
        );
    }
    let bounds = |half: &str| -> Result<(i64, i64)> {
        let form = format!(
            r"(?s)void Garnish_Execute{half}Slots\(\).*?for \(int i = (\d+); i >= (\d+); i--\)"
        );
        let found = regex(&form)
            .captures(sprites)
            .ok_or("unparsed C Garnish reverse traversals")?;
        Ok((number(&found[1])?, number(&found[2])?))
    };
    let (upper, lower) = (bounds("Upper")?, bounds("Lower")?);
    ensure!(
        lower.1 == 0 && upper.1 == lower.0 + 1,
        "C Garnish traversal partition changed"
    );
    ensure!(
        constant(rust, "SLOT_COUNT")? == upper.0 + 1,
        "Garnish nominal slot count mismatch"
    );
    ensure!(
        constant(rust, "LOWER_SLOT_COUNT")? == lower.0 + 1,
        "Garnish lower slot count mismatch"
    );
    Ok(())
}
