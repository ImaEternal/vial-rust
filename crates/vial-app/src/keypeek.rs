
use std::time::Instant;

use gpui_kit::*;
use vial_core::kle::Target;
use vial_core::peek;

use crate::scene::{self, Ctx};
use crate::tester::base;
use crate::ui::a;
use crate::{VialApp, platform, tray};

const PAD: f32 = 10.0;

const HOLD: f32 = 1.4;
const FADE: f32 = 0.7;

pub const SETUP: &str = "KeyPeek shows your layers live, but stock firmware does not report layer changes, so it needs one firmware change.\n\
Without it the overlay still lights the keys you press, on the base layer only.\n\
1. In your QMK userspace: git submodule add https://github.com/srwi/qmk-modules.git modules/srwi\n\
2. In keymap.json add: \"modules\": [\"srwi/keypeek_layer_notify\"]\n\
3. In rules.mk set: RAW_ENABLE = yes and VIA_ENABLE = yes\n\
4. Compile and flash (the QMK Toolbox tab can flash it).";

pub fn placement(app: &VialApp, screen: (f32, f32)) -> (f32, f32, f32, f32) {
    let w = (screen.0 * f32::from(app.settings.peek_size) / 100.0).clamp(300.0, screen.0);
    let h = (aspect(app) * (w - 2.0 * PAD) + 2.0 * PAD).clamp(100.0, screen.1 * 0.6);
    ((screen.0 - w) / 2.0, screen.1 - h - 110.0, w, h)
}

pub fn aspect(app: &VialApp) -> f32 {
    let Some(v) = &app.view else { return 0.36 };
    let probe = Ctx { keys: &v.keys, placed: &v.placed, area: (0.0, 0.0, 1000.0, 1000.0), theme: app.theme, layer: 0, layers: v.layers, hover: None, sel: None, lit: &[], ranks: &[] };
    let (x0, y0, x1, y1) = scene::flat(&probe).iter().map(|f| scene::bbox(&f.poly)).fold((f32::MAX, f32::MAX, f32::MIN, f32::MIN), |b, q| (b.0.min(q.0), b.1.min(q.1), b.2.max(q.2), b.3.max(q.3)));
    ((y1 - y0) / (x1 - x0).max(1.0)).clamp(0.15, 0.8)
}

pub fn boxes(app: &VialApp, area: (f32, f32, f32, f32)) -> Vec<(f32, f32, f32, f32)> {
    let Some(v) = &app.view else { return Vec::new() };
    let ctx = Ctx { keys: &v.keys, placed: &v.placed, area, theme: app.theme, layer: 0, layers: v.layers, hover: None, sel: None, lit: &[], ranks: &[] };
    let mut seen = vec![false; v.keys.len()];
    scene::flat(&ctx)
        .iter()
        .filter_map(|f| f.hit.map(|(_, ki)| (ki, scene::bbox(&f.poly))))
        .filter(|(ki, _)| !std::mem::replace(&mut seen[*ki], true))
        .map(|(_, b)| b)
        .collect()
}

pub struct PeekView {
    app: Entity<VialApp>,
    hwnd: isize,
    seen: u32,
    last: Instant,
    alpha: f32,
    visible: bool,
    glass: bool,
}

impl PeekView {
    fn new(app: Entity<VialApp>, hwnd: isize, cx: &mut Context<Self>) -> Self {
        cx.observe(&app, |_, _, cx| cx.notify()).detach();
        cx.spawn(async move |this, cx| {
            let mut ticks = 0u32;
            loop {
                cx.background_executor().timer(std::time::Duration::from_millis(33)).await;
                ticks += 1;
                let alive = this.update(cx, |s, cx| {
                    let v = s.app.read(cx).peek.lock().map_or(0, |p| p.version);
                    if v != s.seen {
                        s.seen = v;
                        s.last = Instant::now();
                        cx.notify();
                    }
                    let idle = s.last.elapsed().as_secs_f32();
                    let alpha = if idle < HOLD { 1.0 } else { (1.0 - (idle - HOLD) / FADE).max(0.0) };
                    if (alpha - s.alpha).abs() > 0.004 {
                        s.alpha = alpha;
                        cx.notify();
                    }
                    let want = alpha > 0.01 && !tray::overlay_blocked(s.app.read(cx).hwnd);
                    if want && !s.visible {
                        tray::show_quiet(s.hwnd);
                        s.visible = true;
                    } else if !want && s.visible {
                        tray::hide(s.hwnd);
                        s.visible = false;
                    }
                    if s.visible {
                        cx.notify();
                    }
                    if ticks == 15 && !s.glass && std::env::var_os("VIAL_NO_GLASS").is_none() {
                        platform::overlay_glass(s.hwnd, s.app.read(cx).theme.dark);
                        s.glass = true;
                    }
                });
                if alive.is_err() {
                    break;
                }
            }
        })
        .detach();
        Self { app, hwnd, seen: 0, last: Instant::now() - std::time::Duration::from_secs(10), alpha: 0.0, visible: true, glass: false }
    }
}

