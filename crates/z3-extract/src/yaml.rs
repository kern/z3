//! The files for rooms, lands and instruments are in YAML. They are written as
//! PyYAML does it, whose files people have already changed: lists and maps of
//! plain values on one line, and no line much longer than it has to be.

use std::sync::LazyLock;

use regex::Regex;
use yaml_rust2::parser::{Event, MarkedEventReceiver, Parser};
use yaml_rust2::scanner::{Marker, TScalarStyle};

use crate::{Result, ensure};

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Number(i64),
    Truth(bool),
    Text(String),
    List(Vec<Self>),
    Map(Vec<(String, Self)>),
}

/// A map with its names in order.
macro_rules! map {
    ($($name:tt: $value:expr),* $(,)?) => {
        $crate::yaml::Value::Map(vec![$(($name.to_string(), $crate::yaml::Value::from($value))),*])
    };
}
pub(crate) use map;

macro_rules! from_numbers {
    ($($kind:ty)*) => {
        $(impl From<$kind> for Value {
            fn from(value: $kind) -> Self {
                Self::Number(value.into())
            }
        })*
    };
}
from_numbers!(u8 i8 u16 i16 u32 i32 i64);

impl From<bool> for Value {
    fn from(value: bool) -> Self {
        Self::Truth(value)
    }
}

impl From<&str> for Value {
    fn from(value: &str) -> Self {
        Self::Text(value.to_string())
    }
}

