//! Video posters on Windows, from the Shell thumbnailer that File Explorer uses.

/// GDI hands back BGRA; the JPEG encoder wants RGB.
pub(super) fn bgra_to_rgb(bgra: &[u8]) -> Vec<u8> {
    let (pixels, _) = bgra.as_chunks::<4>();
    pixels.iter().flat_map(|&[b, g, r, _]| [r, g, b]).collect()
}

/// `None` when Windows has no thumbnail for the file (for example a missing
/// codec), so the caller can fall back to the placeholder.
#[cfg(windows)]
pub(super) fn render(source: &str, size: u32) -> Option<image::RgbImage> {
    use windows::core::HSTRING;
    use windows::Win32::Foundation::SIZE;
    use windows::Win32::Graphics::Gdi::{
        DeleteObject, GetDC, GetDIBits, GetObjectW, ReleaseDC, BITMAP, BITMAPINFO,
        BITMAPINFOHEADER, DIB_RGB_COLORS,
    };
    use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
    use windows::Win32::UI::Shell::{
        IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_BIGGERSIZEOK,
        SIIGBF_THUMBNAILONLY,
    };

    // The Shell parser rejects forward slashes and the `\\?\` prefix.
    let path = source.replace('/', "\\");
    let path = HSTRING::from(path.strip_prefix(r"\\?\").unwrap_or(&path));
    let side = i32::try_from(size).ok()?;

    // SAFETY: every pointer passed below refers to a live local of the size the
    // call is told about, and the bitmap and screen DC are released once.
    unsafe {
        // Left initialised: these are pooled worker threads, and a thread that
        // already has COM answers with a status that is safe to ignore.
        // Apartment-threaded because `trash` panics on a thread set up otherwise.
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let factory: IShellItemImageFactory = SHCreateItemFromParsingName(&path, None).ok()?;
        let bitmap = factory
            .GetImage(
                SIZE { cx: side, cy: side },
                SIIGBF_BIGGERSIZEOK | SIIGBF_THUMBNAILONLY,
            )
            .ok()?;

        let mut info = BITMAP::default();
        let read = GetObjectW(
            bitmap.into(),
            std::mem::size_of::<BITMAP>() as i32,
            Some((&mut info as *mut BITMAP).cast()),
        );
        let (width, height) = (info.bmWidth, info.bmHeight.abs());
        let mut pixels = vec![0u8; width.max(0) as usize * height as usize * 4];
        let mut header = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                // Negative: rows come out top-down.
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let screen = GetDC(None);
        let lines = if read == 0 || pixels.is_empty() {
            0
        } else {
            GetDIBits(
                screen,
                bitmap,
                0,
                height as u32,
                Some(pixels.as_mut_ptr().cast()),
                &mut header,
                DIB_RGB_COLORS,
            )
        };
        ReleaseDC(None, screen);
        let _ = DeleteObject(bitmap.into());
        if lines != height {
            return None;
        }
        image::RgbImage::from_raw(width as u32, height as u32, bgra_to_rgb(&pixels))
    }
}

#[cfg(test)]
mod tests {
    #[cfg(windows)]
    #[test]
    fn delete_still_works_on_a_thread_that_rendered_a_poster() {
        let file = std::env::temp_dir().join(format!("visto-com-{}.mp4", uuid::Uuid::new_v4()));
        std::fs::write(&file, b"not a video").expect("write temp file");
        let _ = super::render(file.to_str().expect("temp path"), 64);
        trash::delete(&file).expect("delete after rendering");
        assert!(!file.exists());
    }

    #[test]
    fn reorders_bgra_to_rgb() {
        assert_eq!(
            super::bgra_to_rgb(&[1, 2, 3, 255, 4, 5, 6, 0]),
            [3, 2, 1, 6, 5, 4]
        );
    }
}
