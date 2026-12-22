#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winreg::RegKey;
use winreg::enums::HKEY_CURRENT_USER;

static PAYLOAD: &[u8] = include_bytes!(env!("VIAL_PAYLOAD_PATH"));
#[path = "../../vial-app/src/icon.rs"]
mod icon;
#[path = "../../vial-app/src/windows_compat.rs"]
mod windows_compat;
const NOTICES: &str = include_str!("../../../THIRD_PARTY_LICENSES.txt");
const VERSION: &str = env!("CARGO_PKG_VERSION");
const UNINSTALL_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Vial";
const W: f32 = 640.0;
const H: f32 = 480.0;

#[derive(Clone, Copy)]
struct Opts {
    desktop: bool,
    launch: bool,
}

#[derive(Default)]
struct Progress {
    frac: f32,
    done: Option<Result<(), String>>,
}
type Shared = Arc<Mutex<Progress>>;

fn set_progress(p: &Shared, frac: f32) {
    if let Ok(mut g) = p.lock() {
        g.frac = frac;
    }
}

const ICON_ICO: &[u8] = include_bytes!("../../../assets/icon.ico");

fn refresh_icons() {
    use std::os::windows::process::CommandExt;
    let _ = std::process::Command::new("ie4uinit.exe").arg("-show").creation_flags(0x0800_0000).spawn();
}

fn default_dir() -> PathBuf {
    dirs::data_local_dir().unwrap_or_else(|| PathBuf::from(r"C:\Users\Public")).join("Programs").join("Vial")
}

fn start_menu_lnk() -> Option<PathBuf> {
    dirs::data_dir().map(|d| d.join(r"Microsoft\Windows\Start Menu\Programs\Vial.lnk"))
}

fn desktop_lnk() -> Option<PathBuf> {
    dirs::desktop_dir().map(|d| d.join("Vial.lnk"))
}

fn shortcut(target: &Path, icon: &Path, lnk: &Path) -> Result<(), String> {
    let mut l = mslnk::ShellLink::new(target).map_err(|e| e.to_string())?;
    l.set_working_dir(target.parent().map(|p| p.display().to_string()));
    l.set_icon_location(Some(icon.display().to_string()));
    l.create_lnk(lnk).map_err(|e| e.to_string())
}

fn stop_app() {
    use std::os::windows::process::CommandExt;
    let _ = std::process::Command::new("taskkill").args(["/F", "/T", "/IM", "vial.exe"]).creation_flags(0x0800_0000).status();
}

