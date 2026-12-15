
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use vial_core::peek::PeekState;

#[cfg(windows)]
fn table() -> Vec<(i32, u16)> {
    let mut t: Vec<(i32, u16)> = Vec::new();
    t.extend((0..26).map(|i| (0x41 + i, 0x04 + i as u16)));
    t.extend((0..9).map(|i| (0x31 + i, 0x1E + i as u16)));
    t.push((0x30, 0x27));
    t.extend((0..12).map(|i| (0x70 + i, 0x3A + i as u16)));
    t.extend([
        (0x0D, 0x28), (0x1B, 0x29), (0x08, 0x2A), (0x09, 0x2B), (0x20, 0x2C), (0xBD, 0x2D), (0xBB, 0x2E), (0xDB, 0x2F), (0xDD, 0x30), (0xDC, 0x31),
        (0xBA, 0x33), (0xDE, 0x34), (0xC0, 0x35), (0xBC, 0x36), (0xBE, 0x37), (0xBF, 0x38), (0x14, 0x39), (0x2C, 0x46), (0x91, 0x47), (0x13, 0x48),
        (0x2D, 0x49), (0x24, 0x4A), (0x21, 0x4B), (0x2E, 0x4C), (0x23, 0x4D), (0x22, 0x4E), (0x27, 0x4F), (0x25, 0x50), (0x28, 0x51), (0x26, 0x52),
        (0x5D, 0x65), (0xA2, 0xE0), (0xA0, 0xE1), (0xA4, 0xE2), (0x5B, 0xE3), (0xA3, 0xE4), (0xA1, 0xE5), (0xA5, 0xE6), (0x5C, 0xE7),
    ]);
    t
}

#[cfg(windows)]
#[link(name = "user32")]
unsafe extern "system" {
    fn GetAsyncKeyState(vk: i32) -> i16;
}

#[cfg(windows)]
fn held() -> Vec<u16> {

    table().into_iter().filter(|(vk, _)| unsafe { GetAsyncKeyState(*vk) } < 0).map(|(_, usage)| usage).collect()
}

#[cfg(not(windows))]
fn held() -> Vec<u16> {
    Vec::new()
}

pub struct Poller(Arc<AtomicBool>);

impl Poller {
    pub fn start(shared: Arc<Mutex<PeekState>>) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        std::thread::spawn(move || {
            while !flag.load(Ordering::Relaxed) {
                let mut now = held();
                now.sort_unstable();
                if let Ok(mut s) = shared.lock() {
                    s.set_codes(now);
                }
                std::thread::sleep(Duration::from_millis(16));
            }
        });
        Self(stop)
    }
}

impl Drop for Poller {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}
