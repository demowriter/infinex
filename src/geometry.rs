//! Shared logical dimensions of the native dock and the original dock.
use crate::config::AppConfig;
pub(crate) const COLLAPSED_W: f64 = 22.0;
pub(crate) const COLLAPSED_H: f64 = 88.0;
pub(crate) const SLIM_W_1COL: f64 = 62.0;
pub(crate) const SLIM_W_2COL: f64 = 104.0;
pub(crate) const SLIM_W_3COL: f64 = 146.0;
pub(crate) const EXPANDED_W: f64 = 416.0;
pub(crate) const EXPANDED_H: f64 = 640.0;
pub(crate) const FLYOUT_W: f64 = 276.0;

pub(crate) fn slim_logical_width(cols: u8) -> f64 {
    match cols.clamp(1, 3) {
        2 => SLIM_W_2COL,
        3 => SLIM_W_3COL,
        _ => SLIM_W_1COL,
    }
}

pub(crate) fn slim_logical_height(cfg: &AppConfig, slim_count: usize, work_h_logical: f64) -> f64 {
    let max_h = (work_h_logical - 32.0).max(160.0);
    if let Some(custom) = cfg.slim_height {
        return (custom as f64).clamp(116.0, max_h);
    }
    let cols = cfg.slim_cols.clamp(1, 3) as usize;
    let rows = if slim_count == 0 {
        0
    } else {
        (slim_count + cols - 1) / cols
    }
    .min(10);
    let bottom_btns = cfg.slim_quick_actions.len() + 1;
    let bottom_rows = (bottom_btns + cols - 1) / cols;
    (52.0 + (bottom_rows as f64) * 26.0 + (rows as f64) * 42.0).clamp(116.0, max_h)
}
