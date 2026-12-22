//! VBE linear framebuffer rendering.
//!
//! Phase 0 only paints a solid boot banner; the bitmap-font dashboard arrives
//! in Phase 2.

use bootloader_api::info::{FrameBuffer, FrameBufferInfo, PixelFormat};

type Rgb = (u8, u8, u8);

const BACKGROUND: Rgb = (0x0B, 0x12, 0x20);
const BANNER: Rgb = (0xF2, 0xA9, 0x00);

/// Paints a solid background and a solid accent banner across the top.
pub fn draw_banner(fb: &mut FrameBuffer) {
    let info = fb.info();
    let buf = fb.buffer_mut();

    fill_rect(buf, &info, 0, 0, info.width, info.height, BACKGROUND);

    let banner_height = (info.height / 5).max(1);
    fill_rect(buf, &info, 0, 0, info.width, banner_height, BANNER);
}

/// Fills an axis-aligned rectangle, clipping against the framebuffer bounds.
fn fill_rect(
    buf: &mut [u8],
    info: &FrameBufferInfo,
    x0: usize,
    y0: usize,
    width: usize,
    height: usize,
    color: Rgb,
) {
    let bpp = info.bytes_per_pixel;
    if bpp == 0 || bpp > 4 || info.stride == 0 {
        return;
    }
    let pixel = encode_pixel(info.pixel_format, (color.0, color.1, color.2));

    let x_end = x0.saturating_add(width).min(info.width);
    let y_end = y0.saturating_add(height).min(info.height);

    for y in y0..y_end {
        let Some(row) = y.checked_mul(info.stride) else {
            continue;
        };
        for x in x0..x_end {
            let Some(offset) = row.checked_add(x).and_then(|index| index.checked_mul(bpp)) else {
                continue;
            };
            let Some(dst) = offset
                .checked_add(bpp)
                .and_then(|end| buf.get_mut(offset..end))
            else {
                continue;
            };
            dst.copy_from_slice(&pixel[..bpp]);
        }
    }
}

/// Encodes a color into the framebuffer's native byte layout.
fn encode_pixel(format: PixelFormat, (r, g, b): Rgb) -> [u8; 4] {
    match format {
        PixelFormat::Rgb => [r, g, b, 0],
        PixelFormat::Bgr => [b, g, r, 0],
        PixelFormat::U8 => [
            // Integer luma approximation (Rec. 601 weights).
            ((u32::from(r) * 77 + u32::from(g) * 150 + u32::from(b) * 29) >> 8) as u8,
            0,
            0,
            0,
        ],
        PixelFormat::Unknown {
            red_position,
            green_position,
            blue_position,
        } => {
            let value = (u32::from(r) << red_position)
                | (u32::from(g) << green_position)
                | (u32::from(b) << blue_position);
            value.to_le_bytes()
        }
        _ => [0; 4],
    }
}
