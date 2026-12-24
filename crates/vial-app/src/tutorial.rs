use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::ui::{chip, ic, icon, tap};
use crate::{Page, VialApp, TITLEBAR};
use crate::layout::Layout;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Target {
    None,
    SidebarDevices,
    SidebarNav,
    SidebarFiles,
    Body,
    Picker,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DemoAction {
    None,
    SwapKey,
    MacroPopup,
}

pub struct TourStep {
    pub title: &'static str,
    pub body: &'static str,
    pub tips: &'static [&'static str],
    pub page: Option<Page>,
    pub target: Target,
    pub action: DemoAction,
}

pub const STEPS: &[TourStep] = &[
    TourStep {
        title: "Welcome to Vial",
        body: "This detailed tour walks through every tab, button, and popup on a safe Demo keyboard. Your plugged-in keyboard is hidden and untouched until you finish or skip.",
        tips: &[
            "Use Next / Back or Left / Right arrow keys to step through.",
            "Press Esc or click Skip anytime to return to your keyboard.",
            "Hover any sidebar button or icon for its tooltip.",
        ],
        page: Some(Page::Keymap),
        target: Target::None,
        action: DemoAction::None,
    },
    TourStep {
        title: "Keyboards & Demo Mode",
        body: "While the tutorial runs, only the Demo keyboard is shown. Normally, any Vial, VIA, Keychron, or GMMK3 board you plug in appears here automatically.",
        tips: &[
            "Hotplug detects newly connected boards without restarting.",
            "VIA boards use saved definitions and the bundled catalogue before asking for setup.",
            "Toggle Show Demo keyboard in Preferences to keep it visible.",
        ],
        page: Some(Page::Keymap),
        target: Target::SidebarDevices,
        action: DemoAction::None,
    },
    TourStep {
        title: "VIA definitions and offline recovery",
        body: "Vial firmware supplies its own layout. Standard VIA firmware usually does not, so the app checks saved definitions and its bundled catalogue. If several match, choose the one for your exact keyboard and firmware.",
        tips: &[
            "Search latest catalogue downloads official VIA definitions. Automatic lookup is optional in Preferences.",
            "Recover offline reads assigned keys on layer 0 without changing them. Choose a grid or ANSI starting layout, then adjust key positions and widths.",
            "Review the layout before saving. Export the recovered definition to keep a backup.",
            "Recovery cannot infer the case shape, disabled base-layer keys, or custom lighting controls. An original definition is needed for full support.",
        ],
        page: Some(Page::Keymap),
        target: Target::SidebarDevices,
        action: DemoAction::None,
    },
    TourStep {
        title: "Configure Navigation",
        body: "Switch between every keyboard feature from this list. Tabs marked n/a are simply disabled in your board's firmware.",
        tips: &[
            "Keymap, Macros, Tap Dance, Combos, Overrides, Alt Repeat.",
            "QMK Settings, Lighting, Key Tester, QMK Toolbox, Preferences.",
        ],
        page: Some(Page::Keymap),
        target: Target::SidebarNav,
        action: DemoAction::None,
    },
    TourStep {
        title: "Files, Exports & Lock",
        body: "Save/Load layouts, export printable diagrams or source files, and lock or unlock your keyboard for sensitive actions.",
        tips: &[
            "Save / Load (.vil or VIA .json) via Ctrl+S and Ctrl+O.",
            "PDF & SVG export printable keymap diagrams.",
            "keymap.c exports QMK source; vial.json exports definitions.",
            "Unlock opens the security hold-keys popup for Macros & Matrix.",
        ],
        page: Some(Page::Keymap),
        target: Target::SidebarFiles,
        action: DemoAction::None,
    },
    TourStep {
        title: "Keymap & 3D Toolbar",
        body: "Click any key on the keyboard to select it. Use the top toolbar to switch layers, toggle Flat or 3D Orbit view, copy/paste layers, undo/redo, and toggle layout options.",
        tips: &[
            "Drag the 3D view to rotate; scroll to zoom if supported.",
            "Undo / Redo with Ctrl+Z and Ctrl+Y.",
            "Copy Layer / Paste Layer works across different boards.",
        ],
        page: Some(Page::Keymap),
        target: Target::Body,
        action: DemoAction::None,
    },
    TourStep {
        title: "Key Picker & Laser Engrave",
        body: "Pick from Basic, Layers, Quantum, Media, Macros, User, and Apple Fn keys. Watch the Demo keyboard's A key laser-engrave to Mute right now.",
        tips: &[
            "Press Ctrl+F to jump straight to the key search box.",
            "Any key lets you type raw hex codes or QMK expressions.",
            "Mod-Tap / Layer-Tap wrappers combine modifiers with keys.",
            "Preferences > Key picker > Keyboard layout shows Basic keys in their physical positions.",
        ],
        page: Some(Page::Keymap),
        target: Target::Picker,
        action: DemoAction::SwapKey,
    },
    TourStep {
        title: "Macros",
        body: "Build macros from Text, Tap keys, Hold down, Release, and Wait steps—or record straight from your keyboard. The byte meter tracks firmware memory live.",
        tips: &[
            "Text steps accept typing directly and Ctrl+V paste.",
            "Record keys inserts Down + Delay + Up for 200ms+ holds.",
            "Click Save macros to write changes, or Undo changes to revert.",
            "Click the pencil icon next to any macro for the JSON popup.",
        ],
        page: Some(Page::Macros),
        target: Target::Body,
        action: DemoAction::None,
    },
    TourStep {
        title: "Macro JSON Editor Popup",
        body: "The pencil icon beside each macro opens this vial-gui compatible JSON editor popup so you can inspect, edit, copy, or replace an entire macro in one place.",
        tips: &[
            "Type directly or press Ctrl+V to paste; Ctrl+A clears.",
            "Use Copy and Replace with clipboard buttons at the bottom.",
            "OK validates JSON before updating the draft; Cancel discards.",
            "Save macros writes the updated draft to your keyboard.",
        ],
        page: Some(Page::Macros),
        target: Target::None,
        action: DemoAction::MacroPopup,
    },
    TourStep {
        title: "Tap Dance",
        body: "Give one key up to four actions: On tap, On hold, On double tap, and On tap then hold—plus a tapping term in milliseconds.",
        tips: &[
            "Assign TD(0), TD(1), etc. in the Keymap after editing.",
            "Copy JSON / Paste JSON let you back up or bulk-edit entries.",
        ],
        page: Some(Page::TapDance),
        target: Target::Body,
        action: DemoAction::None,
    },
    TourStep {
        title: "Combos",
        body: "Press two to four keys simultaneously to output any keycode, layer shift, or macro.",
        tips: &[
            "Pick up to 4 trigger keys and 1 output key per combo slot.",
            "Copy JSON / Paste JSON are available in the header.",
        ],
        page: Some(Page::Combos),
        target: Target::Body,
        action: DemoAction::None,
    },
    TourStep {
        title: "Key Overrides",
        body: "Remap a trigger key only while chosen modifiers are held—like making Shift+Backspace send Delete on specific layers.",
        tips: &[
            "Configure Trigger, Replacement, Negative/Suppressed mods, and Layers.",
            "Toggle Enabled on/off per entry; Copy / Paste JSON supported.",
        ],
        page: Some(Page::Overrides),
        target: Target::Body,
        action: DemoAction::None,
    },
    TourStep {
        title: "Alt Repeat",
        body: "Set what your Alt Repeat key sends immediately after another key—great for smart pairs like braces, arrows, or undo/redo.",
        tips: &[
            "Choose the source key, output key, and optional modifiers.",
            "Toggle Bidirectional or Ignore handedness as needed.",
            "Copy JSON / Paste JSON are supported.",
        ],
        page: Some(Page::AltRepeat),
        target: Target::Body,
        action: DemoAction::None,
    },
    TourStep {
        title: "QMK Settings & Hardware",
        body: "Tune tapping term, combos, mouse keys, Auto Shift, and more. Supported Keychron boards also show polling rate, NKRO, debounce, wireless sleep, and Hall-effect controls in the Device tab.",
        tips: &[
            "Each setting explains what it changes. Numeric controls show the unit, allowed range, and exact adjustment size.",
            "Tap and hold sets how dual-role keys behave. Key behavior includes swaps and NKRO (simultaneous key presses).",
            "Changes save immediately. Reset QMK settings asks before resetting all groups; it keeps key assignments.",
            "Unsupported settings stay hidden. Device controls vary by model and firmware.",
        ],
        page: Some(Page::Settings),
        target: Target::Body,
        action: DemoAction::None,
    },
    TourStep {
        title: "Lighting",
        body: "Adjust VialRGB, RGB underglow, and single-color backlighting with mode, brightness, speed, hue, and saturation controls.",
        tips: &[
            "Sliders are clamped safely to your firmware's supported maximums.",
            "Changes preview live on connected hardware.",
        ],
        page: Some(Page::Lighting),
        target: Target::Body,
        action: DemoAction::None,
    },
    TourStep {
        title: "Key Tester",
        body: "Verify every switch works. Typing mode highlights OS keycodes and modifiers; Matrix mode (when unlocked) reads raw PCB switches directly.",
        tips: &[
            "Matrix mode catches dead switches and unmapped keys.",
            "Click Reset to clear tested keys and start over.",
        ],
        page: Some(Page::Tester),
        target: Target::Body,
        action: DemoAction::None,
    },
    TourStep {
        title: "Wireless Battery Monitor",
        body: "Track battery percentages for detected wireless keyboards, mice, headsets, and controllers—including supported Keychron, split Vial boards, Bluetooth, XInput, Logitech, AULA, and PlayStation devices.",
        tips: &[
            "Sorted weakest first with charging status and low-battery alerts.",
            "Hover the system tray icon to see battery levels at a glance.",
            "Configure low-battery threshold, tray tooltip, and HID probing in Preferences.",
        ],
        page: Some(Page::Battery),
        target: Target::Body,
        action: DemoAction::None,
    },
    TourStep {
        title: "QMK Toolbox",
        body: "Flash firmware images, convert a QMK keyboard folder into a Vial keymap folder, or extract vial.json from a firmware binary or connected board.",
        tips: &[
            "Converted folders output vial.json, config.h, rules.mk, and keymap.c.",
            "Hide this tab in Preferences if you never flash firmware.",
        ],
        page: Some(Page::Toolbox),
        target: Target::Body,
        action: DemoAction::None,
    },
    TourStep {
        title: "Preferences & Replay",
        body: "Customize key label layouts, hex codes, the KeyPeek floating overlay, autostart, auto-lock, Demo keyboard visibility, updates, and tutorial replay.",
        tips: &[
            "Turn on Show Demo keyboard in sidebar anytime you want to practice.",
            "Click Replay tutorial to run this tour again.",
            "Click Finish to close the tour and reconnect your keyboard.",
        ],
        page: Some(Page::Prefs),
        target: Target::Body,
        action: DemoAction::None,
    },
];

