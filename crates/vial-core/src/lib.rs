
use std::{collections::HashMap, time::Duration};

pub mod battery;
pub mod keycodes;
pub mod catalog;
pub mod recovery;
pub mod keychron;
mod keycodes_gen;
pub mod kle;
pub mod peek;
mod profile;
pub mod qmk_convert;
pub mod xap;
pub use profile::{Profile, builtin_profiles};
pub use qmk_convert::{convert_qmk_dir, extract_vial_json_from_firmware};
mod features;
pub use features::*;

pub use kle::{Key, Target};

pub const MSG_LEN: usize = 32;
pub const BUFFER_FETCH_CHUNK: usize = 28;
const USAGE_PAGE: u16 = 0xFF60;
const USAGE: u16 = 0x61;
const VIAL_SERIAL_MAGIC: &str = "vial:f64c2b3c";
const BOOTLOADER_SERIAL_MAGIC: &str = "vibl:d4f8159c";

const CMD_VIA_GET_PROTOCOL_VERSION: u8 = 0x01;
const CMD_VIA_GET_KEYBOARD_VALUE: u8 = 0x02;
const CMD_VIA_SET_KEYBOARD_VALUE: u8 = 0x03;
const CMD_VIA_SET_KEYCODE: u8 = 0x05;
const CMD_VIA_GET_LAYER_COUNT: u8 = 0x11;
const CMD_VIA_KEYMAP_GET_BUFFER: u8 = 0x12;
const CMD_VIA_VIAL_PREFIX: u8 = 0xFE;
const VIA_LAYOUT_OPTIONS: u8 = 0x02;
const CMD_VIAL_GET_KEYBOARD_ID: u8 = 0x00;
const CMD_VIAL_GET_SIZE: u8 = 0x01;
const CMD_VIAL_GET_DEFINITION: u8 = 0x02;
const CMD_VIAL_GET_ENCODER: u8 = 0x03;
const CMD_VIAL_SET_ENCODER: u8 = 0x04;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("failed to communicate with the device")]
    NoResponse,
    #[error("unsupported protocol (via={via}, vial={vial})")]
    Protocol { via: i32, vial: i32 },
    #[error("malformed definition: {0}")]
    Definition(String),
    #[error("hid: {0}")]
    Hid(#[from] hidapi::HidError),
}
pub type Result<T> = std::result::Result<T, Error>;

pub trait Transport {
    fn exchange(&mut self, msg: &[u8]) -> Result<[u8; MSG_LEN]>;
}

pub struct HidTransport(hidapi::HidDevice);

pub struct XorTransport<T>(pub T, pub u8);

impl<T: Transport> Transport for XorTransport<T> {
    fn exchange(&mut self, msg: &[u8]) -> Result<[u8; MSG_LEN]> {
        let mut xmsg = [self.1; MSG_LEN];
        for (i, &b) in msg.iter().take(MSG_LEN).enumerate() {
            xmsg[i] = b ^ self.1;
        }
        let mut out = self.0.exchange(&xmsg)?;
        for b in &mut out {
            *b ^= self.1;
        }
        Ok(out)
    }
}

impl Transport for HidTransport {
    fn exchange(&mut self, msg: &[u8]) -> Result<[u8; MSG_LEN]> {
        assert!(msg.len() <= MSG_LEN, "message must be at most 32 bytes");
        let mut buf = [0u8; MSG_LEN + 1];
        buf[1..=msg.len()].copy_from_slice(msg);
        for attempt in 0..20 {
            if attempt > 0 {
                std::thread::sleep(Duration::from_millis(500));
            }
            if self.0.write(&buf).ok() != Some(MSG_LEN + 1) {
                continue;
            }
            let mut raw = [0u8; MSG_LEN + 1];

            while let Ok(n) = self.0.read_timeout(&mut raw, 500) {
                if n == 0 {
                    break;
                }
                let mut out = [0u8; MSG_LEN];
                if n == MSG_LEN + 1 && raw[0] == 0 {
                    out.copy_from_slice(&raw[1..]);
                } else {
                    let len = n.min(MSG_LEN);
                    out[..len].copy_from_slice(&raw[..len]);
                }
                if !peek::is_push(&out) && !keychron::is_notification(&out, msg) {
                    return Ok(out);
                }
                raw = [0u8; MSG_LEN + 1];
            }
        }
        Err(Error::NoResponse)
    }
}

