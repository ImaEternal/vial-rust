use gpui_kit::*;
use vial_core::keychron::{Dks, Socd, SOCD_MODES, DKS_ACTIONS};
use crate::{VialApp, Target, Slot, ui::{chip, tap, toggle, round_btn}};

pub struct Editor {
    pub key: Option<(usize, usize)>,
    pub hsv: [u8; 3],
    pub act: u8,
    pub press: u8,
    pub release: u8,
    pub rapid: bool,
    pub advanced: u8,
    pub dks_slot: u8,
    pub dks: Dks,
    pub socd_slot: u8,
    pub socd: Socd,
    pub socd_pick: Option<bool>,
    pub controller_axis: u8,
    pub curve: [[u8; 2]; 4],
    pub name: String,
    pub name_edit: bool,
    pub refresh: bool,
    pub reset_at: f32,
    pub snap_slot: u8,
    pub snap: vial_core::keychron::SnapPair,
}
impl Default for Editor {
    fn default() -> Self { Self { key: None, hsv: [0, 255, 180], act: 15, press: 2, release: 2, rapid: false, advanced: 0, dks_slot: 0, dks: Dks { travel: [10, 8, 30, 28], ..Dks::default() }, socd_slot: 0, socd: Socd::default(), socd_pick: None, controller_axis: 0, curve: [[0, 0], [10, 31], [30, 95], [40, 127]], name: String::new(), name_edit: false, refresh: false, reset_at: -10.0, snap_slot: 0, snap: Default::default() } }
}
impl VialApp {
    pub fn select_keychron_key(&mut self, key: Option<(usize, usize)>) {
        self.kc_edit.key = key;
        self.kc_edit.socd_pick = None;
        self.slot = Slot::Key;
        self.sync_keychron_editor();
    }
    pub fn sync_keychron_editor(&mut self) {
        self.kc_edit.refresh = false;
        let Some(v) = &self.view else { return };
        let Some(kc) = &v.ex.keychron else { return };
        self.kc_edit.snap_slot = self.kc_edit.snap_slot.min(kc.snap_click.len().saturating_sub(1) as u8);
        self.kc_edit.snap = kc.snap_click.get(self.kc_edit.snap_slot as usize).copied().unwrap_or_default();
        let Some(p) = &kc.he_data else { return };
        let local = self.kc_edit.key.and_then(|(r, c)| p.keys.get(r * v.snap.cols + c)).unwrap_or(&p.global);
        let travel = if local.mode == 0 { &p.global } else { local };
        self.kc_edit.act = travel.actuation;
        self.kc_edit.press = travel.press.max(1);
        self.kc_edit.release = travel.release.max(1);
        self.kc_edit.rapid = travel.mode == 2;
        self.kc_edit.advanced = match local.advanced { 3 => 1, 4 => 2, 5 => 3, _ => 0 };
        self.kc_edit.controller_axis = if local.advanced == 4 { local.data } else { 0 };
        self.kc_edit.dks = Dks { travel: [10, 8, 30, 28], ..Dks::default() };
        if local.advanced == 3 && let Some(dks) = p.dks.get(local.data as usize) {
            self.kc_edit.dks_slot = local.data;
            self.kc_edit.dks = *dks;
        } else {
            self.kc_edit.dks_slot = (0..p.dks.len()).find(|&i| !p.keys.iter().any(|k| k.advanced == 3 && k.data as usize == i)).unwrap_or(0) as u8;
        }
        self.kc_edit.socd_slot = self.kc_edit.socd_slot.min(p.socd.len().saturating_sub(1) as u8);
        self.kc_edit.socd = p.socd.get(self.kc_edit.socd_slot as usize).copied().unwrap_or_default();
        self.kc_edit.name = p.name.clone();
        self.kc_edit.name_edit = false;
        if let Some(curve) = kc.controller_curve { self.kc_edit.curve = curve; }
    }
    fn keychron_advanced_controls(&self, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let mut body = div().flex().flex_col().gap_3();
        let Some(v) = &self.view else { return body };
        let Some(kc) = &v.ex.keychron else { return body };
        let Some(profile) = &kc.he_data else { return body };
        let e = &self.kc_edit;
        body = body.child(div().flex().items_center().gap_2()
            .child(tap(chip(t, None, if e.name.is_empty() { "Name profile".to_owned() } else { format!("Name: {}", e.name) }, e.name_edit).id("kc-he-name"), cx, |s, _| {
                s.kc_edit.name_edit = true; s.slot = Slot::Key;
            }))
            .child(tap(chip(t, None, "Apply name", false).id("kc-name-apply"), cx, |s, cx| {
                s.kc_edit.name_edit = false;
                let name = s.kc_edit.name.clone();
                s.write(cx, "Name applied. Save the HE profile to keep it.", move |kb| kb.keychron_name_he_profile(&name));
            })));
        if e.name_edit {
            body = body.child(div().text_sm().text_color(rgba(t.muted())).child("Type a name; Backspace removes letters, Ctrl+A clears, Enter applies, Escape cancels."));
        }
        if let Some(key) = e.key {
            let mut modes = div().flex().flex_wrap().gap_1();
            for (i, name) in ["Normal", "DKS", "Game controller", "Toggle"].iter().enumerate() {
                modes = modes.child(tap(chip(t, None, *name, e.advanced == i as u8).id(("kc-advanced", i)), cx, move |s, _| {
                    s.kc_edit.advanced = i as u8; s.slot = Slot::Key;
                }));
            }
            body = body.child(modes);
            if e.advanced == 1 {
                let mut slots = div().flex().flex_wrap().gap_1();
                for n in 0..profile.dks.len() {
                    let used_elsewhere = profile.keys.iter().enumerate().any(|(i, k)| i != key.0 * v.snap.cols + key.1 && k.advanced == 3 && k.data as usize == n);
                    if used_elsewhere { continue; }
                    slots = slots.child(tap(chip(t, None, format!("DKS slot {}", n + 1), e.dks_slot as usize == n).id(("kc-dks-slot", n)), cx, move |s, _| s.kc_edit.dks_slot = n as u8));
                }
                body = body.child(slots);
                for (i, label) in ["Shallow press", "Shallow release", "Deep press", "Deep release"].iter().enumerate() {
                    body = body.child(self.kc_step(cx, ["kc-dks-sa", "kc-dks-sr", "kc-dks-da", "kc-dks-dr"][i],
                        format!("{label}: {:.1} mm", e.dks.travel[i] as f32 / 10.0), e.dks.travel[i], 39, move |e, n| e.dks.travel[i] = n));
                }
                for i in 0..4 {
                    let code = e.dks.codes[i];
                    let mut row = div().flex().flex_wrap().items_center().gap_1()
                        .child(tap(chip(t, None, format!("Output {}: {}", i + 1, v.label(code).replace('\n', " ")), self.slot == Slot::KeychronDks(i)).id(("kc-dks-code", i)), cx, move |s, _| {
                            s.slot = Slot::KeychronDks(i); s.wrap = Default::default(); s.kc_edit.name_edit = false;
                        }));
                    for (j, stage) in ["Shallow press", "Shallow release", "Deep press", "Deep release"].iter().enumerate() {
                        let action = e.dks.actions[i][j];
                        let label = DKS_ACTIONS.iter().find(|(n, _)| *n == action).map_or("Unknown", |(_, name)| *name);
                        row = row.child(tap(chip(t, None, format!("{stage}: {label}"), action != 0).id(("kc-dks-action", i * 4 + j)), cx, move |s, _| {
                            let next = (DKS_ACTIONS.iter().position(|(n, _)| *n == action).unwrap_or(0) + 1) % DKS_ACTIONS.len();
                            s.kc_edit.dks.actions[i][j] = DKS_ACTIONS[next].0;
                        }));
                    }
                    body = body.child(row);
                }
                if matches!(self.slot, Slot::KeychronDks(_)) {
                    body = body.child(tap(chip(t, None, "Close key picker", false).id("kc-dks-close"), cx, |s, _| s.slot = Slot::Key));
                }
            } else if e.advanced == 2 {
                let mut axes = div().flex().flex_wrap().gap_1();
                let labels = ["X left", "X right", "Y down", "Y up", "Z negative", "Z positive", "RX left", "RX right", "RY down", "RY up", "RZ negative", "RZ positive"];
                for id in (0..12u8).chain(13..if kc.controller_mode.is_some_and(|m| m & 1 != 0) { 29 } else { 45 }) {
                    let label = if id < 12 { labels[id as usize].into() } else { format!("Button {}", id - 12) };
                    axes = axes.child(tap(chip(t, None, label, e.controller_axis == id).id(("kc-axis", id as usize)), cx, move |s, _| s.kc_edit.controller_axis = id));
                }
                body = body.child(axes);
            }
            body = body.child(div().flex().flex_wrap().gap_2()
                .child(tap(chip(t, None, "Apply advanced mode", false).id("kc-adv-apply"), cx, move |s, cx| {
                    let (mode, dks) = (s.kc_edit.advanced, s.kc_edit.dks);
                    let index = if mode == 1 { s.kc_edit.dks_slot } else if mode == 2 { s.kc_edit.controller_axis } else { 0 };
                    s.write(cx, "Advanced mode applied. Save the HE profile to keep it.", move |kb| kb.keychron_set_he_advanced(key, mode, index, Some(dks)));
                }))
                .child(tap(chip(t, None, "Use global travel for this key", false).id("kc-he-inherit"), cx, move |s, cx| {
                    s.kc_edit.refresh = true;
                    s.write(cx, "Key now uses global travel.", move |kb| kb.keychron_inherit_he_key(key));
                })));
        }
        if !profile.socd.is_empty() {
            let mut slots = div().flex().flex_wrap().gap_1();
            for (n, pair) in profile.socd.iter().enumerate() {
                let pair = *pair;
                slots = slots.child(tap(chip(t, None, format!("SOCD {}", n + 1), e.socd_slot as usize == n).id(("kc-socd-slot", n)), cx, move |s, _| {
                    s.kc_edit.socd_slot = n as u8; s.kc_edit.socd = pair;
                }));
            }
            body = body.child(slots).child(div().flex().flex_wrap().gap_2()
                .child(tap(chip(t, None, format!("First key: {},{}", e.socd.first.0, e.socd.first.1), e.socd_pick == Some(true)).id("kc-socd-first"), cx, |s, _| s.kc_edit.socd_pick = Some(true)))
                .child(tap(chip(t, None, format!("Second key: {},{}", e.socd.second.0, e.socd.second.1), e.socd_pick == Some(false)).id("kc-socd-second"), cx, |s, _| s.kc_edit.socd_pick = Some(false))));
            if e.socd_pick.is_some() { body = body.child(div().text_sm().text_color(rgba(t.muted())).child("Choose the key from the matrix buttons above.")); }
            let mut priorities = div().flex().flex_wrap().gap_1();
            for (mode, label) in SOCD_MODES.iter().enumerate() {
                priorities = priorities.child(tap(chip(t, None, *label, e.socd.mode as usize == mode).id(("kc-socd-mode", mode)), cx, move |s, _| s.kc_edit.socd.mode = mode as u8));
            }
            body = body.child(priorities).child(tap(chip(t, None, "Apply SOCD pair", false).id("kc-socd-apply"), cx, |s, cx| {
                let (index, pair) = (s.kc_edit.socd_slot, s.kc_edit.socd);
                s.write(cx, "SOCD pair applied. Save the HE profile to keep it.", move |kb| kb.keychron_set_socd(index, pair));
            }));
        }
        if let Some(mode) = kc.controller_mode {
            let mut modes = div().flex().flex_wrap().gap_1();
            for (i, label) in ["Joystick", "XInput", "Joystick + typing", "XInput + typing"].iter().enumerate() {
                modes = modes.child(tap(chip(t, None, *label, mode as usize == i).id(("kc-controller", i)), cx, move |s, cx| s.write(cx, "Controller mode saved. Reconnect the keyboard if the host needs to refresh its device type.", move |kb| kb.keychron_set_controller_mode(i as u8))));
            }
            body = body.child(modes);
        }
        if kc.controller_curve.is_some() {
            for i in 0..4 {
                body = body.child(self.kc_step(cx, ["kc-curve-x0", "kc-curve-x1", "kc-curve-x2", "kc-curve-x3"][i], format!("Curve point {} travel: {:.1} mm", i + 1, e.curve[i][0] as f32 / 10.0), e.curve[i][0], 40, move |e, n| e.curve[i][0] = n))
                    .child(self.kc_step(cx, ["kc-curve-y0", "kc-curve-y1", "kc-curve-y2", "kc-curve-y3"][i], format!("Curve point {} output: {} / 127", i + 1, e.curve[i][1]), e.curve[i][1], 127, move |e, n| e.curve[i][1] = n));
            }
            body = body.child(tap(chip(t, None, "Save controller curve", false).id("kc-curve-save"), cx, |s, cx| {
                let curve = s.kc_edit.curve;
                s.write(cx, "Controller curve saved.", move |kb| kb.keychron_set_controller_curve(curve));
            }));
        }
        body.child(tap(chip(t, None, if kc.he_dirty { "Save HE profile *" } else { "Save HE profile" }, false).id("kc-advanced-save"), cx, |s, cx| s.write(cx, "HE profile saved.", |kb| kb.keychron_save_he())))
            .child(tap(chip(t, None, if self.t - e.reset_at < 4.0 { "Confirm reset of this HE profile" } else { "Reset this HE profile" }, false).id("kc-he-reset"), cx, |s, cx| {
            if s.t - s.kc_edit.reset_at < 4.0 {
                s.kc_edit.reset_at = -10.0; s.kc_edit.refresh = true;
                s.write(cx, "HE profile reset and saved.", |kb| kb.keychron_reset_he_profile());
            } else { s.kc_edit.reset_at = s.t; }
        }))
    }
    pub fn keychron_matrix_controls(&self, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let mut body = div().flex().flex_col().gap_3();
        let Some(matrix) = self.view.as_ref().and_then(|v| v.ex.via_rgb_matrix.as_ref()) else { return body };
        let mut effects = div().flex().flex_wrap().gap_1();
        for (id, label) in &matrix.effects {
            let id = *id;
            effects = effects.child(tap(chip(t, None, label.clone(), id == matrix.effect).id(("kc-matrix", id as usize)), cx, move |s, cx| s.write(cx, "Lighting effect applied.", move |kb| kb.keychron_set_matrix(2, &[id]))));
        }
        body = body.child(effects);
        for (id, label, val) in [(1u8, "Brightness", matrix.brightness), (3, "Speed", matrix.speed)] {
            body = body.child(div().flex().items_center().gap_2()
                .child(div().w(px(180.0)).text_sm().text_color(rgba(t.text())).child(format!("{label}: {val}")))
                .child(tap(round_btn(t, "−").id(("kc-matrix-minus", id as usize)), cx, move |s, cx| s.write(cx, "", move |kb| kb.keychron_set_matrix(id, &[val.saturating_sub(16)]))))
                .child(tap(round_btn(t, "+").id(("kc-matrix-plus", id as usize)), cx, move |s, cx| s.write(cx, "", move |kb| kb.keychron_set_matrix(id, &[val.saturating_add(16)])))));
        }
        let [hue, sat] = matrix.color;
        let mut colors = div().flex().flex_wrap().gap_1();
        for hue in (0..=255u8).step_by(24) {
            colors = colors.child(tap(chip(t, None, format!("Hue {hue}"), hue == matrix.color[0]).id(("kc-matrix-hue", hue as usize)), cx, move |s, cx| s.write(cx, "", move |kb| kb.keychron_set_matrix(4, &[hue, sat]))));
        }
        body.child(colors)
            .child(div().flex().items_center().gap_2()
                .child(div().text_sm().text_color(rgba(t.text())).child(format!("Saturation: {sat}")))
                .child(tap(round_btn(t, "−").id("kc-matrix-sat-minus"), cx, move |s, cx| s.write(cx, "", move |kb| kb.keychron_set_matrix(4, &[hue, sat.saturating_sub(16)]))))
                .child(tap(round_btn(t, "+").id("kc-matrix-sat-plus"), cx, move |s, cx| s.write(cx, "", move |kb| kb.keychron_set_matrix(4, &[hue, sat.saturating_add(16)])))))
            .child(tap(chip(t, None, "Save lighting effect", false).id("kc-matrix-save"), cx, |s, cx| s.write(cx, "Lighting effect saved.", |kb| kb.keychron_save_matrix())))
    }
    fn kc_step(&self, cx: &mut Context<Self>, id: &'static str, label: String, val: u8, max: u8, set: impl Fn(&mut Editor, u8) + Copy + 'static) -> Div {
        let t = self.theme;
        div().flex().items_center().gap_2()
            .child(div().w(px(260.0)).text_sm().text_color(rgba(t.text())).child(label))
            .child(tap(round_btn(t, "−").id((id, 0usize)), cx, move |s, _| set(&mut s.kc_edit, val.saturating_sub(1))))
            .child(tap(round_btn(t, "+").id((id, 1usize)), cx, move |s, _| set(&mut s.kc_edit, val.saturating_add(1).min(max))))
    }
    fn kc_keys(&self, cx: &mut Context<Self>, rgb: bool) -> Div {
        let t = self.theme;
        let mut keys = div().flex().flex_wrap().gap_1();
        if !rgb {
            keys = keys.child(tap(chip(t, None, "Global defaults", self.kc_edit.key.is_none()).id("kc-all"), cx, |s, _| s.select_keychron_key(None)));
        }
        if let Some(v) = &self.view {
            for p in &v.placed {
                let k = &v.keys[p.key];
                let Target::Matrix(row, col) = k.target else { continue };
                let color = v.ex.keychron.as_ref().and_then(|kc| kc.rgb.as_ref()).and_then(|r| {
                    r.leds.get(row * v.snap.cols + col).copied().flatten().and_then(|led| r.colors.get(led as usize).copied())
                });
                if rgb && color.is_none() { continue; }
                let label = format!("{} ({row},{col})", v.label(v.snap.keycode(0, k)).replace('\n', " "));
                keys = keys.child(tap(chip(t, None, label, self.kc_edit.key == Some((row, col))).id(("kc-key", p.key)), cx, move |s, _| {
                    if !rgb && let Some(first) = s.kc_edit.socd_pick.take() {
                        if first { s.kc_edit.socd.first = (row as u8, col as u8); }
                        else { s.kc_edit.socd.second = (row as u8, col as u8); }
                    } else {
                        s.select_keychron_key(Some((row, col)));
                    }
                    if let Some(hsv) = color { s.kc_edit.hsv = hsv; }
                }));
            }
        }
        keys
    }
    pub fn keychron_device_controls(&self, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let mut body = div().flex().flex_col().gap_3();
        let Some(kc) = self.view.as_ref().and_then(|v| v.ex.keychron.as_ref()) else { return body };
        body = body.child(div().text_sm().text_color(rgba(t.text())).child(format!("Keychron {}", kc.firmware_version)));
        for warning in &kc.warnings {
            body = body.child(div().text_sm().text_color(rgba(t.muted())).child(warning.clone()));
        }
        if let Some(rate) = kc.report_rate {
            let mut row = div().flex().flex_wrap().gap_1().child(div().text_sm().text_color(rgba(t.text())).child("USB polling rate"));
            for n in (0..7u8).filter(|n| kc.report_rates & (1 << n) != 0) {
                row = row.child(tap(chip(t, None, vial_core::keychron::report_rate_label(n), rate == n).id(("kc-rate", n as usize)), cx, move |s, cx| {
                    s.write(cx, "Polling rate saved.", move |kb| kb.keychron_set_report_rate(n));
                }));
            }
            body = body.child(row);
        }
        if let Some(on) = kc.nkro {
            if kc.nkro_writable {
                body = body.child(tap(toggle(t, "N-key rollover", on).id("kc-nkro"), cx, move |s, cx| s.write(cx, "NKRO saved.", move |kb| kb.keychron_set_nkro(!on))));
            } else {
                body = body.child(div().text_sm().text_color(rgba(t.muted())).child("N-key rollover is managed automatically by firmware."));
            }
        }
        if let Some((mode, ms)) = kc.debounce {
            body = body.child(div().flex().items_center().gap_2()
                .child(div().text_sm().text_color(rgba(t.text())).child(format!("Debounce: {ms} ms")))
                .child(tap(round_btn(t, "−").id("kc-db-minus"), cx, move |s, cx| s.write(cx, "Debounce saved.", move |kb| kb.keychron_set_debounce(mode, ms.saturating_sub(1)))))
                .child(tap(round_btn(t, "+").id("kc-db-plus"), cx, move |s, cx| s.write(cx, "Debounce saved.", move |kb| kb.keychron_set_debounce(mode, ms.saturating_add(1))))));
        }
        if let Some((backlight, idle)) = kc.sleep {
            let mut row = div().flex().flex_wrap().gap_1().child(div().text_sm().text_color(rgba(t.text())).child(format!("Wireless sleep · backlight {backlight}s / idle {idle}s")));
            for (i, (bl, sl)) in [(60u16, 300u16), (120, 600), (300, 1800)].into_iter().enumerate() {
                row = row.child(tap(chip(t, None, format!("{} / {} min", bl / 60, sl / 60), (bl, sl) == (backlight, idle)).id(("kc-sleep", i)), cx, move |s, cx| s.write(cx, "Wireless sleep saved.", move |kb| kb.keychron_set_lpm(bl, sl))));
            }
            body = body.child(row);
        }
        if !kc.snap_click.is_empty() {
            let mut slots = div().flex().flex_wrap().gap_1();
            for (n, pair) in kc.snap_click.iter().enumerate() {
                let pair = *pair;
                slots = slots.child(tap(chip(t, None, format!("Snap Click {}", n + 1), self.kc_edit.snap_slot as usize == n).id(("kc-snap-slot", n)), cx, move |s, _| {
                    s.kc_edit.snap_slot = n as u8; s.kc_edit.snap = pair;
                }));
            }
            let mut keys = div().flex().flex_wrap().gap_1();
            for n in 0..2 {
                let code = u16::from(self.kc_edit.snap.keys[n]);
                let label = self.view.as_ref().map(|v| v.label(code)).unwrap_or_default();
                keys = keys.child(tap(chip(t, None, format!("Key {}: {}", n + 1, label.replace('\n', " ")), self.slot == Slot::KeychronSnap(n)).id(("kc-snap-key", n)), cx, move |s, _| {
                    s.slot = Slot::KeychronSnap(n); s.wrap = Default::default(); s.kc_edit.name_edit = false;
                }));
            }
            if matches!(self.slot, Slot::KeychronSnap(_)) {
                keys = keys.child(tap(chip(t, None, "Close key picker", false).id("kc-snap-close"), cx, |s, _| s.slot = Slot::Key));
            }
            let mut priorities = div().flex().flex_wrap().gap_1();
            for (i, label) in vial_core::keychron::SNAP_MODES.iter().enumerate() {
                priorities = priorities.child(tap(chip(t, None, *label, self.kc_edit.snap.mode as usize == i).id(("kc-snap-mode", i)), cx, move |s, _| s.kc_edit.snap.mode = i as u8));
            }
            body = body.child(slots).child(keys).child(priorities).child(div().flex().flex_wrap().gap_2()
                .child(tap(chip(t, None, "Apply Snap Click pair", false).id("kc-snap-apply"), cx, |s, cx| {
                    let (slot, pair) = (s.kc_edit.snap_slot, s.kc_edit.snap);
                    s.write(cx, "Snap Click applied. Save it to keep it after unplugging.", move |kb| kb.keychron_set_snap_click(slot, pair));
                }))
                .child(tap(chip(t, None, if kc.snap_dirty { "Save Snap Click *" } else { "Save Snap Click" }, false).id("kc-snap-save"), cx, |s, cx| s.write(cx, "Snap Click saved.", |kb| kb.keychron_save_snap_click()))));
        }
        if let Some(profile) = kc.he_profile {
            let mut row = div().flex().flex_wrap().gap_1();
            for n in 0..kc.he_profiles {
                row = row.child(tap(chip(t, None, format!("HE profile {}", n + 1), n == profile).id(("kc-profile", n as usize)), cx, move |s, cx| s.write(cx, "HE profile selected.", move |kb| kb.keychron_select_he_profile(n))));
            }
            if kc.he_caps.is_some() {
                row = row.child(tap(chip(t, None, "Reload profile values", false).id("kc-he-reload"), cx, |s, cx| {
                    s.kc_edit.refresh = true;
                    s.write(cx, "HE profile values loaded.", |kb| kb.keychron_reload_he());
                }));
            }
            body = body.child(row).child(self.kc_keys(cx, false))
                .child(div().text_sm().text_color(rgba(t.muted())).child(if kc.he_data.is_some() { "Choose a key or Global defaults to load its travel settings. Changes take effect when you click Apply." } else { "Profile readback is unavailable. These values are the changes to apply, not the current settings." }))
                .child(self.kc_step(cx, "kc-act", format!("Actuation: {:.1} mm", self.kc_edit.act as f32 / 10.0), self.kc_edit.act, 39, |e, v| e.act = v))
                .child(tap(toggle(t, "Rapid trigger", self.kc_edit.rapid).id("kc-rapid"), cx, |s, _| s.kc_edit.rapid = !s.kc_edit.rapid));
            if self.kc_edit.rapid {
                body = body
                    .child(self.kc_step(cx, "kc-press", format!("Press sensitivity: {:.1} mm", self.kc_edit.press as f32 / 10.0), self.kc_edit.press, 39, |e, v| e.press = v.max(1)))
                    .child(self.kc_step(cx, "kc-release", format!("Release sensitivity: {:.1} mm", self.kc_edit.release as f32 / 10.0), self.kc_edit.release, 39, |e, v| e.release = v.max(1)));
            }
            body = body.child(div().flex().flex_wrap().gap_2()
                .child(tap(chip(t, None, "Apply travel", false).id("kc-travel"), cx, |s, cx| {
                    let keys: Vec<_> = s.kc_edit.key.into_iter().collect();
                    let (act, press, release, rapid) = (s.kc_edit.act, s.kc_edit.press, s.kc_edit.release, s.kc_edit.rapid);
                    s.write(cx, "Travel applied. Save the profile to keep it after unplugging.", move |kb| kb.keychron_set_he_keys(&keys, act, press, release, rapid));
                }))
                .child(tap(chip(t, None, if kc.he_dirty { "Save HE profile *" } else { "Save HE profile" }, false).id("kc-save-he"), cx, |s, cx| s.write(cx, "HE profile saved.", |kb| kb.keychron_save_he()))));
            body = body.child(self.keychron_advanced_controls(cx));
            if kc.calibrating {
                body = body.child(div().text_sm().text_color(rgba(t.text())).child("Press every key fully, then release it. Finish when all keys have been calibrated."))
                    .child(tap(chip(t, None, "Finish and save calibration", false).id("kc-cal-finish"), cx, |s, cx| s.write(cx, "Calibration finished.", |kb| kb.keychron_finish_calibration())));
            } else {
                body = body.child(div().text_sm().text_color(rgba(t.muted())).child("Calibration: release every key before starting; then press each key fully."))
                    .child(tap(chip(t, None, "Start calibration", false).id("kc-cal-start"), cx, |s, cx| s.write(cx, "Calibration started. Press each key fully.", |kb| kb.keychron_calibrate_he())));
            }
        }
        body
    }
    pub fn keychron_rgb_controls(&self, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let mut body = div().flex().flex_col().gap_3();
        let Some(rgb) = self.view.as_ref().and_then(|v| v.ex.keychron.as_ref()).and_then(|k| k.rgb.as_ref()) else { return body };
        body = body.child(div().text_sm().text_color(rgba(t.text())).child("Keychron per-key lighting"))
            .child(div().text_sm().text_color(rgba(t.muted())).child("Choose the keyboard's Per-key RGB lighting effect to see these colours. Select a key, edit HSV, and Apply."))
            .child(self.kc_keys(cx, true));
        let mut effects = div().flex().flex_wrap().gap_1();
        for (i, label) in ["Solid", "Breathing", "Reactive", "Wide", "Splash"].iter().enumerate() {
            effects = effects.child(tap(chip(t, None, *label, rgb.kind == i as u8).id(("kc-rgb-type", i)), cx, move |s, cx| s.write(cx, "Per-key effect applied.", move |kb| kb.keychron_set_per_key_rgb_type(i as u8))));
        }
        body = body.child(effects);
        for (i, name) in ["Hue", "Saturation", "Brightness"].iter().enumerate() {
            let set: fn(&mut Editor, u8) = match i { 0 => |e, n| e.hsv[0] = n, 1 => |e, n| e.hsv[1] = n, _ => |e, n| e.hsv[2] = n };
            body = body.child(self.kc_step(cx, ["kc-hue", "kc-sat", "kc-value"][i], format!("{name}: {}", self.kc_edit.hsv[i]), self.kc_edit.hsv[i], 255, set));
        }
        if let Some((row, col)) = self.kc_edit.key && let Some(v) = &self.view && let Some(Some(led)) = rgb.leds.get(row * v.snap.cols + col) {
            let (led, hsv) = (*led, self.kc_edit.hsv);
            body = body.child(tap(chip(t, None, "Apply colour to selected key", false).id("kc-rgb-apply"), cx, move |s, cx| s.write(cx, "Colour applied. Save lighting to keep it after unplugging.", move |kb| kb.keychron_set_rgb(led, hsv))));
        }
        body.child(tap(chip(t, None, if rgb.dirty { "Save per-key lighting *" } else { "Save per-key lighting" }, false).id("kc-rgb-save"), cx, |s, cx| s.write(cx, "Per-key lighting saved.", |kb| kb.keychron_save_rgb())))
    }
}