impl From<String> for Value {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl<T: Into<Self>> From<Vec<T>> for Value {
    fn from(values: Vec<T>) -> Self {
        Self::List(values.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<Self>, const N: usize> From<[T; N]> for Value {
    fn from(values: [T; N]) -> Self {
        Self::List(values.into_iter().map(Into::into).collect())
    }
}

impl Value {
    pub fn find(&self, name: &str) -> Option<&Self> {
        match self {
            // The last one counts if a name is there twice.
            Self::Map(all) => all
                .iter()
                .rev()
                .find(|(own, _)| own == name)
                .map(|pair| &pair.1),
            _ => None,
        }
    }

    pub fn get(&self, name: &str) -> Result<&Self> {
        self.find(name)
            .ok_or_else(|| format!("there is no `{name}`"))
    }

    /// Adds something to a map.
    pub fn add(&mut self, name: &str, value: impl Into<Self>) {
        if let Self::Map(all) = self {
            all.push((name.to_string(), value.into()));
        }
    }

    pub fn number(&self) -> Result<i64> {
        match self {
            Self::Number(number) => Ok(*number),
            Self::Truth(truth) => Ok((*truth).into()),
            _ => Err(format!("{self:?} is not a number")),
        }
    }

    pub fn truth(&self) -> Result<bool> {
        self.number().map(|number| number != 0)
    }

    pub fn text(&self) -> Result<&str> {
        match self {
            Self::Text(text) => Ok(text),
            _ => Err(format!("{self:?} is not a text")),
        }
    }

    pub fn list(&self) -> Result<&[Self]> {
        match self {
            Self::List(all) => Ok(all),
            _ => Err(format!("{self:?} is not a list")),
        }
    }

    /// A list of so many numbers, or of more.
    pub fn numbers<const N: usize>(&self) -> Result<[i64; N]> {
        let all = self.list()?;
        ensure!(
            all.len() >= N,
            "{N} numbers should be here, not {}",
            all.len()
        );
        let mut numbers = [0; N];
        for (number, value) in numbers.iter_mut().zip(all) {
            *number = value.number()?;
        }
        Ok(numbers)
    }

    /// The number with a name in a map.
    pub fn of(&self, name: &str) -> Result<i64> {
        self.get(name)?
            .number()
            .map_err(|error| format!("{name}: {error}"))
    }

    pub fn write(&self) -> String {
        let mut writer = Writer {
            text: String::new(),
            column: 0,
            blank: true,
            fresh: true,
            indents: Vec::new(),
            indent: None,
            inside: 0,
        };
        writer.value(self, false, false);
        writer.go_to_indent();
        writer.text
    }

    /// Lists and maps on one line: those with nothing but plain values.
    fn is_short(&self) -> bool {
        let is_plain = |value: &Self| !matches!(value, Self::List(_) | Self::Map(_));
        match self {
            Self::List(all) => all.iter().all(is_plain),
            Self::Map(all) => all.iter().all(|pair| is_plain(&pair.1)),
            _ => true,
        }
    }
}

/// Lines are broken at the first chance after so many letters.
const WIDTH: usize = 80;
const STEP: usize = 2;

struct Writer {
    text: String,
    column: usize,
    /// Whether the last letter was a space, or there was none in this line.
    blank: bool,
    /// Whether there is nothing in this line but spaces and dashes.
    fresh: bool,
    indents: Vec<Option<usize>>,
    indent: Option<usize>,
    /// How many lists and maps on one line this is in.
    inside: usize,
}

impl Writer {
    fn put(&mut self, text: &str) {
        self.text += text;
        self.column += text.chars().count();
    }

    fn sign(&mut self, sign: &str, needs_blank: bool, blank: bool, fresh: bool) {
        if needs_blank && !self.blank {
            self.put(" ");
        }
        self.put(sign);
        self.blank = blank;
        self.fresh &= fresh;
    }

    fn go_to_indent(&mut self) {
        let indent = self.indent.unwrap_or(0);
        if !self.fresh || self.column > indent || self.column == indent && !self.blank {
            self.text.push('\n');
            self.column = 0;
            self.blank = true;
            self.fresh = true;
        }
        if self.column < indent {
            self.blank = true;
            self.put(&" ".repeat(indent - self.column));
        }
    }

    fn deeper(&mut self, in_line: bool, stays: bool) {
        self.indents.push(self.indent);
        self.indent = match self.indent {
            None => Some(if in_line { STEP } else { 0 }),
            Some(indent) if !stays => Some(indent + STEP),
            same => same,
        };
    }

    fn back(&mut self) {
        self.indent = self.indents.pop().flatten();
    }

    fn break_long(&mut self) {
        if self.column > WIDTH {
            self.go_to_indent();
        }
    }

    fn value(&mut self, value: &Value, of_name: bool, is_name: bool) {
        match value {
            Value::Number(number) => self.scalar(&number.to_string(), false, is_name),
            Value::Truth(truth) => self.scalar(&truth.to_string(), false, is_name),
            Value::Text(text) => self.scalar(text, true, is_name),
            Value::List(all) if self.inside > 0 || value.is_short() => {
                self.open("[");
                for (number, value) in all.iter().enumerate() {
                    self.item(number);
                    self.value(value, false, false);
                }
                self.close("]");
            }
            Value::Map(all) if self.inside > 0 || value.is_short() => {
                self.open("{");
                for (number, (name, value)) in all.iter().enumerate() {
                    self.item(number);
                    self.scalar(name, true, true);
                    self.sign(":", false, false, false);
                    self.value(value, true, false);
                }
                self.close("}");
            }
            Value::List(all) => {
                let stays = of_name && !self.fresh;
                self.deeper(false, stays);
                for value in all {
                    self.go_to_indent();
                    self.sign("-", true, false, true);
                    self.value(value, false, false);
                }
                self.back();
            }
            Value::Map(all) => {
                self.deeper(false, false);
                for (name, value) in all {
                    self.go_to_indent();
                    self.scalar(name, true, true);
                    self.sign(":", false, false, false);
                    self.value(value, true, false);
                }
                self.back();
            }
        }
    }

    fn open(&mut self, sign: &str) {
        self.sign(sign, true, true, false);
        self.inside += 1;
        self.deeper(true, false);
    }

    fn item(&mut self, number: usize) {
        if number > 0 {
            self.sign(",", false, false, false);
        }
        self.break_long();
    }

    fn close(&mut self, sign: &str) {
        self.back();
        self.inside -= 1;
        self.sign(sign, false, false, false);
    }

    fn scalar(&mut self, text: &str, is_text: bool, is_name: bool) {
        self.deeper(true, false);
        let quoted = is_text && !is_plain(text, self.inside > 0);
        if quoted {
            self.sign("'", true, false, false);
        } else if !self.blank {
            self.put(" ");
        }
        self.blank = false;
        self.fresh = false;
        self.words(text, !is_name, quoted);
        if quoted {
            self.sign("'", false, false, false);
        }
        self.back();
    }

    /// A text may go on in the next line at each single space in it.
    fn words(&mut self, text: &str, may_break: bool, quoted: bool) {
        let mut rest = text;
        while !rest.is_empty() {
            let spaces = rest.len() - rest.trim_start_matches(' ').len();
            if spaces > 0 {
                let is_inside = rest.len() < text.len() && spaces < rest.len();
                if spaces == 1 && self.column > WIDTH && may_break && (is_inside || !quoted) {
                    self.go_to_indent();
                    self.blank = false;
                    self.fresh = false;
                } else {
                    self.put(&rest[..spaces]);
                }
                rest = &rest[spaces..];
            }
            let (word, others) = rest.split_at(rest.find(' ').unwrap_or(rest.len()));
            if quoted {
                self.put(&word.replace('\'', "''"));
            } else {
                self.put(word);
            }
            rest = others;
        }
    }
}

/// What a text without quotes would be taken for.
fn is_something_else(text: &str) -> bool {
    static OTHERS: LazyLock<Regex> = LazyLock::new(|| {
        let forms = [
            "yes|Yes|YES|no|No|NO|true|True|TRUE|false|False|FALSE|on|On|ON|off|Off|OFF",
            r"[-+]?[0-9][0-9_]*\.[0-9_]*(?:[eE][-+][0-9]+)?",
            r"\.[0-9][0-9_]*(?:[eE][-+][0-9]+)?",
            r"[-+]?[0-9][0-9_]*(?::[0-5]?[0-9])+\.[0-9_]*",
            r"[-+]?\.(?:inf|Inf|INF)|\.(?:nan|NaN|NAN)",
            NUMBER,
            r"<<|=|~|null|Null|NULL|",
            r"[0-9]{4}-[0-9][0-9]-[0-9][0-9]",
            r"[0-9]{4}-[0-9][0-9]?-[0-9][0-9]?(?:[Tt]|[ \t]+)[0-9][0-9]?:[0-9][0-9]:[0-9][0-9](?:\.[0-9]*)?(?:[ \t]*(?:Z|[-+][0-9][0-9]?(?::[0-9][0-9])?))?",
        ];
        Regex::new(&format!("^(?:{})$", forms.join("|"))).expect("the forms are correct")
    });
    OTHERS.is_match(text)
}

const NUMBER: &str = r"[-+]?0b[0-1_]+|[-+]?0[0-7_]+|[-+]?(?:0|[1-9][0-9_]*)|[-+]?0x[0-9a-fA-F_]+|[-+]?[1-9][0-9_]*(?::[0-5]?[0-9])+";

/// Whether a text needs no quotes.
fn is_plain(text: &str, in_line: bool) -> bool {
    let letters: Vec<char> = text.chars().collect();
    let is_space = |place: usize| {
        letters
            .get(place)
            .is_none_or(|letter| letter.is_whitespace())
    };
    let mut is_plain = !is_something_else(text)
        && !text.starts_with("---")
        && !text.starts_with("...")
        && !text.starts_with(char::is_whitespace)
        && !text.ends_with(char::is_whitespace)
        && !text.contains('\n');
    for (place, &letter) in letters.iter().enumerate() {
        let alone = is_space(place + 1);
        is_plain &= !match (place, letter) {
            (
                0,
                '#' | ',' | '[' | ']' | '{' | '}' | '&' | '*' | '!' | '|' | '>' | '\'' | '"' | '%'
                | '@' | '`',
            ) => true,
            (0, '?') | (_, ':') => in_line || alone,
            (0, '-') => alone,
            (1.., ',' | '?' | '[' | ']' | '{' | '}') => in_line,
            (1.., '#') => is_space(place - 1),
            _ => false,
        };
    }
    is_plain
}

/// Reads a file.
pub fn read(text: &str) -> Result<Value> {
    let mut reader = Reader::default();
    let mut parser = Parser::new_from_str(text);
    parser
        .load(&mut reader, false)
        .map_err(|error| error.to_string())?;
    match reader {
        Reader {
            error: Some(error), ..
        } => Err(error),
        Reader {
            done: Some(value), ..
        } => Ok(value),
        _ => Err("there is nothing in it".into()),
    }
}

#[derive(Default)]
struct Reader {
    /// The lists and maps that go on, and the name of what comes next in each.
    open: Vec<(Value, Option<String>)>,
    done: Option<Value>,
    error: Option<String>,
}

impl Reader {
    fn take(&mut self, value: Value, mark: Marker) {
        let fail = |error: &str| Some(format!("line {}: {error}", mark.line()));
        match self.open.last_mut() {
            None => self.done = Some(value),
            Some((Value::List(all), _)) => all.push(value),
            Some((Value::Map(all), name)) => match (name.take(), value) {
                (Some(name), value) => all.push((name, value)),
                (None, Value::Text(text)) => *name = Some(text),
                (None, Value::Number(number)) => *name = Some(number.to_string()),
                _ => self.error = self.error.take().or(fail("this cannot be a name")),
            },
            Some(_) => {}
        }
    }
}

impl MarkedEventReceiver for Reader {
    fn on_event(&mut self, event: Event, mark: Marker) {
        match event {
            Event::SequenceStart(..) => self.open.push((Value::List(Vec::new()), None)),
            Event::MappingStart(..) => self.open.push((Value::Map(Vec::new()), None)),
            Event::SequenceEnd | Event::MappingEnd => {
                if let Some((value, _)) = self.open.pop() {
                    self.take(value, mark);
                }
            }
            Event::Scalar(text, TScalarStyle::Plain, ..) => self.take(meaning(text), mark),
            Event::Scalar(text, ..) => self.take(Value::Text(text), mark),
            Event::Alias(_) => {
                self.error = Some(format!("line {}: aliases are not known here", mark.line()));
            }
            _ => {}
        }
    }
}

/// What a text without quotes stands for.
fn meaning(text: String) -> Value {
    static NUMBERS: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(&format!("^(?:{NUMBER})$")).expect("the form is correct"));
    match &*text {
        "yes" | "Yes" | "YES" | "true" | "True" | "TRUE" | "on" | "On" | "ON" => Value::Truth(true),
        "no" | "No" | "NO" | "false" | "False" | "FALSE" | "off" | "Off" | "OFF" => {
            Value::Truth(false)
        }
        _ if NUMBERS.is_match(&text) => number(&text).map_or(Value::Text(text), Value::Number),
        _ => Value::Text(text),
    }
}

fn number(text: &str) -> Option<i64> {
    const SIXTY: i64 = 60;
    let text = text.replace('_', "");
    let (sign, digits) = match text.strip_prefix('-') {
        Some(digits) => (-1, digits),
        None => (1, text.strip_prefix('+').unwrap_or(&text)),
    };
    let value = if let Some(digits) = digits.strip_prefix("0x") {
        i64::from_str_radix(digits, 16).ok()?
    } else if let Some(digits) = digits.strip_prefix("0b") {
        i64::from_str_radix(digits, 2).ok()?
    } else if digits.len() > 1 && digits.starts_with('0') {
        i64::from_str_radix(digits, 8).ok()?
    } else {
        let parts = digits.split(':').map(|part| part.parse::<i64>().ok());
        { parts }.try_fold(0, |all: i64, part| {
            all.checked_mul(SIXTY)?.checked_add(part?)
        })?
    };
    Some(sign * value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_lists_are_on_one_line() {
        let value = map! { "a": [1, 2], "b": vec![map! {"c": "x: y", "d": "No"}], "e": Value::List(vec![]), "f": map! {"g": [3], "h": true} };
        let text = "a: [1, 2]\nb:\n- {c: 'x: y', d: 'No'}\ne: []\nf:\n  g: [3]\n  h: true\n";
        assert_eq!(value.write(), text);
        assert_eq!(read(text), Ok(value));
    }

    #[test]
    fn all_forms_of_numbers_are_read() {
        let all = ["010", "0x1F", "-3", "1_000", "1:30", "3*3", "0b11", "1.5"]
            .map(|text| meaning(text.into()));
        let number = Value::Number;
        let text = |text: &str| Value::Text(text.into());
        assert_eq!(
            all,
            [
                number(8),
                number(31),
                number(-3),
                number(1000),
                number(90),
                text("3*3"),
                number(3),
                text("1.5")
            ]
        );
    }
}
