use crate::{Error, Key, MSG_LEN, Result, Target, Transport};
use serde_json::{Value, json};

pub const USAGE_PAGE: u16 = 0xFF51;
pub const USAGE: u16 = 0x58;
pub const PACKET: usize = 64;

const FLAG_SUCCESS: u8 = 0x01;
const FLAG_SECURE_FAILURE: u8 = 0x02;
const BROADCAST: u16 = 0xFFFF;

pub trait Wire {
    fn write(&mut self, packet: &[u8; PACKET]) -> Result<()>;
    fn read(&mut self) -> Result<Option<[u8; PACKET]>>;
}

pub struct HidWire(pub hidapi::HidDevice);

impl Wire for HidWire {
    fn write(&mut self, packet: &[u8; PACKET]) -> Result<()> {
        let mut buf = [0u8; PACKET + 1];
        buf[1..].copy_from_slice(packet);
        self.0.write(&buf)?;
        Ok(())
    }

    fn read(&mut self) -> Result<Option<[u8; PACKET]>> {
        let mut out = [0u8; PACKET];
        Ok(if self.0.read_timeout(&mut out, 500)? > 0 { Some(out) } else { None })
    }
}

pub struct Xap<W: Wire> {
    wire: W,
    seed: u32,
}

impl<W: Wire> Xap<W> {
    pub fn new(wire: W) -> Self {
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0x9E37_79B9, |d| d.subsec_nanos()) | 1;
        Self { wire, seed }
    }

    fn token(&mut self) -> u16 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        0x0100 + (self.seed % 0xFEFE) as u16
    }

    pub fn request(&mut self, route: &[u8], payload: &[u8]) -> Result<Vec<u8>> {
        let len = route.len() + payload.len();
        if len + 3 > PACKET {
            return Err(Error::Definition("xap request too long".into()));
        }
        let token = self.token();
        let mut p = [0u8; PACKET];
        p[..2].copy_from_slice(&token.to_le_bytes());
        p[2] = len as u8;
        p[3..3 + route.len()].copy_from_slice(route);
        p[3 + route.len()..3 + len].copy_from_slice(payload);
        for attempt in 0..3 {
            if attempt > 0 {
                std::thread::sleep(std::time::Duration::from_millis(200));
            }
            self.wire.write(&p)?;
            for _ in 0..8 {
                let Some(r) = self.wire.read()? else { break };
                let got = u16::from_le_bytes([r[0], r[1]]);
                if got == BROADCAST || got != token {
                    continue;
                }
                if r[2] & FLAG_SECURE_FAILURE != 0 {
                    return Err(Error::Definition("locked: unlock the keyboard first".into()));
                }
                if r[2] & FLAG_SUCCESS == 0 {
                    return Err(Error::Definition(format!("xap route {route:02x?} refused")));
                }
                let n = (r[3] as usize).min(PACKET - 4);
                return Ok(r[4..4 + n].to_vec());
            }
        }
        Err(Error::NoResponse)
    }

    pub fn u32(&mut self, route: &[u8]) -> Result<u32> {
        let r = self.request(route, &[])?;
        Ok(u32::from_le_bytes(r.get(..4).ok_or(Error::NoResponse)?.try_into().unwrap_or_default()))
    }

    pub fn version(&mut self) -> Result<u32> {
        self.u32(&[0x00, 0x00])
    }

    pub fn secure_status(&mut self) -> Result<u8> {
        Ok(self.request(&[0x00, 0x03], &[])?.first().copied().unwrap_or(0))
    }

    pub fn start_unlock(&mut self) -> Result<()> {
        self.request(&[0x00, 0x04], &[]).map(|_| ())
    }

    pub fn config_blob(&mut self) -> Result<Vec<u8>> {
        let len = u16::from_le_bytes(self.request(&[0x01, 0x05], &[])?.get(..2).ok_or(Error::NoResponse)?.try_into().unwrap_or_default()) as usize;
        let mut blob = Vec::with_capacity(len);
        while blob.len() < len {
            let chunk = self.request(&[0x01, 0x06], &(blob.len() as u16).to_le_bytes())?;
            if chunk.is_empty() {
                return Err(Error::NoResponse);
            }
            blob.extend_from_slice(&chunk);
        }
        blob.truncate(len);
        Ok(blob)
    }

    pub fn layer_count(&mut self) -> Result<u8> {
        Ok(self.request(&[0x04, 0x02], &[])?.first().copied().unwrap_or(0))
    }

    pub fn keycode(&mut self, layer: u8, row: u8, col: u8) -> Result<u16> {
        let r = self.request(&[0x04, 0x03], &[layer, row, col])?;
        Ok(u16::from_le_bytes([*r.first().ok_or(Error::NoResponse)?, *r.get(1).ok_or(Error::NoResponse)?]))
    }

    pub fn set_keycode(&mut self, layer: u8, row: u8, col: u8, code: u16) -> Result<()> {
        let c = code.to_le_bytes();
        match self.request(&[0x05, 0x03], &[layer, row, col, c[0], c[1]]) {
            Err(Error::Definition(m)) if m.starts_with("locked") => {
                let _ = self.start_unlock();
                Err(Error::Definition("locked: hold the unlock keys on the keyboard, then try again".into()))
            }
            r => r.map(|_| ()),
        }
    }
}

