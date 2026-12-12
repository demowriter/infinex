//! Native clipping also constrains Windows backdrop effects and pointer input.
//! Build one union from the shell and only the parts of tiles outside it.
use gpui::*;
use std::{cell::RefCell, rc::Rc};
use windows::Win32::{Foundation::HWND, Graphics::Gdi::*};

pub const BLEED: f32 = 32.;
#[derive(Clone, Copy, Debug, PartialEq)]
struct Round(i32, i32, i32, i32, i32);
impl Round {
    fn new(b: Bounds<Pixels>, r: f32, scale: f32) -> Self {
        let unit = |p: Pixels| (f32::from(p) * scale).round() as i32;
        Self(
            unit(b.left()),
            unit(b.top()),
            unit(b.right()),
            unit(b.bottom()),
            (2. * r * scale).round() as i32,
        )
    }
    fn region(self) -> HRGN {
        unsafe { CreateRoundRectRgn(self.0, self.1, self.2 + 1, self.3 + 1, self.4, self.4) }
    }
}
fn install(handle: isize, parts: &[Round]) -> bool {
    let Some(first) = parts.first() else {
        return false;
    };
    unsafe {
        let mask = first.region();
        if mask.is_invalid() {
            return false;
        }
        for part in &parts[1..] {
            let extra = part.region();
            if !extra.is_invalid() {
                CombineRgn(mask, mask, extra, RGN_OR);
                let _ = DeleteObject(HGDIOBJ(extra.0));
            }
        }
        // On success the system owns the union.
        if SetWindowRgn(HWND(handle as _), mask, false) == 0 {
            let _ = DeleteObject(HGDIOBJ(mask.0));
            return false;
        }
    }
    true
}
pub fn popup(handle: isize, w: i32, h: i32, scale: f64) {
    install(handle, &[Round(0, 0, w, h, (30. * scale).round() as i32)]);
}
#[derive(Default, Clone)]
pub struct Shape {
    last: Rc<RefCell<Vec<Round>>>,
    tiles: Rc<RefCell<Vec<Round>>>,
}
impl Shape {
    pub fn tile(&self, r: f32) -> impl IntoElement {
        let tiles = self.tiles.clone();
        canvas(
            move |b, w, _| {
                let shown = b.intersect(&w.content_mask().bounds);
                if shown.size.width > px(0.) && shown.size.height > px(0.) {
                    tiles
                        .borrow_mut()
                        .push(Round::new(shown, r, w.scale_factor()));
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0()
        .size_full()
    }
    pub fn clip(
        &self,
        b: Bounds<Pixels>,
        r: f32,
        slim: bool,
        hint: Option<Bounds<Pixels>>,
    ) -> impl IntoElement {
        let state = self.clone();
        self.tiles.borrow_mut().clear();
        canvas(
            |_, _, _| {},
            move |_, _, w, c| {
                let shell = Round::new(b, r, w.scale_factor());
                let mut parts = vec![shell];
                if let Some(label) = hint {
                    parts.push(Round::new(label, 8., w.scale_factor()))
                }
                if slim {
                    parts.extend(
                        state
                            .tiles
                            .borrow_mut()
                            .drain(..)
                            .filter(|tile| tile.0 < shell.0 || tile.2 > shell.2),
                    );
                }
                if *state.last.borrow() == parts {
                    return;
                }
                *state.last.borrow_mut() = parts.clone();
                let last = state.last.clone();
                let handle = crate::hwnd(w);
                c.foreground_executor()
                    .spawn(async move {
                        if *last.borrow() == parts && !install(handle, &parts) {
                            last.borrow_mut().clear()
                        }
                    })
                    .detach();
            },
        )
        .absolute()
        .inset_0()
        .size_full()
    }
}
#[cfg(test)]
mod tests {
    use super::{CombineRgn, DeleteObject, Round, HGDIOBJ, RGN_OR};
    use windows::Win32::Graphics::Gdi::PtInRegion;
    #[test]
    fn accepts_protruding_icon_but_not_empty_gutter_or_corners() {
        let a = Round(32, 0, 86, 320, 32).region();
        let b = Round(10, 90, 66, 146, 28).region();
        unsafe {
            CombineRgn(a, a, b, RGN_OR);
            let inside = |x, y| PtInRegion(a, x, y).as_bool();
            let result = [
                inside(32, 0),
                inside(15, 20),
                inside(15, 115),
                inside(60, 18),
            ];
            for region in [a, b] {
                let _ = DeleteObject(HGDIOBJ(region.0));
            }
            assert_eq!(result, [false, false, true, true]);
        }
    }
}
