#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod battery_ui;
mod battery_widget;
mod glyph;
#[cfg(test)]
mod keychron_preview;
mod keychron_ui;
mod icon;
mod keypeek;
mod keystate;
mod platform;
mod windows_compat;
mod layout;
mod picker_layout;
mod prefs;
mod via;
mod presets;
mod settings;
mod pages;
mod pdf;
mod scene;
mod tester;
mod toolbox;
mod tray;
mod tutorial;
mod updater;
mod theme;
mod ui;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
#[cfg(windows)]
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use scene::{Cam, Ctx, Face, KeyRef, Label, Pt};
use theme::Theme;
use ui::{chip, ic, icon, tap};
use platform::{glass, system_dark};
use prefs::UpdateState;
use settings::{Settings, ThemeMode};
use tester::{TesterMode, TesterState};
use toolbox::ToolboxState;
use vial_core::{DeviceInfo, Extras, Key, Keyboard, LayoutLabel, MacroAction, Placed, Snapshot, Target, keycodes};

const TITLEBAR: f32 = 44.0;

const LIME: u32 = 0xA3FF12;
#[cfg(test)]
static UI_PREVIEW: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[derive(PartialEq, Clone, Copy)]
enum Mode {
    Flat,
    Orbit,
}

#[derive(PartialEq, Clone, Copy)]
pub enum Page {
    Keymap,
    Macros,
    TapDance,
    Combos,
    Overrides,
    AltRepeat,
    Settings,
    Lighting,
    Tester,
    Battery,
    Toolbox,
    Prefs,
}

impl Page {
    const ALL: [Page; 12] = [Page::Keymap, Page::Macros, Page::TapDance, Page::Combos, Page::Overrides, Page::AltRepeat, Page::Settings, Page::Lighting, Page::Tester, Page::Battery, Page::Toolbox, Page::Prefs];
    fn name(self) -> &'static str {
        match self {
            Page::Keymap => "Keymap",
            Page::Macros => "Macros",
            Page::TapDance => "Tap Dance",
            Page::Combos => "Combos",
            Page::Overrides => "Key Overrides",
            Page::AltRepeat => "Alt Repeat",
            Page::Settings => "QMK Settings",
            Page::Lighting => "Lighting",
            Page::Tester => "Tester",
            Page::Battery => "Battery",
            Page::Toolbox => "QMK Toolbox",
            Page::Prefs => "Preferences",
        }
    }
    fn icon(self) -> &'static str {
        match self {
            Page::Keymap => ic::KEYBOARD,
            Page::Macros => ic::PLAY,
            Page::TapDance => ic::SWITCH,
            Page::Combos => ic::COPY,
            Page::Overrides => ic::SYNC,
            Page::AltRepeat => ic::BACK,
            Page::Settings => ic::SETTINGS,
            Page::Lighting => ic::BRIGHT,
            Page::Tester => ic::DIAG,
            Page::Battery => ic::BATTERY,
            Page::Toolbox => ic::SAVE,
            Page::Prefs => ic::THEME,
        }
    }

    fn picks_keys(self) -> bool {
        matches!(self, Page::Keymap | Page::Macros | Page::TapDance | Page::Combos | Page::Overrides | Page::AltRepeat)
    }
}


#[derive(PartialEq, Clone, Copy, Debug)]
pub enum Slot {
    Key,
    Td(usize, u8),
    Combo(usize, u8),
    Ko(usize, u8),
    Ar(usize, u8),

    Macro(usize, usize, usize),
    KeychronDks(usize),
    KeychronSnap(usize),
}


#[derive(PartialEq, Clone, Copy)]
pub enum Kind {
    Info,
    Ok,
    Warn,
    Err,
}


#[derive(Clone, Copy, PartialEq, Default)]
pub struct Wrap {

    pub mods: u8,
    pub right: bool,
    pub mode: WrapMode,
    pub layer: u8,
}

#[derive(Clone, Copy, PartialEq, Default)]
pub enum WrapMode {
    #[default]
    Plain,

    Combo,

    ModTap,

    LayerTap,
}

pub struct UnlockUi {

    pub hidden: bool,
    pub counter: u8,
    pub max: u8,
    pub keys: Vec<(u8, u8)>,
}


pub struct View {
    pub name: String,
    pub keys: Vec<Key>,
    pub placed: Vec<Placed>,
    pub snap: Snapshot,
    pub layers: usize,
    pub vial_protocol: i32,
    pub labels: Vec<LayoutLabel>,
    pub demo: bool,
    pub ex: Extras,
}

impl View {
    pub fn proto(&self) -> &'static keycodes::Proto {
        keycodes::proto(self.vial_protocol)
    }

    pub fn label(&self, code: u16) -> String {
        match self.ex.custom_keys.iter().find(|k| k.code == code) {
            Some(k) => k.label.clone(),
            None => self.proto().label(code),
        }
    }

    fn of(kb: &Keyboard) -> Self {
        Self { name: kb.name.clone(), keys: kb.keys.clone(), placed: kb.placed(), snap: kb.snap.clone(), layers: kb.layers, vial_protocol: kb.vial_protocol, labels: kb.layout_labels.clone(), demo: kb.demo, ex: kb.ex.clone() }
    }
}

pub struct VialApp {
    pub hwnd: isize,
    pub settings: Settings,
    pub theme: Theme,
    glass: bool,
    devices: Vec<DeviceInfo>,
    pub kb: Option<Arc<Mutex<Keyboard>>>,
    pub view: Option<View>,
    status: (Kind, SharedString, f32),
    pub page: Page,
    layer: usize,
    mode: Mode,
    cam: Cam,
    drag: Option<(Pt, Cam)>,
    hover: Option<KeyRef>,
    sel: Option<KeyRef>,

    focus_key: Option<KeyRef>,
    focus_t: f32,

    zoom_mul: f32,

    connecting: bool,
    recovery: Option<via::Recovery>,
    connect_seq: u64,
    settings_reset_confirm: bool,

    ranks: Vec<f32>,

    layer_changed: f32,

    original: Option<Snapshot>,

    reset_armed: f32,

    any_text: String,
    any_focus: bool,

    layer_clip: Option<(Vec<u16>, Vec<(f32, f32, u16)>)>,
    pub recording: bool,

    engrave: Option<(KeyRef, f32)>,
    group: &'static str,
    faces: Arc<Vec<Face>>,
    scene_cache: scene::Cache,
    device_tip: Option<String>,
    scene_area: (f32, f32, f32, f32),
    auto_connect: bool,

    t: f32,
    focus: FocusHandle,
    pub slot: Slot,
    pub wrap: Wrap,
    pub entry: usize,
    pub tab: usize,
    kc_edit: keychron_ui::Editor,
    pub draft: Option<Vec<Vec<MacroAction>>>,
    pub editing_text: Option<(usize, usize)>,
    pub macro_editor: Option<(usize, String)>,
    pub macro_editor_err: Option<String>,
    pub tutorial: Option<usize>,
    pub tutorial_prev_device: Option<DeviceInfo>,
    pub tip: Option<&'static str>,
    pub unlock: Option<UnlockUi>,

    pub unlock_ask: bool,
    pub update_prompt: bool,
    pub changelog_open: bool,
    pub changelog_loading: bool,
    pub changelog: Vec<updater::ChangelogEntry>,
    pub changelog_err: Option<String>,
    pub star_prompt: bool,
    pub batteries: Vec<vial_core::battery::BatteryDevice>,
    pub battery_scanning: bool,
    pub battery_warned: Vec<String>,
    pub battery_seen: Option<Vec<(String, String)>>,
    pub battery_rename: Option<(String, String)>,
    pub battery_win: Option<WindowHandle<battery_widget::BatteryWidgetView>>,
    pub battery_opening: bool,
    lit: Vec<bool>,
    tester: TesterState,
    pub peek: Arc<Mutex<vial_core::peek::PeekState>>,
    peek_listener: Option<(std::ffi::CString, vial_core::peek::Listener)>,
    pub peek_win: Option<WindowHandle<keypeek::PeekView>>,
    device: Option<DeviceInfo>,
    undo_stack: Vec<(usize, Key, u16, u16)>,
    redo_stack: Vec<(usize, Key, u16, u16)>,
    multi_sel: Vec<KeyRef>,
    preview_layer: Option<usize>,
    key_search: String,
    key_search_focus: bool,
    uid_confirm: Option<String>,
    record_down: Option<(u16, f32)>,
    last_activity: f32,
    peek_opening: bool,
    peek_keys: Option<keystate::Poller>,
    toolbox: ToolboxState,
    update: UpdateState,
}



#[derive(Clone)]
enum Prim {
    Poly { pts: Vec<Pt>, fill: u32, line: u32 },
    Fill { polys: Vec<Vec<Pt>>, color: u32 },
    Line { pts: Vec<Pt>, w: f32, color: u32, closed: bool },
}

fn path_of(builder: &mut PathBuilder, pts: &[Pt], closed: bool) {
    builder.move_to(point(px(pts[0].0), px(pts[0].1)));
    for q in &pts[1..] {
        builder.line_to(point(px(q.0), px(q.1)));
    }
    if closed {
        builder.close();
    }
}

fn paint(window: &mut Window, prims: &[Prim]) {
    for p in prims {
        match p {
            Prim::Poly { pts, fill, line } if pts.len() >= 3 => {
                if fill & 0xFF != 0 {
                    let mut pb = PathBuilder::fill();
                    path_of(&mut pb, pts, true);
                    if let Ok(path) = pb.build() {
                        window.paint_path(path, rgba(*fill));
                    }
                }
                if line & 0xFF != 0 {
                    let mut pb = PathBuilder::stroke(px(1.0));
                    path_of(&mut pb, pts, true);
                    if let Ok(path) = pb.build() {
                        window.paint_path(path, rgba(*line));
                    }
                }
            }
            Prim::Fill { polys, color } if color & 0xFF != 0 => {
                let mut pb = PathBuilder::fill();
                for c in polys.iter().filter(|c| c.len() >= 3) {
                    path_of(&mut pb, c, true);
                }
                if let Ok(path) = pb.build() {
                    window.paint_path(path, rgba(*color));
                }
            }
            Prim::Line { pts, w, color, closed } if pts.len() >= 2 && color & 0xFF != 0 => {
                let mut pb = PathBuilder::stroke(px(*w));
                path_of(&mut pb, pts, *closed);
                if let Ok(path) = pb.build() {
                    window.paint_path(path, rgba(*color));
                }
            }
            _ => {}
        }
    }
}


fn legend(l: &Label, text: &str) -> Vec<Vec<Pt>> {
    let h = glyph::Homography::new(l.quad);
    glyph::cached_layout(text, l.w, l.h).iter().map(|c| c.iter().map(|p| h.map(p.0 / l.w, p.1 / l.h)).collect()).collect()
}

fn ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}


fn engrave_prims(contours: &[Vec<Pt>], p: f32, color: u32) -> Vec<Prim> {
    let seg = |a: Pt, b: Pt| ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
    let total: f32 = contours.iter().map(|c| c.windows(2).map(|w| seg(w[0], w[1])).sum::<f32>() + seg(c[c.len() - 1], c[0])).sum();
    let trace = ease(p / 0.8);
    let mut left = total * trace;
    let mut out = Vec::new();
    let mut head = None;
    'outer: for c in contours {
        let mut pts: Vec<Pt> = c.clone();
        pts.push(c[0]);
        let mut done = vec![pts[0]];
        for w in pts.windows(2) {
            let l = seg(w[0], w[1]);
            if left >= l {
                done.push(w[1]);
                left -= l;
            } else {
                let f = if l > 0.0 { left / l } else { 0.0 };
                let end = (w[0].0 + (w[1].0 - w[0].0) * f, w[0].1 + (w[1].1 - w[0].1) * f);
                done.push(end);
                head = Some(end);
                out.push(Prim::Line { pts: done, w: 2.5, color: a_u(LIME, 1.0), closed: false });
                break 'outer;
            }
        }
        out.push(Prim::Line { pts: done, w: 2.5, color: a_u(LIME, 1.0), closed: false });
    }
    if let Some(h) = head.filter(|_| p < 0.85) {
        let diamond = |r: f32| vec![(h.0, h.1 - r), (h.0 + r, h.1), (h.0, h.1 + r), (h.0 - r, h.1)];
        out.push(Prim::Poly { pts: diamond(16.0), fill: a_u(LIME, 0.18), line: 0 });
        out.push(Prim::Poly { pts: diamond(7.0), fill: a_u(0xFFFFFF, 1.0), line: a_u(LIME, 1.0) });
        out.push(Prim::Line { pts: vec![(h.0, h.1), (h.0, h.1 - 90.0)], w: 2.0, color: a_u(LIME, 0.55), closed: false });
        out.push(Prim::Line { pts: vec![(h.0, h.1), (h.0 + 40.0, h.1 - 70.0)], w: 1.0, color: a_u(LIME, 0.3), closed: false });
    }
    let fill = ease((p - 0.7) / 0.3);
    out.push(Prim::Fill { polys: contours.to_vec(), color: (color & 0xFFFFFF00) | (((color & 0xFF) as f32 * fill) as u32) });
    out
}

fn a_u(rgb: u32, alpha: f32) -> u32 {
    (rgb << 8) | (alpha.clamp(0.0, 1.0) * 255.0).round() as u32
}


fn frame_prims(b: (f32, f32, f32, f32), grow: f32, pulse: f32) -> Vec<Prim> {
    let pad = 8.0 + 22.0 * (1.0 - grow);
    let (x0, y0, x1, y1) = (b.0 - pad, b.1 - pad, b.2 + pad, b.3 + pad);
    let len = ((x1 - x0).min(y1 - y0) * 0.28).clamp(14.0, 34.0);
    let c = a_u(LIME, 0.55 + 0.45 * grow);
    let mut v = vec![Prim::Poly { pts: vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)], fill: a_u(LIME, 0.07 + 0.05 * pulse), line: a_u(LIME, 0.35) }];
    for (cx, cy, dx, dy) in [(x0, y0, 1.0, 1.0), (x1, y0, -1.0, 1.0), (x1, y1, -1.0, -1.0), (x0, y1, 1.0, -1.0)] {
        v.push(Prim::Line { pts: vec![(cx + dx * len, cy), (cx, cy), (cx, cy + dy * len)], w: 3.5, color: c, closed: false });
    }
    v
}



fn with_hid<R: Send + 'static>(f: impl FnOnce(&mut hidapi::HidApi) -> Result<R, String> + Send + 'static) -> Result<R, String> {
    type Job = Box<dyn FnOnce(&mut hidapi::HidApi) + Send>;
    static TX: std::sync::OnceLock<std::sync::mpsc::Sender<Job>> = std::sync::OnceLock::new();
    let tx = TX.get_or_init(|| {
        let (tx, rx) = std::sync::mpsc::channel::<Job>();
        std::thread::Builder::new()
            .name("vial-hidapi".into())
            .spawn(move || {
                let mut api = hidapi::HidApi::new().ok();
                while let Ok(job) = rx.recv() {
                    if api.is_none() {
                        api = hidapi::HidApi::new().ok();
                    }
                    if let Some(a) = api.as_mut() {
                        job(a);
                    }
                }
            })
            .expect("hid thread");
        tx
    });
    let (rtx, rrx) = std::sync::mpsc::channel();
    tx.send(Box::new(move |api| {
        let _ = rtx.send(f(api));
    }))
    .map_err(|_| "hid thread closed".to_string())?;
    rrx.recv().map_err(|_| "hid thread failed".to_string())?
}

fn saved_profiles() -> Vec<vial_core::Profile> {
    let mut v = Vec::new();
    if let Some(dir) = dirs::data_local_dir().map(|d| d.join("Vial").join("profiles")) {
        v.extend(std::fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| std::fs::read_to_string(e.path()).ok()).filter_map(|t| vial_core::Profile::parse(&t).ok()));
    }
    v
}

fn profiles() -> Vec<vial_core::Profile> {
    let mut v = saved_profiles();
    v.extend(vial_core::builtin_profiles());
    v
}

