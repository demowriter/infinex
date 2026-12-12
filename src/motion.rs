//! Short-lived GPUI overlay for pointer light, traveling borders and press ripples.
use crate::{
    effects::perimeter,
    ui::{fade, Palette},
};
use gpui::*;
use std::time::{Duration, Instant};

/// The original two independent fades in motion.js::morphCurves.
pub fn morph_opacity(t: f32, opening: bool) -> (f32, f32) {
    let smooth = |a: f32, b: f32, x: f32| {
        let v = ((x - a) / (b - a)).clamp(0., 1.);
        v * v * (3. - 2. * v)
    };
    if opening {
        (1. - smooth(0., 0.36, t), smooth(0.1, 0.68, t))
    } else {
        (smooth(0.4, 0.9, 1. - t), 1. - smooth(0., 0.54, 1. - t))
    }
}
/// Closed form of the unit-mass damped spring used by playDockMorph in motion.js.
pub fn spring(age: f32, opening: bool) -> f32 {
    let (k, d): (f32, f32) = if opening { (460., 34.) } else { (500., 36.) };
    let a = d / 2.;
    let b = (k - a * a).sqrt();
    1. - (-age * a).exp() * ((age * b).cos() + a / b * (age * b).sin())
}
#[derive(Clone, Copy)]
struct Glow {
    bounds: Bounds<Pixels>,
    at: Point<Pixels>,
    time: Instant,
}
#[derive(Default)]
pub struct PointerFx {
    hot: Option<Glow>,
    press: Option<Glow>,
    burst: Option<(Glow, u32)>,
    tick: Option<Task<()>>,
}
impl PointerFx {
    pub fn reset(&mut self, c: &mut Context<Self>) {
        self.hot = None;
        self.press = None;
        self.burst = None;
        self.tick = None;
        c.notify()
    }
    pub fn celebrate(&mut self, tint: u32, c: &mut Context<Self>) {
        if let Some(mut g) = self.press.or(self.hot) {
            g.time = Instant::now();
            self.burst = Some((g, tint));
            c.notify();
        }
    }
    pub fn hit(
        &mut self,
        bounds: Bounds<Pixels>,
        at: Point<Pixels>,
        press: bool,
        c: &mut Context<Self>,
    ) {
        if !bounds.contains(&at) {
            return;
        }
        // Nested buttons receive the event before their parent cards.
        if self.hot.is_some_and(|g| {
            g.at == at
                && g.time.elapsed().as_millis() < 3
                && g.bounds.size.width < bounds.size.width
        }) {
            return;
        }
        let glow = Glow {
            bounds,
            at,
            time: Instant::now(),
        };
        if press {
            self.press = Some(glow)
        }
        self.hot = Some(glow);
        if self.tick.is_some() {
            return;
        }
        c.notify();
        self.tick = Some(c.spawn(async move |this, cx| loop {
            cx.background_executor()
                .timer(Duration::from_millis(33))
                .await;
            let keep = this
                .update(cx, |s, c| {
                    if s.hot.is_some_and(|g| g.time.elapsed().as_secs_f32() > 2.1) {
                        s.hot = None
                    }
                    if s.press
                        .is_some_and(|g| g.time.elapsed().as_secs_f32() > 0.46)
                    {
                        s.press = None
                    }
                    c.notify();
                    if s.burst
                        .is_some_and(|(g, _)| g.time.elapsed().as_secs_f32() > 0.52)
                    {
                        s.burst = None
                    }
                    if s.hot.is_none() && s.press.is_none() && s.burst.is_none() {
                        s.tick = None;
                        false
                    } else {
                        true
                    }
                })
                .unwrap_or(false);
            if !keep {
                break;
            }
        }))
    }
}
pub(crate) fn disk(w: &mut Window, center: Point<Pixels>, r: f32, col: Rgba) {
    let r = px(r);
    w.paint_quad(quad(
        Bounds::new(center - point(r, r), size(2. * r, 2. * r)),
        r,
        col,
        px(0.),
        transparent_black(),
        BorderStyle::default(),
    ))
}
impl Render for PointerFx {
    fn render(&mut self, w: &mut Window, c: &mut Context<Self>) -> impl IntoElement {
        let p = *c.global::<Palette>();
        let mouse = w.mouse_position();
        let hot = self.hot.filter(|g| g.bounds.contains(&mouse));
        let press = self.press;
        let burst = self.burst;
        let phase = std::time::Instant::now()
            .duration_since(*START.get_or_init(Instant::now))
            .as_secs_f32()
            / 2.1;
        canvas(
            |_, _, _| (),
            move |_, _, w, _| {
                if let Some(g) = hot {
                    let (width, height) = (
                        f32::from(g.bounds.size.width),
                        f32::from(g.bounds.size.height),
                    );
                    let fadeout = ((2.1 - g.time.elapsed().as_secs_f32()) * 3.).clamp(0., 1.);
                    if p.liquid && (width - 34.).abs() < 3. && (height - 34.).abs() < 3. {
                        for i in 1..=10 {
                            disk(
                                w,
                                mouse,
                                i as f32 * 4.,
                                fade(
                                    if i < 5 { rgb(0x38bdf8) } else { p.accent },
                                    0.031 * fadeout,
                                ),
                            )
                        }
                    }
                    w.with_content_mask(Some(ContentMask { bounds: g.bounds }), |w| {
                        let radius = if width > 110. { 79. } else { 46. };
                        for n in 1..=7 {
                            disk(
                                w,
                                mouse,
                                radius * n as f32 / 7.,
                                fade(p.accent, 0.017 * fadeout),
                            )
                        }
                        if width < 18. || height < 18. {
                            return;
                        }
                        let pt = |u| {
                            let (x, y, _, _) = perimeter(u, width, height, 8.);
                            g.bounds.origin + point(px(x), px(y))
                        };
                        for i in 0..14 {
                            let f = i as f32 / 14.;
                            let mut line = PathBuilder::stroke(px(1.25));
                            line.move_to(pt(phase - 0.36 * f));
                            line.line_to(pt(phase - 0.36 * (f + 1. / 14.)));
                            if let Ok(path) = line.build() {
                                w.paint_path(
                                    path,
                                    fade(
                                        if i < 3 { p.secondary } else { p.accent },
                                        (1. - f) * 0.84 * fadeout,
                                    ),
                                )
                            }
                        }
                    })
                }
                if let Some((g, tint)) = burst {
                    let t = (g.time.elapsed().as_secs_f32() / 0.52).min(1.);
                    let dist = 14. * (1. - (1. - t).powi(3));
                    for i in 0..6 {
                        let (s, co) = (i as f32 * std::f32::consts::TAU / 6.).sin_cos();
                        disk(
                            w,
                            g.at + point(px(dist * co), px(dist * s)),
                            1.8 - 0.9 * t,
                            fade(rgb(tint), 1. - t),
                        )
                    }
                }
                if let Some(g) = press {
                    let t = (g.time.elapsed().as_secs_f32() / 0.46).min(1.);
                    let extent = f32::from(g.bounds.size.width.max(g.bounds.size.height)).max(24.);
                    w.with_content_mask(Some(ContentMask { bounds: g.bounds }), |w| {
                        disk(
                            w,
                            g.at,
                            extent * 0.95 * 1.3 * (1. - (1. - t).powi(3)),
                            fade(
                                if p.light { p.accent } else { rgb(0xffffff) },
                                0.20 * (1. - t),
                            ),
                        )
                    })
                }
            },
        )
        .absolute()
        .inset_0()
        .size_full()
    }
}
static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
#[cfg(test)]
mod tests {
    use super::spring;
    #[test]
    fn neither_end_of_morph_has_a_blank_frame() {
        for opening in [false, true] {
            assert_eq!(super::morph_opacity(0., opening), (1., 0.));
            assert_eq!(super::morph_opacity(1., opening), (0., 1.));
            for i in 0..=100 {
                let (a, b) = super::morph_opacity(i as f32 / 100., opening);
                assert!(a + b > 0.);
            }
        }
    }
    #[test]
    fn transitions_converge() {
        for opening in [true, false] {
            assert_eq!(spring(0., opening), 0.);
            assert!((spring(0.4, opening) - 1.).abs() < 0.003);
        }
    }
}