pub fn gunzip(data: &[u8]) -> Result<Vec<u8>> {
    let bad = || Error::Definition("config blob is not gzip".into());
    if data.len() < 18 || data[0] != 0x1F || data[1] != 0x8B || data[2] != 8 {
        return Err(bad());
    }
    let flags = data[3];
    let mut at = 10;
    if flags & 4 != 0 {
        at += 2 + u16::from_le_bytes([*data.get(at).ok_or_else(bad)?, *data.get(at + 1).ok_or_else(bad)?]) as usize;
    }
    for bit in [8, 16] {
        if flags & bit != 0 {
            at += data.get(at..).ok_or_else(bad)?.iter().position(|&b| b == 0).ok_or_else(bad)? + 1;
        }
    }
    if flags & 2 != 0 {
        at += 2;
    }
    let body = data.get(at..data.len() - 8).ok_or_else(bad)?;
    miniz_oxide::inflate::decompress_to_vec(body).map_err(|e| Error::Definition(format!("config blob: {e:?}")))
}

pub struct Board {
    pub definition: Value,
    pub keys: Vec<Key>,
    pub rows: usize,
    pub cols: usize,
}

pub fn board_from_info(info: &Value) -> Result<Board> {
    let layouts = info["layouts"].as_object().ok_or_else(|| Error::Definition("config blob has no layouts".into()))?;
    let layout = layouts.values().next().and_then(|l| l["layout"].as_array()).ok_or_else(|| Error::Definition("config blob layout is empty".into()))?;
    let num = |k: &Value, f: &str, d: f32| k[f].as_f64().map_or(d, |v| v as f32);
    let keys: Vec<Key> = layout
        .iter()
        .filter_map(|k| {
            let m = k["matrix"].as_array()?;
            let (r, c) = (m.first()?.as_u64()? as usize, m.get(1)?.as_u64()? as usize);
            let (w, h) = (num(k, "w", 1.0), num(k, "h", 1.0));
            Some(Key { target: Target::Matrix(r, c), x: num(k, "x", 0.0), y: num(k, "y", 0.0), w, h, x2: 0.0, y2: 0.0, w2: w, h2: h, rot: 0.0, rx: 0.0, ry: 0.0, layout: None })
        })
        .collect();
    if keys.is_empty() {
        return Err(Error::Definition("config blob has no keys".into()));
    }
    let dim = |f: &str, from_keys: usize| info["matrix_size"][f].as_u64().map_or(from_keys, |v| v as usize);
    let rows = dim("rows", keys.iter().filter_map(|k| if let Target::Matrix(r, _) = k.target { Some(r + 1) } else { None }).max().unwrap_or(1));
    let cols = dim("cols", keys.iter().filter_map(|k| if let Target::Matrix(_, c) = k.target { Some(c + 1) } else { None }).max().unwrap_or(1));
    let name = info["keyboard_name"].as_str().unwrap_or("XAP keyboard");
    let definition = json!({ "name": name, "matrix": { "rows": rows, "cols": cols }, "layouts": { "keymap": [] } });
    Ok(Board { definition, keys, rows, cols })
}

pub struct ViaOverXap<W: Wire> {
    pub xap: Xap<W>,
    pub rows: usize,
    pub cols: usize,
}