fn install(dir: &Path, opts: Opts, system: bool, p: &Shared) -> Result<(), String> {
    set_progress(p, 0.05);
    std::fs::create_dir_all(dir).map_err(|e| format!("Could not create {}: {e}", dir.display()))?;
    let exe = dir.join("vial.exe");
    if system {
        stop_app();
    }

    let mut tries = 0;
    let mut f = loop {
        match std::fs::File::create(&exe) {
            Ok(f) => break f,
            Err(e) if tries >= 40 => return Err(format!("Could not write vial.exe ({e}). Close Vial and try again.")),
            Err(_) => {
                tries += 1;
                std::thread::sleep(Duration::from_millis(250));
            }
        }
    };
    let total = PAYLOAD.len().max(1);
    let mut written = 0;
    for chunk in PAYLOAD.chunks(256 * 1024) {
        f.write_all(chunk).map_err(|e| e.to_string())?;
        written += chunk.len();
        set_progress(p, 0.05 + 0.65 * written as f32 / total as f32);
    }
    drop(f);
    let ico = dir.join("vial.ico");
    std::fs::write(&ico, ICON_ICO).map_err(|e| e.to_string())?;
    std::fs::write(dir.join("THIRD_PARTY_LICENSES.txt"), NOTICES).map_err(|e| e.to_string())?;
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    std::fs::copy(&me, dir.join("uninstall.exe")).map_err(|e| format!("Could not write uninstall.exe: {e}"))?;

    const KEEP: [&str; 4] = ["vial.exe", "vial.ico", "THIRD_PARTY_LICENSES.txt", "uninstall.exe"];
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            if e.path().is_file() && !KEEP.iter().any(|k| e.file_name().eq_ignore_ascii_case(k)) {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
    set_progress(p, 0.8);
    if system {
        if let Some(l) = start_menu_lnk() {
            shortcut(&exe, &ico, &l)?;
        }
        if opts.desktop && let Some(l) = desktop_lnk() {
            shortcut(&exe, &ico, &l)?;
        }
        set_progress(p, 0.9);
        let (key, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(UNINSTALL_KEY).map_err(|e| e.to_string())?;
        let s = |k: &str, v: String| key.set_value(k, &v).map_err(|e| e.to_string());
        s("DisplayName", "Vial".into())?;
        s("DisplayVersion", VERSION.into())?;
        s("Publisher", "Vial".into())?;
        s("DisplayIcon", ico.display().to_string())?;
        s("InstallLocation", dir.display().to_string())?;
        s("UninstallString", format!("\"{}\" --uninstall", dir.join("uninstall.exe").display()))?;
        key.set_value("EstimatedSize", &((PAYLOAD.len() / 1024) as u32)).map_err(|e| e.to_string())?;
        key.set_value("NoModify", &1u32).map_err(|e| e.to_string())?;
        key.set_value("NoRepair", &1u32).map_err(|e| e.to_string())?;
        refresh_icons();
    }
    set_progress(p, 1.0);
    Ok(())
}

static UNINSTALLED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn delete_self(dir: &Path) {
    use std::os::windows::process::CommandExt;

    let cmd = format!("/C ping -n 3 127.0.0.1 >nul & del /f /q \"{0}\\uninstall.exe\" & rmdir \"{0}\"", dir.display());
    let _ = std::process::Command::new("cmd").raw_arg(cmd).creation_flags(0x0800_0000).spawn();
}

fn uninstall(dir: &Path, p: &Shared) -> Result<(), String> {
    set_progress(p, 0.1);
    stop_app();
    match std::fs::remove_file(dir.join("vial.exe")) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(format!("Could not remove vial.exe ({e}). Close Vial and try again.")),
    }
    let _ = std::fs::remove_file(dir.join("THIRD_PARTY_LICENSES.txt"));
    let _ = std::fs::remove_file(dir.join("vial.ico"));
    set_progress(p, 0.5);
    for l in [start_menu_lnk(), desktop_lnk()].into_iter().flatten() {
        let _ = std::fs::remove_file(l);
    }
    let _ = RegKey::predef(HKEY_CURRENT_USER).delete_subkey_all(UNINSTALL_KEY);
    set_progress(p, 0.8);
    UNINSTALLED.store(true, std::sync::atomic::Ordering::SeqCst);
    set_progress(p, 1.0);
    Ok(())
}

#[derive(PartialEq, Clone)]
enum Stage {
    Welcome,
    Working,
    Done,
    Failed(String),
}

struct Setup {
    hwnd: isize,
    dark: bool,
    glass: bool,
    removing: bool,
    dir: PathBuf,
    stage: Stage,
    opts: Opts,
    progress: Shared,
    shown: f32,

    t: f32,

    done_at: f32,
}

const ICONS: &str = "Segoe MDL2 Assets";

fn ease_out(x: f32) -> f32 {
    1.0 - (1.0 - x.clamp(0.0, 1.0)).powi(3)
}

fn a(rgb: u32, alpha: f32) -> Rgba {
    rgba((rgb << 8) | (alpha.clamp(0.0, 1.0) * 255.0).round() as u32)
}

fn system_dark() -> bool {
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize")
        .and_then(|k| k.get_value::<u32, _>("AppsUseLightTheme"))
        .map(|v| v == 0)
        .unwrap_or(true)
}

impl Setup {
    fn start(&mut self, cx: &mut Context<Self>) {
        self.stage = Stage::Working;
        let (p, dir, opts, removing) = (self.progress.clone(), self.dir.clone(), self.opts, self.removing);
        std::thread::spawn(move || {
            let r = if removing { uninstall(&dir, &p) } else { install(&dir, opts, true, &p) };
            if let Ok(mut g) = p.lock() {
                g.done = Some(r);
            }
        });
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_millis(16)).await;
                let Ok(finished) = this.update(cx, |s, cx| {
                    let (target, done) = s.progress.lock().map(|g| (g.frac, g.done.clone())).unwrap_or((1.0, None));
                    s.shown += (target - s.shown) * 0.2;
                    if let Some(r) = done && (target - s.shown).abs() < 0.004 {
                        s.shown = target;
                        s.done_at = s.t;
                        s.stage = match r {
                            Ok(()) => Stage::Done,
                            Err(e) => Stage::Failed(e),
                        };
                    }
                    cx.notify();
                    s.stage != Stage::Working
                }) else {
                    break;
                };
                if finished {
                    break;
                }
            }
        })
        .detach();
    }
}

