use gpui_kit::*;
use vial_core::battery::{BatteryDevice, BatteryKind, dedupe_and_sort};

use crate::battery_widget;
use crate::pages::shell;
use crate::tray;
use crate::ui::{chip, ic, icon, panel, tap};
use crate::{Kind, VialApp, with_hid};

impl VialApp {
    pub fn sync_battery_widget(&mut self, cx: &mut Context<Self>) {
        let want = self.settings.battery_enabled && self.settings.battery_widget;
        if want && self.battery_win.is_none() && !self.battery_opening {
            self.battery_opening = true;
            let app = cx.entity().clone();
            cx.defer(move |cx| {
                let win = battery_widget::open(&app, cx);
                app.update(cx, |s, cx| {
                    s.battery_opening = false;
                    if let Some(old) = std::mem::replace(&mut s.battery_win, win) {
                        let _ = old.update(cx, |_, w, _| w.remove_window());
                    }
                });
            });
        } else if !want && let Some(w) = self.battery_win.take() {
            let _ = w.update(cx, |_, window, _| window.remove_window());
        }
    }

    #[cfg(not(windows))]
    pub fn restart_battery_widget(&mut self, cx: &mut Context<Self>) {
        if let Some(w) = self.battery_win.take() {
            let _ = w.update(cx, |_, window, _| window.remove_window());
        }
        self.sync_battery_widget(cx);
    }

    pub fn merged_batteries(&self) -> Vec<BatteryDevice> {
        let mut out = self.batteries.clone();
        if let Some(v) = &self.view
            && !v.demo
            && let Some(kc) = &v.ex.keychron
            && (kc.has(vial_core::keychron::feat::BLUETOOTH) || kc.has(vial_core::keychron::feat::P24G))
        {
            let name_low = v.name.to_ascii_lowercase();
            if !out.iter().any(|d| d.name.to_ascii_lowercase().contains(&name_low) || name_low.contains(&d.name.to_ascii_lowercase())) {
                out.push(BatteryDevice {
                    key: format!("vial:keychron:{name_low}"),
                    name: v.name.clone(),
                    kind: BatteryKind::Keyboard,
                    percent: None,
                    charging: true,
                    origin: "Keychron",
                    vid: 0,
                    pid: 0,
                    detail: format!("Firmware {}", kc.firmware_version),
                });
            }
        }
        for d in &mut out {
            if let Some(custom) = self.settings.battery_names.get(&d.key) {
                d.name = custom.clone();
            }
        }
        dedupe_and_sort(&mut out);
        out
    }

    pub fn lowest_battery(&self) -> Option<u8> {
        if !self.settings.battery_enabled {
            return None;
        }
        self.merged_batteries().into_iter().filter_map(|d| d.percent).min()
    }

    pub fn sync_battery_tray(&mut self) {
        let list = self.merged_batteries();
        if self.settings.battery_enabled && self.settings.battery_connect_notice {
            if let Some(prev) = self.battery_seen.clone() {
                for d in &list {
                    if !prev.iter().any(|(k, _)| k == &d.key) {
                        let p = d.percent.map(|v| format!(" ({v}%)")).unwrap_or_default();
                        self.say(Kind::Ok, format!("{} connected{p}.", d.name));
                    }
                }
                for (pk, pn) in prev {
                    if !list.iter().any(|d| d.key == pk) {
                        self.say(Kind::Info, format!("{pn} disconnected."));
                    }
                }
            }
            self.battery_seen = Some(list.iter().map(|d| (d.key.clone(), d.name.clone())).collect());
        }

        if !self.settings.battery_enabled || !self.settings.battery_tray || list.is_empty() {
            tray::set_tooltip("Vial");
        } else {
            let summary: Vec<String> = list
                .iter()
                .take(4)
                .map(|d| match (d.percent, d.charging) {
                    (Some(p), true) => format!("{} {}%+", d.name, p),
                    (Some(p), false) => format!("{} {}%", d.name, p),
                    (None, true) => format!("{} chg", d.name),
                    (None, false) => d.name.clone(),
                })
                .collect();
            tray::set_tooltip(&format!("Vial · {}", summary.join(" · ")));
        }

        if self.settings.battery_enabled && self.settings.battery_alerts {
            let low = self.settings.battery_low_pct;
            for d in &list {
                if !d.charging
                    && let Some(p) = d.percent
                    && p <= low
                    && !self.battery_warned.contains(&d.key)
                {
                    self.battery_warned.push(d.key.clone());
                    self.say(Kind::Warn, format!("Low battery: {} is at {}%.", d.name, p));
                }
            }
        }
    }

