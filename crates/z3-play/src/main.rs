//! Plays quests in a window: the original adventure and the example quests.

mod input;
mod original;
mod output;
mod settings;

use std::collections::{HashMap, VecDeque};
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use z3_engine::drawing::artwork::Image;
use z3_engine::drawing::screen::Margins;
use z3_host::{
    AudioDevice, Event, GameController, INIT_AUDIO, INIT_GAME_CONTROLLER, INIT_VIDEO, Sdl,
    WINDOW_METAL, WINDOW_RESIZABLE, WINDOWPOS_CENTERED, Window,
};
use z3_kit::art::{self, Color};
use z3_kit::files::{Wish, write_png};
use z3_kit::session::{Entry, Keeps, Session};
use z3_kit::worlds;
use z3_player::player::Player;
use z3_quests::shelf::{SHELF, choose};

use input::{CONFIRM, DOWN, Input, UP};
use original::Original;
use output::Output;
use settings::{Command, Settings};

const HELP: &str = "\
Plays quests made for the engine of the original game.

  z3-play [QUEST] [OPTIONS]

QUEST is original, crown, shores, garden, clockwork or lamp. Without it, choose
in the window.

  --new          begin a new game without asking, if one of three is free
  --seed WORLD   begin new games in this world: a number, or any word. Each one
                 is in another world otherwise, in quests without an end
  --watch        let the quest play itself
  --plain        show the original's 256 by 224 dots instead of a wide picture
  --saves DIR    where saved games are kept
  --frames N     end after N turns
  --mute         no sound
  --settings FILE
                 use this file instead of settings.toml beside the saved games
  --print-settings
                 show all settings with their defaults, and end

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
F fullscreen, P pause, Tab faster. F1 to F10 go back to where Shift and the same
key were pressed. In The Hollow Crown A uses the weapon in the frame, S and W
choose another, Q drinks a potion, and right Shift unfolds the map of a dungeon.
In The Endless Wilds the sword also fells trees and breaks stones, and Return
opens the satchel, to make tools and to build. A then builds, S puts it away.
Right Shift unfolds a map there that fills in as you go.
In the original, A uses the item, S shows the map, Q and W are L and R, Return is
Start and right Shift is Select. A game controller works too. Any of this can be
changed in the settings.
";

const AUDIO_RATE: i32 = 48_000;

struct Options {
    quest: Option<String>,
    new: bool,
    seed: Option<u64>,
    watch: bool,
    plain: bool,
    mute: bool,
    frames: Option<u64>,
    saves: PathBuf,
    settings: Option<PathBuf>,
    pictures: Wish,
    export: Option<PathBuf>,
}

fn options() -> Result<Option<Options>, String> {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"));
    let mut options = Options {
        quest: None,
        new: false,
        seed: None,
        watch: false,
        plain: false,
        mute: false,
        frames: None,
        saves: home
            .map_or_else(PathBuf::new, PathBuf::from)
            .join(".z3-play"),
        settings: None,
        pictures: Wish::default(),
        export: None,
    };
    let mut words = std::env::args().skip(1);
    while let Some(word) = words.next() {
        let mut value = || words.next().ok_or(format!("{word} needs a value"));
        match word.as_str() {
            "--help" | "-h" => return Ok(None),
            "--new" => options.new = true,
            "--seed" => options.seed = Some(worlds::called(&value()?)),
            "--watch" => options.watch = true,
            "--plain" => options.plain = true,
            "--mute" => options.mute = true,
            "--drawn" => options.pictures.drawn = true,
            "--assets" => options.pictures.assets = Some(value()?.into()),
            "--sprites" => options.pictures.sprites = Some(value()?.into()),
            "--hero" => options.pictures.hero = Some(value()?.into()),
            "--export-sprites" => options.export = Some(value()?.into()),
            "--settings" => options.settings = Some(value()?.into()),
            "--saves" => options.saves = value()?.into(),
            "--frames" => {
                let frames = value()?;
                let number = frames.parse();
                options.frames = Some(number.map_err(|_| format!("{frames} is not a number"))?);
            }
            name if name.starts_with('-') => return Err(format!("there is no option {name}")),
            name => {
                options.quest = Some(name.to_owned());
            }
        }
    }
    Ok(Some(options))
}

