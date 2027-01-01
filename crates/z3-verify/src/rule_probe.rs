//! Watches the rules of the original quest, and makes one answer wrong on
//! demand. A rule counts as checked when a frame that matches C stops matching
//! as soon as that one answer is wrong.

mod answer;

use crate::mapping::OriginalImage;
use std::any::Any;
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};

pub use answer::Answer;
pub use rules::{ARGUMENTS, KINDS, Probe, RULES, ask};
use z3_engine::characters::sprite_state::SpriteInitialProperties;
use z3_engine::characters::*;
use z3_engine::game_state::GameState;
use z3_engine::quest::*;
use z3_game::original_quest::OriginalQuest;

/// One answer: which rule was asked about what, and, if the rule looks at the
/// state, what it said.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Key {
    pub rule: u16,
    pub arguments: [i64; 3],
    pub answer: u64,
}

/// One wrong value.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Fault {
    pub key: Key,
    pub leaf: usize,
    pub way: usize,
}

#[derive(Clone, Debug)]
pub struct Leaf {
    pub name: String,
    pub value: String,
    /// Differs from what a quest without such a rule would answer.
    pub special: bool,
}

#[derive(Clone, Debug)]
pub struct Asked {
    pub key: Key,
    pub leaves: Vec<Leaf>,
}

#[derive(Default)]
struct State {
    watching: bool,
    settled: HashSet<Key>,
    asked: HashMap<Key, Asked>,
    /// The last question to each rule, settled or not.
    called: BTreeMap<u16, Key>,
    fault: Option<Fault>,
    fired: bool,
    wrong_answers: HashMap<Fault, Option<Box<dyn Any>>>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::default();
    static CRASH: RefCell<String> = RefCell::default();
}

/// Starts noting which rules are asked.
pub fn watch() {
    STATE.with_borrow_mut(|state| {
        state.watching = true;
        state.fault = None;
        state.asked.clear();
        state.called.clear();
    });
}

/// Everything asked since [`watch`] that is not settled.
pub fn stop_watching() -> Vec<Asked> {
    STATE.with_borrow_mut(|state| {
        state.watching = false;
        state.asked.drain().map(|(_, asked)| asked).collect()
    })
}

/// The last question to each rule that was asked since [`watch`].
#[must_use]
pub fn called() -> BTreeMap<u16, Key> {
    STATE.with_borrow(|state| state.called.clone())
}

/// Remembers why the game stopped, for [`last_crash`].
pub fn note_crash(why: String) {
    CRASH.with_borrow_mut(|crash| *crash = why);
}

#[must_use]
pub fn last_crash() -> String {
    CRASH.with_borrow(Clone::clone)
}

/// This answer need not be reported any more.
pub fn settle(key: Key) {
    STATE.with_borrow_mut(|state| state.settled.insert(key));
}

/// Runs something while one answer is wrong. Also tells whether it was asked.
pub fn with_fault<T>(fault: Fault, run: impl FnOnce() -> T) -> (T, bool) {
    STATE.with_borrow_mut(|state| {
        state.watching = false;
        state.fault = Some(fault);
        state.fired = false;
    });
    let result = run();
    let fired = STATE.with_borrow_mut(|state| {
        state.fault = None;
        state.fired
    });
    (result, fired)
}

pub fn clear_fault() {
    STATE.with_borrow_mut(|state| state.fault = None);
}

pub trait Argument: Copy {
    fn number(self) -> i64;
    fn from_number(number: i64) -> Self;
}
macro_rules! number_arguments {
    ($($kind:ty),*) => {$(impl Argument for $kind {
        fn number(self) -> i64 { self as i64 }
        fn from_number(number: i64) -> Self { number as $kind }
    })*};
}
number_arguments!(u8, u16, usize, i32);
impl Argument for bool {
    fn number(self) -> i64 {
        i64::from(self)
    }
    fn from_number(number: i64) -> Self {
        number != 0
    }
}
macro_rules! named_arguments {
    ($kind:ident: $($version:ident),*) => {impl Argument for $kind {
        fn number(self) -> i64 { self as i64 }
        fn from_number(number: i64) -> Self { [$($kind::$version),*][number as usize] }
    }};
}
named_arguments!(Moment: InFirstWorld, InOtherWorld, ChangingWorlds, PrizeWon, GameOver);
named_arguments!(Spell: Ether, Quake);
named_arguments!(SystemMessage: ChestGameUnpaid, ChestGameFinished, BigKeyNeeded, NoMagic, WetSign,
    PauseMenu, AfterDeathMenu, FollowerCannotEnter);

