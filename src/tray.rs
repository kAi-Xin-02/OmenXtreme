use std::{
    ptr::null_mut,
    sync::{OnceLock, mpsc::Sender},
};
use windows_sys::Win32::{
    Foundation::*,
    System::LibraryLoader::GetModuleHandleA,
    UI::{Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
};
#[derive(Clone, Copy)]
pub enum Action {
    Show,
    Cycle,
    Omen,
    Mode(usize),
    Exit,
    NoTray,
    CloseDashboard,
}
static THERMAL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn set_thermal(on: bool) {
    THERMAL.store(on, std::sync::atomic::Ordering::Relaxed);
}
static TX: OnceLock<Sender<Action>> = OnceLock::new();
const CLASS: *const u8 = c"VictusControlRustTray".as_ptr().cast();
pub fn existing() -> bool {
    signal_dashboard(false)
}
pub fn signal_dashboard(close: bool) -> bool {
    unsafe {
        let hwnd = FindWindowA(CLASS, null_mut());
        if hwnd.is_null() {
            return false;
        }
        PostMessageA(hwnd, WM_APP + if close { 4 } else { 2 }, 0, 0) != 0
    }
}
pub fn profile(i: usize) {
    unsafe {
        let h = FindWindowA(CLASS, null_mut());
        if !h.is_null() {
            PostMessageA(h, WM_APP + 5, i, 0);
        }
    }
}
pub fn emit(action: Action) {
    if let Some(tx) = TX.get() {
        let _ = tx.send(action);
    }
}
unsafe extern "system" fn proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            x if x == WM_APP + 5 => crate::osd::show(w),
            WM_HOTKEY => emit(Action::Cycle),
            x if x == WM_APP + 2 => emit(Action::Show),
            x if x == WM_APP + 3 => emit(Action::Omen),
            x if x == WM_APP + 4 => emit(Action::CloseDashboard),
            x if x == WM_APP + 1 && l as u32 == WM_LBUTTONUP => emit(Action::Show),
            x if x == WM_APP + 1 && l as u32 == WM_RBUTTONUP => {
                let menu = CreatePopupMenu();
                for (i, text) in [
                    c"Open Omen Xtreme",
                    c"Eco",
                    c"Balanced",
                    c"Performance",
                    c"Ultra",
                    c"Restore && exit",
                ]
                .iter()
                .enumerate()
                {
                    let disabled = matches!(i, 3 | 4)
                        && (!THERMAL.load(std::sync::atomic::Ordering::Relaxed)
                            || !crate::hp::power().0);
                    AppendMenuA(
                        menu,
                        if disabled {
                            MF_STRING | MF_GRAYED
                        } else {
                            MF_STRING
                        },
                        i + 1,
                        text.as_ptr().cast(),
                    );
                }
                let mut point = std::mem::zeroed();
                GetCursorPos(&mut point);
                SetForegroundWindow(hwnd);
                let id = TrackPopupMenu(
                    menu,
                    TPM_RETURNCMD | TPM_RIGHTBUTTON,
                    point.x,
                    point.y,
                    0,
                    hwnd,
                    null_mut(),
                );
                DestroyMenu(menu);
                match id {
                    1 => emit(Action::Show),
                    2..=5 => emit(Action::Mode(id as usize - 2)),
                    6 => emit(Action::Exit),
                    _ => (),
                }
            }
            _ => return DefWindowProcA(hwnd, msg, w, l),
        }
        0
    }
}
pub fn start(tx: Sender<Action>) {
    let _ = TX.set(tx);
    std::thread::spawn(|| unsafe {
        let module = GetModuleHandleA(null_mut());
        let class = WNDCLASSA {
            lpfnWndProc: Some(proc),
            hInstance: module,
            lpszClassName: CLASS,
            ..std::mem::zeroed()
        };
        RegisterClassA(&class);
        let hwnd = CreateWindowExA(
            0,
            CLASS,
            CLASS,
            0,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            module,
            null_mut(),
        );
        if hwnd.is_null() {
            emit(Action::NoTray);
            return;
        }
        RegisterHotKey(hwnd, 1, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, 0x50);
        let mut icon = NOTIFYICONDATAA {
            cbSize: std::mem::size_of::<NOTIFYICONDATAA>() as u32,
            hWnd: hwnd,
            uID: 1,
            uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
            uCallbackMessage: WM_APP + 1,
            hIcon: LoadIconA(module, 1usize as *const u8),
            ..std::mem::zeroed()
        };
        icon.szTip[..b"Omen Xtreme".len()].copy_from_slice(&b"Omen Xtreme".map(|b| b as i8));
        if Shell_NotifyIconA(NIM_ADD, &icon) == 0 {
            emit(Action::NoTray)
        }
        let mut msg = std::mem::zeroed();
        while GetMessageA(&mut msg, null_mut(), 0, 0) > 0 {
            DispatchMessageA(&msg);
        }
        Shell_NotifyIconA(NIM_DELETE, &icon);
    });
}
pub fn listen_for_omen_key() {
    use std::{
        fs,
        os::windows::process::CommandExt,
        process::Command,
        time::{Duration, Instant},
    };
    use wmi::Variant;

    let log = crate::hp::data("omen-key.txt");
    loop {
        let result = (|| -> anyhow::Result<()> {
            let connection = wmi::WMIConnection::with_namespace_path(r"ROOT\WMI")?;
            let events = connection.exec_notification_query("SELECT * FROM hpqBEvnt")?;
            let _ = fs::write(&log, "Listening for the HP OMEN key");
            let mut last = None::<Instant>;
            for event in events {
                let event = event?;
                let number = |key| match event.get_property(key).ok()? {
                    Variant::UI4(value) => Some(value),
                    Variant::I4(value) => value.try_into().ok(),
                    Variant::UI2(value) => Some(value.into()),
                    _ => None,
                };
                if number("eventId") != Some(29) || number("eventData") != Some(8613) {
                    continue;
                }
                if last.is_some_and(|time| time.elapsed() < Duration::from_secs(1)) {
                    continue;
                }
                last = Some(Instant::now());
                let hwnd = unsafe { FindWindowA(CLASS, null_mut()) };
                if hwnd.is_null() {
                    Command::new(std::env::current_exe()?)
                        .creation_flags(0x08000000)
                        .spawn()?;
                    let _ = fs::write(&log, "OMEN key launched dashboard");
                } else {
                    anyhow::ensure!(
                        unsafe { PostMessageA(hwnd, WM_APP + 3, 0, 0) } != 0,
                        "OMEN key message failed"
                    );
                    let _ = fs::write(&log, "OMEN key signalled dashboard");
                }
            }
            Ok(())
        })();
        let _ = fs::write(&log, format!("Reconnecting HP listener: {result:?}"));
        std::thread::sleep(Duration::from_secs(5));
    }
}
pub fn claim_background() -> bool {
    unsafe {
        let mutex = windows_sys::Win32::System::Threading::CreateMutexA(
            null_mut(),
            0,
            c"Local\\OmenXtremeBackground".as_ptr().cast(),
        );
        !mutex.is_null() && GetLastError() != ERROR_ALREADY_EXISTS
    }
}
