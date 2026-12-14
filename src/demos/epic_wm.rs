//! Demo 1, "NIRUX - DEMO I - THE EPIC WM", on song 14 "Bifröst" (104 bars
//! of 4/4 at 140 BPM, see [`crate::songs::s14_bifrost`]). Every part starts
//! on a section of the music, and the logo moves on its drums:
//!
//! - bars 0-8, intro: binary rain in the theme colours (NIRUX haxxrain);
//!   from bar 4 the bits fall into place and become the chrome NIRUX logo.
//! - bars 8-24, the logo: the chrome NIRUX logo of NIRULOCK and
//!   NIRUSCREENSAVER (`nirukit::chrome`, the same pixels), a sheen sweeping
//!   across it, copper bars behind, the tagline and the title under it.
//! - bars 24-56, the main part: a starfield, a sine scroller ("NIRUX, A
//!   MINIMAL X11 DESKTOP" and the greetings) and the logo bouncing on the
//!   beat; it floats calmly through the bridge, where the drums rest.
//! - bars 56-64, the build: the copper bars come back faster, the stars
//!   speed up and the logo shakes on the snare roll; a flash on the key
//!   change.
//! - bars 64-96, the lift: everything at once, faster.
//! - bars 96-104, the finale: the logo in full glory with its sheen, the
//!   title card, and a fade to black where the music loops.

use super::{Context, Demo, Info};
use crate::gfx::{text_width, Frame, H, W};
use crate::songs::s14_bifrost::{
    drums_in, BAR, BARS, BRIDGE, BUILD, CODA, LIFT_A, ROW, THEME_A, THEME_B,
};
use nirukit::chrome::{self, Logo, Pal, GRID_H, GRID_W};

pub const TITLE: &str = "NIRUX - DEMO I - THE EPIC WM";

pub fn info() -> Info {
    Info {
        number: 1,
        key: "epic-wm",
        title: TITLE,
        song: 14,
        seconds: BARS * BAR,
        about: "Binary rain becomes the chrome NIRUX logo; copper bars, stars, a sine scroller and the logo bouncing to Bifrost",
        make: |ctx| Box::new(EpicWm::new(ctx)),
    }
}

/// Bit cells of the rain: 3 x 5 digits in 4 x 6 cells.
const CELL_W: i32 = 4;
const CELL_H: i32 = 6;
const COLS: usize = W / CELL_W as usize;
const ROWS: i32 = H as i32 / CELL_H;

const ZERO: [u8; 5] = [0b111, 0b101, 0b101, 0b101, 0b111];
const ONE: [u8; 5] = [0b010, 0b110, 0b010, 0b010, 0b111];

/// Where the logo stands when it is still: in the middle of the frame.
const LOGO_X: i32 = (W as i32 - GRID_W) / 2;
const LOGO_Y: i32 = (H as i32 - GRID_H) / 2;

struct Drop {
    speed: f32,
    offset: f32,
    len: f32,
    depth: f32,
}

/// A letter pixel of the logo falling into place in the intro.
struct Grain {
    gx: i32,
    gy: i32,
    /// When it starts to fall and how far above its place, in seconds and
    /// pixels.
    start: f32,
    height: f32,
}

struct Star {
    x: f32,
    y: f32,
    z: f32,
}

struct EpicWm {
    logo: Logo,
    drops: Vec<Drop>,
    grains: Vec<Grain>,
    stars: Vec<Star>,
    seed: u32,
    last: f32,
    scroller: Vec<char>,
}

