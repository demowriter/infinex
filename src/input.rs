//! Multiline GPUI editor. Windows IME offsets are UTF-16, layout offsets are UTF-8.
use gpui::{prelude::*, *};
use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;

pub struct Edited;
pub struct Submit;
pub struct Input {
    pub value: String,
    hint: String,
    height: f32,
    focus: FocusHandle,
    anchor: usize,
    cursor: usize,
    marked: Option<Range<usize>>,
    dragging: bool,
    layout: Option<TextLayout>,
    scroll: ScrollHandle,
    follow: bool,
    undo: Vec<(String, usize)>,
    redo: Vec<(String, usize)>,
}
impl EventEmitter<Edited> for Input {}
impl EventEmitter<Submit> for Input {}
impl Focusable for Input {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

fn byte_at(text: &str, units: usize) -> usize {
    let mut sum = 0;
    for (i, c) in text.char_indices() {
        if sum >= units {
            return i;
        }
        sum += c.len_utf16();
    }
    text.len()
}
impl Input {
    pub fn new(hint: &str, value: &str, height: f32, cx: &mut App) -> Entity<Self> {
        let hint = hint.to_string();
        let value = value.to_string();
        cx.new(|cx| Self {
            hint,
            height,
            anchor: value.len(),
            cursor: value.len(),
            value,
            focus: cx.focus_handle().tab_stop(true),
            marked: None,
            layout: None,
            scroll: ScrollHandle::new(),
            dragging: false,
            follow: false,
            undo: vec![],
            redo: vec![],
        })
    }
    pub fn set(&mut self, value: String, cx: &mut Context<Self>) {
        self.anchor = value.len();
        self.cursor = self.anchor;
        self.value = value;
        self.layout = None;
        self.marked = None;
        self.undo.clear();
        self.redo.clear();
        self.scroll.set_offset(Point::default());
        cx.notify();
    }
    fn selected(&self) -> Range<usize> {
        self.cursor.min(self.anchor)..self.cursor.max(self.anchor)
    }
    fn units(&self, i: usize) -> usize {
        self.value[..i].encode_utf16().count()
    }
    fn to_units(&self, r: Range<usize>) -> Range<usize> {
        self.units(r.start)..self.units(r.end)
    }
    fn bytes(&self, r: Range<usize>) -> Range<usize> {
        byte_at(&self.value, r.start)..byte_at(&self.value, r.end.max(r.start))
    }
    fn at(&self, p: Point<Pixels>) -> usize {
        let idx = self
            .layout
            .as_ref()
            .map_or(0, |l| l.index_for_position(p).unwrap_or_else(|i| i));
        self.value.floor_char_boundary(idx.min(self.value.len()))
    }
    fn move_to(&mut self, i: usize, keep: bool, w: &Window, cx: &mut Context<Self>) {
        self.cursor = i;
        if !keep {
            self.anchor = i
        }
        self.follow = true;
        w.notify_text_selection_changed(&self.focus);
        cx.notify()
    }
    fn change(&mut self, w: &Window, cx: &mut Context<Self>) {
        self.layout = None;
        self.follow = true;
        w.notify_text_input_changed(&self.focus);
        cx.emit(Edited);
        cx.notify()
    }
    fn edit(&mut self, range: Option<Range<usize>>, text: &str) {
        let r = range
            .map(|r| self.bytes(r))
            .or_else(|| self.marked.clone())
            .unwrap_or_else(|| self.selected());
        if self.marked.is_none() {
            if self.undo.len() >= 32 {
                self.undo.remove(0);
            }
            self.undo.push((self.value.clone(), self.cursor));
            self.redo.clear();
        }
        let mut s = text.replace("\r\n", "\n").replace('\r', "\n");
        if self.height < 45. {
            s = s.replace('\n', " ")
        }
        self.cursor = r.start + s.len();
        self.anchor = self.cursor;
        self.value.replace_range(r.clone(), &s);
        self.marked = Some(r.start..self.cursor);
    }
    fn key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        let k = &e.keystroke;
        let key = k.key.as_str();
        let sel = self.selected();
        let shift = k.modifiers.shift;
        if k.modifiers.control {
            match key {
                "a" => {
                    self.anchor = 0;
                    self.move_to(self.value.len(), true, w, cx)
                }
                "c" | "x" if !sel.is_empty() => {
                    cx.write_to_clipboard(ClipboardItem::new_string(self.value[sel].into()));
                    if key == "x" {
                        self.replace_text_in_range(None, "", w, cx)
                    }
                }
                "v" => {
                    if let Some(clip) = cx.read_from_clipboard() {
                        self.paste(clip, w, cx)
                    }
                }
                "z" | "y" => {
                    let (src, dst) = if key == "z" && !shift {
                        (&mut self.undo, &mut self.redo)
                    } else {
                        (&mut self.redo, &mut self.undo)
                    };
                    if let Some((s, i)) = src.pop() {
                        dst.push((std::mem::replace(&mut self.value, s), self.cursor));
                        self.cursor = i;
                        self.anchor = i;
                        self.marked = None;
                        self.change(w, cx)
                    }
                }
                _ => return,
            }
        } else {
            let i = self.cursor;
            match key {
                "enter" if self.height < 45. => cx.emit(Submit),
                "enter" => self.replace_text_in_range(None, "\n", w, cx),
                "backspace" | "delete" | "left" | "right" => {
                    let left = matches!(key, "backspace" | "left");
                    let j = if left {
                        self.value[..i]
                            .grapheme_indices(true)
                            .next_back()
                            .map_or(0, |x| x.0)
                    } else {
                        i + self.value[i..].graphemes(true).next().map_or(0, str::len)
                    };
                    if matches!(key, "backspace" | "delete") {
                        if sel.is_empty() {
                            self.anchor = j
                        }
                        self.replace_text_in_range(None, "", w, cx)
                    } else {
                        let j = if shift || sel.is_empty() {
                            j
                        } else if left {
                            sel.start
                        } else {
                            sel.end
                        };
                        self.move_to(j, shift, w, cx)
                    }
                }
                "home" => self.move_to(
                    self.value[..i].rfind('\n').map_or(0, |v| v + 1),
                    shift,
                    w,
                    cx,
                ),
                "end" => self.move_to(
                    self.value[i..]
                        .find('\n')
                        .map_or(self.value.len(), |v| i + v),
                    shift,
                    w,
                    cx,
                ),
                "up" | "down" => {
                    if let Some(mut p) = self.layout.as_ref().and_then(|l| l.position_for_index(i))
                    {
                        p.y += if key == "up" { px(-10.) } else { px(30.) };
                        self.move_to(self.at(p), shift, w, cx);
                    }
                }
                _ => return,
            }
        }
        cx.stop_propagation();
        w.prevent_default();
    }
}
impl EntityInputHandler for Input {
    fn text_for_range(
        &mut self,
        r: Range<usize>,
        out: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let b = self.bytes(r);
        *out = Some(self.to_units(b.clone()));
        Some(self.value[b].into())
    }
    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.to_units(self.selected()),
            reversed: self.cursor < self.anchor,
        })
    }
    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.marked.clone().map(|r| self.to_units(r))
    }
    fn unmark_text(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.marked = None;
        w.notify_text_input_changed(&self.focus);
        cx.notify()
    }
    fn replace_text_in_range(
        &mut self,
        r: Option<Range<usize>>,
        s: &str,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.edit(r, s);
        self.marked = None;
        self.change(w, cx);
    }
    fn replace_and_mark_text_in_range(
        &mut self,
        r: Option<Range<usize>>,
        s: &str,
        sel: Option<Range<usize>>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.edit(r, s);
        if let Some(range) = sel {
            let mark = self.marked.as_ref().unwrap();
            let text = &self.value[mark.clone()];
            self.cursor = mark.start + byte_at(text, range.end);
            self.anchor = mark.start + byte_at(text, range.start);
        }
        if s.is_empty() {
            self.marked = None
        }
        self.change(w, cx)
    }
    fn bounds_for_range(
        &mut self,
        r: Range<usize>,
        bounds: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let origin = self
            .layout
            .as_ref()
            .and_then(|l| l.position_for_index(self.bytes(r).start))
            .unwrap_or(bounds.origin);
        Some(Bounds::new(origin, size(px(1.), px(20.))))
    }
    fn character_index_for_point(
        &mut self,
        p: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        Some(self.units(self.at(p)))
    }
}
impl Render for Input {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focused = self.focus.is_focused(w);
        let p = *cx.global::<crate::ui::Palette>();
        let caret = p.accent;
        let empty = self.value.is_empty();
        let text = if empty {
            self.hint.clone()
        } else {
            self.value.clone() + "\u{200b}"
        };
        let mut highlights = Vec::new();
        if !empty && focused {
            let sel = self.marked.clone().unwrap_or_else(|| self.selected());
            if !sel.is_empty() {
                highlights.push((
                    sel,
                    HighlightStyle {
                        background_color: Some(crate::ui::fade(p.accent, 0.35).into()),
                        ..Default::default()
                    },
                ))
            }
        }
        let text = StyledText::new(text).with_highlights(highlights);
        let layout = text.layout().clone();
        let input = cx.entity();
        let focus = self.focus.clone();
        let cursor = self.cursor;
        let follow = std::mem::take(&mut self.follow);
        let scroll = self.scroll.clone();
        div()
            .id("field")
            .w_full()
            .flex_none()
            .h(px(self.height))
            .rounded(px(8.))
            .bg(p.input)
            .border_1()
            .border_color(if focused {
                crate::ui::fade(p.accent, 0.82)
            } else {
                p.line
            })
            .track_focus(&focus)
            .cursor(CursorStyle::IBeam)
            .text_size(px(13.))
            .line_height(px(20.))
            .on_key_down(cx.listener(Self::key))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|s, e: &MouseDownEvent, w, c| {
                    w.focus(&s.focus, c);
                    s.dragging = true;
                    if e.click_count >= 2 {
                        s.anchor = 0;
                        s.move_to(s.value.len(), true, w, c)
                    } else {
                        s.move_to(s.at(e.position), e.modifiers.shift, w, c)
                    }
                }),
            )
            .on_mouse_move(cx.listener(|s, e: &MouseMoveEvent, w, c| {
                if s.dragging {
                    s.move_to(s.at(e.position), true, w, c)
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|s, _, _, _| s.dragging = false),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|s, _, _, _| s.dragging = false),
            )
            .child(
                div()
                    .id("edit-scroll")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&scroll)
                    .px(px(9.))
                    .py(px(6.))
                    .when(empty, |d| d.text_color(p.muted))
                    .child(text)
                    .child(
                        canvas(
                            |_, _, _| (),
                            move |bounds, _, w, cx| {
                                w.handle_input(
                                    &focus,
                                    ElementInputHandler::new(bounds, input.clone()),
                                    cx,
                                );
                                if focus.is_focused(w) {
                                    if let Some(p) = layout.position_for_index(cursor) {
                                        w.paint_quad(fill(
                                            Bounds::new(p, size(px(1.5), px(19.))),
                                            caret,
                                        ));
                                        if follow {
                                            let b = scroll.bounds();
                                            let dy = (b.top() + px(3.) - p.y).max(px(0.))
                                                + (b.bottom() - px(22.) - p.y).min(px(0.));
                                            if dy != px(0.) {
                                                scroll.set_offset(
                                                    scroll.offset() + point(px(0.), dy),
                                                );
                                                w.refresh();
                                            }
                                        }
                                    }
                                }
                                input.update(cx, |s, _| s.layout = Some(layout));
                            },
                        )
                        .absolute()
                        .size_full()
                        .top_0()
                        .left_0(),
                    ),
            )
    }
}
#[cfg(test)]
mod tests {
    use super::byte_at;
    #[test]
    fn utf16_boundaries() {
        let s = "你🦀A";
        assert_eq!([0, 1, 3, 4, 9].map(|i| byte_at(s, i)), [0, 3, 7, 8, 8]);
    }
}
