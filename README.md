# Blood Shooter: the same FPS game in Python, Rust, Blood, and kama

Blood is a new systems programming language from Anomaly, the team behind
OpenCode. First public release: 22 December 2026. It claims memory safety
without a garbage collector, no lifetime annotations, and a toolchain built
for AI agents.

So we built the same game three times and measured.

A Doom-style raycasting FPS: textured walls (brick, stone, metal door, all
procedural), distance fog, billboard enemy sprites that flash red when hit
and fall when killed, a rifle with bob, recoil and muzzle flash, HUD with a
hurt vignette, and a minimap. No game engine anywhere. The renderer is written
by hand in each language: DDA raycast per screen column, textured vertical
slices, sprite projection with a per-column z-buffer.

## The fairness rules

- Identical 16x16 map, player start, enemy positions, and waypoint route.
- Identical deterministic demo: the player steers through waypoints, enemies
  hunt the player, shots fire on a fixed timeline with scripted aim. No
  keyboard, so every language plays the exact same scene.
- Headless benchmark: render 300 demo frames into an in-memory RGB
  framebuffer at 640x360 and 1280x720. No window, no GPU.
- Python: pure Python renderer, no numpy. One trick, declared: ceiling and
  floor gradient rows are filled with a bytes row-multiply instead of a
  per-pixel loop. Walls, sprites, gun, and HUD are plain Python loops.
- Rust: std only, zero crates, PPM written by hand.
- Blood: std only, no packages.

Parity proof: the full 18-second demo (540 frames) ends at score 600,
health 64, ammo 47 in all three languages. The Blood and Rust frame-256
images are byte-identical files. Python differs only by a 1 to 2 px
muzzle-flash offset from libm rounding in the gun bob.

## Results

See [RESULTS.md](RESULTS.md) for exact commands and raw output.

| Language | 640x360 | 1280x720 | Lines | Build time | Binary |
|---|---|---|---|---|---|
| Python 3.12 | 6.56 fps | 1.62 fps | 401 | n/a | n/a |
| Rust 1.101 | 539.00 fps | 130.84 fps | 511 | 4.44s clean | 545,080 B |
| Blood 0.0.25 | 439.88 fps | 107.71 fps | 789 | 15.8s first v2 build, 0.82s cached | 250,624 B |
| kama 0.9.1331 | 416.22 fps | 103.98 fps | 743 | 3.29s clean | 64,112 B |

The kama row is from a follow-up session on 29 December 2026, when the
machine ran faster for everyone. In that same session Rust measured
635.16 / 155.86 fps and Blood 548.44 / 136.92 fps, so kama ran at about
66% of Rust speed and 76% of Blood speed, with by far the smallest
binary. Full same-session table and raw output in RESULTS.md.

Attempts to first working render (honest count, includes the fixes):
Python 2 (demo drove into a wall, then waypoint route), Rust 1,
Blood 2 checks for the full port after a 5-attempt API probe. Blood's
diagnostics named the exact fix each time, including the hint text.
kama: two probe programs, then the full port passed check on attempt 3
and its first render was byte-identical to Rust.

## Run it

Python:

```sh
python3 python/shooter.py bench 640 360 300
python3 python/shooter.py frame out.ppm 90 640 360
python3 python/shooter.py frames frames_py 540 640 360
```

Rust:

```sh
cd rust && cargo build --release
./target/release/blood-shooter-rust bench 640 360 300
```

Blood (needs Blood 0.0.25, https://github.com/anomalyco/blood):

```sh
cd blood && blood build -o shooter-bin
./shooter-bin bench 640 360 300
```

kama (needs kama 0.9.1331, https://kama-lang.org):

```sh
cd kama && kama build main.kama --release -o shooter-bin
./shooter-bin bench 640 360 300
```

Modes in all four: `bench [w h frames]`, `frame <out.ppm> [f] [w h]`,
`frames <dir> [count] [w h]`. Convert PPM frames to video with ffmpeg.

## Honest limits

- Blood is early pre-alpha (0.0.25). No backward compatibility before 1.0.
  This code may not compile on the next release.
- The Python renderer is deliberately pure Python. With numpy or pygame
  blitting it would be far faster. That is the point of the comparison:
  same algorithm, each language on its own.
- Headless framebuffer rendering measures CPU rendering only. A real window,
  GPU compositing, and input would change absolute numbers, not the ranking.
- One machine, a 4-core Linux VM, so absolute fps will differ on a
  desktop. Rust and Blood medians of 3 runs, Python single runs.
  Raw outputs in RESULTS.md.
- Blood needed more lines: no tuples-as-enemies, flat Vec<f64> state,
  explicit type annotations on float literals, static math calls. In return
  its binary is less than half the Rust binary size here.

## Licence

MIT. See [LICENSE](LICENSE).
