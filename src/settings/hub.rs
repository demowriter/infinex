use super::{artwork, Hub, PERSONAS};
use crate::{
    design::{ELEMENTS, GEMINI},
    dock::{Cx, Dock},
    ui::*,
};
use gpui::{prelude::*, *};

fn halo(color: Rgba, blur: f32) -> Vec<BoxShadow> {
    vec![BoxShadow {
        inset: false,
        offset: point(px(0.), px(0.)),
        color: color.into(),
        blur_radius: px(blur),
        spread_radius: px(0.),
    }]
}
impl Dock {
    pub(super) fn hub_button(&self, ui: &Ui) -> Stateful<Div> {
        let p = ui.p;
        let active = PERSONAS
            .iter()
            .find(|v| v.0 == self.cfg.persona_theme)
            .map_or("选择主题", |v| v.1);
        ui.click(
            row()
                .w_full()
                .h(px(34.))
                .px(px(9.))
                .gap(px(5.))
                .rounded(px(10.))
                .border_1()
                .border_color(rgba(0xb6a2ff99))
                .bg(gradient(115., rgba(0x7774ec3b), fade(p.secondary, 0.17)))
                .hover(move |s| s.border_color(p.secondary))
                .child(div().text_color(rgb(0xb79cff)).child("✦"))
                .child(
                    div()
                        .font_weight(FontWeight::BOLD)
                        .text_size(px(12.))
                        .child("AI 专属主题"),
                )
                .child(space())
                .child(
                    div()
                        .text_size(px(10.))
                        .text_color(p.fg)
                        .bg(p.wash)
                        .rounded_full()
                        .px(px(6.))
                        .child(active.replace("  ", " ")),
                )
                .child("›"),
            |d, w, c| d.command("personas", w, c),
        )
    }
    pub fn theme_hub(
        &self,
        ui: &Ui,
        c: &Cx,
        hub: Hub,
        view: Size<Pixels>,
        age: f32,
    ) -> Stateful<Div> {
        let p = ui.p;
        let table = hub == Hub::Gemini;
        let crop = self.crop.is_some();
        let mut head = row().gap(px(6.)).w_full();
        if table || crop {
            head = head.child(ui.cmd("‹ 返回", "back", false));
        }
        head = head
            .child(div().text_color(p.secondary).child("✦"))
            .child(heading(if crop {
                "角色图片"
            } else if table {
                "Gemini 元素周期表"
            } else {
                "AI 专属主题"
            }))
            .child(space());
        if !crop {
            head = head
                .child(tip(
                    ui.click(
                        row()
                            .size(px(24.))
                            .rounded(px(7.))
                            .justify_center()
                            .when(self.cfg.persona_watermark, |s| s.bg(p.wash))
                            .child(glyph(
                                "btn-persona-watermark",
                                15.,
                                if self.cfg.persona_watermark {
                                    p.accent
                                } else {
                                    p.dim
                                },
                            )),
                        |d, w, c| d.command("watermark", w, c),
                    ),
                    "背景水印",
                ))
                .child(tip(
                    ui.button("↶", false, |d, _, _| {
                        d.cfg.persona_theme.clear();
                        d.save()
                    }),
                    "默认主题",
                ));
        }
        head = head.child(ui.cmd("×", "hub-close", false));
        let content = if let Some(crop) = &self.crop {
            crop.render(ui, c)
        } else if table {
            self.periodic(ui, c).into_any_element()
        } else {
            self.gallery(ui).into_any_element()
        };
        let h = (f32::from(view.height) - 46.).min(if crop {
            502.
        } else if table {
            438.
        } else {
            if self.cfg.persona_theme.is_empty() {
                304.
            } else {
                336.
            }
        });
        col()
            .id("theme-hub")
            .absolute()
            .occlude()
            .top(px(
                ((f32::from(view.height) - h) * 0.30).max(16.) + (1. - age).powi(3) * 10.
            ))
            .w(px(360.))
            .left(px((f32::from(view.width) - 360.) / 2.))
            .h(px(h))
            .p(px(13.))
            .gap(px(8.))
            .rounded(px(17.))
            .border_1()
            .border_color(p.rim)
            .bg(if p.light {
                gradient(150., rgb(0xfafaff), rgb(0xeff1f9))
            } else {
                gradient(150., rgb(0x0e101a), rgb(0x161622))
            })
            .shadow_lg()
            .opacity(0.45 + age * 0.55)
            .child(head)
            .child(content)
    }
    fn gallery(&self, ui: &Ui) -> Stateful<Div> {
        let p = ui.p;
        let mut gallery = scroll("persona-gallery").gap(px(8.));
        let selected = GEMINI.iter().position(|v| v.0 == self.cfg.persona_theme);
        let mut hero = row()
            .relative()
            .h(px(78.))
            .rounded(px(12.))
            .border_1()
            .border_color(rgba(0xb494fe80))
            .bg(gradient(112., rgba(0x376ec333), rgba(0x9262e443)))
            .overflow_hidden()
            .px(px(12.))
            .gap(px(4.))
            .hover(|s| s.border_color(rgb(0xb49bff)))
            .child(
                col()
                    .flex_1()
                    .gap(px(2.))
                    .child(heading("✦  Gemini"))
                    .child(muted("元素周期表  ›"))
                    .child(
                        div()
                            .text_size(px(10.))
                            .text_color(p.dim)
                            .child("H   ·   C   ·   Ne   ·   Ar"),
                    ),
            );
        for (i, entry) in GEMINI.iter().enumerate() {
            if let Some(art) = artwork(&self.cfg, entry.0) {
                hero = hero.child(
                    img(art)
                        .w(px(42.))
                        .h(px(63.))
                        .object_fit(ObjectFit::Cover)
                        .rounded(px(7.))
                        .border_1()
                        .border_color(if selected == Some(i) {
                            rgb(entry.5)
                        } else {
                            p.line
                        }),
                );
            }
        }
        gallery = gallery.child(ui.click(hero, |d, w, c| d.command("gemini", w, c)));
        for pair in PERSONAS[4..].chunks(2) {
            let mut line = row().w_full().gap(px(8.));
            for &(id, name, _) in pair {
                let active = self.cfg.persona_theme == id;
                let skin = crate::design::persona(id, true, p.light).unwrap();
                let color = rgb(skin.primary);
                let mut tile = row()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .h(px(68.))
                    .rounded(px(11.))
                    .gap(px(10.))
                    .bg(gradient(
                        135.,
                        fade(color, 0.19),
                        fade(rgb(skin.secondary), 0.06),
                    ))
                    .border_1()
                    .border_color(if active { color } else { fade(color, 0.35) })
                    .hover(move |s| s.border_color(color));
                if let Some(art) = artwork(&self.cfg, id) {
                    tile = tile.child(
                        img(art)
                            .w(px(38.))
                            .h(px(57.))
                            .object_fit(ObjectFit::Cover)
                            .rounded(px(7.)),
                    );
                }
                line = line.child(
                    ui.click(
                        tile.child(
                            col()
                                .gap(px(2.))
                                .w(px(87.))
                                .child(
                                    div()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_size(px(12.))
                                        .child(name.split('·').next().unwrap().trim()),
                                )
                                .child(
                                    row()
                                        .gap(px(4.))
                                        .child(div().rounded_full().size(px(6.)).bg(color))
                                        .child(
                                            div()
                                                .text_size(px(10.5))
                                                .text_color(p.dim)
                                                .child(name.split('·').last().unwrap().trim()),
                                        )
                                        .when(active, |s| s.child("✓")),
                                ),
                        ),
                        move |d, _, _| {
                            d.cfg.persona_theme = id.into();
                            d.save()
                        },
                    ),
                );
            }
            gallery = gallery.child(line)
        }
        if !self.cfg.persona_theme.is_empty() {
            gallery = gallery.child(self.image_actions(ui, self.cfg.persona_theme.clone()))
        }
        gallery
    }
    fn image_actions(&self, ui: &Ui, id: String) -> Div {
        row()
            .gap(px(4.))
            .child(ui.button("上传并裁切", false, |d, _, c| d.choose_image(c)))
            .when(self.cfg.persona_custom_images.contains_key(&id), |el| {
                el.child(ui.button("恢复原图", false, move |d, _, _| {
                    d.cfg.persona_custom_images.remove(&id);
                    d.save()
                }))
            })
    }
    fn periodic(&self, ui: &Ui, c: &Cx) -> Stateful<Div> {
        let p = ui.p;
        let (id, _, symbol, name, desc, a, b) = GEMINI[self.gemini_preview];
        let (a, b) = (rgb(a), rgb(b));
        let mut preview = row()
            .w_full()
            .h(px(148.))
            .gap(px(11.))
            .p(px(9.))
            .rounded(px(13.))
            .border_1()
            .border_color(fade(a, 0.5))
            .bg(gradient(117., fade(a, 0.11), fade(b, 0.09)));
        if let Some(art) = artwork(&self.cfg, id) {
            preview = preview.child(
                img(art)
                    .w(px(85.))
                    .h(px(128.))
                    .rounded(px(9.))
                    .border_1()
                    .border_color(fade(a, 0.76))
                    .object_fit(ObjectFit::Cover),
            );
        }
        preview = preview.child(
            col()
                .flex_1()
                .gap(px(4.))
                .child(
                    row()
                        .justify_center()
                        .size(px(39.))
                        .rounded_full()
                        .bg(gradient(130., a, b))
                        .border_1()
                        .border_color(rgba(0xffffffcf))
                        .shadow(halo(fade(a, 0.62), 15.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(0xffffff))
                        .text_size(px(18.))
                        .child(symbol),
                )
                .child(
                    div()
                        .font_weight(FontWeight::BOLD)
                        .text_size(px(14.))
                        .child(name),
                )
                .child(
                    div()
                        .text_color(p.dim)
                        .text_size(px(10.5))
                        .line_height(px(14.))
                        .child(desc),
                )
                .child(self.image_actions(ui, id.into())),
        );
        let mut grid = div()
            .relative()
            .w_full()
            .h(px(186.))
            .flex_none()
            .rounded(px(12.))
            .bg(p.input)
            .border_1()
            .border_color(p.line);
        for &(num, sym, r, col_idx) in ELEMENTS {
            let index = GEMINI.iter().position(|v| v.1 == num);
            let active = index.is_some_and(|i| self.cfg.persona_theme == GEMINI[i].0);
            let color = index.map_or(p.muted, |i| rgb(GEMINI[i].5));
            let bump = if active { 2. } else { 0. };
            let cell = col()
                .absolute()
                .left(px(6. + (col_idx - 1) as f32 * 17.7 - bump))
                .top(px(7. + (r - 1) as f32 * 24.5 - bump))
                .w(px(15. + 2. * bump))
                .h(px(22. + 2. * bump))
                .rounded(px(4.))
                .gap_0()
                .items_center()
                .justify_center()
                .bg(fade(
                    color,
                    if active {
                        0.36
                    } else if index.is_some() {
                        0.19
                    } else {
                        0.085
                    },
                ))
                .border_1()
                .border_color(if index.is_some() {
                    color
                } else {
                    fade(color, 0.17)
                })
                .text_color(if index.is_some() {
                    p.fg
                } else {
                    fade(p.dim, 0.5)
                })
                .when(index.is_some(), |s| {
                    s.shadow(halo(
                        fade(color, if active { 0.8 } else { 0.46 }),
                        if active { 13. } else { 7. },
                    ))
                })
                .child(
                    div()
                        .text_size(px(6.5))
                        .line_height(px(8.))
                        .child(num.to_string()),
                )
                .child(
                    div()
                        .font_weight(FontWeight::BOLD)
                        .text_size(px(if active { 10. } else { 8.5 }))
                        .line_height(px(10.))
                        .child(sym),
                );
            if let Some(i) = index {
                grid = grid.child(
                    ui.click(
                        cell.hover(move |s| s.bg(fade(color, 0.44))),
                        move |d, _, _| {
                            d.gemini_preview = i;
                            d.cfg.persona_theme = GEMINI[i].0.into();
                            d.save()
                        },
                    )
                    .on_hover(c.listener(move |d, on: &bool, _, c| {
                        if *on && d.gemini_preview != i {
                            d.gemini_preview = i;
                            c.notify()
                        }
                    })),
                )
            } else {
                grid = grid.child(cell)
            }
        }
        scroll("elements")
            .gap(px(8.))
            .child(preview)
            .child(
                row()
                    .text_size(px(10.5))
                    .child(div().size(px(7.)).rounded_full().bg(gradient(125., a, b)))
                    .child("已解锁形态（H · C · Ne · Ar）")
                    .child(space())
                    .child(muted("敬请期待")),
            )
            .child(grid)
    }
}
