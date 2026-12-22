use super::*;
use crate::ui::panel;
use std::io::Read;
use std::sync::atomic::{AtomicBool, Ordering};
use vial_core::{Profile, recovery::Cell};

pub struct Recovery {
    pub info: DeviceInfo,
    pub candidates: Vec<Profile>,
    pub cells: Vec<Cell>,
    pub positions: Vec<(f32, f32, f32)>,
    pub selected: usize,
    pub busy: bool,
    pub message: String,
    pub cancel: Arc<AtomicBool>,
    pub confirmed: bool,
}

impl Recovery {
    pub fn new(info: DeviceInfo, candidates: Vec<Profile>) -> Self {
        Self { info, candidates, cells: vec![], positions: vec![], selected: 0, busy: false,
            message: "Choose a definition, search the latest catalogue, or recover a basic layout from the keyboard.".into(),
            cancel: Arc::new(AtomicBool::new(false)), confirmed: false }
    }
}

enum Connection {
    Keyboard(Keyboard, Option<String>),
    Definition(Vec<Profile>, Option<String>),
}

pub fn offline_profiles(info: &DeviceInfo) -> Vec<Profile> {
    let matches = |p: &Profile| (p.vendor_id, p.product_id) == (info.vendor_id, info.product_id);
    let saved: Vec<_> = saved_profiles().into_iter().filter(matches).collect();
    if !saved.is_empty() { return saved; }
    let builtin: Vec<_> = vial_core::builtin_profiles().into_iter().filter(matches).collect();
    if !builtin.is_empty() { return builtin; }
    vial_core::catalog::matching(info.vendor_id, info.product_id)
}

fn cache(profile: &Profile) -> Result<(), String> {
    let dir = dirs::data_local_dir().ok_or("Local profile folder is unavailable")?.join("Vial").join("profiles");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(format!("{:04x}_{:04x}.json", profile.vendor_id, profile.product_id));
    let text = serde_json::to_string_pretty(&profile.definition).map_err(|e| e.to_string())?;
    std::fs::write(path, text).map_err(|e| e.to_string())
}

fn online_profiles(info: &DeviceInfo) -> Result<Vec<Profile>, String> {
    let agent = ureq::AgentBuilder::new().timeout(std::time::Duration::from_secs(30)).build();
    let response = agent.get("https://codeload.github.com/the-via/keyboards/zip/refs/heads/master")
        .set("User-Agent", "Vial").call().map_err(|e| format!("Could not download the catalogue: {e}"))?;
    let mut bytes = Vec::new();
    response.into_reader().take(16 * 1024 * 1024 + 1).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    if bytes.len() > 16 * 1024 * 1024 { return Err("The catalogue download is too large".into()); }
    profiles_from_archive(&bytes, info.vendor_id, info.product_id)
}

fn profiles_from_archive(bytes: &[u8], vid: u16, pid: u16) -> Result<Vec<Profile>, String> {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|e| e.to_string())?;
    if archive.len() > 15000 { return Err("Too many catalogue files".into()); }
    let mut found = Vec::new();
    let mut indices: Vec<_> = (0..archive.len()).collect();
    indices.sort_by_key(|&i| archive.by_index(i).map(|f| !f.name().contains("/v3/")).unwrap_or(true));
    for i in indices {
        let mut file = archive.by_index(i).map_err(|e| e.to_string())?;
        if !file.name().ends_with(".json") || !(file.name().contains("/v3/") || file.name().contains("/src/")) || file.size() > 512 * 1024 { continue; }
        let mut text = String::new();
        if file.by_ref().take(512 * 1024 + 1).read_to_string(&mut text).is_err() || text.len() > 512 * 1024 { continue; }
        if let Ok(p) = Profile::parse(&text) {
            if (p.vendor_id, p.product_id) == (vid, pid) && !found.iter().any(|old: &Profile| old.definition["matrix"] == p.definition["matrix"] && old.definition["layouts"] == p.definition["layouts"]) { found.push(p); }
        }
    }
    Ok(found)
}

