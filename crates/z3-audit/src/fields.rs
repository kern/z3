//! Puts the original's addresses in the place of field names, so that the
//! checks can compare them with `c/src/variables.h`. The table of places is
//! the only one that pairs the two.

use std::collections::HashMap;

use crate::source::{Result, Tree, number, regex};

const PLACES: &str = "crates/z3-verify/src/mapping/places.rs";

#[derive(Debug)]
pub struct Fields(HashMap<String, i64>);

impl Fields {
    pub fn read(tree: &Tree) -> Result<Self> {
        let source = tree.read(PLACES)?;
        let row = regex(r"(?m)^\s+(\w+) = (0x[0-9a-f]+), 0x[0-9a-f]+;");
        let pair = |found: regex::Captures<'_>| Ok((found[1].to_string(), number(&found[2])?));
        row.captures_iter(&source)
            .map(pair)
            .collect::<Result<_>>()
            .map(Self)
    }

    pub fn address(&self, name: &str) -> Result<i64> {
        let address = self.0.get(name).copied();
        address.ok_or_else(|| format!("{name} has no place in {PLACES}"))
    }

    pub fn resolve(&self, source: &str) -> Result<String> {
        let name = regex(r"\bat::([A-Z]\w*)(?:\.at\((0x[0-9a-fA-F]+)\)| \+ (0x[0-9a-fA-F]+))?");
        let mut resolved = String::new();
        let mut from = 0;
        for found in name.captures_iter(source) {
            let whole = found.get(0).expect("a match");
            let more = found.get(2).or(found.get(3));
            let more = more.map_or(Ok(0), |more| number(more.as_str()))?;
            resolved += &source[from..whole.start()];
            resolved += &format!("{:#x}", self.address(&found[1])? + more);
            from = whole.end();
        }
        Ok(resolved + &source[from..])
    }
}
