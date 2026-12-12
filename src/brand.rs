//! Dual trails on the lemniscate from motion.js. No animation task while idle.
use crate::{
    design::*,
    ui::{fade, Palette},
};
use gpui::{prelude::*, *};
use std::time::{Duration, Instant};

pub struct Brand {
    slim: bool,
    hover: bool,
    inside: bool,
    phase: f32,
    speed: f32,
    frame: Instant,
    active: Instant,
    tick: Option<Task<()>>,
}
impl Brand {
    pub fn new(slim: bool, c: &mut Context<Self>) -> Self {
        let mut s = Self {
            slim,
            hover: false,
            inside: false,
            phase: 0.6,
            speed: 1.,
            frame: Instant::now(),
            active: Instant::now(),
            tick: None,
        };
        if !slim {
            s.wake(c)
        }
        s
    }
    pub fn resize(&mut self, slim: bool, c: &mut Context<Self>) {
        self.slim = slim;
        self.hover = false;
        self.inside = false;
        self.tick = None;
        if !slim {
            self.wake(c)
        }
        c.notify()
    }
    pub fn entered(&mut self, inside: bool, c: &mut Context<Self>) {
        self.inside = inside;
        self.wake(c)
    }
    fn wake(&mut self, c: &mut Context<Self>) {
        self.active = Instant::now();
        if self.tick.is_some() {
            return;
        }
        self.frame = self.active;
        self.tick = Some(c.spawn(async move |this, cx| loop {
            let interval = if this.read_with(cx, |s, _| s.hover).unwrap_or(false) {
                16
            } else {
                42
            };
            cx.background_executor()
                .timer(Duration::from_millis(interval))
                .await;
            if !this
                .update(cx, |s, c| {
                    if !s.inside && !s.hover && s.active.elapsed().as_millis() >= ORBIT_IDLE as u128
                    {
                        s.tick = None;
                        return false;
                    }
                    let dt = s.frame.elapsed().as_secs_f32().min(0.08);
                    s.frame = Instant::now();
                    let speed = if s.slim && s.hover { 2.35 } else { 1.0 };
                    s.speed += (speed - s.speed) * (dt * 6.).min(1.);
                    s.phase += dt * s.speed;
                    c.notify();
                    true
                })
                .unwrap_or(false)
            {
                break;
            }
        }))
    }
}
fn glow(w: &mut Window, center: Point<Pixels>, radius: f32, color: Rgba, strength: f32) {
    for j in (1..=10).rev() {
        let r = j as f32 / 10.;
        crate::motion::disk(
            w,
            center,
            radius * r,
            fade(color, strength * (1.05 - r) * 0.34),
        );
    }
}
fn orbit(t: f32, index: usize) -> (f32, f32) {
    let x = ORBIT_RX[index] * t.cos();
    let y = ORBIT_RY[index] * (2. * t).sin() * 0.5;
    let (sin, cos) = ORBIT_TILT[index].sin_cos();
    (x * cos - y * sin, x * sin + y * cos)
}
impl Render for Brand {
    fn render(&mut self, _: &mut Window, c: &mut Context<Self>) -> impl IntoElement {
        let i = usize::from(!self.slim);
        let p = *c.global::<Palette>();
        let phase = self.phase;
        let (width, height) = if self.slim { (40., 40.) } else { (26., 18.) };
        div()
            .id("orbital")
            .flex_none()
            .w(px(width))
            .h(px(height))
            .on_hover(c.listener(|s, on: &bool, _, c| {
                s.hover = *on;
                s.wake(c)
            }))
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, w, _| {
                        let point_at = |t| {
                            let (x, y) = orbit(t, i);
                            bounds.center() + point(px(x), px(y))
                        };
                        let center = bounds.center();
                        let well = if i == 0 { 19.2 } else { 12.2 };
                        glow(w, center, well, p.accent, 0.42);
                        glow(
                            w,
                            center,
                            well * 0.58,
                            rgb(0x030510),
                            if p.light { 0.37 } else { 0.78 },
                        );
                        let (sin, cos) = ORBIT_TILT[i].sin_cos();
                        for (dir, color) in [(-1., p.accent), (1., p.secondary)] {
                            let d = ORBIT_RX[i] * 0.56 * dir;
                            let star = center + point(px(cos * d), px(sin * d));
                            let r = if i == 0 { 4.8 } else { 3. };
                            glow(w, star, r, color, 0.96);
                            glow(w, star, r * 0.53, rgb(0xffffff), 0.87);
                        }
                        let mut base = PathBuilder::stroke(px(1.));
                        base.move_to(point_at(0.));
                        for n in 1..=64 {
                            base.line_to(point_at(n as f32 * std::f32::consts::TAU / 64.));
                        }
                        if let Ok(path) = base.build() {
                            w.paint_path(path, fade(p.dim, 0.64))
                        }
                        for (k, color) in [p.accent, p.secondary].into_iter().enumerate() {
                            let head = phase * 1.65 + k as f32 * std::f32::consts::PI;
                            let steps = ORBIT_STEPS[i];
                            for n in (0..steps as usize).rev() {
                                let f = n as f32 / steps;
                                let level = (1. - f).powf(1.8);
                                let mut edge = PathBuilder::stroke(px(((3.4 * level + 0.6)
                                    * ORBIT_SCALE[i])
                                    .max(0.7)));
                                edge.move_to(point_at(head - f * 2.15));
                                edge.line_to(point_at(head - (f + 1. / steps) * 2.15));
                                let blend = |v: f32| 1. - (1. - v) * (f * 1.7).min(1.);
                                if let Ok(path) = edge.build() {
                                    w.paint_path(
                                        path,
                                        Rgba {
                                            r: blend(color.r),
                                            g: blend(color.g),
                                            b: blend(color.b),
                                            a: level * 0.96,
                                        },
                                    );
                                }
                            }
                            glow(
                                w,
                                point_at(head),
                                if i == 0 { 4.8 } else { 3.36 },
                                color,
                                1.,
                            );
                            for (r, alpha) in [(1.6, 0.32), (1., 0.98)] {
                                let radius = px(r * ORBIT_SCALE[i] * 3.5);
                                let origin = point_at(head) - point(radius, radius);
                                w.paint_quad(quad(
                                    Bounds::new(origin, size(radius * 2., radius * 2.)),
                                    radius,
                                    fade(if r == 1. { rgb(0xffffff) } else { color }, alpha),
                                    px(0.),
                                    transparent_black(),
                                    BorderStyle::default(),
                                ))
                            }
                        }
                        if i == 0 {
                            for n in 0..6 {
                                let k = n as f32;
                                let t = phase * (0.65 + (n % 3) as f32 * 0.18) + k * 1.37;
                                let x = ORBIT_RX[i] * (0.94 + (n % 2) as f32 * 0.12) * t.cos();
                                let y = ORBIT_RY[i]
                                    * (0.94 + (n % 3) as f32 * 0.08)
                                    * (2. * t).sin()
                                    * 0.5;
                                let at =
                                    center + point(px(x * cos - y * sin), px(x * sin + y * cos));
                                let a = 0.35 + 0.65 * (phase * 2.2 + k * 1.9).sin().abs();
                                crate::motion::disk(
                                    w,
                                    at,
                                    0.85 * (0.7 + 0.5 * a),
                                    fade(rgb(0xffffff), a * 0.85),
                                );
                            }
                        }
                    },
                )
                .size_full(),
            )
    }
}
