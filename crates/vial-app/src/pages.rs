

use gpui_kit::*;
use vial_core::{AltRepeat, KeyOverride, MacroAction, TapDance, ar, ko, setting_tabs};

use crate::ui::{self, chip, ic, icon, panel, round_btn, slot_box, tap, toggle};
use crate::{Kind, Slot, VialApp};

type Rect = (f32, f32, f32, f32);


pub fn shell(r: Rect) -> Div {
    div().absolute().left(px(r.0)).top(px(r.1)).w(px(r.2)).h(px(r.3.max(80.0))).flex().gap_4()
}

fn hsv(h: u8, s: u8, v: u8) -> u32 {
    let (h, s, v) = (f32::from(h) / 255.0 * 6.0, f32::from(s) / 255.0, f32::from(v) / 255.0);
    let (i, f) = (h.floor() as i32 % 6, h - h.floor());
    let (p, q, t) = (v * (1.0 - s), v * (1.0 - f * s), v * (1.0 - (1.0 - f) * s));
    let (r, g, b) = match i {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    ((r * 255.0) as u32) << 16 | ((g * 255.0) as u32) << 8 | (b * 255.0) as u32
}

impl VialApp {
    fn note(&self, text: &str) -> Div {
        div().text_sm().text_color(rgba(self.theme.muted())).child(text.to_owned())
    }

    fn unsupported(&self, r: Rect, what: &str) -> Div {
        let t = self.theme;
        shell(r).items_center().justify_center().child(
            panel(t)
                .flex()
                .flex_col()
                .items_center()
                .gap_2()
                .p_6()
                .child(icon(ic::INFO, 28.0, rgba(t.muted())))
                .child(div().text_base().font_weight(FontWeight::SEMIBOLD).text_color(rgba(t.text())).child(format!("{what} is not available on this keyboard")))
                .child(self.note("Its firmware does not have this feature, or it needs a newer Vial version.")),
        )
    }


    fn entry_list(&self, cx: &mut Context<Self>, prefix: &'static str, n: usize, mk: fn(usize) -> Slot) -> Stateful<Div> {
        let t = self.theme;
        let mut col = div().id(("entries", prefix.len())).w(px(150.0)).h_full().flex().flex_col().gap_1().overflow_y_scroll();
        for i in 0..n {
            col = col.child(tap(chip(t, None, format!("{prefix} {i}"), self.entry == i).id((prefix, i)), cx, move |s, _| {
                s.entry = i;
                s.slot = mk(i);
            }));
        }
        col
    }

    fn mods_row(&self, cx: &mut Context<Self>, title: &'static str, id: &'static str, value: u8, on_change: impl Fn(&mut VialApp, &mut Context<VialApp>, u8) + Clone + 'static) -> Div {
        let t = self.theme;
        let names = ["LCtrl", "LShift", "LAlt", "LWin", "RCtrl", "RShift", "RAlt", "RWin"];
        let mut row = div().flex().flex_wrap().gap_1();
        for (b, n) in names.iter().enumerate() {
            let next = value ^ (1 << b);
            let f = on_change.clone();
            row = row.child(tap(chip(t, None, *n, value & (1 << b) != 0).id((id, b)), cx, move |s, cx| f(s, cx, next)));
        }
        div().flex().flex_col().gap_1().child(ui::caption(t, title)).child(row)
    }


    fn copy_section(&mut self, cx: &mut Context<Self>, key: &'static str) {
        let Some(kb) = self.kb.clone() else { return };
        let Ok(k) = kb.lock() else { return };
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&k.save_vil())
            && let Ok(text) = serde_json::to_string_pretty(&v[key])
        {
            cx.write_to_clipboard(ClipboardItem::new_string(text));
            self.say(Kind::Ok, format!("Copied {key} JSON to clipboard."));
        }
    }

    fn paste_section(&mut self, cx: &mut Context<Self>, key: &'static str) {
        if self.view.as_ref().is_some_and(|v| !v.demo && !v.ex.unlocked) {
            self.say(Kind::Warn, "Unlock your keyboard first before pasting JSON.");
            return;
        }
        let Some(clip) = cx.read_from_clipboard().and_then(|c| c.text()) else { return };
        let Ok(arr) = serde_json::from_str::<serde_json::Value>(&clip) else {
            self.say(Kind::Err, "Clipboard is not valid JSON.");
            return;
        };
        if !arr.is_array() {
            self.say(Kind::Err, "Clipboard JSON must be an array.");
            return;
        }
        let Some(kb) = self.kb.clone() else { return };
        let task = cx.background_executor().spawn(async move {
            let mut k = kb.lock().map_err(|_| "lock".to_string())?;
            let mut vil: serde_json::Value = serde_json::from_str(&k.save_vil()).map_err(|e| e.to_string())?;
            vil[key] = arr;
            let text = serde_json::to_string(&vil).map_err(|e| e.to_string())?;
            k.load_vil(&text).map_err(|e| e.to_string())?;
            Ok::<_, String>(crate::View::of(&k))
        });
        cx.spawn(async move |this, cx| {
            let r = task.await;
            this.update(cx, |s, cx| {
                match r {
                    Ok(v) => {
                        s.view = Some(v);
                        s.say(Kind::Ok, format!("Applied {key} JSON from clipboard."));
                    }
                    Err(e) => s.say(Kind::Err, format!("Could not apply {key} JSON: {e}")),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn json_bar(&self, cx: &mut Context<Self>, key: &'static str) -> Div {
        let t = self.theme;
        div()
            .flex()
            .gap_1()
            .child(tap(chip(t, Some(ic::COPY), "Copy JSON", false).id(("cj", key.len())), cx, move |s, cx| s.copy_section(cx, key)))
            .child(tap(chip(t, Some(ic::PASTE), "Paste JSON", false).id(("pj", key.len())), cx, move |s, cx| s.paste_section(cx, key)))
    }

    fn upd_td(&mut self, cx: &mut Context<Self>, i: usize, f: impl FnOnce(&mut TapDance)) {
        let Some(v) = self.view.as_mut() else { return };
        let mut e = v.ex.tap_dance[i];
        f(&mut e);
        v.ex.tap_dance[i] = e;
        self.write(cx, format!("Tap dance {i} saved."), move |kb| kb.set_tap_dance(i, e));
    }

    pub fn page_tap_dance(&self, cx: &mut Context<Self>, r: Rect) -> Div {
        let t = self.theme;
        let Some(v) = self.view.as_ref().filter(|v| !v.ex.tap_dance.is_empty()) else { return self.unsupported(r, "Tap dance") };
        let i = self.entry.min(v.ex.tap_dance.len() - 1);
        let e = v.ex.tap_dance[i];
        let sl = |cx: &mut Context<Self>, f: u8, cap: &'static str, code: u16| tap(slot_box(t, cap, v.label(code), self.slot == Slot::Td(i, f)).id(("tds", f as usize)), cx, move |s, _| s.slot = Slot::Td(i, f));
        shell(r)
            .child(self.entry_list(cx, "Tap dance", v.ex.tap_dance.len(), |i| Slot::Td(i, 0)))
            .child(
                panel(t)
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(div().flex().justify_between().items_center().child(div().text_lg().font_weight(FontWeight::SEMIBOLD).text_color(rgba(t.text())).child(format!("Tap dance {i}"))).child(self.json_bar(cx, "tap_dance")))
                    .child(self.note("One key, up to four actions: depending on how you tap or hold it. Click a box, then pick a key below. Use TD(n) in the Keymap to put this on a key."))
                    .child(div().flex().flex_wrap().gap_4().child(sl(cx, 0, "Tap once", e.on_tap)).child(sl(cx, 1, "Hold", e.on_hold)).child(sl(cx, 2, "Tap twice", e.on_double_tap)).child(sl(cx, 3, "Tap, then hold", e.on_tap_hold)))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(div().text_sm().text_color(rgba(t.text())).child(format!("How long counts as a tap: {} ms", e.term)))
                            .child(tap(round_btn(t, "−").id("td-"), cx, move |s, cx| s.upd_td(cx, i, |e| e.term = e.term.saturating_sub(10).max(10))))
                            .child(tap(round_btn(t, "+").id("td+"), cx, move |s, cx| s.upd_td(cx, i, |e| e.term = e.term.saturating_add(10).min(5000)))),
                    ),
            )
    }


    pub fn page_combos(&self, cx: &mut Context<Self>, r: Rect) -> Div {
        let t = self.theme;
        let Some(v) = self.view.as_ref().filter(|v| !v.ex.combos.is_empty()) else { return self.unsupported(r, "Combos") };
        let i = self.entry.min(v.ex.combos.len() - 1);
        let e = v.ex.combos[i];
        let sl = |cx: &mut Context<Self>, f: u8, cap: String, code: u16| tap(slot_box(t, cap, v.label(code), self.slot == Slot::Combo(i, f)).id(("cbs", f as usize)), cx, move |s, _| s.slot = Slot::Combo(i, f));
        let mut inputs = div().flex().flex_wrap().items_end().gap_3();
        for f in 0..4u8 {
            inputs = inputs.child(sl(cx, f, format!("Key {}", f + 1), e.keys[f as usize]));
        }
        shell(r)
            .child(self.entry_list(cx, "Combo", v.ex.combos.len(), |i| Slot::Combo(i, 0)))
            .child(
                panel(t)
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(div().flex().justify_between().items_center().child(div().text_lg().font_weight(FontWeight::SEMIBOLD).text_color(rgba(t.text())).child(format!("Combo {i}"))).child(self.json_bar(cx, "combo")))
                    .child(self.note("Press the keys on the left at the same time to send the key on the right. Leave unused boxes empty."))
                    .child(div().flex().flex_wrap().items_end().gap_4().child(inputs).child(icon(ic::CHECK, 18.0, rgba(t.muted()))).child(sl(cx, 4, "Sends".into(), e.output))),
            )
    }


    fn upd_ko(&mut self, cx: &mut Context<Self>, i: usize, f: impl FnOnce(&mut KeyOverride)) {
        let Some(v) = self.view.as_mut() else { return };
        let mut e = v.ex.overrides[i];
        f(&mut e);
        v.ex.overrides[i] = e;
        self.write(cx, format!("Override {i} saved."), move |kb| kb.set_override(i, e));
    }

    pub fn page_overrides(&self, cx: &mut Context<Self>, r: Rect) -> Div {
        let t = self.theme;
        let Some(v) = self.view.as_ref().filter(|v| !v.ex.overrides.is_empty()) else { return self.unsupported(r, "Key overrides") };
        let i = self.entry.min(v.ex.overrides.len() - 1);
        let e = v.ex.overrides[i];
        let sl = |cx: &mut Context<Self>, f: u8, cap: &'static str, code: u16| tap(slot_box(t, cap, v.label(code), self.slot == Slot::Ko(i, f)).id(("kos", f as usize)), cx, move |s, _| s.slot = Slot::Ko(i, f));
        let opt = |cx: &mut Context<Self>, label: &'static str, bit: u8| tap(toggle(t, label, e.options & bit != 0).id(("koo", bit as usize)), cx, move |s, cx| s.upd_ko(cx, i, |e| e.options ^= bit));
        let mut layers = div().flex().flex_wrap().gap_1();
        for l in 0..v.layers.min(16) {
            layers = layers.child(tap(chip(t, None, format!("{l}"), e.layers & (1 << l) != 0).id(("kol", l)), cx, move |s, cx| s.upd_ko(cx, i, |e| e.layers ^= 1 << l)));
        }
        shell(r)
            .child(self.entry_list(cx, "Override", v.ex.overrides.len(), |i| Slot::Ko(i, 0)))
            .child(
                panel(t)
                    .id("ko-body")
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .overflow_y_scroll()
                    .child(div().flex().justify_between().items_center().child(div().text_lg().font_weight(FontWeight::SEMIBOLD).text_color(rgba(t.text())).child(format!("Key override {i}"))).child(self.json_bar(cx, "key_override")))
                    .child(opt(cx, "Turn this override on", ko::ENABLED))
                    .child(div().flex().gap_4().child(sl(cx, 0, "When this key is pressed", e.trigger)).child(sl(cx, 1, "send this instead", e.replacement)))
                    .child(self.mods_row(cx, "while these modifiers are held", "kotm", e.trigger_mods, move |s, cx, n| s.upd_ko(cx, i, |e| e.trigger_mods = n)))
                    .child(self.mods_row(cx, "but not while these are held", "konm", e.negative_mods, move |s, cx, n| s.upd_ko(cx, i, |e| e.negative_mods = n)))
                    .child(self.mods_row(cx, "and hide these modifiers from the computer", "kosm", e.suppressed_mods, move |s, cx, n| s.upd_ko(cx, i, |e| e.suppressed_mods = n)))
                    .child(div().flex().flex_col().gap_1().child(ui::caption(t, "On these layers")).child(layers))
                    .child(div().flex().flex_col().child(opt(cx, "Activate when the key goes down", ko::TRIGGER_DOWN)).child(opt(cx, "Activate when a required modifier goes down", ko::REQUIRED_MOD_DOWN)).child(opt(cx, "Activate when a blocking modifier goes up", ko::NEGATIVE_MOD_UP)).child(opt(cx, "Only one modifier has to match", ko::ONE_MOD)).child(opt(cx, "Do not press the key again after the override", ko::NO_REREGISTER)).child(opt(cx, "Keep the override when another key is pressed", ko::NO_UNREGISTER_OTHER))),
            )
    }


    fn upd_ar(&mut self, cx: &mut Context<Self>, i: usize, f: impl FnOnce(&mut AltRepeat)) {
        let Some(v) = self.view.as_mut() else { return };
        let mut e = v.ex.alt_repeat[i];
        f(&mut e);
        v.ex.alt_repeat[i] = e;
        self.write(cx, format!("Alt repeat {i} saved."), move |kb| kb.set_alt_repeat(i, e));
    }

    pub fn page_alt_repeat(&self, cx: &mut Context<Self>, r: Rect) -> Div {
        let t = self.theme;
        let Some(v) = self.view.as_ref().filter(|v| !v.ex.alt_repeat.is_empty()) else { return self.unsupported(r, "Alt Repeat") };
        let i = self.entry.min(v.ex.alt_repeat.len() - 1);
        let e = v.ex.alt_repeat[i];
        let sl = |cx: &mut Context<Self>, f: u8, cap: &'static str, code: u16| tap(slot_box(t, cap, v.label(code), self.slot == Slot::Ar(i, f)).id(("ars", f as usize)), cx, move |s, _| s.slot = Slot::Ar(i, f));
        let opt = |cx: &mut Context<Self>, label: &'static str, bit: u8| tap(toggle(t, label, e.options & bit != 0).id(("aro", bit as usize)), cx, move |s, cx| s.upd_ar(cx, i, |e| e.options ^= bit));
        shell(r)
            .child(self.entry_list(cx, "Alt repeat", v.ex.alt_repeat.len(), |i| Slot::Ar(i, 0)))
            .child(
                panel(t)
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(div().flex().justify_between().items_center().child(div().text_lg().font_weight(FontWeight::SEMIBOLD).text_color(rgba(t.text())).child(format!("Alt repeat {i}"))).child(self.json_bar(cx, "alt_repeat_key")))
                    .child(opt(cx, "Turn this on", ar::ENABLED))
                    .child(div().flex().gap_4().child(sl(cx, 0, "After this key", e.keycode)).child(sl(cx, 1, "Alt Repeat sends", e.alt_keycode)))
                    .child(self.mods_row(cx, "only when these modifiers are held", "arm", e.allowed_mods, move |s, cx, n| s.upd_ar(cx, i, |e| e.allowed_mods = n)))
                    .child(div().flex().flex_col().child(opt(cx, "Use this key when nothing was pressed before", ar::DEFAULT_TO_THIS)).child(opt(cx, "Works both ways (the other key repeats back)", ar::BIDIRECTIONAL)).child(opt(cx, "Ignore left or right of the modifier", ar::IGNORE_HANDEDNESS))),
            )
    }


    pub(crate) fn edit_draft(&mut self, f: impl FnOnce(&mut Vec<MacroAction>)) {
        let m = self.entry;
        if let Some(d) = self.draft.as_mut().and_then(|d| d.get_mut(m)) {
            f(d);
        }
    }

    pub fn page_macros(&self, cx: &mut Context<Self>, r: Rect) -> Div {
        let t = self.theme;
        let (Some(v), Some(draft)) = (self.view.as_ref(), self.draft.as_ref()) else { return self.unsupported(r, "Macros") };
        if draft.is_empty() {
            return self.unsupported(r, "Macros");
        }
        let m = self.entry.min(draft.len() - 1);
        let used: usize = draft.iter().map(|d| vial_core::macro_serialize(d, v.vial_protocol).len() + 1).sum();
        let total = v.ex.macro_memory;
        let over = used > total;
        let mut rows = div().flex().flex_col().gap_2();
        for (ai, act) in draft[m].iter().enumerate() {
            let (g, title) = match act {
                MacroAction::Text(_) => (ic::TEXT, "Type text"),
                MacroAction::Tap(_) => (ic::KEYBOARD, "Tap keys"),
                MacroAction::Down(_) => (ic::KEYBOARD, "Hold keys down"),
                MacroAction::Up(_) => (ic::KEYBOARD, "Release keys"),
                MacroAction::Delay(_) => (ic::CLOCK, "Wait"),
            };
            let content: Div = match act {
                MacroAction::Text(txt) => {
                    let editing = self.editing_text == Some((m, ai));
                    div().flex().flex_1().child(tap(
                        div()
                            .id(("mtext", ai))
                            .flex_1()
                            .min_h(px(38.0))
                            .px_3()
                            .flex()
                            .items_center()
                            .rounded_lg()
                            .cursor_pointer()
                            .text_sm()
                            .text_color(rgba(t.text()))
                            .bg(rgba(t.panel()))
                            .border_2()
                            .border_color(if editing { rgba(t.text()) } else { rgba(t.border()) })
                            .child(if editing { format!("{txt}▏") } else if txt.is_empty() { "Click here and type…".to_owned() } else { txt.clone() }),
                        cx,
                        move |s, _| s.editing_text = Some((m, ai)),
                    ))
                }
                MacroAction::Tap(k) | MacroAction::Down(k) | MacroAction::Up(k) => {
                    let mut row = div().flex().flex_wrap().items_end().gap_2().flex_1();
                    for (ki, code) in k.iter().enumerate() {
                        row = row.child(tap(slot_box(t, format!("Key {}", ki + 1), v.label(*code), self.slot == Slot::Macro(m, ai, ki)).id(("mk", ai * 100 + ki)), cx, move |s, _| {
                            s.slot = Slot::Macro(m, ai, ki);
                            s.editing_text = None;
                        }));
                    }
                    let n = k.len();
                    row.child(tap(chip(t, Some(ic::ADD), "Key", self.slot == Slot::Macro(m, ai, n)).id(("mka", ai)), cx, move |s, _| s.slot = Slot::Macro(m, ai, n)))
                        .child(tap(chip(t, Some(ic::REMOVE), "Last key", false).id(("mkr", ai)), cx, move |s, _| s.edit_draft(|d| {
                            if let Some(MacroAction::Tap(v) | MacroAction::Down(v) | MacroAction::Up(v)) = d.get_mut(ai) {
                                v.pop();
                            }
                        })))
                }
                MacroAction::Delay(ms) => {
                    let mut step = |label: &'static str, d: i32, id: usize| tap(chip(t, None, label, false).id(("md", ai * 10 + id)), cx, move |s, _| s.edit_draft(|v| {
                        if let Some(MacroAction::Delay(x)) = v.get_mut(ai) {
                            *x = (*x as i32 + d).clamp(0, 60000) as u32;
                        }
                    }));
                    div().flex().items_center().gap_2().flex_1().child(step("−100", -100, 0)).child(step("−10", -10, 1)).child(div().w(px(90.0)).text_center().text_sm().text_color(rgba(t.text())).child(format!("{ms} ms"))).child(step("+10", 10, 2)).child(step("+100", 100, 3))
                }
            };
            rows = rows.child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .p_2()
                    .rounded_xl()
                    .bg(rgba(t.panel()))
                    .child(div().w(px(120.0)).flex().items_center().gap_2().child(icon(g, 16.0, rgba(t.muted()))).child(div().text_sm().text_color(rgba(t.text())).child(title)))
                    .child(content)
                    .child(tap(round_btn(t, "×").id(("mdel", ai)), cx, move |s, _| s.edit_draft(|d| {
                        d.remove(ai);
                    }))),
            );
        }
        let add = |cx: &mut Context<Self>, g: &'static str, label: &'static str, id: usize, mk: fn() -> MacroAction| {
            tap(chip(t, Some(g), label, false).id(("madd", id)), cx, move |s, _| {
                s.edit_draft(|d| d.push(mk()));
                let m = s.entry;
                let ai = s.draft.as_ref().and_then(|d| d.get(m)).map_or(0, |x| x.len().saturating_sub(1));
                match s.draft.as_ref().and_then(|d| d.get(m)).and_then(|x| x.get(ai)) {
                    Some(MacroAction::Text(_)) => s.editing_text = Some((m, ai)),
                    Some(MacroAction::Tap(_) | MacroAction::Down(_) | MacroAction::Up(_)) => s.slot = Slot::Macro(m, ai, 0),
                    _ => {}
                }
            })
        };
        let locked = !v.ex.unlocked;
        let mut list = div().id("macro-list").w(px(164.0)).h_full().flex().flex_col().gap_1().overflow_y_scroll();
        for i in 0..draft.len() {
            let used_here = !draft[i].is_empty();
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(tap(chip(t, None, format!("Macro {i}{}", if used_here { " •" } else { "" }), self.entry == i).id(("macro", i)).flex_1(), cx, move |s, _| {
                        s.entry = i;
                        s.slot = Slot::Key;
                        s.editing_text = None;
                    }))
                    .child(tap(
                        div()
                            .id(("macro-edit", i))
                            .w(px(28.0))
                            .h(px(28.0))
                            .rounded_lg()
                            .bg(rgba(t.panel()))
                            .border_1()
                            .border_color(rgba(t.border()))
                            .flex()
                            .items_center()
                            .justify_center()
                            .hover(|s| s.bg(rgba(t.panel_hover())))
                            .on_hover(cx.listener(|s, h: &bool, _, cx| {
                                let msg = "Edit macro JSON (vial-gui compatible)";
                                if *h {
                                    s.tip = Some(msg);
                                } else if s.tip == Some(msg) {
                                    s.tip = None;
                                }
                                cx.notify();
                            }))
                            .child(icon(ic::EDIT, 13.0, rgba(t.muted()))),
                        cx,
                        move |s, _| {
                            let Some(v) = s.view.as_ref() else { return };
                            let Some(actions) = s.draft.as_ref().and_then(|d| d.get(i)) else { return };
                            let json = vial_core::macro_to_json(actions, v.vial_protocol);
                            let text = serde_json::to_string_pretty(&json).unwrap_or_else(|_| "[]".into());
                            s.entry = i;
                            s.slot = Slot::Key;
                            s.editing_text = None;
                            s.macro_editor_err = None;
                            s.macro_editor = Some((i, text));
                        },
                    )),
            );
        }
        shell(r).child(list).child(
            panel(t)
                .id("macro-body")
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
                        .child(div().text_lg().font_weight(FontWeight::SEMIBOLD).text_color(rgba(t.text())).child(format!("Macro {m}   (use M{m} in the Keymap)")))
                        .child(div().text_sm().text_color(if over { rgba(0xFF5C5CFF) } else { rgba(t.muted()) }).child(format!("{used} of {total} bytes used"))),
                )
                .child(div().h(px(6.0)).w_full().rounded_full().bg(rgba(t.panel_hover())).child(div().h_full().w(relative((used as f32 / total.max(1) as f32).min(1.0))).rounded_full().bg(if over { rgba(0xFF5C5CFF) } else { rgba(t.text()) })))
                .child(rows)
                .child(div().flex().flex_wrap().gap_2().child(add(cx, ic::TEXT, "Text", 0, || MacroAction::Text(String::new()))).child(add(cx, ic::KEYBOARD, "Tap keys", 1, || MacroAction::Tap(vec![]))).child(add(cx, ic::KEYBOARD, "Hold down", 2, || MacroAction::Down(vec![]))).child(add(cx, ic::KEYBOARD, "Release", 3, || MacroAction::Up(vec![]))).child(add(cx, ic::CLOCK, "Wait", 4, || MacroAction::Delay(100))).child(tap(chip(t, Some(ic::RECORD), if self.recording { "Stop recording" } else { "Record keys" }, self.recording).id("mrec"), cx, |s, _| {
                    s.recording = !s.recording;
                    s.editing_text = None;
                    if s.recording {
                        s.say(crate::Kind::Info, "Recording: press keys on your keyboard. Esc stops.");
                    }
                })))
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .child(tap(chip(t, Some(if locked { ic::LOCK } else { ic::SAVE }), if locked { "Unlock to save" } else { "Save macros" }, !locked && !over).id("msave"), cx, move |s, cx| {
                            if s.view.as_ref().is_some_and(|v| !v.ex.unlocked) {
                                s.ask_unlock(cx);
                                return;
                            }
                            let Some(d) = s.draft.clone() else { return };
                            if let Some(v) = &mut s.view {
                                v.ex.macros = d.clone();
                            }
                            s.write(cx, "Macros saved to your keyboard.", move |kb| kb.set_macros(d));
                        }))
                        .child(tap(chip(t, Some(ic::BACK), "Undo changes", false).id("mundo"), cx, |s, _| {
                            s.draft = s.view.as_ref().map(|v| v.ex.macros.clone());
                            s.editing_text = None;
                        })),
                ),
        )
    }


    pub fn page_settings(&self, cx: &mut Context<Self>, r: Rect) -> Div {
        let t = self.theme;
        let Some(v) = self.view.as_ref().filter(|v| !v.ex.settings.is_empty() || v.ex.keychron.is_some() || v.ex.battery_halves.is_some()) else { return self.unsupported(r, "QMK settings") };
        let tabs: Vec<_> = setting_tabs().iter().filter(|tab| tab.fields.iter().any(|f| v.ex.supported_settings.contains(&f.qsid))).collect();
        let ti = self.tab.min(tabs.len().saturating_sub(1));
        let mut tab_row = div().flex().flex_wrap().gap_2();
        for (n, tab) in tabs.iter().enumerate() {
            tab_row = tab_row.child(tap(chip(t, None, tab.name.clone(), n == ti).id(("stab", n)), cx, move |s, _| s.tab = n));
        }
        let mut list = div().id("settings-list").flex_1().flex().flex_col().gap_1().overflow_y_scroll();
        if let Some((l_bat, r_bat)) = v.ex.battery_halves {
            list = list.child(div().text_sm().font_weight(FontWeight::SEMIBOLD).text_color(rgba(t.text())).py_1().child(format!("Split battery · Left {l_bat}% · Right {r_bat}%")));
        }
        if let Some(kc) = &v.ex.keychron {
            let meta = match kc.battery {
                Some(b) => format!("Keychron {} · Battery {b}%", kc.firmware_version),
                None => format!("Keychron {}", kc.firmware_version),
            };
            list = list.child(div().text_sm().font_weight(FontWeight::SEMIBOLD).text_color(rgba(t.text())).py_1().child(meta));
            if let Some(rate) = kc.report_rate {
                let mut row = div().flex().flex_wrap().items_center().gap_1().py_1().child(div().text_sm().text_color(rgba(t.text())).mr_2().child("Polling rate"));
                for div_val in [0u8, 1, 2, 3, 4] {
                    let lbl = vial_core::keychron::report_rate_label(div_val);
                    row = row.child(tap(chip(t, None, lbl, rate == div_val).id(("kcrate", div_val as usize)), cx, move |s, cx| {
                        if let Some(v) = &mut s.view && let Some(k) = &mut v.ex.keychron { k.report_rate = Some(div_val); }
                        s.write(cx, format!("Polling rate set to {lbl}."), move |kb| kb.keychron_set_report_rate(div_val));
                    }));
                }
                list = list.child(row);
            }
            if let Some(nkro) = kc.nkro {
                list = list.child(tap(toggle(t, "NKRO (N-Key Rollover)", nkro).id("kcnkro"), cx, move |s, cx| {
                    let next = !nkro;
                    if let Some(v) = &mut s.view && let Some(k) = &mut v.ex.keychron { k.nkro = Some(next); }
                    s.write(cx, "NKRO updated.", move |kb| kb.keychron_set_nkro(next));
                }));
            }
            if let Some(prof) = kc.he_profile {
                let mut row = div().flex().items_center().gap_1().py_1().child(div().text_sm().text_color(rgba(t.text())).mr_2().child("Hall-Effect profile"));
                for p in 0..3u8 {
                    row = row.child(tap(chip(t, None, format!("Profile {}", p + 1), prof == p).id(("kche", p as usize)), cx, move |s, cx| {
                        if let Some(v) = &mut s.view && let Some(k) = &mut v.ex.keychron { k.he_profile = Some(p); }
                        s.write(cx, format!("HE profile {} active.", p + 1), move |kb| kb.keychron_select_he_profile(p));
                    }));
                }
                row = row.child(tap(chip(t, None, "Calibrate", false).id("kccal"), cx, |s, cx| s.write(cx, "HE calibration started.", |kb| kb.keychron_calibrate_he())));
                list = list.child(row);
                let mut travel = div().flex().flex_wrap().items_center().gap_1().py_1().child(div().text_sm().text_color(rgba(t.text())).mr_2().child("Actuation / Rapid Trigger"));
                for (lbl, act, rt, on) in [("0.5mm RT", 5u8, 2u8, true), ("1.0mm RT", 10, 3, true), ("1.5mm", 15, 0, false), ("2.0mm", 20, 0, false)] {
                    travel = travel.child(tap(chip(t, None, lbl, false).id(("kctrv", act as usize)), cx, move |s, cx| {
                        s.write(cx, format!("HE travel set ({lbl})."), move |kb| kb.keychron_set_he_travel(act, rt, on));
                    }));
                }
                list = list.child(travel);
            }
            if let Some((mode, ms)) = kc.debounce {
                list = list.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .py_1()
                        .child(div().flex_1().text_sm().text_color(rgba(t.text())).child(format!("Debounce ({ms} ms)")))
                        .child(tap(round_btn(t, "−").id("kcdb-"), cx, move |s, cx| {
                            let next = ms.saturating_sub(1);
                            if let Some(v) = &mut s.view && let Some(k) = &mut v.ex.keychron { k.debounce = Some((mode, next)); }
                            s.write(cx, format!("Debounce set to {next} ms."), move |kb| kb.keychron_set_debounce(mode, next));
                        }))
                        .child(tap(round_btn(t, "+").id("kcdb+"), cx, move |s, cx| {
                            let next = (ms + 1).min(50);
                            if let Some(v) = &mut s.view && let Some(k) = &mut v.ex.keychron { k.debounce = Some((mode, next)); }
                            s.write(cx, format!("Debounce set to {next} ms."), move |kb| kb.keychron_set_debounce(mode, next));
                        })),
                );
            }
            if kc.has(vial_core::keychron::feat::BLUETOOTH) || kc.has(vial_core::keychron::feat::P24G) {
                let mut lpm = div().flex().items_center().gap_1().py_1().child(div().text_sm().text_color(rgba(t.text())).mr_2().child("Wireless sleep"));
                for (lbl, bl, idle) in [("1 min / 5 min", 60u16, 300u16), ("2 min / 10 min", 120, 600), ("5 min / 30 min", 300, 1800)] {
                    lpm = lpm.child(tap(chip(t, None, lbl, false).id(("kclpm", bl as usize)), cx, move |s, cx| {
                        s.write(cx, format!("Wireless sleep set ({lbl})."), move |kb| kb.keychron_set_lpm(bl, idle));
                    }));
                }
                list = list.child(lpm);
            }
        }
        if let Some(tab) = tabs.get(ti) {
            for (fi, f) in tab.fields.iter().filter(|f| v.ex.supported_settings.contains(&f.qsid)).enumerate() {
                let cur = v.ex.settings.get(&f.qsid).copied().unwrap_or(0);
                let q = f.qsid;
                if f.boolean {
                    let bit = 1u32 << f.bit;
                    list = list.child(tap(toggle(t, f.title.clone(), cur & bit != 0).id(("sb", fi)), cx, move |s, cx| s.upd_setting(cx, q, cur ^ bit)));
                } else {
                    let range = f.max - f.min;
                    let step: i64 = if range >= 5000 { 100 } else if range >= 500 { 10 } else { 1 };
                    let (lo, hi) = (f.min, f.max);
                    let set = move |s: &mut VialApp, cx: &mut Context<VialApp>, d: i64| s.upd_setting(cx, q, (i64::from(cur) + d).clamp(lo, hi) as u32);
                    list = list.child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .py_1()
                            .child(div().flex_1().text_sm().text_color(rgba(t.text())).child(f.title.clone()))
                            .child(tap(round_btn(t, "«").id(("si-big", fi)), cx, move |s, cx| set(s, cx, -step * 10)))
                            .child(tap(round_btn(t, "−").id(("si-", fi)), cx, move |s, cx| set(s, cx, -step)))
                            .child(div().w(px(70.0)).text_center().text_sm().font_weight(FontWeight::SEMIBOLD).text_color(rgba(t.text())).child(format!("{cur}")))
                            .child(tap(round_btn(t, "+").id(("si+", fi)), cx, move |s, cx| set(s, cx, step)))
                            .child(tap(round_btn(t, "»").id(("si+big", fi)), cx, move |s, cx| set(s, cx, step * 10))),
                    );
                }
            }
        }
        shell(r).child(
            panel(t)
                .flex_1()
                .flex()
                .flex_col()
                .gap_3()
                .child(tab_row)
                .child(list)
                .child(div().flex().child(tap(chip(t, Some(ic::SYNC), "Reset all to defaults", false).id("sreset"), cx, |s, cx| {
                    s.write(cx, "Settings reset to the keyboard's defaults.", |kb| kb.reset_settings());
                }))),
        )
    }

    fn upd_setting(&mut self, cx: &mut Context<Self>, qsid: u16, value: u32) {
        if let Some(v) = self.view.as_mut() {
            v.ex.settings.insert(qsid, value);
        }
        self.write(cx, "", move |kb| kb.set_setting(qsid, value));
    }


    pub fn page_lighting(&self, cx: &mut Context<Self>, r: Rect) -> Div {
        let t = self.theme;
        let Some(v) = self.view.as_ref().filter(|v| v.ex.lighting.any()) else { return self.unsupported(r, "Lighting") };
        let l = v.ex.lighting.clone();
        let stepper = |cx: &mut Context<Self>, id: &'static str, label: &'static str, val: u8, step: i32, max: u8, f: fn(&mut VialApp, &mut Context<VialApp>, u8)| {
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(div().w(px(130.0)).text_sm().text_color(rgba(t.text())).child(label))
                .child(tap(round_btn(t, "−").id((id, 0usize)), cx, move |s, cx| f(s, cx, (i32::from(val) - step).clamp(0, i32::from(max)) as u8)))
                .child(div().w(px(110.0)).h(px(8.0)).rounded_full().bg(rgba(t.panel_hover())).child(div().h_full().w(relative((f32::from(val) / f32::from(max.max(1))).min(1.0))).rounded_full().bg(rgba(t.text()))))
                .child(tap(round_btn(t, "+").id((id, 1usize)), cx, move |s, cx| f(s, cx, (i32::from(val) + step).clamp(0, i32::from(max)) as u8)))
                .child(div().w(px(40.0)).text_sm().text_color(rgba(t.muted())).child(format!("{val}")))
        };
        let swatches = |cx: &mut Context<Self>, id: &'static str, cur: u8, sat: u8, f: fn(&mut VialApp, &mut Context<VialApp>, u8)| {
            let mut row = div().flex().flex_wrap().gap_1().items_center().child(div().w(px(130.0)).text_sm().text_color(rgba(t.text())).child("Colour"));
            for n in 0..12u8 {
                let h = (u16::from(n) * 255 / 12) as u8;
                let on = (i32::from(cur) - i32::from(h)).abs() < 11;
                row = row.child(tap(div().id((id, n as usize)).size(px(26.0)).rounded_full().cursor_pointer().bg(rgba((hsv(h, sat.max(160), 255) << 8) | 0xFF)).border_2().border_color(if on { rgba(t.text()) } else { rgba(0) }), cx, move |s, cx| f(s, cx, h)));
            }
            row
        };
        let mut body = div().id("light-body").flex_1().flex().flex_col().gap_3().overflow_y_scroll();
        if l.vialrgb {
            let cur = l.rgb_mode;
            let mut effects = div().flex().flex_wrap().gap_1();
            for &e in &l.rgb_effects {
                let name = vial_core::VIALRGB_EFFECTS.get(e as usize).map_or_else(|| format!("Effect {e}"), |s| (*s).to_owned());
                effects = effects.child(tap(chip(t, None, name, e == cur).id(("vfx", e as usize)), cx, move |s, cx| s.upd_vialrgb(cx, |m, _, _| *m = e)));
            }
            body = body
                .child(ui::caption(t, "EFFECT"))
                .child(effects)
                .child(stepper(cx, "vbright", "Brightness", l.rgb_hsv.2.min(l.rgb_max_brightness), 16, l.rgb_max_brightness, |s, cx, n| s.upd_vialrgb(cx, move |_, _, hsv| hsv.2 = n)))
                .child(stepper(cx, "vspeed", "Speed", l.rgb_speed, 16, 255, |s, cx, n| s.upd_vialrgb(cx, move |_, sp, _| *sp = n)))
                .child(stepper(cx, "vsat", "Colour strength", l.rgb_hsv.1, 16, 255, |s, cx, n| s.upd_vialrgb(cx, move |_, _, hsv| hsv.1 = n)))
                .child(swatches(cx, "vhue", l.rgb_hsv.0, l.rgb_hsv.1, |s, cx, n| s.upd_vialrgb(cx, move |_, _, hsv| hsv.0 = n)));
        }
        if l.rgblight {
            let cur = l.underglow_effect;
            let mut effects = div().flex().flex_wrap().gap_1();
            for (n, name) in vial_core::QMK_RGBLIGHT_EFFECTS.iter().enumerate() {
                effects = effects.child(tap(chip(t, None, *name, n as u8 == cur).id(("ufx", n)), cx, move |s, cx| s.upd_underglow(cx, move |u| u.1 = n as u8)));
            }
            body = body
                .child(ui::caption(t, "UNDERGLOW"))
                .child(effects)
                .child(stepper(cx, "ubright", "Brightness", l.underglow_brightness, 16, 255, |s, cx, n| s.upd_underglow(cx, move |u| u.0 = n)))
                .child(stepper(cx, "uspeed", "Speed", l.underglow_speed, 16, 255, |s, cx, n| s.upd_underglow(cx, move |u| u.2 = n)))
                .child(stepper(cx, "usat", "Colour strength", l.underglow_color.1, 16, 255, |s, cx, n| s.upd_underglow(cx, move |u| u.4 = n)))
                .child(swatches(cx, "uhue", l.underglow_color.0, l.underglow_color.1, |s, cx, n| s.upd_underglow(cx, move |u| u.3 = n)));
        }
        if l.backlight {
            body = body
                .child(ui::caption(t, "BACKLIGHT"))
                .child(stepper(cx, "bbright", "Brightness", l.backlight_brightness, 16, 255, |s, cx, n| s.upd_backlight(cx, Some(n), None)))
                .child(tap(toggle(t, "Breathing", l.backlight_effect != 0).id("bbreath"), cx, move |s, cx| s.upd_backlight(cx, None, Some(u8::from(l.backlight_effect == 0)))));
        }
        shell(r).child(
            panel(t).flex_1().flex().flex_col().gap_3().child(body).child(div().flex().child(tap(chip(t, Some(ic::SAVE), "Keep these lights after unplugging", false).id("lsave"), cx, |s, cx| {
                s.write(cx, "Lighting saved on the keyboard.", |kb| kb.save_lighting());
            }))),
        )
    }

    fn upd_vialrgb(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&mut u16, &mut u8, &mut (u8, u8, u8))) {
        let Some(v) = self.view.as_mut() else { return };
        let l = &mut v.ex.lighting;
        f(&mut l.rgb_mode, &mut l.rgb_speed, &mut l.rgb_hsv);
        let (m, sp, hsv) = (l.rgb_mode, l.rgb_speed, l.rgb_hsv);
        self.write(cx, "", move |kb| kb.set_vialrgb(m, sp, hsv));
    }


    fn upd_underglow(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&mut (u8, u8, u8, u8, u8))) {
        let Some(v) = self.view.as_mut() else { return };
        let l = &mut v.ex.lighting;
        let mut u = (l.underglow_brightness, l.underglow_effect, l.underglow_speed, l.underglow_color.0, l.underglow_color.1);
        f(&mut u);
        (l.underglow_brightness, l.underglow_effect, l.underglow_speed, l.underglow_color) = (u.0, u.1, u.2, (u.3, u.4));
        self.write(cx, "", move |kb| kb.set_underglow(u.0, u.1, u.2, u.3, u.4));
    }

    fn upd_backlight(&mut self, cx: &mut Context<Self>, brightness: Option<u8>, effect: Option<u8>) {
        let Some(v) = self.view.as_mut() else { return };
        let l = &mut v.ex.lighting;
        l.backlight_brightness = brightness.unwrap_or(l.backlight_brightness);
        l.backlight_effect = effect.unwrap_or(l.backlight_effect);
        let (b, e) = (l.backlight_brightness, l.backlight_effect);
        self.write(cx, "", move |kb| kb.set_backlight(b, e));
    }
}
