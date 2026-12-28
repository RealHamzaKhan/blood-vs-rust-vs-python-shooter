# Results

Machine: Linux x86_64 VM, 4 cores. Date: 28 December 2026.
Versions: Python 3.12.3, rustc 1.101.0 (release, opt-level 3), Blood 0.0.25.
Method: headless, render 300 deterministic demo frames into an in-memory RGB
framebuffer, one warm-up frame not timed. Rust and Blood: 3 runs each,
median reported, all runs listed. Python: 1 run each.

Demo v2 (polish pass, same in all 3): player runs the waypoint route at
3.4 units/s with a strafe sway, 10 enemies hunt at 1.05 units/s, a shot
about every 1.1 s at the nearest visible enemy (line-of-sight checked,
1.2 to 10 units), enemies flash red when hit and fall with a blood pool
when killed, red edge flash when the player is hurt. The 18-second demo
(540 frames) ends at score 600, health 64, ammo 47 in all three languages.

## Headline table

| Language | 640x360 fps | 640 ms/frame | 1280x720 fps | 1280 ms/frame | Lines | Build | Binary |
|---|---|---|---|---|---|---|---|
| Python | 6.56 | 152.55 | 1.62 | 616.50 | 401 | n/a | n/a |
| Rust | 539.00 | 1.86 | 130.84 | 7.64 | 511 | 4.44s clean | 545,080 B |
| Blood | 439.88 | 2.27 | 107.71 | 9.28 | 789 | 15.8s first v2 build, 0.82s cached rebuild | 250,624 B |

Blood is about 82% of Rust speed at both resolutions in this renderer,
about 67x Python at 640x360, with a binary less than half the Rust size.
It took about 1.5x the lines of Rust. Numbers are lower than the first
version because the demo now renders 10 hunting enemies, hit/death
effects, and line-of-sight checks. Same workload in all three.

## Raw benchmark output

Commands:

```sh
python3 python/shooter.py bench 640 360 300
python3 python/shooter.py bench 1280 720 300
rust/target/release/blood-shooter-rust bench 640 360 300
rust/target/release/blood-shooter-rust bench 1280 720 300
blood/shooter-bin bench 640 360 300
blood/shooter-bin bench 1280 720 300
```

```text
python 640x360 frames=300 total=45.766s fps=6.56 ms/frame=152.55 score=300 health=76 ammo=53
python 1280x720 frames=300 total=184.950s fps=1.62 ms/frame=616.50 score=300 health=76 ammo=53

rust 640x360 frames=300 total=0.557s fps=539.00 ms/frame=1.86 score=300 health=76 ammo=53
rust 640x360 frames=300 total=0.554s fps=541.30 ms/frame=1.85 score=300 health=76 ammo=53
rust 640x360 frames=300 total=0.591s fps=508.01 ms/frame=1.97 score=300 health=76 ammo=53
rust 1280x720 frames=300 total=2.293s fps=130.84 ms/frame=7.64 score=300 health=76 ammo=53
rust 1280x720 frames=300 total=2.278s fps=130.51 ms/frame=7.66 score=300 health=76 ammo=53
rust 1280x720 frames=300 total=2.299s fps=131.71 ms/frame=7.59 score=300 health=76 ammo=53

blood 640x360 frames=300 total_ms=682 fps_x100=43988 ms_per_frame_x100=227 score=300 health=76 ammo=53
blood 640x360 frames=300 total_ms=687 fps_x100=43668 ms_per_frame_x100=229 score=300 health=76 ammo=53
blood 640x360 frames=300 total_ms=682 fps_x100=43988 ms_per_frame_x100=227 score=300 health=76 ammo=53
blood 1280x720 frames=300 total_ms=2785 fps_x100=10771 ms_per_frame_x100=928 score=300 health=76 ammo=53
blood 1280x720 frames=300 total_ms=2736 fps_x100=10964 ms_per_frame_x100=912 score=300 health=76 ammo=53
blood 1280x720 frames=300 total_ms=2816 fps_x100=10653 ms_per_frame_x100=938 score=300 health=76 ammo=53
```

Blood prints fps_x100 and ms_per_frame_x100 (scaled integers) instead of
floats. 43988 means 439.88 fps.

## Build times and sizes

```sh
cd rust && cargo clean && time cargo build --release   # 4.44s, binary 545,080 B
cd blood && time blood build -o shooter-bin             # 15.8s first v2 build, 0.82s cached rebuild, binary 250,624 B
wc -l python/shooter.py rust/src/main.rs blood/main.blood
# 401 python, 511 rust, 789 blood
```

## Attempts to first working render

- Python: 2. First render worked but the scripted demo drove into a wall
  (flat magnified texture, score stayed 0). Fixed with a waypoint route,
  texture noise, smaller muzzle flash, scripted aim.
- Rust: 1. Compiled and rendered first try, score/health matched Python.
- Blood: a 5-attempt API probe first (Vec assignment, math, args, timer:
  lessons were annotate f64 literals, static std.f64.* calls, static
  Timer.elapsed_ms(t), ${g.field} braces in interpolation). Then the full
  port: check attempt 1 gave 3 errors, each diagnostic named the exact fix;
  attempt 2 check ok, build ok, first render correct. `blood lint`: 0 findings.
- Polish pass (demo v2): Python tuned first (line-of-sight aim, gun above
  HUD), Rust port compiled after 1 borrow fix, Blood port after 1 type fix
  (u8 division already u8). No blockers.

## Parity proof

- Bench frame 300, all three: score=300 health=76 ammo=53.
- Full 540-frame demo, all three: score=600 health=64 ammo=47.
- `cmp frames_rs/frame_0256.ppm frames_bl/frame_0256.ppm`: identical.
  Blood and Rust produce byte-identical frames.
- Python frame 256 differs from Rust/Blood only in the muzzle-flash star,
  offset 1 to 2 px from a libm sin/cos rounding difference in gun bob.
  Game state is identical.
- comparison.png: demo frame 256, three panels labelled with median
  640x360 fps. comparison.mp4: 540 demo frames per language, 30 fps,
  18 seconds, 640x1080 stacked, labels burned in, silent.
  gameplay-blood.mp4: Blood only, 540 frames, 18 seconds, 1280x720
  (nearest-neighbour upscale of the 640x360 render), silent.

## Honest limits

- Blood 0.0.25 is early pre-alpha, no backward compatibility before 1.0.
- Python renderer is pure Python by design (no numpy). One declared trick:
  ceiling/floor gradient rows use a bytes row-multiply. Everything else is
  per-pixel Python loops.
- Headless CPU framebuffer only. No window, GPU, or input in the numbers.
- One machine (a 4-core VM, so absolute fps will differ on a desktop).
  Rust/Blood medians of 3, Python single runs.