fn highlight_rect(target: Target, vw: f32, vh: f32, picker_on: bool, dev_count: usize, nav_count: usize) -> Option<(f32, f32, f32, f32)> {
    let layout = Layout::new(vw, vh, picker_on);
    let (cx0, cw) = (layout.x, layout.width);
    let (body_top, body_bottom) = (layout.top, layout.bottom);
    match target {
        Target::None => None,
        Target::SidebarDevices => {
            let h = 24.0 + dev_count.max(1) as f32 * 36.0;
            Some((12.0, TITLEBAR + 14.0, layout.sidebar - 24.0, h.min(vh - TITLEBAR - 40.0)))
        }
        Target::SidebarNav => {
            let dev_h = 24.0 + dev_count.max(1) as f32 * 36.0;
            let y = TITLEBAR + 14.0 + dev_h + 12.0;
            let h = 24.0 + nav_count.max(1) as f32 * 32.0;
            Some((12.0, y, layout.sidebar - 24.0, h.min((vh - y - 196.0).max(120.0))))
        }
        Target::SidebarFiles => {
            let h = 192.0;
            let y = (vh - h - 12.0).max(TITLEBAR + 14.0);
            Some((12.0, y, layout.sidebar - 24.0, h.min(vh - y - 8.0)))
        }
        Target::Body => Some((cx0 - 4.0, body_top - 4.0, cw + 8.0, (body_bottom - body_top + 8.0).max(80.0))),
        Target::Picker => {
            let y = (vh - layout.picker).max(TITLEBAR + 80.0);
            Some((cx0 - 4.0, y - 4.0, cw + 8.0, (vh - y - 8.0).max(80.0)))
        }
    }
}

