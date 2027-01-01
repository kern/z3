//! What is held and asked for with keys and controllers.

use std::collections::{BTreeMap, BTreeSet};

use z3_host::{
    CONTROLLER_AXIS_LEFT_X, CONTROLLER_AXIS_LEFT_Y, CONTROLLER_AXIS_TRIGGER_LEFT,
    CONTROLLER_AXIS_TRIGGER_RIGHT, Event, KMOD_ALT, KMOD_CTRL, KMOD_SHIFT, key_from_name,
};

use crate::settings::{Command, Names, Settings};

pub const UP: u16 = 0x10;
pub const DOWN: u16 = 0x20;
const LEFT: u16 = 0x40;
const RIGHT: u16 = 0x80;
/// Start, or either of the two lower buttons.
pub const CONFIRM: u16 = 0x109;

/// In the order that controllers have them.
const CONTROLLER: [&str; 17] = [
    "A", "B", "X", "Y", "Back", "Guide", "Start", "L3", "R3", "L1", "R1", "Up", "Down", "Left",
    "Right", "L2", "R2",
];
const TRIGGERS: usize = 15;

/// The bit of a button of the game.
const fn button(command: Command) -> Option<u16> {
    Some(match command {
        Command::B => 0x1,
        Command::Y => 0x2,
        Command::Select => 0x4,
        Command::Start => 0x8,
        Command::Up => UP,
        Command::Down => DOWN,
        Command::Left => LEFT,
        Command::Right => RIGHT,
        Command::A => 0x100,
        Command::X => 0x200,
        Command::L => 0x400,
        Command::R => 0x800,
        _ => return None,
    })
}

/// A command, and for snapshots which.
pub type Wanted = (Command, usize);

/// A key with Shift, Ctrl and Alt, or a controller's button without.
type Press = (i32, [bool; 3]);

#[derive(Debug, Default)]
struct Device {
    does: BTreeMap<Press, Wanted>,
    held: BTreeMap<i32, Command>,
    down: BTreeSet<i32>,
}

impl Device {
    fn new(
        names: &BTreeMap<Command, Names>,
        find: impl Fn(&str) -> Option<i32>,
    ) -> Result<Self, String> {
        let mut does = BTreeMap::new();
        for (&command, names) in names {
            for (number, name) in names.all().iter().enumerate() {
                if name.is_empty() {
                    continue;
                }
                let mut with = [false; 3];
                let mut key = name.as_str();
                while let Some((at, rest)) = ["Shift+", "Ctrl+", "Alt+"]
                    .iter()
                    .enumerate()
                    .find_map(|(at, prefix)| Some((at, key.strip_prefix(prefix)?)))
                {
                    with[at] = true;
                    key = rest;
                }
                let code = find(key).ok_or_else(|| format!("there is no key or button {name}"))?;
                if let Some((other, _)) = does.insert((code, with), (command, number)) {
                    return Err(format!("{name} is for both {other:?} and {command:?}"));
                }
            }
        }
        Ok(Self {
            does,
            held: BTreeMap::new(),
            down: BTreeSet::new(),
        })
    }

    fn change(&mut self, code: i32, with: [bool; 3], pressed: bool) -> Option<Wanted> {
        if !pressed {
            self.held.remove(&code);
            self.down.remove(&code);
            return None;
        }
        if !self.down.insert(code) {
            // A key that is kept down repeats.
            return None;
        }
        // Shift may be a button itself, so without an own meaning for both
        // together the key does what it does alone.
        let exact = self.does.get(&(code, with));
        let &wanted = exact.or_else(|| self.does.get(&(code, [false; 3])))?;
        if button(wanted.0).is_some() || wanted.0 == Command::Turbo {
            self.held.insert(code, wanted.0);
            return None;
        }
        Some(wanted)
    }

    fn buttons(&self) -> u16 {
        let buttons = self.held.values().filter_map(|&command| button(command));
        buttons.fold(0, |held, button| held | button)
    }
}

