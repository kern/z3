//! What the hero gets, and where it is counted, against the tables in C.

use std::collections::{HashMap, HashSet};

use crate::fields::Fields;
use crate::source::{
    Report, Result, Tree, bare, block, digest, ensure, notices, number, part, parts, regex, rows,
    swap, swap_pattern, without_comments,
};

const TABLES: [&str; 8] = [
    "ITEM_TARGETS",
    "ITEM_VALUES",
    "BOTTLE_LIST",
    "POTION_LIST",
    "RECEIVE_ITEM_TAB1",
    "RECEIVE_ITEM_TAB2",
    "RECEIVE_ITEM_TAB3",
    "RECEIVE_ITEM_GFX",
];
const FUNCTIONS: [&str; 2] = ["item_receipt_give_bottled_item", "ancilla_add_item_receipt"];

/// How many things there are to get, and how many places for them in the engine.
const ITEMS: usize = 76;
const TARGETS: usize = 37;
/// The quest keeps these itself: mushroom, pearl, crystals and pendants.
const STORY: [i64; 4] = [0xf344, 0xf357, 0xf37a, 0xf374];

pub fn check(tree: &Tree, report: &mut Report) -> Result {
    frozen(tree)?;
    report.say(
        "Frozen receipt: all eight tables and two functions match independently audited 412aa43 reference",
    );
    let schema = tree.read("crates/z3-engine/src/hero/inventory_receipt/target_schema.rs")?;
    let sources = [
        tree.read("c/src/misc.c")?,
        Fields::read(tree)?.resolve(&schema)?,
        tree.read("crates/z3-engine/src/hero/inventory_receipt.rs")?,
    ];
    notices(
        "Receipts",
        &sources,
        compare,
        &[
            (
                0,
                &swap(
                    "kMemoryLocationToGiveItemTo[76]",
                    "kMemoryLocationToGiveItemTo[75]",
                ),
            ),
            (1, &swap("Sword => 0xf359", "Sword => 0xf358")),
            (1, &swap("initial_value: 1,", "initial_value: 2,")),
            (
                1,
                &swap_pattern(
                    r"ReceiptSpec\s*\{\s*target:\s*InventoryTarget::Sword,\s*initial_value:\s*1,\s*\},",
                    "",
                ),
            ),
            (2, &swap("0x2e, 0x2f, 0x30, 0xff", "0x2e, 0x2f, 0x30, 0xfe")),
        ],
    )?;
    report.say("Receipt targets: all 76 ordered C grants, 37 live identities, 7 story items and bottle/potion mappings match; drift probes rejected");
    Ok(())
}

/// The tables and functions of 412aa43, which the tests compare with.
fn frozen(tree: &Tree) -> Result {
    const DIGEST: &str = "88b3eedce55e99b77a630dcc04311c83f056d75193554cdd5ad2fc9facb4956a";
    let source = tree.read("crates/z3-verify/src/engine_tests/receipt_frozen.rs")?;
    ensure!(
        !regex("inventory_receipt|ReceiptItem|ReceiptTarget|BottleSlots").is_match(&source),
        "receipt reference must not use the production target domain"
    );
    ensure!(
        parts(&source, r"(?m)^(?:pub )?const (\w+)") == TABLES,
        "frozen receipt constant set/order changed"
    );
    ensure!(
        parts(&source, r"(?m)^(?:pub )?fn (\w+)") == FUNCTIONS,
        "frozen receipt function set/order changed"
    );
    let start = |kind: &str, name: &str| {
        let found = regex(&format!(r"(?m)^(?:pub )?{kind} {name}\b")).find(&source);
        found
            .map(|found| found.start())
            .ok_or_else(|| format!("missing frozen {kind} {name}"))
    };
    let mut blocks = String::new();
    for name in TABLES {
        let rest = &source[start("const", name)?..];
        let end = rest
            .find('=')
            .and_then(|equals| Some(equals + rest[equals..].find(';')?));
        let end = end.ok_or_else(|| format!("unclosed frozen {name}"))?;
        blocks += &bare(&rest[..=end]);
    }
    for name in FUNCTIONS {
        blocks += &bare(block(&source, start("fn", name)?, name)?);
    }
    ensure!(
        digest(&blocks) == DIGEST,
        "frozen receipt differs from independently audited 412aa43 reference"
    );
    Ok(())
}

