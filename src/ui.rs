use crate::{config::AppConfig, dock::Dock};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use gpui::{prelude::*, *};
use std::{cell::Cell, sync::Arc};

pub fn row() -> Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(6.))
        .flex_none()
}
pub fn col() -> Div {
    div().flex().flex_col().gap(px(8.)).min_w_0()
}
pub fn space() -> Div {
    div().flex_1()
}
pub fn muted(label: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(12.))
        .line_height(px(18.))
        .opacity(0.67)
        .child(label.into())
}
pub fn heading(label: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(14.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(label.into())
}
pub fn card() -> Div {
    col()
        .p(px(10.))
        .flex_none()
        .rounded(px(11.))
        .border_1()
        .border_color(rgba(0x8995af29))
        .bg(rgba(0x91a1b316))
}
pub fn scroll(id: impl Into<ElementId>) -> Stateful<Div> {
    col().id(id).flex_1().min_h_0().overflow_y_scroll()
}
pub fn data_image(data: &str) -> Option<Arc<Image>> {
    let (kind, bytes) = data.split_once(',')?;
    let format = if kind.contains("webp") {
        ImageFormat::Webp
    } else if kind.contains("jpeg") {
        ImageFormat::Jpeg
    } else {
        ImageFormat::Png
    };
    Some(Arc::new(Image::from_bytes(format, B64.decode(bytes).ok()?)))
}
pub fn picture(data: &str, max_h: f32) -> Div {
    div()
        .flex()
        .items_center()
        .justify_center()
        .h(px(max_h))
        .w_full()
        .flex_none()
        .rounded(px(7.))
        .overflow_hidden()
        .when_some(data_image(data), |d, img_data| {
            d.child(img(img_data).size_full().object_fit(ObjectFit::Contain))
        })
}
pub fn icon(data: Option<&str>, name: &str, sz: f32) -> Div {
    let node = div()
        .size(px(sz))
        .flex_none()
        .flex()
        .items_center()
        .justify_center();
    // Keep the same GPUI texture identity across animation frames.
    thread_local! {
        static ICONS: std::cell::RefCell<std::collections::VecDeque<(String,Arc<Image>)>> = Default::default();
    }
    let source = data.and_then(|uri| {
        if uri.len() > 96 * 1024 {
            return data_image(uri);
        }
        ICONS.with_borrow_mut(|items| {
            if let Some(i) = items.iter().position(|(s, _)| s == uri) {
                let item = items.remove(i)?;
                items.push_front(item);
            } else {
                let decoded = data_image(uri)?;
                items.push_front((uri.to_owned(), decoded));
                items.truncate(64);
            }
            Some(items.front()?.1.clone())
        })
    });
    if let Some(source) = source {
        node.child(img(source).size_full().object_fit(ObjectFit::Contain))
    } else {
        node.bg(rgba(0x7489ae37))
            .rounded(px(sz * 0.24))
            .text_size(px(sz * 0.47))
            .font_weight(FontWeight::SEMIBOLD)
            .child(
                name.chars()
                    .next()
                    .unwrap_or('·')
                    .to_uppercase()
                    .to_string(),
            )
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct Palette {
    pub bg: Rgba,
    pub base: Rgba,
    pub fg: Rgba,
    pub accent: Rgba,
    pub wash: Rgba,
    pub hover: Rgba,
    pub light: bool,
    pub dim: Rgba,
    pub line: Rgba,
    pub liquid: bool,
    pub secondary: Rgba,
    pub rim: Rgba,
    pub tint: Rgba,
    pub muted: Rgba,
    pub running: u32,
    pub tray: u32,
    pub idle: u32,
    pub angle: f32,
    pub input: Rgba,
}
impl Global for Palette {}
pub fn accent(name: &str, light: bool) -> u32 {
    if let Some(skin) = crate::design::persona(name, false, false) {
        return skin.primary;
    }
    match name {
        "sky" => 0x38bdf8,
        "indigo" => 0x818cf8,
        "violet" => 0xa78bfa,
        "emerald" => 0x34d399,
        "amber" => 0xfbbf24,
        "rose" => 0xfb7185,
        v if v.starts_with('#') => u32::from_str_radix(&v[1..], 16).unwrap_or(0x38bdf8),
        _ => {
            if light {
                0x18181b
            } else {
                0xfafafa
            }
        }
    }
}
pub fn fade(mut color: Rgba, alpha: f32) -> Rgba {
    color.a = alpha;
    color
}
pub fn gradient(angle: f32, a: Rgba, b: Rgba) -> Background {
    linear_gradient(angle, linear_color_stop(a, 0.), linear_color_stop(b, 1.))
}
impl Palette {
    pub fn new(cfg: &AppConfig) -> Self {
        use crate::design::*;
        let light = cfg.theme == "light";
        let liquid = cfg.glass_mode == "liquid";
        let a = if liquid {
            cfg.glass_opacity
        } else {
            cfg.panel_opacity
        } as f32
            / 100.;
        let accent = rgb(accent(
            if cfg.persona_theme.is_empty() {
                &cfg.accent_color
            } else {
                &cfg.persona_theme
            },
            light,
        ));
        let rgba_value = |v: &[f32]| Rgba {
            r: v[0] / 255.,
            g: v[1] / 255.,
            b: v[2] / 255.,
            a: v[3] + a * v.get(4).copied().unwrap_or(0.),
        };
        let (bg, base, angle, secondary, rim) =
            if let Some(s) = persona(&cfg.persona_theme, liquid, light) {
                (
                    rgba_value(&s.top),
                    rgba_value(&s.bottom),
                    s.angle,
                    rgb(s.secondary),
                    rgba_value(&s.rim),
                )
            } else {
                let bg = match (light, liquid) {
                    (true, true) => fade(rgb(0xf8fcff), a * 0.44),
                    (false, true) => fade(rgb(0x080c16), a * 0.56),
                    (true, false) => fade(rgb(0xfafafa), a),
                    (false, false) => fade(rgb(0x0b0b0c), a),
                };
                let rim = if liquid {
                    if light {
                        rgba(0xffffffdb)
                    } else {
                        rgba(0xffffff61)
                    }
                } else if light {
                    rgba(0x18181b1f)
                } else {
                    rgba(0xfafafa1c)
                };
                (bg, bg, 180., accent, rim)
            };
        let (tint, hover, input) = match (light, liquid) {
            (true, true) => (
                fade(rgb(0xffffff), 0.2 + a * 0.28),
                fade(rgb(0xffffff), 0.36 + a * 0.30),
                fade(rgb(0xffffff), 0.24 + a * 0.28),
            ),
            (false, true) => (
                fade(rgb(0x0c101c), 0.12 + a * 0.24),
                fade(rgb(0x181e30), 0.24 + a * 0.28),
                fade(rgb(0x080c16), 0.16 + a * 0.26),
            ),
            (true, false) => (
                fade(rgb(0xf2f2f4), a * 0.88),
                fade(rgb(0xe7e7ea), (a * 0.96 + 0.08).min(1.)),
                fade(rgb(0xececef), a * 0.85),
            ),
            (false, false) => (
                fade(rgb(0x16161a), a * 0.88),
                fade(rgb(0x222227), (a * 0.96 + 0.08).min(1.)),
                fade(rgb(0x131316), a * 0.85),
            ),
        };
        Self {
            light,
            liquid,
            accent,
            bg,
            base,
            angle,
            secondary,
            rim,
            tint,
            input,
            hover,
            fg: rgb(if light {
                LIGHT_TEXT_PRIMARY
            } else {
                DARK_TEXT_PRIMARY
            }),
            dim: rgb(if light {
                LIGHT_TEXT_SECONDARY
            } else {
                DARK_TEXT_SECONDARY
            }),
            muted: rgb(if light {
                LIGHT_TEXT_MUTED
            } else {
                DARK_TEXT_MUTED
            }),
            running: if light { LIGHT_RUNNING } else { DARK_RUNNING },
            tray: if light { LIGHT_TRAY } else { DARK_TRAY },
            idle: if light { LIGHT_IDLE } else { DARK_IDLE },
            line: rgba(match (light, liquid) {
                (true, true) => 0xffffff94,
                (true, false) => 0x18181b14,
                (false, true) => 0xffffff33,
                _ => 0xfafafa14,
            }),
            wash: fade(accent, 0.16),
        }
    }
    pub fn glass(&self, base: Div, r: f32) -> Div {
        let p = *self;
        let border = if p.liquid {
            rgba(if p.light { 0xffffffb8 } else { 0xffffff3d })
        } else {
            p.line
        };
        let node = base
            .relative()
            .rounded(px(r))
            .border_1()
            .border_color(border)
            .bg(p.tint)
            .hover(move |s| s.bg(p.hover).border_color(fade(p.accent, 0.62)));
        if !p.liquid {
            return node;
        }
        let (a, b, c, top, bottom) = if p.light {
            (0.56, 0.12, 0.26, 0.94, 0.06)
        } else {
            (0.26, 0.035, 0.145, 0.72, 0.28)
        };
        let white = rgb(0xffffff);
        let highlight = |from: f32, to: f32| gradient(180., fade(white, from), fade(white, to));
        self.bevel(node, r)
            .shadow(vec![BoxShadow {
                inset: false,
                color: fade(rgb(0x000000), if p.light { 0.08 } else { 0.18 }).into(),
                offset: point(px(0.), px(3.)),
                blur_radius: px(10.),
                spread_radius: px(-2.),
            }])
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .h(relative(if p.light { 0.38 } else { 0.34 }))
                    .rounded_t(px(r - 0.5))
                    .border_t_1()
                    .border_color(fade(white, top))
                    .bg(highlight(a, b)),
            )
            .child(
                div()
                    .absolute()
                    .top(relative(if p.light { 0.38 } else { 0.34 }))
                    .left_0()
                    .right_0()
                    .h(relative(if p.light { 0.32 } else { 0.34 }))
                    .bg(highlight(b, 0.)),
            )
            .child(
                div()
                    .absolute()
                    .bottom_0()
                    .left_0()
                    .right_0()
                    .h(relative(if p.light { 0.30 } else { 0.32 }))
                    .rounded_b(px(r - 0.5))
                    .border_b_1()
                    .border_color(fade(if p.light { rgb(0x0f172a) } else { white }, bottom))
                    .bg(highlight(0., c)),
            )
    }
    pub fn bevel(&self, el: Div, r: f32) -> Div {
        if !self.liquid {
            return el;
        }
        el.child(
            div()
                .absolute()
                .inset_0()
                .rounded(px(r - 0.5))
                .bg(gradient(126., rgba(0xffffff1a), rgba(0x819ccc05)))
                .border_l_1()
                .border_t_1()
                .border_color(rgba(0xffffff66)),
        )
        .child(
            div()
                .absolute()
                .inset_0()
                .rounded(px(r - 0.5))
                .border_r_1()
                .border_b_1()
                .border_color(fade(self.secondary, 0.30)),
        )
        .child(
            div()
                .absolute()
                .inset(px(1.))
                .rounded(px((r - 1.5).max(1.)))
                .border_b_1()
                .border_r_1()
                .border_color(rgba(0x10152942)),
        )
    }
    pub fn selection(&self, el: Div, active: bool) -> Div {
        if !active {
            return el;
        }
        if !self.liquid {
            return el.bg(self.wash);
        }
        el.bg(gradient(180., rgba(0xc8e7ff7b), rgba(0x5068803e)))
            .border_1()
            .border_color(rgba(0xd4eaffaa))
            .shadow_sm()
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(7.))
                    .border_t_1()
                    .border_color(rgba(0xffffffcb))
                    .bg(gradient(0., rgba(0xc5eaff59), rgba(0xffffff00))),
            )
    }
}
pub struct Hint(pub String);
impl Render for Hint {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .bg(rgb(0x22242b))
            .text_color(rgb(0xffffff))
            .text_size(px(11.))
            .rounded(px(6.))
            .px(px(8.))
            .py(px(4.))
            .child(self.0.clone())
    }
}
pub fn tip(el: Stateful<Div>, text: impl Into<String>) -> Stateful<Div> {
    let label = text.into();
    el.tooltip(move |_, c| c.new(|_| Hint(label.clone())).into())
}
pub fn glyph(name: &str, sz: f32, color: Rgba) -> Svg {
    crate::glyph::glyph(name, sz, color)
}
pub struct Ui {
    pub p: Palette,
    view: WeakEntity<Dock>,
    seq: Cell<usize>,
    motion: Entity<crate::motion::PointerFx>,
}
impl Ui {
    pub fn new(
        cfg: &AppConfig,
        cx: &Context<Dock>,
        motion: Entity<crate::motion::PointerFx>,
    ) -> Self {
        Self {
            p: Palette::new(cfg),
            view: cx.weak_entity(),
            motion,
            seq: Cell::new(0),
        }
    }
    pub fn next(&self) -> ElementId {
        let n = self.seq.get();
        self.seq.set(n + 1);
        ("control", n).into()
    }
    pub fn click(
        &self,
        el: Div,
        f: impl Fn(&mut Dock, &mut Window, &mut Context<Dock>) + 'static,
    ) -> Stateful<Div> {
        let view = self.view.clone();
        let bounds = std::rc::Rc::new(Cell::new(Bounds::<Pixels>::default()));
        let (area, down) = (bounds.clone(), bounds.clone());
        let (fx, press) = (self.motion.clone(), self.motion.clone());
        el.id(self.next())
            .child(
                canvas(move |b, _, _| area.set(b), |_, _, _, _| {})
                    .absolute()
                    .inset_0()
                    .size_full(),
            )
            .on_mouse_move(move |e, _, c| {
                fx.update(c, |s, c| s.hit(bounds.get(), e.position, false, c))
            })
            .on_mouse_down(MouseButton::Left, move |e, _, c| {
                press.update(c, |s, c| s.hit(down.get(), e.position, true, c))
            })
            .cursor_pointer()
            .on_click(move |_, w, c| {
                let _ = view.update(c, |d, c| {
                    f(d, w, c);
                    c.notify()
                });
                c.stop_propagation();
            })
    }
    pub fn card(&self) -> Div {
        self.p.glass(col().p(px(10.)).flex_none(), 11.)
    }
    pub fn segment_group(&self) -> Div {
        row()
            .border_1()
            .border_color(self.p.line)
            .bg(self.p.input)
            .p(px(2.))
            .gap(px(2.))
            .rounded(px(8.))
    }
    pub fn segment(
        &self,
        id: &str,
        label: &str,
        active: bool,
        action: impl Fn(&mut Dock, &mut Window, &mut Context<Dock>) + 'static,
    ) -> Stateful<Div> {
        use crate::design::{TOOL_H, TOOL_ICON, TOOL_W};
        let p = self.p;
        let node = row()
            .relative()
            .w(px(TOOL_W))
            .h(px(TOOL_H))
            .rounded(px(6.))
            .justify_center()
            .hover(move |s| s.bg(p.hover));
        tip(
            self.click(
                p.selection(node, active).child(glyph(
                    id,
                    TOOL_ICON,
                    if active { p.accent } else { p.dim },
                )),
                action,
            ),
            label,
        )
    }
    pub fn button(
        &self,
        label: impl Into<SharedString>,
        active: bool,
        f: impl Fn(&mut Dock, &mut Window, &mut Context<Dock>) + 'static,
    ) -> Stateful<Div> {
        let p = self.p;
        self.click(
            row()
                .h(px(25.))
                .px(px(7.))
                .justify_center()
                .rounded(px(12.))
                .border_1()
                .border_color(if active { p.rim } else { p.line })
                .text_size(px(11.))
                .text_color(if active { p.accent } else { p.fg })
                .bg(if active { p.wash } else { rgba(0x8b9db519) })
                .hover(move |d| d.bg(p.hover))
                .child(label.into()),
            f,
        )
    }
    pub fn cmd(
        &self,
        label: impl Into<SharedString>,
        id: impl Into<String>,
        active: bool,
    ) -> Stateful<Div> {
        let id = id.into();
        self.button(label, active, move |d, w, c| d.command(&id, w, c))
    }
    pub fn empty(&self, text: &str) -> Div {
        col()
            .py(px(24.))
            .items_center()
            .child(muted(text.to_owned()))
    }
    pub fn delete(
        &self,
        f: impl Fn(&mut Dock, &mut Window, &mut Context<Dock>) + 'static,
    ) -> Stateful<Div> {
        self.button("删除", false, f)
            .text_color(rgb(if self.p.light { 0xb73544 } else { 0xff909d }))
    }
}
