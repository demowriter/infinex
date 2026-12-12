use crate::{runtime::ResultOf, services::*, win32::*};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use chrono::{Local, TimeZone, Utc};
use rand::{seq::SliceRandom, Rng};
use std::path::PathBuf;

pub fn encode_png(w: u32, h: u32, rgba: &[u8]) -> ResultOf<Vec<u8>> {
    let mut bytes = vec![];
    let mut encoder = png::Encoder::new(&mut bytes, w, h);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    encoder
        .write_header()
        .map_err(|e| e.to_string())?
        .write_image_data(rgba)
        .map_err(|e| e.to_string())?;
    Ok(bytes)
}
pub fn qr(value: &str) -> ResultOf<String> {
    let code = qrcode::QrCode::new(value.as_bytes()).map_err(|e| e.to_string())?;
    let n = code.width();
    let step = (450 / (n + 8)).max(3);
    let edge = (n + 8) * step;
    let mut pixels = vec![255u8; edge * edge * 4];
    for y in 0..n {
        for x in 0..n {
            if code[(x, y)] == qrcode::Color::Dark {
                for dy in 0..step {
                    for dx in 0..step {
                        let i = 4 * (((y + 4) * step + dy) * edge + (x + 4) * step + dx);
                        pixels[i..i + 3].fill(0)
                    }
                }
            }
        }
    }
    Ok(format!(
        "data:image/png;base64,{}",
        B64.encode(encode_png(edge as _, edge as _, &pixels)?)
    ))
}
pub struct Scan {
    pub thumb: String,
    pub label: String,
    pub items: Vec<String>,
}
pub enum Source {
    Screen,
    Clipboard,
    File(PathBuf),
    History(std::sync::Arc<Vec<u8>>),
}
pub fn scan(source: Source) -> ResultOf<Option<Scan>> {
    let (w, h, rgba) = match source {
        Source::Screen => {
            std::thread::sleep(std::time::Duration::from_millis(110));
            let (x, y) = get_cursor_pos();
            let Some(c) = capture_screen_region_rgba_at_point(x, y)? else {
                return Ok(None);
            };
            c
        }
        Source::History(png) => decode_png_bytes_to_rgba(&png)?,
        Source::File(p) => {
            let image = image::open(p).map_err(|e| e.to_string())?.into_rgba8();
            (image.width(), image.height(), image.into_raw())
        }
        Source::Clipboard => get_clipboard_image_rgba().ok_or("剪贴板里没有图片")?,
    };
    let items = decode_qr_codes_from_rgba(w, h, &rgba);
    Ok(Some(Scan {
        thumb: encode_thumb_png_data_url(w, h, &rgba).unwrap_or_default(),
        label: format!("{} × {}   ·   识别到 {} 个二维码", w, h, items.len()),
        items,
    }))
}

pub fn convert(mode: &str, raw: &str) -> ResultOf<String> {
    use serde_json::{from_str, to_string, to_string_pretty, Value};
    let err = |e: serde_json::Error| e.to_string();
    match mode {
        "escape" => to_string(raw).map_err(err),
        "format" | "minify" | "unescape" => {
            let value = from_str::<Value>(raw).map_err(err)?;
            match (mode, value) {
                ("unescape", Value::String(v)) => Ok(v),
                ("minify", v) => to_string(&v).map_err(err),
                (_, v) => to_string_pretty(&v).map_err(err),
            }
        }
        "base64" => Ok(B64.encode(raw)),
        "unbase64" => String::from_utf8(
            B64.decode(raw.split_whitespace().collect::<String>())
                .map_err(|_| "无效的 Base64")?,
        )
        .map_err(|e| e.to_string()),
        "url" => Ok(urlencoding::encode(raw).into_owned()),
        "unurl" => urlencoding::decode(raw)
            .map(|s| s.into_owned())
            .map_err(|e| e.to_string()),
        "time" => {
            let text = raw.trim();
            let time = if let Ok(n) = text.parse::<f64>() {
                let ms = if n.abs() < 1e11 { n * 1000. } else { n };
                if !ms.is_finite() {
                    return Err("无效的时间戳".into());
                }
                Local.timestamp_millis_opt(ms as i64).single()
            } else if let Ok(d) = chrono::DateTime::parse_from_rfc3339(text) {
                Some(d.with_timezone(&Local))
            } else {
                let value = text.replace('T', " ");
                let dt = chrono::NaiveDateTime::parse_from_str(&value, "%Y-%m-%d %H:%M:%S%.f")
                    .ok()
                    .or_else(|| {
                        chrono::NaiveDateTime::parse_from_str(&value, "%Y-%m-%d %H:%M").ok()
                    })
                    .or_else(|| {
                        chrono::NaiveDate::parse_from_str(&value, "%Y-%m-%d")
                            .ok()?
                            .and_hms_opt(0, 0, 0)
                    });
                dt.and_then(|d| Local.from_local_datetime(&d).single())
            }
            .ok_or("无法识别的时间，请输入时间戳或日期时间")?;
            Ok(format!(
                "本地     {}\nUTC      {}\n秒         {}\n毫秒     {}",
                time.format("%F %T%.3f"),
                time.with_timezone(&Utc).to_rfc3339(),
                time.timestamp(),
                time.timestamp_millis()
            ))
        }
        _ => Err("未知转换".into()),
    }
}
pub fn password() -> String {
    let mut rng = rand::rng();
    let classes: [&[u8]; 4] = [
        b"ABCDEFGHJKLMNPQRSTUVWXYZ",
        b"abcdefghijkmnpqrstuvwxyz",
        b"23456789",
        b"!@#$%&*-_+?",
    ];
    let alphabet = classes.concat();
    let mut bytes = Vec::new();
    for set in classes
        .into_iter()
        .chain(std::iter::repeat_n(alphabet.as_slice(), 12))
    {
        bytes.push(set[rng.random_range(0..set.len())]);
    }
    bytes.shuffle(&mut rng);
    String::from_utf8(bytes).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unicode_roundtrips() {
        for (a, b) in [
            ("base64", "unbase64"),
            ("url", "unurl"),
            ("escape", "unescape"),
        ] {
            let text = "中文 & 👋\n/🔖";
            assert_eq!(convert(b, &convert(a, text).unwrap()).unwrap(), text);
        }
        assert!(convert("format", "[").is_err());
        assert_eq!(convert("minify", r#"{ "a": 1 }"#).unwrap(), r#"{"a":1}"#);
    }
    #[test]
    fn seconds_and_milliseconds() {
        assert_eq!(
            convert("time", "1732512000").unwrap(),
            convert("time", "1732512000000").unwrap()
        );
        assert!(convert("time", "2026-01-02 13:00:00").is_ok());
        assert!(convert("time", "NaN").is_err());
    }
    #[test]
    fn qr_roundtrip() {
        let content = "https://example.org/infinex";
        let raw = B64
            .decode(qr(content).unwrap().split_once(',').unwrap().1)
            .unwrap();
        let scan = scan(Source::History(raw.into())).unwrap().unwrap();
        assert_eq!(scan.items, [content]);
    }
    #[test]
    fn guaranteed_password_classes() {
        for _ in 0..20 {
            let text = password();
            assert_eq!(text.len(), 16);
            assert!(text.chars().any(|c| c.is_ascii_uppercase()));
            assert!(text.chars().any(|c| c.is_ascii_lowercase()));
            assert!(text.chars().any(|c| c.is_ascii_digit()));
            assert!(text.chars().any(|c| !c.is_alphanumeric()));
        }
    }
}
