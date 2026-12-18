
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Show,
    Preferences,
    Update,
    Quit,
}

#[cfg(windows)]
mod imp {
    use super::Action;
    use std::sync::OnceLock;
    use tray_icon::menu::{Menu, MenuEvent, MenuItem, MenuId, PredefinedMenuItem};
    use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateMutexW(attrs: *const core::ffi::c_void, initial: i32, name: *const u16) -> isize;
        fn GetLastError() -> u32;
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn ShowWindow(hwnd: isize, cmd: i32) -> i32;
        fn SetForegroundWindow(hwnd: isize) -> i32;
        fn FindWindowW(class: *const u16, title: *const u16) -> isize;
        fn SetWindowPos(hwnd: isize, after: isize, x: i32, y: i32, w: i32, h: i32, flags: u32) -> i32;
        fn GetWindowLongPtrW(hwnd: isize, index: i32) -> isize;
        fn SetWindowLongPtrW(hwnd: isize, index: i32, value: isize) -> isize;
        fn GetForegroundWindow() -> isize;
        fn CallWindowProcW(prev: isize, hwnd: isize, msg: u32, w: usize, l: isize) -> isize;
    }

    #[link(name = "shell32")]
    unsafe extern "system" {
        fn SHQueryUserNotificationState(state: *mut i32) -> i32;
    }

    #[repr(C)]
    struct Rect {
        l: i32,
        t: i32,
        r: i32,
        b: i32,
    }
    #[repr(C)]
    struct MonitorInfo {
        size: u32,
        monitor: Rect,
        work: Rect,
        flags: u32,
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetWindowRect(hwnd: isize, r: *mut Rect) -> i32;
        fn MonitorFromWindow(hwnd: isize, flags: u32) -> isize;
        fn GetMonitorInfoW(mon: isize, info: *mut MonitorInfo) -> i32;
        fn GetClassNameW(hwnd: isize, buf: *mut u16, max: i32) -> i32;
    }

    fn foreground_fullscreen() -> bool {

        unsafe {
            let fg = GetForegroundWindow();
            if fg == 0 {
                return false;
            }
            let mut name = [0u16; 64];
            let n = GetClassNameW(fg, name.as_mut_ptr(), 64).max(0) as usize;
            let class = String::from_utf16_lossy(&name[..n]);
            if matches!(class.as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd") {
                return false;
            }
            let mut r = Rect { l: 0, t: 0, r: 0, b: 0 };
            let mut mi = MonitorInfo { size: std::mem::size_of::<MonitorInfo>() as u32, monitor: Rect { l: 0, t: 0, r: 0, b: 0 }, work: Rect { l: 0, t: 0, r: 0, b: 0 }, flags: 0 };

            GetWindowRect(fg, &mut r) != 0 && GetMonitorInfoW(MonitorFromWindow(fg, 2), &mut mi) != 0 && r.l <= mi.monitor.l && r.t <= mi.monitor.t && r.r >= mi.monitor.r && r.b >= mi.monitor.b
        }
    }

    pub fn overlay_blocked(main: isize) -> bool {

        unsafe {
            let mut state = 0;

            if SHQueryUserNotificationState(&mut state) == 0 && (3..=4).contains(&state) {
                return true;
            }

            if GetForegroundWindow() == main {
                return true;
            }
        }
        foreground_fullscreen()
    }

    static PREV: OnceLock<std::sync::Mutex<std::collections::HashMap<isize, isize>>> = OnceLock::new();

    unsafe extern "system" fn quiet_proc(hwnd: isize, msg: u32, w: usize, l: isize) -> isize {

        if msg == 0x0120 {
            return 1 << 16;
        }

        if msg == 0x0112 && (w & 0xFFF0) == 0xF100 && l != 0x20 {
            return 0;
        }
        let prev = PREV.get().and_then(|m| m.lock().ok().and_then(|m| m.get(&hwnd).copied())).unwrap_or(0);

        unsafe { CallWindowProcW(prev, hwnd, msg, w, l) }
    }

    pub fn quiet_keys(hwnd: isize) {
        if hwnd == 0 {
            return;
        }

        let prev = unsafe { SetWindowLongPtrW(hwnd, -4, quiet_proc as *const () as isize) };
        if let Ok(mut m) = PREV.get_or_init(Default::default).lock() {
            m.insert(hwnd, prev);
        }
    }

    struct Ids {
        show: MenuId,
        prefs: MenuId,
        update: MenuId,
        quit: MenuId,
    }
    static IDS: OnceLock<Ids> = OnceLock::new();
    thread_local! {
        static TRAY: core::cell::RefCell<Option<TrayIcon>> = const { core::cell::RefCell::new(None) };
    }

    pub fn acquire_single_instance() -> bool {
        let name: Vec<u16> = "Local\\VialRustSingleInstance\0".encode_utf16().collect();
        unsafe {
            let h = CreateMutexW(core::ptr::null(), 0, name.as_ptr());
            if h != 0 && GetLastError() == 183 {
                let title: Vec<u16> = "Vial\0".encode_utf16().collect();
                let hwnd = FindWindowW(core::ptr::null(), title.as_ptr());
                if hwnd != 0 {
                    ShowWindow(hwnd, 9);
                    SetForegroundWindow(hwnd);
                }
                return false;
            }
        }
        true
    }

    pub fn hide(hwnd: isize) {

        unsafe { ShowWindow(hwnd, 0) };
    }

    pub fn show(hwnd: isize) {

        unsafe {
            ShowWindow(hwnd, 9);
            SetForegroundWindow(hwnd);
        }
    }

    pub fn float(hwnd: isize) {

        unsafe { SetWindowPos(hwnd, -1, 0, 0, 0, 0, 0x0001 | 0x0002 | 0x0010) };
    }

    pub fn overlay_style(hwnd: isize) {

        unsafe {
            let cur = GetWindowLongPtrW(hwnd, -20);
            SetWindowLongPtrW(hwnd, -20, cur | 0x20 | 0x80 | 0x0800_0000);
        }
    }

    pub fn show_quiet(hwnd: isize) {

        unsafe {
            ShowWindow(hwnd, 4);

            SetWindowPos(hwnd, -1, 0, 0, 0, 0, 0x0001 | 0x0002 | 0x0010);
        }
    }

    pub fn init() {
        if TRAY.with(|t| t.borrow().is_some()) {
            return;
        }
        let menu = Menu::new();
        let (show, prefs, update, quit) = (MenuItem::new("Show Vial", true, None), MenuItem::new("Preferences", true, None), MenuItem::new("Check for updates", true, None), MenuItem::new("Quit Vial", true, None));
        let _ = menu.append_items(&[&show, &prefs, &update, &PredefinedMenuItem::separator(), &quit]);
        let _ = IDS.set(Ids { show: show.id().clone(), prefs: prefs.id().clone(), update: update.id().clone(), quit: quit.id().clone() });
        let Ok(icon) = Icon::from_resource(1, Some((32, 32))) else { return };
        if let Ok(t) = TrayIconBuilder::new().with_menu(Box::new(menu)).with_menu_on_left_click(false).with_tooltip("Vial").with_icon(icon).build() {
            TRAY.with(|slot| *slot.borrow_mut() = Some(t));
        }
    }

    pub fn shutdown() {
        TRAY.with(|slot| *slot.borrow_mut() = None);
    }

    pub fn poll() -> Option<Action> {
        if let Ok(TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } | TrayIconEvent::DoubleClick { .. }) = TrayIconEvent::receiver().try_recv() {
            return Some(Action::Show);
        }
        let ev = MenuEvent::receiver().try_recv().ok()?;
        let ids = IDS.get()?;
        [(&ids.show, Action::Show), (&ids.prefs, Action::Preferences), (&ids.update, Action::Update), (&ids.quit, Action::Quit)].into_iter().find(|(id, _)| **id == ev.id).map(|(_, a)| a)
    }
}

#[cfg(windows)]
pub use imp::*;

#[cfg(not(windows))]
mod imp {
    use super::Action;
    pub fn hide(_: isize) {}
    pub fn show(_: isize) {}
    pub fn float(_: isize) {}
    pub fn overlay_style(_: isize) {}
    pub fn show_quiet(_: isize) {}
    pub fn quiet_keys(_: isize) {}
    pub fn overlay_blocked(_: isize) -> bool {
        false
    }
    pub fn init() {}
    pub fn shutdown() {}
    pub fn acquire_single_instance() -> bool {
        true
    }
    pub fn poll() -> Option<Action> {
        None
    }
}

#[cfg(not(windows))]
pub use imp::*;