struct NullTransport;
impl Transport for NullTransport {
    fn exchange(&mut self, _: &[u8]) -> Result<[u8; MSG_LEN]> {
        Ok([0; MSG_LEN])
    }
}

#[derive(Debug, Clone)]
pub struct DeviceInfo {
    pub path: std::ffi::CString,
    pub vendor_id: u16,
    pub product_id: u16,
    pub title: String,
    pub is_vial: bool,
    pub xap: bool,
}

pub fn enumerate(api: &hidapi::HidApi) -> Vec<DeviceInfo> {
    api.device_list()
        .filter_map(|d| {
            let xap = d.usage_page() == xap::USAGE_PAGE && d.usage() == xap::USAGE;
            if !xap && !(d.usage_page() == USAGE_PAGE && d.usage() == USAGE) {
                return None;
            }
            if !xap && d.serial_number().is_some_and(|s| s.contains(BOOTLOADER_SERIAL_MAGIC)) {
                return None;
            }
            let product = format!("{} {}", d.manufacturer_string().unwrap_or(""), d.product_string().unwrap_or("")).trim().to_owned();
            Some(DeviceInfo {
                path: d.path().to_owned(),
                vendor_id: d.vendor_id(),
                product_id: d.product_id(),
                title: if xap { format!("{product} (XAP)") } else { product },
                is_vial: !xap && d.serial_number().is_some_and(|s| s.contains(VIAL_SERIAL_MAGIC)),
                xap,
            })
        })
        .collect()
}

fn open_path_retry(api: &hidapi::HidApi, path: &std::ffi::CStr) -> Result<hidapi::HidDevice> {
    let mut last = None;
    for attempt in 0..3 {
        if attempt > 0 {
            std::thread::sleep(Duration::from_millis(200));
        }
        match api.open_path(path) {
            Ok(d) => return Ok(d),
            Err(e) => last = Some(e),
        }
    }
    Err(Error::Hid(last.unwrap()))
}

pub fn open(api: &hidapi::HidApi, info: &DeviceInfo) -> Result<Keyboard> {
    if info.xap {
        return open_xap(api, info);
    }
    Keyboard::load(HidTransport(open_path_retry(api, &info.path)?))
}

fn open_xap(api: &hidapi::HidApi, info: &DeviceInfo) -> Result<Keyboard> {
    let mut x = xap::Xap::new(xap::HidWire(open_path_retry(api, &info.path)?));
    x.version()?;
    let blob = x.config_blob()?;
    let text = xap::gunzip(&blob).unwrap_or(blob);
    let json: serde_json::Value = serde_json::from_slice(&text).map_err(|e| Error::Definition(e.to_string()))?;
    Keyboard::load_xap(x, xap::board_from_info(&json)?)
}

pub fn open_profile(api: &hidapi::HidApi, info: &DeviceInfo, profile: &Profile) -> Result<Keyboard> {
    Keyboard::load_profile(HidTransport(open_path_retry(api, &info.path)?), profile.definition.clone())
}

#[derive(Debug, Clone, PartialEq)]
pub enum LayoutLabel {
    Bool(String),
    Select(String, Vec<String>),
}

impl LayoutLabel {
    pub fn name(&self) -> &str {
        match self {
            Self::Bool(n) | Self::Select(n, _) => n,
        }
    }

    fn width(&self) -> u32 {
        match self {
            Self::Bool(_) => 1,
            Self::Select(_, o) => (usize::BITS - (o.len().max(1) - 1).leading_zeros()).max(1),
        }
    }
}