fn check(on: bool, text: &'static str, dark: bool) -> Div {
    let ink = if dark { 0xFFFFFF } else { 0x000000 };
    div()
        .flex()
        .items_center()
        .gap_3()
        .cursor_pointer()
        .child(
            div()
                .size(px(18.0))
                .rounded(px(5.0))
                .border_1()
                .border_color(a(ink, 0.5))
                .flex()
                .items_center()
                .justify_center()
                .when(on, |d| d.bg(a(ink, 1.0)).border_color(a(ink, 1.0)).child(div().font_family(ICONS).text_size(px(12.0)).text_color(a(if dark { 0x000000 } else { 0xFFFFFF }, 1.0)).child("\u{E73E}"))),
        )
        .child(div().text_sm().text_color(a(ink, 0.85)).child(text))
}

impl Render for Setup {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ink = if self.dark { 0xFFFFFF } else { 0x000000 };
        let paper = if self.dark { 0x000000 } else { 0xFFFFFF };
        self.glass = matches!(rf_glass::state(self.hwnd), rf_glass::GlassState::Running);
        let bg = if self.glass { a(paper, 0.32) } else { rgba(if self.dark { 0x0A0A0BFF } else { 0xF5F5F6FF }) };
        let sf = window.scale_factor();

        let (title, sub, button): (String, String, &str) = match (&self.stage, self.removing) {
            (Stage::Welcome, false) => ("Vial".into(), "Configure your keyboard: keymaps, layers and more.".into(), "Install"),
            (Stage::Welcome, true) => ("Remove Vial".into(), "This deletes the app and its shortcuts. Settings stored on your keyboard are not touched.".into(), "Uninstall"),
            (Stage::Working, false) => ("Installing".into(), "Copying files and setting up shortcuts".into(), "Working"),
            (Stage::Working, true) => ("Removing".into(), "Deleting files and shortcuts".into(), "Working"),
            (Stage::Done, false) => ("Vial is installed".into(), "Find it in the Start Menu.".into(), if self.opts.launch { "Launch" } else { "Finish" }),
            (Stage::Done, true) => ("Vial was removed".into(), "Thanks for using it.".into(), "Close"),
            (Stage::Failed(e), _) => ("Something went wrong".into(), e.clone(), "Retry"),
        };

        let (bx, by, bw, bh) = ((W - 240.0) / 2.0, 380.0, 240.0, 46.0);
        let fade = ease_out((self.t - 1.7) / 0.7);
        let lens = (self.stage != Stage::Working && fade > 0.9).then_some(rf_glass::LensSpec { key: 1, rect: [bx * sf, by * sf, bw * sf, bh * sf], clip: [0.0, 0.0, W * sf, H * sf], radius: bh / 2.0 * sf });
        rf_glass::set_lens(self.hwnd, 0, lens, true);

        let welcome = self.stage == Stage::Welcome;

