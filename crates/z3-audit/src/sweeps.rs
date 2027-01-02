//! Runs the script that plays all recordings in three ways at once, with
//! stand-ins for what it starts: it builds once, gives all three the same copy
//! of the program, waits for them and cleans up, whatever fails.
//!
//! This program is also each of the stand-ins, in processes of their own.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

use crate::source::{Report, Result, Tree, ensure};

/// The word that makes this program one of the stand-ins.
pub const STAND_IN: &str = "stand-in";

const ROLES: [(&str, &str); 3] = [
    ("normal", "scripts/test-full-replay.sh"),
    ("legacy", "scripts/test-full-audio-replay.sh"),
    ("passive", "scripts/test-full-passive-audio-replay.sh"),
];
/// What fails, or happens, in each run. `linux` has no signatures to check.
const CASES: [&str; 11] = [
    "none",
    "linux",
    "interrupt",
    "normal",
    "legacy",
    "passive",
    "build",
    "copy",
    "copy-partial",
    "signature-built",
    "signature-copy",
];
const BUILT: &str = "target/release/verify";
const CONTENT: &str = "immutable verifier";
const SNAPSHOTS: &str = "z3-replay-sweeps.";
/// An executable that nobody may use.
const POISON: &str = "/poison/ambient-verifier";
const FAILED: u8 = 7;
const PATIENCE: Duration = Duration::from_secs(3);

pub fn check(tree: &Tree, report: &mut Report) -> Result {
    let source = tree.read("scripts/test-recording-sweeps.sh")?;
    std::thread::scope(|scope| {
        let all = CASES.map(|case| {
            let source = &source;
            scope.spawn(move || {
                let folder = Folder::new(case)?;
                sweep(source, case, &folder.0)
            })
        });
        all.into_iter()
            .try_for_each(|case| case.join().expect("the sweep ends"))
    })?;
    report.say("recording sweeps: single immutable build, preflight failures, isolated concurrent modes, all waits and scoped cleanup pass");
    Ok(())
}

/// A folder for one run, which is gone afterwards.
struct Folder(PathBuf);