#[derive(Debug)]
pub struct Input {
    keys: Device,
    controller: Device,
    stick: u16,
}

impl Input {
    pub fn new(settings: &Settings) -> Result<Self, String> {
        let position = |name: &str| CONTROLLER.iter().position(|&own| own == name);
        Ok(Self {
            keys: Device::new(&settings.keys, key_from_name)?,
            controller: Device::new(&settings.controller, |name| Some(position(name)? as i32))?,
            stick: 0,
        })
    }

    pub fn held(&self) -> u16 {
        self.keys.buttons() | self.controller.buttons() | self.stick
    }

    pub fn is_turbo(&self) -> bool {
        let mut held = self.keys.held.values().chain(self.controller.held.values());
        held.any(|&command| command == Command::Turbo)
    }

    /// Takes note of an event. Returns what the program is asked to do.
    pub fn change(&mut self, event: &Event) -> Option<Wanted> {
        const FAR: i16 = 12_000;
        match *event {
            Event::Key {
                code,
                modifiers,
                pressed,
            } => {
                let with = [KMOD_SHIFT, KMOD_CTRL, KMOD_ALT].map(|one| modifiers & one != 0);
                self.keys.change(code, with, pressed)
            }
            Event::ControllerButton { button, pressed } => {
                self.controller.change(button.into(), [false; 3], pressed)
            }
            Event::ControllerAxis { axis, value, .. } => {
                let (less, more) = match axis {
                    CONTROLLER_AXIS_LEFT_X => (LEFT, RIGHT),
                    CONTROLLER_AXIS_LEFT_Y => (UP, DOWN),
                    CONTROLLER_AXIS_TRIGGER_LEFT | CONTROLLER_AXIS_TRIGGER_RIGHT => {
                        let right = usize::from(axis == CONTROLLER_AXIS_TRIGGER_RIGHT);
                        let code = (TRIGGERS + right) as i32;
                        let pressed = value > FAR;
                        if pressed == self.controller.down.contains(&code) {
                            return None;
                        }
                        return self.controller.change(code, [false; 3], pressed);
                    }
                    _ => return None,
                };
                self.stick &= !(less | more);
                if value < -FAR {
                    self.stick |= less;
                } else if value > FAR {
                    self.stick |= more;
                }
                None
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn device() -> Device {
        let one = |name: &str| Names::One(name.to_owned());
        let names = BTreeMap::from([
            (Command::Up, one("u")),
            (Command::Select, one("s")),
            (Command::Bigger, one("Ctrl+u")),
            (
                Command::Load,
                Names::Many(vec!["1".to_owned(), "2".to_owned()]),
            ),
        ]);
        Device::new(&names, |name| Some(name.bytes().next()?.into())).unwrap()
    }

    #[test]
    fn a_key_with_ctrl_is_another_one_but_shift_may_be_held_as_well() {
        let mut keys = device();
        let (u, none, shift, ctrl) = (
            b'u'.into(),
            [false; 3],
            [true, false, false],
            [false, true, false],
        );
        assert_eq!(keys.change(u, shift, true), None);
        assert_eq!(keys.buttons(), UP);
        keys.change(u, none, false);
        assert_eq!(keys.buttons(), 0);
        assert_eq!(keys.change(u, ctrl, true), Some((Command::Bigger, 0)));
        assert_eq!(keys.change(u, ctrl, true), None, "it is down already");
        assert_eq!(keys.buttons(), 0);
        assert_eq!(
            keys.change(b'2'.into(), none, true),
            Some((Command::Load, 1))
        );
    }

    #[test]
    fn one_key_cannot_do_two_things() {
        let same = |_: &str| Some(1);
        let names = BTreeMap::from([
            (Command::A, Names::One("q".to_owned())),
            (Command::B, Names::One("q".to_owned())),
        ]);
        assert!(Device::new(&names, same).unwrap_err().contains("both"));
    }
}
