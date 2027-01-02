//! Checks the sources themselves: what belongs where, what is paired with C,
//! and that the references the tests compare with are as they were.
//!
//! `audit` runs all checks side by side, and `audit NAME...` only some.

mod boundary;
mod constants;
mod controller;
mod fields;
mod garnish;
mod port;
mod receipt;
mod recording;
mod runners;
mod source;
mod spc;
mod sweeps;
mod swim;

use std::process::ExitCode;

use source::{Report, Result, Tree};

type Check = fn(&Tree, &mut Report) -> Result;

const CHECKS: [(&str, Check); 13] = [
    ("rust-port", port::check),
    ("quest-boundary", boundary::check),
    ("constants", constants::check),
    ("spc-mapping", spc::mapping),
    ("spc-data", spc::data),
    ("swim-state", swim::check),
    ("garnish-state", garnish::check),
    ("controller-state", controller::check),
    ("inventory-receipt", receipt::check),
    ("recording-abi", recording::abi),
    ("recorder-reference", recording::reference),
    ("replay-ranges", runners::check),
    ("recording-sweeps", sweeps::check),
];

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    if let Some((sweeps::STAND_IN, rest)) = words.split_first().map(|(word, rest)| (&**word, rest))
    {
        return sweeps::stand_in(rest);
    }
    let (options, names): (Vec<_>, Vec<_>) =
        words.into_iter().partition(|word| word.starts_with("--"));
    if let Some(name) = names
        .iter()
        .find(|name| CHECKS.iter().all(|check| check.0 != **name))
    {
        eprintln!("there is no check {name}; there are:");
        CHECKS.iter().for_each(|(name, _)| eprintln!("  {name}"));
        return ExitCode::FAILURE;
    }
    let tree = match Tree::find(options) {
        Ok(tree) => tree,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };
    let chosen = CHECKS
        .iter()
        .filter(|check| names.is_empty() || names.iter().any(|name| name == check.0));
    let done: Vec<_> = std::thread::scope(|scope| {
        let all: Vec<_> = chosen
            .map(|&(name, check)| {
                let tree = &tree;
                let run = move || {
                    let mut report = Report::default();
                    let result = check(tree, &mut report);
                    (report, result)
                };
                (name, scope.spawn(run))
            })
            .collect();
        let end = |(name, thread): (&'static str, std::thread::ScopedJoinHandle<'_, _>)| {
            (name, thread.join().expect("the check ends"))
        };
        all.into_iter().map(end).collect()
    });
    let mut code = ExitCode::SUCCESS;
    for (name, (report, result)) in done {
        report.lines.iter().for_each(|line| println!("{line}"));
        if let Err(error) = result {
            eprintln!("{error}");
            eprintln!("the check {name} failed");
            code = ExitCode::FAILURE;
        }
    }
    code
}
