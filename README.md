# z3

A Rust engine for top-down action adventures, grown out of *The Legend of Zelda:
A Link to the Past*. It plays the original adventure exactly as the original
does, and new adventures that the original console could never hold.

![Four scenes: a fight with a king in a dungeon, an island in the sea, a garden with a slime queen, and a path through a wood](docs/pictures/quests.png)

*Scenes from the example quests, in the project's own drawings.*

- **The engine knows no adventure.** Movement, combat, tools, rooms, menus and
  text are in one place. A quest brings its own maps, words and rules.
- **It has no console limits.** Lands may be billions of tiles wide, pictures any size,
  health in the thousands.
- **It is checked against the original.** State, picture and sound are
  compared with a C version of the game, over 13 recordings that play it from start to end.
- **New quests need no ROM.** With your own copy of the game, they can also
  show its pictures.

## Play the example quests

You need [Rust](https://rustup.rs) 1.94 or newer, SDL2 and pkg-config. The original
adventure also needs Opus:

```sh
brew install sdl2 opus pkg-config                        # macOS
sudo apt install libsdl2-dev libopus-dev pkg-config      # Debian, Ubuntu
```

Then open the window with all quests, or start one by name:

```sh
cargo run --release
cargo run --release -- crown
```

| Name | Quest | |
| --- | --- | --- |
| `crown` | The Hollow Crown | A whole adventure: a village, three dungeons, four weapons, four rulers |
| `wilds` | The Endless Wilds | Explore a new world each time, without an end: villages, ruins, caves and dungeons. Fell trees, make tools, build a house, and sleep in it before night comes |
| `shores` | Far Shores | Find seven pearls in an endless sea |
| `garden` | Slime Garden | Fight your way to the slime queen |
| `clockwork` | Clockwork Paths | Cross the bridges before time is up |
| `lamp` | The Lamp Keeper | The smallest quest: one room, one item |

| Key | |
| --- | --- |
| Arrows | Walk |
| X | Sword, or swim faster |
| Z | Talk, open, lift, read on |
| A | Use the weapon in the frame (The Hollow Crown) |
| S, W | Choose another weapon (The Hollow Crown) |
| Q | Drink a potion (The Hollow Crown) |
| right Shift, Return | Unfold the map of a dungeon (The Hollow Crown) |
| P, F, Escape | Pause, fullscreen, back |

A game controller works too. Each quest keeps three games in `.z3-play` in your
home folder, and asks which one goes on. Add `--watch` to let a quest play itself,
`--new` to begin another game without asking, `--seed` with a number or any word to
choose the world of a quest without an end, and `--help` for everything else.

### Change the pictures

Quests show the original's pictures if they find `zelda3_assets.dat` (see
below), and the project's own drawings otherwise or with `--drawn`. To use your own,
write all pictures to a sheet, change it, and play with it:

```sh
cargo run --release -- --drawn --export-sprites my.png
cargo run --release -- --sprites my.png
```

A sheet exported without `--drawn` may contain the original's pictures. Keep
that one to yourself.

## Play the original adventure

The ROM and the files taken out of it are not in this repository. You need
your own ROM of the US version, with this SHA-256:

```text
66871d66be19ad2c34c927d6b14cd8eb6fc3181965b6e517cb361f7316009cfb
```

Put it in this folder as `zelda3.sfc` and take the pieces out of it once. This
writes `zelda3_assets.dat`:

```sh
cargo run --release -p z3-extract -- --extract-from-rom
```

The pieces are in the folder `extract` after that: texts, rooms and lands as files to
read, and pictures as PNG. You can change them and build `zelda3_assets.dat` again with
`cargo run --release -p z3-extract`; `--sprites-from-png` takes the characters from
their pictures too. `--help` shows what else there is, such as other languages.

Then play it in the same window as the quests:

```sh
cargo run --release -- original
```

There, A uses the item, S shows the map, Q and W are L and R, Return is Start and right
Shift is Select. If it has no saved games yet, it takes those the C version left in
`saves/sram.dat` in the folder you start it in.

In every quest, Shift and F1 to F10 remember this very moment and F1 to F10 go back to
it, Tab runs faster, and Ctrl+R starts again. The original keeps such snapshots in files.

To change the keys, the size of the picture or the volume, or to switch on small
improvements, shaders or an orchestral soundtrack (MSU files in PCM), put what you want
to differ into `~/.z3-play/settings.toml`:

```toml
[picture]
size = "256x224"

[original]
item_switch_lr = true
```

[All settings](crates/z3-play/src/settings.toml) are listed with their defaults;
`z3-play --print-settings` shows them too. There is an example of a shader, and how to
write your own, in [`crates/z3-host/shaders`](crates/z3-host/shaders/README.md).

## How it fits together

