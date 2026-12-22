
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use crate::keycodes::proto;
use crate::{Error, Keyboard, Result};

const PREFIX: u8 = 0xFE;
const DYNAMIC: u8 = 0x0D;
const SS_PREFIX: u8 = 1;
const SS_TAP: u8 = 1;
const SS_DOWN: u8 = 2;
const SS_UP: u8 = 3;
const SS_DELAY: u8 = 4;
const EXT_TAP: u8 = 5;
const EXT_DOWN: u8 = 6;
const EXT_UP: u8 = 7;
pub const RESET_KEYCODE: u16 = 0x5C00;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TapDance {
    pub on_tap: u16,
    pub on_hold: u16,
    pub on_double_tap: u16,
    pub on_tap_hold: u16,
    pub term: u16,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Combo {
    pub keys: [u16; 4],
    pub output: u16,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct KeyOverride {
    pub trigger: u16,
    pub replacement: u16,
    pub layers: u16,
    pub trigger_mods: u8,
    pub negative_mods: u8,
    pub suppressed_mods: u8,
    pub options: u8,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AltRepeat {
    pub keycode: u16,
    pub alt_keycode: u16,
    pub allowed_mods: u8,
    pub options: u8,
}

pub mod ko {
    pub const TRIGGER_DOWN: u8 = 1 << 0;
    pub const REQUIRED_MOD_DOWN: u8 = 1 << 1;
    pub const NEGATIVE_MOD_UP: u8 = 1 << 2;
    pub const ONE_MOD: u8 = 1 << 3;
    pub const NO_REREGISTER: u8 = 1 << 4;
    pub const NO_UNREGISTER_OTHER: u8 = 1 << 5;
    pub const ENABLED: u8 = 1 << 7;
}

pub mod ar {
    pub const DEFAULT_TO_THIS: u8 = 1 << 0;
    pub const BIDIRECTIONAL: u8 = 1 << 1;
    pub const IGNORE_HANDEDNESS: u8 = 1 << 2;
    pub const ENABLED: u8 = 1 << 3;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MacroAction {
    Text(String),
    Tap(Vec<u16>),
    Down(Vec<u16>),
    Up(Vec<u16>),
    Delay(u32),
}

pub fn macro_serialize(actions: &[MacroAction], vial_protocol: i32) -> Vec<u8> {
    let mut out = Vec::new();
    let advanced = vial_protocol >= 2;
    for a in actions {
        match a {
            MacroAction::Text(t) => out.extend(t.bytes().filter(|b| !(1..=4).contains(b))),
            MacroAction::Tap(k) | MacroAction::Down(k) | MacroAction::Up(k) => {
                let base = match a {
                    MacroAction::Tap(_) => SS_TAP,
                    MacroAction::Down(_) => SS_DOWN,
                    _ => SS_UP,
                };
                for &kc in k {
                    if !advanced {
                        out.extend([base, kc as u8]);
                    } else if kc < 256 {
                        out.extend([SS_PREFIX, base, kc as u8]);
                    } else {
                        let v = if kc % 256 == 0 { 0xFF00 | (kc >> 8) } else { kc };
                        out.extend([SS_PREFIX, base + 4]);
                        out.extend(v.to_le_bytes());
                    }
                }
            }
            MacroAction::Delay(d) if advanced => out.extend([SS_PREFIX, SS_DELAY, (d % 255) as u8 + 1, (d / 255) as u8 + 1]),
            MacroAction::Delay(_) => {}
        }
    }
    out
}

pub fn macro_to_json(actions: &[MacroAction], vial_protocol: i32) -> serde_json::Value {
    let p = proto(vial_protocol);
    let name = |c: u16| -> serde_json::Value { code_to_json(p, c) };
    serde_json::Value::Array(
        actions
            .iter()
            .map(|a| match a {
                MacroAction::Text(t) => serde_json::json!(["text", t]),
                MacroAction::Tap(k) => keyed("tap", k, &name),
                MacroAction::Down(k) => keyed("down", k, &name),
                MacroAction::Up(k) => keyed("up", k, &name),
                MacroAction::Delay(d) => serde_json::json!(["delay", d]),
            })
            .collect(),
    )
}

pub fn macro_from_json(value: &serde_json::Value, vial_protocol: i32) -> std::result::Result<Vec<MacroAction>, String> {
    let arr = value.as_array().ok_or_else(|| "macro JSON must be an array".to_string())?;
    let p = proto(vial_protocol);
    let code = |x: &serde_json::Value| json_to_code(p, x);
    let mut out = Vec::with_capacity(arr.len());
    for (i, item) in arr.iter().enumerate() {
        let a = item.as_array().ok_or_else(|| format!("step {i} must be an array"))?;
        let tag = a.first().and_then(|x| x.as_str()).ok_or_else(|| format!("step {i} is missing an action name"))?;
        let parse_keys = |slice: &[serde_json::Value]| -> std::result::Result<Vec<u16>, String> {
            slice.iter().map(|k| code(k).ok_or_else(|| format!("step {i} has unknown keycode {k}"))).collect()
        };
        out.push(match tag {
            "text" => MacroAction::Text(a.get(1).and_then(|x| x.as_str()).ok_or_else(|| format!("step {i} text must be a string"))?.to_owned()),
            "tap" => MacroAction::Tap(parse_keys(&a[1..])?),
            "down" => MacroAction::Down(parse_keys(&a[1..])?),
            "up" => MacroAction::Up(parse_keys(&a[1..])?),
            "delay" => MacroAction::Delay(a.get(1).and_then(|x| x.as_u64()).ok_or_else(|| format!("step {i} delay must be a number"))? as u32),
            _ => return Err(format!("step {i} has unknown action {tag:?}")),
        });
    }
    Ok(out)
}

pub fn macro_deserialize(data: &[u8], vial_protocol: i32) -> Vec<MacroAction> {
    let mut out: Vec<MacroAction> = Vec::new();
    let push = |out: &mut Vec<MacroAction>, kind: u8, kc: u16| {
        match (out.last_mut(), kind) {
            (Some(MacroAction::Tap(v)), SS_TAP) | (Some(MacroAction::Down(v)), SS_DOWN) | (Some(MacroAction::Up(v)), SS_UP) => v.push(kc),
            _ => out.push(match kind {
                SS_TAP => MacroAction::Tap(vec![kc]),
                SS_DOWN => MacroAction::Down(vec![kc]),
                _ => MacroAction::Up(vec![kc]),
            }),
        };
    };
    let text = |out: &mut Vec<MacroAction>, b: u8| match out.last_mut() {
        Some(MacroAction::Text(t)) => t.push(b as char),
        _ => out.push(MacroAction::Text((b as char).to_string())),
    };
    let mut i = 0;
    while i < data.len() {
        let b = data[i];
        if vial_protocol < 2 {
            if (SS_TAP..=SS_UP).contains(&b) {
                if i + 1 >= data.len() {
                    break;
                }
                push(&mut out, b, u16::from(data[i + 1]));
                i += 2;
            } else {
                text(&mut out, b);
                i += 1;
            }
        } else if b == SS_PREFIX {
            let Some(&act) = data.get(i + 1) else { break };
            match act {
                SS_TAP | SS_DOWN | SS_UP => {
                    let Some(&kc) = data.get(i + 2) else { break };
                    push(&mut out, act, u16::from(kc));
                    i += 3;
                }
                EXT_TAP | EXT_DOWN | EXT_UP => {
                    if i + 3 >= data.len() {
                        break;
                    }
                    let mut kc = u16::from_le_bytes([data[i + 2], data[i + 3]]);
                    if kc > 0xFF00 {
                        kc = (kc & 0xFF) << 8;
                    }
                    push(&mut out, act - 4, kc);
                    i += 4;
                }
                SS_DELAY => {
                    if i + 3 >= data.len() {
                        break;
                    }
                    out.push(MacroAction::Delay(u32::from(data[i + 2]).saturating_sub(1) + u32::from(data[i + 3]).saturating_sub(1) * 255));
                    i += 4;
                }
                _ => i += 1,
            }
        } else {
            text(&mut out, b);
            i += 1;
        }
    }
    out
}

#[derive(Debug, Clone)]
pub struct SettingField {
    pub title: String,
    pub description: String,
    pub unit: String,
    pub qsid: u16,
    pub boolean: bool,
    pub width: usize,
    pub bit: u32,
    pub min: i64,
    pub max: i64,
}

#[derive(Debug, Clone)]
pub struct SettingTab {
    pub name: String,
    pub description: String,
    pub fields: Vec<SettingField>,
}

pub fn setting_tabs() -> &'static [SettingTab] {
    static TABS: OnceLock<Vec<SettingTab>> = OnceLock::new();
    TABS.get_or_init(|| {
        let v: serde_json::Value = serde_json::from_str(include_str!("../data/qmk_settings.json")).expect("bundled settings table is valid json");
        v["tabs"]
            .as_array()
            .map(|tabs| {
                tabs.iter()
                    .map(|t| SettingTab {
                        name: t["name"].as_str().unwrap_or("").to_owned(),
                        description: t["description"].as_str().unwrap_or("").to_owned(),
                        fields: t["fields"]
                            .as_array()
                            .map(|f| {
                                f.iter()
                                    .map(|f| SettingField {
                                        title: f["title"].as_str().unwrap_or("").to_owned(),
                                        description: f["description"].as_str().unwrap_or("").to_owned(),
                                        unit: f["unit"].as_str().unwrap_or("").to_owned(),
                                        qsid: f["qsid"].as_u64().unwrap_or(0) as u16,
                                        boolean: f["type"] == "boolean",
                                        width: f["width"].as_u64().unwrap_or(1) as usize,
                                        bit: f["bit"].as_u64().unwrap_or(0) as u32,
                                        min: f["min"].as_i64().unwrap_or(0),
                                        max: f["max"].as_i64().unwrap_or(1),
                                    })
                                    .collect()
                            })
                            .unwrap_or_default(),
                    })
                    .collect()
            })
            .unwrap_or_default()
    })
}

fn setting_width(qsid: u16) -> usize {
    setting_tabs().iter().flat_map(|t| &t.fields).find(|f| f.qsid == qsid).map_or(1, |f| f.width)
}

pub const QMK_RGBLIGHT_EFFECTS: &[&str] = &[
    "All Off", "Solid Color", "Breathing 1", "Breathing 2", "Breathing 3", "Breathing 4", "Rainbow Mood 1", "Rainbow Mood 2", "Rainbow Mood 3",
    "Rainbow Swirl 1", "Rainbow Swirl 2", "Rainbow Swirl 3", "Rainbow Swirl 4", "Rainbow Swirl 5", "Rainbow Swirl 6", "Snake 1", "Snake 2",
    "Snake 3", "Snake 4", "Snake 5", "Snake 6", "Knight 1", "Knight 2", "Knight 3", "Christmas", "Gradient 1", "Gradient 2", "Gradient 3",
    "Gradient 4", "Gradient 5", "Gradient 6", "Gradient 7", "Gradient 8", "Gradient 9", "Gradient 10", "RGB Test", "Alternating",
];

pub const VIALRGB_EFFECTS: &[&str] = &[
    "Disable", "Direct Control", "Solid Color", "Alphas Mods", "Gradient Up Down", "Gradient Left Right", "Breathing", "Band Sat", "Band Val",
    "Band Pinwheel Sat", "Band Pinwheel Val", "Band Spiral Sat", "Band Spiral Val", "Cycle All", "Cycle Left Right", "Cycle Up Down",
    "Rainbow Moving Chevron", "Cycle Out In", "Cycle Out In Dual", "Cycle Pinwheel", "Cycle Spiral", "Dual Beacon", "Rainbow Beacon",
    "Rainbow Pinwheels", "Raindrops", "Jellybean Raindrops", "Hue Breathing", "Hue Pendulum", "Hue Wave", "Typing Heatmap", "Digital Rain",
    "Solid Reactive Simple", "Solid Reactive", "Solid Reactive Wide", "Solid Reactive Multiwide", "Solid Reactive Cross",
    "Solid Reactive Multicross", "Solid Reactive Nexus", "Solid Reactive Multinexus", "Splash", "Multisplash", "Solid Splash",
    "Solid Multisplash", "Pixel Rain", "Pixel Fractal",
];

#[derive(Debug, Clone, Default)]
pub struct Lighting {
    pub rgblight: bool,
    pub backlight: bool,
    pub vialrgb: bool,
    pub underglow_brightness: u8,
    pub underglow_effect: u8,
    pub underglow_speed: u8,

    pub underglow_color: (u8, u8),
    pub backlight_brightness: u8,
    pub backlight_effect: u8,
    pub rgb_max_brightness: u8,
    pub rgb_effects: Vec<u16>,
    pub rgb_mode: u16,
    pub rgb_speed: u8,

    pub rgb_hsv: (u8, u8, u8),
}

impl Lighting {
    pub fn any(&self) -> bool {
        self.rgblight || self.backlight || self.vialrgb
    }
}

#[derive(Debug, Clone, Default)]
pub struct Extras {
    pub tap_dance: Vec<TapDance>,
    pub combos: Vec<Combo>,
    pub overrides: Vec<KeyOverride>,
    pub alt_repeat: Vec<AltRepeat>,
    pub macros: Vec<Vec<MacroAction>>,
    pub macro_memory: usize,
    pub supported_settings: BTreeSet<u16>,
    pub settings: BTreeMap<u16, u32>,
    pub lighting: Lighting,
    pub via_rgb_matrix: Option<crate::keychron::MatrixLighting>,
    pub unlocked: bool,
    pub caps_word: bool,
    pub layer_lock: bool,
    pub support: Vec<(&'static str, Support)>,
    pub custom_keys: Vec<CustomKey>,
    pub keychron: Option<crate::keychron::KeychronInfo>,
    pub qmaf_actions: Option<u8>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CustomKey {
    pub code: u16,
    pub label: String,
    pub title: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Support {
    Ready,
    Absent,
    Failed(String),
}

#[derive(Debug, Clone, Default)]
pub struct Unlock {
    pub unlocked: bool,
    pub in_progress: bool,

    pub keys: Vec<(u8, u8)>,
}

fn le16(b: &[u8]) -> u16 {
    u16::from_le_bytes([b[0], b[1]])
}

impl Keyboard {
    fn dynamic_get(&mut self, op: u8, idx: usize) -> Result<[u8; 32]> {
        let r = self.send(&[PREFIX, DYNAMIC, op, idx as u8])?;
        if r[0] != 0 {
            return Err(Error::Definition(format!("dynamic entry {op}/{idx} unavailable")));
        }
        Ok(r)
    }

    fn dynamic_set(&mut self, op: u8, idx: usize, payload: &[u8]) -> Result<()> {
        let mut m = vec![PREFIX, DYNAMIC, op, idx as u8];
        m.extend_from_slice(payload);
        self.send(&m)?;
        Ok(())
    }

    pub(crate) fn load_extras(&mut self) {
        let vp = self.vial_protocol;
        self.load_custom_keys();
        self.probe("dynamic entries", vp >= 4, Self::load_dynamic);
        self.probe("macros", true, Self::load_macros);
        self.probe("QMK settings", vp >= 4, Self::load_settings);
        self.probe("lighting", true, Self::load_lighting);
        self.probe("RGB matrix", crate::keychron::matrix_effects(&self.definition["menus"]).is_some(), Self::load_via_rgb_matrix);
        self.ex.unlocked = vp < 0;
        self.probe("unlock", vp >= 0, Self::load_unlock);
        if !self.demo {
            self.ex.keychron = self.probe_keychron();
        }
    }

    fn load_custom_keys(&mut self) {
        let base: u16 = if self.vial_protocol >= 6 { 0x7E00 } else { 0x5F80 };
        let list = self.definition["customKeycodes"].as_array().cloned().unwrap_or_default();
        self.ex.custom_keys = list
            .iter()
            .enumerate()
            .map(|(i, k)| {
                let fallback = format!("USER{i:02}");
                let text = |f: &str| k[f].as_str().filter(|t| !t.is_empty()).map(str::to_owned);
                let label = text("shortName").or_else(|| text("name")).unwrap_or_else(|| fallback.clone());
                CustomKey { code: base + i as u16, title: text("title").or_else(|| text("name")).unwrap_or(fallback), label }
            })
            .collect();
    }

    fn probe(&mut self, name: &'static str, wanted: bool, load: fn(&mut Self) -> Result<()>) {
        let state = if !wanted {
            Support::Absent
        } else {
            match load(self) {
                Ok(()) => Support::Ready,
                Err(e) => Support::Failed(e.to_string()),
            }
        };
        if !matches!(state, Support::Ready) {
            match name {
                "dynamic entries" => (self.ex.tap_dance, self.ex.combos, self.ex.overrides, self.ex.alt_repeat) = Default::default(),
                "macros" => (self.ex.macros, self.ex.macro_memory) = Default::default(),
                "QMK settings" => (self.ex.supported_settings, self.ex.settings) = Default::default(),
                "lighting" => self.ex.lighting = Lighting::default(),
                _ => {}
            }
        }
        self.ex.support.push((name, state));
    }

    fn load_unlock(&mut self) -> Result<()> {
        self.ex.unlocked = self.unlock_status()?.unlocked;
        Ok(())
    }

    fn load_dynamic(&mut self) -> Result<()> {
        let r = self.send(&[PREFIX, DYNAMIC, 0x00])?;
        if r[..3] == [PREFIX, DYNAMIC, 0x00] {
            return Err(Error::Protocol { via: self.via_protocol, vial: self.vial_protocol });
        }
        let (td, cb, ov, ar) = (r[0] as usize, r[1] as usize, r[2] as usize, r[3] as usize);
        if &r[4..8] == b"QMAF" && r[8] == 1 {
            self.ex.qmaf_actions = Some(r[9]);
        }
        self.ex.caps_word = r[31] & 1 != 0;
        self.ex.layer_lock = r[31] & 2 != 0;
        for i in 0..td {
            let r = self.dynamic_get(0x01, i)?;
            self.ex.tap_dance.push(TapDance { on_tap: le16(&r[1..]), on_hold: le16(&r[3..]), on_double_tap: le16(&r[5..]), on_tap_hold: le16(&r[7..]), term: le16(&r[9..]) });
        }
        for i in 0..cb {
            let r = self.dynamic_get(0x03, i)?;
            self.ex.combos.push(Combo { keys: [le16(&r[1..]), le16(&r[3..]), le16(&r[5..]), le16(&r[7..])], output: le16(&r[9..]) });
        }
        for i in 0..ov {
            let r = self.dynamic_get(0x05, i)?;
            self.ex.overrides.push(KeyOverride { trigger: le16(&r[1..]), replacement: le16(&r[3..]), layers: le16(&r[5..]), trigger_mods: r[7], negative_mods: r[8], suppressed_mods: r[9], options: r[10] });
        }
        for i in 0..ar {
            let r = self.dynamic_get(0x07, i)?;
            self.ex.alt_repeat.push(AltRepeat { keycode: le16(&r[1..]), alt_keycode: le16(&r[3..]), allowed_mods: r[5], options: r[6] });
        }
        Ok(())
    }

    fn load_macros(&mut self) -> Result<()> {
        let vp = self.vial_protocol;
        let count = self.send(&[0x0C])?[1] as usize;
        let size = u16::from_be_bytes([self.send(&[0x0D])?[1], self.send(&[0x0D])?[2]]) as usize;
        self.ex.macro_memory = size;
        let mut raw = Vec::new();
        for off in (0..size).step_by(crate::BUFFER_FETCH_CHUNK) {
            let sz = (size - off).min(crate::BUFFER_FETCH_CHUNK);
            let r = self.send(&[0x0E, (off >> 8) as u8, off as u8, sz as u8])?;
            raw.extend_from_slice(&r[4..4 + sz]);
            if raw.iter().filter(|&&b| b == 0).count() > count {
                break;
            }
        }
        let mut parts: Vec<&[u8]> = raw.split(|&b| b == 0).collect();
        parts.resize(count, &[]);
        self.ex.macros = parts.into_iter().take(count).map(|p| macro_deserialize(p, vp)).collect();
        Ok(())
    }

    fn load_settings(&mut self) -> Result<()> {
        let mut cur = 0u16;
        while cur != 0xFFFF {
            let msg = [PREFIX, 0x09, cur as u8, (cur >> 8) as u8];
            let r = self.send(&msg)?;
            if r[..4] == msg {
                return Err(Error::Protocol { via: self.via_protocol, vial: self.vial_protocol });
            }
            let before = cur;
            for c in r.chunks_exact(2) {
                let q = le16(c);
                cur = cur.max(q);
                if q != 0xFFFF {
                    self.ex.supported_settings.insert(q);
                }
            }
            if cur == before {
                break;
            }
        }
        let known: BTreeSet<u16> = setting_tabs().iter().flat_map(|t| t.fields.iter().map(|f| f.qsid)).collect();
        for q in self.ex.supported_settings.clone().into_iter().filter(|q| known.contains(q)) {
            let r = self.send(&[PREFIX, 0x0A, q as u8, (q >> 8) as u8])?;
            if r[0] != 0 {
                return Err(Error::Definition(format!("QMK setting {q} read failed")));
            }
            let mut v = 0u32;
            for (n, b) in r[1..1 + setting_width(q).min(4)].iter().enumerate() {
                v |= u32::from(*b) << (8 * n);
            }
            self.ex.settings.insert(q, v);
        }
        Ok(())
    }

    fn load_lighting(&mut self) -> Result<()> {
        let kind = self.definition["lighting"].as_str().unwrap_or("").to_owned();
        let mut l = Lighting { rgblight: kind.contains("rgblight"), backlight: kind.contains("backlight"), vialrgb: kind == "vialrgb", ..Default::default() };
        if l.rgblight {
            l.underglow_brightness = self.send(&[0x08, 0x80])?[2];
            l.underglow_effect = self.send(&[0x08, 0x81])?[2];
            l.underglow_speed = self.send(&[0x08, 0x82])?[2];
            let c = self.send(&[0x08, 0x83])?;
            l.underglow_color = (c[2], c[3]);
        }
        if l.backlight {
            l.backlight_brightness = self.send(&[0x08, 0x09])?[2];
            l.backlight_effect = self.send(&[0x08, 0x0A])?[2];
        }
        if l.vialrgb {
            let r = self.send(&[0x08, 0x40])?;
            l.rgb_max_brightness = if r[4] == 0 { 255 } else { r[4] };
            l.rgb_effects.push(0);
            let mut max = 0u16;
            while max < 0xFFFF {
                let r = self.send(&[0x08, 0x42, max as u8, (max >> 8) as u8])?;
                let before = max;
                for c in r[2..].chunks_exact(2) {
                    let v = le16(c);
                    if v != 0xFFFF {
                        l.rgb_effects.push(v);
                    }
                    max = max.max(v);
                }
                if max == before {
                    break;
                }
            }
            l.rgb_effects.sort_unstable();
            l.rgb_effects.dedup();
            let r = self.send(&[0x08, 0x41])?;
            l.rgb_mode = le16(&r[2..]);
            l.rgb_speed = r[4];
            l.rgb_hsv = (r[5], r[6], r[7]);
        }
        self.ex.lighting = l;
        Ok(())
    }

    pub fn set_tap_dance(&mut self, i: usize, e: TapDance) -> Result<()> {
        let mut p = Vec::new();
        for v in [e.on_tap, e.on_hold, e.on_double_tap, e.on_tap_hold, e.term] {
            p.extend(v.to_le_bytes());
        }
        self.dynamic_set(0x02, i, &p)?;
        self.ex.tap_dance[i] = e;
        Ok(())
    }

    pub fn set_combo(&mut self, i: usize, e: Combo) -> Result<()> {
        let mut p = Vec::new();
        for v in e.keys.into_iter().chain([e.output]) {
            p.extend(v.to_le_bytes());
        }
        self.dynamic_set(0x04, i, &p)?;
        self.ex.combos[i] = e;
        Ok(())
    }

    pub fn set_override(&mut self, i: usize, e: KeyOverride) -> Result<()> {
        let mut p = Vec::new();
        p.extend(e.trigger.to_le_bytes());
        p.extend(e.replacement.to_le_bytes());
        p.extend(e.layers.to_le_bytes());
        p.extend([e.trigger_mods, e.negative_mods, e.suppressed_mods, e.options]);
        self.dynamic_set(0x06, i, &p)?;
        self.ex.overrides[i] = e;
        Ok(())
    }

    pub fn set_alt_repeat(&mut self, i: usize, e: AltRepeat) -> Result<()> {
        let mut p = Vec::new();
        p.extend(e.keycode.to_le_bytes());
        p.extend(e.alt_keycode.to_le_bytes());
        p.extend([e.allowed_mods, e.options]);
        self.dynamic_set(0x08, i, &p)?;
        self.ex.alt_repeat[i] = e;
        Ok(())
    }

    pub fn macros_size(&self, macros: &[Vec<MacroAction>]) -> usize {
        macros.iter().map(|m| macro_serialize(m, self.vial_protocol).len() + 1).sum()
    }

    pub fn set_macros(&mut self, macros: Vec<Vec<MacroAction>>) -> Result<()> {
        let mut data: Vec<u8> = macros.iter().flat_map(|m| macro_serialize(m, self.vial_protocol).into_iter().chain([0])).collect();
        if data.len() > self.ex.macro_memory {
            return Err(Error::Definition(format!("the macros need {} bytes but the keyboard only has {}", data.len(), self.ex.macro_memory)));
        }
        if data.is_empty() {
            data.push(0);
        }
        for (n, chunk) in data.chunks(crate::BUFFER_FETCH_CHUNK).enumerate() {
            let off = n * crate::BUFFER_FETCH_CHUNK;
            let mut m = vec![0x0F, (off >> 8) as u8, off as u8, chunk.len() as u8];
            m.extend_from_slice(chunk);
            self.send(&m)?;
        }
        self.ex.macros = macros;
        Ok(())
    }

    pub fn set_setting(&mut self, qsid: u16, value: u32) -> Result<()> {
        let w = setting_width(qsid).min(4);
        let mut m = vec![PREFIX, 0x0B, qsid as u8, (qsid >> 8) as u8];
        m.extend_from_slice(&value.to_le_bytes()[..w]);
        self.send(&m)?;
        self.ex.settings.insert(qsid, value);
        Ok(())
    }

    pub fn reset_settings(&mut self) -> Result<()> {
        self.send(&[PREFIX, 0x0C])?;
        for q in self.ex.supported_settings.clone() {
            if setting_tabs().iter().any(|t| t.fields.iter().any(|f| f.qsid == q)) {
                let r = self.send(&[PREFIX, 0x0A, q as u8, (q >> 8) as u8])?;
                let mut v = 0u32;
                for (n, b) in r[1..1 + setting_width(q).min(4)].iter().enumerate() {
                    v |= u32::from(*b) << (8 * n);
                }
                self.ex.settings.insert(q, v);
            }
        }
        Ok(())
    }

    fn light(&mut self, msg: &[u8]) -> Result<()> {
        self.send(msg)?;
        Ok(())
    }

    pub fn set_underglow(&mut self, brightness: u8, effect: u8, speed: u8, hue: u8, sat: u8) -> Result<()> {
        let l = &mut self.ex.lighting;
        let old = (l.underglow_brightness, l.underglow_effect, l.underglow_speed, l.underglow_color);
        (l.underglow_brightness, l.underglow_effect, l.underglow_speed, l.underglow_color) = (brightness, effect, speed, (hue, sat));
        if old.0 != brightness {
            self.light(&[0x07, 0x80, brightness])?;
        }
        if old.1 != effect {
            self.light(&[0x07, 0x81, effect])?;
        }
        if old.2 != speed {
            self.light(&[0x07, 0x82, speed])?;
        }
        if old.3 != (hue, sat) {
            self.light(&[0x07, 0x83, hue, sat])?;
        }
        Ok(())
    }

    pub fn set_backlight(&mut self, brightness: u8, effect: u8) -> Result<()> {
        self.ex.lighting.backlight_brightness = brightness;
        self.ex.lighting.backlight_effect = effect;
        self.light(&[0x07, 0x09, brightness])?;
        self.light(&[0x07, 0x0A, effect])
    }

    pub fn set_vialrgb(&mut self, mode: u16, speed: u8, hsv: (u8, u8, u8)) -> Result<()> {
        let l = &mut self.ex.lighting;
        let hsv = (hsv.0, hsv.1, hsv.2.min(l.rgb_max_brightness));
        (l.rgb_mode, l.rgb_speed, l.rgb_hsv) = (mode, speed, hsv);
        self.light(&[0x07, 0x41, mode as u8, (mode >> 8) as u8, speed, hsv.0, hsv.1, hsv.2])
    }

    pub fn save_lighting(&mut self) -> Result<()> {
        self.light(&[0x09])
    }

    pub fn unlock_status(&mut self) -> Result<Unlock> {
        if self.vial_protocol < 0 {
            return Ok(Unlock { unlocked: true, ..Default::default() });
        }
        let r = self.send(&[PREFIX, 0x05])?;
        let keys = (0..15).map(|x| (r[2 + x * 2], r[3 + x * 2])).filter(|&(a, b)| a != 255 && b != 255).collect();
        let u = Unlock { unlocked: r[0] != 0, in_progress: r[1] != 0, keys };
        self.ex.unlocked = u.unlocked;
        Ok(u)
    }

    pub fn unlock_start(&mut self) -> Result<()> {
        self.send(&[PREFIX, 0x06]).map(|_| ())
    }

    pub fn unlock_poll(&mut self) -> Result<(bool, u8)> {
        let r = self.send(&[PREFIX, 0x07])?;
        self.ex.unlocked = r[0] == 1;
        Ok((r[0] == 1, r[2]))
    }

    pub fn lock(&mut self) -> Result<()> {
        self.send(&[PREFIX, 0x08])?;
        self.ex.unlocked = false;
        Ok(())
    }

    pub fn matrix_poll(&mut self) -> Result<Vec<Vec<bool>>> {
        let r = self.send(&[0x02, 0x03])?;
        Ok(decode_matrix(&r, self.rows, self.cols))
    }

    pub fn save_vil(&self) -> String {
        let p = proto(self.vial_protocol);
        let name = |c: u16| -> serde_json::Value { code_to_json(p, c) };
        let layout: Vec<_> = self.snap.keymap.iter().map(|l| l.chunks(self.cols.max(1)).map(|r| r.iter().map(|&c| name(c)).collect::<Vec<_>>()).collect::<Vec<_>>()).collect();
        let encoders: Vec<_> = (0..self.layers).map(|l| (0..self.encoder_count).map(|e| vec![name(self.snap.encoders.get(&(l, e, 0)).copied().unwrap_or(0)), name(self.snap.encoders.get(&(l, e, 1)).copied().unwrap_or(0))]).collect::<Vec<_>>()).collect();
        let macros: Vec<_> = self.ex.macros.iter().map(|m| macro_to_json(m, self.vial_protocol)).collect();
        let settings: serde_json::Map<String, serde_json::Value> = self.ex.settings.iter().map(|(k, v)| (k.to_string(), (*v).into())).collect();
        serde_json::to_string_pretty(&serde_json::json!({
            "version": 1,
            "uid": self.keyboard_id,
            "layout": layout,
            "encoder_layout": encoders,
            "layout_options": self.snap.layout_options,
            "macro": macros,
            "vial_protocol": self.vial_protocol,
            "via_protocol": self.via_protocol,
            "tap_dance": self.ex.tap_dance.iter().map(|t| serde_json::json!([name(t.on_tap), name(t.on_hold), name(t.on_double_tap), name(t.on_tap_hold), t.term])).collect::<Vec<_>>(),
            "combo": self.ex.combos.iter().map(|c| serde_json::json!([name(c.keys[0]), name(c.keys[1]), name(c.keys[2]), name(c.keys[3]), name(c.output)])).collect::<Vec<_>>(),
            "key_override": self.ex.overrides.iter().map(|o| serde_json::json!({"trigger": name(o.trigger), "replacement": name(o.replacement), "layers": o.layers, "trigger_mods": o.trigger_mods, "negative_mod_mask": o.negative_mods, "suppressed_mods": o.suppressed_mods, "options": o.options})).collect::<Vec<_>>(),
            "alt_repeat_key": self.ex.alt_repeat.iter().map(|a| serde_json::json!({"keycode": name(a.keycode), "alt_keycode": name(a.alt_keycode), "allowed_mods": a.allowed_mods, "options": a.options})).collect::<Vec<_>>(),
            "settings": settings,
        }))
        .expect("serialising plain data cannot fail")
    }

    pub fn load_vil(&mut self, text: &str) -> Result<usize> {
        let backup = (!self.demo).then(|| self.save_vil());
        let res = self.apply_vil(text);
        if res.is_err() && let Some(prev) = backup {
            let _ = self.apply_vil(&prev);
        }
        res
    }

    fn apply_vil(&mut self, text: &str) -> Result<usize> {
        let bad = |m: &str| Error::Definition(format!("not a Vial layout file: {m}"));
        let v: serde_json::Value = serde_json::from_str(text).map_err(|e| bad(&e.to_string()))?;
        let p = proto(self.vial_protocol);
        let code = |j: &serde_json::Value| json_to_code(p, j);
        let mut written = 0;
        if let Some(layers) = v["layout"].as_array() {
            for (l, layer) in layers.iter().enumerate().take(self.layers) {
                for (r, row) in layer.as_array().into_iter().flatten().enumerate() {
                    for (c, j) in row.as_array().into_iter().flatten().enumerate() {
                        let Some(k) = self.keys.iter().find(|k| matches!(k.target, crate::Target::Matrix(rr, cc) if rr == r && cc == c)).cloned() else { continue };
                        if let Some(cd) = code(j) {
                            self.set_key(l, &k, cd)?;
                            written += 1;
                        }
                    }
                }
            }
        } else if let Some(layers) = v["layers"].as_array() {
            for (l, layer) in layers.iter().enumerate().take(self.layers) {
                for (idx, j) in layer.as_array().into_iter().flatten().enumerate() {
                    let (r, c) = (idx / self.cols.max(1), idx % self.cols.max(1));
                    let Some(k) = self.keys.iter().find(|k| matches!(k.target, crate::Target::Matrix(rr, cc) if rr == r && cc == c)).cloned() else { continue };
                    if let Some(cd) = code(j) {
                        self.set_key(l, &k, cd)?;
                        written += 1;
                    }
                }
            }
        } else {
            return Err(bad("no layout"));
        }
        for (l, layer) in v["encoder_layout"].as_array().into_iter().flatten().enumerate().take(self.layers) {
            for (e, pair) in layer.as_array().into_iter().flatten().enumerate() {
                for d in 0..2 {
                    let Some(k) = self.keys.iter().find(|k| matches!(k.target, crate::Target::Encoder(i, dd) if i == e && dd == d)).cloned() else { continue };
                    if let Some(cd) = pair.get(d).and_then(code) {
                        self.set_key(l, &k, cd)?;
                    }
                }
            }
        }
        if let (Some(o), false) = (v["layout_options"].as_u64(), self.layout_labels.is_empty()) {
            if !self.demo {
                let mut m = vec![0x03, 0x02];
                m.extend((o as u32).to_be_bytes());
                self.send(&m)?;
            }
            self.snap.layout_options = o as u32;
        }
        if let Some(ms) = v["macro"].as_array() {
            let mut out: Vec<Vec<MacroAction>> = ms
                .iter()
                .map(|m| {
                    m.as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|a| {
                            let a = a.as_array()?;
                            let keys = |a: &[serde_json::Value]| a.iter().filter_map(code).collect::<Vec<u16>>();
                            Some(match a.first()?.as_str()? {
                                "text" => MacroAction::Text(a.get(1)?.as_str()?.to_owned()),
                                "tap" => MacroAction::Tap(keys(&a[1..])),
                                "down" => MacroAction::Down(keys(&a[1..])),
                                "up" => MacroAction::Up(keys(&a[1..])),
                                "delay" => MacroAction::Delay(a.get(1)?.as_u64()? as u32),
                                _ => return None,
                            })
                        })
                        .collect()
                })
                .collect();
            let n = self.ex.macros.len();
            out.resize(n, Vec::new());
            out.truncate(n);
            if n > 0 {
                self.set_macros(out)?;
            }
        }
        for (i, t) in v["tap_dance"].as_array().into_iter().flatten().enumerate().take(self.ex.tap_dance.len()) {
            let g = |n: usize| t.get(n).and_then(code).unwrap_or(0);
            self.set_tap_dance(i, TapDance { on_tap: g(0), on_hold: g(1), on_double_tap: g(2), on_tap_hold: g(3), term: t.get(4).and_then(|x| x.as_u64()).unwrap_or(200) as u16 })?;
        }
        for (i, c) in v["combo"].as_array().into_iter().flatten().enumerate().take(self.ex.combos.len()) {
            let g = |n: usize| c.get(n).and_then(code).unwrap_or(0);
            self.set_combo(i, Combo { keys: [g(0), g(1), g(2), g(3)], output: g(4) })?;
        }
        for (i, o) in v["key_override"].as_array().into_iter().flatten().enumerate().take(self.ex.overrides.len()) {
            let n = |k: &str| o[k].as_u64().unwrap_or(0);
            self.set_override(i, KeyOverride { trigger: code(&o["trigger"]).unwrap_or(0), replacement: code(&o["replacement"]).unwrap_or(0), layers: n("layers") as u16, trigger_mods: n("trigger_mods") as u8, negative_mods: n("negative_mod_mask") as u8, suppressed_mods: n("suppressed_mods") as u8, options: n("options") as u8 })?;
        }
        for (i, a) in v["alt_repeat_key"].as_array().into_iter().flatten().enumerate().take(self.ex.alt_repeat.len()) {
            let n = |k: &str| a[k].as_u64().unwrap_or(0);
            self.set_alt_repeat(i, AltRepeat { keycode: code(&a["keycode"]).unwrap_or(0), alt_keycode: code(&a["alt_keycode"]).unwrap_or(0), allowed_mods: n("allowed_mods") as u8, options: n("options") as u8 })?;
        }
        for (q, val) in v["settings"].as_object().into_iter().flatten() {
            if let (Ok(q), Some(val)) = (q.parse::<u16>(), val.as_u64()) {
                if self.ex.supported_settings.contains(&q) {
                    self.set_setting(q, val as u32)?;
                }
            }
        }
        Ok(written)
    }

    pub fn export_keymap_c(&self) -> String {
        let p = proto(self.vial_protocol);
        let mut out = String::from("#include QMK_KEYBOARD_H\n\nconst uint16_t PROGMEM keymaps[][MATRIX_ROWS][MATRIX_COLS] = {\n");
        for l in 0..self.layers {
            out.push_str(&format!("    [{l}] = LAYOUT(\n"));
            let mut entries = Vec::new();
            for k in &self.keys {
                if matches!(k.target, crate::Target::Matrix(..)) {
                    let c = self.snap.keycode(l, k);
                    let j = code_to_json(p, c);
                    let s = match j.as_str() {
                        Some(s) => s.to_owned(),
                        None => format!("0x{c:04X}"),
                    };
                    entries.push(s);
                }
            }
            for chunk in entries.chunks(self.cols.max(1)) {
                out.push_str("        ");
                out.push_str(&chunk.join(", "));
                out.push_str(",\n");
            }
            if out.ends_with(",\n") {
                out.truncate(out.len() - 2);
                out.push('\n');
            }
            out.push_str("    ),\n");
        }
        out.push_str("};\n");
        out
    }

    pub(crate) fn demo_extras(&mut self) {
        let e = &mut self.ex;
        e.tap_dance = vec![TapDance { on_tap: 0x04, on_hold: 0xE1, on_double_tap: 0x05, on_tap_hold: 0, term: 200 }; 4];
        e.combos = vec![Combo::default(); 4];
        e.overrides = vec![KeyOverride::default(); 4];
        e.alt_repeat = vec![AltRepeat::default(); 2];
        e.macros = vec![vec![MacroAction::Text("hello ".into()), MacroAction::Tap(vec![0x28])], vec![], vec![], vec![]];
        e.macro_memory = 512;
        e.unlocked = true;
        e.supported_settings = setting_tabs().iter().flat_map(|t| t.fields.iter().map(|f| f.qsid)).collect();
        e.settings = e.supported_settings.iter().map(|&q| (q, 0)).collect();
        e.lighting = Lighting { vialrgb: true, rgb_max_brightness: 255, rgb_effects: (0..=6).collect(), rgb_mode: 2, rgb_speed: 128, rgb_hsv: (128, 255, 200), ..Default::default() };
    }
}

fn keyed(tag: &str, k: &[u16], name: &dyn Fn(u16) -> serde_json::Value) -> serde_json::Value {
    let mut v = vec![serde_json::Value::from(tag)];
    v.extend(k.iter().map(|&c| name(c)));
    v.into()
}

pub fn decode_matrix(r: &[u8], rows: usize, cols: usize) -> Vec<Vec<bool>> {
    let row_size = cols.div_ceil(8);
    (0..rows)
        .map(|row| {
            let start = 2 + row * row_size;
            (0..cols)
                .map(|col| {
                    let byte = start + row_size - 1 - col / 8;
                    r.get(byte).is_some_and(|b| (b >> (col % 8)) & 1 == 1)
                })
                .collect()
        })
        .collect()
}

const LAYER_OPS: [&str; 6] = ["TO", "MO", "DF", "TG", "OSL", "TT"];

fn code_to_json(p: &crate::keycodes::Proto, c: u16) -> serde_json::Value {
    if c == 0x5300 {
        return "QK_APPLE_FN".into();
    }
    if let Some(k) = p.keycodes.iter().find(|k| k.code == c && !k.masked) {
        return k.id.into();
    }
    let bases = [p.to, p.mo, p.df, p.tg, p.osl, p.tt];
    for (b, n) in bases.iter().zip(LAYER_OPS) {
        if (*b..*b + 0x20).contains(&c) {
            return format!("{n}({})", c - b).into();
        }
    }
    if (p.td..p.td + 0x100).contains(&c) {
        return format!("TD({})", c - p.td).into();
    }
    if let Some(k) = p.keycodes.iter().find(|k| k.masked && k.code == c & 0xFF00) {
        if let Some(inner) = p.keycodes.iter().find(|i| i.code == c & 0xFF && !i.masked) {
            return k.id.replace("kc", inner.id).into();
        }
    }
    c.into()
}

fn json_to_code(p: &crate::keycodes::Proto, j: &serde_json::Value) -> Option<u16> {
    if let Some(n) = j.as_u64() {
        return u16::try_from(n).ok();
    }
    let s = j.as_str()?.trim();
    if let Some(k) = p.find(s) {
        return Some(k.code);
    }
    if let Some((name, arg)) = s.strip_suffix(')').and_then(|x| x.split_once('(')) {
        if let Ok(n) = arg.trim().parse::<u16>() {
            if let Some(i) = LAYER_OPS.iter().position(|o| *o == name) {
                return Some([p.to, p.mo, p.df, p.tg, p.osl, p.tt][i] + n);
            }
            if name == "TD" {
                return Some(p.td + n);
            }
        }
        if let Some(inner) = p.find(arg.trim())
            && let Some(masked) = p.keycodes.iter().find(|k| k.masked && k.id.strip_suffix("(kc)") == Some(name))
        {
            return Some(masked.code | inner.code);
        }
    }
    p.parse(s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{MSG_LEN, Transport};
    use std::sync::{Arc, Mutex};

    struct Rec(Arc<Mutex<Vec<Vec<u8>>>>);
    impl Transport for Rec {
        fn exchange(&mut self, msg: &[u8]) -> Result<[u8; MSG_LEN]> {
            self.0.lock().unwrap().push(msg.to_vec());
            Ok([0; MSG_LEN])
        }
    }

    fn recorded() -> (Keyboard, Arc<Mutex<Vec<Vec<u8>>>>) {
        let log = Arc::new(Mutex::new(Vec::new()));
        let mut kb = Keyboard::demo();
        kb.dev = Box::new(Rec(log.clone()));
        (kb, log)
    }

    #[test]
    fn macros_round_trip_on_both_protocols() {
        let m = vec![MacroAction::Text("hi".into()), MacroAction::Tap(vec![0x04, 0x05]), MacroAction::Down(vec![0xE1]), MacroAction::Up(vec![0xE1]), MacroAction::Delay(1000)];
        let v2 = macro_serialize(&m, 6);
        assert_eq!(&v2[..2], b"hi");
        assert_eq!(&v2[2..8], &[1, 1, 0x04, 1, 1, 0x05]);
        assert_eq!(&v2[v2.len() - 4..], &[1, 4, (1000 % 255) as u8 + 1, (1000 / 255) as u8 + 1]);
        assert_eq!(macro_deserialize(&v2, 6), m);
        let v1 = vec![MacroAction::Text("ok".into()), MacroAction::Tap(vec![0x28])];
        assert_eq!(macro_deserialize(&macro_serialize(&v1, 1), 1), v1);

        let ext = vec![MacroAction::Tap(vec![0x0204, 0x5200])];
        let b = macro_serialize(&ext, 6);
        assert_eq!(b, vec![1, 5, 0x04, 0x02, 1, 5, 0x52, 0xFF]);
        assert_eq!(macro_deserialize(&b, 6), ext);

        let j = macro_to_json(&m, 6);
        assert_eq!(macro_from_json(&j, 6).unwrap(), m);
        assert!(macro_from_json(&serde_json::json!({}), 6).is_err());
        assert!(macro_from_json(&serde_json::json!([["bogus", 1]]), 6).is_err());
        assert!(macro_from_json(&serde_json::json!([["tap", "KC_NOT_A_KEY"]]), 6).is_err());
    }

    #[test]
    fn dynamic_entries_are_written_byte_exact() {
        let (mut kb, log) = recorded();
        kb.set_tap_dance(1, TapDance { on_tap: 4, on_hold: 0xE1, on_double_tap: 5, on_tap_hold: 0, term: 250 }).unwrap();
        kb.set_override(0, KeyOverride { trigger: 0x04, replacement: 0x05, layers: 0xFFFF, trigger_mods: 2, negative_mods: 0, suppressed_mods: 2, options: ko::ENABLED }).unwrap();
        kb.set_alt_repeat(1, AltRepeat { keycode: 4, alt_keycode: 5, allowed_mods: 0, options: ar::ENABLED }).unwrap();
        let l = log.lock().unwrap();
        assert_eq!(l[0], vec![0xFE, 0x0D, 0x02, 1, 4, 0, 0xE1, 0, 5, 0, 0, 0, 250, 0]);
        assert_eq!(l[1], vec![0xFE, 0x0D, 0x06, 0, 4, 0, 5, 0, 0xFF, 0xFF, 2, 0, 2, 0x80]);
        assert_eq!(l[2], vec![0xFE, 0x0D, 0x08, 1, 4, 0, 5, 0, 0, 0x08]);
    }

    #[test]
    fn matrix_bits_follow_vial_gui() {

        let mut r = [0u8; 32];
        r[2] = 0b10;
        r[3] = 0b1;
        let m = decode_matrix(&r, 2, 10);
        assert!(m[0][0] && m[0][9] && !m[0][1] && !m[1][0]);
    }

    #[test]
    fn settings_table_loads_and_writes_little_endian() {
        assert!(setting_tabs().len() >= 7);
        let (mut kb, log) = recorded();
        kb.set_setting(21, 3).unwrap();
        assert_eq!(log.lock().unwrap()[0][..4], [0xFE, 0x0B, 21, 0]);
    }

    #[test]
    fn vil_round_trips_through_the_demo_keyboard() {
        let kb = Keyboard::demo();
        let text = kb.save_vil();
        let mut other = Keyboard::demo();
        other.snap.keymap[0][1] = 0;
        let n = other.load_vil(&text).unwrap();
        assert!(n > 50);
        assert_eq!(other.snap.keymap, kb.snap.keymap);
        assert_eq!(other.ex.macros, kb.ex.macros);
        assert_eq!(other.ex.tap_dance, kb.ex.tap_dance);
        assert!(text.contains("KC_A"));
    }

    #[test]
    fn load_vil_accepts_via_layers_json() {
        let mut kb = Keyboard::demo();
        kb.snap.keymap[0][0] = 0;
        let text = r#"{"layers":[["KC_ESCAPE"]]}"#;
        let n = kb.load_vil(text).unwrap();
        assert_eq!(n, 1);
        assert_eq!(kb.snap.keymap[0][0], 0x29);
    }
}
