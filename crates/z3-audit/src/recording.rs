//! What the tests of recordings compare with.

use crate::source::{Report, Result, Tree, bare, digest, ensure, part, regex};

/// The C recorder is private to `zelda_rtl.c`. The test harness calls the
/// original's functions with a declaration of its own, which has to have the
/// same fields, of the same types, in the same order.
pub fn abi(tree: &Tree, report: &mut Report) -> Result {
    let expected = declaration(&tree.read("c/src/zelda_rtl.c")?)?;
    for name in ["recorder_file_oracle.c", "recorder_replay_oracle.c"] {
        ensure!(
            declaration(&tree.read(&format!("c/oracle/{name}"))?)? == expected,
            "C recorder harness ABI declaration differs from original: {name}"
        );
    }
    notices_changes()?;
    report.say(
        "C recorder harness declaration matches original field types, names and order; drift probes passed",
    );
    Ok(())
}

fn declaration(source: &str) -> Result<String> {
    let body = part(
        source,
        r"(?s)typedef\s+struct\s+StateRecorder\s*\{(.*?)\}\s*StateRecorder\s*;",
    )
    .ok_or("missing StateRecorder declaration")?;
    Ok(bare(&regex(r"(?s)/\*.*?\*/").replace_all(body, "")))
}

fn notices_changes() -> Result {
    const FIELDS: &str = "uint16 last_inputs; uint32 total_frames;";
    let of = |fields: &str| {
        declaration(&format!(
            "typedef struct StateRecorder {{ {fields} }} StateRecorder;"
        ))
    };
    let own = of(FIELDS)?;
    ensure!(
        of(&FIELDS.replace("uint16 ", "uint16 /* retained */\n"))? == own,
        "comments or spaces count as a change"
    );
    for changed in [
        "uint32 last_inputs; uint32 total_frames;",
        "uint16 other_inputs; uint32 total_frames;",
        "uint32 total_frames; uint16 last_inputs;",
        "uint16 last_inputs;",
        "uint16 last_inputs; uint32 total_frames; uint8 extra;",
    ] {
        ensure!(
            of(changed)? != own,
            "a changed field is not noticed: {changed}"
        );
    }
    Ok(())
}

/// The recorder that reads broken recordings in the tests is that of 02d83bb,
/// apart from its name. It must not change with the one under test.
pub fn reference(tree: &Tree, report: &mut Report) -> Result {
    const DIGEST: &str = "5fe4c017df242b5052a8f25cf4650afc07a5cbf5c1e8b89d16a2af1a7ff89b88";
    let source = tree.read("crates/z3-verify/src/console/runtime/recorder/frozen.rs")?;
    let start = source
        .find("#[derive(Clone, Debug, Default, PartialEq, Eq)]")
        .ok_or("missing frozen recorder body")?;
    let body = source[start..]
        .replace("FrozenRecorder", "StateRecorder")
        .replace("pub(super)", "");
    ensure!(
        digest(&bare(&body)) == DIGEST,
        "frozen recorder differs from independently audited 02d83bb implementation"
    );
    report.say("Frozen recorder body matches independently audited 02d83bb reference");
    Ok(())
}
