# The C version

This is [snesrev/zelda3](https://github.com/snesrev/zelda3), a C version of
*A Link to the Past*. The [Rust system](../README.md) was ported from it. It is kept
here so that the two can be compared, and is not developed further.

| Folder | |
| --- | --- |
| `src/` | The game |
| `snes/` | The console, from [LakeSnes](https://github.com/elzo-d/LakeSnes) |
| `oracle/` | Small programs that answer the parity check's questions. These are not from the original project |
| `third_party/` | Opus, OpenGL and image loading |
| `other/` | Tools and notes of the original project |

`scripts/test-parity.sh` in the main folder builds what it needs from here. It puts
its programs in `build/`.

## Build and run it

The ROM, `zelda3_assets.dat` and `saves/` stay in the main folder, where the Rust
game uses them too. The [main README](../README.md#play-the-original-adventure) says how
to get the first two. With SDL2 installed, run this there:

```sh
make -C c zelda3
c/zelda3 --config c/zelda3.ini               # play
c/zelda3 --config c/zelda3.ini zelda3.sfc    # also run the original machine code and compare every frame
```

The files for Windows are left out here. The original project has them, and a
[wiki](https://github.com/snesrev/zelda3/wiki) with more help.
