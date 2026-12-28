// Blood Shooter, Rust version. Doom-style raycaster, std only, no crates.
// Same spec as the Python and Blood versions: same map, demo timeline, renderer.
// Modes: bench [w h frames] | frames <dir> [count] [w h] | frame <out.ppm> [f] [w h]
use std::f64::consts::PI;
use std::time::Instant;

const MAP: [&str; 16] = [
    "1111111111111111", "1000000000000001", "1000111000330001", "1000100000300001",
    "1000100220300101", "1000000220000101", "1003300000000001", "1003000111100001",
    "1000000100103301", "1022000100103001", "1020000000100001", "1000111000111001",
    "1000100000000001", "1000100333011101", "1000000000000001", "1111111111111111",
];
const ENEMY_START: [(f64, f64); 10] = [
    (7.5, 2.5), (12.5, 5.5), (5.5, 8.5), (13.5, 11.5), (3.5, 12.5),
    (10.5, 13.5), (13.5, 2.5), (1.5, 8.5), (8.5, 12.5), (6.5, 14.5),
];
const WAYPOINTS: [(f64, f64); 19] = [
    (3.5, 2.5), (3.5, 1.5), (13.5, 1.5), (12.5, 1.5), (12.5, 7.5), (11.5, 7.5),
    (11.5, 6.5), (5.5, 6.5), (5.5, 7.5), (4.5, 7.5), (4.5, 10.5), (3.5, 10.5),
    (3.5, 11.5), (2.5, 11.5), (2.5, 12.5), (3.5, 12.5), (3.5, 14.5), (13.5, 14.5),
    (2.5, 14.5),
];

fn glyph(ch: char) -> &'static str {
    match ch {
        '0' => "111101101101111", '1' => "010010010010111", '2' => "111001111100111",
        '3' => "111001111001111", '4' => "101101111001001", '5' => "111100111001111",
        '6' => "111100111101111", '7' => "111001001010010", '8' => "111101111101111",
        '9' => "111101111001111", 'H' => "101101111101101", 'P' => "111101111100100",
        'A' => "111101111101101", 'M' => "101111111101101", 'O' => "111101101101111",
        'S' => "111100111001111", 'C' => "111100100100111", 'R' => "111101111110101",
        'E' => "111100111100111", ':' => "000010000010000",
        _ => "000000000000000",
    }
}

fn make_textures() -> Vec<Vec<u8>> {
    // 3 procedural 64x64 wall textures: 1=brick, 2=stone, 3=metal door.
    let mut tex = Vec::new();
    for kind in 1..=3i32 {
        let mut t = vec![0u8; 64 * 64 * 3];
        for y in 0..64i32 {
            for x in 0..64i32 {
                let (r, g, b): (i32, i32, i32) = if kind == 1 {
                    let row = y / 8;
                    let off = if row % 2 == 1 { 32 } else { 0 };
                    let mortar = y % 8 == 0 || (x + off) % 32 == 0;
                    let tint = ((x + off) / 32 * 37 + row * 17) % 40;
                    let n = (x * 73 + y * 149) % 26;
                    if mortar { (132, 126, 118) }
                    else { (150 + tint + n, 56 + tint / 2 + n / 2, 44 + n / 3) }
                } else if kind == 2 {
                    let mortar = y % 16 == 0 || x % 16 == 0;
                    let n = (x * 73 + y * 149) % 36;
                    if mortar { (70, 72, 78) } else { (105 + n, 108 + n, 118 + n) }
                } else {
                    let panel = x % 32 == 0 || y % 32 == 0;
                    let rivet = (x % 32 == 3 || x % 32 == 28) && (y % 32 == 3 || y % 32 == 28);
                    let hazard = y >= 52 && ((x + y) / 8) % 2 == 0;
                    if hazard { (220, 170, 30) }
                    else if rivet { (200, 205, 215) }
                    else if panel { (52, 58, 66) }
                    else { let n = (x * 31 + y * 57) % 18; (88 + n, 98 + n, 112 + n) }
                };
                let i = ((y * 64 + x) * 3) as usize;
                t[i] = r as u8; t[i + 1] = g as u8; t[i + 2] = b as u8;
            }
        }
        tex.push(t);
    }
    tex
}

