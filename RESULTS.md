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

## kama follow-up (29 December 2026)

A LinkedIn commenter, Matthew Sanders, creator of kama
(https://kama-lang.org, no-GC language that transpiles to C), suggested
testing kama too. Same shooter, single thread, same map/enemies/logic/
frames. Pure kama, std only, no C FFI. Transpiling to C is kama's normal
path; the generated C was compiled by the system clang 23.1.8 with
`kama build main.kama --release` (exact -O level not stated by the tool).

Install: the install script from kama-lang.org was read in full before
running. It downloads the release tarball from
github.com/cosmic-canopy/kama, verifies its sha256, and installs into
~/.kama with no sudo. Checksum ok. Version installed: kama 0.9.1331.
(tar printed ownership warnings on this VM and the script stopped before
creating the PATH symlink; the symlink and default-version file were
finished by hand, exactly as the script would have done.)

Parity: kama frame 256 is byte-identical to the Rust and Blood frame 256
(same md5). Bench frame 300: score=300 health=76 ammo=53. Full 540-frame
demo: score=600 health=64 ammo=47. Same as the other three.

Machine state differed from 28 December (everything ran faster), so Rust
and Blood were re-run interleaved in the same session, 3 runs each,
medians below. Compare within this session, not against the table above.

| Language | 640x360 fps | 640 ms/frame | 1280x720 fps | 1280 ms/frame | Lines | Build | Binary |
|---|---|---|---|---|---|---|---|
| Python 3.12 | 8.66 | 115.53 | not re-run | - | 401 | n/a | n/a |
| Rust 1.101 | 635.16 | 1.57 | 155.86 | 6.42 | 511 | 4.44s clean (28 Dec) | 545,080 B |
| Blood 0.0.25 | 548.44 | 1.82 | 136.92 | 7.30 | 789 | 15.8s first, 0.82s cached (28 Dec) | 250,624 B |
| kama 0.9.1331 | 416.22 | 2.40 | 103.98 | 9.62 | 743 | 3.29s clean | 64,112 B |

In this session kama ran at about 66% of Rust speed and about 76% of
Blood speed at both resolutions, about 48x Python at 640x360. Its binary
is by far the smallest: 64 KB, about a quarter of Blood's and an eighth
of Rust's. Matthew's claim of typically faster than Rust and Blood did
not hold on this workload; the smaller-binary claim held easily. One
workload, one machine, single thread: this says nothing about kama's
threading model or other workloads.

Raw output, 29 December session (interleaved runs):

```text
kama 640x360 frames=300 total=0.721s fps=416.22 ms/frame=2.40 score=300 health=76 ammo=53
rust 640x360 frames=300 total=0.473s fps=634.36 ms/frame=1.58 score=300 health=76 ammo=53
blood 640x360 frames=300 total_ms=547 fps_x100=54844 ms_per_frame_x100=182 score=300 health=76 ammo=53
kama 640x360 frames=300 total=0.726s fps=413.46 ms/frame=2.42 score=300 health=76 ammo=53
rust 640x360 frames=300 total=0.468s fps=640.42 ms/frame=1.56 score=300 health=76 ammo=53
blood 640x360 frames=300 total_ms=546 fps_x100=54945 ms_per_frame_x100=182 score=300 health=76 ammo=53
kama 640x360 frames=300 total=0.709s fps=422.98 ms/frame=2.36 score=300 health=76 ammo=53
rust 640x360 frames=300 total=0.472s fps=635.16 ms/frame=1.57 score=300 health=76 ammo=53
blood 640x360 frames=300 total_ms=547 fps_x100=54844 ms_per_frame_x100=182 score=300 health=76 ammo=53
kama 1280x720 frames=300 total=2.885s fps=103.98 ms/frame=9.62 score=300 health=76 ammo=53
rust 1280x720 frames=300 total=1.925s fps=155.86 ms/frame=6.42 score=300 health=76 ammo=53
blood 1280x720 frames=300 total_ms=2160 fps_x100=13888 ms_per_frame_x100=720 score=300 health=76 ammo=53
kama 1280x720 frames=300 total=2.873s fps=104.41 ms/frame=9.58 score=300 health=76 ammo=53
rust 1280x720 frames=300 total=1.920s fps=155.15 ms/frame=6.45 score=300 health=76 ammo=53
blood 1280x720 frames=300 total_ms=2206 fps_x100=13599 ms_per_frame_x100=735 score=300 health=76 ammo=53
kama 1280x720 frames=300 total=2.931s fps=102.35 ms/frame=9.77 score=300 health=76 ammo=53
rust 1280x720 frames=300 total=1.934s fps=155.15 ms/frame=6.45 score=300 health=76 ammo=53
blood 1280x720 frames=300 total_ms=2191 fps_x100=13692 ms_per_frame_x100=730 score=300 health=76 ammo=53
python 640x360 frames=300 total=34.660s fps=8.66 ms/frame=115.53 score=300 health=76 ammo=53
```

Attempts learning kama (honest count): two small probe programs first
(4 check attempts on probe 1: interpolation holes take only a name,
math imports are std::math::sin not std::math::scalar::sin, InlineArray
needs an initializer; 2 attempts on probe 2: match ownership). Full
port: check attempt 1 failed on `base` being a reserved word, attempt 2
gave 12 errors (locals may not shadow fields, string hand-offs need
give/copy), attempt 3 passed, first render byte-identical to Rust.
One fairness fix after the first benchmark: the map string was being
rebuilt on every solid() call; it is now a flat byte array built once,
like Rust's static map. That moved kama from 408.89 to 416.22 fps median.

comparison4.png: demo frame 256, four panels labelled with the
29 December session 640x360 fps.

## MIND follow-up (2026-12-31)

MIND is a compiled language from STARGA (https://mindlang.dev). Same shooter,
single thread, same map, enemies, route and frames, std only. Built with
mindc 0.10.9, for x86-64 Linux:

    mindc build main.mind --release --out shooter-bin

Measured on: Intel(R) Core(TM) Ultra 9 185H, 4 of its processors in a virtual machine, Ubuntu 24.04. Rust 1.101.0, Blood 0.0.25, kama 0.9.1331,
Python 3.12.3. All languages in the same session, runs in turns, median of
9 runs. These are our numbers on our machine. Please run it on yours and
put your numbers here. kama uses the system clang, as its README says.

| Language | 640x360 fps | 1280x720 fps | Lines | Build time | Binary |
|---|---|---|---|---|---|
| Python | 19.43 | 4.94 | 401 | n/a | n/a |
| Rust | 1,316.4 | 332.2 | 511 | 0.53s clean | 545,080 B |
| Blood | 1,083.0 | 268.1 | 789 | 1.15s clean | 346,528 B |
| kama | 893.2 | 221.3 | 743 | 1.59s clean | 64,112 B |
| MIND | 7,426.7 | 2,414.4 | 399 | 0.24s clean | 56,864 B |

Build time is clean, with the caches of all compilers empty. Every run draws
300 frames, Python once. fps is the line that each program prints, as in the
tables above: its own clock, one warm-up frame not timed. A clock from
outside, without the start of the program, agrees within 1 percent.

Parity: bench frame 300: score=300 health=76 ammo=53. Full 540-frame demo:
score=600 health=64 ammo=47. 540 of 540 frames are byte-identical to Rust.

Honest limits:
- 399 lines is `wc -l`, as for the others. The map is one long line there.
- Some steps are written in another way than in Rust: enemies are sorted by
  insertion, and the camera is calculated for each column. No step of the
  drawing is left out, and no frame is kept.
- The pixels, the depth buffer and the textures are blocks of raw memory. The
  program checks the index of each pixel write itself (`assert`), the compiler
  does not know the size of such a block.
- The binary is built by the own backend of mindc. The build needs no LLVM, no C
  compiler and no linker, only the mindc release.
- These numbers are from one kind of processor. Please run it on yours.
- MIND is before 1.0 and still being optimized. There is room for more speed.
  Its native code uses 128-bit SIMD here. 256-bit SIMD (AVX2) is planned for
  the next release.

Raw output:

```
mind 640x360 frames=300 total=0.042s fps=7110.46 ms/frame=0.14 score=300 health=76 ammo=53
rust 640x360 frames=300 total=0.231s fps=1297.21 ms/frame=0.77 score=300 health=76 ammo=53
blood 640x360 frames=300 total_ms=278 fps_x100=107913 ms_per_frame_x100=92 score=300 health=76 ammo=53 warm=691200
kama 640x360 frames=300 total=0.327s fps=916.53 ms/frame=1.09 score=300 health=76 ammo=53
kama 640x360 frames=300 total=0.336s fps=893.17 ms/frame=1.12 score=300 health=76 ammo=53
blood 640x360 frames=300 total_ms=276 fps_x100=108695 ms_per_frame_x100=92 score=300 health=76 ammo=53 warm=691200
rust 640x360 frames=300 total=0.282s fps=1064.77 ms/frame=0.94 score=300 health=76 ammo=53
mind 640x360 frames=300 total=0.040s fps=7507.71 ms/frame=0.13 score=300 health=76 ammo=53
mind 640x360 frames=300 total=0.041s fps=7407.39 ms/frame=0.14 score=300 health=76 ammo=53
rust 640x360 frames=300 total=0.225s fps=1331.06 ms/frame=0.75 score=300 health=76 ammo=53
blood 640x360 frames=300 total_ms=284 fps_x100=105633 ms_per_frame_x100=94 score=300 health=76 ammo=53 warm=691200
kama 640x360 frames=300 total=0.329s fps=910.71 ms/frame=1.10 score=300 health=76 ammo=53
kama 640x360 frames=300 total=0.345s fps=868.89 ms/frame=1.15 score=300 health=76 ammo=53
blood 640x360 frames=300 total_ms=298 fps_x100=100671 ms_per_frame_x100=99 score=300 health=76 ammo=53 warm=691200
rust 640x360 frames=300 total=0.250s fps=1199.74 ms/frame=0.83 score=300 health=76 ammo=53
mind 640x360 frames=300 total=0.043s fps=6914.66 ms/frame=0.14 score=300 health=76 ammo=53
mind 640x360 frames=300 total=0.040s fps=7426.73 ms/frame=0.13 score=300 health=76 ammo=53
rust 640x360 frames=300 total=0.225s fps=1333.43 ms/frame=0.75 score=300 health=76 ammo=53
blood 640x360 frames=300 total_ms=276 fps_x100=108695 ms_per_frame_x100=92 score=300 health=76 ammo=53 warm=691200
kama 640x360 frames=300 total=0.339s fps=885.66 ms/frame=1.13 score=300 health=76 ammo=53
kama 640x360 frames=300 total=0.336s fps=893.72 ms/frame=1.12 score=300 health=76 ammo=53
blood 640x360 frames=300 total_ms=276 fps_x100=108695 ms_per_frame_x100=92 score=300 health=76 ammo=53 warm=691200
rust 640x360 frames=300 total=0.223s fps=1343.73 ms/frame=0.74 score=300 health=76 ammo=53
mind 640x360 frames=300 total=0.039s fps=7630.40 ms/frame=0.13 score=300 health=76 ammo=53
mind 640x360 frames=300 total=0.040s fps=7469.75 ms/frame=0.13 score=300 health=76 ammo=53
rust 640x360 frames=300 total=0.228s fps=1316.38 ms/frame=0.76 score=300 health=76 ammo=53
blood 640x360 frames=300 total_ms=277 fps_x100=108303 ms_per_frame_x100=92 score=300 health=76 ammo=53 warm=691200
kama 640x360 frames=300 total=0.335s fps=896.06 ms/frame=1.12 score=300 health=76 ammo=53
kama 640x360 frames=300 total=0.336s fps=892.98 ms/frame=1.12 score=300 health=76 ammo=53
blood 640x360 frames=300 total_ms=276 fps_x100=108695 ms_per_frame_x100=92 score=300 health=76 ammo=53 warm=691200
rust 640x360 frames=300 total=0.225s fps=1334.04 ms/frame=0.75 score=300 health=76 ammo=53
mind 640x360 frames=300 total=0.040s fps=7525.46 ms/frame=0.13 score=300 health=76 ammo=53
mind 640x360 frames=300 total=0.041s fps=7390.64 ms/frame=0.14 score=300 health=76 ammo=53
rust 640x360 frames=300 total=0.232s fps=1293.42 ms/frame=0.77 score=300 health=76 ammo=53
blood 640x360 frames=300 total_ms=283 fps_x100=106007 ms_per_frame_x100=94 score=300 health=76 ammo=53 warm=691200
kama 640x360 frames=300 total=0.338s fps=888.68 ms/frame=1.13 score=300 health=76 ammo=53
python 640x360 frames=300 total=15.438s fps=19.43 ms/frame=51.46 score=300 health=76 ammo=53
mind 1280x720 frames=300 total=0.121s fps=2483.29 ms/frame=0.40 score=300 health=76 ammo=53
rust 1280x720 frames=300 total=0.884s fps=339.38 ms/frame=2.95 score=300 health=76 ammo=53
blood 1280x720 frames=300 total_ms=1096 fps_x100=27372 ms_per_frame_x100=365 score=300 health=76 ammo=53 warm=2764800
kama 1280x720 frames=300 total=1.348s fps=222.62 ms/frame=4.49 score=300 health=76 ammo=53
kama 1280x720 frames=300 total=1.355s fps=221.34 ms/frame=4.52 score=300 health=76 ammo=53
blood 1280x720 frames=300 total_ms=1128 fps_x100=26595 ms_per_frame_x100=376 score=300 health=76 ammo=53 warm=2764800
rust 1280x720 frames=300 total=0.885s fps=338.89 ms/frame=2.95 score=300 health=76 ammo=53
mind 1280x720 frames=300 total=0.123s fps=2435.77 ms/frame=0.41 score=300 health=76 ammo=53
mind 1280x720 frames=300 total=0.125s fps=2408.39 ms/frame=0.42 score=300 health=76 ammo=53
rust 1280x720 frames=300 total=0.891s fps=336.70 ms/frame=2.97 score=300 health=76 ammo=53
blood 1280x720 frames=300 total_ms=1101 fps_x100=27247 ms_per_frame_x100=367 score=300 health=76 ammo=53 warm=2764800
kama 1280x720 frames=300 total=1.320s fps=227.31 ms/frame=4.40 score=300 health=76 ammo=53
kama 1280x720 frames=300 total=1.415s fps=211.96 ms/frame=4.72 score=300 health=76 ammo=53
blood 1280x720 frames=300 total_ms=1097 fps_x100=27347 ms_per_frame_x100=365 score=300 health=76 ammo=53 warm=2764800
rust 1280x720 frames=300 total=0.922s fps=325.51 ms/frame=3.07 score=300 health=76 ammo=53
mind 1280x720 frames=300 total=0.123s fps=2438.71 ms/frame=0.41 score=300 health=76 ammo=53
mind 1280x720 frames=300 total=0.124s fps=2414.37 ms/frame=0.41 score=300 health=76 ammo=53
rust 1280x720 frames=300 total=0.895s fps=335.04 ms/frame=2.98 score=300 health=76 ammo=53
blood 1280x720 frames=300 total_ms=1096 fps_x100=27372 ms_per_frame_x100=365 score=300 health=76 ammo=53 warm=2764800
kama 1280x720 frames=300 total=1.347s fps=222.68 ms/frame=4.49 score=300 health=76 ammo=53
kama 1280x720 frames=300 total=1.403s fps=213.83 ms/frame=4.68 score=300 health=76 ammo=53
blood 1280x720 frames=300 total_ms=1129 fps_x100=26572 ms_per_frame_x100=376 score=300 health=76 ammo=53 warm=2764800
rust 1280x720 frames=300 total=0.906s fps=331.23 ms/frame=3.02 score=300 health=76 ammo=53
mind 1280x720 frames=300 total=0.124s fps=2427.57 ms/frame=0.41 score=300 health=76 ammo=53
mind 1280x720 frames=300 total=0.127s fps=2358.95 ms/frame=0.42 score=300 health=76 ammo=53
rust 1280x720 frames=300 total=0.914s fps=328.37 ms/frame=3.05 score=300 health=76 ammo=53
blood 1280x720 frames=300 total_ms=1129 fps_x100=26572 ms_per_frame_x100=376 score=300 health=76 ammo=53 warm=2764800
kama 1280x720 frames=300 total=1.354s fps=221.51 ms/frame=4.51 score=300 health=76 ammo=53
kama 1280x720 frames=300 total=1.506s fps=199.23 ms/frame=5.02 score=300 health=76 ammo=53
blood 1280x720 frames=300 total_ms=1147 fps_x100=26155 ms_per_frame_x100=382 score=300 health=76 ammo=53 warm=2764800
rust 1280x720 frames=300 total=0.911s fps=329.38 ms/frame=3.04 score=300 health=76 ammo=53
mind 1280x720 frames=300 total=0.126s fps=2380.39 ms/frame=0.42 score=300 health=76 ammo=53
mind 1280x720 frames=300 total=0.128s fps=2346.50 ms/frame=0.43 score=300 health=76 ammo=53
rust 1280x720 frames=300 total=0.903s fps=332.18 ms/frame=3.01 score=300 health=76 ammo=53
blood 1280x720 frames=300 total_ms=1119 fps_x100=26809 ms_per_frame_x100=373 score=300 health=76 ammo=53 warm=2764800
kama 1280x720 frames=300 total=1.473s fps=203.62 ms/frame=4.91 score=300 health=76 ammo=53
python 1280x720 frames=300 total=60.770s fps=4.94 ms/frame=202.57 score=300 health=76 ammo=53
build from empty caches, seconds: mind 0.24; rust 0.53; blood 1.15; kama 1.59
```