impl<W: Wire> Transport for ViaOverXap<W> {
    fn exchange(&mut self, m: &[u8]) -> Result<[u8; MSG_LEN]> {
        let mut r = [0u8; MSG_LEN];
        match m[0] {
            0x01 => r[2] = 9,
            0x11 => r[1] = self.xap.layer_count()?,
            0x12 => {
                let off = u16::from_be_bytes([m[1], m[2]]) as usize;
                let size = (m[3] as usize).min(MSG_LEN - 4);
                let per = self.rows * self.cols;
                for i in (0..size).step_by(2) {
                    let cell = (off + i) / 2;
                    let (layer, rest) = (cell / per, cell % per);
                    let code = self.xap.keycode(layer as u8, (rest / self.cols) as u8, (rest % self.cols) as u8)?;
                    r[4 + i..6 + i].copy_from_slice(&code.to_be_bytes());
                }
            }
            0x05 => self.xap.set_keycode(m[1], m[2], m[3], u16::from_be_bytes([m[4], m[5]]))?,
            _ => {}
        }
        Ok(r)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    struct Fake {
        out: VecDeque<[u8; PACKET]>,
        keymap: std::collections::HashMap<(u8, u8, u8), u16>,
        locked: bool,
    }

    impl Wire for Fake {
        fn write(&mut self, p: &[u8; PACKET]) -> Result<()> {
            let route = &p[3..3 + (p[2] as usize).min(2)];
            let (status, body): (u8, Vec<u8>) = match route {
                [0x00, 0x00] => (1, 0x0003_0100u32.to_le_bytes().to_vec()),
                [0x04, 0x02] => (1, vec![2]),
                [0x04, 0x03] => (1, self.keymap.get(&(p[5], p[6], p[7])).copied().unwrap_or(4).to_le_bytes().to_vec()),
                [0x05, 0x03] if self.locked => (2, vec![]),
                [0x05, 0x03] => {
                    self.keymap.insert((p[5], p[6], p[7]), u16::from_le_bytes([p[8], p[9]]));
                    (1, vec![])
                }
                [0x00, 0x04] => (1, vec![]),
                _ => (0, vec![]),
            };
            let mut r = [0u8; PACKET];
            r[..2].copy_from_slice(&p[..2]);
            r[2] = status;
            r[3] = body.len() as u8;
            r[4..4 + body.len()].copy_from_slice(&body);
            self.out.push_back(r);
            Ok(())
        }

        fn read(&mut self) -> Result<Option<[u8; PACKET]>> {
            Ok(self.out.pop_front())
        }
    }

    fn fake(locked: bool) -> Xap<Fake> {
        Xap::new(Fake { out: VecDeque::new(), keymap: Default::default(), locked })
    }

    #[test]
    fn version_and_keymap_round_trip() {
        let mut x = fake(false);
        assert_eq!(x.version().unwrap(), 0x0003_0100);
        assert_eq!(x.layer_count().unwrap(), 2);
        x.set_keycode(1, 2, 3, 0x1234).unwrap();
        assert_eq!(x.keycode(1, 2, 3).unwrap(), 0x1234);
    }

    #[test]
    fn locked_write_reports_unlock() {
        let mut x = fake(true);
        let e = x.set_keycode(0, 0, 0, 5).unwrap_err().to_string();
        assert!(e.contains("unlock"), "{e}");
    }

    #[test]
    fn via_commands_map_to_xap() {
        let mut v = ViaOverXap { xap: fake(false), rows: 2, cols: 2 };
        v.xap.set_keycode(0, 1, 1, 0x0029).unwrap();
        let r = v.exchange(&[0x12, 0, 6, 2]).unwrap();
        assert_eq!(u16::from_be_bytes([r[4], r[5]]), 0x0029);
        assert_eq!(v.exchange(&[0x11]).unwrap()[1], 2);
        assert_eq!(v.exchange(&[0x01]).unwrap()[2], 9);
    }

    #[test]
    fn info_json_becomes_keys() {
        let info = json!({"keyboard_name": "t", "matrix_size": {"rows": 2, "cols": 3}, "layouts": {"LAYOUT": {"layout": [{"matrix": [0, 0], "x": 0, "y": 0}, {"matrix": [1, 2], "x": 1, "y": 1, "w": 2}, {"x": 9, "y": 9}]}}});
        let b = board_from_info(&info).unwrap();
        assert_eq!((b.keys.len(), b.rows, b.cols), (2, 2, 3));
        assert_eq!(b.keys[1].w, 2.0);
    }

    #[test]
    fn gzip_header_and_body() {
        let raw = b"{\"a\":1}";
        let deflated = miniz_oxide::deflate::compress_to_vec(raw, 6);
        let mut gz = vec![0x1F, 0x8B, 8, 0, 0, 0, 0, 0, 0, 3];
        gz.extend(deflated);
        gz.extend([0u8; 8]);
        assert_eq!(gunzip(&gz).unwrap(), raw);
    }
}