fn make_enemy_sprite() -> (Vec<u8>, Vec<u8>) {
    // Procedural 64x64 robot/demon sprite with alpha mask.
    let mut rgb = vec![0u8; 64 * 64 * 3];
    let mut alpha = vec![0u8; 64 * 64];
    for y in 0..64i32 {
        for x in 0..64i32 {
            let cx = (x as f64 - 31.5).abs();
            let head = (8..26).contains(&y) && cx < 11.0;
            let horn = y < 12 && cx > 9.0 && cx < 16.0 && (y as f64) > cx - 8.0;
            let torso = (26..48).contains(&y) && cx < (14 - (y - 26) / 6) as f64;
            let arm = (28..46).contains(&y) && cx >= 14.0 && cx < 19.0;
            let leg = (48..63).contains(&y) && cx > 3.0 && cx < 9.0;
            let eye = (15..19).contains(&y) && cx > 3.0 && cx < 8.0;
            let mouth = (21..24).contains(&y) && cx < 7.0 && x % 3 != 0;
            let core = (32..40).contains(&y) && cx < 5.0;
            let c: Option<(u8, u8, u8)> = if eye { Some((255, 40, 30)) }
                else if mouth { Some((240, 230, 200)) }
                else if core { Some((255, 140, 20)) }
                else if head { Some((150, 42, 44)) }
                else if horn { Some((210, 195, 170)) }
                else if torso { Some(if (y / 4) % 2 == 1 { (110, 34, 40) } else { (128, 40, 46) }) }
                else if arm || leg { Some((74, 30, 36)) }
                else { None };
            if let Some((r, g, b)) = c {
                let i = ((y * 64 + x) * 3) as usize;
                rgb[i] = r; rgb[i + 1] = g; rgb[i + 2] = b;
                alpha[(y * 64 + x) as usize] = 1;
            }
        }
    }
    (rgb, alpha)
}

struct Game {
    px: f64, py: f64, ang: f64,
    enemies: Vec<[f64; 5]>, // x, y, hp, hit-flash timer, death-fall timer
    health: i32, ammo: i32, score: i32,
    frame: i64, flash: i32, hitmark: i32, hurt: i32, bob: f64, wp: usize,
}