impl VialApp {
    pub fn start_tutorial(&mut self, cx: &mut Context<Self>) {
        if self.tutorial.is_none() {
            self.tutorial_prev_device = self.device.take();
        }
        self.auto_connect = false;
        self.macro_editor = None;
        self.macro_editor_err = None;
        self.use_keyboard(vial_core::Keyboard::demo());
        self.tutorial_go(0, cx);
    }

    pub fn tutorial_go(&mut self, step: usize, cx: &mut Context<Self>) {
        if step >= STEPS.len() {
            self.finish_tutorial(cx);
            return;
        }
        self.tutorial = Some(step);
        self.macro_editor = None;
        self.macro_editor_err = None;
        if self.view.as_ref().is_none_or(|v| !v.demo) {
            self.use_keyboard(vial_core::Keyboard::demo());
        }
        if let Some(p) = STEPS[step].page {
            self.set_page(p, cx);
        }
        match STEPS[step].action {
            DemoAction::None => {
                self.engrave = None;
                self.sel = None;
            }
            DemoAction::SwapKey => {
                self.use_keyboard(vial_core::Keyboard::demo());
                self.set_page(Page::Keymap, cx);
                let target = self
                    .view
                    .as_ref()
                    .and_then(|v| v.placed.iter().find(|p| v.snap.keycode(0, &v.keys[p.key]) == 0x04).or_else(|| v.placed.first()).map(|p| p.key));
                if let Some(k) = target {
                    self.layer = 0;
                    self.sel = Some((0, k));
                    self.assign(0x007F, cx);
                }
            }
            DemoAction::MacroPopup => {
                self.entry = 0;
                if let Some(v) = self.view.as_ref()
                    && let Some(actions) = self.draft.as_ref().and_then(|d| d.first())
                {
                    let json = vial_core::macro_to_json(actions, v.vial_protocol);
                    let text = serde_json::to_string_pretty(&json).unwrap_or_else(|_| "[]".into());
                    self.macro_editor = Some((0, text));
                }
            }
        }
        cx.notify();
    }