fn arguments(numbers: &[i64]) -> [i64; 3] {
    let mut arguments = [0; 3];
    arguments[..numbers.len()].copy_from_slice(numbers);
    arguments
}

fn digest(text: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    hasher.finish()
}

fn leaves<A: Answer>(answer: &A, blank: &A) -> Vec<Leaf> {
    let usual: HashSet<_> = (0..blank.count()).map(|i| blank.leaf(i)).collect();
    (0..answer.count())
        .map(|index| {
            let (name, value) = answer.leaf(index);
            let special = !usual.contains(&(name.clone(), value.clone()));
            Leaf {
                name,
                value,
                special,
            }
        })
        .collect()
}

/// Notes the answer, or spoils it.
fn pass<A: Answer + Clone + 'static>(key: Key, answer: A, blank: impl FnOnce() -> A) -> A {
    STATE.with_borrow_mut(|state| {
        if state.watching {
            state.called.insert(key.rule, key);
            if !state.settled.contains(&key) && !state.asked.contains_key(&key) {
                let leaves = leaves(&answer, &blank());
                state.asked.insert(key, Asked { key, leaves });
            }
            return answer;
        }
        let Some(fault) = state.fault.filter(|fault| fault.key == key) else {
            return answer;
        };
        let wrong = if A::STATIC {
            state
                .wrong_answers
                .entry(fault)
                .or_insert_with(|| Some(Box::new(answer.broken(fault.leaf, fault.way)?)))
                .as_ref()
                .and_then(|wrong| wrong.downcast_ref::<A>())
                .cloned()
        } else {
            answer.broken(fault.leaf, fault.way)
        };
        state.fired |= wrong.is_some();
        wrong.unwrap_or(answer)
    })
}

/// What an operation did to the state, as text.
#[must_use]
pub fn all_changes(before: &GameState, after: &GameState) -> String {
    let (before, after) = (before.to_image(), after.to_image());
    let changes = (0..before.len()).filter(|&at| before[at] != after[at]);
    changes
        .map(|at| format!("{at:x}={:02x} ", after[at]))
        .collect()
}

/// The same, shortened if there is much.
fn effect(before: &GameState, after: &GameState) -> String {
    let text = all_changes(before, after);
    if text.len() < 200 {
        return text;
    }
    format!("{} and more, {:x}", &text[..100], digest(&text))
}

/// Like [`pass`] for a rule that changes the state. Leaf 0 is the change.
fn act<A: Answer + Clone + 'static>(
    rule: u16,
    arguments: [i64; 3],
    memory: &mut GameState,
    run: impl Fn(&mut GameState) -> A,
    blank: impl FnOnce(&mut GameState) -> A,
) -> A {
    let interesting = STATE.with_borrow(|state| {
        state.watching
            || state
                .fault
                .is_some_and(|fault| fault.key.rule == rule && fault.key.arguments == arguments)
    });
    if !interesting {
        return run(memory);
    }
    let before = memory.clone();
    let answer = run(memory);
    let effect = effect(&before, memory);
    let key = Key {
        rule,
        arguments,
        answer: digest(&effect),
    };
    STATE.with_borrow_mut(|state| {
        if state.watching {
            state.called.insert(key.rule, key);
            if !state.settled.contains(&key) && !state.asked.contains_key(&key) {
                let mut all = vec![Leaf {
                    name: "effect".into(),
                    special: !effect.is_empty(),
                    value: effect,
                }];
                all.extend(leaves(&answer, &blank(&mut before.clone())));
                state.asked.insert(key, Asked { key, leaves: all });
            }
            return answer;
        }
        let Some(fault) = state.fault.filter(|fault| fault.key == key) else {
            return answer;
        };
        if fault.leaf == 0 {
            if fault.way == 0 {
                state.fired = true;
                *memory = before;
            }
            return answer;
        }
        let wrong = answer.broken(fault.leaf - 1, fault.way);
        state.fired |= wrong.is_some();
        wrong.unwrap_or(answer)
    })
}

