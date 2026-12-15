
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

const PAGE: u16 = 0xFF31;
const USAGE: u16 = 0x0074;

pub struct Console {
    stop: Arc<AtomicBool>,
}

impl Console {

    pub fn start(sink: Arc<Mutex<Vec<String>>>) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        std::thread::spawn(move || {
            let mut devices: Vec<(String, hidapi::HidDevice, String)> = Vec::new();
            let mut api = hidapi::HidApi::new().ok();
            let mut last_scan = std::time::Instant::now() - std::time::Duration::from_secs(10);
            while !flag.load(Ordering::Relaxed) {
                if last_scan.elapsed().as_secs() >= 2 {
                    last_scan = std::time::Instant::now();
                    if let Some(a) = api.as_mut() {
                        let _ = a.refresh_devices();
                        for info in a.device_list().filter(|d| d.usage_page() == PAGE && d.usage() == USAGE) {
                            let path = info.path().to_string_lossy().into_owned();
                            if devices.iter().any(|(p, _, _)| *p == path) {
                                continue;
                            }
                            if let Ok(dev) = info.open_device(a) {
                                let title = info.product_string().unwrap_or("keyboard").to_owned();
                                if let Ok(mut s) = sink.lock() {
                                    s.push(format!("Listening to {title}"));
                                }
                                devices.push((path, dev, title));
                            }
                        }
                    }
                }
                let mut buf = [0u8; 64];
                let mut idle = true;
                devices.retain(|(_, dev, title)| match dev.read_timeout(&mut buf, 20) {
                    Ok(0) => true,
                    Ok(n) => {
                        idle = false;
                        let text: String = buf[..n].iter().take_while(|b| **b != 0).map(|b| *b as char).collect();
                        if let Ok(mut s) = sink.lock() {
                            for line in text.split_inclusive('\n') {
                                match s.last_mut() {
                                    Some(last) if !last.ends_with('\n') && last.starts_with(&format!("{title}: ")) => last.push_str(line),
                                    _ => s.push(format!("{title}: {line}")),
                                }
                            }
                        }
                        true
                    }
                    Err(_) => false,
                });
                if idle && devices.is_empty() {
                    std::thread::sleep(std::time::Duration::from_millis(200));
                }
            }
        });
        Self { stop }
    }
}

impl Drop for Console {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}
