use super::super::base64_encode;
use super::shell::parse;
use std::ffi::c_void;
use windows::Win32::Foundation::SIZE;
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, DeleteDC, DeleteObject, GetDIBits, GetObjectW, BITMAP, BITMAPINFO, BITMAPINFOHEADER,
    BI_RGB, DIB_RGB_COLORS, HBITMAP,
};
use windows::Win32::UI::Shell::{IShellItemImageFactory, SIIGBF_ICONONLY};

const ICON_PX: i32 = 64;

pub(super) fn app_icon(path: &str) -> Option<String> {
    let factory: IShellItemImageFactory = parse(path)?;
    let bitmap = unsafe { factory.GetImage(SIZE { cx: ICON_PX, cy: ICON_PX }, SIIGBF_ICONONLY).ok()? };
    let pixels = unsafe { top_down_bgra(bitmap) };
    unsafe {
        let _ = DeleteObject(bitmap.into());
    }
    let (width, height, bgra) = pixels?;
    let png = encode_png(width, height, &straight_rgba(&bgra))?;
    Some(format!("data:image/png;base64,{}", base64_encode(&png)))
}

unsafe fn top_down_bgra(bitmap: HBITMAP) -> Option<(u32, u32, Vec<u8>)> {
    let mut bm = BITMAP::default();
    let read = GetObjectW(bitmap.into(), size_of::<BITMAP>() as i32, Some(&mut bm as *mut BITMAP as *mut c_void));
    if read == 0 || bm.bmWidth <= 0 || bm.bmHeight <= 0 {
        return None;
    }
    let (width, height) = (bm.bmWidth, bm.bmHeight);
    let mut info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            biHeight: -height,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut buf = vec![0u8; width as usize * height as usize * 4];
    let dc = CreateCompatibleDC(None);
    let lines = GetDIBits(dc, bitmap, 0, height as u32, Some(buf.as_mut_ptr().cast()), &mut info, DIB_RGB_COLORS);
    let _ = DeleteDC(dc);
    (lines == height).then_some((width as u32, height as u32, buf))
}

fn straight_rgba(bgra: &[u8]) -> Vec<u8> {
    let (pixels, _) = bgra.as_chunks::<4>();
    let has_alpha = pixels.iter().any(|p| p[3] != 0);
    pixels
        .iter()
        .flat_map(|&[b, g, r, a]| {
            if !has_alpha {
                return [r, g, b, u8::MAX];
            }
            let unmultiply = |c: u8| if a == 0 { 0 } else { (c as u32 * 255 / a as u32).min(255) as u8 };
            [unmultiply(r), unmultiply(g), unmultiply(b), a]
        })
        .collect()
}

fn encode_png(width: u32, height: u32, rgba: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().ok()?;
    writer.write_image_data(rgba).ok()?;
    writer.finish().ok()?;
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn premultiplied_pixels_are_restored() {
        assert_eq!(straight_rgba(&[0, 64, 128, 128]), [255, 127, 0, 128]);
        assert_eq!(straight_rgba(&[10, 20, 30, 0, 0, 0, 0, 255]), [0, 0, 0, 0, 0, 0, 0, 255]);
    }

    #[test]
    fn a_bitmap_without_alpha_is_opaque() {
        assert_eq!(straight_rgba(&[1, 2, 3, 0]), [3, 2, 1, 255]);
    }

    #[test]
    fn a_file_icon_is_a_png_data_url() {
        let icon = app_icon(&std::env::var("SystemRoot").unwrap_or_default()).unwrap();
        assert!(icon.starts_with("data:image/png;base64,iVBOR"));
    }
}