impl Folder {
    fn new(case: &str) -> Result<Self> {
        // The space is there to be quoted well.
        let name = format!("z3 sweep test {} {case}", std::process::id());
        let path = std::env::temp_dir().join(name);
        fs::create_dir(&path).map_err(|error| format!("{}: {error}", path.display()))?;
        Ok(Self(path))
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        // It lies among temporary files, and would only be left there.
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', r"'\''"))
}

fn read(folder: &Path, name: &str) -> Result<String> {
    fs::read_to_string(folder.join(name)).map_err(|error| format!("{name}: {error}"))
}

fn all_ready(folder: &Path) -> bool {
    ROLES
        .iter()
        .all(|(role, _)| folder.join(format!("{role}.ready")).exists())
}

fn wait_for(what: &str, is_so: impl Fn() -> bool) -> Result {
    const PAUSE: Duration = Duration::from_millis(5);
    let begun = Instant::now();
    while !is_so() {
        ensure!(begun.elapsed() < PATIENCE, "waited too long for {what}");
        sleep(PAUSE);
    }
    Ok(())
}

/// The script with stand-ins for everything that it starts.
fn with_stand_ins(source: &str, case: &str, folder: &Path) -> Result<String> {
    let own = std::env::current_exe().map_err(|error| error.to_string())?;
    let own = quoted(&own.to_string_lossy());
    let folder = quoted(&folder.to_string_lossy());
    let call = |name: &str| format!("{own} {STAND_IN} {name} {case} {folder}");
    let snapshot = r#""$snapshot_executable""#;
    let strict = "--verify --strict";
    let mut script = source.to_string();
    let mut places = vec![
        (
            "cargo build -q --release -p z3-verify --bin verify".to_string(),
            call("build"),
        ),
        (
            format!("codesign {strict} {BUILT}"),
            format!("{} {strict} {BUILT}", call("signature-built")),
        ),
        (
            format!("cp {BUILT} {snapshot}"),
            format!("{} {snapshot}", call("copy")),
        ),
        (
            format!("codesign {strict} {snapshot}"),
            format!("{} {strict} {snapshot}", call("signature-copy")),
        ),
    ];
    places.extend(ROLES.map(|(role, name)| (name.to_string(), call(role))));
    for (seam, stand_in) in places {
        ensure!(
            script.matches(&seam).count() == 1,
            "expected one seam: {seam}"
        );
        script = script.replace(&seam, &stand_in);
    }
    let system = if case == "linux" { "Linux" } else { "Darwin" };
    Ok(script.replace("$(uname -s)", system))
}

fn sweep(source: &str, case: &str, folder: &Path) -> Result {
    let broken = |error: std::io::Error| format!("sweep {case}: {error}");
    let child = Command::new("/bin/sh")
        .arg("-c")
        .arg(with_stand_ins(source, case, folder)?)
        .current_dir(folder)
        // None of these may reach the sweeps.
        .env("Z3_VERIFY_AUDIO_ONLY", "1")
        .env("Z3_VERIFY_AUDIO_STATE", "1")
        .env("Z3_VERIFY_PASSIVE_AUDIO_STATE", "1")
        .env("Z3_REPLAY_EXECUTABLE", POISON)
        .env("TMPDIR", folder)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(broken)?;
    let ready = if case == "interrupt" {
        let ready = wait_for("all three sweeps", || all_ready(folder));
        let process = child.id().to_string();
        Command::new("kill")
            .args(["-TERM", &process])
            .status()
            .map_err(broken)?;
        ready
    } else {
        Ok(())
    };
    let output = child.wait_with_output().map_err(broken)?;
    ready?;
    let said = [output.stdout, output.stderr].concat();
    let said = String::from_utf8_lossy(&said);
    ensure!(
        output.status.success() == matches!(case, "none" | "linux"),
        "sweep status {case}: {}\n{said}",
        output.status
    );
    let launched = matches!(
        case,
        "none" | "linux" | "interrupt" | "normal" | "legacy" | "passive"
    );
    let mut copies = Vec::new();
    for (role, _) in ROLES {
        ensure!(
            folder.join(format!("{role}.done")).exists() == launched,
            "child wait/abort {role}, {case}\n{said}"
        );
        if launched {
            copies.push(read(folder, &format!("{role}.ready"))?);
        }
    }
    copies.dedup();
    ensure!(copies.len() <= 1, "sweeps did not share one executable");
    ensure!(
        copies.iter().all(|copy| !Path::new(copy).exists()),
        "snapshot executable was not cleaned up"
    );
    let left = fs::read_dir(folder).map_err(broken)?.flatten();
    let mut left = left.map(|entry| entry.file_name().to_string_lossy().into_owned());
    ensure!(
        !left.any(|name| name.starts_with(SNAPSHOTS)),
        "snapshot directory was not cleaned up"
    );
    let builds = read(folder, "events")?
        .lines()
        .filter(|event| *event == "build")
        .count();
    ensure!(builds == 1, "more than one build");
    ensure!(
        case == "build" || folder.join(BUILT).exists(),
        "source executable was removed"
    );
    Ok(())
}

/// Does what one of the programs would that the script starts.
pub fn stand_in(words: &[String]) -> ExitCode {
    let [name, case, folder, rest @ ..] = words else {
        eprintln!("a stand-in needs a name, a case and a folder");
        return ExitCode::FAILURE;
    };
    let folder = Path::new(folder);
    let done = if ROLES.iter().any(|(role, _)| role == name) {
        play(name, case, folder)
    } else {
        prepare(name, case, folder, rest)
    };
    match done {
        Ok(code) => code,
        Err(error) => {
            eprintln!("{name}: {error}");
            ExitCode::FAILURE
        }
    }
}

fn prepare(name: &str, case: &str, folder: &Path, rest: &[String]) -> Result<ExitCode> {
    let broken = |error: std::io::Error| error.to_string();
    let events = OpenOptions::new()
        .append(true)
        .create(true)
        .open(folder.join("events"));
    writeln!(events.map_err(broken)?, "{name}").map_err(broken)?;
    if case == name {
        return Ok(ExitCode::from(FAILED));
    }
    match (name, rest) {
        ("build", []) => {
            fs::create_dir_all("target/release").map_err(broken)?;
            fs::write(BUILT, CONTENT).map_err(broken)?;
            let status = Command::new("chmod")
                .args(["755", BUILT])
                .status()
                .map_err(broken)?;
            ensure!(status.success(), "chmod failed");
        }
        ("copy", [target]) => {
            fs::copy(BUILT, target).map_err(broken)?;
            if case == "copy-partial" {
                return Ok(ExitCode::from(FAILED));
            }
        }
        ("signature-built" | "signature-copy", [verify, strict, target]) => {
            ensure!(
                verify == "--verify" && strict == "--strict",
                "bad signature arguments"
            );
            ensure!(
                Path::new(target).is_file(),
                "signature checked missing binary"
            );
        }
        _ => return Err(format!("unexpected arguments {rest:?}")),
    }
    Ok(ExitCode::SUCCESS)
}

fn play(role: &str, case: &str, folder: &Path) -> Result<ExitCode> {
    /// The normal sweep ends first. All are slow if they are interrupted.
    const SLOW: Duration = Duration::from_millis(50);
    const INTERRUPTED: Duration = Duration::from_millis(300);
    let broken = |error: std::io::Error| error.to_string();
    let variable = |name: &str| std::env::var(name).ok();
    let observes = (role == "legacy").then(|| "1".to_string());
    ensure!(
        variable("Z3_VERIFY_AUDIO_STATE") == observes,
        "incorrect legacy observer environment"
    );
    for name in ["Z3_VERIFY_PASSIVE_AUDIO_STATE", "Z3_VERIFY_AUDIO_ONLY"] {
        ensure!(variable(name).is_none(), "{name} leaked");
    }
    let expected: &[&str] = match case {
        "linux" => &["build", "copy"],
        _ => &["build", "signature-built", "copy", "signature-copy"],
    };
    ensure!(
        read(folder, "events")?.lines().eq(expected.iter().copied()),
        "worker launched before complete preflight"
    );
    let executable = variable("Z3_REPLAY_EXECUTABLE").ok_or("no executable was given")?;
    let own = format!("{}/{SNAPSHOTS}", folder.display());
    ensure!(
        executable.starts_with(&own),
        "worker did not get private snapshot"
    );
    let content = fs::read_to_string(&executable).map_err(broken)?;
    ensure!(content == CONTENT, "snapshot contents changed");
    let may_run = Command::new("test")
        .args(["-x", &executable])
        .status()
        .map_err(broken)?;
    ensure!(may_run.success(), "snapshot not executable");
    // The others read this once it is there, so it must be whole by then.
    let (new, ready) = (
        folder.join(format!("{role}.new")),
        folder.join(format!("{role}.ready")),
    );
    fs::write(&new, &executable).map_err(broken)?;
    fs::rename(new, ready).map_err(broken)?;
    wait_for("the other sweeps", || all_ready(folder))?;
    sleep(match (case, role) {
        ("interrupt", _) => INTERRUPTED,
        (_, "normal") => Duration::ZERO,
        _ => SLOW,
    });
    ensure!(
        Path::new(&executable).exists(),
        "snapshot removed before all children finished"
    );
    fs::write(folder.join(format!("{role}.done")), "").map_err(broken)?;
    Ok(if role == case {
        ExitCode::from(FAILED)
    } else {
        ExitCode::SUCCESS
    })
}
