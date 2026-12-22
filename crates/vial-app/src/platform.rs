
#[cfg(windows)]
pub fn system_dark() -> bool {
    winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
        .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize")
        .and_then(|k| k.get_value::<u32, _>("AppsUseLightTheme"))
        .map(|v| v == 0)
        .unwrap_or(true)
}

#[cfg(target_os = "macos")]
pub fn system_dark() -> bool {
    std::process::Command::new("defaults")
        .args(["read", "-g", "AppleInterfaceStyle"])
        .output()
        .map(|o| o.status.success() && String::from_utf8_lossy(&o.stdout).contains("Dark"))
        .unwrap_or(false)
}

#[cfg(all(not(windows), not(target_os = "macos")))]
pub fn system_dark() -> bool {
    std::process::Command::new("gsettings")
        .args(["get", "org.gnome.desktop.interface", "color-scheme"])
        .output()
        .ok()
        .map(|o| !String::from_utf8_lossy(&o.stdout).contains("default") && !String::from_utf8_lossy(&o.stdout).contains("light"))
        .unwrap_or(true)
}

#[cfg(windows)]
pub mod glass {
    pub use rf_glass::{GlassState, LensSpec, attach, set_dark, set_lens, shown, state};
}

#[cfg(not(windows))]
pub mod glass {
    #[derive(PartialEq)]
    pub enum GlassState {
        Running,
        Off,
    }
    #[derive(Clone, Copy)]
    pub struct LensSpec {
        pub key: u64,
        pub rect: [f32; 4],
        pub clip: [f32; 4],
        pub radius: f32,
    }
    pub fn attach(_hwnd: isize, _dark: bool) {}
    pub fn shown(_hwnd: isize) {}
    pub fn set_dark(_hwnd: isize, _dark: bool) {}
    pub fn set_lens(_hwnd: isize, _slot: u8, _spec: Option<LensSpec>, _on: bool) {}
    pub fn state(_hwnd: isize) -> GlassState {
        GlassState::Off
    }
}

pub fn float(hwnd: isize) {
    crate::tray::float(hwnd);
}

#[cfg(windows)]
pub fn overlay_glass(hwnd: isize, dark: bool) {
    if !crate::windows_compat::glass_supported() || std::env::var_os("VIAL_NO_GLASS").is_some() { return; }
    let mut o = rf_glass::GlassOptions::window(dark);
    o.shape = Some([0.0, 0.0, 1.0, 1.0]);
    rf_glass::attach_with(hwnd, o);
}

#[cfg(not(windows))]
pub fn overlay_glass(_: isize, _: bool) {}
