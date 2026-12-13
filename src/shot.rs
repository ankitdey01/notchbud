// Screen captures and clipboard images share one preview and send path.
// Only the thumbnail stays in the live chat. Neither image is archived.

use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use image::{
    codecs::bmp::BmpDecoder, codecs::png::PngDecoder, DynamicImage, ImageDecoder, RgbaImage,
};
use std::io::Cursor;
use windows::Win32::Graphics::Gdi::{
    BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDC, GetDIBits,
    ReleaseDC, SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HGDIOBJ,
    SRCCOPY,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetDesktopWindow, GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN,
};

/// Downscaled widths: full (Groq reads detail) and thumb (history +
/// preview display, cheap to push every render).
pub const SHOT_MAX_W: u32 = 768;
pub const SHOT_THUMB_W: u32 = 192;

pub const MAX_CLIP_BYTES: usize = 128 * 1024 * 1024;
const MAX_SIDE: u32 = 16384;

pub enum Source {
    Screen,
    Png(Vec<u8>),
    Dib(Vec<u8>),
}

impl Source {
    pub fn prepare(self) -> Option<(String, String)> {
        let rgba = match self {
            Self::Screen => capture_screen()?,
            Self::Png(bytes) => {
                let mut limits = image::Limits::default();
                limits.max_alloc = Some(MAX_CLIP_BYTES as u64);
                limits.max_image_width = Some(MAX_SIDE);
                limits.max_image_height = Some(MAX_SIDE);
                decode(PngDecoder::with_limits(Cursor::new(bytes), limits).ok()?)?
            }
            // Clipboard DIBs start at the bitmap info header, without the BMP file header.
            Self::Dib(bytes) => {
                decode(BmpDecoder::new_without_file_header(Cursor::new(bytes)).ok()?)?
            }
        };
        encode_shot(rgba)
    }
}

fn decode(decoder: impl ImageDecoder) -> Option<RgbaImage> {
    let (w, h) = decoder.dimensions();
    if !(1..=MAX_SIDE).contains(&w)
        || !(1..=MAX_SIDE).contains(&h)
        || (w * h) as usize > MAX_CLIP_BYTES / 4
        || decoder.total_bytes() > MAX_CLIP_BYTES as u64
    {
        return None;
    }
    Some(DynamicImage::from_decoder(decoder).ok()?.into_rgba8())
}

/// Grab the primary screen as BGRA bytes (top-down). `None` on any
/// failure — the camera button just reports it like any other error.
fn capture_bgra() -> Option<(Vec<u8>, u32, u32)> {
    unsafe {
        let w = GetSystemMetrics(SM_CXSCREEN);
        let h = GetSystemMetrics(SM_CYSCREEN);
        if w <= 0 || h <= 0 {
            return None;
        }
        let desktop = GetDesktopWindow();
        let src_dc = GetDC(Some(desktop));
        if src_dc.is_invalid() {
            return None;
        }
        let dst_dc = CreateCompatibleDC(Some(src_dc));
        if dst_dc.is_invalid() {
            let _ = ReleaseDC(Some(desktop), src_dc);
            return None;
        }
        let bmp = CreateCompatibleBitmap(src_dc, w, h);
        if bmp.is_invalid() {
            let _ = DeleteDC(dst_dc);
            let _ = ReleaseDC(Some(desktop), src_dc);
            return None;
        }
        let old = SelectObject(dst_dc, HGDIOBJ(bmp.0 as *mut _));
        let ok = BitBlt(dst_dc, 0, 0, w, h, Some(src_dc), 0, 0, SRCCOPY).is_ok();
        SelectObject(dst_dc, old);
        let mut out = None;
        if ok {
            let mut bmi = BITMAPINFO::default();
            bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
            bmi.bmiHeader.biWidth = w;
            bmi.bmiHeader.biHeight = -h; // top-down
            bmi.bmiHeader.biPlanes = 1;
            bmi.bmiHeader.biBitCount = 32;
            bmi.bmiHeader.biCompression = BI_RGB.0;
            let mut px = vec![0u8; (w * h * 4) as usize];
            if GetDIBits(
                dst_dc,
                bmp,
                0,
                h as u32,
                Some(px.as_mut_ptr() as *mut _),
                &mut bmi as *mut _,
                DIB_RGB_COLORS,
            ) != 0
            {
                out = Some((px, w as u32, h as u32));
            }
        }
        let _ = DeleteObject(HGDIOBJ(bmp.0 as *mut _));
        let _ = DeleteDC(dst_dc);
        let _ = ReleaseDC(Some(desktop), src_dc);
        out
    }
}

