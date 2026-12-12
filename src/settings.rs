mod hub;
use crate::{
    config::*,
    dock::{Cx, Dock, QUICK},
    effects::{Atmosphere, Effect},
    ui::*,
    win32::*,
};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use gpui::{prelude::*, *};
use image::{DynamicImage, GenericImageView};
use std::{
    sync::{Arc, OnceLock},
    time::Duration,
};

#[derive(Clone, Copy, PartialEq)]
pub enum Hub {
    Gallery,
    Gemini,
}
const PERSONAS: [(&str, &str, &[u8]); 8] = [
    (
        "gemini-hydrogen",
        "Gemini  ·  H   氢",
        include_bytes!("../assets/gemini/hydrogen-full.webp"),
    ),
    (
        "gemini-carbon",
        "Gemini  ·  C   碳",
        include_bytes!("../assets/gemini/carbon-full.webp"),
    ),
    (
        "gemini-neon",
        "Gemini  ·  Ne   氖",
        include_bytes!("../assets/gemini/neon-full.webp"),
    ),
    (
        "gemini-argon",
        "Gemini  ·  Ar   氩",
        include_bytes!("../assets/gemini/argon-full.webp"),
    ),
    (
        "doubao",
        "豆包  ·  绯红",
        include_bytes!("../assets/doubao/doubao-full.webp"),
    ),
    (
        "gpt",
        "GPT  ·  星穹",
        include_bytes!("../assets/gpt/gpt-full.webp"),
    ),
    (
        "claude",
        "Claude  ·  琥珀",
        include_bytes!("../assets/claude/claude-full.webp"),
    ),
    (
        "deepseek",
        "DeepSeek  ·  深海",
        include_bytes!("../assets/deepseek/deepseek-full.webp"),
    ),
];
fn artwork(cfg: &AppConfig, id: &str) -> Option<Arc<Image>> {
    static STOCK: [OnceLock<Arc<Image>>; 8] = [const { OnceLock::new() }; 8];
    let i = PERSONAS.iter().position(|a| a.0 == id)?;
    if let Some(img) = cfg
        .persona_custom_images
        .get(id)
        .and_then(|d| data_image(d))
    {
        return Some(img);
    }
    Some(
        STOCK[i]
            .get_or_init(|| Arc::new(Image::from_bytes(ImageFormat::Webp, PERSONAS[i].2.to_vec())))
            .clone(),
    )
}

