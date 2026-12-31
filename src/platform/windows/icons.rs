//! Extract a program's own icon without starting it or invoking shell extensions.
use std::os::windows::ffi::OsStrExt;
use std::path::{Component, Path, Prefix};
use std::ptr::null_mut;
use windows_sys::Win32::{
    Graphics::Gdi::*,
    Storage::FileSystem::GetDriveTypeW,
    UI::{Shell::ExtractIconExW, WindowsAndMessaging::*},
};

const SIDE: i32 = 32;

pub struct ProgramIcon {
    pub png: Vec<u8>,
    pub needs_light_background: bool,
}

fn local_file(path: &Path, extension: &str) -> Option<()> {
    if !path.is_absolute() || !path.extension()?.eq_ignore_ascii_case(extension) {
        return None;
    }
    let Component::Prefix(prefix) = path.components().next()? else {
        return None;
    };
    let Prefix::Disk(letter) = prefix.kind() else {
        return None;
    };
    let root = [letter as u16, 58, 92, 0];
    // Skip mapped drives, removable disks and network locations.
    if unsafe { GetDriveTypeW(root.as_ptr()) } != 3 {
        return None;
    }
    Some(())
}

pub(super) fn local_executable(path: &Path) -> Option<Vec<u16>> {
    local_file(path, "exe")?;
    Some(path.as_os_str().encode_wide().chain([0]).collect())
}

fn package_icon(path: &Path) -> Option<ProgramIcon> {
    use std::io::{Cursor, Read};
    local_file(path, "png")?;
    let file = std::fs::File::open(path).ok()?;
    let mut png = Vec::new();
    file.take(1_048_577).read_to_end(&mut png).ok()?;
    if png.len() > 1_048_576 {
        return None;
    }
    let reader = png::Decoder::new(Cursor::new(&png)).read_info().ok()?;
    let info = reader.info();
    if info.width > 1024 || info.height > 1024 || info.animation_control.is_some() {
        return None;
    }
    Some(ProgramIcon {
        png,
        needs_light_background: false,
    })
}

pub fn program_icon(path: &Path) -> Option<ProgramIcon> {
    if path.extension()?.eq_ignore_ascii_case("png") {
        return package_icon(path);
    }
    let filename = local_executable(path)?;
    let mut icon = null_mut();
    let count = unsafe { ExtractIconExW(filename.as_ptr(), 0, &mut icon, null_mut(), 1) };
    if count != 1 || icon.is_null() {
        return None;
    }
    let pixels = unsafe { rasterize(icon) };
    unsafe {
        DestroyIcon(icon);
    }
    let pixels = pixels?;
    let mut data = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut data, SIDE as u32, SIDE as u32);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().ok()?;
        writer.write_image_data(&pixels).ok()?;
    }
    Some(ProgramIcon {
        png: data,
        needs_light_background: crate::icon_contrast::needs_light_background(&pixels),
    })
}

/// The HICON remains owned by the caller. Copy the bitmap before deleting the DC.
unsafe fn rasterize(icon: HICON) -> Option<Vec<u8>> {
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: SIDE,
            biHeight: -SIDE,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut pixels = null_mut();
    unsafe {
        let dc = CreateCompatibleDC(null_mut());
        if dc.is_null() {
            return None;
        }
        let bmp = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut pixels, null_mut(), 0);
        if bmp.is_null() {
            DeleteDC(dc);
            return None;
        }
        let old = SelectObject(dc, bmp);
        let ok = DrawIconEx(dc, 0, 0, icon, SIDE, SIDE, 0, null_mut(), DI_NORMAL);
        GdiFlush();
        let data = if ok != 0 && !pixels.is_null() {
            Some(
                std::slice::from_raw_parts(pixels.cast::<u8>(), (SIDE * SIDE * 4) as usize)
                    .to_vec(),
            )
        } else {
            None
        };
        SelectObject(dc, old);
        DeleteObject(bmp);
        DeleteDC(dc);
        let mut rgba = data?;
        let pixels = rgba.as_chunks_mut::<4>().0;
        if pixels.iter().all(|p| p[3] == 0) {
            return None;
        }
        for pixel in pixels {
            pixel.swap(0, 2);
            let alpha = pixel[3] as u32;
            if alpha > 0 && alpha < 255 {
                for channel in &mut pixel[..3] {
                    *channel = ((*channel as u32 * 255 + alpha / 2) / alpha).min(255) as u8;
                }
            }
        }
        Some(rgba)
    }
}