/// Distance kernel, lift and spring coefficients from attachPanelCardWave.
#[derive(Default)]
pub struct CardWave {
    from: Option<(u8, usize)>,
    to: Option<(u8, usize)>,
    start: Option<Instant>,
    tick: Option<Task<()>>,
}
impl CardWave {
    pub fn target(&mut self, slot: (u8, usize), on: bool, c: &mut Context<crate::dock::Dock>) {
        if !on && self.to != Some(slot) {
            return;
        }
        let now = Instant::now();
        if self.to.is_some() || self.start.is_none_or(|s| s.elapsed().as_millis() > 40) {
            self.from = self.to;
        }
        self.to = on.then_some(slot);
        self.start = Some(now);
        self.tick = Some(c.spawn(async move |this, cx| {
            while now.elapsed().as_secs_f32() < 0.36 {
                cx.background_executor()
                    .timer(Duration::from_millis(17))
                    .await;
                if this.update(cx, |_, c| c.notify()).is_err() {
                    break;
                }
            }
        }));
    }
    pub fn sample(&self, layer: u8, i: usize, cols: usize) -> (f32, f32) {
        let Some(time) = self.start else {
            return (1., 0.);
        };
        let (radius, scale, lift, sx, sy) = match (layer, cols) {
            (0, 1) => (118., 0.56, 0., 42., 42.),
            (0, _) => (96., 0.3, 0., 42., 42.),
            (1, 5) => (128., 0.14, 4.5, 68., 54.),
            (1, 3) => (148., 0.10, 4., 113., 69.),
            (2, 2) => (155., 0.075, 3.5, 170., 50.),
            _ => (115., 0.032, 2.5, 0., if layer == 1 { 38. } else { 50. }),
        };
        let field = |target: Option<(u8, usize)>| {
            let Some((kind, j)) = target else { return 0. };
            if kind != layer {
                return 0.;
            }
            let x = (i % cols).abs_diff(j % cols) as f32 * sx;
            let y = (i / cols).abs_diff(j / cols) as f32 * sy;
            0.5 * (1. + (std::f32::consts::PI * (x.hypot(y) / radius).min(1.)).cos())
        };
        let t = time.elapsed().as_secs_f32();
        let f = 151f32.sqrt();
        let k = if t >= 0.36 {
            1.
        } else {
            1. - (-13. * t).exp() * ((f * t).cos() + 13. / f * (f * t).sin())
        };
        let weight = (field(self.from) * (1. - k) + field(self.to) * k).max(0.);
        (1. + scale * weight, -lift * weight)
    }
}

