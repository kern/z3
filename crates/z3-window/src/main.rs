//! Plays quests in a window: the original adventure and the example quests.

mod original;

use std::collections::VecDeque;
use std::error::Error;
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use z3_engine::artwork::Image;
use z3_engine::screen::Margins;
use z3_kit::art::{self, Color};
use z3_kit::files::{Wish, write_png};
use z3_quests::shelf::{Entry, Keeps, SHELF, Session, choose};
use z3_sdl::{
    AudioDevice, Event, GameController, INIT_AUDIO, INIT_GAME_CONTROLLER, INIT_VIDEO, Renderer,
    Sdl, WINDOW_RESIZABLE, WINDOWPOS_CENTERED, Window, key_from_name,
};

const HELP: &str = "\
Plays quests made for the engine of the original game.

  z3-play [QUEST] [OPTIONS]

QUEST is original, crown, shores, garden, clockwork or lamp. Without it, choose
in the window.

  --new          begin a new game without asking, if one of three is free
  --watch        let the quest play itself
  --plain        show the original's 256 by 224 dots instead of a wide picture
  --saves DIR    where saved games are kept
  --frames N     end after N turns
  --mute         no sound

The original adventure and its pictures come from zelda3_assets.dat, the file
extracted from your own copy, if it is in this folder, a folder above or the one
with saved games.

  --assets FILE  use this extracted file
  --drawn        show the program's own drawings instead
  --sprites FILE show the pictures of this sheet, a PNG file, and the others
                 for what it leaves empty
  --hero FILE    show this hero, from a ZSPR file or a PNG file of 128 by 448
  --export-sprites FILE
                 write all pictures to a sheet to change, and end

Keys: arrows walk, X sword or swim faster, Z action and reading on, Escape back,
F fullscreen, P pause. In The Hollow Crown A uses the weapon in the frame, S and
W choose another, and Q drinks a potion. In the original, A uses the item, S
shows the map, Q and W are L and R, Return is Start and right Shift is Select.
A game controller works too.
";

const AUDIO_RATE: i32 = 48_000;

struct Options {
    quest: Option<String>,
    new: bool,
    watch: bool,
    plain: bool,
    mute: bool,
    frames: Option<u64>,
    saves: PathBuf,
    pictures: Wish,
    export: Option<PathBuf>,
}

fn options() -> Result<Option<Options>, String> {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"));
    let mut options = Options {
        quest: None,
        new: false,
        watch: false,
        plain: false,
        mute: false,
        frames: None,
        saves: home
            .map_or_else(PathBuf::new, PathBuf::from)
            .join(".z3-play"),
        pictures: Wish::default(),
        export: None,
    };
    let mut words = std::env::args().skip(1);
    while let Some(word) = words.next() {
        let mut value = || words.next().ok_or(format!("{word} needs a value"));
        match word.as_str() {
            "--help" | "-h" => return Ok(None),
            "--new" => options.new = true,
            "--watch" => options.watch = true,
            "--plain" => options.plain = true,
            "--mute" => options.mute = true,
            "--drawn" => options.pictures.drawn = true,
            "--assets" => options.pictures.assets = Some(value()?.into()),
            "--sprites" => options.pictures.sprites = Some(value()?.into()),
            "--hero" => options.pictures.hero = Some(value()?.into()),
            "--export-sprites" => options.export = Some(value()?.into()),
            "--saves" => options.saves = value()?.into(),
            "--frames" => {
                let frames = value()?;
                let number = frames.parse();
                options.frames = Some(number.map_err(|_| format!("{frames} is not a number"))?);
            }
            name => {
                options.quest = Some(name.to_owned());
            }
        }
    }
    Ok(Some(options))
}

fn main() -> Result<(), Box<dyn Error>> {
    let Some(options) = options()? else {
        print!("{HELP}");
        return Ok(());
    };
    let (artwork, source) = options.pictures.gather(&options.saves)?;
    if let Some(path) = &options.export {
        let map = path.with_extension("txt");
        for file in [path, &map] {
            if file.exists() {
                return Err(format!("{} exists already", file.display()).into());
            }
        }
        let (sheet, places) = artwork.to_sheet();
        write_png(path, &sheet)?;
        fs::write(&map, places)?;
        println!("Wrote {} and {}.", path.display(), map.display());
        return Ok(());
    }
    println!("Pictures: {source}");
    choose(artwork);
    let assets = options.pictures.assets.as_deref();
    let mut shelf = SHELF.to_vec();
    if original::find(assets, &options.saves) {
        shelf.insert(0, original::ENTRY);
    }
    Program::new(options, shelf)?.run()
}

