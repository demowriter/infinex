use crate::design as css;
use crate::{
    config::*,
    dock::{Cx, Dock},
    forms::Form,
    hwnd,
    runtime::Event,
    services::*,
    ui::*,
    win32::*,
};
use gpui::{prelude::*, *};
use std::{collections::HashSet, sync::atomic::Ordering, thread};

#[derive(Clone)]
pub struct Group {
    pub key: String,
    pub name: String,
    pub path: String,
    pub icon: Option<String>,
    pub wins: Vec<isize>,
    pub saved: bool,
}
#[derive(Clone)]
struct Tile(String, String);
impl Render for Tile {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        card()
            .bg(rgb(0x273345))
            .text_color(rgb(0xf6faff))
            .child(self.1.clone())
    }
}
impl Dock {
    pub fn groups(&self) -> Vec<Group> {
        let keys = self.st.picked_exes.lock().unwrap();
        let mut groups: Vec<Group> = vec![];
        for a in &self.cfg.saved_apps {
            let key = exe_match_key(&a.exe_path);
            if !keys.contains(&key) {
                continue;
            }
            let wins: Vec<_> = self
                .wins
                .iter()
                .filter(|w| w.match_key == key)
                .map(|w| w.hwnd)
                .collect();
            if !wins.is_empty() || self.running.contains(&key) {
                groups.push(Group {
                    key,
                    name: a.name.clone(),
                    path: a.exe_path.clone(),
                    icon: a.icon_data_url.clone(),
                    wins,
                    saved: true,
                });
            }
        }
        for w in &self.wins {
            if !keys.contains(&w.match_key) {
                continue;
            }
            if let Some(g) = groups.iter_mut().find(|g| g.key == w.match_key) {
                if !g.saved {
                    g.wins.push(w.hwnd)
                }
                if g.icon.is_none() {
                    g.icon = w.icon_data_url.clone()
                }
            } else {
                groups.push(Group {
                    key: w.match_key.clone(),
                    name: w.process_name.clone(),
                    path: w.exe_path.clone(),
                    icon: w.icon_data_url.clone(),
                    wins: vec![w.hwnd],
                    saved: false,
                });
            }
        }
        groups.sort_by(|a, b| {
            b.saved.cmp(&a.saved).then_with(|| {
                if self.reverse {
                    b.name.cmp(&a.name)
                } else {
                    a.name.cmp(&b.name)
                }
            })
        });
        groups
    }
    pub fn pick(&mut self, c: &mut Cx) {
        if self.st.preview {
            return;
        }
        if self.st.picking.swap(true, Ordering::Relaxed) {
            self.st.picking.store(false, Ordering::Relaxed);
            return;
        }
        let st = self.st.clone();
        self.notify("点击目标窗口拾取，右键或 Esc 取消", c);
        thread::spawn(move || {
            let found = pick_window_on_next_click(&st.picking, &st.icon_cache);
            let _ = st.events.try_send(Event::Picked(found));
        });
    }
    fn remember(&mut self, key: &str) {
        if let Some(w) = self.wins.iter().find(|w| w.match_key == key) {
            if !self
                .cfg
                .saved_apps
                .iter()
                .any(|a| exe_match_key(&a.exe_path) == key)
            {
                self.cfg.saved_apps.push(SavedApp {
                    id: generate_id(),
                    name: w.process_name.clone(),
                    exe_path: w.exe_path.clone(),
                    auto_launch: true,
                    args: String::new(),
                    group: self
                        .group
                        .clone()
                        .filter(|g| g != "__auto_launch__")
                        .unwrap_or_default(),
                    icon_data_url: w.icon_data_url.clone(),
                    saved_rect: None,
                    launch_target: None,
                })
            }
        }
    }
    fn accept_selection(&mut self, save: bool, w: &mut Window, c: &mut Cx) {
        let selected = std::mem::take(&mut self.selected);
        self.st
            .picked_exes
            .lock()
            .unwrap()
            .extend(selected.iter().cloned());
        if save {
            for key in &selected {
                self.remember(key)
            }
            self.save()
        }
        self.st.refresh();
        self.command("windows", w, c);
        self.notify(format!("已拾取 {} 项", selected.len()), c)
    }
    fn activate(&mut self, key: &str, from_saved: bool, w: &mut Window, c: &mut Cx) {
        if self.st.preview {
            return;
        }
        let handles: Vec<_> = self
            .wins
            .iter()
            .filter(|v| v.match_key == key)
            .map(|v| v.hwnd)
            .collect();
        if handles.len() > 1 {
            self.preview(key, true, w, c);
            return;
        }
        self.close_popup();
        if handles.len() == 1 && !from_saved {
            toggle_window_focus_or_minimize(handles[0], hwnd(w), 0);
            self.st.refresh();
        } else if let Some(a) = self
            .cfg
            .saved_apps
            .iter()
            .find(|a| exe_match_key(&a.exe_path) == key)
            .cloned()
        {
            self.st.picked_exes.lock().unwrap().insert(key.into());
            let state = self.st.clone();
            self.st.work(move || {
                let outcome = activate_target(
                    &a.exe_path,
                    Some(&a.name),
                    a.launch_target.as_deref(),
                    &a.args,
                    false,
                )?;
                state.refresh();
                Ok(format!(
                    "{} {}",
                    match outcome.as_str() {
                        "focused" => "已切换至",
                        "woken" => "已唤醒",
                        _ => "正在启动",
                    },
                    a.name
                ))
            });
        }
    }
    pub fn launch_all(&mut self, c: &mut Cx) {
        let apps: Vec<_> = self
            .cfg
            .saved_apps
            .iter()
            .filter(|a| a.auto_launch && matches_group(a, &self.group))
            .cloned()
            .collect();
        if apps.is_empty() {
            self.notify("该分组没有参与一键启动的应用", c);
            return;
        }
        self.st.work(move || {
            let keys = apps.iter().map(|a| exe_match_key(&a.exe_path)).collect();
            let running = find_running_process_match_keys(&keys);
            let mut n = 0;
            let mut failed = vec![];
            for a in apps {
                if running.contains(&exe_match_key(&a.exe_path))
                    || find_window_by_exe(&a.exe_path).is_some()
                {
                    continue;
                }
                if launch_target_or_exe(&a.exe_path, a.launch_target.as_deref(), &a.args).is_ok() {
                    n += 1
                } else {
                    failed.push(a.name)
                }
            }
            if failed.is_empty() {
                Ok(format!("已启动 {n} 项，已运行的应用会跳过"))
            } else {
                Err(format!("已启动 {n} 项，失败 · {}", failed.join("、")))
            }
        })
    }
    fn layout(&mut self, restore: bool, c: &mut Cx) {
        if self.st.preview {
            return;
        }
        let mut n = 0;
        for a in &mut self.cfg.saved_apps {
            if !matches_group(a, &self.group) {
                continue;
            }
            if let Some(h) = find_window_by_exe(&a.exe_path) {
                if restore {
                    if a.saved_rect
                        .as_ref()
                        .is_some_and(|r| restore_window_rect(h, r))
                    {
                        n += 1
                    }
                } else if let Some(r) = capture_window_rect(h) {
                    a.saved_rect = Some(r);
                    n += 1
                }
            }
        }
        self.notify(
            format!(
                "已{} {n} 个窗口的位置和尺寸",
                if restore { "恢复" } else { "记住" }
            ),
            c,
        );
        if !restore && n > 0 {
            self.save()
        }
    }
    pub fn picker_page(&self, ui: &Ui, c: &Cx) -> AnyElement {
        let mut list = scroll("pick-list");
        let filter = self.text("picker", c).to_lowercase();
        let keys = self.st.picked_exes.lock().unwrap();
        let mut seen = HashSet::new();
        let mut shown = vec![];
        for win in &self.wins {
            if keys.contains(&win.match_key)
                || !format!("{} {}", win.exe_path, win.title)
                    .to_lowercase()
                    .contains(&filter)
                || !seen.insert(&win.match_key)
            {
                continue;
            }
            let key = win.match_key.clone();
            shown.push(key.clone());
            let on = self.selected.contains(&key);
            let label = col()
                .gap(px(2.))
                .flex_1()
                .child(div().truncate().child(win.process_name.clone()))
                .child(muted(win.title.clone()).truncate());
            list = list.child(
                ui.click(
                    row()
                        .p(px(9.))
                        .rounded(px(10.))
                        .bg(if on { ui.p.wash } else { rgba(0x8a9ab015) })
                        .child(icon(win.icon_data_url.as_deref(), &win.process_name, 28.))
                        .child(label)
                        .child(if on { "✓" } else { "○" }),
                    move |d, _, _| {
                        if !d.selected.remove(&key) {
                            d.selected.insert(key.clone());
                        }
                    },
                ),
            )
        }
        if shown.is_empty() {
            list = list.child(ui.empty("没有符合条件的未拾取窗口"))
        }
        let all = shown.iter().all(|k| self.selected.contains(k));
        col()
            .flex_1()
            .min_h_0()
            .child(
                row()
                    .child(ui.cmd("‹ 返回", "windows", false))
                    .child(heading("批量拾取"))
                    .child(space())
                    .child(ui.button(
                        if all { "取消全选" } else { "全选" },
                        false,
                        move |d, _, _| {
                            for k in &shown {
                                if all {
                                    d.selected.remove(k);
                                } else {
                                    d.selected.insert(k.clone());
                                }
                            }
                        },
                    )),
            )
            .child(self.inputs["picker"].clone())
            .child(list)
            .child(
                row()
                    .child(muted(format!("已选 {} 项", self.selected.len())))
                    .child(space())
                    .child(ui.button("临时拾取", false, |d, w, c| {
                        d.accept_selection(false, w, c)
                    }))
                    .child(ui.button("拾取并记忆", true, |d, w, c| {
                        d.accept_selection(true, w, c)
                    })),
            )
            .into_any_element()
    }
    fn hover_item(
        &self,
        el: Stateful<Div>,
        key: String,
        slot: (u8, usize),
        c: &Cx,
    ) -> Stateful<Div> {
        el.on_hover(c.listener(move |d, inside: &bool, w, c| {
            if slot.0 != 0 {
                d.wave.target(slot, *inside && !d.drag, c);
            }
            if slot.0 == 0 && d.expanded {
                return;
            }
            if *inside && !d.drag {
                if slot.0 == 0 {
                    if let Some(g) = d.groups().into_iter().find(|g| g.key == key) {
                        d.hint = Some((g.name, w.mouse_position().y.into()));
                        d.watch_lens(w, c)
                    }
                }
                d.hover = Some(key.clone());
                d.preview(&key, false, w, c)
            } else if d.hover.as_ref() == Some(&key) {
                if slot.0 == 0 {
                    d.hint = None;
                }
                d.hover = None
            }
            c.notify()
        }))
    }
    pub(crate) fn watch_lens(&mut self, w: &Window, c: &mut Cx) {
        // Shaping the HWND under a moving cursor can swallow the final leave.
        // Only watch while an actual lens target remains raised.
        if (self.lens.raised() || self.hint.is_some()) && self.lens_watch.is_none() {
            let handle = hwnd(w);
            self.lens_watch = Some(c.spawn(async move |this, cx| loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(65))
                    .await;
                let (x, y) = get_cursor_pos();
                let hit = unsafe {
                    windows::Win32::UI::WindowsAndMessaging::WindowFromPoint(
                        windows::Win32::Foundation::POINT { x, y },
                    )
                }
                .0 as isize;
                if !this
                    .update(cx, |d, c| {
                        if hit != handle || d.drag || d.expanded || d.cfg.dock_mode != "slim" {
                            if d.lens.release() | d.hint.take().is_some() {
                                d.hover = None;
                                d.brand.update(c, |b, c| b.entered(false, c));
                                c.notify()
                            }
                        }
                        if !d.lens.raised() && d.hint.is_none() {
                            // Ensure the last neutral frame is painted even if Windows
                            // throttles frame callbacks after the pointer has left.
                            d.lens_watch = None;
                            c.spawn(async move |this, cx| {
                                cx.background_executor()
                                    .timer(std::time::Duration::from_millis(540))
                                    .await;
                                let _ = this.update(cx, |d, c| {
                                    if !d.expanded && !d.lens.raised() && d.cfg.dock_mode == "slim"
                                    {
                                        c.notify()
                                    }
                                });
                            })
                            .detach();
                            return false;
                        }
                        true
                    })
                    .unwrap_or(false)
                {
                    break;
                }
            }));
        }
    }
    pub fn slim_icons(&self, ui: &Ui, c: &Cx) -> Stateful<Div> {
        let groups = if self.st.measure && self.st.preview && self.page == "check-lens" {
            (0..4)
                .map(|i| Group {
                    key: i.to_string(),
                    name: "Test".into(),
                    path: String::new(),
                    icon: None,
                    wins: vec![],
                    saved: false,
                })
                .collect()
        } else {
            self.groups()
        };
        let now = std::time::Instant::now();
        let bounds = std::rc::Rc::new(std::cell::RefCell::new(vec![
            Point::<Pixels>::default();
            groups.len()
        ]));
        let right = self.cfg.edge == DockEdge::Right;
        let bleed = px(crate::shape::BLEED + 7.);
        let mut icons = scroll("slim")
            .w(px(crate::geometry::slim_logical_width(self.cfg.slim_cols) as f32 - 14.) + bleed)
            .when(right, |d| d.ml(-bleed).pl(bleed))
            .when(!right, |d| d.mr(-bleed).pr(bleed))
            .items_center()
            .gap(px(css::SLIM_GAP));
        if groups.is_empty() {
            icons = icons.child(muted("空"))
        }
        let cols = self.cfg.slim_cols.clamp(1, 3) as usize;
        for (row_idx, group) in groups.chunks(cols).enumerate() {
            let mut line = row().flex_none().gap(px(css::SLIM_GAP));
            for (col_idx, g) in group.iter().enumerate() {
                let p = ui.p;
                let key = g.key.clone();
                let index = row_idx * cols + col_idx;
                let [extra, dx, dy] = self.lens.sample(index, now);
                let wave = extra.max(0.);
                let scale = 1. + wave;
                let center = bounds.clone();
                let slot = css::SLIM_ITEM;
                let growth = wave * slot;
                let dx =
                    dx + if right { -1. } else { 1. } * wave * if cols == 1 { 19. } else { 12. };
                let jump = self
                    .bounce
                    .filter(|(i, _)| *i == index)
                    .map_or(0., |(_, start)| {
                        let age = start.elapsed().as_secs_f32();
                        if age >= 0.48 {
                            0.
                        } else {
                            -12. * 17.3 * (-13. * age).exp() * (13. * age).sin() / 13.
                        }
                    });
                let dy = dy + jump;
                let shift_y = if row_idx == 0 {
                    dy.max(growth * 0.5)
                } else if row_idx + 1 == groups.len().div_ceil(cols) {
                    dy.min(-growth * 0.5)
                } else {
                    dy
                };
                let hit_left = (dx - growth * 0.5).min(0.);
                let hit_width = (slot + dx + growth * 0.5).max(slot) - hit_left;
                let mut tile = p
                    .glass(row().size(px(slot + growth)).justify_center(), 9. * scale)
                    .absolute()
                    .left(px(dx - growth * 0.5 - hit_left))
                    .top_0()
                    .when(wave > 0.01, |d| {
                        d.bg(fade(p.accent, 0.08 + 0.25 * wave))
                            .border_color(fade(p.accent, 0.24 + 0.75 * wave))
                            .shadow(vec![BoxShadow {
                                color: fade(p.accent, 0.48 * wave).into(),
                                offset: point(px(0.), px(2.)),
                                blur_radius: px(12.),
                                spread_radius: px(0.),
                                inset: false,
                            }])
                    })
                    .child(
                        div()
                            .absolute()
                            .size(px(css::SLIM_ICON * scale))
                            .left(px((slot + growth - css::SLIM_ICON * scale) * 0.5 - 1.))
                            .top(px((slot + growth - css::SLIM_ICON * scale) * 0.5 - 1.))
                            .child(icon(g.icon.as_deref(), &g.name, css::SLIM_ICON * scale)),
                    );
                if g.wins.len() > 1 {
                    tile = tile.child(
                        div()
                            .absolute()
                            .top_0()
                            .right_0()
                            .rounded_full()
                            .bg(p.accent)
                            .text_color(rgb(0xffffff))
                            .px(px(4.))
                            .text_size(px(10.))
                            .line_height(px(14.))
                            .child(g.wins.len().to_string()),
                    )
                } else if g.wins.is_empty() {
                    tile = tile.child(
                        div()
                            .absolute()
                            .bottom(px(2.))
                            .right(px(2.))
                            .size(px(6.))
                            .bg(rgb(p.tray))
                            .rounded_full(),
                    )
                }
                let target = div()
                    .absolute()
                    .left(px(hit_left))
                    .top(px(shift_y - growth * 0.5))
                    .w(px(hit_width))
                    .h(px(slot + growth))
                    .child(tile.when(wave > 0., |el| el.child(self.shape.tile(9. * scale))));
                let btn = ui.click(target, move |d, w, c| {
                    d.bounce = Some((index, std::time::Instant::now()));
                    d.activate(&key, false, w, c)
                });
                let base = div()
                    .relative()
                    .size(px(slot))
                    .flex_none()
                    .child(self.hover_item(btn, g.key.clone(), (0, index), c))
                    .child(
                        canvas(
                            move |b, _, _| center.borrow_mut()[index] = b.center(),
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .inset_0()
                        .size_full(),
                    );
                line = line.child(base);
            }
            icons = icons.child(line)
        }
        let leave = bounds.clone();
        icons
            .on_mouse_move(c.listener(move |d, e: &MouseMoveEvent, w, c| {
                if d.expanded {
                    return;
                }
                if d.lens.aim(
                    &bounds.borrow(),
                    (!d.drag).then_some(e.position),
                    cols,
                    d.cfg.edge == DockEdge::Left,
                ) {
                    d.watch_lens(w, c);
                    c.notify()
                }
            }))
            .on_hover(c.listener(move |d, on: &bool, _, c| {
                if !on && d.lens.aim(&leave.borrow(), None, cols, false) {
                    c.notify()
                }
            }))
    }
    fn saved_tile(
        &self,
        a: &SavedApp,
        index: usize,
        cols: usize,
        ui: &Ui,
        c: &Cx,
    ) -> Stateful<Div> {
        let list = self.cfg.saved_view_mode == "list";
        let large = self.cfg.saved_view_mode == "large";
        let key = exe_match_key(&a.exe_path);
        let count = self.wins.iter().filter(|w| w.match_key == key).count();
        let p = ui.p;
        let dot = rgb(if count > 0 {
            p.running
        } else if self.running.contains(&key) {
            p.tray
        } else {
            p.idle
        });
        let width = (crate::geometry::EXPANDED_W as f32 - 12. - 2. - css::RAIL - 2. * css::INSET
            + css::GRID_GAP)
            / if large { 3. } else { 5. }
            - css::GRID_GAP;
        let mut node = if list {
            row().w_full().px(px(8.)).h(px(32.))
        } else {
            col()
                .flex_none()
                .w(px(width))
                .h(px(if large { 63. } else { 48. }))
                .gap(px(if large { 5. } else { 3. }))
        };
        let (scale, top) = self.wave.sample(1, index, cols);
        let (rise, opacity) = self.stagger(index, 0.016);
        let (dx, dy) = self
            .reorder
            .as_ref()
            .and_then(|(start, map)| {
                let old = *map.get(&a.id)?;
                let t = (start.elapsed().as_secs_f32() / 0.36).min(1.);
                let weight = (1. - t).powi(2) * (1. - 3. * t);
                Some((
                    ((old % cols) as f32 - (index % cols) as f32)
                        * (width + css::GRID_GAP)
                        * weight,
                    ((old / cols) as f32 - (index / cols) as f32)
                        * if list {
                            38.
                        } else if large {
                            69.
                        } else {
                            54.
                        }
                        * weight,
                ))
            })
            .unwrap_or_default();
        node = p
            .glass(node.items_center().justify_center().group("saved"), 8.)
            .top(px(top + rise + dy))
            .left(px(dx))
            .opacity(opacity)
            .child(icon(
                a.icon_data_url.as_deref(),
                &a.name,
                (if list {
                    css::LIST_ICON
                } else if large {
                    css::LARGE_ICON
                } else {
                    css::SMALL_ICON
                }) * scale,
            ))
            .child(
                div()
                    .truncate()
                    .max_w_full()
                    .text_size(px(if list { 12. } else { 10. }))
                    .line_height(px(12.5))
                    .px(px(2.))
                    .when(list, |v| v.flex_1())
                    .child(a.name.clone()),
            )
            .child(
                div()
                    .absolute()
                    .top(px(4.))
                    .left(px(4.))
                    .size(px(5.))
                    .rounded_full()
                    .bg(dot),
            )
            .when(count > 1, |d| {
                d.child(
                    div()
                        .absolute()
                        .right(px(3.))
                        .top(px(1.))
                        .text_size(px(10.))
                        .text_color(p.accent)
                        .child(count.to_string()),
                )
            });
        if list {
            node = node
                .child(muted(a.group.clone()))
                .when(a.auto_launch, |d| d.child(glyph("actions", 11., p.accent)))
        }
        let edit = a.clone();
        let del = a.id.clone();
        let controls = row()
            .absolute()
            .right(px(1.))
            .top(px(1.))
            .gap_0()
            .rounded(px(5.))
            .bg(rgba(0x1e1e24dd))
            .invisible()
            .group_hover("saved", |s| s.visible())
            .child(
                ui.button("✎", false, move |d, _, c| {
                    d.close_popup();
                    d.form = Some(Form::app(edit.clone(), c))
                })
                .size(px(17.))
                .px_0()
                .border_0()
                .text_color(rgb(0xffffff)),
            )
            .child(
                ui.button("×", false, move |d, _, _| {
                    d.cfg.saved_apps.retain(|a| a.id != del);
                    d.save()
                })
                .size(px(17.))
                .px_0()
                .border_0()
                .text_color(rgb(0xff898d)),
            );
        node = node.child(controls);
        let item = a.clone();
        let id = a.id.clone();
        let target = key.clone();
        let tile = ui
            .click(node, move |d, w, c| d.activate(&target, true, w, c))
            .on_mouse_down(
                MouseButton::Right,
                c.listener(move |d, _, _, c| {
                    d.close_popup();
                    d.form = Some(Form::app(item.clone(), c));
                    c.stop_propagation();
                    c.notify()
                }),
            )
            .on_drag(Tile(a.id.clone(), a.name.clone()), |v, _, _, c| {
                c.new(|_| v.clone())
            })
            .on_drop(c.listener(move |d, t: &Tile, _, c| {
                let filter = d.text("find", c).to_lowercase();
                let prior = d
                    .cfg
                    .saved_apps
                    .iter()
                    .filter(|a| {
                        matches_group(a, &d.group)
                            && (!d.search
                                || format!("{} {}", a.name, a.exe_path)
                                    .to_lowercase()
                                    .contains(&filter))
                    })
                    .enumerate()
                    .map(|(i, a)| (a.id.clone(), i))
                    .collect();
                let list = &mut d.cfg.saved_apps;
                if let (Some(from), Some(to)) = (
                    list.iter().position(|v| v.id == t.0),
                    list.iter().position(|v| v.id == id),
                ) {
                    let entry = list.remove(from);
                    list.insert(to, entry);
                    d.reorder = Some((std::time::Instant::now(), prior));
                    d.save();
                    c.notify()
                }
            }));
        self.hover_item(tile, key, (1, index), c)
    }
    fn view_btn(
        &self,
        ui: &Ui,
        view: &'static str,
        label: &'static str,
        saved: bool,
    ) -> Stateful<Div> {
        let p = ui.p;
        let selected = if saved {
            self.cfg.saved_view_mode == view
        } else {
            self.grid == (view == "grid")
        };
        let node = p
            .selection(
                row()
                    .relative()
                    .size(px(20.))
                    .rounded(px(5.))
                    .justify_center()
                    .hover(move |s| s.bg(p.wash)),
                selected,
            )
            .child(glyph(
                view,
                11.,
                if selected {
                    p.accent
                } else {
                    fade(p.dim, 0.64)
                },
            ));
        tip(
            ui.click(node, move |d, _, _| {
                d.list_enter = Some(std::time::Instant::now());
                d.reorder = None;
                if saved {
                    d.cfg.saved_view_mode = view.into();
                    d.save()
                } else {
                    d.grid = view == "grid"
                }
            }),
            label,
        )
    }
    fn group_bar(&self, ui: &Ui, c: &Cx) -> Stateful<Div> {
        let p = ui.p;
        let mut groups = p
            .glass(row().h(px(css::CHIP_H + 6.)).p(px(2.)).gap(px(2.)), 10.)
            .id("groups")
            .overflow_x_scroll()
            .min_w_0()
            .flex_shrink(1.);
        for (value, label) in [
            (Some("__auto_launch__".into()), "".into()),
            (None, "全部".into()),
        ]
        .into_iter()
        .chain(
            self.cfg
                .workspace_groups
                .iter()
                .map(|name| (Some(name.clone()), name.clone())),
        ) {
            let active = value == self.group;
            let ink = if active { p.accent } else { p.dim };
            let mut el = row()
                .h(px(css::CHIP_H))
                .rounded(px(7.))
                .px(px(css::CHIP_PAD))
                .text_color(ink)
                .text_size(px(10.5))
                .font_weight(FontWeight::SEMIBOLD)
                .hover(move |d| d.bg(p.wash));
            el = if label.is_empty() {
                el.child(glyph("actions", 12., ink))
            } else {
                el.child(label.clone())
            };
            let del = value.clone();
            groups = groups.child(
                ui.click(el, move |d, _, _| {
                    d.group = value.clone();
                    d.list_enter = Some(std::time::Instant::now());
                    d.reorder = None
                })
                .when(
                    del.as_deref().is_some_and(|id| id != "__auto_launch__"),
                    |el| {
                        el.on_mouse_down(
                            MouseButton::Right,
                            c.listener(move |d, _, _, c| {
                                c.stop_propagation();
                                d.group = del.clone();
                                d.form = Some(Form::confirm("删除分组"));
                                c.notify()
                            }),
                        )
                    },
                ),
            );
        }
        groups.child(tip(
            ui.click(
                row()
                    .w(px(24.))
                    .justify_center()
                    .text_color(p.dim)
                    .child("＋"),
                |d, _, c| d.form = Some(Form::group(c)),
            ),
            "添加场景分组 · 右键分组删除",
        ))
    }
    pub fn window_page(&self, ui: &Ui, c: &Cx) -> AnyElement {
        let p = ui.p;
        let badge = |n: usize| {
            row()
                .h(px(17.))
                .min_w(px(18.))
                .px(px(5.))
                .justify_center()
                .rounded_full()
                .bg(p.tint)
                .text_size(px(11.))
                .text_color(p.dim)
                .child(n.to_string())
        };
        let title = || {
            row()
                .text_size(px(12.))
                .text_color(p.dim)
                .font_weight(FontWeight::SEMIBOLD)
        };
        let filter = self.text("find", c).to_lowercase();
        let apps: Vec<_> = self
            .cfg
            .saved_apps
            .iter()
            .filter(|a| {
                matches_group(a, &self.group)
                    && (!self.search
                        || format!("{} {}", a.name, a.exe_path)
                            .to_lowercase()
                            .contains(&filter))
            })
            .collect();
        let mini = || {
            row()
                .size(px(22.))
                .rounded(px(6.))
                .justify_center()
                .text_color(p.dim)
                .hover(move |d| d.bg(p.wash))
        };
        let heading = row()
            .h(px(24.))
            .gap(px(5.))
            .child(
                ui.click(
                    title()
                        .child(if self.saved_open { "▾" } else { "▸" })
                        .child("已记忆启动项")
                        .child(badge(apps.len())),
                    |d, _, _| d.saved_open = !d.saved_open,
                ),
            )
            .child(space())
            .child(tip(
                ui.click(mini().child("📐"), |d, _, c| d.layout(false, c)),
                "记住当前分组窗口的位置和尺寸",
            ))
            .child(tip(
                ui.click(mini().child("↺"), |d, _, c| d.layout(true, c)),
                "恢复窗口布局",
            ))
            .child(tip(
                ui.click(
                    row()
                        .w(px(27.))
                        .h(px(23.))
                        .justify_center()
                        .bg(fade(p.accent, 0.77))
                        .rounded_full()
                        .border_1()
                        .border_color(rgba(0xc997ff70))
                        .child(glyph(
                            "btn-launch-all",
                            11.,
                            if p.light { rgb(0xffffff) } else { p.fg },
                        )),
                    |d, _, c| d.launch_all(c),
                ),
                "一键启动当前组",
            ));
        let mut body = col().flex_1().min_h_0().gap_0().child(heading);
        let switches = || p.glass(row().p(px(1.)).gap(px(1.)).h(px(23.)), 7.);
        if self.saved_open {
            let toolbar = row()
                .mt(px(7.))
                .gap(px(6.))
                .w_full()
                .child(self.group_bar(ui, c))
                .child(space())
                .child(
                    switches()
                        .child(self.view_btn(ui, "small", "小图标", true))
                        .child(self.view_btn(ui, "large", "大图标", true))
                        .child(self.view_btn(ui, "list", "列表", true)),
                )
                .child(tip(
                    ui.click(
                        mini().child(glyph("btn-saved-search", 12., p.dim)),
                        |d, w, c| {
                            d.search = !d.search;
                            if d.search {
                                d.inputs["find"].focus_handle(c).focus(w, c)
                            }
                        },
                    ),
                    "搜索启动项",
                ));
            let cols = match self.cfg.saved_view_mode.as_str() {
                "list" => 1,
                "large" => 3,
                _ => 5,
            };
            let mut saved = col()
                .id("saved-grid")
                .overflow_y_scroll()
                .gap(px(6.))
                .mt(px(10.))
                .flex_none()
                .max_h(px(self.cfg.saved_section_height as f32));
            if apps.is_empty() {
                saved = saved.child(ui.empty("选择「添加」收纳桌面窗口"))
            }
            for (row_id, chunk) in apps.chunks(cols).enumerate() {
                saved = saved.child(
                    row().w_full().gap(px(css::GRID_GAP)).children(
                        chunk
                            .iter()
                            .enumerate()
                            .map(|(i, a)| self.saved_tile(a, row_id * cols + i, cols, ui, c)),
                    ),
                )
            }
            body = body
                .child(toolbar)
                .when(self.search, |d| d.child(self.inputs["find"].clone()))
                .child(saved)
                .child(
                    row()
                        .id("divider")
                        .mt(px(16.))
                        .mb(px(10.))
                        .h(px(9.))
                        .justify_center()
                        .cursor(CursorStyle::ResizeUpDown)
                        .child(
                            div()
                                .w(px(34.))
                                .h(px(3.))
                                .rounded_full()
                                .bg(fade(p.dim, 0.35)),
                        )
                        .on_mouse_down(
                            MouseButton::Left,
                            c.listener(|d, e: &MouseDownEvent, w, c| {
                                if e.click_count == 2 {
                                    d.cfg.saved_section_height = 226;
                                    d.save();
                                    c.notify()
                                } else {
                                    d.drag_start("divider", w, c)
                                }
                            }),
                        ),
                );
        } else {
            body = body.child(div().my(px(10.)).h(px(1.)).bg(p.line))
        }
        let groups = self.groups();
        let action = || {
            p.glass(
                row()
                    .h(px(25.))
                    .gap(px(4.))
                    .px(px(8.))
                    .text_size(px(10.8))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.dim),
                12.,
            )
        };
        let head = row()
            .gap(px(5.))
            .h(px(25.))
            .child(title().child("已拾取窗口").child(badge(groups.len())))
            .child(space())
            .child(
                switches()
                    .child(self.view_btn(ui, "list", "完整标题", false))
                    .child(self.view_btn(ui, "grid", "双列视图", false)),
            )
            .child(ui.click(
                action().child(if self.reverse { "Z↓" } else { "A↓" }),
                |d, _, _| d.reverse = !d.reverse,
            ))
            .child(
                ui.click(
                    action()
                        .child(glyph("btn-crosshair", 12., p.dim))
                        .child("拾取"),
                    |d, _, c| d.pick(c),
                ),
            )
            .child(
                ui.click(
                    action()
                        .text_color(p.accent)
                        .border_color(p.rim)
                        .child("＋ 添加"),
                    |d, w, c| d.command("picker", w, c),
                ),
            );
        let mut picked = scroll("picked").gap(px(css::ROW_GAP)).pt(px(11.));
        if groups.is_empty() {
            picked = picked.child(ui.empty("暂无已拾取的运行窗口"))
        }
        let mut index = 0;
        for chunk in groups.chunks(if self.grid { 2 } else { 1 }) {
            let mut line = row().w_full();
            for g in chunk {
                line = line.child(self.picked_row(g, index, ui, c));
                index += 1;
            }
            picked = picked.child(line)
        }
        body.child(head).child(picked).into_any_element()
    }
    fn picked_row(&self, g: &Group, index: usize, ui: &Ui, c: &Cx) -> Stateful<Div> {
        let (rise, opacity) = self.stagger(index, 0.018);
        let (scale, top) = self.wave.sample(2, index, if self.grid { 2 } else { 1 });
        let p = ui.p;
        let n = g.wins.len();
        let tray = n == 0;
        let dot = if tray { p.tray } else { p.running };
        let main = if n == 1 {
            self.wins
                .iter()
                .find(|w| w.hwnd == g.wins[0])
                .map(|w| w.title.clone())
                .unwrap_or_else(|| g.name.clone())
        } else {
            g.name.clone()
        };
        let sub = match n {
            0 => "托盘/后台运行中 · 点击唤醒".into(),
            1 => format!("{} · {}", g.name, if g.saved { "已记忆" } else { "已收纳" }),
            _ => format!("{n} 个窗口 · 点击查看具体窗口"),
        };
        let info = col()
            .flex_1()
            .gap(px(1.))
            .child(
                div()
                    .truncate()
                    .line_height(px(16.))
                    .text_size(px(css::ROW_FONT))
                    .font_weight(FontWeight::MEDIUM)
                    .child(main),
            )
            .child(
                div()
                    .truncate()
                    .line_height(px(13.))
                    .text_size(px(css::ROW_SUB))
                    .text_color(p.muted)
                    .child(sub),
            );
        let mut node = p
            .glass(
                row()
                    .group("picked-row")
                    .top(px(top + rise))
                    .opacity(opacity)
                    .gap(px(9.))
                    .px(px(7.))
                    .min_w_0()
                    .when(self.grid, |s| s.w(relative(0.49)))
                    .when(!self.grid, |s| s.w_full())
                    .h(px(45.)),
                9.,
            )
            .child(
                div()
                    .flex_none()
                    .size(px(7.))
                    .rounded_full()
                    .bg(rgb(dot))
                    .shadow(vec![BoxShadow {
                        inset: false,
                        color: rgba(dot << 8 | 0x79).into(),
                        offset: point(px(0.), px(0.)),
                        blur_radius: px(6.),
                        spread_radius: px(0.),
                    }]),
            )
            .child(icon(g.icon.as_deref(), &g.name, css::ROW_ICON * scale))
            .child(info);
        if n > 1 {
            node = node.child(
                div()
                    .text_size(px(11.))
                    .rounded_full()
                    .bg(p.wash)
                    .px(px(6.))
                    .text_color(p.accent)
                    .child(format!("‹ {n}")),
            )
        }
        let mut controls = row()
            .absolute()
            .right(px(5.))
            .h(px(29.))
            .px(px(4.))
            .gap(px(2.))
            .rounded(px(8.))
            .bg(if p.light {
                rgba(0xfefefeec)
            } else {
                rgba(0x211b1bd9)
            })
            .border_1()
            .border_color(p.line)
            .invisible()
            .group_hover("picked-row", |s| s.visible());
        let ctrl = || {
            row()
                .size(px(22.))
                .justify_center()
                .rounded(px(5.))
                .hover(move |s| s.bg(p.wash))
        };
        if n == 1 {
            let h = g.wins[0];
            controls = controls.child(tip(
                ui.click(
                    ctrl().child(glyph("btn-pin", 13., rgb(0xe37084))),
                    move |d, _, c| {
                        if !d.st.preview {
                            let top = toggle_window_topmost(h);
                            d.notify(if top { "已置顶" } else { "已取消置顶" }, c)
                        }
                    },
                ),
                "切换窗口置顶",
            ))
        }
        let (key, path, remembered) = (g.key.clone(), g.path.clone(), g.saved);
        controls = controls
            .child(tip(
                ui.click(
                    ctrl()
                        .text_color(rgb(0xffc645))
                        .child(if remembered { "★" } else { "☆" }),
                    move |d, _, c| {
                        if !remembered {
                            d.pointer.update(c, |s, c| s.celebrate(0xfbbf24, c));
                        }
                        if remembered {
                            d.cfg
                                .saved_apps
                                .retain(|a| exe_match_key(&a.exe_path) != key)
                        } else {
                            d.remember(&key)
                        }
                        d.save()
                    },
                ),
                if remembered {
                    "取消记忆"
                } else {
                    "加入启动记忆"
                },
            ))
            .child(tip(
                ui.click(ctrl().child("×"), move |d, w, _| {
                    d.close_popup();
                    d.st.release(&path);
                    d.reflow(w)
                }),
                "撤销拾取并放回任务栏",
            ));
        let key = g.key.clone();
        let el = ui.click(node.child(controls), move |d, w, c| {
            d.activate(&key, false, w, c)
        });
        self.hover_item(el, g.key.clone(), (2, index), c)
    }
}
