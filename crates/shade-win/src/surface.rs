use std::ffi::c_void;

use tiny_skia::Pixmap;
use windows::Win32::Foundation::{COLORREF, HWND, POINT, SIZE};
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION, CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteDC,
    DeleteObject, HBITMAP, HDC, HGDIOBJ, SelectObject,
};
use windows::Win32::UI::WindowsAndMessaging::{ULW_ALPHA, UpdateLayeredWindow};
use windows::core::{Error, Result};

// [SRF-01]
pub struct Surface {
    dc: HDC,
    bmp: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u8,
    w: i32,
    h: i32,
}

impl Surface {
    pub fn new() -> Self {
        Self { dc: unsafe { CreateCompatibleDC(None) }, bmp: HBITMAP::default(), old: HGDIOBJ::default(), bits: std::ptr::null_mut(), w: 0, h: 0 }
    }

    // [SRF-02]
    fn ensure(&mut self, w: i32, h: i32) -> Result<()> {
        if w <= self.w && h <= self.h {
            return Ok(());
        }
        let (w, h) = (w.max(self.w), h.max(self.h));
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits: *mut c_void = std::ptr::null_mut();
        unsafe {
            let bmp = CreateDIBSection(Some(self.dc), &info, DIB_RGB_COLORS, &mut bits, None, 0)?;
            if bits.is_null() {
                return Err(Error::from_thread());
            }
            self.release();
            self.old = SelectObject(self.dc, bmp.into());
            self.bmp = bmp;
        }
        self.bits = bits.cast();
        self.w = w;
        self.h = h;
        Ok(())
    }

    fn release(&mut self) {
        if !self.bmp.is_invalid() {
            unsafe {
                SelectObject(self.dc, self.old);
                let _ = DeleteObject(self.bmp.into());
            }
            self.bmp = HBITMAP::default();
        }
    }

    // [SRF-03]
    pub fn present(&mut self, hwnd: HWND, pix: &Pixmap, at: (i32, i32)) -> Result<()> {
        let (w, h) = (pix.width() as i32, pix.height() as i32);
        self.ensure(w, h)?;
        let line = w as usize * 4;
        let dst = unsafe { std::slice::from_raw_parts_mut(self.bits, (self.w * self.h * 4) as usize) };
        for (y, src) in pix.data().chunks_exact(line).enumerate() {
            let o = y * self.w as usize * 4;
            for (d, s) in dst[o..o + line].as_chunks_mut::<4>().0.iter_mut().zip(src.as_chunks::<4>().0) {
                d.copy_from_slice(&[s[2], s[1], s[0], s[3]]);
            }
        }
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
        let (pos, size, zero) = (POINT { x: at.0, y: at.1 }, SIZE { cx: w, cy: h }, POINT::default());
        unsafe { UpdateLayeredWindow(hwnd, None, Some(&pos), Some(&size), Some(self.dc), Some(&zero), COLORREF(0), Some(&blend), ULW_ALPHA) }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        self.release();
        let _ = unsafe { DeleteDC(self.dc) };
    }
}
