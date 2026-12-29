use windows::Win32::Foundation::{HANDLE, HGLOBAL, HWND};
use windows::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, SetClipboardData};
use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock};
use windows::Win32::System::Ole::CF_UNICODETEXT;
use windows::core::Result;

use crate::sys;

// [OPE-03]
pub fn global(bytes: &[u8]) -> Result<HGLOBAL> {
    unsafe {
        let g = GlobalAlloc(GMEM_MOVEABLE, bytes.len())?;
        let p = GlobalLock(g).cast::<u8>();
        if !p.is_null() {
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), p, bytes.len());
            let _ = GlobalUnlock(g);
        }
        Ok(g)
    }
}

// [OPE-05]
pub fn copy_text(owner: HWND, t: &str) -> Result<()> {
    let b: Vec<u8> = t.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect();
    unsafe {
        OpenClipboard(Some(owner))?;
        let _ = EmptyClipboard();
        let r = SetClipboardData(CF_UNICODETEXT.0 as u32, Some(HANDLE(global(&b)?.0)));
        let _ = CloseClipboard();
        r.map(|_| ())
    }
}

pub fn read_text(owner: HWND) -> Option<String> {
    unsafe {
        OpenClipboard(Some(owner)).ok()?;
        let t = GetClipboardData(CF_UNICODETEXT.0 as u32).ok().and_then(|h| {
            let g = HGLOBAL(h.0);
            let p = GlobalLock(g).cast::<u16>();
            let s = (!p.is_null()).then(|| sys::wide(std::slice::from_raw_parts(p, GlobalSize(g) / 2)));
            let _ = GlobalUnlock(g);
            s
        });
        let _ = CloseClipboard();
        t
    }
}