fn smooth(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// In from `a`, out towards `z` (bars), with fades of `fade` bars.
fn window(b: f32, a: f32, z: f32, fade: f32) -> f32 {
    smooth(a, a + fade, b) * (1.0 - smooth(z - fade, z, b))
}

/// A flash from 1 to 0 after each drum hit on `rows` of a bar with drums.
fn hit(t: f32, rows: &[f32], speed: f32) -> f32 {
    let bar = (t / BAR).floor();
    if !drums_in(bar) {
        return 0.0;
    }
    let row = (t - bar * BAR) / ROW;
    let since = rows
        .iter()
        .filter(|&&r| r <= row)
        .map(|&r| row - r)
        .fold(f32::INFINITY, f32::min);
    if since.is_finite() {
        (-since * ROW * speed).exp()
    } else {
        0.0
    }
}

fn kick(t: f32) -> f32 {
    hit(t, &[0.0, 8.0], 9.0)
}

fn snare(t: f32) -> f32 {
    hit(t, &[4.0, 12.0], 12.0)
}

/// How high the logo is in its bounce: it lands on every beat.
fn bounce(t: f32) -> f32 {
    let beat = (t / (BAR / 4.0)).fract();
    4.0 * beat * (1.0 - beat)
}

impl EpicWm {
    fn new(ctx: &Context) -> Self {
        let p = &ctx.palette;
        let logo = Logo::new(&Pal::new(0x000000, p.foreground, p.focus));
        let host = ctx.host.trim().to_ascii_uppercase();
        let from = if host.is_empty() {
            String::new()
        } else {
            format!("GREETINGS FROM {host}   ...   ")
        };
        let scroller = format!(
            "          NIRUX, A MINIMAL X11 DESKTOP   ...   DEMO I: THE EPIC WM   ...   \
             MUSIC: BIFROST, THREE SID VOICES   ...   CODE, PIXELS AND MUSIC MADE FOR NIRUX   ...   \
             {from}GREETINGS TO EVERY NIRUX MACHINE, TO THE DEMOSCENE AND TO ALL WHO STILL \
             LOVE A TILING WINDOW MANAGER   ...   SUPER+ENTER, SUPER+P, SUPER+/   ...   \
             ANY KEY ENDS THE DEMO          "
        )
        .chars()
        .collect();
        let mut d = EpicWm {
            logo,
            drops: Vec::with_capacity(COLS),
            grains: Vec::new(),
            stars: Vec::new(),
            seed: 0x2545_f491,
            last: 0.0,
            scroller,
        };
        for _ in 0..COLS {
            let drop = Drop {
                speed: 7.0 + d.rand() * 11.0,
                offset: d.rand() * 40.0,
                len: 5.0 + d.rand() * 10.0,
                depth: 0.35 + d.rand() * 0.65,
            };
            d.drops.push(drop);
        }
        // The letters fall in from left to right over bars 4 to 7.
        for gy in 0..GRID_H {
            for gx in 0..GRID_W {
                if d.logo.px[(gy * GRID_W + gx) as usize].is_some_and(|p| p.letter) {
                    let start = (4.0 + 2.2 * gx as f32 / GRID_W as f32 + d.rand() * 0.6) * BAR;
                    let height = 40.0 + d.rand() * 90.0;
                    d.grains.push(Grain {
                        gx,
                        gy,
                        start,
                        height,
                    });
                }
            }
        }
        for _ in 0..220 {
            let s = Star {
                x: d.rand() * 2.0 - 1.0,
                y: d.rand() * 2.0 - 1.0,
                z: d.rand() * 0.95 + 0.05,
            };
            d.stars.push(s);
        }
        d
    }

    fn rand(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed as f32 / u32::MAX as f32
    }

    /// The binary rain at strength `k`.
    fn rain(&self, f: &mut Frame, t: f32, k: f32) {
        if k <= 0.0 {
            return;
        }
        for (c, d) in self.drops.iter().enumerate() {
            let span = ROWS as f32 + d.len;
            let head = (t * d.speed + d.offset) % span;
            let flip = (t * 6.0) as u32;
            for r in 0..ROWS {
                let behind = head - r as f32;
                if !(0.0..d.len).contains(&behind) {
                    continue;
                }
                let level = if behind < 1.0 {
                    255.0
                } else {
                    60.0 + 150.0 * (1.0 - behind / d.len)
                };
                let level = (level * d.depth * k) as u8;
                let h = (c as u32).wrapping_mul(73_856_093)
                    ^ (r as u32).wrapping_mul(19_349_663)
                    ^ flip.wrapping_add(c as u32).wrapping_mul(83_492_791);
                let glyph = if (h >> 7) & 1 == 0 { ZERO } else { ONE };
                let (x0, y0) = (c as i32 * CELL_W, r * CELL_H);
                for (gy, bits) in glyph.iter().enumerate() {
                    for gx in 0..3 {
                        if bits & (4 >> gx) != 0 {
                            f.lift(x0 + gx, y0 + gy as i32, level);
                        }
                    }
                }
            }
        }
    }

    /// The logo forming out of the rain: each letter pixel falls into its
    /// place, flares and cools into the chrome; the outline and shadow come
    /// last.
    fn gather(&self, f: &mut Frame, t: f32) {
        let fall = 0.9 * BAR;
        for g in &self.grains {
            let p = (t - g.start) / fall;
            if p <= 0.0 {
                continue;
            }
            let (x, y) = (LOGO_X + g.gx, LOGO_Y + g.gy);
            if p < 1.0 {
                let e = 1.0 - (1.0 - p) * (1.0 - p);
                let fy = y as f32 - g.height * (1.0 - e);
                f.lift(x, fy as i32, 255);
                f.lift(x, fy as i32 - 1, 120);
                f.lift(x, fy as i32 - 2, 50);
            } else if let Some(c) = self.logo.colour(g.gx, g.gy, None) {
                let cool = ((p - 1.0) * 2.5).min(1.0);
                f.paint(x, y, chrome::mix(0xffffff, c, cool));
            }
        }
        let frame = smooth(6.6 * BAR, 8.0 * BAR, t);
        if frame > 0.0 {
            for gy in 0..GRID_H {
                for gx in 0..GRID_W {
                    let Some(p) = self.logo.px[(gy * GRID_W + gx) as usize] else {
                        continue;
                    };
                    if !p.letter {
                        f.paint(
                            LOGO_X + gx,
                            LOGO_Y + gy,
                            chrome::mix(0x000000, p.rest, frame),
                        );
                    }
                }
            }
        }
    }

    /// The whole logo at (`x0`, `y0`), its glint at `glint`, `k` bright.
    fn logo(&self, f: &mut Frame, x0: i32, y0: i32, glint: Option<i32>, k: f32) {
        for gy in 0..GRID_H {
            for gx in 0..GRID_W {
                if let Some(c) = self.logo.colour(gx, gy, glint) {
                    let c = if k < 1.0 {
                        chrome::mix(0x000000, c, k)
                    } else {
                        c
                    };
                    f.paint(x0 + gx, y0 + gy, c);
                }
            }
        }
    }

    fn stars(&mut self, f: &mut Frame, dt: f32, speed: f32, bright: f32) {
        for i in 0..self.stars.len() {
            self.stars[i].z -= dt * speed;
            if self.stars[i].z <= 0.02 {
                let (x, y) = (self.rand() * 2.0 - 1.0, self.rand() * 2.0 - 1.0);
                self.stars[i] = Star { x, y, z: 1.0 };
            }
            let s = &self.stars[i];
            let sx = W as f32 / 2.0 + s.x / s.z * 150.0;
            let sy = H as f32 / 2.0 + s.y / s.z * 100.0;
            let level = ((1.0 - s.z) * 255.0 * bright) as u8;
            f.lift(sx as i32, sy as i32, level);
            if s.z < 0.35 {
                // Near stars streak with the speed.
                let streak = (speed * 6.0).clamp(1.0, 6.0) as i32;
                for k in 1..=streak {
                    let px = W as f32 / 2.0 + s.x / (s.z + 0.02 * k as f32) * 150.0;
                    let py = H as f32 / 2.0 + s.y / (s.z + 0.02 * k as f32) * 100.0;
                    f.lift(px as i32, py as i32, level / (k as u8 + 1));
                }
            }
        }
    }

    fn scroller(&self, f: &mut Frame, t: f32, y_mid: f32, k: f32) {
        let scale = 2;
        let cell = 6 * scale;
        let offset = t * 62.0;
        let first = (offset / cell as f32) as usize;
        for i in 0..(W as i32 / cell + 2) as usize {
            let ch = self.scroller[(first + i) % self.scroller.len()];
            if ch == ' ' {
                continue;
            }
            let x = (i as f32 * cell as f32 - offset % cell as f32) as i32;
            let y = (y_mid - 7.0 + (x as f32 * 0.03 + t * 2.9).sin() * 20.0) as i32;
            let s = ch.to_string();
            f.text(x + 2, y + 2, &s, scale, (45.0 * k) as u8);
            f.text(x, y, &s, scale, (255.0 * k) as u8);
        }
    }
}

/// Copper bars: `n` bars with a soft gradient, moving on sines; `pulse`
/// brightens them on the drums.
fn copper(f: &mut Frame, t: f32, n: usize, speed: f32, k: f32, pulse: f32) {
    if k <= 0.0 {
        return;
    }
    for i in 0..n {
        let phase = i as f32 * 0.55;
        let centre = H as f32 / 2.0 + (t * speed - phase).sin() * (H as f32 / 2.0 - 12.0);
        let half = 7.0;
        for dy in -7..=7 {
            let y = centre as i32 + dy;
            let shape = 1.0 - (dy as f32 / half).abs();
            let level = ((40.0 + 170.0 * shape * shape) * (0.75 + 0.25 * pulse) * k) as u8;
            for x in 0..W as i32 {
                f.lift(x, y, level);
            }
        }
    }
}

/// The text `s` typed in from `start` (seconds), one letter a row.
fn typed(f: &mut Frame, y: i32, s: &str, t: f32, start: f32, level: u8) {
    if t < start {
        return;
    }
    let shown = (((t - start) / ROW) as usize + 1).min(s.len());
    let x0 = (W as i32 - text_width(s, 1)) / 2;
    f.text(x0, y, &s[..shown], 1, level);
}

/// The glint sweeping across the logo once from `start` (bars), lasting
/// `bars` bars; `None` outside it.
fn glint(b: f32, start: f32, bars: f32) -> Option<i32> {
    let p = (b - start) / bars;
    (0.0..1.0).contains(&p).then(|| chrome::glint_at(p))
}

impl Demo for EpicWm {
    fn draw(&mut self, f: &mut Frame, t: f32) {
        let dt = (t - self.last).clamp(0.0, 0.1);
        self.last = t;
        let b = t / BAR;
        f.clear(0);
        if b < THEME_A {
            // Rain, the presentation, then the logo out of the rain.
            let rain = smooth(0.0, 1.0, b) * (1.0 - 0.7 * smooth(5.5, 8.0, b));
            self.rain(f, t, rain);
            let a = window(b, 1.0, 3.8, 0.5);
            if a > 0.0 {
                for y in 76..106 {
                    for x in 0..W as i32 {
                        f.set(x, y, 0);
                    }
                }
                f.text_centered(80, "NIRUX", 2, (255.0 * a) as u8);
                f.text_centered(97, "PRESENTS", 1, (200.0 * a) as u8);
            }
            self.gather(f, t);
        } else if b < THEME_B {
            // The logo, its sheen, copper bars behind.
            let pulse = kick(t);
            copper(f, t, 5, 1.1, smooth(THEME_A, THEME_A + 1.0, b), pulse);
            self.rain(f, t, 0.3 * (1.0 - smooth(THEME_A, THEME_A + 2.0, b)));
            let g = glint(b, THEME_A + 2.0 * ((b - THEME_A) / 2.0).floor(), 0.9);
            let y = LOGO_Y - 14 - (pulse * 2.0) as i32;
            // Darken the copper under the logo, where the texts stand.
            for yy in (y + GRID_H + 6).max(0)..(y + GRID_H + 40).min(H as i32) {
                for p in &mut f.px[yy as usize * W..(yy as usize + 1) * W] {
                    *p /= 4;
                }
            }
            if b >= THEME_A + 1.0 {
                let a = window(b, THEME_A + 1.0, THEME_A + 8.0, 0.5);
                f.text_centered(
                    y + GRID_H + 12,
                    "A MINIMAL X11 DESKTOP",
                    1,
                    (230.0 * a) as u8,
                );
            }
            typed(
                f,
                y + GRID_H + 24,
                TITLE,
                t,
                (THEME_A + 8.0) * BAR,
                (255.0 * (1.0 - smooth(THEME_B - 0.5, THEME_B, b))) as u8,
            );
            self.logo(f, LOGO_X, y, g, 1.0);
        } else if b < BUILD {
            // Stars, the scroller, the logo bouncing (floating in the
            // bridge, where the drums rest).
            let calm =
                smooth(BRIDGE - 0.5, BRIDGE + 1.0, b) * (1.0 - smooth(BUILD - 1.0, BUILD, b));
            self.stars(f, dt, 0.25 - 0.15 * calm, 0.9);
            let y = if drums_in(b.floor()) {
                10.0 + 18.0 * (1.0 - bounce(t))
            } else {
                19.0 + 6.0 * (t * 1.4).sin()
            };
            self.scroller(f, t, 132.0, smooth(THEME_B, THEME_B + 0.5, b));
            let g = glint(b, THEME_B + 4.0 * ((b - THEME_B) / 4.0).floor(), 1.2);
            self.logo(f, LOGO_X, y as i32, g, 1.0);
        } else if b < LIFT_A {
            // The build: copper faster and faster, warp, shake on the roll.
            let up = smooth(BUILD, LIFT_A, b);
            self.stars(f, dt, 0.25 + 1.4 * up, 1.0);
            copper(
                f,
                t,
                4 + (up * 4.0) as usize,
                1.2 + 2.5 * up,
                0.4 + 0.6 * up,
                snare(t),
            );
            let roll = smooth(BUILD + 6.0, LIFT_A, b);
            let shake = |s: f32| ((t * s).sin() * 3.0 * roll) as i32;
            let y = 22 - (6.0 * kick(t)) as i32;
            self.logo(f, LOGO_X + shake(83.0), y + shake(61.0), None, 1.0);
            self.scroller(f, t, 140.0, 1.0 - smooth(BUILD + 5.0, BUILD + 6.0, b));
        } else if b < CODA {
            // The lift: everything, faster; a flash on the key change.
            let pulse = kick(t);
            self.stars(f, dt, 0.7, 1.0);
            copper(f, t, 6, 2.0, 0.8, pulse.max(snare(t)));
            self.scroller(f, t, 136.0, 1.0);
            let y = 6.0 + 24.0 * (1.0 - bounce(t));
            let g = glint(b, LIFT_A + 2.0 * ((b - LIFT_A) / 2.0).floor(), 0.8);
            self.logo(f, LOGO_X, y as i32, g, 1.0);
            let flash = 1.0 - smooth(LIFT_A, LIFT_A + 0.6, b);
            if flash > 0.0 {
                let lv = (255.0 * flash) as u8;
                for p in f.px.iter_mut() {
                    *p = (*p).max(lv);
                }
            }
        } else {
            // The finale: the logo in full glory, the title card, the end.
            let slow = 1.0 - smooth(CODA, CODA + 4.0, b);
            self.stars(f, dt, 0.05 + 0.5 * slow, 0.8);
            copper(f, t, 3, 0.8, 0.5 * slow, kick(t));
            let y = LOGO_Y - 16;
            let g = glint(b, CODA, 2.0).or_else(|| glint(b, CODA + 3.0, 2.0));
            self.logo(f, LOGO_X, y, g, 1.0);
            let card = window(b, CODA + 1.0, BARS + 1.0, 0.6);
            f.text_centered(y + GRID_H + 14, TITLE, 1, (255.0 * card) as u8);
            let thanks = window(b, CODA + 4.5, BARS + 1.0, 0.5);
            f.text_centered(
                y + GRID_H + 30,
                "THANK YOU FOR WATCHING",
                1,
                (190.0 * thanks) as u8,
            );
            f.dim(1.0 - smooth(BARS - 1.5, BARS - 0.1, b));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::OVER;
    use crate::theme::Palette;

    fn frame_at(t: f32) -> Frame {
        let mut d = EpicWm::new(&Context {
            host: "othala".into(),
            palette: Palette::default(),
        });
        let mut f = Frame::new();
        let mut k = 0.0;
        while k < t {
            d.draw(&mut f, k);
            k += 0.5;
        }
        d.draw(&mut f, t);
        f
    }

    fn painted(f: &Frame) -> usize {
        f.rgb.iter().filter(|&&o| o & OVER != 0).count()
    }

    #[test]
    fn the_logo_forms_out_of_the_rain() {
        let rain = frame_at(2.0 * BAR);
        assert_eq!(painted(&rain), 0, "no logo yet");
        assert!(rain.px.iter().filter(|&&p| p > 0).count() > 500, "rain");
        let formed = frame_at(7.95 * BAR);
        let full = Logo::new(&Pal::new(0, 0xe5e5e5, 0x5a5a60))
            .px
            .iter()
            .filter(|p| p.is_some())
            .count();
        assert!(
            painted(&formed) as f32 > full as f32 * 0.95,
            "the whole logo stands"
        );
    }

    #[test]
    fn the_logo_uses_the_theme_colours() {
        let f = frame_at(12.0 * BAR);
        let nord = Pal::new(0, 0xeceff4, 0x88c0d0);
        let noir = Pal::new(0, 0xe5e5e5, 0x5a5a60);
        // Niru Noir's grey accent turns into the NIRUX amber, as on the lock.
        assert!(f.rgb.iter().any(|&o| o & 0xff_ffff == noir.ramp[24]));
        assert_ne!(nord.ramp[24], noir.ramp[24]);
    }

    #[test]
    fn it_ends_in_black_where_the_music_loops() {
        let f = frame_at(BARS * BAR - 0.05);
        assert!(f.px.iter().all(|&p| p < 8));
        let dark = |c: u32| [16, 8, 0].iter().all(|s| (c >> s) & 255 < 10);
        assert!(f.rgb.iter().all(|&o| o & OVER == 0 || dark(o)));
    }

    #[test]
    fn the_logo_lands_on_the_beat() {
        assert!(bounce(THEME_B * BAR) < 0.01);
        assert!((bounce(THEME_B * BAR + BAR / 8.0) - 1.0).abs() < 0.01);
        assert!(kick(THEME_A * BAR) > 0.99 && kick(BRIDGE * BAR + 0.01) == 0.0);
    }
}