    pub fn refresh_batteries(&mut self, manual: bool, cx: &mut Context<Self>) {
        if !self.settings.battery_enabled || self.battery_scanning {
            return;
        }
        self.battery_scanning = true;
        let probe_hid = self.settings.battery_hid_probe && !self.settings.battery_listen_only;
        cx.notify();
        let task = cx.background_executor().spawn(async move {
            with_hid(move |api| {
                let _ = api.refresh_devices();
                Ok(vial_core::battery::scan(Some(api), probe_hid))
            })
            .unwrap_or_else(|_| vial_core::battery::scan(None, false))
        });
        cx.spawn(async move |this, cx| {
            let found = task.await;
            this.update(cx, |s, cx| {
                s.battery_scanning = false;
                s.batteries = found;
                s.sync_battery_tray();
                if manual {
                    let count = s.merged_batteries().len();
                    s.say(Kind::Info, if count == 0 { "No wireless battery devices detected.".into() } else { format!("Updated battery levels for {count} device(s).") });
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub fn page_battery(&self, cx: &mut Context<Self>, r: (f32, f32, f32, f32)) -> Div {
        let t = self.theme;
        let low = self.settings.battery_low_pct;
        let list = self.merged_batteries();
        let mut body = panel(t)
            .id("battery-scroll")
            .flex_1()
            .flex()
            .flex_col()
            .gap_3()
            .overflow_y_scroll()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(div().text_lg().font_weight(FontWeight::SEMIBOLD).text_color(rgba(t.text())).child("Wireless Battery Monitor"))
                            .child(div().text_xs().text_color(rgba(t.muted())).child("Weakest first · green at 100% or charging · click pencil to rename any device.")),
                    )
                    .child(tap(chip(t, Some(ic::SYNC), if self.battery_scanning { "Scanning…" } else { "Refresh" }, false).id("bat-refresh"), cx, |s, cx| {
                        s.refresh_batteries(true, cx);
                    })),
            );

        if list.is_empty() {
            body = body.child(
                div()
                    .p_5()
                    .rounded_xl()
                    .bg(rgba(t.panel()))
                    .border_1()
                    .border_color(rgba(t.border()))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).text_color(rgba(t.text())).child("No wireless batteries detected yet"))
                    .child(div().text_xs().text_color(rgba(t.muted())).child("Connect a Bluetooth keyboard/mouse/headset, XInput/PlayStation controller, Logitech/Razer/ATK/VXE/AULA wireless receiver, or supported wireless Keychron board and click Refresh.")),
            );
        } else {
            for (idx, d) in list.iter().enumerate() {
                let pct = d.percent;
                let is_low = pct.is_some_and(|p| p <= low) && !d.charging;
                let is_full = pct == Some(100) || d.charging;
                let fill_color = if is_full {
                    rgba(0x52E078FF)
                } else if is_low {
                    rgba(0xFF5C5CFF)
                } else if pct.is_some_and(|p| p <= 40) {
                    rgba(0xFFC83DFF)
                } else {
                    rgba(0xA3FF12FF)
                };
                let pct_text = match (pct, d.charging) {
                    (Some(p), true) => format!("{p}% · Charging"),
                    (Some(p), false) => format!("{p}%"),
                    (None, true) => "Charging".into(),
                    (None, false) => "No reading".into(),
                };
                let kind_icon = match d.kind {
                    BatteryKind::Keyboard => ic::KEYBOARD,
                    _ => ic::DEVICE,
                };
                let bar_w = pct.map(|p| (p as f32 / 100.0).clamp(0.0, 1.0)).unwrap_or(0.0);
                let renaming = self.battery_rename.as_ref().filter(|(k, _)| k == &d.key);
                let dev_key = d.key.clone();
                let cur_name = d.name.clone();
                let title_el = if let Some((_, buf)) = renaming {
                    div()
                        .px_2()
                        .py(px(2.0))
                        .rounded_md()
                        .bg(rgba(t.panel_hover()))
                        .border_1()
                        .border_color(rgba(0xA3FF12FF))
                        .text_sm()
                        .text_color(rgba(t.text()))
                        .child(format!("{buf}▏"))
                } else {
                    div().text_sm().font_weight(FontWeight::SEMIBOLD).text_color(rgba(t.text())).child(d.name.clone())
                };
                body = body.child(
                    div()
                        .id(("bat-row", idx))
                        .p_3()
                        .rounded_xl()
                        .bg(rgba(t.panel()))
                        .border_1()
                        .border_color(rgba(if is_low { 0xFF5C5C88 } else { t.border() }))
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .child(icon(kind_icon, 16.0, fill_color))
                                        .child(title_el)
                                        .child(tap(
                                            div()
                                                .id(("bat-ren", idx))
                                                .w(px(22.0))
                                                .h(px(22.0))
                                                .rounded_md()
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .hover(|s| s.bg(rgba(t.panel_hover())))
                                                .child(icon(ic::EDIT, 11.0, rgba(t.muted()))),
                                            cx,
                                            move |s, cx| {
                                                s.battery_rename = Some((dev_key.clone(), cur_name.clone()));
                                                cx.notify();
                                            },
                                        ))
                                        .child(div().text_xs().text_color(rgba(t.muted())).child(format!("· {} · {}", d.kind.label(), d.origin))),
                                )
                                .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).text_color(if is_low { rgba(0xFF5C5CFF) } else if is_full { rgba(0x52E078FF) } else { rgba(t.text()) }).child(pct_text)),
                        )
                        .child(
                            div()
                                .h(px(6.0))
                                .w_full()
                                .rounded_full()
                                .bg(rgba(t.panel_hover()))
                                .child(div().h_full().w(relative(bar_w)).rounded_full().bg(fill_color)),
                        ),
                );
            }
        }
        shell(r).child(body)
    }
}
