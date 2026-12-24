use hidapi::HidApi;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BatteryKind {
    Keyboard,
    Mouse,
    Headset,
    Controller,
    Other,
}

impl BatteryKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Keyboard => "Keyboard",
            Self::Mouse => "Mouse",
            Self::Headset => "Headset",
            Self::Controller => "Controller",
            Self::Other => "Device",
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct BatteryDevice {
    pub key: String,
    pub name: String,
    pub kind: BatteryKind,
    pub percent: Option<u8>,
    pub charging: bool,
    pub origin: &'static str,
    pub vid: u16,
    pub pid: u16,
    pub detail: String,
}

pub fn scan(api: Option<&HidApi>, probe_hid: bool) -> Vec<BatteryDevice> {
    let mut out = Vec::new();
    #[cfg(windows)]
    {
        out.extend(win_bluetooth::scan());
        out.extend(win_xinput::scan());
    }
    #[cfg(target_os = "linux")]
    {
        out.extend(linux_power::scan());
    }
    #[cfg(target_os = "macos")]
    {
        out.extend(macos_ioreg::scan());
    }
    if probe_hid && let Some(api) = api {
        out.extend(hid_providers::scan(api));
    }
    dedupe_and_sort(&mut out);
    out
}

pub fn dedupe_and_sort(list: &mut Vec<BatteryDevice>) {
    let mut kept: Vec<BatteryDevice> = Vec::with_capacity(list.len());
    for item in list.drain(..) {
        if let Some(prev) = kept.iter_mut().find(|x| x.key == item.key) {
            if prev.percent.is_none() && item.percent.is_some() {
                *prev = item;
            }
        } else {
            kept.push(item);
        }
    }
    kept.sort_by(|a, b| {
        let pa = a.percent.unwrap_or(255);
        let pb = b.percent.unwrap_or(255);
        pa.cmp(&pb).then_with(|| a.name.cmp(&b.name))
    });
    *list = kept;
}

pub fn classify_cod(cod: u32) -> Option<BatteryKind> {
    let major = (cod >> 8) & 0x1F;
    let minor = (cod >> 2) & 0x3F;
    match major {
        4 => Some(BatteryKind::Headset),
        5 => {
            if minor & 0x10 != 0 {
                Some(BatteryKind::Keyboard)
            } else if minor & 0x20 != 0 {
                Some(BatteryKind::Mouse)
            } else if matches!(minor & 0x0F, 1 | 2) {
                Some(BatteryKind::Controller)
            } else {
                None
            }
        }
        _ => None,
    }
}

pub fn classify_name(name: &str) -> BatteryKind {
    let low = name.to_ascii_lowercase();
    if low.contains("keyboard") || low.contains("keychron") || low.contains("aula") || low.contains("kbd") || low.contains("vial") || low.contains("qmk") || low.contains("gmmk") || low.contains("wooting") || low.contains("nuphy") || low.contains("k98") {
        BatteryKind::Keyboard
    } else if low.contains("mouse") || low.contains("superlight") || low.contains("viper") || low.contains("deathadder") || low.contains("basilisk") || low.contains("mx master") || low.contains("mx anywhere") || low.contains("g pro") || low.contains("dragonfly") || low.contains("vxe") || low.contains("mad r") || low.contains("lamzu") || low.contains("pulsar") || low.contains("attack shark") || low.contains("rapoo") {
        BatteryKind::Mouse
    } else if low.contains("headset") || low.contains("headphone") || low.contains("earbud") || low.contains("airpod") || low.contains("arctis") || low.contains("cloud") || low.contains("blackshark") || low.contains("virtuoso") || low.contains("hs80") || low.contains("void") || low.contains("pelta") || low.contains("audio") {
        BatteryKind::Headset
    } else if low.contains("controller") || low.contains("gamepad") || low.contains("dualsense") || low.contains("dualshock") || low.contains("xbox") || low.contains("joy-con") || low.contains("pro controller") || low.contains("8bitdo") || low.contains("gamesir") {
        BatteryKind::Controller
    } else {
        BatteryKind::Other
    }
}

pub fn aula_checksum(report: &[u8]) -> u8 {
    if report.len() < 20 {
        return 0;
    }
    report[..19].iter().fold(0u8, |acc, &b| acc.wrapping_add(b))
}

pub fn aula_decode(report: &[u8]) -> Option<(u8, bool)> {
    if report.len() < 20 || report[0] != 0x13 || (report[1] & 0x7F) != 0x4A || report[19] != aula_checksum(report) {
        return None;
    }
    let charging = report[4] == 1;
    let pct = report[5].min(100);
    if pct == 0 && !charging {
        return None;
    }
    Some((pct, charging))
}

pub fn compx_checksum(report: &[u8]) -> u8 {
    if report.len() < 16 {
        return 0;
    }
    let sum = report[..15].iter().fold(0u8, |acc, &b| acc.wrapping_add(b));
    0x55u8.wrapping_sub(sum)
}