fn capture_screen() -> Option<RgbaImage> {
    let (mut px, w, h) = capture_bgra()?;
    // GDI 32-bit BI_RGB is B,G,R,unused(0): swizzle to R,G,B,opaque for
    // the image crate (Rgba expects R,G,B,A; unused byte is 0, not 255).
    for px in px.as_chunks_mut::<4>().0 {
        px.swap(0, 2);
        px[3] = 255;
    }
    RgbaImage::from_raw(w, h, px)
}

fn encode_shot(rgba: RgbaImage) -> Option<(String, String)> {
    use image::{
        codecs::png::{CompressionType, FilterType as PngFilter, PngEncoder},
        imageops::FilterType,
        ImageEncoder as _,
    };
    // Bound tall snips as well as wide ones. Never upscale small selections.
    let mut full = DynamicImage::ImageRgba8(rgba);
    if full.width() > SHOT_MAX_W || full.height() > 2 * SHOT_MAX_W {
        full = full.resize(SHOT_MAX_W, 2 * SHOT_MAX_W, FilterType::Triangle);
    }
    let encode = |img: DynamicImage| {
        let mut png = Vec::new();
        PngEncoder::new_with_quality(&mut png, CompressionType::Fast, PngFilter::NoFilter)
            .write_image(
                img.as_bytes(),
                img.width(),
                img.height(),
                img.color().into(),
            )
            .ok()?;
        let mut url = String::from("data:image/png;base64,");
        B64.encode_string(png, &mut url);
        Some(url)
    };
    if full.width() <= SHOT_THUMB_W && full.height() <= 2 * SHOT_THUMB_W {
        let url = encode(full)?;
        return Some((url.clone(), url));
    }
    let thumb = full.resize(SHOT_THUMB_W, 2 * SHOT_THUMB_W, FilterType::Triangle);
    Some((encode(full)?, encode(thumb)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pixels(url: &str) -> RgbaImage {
        let bytes = B64
            .decode(url.strip_prefix("data:image/png;base64,").unwrap())
            .unwrap();
        image::load_from_memory(&bytes).unwrap().into_rgba8()
    }

    #[test]
    fn clipboard_dib_handles_row_padding_orientation_and_unused_alpha() {
        for (height, depth, data) in [
            (2i32, 24u16, [255, 0, 0, 0, 0, 0, 255, 0]),
            (-2, 32, [0, 0, 255, 0, 255, 0, 0, 0]),
        ] {
            let mut dib = vec![0; 40];
            dib[0] = 40;
            dib[4] = 1;
            dib[8..12].copy_from_slice(&height.to_le_bytes());
            dib[12] = 1;
            dib[14..16].copy_from_slice(&depth.to_le_bytes());
            dib.extend(data);
            let (full, thumb) = Source::Dib(dib).prepare().unwrap();
            assert_eq!(full, thumb);
            assert_eq!(pixels(&full).as_raw(), &[255, 0, 0, 255, 0, 0, 255, 255]);
        }
    }

    #[test]
    fn clipboard_png_bounds_both_urls_without_upscaling() {
        for (w, h, size, preview) in [
            (1024, 64, (768, 48), (192, 12)),
            (32, 2048, (24, 1536), (6, 384)),
            (20, 10, (20, 10), (20, 10)),
        ] {
            let mut png = Cursor::new(Vec::new());
            RgbaImage::new(w, h)
                .write_to(&mut png, image::ImageFormat::Png)
                .unwrap();
            let (full, thumb) = Source::Png(png.into_inner()).prepare().unwrap();
            assert_eq!(pixels(&full).dimensions(), size);
            assert_eq!(pixels(&thumb).dimensions(), preview);
        }
    }

    #[test]
    fn invalid_clipboard_images_fail_without_capturing_the_desktop() {
        assert!(Source::Png(vec![1, 2, 3]).prepare().is_none());
        assert!(Source::Dib(vec![40, 0, 0, 0]).prepare().is_none());
        let mut png = Cursor::new(Vec::new());
        RgbaImage::new(MAX_SIDE + 1, 1)
            .write_to(&mut png, image::ImageFormat::Png)
            .unwrap();
        assert!(Source::Png(png.into_inner()).prepare().is_none());
    }
}
