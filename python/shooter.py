#!/usr/bin/env python3
"""Blood Shooter, Python version. Doom-style raycaster, pure Python, no numpy.
Same spec as the Rust and Blood versions: same map, demo timeline, renderer.
Modes: bench [w h frames] | frames <dir> [count] [w h] | frame <out.ppm> [f] [w h]
"""
import math, os, sys, time

MAP = [
    "1111111111111111",
    "1000000000000001",
    "1000111000330001",
    "1000100000300001",
    "1000100220300101",
    "1000000220000101",
    "1003300000000001",
    "1003000111100001",
    "1000000100103301",
    "1022000100103001",
    "1020000000100001",
    "1000111000111001",
    "1000100000000001",
    "1000100333011101",
    "1000000000000001",
    "1111111111111111",
]
ENEMY_START = [(7.5, 2.5), (12.5, 5.5), (5.5, 8.5), (13.5, 11.5), (3.5, 12.5),
               (10.5, 13.5), (13.5, 2.5), (1.5, 8.5), (8.5, 12.5), (6.5, 14.5)]
WAYPOINTS = [(3.5,2.5),(3.5,1.5),(13.5,1.5),(12.5,1.5),(12.5,7.5),(11.5,7.5),(11.5,6.5),(5.5,6.5),(5.5,7.5),(4.5,7.5),(4.5,10.5),(3.5,10.5),(3.5,11.5),(2.5,11.5),(2.5,12.5),(3.5,12.5),(3.5,14.5),(13.5,14.5),(2.5,14.5)]
FONT = {  # 3x5 digits + a few letters
    '0': "111101101101111", '1': "010010010010111", '2': "111001111100111",
    '3': "111001111001111", '4': "101101111001001", '5': "111100111001111",
    '6': "111100111101111", '7': "111001001010010", '8': "111101111101111",
    '9': "111101111001111", 'H': "101101111101101", 'P': "111101111100100",
    'A': "111101111101101", 'M': "101111111101101", 'O': "111101101101111",
    'S': "111100111001111", 'C': "111100100100111", 'R': "111101111110101",
    'E': "111100111100111", ' ': "000000000000000", ':': "000010000010000",
}