pub fn compx_build_battery_req() -> [u8; 17] {
    let mut r = [0u8; 17];
    r[0] = 0x08;
    r[1] = 0x04;
    r[16] = compx_checksum(&r[..16]);
    r
}

pub fn compx_decode(report: &[u8]) -> Option<(u8, bool)> {
    if report.len() < 16 || report[0] != 0x08 || report[1] != 0x04 {
        return None;
    }
    let pct = report[6].min(100);
    let charging = report[7] != 0;
    if pct == 0 && !charging {
        return None;
    }
    Some((pct, charging))
}

pub fn razer_checksum(report: &[u8; 90]) -> u8 {
    report[2..88].iter().fold(0u8, |acc, &b| acc ^ b)
}

pub fn razer_build_req(tid: u8, cmd: u8) -> [u8; 91] {
    let mut inner = [0u8; 90];
    inner[1] = tid;
    inner[5] = 0x02;
    inner[6] = 0x07;
    inner[7] = cmd;
    inner[88] = razer_checksum(&inner);
    let mut out = [0u8; 91];
    out[1..].copy_from_slice(&inner);
    out
}

pub fn razer_decode_battery(resp: &[u8]) -> Option<u8> {
    let off = if resp.len() >= 91 && resp[0] == 0 { 1 } else { 0 };
    let r = resp.get(off..off + 90)?;
    if r[0] != 0x02 || r[6] != 0x07 || r[7] != 0x80 {
        return None;
    }
    let raw = r[9];
    Some(((u16::from(raw) * 100 + 127) / 255).min(100) as u8)
}

pub fn dualsense_decode(report: &[u8], usb: bool) -> Option<(u8, bool)> {
    let idx = if usb { 53 } else { 54 };
    let b = *report.get(idx)?;
    let level = b & 0x0F;
    let state = (b >> 4) & 0x0F;
    let charging = matches!(state, 1 | 2);
    let pct = if state == 2 { 100 } else { ((level.min(10) as u16) * 10).min(100) as u8 };
    Some((pct, charging))
}

mod hid_providers {
    use super::*;

    const AULA_W_VID: u16 = 0x3554;
    const AULA_W_PID: u16 = 0xFA09;
    const AULA_C_VID: u16 = 0x258A;
    const AULA_C_PID: u16 = 0x010C;
    const LOGI_VID: u16 = 0x046D;
    const SONY_VID: u16 = 0x054C;
    const RAZER_VID: u16 = 0x1532;
    const COMPX_VIDS: &[u16] = &[0x373B, 0x3554, 0x3710, 0x260D, 0x33E4, 0x3770];

    pub fn scan(api: &HidApi) -> Vec<BatteryDevice> {
        let mut out = Vec::new();
        let mut seen_aula = false;
        let mut seen_logi: Vec<String> = Vec::new();
        let mut seen_sony: Vec<u16> = Vec::new();
        let mut seen_razer: Vec<u16> = Vec::new();
        let mut seen_compx: Vec<(u16, u16)> = Vec::new();

        for d in api.device_list() {
            let (vid, pid) = (d.vendor_id(), d.product_id());
            let prod = d.product_string().unwrap_or("").trim().to_owned();
            if (vid == AULA_W_VID && pid == AULA_W_PID) || (vid == AULA_C_VID && pid == AULA_C_PID) {
                if !seen_aula && vid == AULA_W_VID && d.usage_page() == 0xFF02 {
                    seen_aula = true;
                    if let Some(dev) = probe_aula(api, d.path()) {
                        out.push(dev);
                    }
                } else if !seen_aula && vid == AULA_C_VID {
                    seen_aula = true;
                    out.push(BatteryDevice {
                        key: "aula:f75".into(),
                        name: "AULA F75".into(),
                        kind: BatteryKind::Keyboard,
                        percent: None,
                        charging: true,
                        origin: "USB",
                        vid,
                        pid,
                        detail: "Wired charging".into(),
                    });
                }
            } else if vid == LOGI_VID && d.usage_page() == 0xFF00 {
                let pkey = d.path().to_string_lossy().into_owned();
                if !seen_logi.contains(&pkey) {
                    seen_logi.push(pkey);
                    let name = if prod.is_empty() { "Logitech Wireless".into() } else { prod };
                    out.extend(probe_logitech(api, d.path(), vid, pid, &name));
                }
            } else if vid == RAZER_VID && !seen_razer.contains(&pid) && (d.usage_page() == 0x01 || d.usage_page() >= 0xFF00) {
                if let Some(dev) = probe_razer(api, d.path(), vid, pid, &prod) {
                    seen_razer.push(pid);
                    out.push(dev);
                }
            } else if COMPX_VIDS.contains(&vid) && !(vid == AULA_W_VID && pid == AULA_W_PID) && d.usage_page() >= 0xFF00 && !seen_compx.contains(&(vid, pid)) {
                if let Some(dev) = probe_compx(api, d.path(), vid, pid, &prod) {
                    seen_compx.push((vid, pid));
                    out.push(dev);
                }
            } else if vid == SONY_VID && matches!(pid, 0x0CE6 | 0x0DF2 | 0x05C4 | 0x09CC) && !seen_sony.contains(&pid) {
                seen_sony.push(pid);
                let name = sony_name(pid, &prod);
                if let Some(dev) = probe_dualsense(api, d.path(), vid, pid, &name) {
                    out.push(dev);
                }
            }
        }
        out
    }

