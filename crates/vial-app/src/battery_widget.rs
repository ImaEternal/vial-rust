use std::time::Instant;

use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use vial_core::battery::BatteryKind;

use crate::settings::WidgetEdge;
use crate::ui::{a, ic, icon};
use crate::{VialApp, platform, tray};

const V_TAB_W: f32 = 18.0;
const V_TAB_H: f32 = 68.0;
const V_OPEN_W: f32 = 204.0;

const H_TAB_W: f32 = 68.0;
const H_TAB_H: f32 = 18.0;
const H_OPEN_H: f32 = 104.0;

fn v_open_h(count: usize) -> f32 {
    let rows = count.clamp(1, 5) as f32;
    (46.0 + rows * 44.0).clamp(96.0, 276.0)
}

fn h_open_w(count: usize) -> f32 {
    let cols = count.clamp(1, 5) as f32;
    (56.0 + cols * 144.0).clamp(220.0, 760.0)
}

fn ease_out_cubic(t: f32) -> f32 {
    let u = 1.0 - t.clamp(0.0, 1.0);
    1.0 - u * u * u
}

fn full_canvas(edge: WidgetEdge, dev_count: usize) -> (f32, f32) {
    match edge {
        WidgetEdge::Left | WidgetEdge::Right => (V_OPEN_W, v_open_h(dev_count)),
        WidgetEdge::Top | WidgetEdge::Bottom => (h_open_w(dev_count), H_OPEN_H),
    }
}

fn active_local_box(edge: WidgetEdge, full_w: f32, full_h: f32, eased: f32) -> (f32, f32, f32, f32) {
    match edge {
        WidgetEdge::Right => {
            let w = V_TAB_W + (full_w - V_TAB_W) * eased;
            let h = V_TAB_H + (full_h - V_TAB_H) * eased;
            (full_w - w, (full_h - h) / 2.0, w, h)
        }
        WidgetEdge::Left => {
            let w = V_TAB_W + (full_w - V_TAB_W) * eased;
            let h = V_TAB_H + (full_h - V_TAB_H) * eased;
            (0.0, (full_h - h) / 2.0, w, h)
        }
        WidgetEdge::Top => {
            let w = H_TAB_W + (full_w - H_TAB_W) * eased;
            let h = H_TAB_H + (full_h - H_TAB_H) * eased;
            ((full_w - w) / 2.0, 0.0, w, h)
        }
        WidgetEdge::Bottom => {
            let w = H_TAB_W + (full_w - H_TAB_W) * eased;
            let h = H_TAB_H + (full_h - H_TAB_H) * eased;
            ((full_w - w) / 2.0, full_h - h, w, h)
        }
    }
}

#[cfg(windows)]
fn anchored_rect(edge: WidgetEdge, w: i32, h: i32, mon: (i32, i32, i32, i32), work: (i32, i32, i32, i32)) -> (i32, i32, i32, i32) {
    let (ml, mt, mr, _mb) = mon;
    let (wl, wt, wr, wb) = work;
    let cx = wl + (wr - wl - w) / 2;
    let cy = (wt + ((wb - wt) as f32 * 0.44) as i32 - h / 2).clamp(wt, (wb - h).max(wt));
    let (x, y) = match edge {
        WidgetEdge::Right => (mr - w, cy),
        WidgetEdge::Left => (ml, cy),
        WidgetEdge::Top => (cx.clamp(wl, (wr - w).max(wl)), mt),
        WidgetEdge::Bottom => (cx.clamp(wl, (wr - w).max(wl)), wb - h),
    };
    (x, y, w, h)
}

#[cfg(windows)]
fn nearest_edge(cx: i32, cy: i32, mon: (i32, i32, i32, i32)) -> WidgetEdge {
    let (l, t, r, b) = mon;
    let dl = (cx - l).abs();
    let dr = (r - cx).abs();
    let dt = (cy - t).abs();
    let db = (b - cy).abs();
    let m = dl.min(dr).min(dt).min(db);
    if m == dt {
        WidgetEdge::Top
    } else if m == db {
        WidgetEdge::Bottom
    } else if m == dl {
        WidgetEdge::Left
    } else {
        WidgetEdge::Right
    }
}