```mermaid
flowchart LR
    play["z3-play<br/>the program"] --> quests
    play --> game
    quests["z3-quests<br/>new adventures"] --> kit["z3-kit<br/>parts for adventures"]
    kit --> player["z3-player<br/>picture and sound"]
    player --> engine["z3-engine<br/>the rules of play"]
    game["z3-game<br/>the original adventure"] --> kit
    verify["z3-verify<br/>the console and the comparison"] --> game
    verify -. compares with .-> c["c/<br/>the C version"]
```

| Crate | What it is |
| --- | --- |
| `z3-engine` | Movement, combat, tools, rooms, screens, menus and text |
| `z3-player` | Plays any quest: paints pictures of any size and mixes sound |
| `z3-kit` | Parts to build quests from: terrain, an architect that draws dungeons and proves that each can be won, foes, bosses, weapons, a shop, a choice of three games, credits, an autopilot. The original's creatures, bosses up to the very last, guards, room traps, companions, traders, gifts and minigames live here too, so every quest can use them |
| `z3-quests` | The example quests |
| `z3-play` | The program: every quest in a window, the original too |
| `z3-game` | The original adventure as a quest, on `z3-kit` |
| `z3-synth` | Plays songs and effects from notes and instruments |
| `z3-verify` | The original console as the C version has it, where C keeps each of the engine's fields, and the programs that compare all of this with C |
| `z3-extract` | Takes the original's pictures, rooms, texts and music out of the ROM, and packs them for the game |
| `z3-tools` | Small helpers for recordings, texts, names in C and MSU music |
| `z3-audit` | Checks the sources: what belongs where, what pairs with C, and no numbers without a name |
| `z3-snes` | The chips of that console |
| `z3-host` | The window, sound output, controllers and shaders |

Memory addresses and video hardware exist only on the parity side. The engine and the
quests never mention them, and a check fails if they start to.

| Folder | |
| --- | --- |
| `crates/` | All of the Rust code |
| `c/` | The C version, kept to compare with |
| `scripts/` | The parity check and the audits |
| `extract/` | The tool that takes the pieces out of the ROM |
| `saves/ref/` | The 13 recordings |
| `docs/` | Design notes |

## Make a quest

A quest is a small composition: maps, words, prices and story of its own, and
everything else from the engine and `z3-kit`. Start from
[`clockwork.rs`](crates/z3-quests/src/clockwork.rs), the shortest. It has:

1. a `Cast`, a list of everyone there and what lies there to find. The kit has
   creatures, throwers and rulers of dungeons to name,
2. a `Land`, the tiles, usually drawn as a map of letters (a `Sketch`),
3. an `Adventure` that names both, the words, and the `Goal`s: whom to find or
   beat, and where to go. `Devices` are gates that open once their guards are gone
   or a switch is pulled, and bridges that stay for a while,
4. a `Tale`, the few rules that are only its own.

It is won when all goals are reached, and the kit can play it from that list, so
a test can show that it can be won.

Add it to `SHELF` in [`shelf.rs`](crates/z3-quests/src/shelf.rs), and it is in the window.
For a whole adventure, see how [`crown/`](crates/z3-quests/src/crown) fills in the larger
parts. The [design notes](docs/quest-engine-boundary.md#playing-and-making-quests)
describe each of them.

## Check it

These need no ROM:

```sh
cargo test --profile parity -p z3-quests -p z3-kit -p z3-player
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p z3-audit -- quest-boundary
```

The full check compares everything with the C version. It needs `zelda3.sfc`,
`zelda3_assets.dat`, Clang and ctags, and takes
roughly 35 to 60 minutes on a ten-core Mac. It runs on macOS.

```sh
scripts/test-parity.sh
```

The recordings alone take four minutes, or one with `--quick`, which draws one
picture in 16 and compares everything else in every frame:

```sh
target/release/verify recordings build/c-oracle/replay_fingerprints zelda3_assets.dat --quick
```

It shows that

- all 13 recordings, over a million turns, give the same state, the same dots and the same sound,
- all 4,412 values in the original quest's rule tables are the same,
- more than 40,000 random moments go on as they do in C.

Random moments are samples, not a proof. What is compared, how, and what
remains unproven is in the [design notes](docs/quest-engine-boundary.md#how-it-is-checked).

## Credits and license

The Rust code is a port of [snesrev/zelda3](https://github.com/snesrev/zelda3),
the C version in [`c/`](c/README.md). That project used the picture and sound chips of
[LakeSnes](https://github.com/elzo-d/LakeSnes) and spannerism's disassembly of the
game.

The code is under the [MIT license](LICENSE.txt). The Legend of Zelda belongs to
Nintendo, and this project has no connection with Nintendo. The ROM and the files
taken out of it are not included, and git ignores them. The recordings in `saves/ref/`,
which come from the C project, are snapshots of the console's memory and so hold some of
the game's data.
