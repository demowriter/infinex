use crate::{
    dock::{Cx, Dock},
    hwnd,
    runtime::Event,
    ui::*,
    win32::*,
    Rect,
};
use gpui::{prelude::*, *};
use std::{
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        Arc,
    },
    time::Duration,
};

struct Entry {
    handle: isize,
    title: String,
    image: String,
}
struct Popup {
    p: Palette,
    parent: WeakEntity<Dock>,
    generation: Arc<AtomicU64>,
    token: u64,
    active: Arc<AtomicBool>,
    title: String,
    choices: Vec<(&'static str, &'static str)>,
    entries: Vec<Entry>,
    main: isize,
}
impl Dock {
    pub fn close_popup(&mut self) {
        self.popup.fetch_add(1, Ordering::Relaxed);
        self.popup_active.store(false, Ordering::Relaxed);
    }
    pub fn menu(&mut self, w: &Window, c: &mut Cx) {
        self.close_popup();
        self.hover = None;
        self.popup_window("Infinex".into(), vec![], w, c);
    }
    pub fn preview(&mut self, key: &str, immediate: bool, w: &Window, c: &mut Cx) {
        self.close_popup();
        let windows: Vec<_> = self
            .wins
            .iter()
            .filter(|win| win.match_key == key)
            .map(|v| v.hwnd)
            .collect();
        if windows.is_empty() || self.st.preview {
            return;
        }
        self.hover = Some(key.into());
        let key = key.to_owned();
        let gen = self.popup.clone();
        let token = gen.load(Ordering::Relaxed);
        let tx = self.st.events.clone();
        c.spawn_in(w, async move |this, cx| {
            if !immediate {
                cx.background_executor()
                    .timer(Duration::from_millis(340))
                    .await
            }
            if !this
                .update(cx, |d, _| {
                    d.hover.as_ref() == Some(&key) && d.popup.load(Ordering::Relaxed) == token
                })
                .unwrap_or(false)
            {
                return;
            }
            std::thread::spawn(move || {
                let mut items = vec![];
                for h in windows {
                    if gen.load(Ordering::Relaxed) != token {
                        return;
                    }
                    let (data, _) = capture_window_thumbnail(h, 224, 106);
                    items.push((h, data.unwrap_or_default()));
                }
                if gen.load(Ordering::Relaxed) == token {
                    let _ = tx.try_send(Event::Previews(key, items));
                }
            });
        })
        .detach()
    }
    pub fn open_previews(
        &mut self,
        key: String,
        items: Vec<(isize, String)>,
        w: &Window,
        c: &mut Cx,
    ) {
        if self.hover.as_ref() != Some(&key) {
            return;
        }
        let mut title = String::new();
        let entries: Vec<_> = items
            .into_iter()
            .filter_map(|(handle, image)| {
                let win = self
                    .wins
                    .iter()
                    .find(|v| v.hwnd == handle && v.match_key == key)?;
                title = win.process_name.clone();
                Some(Entry {
                    handle,
                    title: win.title.clone(),
                    image,
                })
            })
            .collect();
        if !entries.is_empty() {
            self.popup_window(title, entries, w, c)
        }
    }
    fn popup_window(&self, title: String, entries: Vec<Entry>, w: &Window, c: &mut Cx) {
        let menu = entries.is_empty();
        let (mx, my) = get_cursor_pos();
        let mon = get_monitor_work_area_for_point(mx, my);
        let units = |n: i32| (n as f64 * mon.scale).round() as i32;
        let choices = vec![
            (
                "toggle",
                if self.expanded {
                    "收起工作台"
                } else {
                    "展开工作台"
                },
            ),
            (
                "mode",
                if self.cfg.dock_mode == "slim" {
                    "切换为胶囊"
                } else {
                    "切换为图标条"
                },
            ),
            (
                "pin",
                if self.cfg.pinned {
                    "✓  固定面板"
                } else {
                    "固定面板"
                },
            ),
            (
                "hover",
                if self.cfg.hover_expand {
                    "✓  悬停展开"
                } else {
                    "悬停展开"
                },
            ),
            ("edge", "切换停靠边"),
            ("settings", "主题与设置"),
            ("refresh", "刷新界面"),
            ("reload", "重新加载配置"),
            ("config", "打开配置文件夹"),
            ("quit", "退出 Infinex"),
        ];
        let width = units(if menu {
            194
        } else {
            crate::geometry::FLYOUT_W as i32
        });
        let height = units(if menu {
            409
        } else {
            58 + entries.len().min(3) as i32 * 202
        })
        .min(mon.bottom - mon.top - 4);
        let (x, y) = if menu {
            (mx - width + 10, my - 12)
        } else {
            let left = self.rect.x - width - units(4);
            (
                if left >= mon.left {
                    left
                } else {
                    self.rect.x + self.rect.w + units(4)
                },
                my - units(35),
            )
        };
        let rect = Rect {
            x: x.clamp(mon.left, (mon.right - width).max(mon.left)),
            y: y.clamp(mon.top, mon.bottom - height),
            w: width,
            h: height,
        };
        let popup = Popup {
            p: Palette::new(&self.cfg),
            parent: c.weak_entity(),
            generation: self.popup.clone(),
            token: self.popup.load(Ordering::Relaxed),
            active: self.popup_active.clone(),
            title,
            choices,
            entries,
            main: hwnd(w),
        };
        self.popup_active.store(true, Ordering::Relaxed);
        let mut opts = rect.options(mon.scale);
        opts.focus = menu;
        c.open_window(opts, move |w, c| {
            let handle = hwnd(w);
            crate::runtime::frameless(handle);
            crate::shape::popup(handle, rect.w, rect.h, mon.scale);
            rect.apply(handle, c.foreground_executor());
            w.set_window_title("Infinex · Popup");
            c.new(|c: &mut Context<Popup>| {
                c.spawn_in(w, async move |this, cx| {
                    let mut outside = 0;
                    loop {
                        cx.background_executor()
                            .timer(Duration::from_millis(75))
                            .await;
                        if !this
                            .update_in(cx, |s, w, c| {
                                let valid = s.generation.load(Ordering::Relaxed) == s.token;
                                let on_tile = !menu
                                    && s.parent
                                        .upgrade()
                                        .is_some_and(|d| d.read(c).hover.is_some());
                                let (x, y) = get_cursor_pos();
                                if on_tile
                                    || (x >= rect.x
                                        && x < rect.x + rect.w
                                        && y >= rect.y
                                        && y < rect.y + rect.h)
                                {
                                    outside = 0
                                } else {
                                    outside += 1
                                }
                                if !valid
                                    || outside > if menu { 15 } else { 5 }
                                    || outside > 0 && is_any_mouse_button_down()
                                {
                                    if valid {
                                        s.active.store(false, Ordering::Relaxed)
                                    }
                                    w.remove_window();
                                    return false;
                                }
                                true
                            })
                            .unwrap_or(false)
                        {
                            break;
                        }
                    }
                })
                .detach();
                popup
            })
        })
        .detach_and_log_err(c)
    }
}
impl Popup {
    fn dismiss(&self, w: &mut Window) {
        self.active.store(false, Ordering::Relaxed);
        self.generation.fetch_add(1, Ordering::Relaxed);
        w.remove_window()
    }
    fn button(
        &self,
        id: usize,
        text: &str,
        h: isize,
        op: &'static str,
        c: &CxPopup,
    ) -> Stateful<Div> {
        let p = self.p;
        row()
            .id(("win", id))
            .px(px(10.))
            .h(px(27.))
            .rounded(px(6.))
            .cursor_pointer()
            .bg(p.wash)
            .hover(move |s| s.bg(p.hover))
            .child(text.to_string())
            .on_click(c.listener(move |s, _, w, c| {
                if is_window_alive(h) {
                    match op {
                        "top" => {
                            toggle_window_topmost(h);
                        }
                        "min" => {
                            minimize_window(h);
                        }
                        "close" => {
                            close_window(h);
                        }
                        _ => {
                            toggle_window_focus_or_minimize(h, s.main, hwnd(w));
                        }
                    }
                }
                if op == "top" {
                    c.notify()
                } else {
                    s.dismiss(w)
                }
            }))
    }
}
type CxPopup<'a> = Context<'a, Popup>;
impl Render for Popup {
    fn render(&mut self, _: &mut Window, c: &mut CxPopup) -> impl IntoElement {
        let p = self.p;
        let mut body = scroll("popup").gap(px(5.));
        if self.entries.is_empty() {
            for (i, &(id, label)) in self.choices.iter().enumerate() {
                body = body.child(
                    row()
                        .id(("menu", i))
                        .cursor_pointer()
                        .h(px(30.))
                        .rounded(px(7.))
                        .px(px(9.))
                        .hover(move |d| d.bg(p.wash))
                        .child(label)
                        .on_click(c.listener(move |s, _, w, c| {
                            let _ = s.parent.update(c, |d, _| d.st.command(id));
                            s.dismiss(w)
                        })),
                )
            }
        }
        for (i, item) in self.entries.iter().enumerate() {
            let h = item.handle;
            let actions = row()
                .child(self.button(4 * i, "切换", h, "switch", c))
                .child(self.button(
                    4 * i + 1,
                    if is_window_topmost(h) {
                        "取消置顶"
                    } else {
                        "置顶"
                    },
                    h,
                    "top",
                    c,
                ))
                .child(self.button(4 * i + 2, "最小", h, "min", c))
                .child(self.button(4 * i + 3, "关闭", h, "close", c));
            body = body.child(
                card()
                    .child(div().truncate().child(item.title.clone()))
                    .child(
                        div()
                            .id(("preview", i))
                            .cursor_pointer()
                            .child(if item.image.is_empty() {
                                muted("暂无预览 · 点击切换")
                            } else {
                                picture(&item.image, 104.)
                            })
                            .on_click(c.listener(move |s, _, w, _| {
                                focus_window(h);
                                s.dismiss(w)
                            })),
                    )
                    .child(actions),
            )
        }
        col()
            .size_full()
            .rounded(px(15.))
            .border_1()
            .border_color(p.rim)
            .p(px(10.))
            .font_family("Segoe UI Variable")
            .text_size(px(12.))
            .text_color(p.fg)
            .bg(gradient(p.angle, fade(p.bg, 0.96), fade(p.base, 0.97)))
            .child(heading(self.title.clone()))
            .child(body)
    }
}