    pub fn finish_tutorial(&mut self, cx: &mut Context<Self>) {
        self.tutorial = None;
        self.macro_editor = None;
        self.macro_editor_err = None;
        self.engrave = None;
        if !self.settings.tutorial_done {
            self.settings.tutorial_done = true;
            self.settings.save();
        }
        if let Some(prev) = self.tutorial_prev_device.take() {
            self.connect(prev, cx);
        } else {
            self.auto_connect = true;
        }
        cx.notify();
    }

    pub fn tutorial_overlay(&self, cx: &mut Context<Self>, vw: f32, vh: f32) -> Option<Stateful<Div>> {
        let idx = self.tutorial?;
        let step = STEPS.get(idx)?;
        let total = STEPS.len();
        let t = self.theme;
        let picker_on = self.picks_keys() && !(self.page == Page::Macros && !matches!(self.slot, crate::Slot::Macro(..)));
        let layout = Layout::new(vw, vh, picker_on);
        let dev_count = 1;
        let nav_count = Page::ALL.len() - usize::from(!self.settings.toolbox) - usize::from(!self.settings.battery_enabled);
        let is_popup_step = step.action == DemoAction::MacroPopup;
        let rect = if is_popup_step {
            None
        } else if step.action == DemoAction::SwapKey {
            let (cx0, cw) = (layout.x, layout.width);
            let body_top = TITLEBAR + 72.0;
            Some((cx0 - 4.0, body_top - 4.0, cw + 8.0, (vh - body_top - 8.0).max(160.0)))
        } else {
            highlight_rect(step.target, vw, vh, picker_on, dev_count, nav_count)
        };
        let scrim = rgba(if t.dark { 0x000000B0 } else { 0x00000080 });
        let accent = rgba(if t.dark { 0xA3FF12EE } else { 0x4E8A00EE });
        let card_bg = rgba(if t.dark { 0x111115F2 } else { 0xFFFFFFF2 });
        let card_w = 370.0_f32.min((vw - 32.0).max(260.0));
        let max_h = (vh - TITLEBAR - 32.0).max(220.0);
        let card_h = (if is_popup_step { 250.0_f32 } else { 320.0_f32 }).min(max_h);
        let margin = 16.0_f32;
        let (raw_x, raw_y) = match step.target {
            Target::None if is_popup_step => ((vw - card_w) / 2.0, (vh - card_h - 16.0).max(TITLEBAR + margin)),
            Target::None => ((vw - card_w) / 2.0, (vh - card_h) / 2.0),
            Target::SidebarDevices | Target::SidebarNav | Target::SidebarFiles => {
                let y = rect.map(|r| r.1).unwrap_or(TITLEBAR + 24.0);
                (layout.sidebar + 18.0, y)
            }
            Target::Picker => (vw - card_w - 20.0, TITLEBAR + 76.0),
            Target::Body => (vw - card_w - 24.0, vh - card_h - 24.0),
        };
        let card_x = raw_x.clamp(margin, (vw - card_w - margin).max(margin));
        let card_y = raw_y.clamp(TITLEBAR + margin, (vh - card_h - margin).max(TITLEBAR + margin));

        let mut layer = div().id("tutorial-overlay").absolute().left_0().top_0().w(px(vw)).h(px(vh));
        if !is_popup_step {
            if let Some((rx, ry, rw, rh)) = rect {
                let rx = rx.clamp(0.0, vw);
                let ry = ry.clamp(0.0, vh);
                let rx2 = (rx + rw).clamp(rx, vw);
                let ry2 = (ry + rh).clamp(ry, vh);
                layer = layer
                    .child(div().absolute().left_0().top_0().w(px(vw)).h(px(ry)).bg(scrim))
                    .child(div().absolute().left_0().top(px(ry2)).w(px(vw)).h(px((vh - ry2).max(0.0))).bg(scrim))
                    .child(div().absolute().left_0().top(px(ry)).w(px(rx)).h(px(ry2 - ry)).bg(scrim))
                    .child(div().absolute().left(px(rx2)).top(px(ry)).w(px((vw - rx2).max(0.0))).h(px(ry2 - ry)).bg(scrim))
                    .child(
                        div()
                            .absolute()
                            .left(px(rx))
                            .top(px(ry))
                            .w(px((rx2 - rx).max(0.0)))
                            .h(px((ry2 - ry).max(0.0)))
                            .rounded_xl()
                            .border_2()
                            .border_color(accent),
                    );
            } else {
                layer = layer.child(div().absolute().left_0().top_0().w(px(vw)).h(px(vh)).bg(scrim));
            }
        }

        let pct = ((idx + 1) as f32 / total as f32).clamp(0.0, 1.0);
        let is_first = idx == 0;
        let is_last = idx + 1 >= total;

        let mut tips = div().flex_none().flex().flex_col().gap_2();
        for tip in step.tips {
            tips = tips.child(
                div()
                    .flex()
                    .items_start()
                    .flex_none()
                    .gap_2()
                    .child(div().text_xs().text_color(accent).child("•"))
                    .child(div().flex_1().min_w_0().text_xs().text_color(rgba(t.muted())).child(*tip)),
            );
        }

        let card = div()
            .id("tutorial-card")
            .absolute()
            .left(px(card_x))
            .top(px(card_y))
            .w(px(card_w))
            .h(px(card_h))
            .p_4()
            .flex()
            .flex_col()
            .gap_2()
            .rounded_2xl()
            .bg(card_bg)
            .border_2()
            .border_color(accent)
            .child(
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(div().flex().items_center().gap_2().child(icon(ic::INFO, 14.0, accent)).child(div().text_xs().font_weight(FontWeight::SEMIBOLD).text_color(rgba(t.muted())).child(format!("STEP {} OF {}", idx + 1, total))))
                    .child(tap(chip(t, Some(ic::CLOSE), "Skip", false).id("tut-skip"), cx, |s, cx| s.finish_tutorial(cx))),
            )
            .child(div().flex_none().h(px(3.0)).w_full().rounded_full().bg(rgba(t.panel_hover())).child(div().h_full().w(relative(pct)).rounded_full().bg(accent)))
            .child(
                div()
                    .id("tutorial-body")
                    .flex_1().min_h(px(0.0))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .overflow_y_scroll()
                    .child(div().text_base().font_weight(FontWeight::SEMIBOLD).text_color(rgba(t.text())).child(step.title))
                    .child(div().flex_none().text_xs().text_color(rgba(t.text())).child(step.body))
                    .child(tips),
            )
            .child(
                div()
                    .flex_none()
                    .flex()
                    .justify_between()
                    .gap_2()
                    .pt_1()
                    .child(div().when(!is_first, |d| d.child(tap(chip(t, Some(ic::BACK), "Back", false).id("tut-back"), cx, move |s, cx| s.tutorial_go(idx.saturating_sub(1), cx)))))
                    .child(tap(chip(t, Some(if is_last { ic::CHECK } else { ic::PLAY }), if is_last { "Finish" } else { "Next" }, true).id("tut-next"), cx, move |s, cx| {
                        if is_last {
                            s.finish_tutorial(cx);
                        } else {
                            s.tutorial_go(idx + 1, cx);
                        }
                    })),
            );

        Some(layer.child(card))
    }
}
