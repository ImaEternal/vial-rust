
use std::ffi::CString;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const SUBSCRIBE: u8 = 0xC0;
pub const ACTIVE: u8 = 0xA1;
pub const INACTIVE: u8 = 0xA0;
pub const LAYER_PACKET: u8 = 0xFF;
pub const KEY_PACKET: u8 = 0xF1;

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Event {
    Layers { default: u32, state: u32 },
    Key { row: u8, col: u8, pressed: bool },
}

fn le(b: &[u8]) -> u32 {
    b.iter().rev().fold(0, |a, x| a << 8 | u32::from(*x))
}

pub fn parse(p: &[u8]) -> Option<Event> {
    match *p.first()? {
        KEY_PACKET if p.len() >= 4 => Some(Event::Key { row: p[1], col: p[2], pressed: p[3] != 0 }),
        LAYER_PACKET => {
            let n = *p.get(1)? as usize;
            if !matches!(n, 1 | 2 | 4) || p.len() < 2 + 2 * n {
                return None;
            }
            Some(Event::Layers { default: le(&p[2..2 + n]), state: le(&p[2 + n..2 + 2 * n]) })
        }
        _ => None,
    }
}

pub fn is_push(p: &[u8]) -> bool {
    parse(p).is_some()
}

#[derive(Default, Clone, Debug)]
pub struct PeekState {
    pub default: u32,
    pub state: u32,
    pub pressed: Vec<(u8, u8)>,

    pub codes: Vec<u16>,

    pub live: bool,

    pub version: u32,
}

impl PeekState {

    pub fn active(&self) -> Vec<usize> {
        let bits = self.state | self.default | 1;
        (0..32).rev().filter(|i| bits >> i & 1 == 1).collect()
    }

    pub fn set_codes(&mut self, codes: Vec<u16>) {
        if codes != self.codes {
            self.codes = codes;
            self.version = self.version.wrapping_add(1);
        }
    }

    pub fn apply(&mut self, e: Event) {
        match e {
            Event::Layers { default, state } => (self.default, self.state) = (default, state),
            Event::Key { row, col, pressed } => {
                self.pressed.retain(|k| *k != (row, col));
                if pressed {
                    self.pressed.push((row, col));
                }
            }
        }
        self.live = true;
        self.version = self.version.wrapping_add(1);
    }
}

pub fn resolve(active: &[usize], mut at: impl FnMut(usize) -> u16, transparent: u16) -> (usize, u16) {
    for &l in active {
        let c = at(l);
        if c != transparent && c != 0x0001 {
            return (l, c);
        }
    }
    (0, at(0))
}

pub struct Listener {
    stop: Arc<AtomicBool>,
}

fn send(dev: &hidapi::HidDevice, flag: u8) {
    let mut b = [0u8; super::MSG_LEN + 1];
    b[1] = SUBSCRIBE;
    b[2] = flag;
    let _ = dev.write(&b);
}

impl Listener {
    pub fn start(path: CString, shared: Arc<Mutex<PeekState>>) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        std::thread::spawn(move || {
            while !flag.load(Ordering::Relaxed) {
                let dev = hidapi::HidApi::new().ok().and_then(|api| api.open_path(&path).ok());
                let Some(dev) = dev else {
                    std::thread::sleep(Duration::from_secs(2));
                    continue;
                };
                send(&dev, ACTIVE);
                let mut last = Instant::now();
                let mut buf = [0u8; super::MSG_LEN];
                while !flag.load(Ordering::Relaxed) {
                    if last.elapsed() >= Duration::from_secs(1) {
                        send(&dev, ACTIVE);
                        last = Instant::now();
                    }
                    match dev.read_timeout(&mut buf, 100) {
                        Ok(n) if n > 0 => {
                            if let Some(e) = parse(&buf[..n]) && let Ok(mut s) = shared.lock() {
                                s.apply(e);
                            }
                        }
                        Ok(_) => {}
                        Err(_) => break,
                    }
                }
                send(&dev, INACTIVE);
            }
        });
        Self { stop }
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_layer_and_key_packets() {
        let mut p = [0u8; 32];
        p[0] = LAYER_PACKET;
        p[1] = 4;
        p[2] = 1;
        p[6] = 0b101;
        assert_eq!(parse(&p), Some(Event::Layers { default: 1, state: 5 }));
        assert_eq!(parse(&[KEY_PACKET, 2, 7, 1]), Some(Event::Key { row: 2, col: 7, pressed: true }));
        assert_eq!(parse(&[0x01, 0, 0, 0]), None);
        assert_eq!(parse(&[LAYER_PACKET, 3, 0, 0, 0, 0, 0, 0]), None);
    }

    #[test]
    fn state_tracks_layers_and_pressed_keys() {
        let mut s = PeekState::default();
        s.apply(Event::Layers { default: 1, state: 0b1010 });
        assert_eq!(s.active(), vec![3, 1, 0]);
        s.apply(Event::Key { row: 0, col: 1, pressed: true });
        s.apply(Event::Key { row: 0, col: 1, pressed: false });
        assert!(s.pressed.is_empty() && s.live);
    }

    #[test]
    fn transparent_keys_fall_through() {
        let map = [4u16, 1, 0x50, 1];
        assert_eq!(resolve(&[3, 2, 0], |l| map[l], 1), (2, 0x50));
        assert_eq!(resolve(&[3, 1, 0], |l| map[l], 1), (0, 4));
    }
}