/// Buttons held on the keyboard and the controller.
#[derive(Default)]
struct Buttons {
    keys: u16,
    controller: u16,
    stick: u16,
}

const UP: u16 = 0x10;
const DOWN: u16 = 0x20;
const LEFT: u16 = 0x40;
const RIGHT: u16 = 0x80;
const CONFIRM: u16 = 0x109;

const KEYS: [(&str, u16); 13] = [
    ("Up", UP),
    ("Down", DOWN),
    ("Left", LEFT),
    ("Right", RIGHT),
    ("X", 0x1),
    ("Z", 0x100),
    ("Space", 0x100),
    ("A", 0x2),
    ("S", 0x200),
    ("Q", 0x400),
    ("W", 0x800),
    ("Return", 0x8),
    ("Right Shift", 0x4),
];
/// In the order of a standard controller: A, B, X, Y, back, guide, start, two
/// sticks, two shoulders, and the directions.
const CONTROLLER: [u16; 15] = [
    0x1, 0x100, 0x2, 0x200, 0x4, 0, 0x8, 0, 0, 0x400, 0x800, UP, DOWN, LEFT, RIGHT,
];

impl Buttons {
    const fn held(&self) -> u16 {
        self.keys | self.controller | self.stick
    }

    fn set(held: &mut u16, button: u16, pressed: bool) {
        if pressed {
            *held |= button;
        } else {
            *held &= !button;
        }
    }
}

type Sound = Arc<Mutex<VecDeque<i16>>>;

struct Program {
    // Closed in this order: the window needs the library until the end.
    audio: Option<AudioDevice>,
    renderer: Renderer,
    controllers: Vec<GameController>,
    window: Window,
    sdl: Sdl,
    size: (usize, usize),
    options: Options,
    buttons: Buttons,
    keys: Vec<(i32, u16)>,
    sound: Sound,
    session: Option<Session>,
    shelf: Vec<Entry>,
    chosen: usize,
    before: u16,
    full: bool,
    paused: bool,
    turns: u64,
}

impl Program {
    fn new(options: Options, shelf: Vec<Entry>) -> Result<Self, Box<dyn Error>> {
        let chosen = match options.quest.as_deref() {
            Some(name) => {
                let found = shelf.iter().position(|entry| entry.name == name);
                found.ok_or_else(|| match name {
                    "original" => "The original adventure needs zelda3_assets.dat. \
                                   README.md says how to get it."
                        .to_owned(),
                    _ => format!("there is no quest {name}"),
                })?
            }
            None => 0,
        };
        const SCALE: usize = 3;
        let size = if options.plain {
            (256, 224)
        } else {
            (400, 224)
        };
        let sdl = Sdl::init(INIT_VIDEO | INIT_AUDIO | INIT_GAME_CONTROLLER)?;
        let (width, height) = (size.0 as i32, size.1 as i32);
        let scale = SCALE as i32;
        let window = Window::new("z3-play", width * scale, height * scale, WINDOW_RESIZABLE)?;
        window.set_position(WINDOWPOS_CENTERED, WINDOWPOS_CENTERED);
        let renderer = |software| Renderer::new(&window, width, height, software, true, false, 1);
        let renderer = renderer(false).or_else(|_| renderer(true))?;
        let sound = Sound::default();
        let mut audio = None;
        if !options.mute {
            let queue = Arc::clone(&sound);
            let opened = AudioDevice::open(AUDIO_RATE, 2, 1024, move |output| {
                let mut queue = queue.lock().unwrap_or_else(PoisonError::into_inner);
                for sample in output {
                    *sample = queue.pop_front().unwrap_or(0);
                }
            });
            match opened {
                Ok(device) => {
                    device.pause(false);
                    audio = Some(device);
                }
                Err(error) => eprintln!("There is no sound: {error}"),
            }
        }
        let keys = KEYS
            .iter()
            .filter_map(|&(name, button)| Some((key_from_name(name)?, button)));
        Ok(Self {
            keys: keys.collect(),
            chosen,
            shelf,
            audio,
            renderer,
            controllers: Vec::new(),
            window,
            sdl,
            size,
            options,
            buttons: Buttons::default(),
            sound,
            session: None,
            before: 0,
            full: false,
            paused: false,
            turns: 0,
        })
    }