#[derive(Clone, Default)]
pub struct Snapshot {

    pub keymap: Vec<Vec<u16>>,
    pub encoders: HashMap<(usize, usize, usize), u16>,
    pub cols: usize,
    pub layout_options: u32,
}

impl Snapshot {
    pub fn keycode(&self, layer: usize, key: &Key) -> u16 {
        match key.target {
            Target::Matrix(r, c) => self.keymap.get(layer).and_then(|l| l.get(r * self.cols + c)).copied().unwrap_or(0),
            Target::Encoder(i, d) => self.encoders.get(&(layer, i, d)).copied().unwrap_or(0),
        }
    }

    pub fn set(&mut self, layer: usize, key: &Key, code: u16) {
        match key.target {
            Target::Matrix(r, c) => {
                if let Some(cell) = self.keymap.get_mut(layer).and_then(|l| l.get_mut(r * self.cols + c)) {
                    *cell = code;
                }
            }
            Target::Encoder(i, d) => {
                self.encoders.insert((layer, i, d), code);
            }
        }
    }
}

pub struct Keyboard {
    dev: Box<dyn Transport + Send>,
    pub name: String,
    pub via_protocol: i32,
    pub vial_protocol: i32,
    pub keyboard_id: u64,
    pub definition: serde_json::Value,
    pub rows: usize,
    pub cols: usize,
    pub layers: usize,
    pub keys: Vec<Key>,
    pub layout_labels: Vec<LayoutLabel>,
    pub snap: Snapshot,
    pub encoder_count: usize,
    pub demo: bool,
    pub ex: Extras,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placed {
    pub key: usize,
    pub shift: (f32, f32),
}

fn be16(b: &[u8]) -> u16 {
    u16::from_be_bytes([b[0], b[1]])
}

impl Keyboard {
    pub fn load(dev: impl Transport + Send + 'static) -> Result<Self> {
        let mut dev: Box<dyn Transport + Send> = Box::new(dev);
        let r = dev.exchange(&[CMD_VIA_GET_PROTOCOL_VERSION])?;
        let via_protocol = i32::from(be16(&r[1..3]));
        let r = dev.exchange(&[CMD_VIA_VIAL_PREFIX, CMD_VIAL_GET_KEYBOARD_ID])?;
        let vial_protocol = u32::from_le_bytes(r[0..4].try_into().unwrap()) as i32;
        let keyboard_id = u64::from_le_bytes(r[4..12].try_into().unwrap());
        if !(via_protocol == -1 || (9..=12).contains(&via_protocol)) || !(-1..=6).contains(&vial_protocol) {
            return Err(Error::Protocol { via: via_protocol, vial: vial_protocol });
        }

        let r = dev.exchange(&[CMD_VIA_VIAL_PREFIX, CMD_VIAL_GET_SIZE])?;
        let mut left = u32::from_le_bytes(r[0..4].try_into().unwrap()) as usize;
        if left > 1024 * 1024 {
            return Err(Error::Definition("definition too large".into()));
        }
        let mut payload = Vec::with_capacity(left);
        let mut block = 0u32;
        while left > 0 {
            let mut m = vec![CMD_VIA_VIAL_PREFIX, CMD_VIAL_GET_DEFINITION];
            m.extend(block.to_le_bytes());
            let r = dev.exchange(&m)?;
            payload.extend_from_slice(&r[..left.min(MSG_LEN)]);
            block += 1;
            left = left.saturating_sub(MSG_LEN);
        }
        let mut json = Vec::new();
        lzma_rs::xz_decompress(&mut payload.as_slice(), &mut json)
            .or_else(|_| lzma_rs::lzma_decompress(&mut payload.as_slice(), &mut json))
            .map_err(|e| Error::Definition(format!("{e:?}")))?;
        if json.len() > 10 * 1024 * 1024 {
            return Err(Error::Definition("decompressed definition too large".into()));
        }
        let definition: serde_json::Value = serde_json::from_slice(&json).map_err(|e| Error::Definition(e.to_string()))?;

        Self::finish(Self::from_definition(dev, definition, via_protocol, vial_protocol, keyboard_id)?)
    }