impl VialApp {
    fn new(hwnd: isize, cx: &mut Context<Self>) -> Self {
        let mut settings = Settings::load();
        let tutorial = if settings.tutorial_done { None } else { Some(0) };
        settings.launch_count = settings.launch_count.saturating_add(1);
        let version_changed = !settings.last_seen_version.is_empty() && settings.last_seen_version != updater::CURRENT;
        let changelog_open = tutorial.is_none() && version_changed;
        let star_prompt = tutorial.is_none() && !changelog_open && !settings.star_dismissed && settings.launch_count >= 2;
        if settings.last_seen_version != updater::CURRENT {
            settings.last_seen_version = updater::CURRENT.to_owned();
        }
        settings.save();
        let dark = match settings.theme {
            ThemeMode::Auto => system_dark(),
            ThemeMode::Dark => true,
            ThemeMode::Light => false,
        };
        let mut s = Self {
            hwnd,
            settings,
            theme: Theme { dark },
            glass: false,
            devices: vec![],
            kb: None,
            view: None,
            status: (Kind::Info, "".into(), -100.0),
            page: Page::Keymap,
            layer: 0,
            mode: Mode::Flat,
            cam: Cam::default(),
            drag: None,
            hover: None,
            sel: None,
            focus_key: None,
            focus_t: 0.0,
            zoom_mul: 1.0,
            connecting: false,
            recovery: None,
            connect_seq: 0,
            settings_reset_confirm: false,
            ranks: vec![],
            layer_changed: -10.0,
            original: None,
            reset_armed: -10.0,
            any_text: String::new(),
            any_focus: false,
            layer_clip: None,
            recording: false,
            engrave: None,
            group: "basic",
            faces: Arc::new(vec![]),
            scene_cache: scene::Cache::default(),
            device_tip: None,
            scene_area: (0.0, 0.0, 1.0, 1.0),
            auto_connect: true,
            t: 0.0,
            focus: cx.focus_handle(),
            slot: Slot::Key,
            wrap: Wrap::default(),
            entry: 0,
            tab: 0,
            kc_edit: keychron_ui::Editor::default(),
            draft: None,
            editing_text: None,
            macro_editor: None,
            macro_editor_err: None,
            tutorial,
            tutorial_prev_device: None,
            tip: None,
            unlock: None,
            unlock_ask: false,
            update_prompt: false,
            changelog_open,
            changelog_loading: false,
            changelog: vec![],
            changelog_err: None,
            star_prompt,
            batteries: vec![],
            battery_scanning: false,
            battery_warned: vec![],
            battery_seen: None,
            battery_rename: None,
            battery_win: None,
            battery_opening: false,
            lit: vec![],
            tester: TesterState::default(),
            peek: Arc::default(),
            peek_listener: None,
            peek_win: None,
            device: None,
            undo_stack: vec![],
            redo_stack: vec![],
            multi_sel: vec![],
            preview_layer: None,
            key_search: String::new(),
            key_search_focus: false,
            uid_confirm: None,
            record_down: None,
            last_activity: 0.0,
            peek_opening: false,
            peek_keys: None,
            toolbox: ToolboxState::default(),
            update: UpdateState::Idle,
        };
        #[cfg(test)]
        if UI_PREVIEW.load(std::sync::atomic::Ordering::Relaxed) { return s; }
        s.use_keyboard(Keyboard::demo());
        if s.changelog_open {
            s.open_changelog(cx);
        }
        s.sync_battery_widget(cx);

        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(2)).await;
            loop {
                let ok = this.update(cx, |s, cx| {
                    if s.settings.battery_enabled {
                        s.refresh_batteries(false, cx);
                    }
                });
                if ok.is_err() {
                    break;
                }
                cx.background_executor().timer(Duration::from_secs(60)).await;
            }
        })
        .detach();


        cx.spawn(async move |this, cx| {
            loop {

                let idle = this.update(cx, |s, _| !s.connecting && s.unlock.is_none());
                match idle {
                    Err(_) => break,
                    Ok(false) => {
                        cx.background_executor().timer(Duration::from_secs(2)).await;
                        continue;
                    }
                    Ok(true) => {}
                }
                let devs = cx
                    .background_executor()
                    .spawn(async {
                        with_hid(|api| {
                            api.refresh_devices().map_err(|e| e.to_string())?;
                            Ok(vial_core::enumerate(api))
                        })
                        .unwrap_or_default()
                    })
                    .await;
                let ok = this.update(cx, |s, cx| {
                    let changed = s.devices.len() != devs.len()
                        || s.devices.iter().zip(&devs).any(|(a, b)| (a.path.as_c_str(), &a.title, a.is_vial, a.xap) != (b.path.as_c_str(), &b.title, b.is_vial, b.xap));
                    let unplugged = s.device.as_ref().is_some_and(|cur| !devs.iter().any(|d| d.path == cur.path));
                    if unplugged {
                        s.device = None;
                        s.say(Kind::Warn, "Keyboard disconnected.");
                    }
                    if changed || unplugged {
                        s.devices = devs;
                        cx.notify();
                    }
                    if s.auto_connect && s.tutorial.is_none() && s.recovery.is_none() && !s.connecting {
                        let known = profiles();
                        if let Some(d) = s.devices.iter().find(|d| d.is_vial || d.xap || known.iter().any(|p| (p.vendor_id, p.product_id) == (d.vendor_id, d.product_id)) || vial_core::catalog::entries().iter().any(|p| (p.vendor_id, p.product_id) == (d.vendor_id, d.product_id))).cloned() {
                            s.auto_connect = false;
                            s.connect(d, cx);
                        }
                    }
                });
                if ok.is_err() {
                    break;
                }
                cx.background_executor().timer(Duration::from_secs(2)).await;
            }
        })
        .detach();


        cx.spawn(async move |this, cx| {
            let mut n = 0u32;
            loop {
                cx.background_executor().timer(Duration::from_millis(16)).await;
                n += 1;
                let ok = this.update(cx, |s, cx| {
                    s.t += 0.016;
                    if s.settings.auto_lock_mins > 0
                        && s.page != Page::Tester
                        && !s.recording
                        && s.t - s.last_activity >= f32::from(s.settings.auto_lock_mins) * 60.0
                        && s.view.as_ref().is_some_and(|v| !v.demo && v.vial_protocol >= 0 && v.ex.unlocked)
                    {
                        s.last_activity = s.t;
                        if let Some(v) = &mut s.view {
                            v.ex.unlocked = false;
                        }
                        s.write(cx, "Auto-locked after idle.", move |k| if k.demo { Ok(()) } else { k.lock() });
                        cx.notify();
                    }
                    let mut busy = false;
                    let target = if s.sel.is_some() { 1.0 } else { 0.0 };
                    if (s.focus_t - target).abs() > 0.002 {
                        s.focus_t += (target - s.focus_t) * 0.16;
                        busy = true;
                    } else if s.focus_t != target {
                        s.focus_t = target;
                        busy = true;
                    }
                    if s.focus_t == 0.0 && s.sel.is_none() {
                        s.focus_key = None;
                    }
                    if let Some((_, t0)) = s.engrave {
                        busy = true;
                        if s.t - t0 > 1.5 {
                            s.engrave = None;
                        }
                    }
                    if s.t - s.layer_changed < 0.5 || s.toolbox.flashing || s.toolbox.console.is_some() {
                        busy = true;
                    }
                    let a = s.layer;
                    for (l, r) in s.ranks.iter_mut().enumerate() {
                        let target = if l == a { 0.0 } else if l < a { l as f32 + 1.0 } else { l as f32 };
                        if (target - *r).abs() > 0.003 {
                            *r += (target - *r) * 0.16;
                            busy = true;
                        } else {
                            *r = target;
                        }
                    }
                    if n % 60 == 0 {
                        if s.settings.theme == ThemeMode::Auto {
                            let d = system_dark();
                            if d != s.theme.dark {
                                s.theme.dark = d;
                                glass::set_dark(s.hwnd, d);
                                busy = true;
                            }
                        }
                        if s.t - s.status.2 > 6.0 && s.t - s.status.2 < 7.1 {
                            busy = true;
                        }
                    }
                    if busy {
                        cx.notify();
                    }
                });
                if ok.is_err() {
                    break;
                }
            }
        })
        .detach();


        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_millis(60)).await;
                let job = this
                    .update(cx, |s, _| if s.page == Page::Tester && s.tester.mode == TesterMode::Switches && s.unlock.is_none() && s.view.as_ref().is_some_and(|v| !v.demo && v.ex.unlocked) { s.kb.clone() } else { None })
                    .ok();
                let Some(job) = job else { break };
                let Some(kb) = job else { continue };
                let m = cx.background_executor().spawn(async move { kb.lock().ok().and_then(|mut k| k.matrix_poll().ok()) }).await;
                let Some(m) = m else { continue };
                this.update(cx, |s, cx| {
                    if let Some(v) = &s.view {
                        let lit: Vec<bool> = v.keys.iter().map(|k| if let Target::Matrix(r, c) = k.target { m.get(r).and_then(|row| row.get(c)).copied().unwrap_or(false) } else { false }).collect();
                        if lit != s.lit {
                            s.lit = lit;
                            cx.notify();
                        }
                    }
                })
                .ok();
            }
        })
        .detach();
        Self::start_toolbox_scan(cx);
        Self::start_tray(cx);
        if s.settings.auto_update {
            s.check_update(false, cx);
        }
        s
    }


    fn start_tray(cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_millis(120)).await;
                let action = tray::poll();
                let ok = this.update(cx, |s, cx| {
                    let running = matches!(glass::state(s.hwnd), glass::GlassState::Running);
                    if s.glass != running {
                        s.glass = running;
                        cx.notify();
                    }
                    let Some(action) = action else { return };
                    match action {
                        tray::Action::Quit => {
                            tray::shutdown();
                            cx.quit();
                        }
                        tray::Action::Show => tray::show(s.hwnd),
                        tray::Action::Preferences => {
                            tray::show(s.hwnd);
                            s.set_page(Page::Prefs, cx);
                        }
                        tray::Action::Update => {
                            tray::show(s.hwnd);
                            s.set_page(Page::Prefs, cx);
                            s.check_update(true, cx);
                        }
                    }
                    cx.notify();
                });
                if ok.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    pub fn say(&mut self, kind: Kind, text: impl Into<SharedString>) {
        self.status = (kind, text.into(), self.t);
    }

    fn use_keyboard(&mut self, kb: Keyboard) {
        self.settings_reset_confirm = false;
        self.kc_edit = keychron_ui::Editor::default();
        self.view = Some(View::of(&kb));
        self.sync_keychron_editor();
        self.original = Some(kb.snap.clone());
        self.ranks = (0..kb.layers).map(|l| l as f32).collect();
        self.kb = Some(Arc::new(Mutex::new(kb)));
        self.layer = 0;
        self.sel = None;
        self.hover = None;
        self.entry = 0;
        self.draft = None;
        self.slot = Slot::Key;
        self.lit.clear();
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.multi_sel.clear();
        self.preview_layer = None;
        self.uid_confirm = None;
    }

    fn connect(&mut self, info: DeviceInfo, cx: &mut Context<Self>) {
        self.start_via_connection(info, None, cx);
    }


    pub fn write(&mut self, cx: &mut Context<Self>, ok: impl Into<SharedString>, f: impl FnOnce(&mut Keyboard) -> vial_core::Result<()> + Send + 'static) {
        let Some(kb) = self.kb.clone() else { return };
        let ok: SharedString = ok.into();
        let target = kb.clone();
        let task = cx.background_executor().spawn(async move {
            let mut k = kb.lock().map_err(|_| "keyboard lock poisoned".to_string())?;
            let outcome = f(&mut k).map_err(|e| e.to_string());
            Ok::<_, String>((outcome, View::of(&k)))
        });
        cx.spawn(async move |this, cx| {
            let r = task.await;
            this.update(cx, |s, cx| {
                if !s.kb.as_ref().is_some_and(|current| Arc::ptr_eq(current, &target)) { return; }
                match r {
                    Ok((outcome, v)) => {
                        let previous = s.view.as_ref().and_then(|v| v.ex.keychron.as_ref()).and_then(|k| k.he_profile);
                        let changed = previous != v.ex.keychron.as_ref().and_then(|k| k.he_profile);
                        s.view = Some(v);
                        if changed || s.kc_edit.refresh { s.sync_keychron_editor(); }
                        match outcome {
                            Ok(()) if !ok.is_empty() => s.say(Kind::Ok, ok),
                            Err(e) => s.say(Kind::Err, format!("That did not save: {e}")),
                            _ => {}
                        }
                    }
                    Err(e) => s.say(Kind::Err, format!("That did not save: {e}")),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn picks_keys(&self) -> bool {
        self.page.picks_keys() || (self.page == Page::Settings && matches!(self.slot, Slot::KeychronDks(_) | Slot::KeychronSnap(_)))
    }
    fn set_page(&mut self, p: Page, cx: &mut Context<Self>) {
        self.settings_reset_confirm = false;
        self.kc_edit.name_edit = false;
        self.page = p;
        self.entry = 0;
        self.tab = 0;
        self.editing_text = None;
        self.recording = false;
        self.any_focus = false;
        self.slot = match p {
            Page::TapDance => Slot::Td(0, 0),
            Page::Combos => Slot::Combo(0, 0),
            Page::Overrides => Slot::Ko(0, 0),
            Page::AltRepeat => Slot::Ar(0, 0),
            _ => Slot::Key,
        };
        if p != Page::Keymap {
            self.sel = None;
        }
        if p == Page::Macros {
            self.draft = self.view.as_ref().map(|v| v.ex.macros.clone());
        } else {
            self.draft = None;
        }
        cx.notify();
    }



    pub fn ask_unlock(&mut self, cx: &mut Context<Self>) {
        if self.view.as_ref().is_some_and(|v| v.demo) {
            self.begin_unlock(cx);
        } else if self.unlock.is_some() {
            if let Some(u) = &mut self.unlock {
                u.hidden = false;
            }
        } else {
            self.unlock_ask = true;
        }
        cx.notify();
    }


    fn begin_unlock(&mut self, cx: &mut Context<Self>) {
        self.unlock_ask = false;
        let Some(kb) = self.kb.clone() else { return };
        if self.unlock.is_some() {
            return;
        }
        if self.view.as_ref().is_some_and(|v| v.demo) {
            if let Some(v) = &mut self.view {
                v.ex.unlocked = true;
            }
            self.say(Kind::Ok, "The demo keyboard is always unlocked.");
            return;
        }
        self.unlock = Some(UnlockUi { hidden: false, counter: 0, max: 1, keys: vec![] });
        cx.spawn(async move |this, cx| {
            let k2 = kb.clone();
            let init = cx
                .background_executor()
                .spawn(async move {
                    let mut g = k2.lock().map_err(|_| "lock".to_string())?;
                    let u = g.unlock_status().map_err(|e| e.to_string())?;
                    if !u.unlocked {
                        g.unlock_start().map_err(|e| e.to_string())?;
                    }
                    Ok::<_, String>(u)
                })
                .await;
            let done = this
                .update(cx, |s, cx| {
                    let r = match &init {
                        Ok(u) if u.unlocked => {
                            s.unlock = None;
                            s.say(Kind::Ok, "Your keyboard is unlocked.");
                            true
                        }
                        Ok(u) => {
                            if let Some(ui) = &mut s.unlock {
                                ui.keys = u.keys.clone();
                            }
                            false
                        }
                        Err(e) => {
                            s.unlock = None;
                            s.say(Kind::Err, format!("Could not start unlocking: {e}"));
                            true
                        }
                    };
                    cx.notify();
                    r
                })
                .unwrap_or(true);
            if done {
                return;
            }
            loop {
                cx.background_executor().timer(Duration::from_millis(150)).await;
                let k2 = kb.clone();
                let r = cx.background_executor().spawn(async move { k2.lock().map_err(|_| "lock".to_string())?.unlock_poll().map_err(|e| e.to_string()) }).await;
                let stop = this
                    .update(cx, |s, cx| {
                        let Some(ui) = &mut s.unlock else { return true };
                        let stop = match r {
                            Ok((true, _)) => {
                                s.unlock = None;
                                if let Some(v) = &mut s.view {
                                    v.ex.unlocked = true;
                                }
                                s.say(Kind::Ok, "Unlocked. You can save changes now.");
                                true
                            }
                            Ok((false, counter)) => {
                                ui.max = ui.max.max(counter);
                                ui.counter = counter;
                                false
                            }
                            Err(e) => {
                                s.unlock = None;
                                s.say(Kind::Err, format!("Unlocking stopped: {e}"));
                                true
                            }
                        };
                        cx.notify();
                        stop
                    })
                    .unwrap_or(true);
                if stop {
                    break;
                }
            }
        })
        .detach();
    }


    fn compose(&self, code: u16) -> u16 {
        let w = self.wrap;
        if code > 0xFF || (w.mods == 0 && w.mode != WrapMode::LayerTap) {
            return code;
        }
        let m = u16::from(w.mods) | if w.right { 0x10 } else { 0 };
        let proto = self.view.as_ref().map(|v| v.proto());
        match w.mode {
            WrapMode::Plain => code,
            WrapMode::Combo => (m << 8) | code,
            WrapMode::ModTap => proto.map_or(0x2000, |p| p.mt) | (m << 8) | code,
            WrapMode::LayerTap => 0x4000 | (u16::from(w.layer & 0xF) << 8) | code,
        }
    }


    pub fn assign(&mut self, code: u16, cx: &mut Context<Self>) {
        let code = self.compose(code);
        self.assign_raw(code, cx);
    }


    pub fn assign_raw(&mut self, code: u16, cx: &mut Context<Self>) {
        let label = self.view.as_ref().map(|v| v.label(code)).unwrap_or_default();
        let locked_reset = !matches!(self.slot, Slot::KeychronDks(_) | Slot::KeychronSnap(_)) && code == vial_core::RESET_KEYCODE && self.view.as_ref().is_some_and(|v| !v.ex.unlocked);
        if locked_reset {
            self.ask_unlock(cx);
            return;
        }
        match self.slot {
            Slot::KeychronSnap(index) => {
                if code > 255 { self.say(Kind::Warn, "Snap Click supports basic keys and modifiers only."); }
                else if let Some(slot) = self.kc_edit.snap.keys.get_mut(index) { *slot = code as u8; }
            }
            Slot::KeychronDks(index) => {
                if code > 255 { self.say(Kind::Warn, "DKS supports basic keys and modifiers only."); }
                else if let Some(slot) = self.kc_edit.dks.codes.get_mut(index) { *slot = code; }
            }
            Slot::Key => {
                let Some(view) = self.view.as_mut() else { return };
                let targets: Vec<KeyRef> = if !self.multi_sel.is_empty() {
                    self.multi_sel.clone()
                } else if let Some(sel) = self.sel {
                    vec![sel]
                } else {
                    self.say(Kind::Warn, "Click a key on the keyboard first, then pick what it should do.");
                    return;
                };
                let mut pairs = Vec::with_capacity(targets.len());
                for (layer, ki) in targets {
                    let Some(key) = view.keys.get(ki).cloned() else { continue };
                    let prev = view.snap.keycode(layer, &key);
                    if prev != code {
                        if self.undo_stack.len() >= 100 {
                            self.undo_stack.remove(0);
                        }
                        self.undo_stack.push((layer, key.clone(), prev, code));
                        self.redo_stack.clear();
                    }
                    view.snap.set(layer, &key, code);
                    self.engrave = Some(((layer, ki), self.t));
                    pairs.push((layer, key));
                }
                self.say(Kind::Ok, format!("Done! Assigned {label}."));
                self.write(cx, "", move |kb| {
                    for (layer, key) in pairs {
                        kb.set_key(layer, &key, code)?;
                    }
                    Ok(())
                });
            }
            Slot::Td(i, f) => {
                let Some(v) = self.view.as_mut() else { return };
                let mut e = v.ex.tap_dance[i];
                match f {
                    0 => e.on_tap = code,
                    1 => e.on_hold = code,
                    2 => e.on_double_tap = code,
                    _ => e.on_tap_hold = code,
                }
                v.ex.tap_dance[i] = e;
                self.write(cx, format!("Tap dance {i} saved."), move |kb| kb.set_tap_dance(i, e));
            }
            Slot::Combo(i, f) => {
                let Some(v) = self.view.as_mut() else { return };
                let mut e = v.ex.combos[i];
                if f < 4 {
                    e.keys[f as usize] = code;
                } else {
                    e.output = code;
                }
                v.ex.combos[i] = e;
                self.write(cx, format!("Combo {i} saved."), move |kb| kb.set_combo(i, e));
            }
            Slot::Ko(i, f) => {
                let Some(v) = self.view.as_mut() else { return };
                let mut e = v.ex.overrides[i];
                if f == 0 {
                    e.trigger = code;
                } else {
                    e.replacement = code;
                }
                v.ex.overrides[i] = e;
                self.write(cx, format!("Override {i} saved."), move |kb| kb.set_override(i, e));
            }
            Slot::Ar(i, f) => {
                let Some(v) = self.view.as_mut() else { return };
                let mut e = v.ex.alt_repeat[i];
                if f == 0 {
                    e.keycode = code;
                } else {
                    e.alt_keycode = code;
                }
                v.ex.alt_repeat[i] = e;
                self.write(cx, format!("Alt repeat {i} saved."), move |kb| kb.set_alt_repeat(i, e));
            }
            Slot::Macro(m, act, k) => {
                if let Some(d) = &mut self.draft {
                    if let Some(MacroAction::Tap(v) | MacroAction::Down(v) | MacroAction::Up(v)) = d.get_mut(m).and_then(|x| x.get_mut(act)) {
                        if k < v.len() {
                            v[k] = code;
                        } else {
                            v.push(code);
                        }
                    }
                }
            }
        }
    }

    fn set_layout_choice(&mut self, index: usize, choice: usize, cx: &mut Context<Self>) {
        self.write(cx, "", move |kb| kb.set_layout_choice(index, choice));
    }

    fn cycle_theme(&mut self) {
        self.settings.theme = match self.settings.theme {
            ThemeMode::Auto => ThemeMode::Dark,
            ThemeMode::Dark => ThemeMode::Light,
            ThemeMode::Light => ThemeMode::Auto,
        };
        self.theme.dark = match self.settings.theme {
            ThemeMode::Auto => system_dark(),
            ThemeMode::Dark => true,
            ThemeMode::Light => false,
        };
        glass::set_dark(self.hwnd, self.theme.dark);
        self.settings.save();
    }

    fn save_file(&mut self, cx: &mut Context<Self>) {
        let (Some(kb), false) = (self.kb.clone(), self.view.is_none()) else { return };
        let name = self.view.as_ref().map(|v| v.name.replace(' ', "_")).unwrap_or_default();
        let task = cx.background_executor().spawn(async move {
            let text = kb.lock().map_err(|_| "lock".to_string())?.save_vil();
            let Some(path) = rfd::FileDialog::new().set_file_name(format!("{name}.vil")).add_filter("Vial layout", &["vil"]).save_file() else { return Ok(None) };
            std::fs::write(&path, text).map_err(|e| e.to_string())?;
            Ok::<_, String>(Some(path))
        });
        cx.spawn(async move |this, cx| {
            let r = task.await;
            this.update(cx, |s, cx| {
                match r {
                    Ok(Some(p)) => s.say(Kind::Ok, format!("Layout saved to {}.", p.display())),
                    Ok(None) => {}
                    Err(e) => s.say(Kind::Err, format!("Could not save the layout: {e}")),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }


    fn export_pdf(&mut self, cx: &mut Context<Self>) {
        let Some(v) = &self.view else { return };
        let mut pages: Vec<(String, Vec<pdf::KeyBox>)> = (0..v.layers)
            .map(|l| {
                let boxes = v
                    .placed
                    .iter()
                    .map(|p| {
                        let k = &v.keys[p.key];
                        pdf::KeyBox {
                            x: k.x + p.shift.0,
                            y: k.y + p.shift.1,
                            w: k.w,
                            h: k.h,
                            poly: k.outline(p.shift),
                            label: self.settings.lang.relabel(v.snap.keycode(l, k)).unwrap_or_else(|| v.label(v.snap.keycode(l, k))),
                        }
                    })
                    .collect();
                (format!("{} - layer {l}", v.name), boxes)
            })
            .collect();
        for (li, lbl) in v.labels.iter().enumerate() {
            let count = match lbl {
                LayoutLabel::Bool(_) => 2,
                LayoutLabel::Select(_, o) => o.len(),
            };
            for opt in 0..count {
                let opt_name = match lbl {
                    LayoutLabel::Bool(n) => format!("{n}: {}", if opt == 1 { "On" } else { "Off" }),
                    LayoutLabel::Select(n, o) => format!("{n}: {}", o.get(opt).map(String::as_str).unwrap_or("")),
                };
                let boxes = v
                    .keys
                    .iter()
                    .filter(|k| k.layout.is_none_or(|(i, o)| i != li || o == opt))
                    .map(|k| pdf::KeyBox {
                        x: k.x,
                        y: k.y,
                        w: k.w,
                        h: k.h,
                        poly: k.outline((0.0, 0.0)),
                        label: self.settings.lang.relabel(v.snap.keycode(0, k)).unwrap_or_else(|| v.label(v.snap.keycode(0, k))),
                    })
                    .collect();
                pages.push((format!("{} - {opt_name}", v.name), boxes));
            }
        }
        let (name, bytes) = (v.name.clone(), pdf::keymap_pages(&pages));
        let task = cx.background_executor().spawn(async move {
            let Some(path) = rfd::FileDialog::new().set_file_name(format!("{}.pdf", name.replace(' ', "_"))).add_filter("PDF", &["pdf"]).save_file() else { return Ok(None) };
            std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
            Ok::<_, String>(Some(path))
        });
        cx.spawn(async move |this, cx| {
            let r = task.await;
            this.update(cx, |s, cx| {
                match r {
                    Ok(Some(p)) => s.say(Kind::Ok, format!("Keymap printout saved to {}.", p.display())),
                    Ok(None) => {}
                    Err(e) => s.say(Kind::Err, format!("Could not save the PDF: {e}")),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn export_svg(&mut self, cx: &mut Context<Self>) {
        let Some(v) = &self.view else { return };
        let l = self.layer;
        let boxes: Vec<pdf::KeyBox> = v
            .placed
            .iter()
            .map(|p| {
                let k = &v.keys[p.key];
                pdf::KeyBox {
                    x: k.x + p.shift.0,
                    y: k.y + p.shift.1,
                    w: k.w,
                    h: k.h,
                    poly: k.outline(p.shift),
                    label: self.settings.lang.relabel(v.snap.keycode(l, k)).unwrap_or_else(|| v.label(v.snap.keycode(l, k))),
                }
            })
            .collect();
        let (name, svg) = (v.name.clone(), pdf::keymap_svg(&format!("{} - layer {l}", v.name), &boxes));
        let task = cx.background_executor().spawn(async move {
            let Some(path) = rfd::FileDialog::new().set_file_name(format!("{}_layer{l}.svg", name.replace(' ', "_"))).add_filter("SVG", &["svg"]).save_file() else { return Ok(None) };
            std::fs::write(&path, svg).map_err(|e| e.to_string())?;
            Ok::<_, String>(Some(path))
        });
        cx.spawn(async move |this, cx| {
            let r = task.await;
            this.update(cx, |s, cx| {
                match r {
                    Ok(Some(p)) => s.say(Kind::Ok, format!("SVG saved to {}.", p.display())),
                    Ok(None) => {}
                    Err(e) => s.say(Kind::Err, format!("Could not save SVG: {e}")),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn export_vial_json(&mut self, cx: &mut Context<Self>) {
        let (Some(kb), false) = (self.kb.clone(), self.view.is_none()) else { return };
        let name = self.view.as_ref().map(|v| v.name.replace(' ', "_")).unwrap_or_default();
        let task = cx.background_executor().spawn(async move {
            let text = serde_json::to_string_pretty(&kb.lock().map_err(|_| "lock".to_string())?.definition).map_err(|e| e.to_string())?;
            let Some(path) = rfd::FileDialog::new().set_file_name(format!("{name}_vial.json")).add_filter("Vial definition", &["json"]).save_file() else { return Ok(None) };
            std::fs::write(&path, format!("{text}\n")).map_err(|e| e.to_string())?;
            Ok::<_, String>(Some(path))
        });
        cx.spawn(async move |this, cx| {
            let r = task.await;
            this.update(cx, |s, cx| {
                match r {
                    Ok(Some(p)) => s.say(Kind::Ok, format!("vial.json saved to {}.", p.display())),
                    Ok(None) => {}
                    Err(e) => s.say(Kind::Err, format!("Could not save vial.json: {e}")),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn export_c(&mut self, cx: &mut Context<Self>) {
        let (Some(kb), false) = (self.kb.clone(), self.view.is_none()) else { return };
        let name = self.view.as_ref().map(|v| v.name.replace(' ', "_")).unwrap_or_default();
        let task = cx.background_executor().spawn(async move {
            let text = kb.lock().map_err(|_| "lock".to_string())?.export_keymap_c();
            let Some(path) = rfd::FileDialog::new().set_file_name(format!("{name}_keymap.c")).add_filter("QMK C keymap", &["c"]).save_file() else { return Ok(None) };
            std::fs::write(&path, text).map_err(|e| e.to_string())?;
            Ok::<_, String>(Some(path))
        });
        cx.spawn(async move |this, cx| {
            let r = task.await;
            this.update(cx, |s, cx| {
                match r {
                    Ok(Some(p)) => s.say(Kind::Ok, format!("keymap.c saved to {}.", p.display())),
                    Ok(None) => {}
                    Err(e) => s.say(Kind::Err, format!("Could not save keymap.c: {e}")),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn load_file(&mut self, cx: &mut Context<Self>) {
        let Some(kb) = self.kb.clone() else { return };
        if self.view.as_ref().is_some_and(|v| !v.demo && !v.ex.unlocked) {
            self.say(Kind::Warn, "Loading a layout writes to your keyboard. Unlock it first (left panel).");
            return;
        }
        let confirm_text = self.uid_confirm.take();
        self.say(Kind::Info, "Choose a .vil or .json layout file…");
        let task = cx.background_executor().spawn(async move {
            let text = if let Some(t) = confirm_text {
                t
            } else {
                let Some(path) = rfd::FileDialog::new()
                    .add_filter("Keyboard layout", &["vil", "json"])
                    .add_filter("Vial layout", &["vil"])
                    .add_filter("VIA layout", &["json"])
                    .pick_file()
                else {
                    return Ok(None);
                };
                let text = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
                let mut k = kb.lock().map_err(|_| "lock".to_string())?;
                if !k.demo && k.vial_protocol >= 0 && let Ok(v) = serde_json::from_str::<serde_json::Value>(&text)
                    && let Some(uid) = v["uid"].as_u64()
                    && uid != 0 && uid != k.keyboard_id
                {
                    return Ok(Some((0, View::of(&k), Some((uid, text)))));
                }
                let n = k.load_vil(&text).map_err(|e| e.to_string())?;
                return Ok::<_, String>(Some((n, View::of(&k), None)));
            };
            let mut k = kb.lock().map_err(|_| "lock".to_string())?;
            let n = k.load_vil(&text).map_err(|e| e.to_string())?;
            Ok::<_, String>(Some((n, View::of(&k), None)))
        });
        cx.spawn(async move |this, cx| {
            let r = task.await;
            this.update(cx, |s, cx| {
                match r {
                    Ok(Some((_, _, Some((uid, text))))) => {
                        s.uid_confirm = Some(text);
                        s.say(Kind::Warn, format!("That layout is for a different keyboard (UID 0x{uid:X}). Click Load layout again to apply anyway."));
                    }
                    Ok(Some((n, v, None))) => {
                        s.view = Some(v);
                        s.say(Kind::Ok, format!("Layout loaded: {n} keys written."));
                    }
                    Ok(None) => s.say(Kind::Info, "Nothing was loaded."),
                    Err(e) => s.say(Kind::Err, format!("Could not load that file: {e}")),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }


    fn guide(&self) -> (&'static str, SharedString, Kind) {
        if self.unlock.as_ref().is_some_and(|u| u.hidden) {
            return (ic::WARN, "Your keyboard's keys are paused while it unlocks. Hold the highlighted keys to finish, or unplug and replug it.".into(), Kind::Warn);
        }
        if self.connecting {
            return (ic::INFO, "Reading your keyboard. This takes a few seconds, please keep it plugged in.".into(), Kind::Info);
        }
        if self.t - self.status.2 < 6.0 && !self.status.1.is_empty() {
            let i = match self.status.0 {
                Kind::Info => ic::INFO,
                Kind::Ok => ic::CHECK,
                Kind::Warn => ic::WARN,
                Kind::Err => ic::ERROR,
            };
            return (i, self.status.1.clone(), self.status.0);
        }
        let demo = self.view.as_ref().is_none_or(|v| v.demo);
        let locked = self.view.as_ref().is_some_and(|v| !v.demo && !v.ex.unlocked);
        let (i, text): (&'static str, String) = match self.page {
            Page::Keymap => match (self.sel, &self.view) {
                (Some((l, k)), Some(v)) => (ic::CURSOR, format!("Now pick what this key should do from the list below. It sends {} right now.", v.label(v.snap.keycode(l, &v.keys[k])))),
                _ if demo => (ic::INFO, "Showing the demo keyboard. Plug in a Vial keyboard to edit a real one. Click any key to try it.".into()),
                _ => (ic::CURSOR, "Click the key you want to change.".into()),
            },
            Page::TapDance => (ic::SWITCH, "Pick a tap dance on the left, click a box, then choose its key below.".into()),
            Page::Combos => (ic::COPY, "Press these keys together to send another key. Pick a combo, click a box, choose a key.".into()),
            Page::Overrides => (ic::SYNC, "Replace a key when certain modifiers are held. Pick an override, then fill in the boxes.".into()),
            Page::AltRepeat => (ic::BACK, "Choose what the Alt Repeat key sends after each key.".into()),
            Page::Macros if locked => (ic::LOCK, "Your keyboard is locked. Press Unlock in the left panel before saving macros.".into()),
            Page::Macros => (ic::PLAY, "Build a macro from text, key presses and delays, then press Save macros.".into()),
            Page::Settings => (ic::SETTINGS, "Tune keyboard behavior. Changes save to your keyboard immediately.".into()),
            Page::Lighting => (ic::BRIGHT, "Change how your keyboard lights up.".into()),
            Page::Tester if locked && self.tester.mode == TesterMode::Switches => (ic::LOCK, "Testing switches needs the keyboard unlocked. Press Unlock in the left panel when you are ready.".into()),
            Page::Tester => (ic::DIAG, "Press keys on your keyboard. Each key you press lights up here.".into()),
            Page::Toolbox => (ic::SAVE, "Flash new firmware. Put the keyboard in bootloader mode, choose the file, press Flash.".into()),
            Page::Prefs => (ic::THEME, "How Vial looks and behaves. Changes are saved right away.".into()),
            Page::Battery => (ic::BATTERY, "Wireless battery levels for detected keyboards, mice, headsets, and controllers.".into()),
        };
        (i, text.into(), Kind::Info)
    }


    fn recorded_code(&self, e: &KeyDownEvent) -> Option<u16> {
        let k = e.keystroke.key.as_str();
        let name = match k {
            "enter" => "KC_ENTER".to_owned(),
            "backspace" => "KC_BSPC".into(),
            "tab" => "KC_TAB".into(),
            "space" => "KC_SPC".into(),
            "delete" => "KC_DEL".into(),
            "left" | "right" | "up" | "down" => format!("KC_{}", k.to_uppercase()),
            "-" => "KC_MINS".into(),
            "=" => "KC_EQL".into(),
            "," => "KC_COMM".into(),
            "." => "KC_DOT".into(),
            "/" => "KC_SLSH".into(),
            ";" => "KC_SCLN".into(),
            "'" => "KC_QUOT".into(),
            "[" => "KC_LBRC".into(),
            "]" => "KC_RBRC".into(),
            "\\" => "KC_BSLS".into(),
            "`" => "KC_GRV".into(),
            c if c.len() == 1 || (c.starts_with('f') && c[1..].parse::<u8>().is_ok()) => format!("KC_{}", c.to_uppercase()),
            _ => return None,
        };
        let p = self.view.as_ref()?.proto();
        let mut text = name;
        let m = &e.keystroke.modifiers;
        for (on, wrap) in [(m.shift, "LSFT"), (m.control, "LCTL"), (m.alt, "LALT")] {
            if on {
                text = format!("{wrap}({text})");
            }
        }
        p.parse(&text)
    }

    fn copy_layer(&mut self) {
        let Some(v) = &self.view else { return };
        let raw: Vec<u16> = v.keys.iter().map(|k| v.snap.keycode(self.layer, k)).collect();
        let geom: Vec<(f32, f32, u16)> = v.keys.iter().map(|k| (k.x + k.w * 0.5, k.y + k.h * 0.5, v.snap.keycode(self.layer, k))).collect();
        self.layer_clip = Some((raw, geom));
        let n = self.layer;
        self.say(Kind::Ok, format!("Layer {n} copied. Open another layer and press Paste layer."));
    }


    fn set_layer_keys(&mut self, cx: &mut Context<Self>, layer: usize, changes: Vec<(Key, u16)>, done: String) {
        let Some(v) = self.view.as_mut() else { return };
        for (k, c) in &changes {
            v.snap.set(layer, k, *c);
        }
        self.layer_changed = self.t;
        self.write(cx, done, move |kb| {
            for (k, c) in &changes {
                kb.set_key(layer, k, *c)?;
            }
            Ok(())
        });
    }

    fn paste_layer(&mut self, cx: &mut Context<Self>) {
        let Some((raw, geom)) = self.layer_clip.clone() else {
            self.say(Kind::Warn, "Copy a layer first.");
            return;
        };
        let Some(v) = &self.view else { return };
        let changes: Vec<(Key, u16)> = if v.keys.len() == raw.len() {
            v.keys.iter().cloned().zip(raw).collect()
        } else {
            v.keys
                .iter()
                .filter_map(|k| {
                    let (cx, cy) = (k.x + k.w * 0.5, k.y + k.h * 0.5);
                    geom.iter()
                        .min_by(|a, b| ((a.0 - cx).hypot(a.1 - cy)).total_cmp(&((b.0 - cx).hypot(b.1 - cy))))
                        .map(|m| (k.clone(), m.2))
                })
                .collect()
        };
        let layer = self.layer;
        self.set_layer_keys(cx, layer, changes, format!("Pasted into layer {layer}."));
    }


    fn reset_layer(&mut self, cx: &mut Context<Self>) {
        if self.t - self.reset_armed > 4.0 {
            self.reset_armed = self.t;
            self.say(Kind::Warn, "Click Reset layer again to put this layer back to how it was when you connected.");
            return;
        }
        self.reset_armed = -10.0;
        let (Some(v), Some(orig)) = (&self.view, &self.original) else { return };
        let layer = self.layer;
        let changes: Vec<(Key, u16)> = v.keys.iter().filter(|k| orig.keycode(layer, k) != v.snap.keycode(layer, k)).map(|k| (k.clone(), orig.keycode(layer, k))).collect();
        if changes.is_empty() {
            self.say(Kind::Info, "This layer is already as it was.");
            return;
        }
        self.set_layer_keys(cx, layer, changes, format!("Layer {layer} is back to its original keys."));
    }

    fn apply_preset(&mut self, i: usize, cx: &mut Context<Self>) {
        let Some(v) = &self.view else { return };
        let preset = &presets::ALL[i];
        if preset.upper_only && self.layer == 0 {
            self.say(Kind::Warn, "That recipe is for a layer you hold. Pick Layer 1 or higher first, so your normal typing stays untouched.");
            return;
        }
        let c = presets::changes(preset, v.proto(), &v.keys, &v.snap, self.layer);
        if c.is_empty() {
            self.say(Kind::Info, "Nothing to change: this layer already does that.");
            return;
        }
        let changes: Vec<(Key, u16)> = c.into_iter().map(|(ki, code)| (v.keys[ki].clone(), code)).collect();
        let (layer, n) = (self.layer, changes.len());
        self.set_layer_keys(cx, layer, changes, format!("Applied \"{}\" to layer {layer} ({n} keys).", preset.name));
    }


    pub fn sync_peek(&mut self, cx: &mut Context<Self>) {
        if !self.settings.keypeek || self.view.is_none() {
            self.peek_listener = None;
            self.peek_keys = None;
            if let Some(w) = self.peek_win.take() {
                let _ = w.update(cx, |_, window, _| window.remove_window());
            }
            return;
        }

        if self.peek_keys.is_none() {
            self.peek_keys = Some(keystate::Poller::start(self.peek.clone()));
        }
        let device = self.device.clone().filter(|_| self.view.as_ref().is_some_and(|v| !v.demo));
        match device {
            Some(info) if self.peek_listener.as_ref().is_none_or(|(p, _)| *p != info.path) => {
                if let Ok(mut p) = self.peek.lock() {
                    p.live = false;
                    p.pressed.clear();
                }
                self.peek_listener = Some((info.path.clone(), vial_core::peek::Listener::start(info.path, self.peek.clone())));
            }
            None => self.peek_listener = None,
            _ => {}
        }
        self.open_peek_window(cx);
    }



    fn open_peek_window(&mut self, cx: &mut Context<Self>) -> bool {
        if self.peek_win.is_some() || self.peek_opening {
            return false;
        }
        self.peek_opening = true;
        let me = cx.entity();
        cx.defer(move |cx| {
            let handle = keypeek::open(&me, cx);
            me.update(cx, |s, _| {
                s.peek_opening = false;
                s.peek_win = handle;
            });
        });
        true
    }


    pub fn hide_to_tray(&mut self, cx: &mut Context<Self>) {
        if cfg!(windows) && self.hwnd != 0 {
            tray::hide(self.hwnd);
        } else {
            cx.quit();
        }
    }


    pub fn go_layer(&mut self, l: usize) {
        if self.layer != l {
            self.layer = l;
            self.layer_changed = self.t;
        }
    }

    fn move_selection(&mut self, dx: f32, dy: f32) {
        let centers: Vec<(KeyRef, Pt)> = self.faces.iter().filter_map(|f| f.hit.filter(|_| f.label.is_some()).map(|h| (h, { let b = scene::bbox(&f.poly); ((b.0 + b.2) / 2.0, (b.1 + b.3) / 2.0) }))).collect();
        let Some(cur) = self.sel.or(self.hover).and_then(|s| centers.iter().find(|c| c.0 == s)).map(|c| c.1) else {
            self.sel = centers.first().map(|c| c.0);
            return;
        };
        let best = centers
            .iter()
            .filter(|c| Some(c.0) != self.sel)
            .filter(|c| (c.1.0 - cur.0) * dx + (c.1.1 - cur.1) * dy > 4.0)
            .min_by(|a, b| {
                let score = |c: &(KeyRef, Pt)| { let (ax, ay) = ((c.1.0 - cur.0) * dx + (c.1.1 - cur.1) * dy, (c.1.0 - cur.0) * dy.abs() + (c.1.1 - cur.1) * dx.abs()); ax + ay.abs() * 2.5 };
                score(a).total_cmp(&score(b))
            });
        if let Some(b) = best {
            self.sel = Some(b.0);
            self.zoom_mul = 1.0;
            self.go_layer(b.0.0);
            self.slot = Slot::Key;
        }
    }

    fn on_key(&mut self, e: &KeyDownEvent, cx: &mut Context<Self>) {
        if self.recovery.is_some() {
            if e.keystroke.key == "escape" { self.cancel_recovery(); cx.notify(); }
            return;
        }
        self.last_activity = self.t;
        let k = e.keystroke.key.as_str();
        if self.page == Page::Settings && self.kc_edit.name_edit {
            let control = e.keystroke.modifiers.control || e.keystroke.modifiers.platform;
            match k {
                "escape" => {
                    self.kc_edit.name_edit = false;
                    if let Some(p) = self.view.as_ref().and_then(|v| v.ex.keychron.as_ref()).and_then(|k| k.he_data.as_ref()) { self.kc_edit.name = p.name.clone(); }
                }
                "enter" => {
                    self.kc_edit.name_edit = false;
                    let name = self.kc_edit.name.clone();
                    self.write(cx, "Name applied. Save the HE profile to keep it.", move |kb| kb.keychron_name_he_profile(&name));
                }
                "backspace" => { self.kc_edit.name.pop(); }
                "a" if control => self.kc_edit.name.clear(),
                "v" if control => {
                    if let Some(text) = cx.read_from_clipboard().and_then(|c| c.text()) {
                        for ch in text.chars().filter(|c| !c.is_control()) {
                            if self.kc_edit.name.len() + ch.len_utf8() > 28 { break; }
                            self.kc_edit.name.push(ch);
                        }
                    }
                }
                _ if !control => {
                    let text = if k == "space" { Some(" ") } else { e.keystroke.key_char.as_deref() };
                    if let Some(text) = text {
                        for ch in text.chars().filter(|c| !c.is_control()) {
                            if self.kc_edit.name.len() + ch.len_utf8() > 28 { break; }
                            self.kc_edit.name.push(ch);
                        }
                    }
                }
                _ => {}
            }
            cx.notify();
            return;
        }
        if self.page == Page::Tester && self.tester.mode == TesterMode::Typing {
            self.tester_key(k, true);
            cx.notify();
            return;
        }
        if self.recording && self.page == Page::Macros {
            if k == "escape" {
                self.recording = false;
                self.record_down = None;
                self.say(Kind::Ok, "Recording stopped.");
            } else if self.record_down.is_none() && let Some(code) = self.recorded_code(e) {
                self.record_down = Some((code, self.t));
            }
            cx.notify();
            return;
        }
        if self.any_focus && self.group == "any" && self.picks_keys() {
            match k {
                "backspace" => {
                    self.any_text.pop();
                }
                "enter" => {
                    if let Some(c) = self.view.as_ref().and_then(|v| v.proto().parse(&self.any_text)) {
                        self.assign_raw(c, cx);
                    }
                }
                "escape" => self.any_focus = false,
                "space" => self.any_text.push(' '),
                _ => {
                    if let Some(c) = e.keystroke.key_char.as_deref().filter(|c| c.chars().all(|ch| !ch.is_control())) {
                        self.any_text.push_str(c);
                    }
                }
            }
            cx.notify();
            return;
        }
        if let Some((dev_key, mut buf)) = self.battery_rename.take() {
            match k {
                "escape" => {}
                "enter" => {
                    let trimmed = buf.trim().to_owned();
                    if trimmed.is_empty() {
                        self.settings.battery_names.remove(&dev_key);
                    } else {
                        self.settings.battery_names.insert(dev_key, trimmed);
                    }
                    self.settings.save();
                    self.sync_battery_tray();
                }
                "backspace" => {
                    buf.pop();
                    self.battery_rename = Some((dev_key, buf));
                }
                "space" => {
                    buf.push(' ');
                    self.battery_rename = Some((dev_key, buf));
                }
                _ => {
                    if !e.keystroke.modifiers.control
                        && !e.keystroke.modifiers.platform
                        && let Some(c) = e.keystroke.key_char.as_deref().filter(|c| c.chars().all(|ch| !ch.is_control()))
                    {
                        buf.push_str(c);
                    }
                    self.battery_rename = Some((dev_key, buf));
                }
            }
            cx.notify();
            return;
        }
        if self.changelog_open && k == "escape" {
            self.changelog_open = false;
            cx.notify();
            return;
        }
        if self.star_prompt && k == "escape" {
            self.star_prompt = false;
            cx.notify();
            return;
        }
        if let Some(step) = self.tutorial {
            match k {
                "escape" => self.finish_tutorial(cx),
                "left" => self.tutorial_go(step.saturating_sub(1), cx),
                "right" | "enter" | "space" => self.tutorial_go(step + 1, cx),
                _ => {}
            }
            return;
        }
        if let Some((_, buf)) = self.macro_editor.as_mut() {
            let mut changed = false;
            match k {
                "v" if e.keystroke.modifiers.control || e.keystroke.modifiers.platform => {
                    if let Some(clip) = cx.read_from_clipboard().and_then(|c| c.text()) {
                        buf.push_str(&clip);
                        changed = true;
                    }
                }
                "c" if e.keystroke.modifiers.control || e.keystroke.modifiers.platform => {
                    cx.write_to_clipboard(ClipboardItem::new_string(buf.clone()));
                }
                "a" if e.keystroke.modifiers.control || e.keystroke.modifiers.platform => {
                    buf.clear();
                    changed = true;
                }
                "backspace" => {
                    changed = buf.pop().is_some();
                }
                "enter" => {
                    buf.push('\n');
                    changed = true;
                }
                "tab" => {
                    buf.push_str("  ");
                    changed = true;
                }
                "space" => {
                    buf.push(' ');
                    changed = true;
                }
                "escape" => {
                    self.macro_editor = None;
                    self.macro_editor_err = None;
                }
                _ => {
                    if !e.keystroke.modifiers.control
                        && !e.keystroke.modifiers.platform
                        && let Some(c) = e.keystroke.key_char.as_deref().filter(|c| c.chars().all(|ch| !ch.is_control()))
                    {
                        buf.push_str(c);
                        changed = true;
                    }
                }
            }
            if changed {
                self.macro_editor_err = None;
            }
            cx.notify();
            return;
        }
        if let (Some((m, ai)), Some(d)) = (self.editing_text, self.draft.as_mut()) {
            if let Some(MacroAction::Text(t)) = d.get_mut(m).and_then(|x| x.get_mut(ai)) {
                match k {
                    "v" if e.keystroke.modifiers.control || e.keystroke.modifiers.platform => {
                        let clip = cx.read_from_clipboard().and_then(|c| c.text()).unwrap_or_default();
                        t.extend(clip.chars().filter(|c| !c.is_control()));
                    }
                    "backspace" => {
                        t.pop();
                    }
                    "enter" | "escape" => self.editing_text = None,
                    "space" => t.push(' '),
                    _ => {
                        if let Some(c) = e.keystroke.key_char.as_deref().filter(|c| c.chars().all(|ch| !ch.is_control())) {
                            t.push_str(c);
                        }
                    }
                }
                cx.notify();
                return;
            }
        }
        if self.key_search_focus && self.picks_keys() {
            match k {
                "backspace" => {
                    self.key_search.pop();
                }
                "escape" | "enter" => self.key_search_focus = false,
                "space" => self.key_search.push(' '),
                _ => {
                    if let Some(c) = e.keystroke.key_char.as_deref().filter(|c| c.chars().all(|ch| !ch.is_control())) {
                        self.key_search.push_str(c);
                    }
                }
            }
            cx.notify();
            return;
        }
        if (e.keystroke.modifiers.control || e.keystroke.modifiers.platform) && !e.keystroke.modifiers.alt {
            match k {
                #[cfg(target_os = "macos")]
                "q" if e.keystroke.modifiers.platform => {
                    cx.quit();
                    return;
                }
                "f" if self.picks_keys() => {
                    self.key_search_focus = true;
                    cx.notify();
                    return;
                }
                "o" => {
                    self.load_file(cx);
                    return;
                }
                "s" => {
                    self.save_file(cx);
                    return;
                }
                "p" => {
                    self.export_pdf(cx);
                    return;
                }
                "z" if !e.keystroke.modifiers.shift => {
                    if let Some((layer, key, prev, next)) = self.undo_stack.pop()
                        && let Some(view) = self.view.as_mut()
                    {
                        view.snap.set(layer, &key, prev);
                        if let Some(ki) = view.keys.iter().position(|k| k.target == key.target) {
                            self.engrave = Some(((layer, ki), self.t));
                        }
                        let label = view.label(prev);
                        self.redo_stack.push((layer, key.clone(), prev, next));
                        self.say(Kind::Ok, format!("Undid change ({label})."));
                        self.write(cx, "", move |kb| kb.set_key(layer, &key, prev));
                        cx.notify();
                    }
                    return;
                }
                "z" | "y" => {
                    if let Some((layer, key, prev, next)) = self.redo_stack.pop()
                        && let Some(view) = self.view.as_mut()
                    {
                        view.snap.set(layer, &key, next);
                        if let Some(ki) = view.keys.iter().position(|k| k.target == key.target) {
                            self.engrave = Some(((layer, ki), self.t));
                        }
                        let label = view.label(next);
                        self.undo_stack.push((layer, key.clone(), prev, next));
                        self.say(Kind::Ok, format!("Redid change ({label})."));
                        self.write(cx, "", move |kb| kb.set_key(layer, &key, next));
                        cx.notify();
                    }
                    return;
                }
                _ => {
                    if let Ok(n) = k.parse::<usize>() && (1..=9).contains(&n) {
                        let layers = self.view.as_ref().map_or(0, |v| v.layers);
                        if n - 1 < layers {
                            self.go_layer(n - 1);
                            cx.notify();
                            return;
                        }
                    }
                }
            }
        }
        if self.page == Page::Keymap {
            match k {
                "left" => self.move_selection(-1.0, 0.0),
                "right" => self.move_selection(1.0, 0.0),
                "up" => self.move_selection(0.0, -1.0),
                "down" => self.move_selection(0.0, 1.0),
                "tab" => {
                    if let Some(v) = &self.view {
                        let mut order: Vec<usize> = v.placed.iter().map(|p| p.key).collect();
                        order.sort_by(|&a, &b| {
                            let (ka, kb) = (&v.keys[a], &v.keys[b]);
                            (ka.y * 2.0).round().partial_cmp(&(kb.y * 2.0).round()).unwrap_or(std::cmp::Ordering::Equal).then_with(|| ka.x.total_cmp(&kb.x))
                        });
                        if !order.is_empty() {
                            let cur = self.sel.and_then(|(l, ki)| (l == self.layer).then(|| order.iter().position(|&x| x == ki)).flatten());
                            let next = match (cur, e.keystroke.modifiers.shift) {
                                (Some(i), false) => (i + 1) % order.len(),
                                (Some(i), true) => (i + order.len() - 1) % order.len(),
                                (None, false) => 0,
                                (None, true) => order.len() - 1,
                            };
                            self.sel = Some((self.layer, order[next]));
                        }
                    }
                }
                "escape" => {
                    self.sel = None;
                    self.multi_sel.clear();
                    self.key_search_focus = false;
                    self.zoom_mul = 1.0;
                }
                "pageup" => self.go_layer(self.layer.saturating_sub(1)),
                "pagedown" => self.go_layer((self.layer + 1).min(self.view.as_ref().map_or(0, |v| v.layers.saturating_sub(1)))),
                _ => return,
            }
            cx.notify();
        }
    }
}

impl Render for VialApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.theme;
        let vp = window.viewport_size();
        let (vw, vh) = (f32::from(vp.width), f32::from(vp.height));
        let sf = window.scale_factor();
        let running = matches!(glass::state(self.hwnd), glass::GlassState::Running);
        self.glass = running;
        let bg = if self.glass { t.wash() } else { t.solid() };

        let picker_on = self.picks_keys() && !(self.page == Page::Macros && !matches!(self.slot, Slot::Macro(..)));
        let layout = layout::Layout::new(vw, vh, picker_on);
        let (cx0, cw) = (layout.x, layout.width);
        let (body_top, body_bottom) = (layout.top, layout.bottom);
        let layers = self.view.as_ref().map_or(0, |v| v.layers);
        let has_opts = self.view.as_ref().is_some_and(|v| !v.labels.is_empty());
        let toolbar_h = layout.toolbar_height(has_opts);
        let area = (cx0, body_top + toolbar_h, cw, (body_bottom - body_top - toolbar_h).max(60.0));
        self.scene_area = area;


        let show_board = matches!(self.page, Page::Keymap | Page::Tester);
        let board_area = if self.page == Page::Tester { (cx0, body_top + 44.0, cw, (body_bottom - body_top - 90.0).max(120.0)) } else { area };
        let mut faces: Arc<Vec<Face>> = match (&self.view, show_board) {
            (Some(v), true) => {
                let typed;
                let lit: &[bool] = if self.page == Page::Tester && self.tester.mode == TesterMode::Typing {
                    typed = self.tester.lit(v.proto(), &v.keys, &v.snap, true);
                    &typed
                } else {
                    &self.lit
                };
                let c = Ctx { keys: &v.keys, placed: &v.placed, area: board_area, theme: t, layer: if self.page == Page::Tester { 0 } else { self.preview_layer.unwrap_or(self.layer) }, layers: v.layers, hover: self.hover, sel: self.sel, lit, ranks: &self.ranks };
                self.scene_cache.get(&c, (self.mode == Mode::Orbit && self.page != Page::Tester).then_some(self.cam))
            }
            _ => Arc::new(vec![]),
        };

        if self.mode == Mode::Orbit && self.page == Page::Keymap && (self.sel.is_some() || self.focus_t > 0.05) {
            let top = self.layer;
            Arc::make_mut(&mut faces).retain(|f| f.owner.is_none_or(|o| o.0 == top));
        }
        let focus_box = match (self.focus_key.or(self.sel), self.focus_t > 0.001 && self.page == Page::Keymap) {
            (Some(k), true) => scene::focus(Arc::make_mut(&mut faces).as_mut_slice(), k, ease(self.focus_t), board_area, self.zoom_mul),
            _ => None,
        };
        if let Some(s) = self.sel {
            self.focus_key = Some(s);
        }


        let mut prims: Vec<Prim> = Vec::new();
        let (active_layer, lfade) = (self.layer, ease((self.t - self.layer_changed) / 0.35));
        let label_prims = |f: &Face, v: &View, sel: bool, engr: Option<f32>| -> Vec<Prim> {
            let (Some(l), Some((layer, ki))) = (&f.label, f.hit) else { return vec![] };
            let code = v.snap.keycode(layer, &v.keys[ki]);
            let mut text = self.settings.lang.relabel(code).unwrap_or_else(|| v.label(code));
            if self.settings.show_hex && !text.is_empty() {
                text = format!("{text} {code:04X}");
            }
            if text.is_empty() {
                return vec![];
            }
            let cs = legend(l, &text);
            let k = if layer == active_layer { 0.2 + 0.8 * lfade } else { 0.38 };
            let color = (t.legend(sel) & 0xFFFF_FF00) | ((t.legend(sel) & 0xFF) as f32 * k) as u32;
            match engr {
                Some(p) => engrave_prims(&cs, p, color),
                None => vec![Prim::Fill { polys: cs, color }],
            }
        };
        let engr = self.engrave.map(|(k, t0)| (k, ((self.t - t0) / 1.2).clamp(0.0, 1.0)));
        if let Some(v) = &self.view {
            for f in faces.iter() {
                prims.push(Prim::Poly { pts: f.poly.clone(), fill: f.fill, line: f.line });
                let sel = f.hit.is_some() && f.hit == self.sel;
                let e = engr.filter(|(k, _)| Some(*k) == f.hit).map(|(_, p)| p);
                prims.extend(label_prims(f, v, sel, e));
            }
            if let (Some(k), Some(b)) = (self.focus_key, focus_box) {
                let g = ease(self.focus_t);

                prims.push(Prim::Poly { pts: vec![(0.0, 0.0), (vw, 0.0), (vw, vh), (0.0, vh)], fill: a_u(0x000000, 0.66 * g), line: 0 });
                for f in faces.iter().filter(|f| f.owner == Some(k)) {
                    prims.push(Prim::Poly { pts: f.poly.clone(), fill: f.fill, line: f.line });
                    let e = engr.filter(|(kk, _)| *kk == k).map(|(_, p)| p);
                    prims.extend(label_prims(f, v, true, e));
                }
                prims.extend(frame_prims(b, g, 0.5));
            }
        }
        self.faces = faces.clone();


        let lens_of = |kr: Option<KeyRef>, slot: u8| {
            let spec = kr.and_then(|k| faces.iter().find(|f| f.hit == Some(k) && f.label.is_some())).map(|f| {
                let b = scene::bbox(&f.poly);
                glass::LensSpec { key: ((kr.unwrap().0 as u64) << 32) | kr.unwrap().1 as u64, rect: [b.0 * sf, b.1 * sf, (b.2 - b.0) * sf, (b.3 - b.1) * sf], clip: [board_area.0 * sf, board_area.1 * sf, board_area.2 * sf, board_area.3 * sf], radius: 9.0 * sf }
            });
            glass::set_lens(self.hwnd, slot, spec, true);
        };
        lens_of(if self.page == Page::Keymap { self.hover } else { None }, 0);
        lens_of(if self.page == Page::Keymap { self.sel } else { None }, 1);


        let unlock_prims: Vec<Prim> = match (&self.unlock, &self.view) {
            (Some(u), Some(v)) if !u.hidden => {
                let lit: Vec<bool> = v.keys.iter().map(|k| matches!(k.target, Target::Matrix(r, c) if u.keys.contains(&(r as u8, c as u8)))).collect();
                let ua = ((vw - 620.0) / 2.0 + 30.0, (vh - 420.0) / 2.0 + 150.0, 560.0, 170.0);
                let c = Ctx { keys: &v.keys, placed: &v.placed, area: ua, theme: t, layer: 0, layers: v.layers, hover: None, sel: None, lit: &lit, ranks: &[] };
                scene::flat(&c).into_iter().map(|f| Prim::Poly { pts: f.poly, fill: f.fill, line: f.line }).collect()
            }
            _ => vec![],
        };


        let ctl = |area: WindowControlArea, danger: bool, g: &'static str| {
            div()
                .w(px(46.0))
                .h(px(TITLEBAR))
                .flex()
                .items_center()
                .justify_center()
                .window_control_area(area)
                .hover(move |s| s.bg(rgba(if danger { 0xE81123FF } else { t.panel_hover() })))
                .child(icon(g, 11.0, rgba(t.text())))
        };
        let theme_label = match self.settings.theme {
            ThemeMode::Auto => "Match system",
            ThemeMode::Dark => "Black",
            ThemeMode::Light => "White",
        };
        let titlebar = div()
            .absolute()
            .top_0()
            .left_0()
            .w_full()
            .h(px(TITLEBAR))
            .flex()
            .items_center()

            .child(
                div()
                    .flex()
                    .flex_1()
                    .h_full()
                    .items_center()
                    .min_w(px(0.0))
                .overflow_hidden()
                .window_control_area(WindowControlArea::Drag)
                    .child(div().ml_3().mr_3().size(px(30.0)).flex().items_center().justify_center().when(!t.dark, |d| d.rounded(px(8.0)).bg(rgba(0x0A0A0BFF))).child(canvas(|_, _, _| (), |b, _, w, _| icon::paint(w, f32::from(b.origin.x) + 12.0, f32::from(b.origin.y) + 12.0, 22.0, rgba(0xFFFFFFFF), 1.0)).size(px(24.0))))
                    .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).text_color(rgba(t.text())).child("Vial"))
                    .child(div().ml_3().min_w(px(0.0)).truncate().text_sm().text_color(rgba(t.muted())).child(self.view.as_ref().map(|v| v.name.clone()).unwrap_or_default())),
            )
            .child(tap(chip(t, Some(ic::THEME), theme_label, false).id("theme").mr_2(), cx, |s, _| s.cycle_theme()))
            .child(ctl(WindowControlArea::Min, false, ic::MIN))
            .child(ctl(WindowControlArea::Max, false, ic::SQUARE))
            .child(ctl(WindowControlArea::Close, true, ic::CLOSE).id("close").on_click(cx.listener(|s, _, _, cx| s.hide_to_tray(cx))));


        let mut dev_list = div().w_full().min_w(px(0.0)).flex().flex_col().gap_1();
        if self.tutorial.is_none() {
            for d in self.devices.clone() {
                let on = self.device.as_ref().is_some_and(|cur| cur.path == d.path);
                let info = d.clone();
                let title = d.title.clone();
                dev_list = dev_list.child(tap(chip(t, Some(ic::DEVICE), d.title.clone(), on).id(format!("{:?}", d.path))
                    .w_full().min_w(px(0.0)).overflow_hidden()
                    .on_hover(cx.listener(move |s, hovered: &bool, _, cx| {
                        s.device_tip = if *hovered { Some(title.clone()) } else { None };
                        cx.notify();
                    })), cx, move |s, cx| {
                    s.auto_connect = false;
                    s.connect(info.clone(), cx)
                }));
            }
        }
        if self.settings.show_demo || self.tutorial.is_some() {
            let demo_on = self.view.as_ref().is_some_and(|v| v.demo);
            dev_list = dev_list.child(tap(chip(t, Some(ic::KEYBOARD), "Demo keyboard", demo_on).id("demo"), cx, |s, cx| {
                s.auto_connect = false;
                s.use_keyboard(Keyboard::demo());
        if s.changelog_open {
            s.open_changelog(cx);
        }
        s.sync_battery_widget(cx);

        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(2)).await;
            loop {
                let ok = this.update(cx, |s, cx| {
                    if s.settings.battery_enabled {
                        s.refresh_batteries(false, cx);
                    }
                });
                if ok.is_err() {
                    break;
                }
                cx.background_executor().timer(Duration::from_secs(60)).await;
            }
        })
        .detach();
                s.device = None;
                s.sync_peek(cx);
                s.say(Kind::Info, "Showing the demo keyboard.");
            }));
        }
        let counts = |p: Page| -> Option<usize> {
            let e = &self.view.as_ref()?.ex;
            Some(match p {
                Page::Macros => e.macros.len(),
                Page::TapDance => e.tap_dance.len(),
                Page::Combos => e.combos.len(),
                Page::Overrides => e.overrides.len(),
                Page::AltRepeat => e.alt_repeat.len(),
                Page::Settings => e.settings.len().max(usize::from(e.keychron.is_some())),
                Page::Lighting => usize::from(e.lighting.any() || e.via_rgb_matrix.is_some() || e.keychron.as_ref().is_some_and(|k| k.rgb.is_some())),
                _ => 1,
            })
        };
        let mut nav = div().flex().flex_col().gap_1();
        let low_bat = self.lowest_battery();
        for p in Page::ALL.into_iter().filter(|p| (*p != Page::Toolbox || self.settings.toolbox) && (*p != Page::Battery || self.settings.battery_enabled)) {
            let on = self.page == p;
            let empty = counts(p) == Some(0);
            let ink = rgba(if on { t.on_ink() } else if empty { t.muted() } else { t.text() });
            let nav_tip: &'static str = match p {
                Page::Keymap => "Edit layers, assign keys, and inspect the 3D board",
                Page::Macros => "Build text/key macros, record live, or edit JSON via pencil icon",
                Page::TapDance => "Assign tap, hold, double-tap, and tap-hold actions to one key",
                Page::Combos => "Trigger a keycode by pressing multiple keys together",
                Page::Overrides => "Change a key's output when specific modifiers are held",
                Page::AltRepeat => "Customize alternate repeat-key pairs",
                Page::Settings => "Tune QMK firmware settings and supported Keychron controls",
                Page::Lighting => "Adjust VialRGB, underglow, and backlight",
                Page::Tester => "Test keys live in Typing mode or raw PCB switches in Matrix mode",
                Page::Battery => "Monitor battery levels for wireless keyboards, mice, headsets, and controllers",
                Page::Toolbox => "Flash firmware, convert QMK folders, or extract vial.json",
                Page::Prefs => "Layouts, KeyPeek overlay, battery monitor, auto-lock, updates, and replay tutorial",
            };
            let bat_badge = if p == Page::Battery { low_bat.map(|b| format!("{b}%")) } else { None };
            nav = nav.child(
                tap(
                    div()
                        .id(("nav", p as usize))
                        .px_3()
                        .h(px(28.0))
                        .flex()
                        .items_center()
                        .gap_3()
                        .rounded_lg()
                        .cursor_pointer()
                        .text_sm()
                        .text_color(ink)
                        .bg(rgba(if on { t.chip_on() } else { 0 }))
                        .hover(move |s| if on { s } else { s.bg(rgba(t.panel())) })
                        .on_hover(cx.listener(move |s, h: &bool, _, cx| {
                            if *h {
                                s.tip = Some(nav_tip);
                            } else if s.tip == Some(nav_tip) {
                                s.tip = None;
                            }
                            cx.notify();
                        }))
                        .child(icon(p.icon(), 16.0, ink))
                        .child(div().flex_1().child(p.name()))
                        .when_some(bat_badge, |d, b| d.child(div().text_xs().text_color(if low_bat.is_some_and(|x| x <= self.settings.battery_low_pct) { rgba(0xFF5C5CFF) } else { ink }).child(b)))
                        .when(empty, |d| d.child(div().text_xs().child("n/a"))),
                    cx,
                    move |s, cx| s.set_page(p, cx),
                ),
            );
        }
        let unlocked = self.view.as_ref().is_none_or(|v| v.ex.unlocked);
        let sidebar = div()
            .id("sidebar")
            .absolute()
            .left_0()
            .top(px(TITLEBAR))
            .w(px(layout.sidebar))
            .h(px(vh - TITLEBAR))
            .p_4()
            .flex()
            .flex_col()
            .gap_3()
            .overflow_y_scroll()
            .child(ui::caption(t, "KEYBOARD"))
            .child(dev_list)
            .child(ui::caption(t, "CONFIGURE"))
            .child(nav)
            .child(div().flex_1())
            .child(ui::caption(t, "FILES AND SECURITY"))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .flex()
                            .gap_1()
                            .child(tap(chip(t, Some(ic::SAVE), "Save", false).id("save").flex_1().on_hover(cx.listener(|s, h: &bool, _, cx| {
                                s.tip = if *h { Some("Save layout backup (.vil or .json) · Ctrl+S") } else if s.tip == Some("Save layout backup (.vil or .json) · Ctrl+S") { None } else { s.tip };
                                cx.notify();
                            })), cx, |s, cx| s.save_file(cx)))
                            .child(tap(chip(t, Some(ic::OPEN), "Load", false).id("load").flex_1().on_hover(cx.listener(|s, h: &bool, _, cx| {
                                s.tip = if *h { Some("Load a .vil or VIA .json layout · Ctrl+O") } else if s.tip == Some("Load a .vil or VIA .json layout · Ctrl+O") { None } else { s.tip };
                                cx.notify();
                            })), cx, |s, cx| s.load_file(cx))),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_1()
                            .child(tap(chip(t, Some(ic::COPY), "PDF", false).id("pdf").flex_1().on_hover(cx.listener(|s, h: &bool, _, cx| {
                                s.tip = if *h { Some("Export printable keymap PDF") } else if s.tip == Some("Export printable keymap PDF") { None } else { s.tip };
                                cx.notify();
                            })), cx, |s, cx| s.export_pdf(cx)))
                            .child(tap(chip(t, Some(ic::COPY), "SVG", false).id("svg").flex_1().on_hover(cx.listener(|s, h: &bool, _, cx| {
                                s.tip = if *h { Some("Export crisp vector SVG keymap diagram") } else if s.tip == Some("Export crisp vector SVG keymap diagram") { None } else { s.tip };
                                cx.notify();
                            })), cx, |s, cx| s.export_svg(cx))),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_1()
                            .child(tap(chip(t, None, "keymap.c", false).id("export-c").flex_1().on_hover(cx.listener(|s, h: &bool, _, cx| {
                                s.tip = if *h { Some("Generate QMK keymap.c source from current layout") } else if s.tip == Some("Generate QMK keymap.c source from current layout") { None } else { s.tip };
                                cx.notify();
                            })), cx, |s, cx| s.export_c(cx)))
                            .child(tap(chip(t, None, "vial.json", false).id("export-vial").flex_1().on_hover(cx.listener(|s, h: &bool, _, cx| {
                                s.tip = if *h { Some("Export this keyboard's vial.json definition") } else if s.tip == Some("Export this keyboard's vial.json definition") { None } else { s.tip };
                                cx.notify();
                            })), cx, |s, cx| s.export_vial_json(cx))),
                    )
                    .child(if unlocked {
                        tap(chip(t, Some(ic::UNLOCK), "Unlocked · lock now", false).id("lock").on_hover(cx.listener(|s, h: &bool, _, cx| {
                            s.tip = if *h { Some("Lock keyboard to prevent macro/matrix changes") } else if s.tip == Some("Lock keyboard to prevent macro/matrix changes") { None } else { s.tip };
                            cx.notify();
                        })), cx, |s, cx| {
                            if s.kb.is_some() {
                                if let Some(v) = &mut s.view {
                                    v.ex.unlocked = v.demo;
                                }
                                s.write(cx, "Locked again.", move |k| if k.demo { Ok(()) } else { k.lock() });
                            }
                        })
                    } else {
                        tap(chip(t, Some(ic::LOCK), "Locked · unlock", false).id("unlock").on_hover(cx.listener(|s, h: &bool, _, cx| {
                            s.tip = if *h { Some("Unlock keyboard to save macros and test matrix switches") } else if s.tip == Some("Unlock keyboard to save macros and test matrix switches") { None } else { s.tip };
                            cx.notify();
                        })), cx, |s, cx| s.ask_unlock(cx))
                    }),
            );


        let (gi, gtext, gkind) = self.guide();
        let accent = match gkind {
            Kind::Info => rgba(t.text()),
            Kind::Ok => rgba(t.text()),
            Kind::Warn => rgba(0xFFC83DFF),
            Kind::Err => rgba(0xFF5C5CFF),
        };
        let banner = div()
            .absolute()
            .left(px(cx0))
            .top(px(TITLEBAR + 8.0))
            .w(px(cw))
            .h(px(52.0))
            .px_4()
            .flex()
            .items_center()
            .gap_3()
            .rounded_xl()
            .bg(rgba(t.panel()))
            .border_1()
            .border_color(rgba(t.border()))
            .child(div().w(px(4.0)).h(px(28.0)).rounded_full().bg(rgba(t.text())))
            .child(icon(gi, 20.0, accent))
            .child(div().flex_1().min_w(px(0.0)).whitespace_normal().text_sm().font_weight(FontWeight::MEDIUM).text_color(rgba(t.text())).child(gtext));


        let body = match self.page {
            Page::Keymap => self.keymap_toolbar(cx, cx0, body_top, cw, layers),
            Page::Tester => self.page_tester(cx, (cx0, body_top, cw, body_bottom - body_top)),
            Page::Battery => self.page_battery(cx, (cx0, body_top, cw, body_bottom - body_top)),
            Page::Toolbox => self.page_toolbox(cx, (cx0, body_top, cw, body_bottom - body_top)),
            Page::Prefs => self.page_prefs(cx, (cx0, body_top, cw, body_bottom - body_top)),
            Page::Macros => self.page_macros(cx, (cx0, body_top, cw, body_bottom - body_top)),
            Page::TapDance => self.page_tap_dance(cx, (cx0, body_top, cw, body_bottom - body_top)),
            Page::Combos => self.page_combos(cx, (cx0, body_top, cw, body_bottom - body_top)),
            Page::Overrides => self.page_overrides(cx, (cx0, body_top, cw, body_bottom - body_top)),
            Page::AltRepeat => self.page_alt_repeat(cx, (cx0, body_top, cw, body_bottom - body_top)),
            Page::Settings => self.page_settings(cx, (cx0, body_top, cw, body_bottom - body_top)),
            Page::Lighting => self.page_lighting(cx, (cx0, body_top, cw, body_bottom - body_top)),
        };

        let picker = picker_on.then(|| self.picker(cx, cx0, vh - layout.picker, cw, layout.picker - 12.0));


        let card_shell = || {
            let cw = 620.0_f32.min((vw - 32.0).max(280.0));
            let ch = 420.0_f32.min((vh - TITLEBAR - 32.0).max(220.0));
            div()
                .id("unlock-card")
                .absolute()
                .left(px(((vw - cw) / 2.0).max(16.0)))
                .top(px(((vh - ch) / 2.0).clamp(TITLEBAR + 12.0, (vh - ch - 12.0).max(TITLEBAR + 12.0))))
                .w(px(cw))
                .h(px(ch))
                .p_5()
                .flex()
                .flex_col()
                .gap_3()
                .rounded_2xl()
                .bg(rgba(if t.dark { 0x101012F2 } else { 0xFAFAFBF2 }))
                .border_2()
                .border_color(rgba(t.border()))
        };
        let card_title = |text: &'static str| div().flex().items_center().gap_3().child(icon(ic::LOCK, 24.0, rgba(t.text()))).child(div().text_xl().font_weight(FontWeight::SEMIBOLD).text_color(rgba(t.text())).child(text));
        let unlock_card = match (&self.unlock, self.unlock_ask) {
            (Some(u), _) if !u.hidden => {
                let frac = if u.max == 0 { 0.0 } else { 1.0 - f32::from(u.counter) / f32::from(u.max.max(1)) };
                Some(
                    card_shell()
                        .child(card_title("Hold the highlighted keys"))
                        .child(div().text_sm().text_color(rgba(t.muted())).child("Press and hold the highlighted keys on your keyboard until the bar fills. Your keyboard's own typing is paused until then."))
                        .child(div().flex_1())
                        .child(div().h(px(8.0)).w_full().rounded_full().bg(rgba(t.panel_hover())).child(div().h_full().w(px(560.0 * frac.clamp(0.0, 1.0))).rounded_full().bg(rgba(t.text()))))
                        .child(div().flex().justify_end().child(tap(chip(t, Some(ic::CLOSE), "Hide", false).id("unlock-hide"), cx, |s, _| {
                            if let Some(u) = &mut s.unlock {
                                u.hidden = true;
                            }
                        }))),
                )
            }
            (None, true) => Some(
                card_shell()
                    .child(card_title("Unlock your keyboard?"))
                    .child(div().text_sm().text_color(rgba(t.muted())).child("Unlocking lets Vial save macros and test switches. While it runs, your keyboard stops typing until you hold the keys it shows you. If you close Vial before finishing, unplug the keyboard and plug it back in. Only do this on a computer you trust."))
                    .child(div().flex_1())
                    .child(
                        div()
                            .flex()
                            .justify_end()
                            .gap_2()
                            .child(tap(chip(t, None, "Not now", false).id("unlock-no"), cx, |s, _| s.unlock_ask = false))
                            .child(tap(chip(t, Some(ic::UNLOCK), "Start unlock", true).id("unlock-go"), cx, |s, cx| s.begin_unlock(cx))),
                    ),
            ),
            _ => None,
        };

        let update_card = match (&self.update, self.update_prompt) {
            (UpdateState::Available(rel), true) => {
                let rel = rel.clone();
                Some(
                    card_shell()
                        .id("update-card")
                        .h(px(250.0))
                        .top(px((vh - 250.0) / 2.0))
                        .child(card_title("A new version is ready"))
                        .child(div().text_sm().text_color(rgba(t.muted())).child(format!("Vial {} is available (you have {}). Installing closes Vial, replaces the old files and reopens it.", rel.version, updater::CURRENT)))
                        .child(div().flex_1())
                        .child(
                            div()
                                .flex()
                                .justify_end()
                                .gap_2()
                                .child(tap(chip(t, None, "Later", false).id("update-no"), cx, |s, _| s.update_prompt = false))
                                .child(tap(chip(t, Some(ic::SAVE), format!("Install {}", rel.version), true).id("update-go"), cx, move |s, cx| s.install_update(rel.clone(), cx))),
                        ),
                )
            }
            _ => None,
        };

        let clip = Bounds::new(point(px(board_area.0), px(board_area.1)), size(px(board_area.2), px(board_area.3)));
        let scene = canvas(|_, _, _| (), move |_, _, window, _| window.with_content_mask(Some(ContentMask { bounds: clip }), |w| paint(w, &prims))).absolute().top_0().left_0().size_full();
        let unlock_scene = canvas(|_, _, _| (), move |_, _, window, _| paint(window, &unlock_prims)).absolute().top_0().left_0().size_full();

        div()
            .size_full()
            .relative()
            .overflow_hidden()
            .bg(rgba(bg))
            .key_context("Vial")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|s, e: &KeyDownEvent, _, cx| s.on_key(e, cx)))
            .on_key_up(cx.listener(|s, e: &KeyUpEvent, _, cx| {
                if s.recording && s.page == Page::Macros && let Some((code, t0)) = s.record_down.take() {
                    let held = s.t - t0;
                    let m = s.entry;
                    if let Some(d) = s.draft.as_mut().and_then(|d| d.get_mut(m)) {
                        if held >= 0.2 {
                            d.push(MacroAction::Down(vec![code]));
                            d.push(MacroAction::Delay(((held * 1000.0) as u32).clamp(200, 10_000)));
                            d.push(MacroAction::Up(vec![code]));
                        } else {
                            d.push(MacroAction::Tap(vec![code]));
                        }
                    }
                    cx.notify();
                    return;
                }
                s.tester_key(e.keystroke.key.as_str(), false);
                cx.notify();
            }))
            .on_modifiers_changed(cx.listener(|s, e: &ModifiersChangedEvent, _, cx| {
                if s.page == Page::Tester && s.tester.mode == TesterMode::Typing {
                    let m = e.modifiers;
                    s.tester.set_mods(m.control, m.shift, m.alt, m.platform);
                    cx.notify();
                }
            }))
            .child(scene)
            .child(sidebar)
            .child(banner)
            .child(body)
            .children(picker)
            .child(titlebar)
            .children(unlock_card)
            .children(update_card)
            .children(self.changelog_open.then(|| {
                div()
                    .id("changelog-scrim")
                    .absolute()
                    .left_0()
                    .top_0()
                    .w(px(vw))
                    .h(px(vh))
                    .bg(rgba(if t.dark { 0x000000A8 } else { 0x00000078 }))
            }))
            .children(self.changelog_open.then(|| {
                let cw = 640.0_f32.min((vw - 48.0).max(300.0));
                let ch = 480.0_f32.min((vh - TITLEBAR - 48.0).max(260.0));
                let mut list = div().id("changelog-scroll").flex_1().min_h(px(0.0)).w_full().flex().flex_col().gap_3().overflow_y_scroll();
                if self.changelog_loading {
                    list = list.child(div().text_sm().text_color(rgba(t.muted())).child("Loading releases from GitHub…"));
                } else if let Some(err) = &self.changelog_err {
                    list = list.child(div().text_sm().text_color(rgba(0xFF5C5CFF)).child(err.clone()));
                } else if self.changelog.is_empty() {
                    list = list.child(div().text_sm().text_color(rgba(t.muted())).child("No release notes found."));
                } else {
                    for (ri, rel) in self.changelog.iter().enumerate() {
                        let mut lines = div().flex().flex_col().gap_1();
                        for raw in rel.body.lines() {
                            let line = raw.trim();
                            if line.is_empty() {
                                continue;
                            }
                            let clean = line.trim_start_matches("- ").trim_start_matches("* ");
                            lines = lines.child(
                                div()
                                    .flex()
                                    .items_start()
                                    .gap_2()
                                    .child(div().text_xs().text_color(rgba(0xA3FF12FF)).child("•"))
                                    .child(div().flex_1().text_xs().text_color(rgba(t.text())).child(clean.to_owned())),
                            );
                        }
                        list = list.child(
                            div()
                                .id(("chg-rel", ri))
                                .p_3()
                                .rounded_xl()
                                .bg(rgba(t.panel()))
                                .border_1()
                                .border_color(rgba(t.border()))
                                .flex()
                                .flex_col()
                                .gap_2()
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).text_color(rgba(t.text())).child(rel.title.clone()))
                                        .child(div().text_xs().text_color(rgba(t.muted())).child(rel.date.clone())),
                                )
                                .child(lines),
                        );
                    }
                }
                div()
                    .id("changelog-card")
                    .absolute()
                    .left(px(((vw - cw) / 2.0).max(16.0)))
                    .top(px(((vh - ch) / 2.0).clamp(TITLEBAR + 16.0, (vh - ch - 16.0).max(TITLEBAR + 16.0))))
                    .w(px(cw))
                    .h(px(ch))
                    .p_5()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .rounded_2xl()
                    .bg(rgba(if t.dark { 0x101012F5 } else { 0xFAFAFBF5 }))
                    .border_2()
                    .border_color(rgba(t.border()))
                    .child(
                        div()
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_3()
                                    .child(icon(ic::INFO, 20.0, rgba(0xA3FF12FF)))
                                    .child(div().text_lg().font_weight(FontWeight::SEMIBOLD).text_color(rgba(t.text())).child(format!("What's New in Vial {}", updater::CURRENT))),
                            )
                            .child(tap(ui::round_btn(t, "×").id("chg-x"), cx, |s, _| s.changelog_open = false)),
                    )
                    .child(list)
                    .child(
                        div()
                            .flex_none()
                            .flex()
                            .justify_between()
                            .gap_2()
                            .child(tap(chip(t, Some(ic::OPEN), "View on GitHub", false).id("chg-gh"), cx, |_, _| {
                                updater::open_url(updater::RELEASES_URL);
                            }))
                            .child(tap(chip(t, Some(ic::CHECK), "Close", true).id("chg-ok"), cx, |s, _| {
                                s.changelog_open = false;
                            })),
                    )
            }))
            .children((self.star_prompt && !self.changelog_open && self.tutorial.is_none()).then(|| {
                div()
                    .id("star-scrim")
                    .absolute()
                    .left_0()
                    .top_0()
                    .w(px(vw))
                    .h(px(vh))
                    .bg(rgba(if t.dark { 0x000000A8 } else { 0x00000078 }))
            }))
            .children((self.star_prompt && !self.changelog_open && self.tutorial.is_none()).then(|| {
                let cw = 460.0_f32.min((vw - 48.0).max(280.0));
                let ch = 240.0_f32.min((vh - TITLEBAR - 48.0).max(200.0));
                div()
                    .id("star-card")
                    .absolute()
                    .left(px(((vw - cw) / 2.0).max(16.0)))
                    .top(px(((vh - ch) / 2.0).clamp(TITLEBAR + 16.0, (vh - ch - 16.0).max(TITLEBAR + 16.0))))
                    .w(px(cw))
                    .h(px(ch))
                    .p_5()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .rounded_2xl()
                    .bg(rgba(if t.dark { 0x101012F5 } else { 0xFAFAFBF5 }))
                    .border_2()
                    .border_color(rgba(0xFFC83DCC))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(icon(ic::STAR, 22.0, rgba(0xFFC83DFF)))
                            .child(div().text_lg().font_weight(FontWeight::SEMIBOLD).text_color(rgba(t.text())).child("Enjoying Vial?")),
                    )
                    .child(div().text_sm().text_color(rgba(t.muted())).child("If Vial has been helpful for your keyboards, a quick star on GitHub helps others discover the project and supports ongoing updates."))
                    .child(div().flex_1())
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .justify_end()
                            .gap_2()
                            .child(tap(chip(t, None, "Don't ask again", false).id("star-never"), cx, |s, _| {
                                s.star_prompt = false;
                                s.settings.star_dismissed = true;
                                s.settings.save();
                            }))
                            .child(tap(chip(t, None, "Maybe later", false).id("star-later"), cx, |s, _| {
                                s.star_prompt = false;
                            }))
                            .child(tap(chip(t, Some(ic::STAR), "Star on GitHub", true).id("star-go"), cx, |s, _| {
                                updater::open_url(updater::REPO_URL);
                                s.star_prompt = false;
                                s.settings.star_dismissed = true;
                                s.settings.save();
                                s.say(Kind::Ok, "Thanks for supporting Vial!");
                            })),
                    )
            }))
            .children(self.macro_editor.as_ref().map(|_| {
                div()
                    .id("macro-editor-scrim")
                    .absolute()
                    .left_0()
                    .top_0()
                    .w(px(vw))
                    .h(px(vh))
                    .bg(rgba(if t.dark { 0x000000A8 } else { 0x00000078 }))
            }))
            .children(self.macro_editor.as_ref().map(|(m, buf)| {
                let m = *m;
                let err = self.macro_editor_err.clone();
                let body_text = format!("{buf}▏");
                card_shell()
                    .id("macro-editor-card")
                    .child(div().flex().items_center().justify_between().child(div().flex().items_center().gap_3().child(icon(ic::TEXT, 22.0, rgba(t.text()))).child(div().text_xl().font_weight(FontWeight::SEMIBOLD).text_color(rgba(t.text())).child(format!("Vial macro (M{m})")))).child(tap(ui::round_btn(t, "×").id("med-close"), cx, |s, _| {
                        s.macro_editor = None;
                        s.macro_editor_err = None;
                    })))
                    .child(div().text_xs().text_color(rgba(t.muted())).child("Type or paste macro JSON (Ctrl+V). Ctrl+A clears, Esc cancels."))
                    .child(
                        div()
                            .id("med-scroll")
                            .flex_1().min_h(px(0.0)).min_w(px(0.0))
                            .w_full()
                            .p_3()
                            .rounded_xl()
                            .bg(rgba(t.panel()))
                            .border_1()
                            .border_color(rgba(if err.is_some() { 0xFF5C5CFF } else { t.border() }))
                            .overflow_y_scroll()
                            .child(div().text_sm().text_color(rgba(t.text())).child(body_text)),
                    )
                    .children(err.map(|e| div().text_xs().text_color(rgba(0xFF5C5CFF)).child(e)))
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .gap_2()
                            .child(
                                div()
                                    .flex()
                                    .gap_2()
                                    .child(tap(chip(t, Some(ic::COPY), "Copy", false).id("med-copy"), cx, |s, cx| {
                                        if let Some((_, b)) = &s.macro_editor {
                                            cx.write_to_clipboard(ClipboardItem::new_string(b.clone()));
                                            s.say(Kind::Ok, "Copied macro JSON.");
                                        }
                                    }))
                                    .child(tap(chip(t, Some(ic::PASTE), "Replace with clipboard", false).id("med-paste"), cx, |s, cx| {
                                        if let Some(clip) = cx.read_from_clipboard().and_then(|c| c.text())
                                            && let Some((_, b)) = &mut s.macro_editor
                                        {
                                            *b = clip;
                                            s.macro_editor_err = None;
                                        }
                                    })),
                            )
                            .child(
                                div()
                                    .flex()
                                    .gap_2()
                                    .child(tap(chip(t, None, "Cancel", false).id("med-cancel"), cx, |s, _| {
                                        s.macro_editor = None;
                                        s.macro_editor_err = None;
                                    }))
                                    .child(tap(chip(t, Some(ic::CHECK), "OK", true).id("med-ok"), cx, move |s, _| {
                                        let Some(proto) = s.view.as_ref().map(|v| v.vial_protocol) else { return };
                                        let Some((idx, text)) = s.macro_editor.clone() else { return };
                                        let trimmed = text.trim();
                                        let normalized = if trimmed.is_empty() { "[]" } else { trimmed };
                                        let val = match serde_json::from_str::<serde_json::Value>(normalized) {
                                            Ok(v) => v,
                                            Err(e) => {
                                                s.macro_editor_err = Some(format!("Invalid JSON: {e}"));
                                                return;
                                            }
                                        };
                                        match vial_core::macro_from_json(&val, proto) {
                                            Ok(actions) => {
                                                s.entry = idx;
                                                s.edit_draft(move |d| *d = actions);
                                                s.editing_text = None;
                                                s.slot = Slot::Key;
                                                s.macro_editor = None;
                                                s.macro_editor_err = None;
                                                s.say(Kind::Ok, format!("Updated Macro {idx} from text editor. Click Save macros to write it."));
                                            }
                                            Err(e) => s.macro_editor_err = Some(format!("Invalid macro JSON: {e}")),
                                        }
                                    })),
                            ),
                    )
            }))
            .children(self.tutorial_overlay(cx, vw, vh))
            .children(self.recovery_overlay(cx, vw, vh))
            .children(self.device_tip.as_deref().or(self.tip).map(|text| {
                div()
                    .absolute()
                    .left(px(layout.sidebar + 16.0))
                    .bottom(px(12.0))
                    .px_3()
                    .py(px(6.0))
                    .rounded_lg()
                    .bg(rgba(if t.dark { 0x101012EE } else { 0xFFFFFFEE }))
                    .border_1()
                    .border_color(rgba(t.border()))
                    .text_xs()
                    .text_color(rgba(t.text()))
                    .max_w(px((vw - layout.sidebar - 32.0).max(100.0)))
                    .child(text.to_owned())
            }))
            .child(unlock_scene)
            .on_mouse_move(cx.listener(|s, e: &MouseMoveEvent, _, cx| {
                let p = (f32::from(e.position.x), f32::from(e.position.y));
                if let Some((start, cam0)) = s.drag {
                    s.cam = Cam { yaw: cam0.yaw + (p.0 - start.0) * 0.008, pitch: (cam0.pitch - (p.1 - start.1) * 0.008).clamp(0.25, 1.45) };
                    cx.notify();
                } else if s.page == Page::Keymap || s.page == Page::Tester {
                    let (ax, ay, aw, ah) = s.scene_area;
                    let h = scene::hit(&s.faces, p).filter(|_| p.0 >= ax && p.0 <= ax + aw && p.1 >= ay && p.1 <= ay + ah);
                    if h != s.hover {
                        s.hover = h;
                        cx.notify();
                    }
                }
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|s, e: &MouseDownEvent, window, cx| {
                    s.last_activity = s.t;
                    window.focus(&s.focus, cx);
                    if s.page != Page::Keymap || s.unlock.is_some() || s.recovery.is_some() {
                        return;
                    }
                    let p = (f32::from(e.position.x), f32::from(e.position.y));
                    let (ax, ay, aw, ah) = s.scene_area;
                    let in_scene = p.0 >= ax && p.0 <= ax + aw && p.1 >= ay && p.1 <= ay + ah;

                    match scene::hit(&s.faces, p).filter(|_| in_scene) {

                        Some(kr) if s.mode == Mode::Orbit && kr.0 != s.layer => {
                            s.go_layer(kr.0);
                            s.sel = None;
                        }
                        Some(kr) => {
                            s.go_layer(kr.0);
                            if e.modifiers.control || e.modifiers.platform {
                                if let Some(pos) = s.multi_sel.iter().position(|x| *x == kr) {
                                    s.multi_sel.remove(pos);
                                } else {
                                    s.multi_sel.push(kr);
                                }
                            } else {
                                s.multi_sel.clear();
                            }
                            if s.sel != Some(kr) {
                                s.zoom_mul = 1.0;
                            }
                            s.sel = Some(kr);
                            s.slot = Slot::Key;
                        }
                        None if s.sel.is_some() && in_scene => {
                            s.sel = None;
                            s.multi_sel.clear();
                        }
                        None if s.mode == Mode::Orbit && in_scene => s.drag = Some((p, s.cam)),
                        None => {}
                    }
                    cx.notify();
                }),
            )
            .on_mouse_down(
                MouseButton::Middle,
                cx.listener(|s, e: &MouseDownEvent, _, cx| {
                    if s.page != Page::Keymap || s.unlock.is_some() || s.recovery.is_some() {
                        return;
                    }
                    let p = (f32::from(e.position.x), f32::from(e.position.y));
                    let (ax, ay, aw, ah) = s.scene_area;
                    if p.0 < ax || p.0 > ax + aw || p.1 < ay || p.1 > ay + ah {
                        return;
                    }
                    let Some(kr) = scene::hit(&s.faces, p) else { return };
                    let Some(view) = s.view.as_mut() else { return };
                    let Some(key) = view.keys.get(kr.1).cloned() else { return };
                    let idx = s.undo_stack.iter().rposition(|(l, k, _, _)| *l == kr.0 && k.target == key.target);
                    if let Some(i) = idx {
                        let (layer, key, prev, next) = s.undo_stack.remove(i);
                        view.snap.set(layer, &key, prev);
                        s.engrave = Some((kr, s.t));
                        let label = view.label(prev);
                        s.redo_stack.push((layer, key.clone(), prev, next));
                        s.say(Kind::Ok, format!("Undid key ({label})."));
                        s.write(cx, "", move |kb| kb.set_key(layer, &key, prev));
                        cx.notify();
                    }
                }),
            )
            .on_scroll(cx.listener(|s, e: &ScrollEvent, _, cx| {
                if s.page != Page::Keymap || s.sel.is_none() || s.recovery.is_some() {
                    return;
                }
                let dy = f32::from(e.delta.pixel_delta(px(20.0)).y);
                s.zoom_mul = (s.zoom_mul * (dy * 0.003).exp()).clamp(0.2, 3.0);
                if s.zoom_mul < 0.45 {
                    s.sel = None;
                    s.zoom_mul = 1.0;
                }
                cx.notify();
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|s, _, _, cx| {
                    s.drag = None;
                    cx.notify();
                }),
            )
    }
}

impl VialApp {
    fn keymap_toolbar(&self, cx: &mut Context<Self>, x: f32, y: f32, w: f32, layers: usize) -> Div {
        let t = self.theme;
        let mut layer_row = div().id("layer-scroll").min_w(px(0.0)).flex().gap_2().overflow_x_scroll();
        for i in 0..layers {
            layer_row = layer_row.child(
                tap(chip(t, None, format!("Layer {i}"), i == self.layer).id(("layer", i)), cx, move |s, _| s.go_layer(i))
                    .on_hover(cx.listener(move |s, on: &bool, _, cx| {
                        s.preview_layer = (*on).then_some(i);
                        cx.notify();
                    })),
            );
        }
        let mode_row = div()
            .flex()
            .gap_1()
            .child(tap(chip(t, Some(ic::SQUARE), "2D", self.mode == Mode::Flat).id("m2"), cx, |s, _| s.mode = Mode::Flat))
            .child(tap(chip(t, Some(ic::CUBE), "3D", self.mode == Mode::Orbit).id("m3"), cx, |s, _| s.mode = Mode::Orbit));
        let mut options_row = div().id("options-scroll").min_w(px(0.0)).flex().gap_2().overflow_x_scroll();
        if let Some(v) = &self.view {
            for (i, l) in v.labels.iter().enumerate() {
                let cur = self.kb.as_ref().and_then(|k| k.try_lock().ok().map(|k| k.layout_choice(i))).unwrap_or(0);
                let (text, next) = match l {
                    LayoutLabel::Bool(n) => (n.clone(), usize::from(cur == 0)),
                    LayoutLabel::Select(n, o) => (format!("{n}: {}", o.get(cur).cloned().unwrap_or_default()), (cur + 1) % o.len().max(1)),
                };
                options_row = options_row.child(tap(chip(t, None, text, matches!(l, LayoutLabel::Bool(_)) && cur == 1).id(("opt", i)), cx, move |s, cx| s.set_layout_choice(i, next, cx)));
            }
        }
        let zoom_out = self.sel.is_some().then(|| tap(chip(t, Some(ic::BACK), "Zoom out", false).id("zoomout"), cx, |s, _| {
            s.sel = None;
            s.zoom_mul = 1.0;
        }));
        let hint = if self.sel.is_some() { "Scroll to zoom. Esc or Zoom out to go back." } else if self.mode == Mode::Orbit { "Drag empty space to turn the board. Arrow keys move between keys." } else { "Arrow keys move between keys. Esc to go back." };
        div()
            .absolute()
            .left(px(x))
            .top(px(y))
            .w(px(w))
            .flex()
            .flex_col()
            .gap_2()
            .child(div().flex().when(w < 1000.0, |d| d.flex_col().gap_2()).justify_between().child(layer_row).child(div().id("layer-actions-scroll").min_w(px(0.0)).flex().gap_2().overflow_x_scroll().children(zoom_out).child(tap(chip(t, Some(ic::COPY), "Copy layer", false).id("lcopy"), cx, |s, _| s.copy_layer())).child(tap(chip(t, Some(ic::PASTE), "Paste layer", self.layer_clip.is_some()).id("lpaste"), cx, |s, cx| s.paste_layer(cx))).child(tap(chip(t, Some(ic::SYNC), if self.t - self.reset_armed < 4.0 { "Sure? Click again" } else { "Reset layer" }, self.t - self.reset_armed < 4.0).id("lreset"), cx, |s, cx| s.reset_layer(cx))).child(mode_row)))
            .child(div().text_xs().text_color(rgba(t.muted())).child(hint))
            .child(options_row)
    }

    fn picker(&self, cx: &mut Context<Self>, x: f32, y: f32, w: f32, h: f32) -> Div {
        let t = self.theme;
        let mut groups = div().id("picker-groups").min_w(px(0.0)).flex().gap_1().overflow_x_scroll();
        let mut all: Vec<(&'static str, &'static str)> = keycodes::GROUPS.to_vec();
        all.push(("macro", "Macros"));
        all.push(("td", "Tap Dance"));
        if self.view.as_ref().is_some_and(|v| !v.ex.custom_keys.is_empty()) {
            all.push(("custom", "Custom"));
        }
        all.push(("any", "Any"));
        all.push(("usecase", "Use cases"));
        for (id, name) in all {
            groups = groups.child(tap(chip(t, None, name, self.group == id).flex_shrink_0().id(id), cx, move |s, _| s.group = id));
        }
        let (proto, layers, ex) = match &self.view {
            Some(v) => (v.proto(), v.layers, Some(&v.ex)),
            None => (keycodes::proto(6), 0, None),
        };
        let entries: Vec<(u16, String)> = if !self.key_search.is_empty() {
            let q = self.key_search.to_lowercase();
            let mut out: Vec<(u16, String)> = proto
                .keycodes
                .iter()
                .filter(|k| !k.masked && (k.id.to_lowercase().contains(&q) || k.label.to_lowercase().contains(&q)))
                .map(|k| (k.code, if k.label.is_empty() { k.id.to_string() } else { k.label.replace('\n', " ") }))
                .collect();
            out.extend(proto.layer_keys(layers).into_iter().filter(|(_, l)| l.to_lowercase().contains(&q)));
            out.truncate(60);
            out
        } else {
            match self.group {
                "layers" => proto.layer_keys(layers),
                "macro" => (0..ex.map_or(0, |e| e.macros.len().min(128)) as u16).map(|i| (proto.macro_ + i, format!("M{i}"))).collect(),
                "custom" => ex.map(|e| e.custom_keys.iter().map(|k| (k.code, k.label.clone())).collect()).unwrap_or_default(),
                "td" => (0..ex.map_or(0, |e| e.tap_dance.len()) as u16).map(|i| (proto.td + i, format!("TD({i})"))).collect(),
                "special" => {
                    let mut v: Vec<(u16, String)> = proto.in_group("special").filter(|k| !k.masked).map(|k| (k.code, if k.label.is_empty() { k.id.to_string() } else { k.label.replace('\n', " ") })).collect();
                    v.push((0x5300, "Apple Fn".into()));
                    v
                }
                g => proto.in_group(g).filter(|k| !k.masked).map(|k| (k.code, if k.label.is_empty() { k.id.to_string() } else { k.label.replace('\n', " ") })).collect(),
            }
        };
        let visual = self.settings.visual_key_picker && self.group == "basic" && self.key_search.is_empty();
        let mut keyboard = div().flex().flex_col().gap_1().mb_3();
        if visual {
            let unit = ((w - 32.0).min(900.0) + 4.0) / 15.0;
            for (row_index, row) in picker_layout::ROWS.iter().enumerate() {
                let mut keys = div().flex().gap_1().flex_shrink_0();
                for &(code, units, label) in *row {
                    let label = self.settings.lang.relabel(code).unwrap_or_else(|| label.to_owned());
                    keys = keys.child(tap(div().id(("visual-key", code as usize)).w(px(unit * units - 4.0)).h(px(34.0)).flex_shrink_0()
                        .flex().items_center().justify_center().rounded_md().cursor_pointer().text_xs()
                        .text_color(rgba(t.text())).bg(rgba(t.panel())).border_1().border_color(rgba(t.border()))
                        .hover(move |s| s.bg(rgba(t.panel_hover()))).child(label), cx, move |s, cx| s.assign(code, cx)));
                }
                keyboard = keyboard.child(keys.id(("visual-row", row_index)));
            }
        }
        let mut grid = div().flex().flex_wrap().gap_1().content_start();
        for (n, (code, label)) in entries.into_iter().enumerate() {
            if visual && picker_layout::ROWS.iter().flat_map(|row| row.iter()).any(|key| key.0 == code) {
                continue;
            }
            grid = grid.child(tap(
                div()
                    .id(("kc", n))
                    .w(px(66.0))
                    .h(px(42.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .overflow_hidden()
                    .rounded_md()
                    .cursor_pointer()
                    .text_xs()
                    .text_color(rgba(t.text()))
                    .bg(rgba(t.panel()))
                    .border_1()
                    .border_color(rgba(t.border()))
                    .hover(move |s| s.bg(rgba(t.panel_hover())))
                    .child(label),
                cx,
                move |s, cx| s.assign(code, cx),
            ));
        }
        let grid = div().flex().flex_col().children(visual.then_some(keyboard)).child(grid);
        let parsed = proto.parse(&self.any_text);
        let any_box = div()
            .flex()
            .flex_col()
            .gap_3()
            .child(div().text_sm().text_color(rgba(t.muted())).child("Type any QMK keycode, for example KC_A, LT(1, KC_SPC), LSFT(KC_1), MT(MOD_LCTL, KC_ESC), TD(2) or 0x5C00."))
            .child(tap(
                div()
                    .id("any-box")
                    .w(px((w - 32.0).min(520.0)))
                    .h(px(44.0))
                    .px_3()
                    .flex()
                    .items_center()
                    .rounded_lg()
                    .cursor_pointer()
                    .text_base()
                    .text_color(rgba(t.text()))
                    .bg(rgba(t.panel()))
                    .border_2()
                    .border_color(if self.any_focus { rgba(t.text()) } else { rgba(t.border()) })
                    .child(if self.any_focus { format!("{}▏", self.any_text) } else if self.any_text.is_empty() { "Click here and type a keycode…".to_owned() } else { self.any_text.clone() }),
                cx,
                |s, _| s.any_focus = true,
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(div().text_sm().text_color(rgba(t.text())).child(match parsed {
                        Some(c) => format!("Sends {} (0x{c:04X})", self.view.as_ref().map_or_else(|| proto.label(c), |v| v.label(c))),
                        None if self.any_text.is_empty() => String::new(),
                        None => "Not a keycode Vial knows yet".to_owned(),
                    }))
                    .when(parsed.is_some(), |d| d.child(tap(chip(t, Some(ic::CHECK), "Use this key", true).id("any-go"), cx, move |s, cx| s.assign_raw(parsed.unwrap_or(0), cx)))),
            );
        let mut use_cases = div().flex().flex_wrap().gap_2();
        for (i, p) in presets::ALL.iter().enumerate() {
            use_cases = use_cases.child(tap(
                div()
                    .id(("preset", i))
                    .w(px((w - 32.0).min(300.0)))
                    .p_3()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .rounded_lg()
                    .cursor_pointer()
                    .bg(rgba(t.panel()))
                    .border_1()
                    .border_color(rgba(t.border()))
                    .hover(move |s| s.bg(rgba(t.panel_hover())))
                    .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).text_color(rgba(t.text())).child(p.name))
                    .child(div().text_xs().text_color(rgba(t.muted())).child(format!("{} Applies to the layer selected above.", p.about))),
                cx,
                move |s, cx| s.apply_preset(i, cx),
            ));
        }

        let w0 = self.wrap;
        let mut wrap_row = div().flex().flex_wrap().items_center().gap_2().child(ui::caption(t, "Combine with"));
        for (label, bit) in [("Ctrl", 1u8), ("Shift", 2), ("Alt", 4), ("Win", 8)] {
            wrap_row = wrap_row.child(tap(chip(t, None, label, w0.mods & bit != 0).id(("mod", bit as usize)), cx, move |s, _| s.wrap.mods ^= bit));
        }
        wrap_row = wrap_row.child(tap(chip(t, None, "Right side", w0.right).id("right"), cx, |s, _| s.wrap.right = !s.wrap.right));
        for (label, m) in [("Held together", WrapMode::Combo), ("Hold for modifier (Mod-Tap)", WrapMode::ModTap), ("Hold for layer (Layer-Tap)", WrapMode::LayerTap)] {
            wrap_row = wrap_row.child(tap(chip(t, None, label, w0.mode == m).id(("wm", m as usize)), cx, move |s, _| s.wrap.mode = if s.wrap.mode == m { WrapMode::Plain } else { m }));
        }
        if w0.mode == WrapMode::LayerTap {
            wrap_row = wrap_row
                .child(tap(ui::round_btn(t, "−").id("lt-"), cx, |s, _| s.wrap.layer = s.wrap.layer.saturating_sub(1)))
                .child(div().text_sm().text_color(rgba(t.text())).child(format!("layer {}", w0.layer)))
                .child(tap(ui::round_btn(t, "+").id("lt+"), cx, |s, _| s.wrap.layer = (s.wrap.layer + 1).min(15)));
        }
        ui::panel(t)
            .absolute()
            .left(px(x))
            .top(px(y))
            .w(px(w))
            .h(px(h))
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(icon(ic::KEYBOARD, 16.0, rgba(t.muted())))
                    .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).text_color(rgba(t.text())).child("Choose a key"))
                    .child(div().flex_1())
                    .child(
                        tap(
                            div()
                                .id("key-search")
                                .w(px(220.0))
                                .h(px(26.0))
                                .px_2()
                                .flex()
                                .items_center()
                                .rounded_md()
                                .bg(rgba(t.panel()))
                                .border_1()
                                .border_color(rgba(if self.key_search_focus { t.text() } else { t.border() }))
                                .text_xs()
                                .text_color(rgba(if self.key_search.is_empty() { t.muted() } else { t.text() }))
                                .child(if self.key_search.is_empty() { "Search keycodes… (Ctrl+F)".to_string() } else { self.key_search.clone() }),
                            cx,
                            |s, _| s.key_search_focus = !s.key_search_focus,
                        ),
                    ),
            )
            .child(div().id("picker-scroll").flex_1().min_h(px(0.0)).overflow_y_scroll()
                .child(groups.mb_2())
                .child(match self.group {
                "any" => any_box,
                "usecase" => use_cases,
                _ => grid,
            }).child(wrap_row.mt_2()))
    }
}


#[cfg(windows)]
pub fn window_id(window: &Window) -> isize {
    match HasWindowHandle::window_handle(window).map(|h| h.as_raw()) {
        Ok(RawWindowHandle::Win32(h)) => h.hwnd.get(),
        _ => 0,
    }
}

#[cfg(not(windows))]
pub fn window_id(_: &Window) -> isize {
    0
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(pos) = args.iter().position(|a| a == "--export-definition")
        && let Some(out) = args.get(pos + 1)
    {
        let res = with_hid(|api| {
            let _ = api.refresh_devices();
            let devs = vial_core::enumerate(api);
            let info = devs.first().ok_or_else(|| "no keyboard found".to_string())?;
            let kb = vial_core::open(api, info).map_err(|e| e.to_string())?;
            serde_json::to_string_pretty(&kb.definition).map_err(|e| e.to_string())
        });
        match res {
            Ok(text) => {
                if let Err(e) = std::fs::write(out, format!("{text}\n")) {
                    eprintln!("export failed: {e}");
                    std::process::exit(1);
                }
                return;
            }
            Err(e) => {
                eprintln!("export failed: {e}");
                std::process::exit(1);
            }
        }
    }
    if let Some(pos) = args.iter().position(|a| a == "--export-layout")
        && let Some(out) = args.get(pos + 1)
    {
        let res = if args.iter().any(|a| a == "--demo") {
            Ok(Keyboard::demo().save_vil())
        } else {
            with_hid(|api| {
                let _ = api.refresh_devices();
                let devs = vial_core::enumerate(api);
                let info = devs.first().ok_or_else(|| "no keyboard found".to_string())?;
                let kb = if let Some(p) = (!info.is_vial && !info.xap).then(|| profiles().into_iter().find(|p| (p.vendor_id, p.product_id) == (info.vendor_id, info.product_id))).flatten() {
                    vial_core::open_profile(api, info, &p).map_err(|e| e.to_string())?
                } else {
                    vial_core::open(api, info).map_err(|e| e.to_string())?
                };
                Ok(kb.save_vil())
            })
        };
        match res {
            Ok(text) => {
                if let Err(e) = std::fs::write(out, text) {
                    eprintln!("export failed: {e}");
                    std::process::exit(1);
                }
                return;
            }
            Err(e) => {
                eprintln!("export failed: {e}");
                std::process::exit(1);
            }
        }
    }
    if !tray::acquire_single_instance() {
        return;
    }
    gpui_kit::application().run(|cx: &mut App| {
        tray::init();
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                tray::shutdown();
                cx.quit();
            }
        })
        .detach();
        let saved_bounds = Settings::load().win_bounds;
        let display = saved_bounds.and_then(|[x, y, _, _]| cx.displays().into_iter().find(|d| {
            let b = d.bounds();
            x as f32 >= f32::from(b.origin.x) && (x as f32) < f32::from(b.origin.x + b.size.width)
                && y as f32 >= f32::from(b.origin.y) && (y as f32) < f32::from(b.origin.y + b.size.height)
        })).or_else(|| cx.primary_display());
        let available = display.map(|d| d.visible_bounds()).unwrap_or_else(|| Bounds::centered(None, size(px(1320.0), px(860.0)), cx));
        let min_w = 900.0_f32.min(f32::from(available.size.width));
        let min_h = 600.0_f32.min(f32::from(available.size.height));
        let [x, y, w, h] = saved_bounds.unwrap_or([0, 0, 1320, 860]);
        let w = (w as f32).clamp(min_w, f32::from(available.size.width));
        let h = (h as f32).clamp(min_h, f32::from(available.size.height));
        let left = f32::from(available.origin.x);
        let top = f32::from(available.origin.y);
        let right = left + f32::from(available.size.width) - w;
        let bottom = top + f32::from(available.size.height) - h;
        let (x, y) = if saved_bounds.is_some() { ((x as f32).clamp(left, right), (y as f32).clamp(top, bottom)) } else { ((left + right) / 2.0, (top + bottom) / 2.0) };
        let bounds = Bounds::new(point(px(x), px(y)), size(px(w), px(h)));
        let opts = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            is_resizable: true,
            window_min_size: Some(size(px(min_w), px(min_h))),
            window_background: if windows_compat::glass_supported() && std::env::var_os("VIAL_NO_GLASS").is_none() { WindowBackgroundAppearance::Transparent } else { WindowBackgroundAppearance::Opaque },
            titlebar: Some(TitlebarOptions { title: Some("Vial".into()), appears_transparent: true, ..Default::default() }),
            ..Default::default()
        };
        let win = cx
            .open_window(opts, |window, cx| {
                let hwnd = window_id(window);
                tray::quiet_keys(hwnd);
                let app = cx.new(|cx| VialApp::new(hwnd, cx));
                let weak = app.downgrade();
                if cfg!(windows) {
                    window.on_window_should_close(cx, move |w, cx| {
                        let b = w.bounds();
                        let _ = weak.update(cx, |s, _| {
                            s.settings.win_bounds = Some([f32::from(b.origin.x) as i32, f32::from(b.origin.y) as i32, f32::from(b.size.width) as i32, f32::from(b.size.height) as i32]);
                            s.settings.save();
                        });
                        tray::hide(hwnd);
                        false
                    });
                }
                let handle = app.read(cx).focus.clone();
                window.focus(&handle, cx);
                app
            })
            .expect("open window");

        if windows_compat::glass_supported() && std::env::var_os("VIAL_NO_GLASS").is_none() {
            cx.spawn(async move |cx| {
                cx.background_executor().timer(Duration::from_millis(500)).await;
                win.update(cx, |s, _, _| {
                    glass::attach(s.hwnd, s.theme.dark);
                    glass::shown(s.hwnd);
                })
                .ok();

                for _ in 0..40 {
                    cx.background_executor().timer(Duration::from_millis(250)).await;
                    win.update(cx, |_, _, cx| cx.notify()).ok();
                }
            })
            .detach();
        }
        cx.activate(true);
    });
}