/// Build a single translucent layer for the CSS radial gradients and the masked
/// illustration. Retain one layer across quick close/reopen transitions.
#[derive(Default)]
pub struct Backdrop {
    key: Option<(String, bool, bool, u64, u32, u32)>,
    layer: Option<Arc<RenderImage>>,
    task: Option<Task<()>>,
}
fn mask_alpha(t: f32) -> f32 {
    for pair in crate::design::MASK.windows(2) {
        let [(a, x), (b, y)] = [pair[0], pair[1]];
        if t <= b {
            return x + (y - x) * ((t - a) / (b - a)).clamp(0., 1.);
        }
    }
    crate::design::MASK[3].1
}
fn compose_skin(
    skin: crate::design::Skin,
    art: Option<Arc<Image>>,
    light: bool,
    width: u32,
    height: u32,
) -> Arc<RenderImage> {
    use crate::design::{MARK_DARK, MARK_LIGHT};
    use image::{imageops::FilterType, Frame, RgbaImage};
    let (w, h) = (width * 2, height * 2);
    let art = art
        .and_then(|src| image::load_from_memory(&src.bytes).ok())
        .map(|img| {
            let (iw, ih) = img.dimensions();
            let factor = (w as f64 / iw as f64).max(h as f64 / ih as f64);
            let (cw, ch) = (
                ((w as f64 / factor).round() as u32).clamp(1, iw),
                ((h as f64 / factor).round() as u32).clamp(1, ih),
            );
            img.crop_imm((iw - cw) / 2, 0, cw, ch)
                .resize_exact(w, h, FilterType::Triangle)
                .into_rgba8()
        });
    let mut img = RgbaImage::new(w, h);
    for (y, line) in img.rows_mut().enumerate() {
        let mask = mask_alpha(y as f32 / h as f32) * if light { MARK_LIGHT } else { MARK_DARK };
        for (x, px) in line.enumerate() {
            let mut rgba = [0f32; 4];
            let mut over = |r: f32, g: f32, b: f32, a: f32| {
                for (dest, value) in rgba.iter_mut().zip([r, g, b, 1.]) {
                    *dest = value * a + *dest * (1. - a);
                }
            };
            for &[rx, ry, cx, cy, r, g, b, a, end] in skin.glows.iter().rev() {
                let u = (x as f32 - w as f32 * cx * 0.01) / (rx * 2.);
                let v = (y as f32 - h as f32 * cy * 0.01) / (ry * 2.);
                let d2 = u * u + v * v;
                if d2 < end * end * 0.0001 {
                    over(r, g, b, a * (1. - d2.sqrt() * 100. / end));
                }
            }
            if let Some(art) = &art {
                let [r, g, b, a] = art.get_pixel(x as u32, y as u32).0.map(f32::from);
                let l = r * 0.213 + g * 0.715 + b * 0.072;
                let filter = |v: f32| ((l + 1.06 * (v - l) - 127.5) * 1.02 + 127.5).clamp(0., 255.);
                over(filter(r), filter(g), filter(b), mask * a / 255.);
            }
            if rgba[3] > 0. {
                let [r, g, b, a] = rgba;
                px.0 = [
                    (b / a) as u8,
                    (g / a) as u8,
                    (r / a) as u8,
                    (255. * a).round() as u8,
                ];
            }
        }
    }
    Arc::new(RenderImage::new([Frame::new(img)]))
}
impl Dock {
    pub fn update_backdrop(&mut self, w: &mut Window, c: &mut Cx) {
        let light = self.cfg.theme == "light";
        let liquid = self.cfg.glass_mode == "liquid";
        let id = &self.cfg.persona_theme;
        if !self.expanded {
            return;
        }
        let skin = crate::design::persona(id, liquid, light);
        let size = self.rect.relative_to(self.stage, w.scale_factor()).size;
        let (width, height) = (
            f32::from(size.width).round() as u32,
            f32::from(size.height).round() as u32,
        );
        if width < 200 || height < 200 {
            return;
        }
        let key = skin.map(|_| {
            use std::hash::{DefaultHasher, Hash, Hasher};
            let mut hash = DefaultHasher::new();
            self.cfg.persona_watermark.hash(&mut hash);
            self.cfg.persona_custom_images.get(id).hash(&mut hash);
            (id.clone(), light, liquid, hash.finish(), width, height)
        });
        if self.backdrop.key == key {
            return;
        }
        self.backdrop.key = key.clone();
        self.backdrop.task = None;
        if let Some(old) = self.backdrop.layer.take() {
            let _ = w.drop_image(old);
        }
        if let Some(skin) = skin.filter(|_| width > 100 && height > 100) {
            let art = if self.cfg.persona_watermark {
                artwork(&self.cfg, id)
            } else {
                None
            };
            self.backdrop.task = Some(c.spawn(async move |this, cx| {
                let layer = cx
                    .background_executor()
                    .spawn(async move {
                        compose_skin(skin, art, light, width.min(640), height.min(960))
                    })
                    .await;
                let _ = this.update(cx, |d, c| {
                    if d.backdrop.key == key {
                        d.backdrop.layer = Some(layer);
                        c.notify()
                    }
                });
            }));
        }
    }
}
pub struct Crop {
    target: String,
    original: DynamicImage,
    preview: Arc<Image>,
    zoom: f32,
    offset: (f32, f32),
    drag: Option<Point<Pixels>>,
}
impl Crop {
    fn open() -> Result<Option<Self>, String> {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("角色图片", &["jpg", "png", "webp", "jpeg", "bmp"])
            .pick_file()
        else {
            return Ok(None);
        };
        let original = image::open(path).map_err(|e| e.to_string())?;
        let small = original.thumbnail(1200, 1800).into_rgba8();
        let preview = Arc::new(Image::from_bytes(
            ImageFormat::Png,
            crate::tools::encode_png(small.width(), small.height(), &small)?,
        ));
        Ok(Some(Self {
            target: String::new(),
            original,
            preview,
            zoom: 1.,
            offset: (0., 0.),
            drag: None,
        }))
    }
    fn scale(&self) -> f32 {
        let (w, h) = self.original.dimensions();
        (200. / w as f32).max(300. / h as f32) * self.zoom
    }
    fn bounds(&self) -> (f32, f32, f32, f32) {
        let (w, h) = self.original.dimensions();
        let scale = self.scale();
        let (width, height) = (w as f32 * scale, h as f32 * scale);
        let x = (200. - width).min(0.);
        let y = (300. - height).min(0.);
        (
            (x / 2. + self.offset.0).clamp(x, 0.),
            (y / 2. + self.offset.1).clamp(y, 0.),
            width,
            height,
        )
    }
    fn adjust(&mut self, dx: f32, dy: f32, zoom: f32) {
        self.zoom = (self.zoom + zoom).clamp(1., 3.5);
        self.offset.0 += dx;
        self.offset.1 += dy;
        let (x, y, w, h) = self.bounds();
        self.offset = (x + (w - 200.) / 2., y + (h - 300.) / 2.);
    }
    fn export(&self) -> Result<String, String> {
        let (x, y, _, _) = self.bounds();
        let scale = self.scale();
        let w = ((200. / scale).round() as u32).clamp(1, self.original.width());
        let h = ((300. / scale).round() as u32).clamp(1, self.original.height());
        let x = ((-x / scale).round() as u32).min(self.original.width() - w);
        let y = ((-y / scale).round() as u32).min(self.original.height() - h);
        let crop = self.original.crop_imm(x, y, w, h);
        for width in [500, 400, 300, 200] {
            let out = crop
                .resize_exact(width, width * 3 / 2, image::imageops::FilterType::Lanczos3)
                .into_rgba8();
            let mut bytes = vec![];
            image::codecs::webp::WebPEncoder::new_lossless(&mut bytes)
                .encode(&out, width, width * 3 / 2, image::ExtendedColorType::Rgba8)
                .map_err(|e| e.to_string())?;
            let data = format!("data:image/webp;base64,{}", B64.encode(bytes));
            if data.len() <= 512 * 1024 {
                return Ok(data);
            }
        }
        Err("图片过大，无法保存".into())
    }
    pub fn render(&self, ui: &Ui, c: &Cx) -> AnyElement {
        let (x, y, w, h) = self.bounds();
        let stage = div()
            .id("crop")
            .relative()
            .w(px(200.))
            .h(px(300.))
            .bg(rgb(0x17202c))
            .flex_none()
            .overflow_hidden()
            .child(
                img(self.preview.clone())
                    .absolute()
                    .w(px(w))
                    .h(px(h))
                    .left(px(x))
                    .top(px(y)),
            )
            .on_mouse_down(
                MouseButton::Left,
                c.listener(|d, e: &MouseDownEvent, _, _| {
                    d.crop.as_mut().unwrap().drag = Some(e.position)
                }),
            )
            .on_mouse_move(c.listener(|d, e: &MouseMoveEvent, _, c| {
                let crop = d.crop.as_mut().unwrap();
                if let Some(p) = crop.drag {
                    let delta = e.position - p;
                    crop.adjust(delta.x.into(), delta.y.into(), 0.);
                    crop.drag = Some(e.position);
                    c.notify()
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                c.listener(|d, _, _, _| d.crop.as_mut().unwrap().drag = None),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                c.listener(|d, _, _, _| d.crop.as_mut().unwrap().drag = None),
            )
            .on_scroll(c.listener(|d, e: &ScrollEvent, _, c| {
                let delta = f32::from(e.delta.pixel_delta(px(20.)).y);
                d.crop.as_mut().unwrap().adjust(0., 0., delta * 0.004);
                c.stop_propagation();
                c.notify()
            }));
        scroll("crop-page")
            .items_center()
            .child(heading("自定义角色图片"))
            .child(muted("拖动调整位置，滚轮缩放 · 竖向 2∶3"))
            .child(stage)
            .child(
                row()
                    .child(ui.button("−", false, |d, _, _| {
                        d.crop.as_mut().unwrap().adjust(0., 0., -0.1)
                    }))
                    .child(muted(format!("{:.0}%", self.zoom * 100.)))
                    .child(ui.button("＋", false, |d, _, _| {
                        d.crop.as_mut().unwrap().adjust(0., 0., 0.1)
                    }))
                    .child(ui.button("居中", false, |d, _, _| {
                        let crop = d.crop.as_mut().unwrap();
                        crop.offset = (0., 0.);
                        crop.zoom = 1.
                    })),
            )
            .child(
                row()
                    .child(ui.cmd("取消", "back", false))
                    .child(ui.button("重新选图", false, |d, _, c| d.choose_image(c)))
                    .child(ui.button("保存裁切", true, |d, _, c| {
                        match d.crop.as_ref().unwrap().export() {
                            Ok(data) => {
                                d.cfg
                                    .persona_custom_images
                                    .insert(d.crop.as_ref().unwrap().target.clone(), data);
                                d.cfg.persona_theme = d.crop.as_ref().unwrap().target.clone();
                                d.crop = None;
                                d.save()
                            }
                            Err(e) => d.notify(e, c),
                        }
                    })),
            )
            .into_any_element()
    }
}
impl Dock {
    fn choose_image(&mut self, c: &mut Cx) {
        self.modal = true;
        let result = Crop::open();
        self.modal = false;
        match result {
            Ok(Some(mut v)) => {
                v.target = if self.hub == Some(Hub::Gemini) {
                    crate::design::GEMINI[self.gemini_preview].0.to_owned()
                } else {
                    self.cfg.persona_theme.clone()
                };
                self.crop = Some(v)
            }
            Err(e) => self.notify(e, c),
            _ => {}
        }
    }
    pub fn update_animation(&mut self, w: &Window, c: &mut Cx) {
        let kind = if self.expanded {
            Effect::parse(&self.cfg.theme_effect)
        } else {
            None
        };
        let light = self.cfg.theme == "light";
        let liquid = self.cfg.glass_mode == "liquid";
        if self.effect.as_ref().is_some_and(|e| {
            Some(e.read(c).kind) != kind || e.read(c).light != light || e.read(c).liquid != liquid
        }) {
            self.effect = None
        }
        if self.effect.is_none() {
            if let Some(kind) = kind {
                self.effect = Some(c.new(|c| Atmosphere::new(kind, light, liquid, c)))
            }
        }
        if let Some(e) = &self.effect {
            let bounds = self.rect.relative_to(self.stage, w.scale_factor());
            if e.read(c).panel != bounds {
                e.update(c, |e, c| {
                    e.panel = bounds;
                    c.notify()
                })
            }
        }
        if self.expanded && self.page == "tools" && self.tool == "time" {
            if self.clock.is_none() {
                self.clock = Some(c.spawn(async move |this, cx| loop {
                    cx.background_executor().timer(Duration::from_secs(1)).await;
                    if this.update(cx, |_, c| c.notify()).is_err() {
                        break;
                    }
                }))
            }
        } else {
            self.clock = None
        }
    }
    pub fn decorate(&self, mut panel: Div, ui: &Ui, w: &Window, _: &Cx) -> Div {
        let p = ui.p;
        if let Some(layer) = &self.backdrop.layer {
            panel = panel.child(
                img(layer.clone())
                    .absolute()
                    .inset_0()
                    .size_full()
                    .rounded(px(if p.liquid {
                        crate::design::GLASS_RADIUS - 1.
                    } else {
                        crate::design::RADIUS - 1.
                    })),
            )
        }
        if p.liquid {
            panel = p.bevel(panel, crate::design::GLASS_RADIUS).child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(px(crate::design::GLASS_RADIUS - 1.))
                    .border_t_1()
                    .border_l_1()
                    .border_color(rgba(0xffffff6b)),
            );
        }
        if let Some(effect) = &self.effect {
            panel = panel.child(effect.clone())
        }
        let age = self.anim.elapsed().as_secs_f32();
        if !self.appearance_open && !self.in_transition() && age < 0.15 {
            w.request_animation_frame();
            panel = panel.opacity(0.5 + age * 3.3)
        }
        panel
    }
    pub fn settings_page(&self, ui: &Ui, c: &Cx, popover: bool) -> AnyElement {
        let cfg = &self.cfg;
        let liquid = cfg.glass_mode == "liquid";
        let opacity = if liquid {
            cfg.glass_opacity
        } else {
            cfg.panel_opacity
        };
        let mut swatches = row().w_full().justify_between().gap(px(4.));
        for id in [
            "mono", "sky", "indigo", "violet", "emerald", "amber", "rose",
        ] {
            let active = cfg.accent_color == id && cfg.persona_theme.is_empty();
            swatches = swatches.child(
                ui.click(
                    div()
                        .size(px(21.))
                        .rounded_full()
                        .bg(rgb(accent(id, ui.p.light)))
                        .border_2()
                        .border_color(if active { ui.p.fg } else { rgba(0x8894af23) })
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_color(if ui.p.light {
                            rgb(0xffffff)
                        } else {
                            rgb(0x161c29)
                        })
                        .when(active, |d| d.child("✓")),
                    move |d, _, _| {
                        d.cfg.persona_theme.clear();
                        d.cfg.accent_color = id.into();
                        d.save()
                    },
                ),
            )
        }
        let custom = row()
            .child(muted("自定义 HEX"))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(self.inputs["accent"].clone()),
            )
            .child(ui.button("应用", false, |d, _, c| {
                let color = normalize_accent_color(&d.text("accent", c));
                if color.starts_with('#') {
                    d.cfg.accent_color = color;
                    d.cfg.persona_theme.clear();
                    d.save()
                } else {
                    d.notify("请输入 # 加六位十六进制色值", c)
                }
            }));
        let p = ui.p;
        let mut effects = row().w_full().gap(px(5.));
        for (id, label, color) in [
            ("none", "无特效", p.dim),
            ("spring", "春 · 落樱", rgb(0xff93b5)),
            ("summer", "夏 · 流萤", rgb(0x97cf58)),
            ("autumn", "秋 · 落叶", rgb(0xef9325)),
            ("winter", "冬 · 落雪", rgb(0x76cfff)),
            ("shadow", "暗影流光", rgb(0xac87fd)),
        ] {
            let active = id == cfg.theme_effect;
            let button = row()
                .flex_1()
                .justify_center()
                .h(px(28.))
                .rounded(px(7.))
                .border_1()
                .border_color(if active { color } else { p.line })
                .bg(if active { fade(color, 0.22) } else { p.input })
                .hover(move |s| s.border_color(color))
                .child(glyph(&format!("fx-{id}"), 15., color));
            effects = effects.child(tip(
                ui.click(button, move |d, _, _| {
                    d.cfg.theme_effect = id.into();
                    d.save()
                }),
                label,
            ))
        }
        // All 101 opacity positions are reachable, including by dragging outside the knob.
        let rect = std::rc::Rc::new(std::cell::Cell::new(Bounds::<Pixels>::default()));
        let track = rect.clone();
        let value_at = move |pos: Pixels| {
            let r = rect.get();
            (((pos - r.left()) / r.size.width.max(px(1.))).clamp(0., 1.) * 100.).round() as u8
        };
        let down = value_at.clone();
        let set = move |d: &mut Self, value: u8| {
            if liquid {
                d.cfg.glass_opacity = value
            } else {
                d.cfg.panel_opacity = value
            }
        };
        let finish = |d: &mut Self, _: &MouseUpEvent, _: &mut Window, c: &mut Cx| {
            if d.adjusting_alpha {
                d.adjusting_alpha = false;
                d.save();
                c.notify();
            }
        };
        let slider = div()
            .id("alpha")
            .relative()
            .w(px(144.))
            .h(px(24.))
            .cursor_pointer()
            .child(
                canvas(move |bounds, _, _| track.set(bounds), |_, _, _, _| {})
                    .size_full()
                    .absolute(),
            )
            .child(
                div()
                    .absolute()
                    .top(px(10.))
                    .left_0()
                    .right_0()
                    .rounded_full()
                    .h(px(4.))
                    .bg(ui.p.line)
                    .child(
                        div()
                            .w(relative(opacity as f32 / 100.))
                            .h_full()
                            .rounded_full()
                            .bg(gradient(90., ui.p.accent, ui.p.secondary)),
                    ),
            )
            .child(
                div()
                    .absolute()
                    .top(px(6.))
                    .left(px(132. * opacity as f32 / 100.))
                    .size(px(12.))
                    .rounded_full()
                    .bg(rgb(0xffffff))
                    .border_1()
                    .border_color(ui.p.accent)
                    .shadow_sm(),
            )
            .on_mouse_down(
                MouseButton::Left,
                c.listener(move |d, e: &MouseDownEvent, _, c| {
                    d.adjusting_alpha = true;
                    set(d, down(e.position.x));
                    c.notify()
                }),
            )
            .on_mouse_move(c.listener(move |d, e: &MouseMoveEvent, _, c| {
                if d.adjusting_alpha {
                    set(d, value_at(e.position.x));
                    c.notify()
                }
            }))
            .on_mouse_up(MouseButton::Left, c.listener(finish))
            .on_mouse_up_out(MouseButton::Left, c.listener(finish));
        let mut alpha = row().gap(px(4.)).child(slider);
        for amount in [-1i16, 1] {
            alpha = alpha.child(ui.button(
                if amount < 0 { "−" } else { "+" },
                false,
                move |d, _, _| {
                    let v = if liquid {
                        &mut d.cfg.glass_opacity
                    } else {
                        &mut d.cfg.panel_opacity
                    };
                    *v = (*v as i16 + amount).clamp(0, 100) as u8;
                    d.save()
                },
            ))
        }
        let mut material = row().gap(px(5.));
        for (mode, name) in [(false, "标准磨砂"), (true, "液态玻璃")] {
            let selected = mode == liquid;
            let button = row()
                .flex_1()
                .rounded(px(8.))
                .justify_center()
                .h(px(27.))
                .bg(p.input)
                .text_size(px(11.5))
                .text_color(if selected { p.accent } else { p.dim })
                .child(name);
            material = material.child(ui.click(p.selection(button, selected), move |d, w, c| {
                if !selected {
                    d.command("glass", w, c)
                }
            }))
        }
        let mut quick = col().flex_none().gap(px(4.));
        for group in QUICK.chunks(3) {
            let mut line = row().w_full().gap(px(5.));
            for &(id, label) in group {
                let active = cfg.slim_quick_actions.iter().any(|v| v == id);
                let ink = if active { p.accent } else { p.dim };
                let button = row()
                    .flex_1()
                    .gap(px(4.))
                    .justify_center()
                    .h(px(23.))
                    .rounded(px(6.))
                    .text_color(ink)
                    .text_size(px(10.5))
                    .border_1()
                    .border_color(if active { fade(ink, 0.54) } else { p.line })
                    .bg(if active { p.wash } else { p.input })
                    .hover(move |s| s.border_color(p.accent))
                    .child(glyph(&format!("slim-{id}"), 12., ink))
                    .child(label);
                line = line.child(ui.click(button, move |d, w, _| {
                    let values = &mut d.cfg.slim_quick_actions;
                    if values.iter().any(|v| v == id) {
                        values.retain(|v| v != id)
                    } else {
                        values.push(id.into())
                    }
                    d.reflow(w);
                    d.save()
                }));
            }
            quick = quick.child(line)
        }
        let section = |name: &'static str| {
            div()
                .text_size(px(11.))
                .line_height(px(16.))
                .font_weight(FontWeight::BOLD)
                .text_color(p.dim)
                .child(name)
        };
        let separator = || div().flex_none().h(px(1.)).w_full().bg(p.line);
        let theme = col()
            .flex_none()
            .gap(px(6.))
            .child(
                row()
                    .child(section("主题色"))
                    .child(space())
                    .child(
                        ui.cmd(if p.light { "深色" } else { "浅色" }, "theme", false)
                            .h(px(20.)),
                    )
                    .when(popover, |d| d.child(ui.cmd("×", "back", false).h(px(20.)))),
            )
            .child(swatches)
            .child(custom)
            .child(separator())
            .child(section("主题特效"))
            .child(effects)
            .child(separator())
            .child(section("面板材质"))
            .child(material)
            .child(
                row().child(section("不透明度")).child(space()).child(
                    div()
                        .text_size(px(10.5))
                        .font_weight(FontWeight::BOLD)
                        .text_color(p.accent)
                        .rounded_full()
                        .bg(p.wash)
                        .px(px(7.))
                        .child(format!("{opacity}%")),
                ),
            )
            .child(alpha)
            .child(separator())
            .child(section("胶囊底部快捷"))
            .child(quick)
            .child(separator())
            .child(
                row()
                    .child(section("专属主题"))
                    .child(space())
                    .when(popover, |d| {
                        d.child(ui.cmd("停靠设置 ›", "settings", false).h(px(20.)))
                    }),
            )
            .child(self.hub_button(ui));
        if popover {
            return scroll("palette").child(theme).into_any_element();
        }
        let mut cols = row().child(muted("图标条"));
        for n in 1..=3 {
            cols = cols.child(
                ui.button(format!("{n} 列"), n == cfg.slim_cols, move |d, _, _| {
                    d.cfg.slim_cols = n;
                    d.save()
                }),
            )
        }
        let dock = ui
            .card()
            .child(heading("停靠与启动"))
            .child(
                row()
                    .flex_wrap()
                    .child(ui.cmd(
                        if cfg.dock_mode == "slim" {
                            "图标条"
                        } else {
                            "胶囊"
                        },
                        "mode",
                        true,
                    ))
                    .child(ui.cmd(
                        if cfg.edge == DockEdge::Left {
                            "靠左"
                        } else {
                            "靠右"
                        },
                        "edge",
                        true,
                    ))
                    .child(ui.cmd("悬停展开", "hover", cfg.hover_expand))
                    .child(ui.button("开机启动", self.auto, |d, _, c| {
                        if !d.st.preview {
                            d.report(set_autostart_enabled(!d.auto), "启动项已更新", c);
                            d.auto = autostart_is_current_exe()
                        }
                    })),
            )
            .child(cols.child(ui.button(
                "自适应高度",
                cfg.slim_height.is_none(),
                |d, _, _| {
                    d.cfg.slim_height = None;
                    d.save()
                },
            )))
            .child(
                row()
                    .flex_wrap()
                    .child(ui.cmd("重置停靠", "reset", false))
                    .child(ui.cmd("重新加载", "reload", false))
                    .child(ui.cmd("配置目录", "config", false))
                    .child(ui.cmd("退出", "quit", false)),
            );
        let _ = c;
        col()
            .flex_1()
            .min_h_0()
            .child(
                row()
                    .child(ui.cmd("‹ 返回", "back", false))
                    .child(heading("工作台设置")),
            )
            .child(scroll("settings").child(ui.card().child(theme)).child(dock))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{artwork, compose_skin, mask_alpha, rgb, AppConfig, Palette, PERSONAS};
    #[test]
    fn source_themes_have_decodable_native_layers() {
        let cfg = AppConfig::default();
        for (id, _, _) in PERSONAS {
            let art = artwork(&cfg, id).unwrap();
            for liquid in [false, true] {
                let s = crate::design::persona(id, liquid, false).unwrap();
                for a in [0., 0.67, 1.] {
                    for stop in [s.top, s.bottom] {
                        assert!((0.0..=1.0).contains(&(stop[3] + a * stop[4])))
                    }
                }
            }
            image::load_from_memory(&art.bytes).unwrap();
            let layer = compose_skin(
                crate::design::persona(id, true, false).unwrap(),
                Some(art),
                false,
                48,
                72,
            );
            assert_eq!(layer.as_bytes(0).unwrap().len(), 96 * 144 * 4);
        }
    }
    #[test]
    fn claude_glass_and_mask_follow_the_stylesheet() {
        let cfg = AppConfig {
            theme: "dark".into(),
            persona_theme: "claude".into(),
            glass_mode: "liquid".into(),
            glass_opacity: 67,
            ..Default::default()
        };
        let palette = Palette::new(&cfg);
        assert_eq!(palette.accent, rgb(0xd97757));
        assert!((palette.bg.a - 0.6416).abs() < 0.0001);
        assert!((palette.base.a - 0.6216).abs() < 0.0001);
        assert!(mask_alpha(0.) < mask_alpha(0.5) && mask_alpha(1.) < mask_alpha(0.5));
        assert!((mask_alpha(0.14) - 0.92).abs() < f32::EPSILON);
    }
}