impl Game {
    fn new() -> Game {
        Game { px: 2.5, py: 2.5, ang: 0.0,
               enemies: ENEMY_START.iter().map(|&(x, y)| [x, y, 2.0, 0.0, 0.0]).collect(),
               health: 100, ammo: 60, score: 0, frame: 0, flash: 0, hitmark: 0, hurt: 0,
               bob: 0.0, wp: 0 }
    }
    fn solid(&self, x: f64, y: f64) -> bool {
        MAP[y as usize].as_bytes()[x as usize] != b'0'
    }
    fn los(&self, ex: f64, ey: f64) -> bool {
        // line of sight: sample the segment, blocked by any wall cell
        let (dx, dy) = (ex - self.px, ey - self.py);
        let steps = (dx.hypot(dy) * 10.0) as i32 + 1;
        for i in 1..steps {
            let t = i as f64 / steps as f64;
            if self.solid(self.px + dx * t, self.py + dy * t) { return false; }
        }
        true
    }
    fn step(&mut self) {
        let f = self.frame;
        let dt = 1.0 / 30.0;
        // scripted demo: steer through fixed waypoints (identical in all 3)
        let (tx, ty) = WAYPOINTS[self.wp % WAYPOINTS.len()];
        if (tx - self.px).hypot(ty - self.py) < 0.35 { self.wp += 1; }
        let want = (ty - self.py).atan2(tx - self.px);
        let mut da = (want - self.ang + PI) % (2.0 * PI) - PI;
        if da < -PI { da += 2.0 * PI; }
        self.ang += da.clamp(-3.4 * dt, 3.4 * dt);
        let fwd = if da.abs() < 0.9 { 1.0 } else { 0.35 };
        // fast run plus a visible strafe sway, identical in all 3
        let strafe = (f as f64 * 0.10).sin() * 0.85;
        let vx = (self.ang.cos() * fwd * 3.4 - self.ang.sin() * strafe) * dt;
        let vy = (self.ang.sin() * fwd * 3.4 + self.ang.cos() * strafe) * dt;
        if !self.solid(self.px + vx * 3.0, self.py) { self.px += vx; }
        if !self.solid(self.px, self.py + vy * 3.0) { self.py += vy; }
        self.bob += dt * 11.0;
        self.hurt = (self.hurt - 1).max(0);
        // enemies hunt the player
        for i in 0..self.enemies.len() {
            self.enemies[i][3] = (self.enemies[i][3] - 1.0).max(0.0);
            if self.enemies[i][2] <= 0.0 {
                self.enemies[i][4] = (self.enemies[i][4] - 1.0).max(0.0);
                continue;
            }
            let (ex, ey) = (self.enemies[i][0], self.enemies[i][1]);
            let (dx, dy) = (self.px - ex, self.py - ey);
            let d = dx.hypot(dy);
            if d > 1.3 {
                let (mx, my) = (dx / d * 1.05 * dt, dy / d * 1.05 * dt);
                if !self.solid(ex + mx * 3.0, ey) { self.enemies[i][0] += mx; }
                if !self.solid(self.enemies[i][0], ey + my * 3.0) { self.enemies[i][1] += my; }
            } else if f % 24 == 0 && self.health > 10 {
                self.health -= 3;
                self.hurt = 9;
            }
        }
        // scripted shooting: a shot about every 1.1 seconds, only with a target
        self.flash = (self.flash - 1).max(0);
        self.hitmark = (self.hitmark - 1).max(0);
        if f % 34 == 17 && self.ammo > 0 {
            // scripted aim: snap toward nearest visible enemy 1.2..10 units away
            let mut near: Option<usize> = None;
            let mut neard = 100.0;
            for i in 0..self.enemies.len() {
                let e = self.enemies[i];
                if e[2] > 0.0 {
                    let d2 = (e[0] - self.px).powi(2) + (e[1] - self.py).powi(2);
                    if d2 > 1.44 && d2 < neard && self.los(e[0], e[1]) {
                        neard = d2; near = Some(i);
                    }
                }
            }
            if let Some(i) = near {
                self.ang = (self.enemies[i][1] - self.py).atan2(self.enemies[i][0] - self.px);
                self.ammo -= 1;
                self.flash = 4;
                let mut best: Option<usize> = None;
                let mut bestd = 1e9;
                for i in 0..self.enemies.len() {
                    let e = self.enemies[i];
                    if e[2] <= 0.0 { continue; }
                    let (dx, dy) = (e[0] - self.px, e[1] - self.py);
                    let d = dx.hypot(dy);
                    let mut dda = (dy.atan2(dx) - self.ang + PI) % (2.0 * PI) - PI;
                    if dda < -PI { dda += 2.0 * PI; }
                    if dda.abs() < 0.40 && d < bestd && self.los(e[0], e[1]) {
                        best = Some(i); bestd = d;
                    }
                }
                if let Some(i) = best {
                    self.enemies[i][2] -= 1.0;
                    self.enemies[i][3] = 7.0;
                    self.hitmark = 6;
                    if self.enemies[i][2] <= 0.0 {
                        self.score += 100;
                        self.enemies[i][4] = 20.0;
                    }
                }
            }
        }
        self.frame += 1;
    }
}

fn rect(fb: &mut [u8], w: i32, h: i32, x0: i32, y0: i32, x1: i32, y1: i32, c: (u8, u8, u8)) {
    let (x0, y0, x1, y1) = (x0.max(0), y0.max(0), x1.min(w), y1.min(h));
    for y in y0..y1 {
        for x in x0..x1 {
            let i = ((y * w + x) * 3) as usize;
            fb[i] = c.0; fb[i + 1] = c.1; fb[i + 2] = c.2;
        }
    }
}

fn text(fb: &mut [u8], w: i32, h: i32, s: &str, mut x: i32, y: i32, scale: i32, c: (u8, u8, u8)) {
    for ch in s.chars() {
        let g = glyph(ch).as_bytes();
        for gy in 0..5 {
            for gx in 0..3 {
                if g[gy * 3 + gx] == b'1' {
                    rect(fb, w, h, x + gx as i32 * scale, y + gy as i32 * scale,
                         x + (gx as i32 + 1) * scale, y + (gy as i32 + 1) * scale, c);
                }
            }
        }
        x += 4 * scale;
    }
}