impl Render for PeekView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let app = self.app.read(cx);
        let t = app.theme;
        let st = app.peek.lock().map(|p| p.clone()).unwrap_or_default();
        let (w, h) = (f32::from(window.bounds().size.width), f32::from(window.bounds().size.height));
        let sf = window.scale_factor();
        let active = if st.live { st.active() } else { vec![0] };
        let ink = if t.dark { 0xFFFFFF } else { 0x000000 };
        let back = if t.dark { 0x101216 } else { 0xF4F6FA };
        let mut root = div().size_full().relative().opacity(self.alpha);
        let mut lenses: Vec<platform::glass::LensSpec> = Vec::new();
        if let Some(v) = &app.view {
            let ctx = Ctx { keys: &v.keys, placed: &v.placed, area: (PAD, PAD, w - 2.0 * PAD, h - 2.0 * PAD), theme: t, layer: 0, layers: v.layers, hover: None, sel: None, lit: &[], ranks: &[] };

            let mut seen = vec![false; v.keys.len()];
            for f in scene::flat(&ctx).iter().filter(|f| f.hit.is_some()) {
                let Some((_, ki)) = f.hit else { continue };
                if std::mem::replace(&mut seen[ki], true) {
                    continue;
                }
                let key = &v.keys[ki];
                let (_, code) = peek::resolve(&active, |l| v.snap.keycode(l, key), 1);
                let pressed = if st.live { matches!(key.target, Target::Matrix(r, c) if st.pressed.contains(&(r as u8, c as u8))) } else { base(v.proto(), code).is_some_and(|b| st.codes.contains(&b)) };
                let label = app.settings.lang.relabel(code).unwrap_or_else(|| v.proto().label(code));
                let (x0, y0, x1, y1) = scene::bbox(&f.poly);
                let (kw, kh) = (x1 - x0, y1 - y0);
                let n = label.chars().count().max(1) as f32;
                let size = (kh * 0.36).min((kw - 8.0) / (n * 0.62)).clamp(8.0, 26.0);
                if pressed && lenses.len() < 8 {
                    lenses.push(platform::glass::LensSpec { key: ki as u64, rect: [x0 * sf, y0 * sf, kw * sf, kh * sf], clip: [0.0, 0.0, w * sf, h * sf], radius: 9.0 * sf });
                }
                root = root.child(
                    div()
                        .absolute()
                        .left(px(x0))
                        .top(px(y0))
                        .w(px(kw))
                        .h(px(kh))
                        .rounded(px(9.0))
                        .border_1()
                        .border_color(a(if pressed { 0xA3FF12 } else { ink }, if pressed { 1.0 } else { 0.55 }))
                        .bg(a(if pressed { 0xA3FF12 } else { back }, if pressed { 0.55 } else { 0.55 }))
                        .flex()
                        .items_center()
                        .justify_center()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_size(px(size))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(a(if pressed { 0x000000 } else { ink }, 1.0))
                        .child(label),
                );
            }
        }
        if self.glass {
            for slot in 0..8u8 {
                platform::glass::set_lens(self.hwnd, slot, lenses.get(slot as usize).copied(), true);
            }
        }
        root
    }
}

pub fn open(app: &Entity<VialApp>, cx: &mut App) -> Option<WindowHandle<PeekView>> {
    let screen = cx.primary_display().map_or((1920.0, 1080.0), |d| {
        let s = d.bounds().size;
        (f32::from(s.width), f32::from(s.height))
    });
    let (x, y, w, h) = placement(app.read(cx), screen);
    let opts = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds { origin: point(px(x), px(y)), size: size(px(w), px(h)) })),
        titlebar: None,
        kind: WindowKind::PopUp,
        is_resizable: false,
        is_movable: false,
        focus: false,
        window_background: WindowBackgroundAppearance::Transparent,
        ..Default::default()
    };
    let app = app.clone();
    cx.open_window(opts, move |window, cx| {
        let hwnd = crate::window_id(window);
        platform::float(hwnd);
        tray::overlay_style(hwnd);
        tray::quiet_keys(hwnd);
        cx.new(|cx| PeekView::new(app, hwnd, cx))
    })
    .ok()
}