#[allow(dead_code)]
pub struct BatteryWidgetView {
    app: Entity<VialApp>,
    hwnd: isize,
    visible: bool,
    blocked: bool,
    hovered: bool,
    unhover_at: Option<Instant>,
    dragging: bool,
    anim: f32,
    last_tick: Instant,
    dock_mon: ((i32, i32, i32, i32), (i32, i32, i32, i32)),
    last_rect: (i32, i32, i32, i32),
    last_clip: (i32, i32, i32, i32),
}

impl BatteryWidgetView {
    fn new(app: Entity<VialApp>, hwnd: isize, cx: &mut Context<Self>) -> Self {
        cx.observe(&app, |_, _, cx| cx.notify()).detach();
        let start = if app.read(cx).settings.battery_widget_pinned { 1.0 } else { 0.0 };
        let initial_mon = tray::primary_monitor_areas();
        cx.spawn(async move |this, cx| {
            let mut ticks = 0u32;
            loop {
                cx.background_executor().timer(std::time::Duration::from_millis(16)).await;
                ticks += 1;
                let step = this.update(cx, |s, cx| {
                    let dt = s.last_tick.elapsed().as_secs_f32().clamp(0.001, 0.05);
                    s.last_tick = Instant::now();
                    let mut snapped = false;

                    #[cfg(windows)]
                    let (mx, my) = tray::cursor_pos();

                    #[cfg(windows)]
                    {
                        if s.dragging && !tray::mouse_left_down() {
                            s.dragging = false;
                            snapped = true;
                            let areas = tray::monitor_areas(s.hwnd, true);
                            s.dock_mon = areas;
                            let next = nearest_edge(mx, my, areas.0);
                            let app_handle = s.app.clone();
                            app_handle.update(cx, |a, cx| {
                                a.settings.battery_widget_edge = next;
                                a.settings.save();
                                cx.notify();
                            });
                        }
                        if ticks == 1 || ticks % 20 == 0 {
                            s.blocked = tray::fullscreen_blocked();
                        }
                    }

                    let st = s.app.read(cx);
                    let enabled = st.settings.battery_enabled && st.settings.battery_widget;
                    let pinned = st.settings.battery_widget_pinned;
                    let edge = st.settings.battery_widget_edge;
                    let dev_count = st.merged_batteries().len();
                    let want = enabled && dev_count > 0 && !s.blocked;

                    #[cfg(windows)]
                    {
                        let (wx, wy, _, _) = s.last_rect;
                        let (cx1, cy1, cx2, cy2) = s.last_clip;
                        let inside = s.visible
                            && cx2 > cx1
                            && cy2 > cy1
                            && mx >= wx + cx1
                            && mx < wx + cx2
                            && my >= wy + cy1
                            && my < wy + cy2;
                        if inside {
                            s.hovered = true;
                            s.unhover_at = None;
                        } else if s.hovered {
                            s.hovered = false;
                            s.unhover_at = Some(Instant::now());
                        }
                    }

                    let want_open = pinned
                        || s.dragging
                        || s.hovered
                        || s.unhover_at.is_some_and(|t0| t0.elapsed().as_millis() < 180);

                    let target = if want_open { 1.0_f32 } else { 0.0_f32 };
                    let speed = if want_open { 7.0_f32 } else { 6.0_f32 };
                    let prev_anim = s.anim;
                    if (target - s.anim).abs() > 0.001 {
                        if target > s.anim {
                            s.anim = (s.anim + dt * speed).min(1.0);
                        } else {
                            s.anim = (s.anim - dt * speed).max(0.0);
                        }
                    } else {
                        s.anim = target;
                    }
                    let animating = (s.anim - prev_anim).abs() > 0.0001;

                    let mut new_rect: Option<(i32, i32, i32, i32)> = None;
                    let mut new_clip: Option<(i32, i32, i32, i32)> = None;
                    let mut show_cmd: Option<bool> = None;
                    let hwnd = s.hwnd;

                    #[cfg(windows)]
                    {
                        let sc = tray::dpi_scale(s.hwnd);
                        let (full_w, full_h) = full_canvas(edge, dev_count);
                        let w = (full_w * sc).round() as i32;
                        let h = (full_h * sc).round() as i32;
                        let rect = if s.dragging {
                            (mx - w / 2, my - h / 2, w, h)
                        } else {
                            anchored_rect(edge, w, h, s.dock_mon.0, s.dock_mon.1)
                        };
                        if rect != s.last_rect {
                            s.last_rect = rect;
                            new_rect = Some(rect);
                        }
                        let eased = ease_out_cubic(s.anim);
                        let (bx, by, bw, bh) = active_local_box(edge, full_w, full_h, eased);
                        let clip = (
                            (bx * sc).floor() as i32,
                            (by * sc).floor() as i32,
                            ((bx + bw) * sc).ceil() as i32,
                            ((by + bh) * sc).ceil() as i32,
                        );
                        if clip != s.last_clip {
                            s.last_clip = clip;
                            new_clip = Some(clip);
                        }
                        if want && !s.visible {
                            s.visible = true;
                            show_cmd = Some(true);
                        } else if !want && s.visible {
                            s.visible = false;
                            show_cmd = Some(false);
                        }
                    }

                    #[cfg(not(windows))]
                    {
                        let _ = (want, dev_count, edge, snapped);
                    }

                    if animating || snapped {
                        cx.notify();
                    }
                    (hwnd, new_rect, new_clip, show_cmd)
                });
                let Ok((hwnd, new_rect, new_clip, show_cmd)) = step else {
                    break;
                };
                #[cfg(windows)]
                {
                    if let Some((x, y, w, h)) = new_rect {
                        tray::set_rect(hwnd, x, y, w, h);
                    }
                    if let Some((x1, y1, x2, y2)) = new_clip {
                        tray::set_clip_region(hwnd, x1, y1, x2, y2);
                    }
                    match show_cmd {
                        Some(true) => tray::show_quiet(hwnd),
                        Some(false) => tray::hide(hwnd),
                        None => {}
                    }
                }
                #[cfg(not(windows))]
                let _ = (hwnd, new_rect, new_clip, show_cmd);
            }
        })
        .detach();
        Self { app, hwnd, visible: cfg!(not(windows)), blocked: false, hovered: false, unhover_at: None, dragging: false, anim: start, last_tick: Instant::now(), dock_mon: initial_mon, last_rect: (0, 0, 0, 0), last_clip: (0, 0, 0, 0) }
    }
}