    pub fn load_profile(dev: impl Transport + Send + 'static, definition: serde_json::Value) -> Result<Self> {
        let mut dev: Box<dyn Transport + Send> = Box::new(dev);
        let r = dev.exchange(&[CMD_VIA_GET_PROTOCOL_VERSION])?;
        let via_protocol = i32::from(be16(&r[1..3]));
        Self::finish(Self::from_definition(dev, definition, via_protocol, -1, 0)?)
    }

    pub fn load_xap<W: xap::Wire + Send + 'static>(x: xap::Xap<W>, board: xap::Board) -> Result<Self> {
        let dev: Box<dyn Transport + Send> = Box::new(xap::ViaOverXap { xap: x, rows: board.rows, cols: board.cols });
        Self::finish(Self::from_keys(dev, board.definition, board.keys, board.rows, board.cols, 9, -1, 0)?)
    }

    fn finish(mut kb: Self) -> Result<Self> {
        kb.layers = kb.send(&[CMD_VIA_GET_LAYER_COUNT])?[1] as usize;
        if !(1..=32).contains(&kb.layers) { return Err(Error::Definition("Invalid layer count".into())); }
        kb.reload_keymap()?;
        if kb.definition["vialRecovery"]["directKeycodes"] != true { kb.load_extras(); }
        Ok(kb)
    }

    fn from_definition(
        dev: Box<dyn Transport + Send>,
        definition: serde_json::Value,
        via_protocol: i32,
        vial_protocol: i32,
        keyboard_id: u64,
    ) -> Result<Self> {
        let dim = |k: &str| {
            definition["matrix"][k].as_u64().map(|v| v as usize).ok_or_else(|| Error::Definition(format!("matrix.{k} missing")))
        };
        let (rows, cols) = (dim("rows")?, dim("cols")?);
        let keys = kle::parse(&definition["layouts"]["keymap"], rows, cols).map_err(Error::Definition)?;
        Self::from_keys(dev, definition, keys, rows, cols, via_protocol, vial_protocol, keyboard_id)
    }