        let draw = ease_out(self.t / 1.1);
        let sh = ease_out((self.t - 1.5) / 0.9);
        let lerp = |x: f32, y: f32| x + (y - x) * sh;
        let (hx, hy, hs) = (W / 2.0, lerp(H / 2.0, 108.0), lerp(210.0, 84.0));
        let icon_color = rgba(0xFFFFFFFF);
        let float = if sh >= 1.0 { (self.t * 1.6).sin() * 2.5 } else { 0.0 };
        let burst = ((self.t - self.done_at) / 0.9).clamp(0.0, 1.0);
        let done_ok = self.stage == Stage::Done;
        let scan = ((self.t * 0.9).fract() * 2.0 - 1.0).abs();
        let tile = hs * 1.3;
        let hero_layer = div()
            .absolute()
            .size_full()
            .when(!self.dark, |d| d.child(div().absolute().left(px(hx - tile / 2.0)).top(px(hy + float - tile / 2.0)).size(px(tile)).rounded(px(tile * 0.23)).bg(rgba(0x0A0A0BFF)).opacity(draw)))
            .child(canvas(|_, _, _| (), move |_, _, w, _| icon::paint(w, hx, hy + float, hs, icon_color, draw)).absolute().size_full())
            .when(self.stage == Stage::Working && sh >= 1.0, |d| d.child(div().absolute().left(px(hx - 44.0)).w(px(88.0)).top(px(hy - 42.0 + 84.0 * scan)).h(px(2.0)).bg(a(if self.dark { 0xFFFFFF } else { 0x888888 }, 0.8))))
            .when(done_ok && burst < 1.0 && sh >= 1.0, |d| d.child(div().absolute().left(px(hx - (tile + 90.0 * burst) / 2.0)).top(px(hy - (tile + 90.0 * burst) / 2.0)).size(px(tile + 90.0 * burst)).rounded(px(30.0 + 40.0 * burst)).border_2().border_color(a(ink, 1.0 - burst))));
        let working = self.stage == Stage::Working;
        div()
            .size_full()
            .relative()
            .overflow_hidden()
            .bg(bg)
            .child(hero_layer)
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .w_full()
                    .h(px(40.0))
                    .flex()

                    .child(div().flex_1().h_full().window_control_area(WindowControlArea::Drag))
                    .child(
                        div()
                            .id("x")
                            .w(px(46.0))
                            .h(px(40.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .window_control_area(WindowControlArea::Close)
                            .text_lg()
                            .text_color(a(ink, 0.9))
                            .hover(|s| s.bg(rgba(0xE81123FF)))
                            .child("×")
                            .on_click(|_, w, _| w.remove_window()),
                    ),
            )
            .child(
                div()
                    .absolute()
                    .top(px(52.0))
                    .opacity(fade)
                    .left_0()
                    .w_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_3()
                    .child(div().h(px(112.0)))
                    .child(div().text_2xl().font_weight(FontWeight::SEMIBOLD).text_color(a(ink, 0.95)).mt(px(6.0)).child(title))
                    .child(div().w(px(420.0)).text_sm().text_center().text_color(a(ink, 0.6)).child(sub)),
            )
            .when(welcome && !self.removing, |d| {
                d.child(
                    div()
                        .absolute()
                        .top(px(292.0))
                        .opacity(fade)
                        .left(px(W / 2.0 - 130.0))
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(check(self.opts.desktop, "Create a desktop shortcut", self.dark).id("c1").on_click(cx.listener(|s, _, _, cx| {
                            s.opts.desktop = !s.opts.desktop;
                            cx.notify();
                        })))
                        .child(check(self.opts.launch, "Launch Vial when setup finishes", self.dark).id("c2").on_click(cx.listener(|s, _, _, cx| {
                            s.opts.launch = !s.opts.launch;
                            cx.notify();
                        }))),
                )
            })
            .when(working, |d| {
                d.child(
                    div()
                        .absolute()
                        .top(px(298.0))
                        .opacity(fade)
                        .left(px(W / 2.0 - 180.0))
                        .w(px(360.0))
                        .h(px(6.0))
                        .rounded_full()
                        .bg(a(ink, 0.12))
                        .child(div().h_full().w(px(360.0 * self.shown.clamp(0.0, 1.0))).rounded_full().bg(a(ink, 0.95))),
                )
            })
            .child(
                div()
                    .id("go")
                    .opacity(fade)
                    .absolute()
                    .left(px(bx))
                    .top(px(by))
                    .w(px(bw))
                    .h(px(bh))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .cursor_pointer()
                    .border_1()
                    .border_color(a(ink, 0.35))
                    .bg(a(ink, if working { 0.04 } else { 0.10 }))
                    .text_color(a(ink, if working { 0.4 } else { 0.95 }))
                    .font_weight(FontWeight::MEDIUM)
                    .hover(move |s| if working { s } else { s.bg(a(ink, 0.18)) })
                    .child(button)
                    .on_click(cx.listener(|s, _, window, cx| match s.stage.clone() {
                        Stage::Working => {}
                        Stage::Done => {
                            if !s.removing && s.opts.launch {
                                let _ = std::process::Command::new(s.dir.join("vial.exe")).spawn();
                            }
                            window.remove_window();
                        }
                        _ => {
                            s.shown = 0.0;
                            if let Ok(mut g) = s.progress.lock() {
                                *g = Progress::default();
                            }
                            s.start(cx);
                        }
                    })),
            )
            .child(div().absolute().bottom(px(16.0)).px(px(24.0)).text_center().opacity(fade).left_0().w_full().flex().justify_center().text_xs().text_color(a(ink, 0.4)).child(if self.removing {
                format!("Removes {}", self.dir.display())
            } else {
                format!("Installs for your account to {}. No administrator needed.", self.dir.display())
            }))
    }
}