// Retarget the analytic spring at the event time, carrying momentum across reversals.
#[derive(Clone, Copy, Default)]
pub struct Spring {
    start: Option<Instant>,
    x: f32,
    v: f32,
    goal: f32,
}
impl Spring {
    pub fn at(self, now: Instant) -> (f32, f32) {
        let Some(start) = self.start else {
            return (self.goal, 0.);
        };
        let t = now.saturating_duration_since(start).as_secs_f32();
        if t >= 0.52 {
            return (self.goal, 0.);
        }
        let a = 13.;
        let b = 171f32.sqrt();
        let (s, c) = (b * t).sin_cos();
        let e = (-a * t).exp();
        let x = self.x - self.goal;
        (
            self.goal + e * (x * c + (self.v + a * x) * s / b),
            e * (self.v * c - (340. * x + a * self.v) * s / b),
        )
    }
    pub fn aim(&mut self, goal: f32, now: Instant) {
        if goal == self.goal {
            return;
        }
        (self.x, self.v) = self.at(now);
        self.goal = goal;
        self.start = Some(now);
    }
    pub fn moving(&self, now: Instant) -> bool {
        self.start
            .is_some_and(|s| now.saturating_duration_since(s).as_millis() < 520)
    }
}

#[derive(Default)]
pub struct Lens {
    items: Vec<[Spring; 3]>,
}
impl Lens {
    pub fn raised(&self) -> bool {
        self.items.iter().any(|s| s[0].goal > 0.)
    }
    pub fn release(&mut self) -> bool {
        if !self.raised() {
            return false;
        }
        let now = Instant::now();
        for s in self.items.iter_mut().flatten() {
            s.aim(0., now)
        }
        true
    }
    pub fn aim(
        &mut self,
        centers: &[Point<Pixels>],
        cursor: Option<Point<Pixels>>,
        cols: usize,
        left: bool,
    ) -> bool {
        let mut changed = false;
        let now = Instant::now();
        self.items.resize(centers.len(), Default::default());
        let dir = if left { 1. } else { -1. };
        let mut prefix = 0.;
        let mut last = 0.;
        let mut anchor = 0.;
        let mut goals = Vec::with_capacity(centers.len());
        for (i, p) in centers.iter().enumerate() {
            let (dx, dy) = cursor.map_or((200., 200.), |q| {
                (f32::from(q.x - p.x), f32::from(q.y - p.y))
            });
            let distance = if cols == 1 {
                dy.abs() / 118.
            } else {
                dx.hypot(dy) / 96.
            };
            let weight = 0.5 * (1. + (distance.min(1.) * std::f32::consts::PI).cos());
            if cols == 1 {
                let extra = 0.56 * weight;
                if i > 0 {
                    let delta = (18. * (last + extra) - 3.5).max(0.);
                    prefix += delta;
                    let span = f32::from(p.y - centers[i - 1].y).max(1.);
                    anchor += delta * (1. + dy / span).clamp(0., 1.);
                }
                goals.push([extra, dir * 10. * weight, prefix]);
                last = extra;
            } else {
                let inward = i % cols == if left { cols - 1 } else { 0 };
                let y = if dy.abs() > 4. {
                    -dy.signum() * 5. * weight * (1. - weight)
                } else {
                    0.
                };
                goals.push([0.3 * weight, dir * weight * if inward { 6. } else { 2. }, y]);
            }
        }
        for (springs, mut goal) in self.items.iter_mut().zip(goals) {
            goal[2] -= anchor;
            for (spring, v) in springs.iter_mut().zip(goal) {
                changed |= spring.goal != v;
                spring.aim(v, now)
            }
        }
        changed
    }
    pub fn sample(&self, i: usize, now: Instant) -> [f32; 3] {
        self.items
            .get(i)
            .copied()
            .unwrap_or_default()
            .map(|s| s.at(now).0)
    }
    pub fn moving(&self, now: Instant) -> bool {
        self.items.iter().flatten().any(|s| s.moving(now))
    }
}
#[cfg(test)]
mod lens_tests {
    use super::{point, px, Duration, Instant, Lens, Spring};
    #[test]
    fn reversal_keeps_position_and_velocity() {
        let mut spring = Spring::default();
        let t = Instant::now();
        spring.aim(1., t);
        let turn = t + Duration::from_millis(85);
        let (x, v) = spring.at(turn);
        assert!(x > 0. && v > 0.);
        spring.aim(0., turn);
        let (y, u) = spring.at(turn);
        assert!((x - y).abs() < 0.0001 && (v - u).abs() < 0.001);
        assert_eq!(spring.at(t + Duration::from_secs(1)), (0., 0.));
    }
    #[test]
    fn lens_tracks_fractional_hover_and_releases() {
        let mut lens = Lens::default();
        let centers = [0., 42., 84., 126.].map(|y| point(px(20.), px(y)));
        for left in [false, true] {
            lens.aim(&centers, Some(point(px(20.), px(63.))), 1, left);
            let end = Instant::now() + Duration::from_secs(1);
            let [a, x, y] = lens.sample(1, end);
            let [b, _, z] = lens.sample(2, end);
            assert!(a > 0.5 && (a - b).abs() < 0.001 && y < 0. && z > 0. && (x > 0.) == left);
            lens.aim(&centers, None, 1, left);
            assert_eq!(
                lens.sample(1, Instant::now() + Duration::from_secs(1)),
                [0.; 3]
            );
        }
    }
}