impl Render for BatteryWidgetView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let app = self.app.read(cx);
        let t = app.theme;
        let low = app.settings.battery_low_pct;
        let edge = app.settings.battery_widget_edge;
        let horiz = matches!(edge, WidgetEdge::Top | WidgetEdge::Bottom);
        let pinned = app.settings.battery_widget_pinned;
        let list = app.merged_batteries();
        if list.is_empty() || !app.settings.battery_enabled || !app.settings.battery_widget {
            return div().id("bw-empty").size_full();
        }
        let min_pct = list.iter().filter_map(|d| d.percent).min();
        let tab_accent = if min_pct.is_some_and(|p| p <= low) {
            rgba(0xFF5C5CFF)
        } else if min_pct == Some(100) {
            rgba(0x52E078FF)
        } else if min_pct.is_some_and(|p| p <= 40) {
            rgba(0xFFC83DFF)
        } else {
            rgba(0xA3FF12FF)
        };

        let surface = a(if t.dark { 0x141418 } else { 0xF8F8FB }, 0.94);
        let card_bg = rgba(t.panel());
        let eased = ease_out_cubic(self.anim);
        let (full_w, full_h) = full_canvas(edge, list.len());
        let (bx, by, bw, bh) = active_local_box(edge, full_w, full_h, eased);
        let show_panel = eased > 0.25;

        #[allow(unused_mut)]
        let mut shell = div()
            .id("bw-shell")
            .size_full()
            .relative()
            .overflow_hidden();

        #[cfg(not(windows))]
        {
            shell = shell.on_hover(cx.listener(|s, on: &bool, _, cx| {
                s.hovered = *on;
                s.unhover_at = if *on { None } else { Some(Instant::now()) };
                cx.notify();
            }));
        }

        let mut box_el = div()
            .id("bw-box")
            .absolute()
            .left(px(bx))
            .top(px(by))
            .w(px(bw))
            .h(px(bh))
            .overflow_hidden()
            .bg(surface)
            .border_1()
            .border_color(rgba(t.border()))
            .when(self.dragging, |d| d.rounded_xl())
            .when(!self.dragging && edge == WidgetEdge::Right, |d| d.rounded_l_xl())
            .when(!self.dragging && edge == WidgetEdge::Left, |d| d.rounded_r_xl())
            .when(!self.dragging && edge == WidgetEdge::Top, |d| d.rounded_b_xl())
            .when(!self.dragging && edge == WidgetEdge::Bottom, |d| d.rounded_t_xl());

        if !show_panel {
            box_el = box_el
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_center()
                .child(if horiz {
                    div().w(px(34.0)).h(px(4.0)).rounded_full().bg(tab_accent)
                } else {
                    div().w(px(4.0)).h(px(34.0)).rounded_full().bg(tab_accent)
                })
                .on_mouse_down(MouseButton::Left, cx.listener(|s, _, _, cx| {
                    #[cfg(windows)]
                    {
                        s.dragging = true;
                        s.hovered = true;
                        s.unhover_at = None;
                    }
                    #[cfg(not(windows))]
                    {
                        s.hovered = !s.hovered;
                    }
                    cx.notify();
                }));
            return shell.child(box_el);
        }

        let app_for_pin = self.app.clone();
        let pin_btn = div()
            .id("bw-pin")
            .w(px(22.0))
            .h(px(22.0))
            .rounded_md()
            .cursor_pointer()
            .bg(rgba(if pinned { t.chip_on() } else { 0 }))
            .hover(move |s| if pinned { s } else { s.bg(rgba(t.panel_hover())) })
            .flex()
            .items_center()
            .justify_center()
            .child(icon(ic::PIN, 11.0, rgba(if pinned { t.on_ink() } else { t.muted() })))
            .on_mouse_down(MouseButton::Left, cx.listener(move |_, _, _, cx| {
                app_for_pin.update(cx, |s, cx| {
                    s.settings.battery_widget_pinned = !s.settings.battery_widget_pinned;
                    s.settings.save();
                    cx.notify();
                });
            }));

        let app_for_side = self.app.clone();
        let side_btn = div()
            .id("bw-side")
            .w(px(22.0))
            .h(px(22.0))
            .rounded_md()
            .cursor_pointer()
            .hover(move |s| s.bg(rgba(t.panel_hover())))
            .flex()
            .items_center()
            .justify_center()
            .child(icon(ic::SWITCH, 11.0, rgba(t.muted())))
            .on_mouse_down(MouseButton::Left, cx.listener(move |_, _, _, cx| {
                app_for_side.update(cx, |s, cx| {
                    s.settings.battery_widget_edge = s.settings.battery_widget_edge.next();
                    s.settings.save();
                    #[cfg(not(windows))]
                    s.restart_battery_widget(cx);
                    cx.notify();
                });
            }));

        let drag_title = div()
            .id("bw-drag")
            .flex_1()
            .min_w(px(0.0))
            .cursor_pointer()
            .flex()
            .items_center()
            .gap_1()
            .on_mouse_down(MouseButton::Left, cx.listener(|s, _, _, cx| {
                #[cfg(windows)]
                {
                    s.dragging = true;
                    s.hovered = true;
                    s.unhover_at = None;
                    cx.notify();
                }
            }))
            .child(icon(ic::BATTERY, 12.0, tab_accent))
            .child(div().text_xs().font_weight(FontWeight::SEMIBOLD).text_color(rgba(t.text())).child("Battery"));

        let header = div()
            .id("bw-header")
            .flex()
            .items_center()
            .justify_between()
            .gap_2()
            .child(drag_title)
            .child(div().flex_none().flex().items_center().gap_1().child(side_btn).child(pin_btn));

        let mut items = if horiz { div().flex().items_center().gap_2().flex_1().min_w(px(0.0)) } else { div().flex().flex_col().gap_2().flex_1() };
        for (i, d) in list.iter().take(5).enumerate() {
            let pct = d.percent;
            let is_low = pct.is_some_and(|p| p <= low) && !d.charging;
            let is_full = pct == Some(100) || d.charging;
            let bar_col = if is_full {
                rgba(0x52E078FF)
            } else if is_low {
                rgba(0xFF5C5CFF)
            } else if pct.is_some_and(|p| p <= 40) {
                rgba(0xFFC83DFF)
            } else {
                rgba(0xA3FF12FF)
            };
            let pct_label = match (pct, d.charging) {
                (Some(p), true) => format!("{p}%+"),
                (Some(p), false) => format!("{p}%"),
                (None, true) => "CHG".into(),
                (None, false) => "–".into(),
            };
            let kind_ic = match d.kind {
                BatteryKind::Keyboard => ic::KEYBOARD,
                _ => ic::DEVICE,
            };
            let frac = pct.map(|p| (p as f32 / 100.0).clamp(0.0, 1.0)).unwrap_or(0.0);
            items = items.child(
                div()
                    .id(("bw-row", i))
                    .when(horiz, |el| el.w(px(136.0)))
                    .px_2()
                    .py(px(4.0))
                    .rounded_lg()
                    .bg(card_bg)
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_1()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_1()
                                    .min_w(px(0.0))
                                    .flex_1()
                                    .child(icon(kind_ic, 11.0, bar_col))
                                    .child(div().min_w(px(0.0)).truncate().text_xs().font_weight(FontWeight::MEDIUM).text_color(rgba(t.text())).child(d.name.clone())),
                            )
                            .child(div().text_xs().font_weight(FontWeight::SEMIBOLD).text_color(if is_low { rgba(0xFF5C5CFF) } else if is_full { rgba(0x52E078FF) } else { rgba(t.text()) }).child(pct_label)),
                    )
                    .child(div().h(px(3.5)).w_full().rounded_full().bg(rgba(t.panel_hover())).child(div().h_full().w(relative(frac)).rounded_full().bg(bar_col))),
            );
        }

        box_el = box_el
            .p_2()
            .flex()
            .flex_col()
            .gap_1()
            .child(header)
            .child(items);

        shell.child(box_el)
    }
}