fn main() -> Result<(), Box<dyn Error>> {
    if std::env::args().any(|word| word == "--print-settings") {
        print!("{}", settings::DEFAULTS);
        return Ok(());
    }
    let Some(options) = options()? else {
        print!("{HELP}");
        return Ok(());
    };
    let mut settings = Settings::read(options.settings.as_deref(), &options.saves)?;
    if options.plain {
        settings.picture.size = (256, 224);
    }
    settings.sound.on &= !options.mute;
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
    let original = Original::find(&options.pictures, &options.saves, &settings.original)?;
    let mut shelf = SHELF.to_vec();
    if original.is_some() {
        shelf.insert(0, original::ENTRY);
    }
    let sdl = Sdl::init(INIT_VIDEO | INIT_AUDIO | INIT_GAME_CONTROLLER)?;
    let (width, height) = settings.picture.size;
    let scale = usize::from(settings.picture.scale.max(1));
    let mut flags = WINDOW_RESIZABLE;
    if cfg!(target_os = "macos") && !settings.picture.shader.is_empty() {
        flags |= WINDOW_METAL;
    }
    let (wide, high) = ((width * scale) as i32, (height * scale) as i32);
    let window = Window::new("z3-play", wide, high, flags)?;
    window.set_position(WINDOWPOS_CENTERED, WINDOWPOS_CENTERED);
    // Not every system can: a drag with Ctrl moves the window.
    let _ = window.install_hit_test();
    Program::new(&sdl, &window, options, settings, shelf, original)?.run()
}

type Sound = Arc<Mutex<VecDeque<i16>>>;

/// Where a snapshot is: of which quest, and its number.
type Place = (usize, usize);

struct Program<'window> {
    audio: Option<AudioDevice>,
    output: Output<'window>,
    controllers: Vec<GameController>,
    window: &'window Window,
    sdl: &'window Sdl,
    options: Options,
    settings: Settings,
    input: Input,
    sound: Sound,
    session: Option<Session>,
    original: Option<Original>,
    shelf: Vec<Entry>,
    /// Those that no file can hold.
    snapshots: HashMap<Place, Player>,
    chosen: usize,
    before: u16,
    full: bool,
    paused: bool,
    turns: u64,
}

