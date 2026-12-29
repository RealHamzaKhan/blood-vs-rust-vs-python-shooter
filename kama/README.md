# kama version

Same shooter, pure kama, std only, no C FFI. Single thread.
kama transpiles to C; the generated C is compiled by the system clang.

Needs kama 0.9.1331 (https://kama-lang.org).

```sh
kama build main.kama --release -o shooter-bin
./shooter-bin bench 640 360 300
./shooter-bin frame out.ppm 256 640 360
./shooter-bin frames frames_kama 540 640 360
```

Frame 256 is byte-identical to the Rust and Blood frame 256.
Results and honest notes: ../RESULTS.md, kama follow-up section.