fn main() {

    let removing = std::env::args().any(|x| x == "--uninstall")
        || std::env::current_exe().ok().and_then(|e| e.file_stem().map(|n| n.eq_ignore_ascii_case("uninstall"))).unwrap_or(false);

    let dir = if removing { std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)).unwrap_or_else(default_dir) } else { default_dir() };
    let exit_dir = dir.clone();

    let updating = !removing && std::env::args().any(|x| x == "--update");
    gpui_kit::application().run(move |cx: &mut App| {
        cx.on_window_closed(move |cx, _| {
            if cx.windows().is_empty() {
                if UNINSTALLED.load(std::sync::atomic::Ordering::SeqCst) {
                    delete_self(&exit_dir);
                }
                cx.quit();
            }
        })
        .detach();
        let opts = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, size(px(W), px(H)), cx))),
            window_min_size: Some(size(px(W), px(H))),
            is_resizable: false,
            window_background: if windows_compat::glass_supported() && std::env::var_os("VIAL_NO_GLASS").is_none() { WindowBackgroundAppearance::Transparent } else { WindowBackgroundAppearance::Opaque },
            titlebar: Some(TitlebarOptions { title: Some("Vial Setup".into()), appears_transparent: true, ..Default::default() }),
            ..Default::default()
        };
        let win = cx
            .open_window(opts, move |window, cx| {
                let hwnd = match HasWindowHandle::window_handle(window).map(|h| h.as_raw()) {
                    Ok(RawWindowHandle::Win32(h)) => h.hwnd.get(),
                    _ => 0,
                };
                cx.new(|_| Setup {
                    hwnd,
                    dark: system_dark(),
                    glass: false,
                    removing,
                    dir,
                    stage: Stage::Welcome,
                    opts: Opts { desktop: true, launch: true },
                    progress: Arc::default(),
                    shown: 0.0,
                    t: 0.0,
                    done_at: -10.0,
                                    })
            })
            .expect("open window");
        let glass = windows_compat::glass_supported() && std::env::var_os("VIAL_NO_GLASS").is_none();
        cx.spawn(async move |cx| {
            cx.background_executor().timer(Duration::from_millis(500)).await;
            if glass {
                win.update(cx, |s, _, _| {
                    rf_glass::attach(s.hwnd, s.dark);
                    rf_glass::shown(s.hwnd);
                })
                .ok();
            }
            let mut n = 0u32;
            loop {
                cx.background_executor().timer(Duration::from_millis(16)).await;
                n += 1;
                let alive = win.update(cx, |s, _, cx| {
                    s.t += 0.016 + if n == 1 { 0.5 } else { 0.0 };
                    if updating && n == 100 && s.stage == Stage::Welcome {
                        s.start(cx);
                    }
                    if updating && s.stage == Stage::Done && s.t - s.done_at > 1.5 {
                        let _ = std::process::Command::new(s.dir.join("vial.exe")).spawn();
                        cx.quit();
                    }
                    if n % 60 == 0 {
                        let d = system_dark();
                        if d != s.dark {
                            s.dark = d;
                            if glass {
                                rf_glass::set_dark(s.hwnd, d);
                            }
                        }
                    }
                    cx.notify();
                });
                if alive.is_err() {
                    break;
                }
            }
        })
        .detach();
        cx.activate(true);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[core::prelude::v1::test]
    fn install_writes_payload_and_uninstaller() {
        let dir = std::env::temp_dir().join(format!("vial-inst-test-{}", std::process::id()));
        let p: Shared = Arc::default();
        install(&dir, Opts { desktop: false, launch: false }, false, &p).unwrap();
        assert_eq!(std::fs::metadata(dir.join("vial.exe")).unwrap().len(), PAYLOAD.len() as u64);
        assert!(dir.join("uninstall.exe").exists());
        assert_eq!(p.lock().unwrap().frac, 1.0);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
