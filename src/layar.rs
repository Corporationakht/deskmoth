//! Tangkap layar utama, kecilkan, jadikan JPEG.
use std::{mem::{size_of, zeroed}, ptr::null_mut};
use windows_sys::Win32::{Graphics::Gdi::*, UI::WindowsAndMessaging::*};

pub fn jpeg(lebar_maks: i32, mutu: u8) -> Result<Vec<u8>, String> {
    unsafe {
        let (w, h) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
        if w <= 0 || h <= 0 { return Err(crate::l("Layar tidak terbaca", "Cannot read the screen").into()); }
        let lw = w.min(lebar_maks); let lh = (h as i64 * lw as i64 / w as i64) as i32;
        let layar = GetDC(null_mut());
        let mem = CreateCompatibleDC(layar);
        let bmp = CreateCompatibleBitmap(layar, lw, lh);
        let lama = SelectObject(mem, bmp as _);
        SetStretchBltMode(mem, HALFTONE);
        let ok = StretchBlt(mem, 0, 0, lw, lh, layar, 0, 0, w, h, SRCCOPY);
        SelectObject(mem, lama);
        let mut bi: BITMAPINFO = zeroed();
        bi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        bi.bmiHeader.biWidth = lw; bi.bmiHeader.biHeight = -lh;
        bi.bmiHeader.biPlanes = 1; bi.bmiHeader.biBitCount = 32;
        let mut px = vec![0u8; (lw * lh * 4) as usize];
        let baris = GetDIBits(mem, bmp, 0, lh as u32, px.as_mut_ptr() as _, &mut bi, DIB_RGB_COLORS);
        DeleteObject(bmp as _); DeleteDC(mem); ReleaseDC(null_mut(), layar);
        if ok == 0 || baris == 0 { return Err(crate::l("Layar gagal ditangkap", "Screen capture failed").into()); }
        let mut keluar = Vec::new();
        jpeg_encoder::Encoder::new(&mut keluar, mutu)
            .encode(&px, lw as u16, lh as u16, jpeg_encoder::ColorType::Bgra).map_err(|e| e.to_string())?;
        Ok(keluar)
    }
}
