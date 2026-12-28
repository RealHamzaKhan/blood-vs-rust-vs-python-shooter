# Python version

Pure Python raycaster, no numpy. Ceiling/floor rows use a bytes row-multiply
trick, everything else is per-pixel loops.

    python3 shooter.py bench 640 360 300
    python3 shooter.py frame out.ppm 104 640 360
    python3 shooter.py frames frames_py 180 640 360