impl<'window> Program<'window> {
    fn new(
        sdl: &'window Sdl,
        window: &'window Window,
        options: Options,
        settings: Settings,
        shelf: Vec<Entry>,
        original: Option<Original>,
    ) -> Result<Self, Box<dyn Error>> {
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
        let sound = Sound::default();
        let mut audio = None;
        if settings.sound.on {
            let queue = Arc::clone(&sound);
            let moments = settings.sound.buffer.max(1).next_power_of_two();
            let opened = AudioDevice::open(AUDIO_RATE, 2, moments, move |output| {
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
        let full = settings.picture.fullscreen;
        if full {
            window.set_fullscreen_desktop(true)?;
        }
        Ok(Self {
            output: Output::new(window, settings.picture.size, &settings.picture)?,
            input: Input::new(&settings)?,
            audio,
            controllers: Vec::new(),
            window,
            sdl,
            options,
            settings,
            sound,
            session: None,
            original,
            shelf,
            snapshots: HashMap::new(),
            chosen,
            before: 0,
            full,
            paused: false,
            turns: 0,
        })
    }

    fn run(mut self) -> Result<(), Box<dyn Error>> {
        const TURN: Duration = Duration::from_nanos(16_666_667);
        const LATE: Duration = Duration::from_millis(100);
        if self.options.quest.is_some() {
            self.start(self.settings.original.go_on)?;
        }
        let mut next = Instant::now();
        while self.handle_events()? {
            let frames = self.options.frames;
            if frames.is_some_and(|frames| self.turns >= frames) {
                break;
            }
            if self.session.is_none() {
                self.turns += 1;
                self.choose()?;
            } else if !self.paused {
                self.play()?;
            }
            // A dummy screen and a fast one both run at sixty turns a second,
            // except when only a number of turns is asked for.
            if frames.is_some() {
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
        self.leave()
    }

    /// Returns whether to go on.
    fn handle_events(&mut self) -> Result<bool, Box<dyn Error>> {
        while let Some(event) = self.sdl.poll_event() {
            match event {
                Event::Quit => return Ok(false),
                Event::ControllerAdded { index } => {
                    self.controllers
                        .extend(self.sdl.open_game_controller(index)?);
                }
                event => {
                    if let Some((command, number)) = self.input.change(&event)
                        && !self.follow(command, number)?
                    {
                        return Ok(false);
                    }
                }
            }
        }
        Ok(true)
    }

    /// Does what the program itself was asked for. Returns whether to go on.
    fn follow(&mut self, command: Command, number: usize) -> Result<bool, Box<dyn Error>> {
        match command {
            Command::Back => {
                if self.session.is_none() {
                    return Ok(false);
                }
                self.leave()?;
            }
            Command::Fullscreen => {
                self.full = !self.full;
                self.window.set_fullscreen_desktop(self.full)?;
            }
            Command::Pause if self.session.is_some() => {
                self.paused = !self.paused;
                self.silence();
                if self.paused {
                    self.output.dim()?;
                }
            }
            Command::Reset if self.session.is_some() => self.start(false)?,
            Command::Bigger => self.resize(1),
            Command::Smaller => self.resize(-1),
            Command::Louder | Command::Quieter => {
                let volume = i32::from(self.settings.sound.volume);
                let step = if command == Command::Louder { 10 } else { -10 };
                self.settings.sound.volume = (volume + step).clamp(0, 100) as u8;
                self.say(&format!("volume {}", self.settings.sound.volume))?;
            }
            Command::Save => self.save_snapshot(number)?,
            Command::Load => self.load_snapshot(number)?,
            _ => {}
        }
        Ok(true)
    }

    /// Makes each dot larger or smaller by one.
    fn resize(&mut self, step: i32) {
        if self.full {
            return;
        }
        let (width, height) = self.settings.picture.size;
        let (width, height) = (width as i32, height as i32);
        let most = self
            .window
            .display_usable_bounds()
            .map_or(10, |screen| (screen.w / width).min(screen.h / height));
        let now = self.window.size().0 / width;
        let scale = (now + step).min(most).max(1);
        self.window.set_size(width * scale, height * scale);
        self.window
            .set_position(WINDOWPOS_CENTERED, WINDOWPOS_CENTERED);
    }

    /// Tells something in the window's title, until the next time.
    fn say(&self, what: &str) -> Result<(), z3_host::Error> {
        let title = self.session.as_ref().map(|session| session.entry.title);
        let title = title.unwrap_or("z3-play");
        self.window.set_title(&format!("{title} - {what}"))
    }

    fn silence(&self) {
        let mut queue = self.sound.lock().unwrap_or_else(PoisonError::into_inner);
        queue.clear();
    }

    fn save_path(&self) -> PathBuf {
        let name = self.shelf[self.chosen].name;
        self.options.saves.join(format!("{name}.save"))
    }

    /// Snapshots are numbered from 1 on. The one made on leaving is 0.
    fn snapshot_path(&self, number: usize) -> PathBuf {
        let name = self.shelf[self.chosen].name;
        self.options.saves.join(format!("{name}.{number}.snapshot"))
    }

    fn save_snapshot(&mut self, place: usize) -> Result<(), Box<dyn Error>> {
        let Some(session) = &self.session else {
            return Ok(());
        };
        let number = place + 1;
        if let Some(snapshot) = session.player.snapshot() {
            write_whole(&self.snapshot_path(number), &snapshot)?;
            self.say(&format!("saved snapshot {number}"))?;
        } else {
            let player = session.player.clone();
            self.snapshots.insert((self.chosen, number), player);
            self.say(&format!("saved snapshot {number} until you close z3-play"))?;
        }
        Ok(())
    }

    fn load_snapshot(&mut self, place: usize) -> Result<(), Box<dyn Error>> {
        let number = place + 1;
        let path = self.snapshot_path(number);
        let kept = self.snapshots.get(&(self.chosen, number)).cloned();
        let Some(session) = &mut self.session else {
            return Ok(());
        };
        let loaded = if let Some(mut player) = kept {
            // Saved games are not part of a snapshot.
            let saved = session.player.saved_games();
            let whole = player.load_saved_games(&saved);
            if whole {
                session.player = player;
            }
            whole
        } else {
            fs::read(path).is_ok_and(|snapshot| session.player.restore(&snapshot))
        };
        self.silence();
        self.say(&if loaded {
            format!("went back to snapshot {number}")
        } else {
            format!("there is no snapshot {number}")
        })?;
        Ok(())
    }

    /// Back to the list of quests.
    fn leave(&mut self) -> Result<(), Box<dyn Error>> {
        let Some(session) = self.session.take() else {
            return Ok(());
        };
        if self.settings.original.go_on
            && session.entry.keeps == Keeps::WholeFile
            && let Some(snapshot) = session.player.snapshot()
        {
            write_whole(&self.snapshot_path(0), &snapshot)?;
        }
        self.silence();
        self.paused = false;
        self.window.set_title("z3-play")?;
        Ok(())
    }

    /// Starts the chosen quest, or goes on from where it was left.
    fn start(&mut self, go_on: bool) -> Result<(), Box<dyn Error>> {
        let entry = self.shelf[self.chosen];
        let (width, height) = self.settings.picture.size;
        let side = (width - 256) / 2;
        // The original has scenery for a few more lines below, and none above.
        let more = height - 224;
        let margins = Margins {
            top: if more > 16 { more / 2 } else { 0 },
            bottom: if more > 16 { more / 2 } else { more },
            left: side,
            right: side,
        };
        let new = || match &self.original {
            Some(original) if entry.keeps == Keeps::WholeFile => original.session(margins),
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
        // Only new games begin there.
        let chance = || {
            let now = SystemTime::now().duration_since(UNIX_EPOCH);
            now.map_or(1, |now| worlds::called(&format!("{now:?}")))
        };
        session.choose_world(self.options.seed.unwrap_or_else(chance));
        if go_on
            && entry.keeps == Keeps::WholeFile
            && let Ok(snapshot) = fs::read(self.snapshot_path(0))
            && !session.player.restore(&snapshot)
        {
            eprintln!("Where you left cannot be read, so the game begins at its title.");
        }
        self.silence();
        self.paused = false;
        self.window.set_title(entry.title)?;
        self.session = Some(session);
        Ok(())
    }

    fn play(&mut self) -> Result<(), Box<dyn Error>> {
        /// Turns in the time of one while a key for it is held.
        const FASTER: u64 = 8;
        let path = self.save_path();
        let Some(session) = &mut self.session else {
            return Ok(());
        };
        let held = self.input.held();
        let turns = if self.input.is_turbo() { FASTER } else { 1 };
        for _ in 0..turns {
            let buttons = if self.options.watch {
                (session.entry.autopilot)(&session.player.state, self.turns)
            } else {
                held
            };
            self.turns += 1;
            if let Some(saved) = session.turn(buttons) {
                write_whole(&path, &saved)?;
            }
            let volume = self.settings.sound.volume;
            play_sound(session, self.audio.as_ref(), &self.sound, volume);
        }
        let picture = session.player.draw();
        let (shown, dots) = (picture.width, &picture.dots);
        // Showing waits for the screen, which a number of turns need not.
        if self.options.frames.is_none() || self.turns.is_multiple_of(50) {
            self.output.show(self.settings.picture.size, shown, dots)?;
        }
        self.before = held;
        Ok(())
    }

    /// The list of quests.
    fn choose(&mut self) -> Result<(), Box<dyn Error>> {
        let held = self.input.held();
        let pressed = held & !self.before;
        self.before = held;
        if pressed & DOWN != 0 {
            self.chosen = (self.chosen + 1) % self.shelf.len();
        }
        if pressed & UP != 0 {
            self.chosen = (self.chosen + self.shelf.len() - 1) % self.shelf.len();
        }
        if pressed & CONFIRM != 0 {
            return self.start(self.settings.original.go_on);
        }
        let (width, height) = self.settings.picture.size;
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
        self.output.show((width, height), width, &dots)?;
        Ok(())
    }
}

/// A file cut off while it is written would be lost, so a new one takes its
/// place when it is whole.
fn write_whole(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let mut new = path.as_os_str().to_owned();
    new.push(".new");
    fs::write(&new, bytes)?;
    fs::rename(new, path)
}

/// Mixes the sound of one turn. Falls behind or ahead by little at most.
fn play_sound(session: &mut Session, audio: Option<&AudioDevice>, queue: &Sound, volume: u8) {
    const MOST: usize = 6;
    // Without a device too, as the game waits for songs to end.
    let (channels, rate) = audio.map_or((2, AUDIO_RATE), |audio| {
        (usize::from(audio.channels), audio.frequency)
    });
    let moments = rate as usize / 60;
    let mut mixed = vec![0.0; moments * channels];
    session.player.mixer.mix(&mut mixed, channels, rate as u32);
    if audio.is_none() {
        return;
    }
    let loudness = f32::from(volume) / 100.0;
    let mut queue = queue.lock().unwrap_or_else(PoisonError::into_inner);
    if queue.len() < mixed.len() * MOST {
        let whole = |sample: f32| ((sample * loudness).clamp(-1.0, 1.0) * 32_767.0) as i16;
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