pub fn open(app: &Entity<VialApp>, cx: &mut App) -> Option<WindowHandle<BatteryWidgetView>> {
    let st = app.read(cx);
    let edge = st.settings.battery_widget_edge;
    let count = st.merged_batteries().len();
    let (w, h) = full_canvas(edge, count);
    let screen = cx.primary_display().map_or((1920.0, 1080.0), |d| {
        let s = d.bounds().size;
        (f32::from(s.width), f32::from(s.height))
    });
    let (ox, oy) = match edge {
        WidgetEdge::Right => ((screen.0 - w).max(0.0), (screen.1 * 0.44 - h / 2.0).max(0.0)),
        WidgetEdge::Left => (0.0, (screen.1 * 0.44 - h / 2.0).max(0.0)),
        WidgetEdge::Top => (((screen.0 - w) / 2.0).max(0.0), 0.0),
        WidgetEdge::Bottom => (((screen.0 - w) / 2.0).max(0.0), (screen.1 - h - 48.0).max(0.0)),
    };
    let opts = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds { origin: point(px(ox), px(oy)), size: size(px(w), px(h)) })),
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
        #[cfg(windows)]
        {
            tray::hide(hwnd);
            platform::float(hwnd);
            tray::widget_style(hwnd);
            tray::quiet_keys(hwnd);
        }
        #[cfg(not(windows))]
        {
            platform::float(hwnd);
        }
        cx.new(|cx| BatteryWidgetView::new(app, hwnd, cx))
    })
    .ok()
}