    fn run(mut self) -> Result<(), Box<dyn Error>> {
        const TURN: Duration = Duration::from_nanos(16_666_667);
        const LATE: Duration = Duration::from_millis(100);
        if self.options.quest.is_some() {
            self.start()?;
        }
        let mut next = Instant::now();
        while self.handle_events()? {
            if self
                .options
                .frames
                .is_some_and(|frames| self.turns >= frames)
            {
                break;
            }
            let turns = self.turns;
            if self.session.is_none() {
                self.choose()?;
            } else if !self.paused {
                self.play()?;
            }
            self.turns = turns + 1;
            // A dummy screen and a fast one both run at sixty turns a second,
            // except when only a number of turns is asked for.
            if self.options.frames.is_some() {
                continue;
            }
            next += TURN;
            let now = Instant::now();
            if now > next + LATE {
                next = now;
            }
            if let Some(wait) = next.checked_duration_since(now) {
                std::thread::sleep(wait);
            }
        }
        if let (Some(session), Some(frames)) = (&self.session, self.options.frames) {
            let won = (session.entry.is_won)(&session.player.state);
            println!("{}: {frames} turns, won: {won}", session.entry.title);
        }
        Ok(())
    }

    /// Returns whether to go on.
    fn handle_events(&mut self) -> Result<bool, Box<dyn Error>> {
        while let Some(event) = self.sdl.poll_event() {
            match event {
                Event::Quit => return Ok(false),
                Event::Key { code, pressed, .. } => {
                    for &(key, button) in &self.keys {
                        if key == code {
                            Buttons::set(&mut self.buttons.keys, button, pressed);
                        }
                    }
                    if pressed && !self.press(code)? {
                        return Ok(false);
                    }
                }
                Event::ControllerAdded { index } => {
                    self.controllers
                        .extend(self.sdl.open_game_controller(index)?);
                }
                Event::ControllerButton { button, pressed } => {
                    let button = CONTROLLER.get(usize::from(button)).copied().unwrap_or(0);
                    Buttons::set(&mut self.buttons.controller, button, pressed);
                }
                Event::ControllerAxis { axis, value, .. } => {
                    const FAR: i16 = 12_000;
                    let (less, more) = match axis {
                        z3_sdl::CONTROLLER_AXIS_LEFT_X => (LEFT, RIGHT),
                        z3_sdl::CONTROLLER_AXIS_LEFT_Y => (UP, DOWN),
                        _ => continue,
                    };
                    Buttons::set(&mut self.buttons.stick, less, value < -FAR);
                    Buttons::set(&mut self.buttons.stick, more, value > FAR);
                }
                _ => {}
            }
        }
        Ok(true)
    }

    /// Keys of the program itself. Returns whether to go on.
    fn press(&mut self, code: i32) -> Result<bool, Box<dyn Error>> {
        let is = |name| key_from_name(name) == Some(code);
        if is("Escape") {
            if self.session.take().is_none() {
                return Ok(false);
            }
            self.silence();
            self.paused = false;
            self.window.set_title("z3-play")?;
        } else if is("F") {
            self.full = !self.full;
            self.window.set_fullscreen_desktop(self.full)?;
        } else if is("P") && self.session.is_some() {
            self.paused = !self.paused;
            self.silence();
            if self.paused {
                self.renderer.present_dimmed()?;
            }
        }
        Ok(true)
    }

    fn silence(&self) {
        let mut queue = self.sound.lock().unwrap_or_else(PoisonError::into_inner);
        queue.clear();
    }

    fn save_path(&self) -> PathBuf {
        let name = self.shelf[self.chosen].name;
        self.options.saves.join(format!("{name}.save"))
    }

    fn start(&mut self) -> Result<(), Box<dyn Error>> {
        let entry = self.shelf[self.chosen];
        let side = (self.size.0 - 256) / 2;
        // The Lamp Keeper is one room, no larger than the original's picture.
        let margins = Margins {
            left: side,
            right: side,
            ..Margins::default()
        };
        let new = || match entry.keeps {
            Keeps::WholeFile => original::session(margins),
            _ => Session::new(entry, margins),
        };
        let mut session = new();
        let saved = fs::read(self.save_path()).ok();
        let older = || (entry.keeps == Keeps::WholeFile).then(original::older_saves);
        if let Some(saved) = saved.or_else(|| older().flatten())
            && !session.open(&saved, self.options.new)
        {
            eprintln!(
                "The saved game cannot be read, so {} starts over.",
                entry.title
            );
            session = new();
        }
        self.window.set_title(entry.title)?;
        self.session = Some(session);
        Ok(())
    }

