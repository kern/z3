//! Runs the scripts that replay all recordings, with stand-ins for the build
//! and the comparison: every chapter is played once, whatever fails.

use std::io::Write;
use std::ops::RangeInclusive;
use std::process::{Command, Output, Stdio};

use crate::source::{Report, Result, Tree, ensure, number, parts};

const BUILD: &str = "cargo build -q --release -p z3-verify --bin verify";
const REPLAY: &str = "test-full-replay.sh";
const AUDIO: [&str; 2] = [
    "test-full-audio-replay.sh",
    "test-full-passive-audio-replay.sh",
];
/// A program that does nothing, in the place of the one that was built, and
/// another that somebody asks for. Neither runs: their names are printed.
const BUILT: &str = "/usr/bin/true";
const ASKED: &str = "/usr/bin/false";
const CHAPTERS: RangeInclusive<i64> = 1..=13;

/// How a script is started.
#[derive(Clone, Copy, Default)]
struct Start<'a> {
    jobs: Option<&'a str>,
    /// The first and last chapter, if not all.
    chapters: &'a [&'a str],
    failing: Option<&'a str>,
    executable: Option<&'a str>,
}

/// What a script printed.
struct Done {
    code: Option<i32>,
    text: String,
    errors: String,
}

impl Done {
    fn chapters(&self) -> Result<Vec<i64>> {
        let all = parts(&self.text, r"(?m)^chapter:(\d+)");
        all.into_iter().map(number).collect()
    }

    fn sorted_chapters(&self) -> Result<Vec<i64>> {
        let mut all = self.chapters()?;
        all.sort_unstable();
        Ok(all)
    }

    fn builds(&self) -> usize {
        self.text.lines().filter(|line| *line == "build").count()
    }

    /// Whether every chapter ran with the program that was asked for, or else
    /// with the one that was built for this.
    fn chose(&self, executable: Option<&str>) -> bool {
        let used = parts(&self.text, r"executable:(\S+)");
        let wanted = executable.unwrap_or(BUILT);
        self.builds() == usize::from(executable.is_none())
            && !used.is_empty()
            && used.iter().all(|used| *used == wanted)
    }
}

struct Runner<'a> {
    tree: &'a Tree,
    script: String,
}

