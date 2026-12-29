//! Colour glyphs such as emoji, drawn once into pictures. Each takes milliseconds on the processor,
//! far too much for a grid of them that is painted again whenever something in it changes.
use crate::gfx::d3d_device;
use crate::painter::{Align, Shared};
use windows::core::*;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows_numerics::{Matrix3x2, Vector2};

/// How many pixels wide and high a picture of `cell` DIPs is at `scale`.
pub fn side(cell: f32, scale: f32) -> u32 {
    (cell * scale).ceil().max(1.0) as u32
}

/// Draw each text into the middle of a square of `cell` DIPs, as premultiplied BGRA, and hand the
/// pictures over `batch` at a time. It has devices of its own, so it can run on any thread.
pub fn stamps<'a>(texts: &[&'a str], size: f32, cell: f32, scale: f32, batch: usize, mut give: impl FnMut(Vec<(&'a str, Vec<u8>)>)) -> Result<()> {
    unsafe {
        let factory: ID2D1Factory1 = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
        let dc = factory.CreateDevice(&d3d_device()?.cast::<IDXGIDevice>()?)?.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
        let shared = Shared::new(&factory)?;
        let format = shared.format(size, 400, Align::Center, false, false)?;
        let n = side(cell, scale);
        let square = D2D_SIZE_U { width: n, height: n };
        let pixel = D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED };
        let mut props = D2D1_BITMAP_PROPERTIES1 { pixelFormat: pixel, dpiX: 96.0, dpiY: 96.0, bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET, ..Default::default() };
        let target = dc.CreateBitmap(square, None, 0, &props)?;
        props.bitmapOptions = D2D1_BITMAP_OPTIONS_CPU_READ | D2D1_BITMAP_OPTIONS_CANNOT_DRAW;
        let read = dc.CreateBitmap(square, None, 0, &props)?;
        dc.SetTarget(&target);
        dc.SetTransform(&Matrix3x2 { M11: scale, M12: 0.0, M21: 0.0, M22: scale, M31: 0.0, M32: 0.0 });
        dc.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
        // Colour glyphs bring their own; a grey is for any part that does not, on light and dark alike.
        let brush = dc.CreateSolidColorBrush(&D2D1_COLOR_F { r: 0.5, g: 0.5, b: 0.5, a: 1.0 }, None)?;
        for some in texts.chunks(batch.max(1)) {
            let mut out = Vec::with_capacity(some.len());
            for &text in some {
                dc.BeginDraw();
                dc.Clear(None);
                let utf: Vec<u16> = text.encode_utf16().collect();
                let layout = shared.dwrite.CreateTextLayout(&utf, &format, cell, cell)?;
                dc.DrawTextLayout(Vector2 { X: 0.0, Y: 0.0 }, &layout, &brush, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT | D2D1_DRAW_TEXT_OPTIONS_CLIP);
                dc.EndDraw(None, None)?;
                read.CopyFromBitmap(None, &target, None)?;
                let m = read.Map(D2D1_MAP_OPTIONS_READ)?;
                let mut bgra = Vec::with_capacity((n * n * 4) as usize);
                for y in 0..n as usize {
                    bgra.extend_from_slice(std::slice::from_raw_parts(m.bits.add(y * m.pitch as usize), n as usize * 4));
                }
                read.Unmap()?;
                out.push((text, bgra));
            }
            give(out);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_text_gets_a_picture_of_its_own() {
        let mut got = vec![];
        stamps(&["\u{1F600}", "A", " "], 26.0, 40.0, 1.25, 2, |v| got.extend(v)).unwrap();
        assert_eq!(got.iter().map(|g| g.0).collect::<Vec<_>>(), ["\u{1F600}", "A", " "]);
        assert!(got.iter().all(|g| g.1.len() == 50 * 50 * 4));
        let drawn = |p: &[u8]| p.chunks(4).any(|c| c[3] > 0);
        assert!(drawn(&got[0].1) && drawn(&got[1].1) && !drawn(&got[2].1));
    }
}