fn draw_gun(g: &Game, fb: &mut [u8], w: i32, h: i32) {
    // Rifle seen from behind: barrel, muzzle brake, sight, receiver, magazine,
    // grip, hands. Integer geometry only, identical in all 3 languages.
    let bobx = (g.bob.sin() * w as f64 * 0.010) as i32;
    let boby = (g.bob.cos().abs() * h as f64 * 0.020) as i32;
    let kick = g.flash * h / 90; // recoil kick while firing
    let (cx, base) = (w / 2 + bobx, h - h / 15 + boby + kick);
    let (gw, gh) = (w / 4, h / 2);
    let top = base - gh;
    let (dark, mid, lite) = ((26, 28, 34), (52, 56, 66), (128, 138, 152));
    // barrel: narrow, with a wider muzzle brake near the top
    rect(fb, w, h, cx - gw / 16, top, cx + gw / 16, top + gh * 2 / 5, dark);
    rect(fb, w, h, cx - gw / 16, top, cx - gw / 32, top + gh * 2 / 5, lite);
    rect(fb, w, h, cx - gw / 10, top + gh / 12, cx + gw / 10, top + gh / 6, mid);
    rect(fb, w, h, cx - gw / 10, top + gh / 12, cx + gw / 10, top + gh / 12 + 2, lite);
    // front sight: centre post with two side guards
    rect(fb, w, h, cx - 1, top - gh / 14, cx + 2, top, dark);
    rect(fb, w, h, cx - gw / 9, top - gh / 18, cx - gw / 9 + 3, top + gh / 20, dark);
    rect(fb, w, h, cx + gw / 9 - 3, top - gh / 18, cx + gw / 9, top + gh / 20, dark);
    // handguard with vent holes
    rect(fb, w, h, cx - gw / 7, top + gh * 2 / 5, cx + gw / 7, top + gh * 3 / 5, (40, 44, 52));
    for i in 0..4 {
        let vy = top + gh * 2 / 5 + 4 + i * gh / 22;
        rect(fb, w, h, cx - gw / 10, vy, cx - gw / 20, vy + 3, (14, 15, 18));
        rect(fb, w, h, cx + gw / 20, vy, cx + gw / 10, vy + 3, (14, 15, 18));
    }
    // receiver: trapezoid widening toward the camera, side shading + top ridge
    for i in 0..gh * 2 / 5 {
        let half = gw / 5 + i * gw / (gh * 2);
        let y = top + gh * 3 / 5 + i;
        rect(fb, w, h, cx - half, y, cx + half, y + 1, mid);
        rect(fb, w, h, cx - half, y, cx - half + 3, y + 1, lite);
        rect(fb, w, h, cx + half - 4, y, cx + half, y + 1, dark);
        rect(fb, w, h, cx - 2, y, cx + 2, y + 1, (86, 94, 108));
    }
    // magazine: angled block below-left of receiver, stepped
    for i in 0..5 {
        let mx = cx - gw / 6 - i * gw / 40;
        let my = base - gh / 4 + i * gh / 16;
        rect(fb, w, h, mx, my, mx + gw / 6, my + gh / 14, (34, 36, 42));
    }
    // grip + hands at bottom right / left
    rect(fb, w, h, cx + gw / 8, base - gh / 5, cx + gw / 3, base, (58, 40, 30));
    rect(fb, w, h, cx + gw / 10, base - gh / 7, cx + gw / 3 + 4, base, (196, 150, 112));
    rect(fb, w, h, cx - gw / 3 - 4, base - gh / 8, cx - gw / 9, base, (186, 142, 104));
    if g.flash > 0 {
        // muzzle flash star at the barrel tip
        let fy = top - gh / 16;
        let r = h / 11;
        for dy in -r..r {
            let mut span = r - dy.abs();
            if (dy / 3) % 2 == 0 { span /= 2; }
            rect(fb, w, h, cx - span, fy + dy, cx + span, fy + dy + 1, (255, 196, 64));
        }
        rect(fb, w, h, cx - r / 3, fy - r / 3, cx + r / 3, fy + r / 3, (255, 244, 200));
    }
}