impl<'a> Runner<'a> {
    /// A script whose build and comparison only say that they ran.
    fn new(tree: &'a Tree, name: &str) -> Result<Self> {
        let counter = if name == REPLAY { "current" } else { "chapter" };
        let script = tree.read(&format!("scripts/{name}"))?;
        let compare = format!(r#""$executable" full-replay "$oracle" "$assets" "${counter}""#);
        for seam in [BUILD, &compare] {
            ensure!(
                script.matches(seam).count() == 1,
                "{name} has another form: {seam}"
            );
        }
        let says = format!(
            r#"/bin/sh -c 'printf "chapter:%s executable:%s audio:%s passive:%s legacy:%s\n" "$1" "$2" "${{Z3_VERIFY_AUDIO_ONLY-}}" "${{Z3_VERIFY_PASSIVE_AUDIO_STATE-}}" "${{Z3_VERIFY_AUDIO_STATE-}}"; test "$1" -ne "${{Z3_TEST_FAIL_CHAPTER:-0}}"' verifier "${counter}" "$executable""#
        );
        let script = script
            .replace(BUILD, r#"printf "build\n""#)
            .replacen(
                "executable=target/release/verify",
                &format!("executable={BUILT}"),
                1,
            )
            .replace(&compare, &says);
        Ok(Self { tree, script })
    }

    fn run(&self, start: Start<'_>) -> Result<Done> {
        let mut command = Command::new("sh");
        command
            .args(["-s", "--"])
            .args(start.chapters)
            .current_dir(&self.tree.root);
        for (name, value) in [
            ("Z3_REPLAY_JOBS", start.jobs),
            ("Z3_TEST_FAIL_CHAPTER", start.failing),
            ("Z3_REPLAY_EXECUTABLE", start.executable),
            ("STREAM_ORACLE", Some(BUILT)),
            // Any file will do: nothing reads it.
            ("ZELDA3_ASSETS", Some("Cargo.toml")),
            ("Z3_VERIFY_AUDIO_ONLY", None),
            ("Z3_VERIFY_PASSIVE_AUDIO_STATE", None),
            ("Z3_VERIFY_AUDIO_STATE", Some("1")),
        ] {
            match value {
                Some(value) => command.env(name, value),
                None => command.env_remove(name),
            };
        }
        let run = || -> std::io::Result<Output> {
            let pipe = Stdio::piped;
            let mut child = command
                .stdin(pipe())
                .stdout(pipe())
                .stderr(pipe())
                .spawn()?;
            let mut input = child.stdin.take().expect("it reads the script");
            // A script that ends early does not read all of itself.
            let _ = input.write_all(self.script.as_bytes());
            drop(input);
            child.wait_with_output()
        };
        let output = { run }().map_err(|error| format!("sh: {error}"))?;
        Ok(Done {
            code: output.status.code(),
            text: String::from_utf8_lossy(&output.stdout).into_owned(),
            errors: String::from_utf8_lossy(&output.stderr).into_owned(),
        })
    }
}

pub fn check(tree: &Tree, report: &mut Report) -> Result {
    replay(tree)?;
    for name in AUDIO {
        audio(tree, name)?;
    }
    report.say("replay runners: standalone/prebuilt choice, all modes, serial/parallel coverage, invalid overrides and worker waits pass");
    Ok(())
}

fn replay(tree: &Tree) -> Result {
    type Coverage = (
        Option<&'static str>,
        &'static [&'static str],
        RangeInclusive<i64>,
    );
    const COVERAGE: [Coverage; 6] = [
        (None, &[], CHAPTERS),
        (Some("3"), &[], CHAPTERS),
        (Some("13"), &[], CHAPTERS),
        (Some("3"), &["8", "11"], 8..=11),
        (Some("13"), &["2", "4"], 2..=4),
        (Some("13"), &["6", "6"], 6..=6),
    ];
    const WRONG: [(&str, &[&str]); 7] = [
        ("0", &[]),
        ("14", &[]),
        ("no", &[]),
        ("3", &["8", "2"]),
        ("3", &["0", "13"]),
        ("3", &["1", "14"]),
        ("3", &["1", "2", "3"]),
    ];
    /// With three at once, a failure in the first three lets those finish and
    /// starts no more of that part.
    const AFTER_FAILURE: [i64; 11] = [1, 2, 5, 6, 7, 8, 9, 10, 11, 12, 13];
    let runner = Runner::new(tree, REPLAY)?;
    for executable in [None, Some(ASKED)] {
        for (jobs, chapters, expected) in COVERAGE {
            let done = runner.run(Start {
                jobs,
                chapters,
                executable,
                ..Start::default()
            })?;
            let played = done.sorted_chapters()?;
            ensure!(
                done.code == Some(0) && played.iter().copied().eq(expected),
                "coverage jobs={jobs:?} args={chapters:?}: {played:?}, {}",
                done.errors
            );
            ensure!(done.chose(executable), "wrong build or verifier chosen");
        }
        let failing = Start {
            jobs: Some("3"),
            failing: Some("2"),
            executable,
            ..Start::default()
        };
        let done = runner.run(failing)?;
        let played = done.sorted_chapters()?;
        ensure!(
            done.code == Some(1) && played == AFTER_FAILURE,
            "failed worker hidden/abandoned: {played:?}, {}",
            done.errors
        );
    }
    for (jobs, chapters) in WRONG {
        let done = runner.run(Start {
            jobs: Some(jobs),
            chapters,
            ..Start::default()
        })?;
        ensure!(
            done.code == Some(2) && done.text.is_empty(),
            "invalid input accepted {jobs} {chapters:?}"
        );
    }
    refuses_missing(&runner, REPLAY)
}

fn refuses_missing(runner: &Runner<'_>, name: &str) -> Result {
    for executable in ["", "/missing/prebuilt-verifier"] {
        let start = Start {
            jobs: Some("1"),
            executable: Some(executable),
            ..Start::default()
        };
        let done = runner.run(start)?;
        ensure!(
            done.code == Some(1) && done.text.is_empty(),
            "bad override built/launched {name}"
        );
    }
    Ok(())
}

fn audio(tree: &Tree, name: &str) -> Result {
    let runner = Runner::new(tree, name)?;
    refuses_missing(&runner, name)?;
    for executable in [None, Some(ASKED)] {
        let done = runner.run(Start {
            executable,
            ..Start::default()
        })?;
        ensure!(
            done.code == Some(0),
            "audio sweep failed {name}: {}",
            done.errors
        );
        ensure!(
            done.chapters()?.into_iter().eq(CHAPTERS),
            "audio coverage changed"
        );
        ensure!(
            done.chose(executable),
            "audio build choice changed or override ignored"
        );
        let passive = if name.contains("passive") { "1" } else { "" };
        let modes = format!("audio:1 passive:{passive} legacy:1");
        let mut chapters = done
            .text
            .lines()
            .filter(|line| line.starts_with("chapter:"));
        ensure!(
            chapters.all(|line| line.ends_with(&modes)),
            "audio modes changed"
        );
    }
    Ok(())
}
