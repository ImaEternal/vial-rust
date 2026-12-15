
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use vial_core::{Key, Snapshot, keycodes::Proto};

use crate::ui::{self, chip, ic, panel, tap};
use crate::VialApp;

#[derive(PartialEq, Clone, Copy)]
pub enum TesterMode {
    Typing,
    Switches,
}

pub struct TesterState {
    pub mode: TesterMode,

    pub pressed: Vec<u16>,

    pub log: Vec<String>,

    pub seen: Vec<u16>,
}

impl Default for TesterState {
    fn default() -> Self {
        Self { mode: TesterMode::Typing, pressed: vec![], log: vec![], seen: vec![] }
    }
}

pub fn kc_name(key: &str) -> Option<String> {
    let n = match key {
        "enter" => "KC_ENTER",
        "escape" => "KC_ESCAPE",
        "backspace" => "KC_BSPACE",
        "tab" => "KC_TAB",
        "space" => "KC_SPACE",
        "delete" => "KC_DELETE",
        "insert" => "KC_INSERT",
        "home" => "KC_HOME",
        "end" => "KC_END",
        "pageup" => "KC_PGUP",
        "pagedown" => "KC_PGDOWN",
        "capslock" => "KC_CAPSLOCK",
        "left" | "right" | "up" | "down" => return Some(format!("KC_{}", key.to_uppercase())),
        "-" => "KC_MINUS",
        "=" => "KC_EQUAL",
        "," => "KC_COMMA",
        "." => "KC_DOT",
        "/" => "KC_SLASH",
        ";" => "KC_SCOLON",
        "'" => "KC_QUOTE",
        "[" => "KC_LBRACKET",
        "]" => "KC_RBRACKET",
        "\\" => "KC_BSLASH",
        "`" => "KC_GRAVE",
        c if c.len() == 1 || (c.starts_with('f') && c[1..].parse::<u8>().is_ok()) => return Some(format!("KC_{}", c.to_uppercase())),
        _ => return None,
    };
    Some(n.to_owned())
}

pub fn base(proto: &Proto, code: u16) -> Option<u16> {
    match code {
        0x04..=0xFF => Some(code),
        0x0100..=0x1FFF | 0x4000..=0x4FFF => Some(code & 0xFF),
        c if (proto.mt..proto.mt + 0x2000).contains(&c) => Some(c & 0xFF),
        _ => None,
    }
}

impl TesterState {
    pub fn key_down(&mut self, code: u16, name: String) {
        if !self.pressed.contains(&code) {
            self.pressed.push(code);
            self.log.push(name);
            if self.log.len() > 14 {
                self.log.remove(0);
            }
        }
        if !self.seen.contains(&code) {
            self.seen.push(code);
        }
    }

    pub fn key_up(&mut self, code: u16) {
        self.pressed.retain(|c| *c != code);
    }

    pub fn set_mods(&mut self, ctrl: bool, shift: bool, alt: bool, gui: bool) {
        self.pressed.retain(|c| !(0xE0..=0xE7).contains(c));
        for (on, left) in [(ctrl, 0xE0), (shift, 0xE1), (alt, 0xE2), (gui, 0xE3)] {
            if on {
                self.pressed.extend([left, left + 4]);
                for c in [left, left + 4] {
                    if !self.seen.contains(&c) {
                        self.seen.push(c);
                    }
                }
            }
        }
    }

    pub fn lit(&self, proto: &Proto, keys: &[Key], snap: &Snapshot, seen: bool) -> Vec<bool> {
        let set = if seen { &self.seen } else { &self.pressed };
        keys.iter().map(|k| base(proto, snap.keycode(0, k)).is_some_and(|b| set.contains(&b))).collect()
    }
}

impl VialApp {
    pub fn page_tester(&self, cx: &mut Context<Self>, r: (f32, f32, f32, f32)) -> Div {
        let t = self.theme;
        let st = &self.tester;
        let locked = self.view.as_ref().is_some_and(|v| !v.demo && !v.ex.unlocked);
        let mode = |cx: &mut Context<Self>, id: &'static str, g: &'static str, label: &'static str, m: TesterMode| tap(chip(t, Some(g), label, st.mode == m).id(id), cx, move |s, _| s.tester.mode = m);
        let mut strip = div().flex().flex_wrap().gap_1().items_center();
        for name in st.log.iter().rev().take(12) {
            strip = strip.child(div().px_2().h(px(26.0)).flex().items_center().rounded_md().text_xs().bg(rgba(t.panel())).border_1().border_color(rgba(t.border())).text_color(rgba(t.text())).child(name.trim_start_matches("KC_").to_owned()));
        }
        let total = self.view.as_ref().map_or(0, |v| v.keys.len());
        let seen = if st.mode == TesterMode::Typing { st.seen.len() } else { self.lit.iter().filter(|l| **l).count() };
        div()
            .absolute()
            .left(px(r.0))
            .top(px(r.1))
            .w(px(r.2))
            .h(px(r.3))
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(mode(cx, "tm-typing", ic::KEYBOARD, "Typing test", TesterMode::Typing))
                    .child(mode(cx, "tm-switch", ic::DIAG, "Switch test", TesterMode::Switches))
                    .child(div().flex_1())
                    .child(div().text_sm().text_color(rgba(t.muted())).child(format!("{seen} of {total} keys seen")))
                    .child(tap(chip(t, Some(ic::SYNC), "Clear", false).id("tm-clear"), cx, |s, _| {
                        s.tester.seen.clear();
                        s.tester.log.clear();
                    })),
            )
            .when(st.mode == TesterMode::Switches && locked, |d| {
                d.child(panel(t).flex().items_center().gap_3().child(ui::icon(ic::LOCK, 18.0, rgba(t.muted()))).child(div().flex_1().text_sm().text_color(rgba(t.text())).child("The keyboard only reports its switches while unlocked. Unlocking pauses its typing until you hold the keys it shows.")).child(tap(chip(t, Some(ic::UNLOCK), "Unlock", true).id("tm-unlock"), cx, |s, cx| s.ask_unlock(cx))))
            })
            .child(div().flex_1())
            .child(if st.mode == TesterMode::Typing { div().flex().gap_2().items_center().child(ui::caption(t, "RECENT")).child(strip) } else { div().text_sm().text_color(rgba(t.muted())).child("Press each key on your keyboard. Every switch you press stays lit until you clear.") })
    }

    pub fn tester_key(&mut self, key: &str, down: bool) {
        let Some(code) = kc_name(key).and_then(|n| self.view.as_ref().and_then(|v| v.proto().parse(&n))) else { return };
        if down {
            self.tester.key_down(code, key.to_uppercase());
        } else {
            self.tester.key_up(code);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[core::prelude::v1::test]
    fn names_and_state() {
        assert_eq!(kc_name("a").as_deref(), Some("KC_A"));
        assert_eq!(kc_name("pageup").as_deref(), Some("KC_PGUP"));
        assert_eq!(kc_name("f12").as_deref(), Some("KC_F12"));
        assert_eq!(kc_name("shift"), None);
        let mut s = TesterState::default();
        s.key_down(4, "A".into());
        s.key_down(4, "A".into());
        assert_eq!((s.pressed.len(), s.log.len(), s.seen.len()), (1, 1, 1));
        s.key_up(4);
        assert!(s.pressed.is_empty() && s.seen.len() == 1);
        s.set_mods(true, false, false, false);
        assert_eq!(s.pressed, vec![0xE0, 0xE4]);
    }
}