fn draw_hud(g: &Game, fb: &mut [u8], w: i32, h: i32) {
    let s = (h / 180).max(2);
    if g.hurt > 0 {
        // red edge flash when an enemy hits you
        let t = (h / 60).max(3);
        rect(fb, w, h, 0, 0, w, t, (180, 20, 20));
        rect(fb, w, h, 0, h - t, w, h, (180, 20, 20));
        rect(fb, w, h, 0, 0, t, h, (180, 20, 20));
        rect(fb, w, h, w - t, 0, w, h, (180, 20, 20));
    }
    let c = if g.hitmark > 0 { (255, 60, 40) } else { (235, 235, 235) };
    rect(fb, w, h, w / 2 - 10, h / 2 - 1, w / 2 - 3, h / 2 + 1, c);
    rect(fb, w, h, w / 2 + 3, h / 2 - 1, w / 2 + 10, h / 2 + 1, c);
    rect(fb, w, h, w / 2 - 1, h / 2 - 10, w / 2 + 1, h / 2 - 3, c);
    rect(fb, w, h, w / 2 - 1, h / 2 + 3, w / 2 + 1, h / 2 + 10, c);
    rect(fb, w, h, 0, h - 12 * s, w, h, (16, 18, 24));
    text(fb, w, h, "HP", 4 * s, h - 10 * s, s, (120, 230, 120));
    rect(fb, w, h, 14 * s, h - 10 * s, 14 * s + g.health * s / 2, h - 6 * s, (60, 200, 80));
    text(fb, w, h, &format!("AMMO {}", g.ammo), w / 2 - 22 * s, h - 10 * s, s, (240, 210, 120));
    text(fb, w, h, &format!("SCORE {}", g.score), w - 42 * s, h - 10 * s, s, (240, 240, 240));
    let cell = (h / 90).max(3);
    let (ox, oy) = (6, 6);
    rect(fb, w, h, ox - 2, oy - 2, ox + 16 * cell + 2, oy + 16 * cell + 2, (10, 10, 14));
    for my in 0..16 {
        for mx in 0..16 {
            if MAP[my].as_bytes()[mx] != b'0' {
                rect(fb, w, h, ox + mx as i32 * cell, oy + my as i32 * cell,
                     ox + (mx as i32 + 1) * cell, oy + (my as i32 + 1) * cell, (90, 96, 110));
            }
        }
    }
    for e in &g.enemies {
        if e[2] > 0.0 {
            rect(fb, w, h, ox + (e[0] * cell as f64) as i32 - 1, oy + (e[1] * cell as f64) as i32 - 1,
                 ox + (e[0] * cell as f64) as i32 + 2, oy + (e[1] * cell as f64) as i32 + 2, (255, 50, 40));
        }
    }
    rect(fb, w, h, ox + (g.px * cell as f64) as i32 - 1, oy + (g.py * cell as f64) as i32 - 1,
         ox + (g.px * cell as f64) as i32 + 2, oy + (g.py * cell as f64) as i32 + 2, (80, 255, 120));
}

