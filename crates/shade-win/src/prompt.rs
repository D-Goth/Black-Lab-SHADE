use std::cell::RefCell;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::{COLOR_WINDOW, CreateFontIndirectW, DeleteObject, HBRUSH};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{GetDpiForSystem, SystemParametersInfoForDpi};
use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, w};

const OK: usize = 1;
const CANCEL: usize = 2;

thread_local! {
    static ANSWER: RefCell<(HWND, Option<String>, bool)> = const { RefCell::new((HWND(std::ptr::null_mut()), None, false)) };
}

// [PRM-01]
pub fn ask(title: &str, help: &str, value: &str, lines: bool) -> Option<String> {
    show(title, help, value, lines, false)
}

pub fn secret(title: &str, help: &str) -> Option<String> {
    show(title, help, "", false, true)
}

fn show(title: &str, help: &str, value: &str, lines: bool, hide: bool) -> Option<String> {
    unsafe {
        let inst = GetModuleHandleW(None).ok()?;
        let class = WNDCLASSW {
            lpfnWndProc: Some(proc),
            hInstance: inst.into(),
            lpszClassName: w!("ShadeSaisie"),
            hbrBackground: HBRUSH((COLOR_WINDOW.0 + 1) as usize as *mut _),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            ..Default::default()
        };
        RegisterClassW(&class);
        let dpi = GetDpiForSystem().max(96);
        let z = |v: i32| v * dpi as i32 / 96;
        let (w, h) = (z(500), z(if lines { 330 } else { 190 }));
        let (x, y) = ((GetSystemMetrics(SM_CXSCREEN) - w) / 2, (GetSystemMetrics(SM_CYSCREEN) - h) / 2);
        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_CONTROLPARENT,
            w!("ShadeSaisie"),
            &HSTRING::from(title),
            WS_CAPTION | WS_SYSMENU | WS_POPUP,
            x,
            y,
            w,
            h,
            None,
            None,
            Some(inst.into()),
            None,
        )
        .ok()?;
        let mut m = NONCLIENTMETRICSW { cbSize: size_of::<NONCLIENTMETRICSW>() as u32, ..Default::default() };
        let _ = SystemParametersInfoForDpi(SPI_GETNONCLIENTMETRICS.0, m.cbSize, Some((&raw mut m).cast()), 0, dpi);
        let font = CreateFontIndirectW(&m.lfMessageFont);
        let child = |class: PCWSTR, text: &str, ex: WINDOW_EX_STYLE, style: u32, r: [i32; 4], id: usize| {
            let c = CreateWindowExW(
                ex,
                class,
                &HSTRING::from(text),
                WINDOW_STYLE(style) | WS_CHILD | WS_VISIBLE,
                z(r[0]),
                z(r[1]),
                z(r[2]),
                z(r[3]),
                Some(hwnd),
                Some(HMENU(id as *mut _)),
                Some(inst.into()),
                None,
            );
            if let Ok(c) = c {
                SendMessageW(c, WM_SETFONT, Some(WPARAM(font.0 as usize)), Some(LPARAM(1)));
            }
            c
        };
        let extra = if lines { 140 } else { 0 };
        let multi = if lines {
            (ES_MULTILINE | ES_WANTRETURN) as u32 | WS_VSCROLL.0
        } else if hide {
            ES_PASSWORD as u32
        } else {
            0
        };
        let _ = child(w!("STATIC"), help, WINDOW_EX_STYLE(0), 0, [16, 14, 455, 48], 0);
        let edit =
            child(w!("EDIT"), &value.replace('\n', "\r\n"), WS_EX_CLIENTEDGE, WS_TABSTOP.0 | ES_AUTOHSCROLL as u32 | multi, [16, 68, 452, 28 + extra], 0)
                .ok()?;
        let _ = child(w!("BUTTON"), "Enregistrer", WINDOW_EX_STYLE(0), WS_TABSTOP.0 | BS_DEFPUSHBUTTON as u32, [250, 110 + extra, 105, 30], OK);
        let _ = child(w!("BUTTON"), "Annuler", WINDOW_EX_STYLE(0), WS_TABSTOP.0, [363, 110 + extra, 105, 30], CANCEL);
        ANSWER.set((edit, None, false));
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
        let _ = SetFocus(Some(edit));
        let mut msg = MSG::default();
        while !ANSWER.with_borrow(|a| a.2) {
            if !GetMessageW(&mut msg, None, 0, 0).as_bool() {
                PostQuitMessage(0);
                break;
            }
            if !IsDialogMessageW(hwnd, &msg).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        let _ = DestroyWindow(hwnd);
        let _ = DeleteObject(font.into());
        ANSWER.with_borrow_mut(|a| a.1.take()).map(|t| t.replace("\r\n", "\n"))
    }
}

// [PRM-02]
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_COMMAND if w.0 & 0xFFFF == OK => {
            let edit = ANSWER.with_borrow(|a| a.0);
            let mut b = vec![0u16; unsafe { GetWindowTextLengthW(edit) } as usize + 1];
            let n = unsafe { GetWindowTextW(edit, &mut b) } as usize;
            ANSWER.with_borrow_mut(|a| (a.1, a.2) = (Some(String::from_utf16_lossy(&b[..n])), true));
        }
        WM_COMMAND if w.0 & 0xFFFF == CANCEL => ANSWER.with_borrow_mut(|a| a.2 = true),
        WM_CLOSE => ANSWER.with_borrow_mut(|a| a.2 = true),
        _ => return unsafe { DefWindowProcW(h, m, w, l) },
    }
    LRESULT(0)
}