macro_rules! rules {
    ($($kind:ident $name:ident($($argument:ident: $type:ty),*) -> $answer:ty;)*) => {
        #[allow(non_camel_case_types)]
        #[repr(u16)]
        enum Number { $($name),* }
        pub const RULES: &[&str] = &[$(stringify!($name)),*];
        /// Names of what each rule is asked about.
        pub const ARGUMENTS: &[&[&str]] = &[$(&[$(stringify!($argument)),*]),*];

        /// How each rule works: `pure`, `live` or `acts`.
        pub const KINDS: &[&str] = &[$(stringify!($kind)),*];

        /// The original quest under observation.
        #[derive(Clone, Copy, Debug)]
        pub struct Probe;

        impl Quest for Probe {
            fn name(&self) -> &'static str { OriginalQuest.name() }
            fn new_state(&self) -> Box<dyn QuestState> { OriginalQuest.new_state() }
            fn chapter_save(&self, chapter: usize) -> Option<&'static str> {
                OriginalQuest.chapter_save(chapter)
            }
            $(rules!(@method $kind $name($($argument: $type),*) -> $answer);)*
        }

        /// The answer to any rule, given its arguments as numbers.
        #[must_use]
        pub fn ask(rule: usize, numbers: [i64; 3], memory: &GameState) -> Asked {
            $(if rule == Number::$name as usize {
                #[allow(unused_mut, unused_variables)]
                let mut numbers = numbers.into_iter();
                $(let $argument = <$type>::from_number(numbers.next().unwrap());)*
                return rules!(@ask $kind $name, memory, ($($argument),*));
            })*
            unreachable!("no rule {rule}")
        }
    };
    (@method pure $name:ident($($argument:ident: $type:ty),*) -> $answer:ty) => {
        fn $name(&self $(, $argument: $type)*) -> $answer {
            let key = Key {
                rule: Number::$name as u16,
                arguments: arguments(&[$($argument.number()),*]),
                answer: 0,
            };
            pass(key, OriginalQuest.$name($($argument),*), || BlankQuest.$name($($argument),*))
        }
    };
    (@method live $name:ident($($argument:ident: $type:ty),*) -> $answer:ty) => {
        fn $name(&self, memory: &GameState $(, $argument: $type)*) -> $answer {
            let answer = OriginalQuest.$name(memory $(, $argument)*);
            let key = Key {
                rule: Number::$name as u16,
                arguments: arguments(&[$($argument.number()),*]),
                answer: digest(&format!("{answer:?}")),
            };
            pass(key, answer, || BlankQuest.$name(memory $(, $argument)*))
        }
    };
    (@method acts $name:ident($($argument:ident: $type:ty),*) -> $answer:ty) => {
        fn $name(&self, memory: &mut GameState $(, $argument: $type)*) -> $answer {
            act(
                Number::$name as u16,
                arguments(&[$($argument.number()),*]),
                memory,
                |memory| OriginalQuest.$name(memory $(, $argument)*),
                |memory| BlankQuest.$name(memory $(, $argument)*),
            )
        }
    };
    (@ask acts $name:ident, $memory:ident, ($($argument:ident),*)) => {{
        let mut after = $memory.clone();
        let answer = OriginalQuest.$name(&mut after $(, $argument)*);
        let effect = effect($memory, &after);
        let key = Key {
            rule: Number::$name as u16,
            arguments: arguments(&[$($argument.number()),*]),
            answer: digest(&effect),
        };
        let mut all = vec![Leaf {
            name: "effect".into(),
            special: !effect.is_empty(),
            value: effect,
        }];
        all.extend(leaves(&answer, &BlankQuest.$name(&mut $memory.clone() $(, $argument)*)));
        Asked { key, leaves: all }
    }};
    (@ask live $name:ident, $memory:ident, ($($argument:ident),*)) => {{
        let answer = OriginalQuest.$name($memory $(, $argument)*);
        let key = Key {
            rule: Number::$name as u16,
            arguments: arguments(&[$($argument.number()),*]),
            answer: digest(&format!("{answer:?}")),
        };
        Asked { key, leaves: leaves(&answer, &BlankQuest.$name($memory $(, $argument)*)) }
    }};
    (@ask pure $name:ident, $memory:ident, ($($argument:ident),*)) => {{
        let answer = OriginalQuest.$name($($argument),*);
        let key = Key {
            rule: Number::$name as u16,
            arguments: arguments(&[$($argument.number()),*]),
            answer: 0,
        };
        Asked { key, leaves: leaves(&answer, &BlankQuest.$name($($argument),*)) }
    }};
}
mod rules;