fn render(g: &Game, w: i32, h: i32, tex: &[Vec<u8>], sprite: &[u8], sprite_a: &[u8]) -> Vec<u8> {
    let mut fb = vec![0u8; (w * h * 3) as usize];
    let horizon = h / 2;
    for y in 0..h {
        let (r, gg, b) = if y < horizon {
            let t = y as f64 / horizon as f64;
            ((18.0 + 40.0 * t) as u8, (20.0 + 34.0 * t) as u8, (34.0 + 44.0 * t) as u8)
        } else {
            let t = (y - horizon) as f64 / (h - horizon) as f64;
            ((96.0 * t + 14.0) as u8, (70.0 * t + 10.0) as u8, (48.0 * t + 8.0) as u8)
        };
        for x in 0..w {
            let i = ((y * w + x) * 3) as usize;
            fb[i] = r; fb[i + 1] = gg; fb[i + 2] = b;
        }
    }
    let (dirx, diry) = (g.ang.cos(), g.ang.sin());
    let (planex, planey) = (-diry * 0.66, dirx * 0.66);
    let mut zbuf = vec![1e9f64; w as usize];
    for x in 0..w {
        let cam = 2.0 * x as f64 / w as f64 - 1.0;
        let (rdx, rdy) = (dirx + planex * cam, diry + planey * cam);
        let (mut mx, mut my) = (g.px as i32, g.py as i32);
        let ddx = if rdx != 0.0 { (1.0 / rdx).abs() } else { 1e30 };
        let ddy = if rdy != 0.0 { (1.0 / rdy).abs() } else { 1e30 };
        let stepx = if rdx > 0.0 { 1 } else { -1 };
        let stepy = if rdy > 0.0 { 1 } else { -1 };
        let mut sdx = if rdx < 0.0 { (g.px - mx as f64) * ddx } else { (mx as f64 + 1.0 - g.px) * ddx };
        let mut sdy = if rdy < 0.0 { (g.py - my as f64) * ddy } else { (my as f64 + 1.0 - g.py) * ddy };
        let (mut side, mut cell) = (0i32, b'1');
        for _ in 0..64 {
            if sdx < sdy { sdx += ddx; mx += stepx; side = 0; }
            else { sdy += ddy; my += stepy; side = 1; }
            if MAP[my as usize].as_bytes()[mx as usize] != b'0' {
                cell = MAP[my as usize].as_bytes()[mx as usize];
                break;
            }
        }
        let dist = ((if side == 0 { sdx - ddx } else { sdy - ddy })).max(0.05);
        zbuf[x as usize] = dist;
        let line_h = (h as f64 / dist) as i32;
        let y0 = (horizon - line_h / 2).max(0);
        let y1 = (horizon + line_h / 2).min(h);
        let mut wallx = if side == 0 { g.py + dist * rdy } else { g.px + dist * rdx };
        wallx -= wallx.floor();
        let tx = ((wallx * 64.0) as i32 % 64) as usize;
        let t = &tex[(cell - b'1') as usize];
        let fog = (1.0 / (1.0 + dist * 0.16)).max(0.12);
        let shade = fog * if side == 1 { 0.72 } else { 1.0 };
        let step = 64.0 / line_h as f64;
        let mut tpos = (y0 - horizon + line_h / 2) as f64 * step;
        for y in y0..y1 {
            let ty = ((tpos as i32) % 64) as usize;
            tpos += step;
            let si = (ty * 64 + tx) * 3;
            let di = ((y * w + x) * 3) as usize;
            fb[di] = (t[si] as f64 * shade) as u8;
            fb[di + 1] = (t[si + 1] as f64 * shade) as u8;
            fb[di + 2] = (t[si + 2] as f64 * shade) as u8;
        }
    }
    // enemy sprites, far to near, z-buffered per column
    let inv_det = 1.0 / (planex * diry - dirx * planey);
    let mut order: Vec<usize> = (0..g.enemies.len())
        .filter(|&i| g.enemies[i][2] > 0.0 || g.enemies[i][4] > 0.0).collect();
    order.sort_by(|&a, &b| {
        let da = (g.enemies[a][0] - g.px).powi(2) + (g.enemies[a][1] - g.py).powi(2);
        let db = (g.enemies[b][0] - g.px).powi(2) + (g.enemies[b][1] - g.py).powi(2);
        db.partial_cmp(&da).unwrap()
    });
    for i in order {
        let e = g.enemies[i];
        let (rx, ry) = (e[0] - g.px, e[1] - g.py);
        let tx_ = inv_det * (diry * rx - dirx * ry);
        let ty_ = inv_det * (-planey * rx + planex * ry);
        if ty_ <= 0.15 { continue; }
        let screen_x = ((w as f64 / 2.0) * (1.0 + tx_ / ty_)) as i32;
        let size = (h as f64 / ty_) as i32;
        // dying enemies fall: sink down and darken over 20 frames
        let fall = if e[2] <= 0.0 { (20.0 - e[4]) as i32 * size / 40 } else { 0 };
        let top = horizon - size / 2 + size / 8 + fall;
        let y0 = top.max(0);
        let y1 = (horizon + size / 2 + size / 8 + fall).min(h);
        let x0 = (screen_x - size / 2).max(0);
        let x1 = (screen_x + size / 2).min(w);
        let mut fog = (1.0 / (1.0 + ty_ * 0.14)).max(0.15);
        if e[2] <= 0.0 { fog = fog * e[4] / 20.0; }
        for x in x0..x1 {
            if ty_ >= zbuf[x as usize] { continue; }
            let sx = ((x - (screen_x - size / 2)) as f64 * 64.0 / size as f64) as i32;
            if sx < 0 || sx >= 64 { continue; }
            for y in y0..y1 {
                let sy = ((y - top) as f64 * 64.0 / size as f64) as i32;
                if sy < 0 || sy >= 64 || sprite_a[(sy * 64 + sx) as usize] == 0 { continue; }
                let si = ((sy * 64 + sx) * 3) as usize;
                let di = ((y * w + x) * 3) as usize;
                if e[3] > 0.0 {
                    // hit flash: sprite blown out toward red
                    fb[di] = (sprite[si] as i32 + 150).min(255) as u8;
                    fb[di + 1] = sprite[si + 1] / 3;
                    fb[di + 2] = sprite[si + 2] / 3;
                } else {
                    fb[di] = (sprite[si] as f64 * fog) as u8;
                    fb[di + 1] = (sprite[si + 1] as f64 * fog) as u8;
                    fb[di + 2] = (sprite[si + 2] as f64 * fog) as u8;
                }
            }
        }
        if e[2] <= 0.0 && e[4] > 0.0 {
            // blood splat pool at the feet
            let fy = horizon + size / 2 + size / 8;
            rect(&mut fb, w, h, screen_x - size / 3, fy, screen_x + size / 3,
                 fy + (size / 24).max(2), (140, 16, 16));
        }
    }
    draw_gun(g, &mut fb, w, h);
    draw_hud(g, &mut fb, w, h);
    fb
}