    fn probe_razer(api: &HidApi, path: &std::ffi::CStr, vid: u16, pid: u16, prod: &str) -> Option<BatteryDevice> {
        let dev = api.open_path(path).ok()?;
        for tid in [0x1Fu8, 0x3F, 0xFF] {
            let req = razer_build_req(tid, 0x80);
            if dev.send_feature_report(&req).is_err() {
                continue;
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
            let mut resp = [0u8; 91];
            if dev.get_feature_report(&mut resp).is_err() {
                continue;
            }
            let Some(pct) = razer_decode_battery(&resp) else { continue };
            let mut charging = false;
            let creq = razer_build_req(tid, 0x84);
            if dev.send_feature_report(&creq).is_ok() {
                std::thread::sleep(std::time::Duration::from_millis(20));
                let mut cresp = [0u8; 91];
                if dev.get_feature_report(&mut cresp).is_ok() {
                    let off = if cresp[0] == 0 { 1 } else { 0 };
                    if cresp[off] == 0x02 && cresp[off + 6] == 0x07 && cresp[off + 7] == 0x84 {
                        charging = cresp[off + 9] != 0;
                    }
                }
            }
            let name = if prod.is_empty() { format!("Razer Device ({pid:04X})") } else { prod.to_owned() };
            return Some(BatteryDevice {
                key: format!("razer:{pid:04X}"),
                kind: classify_name(&name),
                name,
                percent: Some(pct),
                charging,
                origin: "Dongle",
                vid,
                pid,
                detail: if charging { "Charging".into() } else { "HyperSpeed".into() },
            });
        }
        None
    }

    fn probe_compx(api: &HidApi, path: &std::ffi::CStr, vid: u16, pid: u16, prod: &str) -> Option<BatteryDevice> {
        let dev = api.open_path(path).ok()?;
        let req = compx_build_battery_req();
        if dev.write(&req).is_err() {
            return None;
        }
        let mut buf = [0u8; 64];
        for _ in 0..3 {
            let n = dev.read_timeout(&mut buf, 120).ok()?;
            if n >= 16 && let Some((pct, charging)) = compx_decode(&buf[..n]) {
                let name = if prod.is_empty() { format!("Wireless Mouse ({vid:04X}:{pid:04X})") } else { prod.to_owned() };
                return Some(BatteryDevice {
                    key: format!("compx:{vid:04X}:{pid:04X}"),
                    kind: classify_name(&name),
                    name,
                    percent: Some(pct),
                    charging,
                    origin: "Dongle",
                    vid,
                    pid,
                    detail: if charging { "Charging".into() } else { "2.4 GHz".into() },
                });
            }
        }
        None
    }

    fn probe_aula(api: &HidApi, path: &std::ffi::CStr) -> Option<BatteryDevice> {
        let dev = api.open_path(path).ok()?;
        let mut req = [0u8; 20];
        req[0] = 0x13;
        req[1] = 0x4A;
        req[19] = aula_checksum(&req);
        let _ = dev.write(&req);
        let mut buf = [0u8; 64];
        for _ in 0..4 {
            let n = dev.read_timeout(&mut buf, 180).ok()?;
            if n >= 20 && let Some((pct, charging)) = aula_decode(&buf[..n]) {
                return Some(BatteryDevice {
                    key: "aula:f75".into(),
                    name: "AULA F75".into(),
                    kind: BatteryKind::Keyboard,
                    percent: Some(pct),
                    charging,
                    origin: "Dongle",
                    vid: AULA_W_VID,
                    pid: AULA_W_PID,
                    detail: if charging { "Charging".into() } else { "Wireless".into() },
                });
            }
        }
        None
    }

    fn sony_name(pid: u16, prod: &str) -> String {
        let low = prod.to_ascii_lowercase();
        if !prod.is_empty() && !low.contains("bluetooth hid") && !low.contains("hid-compliant") {
            return prod.to_owned();
        }
        match pid {
            0x0CE6 => "DualSense Wireless Controller".into(),
            0x0DF2 => "DualSense Edge Controller".into(),
            0x05C4 | 0x09CC => "DualShock 4 Controller".into(),
            _ => "PlayStation Controller".into(),
        }
    }
    fn probe_dualsense(api: &HidApi, path: &std::ffi::CStr, vid: u16, pid: u16, name: &str) -> Option<BatteryDevice> {
        let dev = api.open_path(path).ok()?;
        let mut buf = [0u8; 78];
        let n = dev.read_timeout(&mut buf, 120).ok()?;
        if n < 55 {
            return None;
        }
        let usb = buf[0] == 0x01;
        let (pct, charging) = dualsense_decode(&buf[..n], usb)?;
        Some(BatteryDevice {
            key: format!("sony:{pid:04X}"),
            name: name.to_owned(),
            kind: BatteryKind::Controller,
            percent: Some(pct),
            charging,
            origin: if usb { "USB" } else { "Bluetooth" },
            vid,
            pid,
            detail: if charging { "Charging".into() } else { "Wireless".into() },
        })
    }

    fn logi_tx(dev: &hidapi::HidDevice, dev_idx: u8, feat: u8, func_sw: u8, p0: u8, p1: u8) -> Option<[u8; 20]> {
        let mut req = [0u8; 20];
        req[0] = 0x11;
        req[1] = dev_idx;
        req[2] = feat;
        req[3] = func_sw;
        req[4] = p0;
        req[5] = p1;
        dev.write(&req).ok()?;
        let mut buf = [0u8; 20];
        for _ in 0..4 {
            let n = dev.read_timeout(&mut buf, 80).ok()?;
            if n >= 7 && (buf[0] == 0x10 || buf[0] == 0x11) && buf[1] == dev_idx {
                if buf[2] == 0xFF || buf[2] == 0x8F {
                    return None;
                }
                if buf[2] == feat {
                    return Some(buf);
                }
            }
        }
        None
    }

    fn logi_device_name(dev: &hidapi::HidDevice, dev_idx: u8) -> (Option<String>, Option<BatteryKind>) {
        let Some(root) = logi_tx(dev, dev_idx, 0x00, 0x0A, 0x00, 0x05) else {
            return (None, None);
        };
        let feat_idx = root[4];
        if feat_idx == 0 {
            return (None, None);
        }
        let mut name = None;
        if let Some(cnt) = logi_tx(dev, dev_idx, feat_idx, 0x0A, 0, 0) {
            let total = (cnt[4] as usize).min(64);
            if total > 0 {
                let mut bytes = Vec::with_capacity(total);
                let mut off = 0usize;
                while off < total {
                    let Some(chunk) = logi_tx(dev, dev_idx, feat_idx, 0x1A, off as u8, 0) else { break };
                    let take = (total - off).min(16);
                    bytes.extend_from_slice(&chunk[4..4 + take]);
                    off += take;
                }
                let s = String::from_utf8_lossy(&bytes).trim_matches('\0').trim().to_owned();
                if !s.is_empty() {
                    name = Some(s);
                }
            }
        }
        let kind = logi_tx(dev, dev_idx, feat_idx, 0x2A, 0, 0).and_then(|r| match r[4] {
            0 => Some(BatteryKind::Keyboard),
            3 | 4 | 5 => Some(BatteryKind::Mouse),
            8 => Some(BatteryKind::Headset),
            7 => Some(BatteryKind::Controller),
            _ => None,
        });
        (name, kind)
    }

    fn probe_logitech(api: &HidApi, path: &std::ffi::CStr, vid: u16, pid: u16, fallback: &str) -> Vec<BatteryDevice> {
        let Ok(dev) = api.open_path(path) else { return Vec::new() };
        let mut found = Vec::new();
        for idx in [0xFFu8, 1, 2, 3, 4, 5, 6] {
            for fid in [0x1004u16, 0x1000u16] {
                let Some(root) = logi_tx(&dev, idx, 0x00, 0x0A, (fid >> 8) as u8, (fid & 0xFF) as u8) else { continue };
                let feat_idx = root[4];
                if feat_idx == 0 {
                    continue;
                }
                let func = if fid == 0x1004 { 0x1A } else { 0x0A };
                let Some(bat) = logi_tx(&dev, idx, feat_idx, func, 0, 0) else { continue };
                let pct = bat[4].min(100);
                let charging = matches!(bat[6], 1 | 2 | 3);
                if pct == 0 && !charging {
                    continue;
                }
                let (real_name, real_kind) = logi_device_name(&dev, idx);
                let name = real_name.unwrap_or_else(|| if idx == 0xFF { fallback.to_owned() } else { format!("{fallback} #{idx}") });
                let kind = real_kind.unwrap_or_else(|| classify_name(&name));
                found.push(BatteryDevice {
                    key: format!("logi:{pid:04X}:{idx}"),
                    kind,
                    name,
                    percent: Some(pct),
                    charging,
                    origin: "Dongle",
                    vid,
                    pid,
                    detail: if charging { "Charging".into() } else { "HID++".into() },
                });
                break;
            }
            if idx == 0xFF && !found.is_empty() {
                break;
            }
        }
        found
    }
}

#[cfg(windows)]
mod win_xinput {
    use super::*;

