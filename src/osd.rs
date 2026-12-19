use std::ptr::null_mut;
use windows_sys::Win32::{
    Foundation::*, Graphics::Gdi::*, System::LibraryLoader::GetModuleHandleA,
    UI::WindowsAndMessaging::*,
};
const CLASS: *const u8 = c"OmenXtremeProfile".as_ptr().cast();
fn dark_theme() -> bool {
    match std::fs::read_to_string(crate::hp::data("theme.txt")).as_deref() {
        Ok("Dark") => true,
        Ok("Light") => false,
        _ => unsafe {
            use windows_sys::Win32::System::Registry::*;
            let mut value = 1u32;
            let mut size = 4;
            RegGetValueA(
                HKEY_CURRENT_USER,
                c"Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"
                    .as_ptr()
                    .cast(),
                c"AppsUseLightTheme".as_ptr().cast(),
                RRF_RT_REG_DWORD,
                null_mut(),
                (&mut value as *mut u32).cast(),
                &mut size,
            ) == 0
                && value == 0
        },
    }
}

pub fn show(index: usize) {
    if index >= 4 {
        return;
    }
    unsafe {
        let module = GetModuleHandleA(null_mut());
        let class = WNDCLASSA {
            lpfnWndProc: Some(paint),
            hInstance: module,
            lpszClassName: CLASS,
            ..std::mem::zeroed()
        };
        RegisterClassA(&class);
        let mut area: RECT = std::mem::zeroed();
        if SystemParametersInfoA(SPI_GETWORKAREA, 0, (&mut area as *mut RECT).cast(), 0) == 0 {
            return;
        }
        let mut h = FindWindowA(CLASS, null_mut());
        if h.is_null() {
            h = CreateWindowExA(
                WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT | WS_EX_TOPMOST,
                CLASS,
                CLASS,
                WS_POPUP,
                0,
                0,
                312,
                76,
                null_mut(),
                null_mut(),
                module,
                null_mut(),
            );
            if h.is_null() {
                return;
            }
            let region = CreateRoundRectRgn(0, 0, 313, 77, 26, 26);
            if SetWindowRgn(h, region, 0) == 0 {
                DeleteObject(region);
            }
        }
        SetWindowLongPtrA(h, GWLP_USERDATA, index as isize);
        SetWindowPos(
            h,
            HWND_TOPMOST,
            (area.right + area.left - 312) / 2,
            area.bottom - 126,
            312,
            76,
            SWP_SHOWWINDOW | SWP_NOACTIVATE,
        );
        InvalidateRect(h, null_mut(), 0);
        SetTimer(h, 1, 1850, None);
    }
}
unsafe extern "system" fn paint(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_TIMER => {
                DestroyWindow(hwnd);
                0
            }
            WM_NCHITTEST => HTTRANSPARENT as _,
            WM_PAINT => {
                let mut ps: PAINTSTRUCT = std::mem::zeroed();
                let dc = BeginPaint(hwnd, &mut ps);
                let i = (GetWindowLongPtrA(hwnd, GWLP_USERDATA) as usize).min(3);
                let dark = dark_theme();
                let accent = [0x69bb36, 0x346bf4, 0xec872a, 0x4642ec][i];
                let fill = |x, y, right, bottom, color| {
                    let brush = CreateSolidBrush(color);
                    FillRect(
                        dc,
                        &RECT {
                            left: x,
                            top: y,
                            right,
                            bottom,
                        },
                        brush,
                    );
                    DeleteObject(brush);
                };
                fill(0, 0, 312, 76, 0x686763);
                fill(1, 1, 311, 75, if dark { 0x2e2c2b } else { 0xe9edf0 });
                fill(18, 18, 23, 58, accent);
                for j in 0..4 {
                    let x = 231 + j * 16;
                    fill(
                        x,
                        47 - j * 6,
                        x + 10,
                        56,
                        if j <= i as i32 {
                            accent
                        } else if dark {
                            0x535150
                        } else {
                            0xc5c7ca
                        },
                    );
                }
                SetBkMode(dc, TRANSPARENT as i32);
                for (y, size, weight, line) in [
                    (12, 15, 500, "OMEN XTREME   /   PROFILE"),
                    (31, 25, 650, crate::hp::MODES[i]),
                ] {
                    let font = CreateFontA(
                        -size,
                        0,
                        0,
                        0,
                        weight,
                        0,
                        0,
                        0,
                        1,
                        0,
                        0,
                        5,
                        0,
                        c"Segoe UI".as_ptr().cast(),
                    );
                    let old = SelectObject(dc, font);
                    SetTextColor(
                        dc,
                        match (dark, y == 12) {
                            (true, true) => 0xc0c7c9,
                            (true, false) => 0xe9f2f5,
                            (false, true) => 0x565757,
                            (false, false) => 0x18191a,
                        },
                    );
                    TextOutA(dc, 39, y, line.as_ptr(), line.len() as i32);
                    SelectObject(dc, old);
                    DeleteObject(font);
                }
                EndPaint(hwnd, &ps);
                0
            }
            _ => DefWindowProcA(hwnd, msg, w, l),
        }
    }
}
#[test]
fn profile_window() {
    unsafe {
        show(1);
        let h = FindWindowA(CLASS, null_mut());
        assert!(!h.is_null());
        assert_ne!(IsWindowVisible(h), 0);
        assert_ne!(GetForegroundWindow(), h);
        assert_eq!(GetWindowLongPtrA(h, GWLP_USERDATA), 1);
        UpdateWindow(h);
        SendMessageA(h, WM_TIMER, 1, 0);
        assert_eq!(IsWindow(h), 0);
    }
}
