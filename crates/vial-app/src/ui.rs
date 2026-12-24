
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use crate::theme::Theme;

#[cfg(windows)]
pub const ICONS: &str = "Segoe MDL2 Assets";
#[cfg(not(windows))]
pub const ICONS: &str = "DejaVu Sans";

pub const MONO: &str = if cfg!(windows) { "Consolas" } else { "DejaVu Sans Mono" };

#[cfg(windows)]
pub mod ic {
    pub const KEYBOARD: &str = "\u{E765}";
    pub const PLAY: &str = "\u{E768}";
    pub const SWITCH: &str = "\u{E8AB}";
    pub const COPY: &str = "\u{E8C8}";
    pub const PASTE: &str = "\u{E77F}";
    pub const RECORD: &str = "\u{E7C8}";
    pub const SYNC: &str = "\u{E895}";
    pub const SETTINGS: &str = "\u{E713}";
    pub const BRIGHT: &str = "\u{E706}";
    pub const DIAG: &str = "\u{E9D9}";
    pub const LOCK: &str = "\u{E72E}";
    pub const UNLOCK: &str = "\u{E785}";
    pub const SAVE: &str = "\u{E74E}";
    pub const OPEN: &str = "\u{E8E5}";
    pub const CHECK: &str = "\u{E73E}";
    pub const INFO: &str = "\u{E946}";
    pub const WARN: &str = "\u{E7BA}";
    pub const ERROR: &str = "\u{EA39}";
    pub const ADD: &str = "\u{E710}";
    pub const CLOSE: &str = "\u{E711}";
    pub const MIN: &str = "\u{E921}";
    pub const BACK: &str = "\u{E72B}";
    pub const CURSOR: &str = "\u{E7C9}";
    pub const THEME: &str = "\u{E793}";
    pub const CUBE: &str = "\u{F158}";
    pub const SQUARE: &str = "\u{E739}";
    pub const REMOVE: &str = "\u{E738}";
    pub const TEXT: &str = "\u{E8D2}";
    pub const CLOCK: &str = "\u{E916}";
    pub const DEVICE: &str = "\u{E964}";
    pub const EDIT: &str = "\u{E70F}";
    pub const BATTERY: &str = "\u{E850}";
    pub const STAR: &str = "\u{E734}";
    pub const PIN: &str = "\u{E718}";
}

#[cfg(not(windows))]
pub mod ic {
    pub const KEYBOARD: &str = "⌨";
    pub const PLAY: &str = "▶";
    pub const SWITCH: &str = "⇄";
    pub const COPY: &str = "⎘";
    pub const PASTE: &str = "⎗";
    pub const RECORD: &str = "●";
    pub const SYNC: &str = "↻";
    pub const SETTINGS: &str = "⚙";
    pub const BRIGHT: &str = "☀";
    pub const DIAG: &str = "◈";
    pub const LOCK: &str = "⚿";
    pub const UNLOCK: &str = "○";
    pub const SAVE: &str = "⤓";
    pub const OPEN: &str = "⏏";
    pub const CHECK: &str = "✓";
    pub const INFO: &str = "ⓘ";
    pub const WARN: &str = "⚠";
    pub const ERROR: &str = "✖";
    pub const ADD: &str = "+";
    pub const CLOSE: &str = "✕";
    pub const MIN: &str = "–";
    pub const BACK: &str = "←";
    pub const CURSOR: &str = "➤";
    pub const THEME: &str = "◐";
    pub const CUBE: &str = "◇";
    pub const SQUARE: &str = "□";
    pub const REMOVE: &str = "−";
    pub const TEXT: &str = "≡";
    pub const CLOCK: &str = "◔";
    pub const DEVICE: &str = "⌨";
    pub const EDIT: &str = "✎";
    pub const BATTERY: &str = "⚡";
    pub const STAR: &str = "★";
    pub const PIN: &str = "📌";
}

pub fn a(rgb: u32, alpha: f32) -> Rgba {
    rgba((rgb << 8) | (alpha.clamp(0.0, 1.0) * 255.0).round() as u32)
}

pub fn icon(code: &'static str, size: f32, color: Rgba) -> Div {
    div().font_family(ICONS).text_size(px(size)).text_color(color).flex().items_center().justify_center().child(code)
}

pub fn chip(t: Theme, ic: Option<&'static str>, label: impl Into<SharedString>, on: bool) -> Div {
    let ink = if on { rgba(t.on_ink()) } else { rgba(t.text()) };
    div()
        .px_3()
        .h(px(32.0))
        .flex()
        .items_center()
        .gap_2()
        .rounded_full()
        .text_sm()
        .cursor_pointer()
        .text_color(ink)
        .bg(rgba(if on { t.chip_on() } else { t.panel() }))
        .border_1()
        .border_color(rgba(t.border()))
        .hover(move |s| if on { s } else { s.bg(rgba(t.panel_hover())) })
        .when_some(ic, |d, i| d.child(icon(i, 15.0, ink)))
        .child(div().min_w(px(0.0)).overflow_hidden().whitespace_nowrap().text_ellipsis().child(label.into()))
}

pub fn toggle(t: Theme, label: impl Into<SharedString>, on: bool) -> Div {
    div()
        .flex()
        .items_center()
        .gap_3()
        .py_1()
        .cursor_pointer()
        .child(
            div()
                .size(px(20.0)).flex_none()
                .rounded(px(5.0))
                .border_1()
                .border_color(if on { rgba(t.chip_on()) } else { rgba(t.muted()) })
                .bg(if on { rgba(t.chip_on()) } else { rgba(0) })
                .flex()
                .items_center()
                .justify_center()
                .when(on, |d| d.child(icon(ic::CHECK, 13.0, rgba(t.on_ink())))),
        )
        .child(div().flex_1().min_w_0().text_sm().text_color(rgba(t.text())).child(label.into()))
}

pub fn panel(t: Theme) -> Div {
    div().min_w(px(0.0)).min_h(px(0.0)).rounded_xl().bg(rgba(t.panel())).border_1().border_color(rgba(t.border())).p_3()
}

pub fn caption(t: Theme, text: impl Into<SharedString>) -> Div {
    div().text_xs().text_color(rgba(t.muted())).child(text.into())
}

pub fn slot_box(t: Theme, cap: impl Into<SharedString>, value: impl Into<SharedString>, active: bool) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(caption(t, cap))
        .child(
            div()
                .min_w(px(96.0))
                .h(px(44.0))
                .px_3()
                .flex()
                .items_center()
                .justify_center()
                .rounded_lg()
                .cursor_pointer()
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgba(t.text()))
                .bg(rgba(if active { t.panel_hover() } else { t.panel() }))
                .border_2()
                .border_color(if active { a(0xA3FF12, 1.0) } else { rgba(t.border()) })
                .child(value.into()),
        )
}

pub fn round_btn(t: Theme, label: &'static str) -> Div {
    div()
        .size(px(32.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .cursor_pointer()
        .text_color(rgba(t.text()))
        .bg(rgba(t.panel()))
        .border_1()
        .border_color(rgba(t.border()))
        .hover(move |s| s.bg(rgba(t.panel_hover())))
        .child(label)
}

pub fn tap<V: 'static>(el: Stateful<Div>, cx: &mut Context<V>, f: impl Fn(&mut V, &mut Context<V>) + 'static) -> Stateful<Div> {
    el.on_click(cx.listener(move |s, _, _, cx| {
        f(s, cx);
        cx.notify();
    }))
}