impl VialApp {
    pub fn start_via_connection(&mut self, info: DeviceInfo, chosen: Option<Profile>, cx: &mut Context<Self>) {
        self.cancel_recovery();
        self.connect_seq = self.connect_seq.wrapping_add(1);
        let seq = self.connect_seq;
        let device = info.clone();
        let online = self.settings.online_definitions;
        self.connecting = true;
        self.say(Kind::Info, format!("Opening {}…", info.title));
        cx.notify();
        let task = cx.background_executor().spawn(async move {
            if info.is_vial || info.xap {
                return with_hid(move |api| vial_core::open(api, &info).map(|kb| Connection::Keyboard(kb, None)).map_err(|e| e.to_string()));
            }
            let mut candidates = if let Some(p) = chosen { vec![p] } else {
                offline_profiles(&info)
            };
            let probe = info.clone();
            with_hid(move |api| vial_core::recovery::protocol(api, &probe).map(|_| ()).map_err(|e| e.to_string()))?;
            if candidates.is_empty() && online {
                match online_profiles(&info) {
                    Ok(found) => candidates = found,
                    Err(e) => return Ok(Connection::Definition(candidates, Some(format!("{e}. Offline recovery is still available.")))),
                }
            }
            if candidates.len() != 1 { return Ok(Connection::Definition(candidates, None)); }
            let profile = candidates.remove(0);
            let open_profile = profile.clone();
            let kb = with_hid(move |api| vial_core::open_profile(api, &info, &open_profile).map_err(|e| e.to_string()))?;
            let cache_error = cache(&profile).err();
            Ok(Connection::Keyboard(kb, cache_error))
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |s, cx| {
                if seq != s.connect_seq { return; }
                s.connecting = false;
                match result {
                    Ok(Connection::Keyboard(kb, cache_error)) => {
                        let name = kb.name.clone();
                        s.use_keyboard(kb);
                        s.device = Some(device);
                        s.sync_peek(cx);
                        let missing: Vec<_> = s.view.as_ref().map(|v| v.ex.support.iter().filter(|(_, st)| matches!(st, vial_core::Support::Failed(_))).map(|(n, _)| *n).collect()).unwrap_or_default();
                        if let Some(e) = cache_error { s.say(Kind::Warn, format!("Connected to {name}, but its definition could not be saved: {e}")); }
                        else if missing.is_empty() { s.say(Kind::Ok, format!("Connected to {name}.")); }
                        else { s.say(Kind::Info, format!("Connected to {name}. Could not read: {}.", missing.join(", "))); }
                    }
                    Ok(Connection::Definition(candidates, message)) => {
                        let mut recovery = Recovery::new(device, candidates);
                        if let Some(message) = message { recovery.message = message; }
                        s.recovery = Some(recovery);
                    }
                    Err(e) => s.say(Kind::Err, format!("Could not connect: {e}. Close other keyboard apps, reconnect the USB cable, then try again.")),
                }
                cx.notify();
            }).ok();
        }).detach();
    }

    pub fn cancel_recovery(&mut self) {
        if let Some(r) = self.recovery.take() { r.cancel.store(true, Ordering::Relaxed); }
    }

    fn recover_scan(&mut self, cx: &mut Context<Self>) {
        let Some(r) = self.recovery.as_mut().filter(|r| !r.busy) else { return };
        r.busy = true;
        r.message = "Reading layer 0, up to 32 rows × 32 columns. Your key assignments are not being changed.".into();
        let (info, cancel) = (r.info.clone(), r.cancel.clone());
        let job_cancel = cancel.clone();
        let task = cx.background_executor().spawn(async move {
            with_hid(move |api| vial_core::recovery::scan(api, &info, &job_cancel).map_err(|e| e.to_string()))
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |s, cx| {
                let Some(r) = s.recovery.as_mut().filter(|r| Arc::ptr_eq(&r.cancel, &cancel)) else { return };
                r.busy = false;
                match result {
                    Ok(cells) => {
                        r.selected = 0;
                        r.confirmed = false;
                        r.positions = cells.iter().map(|c| (c.col as f32, c.row as f32, 1.0)).collect();
                        r.cells = cells;
                        r.message = "Recovered assigned keys from layer 0. Choose a layout, select a key and adjust its position. Disabled keys and custom controls may need an original definition.".into();
                    }
                    Err(e) => r.message = e,
                }
                cx.notify();
            }).ok();
        }).detach();
    }

    fn search_via(&mut self, cx: &mut Context<Self>) {
        let Some(r) = self.recovery.as_mut().filter(|r| !r.busy) else { return };
        r.busy = true;
        r.message = "Searching the latest official VIA catalogue…".into();
        let (info, cancel) = (r.info.clone(), r.cancel.clone());
        let task = cx.background_executor().spawn(async move { online_profiles(&info) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |s, cx| {
                let Some(r) = s.recovery.as_mut().filter(|r| Arc::ptr_eq(&r.cancel, &cancel)) else { return };
                r.busy = false;
                match result {
                    Ok(candidates) => { r.message = if candidates.is_empty() { "No matching definition found. You can recover a basic layout offline or import a JSON file." } else { "Choose the definition that matches your keyboard and firmware." }.into(); r.candidates = candidates; }
                    Err(e) => r.message = format!("{e}. Offline recovery is still available."),
                }
                cx.notify();
            }).ok();
        }).detach();
    }

    fn import_via(&mut self, cx: &mut Context<Self>) {
        let Some(r) = self.recovery.as_mut().filter(|r| !r.busy) else { return };
        r.busy = true;
        let (info, cancel) = (r.info.clone(), r.cancel.clone());
        let task = cx.background_executor().spawn(async move {
            let Some(path) = rfd::FileDialog::new().set_title("Import keyboard definition").add_filter("VIA definition", &["json"]).pick_file() else { return Ok(None) };
            let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
            let mut text = String::new();
            file.take(2 * 1024 * 1024 + 1).read_to_string(&mut text).map_err(|e| e.to_string())?;
            if text.len() > 2 * 1024 * 1024 { return Err("Definition exceeds 2 MB".into()); }
            let profile = Profile::parse(&text)?;
            if (profile.vendor_id, profile.product_id) != (info.vendor_id, info.product_id) { return Err("This definition's USB IDs do not match the selected keyboard".into()); }
            Ok::<_, String>(Some(profile))
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            this.update(cx, |s, cx| {
                let Some(r) = s.recovery.as_mut().filter(|r| Arc::ptr_eq(&r.cancel, &cancel)) else { return };
                r.busy = false;
                match result { Ok(Some(p)) => { r.candidates = vec![p]; r.message = "Definition imported. Check the name below before opening it.".into(); }, Ok(None) => {}, Err(e) => r.message = e }
                cx.notify();
            }).ok();
        }).detach();
    }

    pub(crate) fn recovery_template(&mut self, ansi: bool) {
        let Some(r) = self.recovery.as_mut() else { return };
        let mut positions = std::collections::HashMap::new();
        if ansi {
            for (y, row) in crate::picker_layout::ROWS.iter().enumerate() {
                let mut x = 0.0;
                for &(code, w, _) in *row { positions.insert(code, (x, y as f32, w)); x += w; }
            }
        }
        let mut used = std::collections::HashSet::new();
        let mut extra = 0;
        r.positions = r.cells.iter().map(|cell| {
            if !ansi { return (cell.col as f32, cell.row as f32, 1.0) }
            if used.insert(cell.code) {
                if let Some(p) = positions.get(&cell.code) { return *p }
            }
            let p = ((extra % 15) as f32, 6.0 + (extra / 15) as f32, 1.0); extra += 1; p
        }).collect();
        r.confirmed = false;
        r.message = if ansi { "ANSI positions are suggestions based on current key assignments. Remapped and duplicate keys need manual positioning; extra keys are below the main rows." } else { "Matrix grid shows electrical coordinates, not physical placement. You can use it directly or move keys to match your keyboard." }.into();
    }

    fn finish_recovery(&mut self, export: bool, cx: &mut Context<Self>) {
        let Some(r) = self.recovery.as_ref().filter(|r| r.confirmed && !r.busy) else { return };
        let info = r.info.clone();
        let profile = match vial_core::recovery::profile(&info, &r.cells, &r.positions) { Ok(p) => p, Err(e) => { self.say(Kind::Err, e); return } };
        if export {
            let task = cx.background_executor().spawn(async move {
                let Some(path) = rfd::FileDialog::new().set_title("Export recovered definition").set_file_name("keyboard-definition.json").add_filter("VIA definition", &["json"]).save_file() else { return Ok(false) };
                std::fs::write(path, serde_json::to_string_pretty(&profile.definition).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
                Ok::<_, String>(true)
            });
            cx.spawn(async move |this, cx| { let res = task.await; this.update(cx, |s, cx| { match res { Ok(true) => s.say(Kind::Ok, "Definition exported."), Err(e) => s.say(Kind::Err, e), _ => {} } cx.notify(); }).ok(); }).detach();
        } else {
            if let Err(e) = cache(&profile) { self.say(Kind::Err, format!("Could not save the definition: {e}")); return; }
            self.start_via_connection(info, Some(profile), cx);
        }
    }

    pub fn recovery_overlay(&self, cx: &mut Context<Self>, vw: f32, vh: f32) -> Option<Div> {
        let r = self.recovery.as_ref()?;
        let t = self.theme;
        let w = (vw - 48.0).min(if r.cells.is_empty() { 560.0 } else { 720.0 });
        let max_h = (vh - 80.0).max(160.0).min(600.0);
        let mut content = div().id("via-recovery-content").min_h_0().max_h(px((max_h - 88.0).max(72.0))).overflow_y_scroll().flex().flex_col().gap_3()
            .child(div().text_sm().text_color(rgba(t.text())).child(r.message.clone()));
        if !r.busy {
            content = content.child(div().flex().flex_wrap().gap_2()
                .child(tap(chip(t, None, "Search latest catalogue", false).id("via-search"), cx, |s, cx| s.search_via(cx)))
                .child(tap(chip(t, None, "Import JSON", false).id("via-import"), cx, |s, cx| s.import_via(cx)))
                .child(tap(chip(t, None, "Recover offline", false).id("via-scan"), cx, |s, cx| s.recover_scan(cx))));
        }
        for (i, profile) in r.candidates.iter().enumerate() {
            let name = profile.definition["name"].as_str().unwrap_or("Keyboard definition").to_owned();
            content = content.child(tap(chip(t, None, format!("{} · {} × {} matrix", name, profile.definition["matrix"]["rows"], profile.definition["matrix"]["cols"]), false).id(("via-candidate", i)), cx, move |s, cx| {
                if let Some(r) = s.recovery.as_ref().filter(|r| !r.busy) { let (info, p) = (r.info.clone(), r.candidates[i].clone()); s.start_via_connection(info, Some(p), cx); }
            }));
        }
        if !r.cells.is_empty() && !r.busy {
            content = content.child(div().flex().flex_wrap().gap_2()
                .child(tap(chip(t, None, "Matrix grid", false).id("via-grid"), cx, |s, _| s.recovery_template(false)))
                .child(tap(chip(t, None, "ANSI keyboard", false).id("via-ansi"), cx, |s, _| s.recovery_template(true))));
            let extent_x = r.positions.iter().map(|p| p.0 + p.2).fold(1.0_f32, f32::max);
            let extent_y = r.positions.iter().map(|p| p.1 + 1.0).fold(1.0_f32, f32::max);
            let unit = ((w - 64.0) / extent_x).min(44.0);
            let mut board = div().relative().w_full().h(px(extent_y * unit)).flex_none();
            for (i, (cell, &(x, y, width))) in r.cells.iter().zip(&r.positions).enumerate() {
                let text = vial_core::keycodes::proto(6).keycodes.iter().find(|k| k.code == cell.code && !k.masked).map(|k| k.label.to_owned()).unwrap_or_else(|| format!("{:04X}", cell.code));
                board = board.child(tap(div().id(("recovered-key", i)).absolute().left(px(x * unit)).top(px(y * unit)).w(px((width * unit - 3.0).max(9.0))).h(px(unit - 3.0)).rounded_md().bg(rgba(if i == r.selected { t.chip_on() } else { t.panel_hover() })).text_color(rgba(if i == r.selected { t.on_ink() } else { t.text() })).text_xs().overflow_hidden().flex().items_center().justify_center().child(text), cx, move |s, _| { if let Some(r) = &mut s.recovery { r.selected = i; } }));
            }
            content = content.child(board);
            let i = r.selected.min(r.cells.len() - 1);
            let cell = &r.cells[i];
            content = content.child(div().text_sm().text_color(rgba(t.text())).child(format!("Selected: row {}, column {} · layer 0 code 0x{:04X}", cell.row, cell.col, cell.code)));
            let mut controls = div().flex().flex_wrap().gap_2();
            for (id, label, axis, delta) in [(0, "Left", 0, -0.25), (1, "Right", 0, 0.25), (2, "Up", 1, -0.25), (3, "Down", 1, 0.25), (4, "Narrower", 2, -0.25), (5, "Wider", 2, 0.25)] {
                controls = controls.child(tap(chip(t, None, label, false).id(("via-position", id as usize)), cx, move |s, _| { if let Some(r) = &mut s.recovery { let p = &mut r.positions[r.selected]; let value = match axis { 0 => &mut p.0, 1 => &mut p.1, _ => &mut p.2 }; *value = (*value + delta).clamp(if axis == 2 { 0.5 } else { 0.0 }, 64.0); r.confirmed = false; } }));
            }
            content = content.child(controls).child(tap(crate::ui::toggle(t, "I have reviewed the layout and key coordinates", r.confirmed).id("via-confirm"), cx, |s, _| { if let Some(r) = &mut s.recovery { r.confirmed = !r.confirmed; } }));
            if r.confirmed { content = content.child(div().flex().flex_wrap().gap_2()
                .child(tap(chip(t, None, "Save and open keyboard", true).id("via-save"), cx, |s, cx| s.finish_recovery(false, cx)))
                .child(tap(chip(t, None, "Export definition", false).id("via-export"), cx, |s, cx| s.finish_recovery(true, cx)))); }
        }
        Some(div().absolute().inset_0().bg(rgba(if t.dark { 0x00000080 } else { 0x00000033 })).occlude().flex().items_center().justify_center()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(panel(t).w(px(w)).max_h(px(max_h)).bg(rgba(t.solid())).text_color(rgba(t.text())).flex().flex_col().gap_3()
                .child(div().flex_none().flex().items_center().gap_2().child(div().flex_1().min_w_0().text_lg().text_color(rgba(t.text())).child(format!("Set up {}", r.info.title)))
                    .child(tap(chip(t, None, "Cancel", false).id("via-cancel"), cx, |s, _| s.cancel_recovery())))
                .child(content)))
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    #[test]
    fn catalogue_prefers_v3_but_keeps_distinct_matching_layouts() {
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (path, id, key, name) in [("repo/src/old.json", 2, "0,0", "Old"), ("repo/v3/new.json", 2, "0,0", "New"), ("repo/v3/variant.json", 2, "0,1", "Variant"), ("repo/v3/other.json", 3, "0,0", "Other")] {
            zip.start_file(path, zip::write::SimpleFileOptions::default()).unwrap();
            let definition = serde_json::json!({"name":name,"vendorId":"0x0001","productId":id,"matrix":{"rows":1,"cols":2},"layouts":{"keymap":[[key]]}});
            zip.write_all(definition.to_string().as_bytes()).unwrap();
        }
        let bytes = zip.finish().unwrap().into_inner();
        let found = super::profiles_from_archive(&bytes, 1, 2).unwrap();
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].definition["name"], "New");
        assert_eq!(found[1].definition["name"], "Variant");
    }

    #[test]
    fn rejects_non_catalogue_archive() {
        assert!(super::profiles_from_archive(b"not a zip", 1, 2).is_err());
    }
}