    #[repr(C)]
    struct XInputBattery {
        battery_type: u8,
        battery_level: u8,
    }

    type FnGetBattery = unsafe extern "system" fn(u32, u8, *mut XInputBattery) -> u32;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn LoadLibraryW(name: *const u16) -> isize;
        fn GetProcAddress(module: isize, name: *const u8) -> *const core::ffi::c_void;
    }

    pub fn scan() -> Vec<BatteryDevice> {
        let mut out = Vec::new();
        let func: FnGetBattery = unsafe {
            let mut handle = 0isize;
            for dll in ["xinput1_4.dll\0", "xinput1_3.dll\0"] {
                let wide: Vec<u16> = dll.encode_utf16().collect();
                handle = LoadLibraryW(wide.as_ptr());
                if handle != 0 {
                    break;
                }
            }
            if handle == 0 {
                return out;
            }
            let ptr = GetProcAddress(handle, b"XInputGetBatteryInformation\0".as_ptr());
            if ptr.is_null() {
                return out;
            }
            core::mem::transmute(ptr)
        };

        for idx in 0..4u32 {
            let mut info = XInputBattery { battery_type: 0, battery_level: 0 };
            let r = unsafe { func(idx, 0, &mut info) };
            if r != 0 || info.battery_type == 0 {
                continue;
            }
            let wired = info.battery_type == 1;
            let pct = match info.battery_level {
                0 => Some(10),
                1 => Some(35),
                2 => Some(70),
                3 => Some(100),
                _ => None,
            };
            out.push(BatteryDevice {
                key: format!("xinput:{idx}"),
                name: format!("Xbox Controller #{}", idx + 1),
                kind: BatteryKind::Controller,
                percent: if wired { Some(100) } else { pct },
                charging: wired,
                origin: if wired { "USB" } else { "Wireless" },
                vid: 0x045E,
                pid: 0,
                detail: if wired { "Wired".into() } else { "XInput".into() },
            });
        }
        out
    }
}