fn write_ppm(path: &str, fb: &[u8], w: i32, h: i32) {
    let mut out = format!("P6\n{} {}\n255\n", w, h).into_bytes();
    out.extend_from_slice(fb);
    std::fs::write(path, out).expect("write ppm");
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mode = args.get(1).map(|s| s.as_str()).unwrap_or("bench");
    let tex = make_textures();
    let (sprite, sprite_a) = make_enemy_sprite();
    let argi = |i: usize, d: i32| args.get(i).and_then(|s| s.parse().ok()).unwrap_or(d);
    match mode {
        "bench" => {
            let (w, h, n) = (argi(2, 640), argi(3, 360), argi(4, 300));
            let mut g = Game::new();
            let _ = render(&g, w, h, &tex, &sprite, &sprite_a);
            let t0 = Instant::now();
            for _ in 0..n {
                g.step();
                let _ = render(&g, w, h, &tex, &sprite, &sprite_a);
            }
            let dt = t0.elapsed().as_secs_f64();
            println!("rust {}x{} frames={} total={:.3}s fps={:.2} ms/frame={:.2} score={} health={} ammo={}",
                     w, h, n, dt, n as f64 / dt, dt / n as f64 * 1000.0, g.score, g.health, g.ammo);
        }
        "frames" => {
            let dir = &args[2];
            let (n, w, h) = (argi(3, 150), argi(4, 640), argi(5, 360));
            std::fs::create_dir_all(dir).expect("mkdir");
            let mut g = Game::new();
            for i in 0..n {
                g.step();
                write_ppm(&format!("{}/frame_{:04}.ppm", dir, i),
                          &render(&g, w, h, &tex, &sprite, &sprite_a), w, h);
            }
            println!("wrote {} frames {}x{} to {} score={}", n, w, h, dir, g.score);
        }
        "frame" => {
            let (f, w, h) = (argi(3, 90), argi(4, 640), argi(5, 360));
            let mut g = Game::new();
            for _ in 0..f { g.step(); }
            write_ppm(&args[2], &render(&g, w, h, &tex, &sprite, &sprite_a), w, h);
            println!("wrote {} at demo frame {} score={} health={}", args[2], f, g.score, g.health);
        }
        _ => eprintln!("unknown mode {}", mode),
    }
}