    fn from_keys(dev: Box<dyn Transport + Send>, definition: serde_json::Value, keys: Vec<Key>, rows: usize, cols: usize, via_protocol: i32, vial_protocol: i32, keyboard_id: u64) -> Result<Self> {
        let layout_labels = definition["layouts"]["labels"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|l| match l {
                        serde_json::Value::String(s) => Some(LayoutLabel::Bool(s.clone())),
                        serde_json::Value::Array(v) => {
                            let mut it = v.iter().filter_map(|x| x.as_str().map(str::to_owned));
                            let name = it.next()?;
                            Some(LayoutLabel::Select(name, it.collect()))
                        }
                        _ => None,
                    })
                    .collect()
            })
            .unwrap_or_default();
        let encoder_count = keys.iter().filter_map(|k| if let Target::Encoder(i, _) = k.target { Some(i + 1) } else { None }).max().unwrap_or(0);
        let name = definition["name"].as_str().unwrap_or("Keyboard").to_owned();
        Ok(Self {
            dev,
            name,
            via_protocol,
            vial_protocol,
            keyboard_id,
            definition,
            rows,
            cols,
            layers: 0,
            keys,
            layout_labels,
            snap: Snapshot { cols, ..Default::default() },
            encoder_count,
            demo: false,
            ex: Extras::default(),
        })
    }

    fn send(&mut self, msg: &[u8]) -> Result<[u8; MSG_LEN]> {
        self.dev.exchange(msg)
    }

    fn reload_keymap(&mut self) -> Result<()> {
        if self.definition["vialRecovery"]["directKeycodes"] == true {
            self.snap.keymap = vec![vec![0; self.rows * self.cols]; self.layers];
            let positions: Vec<_> = self.keys.iter().filter_map(|k| match k.target { Target::Matrix(r, c) => Some((r, c)), _ => None }).collect();
            for l in 0..self.layers {
                for &(r, c) in &positions {
                    let response = self.send(&[4, l as u8, r as u8, c as u8])?;
                    if response[..4] != [4, l as u8, r as u8, c as u8] { return Err(Error::NoResponse); }
                    self.snap.keymap[l][r * self.cols + c] = be16(&response[4..6]);
                }
            }
            return Ok(());
        }
        let size = self.layers * self.rows * self.cols * 2;
        let mut buf = Vec::with_capacity(size);
        for off in (0..size).step_by(BUFFER_FETCH_CHUNK) {
            let sz = (size - off).min(BUFFER_FETCH_CHUNK);
            let r = self.send(&[CMD_VIA_KEYMAP_GET_BUFFER, (off >> 8) as u8, off as u8, sz as u8])?;
            buf.extend_from_slice(&r[4..4 + sz]);
        }
        let per = self.rows * self.cols;
        self.snap.keymap = (0..self.layers).map(|l| (0..per).map(|i| be16(&buf[(l * per + i) * 2..])).collect()).collect();
        for layer in 0..self.layers {
            for idx in 0..self.encoder_count {
                let r = self.send(&[CMD_VIA_VIAL_PREFIX, CMD_VIAL_GET_ENCODER, layer as u8, idx as u8])?;
                self.snap.encoders.insert((layer, idx, 0), be16(&r[0..2]));
                self.snap.encoders.insert((layer, idx, 1), be16(&r[2..4]));
            }
        }
        if !self.layout_labels.is_empty() {
            let r = self.send(&[CMD_VIA_GET_KEYBOARD_VALUE, VIA_LAYOUT_OPTIONS])?;
            self.snap.layout_options = u32::from_be_bytes(r[2..6].try_into().unwrap());
        }
        Ok(())
    }

    pub fn keycode(&self, layer: usize, key: &Key) -> u16 {
        self.snap.keycode(layer, key)
    }

    pub fn set_key(&mut self, layer: usize, key: &Key, code: u16) -> Result<()> {
        if self.keycode(layer, key) == code {
            return Ok(());
        }
        let [hi, lo] = code.to_be_bytes();
        match key.target {
            Target::Matrix(r, c) => {
                self.send(&[CMD_VIA_SET_KEYCODE, layer as u8, r as u8, c as u8, hi, lo])?;
            }
            Target::Encoder(i, d) => {
                self.send(&[CMD_VIA_VIAL_PREFIX, CMD_VIAL_SET_ENCODER, layer as u8, i as u8, d as u8, hi, lo])?;
            }
        }
        self.snap.set(layer, key, code);
        Ok(())
    }

    pub fn layout_choice(&self, index: usize) -> usize {
        let mut value = self.snap.layout_options;
        for (i, l) in self.layout_labels.iter().enumerate().rev() {
            let w = l.width();
            let v = value & ((1 << w) - 1);
            value >>= w;
            if i == index {
                return v as usize;
            }
        }
        0
    }

    pub fn set_layout_choice(&mut self, index: usize, choice: usize) -> Result<()> {
        let mut choices: Vec<usize> = (0..self.layout_labels.len()).map(|i| self.layout_choice(i)).collect();
        choices[index] = choice;
        let mut word = 0u32;
        for (l, c) in self.layout_labels.iter().zip(&choices) {
            word = (word << l.width()) | *c as u32;
        }
        if !self.demo {
            let mut m = vec![CMD_VIA_SET_KEYBOARD_VALUE, VIA_LAYOUT_OPTIONS];
            m.extend(word.to_be_bytes());
            self.send(&m)?;
        }
        self.snap.layout_options = word;
        Ok(())
    }

    pub fn placed(&self) -> Vec<Placed> {
        let mut origin: HashMap<(usize, usize), (f32, f32)> = HashMap::new();
        for k in self.keys.iter().filter(|k| k.layout.is_some()) {
            let (min_x, min_y) = k.top_left();
            let e = origin.entry(k.layout.unwrap()).or_insert((f32::MAX, f32::MAX));
            *e = (e.0.min(min_x), e.1.min(min_y));
        }
        self.keys
            .iter()
            .enumerate()
            .filter_map(|(i, k)| match k.layout {
                None => Some(Placed { key: i, shift: (0.0, 0.0) }),
                Some((idx, opt)) if opt == self.layout_choice(idx) => {
                    let me = origin[&(idx, opt)];
                    let base = origin.get(&(idx, 0)).copied().unwrap_or(me);
                    Some(Placed { key: i, shift: (base.0 - me.0, base.1 - me.1) })
                }
                _ => None,
            })
            .collect()
    }

    pub fn demo() -> Self {
        let rows: [(&[(f32, u16)], f32); 5] = [
            (&[(1.0, 0x29), (1.0, 0x1E), (1.0, 0x1F), (1.0, 0x20), (1.0, 0x21), (1.0, 0x22), (1.0, 0x23), (1.0, 0x24), (1.0, 0x25), (1.0, 0x26), (1.0, 0x27), (1.0, 0x2D), (1.0, 0x2E), (2.0, 0x2A)], 0.0),
            (&[(1.5, 0x2B), (1.0, 0x14), (1.0, 0x1A), (1.0, 0x08), (1.0, 0x15), (1.0, 0x17), (1.0, 0x1C), (1.0, 0x18), (1.0, 0x0C), (1.0, 0x12), (1.0, 0x13), (1.0, 0x2F), (1.0, 0x30), (1.5, 0x31)], 0.0),
            (&[(1.75, 0x39), (1.0, 0x04), (1.0, 0x16), (1.0, 0x07), (1.0, 0x09), (1.0, 0x0A), (1.0, 0x0B), (1.0, 0x0D), (1.0, 0x0E), (1.0, 0x0F), (1.0, 0x33), (1.0, 0x34), (2.25, 0x28)], 0.0),
            (&[(2.25, 0xE1), (1.0, 0x1D), (1.0, 0x1B), (1.0, 0x06), (1.0, 0x19), (1.0, 0x05), (1.0, 0x11), (1.0, 0x10), (1.0, 0x36), (1.0, 0x37), (1.0, 0x38), (2.75, 0xE5)], 0.0),
            (&[(1.25, 0xE0), (1.25, 0xE3), (1.25, 0xE2), (6.25, 0x2C), (1.0, 0xE6), (1.0, 0x5221), (1.0, 0xE4), (1.0, 0x50), (1.0, 0x51), (1.0, 0x4F)], 0.0),
        ];
        let (mut kle_rows, mut base) = (Vec::new(), Vec::new());
        for (r, (keys, _)) in rows.iter().enumerate() {
            let mut row = Vec::new();
            for (c, (w, code)) in keys.iter().enumerate() {
                if (*w - 1.0).abs() > f32::EPSILON {
                    row.push(serde_json::json!({ "w": w }));
                }
                row.push(serde_json::Value::String(format!("{r},{c}")));
                base.push((r, c, *code));
            }
            if r == 0 {
                row.push(serde_json::json!({ "x": 0.5 }));
                row.push(serde_json::Value::String("0,0\n\n\n\n\n\n\n\n\ne".into()));
                row.push(serde_json::Value::String("0,1\n\n\n\n\n\n\n\n\ne".into()));
            }
            kle_rows.push(serde_json::Value::Array(row));
        }
        let definition = serde_json::json!({ "name": "Demo 65%", "matrix": { "rows": 5, "cols": 14 }, "layouts": { "keymap": kle_rows } });
        let mut kb = Self::from_definition(Box::new(NullTransport), definition, 9, 6, 0).expect("demo definition is valid");
        kb.demo = true;
        kb.demo_extras();
        kb.layers = 4;
        kb.snap.keymap = vec![vec![0; kb.rows * kb.cols]; 4];
        for &(r, c, code) in &base {
            kb.snap.keymap[0][r * kb.cols + c] = code;
        }
        for layer in 1..4 {
            for cell in kb.snap.keymap[layer].iter_mut() {
                *cell = 1;
            }
        }
        for n in 0..12 {
            kb.snap.keymap[1][1 + n] = 0x3A + n as u16;
        }
        kb.snap.keymap[1][13] = 0x4C;
        for (n, code) in [0x50u16, 0x51, 0x52, 0x4F].into_iter().enumerate() {
            kb.snap.keymap[1][2 * kb.cols + 6 + n] = code;
        }
        kb.snap.encoders = [((0, 0, 0), 0xA9), ((0, 0, 1), 0xAA)].into_iter().collect();
        for layer in 1..4 {
            kb.snap.encoders.insert((layer, 0, 0), 1);
            kb.snap.encoders.insert((layer, 0, 1), 1);
        }
        kb
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn via_profile_loads_without_vial_commands() {
        struct Via(std::sync::Arc<std::sync::Mutex<Vec<Vec<u8>>>>);
        impl Transport for Via {
            fn exchange(&mut self, m: &[u8]) -> Result<[u8; MSG_LEN]> {
                self.0.lock().unwrap().push(m.to_vec());
                let mut r = [0u8; MSG_LEN];
                r[2] = 9;
                r[1] = 4;
                Ok(r)
            }
        }
        let p = builtin_profiles().into_iter().find(|p| p.vendor_id == 0xFEED && p.product_id == 0x7539).expect("grid 650 profile");
        let log = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let kb = Keyboard::load_profile(Via(log.clone()), p.definition).unwrap();
        assert_eq!((kb.rows, kb.cols, kb.vial_protocol), (6, 16, -1));
        assert!(kb.keys.len() > 60);
        assert!(log.lock().unwrap().iter().all(|m| m[0] != CMD_VIA_VIAL_PREFIX), "VIA boards must not receive Vial commands");
    }

    #[test]
    fn profile_ids_accept_hex_forms() {
        let j = |v: &str, p: &str| format!(r#"{{"vendorId":"{v}","productId":"{p}","matrix":{{"rows":1,"cols":1}},"layouts":{{"keymap":[["0,0"]]}}}}"#);
        let a = Profile::parse(&j("FEED", "0x7539")).unwrap();
        assert_eq!((a.vendor_id, a.product_id), (0xFEED, 0x7539));
        assert!(Profile::parse(&j("zz", "1")).is_err());
    }

    #[test]
    fn one_broken_feature_does_not_hide_the_rest() {
        struct Flaky;
        impl Transport for Flaky {
            fn exchange(&mut self, m: &[u8]) -> Result<[u8; MSG_LEN]> {
                if m[0] == 0x0C {
                    return Err(Error::NoResponse);
                }
                let mut r = [0u8; MSG_LEN];
                r[1] = 4;
                r[2] = 9;
                Ok(r)
            }
        }
        let p = builtin_profiles().into_iter().next().unwrap();
        let kb = Keyboard::load_profile(Flaky, p.definition).unwrap();
        let get = |n: &str| kb.ex.support.iter().find(|(k, _)| *k == n).map(|(_, v)| v.clone());
        assert!(matches!(get("macros"), Some(Support::Failed(_))));
        assert_eq!(get("lighting"), Some(Support::Ready));
        assert_eq!(get("dynamic entries"), Some(Support::Absent));
        assert!(kb.ex.macros.is_empty());
    }

    #[test]
    fn recovered_keymap_reads_each_layer_without_guessing_matrix_stride() {
        struct Direct;
        impl Transport for Direct {
            fn exchange(&mut self, m: &[u8]) -> Result<[u8; MSG_LEN]> {
                let mut r = [0; MSG_LEN];
                r[..m.len()].copy_from_slice(m);
                match m[0] {
                    1 => r[2] = 12,
                    0x11 => r[1] = 3,
                    4 => {
                        assert_eq!(&m[2..4], &[2, 7]);
                        r[4..6].copy_from_slice(&(0x104u16 + u16::from(m[1])).to_be_bytes());
                    }
                    _ => panic!("recovery should read individual keys only: {m:?}"),
                }
                Ok(r)
            }
        }
        let definition = serde_json::json!({"name":"Recovered", "matrix":{"rows":3,"cols":8}, "layouts":{"keymap":[["2,7"]]}, "vialRecovery":{"directKeycodes":true}});
        let kb = Keyboard::load_profile(Direct, definition).unwrap();
        assert_eq!(kb.layers, 3);
        for l in 0..3 { assert_eq!(kb.keycode(l, &kb.keys[0]), 0x104 + l as u16); }
        assert!(kb.ex.settings.is_empty());
    }

    #[test]
    fn rejects_unsupported_protocol() {
        struct Mock;
        impl Transport for Mock {
            fn exchange(&mut self, _: &[u8]) -> Result<[u8; MSG_LEN]> {
                let mut r = [0u8; MSG_LEN];
                r[2] = 9;
                r[3] = 9;
                Ok(r)
            }
        }
        assert!(matches!(Keyboard::load(Mock), Err(Error::Protocol { .. })));
    }

    struct Rec(std::sync::Arc<std::sync::Mutex<Vec<Vec<u8>>>>);
    impl Transport for Rec {
        fn exchange(&mut self, m: &[u8]) -> Result<[u8; MSG_LEN]> {
            self.0.lock().unwrap().push(m.to_vec());
            Ok([0; MSG_LEN])
        }
    }

    #[test]
    fn set_key_and_encoder_bytes() {
        let log = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let mut kb = Keyboard::demo();
        kb.dev = Box::new(Rec(log.clone()));
        let key = kb.keys.iter().find(|k| k.target == Target::Matrix(1, 2)).unwrap().clone();
        kb.set_key(0, &key, 0x5221).unwrap();
        let enc = kb.keys.iter().find(|k| k.target == Target::Encoder(0, 1)).unwrap().clone();
        kb.set_key(2, &enc, 0x0204).unwrap();
        let l = log.lock().unwrap();
        assert_eq!(l[0], [0x05, 0, 1, 2, 0x52, 0x21]);
        assert_eq!(l[1], [0xFE, 0x04, 2, 0, 1, 0x02, 0x04]);
        drop(l);
        assert_eq!(kb.keycode(0, &key), 0x5221);
        kb.set_key(0, &key, 0x5221).unwrap();
        assert_eq!(log.lock().unwrap().len(), 2);
    }

    #[test]
    fn layout_choices_pack_backwards() {
        let mut kb = Keyboard::demo();
        kb.layout_labels = vec![LayoutLabel::Bool("a".into()), LayoutLabel::Select("b".into(), vec!["x".into(), "y".into(), "z".into()])];
        kb.snap.layout_options = 0b1_10;
        assert_eq!((kb.layout_choice(0), kb.layout_choice(1)), (1, 2));
        kb.set_layout_choice(1, 1).unwrap();
        assert_eq!(kb.snap.layout_options, 0b1_01);
    }

    #[test]
    fn demo_is_consistent() {
        let kb = Keyboard::demo();
        assert_eq!(kb.encoder_count, 1);
        assert_eq!(kb.placed().len(), kb.keys.len());
        let esc = kb.keys.iter().find(|k| k.target == Target::Matrix(0, 0)).unwrap();
        assert_eq!(keycodes::proto(6).label(kb.keycode(0, esc)), "Esc");
    }
}