def make_textures():
    """3 procedural 64x64 wall textures: 1=brick, 2=stone, 3=metal door."""
    tex = []
    for kind in (1, 2, 3):
        t = bytearray(64 * 64 * 3)
        for y in range(64):
            for x in range(64):
                if kind == 1:  # brick with mortar lines, per-brick tint
                    row, off = y // 8, (32 if (y // 8) % 2 else 0)
                    mortar = (y % 8 == 0) or ((x + off) % 32 == 0)
                    tint = ((x + off) // 32 * 37 + row * 17) % 40
                    n = (x * 73 + y * 149) % 26
                    r, g, b = (132, 126, 118) if mortar else (150 + tint + n, 56 + tint // 2 + n // 2, 44 + n // 3)
                elif kind == 2:  # stone blocks with noise
                    mortar = (y % 16 == 0) or (x % 16 == 0)
                    n = (x * 73 + y * 149) % 36
                    r, g, b = (70, 72, 78) if mortar else (105 + n, 108 + n, 118 + n)
                else:  # metal door: panels, rivets, hazard stripe
                    panel = (x % 32 == 0) or (y % 32 == 0)
                    rivet = (x % 32 in (3, 28)) and (y % 32 in (3, 28))
                    hazard = y >= 52 and ((x + y) // 8) % 2 == 0
                    if hazard: r, g, b = (220, 170, 30)
                    elif rivet: r, g, b = (200, 205, 215)
                    elif panel: r, g, b = (52, 58, 66)
                    else:
                        n = (x * 31 + y * 57) % 18
                        r, g, b = (88 + n, 98 + n, 112 + n)
                i = (y * 64 + x) * 3
                t[i], t[i + 1], t[i + 2] = r, g, b
        tex.append(bytes(t))
    return tex

def make_enemy_sprite():
    """Procedural 64x64 robot/demon sprite, RGBA-ish: (rgb bytes, alpha bytearray)."""
    rgb = bytearray(64 * 64 * 3); alpha = bytearray(64 * 64)
    for y in range(64):
        for x in range(64):
            cx = abs(x - 31.5)
            head = 8 <= y < 26 and cx < 11
            horn = y < 12 and 9 < cx < 16 and y > cx - 8
            torso = 26 <= y < 48 and cx < 14 - (y - 26) // 6
            arm = 28 <= y < 46 and 14 <= cx < 19
            leg = 48 <= y < 63 and (3 < cx < 9)
            eye = 15 <= y < 19 and 3 < cx < 8
            mouth = 21 <= y < 24 and cx < 7 and (x % 3 != 0)
            core = 32 <= y < 40 and cx < 5
            if eye: c = (255, 40, 30)
            elif mouth: c = (240, 230, 200)
            elif core: c = (255, 140, 20)
            elif head: c = (150, 42, 44)
            elif horn: c = (210, 195, 170)
            elif torso: c = (110, 34, 40) if (y // 4) % 2 else (128, 40, 46)
            elif arm or leg: c = (74, 30, 36)
            else: continue
            i = (y * 64 + x) * 3
            rgb[i], rgb[i + 1], rgb[i + 2] = c
            alpha[y * 64 + x] = 1
    return bytes(rgb), alpha

TEX = make_textures()
SPRITE, SPRITE_A = make_enemy_sprite()

class Game:
    def __init__(self):
        self.px, self.py, self.ang = 2.5, 2.5, 0.0
        # enemy fields: x, y, hp, hit-flash timer, death-fall timer
        self.enemies = [[x, y, 2, 0, 0] for x, y in ENEMY_START]
        self.health, self.ammo, self.score = 100, 60, 0
        self.frame = 0; self.flash = 0; self.hitmark = 0; self.hurt = 0
        self.bob = 0.0; self.wp = 0
    def solid(self, x, y):
        return MAP[int(y)][int(x)] != '0'
    def los(self, ex, ey):
        # line of sight: sample the segment, blocked by any wall cell
        dx, dy = ex - self.px, ey - self.py
        steps = int(math.hypot(dx, dy) * 10) + 1
        for i in range(1, steps):
            t = i / steps
            if self.solid(self.px + dx * t, self.py + dy * t): return False
        return True
    def step(self):
        f = self.frame; dt = 1.0 / 30.0
        # scripted demo: steer through fixed waypoints (identical in all 3)
        tx, ty = WAYPOINTS[self.wp % len(WAYPOINTS)]
        if math.hypot(tx - self.px, ty - self.py) < 0.35: self.wp += 1
        want = math.atan2(ty - self.py, tx - self.px)
        da = (want - self.ang + math.pi) % (2 * math.pi) - math.pi
        self.ang += max(-3.4 * dt, min(3.4 * dt, da))
        fwd = 1.0 if abs(da) < 0.9 else 0.35
        # fast run plus a visible strafe sway, identical in all 3
        strafe = math.sin(f * 0.10) * 0.85
        vx = (math.cos(self.ang) * fwd * 3.4 - math.sin(self.ang) * strafe) * dt
        vy = (math.sin(self.ang) * fwd * 3.4 + math.cos(self.ang) * strafe) * dt
        if not self.solid(self.px + vx * 3, self.py): self.px += vx
        if not self.solid(self.px, self.py + vy * 3): self.py += vy
        self.bob += dt * 11.0
        self.hurt = max(0, self.hurt - 1)
        # enemies hunt the player, fast enough to stay in the action
        for e in self.enemies:
            e[3] = max(0, e[3] - 1)
            if e[2] <= 0:
                e[4] = max(0, e[4] - 1); continue
            dx, dy = self.px - e[0], self.py - e[1]
            d = math.hypot(dx, dy)
            if d > 1.3:
                mx, my = dx / d * 1.05 * dt, dy / d * 1.05 * dt
                if not self.solid(e[0] + mx * 3, e[1]): e[0] += mx
                if not self.solid(e[0], e[1] + my * 3): e[1] += my
            elif f % 24 == 0 and self.health > 10:
                self.health -= 3; self.hurt = 9
        # scripted shooting: a shot about every 1.1 seconds, only with a target
        self.flash = max(0, self.flash - 1); self.hitmark = max(0, self.hitmark - 1)
        if f % 34 == 17 and self.ammo > 0:
            # scripted aim: snap toward nearest living enemy within 10 units
            near = [e for e in self.enemies if e[2] > 0 and 1.2 < math.hypot(e[0]-self.px, e[1]-self.py) < 10
                    and self.los(e[0], e[1])]
            if near:
                e = min(near, key=lambda e: (e[0]-self.px)**2 + (e[1]-self.py)**2)
                self.ang = math.atan2(e[1]-self.py, e[0]-self.px)
                self.ammo -= 1; self.flash = 4
                best, bestd = None, 1e9
                for e in self.enemies:
                    if e[2] <= 0: continue
                    dx, dy = e[0] - self.px, e[1] - self.py
                    d = math.hypot(dx, dy)
                    da = abs((math.atan2(dy, dx) - self.ang + math.pi) % (2 * math.pi) - math.pi)
                    if da < 0.40 and d < bestd and self.los(e[0], e[1]): best, bestd = e, d
                if best is not None:
                    best[2] -= 1; best[3] = 7; self.hitmark = 6
                    if best[2] <= 0:
                        self.score += 100; best[4] = 20
        self.frame += 1

def render(g, w, h):
    fb = bytearray(w * h * 3)
    horizon = h // 2
    # ceiling + floor gradient rows (bytes row-fill trick, noted in README)
    for y in range(h):
        if y < horizon:
            t = y / horizon
            r, gg, b = int(18 + 40 * t), int(20 + 34 * t), int(34 + 44 * t)
        else:
            t = (y - horizon) / (h - horizon)
            r, gg, b = int(96 * t + 14), int(70 * t + 10), int(48 * t + 8)
        row = bytes((r, gg, b)) * w
        fb[y * w * 3:(y + 1) * w * 3] = row
    dirx, diry = math.cos(g.ang), math.sin(g.ang)
    planex, planey = -diry * 0.66, dirx * 0.66
    zbuf = [1e9] * w
    for x in range(w):
        cam = 2.0 * x / w - 1.0
        rdx, rdy = dirx + planex * cam, diry + planey * cam
        mx, my = int(g.px), int(g.py)
        ddx = abs(1.0 / rdx) if rdx != 0 else 1e30
        ddy = abs(1.0 / rdy) if rdy != 0 else 1e30
        stepx = 1 if rdx > 0 else -1
        stepy = 1 if rdy > 0 else -1
        sdx = (g.px - mx) * ddx if rdx < 0 else (mx + 1.0 - g.px) * ddx
        sdy = (g.py - my) * ddy if rdy < 0 else (my + 1.0 - g.py) * ddy
        side, cell = 0, '1'
        for _ in range(64):
            if sdx < sdy: sdx += ddx; mx += stepx; side = 0
            else: sdy += ddy; my += stepy; side = 1
            if MAP[my][mx] != '0':
                cell = MAP[my][mx]; break
        dist = (sdx - ddx) if side == 0 else (sdy - ddy)
        dist = max(dist, 0.05)
        zbuf[x] = dist
        line_h = int(h / dist)
        y0 = max(0, horizon - line_h // 2); y1 = min(h, horizon + line_h // 2)
        wallx = (g.py + dist * rdy) if side == 0 else (g.px + dist * rdx)
        wallx -= math.floor(wallx)
        tx = int(wallx * 64) % 64
        tex = TEX[int(cell) - 1]
        fog = max(0.12, 1.0 / (1.0 + dist * 0.16))
        shade = fog * (0.72 if side == 1 else 1.0)
        step = 64.0 / line_h
        tpos = (y0 - horizon + line_h // 2) * step
        for y in range(y0, y1):
            ty = int(tpos) % 64; tpos += step
            si = (ty * 64 + tx) * 3; di = (y * w + x) * 3
            fb[di] = int(tex[si] * shade)
            fb[di + 1] = int(tex[si + 1] * shade)
            fb[di + 2] = int(tex[si + 2] * shade)
    # enemy sprites, far to near, z-buffered per column
    inv_det = 1.0 / (planex * diry - dirx * planey)
    order = sorted((e for e in g.enemies if e[2] > 0 or e[4] > 0),
                   key=lambda e: -((e[0] - g.px) ** 2 + (e[1] - g.py) ** 2))
    for e in order:
        rx, ry = e[0] - g.px, e[1] - g.py
        tx_ = inv_det * (diry * rx - dirx * ry)
        ty_ = inv_det * (-planey * rx + planex * ry)
        if ty_ <= 0.15: continue
        screen_x = int((w / 2) * (1 + tx_ / ty_))
        size = int(h / ty_)
        # dying enemies fall: sink down and darken over 20 frames
        fall = (20 - e[4]) * size // 40 if e[2] <= 0 else 0
        top = horizon - size // 2 + size // 8 + fall
        y0 = max(0, top); y1 = min(h, horizon + size // 2 + size // 8 + fall)
        x0 = max(0, screen_x - size // 2); x1 = min(w, screen_x + size // 2)
        fog = max(0.15, 1.0 / (1.0 + ty_ * 0.14))
        if e[2] <= 0: fog = fog * e[4] / 20.0
        for x in range(x0, x1):
            if ty_ >= zbuf[x]: continue
            sx = int((x - (screen_x - size // 2)) * 64 / size)
            if sx < 0 or sx >= 64: continue
            for y in range(y0, y1):
                sy = int((y - top) * 64 / size)
                if sy < 0 or sy >= 64 or not SPRITE_A[sy * 64 + sx]: continue
                si = (sy * 64 + sx) * 3; di = (y * w + x) * 3
                if e[3] > 0:  # hit flash: sprite blown out toward red
                    fb[di] = min(255, SPRITE[si] + 150)
                    fb[di + 1] = SPRITE[si + 1] // 3
                    fb[di + 2] = SPRITE[si + 2] // 3
                else:
                    fb[di] = int(SPRITE[si] * fog)
                    fb[di + 1] = int(SPRITE[si + 1] * fog)
                    fb[di + 2] = int(SPRITE[si + 2] * fog)
        if e[2] <= 0 and e[4] > 0:  # blood splat pool at the feet
            fy = horizon + size // 2 + size // 8
            rect(fb, w, h, screen_x - size // 3, fy, screen_x + size // 3,
                 fy + max(2, size // 24), (140, 16, 16))
    draw_gun(g, fb, w, h)
    draw_hud(g, fb, w, h)
    return fb

def rect(fb, w, h, x0, y0, x1, y1, c):
    x0, y0, x1, y1 = max(0, x0), max(0, y0), min(w, x1), min(h, y1)
    row = bytes(c) * max(0, x1 - x0)
    for y in range(y0, y1):
        fb[(y * w + x0) * 3:(y * w + x1) * 3] = row

def draw_gun(g, fb, w, h):
    # Rifle seen from behind: barrel, muzzle brake, sight, receiver, magazine,
    # grip, hands. Integer geometry only, identical in all 3 languages.
    bobx = int(math.sin(g.bob) * w * 0.010)
    boby = int(abs(math.cos(g.bob)) * h * 0.020)
    kick = g.flash * h // 90  # recoil kick while firing
    cx, base = w // 2 + bobx, h - h // 15 + boby + kick
    gw, gh = w // 4, h // 2
    top = base - gh
    dark, mid, lite = (26, 28, 34), (52, 56, 66), (128, 138, 152)
    # barrel: narrow, with a wider muzzle brake near the top
    rect(fb, w, h, cx - gw // 16, top, cx + gw // 16, top + gh * 2 // 5, dark)
    rect(fb, w, h, cx - gw // 16, top, cx - gw // 32, top + gh * 2 // 5, lite)
    rect(fb, w, h, cx - gw // 10, top + gh // 12, cx + gw // 10, top + gh // 6, mid)
    rect(fb, w, h, cx - gw // 10, top + gh // 12, cx + gw // 10, top + gh // 12 + 2, lite)
    # front sight: centre post with two side guards
    rect(fb, w, h, cx - 1, top - gh // 14, cx + 2, top, dark)
    rect(fb, w, h, cx - gw // 9, top - gh // 18, cx - gw // 9 + 3, top + gh // 20, dark)
    rect(fb, w, h, cx + gw // 9 - 3, top - gh // 18, cx + gw // 9, top + gh // 20, dark)
    # handguard with vent holes
    rect(fb, w, h, cx - gw // 7, top + gh * 2 // 5, cx + gw // 7, top + gh * 3 // 5, (40, 44, 52))
    for i in range(4):
        vy = top + gh * 2 // 5 + 4 + i * gh // 22
        rect(fb, w, h, cx - gw // 10, vy, cx - gw // 20, vy + 3, (14, 15, 18))
        rect(fb, w, h, cx + gw // 20, vy, cx + gw // 10, vy + 3, (14, 15, 18))
    # receiver: trapezoid widening toward the camera, side shading + top ridge
    for i in range(gh * 2 // 5):
        half = gw // 5 + i * gw // (gh * 2)
        y = top + gh * 3 // 5 + i
        rect(fb, w, h, cx - half, y, cx + half, y + 1, mid)
        rect(fb, w, h, cx - half, y, cx - half + 3, y + 1, lite)
        rect(fb, w, h, cx + half - 4, y, cx + half, y + 1, dark)
        rect(fb, w, h, cx - 2, y, cx + 2, y + 1, (86, 94, 108))
    # magazine: angled block below-left of receiver, stepped
    for i in range(5):
        mx = cx - gw // 6 - i * gw // 40
        my = base - gh // 4 + i * gh // 16
        rect(fb, w, h, mx, my, mx + gw // 6, my + gh // 14, (34, 36, 42))
    # grip + hands at bottom right / left
    rect(fb, w, h, cx + gw // 8, base - gh // 5, cx + gw // 3, base, (58, 40, 30))
    rect(fb, w, h, cx + gw // 10, base - gh // 7, cx + gw // 3 + 4, base, (196, 150, 112))
    rect(fb, w, h, cx - gw // 3 - 4, base - gh // 8, cx - gw // 9, base, (186, 142, 104))
    if g.flash > 0:  # muzzle flash star at the barrel tip
        fy = top - gh // 16; r = h // 11
        for dy in range(-r, r):
            span = r - abs(dy)
            if (dy // 3) % 2 == 0: span //= 2
            rect(fb, w, h, cx - span, fy + dy, cx + span, fy + dy + 1, (255, 196, 64))
        rect(fb, w, h, cx - r // 3, fy - r // 3, cx + r // 3, fy + r // 3, (255, 244, 200))

def text(fb, w, h, s, x, y, scale, c):
    for ch in s:
        glyph = FONT.get(ch, FONT[' '])
        for gy in range(5):
            for gx in range(3):
                if glyph[gy * 3 + gx] == '1':
                    rect(fb, w, h, x + gx * scale, y + gy * scale,
                         x + (gx + 1) * scale, y + (gy + 1) * scale, c)
        x += 4 * scale

def draw_hud(g, fb, w, h):
    s = max(2, h // 180)
    if g.hurt > 0:  # red edge flash when an enemy hits you
        t = max(3, h // 60)
        rect(fb, w, h, 0, 0, w, t, (180, 20, 20))
        rect(fb, w, h, 0, h - t, w, h, (180, 20, 20))
        rect(fb, w, h, 0, 0, t, h, (180, 20, 20))
        rect(fb, w, h, w - t, 0, w, h, (180, 20, 20))
    # crosshair (+ red hitmarker)
    c = (255, 60, 40) if g.hitmark > 0 else (235, 235, 235)
    rect(fb, w, h, w // 2 - 10, h // 2 - 1, w // 2 - 3, h // 2 + 1, c)
    rect(fb, w, h, w // 2 + 3, h // 2 - 1, w // 2 + 10, h // 2 + 1, c)
    rect(fb, w, h, w // 2 - 1, h // 2 - 10, w // 2 + 1, h // 2 - 3, c)
    rect(fb, w, h, w // 2 - 1, h // 2 + 3, w // 2 + 1, h // 2 + 10, c)
    # bottom bar: HP / AMMO / SCORE
    rect(fb, w, h, 0, h - 12 * s, w, h, (16, 18, 24))
    text(fb, w, h, "HP", 4 * s, h - 10 * s, s, (120, 230, 120))
    rect(fb, w, h, 14 * s, h - 10 * s, 14 * s + g.health * s // 2, h - 6 * s, (60, 200, 80))
    text(fb, w, h, f"AMMO {g.ammo}", w // 2 - 22 * s, h - 10 * s, s, (240, 210, 120))
    text(fb, w, h, f"SCORE {g.score}", w - 42 * s, h - 10 * s, s, (240, 240, 240))
    # minimap top-left
    cell = max(3, h // 90); ox, oy = 6, 6
    rect(fb, w, h, ox - 2, oy - 2, ox + 16 * cell + 2, oy + 16 * cell + 2, (10, 10, 14))
    for my in range(16):
        for mx in range(16):
            if MAP[my][mx] != '0':
                rect(fb, w, h, ox + mx * cell, oy + my * cell,
                     ox + (mx + 1) * cell, oy + (my + 1) * cell, (90, 96, 110))
    for e in g.enemies:
        if e[2] > 0:
            rect(fb, w, h, ox + int(e[0] * cell) - 1, oy + int(e[1] * cell) - 1,
                 ox + int(e[0] * cell) + 2, oy + int(e[1] * cell) + 2, (255, 50, 40))
    rect(fb, w, h, ox + int(g.px * cell) - 1, oy + int(g.py * cell) - 1,
         ox + int(g.px * cell) + 2, oy + int(g.py * cell) + 2, (80, 255, 120))

def write_ppm(path, fb, w, h):
    with open(path, 'wb') as fh:
        fh.write(f"P6\n{w} {h}\n255\n".encode()); fh.write(fb)

def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else 'bench'
    if mode == 'bench':
        w = int(sys.argv[2]) if len(sys.argv) > 2 else 640
        h = int(sys.argv[3]) if len(sys.argv) > 3 else 360
        n = int(sys.argv[4]) if len(sys.argv) > 4 else 300
        g = Game(); render(g, w, h)  # warm-up, not timed
        t0 = time.perf_counter()
        for _ in range(n):
            g.step(); render(g, w, h)
        dt = time.perf_counter() - t0
        print(f"python {w}x{h} frames={n} total={dt:.3f}s fps={n/dt:.2f} ms/frame={dt/n*1000:.2f} score={g.score} health={g.health} ammo={g.ammo}")
    elif mode == 'frames':
        outdir = sys.argv[2]; n = int(sys.argv[3]) if len(sys.argv) > 3 else 150
        w = int(sys.argv[4]) if len(sys.argv) > 4 else 640
        h = int(sys.argv[5]) if len(sys.argv) > 5 else 360
        os.makedirs(outdir, exist_ok=True)
        g = Game()
        for i in range(n):
            g.step(); write_ppm(os.path.join(outdir, f"frame_{i:04d}.ppm"), render(g, w, h), w, h)
        print(f"wrote {n} frames {w}x{h} to {outdir} score={g.score}")
    elif mode == 'frame':
        out = sys.argv[2]; f = int(sys.argv[3]) if len(sys.argv) > 3 else 90
        w = int(sys.argv[4]) if len(sys.argv) > 4 else 640
        h = int(sys.argv[5]) if len(sys.argv) > 5 else 360
        g = Game()
        for _ in range(f): g.step()
        write_ppm(out, render(g, w, h), w, h)
        print(f"wrote {out} at demo frame {f} score={g.score} health={g.health}")

if __name__ == '__main__':
    main()