#[cfg(windows)]
mod win_bluetooth {
    use super::*;
    use std::collections::HashMap;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Guid {
        d1: u32,
        d2: u16,
        d3: u16,
        d4: [u8; 8],
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct DevPropKey {
        fmtid: Guid,
        pid: u32,
    }

    const DEVPKEY_BT_BATTERY: DevPropKey = DevPropKey {
        fmtid: Guid { d1: 0x104EA319, d2: 0x6EE2, d3: 0x4701, d4: [0xBD, 0x47, 0x8D, 0xDB, 0xF4, 0x25, 0xBB, 0xE5] },
        pid: 2,
    };

    const DEVPKEY_BT_ADDRESS: DevPropKey = DevPropKey {
        fmtid: Guid { d1: 0x2BD67D8B, d2: 0x8BEB, d3: 0x48D5, d4: [0x87, 0xE0, 0x6C, 0xDA, 0x34, 0x28, 0x04, 0x0A] },
        pid: 1,
    };

    const DEVPKEY_BT_COD: DevPropKey = DevPropKey {
        fmtid: Guid { d1: 0x2BD67D8B, d2: 0x8BEB, d3: 0x48D5, d4: [0x87, 0xE0, 0x6C, 0xDA, 0x34, 0x28, 0x04, 0x0A] },
        pid: 10,
    };

    const DEVPKEY_IS_CONNECTED: DevPropKey = DevPropKey {
        fmtid: Guid { d1: 0x83DA6326, d2: 0x97A6, d3: 0x4088, d4: [0x94, 0x53, 0xA1, 0x92, 0x3F, 0x57, 0x3B, 0x29] },
        pid: 15,
    };

    const DEVPKEY_NAME: DevPropKey = DevPropKey {
        fmtid: Guid { d1: 0xB725F130, d2: 0x47EF, d3: 0x101A, d4: [0xA5, 0xF1, 0x02, 0x60, 0x8C, 0x9E, 0xEB, 0xAC] },
        pid: 10,
    };

    const DEVPKEY_FRIENDLY_NAME: DevPropKey = DevPropKey {
        fmtid: Guid { d1: 0xA45C254E, d2: 0xDF1C, d3: 0x4EFD, d4: [0x80, 0x20, 0x67, 0xD1, 0x46, 0xA8, 0x50, 0xE0] },
        pid: 14,
    };

    const DEVPKEY_DEVICE_DESC: DevPropKey = DevPropKey {
        fmtid: Guid { d1: 0xA45C254E, d2: 0xDF1C, d3: 0x4EFD, d4: [0x80, 0x20, 0x67, 0xD1, 0x46, 0xA8, 0x50, 0xE0] },
        pid: 2,
    };

    const DEVPKEY_BUS_DESC: DevPropKey = DevPropKey {
        fmtid: Guid { d1: 0x540B947E, d2: 0x8B40, d3: 0x45BC, d4: [0xA8, 0xA2, 0x6A, 0x0B, 0x89, 0x4C, 0xBD, 0xA2] },
        pid: 4,
    };

    const CM_GETIDLIST_FILTER_PRESENT: u32 = 0x0000_0100;
    const CM_LOCATE_DEVNODE_NORMAL: u32 = 0;

    #[link(name = "cfgmgr32")]
    unsafe extern "system" {
        fn CM_Get_Device_ID_List_SizeW(len: *mut u32, filter: *const u16, flags: u32) -> u32;
        fn CM_Get_Device_ID_ListW(filter: *const u16, buf: *mut u16, len: u32, flags: u32) -> u32;
        fn CM_Locate_DevNodeW(devinst: *mut u32, id: *const u16, flags: u32) -> u32;
        fn CM_Get_DevNode_PropertyW(devinst: u32, key: *const DevPropKey, prop_type: *mut u32, buf: *mut u8, len: *mut u32, flags: u32) -> u32;
    }

    fn read_string_prop(devinst: u32, key: &DevPropKey) -> Option<String> {
        let mut ptype = 0u32;
        let mut bytes = 0u32;
        unsafe {
            CM_Get_DevNode_PropertyW(devinst, key, &mut ptype, core::ptr::null_mut(), &mut bytes, 0);
        }
        if bytes < 2 || bytes > 4096 {
            return None;
        }
        let mut buf = vec![0u8; bytes as usize];
        let r = unsafe { CM_Get_DevNode_PropertyW(devinst, key, &mut ptype, buf.as_mut_ptr(), &mut bytes, 0) };
        if r != 0 {
            return None;
        }
        let u16s: Vec<u16> = buf.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        let end = u16s.iter().position(|&c| c == 0).unwrap_or(u16s.len());
        let s = String::from_utf16_lossy(&u16s[..end]).trim().to_owned();
        if s.is_empty() { None } else { Some(s) }
    }

    fn read_u8_prop(devinst: u32, key: &DevPropKey) -> Option<u8> {
        let mut ptype = 0u32;
        let mut buf = [0u8; 4];
        let mut len = 4u32;
        let r = unsafe { CM_Get_DevNode_PropertyW(devinst, key, &mut ptype, buf.as_mut_ptr(), &mut len, 0) };
        if r != 0 || len == 0 { None } else { Some(buf[0]) }
    }

    fn read_u32_prop(devinst: u32, key: &DevPropKey) -> Option<u32> {
        let mut ptype = 0u32;
        let mut buf = [0u8; 4];
        let mut len = 4u32;
        let r = unsafe { CM_Get_DevNode_PropertyW(devinst, key, &mut ptype, buf.as_mut_ptr(), &mut len, 0) };
        if r != 0 || len < 4 { None } else { Some(u32::from_le_bytes(buf)) }
    }

    fn read_bool_prop(devinst: u32, key: &DevPropKey) -> bool {
        let mut ptype = 0u32;
        let mut buf = [0u8; 4];
        let mut len = 4u32;
        let r = unsafe { CM_Get_DevNode_PropertyW(devinst, key, &mut ptype, buf.as_mut_ptr(), &mut len, 0) };
        r == 0 && len > 0 && buf[0] != 0
    }

    fn extract_addr_from_id(id: &str) -> Option<String> {
        if let Some(pos) = id.find("DEV_") {
            let rest = &id[pos + 4..];
            let hex: String = rest.chars().take_while(|c| c.is_ascii_hexdigit()).collect();
            if hex.len() == 12 {
                return Some(hex.to_ascii_lowercase());
            }
        }
        if let Some(pos) = id.rfind('&') {
            let tail = &id[pos + 1..];
            let hex: String = tail.split('_').next().unwrap_or("").chars().filter(|c| c.is_ascii_hexdigit()).collect();
            if hex.len() == 12 {
                return Some(hex.to_ascii_lowercase());
            }
        }
        None
    }

    fn clean_bt_name(raw: &str) -> String {
        raw.replace(" Hands-Free AG Audio", "")
            .replace(" Hands-Free AG", "")
            .replace(" Hands-Free", "")
            .replace(" Stereo", "")
            .replace(" Avrcp Transport", "")
            .trim()
            .to_owned()
    }

    fn is_generic_name(name: &str) -> bool {
        let low = name.to_ascii_lowercase();
        low.is_empty() || low.starts_with("bluetooth") || low.starts_with("microsoft bluetooth") || low.contains("hands-free") || low.contains("service") || low.contains("enumerator")
    }

    struct BtGroup {
        name: Option<String>,
        fallback_name: Option<String>,
        percent: Option<u8>,
        connected: bool,
        cod: Option<u32>,
    }

    pub fn scan() -> Vec<BatteryDevice> {
        let mut groups: HashMap<String, BtGroup> = HashMap::new();
        let mut len = 0u32;
        let r = unsafe { CM_Get_Device_ID_List_SizeW(&mut len, core::ptr::null(), CM_GETIDLIST_FILTER_PRESENT) };
        if r != 0 || len == 0 || len > 4_000_000 {
            return Vec::new();
        }
        let mut buf = vec![0u16; len as usize];
        let r = unsafe { CM_Get_Device_ID_ListW(core::ptr::null(), buf.as_mut_ptr(), len, CM_GETIDLIST_FILTER_PRESENT) };
        if r != 0 {
            return Vec::new();
        }
        for slice in buf.split(|&c| c == 0) {
            if slice.is_empty() {
                continue;
            }
            let id = String::from_utf16_lossy(slice);
            if !id.starts_with("BTH") {
                continue;
            }
            let mut z = slice.to_vec();
            z.push(0);
            let mut devinst = 0u32;
            if unsafe { CM_Locate_DevNodeW(&mut devinst, z.as_ptr(), CM_LOCATE_DEVNODE_NORMAL) } != 0 {
                continue;
            }
            let addr = read_string_prop(devinst, &DEVPKEY_BT_ADDRESS)
                .map(|s| s.chars().filter(|c| c.is_ascii_hexdigit()).collect::<String>().to_ascii_lowercase())
                .filter(|s| s.len() == 12)
                .or_else(|| extract_addr_from_id(&id));
            let Some(addr) = addr else { continue };

            let is_root = id.contains("\\DEV_");
            let connected = read_bool_prop(devinst, &DEVPKEY_IS_CONNECTED);
            let pct = read_u8_prop(devinst, &DEVPKEY_BT_BATTERY).filter(|&v| v <= 100);
            let cod = read_u32_prop(devinst, &DEVPKEY_BT_COD);
            let raw_name = read_string_prop(devinst, &DEVPKEY_FRIENDLY_NAME)
                .or_else(|| read_string_prop(devinst, &DEVPKEY_BUS_DESC))
                .or_else(|| read_string_prop(devinst, &DEVPKEY_NAME))
                .or_else(|| read_string_prop(devinst, &DEVPKEY_DEVICE_DESC));

            let g = groups.entry(addr).or_insert(BtGroup { name: None, fallback_name: None, percent: None, connected: false, cod: None });
            if connected {
                g.connected = true;
            }
            if pct.is_some() {
                g.percent = pct;
            }
            if cod.is_some() && (is_root || g.cod.is_none()) {
                g.cod = cod;
            }
            if let Some(n) = raw_name {
                let cleaned = clean_bt_name(&n);
                if !is_generic_name(&cleaned) && (is_root || g.name.is_none()) {
                    g.name = Some(cleaned);
                } else if !cleaned.is_empty() && g.fallback_name.is_none() {
                    g.fallback_name = Some(cleaned);
                }
            }
        }

        let mut out = Vec::new();
        for (addr, g) in groups {
            let Some(pct) = g.percent else { continue };
            if !g.connected {
                continue;
            }
            let name = g.name.or(g.fallback_name).unwrap_or_else(|| format!("Bluetooth ({})", &addr[8..].to_ascii_uppercase()));
            let kind = g.cod.and_then(classify_cod).unwrap_or_else(|| classify_name(&name));
            out.push(BatteryDevice {
                key: format!("bt:{addr}"),
                kind,
                name,
                percent: Some(pct),
                charging: false,
                origin: "Bluetooth",
                vid: 0,
                pid: 0,
                detail: "Bluetooth".into(),
            });
        }
        out
    }
}

pub fn parse_macos_ioreg(text: &str) -> Vec<BatteryDevice> {
    let mut out = Vec::new();
    for block in text.split("+-o ") {
        let mut product: Option<String> = None;
        let mut pct: Option<u8> = None;
        let mut transport: Option<String> = None;
        for line in block.lines() {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("\"Product\" = ") {
                let s = rest.trim().trim_matches('"').trim();
                if !s.is_empty() {
                    product = Some(s.to_owned());
                }
            } else if let Some(rest) = trimmed.strip_prefix("\"BatteryPercent\" = ") {
                if let Ok(v) = rest.trim().parse::<u8>() && v <= 100 {
                    pct = Some(v);
                }
            } else if let Some(rest) = trimmed.strip_prefix("\"Transport\" = ") {
                transport = Some(rest.trim().trim_matches('"').to_owned());
            }
        }
        if let (Some(name), Some(p)) = (product, pct) {
            let origin = if transport.as_deref().is_some_and(|t| t.eq_ignore_ascii_case("usb")) { "USB" } else { "Bluetooth" };
            out.push(BatteryDevice {
                key: format!("macos:{}", name.to_ascii_lowercase()),
                kind: classify_name(&name),
                name,
                percent: Some(p),
                charging: false,
                origin,
                vid: 0,
                pid: 0,
                detail: "IOKit".into(),
            });
        }
    }
    out
}

#[cfg(target_os = "macos")]
mod macos_ioreg {
    use super::*;