fn c_array(source: &str, kind: &str, name: &str, count: usize) -> Result<Vec<i64>> {
    let form = format!(r"(?s)(?:static\s+)?const\s+{kind}\s+{name}\[{count}\]\s*=\s*\{{(.*?)\}};");
    let body = part(source, &form).ok_or_else(|| format!("missing C array {name}"))?;
    let body = without_comments(body);
    let all = body
        .split(',')
        .map(str::trim)
        .filter(|word| !word.is_empty());
    let all: Vec<_> = all.map(number).collect::<Result<_>>()?;
    ensure!(all.len() == count, "C array length changed {name}");
    Ok(all)
}

fn compare([c, schema, domain]: &[String; 3]) -> Result {
    let addresses = c_array(c, "uint16", "kMemoryLocationToGiveItemTo", ITEMS)?;
    let values = c_array(c, "int8", "kValueToGiveItemTo", ITEMS)?;
    let body =
        part(schema, r"(?s)\btarget_fields!\s*\{(.*?)\}").ok_or("missing Rust target schema")?;
    let row = regex(r"^\s*(\w+)\s*=>\s*(0x[0-9a-fA-F]+);\s*$");
    let mut targets = Vec::new();
    for line in rows(body) {
        let found = row
            .captures(line)
            .ok_or_else(|| format!("unparsed Rust target {line:?}"))?;
        targets.push((found[1].to_string(), number(&found[2])?));
    }
    let places: HashMap<_, _> = targets.iter().cloned().collect();
    ensure!(places.len() == targets.len(), "duplicate Rust target names");
    ensure!(
        targets.len() == TARGETS,
        "receipt target domain cardinality changed"
    );
    let mut seen = HashSet::from(STORY);
    let distinct = addresses.iter().filter(|address| seen.insert(**address));
    ensure!(
        targets.iter().map(|target| &target.1).eq(distinct),
        "Rust target addresses/order differ from distinct original C targets"
    );

    let form = format!(r"(?s)const RECEIPTS:\s*\[ReceiptSpec;\s*{ITEMS}\]\s*=\s*\[(.*?)\n\];");
    let body = without_comments(part(schema, &form).ok_or("missing ordered receipt schema")?);
    let receipt = regex(
        r"ReceiptSpec\s*\{\s*target:\s*InventoryTarget::(\w+),\s*initial_value:\s*(-?\d+),\s*\}",
    );
    let rest = receipt.replace_all(&body, "");
    ensure!(
        rest.chars()
            .all(|letter| letter == ',' || letter.is_ascii_whitespace()),
        "unparsed ordered receipt rows"
    );
    let receipts: Vec<_> = receipt.captures_iter(&body).collect();
    ensure!(receipts.len() == ITEMS, "receipt row count changed");
    for (found, expected) in receipts.iter().zip(addresses.iter().zip(&values)) {
        let own = match &found[1] {
            "Story" => None,
            name => Some((
                places
                    .get(name)
                    .ok_or_else(|| format!("there is no target {name}"))?,
                number(&found[2])?,
            )),
        };
        let expected = (!STORY.contains(expected.0)).then_some((expected.0, *expected.1));
        ensure!(
            own == expected,
            "ordered receipt target/initial values differ from C"
        );
    }
    for (own, original, count) in [
        ("BOTTLE_ITEMS", "kBottleList", 7),
        ("POTION_ITEMS", "kPotionList", 5),
    ] {
        let form = format!(r"const {own}:\s*\[u8;\s*{count}\]\s*=\s*\[([^\]]*)\];");
        let body = part(domain, &form).ok_or_else(|| format!("missing Rust {own}"))?;
        let items: Vec<_> = body
            .split(',')
            .map(|word| number(word.trim()))
            .collect::<Result<_>>()?;
        ensure!(
            items == c_array(c, "uint8", original, count)?,
            "bottle/potion mapping differs {own}"
        );
    }
    Ok(())
}
