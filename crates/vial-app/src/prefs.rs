
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::settings::Lang;
use crate::ui::{chip, ic, panel, tap, toggle};
use crate::tray;
use crate::updater::{self, Release};
use crate::pages::shell;
use crate::{Kind, VialApp};

#[derive(Clone, PartialEq)]
pub enum UpdateState {
    Idle,
    Checking,
    Latest,
    Available(Release),
    Downloading,
    Failed(String),
}

impl VialApp {

    pub fn open_changelog(&mut self, cx: &mut Context<Self>) {
        self.changelog_open = true;
        if self.changelog_loading {
            cx.notify();
            return;
        }
        self.changelog_loading = true;
        self.changelog_err = None;
        cx.notify();
        let task = cx.background_executor().spawn(async { updater::fetch_releases(6) });
        cx.spawn(async move |this, cx| {
            let r = task.await;
            this.update(cx, |s, cx| {
                s.changelog_loading = false;
                match r {
                    Ok(list) => s.changelog = list,
                    Err(e) => s.changelog_err = Some(e),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub fn check_update(&mut self, manual: bool, cx: &mut Context<Self>) {
        if matches!(self.update, UpdateState::Checking | UpdateState::Downloading) {
            return;
        }
        self.update = UpdateState::Checking;
        cx.notify();
        let task = cx.background_executor().spawn(async move { updater::check() });
        cx.spawn(async move |this, cx| {
            let r = task.await;
            this.update(cx, |s, cx| {
                s.update = match r {
                    Ok(Some(rel)) => {
                        s.update_prompt = true;
                        tray::show(s.hwnd);
                        s.say(Kind::Info, format!("Version {} is available.", rel.version));
                        UpdateState::Available(rel)
                    }
                    Ok(None) => UpdateState::Latest,
                    Err(e) if manual => UpdateState::Failed(e),
                    Err(_) => UpdateState::Idle,
                };
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub fn install_update(&mut self, rel: Release, cx: &mut Context<Self>) {
        self.update_prompt = false;
        self.update = UpdateState::Downloading;
        cx.notify();
        let task = cx.background_executor().spawn(async move { updater::download(&rel).and_then(|p| updater::launch(&p)) });
        cx.spawn(async move |this, cx| {
            let r = task.await;
            this.update(cx, |s, cx| match r {
                Ok(()) => cx.quit(),
                Err(e) => {
                    s.update = UpdateState::Failed(e);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    fn peek_size_control(&self, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let pct = self.settings.peek_size;
        let (sw, sh) = (320.0_f32, 180.0_f32);
        let kw = sw * f32::from(pct) / 100.0;
        let kh = (crate::keypeek::aspect(self) * kw).min(sh * 0.6);

        let (kx, ky) = ((sw - kw) / 2.0, sh - kh - 110.0 / 1080.0 * sh);
        let mut screen = div()
            .relative()
            .w(px(sw))
            .h(px(sh))
            .flex_none()
            .rounded_lg()
            .overflow_hidden()
            .bg(rgba(t.panel_hover()))
            .border_1()
            .border_color(rgba(t.key_line(false, false, 1.0)))
            .child(div().absolute().left_0().bottom_0().w(px(sw)).h(px(8.0)).bg(crate::ui::a(0x000000, 0.35)));
        let boxes = crate::keypeek::boxes(self, (0.0, 0.0, kw, kh));
        if boxes.is_empty() {
            screen = screen.child(div().absolute().left(px(kx)).top(px(ky)).w(px(kw)).h(px(kh)).rounded_md().border_1().border_color(rgba(t.text())).bg(crate::ui::a(0xA3FF12, 0.25)));
        }
        for (x0, y0, x1, y1) in boxes {
            screen = screen.child(div().absolute().left(px(kx + x0)).top(px(ky + y0)).w(px((x1 - x0).max(1.0))).h(px((y1 - y0).max(1.0))).rounded(px(1.5)).bg(crate::ui::a(0xA3FF12, 0.55)));
        }
        let step = |label: &'static str, delta: i16, id: &'static str, cx: &mut Context<Self>| {
            tap(chip(t, None, label, false).id(id), cx, move |s, cx| {
                s.settings.peek_size = (i16::from(s.settings.peek_size) + delta).clamp(30, 95) as u8;
                s.settings.save();
                s.restart_peek(cx);
            })
        };
        div()
            .flex()
            .items_center()
            .gap_4()
            .flex_wrap()
            .child(screen)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(div().text_sm().font_weight(FontWeight::SEMIBOLD).text_color(rgba(t.text())).child(format!("Overlay size: {pct}% of the screen width")))
                    .child(div().flex().gap_2().child(step("Smaller", -5, "peek-sm", cx)).child(step("Larger", 5, "peek-lg", cx)))
                    .child(div().text_xs().text_color(rgba(t.muted())).child("The preview shows your keyboard on a screen. It sits centred above the taskbar.")),
            )
    }

    fn restart_peek(&mut self, cx: &mut Context<Self>) {
        if let Some(w) = self.peek_win.take() {
            let _ = w.update(cx, |_, window, _| window.remove_window());
        }
        self.sync_peek(cx);
    }

    pub fn page_prefs(&self, cx: &mut Context<Self>, r: (f32, f32, f32, f32)) -> Div {
        let t = self.theme;
        let st = &self.settings;
        let mut langs = div().flex().flex_wrap().gap_2();
        for (i, l) in Lang::ALL.into_iter().enumerate() {
            langs = langs.child(tap(chip(t, None, l.name(), st.lang == l).id(("lang", i)), cx, move |s, _| {
                s.settings.lang = l;
                s.settings.save();
            }));
        }
        let (msg, action): (String, Option<Release>) = match &self.update {
            UpdateState::Idle => (format!("You have version {}.", updater::CURRENT), None),
            UpdateState::Checking => ("Looking for updates…".into(), None),
            UpdateState::Latest => (format!("Version {} is the newest.", updater::CURRENT), None),
            UpdateState::Available(rel) => (format!("Version {} is ready. Installing replaces the old files and reopens Vial.", rel.version), Some(rel.clone())),
            UpdateState::Downloading => ("Downloading the update. Vial closes and reopens by itself.".into(), None),
            UpdateState::Failed(e) => (e.clone(), None),
        };
        let row = |text: &'static str, hint: &'static str| div().flex().flex_col().child(div().text_sm().font_weight(FontWeight::SEMIBOLD).text_color(rgba(t.text())).child(text)).child(div().text_xs().text_color(rgba(t.muted())).child(hint));
        shell(r).child(
            panel(t)
                .id("prefs-scroll")
                .flex_1()
                .flex()
                .flex_col()
                .gap_4()
                .overflow_y_scroll()
                .child(row("Key labels", "Changes the letters drawn on the keys to match your layout. The keys still send the same codes."))
                .child(langs)
                .child(row("VIA definitions", "The bundled catalogue works offline. Online lookup downloads the official VIA catalogue and saves matching definitions locally."))
            .child(tap(toggle(t, "Find missing VIA definitions online", st.online_definitions).id("p-via-online"), cx, |s, _| {
                s.settings.online_definitions = !s.settings.online_definitions;
                s.settings.save();
            }))
            .child(row("Key picker", "Choose keys by their keyboard position or from the alphabetical list. Search works in both modes."))
                .child(div().flex().flex_wrap().gap_2()
                    .child(tap(chip(t, Some(ic::KEYBOARD), "Keyboard layout", st.visual_key_picker).id("picker-visual"), cx, |s, _| {
                        s.settings.visual_key_picker = true;
                        s.settings.save();
                    }))
                    .child(tap(chip(t, None, "Alphabetical", !st.visual_key_picker).id("picker-alphabetical"), cx, |s, _| {
                        s.settings.visual_key_picker = false;
                        s.settings.save();
                    })))
                .child(tap(toggle(t, "Show each key's code under its name", st.show_hex).id("p-hex"), cx, |s, _| {
                    s.settings.show_hex = !s.settings.show_hex;
                    s.settings.save();
                }))
                .child(row("KeyPeek overlay", "The keys of your keyboard float above the taskbar, light up as you type and fade away when you stop. Add KeyPeek firmware to also follow layers live."))
                .child(tap(toggle(t, "Show the KeyPeek overlay", st.keypeek).id("p-peek"), cx, |s, cx| {
                    s.settings.keypeek = !s.settings.keypeek;
                    s.settings.save();
                    s.sync_peek(cx);
                    if s.settings.keypeek {
                        s.say(Kind::Info, "Type on your keyboard: the overlay appears above the taskbar and fades when you stop.");
                    }
                }))
                .child(self.peek_size_control(cx))
                .child(div().flex().child(tap(chip(t, Some(ic::COPY), "Copy firmware steps", false).id("p-peek-copy"), cx, |s, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(crate::keypeek::SETUP.to_owned()));
                    s.say(Kind::Ok, "Firmware steps copied.");
                })))
                .child(row("QMK Toolbox", "Flashing firmware can replace your keyboard's software. Turn the tab off if you never need it."))
                .child(tap(toggle(t, "Show the QMK Toolbox tab", st.toolbox).id("p-tb"), cx, |s, cx| {
                    s.settings.toolbox = !s.settings.toolbox;
                    s.settings.save();
                    if !s.settings.toolbox && s.page == crate::Page::Toolbox {
                        s.set_page(crate::Page::Prefs, cx);
                    }
                }))
                .child(row("Startup", "Launch Vial automatically when you sign in."))
                .child(tap(toggle(t, "Start Vial when you sign in", st.autostart).id("p-auto"), cx, |s, _| {
                    s.settings.autostart = !s.settings.autostart;
                    crate::settings::set_autostart(s.settings.autostart);
                    s.settings.save();
                }))
                .child(row("Auto-lock", "Locks an unlocked keyboard again after being idle."))
                .child(
                    div()
                        .flex()
                        .gap_1()
                        .children([(0u16, "Off"), (5, "5 min"), (15, "15 min"), (30, "30 min")].into_iter().map(|(m, label)| {
                            tap(chip(t, None, label, st.auto_lock_mins == m).id(("alock", m as usize)), cx, move |s, _| {
                                s.settings.auto_lock_mins = m;
                                s.settings.save();
                            })
                        })),
                )
                .child(row("Battery monitor", "Track wireless keyboards, mice, headsets, and controllers in the Battery tab, edge widget, and system tray."))
                .child(tap(toggle(t, "Enable wireless battery monitor", st.battery_enabled).id("p-bat-on"), cx, |s, cx| {
                    s.settings.battery_enabled = !s.settings.battery_enabled;
                    s.settings.save();
                    if !s.settings.battery_enabled && s.page == crate::Page::Battery {
                        s.set_page(crate::Page::Prefs, cx);
                    }
                    s.sync_battery_widget(cx);
                    s.sync_battery_tray();
                    if s.settings.battery_enabled {
                        s.refresh_batteries(false, cx);
                    }
                }))
                .child(tap(toggle(t, "Show floating edge battery widget (auto-hides in fullscreen)", st.battery_widget).id("p-bat-wid"), cx, |s, cx| {
                    s.settings.battery_widget = !s.settings.battery_widget;
                    s.settings.save();
                    s.sync_battery_widget(cx);
                }))
                .child(tap(toggle(t, "Keep edge widget pinned open", st.battery_widget_pinned).id("p-bat-pin"), cx, |s, cx| {
                    s.settings.battery_widget_pinned = !s.settings.battery_widget_pinned;
                    s.settings.save();
                    cx.notify();
                }))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(div().text_xs().text_color(rgba(t.muted())).mr_2().child("Edge widget position:"))
                        .children(crate::settings::WidgetEdge::ALL.into_iter().enumerate().map(|(i, edge)| {
                            tap(chip(t, None, edge.name(), st.battery_widget_edge == edge).id(("bat-edge", i)), cx, move |s, cx| {
                                s.settings.battery_widget_edge = edge;
                                s.settings.save();
                                #[cfg(not(windows))]
                                s.restart_battery_widget(cx);
                                cx.notify();
                            })
                        })),
                )
                .child(tap(toggle(t, "Show battery levels in tray tooltip", st.battery_tray).id("p-bat-tray"), cx, |s, _| {
                    s.settings.battery_tray = !s.settings.battery_tray;
                    s.settings.save();
                    s.sync_battery_tray();
                }))
                .child(tap(toggle(t, "Show connect and disconnect notices", st.battery_connect_notice).id("p-bat-conn"), cx, |s, _| {
                    s.settings.battery_connect_notice = !s.settings.battery_connect_notice;
                    s.settings.save();
                }))
                .child(tap(toggle(t, "Alert when a device drops below low-battery threshold", st.battery_alerts).id("p-bat-alert"), cx, |s, _| {
                    s.settings.battery_alerts = !s.settings.battery_alerts;
                    s.settings.save();
                }))
                .child(tap(toggle(t, "Listen-only mode (Bluetooth/OS only, no HID writes)", st.battery_listen_only).id("p-bat-listen"), cx, |s, cx| {
                    s.settings.battery_listen_only = !s.settings.battery_listen_only;
                    s.settings.save();
                    if s.settings.battery_enabled {
                        s.refresh_batteries(false, cx);
                    }
                }))
                .child(tap(toggle(t, "Probe wireless HID dongles (Logitech, Razer, ATK/VXE, AULA, PlayStation)", st.battery_hid_probe).id("p-bat-hid"), cx, |s, cx| {
                    s.settings.battery_hid_probe = !s.settings.battery_hid_probe;
                    s.settings.save();
                    if s.settings.battery_enabled {
                        s.refresh_batteries(false, cx);
                    }
                }))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(div().text_xs().text_color(rgba(t.muted())).mr_2().child("Low battery alert:"))
                        .children([10u8, 15, 20, 30].into_iter().map(|pct| {
                            tap(chip(t, None, format!("{pct}%"), st.battery_low_pct == pct).id(("bat-low", pct as usize)), cx, move |s, _| {
                                s.settings.battery_low_pct = pct;
                                s.battery_warned.clear();
                                s.settings.save();
                            })
                        })),
                )
                .child(row("Tutorial & Changelog", "Replay the guided tour, view GitHub release notes, or support the project."))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_2()
                        .child(tap(chip(t, Some(ic::PLAY), "Replay tutorial", false).id("p-tut"), cx, |s, cx| s.start_tutorial(cx)))
                        .child(tap(chip(t, Some(ic::INFO), "What's new", false).id("p-changelog"), cx, |s, cx| s.open_changelog(cx)))
                        .child(tap(chip(t, Some(ic::STAR), "Star on GitHub", false).id("p-star"), cx, |s, _| {
                            s.star_prompt = true;
                        })),
                )
                .child(row("Demo keyboard", "Show the built-in practice keyboard in the sidebar list."))
                .child(tap(toggle(t, "Show Demo keyboard in sidebar", st.show_demo).id("p-demo"), cx, |s, cx| {
                    s.settings.show_demo = !s.settings.show_demo;
                    s.settings.save();
                    cx.notify();
                }))
                .child(row("Updates", "Vial checks GitHub for a newer release and installs it for you."))
                .child(tap(toggle(t, "Check for updates when Vial starts", st.auto_update).id("p-up"), cx, |s, _| {
                    s.settings.auto_update = !s.settings.auto_update;
                    s.settings.save();
                }))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_3()
                        .child(tap(chip(t, Some(ic::SYNC), "Check now", false).id("p-check"), cx, |s, cx| s.check_update(true, cx)))
                        .when_some(action, |d, rel| d.child(tap(chip(t, Some(ic::SAVE), format!("Install {}", rel.version), true).id("p-install"), cx, move |s, cx| s.install_update(rel.clone(), cx))))
                        .child(div().flex_1().text_sm().text_color(rgba(t.muted())).child(msg)),
                ),
        )
    }
}
