//! Inline line icons for the Blanket replica, drawn at 64x64 in a neutral gray.

use std::borrow::Cow;

use gpui::{AssetSource, Result, SharedString};

const OPEN: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="0 0 64 64" fill="none" stroke="#8a8a8a" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round">"##;

fn svg(body: &str) -> Vec<u8> {
    let mut out = String::with_capacity(OPEN.len() + body.len() + 6);
    out.push_str(OPEN);
    out.push_str(body);
    out.push_str("</svg>");
    out.into_bytes()
}

pub fn app_icon() -> &'static str {
    r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24"><rect width="24" height="24" rx="4" fill="#ffffff" fill-opacity="0"/><rect x="2" y="2" width="9" height="9" rx="2" fill="#59b8f5"/><rect x="13" y="2" width="9" height="9" rx="2" fill="#2b88d8"/><rect x="2" y="13" width="9" height="9" rx="2" fill="#2b88d8"/><rect x="13" y="13" width="9" height="9" rx="2" fill="#0f5fa8"/></svg>"##
}

pub struct BlanketAssets;

impl AssetSource for BlanketAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let bytes: Option<Vec<u8>> = match path {
            "icons/app.svg" => Some(app_icon().as_bytes().to_vec()),
            "icons/birds.svg" => Some(svg(
                r##"<path d="M6 38c6-10 14-12 21-7 4-8 11-12 20-13-4 5-5 10-6 15 5 1 8 4 9 8-5 5-12 7-20 7-10 0-18-3-24-10z"/><circle cx="38" cy="27" r="1.6" fill="#8a8a8a" stroke="none"/>"##,
            )),
            "icons/boat.svg" => Some(svg(
                r#"<path d="M10 44h44l-8 10H18z"/><path d="M32 12v32"/><path d="M32 17L15 42h17z"/><path d="M37 22l15 20H37z"/>"#,
            )),
            "icons/city.svg" => Some(svg(
                r#"<path d="M12 54V26h14v28M26 54V12h18v42M44 54V30h10v24M6 54h52"/><path d="M18 33h2M22 33h2M18 41h2M22 41h2M31 20h8M31 28h8M31 36h8M31 44h8M48 38h2M48 46h2" stroke-width="2.2"/>"#,
            )),
            "icons/coffee-shop.svg" => Some(svg(
                r#"<path d="M14 24h28v12c0 8-5 13-12 13h-4c-7 0-12-5-12-13z"/><path d="M42 27h4c4 0 6 3 6 6s-2 6-6 6h-4"/><path d="M10 54h40"/><path d="M22 16c-2-3 2-4 0-7M30 16c-2-3 2-4 0-7M38 16c-2-3 2-4 0-7" stroke-width="2.2"/>"#,
            )),
            "icons/fireplace.svg" => Some(svg(
                r#"<path d="M32 8c2 10 14 14 14 28 0 11-7 18-14 18s-14-7-14-18c0-5 3-9 6-12 0 4 2 7 4 8 2-8 1-17 4-24z"/><path d="M32 32c2 5 7 8 7 14 0 5-3 8-7 8s-7-3-7-8c0-6 5-9 7-14z"/>"#,
            )),
            "icons/pink-noise.svg" => Some(svg(
                r#"<path d="M6 34h5l4-12 5 24 5-30 5 26 5-16 5 20 5-10h9"/>"#,
            )),
            "icons/rain.svg" => Some(svg(
                r#"<path d="M18 39h28c6 0 10-4 10-9s-4-9-10-9h-2C42 14 36 10 29 10c-8 0-14 6-15 14-5 1-8 4-8 8s4 7 12 7z"/><path d="M20 45l-3 7M30 45l-3 7M40 45l-3 7"/>"#,
            )),
            "icons/summer-night.svg" => Some(svg(
                r##"<path d="M42 12a18 18 0 1 0 10 30A15 15 0 0 1 42 12z"/><path d="M22 20l1.5 4 4 1.5-4 1.5L22 31l-1.5-4-4-1.5 4-1.5z" fill="#8a8a8a" stroke="none"/>"##,
            )),
            "icons/storm.svg" => Some(svg(
                r#"<path d="M18 37h28c6 0 10-4 10-9s-4-9-10-9h-2C42 12 36 8 29 8c-8 0-14 6-15 14-5 1-8 4-8 8s4 7 12 7z"/><path d="M34 39l-5 9h7l-4 10 12-13h-7l5-6z"/>"#,
            )),
            "icons/stream.svg" => Some(svg(
                r#"<path d="M16 12c10 8 22 8 32 0M10 24c12 8 32 8 44 0M16 38c10 8 22 8 32 0M22 52c6 4 14 4 20 0"/>"#,
            )),
            "icons/train.svg" => Some(svg(
                r#"<path d="M16 14h32a6 6 0 0 1 6 6v22a6 6 0 0 1-6 6H16a6 6 0 0 1-6-6V20a6 6 0 0 1 6-6z"/><path d="M20 22h24v10H20zM22 41h.1M42 41h.1M22 48l-4 8M42 48l4 8" stroke-width="3"/>"#,
            )),
            "icons/waves.svg" => Some(svg(
                r#"<path d="M8 22c6-5 10 5 16 0s10 5 16 0 10 5 16 0M8 32c6-5 10 5 16 0s10 5 16 0 10 5 16 0M8 42c6-5 10 5 16 0s10 5 16 0 10 5 16 0"/>"#,
            )),
            "icons/white-noise.svg" => Some(svg(
                r#"<path d="M12 27v10M18 20v24M24 30v4M30 16v32M36 24v16M42 20v24M48 28v8M54 23v18"/>"#,
            )),
            "icons/wind.svg" => Some(svg(
                r#"<path d="M10 24h28c5 0 8-3 8-7s-3-7-7-7-7 3-7 6M8 34h40c5 0 8 3 8 7s-3 7-7 7-7-3-7-6M14 44h16c4 0 6 2 6 5s-2 5-5 5-5-2-5-4"/>"#,
            )),
            _ => None,
        };
        Ok(bytes.map(Cow::Owned))
    }

    fn list(&self, _path: &str) -> Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}
