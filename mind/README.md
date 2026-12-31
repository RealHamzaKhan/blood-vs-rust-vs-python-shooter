# MIND version

Same shooter in MIND, std only, one file, one thread. It advances the same
scripted demo and draws a new RGB image for each frame: one ray for each
column, the same f64 calculation for each colour, nothing kept from the frame
before.

Needs mindc 0.10.9 and nothing else: its own backend writes the binary, with
no LLVM, no C compiler and no linker. On Linux x86-64, in an empty folder:

```sh
curl -LO https://github.com/star-ga/mind/releases/download/v0.10.9/mindc-linux-x64.tar.gz
curl -LO https://github.com/star-ga/mind/releases/download/v0.10.9/mindc-linux-x64.tar.gz.sha256
sha256sum -c mindc-linux-x64.tar.gz.sha256 && tar -xzf mindc-linux-x64.tar.gz
export PATH="$PWD:$PATH" && mindc --version
```

Build and run, in this folder:

```sh
mindc build main.mind --release --out shooter-bin
./shooter-bin bench 640 360 300
./shooter-bin bench 1280 720 300
./shooter-bin frame out.ppm 257 640 360
./shooter-bin frames frames_mind 540 640 360
```

540 of 540 frames at 640x360 are byte-identical to the Rust version. To check
it, write the frames of both and compare:

```sh
../rust/target/release/blood-shooter-rust frames frames_rs 540 640 360
for f in frames_rs/*.ppm; do cmp "$f" "frames_mind/${f##*/}" || break; done
```

Results and honest notes: [RESULTS.md](../RESULTS.md), MIND section.