    pub fn scan() -> Vec<BatteryDevice> {
        let Ok(out) = std::process::Command::new("ioreg").args(["-rc", "AppleDeviceManagementHIDEventService"]).output() else {
            return Vec::new();
        };
        if !out.status.success() {
            return Vec::new();
        }
        parse_macos_ioreg(&String::from_utf8_lossy(&out.stdout))
    }
}

#[cfg(target_os = "linux")]
mod linux_power {
    use super::*;

    pub fn scan() -> Vec<BatteryDevice> {
        let mut out = Vec::new();
        let Ok(entries) = std::fs::read_dir("/sys/class/power_supply") else { return out };
        for entry in entries.flatten() {
            let dir = entry.path();
            let scope = std::fs::read_to_string(dir.join("scope")).unwrap_or_default();
            if scope.trim() != "Device" {
                continue;
            }
            let cap = std::fs::read_to_string(dir.join("capacity")).ok().and_then(|s| s.trim().parse::<u8>().ok()).filter(|&v| v <= 100);
            let Some(pct) = cap else { continue };
            let status = std::fs::read_to_string(dir.join("status")).unwrap_or_default();
            let charging = status.trim().eq_ignore_ascii_case("charging");
            let name = std::fs::read_to_string(dir.join("model_name"))
                .ok()
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| entry.file_name().to_string_lossy().into_owned());
            let key = format!("sysfs:{}", entry.file_name().to_string_lossy());
            out.push(BatteryDevice {
                key,
                kind: classify_name(&name),
                name,
                percent: Some(pct),
                charging,
                origin: "Wireless",
                vid: 0,
                pid: 0,
                detail: "sysfs".into(),
            });
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aula_battery_round_trip() {
        let mut r = [0u8; 20];
        r[0] = 0x13;
        r[1] = 0x4A;
        r[4] = 0;
        r[5] = 84;
        r[19] = aula_checksum(&r);
        assert_eq!(aula_decode(&r), Some((84, false)));
        r[4] = 1;
        r[19] = aula_checksum(&r);
        assert_eq!(aula_decode(&r), Some((84, true)));
        r[19] ^= 0xFF;
        assert_eq!(aula_decode(&r), None);
    }

    #[test]
    fn compx_and_razer_decode() {
        let req = compx_build_battery_req();
        assert_eq!(req[0], 0x08);
        assert_eq!(req[1], 0x04);
        let mut resp = [0u8; 16];
        resp[0] = 0x08;
        resp[1] = 0x04;
        resp[6] = 73;
        resp[7] = 1;
        assert_eq!(compx_decode(&resp), Some((73, true)));

        let rreq = razer_build_req(0x1F, 0x80);
        assert_eq!(rreq[2], 0x1F);
        let mut rresp = [0u8; 91];
        rresp[1] = 0x02;
        rresp[7] = 0x07;
        rresp[8] = 0x80;
        rresp[10] = 255;
        assert_eq!(razer_decode_battery(&rresp), Some(100));
    }

    #[test]
    fn dualsense_battery_decodes() {
        let mut r = [0u8; 64];
        r[0] = 0x01;
        r[53] = 0x16;
        assert_eq!(dualsense_decode(&r, true), Some((60, true)));
        r[53] = 0x08;
        assert_eq!(dualsense_decode(&r, true), Some((80, false)));
    }

    #[test]
    fn sorts_weakest_first_and_dedupes() {
        let mut list = vec![
            BatteryDevice { key: "a".into(), name: "Mouse".into(), kind: BatteryKind::Mouse, percent: Some(80), charging: false, origin: "Bluetooth", vid: 0, pid: 0, detail: String::new() },
            BatteryDevice { key: "b".into(), name: "Keyboard".into(), kind: BatteryKind::Keyboard, percent: Some(15), charging: false, origin: "Dongle", vid: 0, pid: 0, detail: String::new() },
            BatteryDevice { key: "a".into(), name: "Mouse".into(), kind: BatteryKind::Mouse, percent: Some(80), charging: false, origin: "Bluetooth", vid: 0, pid: 0, detail: String::new() },
        ];
        dedupe_and_sort(&mut list);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].name, "Keyboard");
        assert_eq!(list[1].name, "Mouse");
    }

    #[test]
    fn parses_macos_ioreg_battery() {
        let sample = "+-o AppleDeviceManagementHIDEventService\n  \"Product\" = \"Keychron Q1 Pro\"\n  \"Transport\" = \"Bluetooth\"\n  \"BatteryPercent\" = 87\n+-o Other\n  \"Product\" = \"NoBat\"\n";
        let devs = parse_macos_ioreg(sample);
        assert_eq!(devs.len(), 1);
        assert_eq!(devs[0].name, "Keychron Q1 Pro");
        assert_eq!(devs[0].percent, Some(87));
        assert_eq!(devs[0].kind, BatteryKind::Keyboard);
    }
}