/// Keep the mini player's clock local to the four bars and drop it on pause.
pub struct Meter {
    start: Instant,
    _tick: Task<()>,
}
impl Meter {
    pub fn new(c: &mut Context<Self>) -> Self {
        Self {
            start: Instant::now(),
            _tick: c.spawn(async move |this, cx| loop {
                cx.background_executor()
                    .timer(Duration::from_millis(55))
                    .await;
                if this.update(cx, |_, c| c.notify()).is_err() {
                    break;
                }
            }),
        }
    }
}
impl Render for Meter {
    fn render(&mut self, _: &mut Window, c: &mut Context<Self>) -> impl IntoElement {
        let mut bars = crate::ui::row().items_end().gap(px(2.)).h(px(13.));
        let age = self.start.elapsed().as_secs_f32();
        for (duration, delay) in [(0.65, 0.), (0.52, 0.15), (0.74, 0.3), (0.58, 0.1)] {
            let weight =
                0.5 - 0.5 * ((age - delay).max(0.) / duration * std::f32::consts::PI).cos();
            bars = bars.child(
                div()
                    .rounded_full()
                    .w(px(2.5))
                    .h(px(3. + 10. * weight))
                    .bg(fade(c.global::<Palette>().accent, 0.65 + 0.35 * weight)),
            );
        }
        bars
    }
}
