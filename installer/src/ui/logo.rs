//! Approved Swinger Edition neon artwork and the compatible desktop icon.
use eframe::egui::{self, pos2, vec2, Color32, ColorImage, Rect, TextureHandle, TextureOptions};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Kind { Install, Bar }

const ART: &[u8] = include_bytes!("../../res/logo/swinger-edition.png");

/// The app icon in the sizes the desktop uses (PNG files as they are): the neon cap alone on a
/// transparent background, the small cut up to 48 px.
pub static ICONS: [(usize, &[u8]); 7] = [
    (16, include_bytes!("../../res/logo/icon-16.png")),
    (24, include_bytes!("../../res/logo/icon-24.png")),
    (32, include_bytes!("../../res/logo/icon-32.png")),
    (48, include_bytes!("../../res/logo/icon-48.png")),
    (64, include_bytes!("../../res/logo/icon-64.png")),
    (128, include_bytes!("../../res/logo/icon-128.png")),
    (256, include_bytes!("../../res/logo/icon-256.png")),
];

/// Cache one transparent texture; preserve the artwork aspect ratio at every window/DPI size.
pub fn show(ui: &mut egui::Ui, kind: Kind) -> egui::Response {
    let id = egui::Id::new("swinger-edition-logo");
    let texture = match ui.ctx().data_mut(|d| d.get_temp::<TextureHandle>(id)) {
        Some(t) => t,
        None => {
            let (w, h, rgba) = decode_png(ART).expect("approved logo is bundled");
            let t = ui.ctx().load_texture("swinger-edition-logo",
                ColorImage::from_rgba_unmultiplied([w, h], &rgba), TextureOptions::LINEAR);
            ui.ctx().data_mut(|d| d.insert_temp(id, t.clone()));
            t
        }
    };
    let max_width: f32 = match kind { Kind::Install => 440.0, Kind::Bar => 125.0 };
    let width = max_width.min(ui.available_width().max(1.0));
    let [w, h] = texture.size();
    let (rect, response) = ui.allocate_exact_size(vec2(width, width * h as f32 / w as f32), egui::Sense::hover());
    if ui.is_rect_visible(rect) {
        ui.painter().image(texture.id(), rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    }
    response
}

/// The window's icon (Windows and X11 show it; Wayland takes it from the desktop entry). The
/// 48 px small cut: taskbars show it at 24 to 32 px, where the thicker tubes stay clear.
pub fn window_icon() -> egui::IconData {
    let (w, h, rgba) = decode_png(ICONS[3].1).expect("icon is built with the app");
    egui::IconData { rgba, width: w as u32, height: h as u32 }
}

/// Decodes the PNGs tools/logo/app_assets.sh writes: 8-bit RGB or RGBA, not interlaced.
/// Returns width, height and straight RGBA.
fn decode_png(data: &[u8]) -> Result<(usize, usize, Vec<u8>), String> {
    if data.get(..8) != Some(b"\x89PNG\r\n\x1a\n".as_slice()) {
        return Err("not a PNG".into());
    }
    let (mut pos, mut head, mut idat) = (8, None, Vec::new());
    while pos + 8 <= data.len() {
        let len = u32::from_be_bytes(data[pos..pos + 4].try_into().unwrap()) as usize;
        let kind = &data[pos + 4..pos + 8];
        let body = data.get(pos + 8..pos + 8 + len).ok_or("cut short")?;
        match kind {
            b"IHDR" => {
                let w = u32::from_be_bytes(body[0..4].try_into().unwrap()) as usize;
                let h = u32::from_be_bytes(body[4..8].try_into().unwrap()) as usize;
                let channels = match (body[8], body[9], body[12]) {
                    (8, 2, 0) => 3,
                    (8, 6, 0) => 4,
                    other => return Err(format!("unsupported PNG format {other:?}")),
                };
                head = Some((w, h, channels));
            }
            b"IDAT" => idat.extend_from_slice(body),
            b"IEND" => break,
            _ => {}
        }
        pos += 12 + len;
    }
    let (w, h, ch) = head.ok_or("no header")?;
    let raw = miniz_oxide::inflate::decompress_to_vec_zlib(&idat).map_err(|e| format!("bad image data: {e:?}"))?;
    let stride = w * ch;
    if raw.len() != (stride + 1) * h {
        return Err("wrong image data size".into());
    }
    let mut px = vec![0u8; stride * h];
    for y in 0..h {
        let filter = raw[y * (stride + 1)];
        let line = &raw[y * (stride + 1) + 1..(y + 1) * (stride + 1)];
        for x in 0..stride {
            let a = if x >= ch { px[y * stride + x - ch] } else { 0 };
            let b = if y > 0 { px[(y - 1) * stride + x] } else { 0 };
            let c = if x >= ch && y > 0 { px[(y - 1) * stride + x - ch] } else { 0 };
            let predicted = match filter {
                0 => 0,
                1 => a,
                2 => b,
                3 => ((a as u16 + b as u16) / 2) as u8,
                4 => {
                    let p = a as i16 + b as i16 - c as i16;
                    let (pa, pb, pc) = ((p - a as i16).abs(), (p - b as i16).abs(), (p - c as i16).abs());
                    if pa <= pb && pa <= pc {
                        a
                    } else if pb <= pc {
                        b
                    } else {
                        c
                    }
                }
                f => return Err(format!("unknown PNG filter {f}")),
            };
            px[y * stride + x] = line[x].wrapping_add(predicted);
        }
    }
    if ch == 4 {
        return Ok((w, h, px));
    }
    Ok((w, h, px.chunks(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rc7_logo_decodes_with_transparency_and_correct_aspect() {
        let (w, h, px) = decode_png(ART).unwrap();
        assert_eq!((w, h), (900, 300));
        assert!(px.chunks_exact(4).any(|p| p[3] == 0));
        assert!(px.chunks_exact(4).any(|p| p[3] >= 200));
    }

    #[test]
    fn icons_are_transparent_round_the_edge_and_lit_inside() {
        for (size, png) in ICONS {
            let (w, h, px) = decode_png(png).unwrap();
            assert_eq!((w, h), (size, size));
            // Every edge pixel is fully transparent: no glow is cut off into a square.
            let alpha = |x: usize, y: usize| px[(y * size + x) * 4 + 3];
            for i in 0..size {
                for (x, y) in [(i, 0), (i, size - 1), (0, i), (size - 1, i)] {
                    assert_eq!(alpha(x, y), 0, "icon {size}: edge pixel ({x}, {y})");
                }
            }
            // The tubes are clearly lit (at 16 px they are thinner than a pixel, so not fully solid).
            assert!(px.chunks(4).any(|p| p[3] >= 200), "icon {size}: has lit tube pixels");
        }
    }

    #[test]
    fn decoder_handles_every_filter() {
        // A 2 x 2 RGB image whose rows use filters 1 (sub) and 4 (Paeth), built by hand.
        let rows: Vec<u8> = vec![1, 10, 20, 30, 5, 5, 5, 4, 1, 1, 1, 7, 7, 7];
        let idat = miniz_oxide::deflate::compress_to_vec_zlib(&rows, 6);
        let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
        let mut chunk = |kind: &[u8], body: &[u8]| {
            png.extend_from_slice(&(body.len() as u32).to_be_bytes());
            png.extend_from_slice(kind);
            png.extend_from_slice(body);
            png.extend_from_slice(&[0; 4]); // CRC: not checked
        };
        chunk(b"IHDR", &[0, 0, 0, 2, 0, 0, 0, 2, 8, 2, 0, 0, 0]);
        chunk(b"IDAT", &idat);
        chunk(b"IEND", &[]);
        let (_, _, px) = decode_png(&png).unwrap();
        // Row 0: (10,20,30), (15,25,35). Row 1 Paeth: first pixel predicts from above.
        assert_eq!(&px[..8], &[10, 20, 30, 255, 15, 25, 35, 255]);
        assert_eq!(&px[8..12], &[11, 21, 31, 255]);
    }
}
