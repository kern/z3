//! Which answers have been shown to matter, and which have not.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::sync::Mutex;

use crate::rule_probe::{Asked, Fault, Key, RULES};

#[derive(Clone, Debug)]
pub struct LeafRecord {
    pub name: String,
    pub value: String,
    pub special: bool,
    pub proven: bool,
    pub tries: u16,
}

/// What is known about every answer seen so far.
#[derive(Debug, Default)]
pub struct RuleTable {
    records: Mutex<BTreeMap<Key, Vec<LeafRecord>>>,
}

/// How often to try again to show that a value matters.
#[derive(Clone, Copy, Debug)]
pub struct Patience {
    pub special: u16,
    pub usual: u16,
}

impl RuleTable {
    /// Adds an answer and returns the faults worth trying now.
    pub fn plan(&self, asked: &Asked, patience: Patience) -> Vec<Fault> {
        let mut records = self.records.lock().unwrap();
        let record = records.entry(asked.key).or_insert_with(|| fresh(asked));
        let mut faults = Vec::new();
        for (leaf, record) in record.iter_mut().enumerate() {
            let limit = if record.special {
                patience.special
            } else {
                patience.usual
            };
            if !record.proven && record.tries < limit {
                // Most wrong versions show at once; the rest take turns.
                let way = usize::from(record.tries % 6);
                record.tries += 1;
                faults.push(Fault {
                    key: asked.key,
                    leaf,
                    way,
                });
            }
        }
        faults
    }

    /// Whether nothing is left to try for this answer.
    #[must_use]
    pub fn is_settled(&self, key: Key, patience: Patience) -> bool {
        let records = self.records.lock().unwrap();
        records.get(&key).is_some_and(|record| {
            record.iter().all(|leaf| {
                let limit = if leaf.special {
                    patience.special
                } else {
                    patience.usual
                };
                leaf.proven || leaf.tries >= limit
            })
        })
    }

    pub fn prove(&self, fault: Fault) {
        let mut records = self.records.lock().unwrap();
        if let Some(record) = records.get_mut(&fault.key) {
            record[fault.leaf].proven = true;
        }
    }

    #[must_use]
    pub fn is_proven(&self, fault: Fault) -> bool {
        let records = self.records.lock().unwrap();
        records
            .get(&fault.key)
            .is_some_and(|record| record[fault.leaf].proven)
    }

    /// Notes that C gives the same value.
    pub fn confirm(&self, key: Key, name: &str) {
        let mut records = self.records.lock().unwrap();
        let record = records.get_mut(&key).into_iter().flatten();
        for leaf in record.filter(|leaf| leaf.name == name) {
            leaf.proven = true;
        }
    }

    /// Forgets how often each value was tried.
    pub fn renew(&self) {
        let mut records = self.records.lock().unwrap();
        for leaf in records.values_mut().flatten() {
            leaf.tries = 0;
        }
    }

    /// Adds answers that should be seen, without trying them.
    pub fn require(&self, asked: &Asked) {
        let mut records = self.records.lock().unwrap();
        records.entry(asked.key).or_insert_with(|| fresh(asked));
    }

    #[must_use]
    pub fn records(&self) -> BTreeMap<Key, Vec<LeafRecord>> {
        self.records.lock().unwrap().clone()
    }

    /// One line per value, to carry on from later.
    #[must_use]
    pub fn to_text(&self) -> String {
        let mut text = String::new();
        for (key, record) in self.records() {
            let [a, b, c] = key.arguments;
            for leaf in record {
                let LeafRecord {
                    name,
                    value,
                    special,
                    proven,
                    ..
                } = leaf;
                let rule = RULES[usize::from(key.rule)];
                let answer = key.answer;
                writeln!(
                    text,
                    "{rule}\t{a}\t{b}\t{c}\t{answer}\t{name}\t{value}\t{special}\t{proven}"
                )
                .unwrap();
            }
        }
        text
    }

    /// Reads [`Self::to_text`]. Lines about rules that are gone are skipped.
    #[must_use]
    pub fn from_text(text: &str) -> Self {
        let mut records = BTreeMap::<Key, Vec<LeafRecord>>::new();
        for line in text.lines() {
            let parts: Vec<_> = line.split('\t').collect();
            let [rule, a, b, c, answer, name, value, special, proven] = parts[..] else {
                continue;
            };
            let Some(rule) = RULES.iter().position(|known| *known == rule) else {
                continue;
            };
            let key = Key {
                rule: rule as u16,
                arguments: [a, b, c].map(|number| number.parse().unwrap()),
                answer: answer.parse().unwrap(),
            };
            records.entry(key).or_default().push(LeafRecord {
                name: name.into(),
                value: value.into(),
                special: special == "true",
                proven: proven == "true",
                tries: 0,
            });
        }
        Self {
            records: Mutex::new(records),
        }
    }
}

fn fresh(asked: &Asked) -> Vec<LeafRecord> {
    let leaves = asked.leaves.iter();
    leaves
        .map(|leaf| LeafRecord {
            name: leaf.name.clone(),
            value: leaf.value.clone(),
            special: leaf.special,
            proven: false,
            tries: 0,
        })
        .collect()
}