    fn play(&mut self) -> Result<(), Box<dyn Error>> {
        let path = self.save_path();
        let Some(session) = &mut self.session else {
            return Ok(());
        };
        let buttons = if self.options.watch {
            (session.entry.autopilot)(&session.player.state, self.turns)
        } else {
            self.buttons.held()
        };
        if let Some(saved) = session.turn(buttons) {
            fs::create_dir_all(&self.options.saves)?;
            // A game cut off while it is written would be lost.
            let new = path.with_extension("new");
            fs::write(&new, saved)?;
            fs::rename(new, path)?;
        }
        play_sound(session, self.audio.as_ref(), &self.sound);
        let picture = session.player.draw();
        let dots = &picture.dots;
        present(&mut self.renderer, self.size, picture.width, dots)?;
        self.before = self.buttons.held();
        Ok(())
    }

    /// The list of quests.
    fn choose(&mut self) -> Result<(), Box<dyn Error>> {
        let held = self.buttons.held();
        let pressed = held & !self.before;
        self.before = held;
        if pressed & DOWN != 0 {
            self.chosen = (self.chosen + 1) % self.shelf.len();
        }
        if pressed & UP != 0 {
            self.chosen = (self.chosen + self.shelf.len() - 1) % self.shelf.len();
        }
        if pressed & CONFIRM != 0 {
            return self.start();
        }
        let (width, height) = self.size;
        let mut dots = vec![[22, 24, 44]; width * height];
        let mut write = |text: &str, y: usize, color: Color| {
            let image = art::words(text, color);
            let x = (width - image.width()) / 2;
            lay(&mut dots, width, &image, (x, y));
        };
        write("Choose a quest", 20, [250, 214, 110]);
        for (number, entry) in self.shelf.iter().enumerate() {
            let y = 48 + number * (136 / self.shelf.len());
            let chosen = number == self.chosen;
            let color = if chosen {
                [255, 255, 255]
            } else {
                [120, 126, 160]
            };
            let title = if chosen {
                format!("- {} -", entry.title)
            } else {
                entry.title.to_owned()
            };
            write(&title, y, color);
            write(entry.about, y + 12, color.map(|part| part / 3 * 2));
        }
        let keys = [150, 156, 190];
        write("Arrows walk, X sword, Z read on and start", 190, keys);
        write("F full screen, P pause, Escape back", 204, keys);
        present(&mut self.renderer, self.size, width, &dots)
    }
}

/// Mixes the sound of one turn. Falls behind or ahead by little at most.
fn play_sound(session: &mut Session, audio: Option<&AudioDevice>, queue: &Sound) {
    const MOST: usize = 6;
    let Some(audio) = audio else {
        return;
    };
    let channels = usize::from(audio.channels);
    let moments = audio.frequency as usize / 60;
    let mut mixed = vec![0.0; moments * channels];
    let mixer = &mut session.player.mixer;
    mixer.mix(&mut mixed, channels, audio.frequency as u32);
    let mut queue = queue.lock().unwrap_or_else(PoisonError::into_inner);
    if queue.len() < mixed.len() * MOST {
        let whole = |sample: f32| (sample.clamp(-1.0, 1.0) * 32_767.0) as i16;
        queue.extend(mixed.into_iter().map(whole));
    }
}

fn lay(dots: &mut [[u8; 3]], width: usize, image: &Image, (x, y): (usize, usize)) {
    for down in 0..image.height() {
        for (across, &[red, green, blue, opacity]) in image.row(down).iter().enumerate() {
            if opacity != 0
                && let Some(dot) = dots.get_mut((y + down) * width + x + across)
            {
                *dot = [red, green, blue];
            }
        }
    }
}

/// Shows a picture in the middle of the window.
fn present(
    renderer: &mut Renderer,
    (width, height): (usize, usize),
    shown: usize,
    dots: &[[u8; 3]],
) -> Result<(), Box<dyn Error>> {
    let mut target = renderer.begin_draw(width as i32, height as i32)?;
    let pitch = target.pitch();
    let pixels = target.pixels_mut();
    pixels.fill(0);
    let left = width.saturating_sub(shown) / 2;
    for (row, line) in dots.chunks_exact(shown).take(height).enumerate() {
        let start = row * pitch + left * 4;
        let row = pixels[start..].as_chunks_mut::<4>().0;
        for (pixel, &[red, green, blue]) in row.iter_mut().zip(line).take(width) {
            *pixel = [blue, green, red, 255];
        }
    }
    target.present()?;
    Ok(())
}
