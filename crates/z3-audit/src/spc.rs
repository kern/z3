//! The sound program's memory and tables against those in C. A mistake that
//! both directions of a copy share would pass a round trip, but not this.

use crate::source::{
    Report, Result, Tree, bare, digest, ensure, notices, number, part, regex, rows, swap,
    without_comments,
};

/// Name, address and how many bytes.
type Row = (String, i64, i64);

pub fn mapping(tree: &Tree, report: &mut Report) -> Result {
    const CHANNELS: i64 = 8;
    let c = tree.read("c/src/spc_player.c")?;
    let rust = tree.read("crates/z3-synth/src/spc_player/ram_mapping.rs")?;
    let channel = c_rows(&c, "kChannel_Maps", "Channel", false)?;
    let player = c_rows(&c, "kSpcPlayer_Maps", "SpcPlayer", true)?;
    for (name, expected, own) in [
        ("channel", &channel, rust_rows(&rust, "channel_mapping")?),
        ("player", &player, rust_rows(&rust, "player_mapping")?),
    ] {
        let rows = 0..expected.len().max(own.len());
        if let Some(row) = { rows }.find(|&row| expected.get(row) != own.get(row)) {
            let (c, rust) = (expected.get(row), own.get(row));
            return Err(format!("{name} mapping row {row}: C={c:?}, Rust={rust:?}"));
        }
    }
    let bytes = |rows: &[Row]| rows.iter().map(|row| row.2).sum::<i64>();
    report.say(format!(
        "SPC mapping matches C: {} channel fields × {CHANNELS}, {} player fields, {} RAM bytes",
        channel.len(),
        player.len(),
        bytes(&channel) * CHANNELS + bytes(&player)
    ));
    Ok(())
}

fn c_rows(source: &str, table: &str, owner: &str, sized: bool) -> Result<Vec<Row>> {
    /// A field of two bytes, where the table does not say how large it is.
    const WIDE: i64 = 0x8000;
    let body = part(
        source,
        &format!(r"(?s)static const \w+ {table}\[\] = \{{(.*?)\}};"),
    )
    .ok_or_else(|| format!("missing C table {table}"))?;
    let size = if sized { r",\s*(\d+)" } else { "" };
    let row = regex(&format!(
        r"\{{offsetof\({owner},\s*(\w+)\),\s*(0x[0-9a-fA-F]+){size}\}}"
    ));
    let read = |found: regex::Captures<'_>| {
        let address = number(&found[2])?;
        let (address, width) = match found.get(3) {
            Some(size) => (address, number(size.as_str())?),
            None => (address & !WIDE & 0xffff, 1 + i64::from(address & WIDE != 0)),
        };
        let name = found[1].strip_prefix('_').unwrap_or(&found[1]);
        Ok((name.to_lowercase(), address, width))
    };
    let all: Vec<Row> = row.captures_iter(body).map(read).collect::<Result<_>>()?;
    ensure!(
        all.len() == body.matches("offsetof(").count(),
        "unparsed entries in C table {table}"
    );
    Ok(all)
}

fn rust_rows(source: &str, schema: &str) -> Result<Vec<Row>> {
    let body = part(source, &format!(r"(?s){schema}! \{{(.*?)\n\}}"))
        .ok_or_else(|| format!("missing Rust schema {schema}"))?;
    let row = regex(
        r"^\s*(\w+):\s*(u8|u16|PhraseCursor|PatternCursor|PatternAddress|SfxCursor|SfxPosition|\[u8;\s*4\])\s*=>\s*(0x[0-9a-f]+);\s*$",
    );
    let read = |line| {
        let found = row
            .captures(line)
            .ok_or_else(|| format!("unparsed Rust schema row {line:?}"))?;
        let width = match &found[2] {
            "u8" => 1,
            array if array.starts_with('[') => 4,
            _ => 2,
        };
        Ok((found[1].to_string(), number(&found[3])?, width))
    };
    rows(body).map(read).collect()
}

