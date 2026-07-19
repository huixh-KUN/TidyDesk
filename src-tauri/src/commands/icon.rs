use base64::{engine::general_purpose::STANDARD, Engine};
use std::collections::HashMap;
use std::sync::Mutex;
use tauri::State;

pub struct IconCache(pub Mutex<HashMap<String, String>>);

impl Default for IconCache {
    fn default() -> Self {
        IconCache(Mutex::new(HashMap::new()))
    }
}

#[cfg(windows)]
fn extract_icon(path: &str) -> Result<String, String> {
    use image::{ImageBuffer, Rgba};
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::Graphics::Gdi::{
        CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, GetObjectW,
        ReleaseDC, SelectObject, BITMAP, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS,
        HBITMAP, HGDIOBJ,
    };
    use windows::Win32::Storage::FileSystem::FILE_ATTRIBUTE_NORMAL;
    use windows::Win32::UI::Shell::{
        SHGetFileInfoW, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON, SHGFI_USEFILEATTRIBUTES,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        DestroyIcon, DrawIconEx, GetIconInfo, DI_NORMAL, ICONINFO,
    };

    let wide: Vec<u16> = std::path::Path::new(path)
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    let mut sfi = SHFILEINFOW::default();
    let mut flags = SHGFI_ICON | SHGFI_LARGEICON;
    if !std::path::Path::new(path).exists() {
        flags |= SHGFI_USEFILEATTRIBUTES;
    }

    let ok = unsafe {
        SHGetFileInfoW(
            PCWSTR(wide.as_ptr()),
            FILE_ATTRIBUTE_NORMAL,
            Some(&mut sfi),
            std::mem::size_of::<SHFILEINFOW>() as u32,
            flags,
        )
    };
    if ok == 0 || sfi.hIcon.is_invalid() {
        return Err(format!("SHGetFileInfoW failed for {}", path));
    }

    let hicon = sfi.hIcon;
    let png_result: Result<Vec<u8>, String> = unsafe {
        let mut icon_info = ICONINFO::default();
        if GetIconInfo(hicon, &mut icon_info).is_err() {
            let _ = DestroyIcon(hicon);
            return Err("GetIconInfo failed".into());
        }

        let mut bmp = BITMAP::default();
        GetObjectW(
            icon_info.hbmColor.into(),
            std::mem::size_of::<BITMAP>() as i32,
            Some(&mut bmp as *mut _ as *mut _),
        );
        let width = bmp.bmWidth;
        let height = bmp.bmHeight;

        let mut bmi = BITMAPINFO::default();
        bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth = width;
        bmi.bmiHeader.biHeight = -height; // top-down
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = BI_RGB.0;

        let screen_dc = GetDC(None);
        let mem_dc = CreateCompatibleDC(Some(screen_dc));

        let mut bits_ptr: *mut core::ffi::c_void = std::ptr::null_mut();
        let dib_res = CreateDIBSection(
            Some(mem_dc),
            &bmi,
            DIB_RGB_COLORS,
            &mut bits_ptr,
            None,
            0,
        );

        let result: Result<Vec<u8>, String> = match dib_res {
            Ok(dib) => {
                let old = SelectObject(mem_dc, dib.into());
                let draw_ok =
                    DrawIconEx(mem_dc, 0, 0, hicon, width, height, 0, None, DI_NORMAL).is_ok();
                SelectObject(mem_dc, old);

                let r = if draw_ok && !bits_ptr.is_null() {
                    let byte_count = (width * height * 4) as usize;
                    let slice = std::slice::from_raw_parts(bits_ptr as *const u8, byte_count);
                    let mut rgba = Vec::with_capacity(byte_count);
                    for chunk in slice.chunks_exact(4) {
                        // BGRA -> RGBA
                        rgba.push(chunk[2]);
                        rgba.push(chunk[1]);
                        rgba.push(chunk[0]);
                        rgba.push(chunk[3]);
                    }
                    match ImageBuffer::<Rgba<u8>, Vec<u8>>::from_raw(
                        width as u32,
                        height as u32,
                        rgba,
                    ) {
                        Some(img) => {
                            let mut png_bytes: Vec<u8> = Vec::new();
                            let mut cursor = std::io::Cursor::new(&mut png_bytes);
                            match img.write_to(&mut cursor, image::ImageFormat::Png) {
                                Ok(_) => Ok(png_bytes),
                                Err(e) => Err(format!("png encode: {}", e)),
                            }
                        }
                        None => Err("ImageBuffer failed".into()),
                    }
                } else {
                    Err("DrawIconEx failed".into())
                };
                let _ = DeleteObject(HGDIOBJ(dib.0));
                r
            }
            Err(_) => Err("CreateDIBSection failed".into()),
        };

        let _ = DeleteDC(mem_dc);
        ReleaseDC(None, screen_dc);
        let _ = DeleteObject(icon_info.hbmColor.into());
        let _ = DeleteObject(icon_info.hbmMask.into());
        let _ = DestroyIcon(hicon);

        result
    };

    let png = png_result?;
    Ok(format!("data:image/png;base64,{}", STANDARD.encode(&png)))
}

#[cfg(not(windows))]
fn extract_icon(_path: &str) -> Result<String, String> {
    Err("only supported on windows".into())
}

#[tauri::command]
pub async fn get_icon(path: String, cache: State<'_, IconCache>) -> Result<String, String> {
    if path.is_empty() {
        return Err("empty path".into());
    }
    {
        let map = cache.0.lock().unwrap();
        if let Some(v) = map.get(&path) {
            return Ok(v.clone());
        }
    }
    let data_url = extract_icon(&path)?;
    let mut map = cache.0.lock().unwrap();
    map.insert(path.clone(), data_url.clone());
    Ok(data_url)
}