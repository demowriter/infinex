use crate::{
    audio,
    config::*,
    dock::{Cx, Dock},
    forms::Form,
    lan_bridge,
    runtime::{now, Event},
    services::*,
    tools::{self, Source},
    ui::*,
    win32::*,
};
use chrono::{Local, TimeZone};
use gpui::{prelude::*, *};

fn stamp(time: u64) -> String {
    Local
        .timestamp_opt(time as i64, 0)
        .single()
        .map(|d| d.format("%m-%d  %H:%M").to_string())
        .unwrap_or_default()
}
fn action_visible(a: &QuickAction, filter: &str) -> bool {
    match filter {
        "all" => true,
        "tool" => a.kind == "tool" || !a.actions.is_empty(),
        kind => a.kind == kind || a.actions.iter().any(|s| s.kind == kind),
    }
}
fn matches(text: &str, filter: &str) -> bool {
    filter.is_empty() || text.to_lowercase().contains(filter)
}
fn excerpt(value: &str) -> Div {
    div()
        .max_h(px(80.))
        .overflow_hidden()
        .child(value.chars().take(360).collect::<String>())
}
impl Dock {
    fn hold_button(&self, ui: &Ui, c: &Cx, action: &'static str) -> Stateful<Div> {
        let start = self.hold.filter(|(k, _)| *k == action).map(|(_, s)| s);
        let ink = if start.is_some() {
            rgb(0xfb7185)
        } else {
            ui.p.dim
        };
        let icon = if action == "清理已完成待办" {
            "btn-clear-done-todos"
        } else {
            "btn-clear-clip"
        };
        let label = format!("按住 750 毫秒后松开以{action}");
        let button = row()
            .id(action)
            .justify_center()
            .relative()
            .size(px(27.))
            .cursor_pointer()
            .rounded_full()
            .hover(|s| s.bg(rgba(0xfb718522)))
            .child(glyph(icon, 13., ink))
            .child(
                canvas(
                    |_, _, _| (),
                    move |b, _, w, _| {
                        if let Some(t) = start {
                            let progress = (t.elapsed().as_secs_f32() / 0.75).min(1.);

                            let mut ring = PathBuilder::stroke(px(1.6));
                            for i in 0..=40 {
                                let (s, co) =
                                    (progress * std::f32::consts::TAU * i as f32 / 40.).sin_cos();
                                let at = b.center() + point(px(11. * s), px(-11. * co));
                                if i == 0 {
                                    ring.move_to(at)
                                } else {
                                    ring.line_to(at)
                                }
                            }
                            if let Ok(path) = ring.build() {
                                w.paint_path(path, ink)
                            }
                        }
                    },
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
            .on_mouse_down(
                MouseButton::Left,
                c.listener(move |d, _, _, c| {
                    d.hold = Some((action, std::time::Instant::now()));
                    c.notify()
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                c.listener(move |d, _, _, c| {
                    if let Some((key, t)) = d.hold.take() {
                        if key == action && t.elapsed().as_millis() >= 750 {
                            let result = Form::confirm(action).apply(d, c);
                            d.report(result, "已清理", c)
                        } else {
                            d.notify("按住直到圆环填满，松开确认", c)
                        }
                    }
                    c.notify()
                }),
            )
            .on_hover(c.listener(move |d, on: &bool, _, c| {
                if !*on && d.hold.is_some_and(|(k, _)| k == action) {
                    d.hold = None;
                    c.notify()
                }
            }));
        tip(button, label)
    }
    pub fn clip_page(&self, ui: &Ui, c: &Cx) -> AnyElement {
        let mut group = ui.segment_group();
        for (i, id, label) in [
            (0, "clip-sub-history", "历史记录"),
            (2, "clip-sub-snippets", "常用片段"),
            (1, "clip-sub-images", "图片墙"),
        ] {
            group = group.child(ui.segment(id, label, self.clips == i, move |d, _, _| {
                d.clips = i;
                d.list_enter = Some(std::time::Instant::now())
            }))
        }
        let p = ui.p;
        let images = self.st.clipboard_images.lock().unwrap().len();
        let mut bar = row()
            .child(group)
            .when(images > 0, |d| d.child(muted(format!("{images} 张"))))
            .child(space());
        bar = match self.clips {
            2 => bar.child(ui.button("＋ 新建片段", true, |d, _, c| {
                d.form = Some(Form::snippet(None, "", c))
            })),
            1 => bar.child(self.hold_button(ui, c, "清空图片历史")),
            _ => bar.child(self.hold_button(ui, c, "清空文本历史")),
        };
        let mut page = col().flex_1().min_h_0().child(bar);
        if self.clips != 1 {
            page = page.child(self.inputs["clip"].clone())
        }
        let filter = self.text("clip", c).to_lowercase();
        let mut list = scroll(("history", self.clips));
        let controls = || {
            row()
                .gap(px(3.))
                .invisible()
                .group_hover("clip-item", |s| s.visible())
        };
        let mut count = 0;
        match self.clips {
            1 => {
                let images = self.st.clipboard_images.lock().unwrap().clone();
                count = images.len();
                for (i, pair) in images.chunks(2).enumerate() {
                    let (rise, opacity) = self.stagger(i * 2, 0.016);
                    let mut line = row().w_full().relative().top(px(rise)).opacity(opacity);
                    for item in pair {
                        let id = item.id.clone();
                        let image = item.png.clone();
                        let scan = image.clone();
                        let card = ui
                            .card()
                            .group("clip-item")
                            .w(px(162.))
                            .p(px(6.))
                            .gap(px(3.))
                            .child(
                                ui.click(picture(&item.thumb_data_url, 98.), move |d, _, _| {
                                    let data = image.clone();
                                    d.st.work(move || {
                                        let (w, h, bytes) = decode_png_bytes_to_rgba(&data)?;
                                        set_clipboard_image_rgba(w, h, &bytes)?;
                                        Ok("已复制图片".into())
                                    });
                                }),
                            )
                            .child(
                                row()
                                    .gap(px(2.))
                                    .child(
                                        div()
                                            .flex_1()
                                            .truncate()
                                            .text_size(px(10.))
                                            .text_color(p.dim)
                                            .child(format!("{}×{}", item.width, item.height)),
                                    )
                                    .child(
                                        controls()
                                            .child(ui.button("扫码", false, move |d, w, c| {
                                                d.command("qr", w, c);
                                                d.start_scan(Source::History(scan.clone()), w, c)
                                            }))
                                            .child(ui.button("×", false, move |d, _, _| {
                                                d.st.clipboard_images
                                                    .lock()
                                                    .unwrap()
                                                    .retain(|e| e.id != id)
                                            })),
                                    ),
                            );
                        line = line.child(card);
                    }
                    list = list.child(line)
                }
            }
            2 => {
                for item in &self.cfg.snippets {
                    if !matches(
                        &format!("{} {} {}", item.title, item.tag, item.content),
                        &filter,
                    ) {
                        continue;
                    }
                    count += 1;
                    let (id, edit, text) = (item.id.clone(), item.clone(), item.content.clone());
                    let body = col()
                        .gap(px(2.))
                        .child(
                            row()
                                .child(heading(item.title.clone()).truncate().flex_1())
                                .child(muted(item.tag.clone()).max_w(px(100.)).truncate()),
                        )
                        .child(excerpt(&text));
                    list = list.child(
                        ui.card()
                            .group("clip-item")
                            .top(px(self.stagger(count - 1, 0.016).0))
                            .opacity(self.stagger(count - 1, 0.016).1)
                            .child(
                                row()
                                    .items_start()
                                    .child(ui.click(body.flex_1().min_w_0(), move |d, _, c| {
                                        d.copy(&text, c)
                                    }))
                                    .child(
                                        controls()
                                            .child(ui.button("✎", false, move |d, _, c| {
                                                d.form = Some(Form::snippet(Some(&edit), "", c))
                                            }))
                                            .child(ui.button("×", false, move |d, _, _| {
                                                d.cfg.snippets.retain(|s| s.id != id);
                                                d.save()
                                            })),
                                    ),
                            ),
                    )
                }
            }
            _ => {
                for item in self.st.clipboard_history.lock().unwrap().iter() {
                    if !matches(&item.content, &filter) {
                        continue;
                    }
                    count += 1;
                    let (id, text, pin) =
                        (item.id.clone(), item.content.clone(), item.content.clone());
                    let body = col()
                        .gap(px(2.))
                        .flex_1()
                        .min_w_0()
                        .child(excerpt(&text))
                        .child(muted(format!(
                            "{}  ·  {} 字符",
                            stamp(item.timestamp),
                            text.chars().count()
                        )));
                    list = list.child(
                        ui.card()
                            .group("clip-item")
                            .top(px(self.stagger(count - 1, 0.016).0))
                            .opacity(self.stagger(count - 1, 0.016).1)
                            .child(
                                row()
                                    .items_start()
                                    .child(ui.click(body, move |d, _, c| d.copy(&text, c)))
                                    .child(
                                        controls()
                                            .child(tip(
                                                ui.button("☆", false, move |d, _, c| {
                                                    d.form = Some(Form::snippet(None, &pin, c))
                                                }),
                                                "存为常用片段",
                                            ))
                                            .child(ui.button("×", false, move |d, _, _| {
                                                d.st.clipboard_history
                                                    .lock()
                                                    .unwrap()
                                                    .retain(|e| e.id != id)
                                            })),
                                    ),
                            ),
                    )
                }
            }
        }
        if count == 0 {
            list = list.child(ui.empty(if !filter.is_empty() && self.clips != 1 {
                "没有匹配的内容"
            } else {
                match self.clips {
                    1 => "暂无图片或截图",
                    2 => "暂无常用片段",
                    _ => "暂无剪贴板记录",
                }
            }))
        }
        page.child(list).into_any_element()
    }
    pub fn action_page(&self, ui: &Ui, c: &Cx) -> AnyElement {
        let filter = self.text("action", c).to_lowercase();
        let mut list = scroll("actions");
        if !self.output.is_empty() {
            list = list.child(
                ui.card()
                    .child(
                        row()
                            .child(heading("执行结果"))
                            .child(space())
                            .child(ui.button("复制", false, |d, _, c| d.copy(&d.output.clone(), c)))
                            .child(ui.button("收起", false, |d, _, _| d.output.clear())),
                    )
                    .child(self.output.clone()),
            )
        }
        let mut count = 0;
        for a in &self.cfg.quick_actions {
            if !action_visible(a, self.action_filter)
                || !matches(
                    &format!(
                        "{} {} {} {}",
                        a.name,
                        a.target,
                        a.note,
                        a.actions
                            .iter()
                            .map(|v| v.label.as_str())
                            .collect::<Vec<_>>()
                            .join(" ")
                    ),
                    &filter,
                )
            {
                continue;
            }
            count += 1;
            let online = self.status.get(&a.id).copied();
            let (id, edit, add) = (a.id.clone(), a.clone(), a.clone());
            let p = ui.p;
            let tag = match a.kind.as_str() {
                "cmd" => "脚本",
                "folder" => "目录",
                "url" => "网页",
                _ => "工具",
            };
            let small = |icon: &'static str| {
                row()
                    .size(px(19.))
                    .justify_center()
                    .rounded(px(5.))
                    .text_color(p.fg)
                    .hover(move |s| s.bg(p.wash))
                    .child(icon)
            };
            let mut controls = row()
                .gap(px(1.))
                .absolute()
                .right_0()
                .rounded(px(6.))
                .bg(if p.light {
                    rgba(0xf6f7fbfa)
                } else {
                    rgba(0x222330fa)
                })
                .invisible()
                .group_hover("action-card", |s| s.visible())
                .child(tip(
                    ui.click(small("＋"), move |d, _, c| {
                        let mut f = Form::action(Some(&add), c);
                        f.add_sub(c);
                        d.form = Some(f)
                    }),
                    "添加子按钮",
                ))
                .child(tip(
                    ui.click(small("✎"), move |d, _, c| {
                        d.form = Some(Form::action(Some(&edit), c))
                    }),
                    "编辑",
                ))
                .child(tip(
                    ui.click(small("×").text_color(rgb(0xf87171)), move |d, _, _| {
                        d.cfg.quick_actions.retain(|a| a.id != id);
                        d.save()
                    }),
                    "删除",
                ));
            if !a.actions.is_empty() && !a.target.trim().is_empty() {
                let action = a.clone();
                controls = controls.child(tip(
                    ui.click(small("↗"), move |d, _, c| {
                        d.run_action(action.clone(), None, c)
                    }),
                    "打开默认目标",
                ));
            }
            let header = row()
                .relative()
                .w_full()
                .h(px(20.))
                .when(!a.status_url.is_empty(), |d| {
                    d.child(div().size(px(8.)).rounded_full().bg(rgb(match online {
                        Some(true) => 0x34c994,
                        Some(false) => 0xef9572,
                        _ => 0x8390a5,
                    })))
                })
                .child(
                    div()
                        .flex_none()
                        .text_size(px(9.5))
                        .line_height(px(16.))
                        .px(px(5.))
                        .rounded(px(5.))
                        .bg(p.wash)
                        .text_color(p.accent)
                        .child(tag),
                )
                .child(
                    div()
                        .max_w(px(146.))
                        .truncate()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(a.name.clone()),
                )
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .text_size(px(10.))
                        .text_color(p.dim)
                        .truncate()
                        .child(if a.actions.is_empty() {
                            String::new()
                        } else {
                            a.note.clone()
                        }),
                )
                .child(controls);
            let mut buttons = row().gap(px(5.)).flex_wrap();
            let style = |tone: &str| {
                let (fg, fill, line, over, ring) = match tone {
                    "primary" => (
                        rgb(if p.light { 0x15803d } else { 0x4ade80 }),
                        rgba(0x22c55e24),
                        rgba(0x22c55e59),
                        rgba(0x22c55e3d),
                        rgba(0x22c55e8c),
                    ),
                    "danger" => (
                        rgb(if p.light { 0xdc2626 } else { 0xf87171 }),
                        rgba(0xef44441f),
                        rgba(0xef444452),
                        rgba(0xef444438),
                        rgba(0xef444485),
                    ),
                    _ => (p.fg, p.input, p.line, p.wash, p.accent),
                };
                row()
                    .h(px(23.))
                    .px(px(9.))
                    .rounded(px(6.))
                    .border_1()
                    .border_color(line)
                    .bg(fill)
                    .text_color(fg)
                    .text_size(px(11.))
                    .font_weight(FontWeight::MEDIUM)
                    .hover(move |s| s.bg(over).border_color(ring))
            };
            if a.actions.is_empty() && !a.target.trim().is_empty() {
                let action = a.clone();
                let title = if a.note.is_empty() {
                    a.target.clone()
                } else {
                    format!("{} · {}", a.note, a.target)
                };
                let target = div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(px(10.))
                    .text_color(p.dim)
                    .child(title);
                buttons = buttons.child(
                    ui.click(target, move |d, _, c| d.run_action(action.clone(), None, c))
                        .hover(move |s| s.text_color(p.accent)),
                )
            }
            for sub in &a.actions {
                let stop = sub.kind == "toggle" && online == Some(true);
                let label = if sub.kind != "toggle" {
                    sub.label.clone()
                } else if stop {
                    if sub.stop_label.is_empty() {
                        "■ 停止".into()
                    } else {
                        sub.stop_label.clone()
                    }
                } else if sub.start_label.is_empty() {
                    "▶ 启动".into()
                } else {
                    sub.start_label.clone()
                };
                let (action, id) = (a.clone(), sub.id.clone());
                let tone = if stop {
                    "danger"
                } else if sub.kind == "toggle" {
                    "primary"
                } else {
                    &sub.tone
                };
                buttons = buttons.child(ui.click(style(tone).child(label), move |d, _, c| {
                    d.run_action(action.clone(), Some(id.clone()), c)
                }));
            }
            list = list.child(
                p.glass(
                    col()
                        .group("action-card")
                        .top(px(self.stagger(count - 1, 0.016).0))
                        .opacity(self.stagger(count - 1, 0.016).1)
                        .flex_none()
                        .gap(px(6.))
                        .px(px(9.))
                        .py(px(8.)),
                    10.,
                )
                .child(header)
                .child(buttons),
            )
        }
        if count == 0 {
            list = list.child(ui.empty("添加网页、目录、PowerShell 命令或一组按钮"))
        }
        let mut group = ui.segment_group();
        for (id, name) in [
            ("all", "全部"),
            ("tool", "工具"),
            ("url", "网页"),
            ("folder", "目录"),
            ("cmd", "脚本"),
        ] {
            group = group.child(
                ui.segment(id, name, self.action_filter == id, move |d, _, _| {
                    d.action_filter = id
                }),
            )
        }
        col()
            .flex_1()
            .min_h_0()
            .child(row().child(group).child(space()).child(ui.button(
                "＋ 新建动作",
                true,
                |d, _, c| d.form = Some(Form::action(None, c)),
            )))
            .child(self.inputs["action"].clone())
            .child(list)
            .into_any_element()
    }
    fn run_action(&mut self, action: QuickAction, id: Option<String>, c: &mut Cx) {
        if self.st.preview {
            self.notify("预览模式不执行动作", c);
            return;
        }
        self.output.clear();
        self.st.work(move || execute_action(action, id));
    }
    pub fn add_todo(&mut self, c: &mut Cx) {
        let text = self.text("todo", c).trim().to_owned();
        if text.is_empty() {
            return;
        }
        self.cfg.todos.insert(
            0,
            TodoItem {
                id: generate_id(),
                text,
                done: false,
                created_at: now(),
            },
        );
        self.set_text("todo", String::new(), c);
        self.save();
        c.notify()
    }
    pub fn notes_page(&self, ui: &Ui, c: &Cx) -> AnyElement {
        let mut header = row()
            .child(
                ui.segment_group()
                    .child(
                        ui.segment("notes-sub-todo", "待办清单", self.todos, |d, _, _| {
                            d.list_enter = Some(std::time::Instant::now());
                            d.todos = true
                        }),
                    )
                    .child(
                        ui.segment("notes-sub-pad", "随手记", !self.todos, |d, _, _| {
                            d.todos = false
                        }),
                    ),
            )
            .child(space());
        if !self.todos {
            header = header
                .child(ui.button("复制全文", false, |d, _, c| {
                    d.copy(&d.text("note", c), c)
                }))
                .child(ui.button("清空", false, |d, _, _| {
                    d.form = Some(Form::confirm("清空便签"))
                }));
            return col()
                .flex_1()
                .min_h_0()
                .child(header)
                .child(
                    scroll("notepad")
                        .child(self.inputs["note"].clone())
                        .child(muted(format!(
                            "{} 字 · {} 行   ·   自动保存",
                            self.text("note", c).chars().count(),
                            self.text("note", c).lines().count()
                        ))),
                )
                .into_any_element();
        }
        let p = ui.p;
        let total = self.cfg.todos.len();
        let done = self.cfg.todos.iter().filter(|i| i.done).count();
        let k = done as f32 / total.max(1) as f32;
        header = header
            .child(muted(format!("待办 {}", total - done)))
            .child(self.hold_button(ui, c, "清理已完成待办"));
        let mut list = scroll("todo-list");
        if total == 0 {
            list = list.child(ui.empty("暂无待办事项，在上方输入一条开始规划吧"))
        }
        let mut items = self.cfg.todos.iter().collect::<Vec<_>>();
        items.sort_by_key(|i| i.done);
        for (index, task) in items.into_iter().enumerate() {
            let (id, del) = (task.id.clone(), task.id.clone());
            let text = row()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .size(px(16.))
                        .line_height(px(14.))
                        .rounded_full()
                        .border_1()
                        .border_color(p.accent)
                        .bg(if task.done { p.accent } else { p.input })
                        .text_center()
                        .child(if task.done { "✓" } else { "" }),
                )
                .child(
                    div()
                        .flex_1()
                        .when(task.done, |d| d.text_color(p.dim).line_through())
                        .child(task.text.clone()),
                );
            list = list.child(
                p.glass(
                    row()
                        .group("todo-item")
                        .top(px(self.stagger(index, 0.016).0))
                        .opacity(self.stagger(index, 0.016).1)
                        .px(px(8.))
                        .py(px(6.)),
                    9.,
                )
                .child(ui.click(text, move |d, _, _| {
                    if let Some(t) = d.cfg.todos.iter_mut().find(|i| i.id == id) {
                        t.done = !t.done;
                        d.save()
                    }
                }))
                .child(
                    ui.button("×", false, move |d, _, _| {
                        d.cfg.todos.retain(|t| t.id != del);
                        d.save()
                    })
                    .invisible()
                    .group_hover("todo-item", |s| s.visible()),
                ),
            )
        }
        col()
            .flex_1()
            .min_h_0()
            .child(header)
            .child(
                row()
                    .child(div().flex_1().child(self.inputs["todo"].clone()))
                    .child(ui.button("添加", true, |d, _, c| d.add_todo(c))),
            )
            .when(total > 0, |d| {
                d.child(
                    row()
                        .child(muted(format!("完成进度  {:.0}%", k * 100.)))
                        .child(space())
                        .child(muted(format!("{done} / {total}"))),
                )
                .child(div().w_full().h(px(4.)).rounded_full().bg(p.line).child(
                    div().h_full().w(relative(k)).rounded_full().bg(gradient(
                        90.,
                        p.accent,
                        p.secondary,
                    )),
                ))
            })
            .child(list)
            .into_any_element()
    }
    pub fn media_bar(&self, ui: &Ui) -> Div {
        let m = self.media.as_ref();
        let playing = m.is_some_and(|m| m.playing);
        let title = m
            .filter(|m| m.has_session)
            .map_or("暂无播放会话".to_owned(), |m| {
                format!("{}  ·  {}", m.title, m.artist)
            });
        let p = ui.p;
        let mut bar = row()
            .w_full()
            .h(px(32.))
            .gap(px(5.))
            .px(px(8.))
            .rounded(px(9.))
            .border_1()
            .border_color(p.line)
            .bg(p.input);
        if let Some(meter) = &self.meter {
            bar = bar.child(meter.clone())
        } else {
            bar = bar.child(div().text_color(p.accent).child("♫"))
        }
        bar = bar.child(tip(
            ui.click(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(px(11.))
                    .text_color(p.fg)
                    .hover(move |s| s.text_color(p.accent))
                    .child(title.clone()),
                |d, w, c| d.command("audio", w, c),
            ),
            title,
        ));
        for (id, icon, label) in [
            ("prev", "⏮", "上一首"),
            (
                "toggle",
                if playing { "⏸" } else { "▶" },
                if playing { "暂停" } else { "播放" },
            ),
            ("next", "⏭", "下一首"),
        ] {
            let btn = row()
                .size(px(21.))
                .justify_center()
                .rounded(px(6.))
                .text_color(p.dim)
                .hover(move |s| s.bg(p.wash).text_color(p.accent))
                .child(icon);
            bar = bar.child(tip(
                ui.click(btn, move |d, _, _| {
                    if !d.st.preview {
                        d.st.work(move || audio::media_action(id).map(|_| String::new()))
                    }
                }),
                label,
            ))
        }
        bar
    }
    fn audio_tools(&self, ui: &Ui, c: &Cx) -> Div {
        let mut body = col()
            .flex_none()
            .child(ui.card().child(self.media_bar(ui)))
            .child(
                row()
                    .child(heading("应用音量"))
                    .child(space())
                    .child(ui.button("刷新", false, |d, _, _| {
                        let tx = d.st.events.clone();
                        std::thread::spawn(move || {
                            let _ = tx.try_send(Event::Audio(
                                audio::get_media_info(),
                                Some(audio::list_audio_sessions()),
                            ));
                        });
                    })),
            );
        for (index, session) in self.sessions.iter().enumerate() {
            let (pid, v, mute) = (session.pid, session.volume, session.muted);
            let area = std::rc::Rc::new(std::cell::Cell::new(Bounds::<Pixels>::default()));
            let track = area.clone();
            let set = move |d: &mut Dock, x: Pixels, c: &mut Cx| {
                if d.st.preview {
                    return;
                }
                let bounds = area.get();
                let to = (((x - bounds.left()) / bounds.size.width.max(px(1.))).clamp(0., 1.)
                    * 100.)
                    .round()
                    / 100.;
                if let Some(s) = d.sessions.iter_mut().find(|s| s.pid == pid) {
                    if (to - s.volume).abs() < 0.0001 {
                        return;
                    }
                    match audio::set_app_volume(pid, to) {
                        Ok(()) => s.volume = to,
                        Err(e) => {
                            d.volume_drag = None;
                            d.notify(e, c)
                        }
                    }
                    c.notify()
                }
            };
            let down = set.clone();
            let end =
                |d: &mut Dock, _: &MouseUpEvent, _: &mut Window, _: &mut Cx| d.volume_drag = None;
            let meter = div()
                .relative()
                .id(("volume", index))
                .w(px(250.))
                .h(px(20.))
                .cursor_pointer()
                .child(
                    canvas(move |b, _, _| track.set(b), |_, _, _, _| {})
                        .absolute()
                        .inset_0()
                        .size_full(),
                )
                .child(
                    div()
                        .absolute()
                        .top(px(8.))
                        .w_full()
                        .h(px(4.))
                        .rounded_full()
                        .bg(ui.p.line)
                        .child(div().w(relative(v)).h_full().rounded_full().bg(gradient(
                            90.,
                            ui.p.accent,
                            ui.p.secondary,
                        ))),
                )
                .child(
                    div()
                        .absolute()
                        .left(px(238. * v))
                        .top(px(4.))
                        .size(px(12.))
                        .rounded_full()
                        .bg(ui.p.fg)
                        .shadow_sm(),
                )
                .opacity(if mute { 0.5 } else { 1. })
                .on_mouse_down(
                    MouseButton::Left,
                    c.listener(move |d, e: &MouseDownEvent, _, c| {
                        if !d.st.preview {
                            d.volume_drag = Some(pid);
                            down(d, e.position.x, c)
                        }
                    }),
                )
                .on_mouse_move(c.listener(move |d, e: &MouseMoveEvent, _, c| {
                    if d.volume_drag == Some(pid) && e.pressed_button == Some(MouseButton::Left) {
                        set(d, e.position.x, c)
                    }
                }))
                .on_mouse_up(MouseButton::Left, c.listener(end))
                .on_mouse_up_out(MouseButton::Left, c.listener(end));
            body = body.child(
                ui.card()
                    .child(
                        row()
                            .child(icon(session.icon_data_url.as_deref(), &session.name, 24.))
                            .child(div().flex_1().truncate().child(session.name.clone()))
                            .child(ui.button(
                                if mute { "恢复声音" } else { "静音" },
                                mute,
                                move |d, _, c| {
                                    if !d.st.preview {
                                        d.report(audio::set_app_mute(pid, !mute), "已更新", c);
                                        if let Some(s) =
                                            d.sessions.iter_mut().find(|s| s.pid == pid)
                                        {
                                            s.muted = !mute
                                        }
                                    }
                                },
                            )),
                    )
                    .child(
                        row()
                            .child(meter)
                            .child(space())
                            .child(muted(format!("{:.0}%", v * 100.))),
                    ),
            );
        }
        body
    }
    fn qr_tools(&self, ui: &Ui, c: &Cx) -> Div {
        let mut body = col()
            .flex_none()
            .child(
                row()
                    .flex_wrap()
                    .child(ui.button("剪贴板截图", true, |d, w, c| {
                        d.start_scan(Source::Clipboard, w, c)
                    }))
                    .child(ui.cmd("框选屏幕", "screen", false))
                    .child(ui.button("选择图片", false, |d, w, c| {
                        d.modal = true;
                        let path = rfd::FileDialog::new()
                            .add_filter("图片", &["png", "jpg", "jpeg", "bmp", "gif", "webp"])
                            .pick_file();
                        d.modal = false;
                        if let Some(p) = path {
                            d.start_scan(Source::File(p), w, c)
                        }
                    })),
            )
            .child(
                ui.card()
                    .id("drop-qr")
                    .items_center()
                    .py(px(18.))
                    .child(muted("拖入图片，或按 Ctrl + V 识别剪贴板截图"))
                    .on_drop(c.listener(|d, paths: &ExternalPaths, w, c| {
                        if let Some(p) = paths.paths().first() {
                            d.start_scan(Source::File(p.clone()), w, c)
                        }
                    })),
            );
        if let Some(scan) = &self.scan {
            body = body
                .child(picture(&scan.thumb, 96.))
                .child(muted(scan.label.clone()));
            for text in &scan.items {
                let value = text.clone();
                let mut actions =
                    row().child(ui.button("复制", true, move |d, _, c| d.copy(&value, c)));
                if text.starts_with("https://") || text.starts_with("http://") {
                    let url = text.clone();
                    actions = actions.child(ui.button("打开网址 ↗", false, move |d, _, c| {
                        if !d.st.preview {
                            d.report(open_shell_target(&url), "已打开", c)
                        }
                    }))
                }
                body = body.child(ui.card().child(text.clone()).child(actions))
            }
        }
        body = body
            .child(heading("生成二维码"))
            .child(self.inputs["qr"].clone())
            .child(ui.button("生成", true, |d, _, c| {
                match tools::qr(&d.text("qr", c)) {
                    Ok(image) => d.generated_qr = Some(image),
                    Err(e) => d.notify(e, c),
                }
            }));
        if let Some(data) = &self.generated_qr {
            body = body.child(picture(data, 196.))
        }
        body
    }
    fn bridge_tools(&self, ui: &Ui) -> Div {
        let status = self.st.bridge.status();
        let mut body=ui.card().child(heading("局域网互传")).child(muted("开启期间，同一网络中能访问该地址的设备可以查看近期剪贴板和发送内容。仅在可信网络使用。"))
            .child(ui.button(if status.running{"停止互传"}else{"开启互传"},true,|d,_,c|{
                if d.st.preview{return}
                if d.st.bridge.status().running{lan_bridge::stop_lan_bridge(&d.st.bridge);}
                else if let Err(e)=lan_bridge::start_lan_bridge(&d.st,&d.st.bridge){d.notify(e,c)}
            }));
        if status.running {
            let url = status.url;
            if let Ok(data) = tools::qr(&url) {
                body = body.child(picture(&data, 210.))
            }
            body = body.child(ui.button(url.clone(), false, move |d, _, c| d.copy(&url, c)))
        }
        body
    }
    pub fn tools_page(&self, ui: &Ui, _cx: &Cx) -> AnyElement {
        let mut tabs = ui.segment_group().w_full();
        for (id, name) in [
            ("json", "JSON"),
            ("time", "时间"),
            ("codec", "编解码"),
            ("gen", "随机"),
            ("media", "音画"),
            ("lan", "互传"),
            ("qr", "扫码"),
        ] {
            tabs = tabs.child(
                ui.segment(id, name, self.tool == id, move |d, _, _| {
                    d.tool = id.into();
                    d.sync_background()
                })
                .flex_1(),
            )
        }
        let mut body = scroll(SharedString::from(format!("tool-{}", self.tool)));
        match self.tool.as_str() {
            "json" | "codec" => {
                let json = self.tool == "json";
                let key = if json { "json" } else { "codec" };
                let output = if json { "json" } else { "codec-out" };
                let conversions = if json {
                    [
                        ("format", "格式化"),
                        ("minify", "压缩"),
                        ("escape", "转义"),
                        ("unescape", "去转义"),
                    ]
                } else {
                    [
                        ("base64", "Base64 编码"),
                        ("unbase64", "Base64 解码"),
                        ("url", "URL 编码"),
                        ("unurl", "URL 解码"),
                    ]
                };
                let mut buttons = row().flex_wrap();
                for (mode, label) in conversions {
                    buttons = buttons.child(ui.button(
                        label,
                        mode == "format" || mode == "base64",
                        move |d, _, c| match tools::convert(mode, &d.text(key, c)) {
                            Ok(text) => d.set_text(output, text, c),
                            Err(e) => d.notify(e, c),
                        },
                    ))
                }
                body = body
                    .child(
                        div()
                            .font_family("Cascadia Mono")
                            .flex_none()
                            .child(self.inputs[key].clone()),
                    )
                    .child(buttons);
                let mut footer = row().child(ui.button("复制结果", true, move |d, _, c| {
                    d.copy(&d.text(output, c), c)
                }));
                if !json {
                    body = body.child(
                        div()
                            .font_family("Cascadia Mono")
                            .flex_none()
                            .child(self.inputs[output].clone()),
                    );
                    footer = footer.child(ui.button("转入上方 ↑", false, |d, _, c| {
                        d.set_text("codec", d.text("codec-out", c), c)
                    }))
                }
                body = body.child(footer)
            }
            "time" => {
                let date = Local::now();
                let mut block = ui.card().child(heading(date.format("%F   %T").to_string()));
                for (label, t) in [("秒", date.timestamp()), ("毫秒", date.timestamp_millis())] {
                    block = block.child(row().child(muted(label)).child(space()).child(ui.button(
                        t.to_string(),
                        false,
                        move |d, _, c| d.copy(&t.to_string(), c),
                    )))
                }
                body = body
                    .child(block)
                    .child(self.inputs["time"].clone())
                    .child(
                        row()
                            .child(ui.button("立即转换", true, |d, _, c| {
                                d.time_result =
                                    tools::convert("time", &d.text("time", c)).unwrap_or_else(|e| e)
                            }))
                            .child(ui.button("填入当前时间", false, |d, _, c| {
                                let value = Local::now().format("%F %T").to_string();
                                d.set_text("time", value.clone(), c);
                                d.time_result = tools::convert("time", &value).unwrap_or_else(|e| e)
                            })),
                    )
                    .child(ui.card().child(self.time_result.clone()))
            }
            "gen" => {
                let mut bar = row();
                for (n, label) in [(1, "生成 UUID"), (5, "批量 5 个"), (0, "16 位强密码")]
                {
                    bar = bar.child(ui.button(label, n != 5, move |d, _, _| {
                        d.generated = if n == 0 {
                            vec![tools::password()]
                        } else {
                            (0..n).map(|_| uuid::Uuid::new_v4().to_string()).collect()
                        };
                    }))
                }
                body = body.child(bar).child(muted("点击结果即可复制"));
                for value in &self.generated {
                    let text = value.clone();
                    body =
                        body.child(ui.button(value.clone(), false, move |d, _, c| d.copy(&text, c)))
                }
            }
            "qr" => body = body.child(self.qr_tools(ui, _cx)),
            "media" => body = body.child(self.audio_tools(ui, _cx)),
            _ => body = body.child(self.bridge_tools(ui)),
        }
        col()
            .flex_1()
            .min_h_0()
            .child(tabs)
            .child(body)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{action_visible, QuickAction};
    #[test]
    fn nested_actions_match_original_filters() {
        let a:QuickAction=serde_json::from_str(r#"{"id":"a","name":"目录","kind":"folder","actions":[{"id":"b","label":"打开","kind":"url","target":"https://example.com"}]}"#).unwrap();
        for k in ["all", "tool", "folder", "url"] {
            assert!(action_visible(&a, k))
        }
        assert!(!action_visible(&a, "cmd"));
    }
}
