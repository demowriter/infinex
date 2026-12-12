//! GPUI implementation of the seasonal particles and perimeter lights from effects.js.
//! Each scene owns its clock and the collapsed dock owns no scene.
use crate::{
    design::*,
    ui::{fade, gradient},
};
use gpui::*;
use rand::Rng;
use std::{
    f32::consts::{FRAC_PI_2, PI, TAU},
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    Spring,
    Summer,
    Autumn,
    Winter,
    Shadow,
}
impl Effect {
    pub fn parse(id: &str) -> Option<Self> {
        Some(match id {
            "spring" => Self::Spring,
            "summer" => Self::Summer,
            "autumn" => Self::Autumn,
            "winter" => Self::Winter,
            "shadow" => Self::Shadow,
            _ => return None,
        })
    }
    fn count(self) -> usize {
        match self {
            Self::Winter => WINTER_COUNT,
            Self::Spring => SPRING_COUNT,
            Self::Summer => SUMMER_COUNT,
            Self::Autumn => AUTUMN_COUNT,
            Self::Shadow => SHADOW_COUNT,
        }
    }
}
#[derive(Clone, Copy, Default)]
struct Particle {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    wind: [f32; 2],
    r: f32,
    alpha: f32,
    phase: f32,
    freq: f32,
    tint: u32,
    life: f32,
    lifetime: f32,
    settled: bool,
}
pub struct Atmosphere {
    pub panel: Bounds<Pixels>,
    pub kind: Effect,
    pub light: bool,
    pub liquid: bool,
    last: Instant,
    age: f32,
    mouse: (f32, f32),
    particles: Vec<Particle>,
    _tick: Task<()>,
    wave: f32,
    wave_x: f32,
}
pub(crate) fn perimeter(u: f32, w: f32, h: f32, radius: f32) -> (f32, f32, f32, f32) {
    let r = radius.min((w.min(h) - 2.) * 0.45).max(2.);
    let (sw, sh) = (w - 2. - 2. * r, h - 2. - 2. * r);
    let arc = FRAC_PI_2 * r;
    let mut d = u.rem_euclid(1.) * (2. * (sw + sh) + 4. * arc);
    for (i, len) in [sw, sh, sw, sh].into_iter().enumerate() {
        if d < len {
            return match i {
                0 => (1. + r + d, 1., 0., 1.),
                1 => (w - 1., 1. + r + d, -1., 0.),
                2 => (w - 1. - r - d, h - 1., 0., -1.),
                _ => (1., h - 1. - r - d, 1., 0.),
            };
        }
        d -= len;
        if d < arc || i == 3 {
            let (sin, cos) = ((i as f32 - 1.) * FRAC_PI_2 + d / r).sin_cos();
            let cx = if i < 2 { w - 1. - r } else { 1. + r };
            let cy = if i == 1 || i == 2 { h - 1. - r } else { 1. + r };
            return (cx + cos * r, cy + sin * r, -cos, -sin);
        }
        d -= arc;
    }
    unreachable!()
}
impl Particle {
    fn spawn(kind: Effect, light: bool, w: f32, h: f32, initial: bool) -> Self {
        let mut rng = rand::rng();
        let y = if initial {
            rng.random_range(0.0..(h - FOOTER - 8.).max(40.))
        } else {
            -10.
        };
        let depth = rng.random_range(0.4..1.);
        let mut p = Self {
            x: rng.random_range(0.0..w),
            y,
            phase: rng.random_range(0.0..TAU),
            freq: rng.random_range(0.7..1.6),
            alpha: 0.4 + depth * 0.45,
            ..Self::default()
        };
        let index = rng.random_range(0..4);
        match kind {
            Effect::Shadow => {
                let (x, y, nx, ny) = perimeter(rng.random(), w, h, 14.);
                let speed = rng.random_range(4.0..12.);
                p.x = x + nx * rng.random_range(2.0..14.);
                p.y = y + ny * rng.random_range(2.0..14.);
                p.vx = nx * speed + rng.random_range(-4.0..4.);
                p.vy = ny * speed + rng.random_range(-4.0..4.);
                p.r = rng.random_range(0.9..2.);
                p.freq = rng.random_range(1.6..3.4);
                p.alpha = rng.random_range(0.35..0.85);
                p.lifetime = rng.random_range(2.2..4.4);
                if initial {
                    p.life = rng.random_range(0.0..p.lifetime)
                }
                p.tint = [0xfda4af, 0xc084fc, 0x60a5fa, 0xf8fafc][index]
            }
            Effect::Summer => {
                if !initial {
                    p.y = h - FOOTER + 8.
                }
                p.r = rng.random_range(1.6..3.2);
                p.vx = rng.random_range(-8.0..8.);
                p.vy = -rng.random_range(10.0..24.);
                p.freq = rng.random_range(1.4..3.0);
                p.tint = [0xcdfd6a, 0xb3fed9, 0xffdc80, 0x56f795][index];
            }
            Effect::Spring => {
                p.r = 3.4 + depth * 3.8;
                p.vx = 10. + depth * 18.;
                p.vy = 20. + depth * 22.;
                p.tint = [0xff96b8, 0xf6adc5, 0xffc2e3, 0xf877ae][index];
            }
            Effect::Autumn => {
                p.r = 4.5 + depth * 4.5;
                p.vx = rng.random_range(-10.0..14.);
                p.vy = 22. + depth * 26.;
                p.tint = [0xe49835, 0xe45735, 0xfab664, 0xb35e22][index];
            }
            Effect::Winter => {
                p.r = 1.1 + depth * 2.1;
                p.vx = rng.random_range(-6.0..8.);
                p.vy = 18. + depth * 32.;
                p.tint = if light { 0x579fe6 } else { 0xe0f6ff }
            }
        }
        p
    }
}
struct Scene<'a> {
    win: &'a mut Window,
    origin: Point<Pixels>,
}
impl Scene<'_> {
    fn at(&self, x: Pixels, y: Pixels) -> Point<Pixels> {
        self.origin + point(x, y)
    }
}
fn orb(w: &mut Scene<'_>, x: f32, y: f32, r: f32, tint: u32, alpha: f32) {
    w.win.paint_quad(quad(
        Bounds::new(w.at(px(x - r), px(y - r)), size(px(2. * r), px(2. * r))),
        px(r),
        fade(rgb(tint), alpha),
        px(0.),
        transparent_black(),
        BorderStyle::default(),
    ));
}
fn flare(w: &mut Scene<'_>, x: f32, y: f32, r: f32, alpha: f32, tint: u32) {
    if alpha < 0.02 {
        return;
    }
    for j in (1..=7).rev() {
        orb(w, x, y, r * j as f32 * 0.22, tint, alpha * 0.064)
    }
    for i in 1..=6 {
        let n = r * (i as f32 / 6.);
        for (dx, dy) in [(0.52, n), (n, 0.52)] {
            w.win.paint_quad(fill(
                Bounds::new(w.at(px(x - dx), px(y - dy)), size(px(dx * 2.), px(dy * 2.))),
                fade(rgb(0xfff6ff), alpha * 0.20),
            ));
        }
    }
    orb(w, x, y, 1.15, 0xffffff, alpha);
}
fn shadow(
    w: &mut Scene<'_>,
    width: f32,
    height: f32,
    light: bool,
    liquid: bool,
    t: f32,
    mouse: (f32, f32),
) {
    let op = if light { 0.24 } else { 0.34 };
    let mut arc = PathBuilder::stroke(px(1.25));
    arc.move_to(w.at(px(width * 0.36), px(1.5)));
    arc.curve_to(
        w.at(px(width - 10.), px(height * 0.22)),
        w.at(px(width * 0.78), px(12.)),
    );
    if let Ok(path) = arc.build() {
        w.win.paint_path(
            path,
            gradient(110., fade(rgb(0xfda4af), op), fade(rgb(0xc084fc), op * 0.7)),
        )
    }
    let rad = if liquid { GLASS_RADIUS } else { RADIUS };
    let colors = [rgb(0x60a5fa), rgb(0xc084fc), rgb(0xfda4af), rgb(0xffffff)];
    for (i, head) in [t * 0.085, t * 0.085 + 0.52].into_iter().enumerate() {
        let mut prev = perimeter(head - TAIL_SPAN, width, height, rad);
        for n in 1..=SEGMENTS as usize {
            let f = n as f32 / SEGMENTS;
            let next = perimeter(head - TAIL_SPAN * (1. - f), width, height, rad);
            let k = ((f * 3.) as usize).min(2);
            let mix = |a: f32, b: f32| a + (b - a) * (f * 3. - k as f32);
            let (a, b) = (colors[k], colors[k + 1]);
            let mut path = PathBuilder::stroke(px(0.9 + f * 1.25));
            path.move_to(w.at(px(prev.0), px(prev.1)));
            path.line_to(w.at(px(next.0), px(next.1)));
            if let Ok(path) = path.build() {
                w.win.paint_path(
                    path,
                    Rgba {
                        r: mix(a.r, b.r),
                        g: mix(a.g, b.g),
                        b: mix(a.b, b.b),
                        a: f.powf(1.55) * if light { 0.68 } else { 0.85 },
                    },
                )
            }
            prev = next;
        }
        flare(
            w,
            prev.0,
            prev.1,
            9.5,
            if light { 0.65 } else { 0.88 },
            if i == 0 { 0xfda4af } else { 0xc084fc },
        )
    }
    let fy = height - FOOTER;
    let x = width * (0.5 + 0.3 * (t * 0.55).sin());
    for (offset, from, to) in [(-58., 0x60a5fa00, 0xc084fcaa), (0., 0xfda4afa0, 0xfda4af00)] {
        w.win.paint_quad(fill(
            Bounds::new(w.at(px(x + offset), px(fy)), size(px(58.), px(1.2))),
            gradient(90., rgba(from), rgba(to)),
        ));
    }
    flare(w, x, fy, 7.5, if light { 0.5 } else { 0.78 }, 0xc084fc);
    for (x, y, tint, phase) in [
        (width * 0.84, 3., 0xfda4af, 0.),
        (3., height * 0.42, 0xc084fc, 2.1),
        (width - 3., height * 0.68, 0x60a5fa, 4.2),
    ] {
        let near = (1. - (mouse.0 - x).hypot(mouse.1 - y) / 140.).max(0.);
        flare(
            w,
            x,
            y,
            7. + near * 4.,
            (0.25 + 0.25 * (t * 1.4 + phase).sin() + near * 0.45).min(0.92),
            tint,
        )
    }
}
impl Atmosphere {
    pub fn new(kind: Effect, light: bool, liquid: bool, c: &mut Context<Self>) -> Self {
        let tick = c.spawn(async move |this, cx| {
            let mut delay = 42;
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(delay))
                    .await;
                let Ok(next) = this.update(cx, |s, c| {
                    c.notify();
                    if s.wave > 0.15 {
                        25
                    } else if s.mouse.0 < 0. || s.mouse.1 < 0. {
                        84
                    } else {
                        42
                    }
                }) else {
                    break;
                };
                delay = next;
            }
        });
        Self {
            panel: Bounds::default(),
            kind,
            light,
            liquid,
            last: Instant::now(),
            age: 0.,
            mouse: (0., 0.),
            particles: vec![],
            _tick: tick,
            wave: 0.,
            wave_x: 0.5,
        }
    }
}
fn stroke(
    w: &mut Scene<'_>,
    a: (f32, f32),
    b: (f32, f32),
    control: (f32, f32),
    width: f32,
    col: Rgba,
) {
    let mut path = PathBuilder::stroke(px(width));
    path.move_to(w.at(px(a.0), px(a.1)));
    path.curve_to(w.at(px(b.0), px(b.1)), w.at(px(control.0), px(control.1)));
    if let Ok(path) = path.build() {
        w.win.paint_path(path, col)
    }
}
fn petal(w: &mut Scene<'_>, x: f32, y: f32, r: f32, angle: f32, col: Rgba) {
    let (s, c) = angle.sin_cos();
    let at = |a: f32, b: f32| w.at(px(x + r * (a * c - b * s)), px(y + r * (a * s + b * c)));
    let mut path = PathBuilder::fill();
    path.move_to(at(0., -1.));
    path.curve_to(at(0., 1.), at(0.85, -0.15));
    path.curve_to(at(0., -1.), at(-0.85, -0.15));
    path.close();
    if let Ok(shape) = path.build() {
        w.win.paint_path(shape, col)
    }
}
fn frost(w: &mut Scene<'_>, x: f32, y: f32, angle: f32, len: f32, depth: usize, tint: u32) {
    if depth == 0 || len < 4. {
        return;
    }
    let (s, c) = angle.sin_cos();
    let end = (x + c * len, y + s * len);
    stroke(
        w,
        (x, y),
        end,
        (x + c * len * 0.5, y + s * len * 0.5),
        0.45 + depth as f32 * 0.25,
        fade(rgb(tint), 0.08 + depth as f32 * 0.055),
    );
    for sign in [-1., 1.] {
        frost(
            w,
            x + len * c * 0.64,
            y + len * s * 0.64,
            angle + sign * 0.72,
            len * 0.55,
            depth - 1,
            tint,
        );
    }
}
fn scenery(
    w: &mut Scene<'_>,
    kind: Effect,
    width: f32,
    h: f32,
    light: bool,
    t: f32,
    pile: &[f32; 48],
    wave: f32,
    center: f32,
) {
    let floor = h - FOOTER;
    match kind {
        Effect::Spring => {
            let ink = rgba(if light { 0xbe185d42 } else { 0xf9a8d447 });
            stroke(
                w,
                (width + 4., 24.),
                (width - 76., 12.),
                (width - 34., 28.),
                1.4,
                ink,
            );
            stroke(
                w,
                (width - 28., 25.),
                (width - 62., 54.),
                (width - 44., 46.),
                1.4,
                ink,
            );
            for (x, y, r) in [
                (width - 24., 22., 4.8),
                (width - 48., 20., 4.),
                (width - 72., 13., 3.4),
                (width - 58., 50., 3.8),
            ] {
                for k in 0..5 {
                    let a = k as f32 * TAU / 5. + 0.1;
                    petal(
                        w,
                        x + a.cos() * r * 0.6,
                        y + a.sin() * r * 0.6,
                        r * 0.67,
                        a - FRAC_PI_2,
                        rgba(if light { 0xf472b67a } else { 0xfbcfe88c }),
                    )
                }
                orb(w, x, y, r * 0.22, 0xfde047, 0.75)
            }
            let mut grass = PathBuilder::stroke(px(0.9));
            for n in 0..(width / 10.) as usize {
                let x = n as f32 * 10. + 4.;
                let sway = (t * 1.8 + x).sin() * 1.6
                    + wave * (-((x / width - center) * 9.).abs()).exp() * 6.;
                for side in [-1., 0., 1.] {
                    let y = floor - 5. - (n as f32 * 3.54 + side).sin().abs() * 7.;
                    grass.move_to(w.at(px(x), px(floor)));
                    grass.curve_to(
                        w.at(px(x + side * 4. + sway), px(y)),
                        w.at(px(x + side), px(y + 3.)),
                    );
                }
            }
            if let Ok(path) = grass.build() {
                w.win
                    .paint_path(path, rgba(if light { 0x15803d72 } else { 0x86efac83 }))
            }
        }
        Effect::Summer => {
            for (x, y, r) in [
                (width - 26., 26., 18.),
                (width - 26., 26., 30.),
                (28., h - 46., 16.),
                (28., h - 46., 26.),
            ] {
                w.win.paint_quad(quad(
                    Bounds::new(w.at(px(x - r), px(y - r)), size(px(r * 2.), px(r * 2.))),
                    px(r),
                    transparent_black(),
                    px(1.),
                    rgba(if light { 0x0ea5e938 } else { 0x7dd3fc33 }),
                    BorderStyle::default(),
                ))
            }
            for (x, y, r) in [
                (width - 18., 18., 2.6),
                (width - 38., 12., 1.8),
                (width - 14., 42., 1.5),
                (20., h - 52., 2.2),
            ] {
                orb(w, x, y, r, if light { 0x38bdf8 } else { 0xbae6fd }, 0.5)
            }
        }
        Effect::Autumn => {
            let ink = rgba(if light { 0xb4530947 } else { 0xfb923c47 });
            stroke(
                w,
                (width + 4., 22.),
                (width - 68., 10.),
                (width - 32., 24.),
                1.4,
                ink,
            );
            stroke(
                w,
                (width - 26., 22.),
                (width - 54., 48.),
                (width - 40., 42.),
                1.4,
                ink,
            );
            for (x, y, r, a, color) in [
                (22., 26., 5.2, 0.4, 0xfb923c8c),
                (46., 18., 4.6, -0.5, 0xf59e0b8c),
                (54., 48., 4.8, 0.7, 0xef44447a),
                (68., 11., 4., -0.2, 0xeab3088c),
            ] {
                petal(w, width - x, y, r, a, rgba(color));
            }
        }
        Effect::Winter => {
            let ice = if light { 0x0ea5e9 } else { 0xe2f4ff };
            for (x, y, r, angle) in [
                (width, 0., 145., 2.45),
                (0., 0., 110., 0.72),
                (width, h, 125., 3.84),
                (0., h, 95., -0.63),
            ] {
                for i in 1..=8 {
                    orb(
                        w,
                        x,
                        y,
                        r * i as f32 / 8.,
                        ice,
                        if light { 0.03 } else { 0.022 },
                    )
                }
                frost(w, x, y, angle, r * 0.52, 3, ice);
                frost(w, x, y, angle + 0.43, r * 0.34, 3, ice);
            }
            let mut snow = PathBuilder::fill();
            snow.move_to(w.at(px(0.), px(floor + 1.)));
            for (i, level) in pile.iter().enumerate() {
                let x = width * i as f32 / 47.;
                let y = floor - 1. - level;
                if i == 0 {
                    snow.line_to(w.at(px(x), px(y)))
                } else {
                    snow.curve_to(
                        w.at(px(x), px(y)),
                        w.at(px(x - width / 94.), px(floor - 1. - pile[i - 1])),
                    )
                }
            }
            snow.line_to(w.at(px(width), px(floor + 1.)));
            snow.close();
            if let Ok(path) = snow.build() {
                w.win.paint_path(path, fade(rgb(ice), 0.56))
            }
        }
        Effect::Shadow => {
            for (x, y, r, color) in [
                (width - 28., 18., 72., 0xfda4af),
                (16., h * 0.44, 80., 0xc084fc),
                (width - 22., h - 42., 76., 0x60a5fa),
            ] {
                for i in 1..=9 {
                    orb(
                        w,
                        x,
                        y,
                        r * i as f32 / 9.,
                        color,
                        if light { 0.011 } else { 0.016 },
                    )
                }
            }
        }
    }
}
impl Render for Atmosphere {
    fn render(&mut self, w: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let dt = self.last.elapsed().as_secs_f32().min(0.08);
        self.last = Instant::now();
        self.age += dt;
        let (t, kind, light, liquid) = (self.age, self.kind, self.light, self.liquid);
        let size = self.panel.size;
        let (width, height) = (
            f32::from(size.width).max(40.),
            f32::from(size.height).max(40.),
        );
        let pos = w.mouse_position() - self.panel.origin;
        let (mx, my) = (f32::from(pos.x), f32::from(pos.y));
        let (dx, dy) = (
            (mx - self.mouse.0).clamp(-32., 32.),
            (my - self.mouse.1).clamp(-32., 32.),
        );
        let inside = mx > 0. && my > 0. && mx < width && my < height;
        self.mouse = if inside { (mx, my) } else { (-1., -1.) };
        self.wave *= (-dt * 2.4).exp();
        if inside && dx.abs() + dy.abs() > 0. {
            self.wave =
                (self.wave + (dx.hypot(dy) / (900. * dt.max(0.01))).min(1.) * 0.35).min(1.8);
            self.wave_x = mx / width;
        }
        if self.particles.is_empty() {
            self.particles = (0..kind.count())
                .map(|_| Particle::spawn(kind, light, width, height, true))
                .collect()
        }
        let mut pile = [0f32; 48];
        for p in &mut self.particles {
            let force = if inside {
                (1. - (mx - p.x).hypot(my - p.y) / 110.).max(0.)
            } else {
                0.
            };
            for (v, d) in p.wind.iter_mut().zip([dx, dy]) {
                *v = (*v + force * d * 1.6) * (-dt * 3.).exp()
            }
            p.life += dt;
            if kind == Effect::Shadow {
                p.x += (p.vx + p.wind[0]) * dt;
                p.y += (p.vy + p.wind[1]) * dt;
                if p.life >= p.lifetime
                    || p.x < -12.
                    || p.x > width + 12.
                    || p.y < -12.
                    || p.y > height + 12.
                {
                    *p = Particle::spawn(kind, light, width, height, false)
                }
                continue;
            }
            if p.settled && force * (dx.abs() + dy.abs()) > 2. {
                p.settled = false;
                p.wind[1] = -130. - force * 80.;
            }
            let bin = ((p.x / width * 48.) as usize).min(47);
            let floor = height - FOOTER - p.r * 0.4 - pile[bin];
            if p.settled {
                p.y = floor;
                pile[bin] = (pile[bin] + p.r * 0.55).min(14.);
                if p.life > 6. + p.phase {
                    *p = Particle::spawn(kind, light, width, height, false)
                }
                continue;
            }
            p.x = (p.x + (p.vx + p.wind[0] + (t * p.freq + p.phase).sin() * 14.) * dt)
                .rem_euclid(width);
            p.y += (p.vy + p.wind[1]) * dt;
            if kind == Effect::Summer {
                if p.y < -16. {
                    *p = Particle::spawn(kind, light, width, height, false)
                }
            } else if p.y > floor {
                p.y = floor;
                p.settled = true;
                p.life = 0.;
            }
        }
        let particles = self.particles.clone();
        let (wave, wave_x) = (self.wave, self.wave_x);
        canvas(
            |_, _, _| (),
            move |bounds, _, win, _| {
                let w = &mut Scene {
                    win,
                    origin: bounds.origin,
                };
                scenery(w, kind, width, height, light, t, &pile, wave, wave_x);
                if kind == Effect::Shadow {
                    shadow(w, width, height, light, liquid, t, (mx, my))
                }
                if kind == Effect::Summer {
                    let mut water = PathBuilder::stroke(px(1.2));
                    for n in 0..=60 {
                        let x = n as f32 * width / 60.;
                        let ripple = wave
                            * (-(x / width - wave_x).abs() * 7.).exp()
                            * (x * 0.14 - t * 9.).sin()
                            * 3.8;
                        let y = height - FOOTER - 2. + (x * 0.04 + t * 1.7).sin() * 2.5 + ripple;
                        let pt = w.at(px(x), px(y));
                        if n == 0 {
                            water.move_to(pt)
                        } else {
                            water.line_to(pt)
                        }
                    }
                    if let Ok(path) = water.build() {
                        w.win
                            .paint_path(path, gradient(90., rgba(0x2dd4bf48), rgba(0x7dd3fc89)))
                    }
                }
                for p in particles {
                    let pulse = 0.6 + 0.4 * (t * p.freq + p.phase).sin();
                    match kind {
                        Effect::Shadow => {
                            let a = p.alpha * (p.life / p.lifetime * PI).sin() * pulse;
                            if a > 0.02 {
                                orb(w, p.x, p.y, p.r, p.tint, a)
                            }
                            if p.r > 1.55 && a > 0.45 {
                                flare(w, p.x, p.y, p.r * 3.4, a * 0.72, p.tint)
                            }
                        }
                        Effect::Winter => orb(w, p.x, p.y, p.r, p.tint, p.alpha * 0.85),
                        Effect::Summer => {
                            for (scale, a) in [(4.8, 0.035), (2.8, 0.09), (1., 0.86)] {
                                orb(w, p.x, p.y, p.r * scale, p.tint, pulse * a)
                            }
                        }
                        Effect::Spring | Effect::Autumn => {
                            let angle = p.phase + if p.settled { 0. } else { t * p.freq };
                            let (sin, cos) = angle.sin_cos();
                            let at = |x: f32, y: f32| {
                                w.at(
                                    px(p.x + p.r * (x * cos - y * sin)),
                                    px(p.y + p.r * (y * cos + x * sin)),
                                )
                            };
                            let mut path = PathBuilder::fill();
                            path.move_to(at(-1., 0.));
                            if kind == Effect::Spring {
                                path.cubic_bezier_to(at(0.8, 0.), at(0.05, -0.6), at(1.2, -0.9));
                                path.cubic_bezier_to(at(-1., 0.), at(1.2, 0.8), at(-0.15, 0.7));
                            } else {
                                path.curve_to(at(1., 0.), at(0., -0.85));
                                path.curve_to(at(-1., 0.), at(0., 0.85));
                            }
                            path.close();
                            if let Ok(path) = path.build() {
                                w.win.paint_path(path, fade(rgb(p.tint), p.alpha))
                            }
                        }
                    }
                }
            },
        )
        .absolute()
        .size_full()
        .top_0()
        .left_0()
    }
}
#[cfg(test)]
mod tests {
    use super::perimeter;
    #[test]
    fn stream_tracks_rounded_border() {
        for r in [14., 20.] {
            for i in -200..1100 {
                let (x, y, nx, ny) = perimeter(i as f32 / 1000., 404., 628., r);
                assert!((0.99..=403.01).contains(&x) && (0.99..=627.01).contains(&y));
                assert!((nx.hypot(ny) - 1.).abs() < 0.0001);
            }
        }
    }
}