/// Tables in C and in Rust, and how long they are.
const TABLES: [(&str, &str, usize); 6] = [
    ("kEffectByteLength", "EFFECT_BYTE_LENGTH", 27),
    ("kVolumeTable", "PAN_CURVE", 22),
    ("kBaseNoteFreqs", "BASE_NOTE_FREQS", 13),
    ("kEchoFirParameters", "FIR", 32),
    ("kNoteVol", "NOTE_VOLUME", 16),
    ("kNoteGateOffPct", "NOTE_GATE", 8),
];

pub fn data(tree: &Tree, report: &mut Report) -> Result {
    let of = |path: &str| tree.read(&format!("crates/z3-synth/src/{path}"));
    let sources = [tree.read("c/src/spc_player.c")?, of("spc_player/data.rs")?];
    notices(
        "SPC data",
        &sources,
        same_tables,
        &[
            (0, &swap("kVolumeTable[22]", "kVolumeTable[21]")),
            (1, &swap("PAN_CURVE: [u8; 22]", "PAN_CURVE: [u8; 21]")),
            (1, &swap("2143, 2270", "2144, 2270")),
        ],
    )?;
    report.say("SPC data: all six static arrays match unchanged C; drift probes rejected");

    // The reference for broken uploads is the function of dc325d5, and must not
    // call the one under test.
    const DIGEST: &str = "199923db7c73432dbe19cd6366bd9de2b4c3a28fe2bda02a944eea43b4b6dae4";
    let frozen = of("spc_player/upload_baseline_tests.rs")?;
    let body = part(&frozen, r"(?s)(    fn frozen_upload\([^;{]+\{.*?\n    \})")
        .ok_or("missing frozen upload function")?;
    ensure!(
        !regex(r"UploadBlocks|next_block|\.apply\(").is_match(body),
        "frozen upload imports production decoder"
    );
    ensure!(
        digest(&bare(body)) == DIGEST,
        "frozen upload differs from independently reviewed dc325d5"
    );
    report.say("SPC malformed-upload reference matches independently audited dc325d5 function");

    // Only the owners of the tables and cursors read the memory itself.
    for path in ["spc_player.rs", "spc_player/sfx.rs"] {
        let source = of(path)?;
        let production = source
            .split("#[cfg(test)]\nmod tests")
            .next()
            .unwrap_or_default();
        ensure!(
            !regex(r"self\.ram\s*\[|\bread16\s*\(").is_match(production),
            "raw SPC table access reintroduced in {path}"
        );
    }
    ensure!(
        sources[1].contains("ram: &'a [u8; 65536]"),
        "SPC data owner must borrow canonical RAM"
    );
    report.say("SPC interpreter callers use live data/cursor owners, without direct RAM indexing");
    Ok(())
}

fn same_tables([c, rust]: &[String; 2]) -> Result {
    for (original, own, count) in TABLES {
        let missing = || format!("missing static array {original}/{own}");
        let c_table = regex(&format!(
            r"(?s)static\s+const\s+\w+\s+{original}\[(\d*)\]\s*=\s*\{{(.*?)\}};"
        ));
        let found = c_table.captures(c).ok_or_else(missing)?;
        let rust_table = format!(r"(?s)const\s+{own}:\s*\[\w+;\s*{count}\]\s*=\s*\[(.*?)\];");
        let rust_body = part(rust, &rust_table).ok_or_else(missing)?;
        ensure!(
            found[1].is_empty() || found[1].parse() == Ok(count),
            "C static dimension differs {original}"
        );
        let expected = numbers(&found[2])?;
        ensure!(
            expected.len() == count && expected == numbers(rust_body)?,
            "static array differs {own}"
        );
    }
    Ok(())
}

fn numbers(body: &str) -> Result<Vec<i64>> {
    let body = without_comments(body);
    let words = body
        .split(',')
        .map(str::trim)
        .filter(|word| !word.is_empty());
    words.map(number).collect()
}
