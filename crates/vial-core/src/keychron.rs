use crate::{Error, Keyboard, Result};

pub mod feat {
    pub const DEFAULT_LAYER: u16 = 1 << 0;
    pub const BLUETOOTH: u16 = 1 << 1;
    pub const P24G: u16 = 1 << 2;
    pub const ANALOG_MATRIX: u16 = 1 << 3;
    pub const STATE_NOTIFY: u16 = 1 << 4;
    pub const DYNAMIC_DEBOUNCE: u16 = 1 << 5;
    pub const SNAP_CLICK: u16 = 1 << 6;
    pub const KEYCHRON_RGB: u16 = 1 << 7;
    pub const QUICK_START: u16 = 1 << 8;
    pub const NKRO: u16 = 1 << 9;
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct KeychronInfo {
    pub protocol_version: u16,
    pub firmware_version: String,
    pub features: u16,
    pub battery: Option<u8>,
    pub report_rate: Option<u8>,
    pub nkro: Option<bool>,
    pub debounce: Option<(u8, u8)>,
    pub he_profile: Option<u8>,
}

impl KeychronInfo {
    pub fn has(&self, flag: u16) -> bool {
        self.features & flag != 0
    }
}

pub fn report_rate_label(div: u8) -> &'static str {
    match div {
        0 => "8000 Hz",
        1 => "4000 Hz",
        2 => "2000 Hz",
        3 => "1000 Hz",
        4 => "500 Hz",
        5 => "250 Hz",
        6 => "125 Hz",
        _ => "Unknown",
    }
}

impl Keyboard {
    pub(crate) fn probe_keychron(&mut self) -> Option<KeychronInfo> {
        let r = self.send(&[0xA0]).ok()?;
        if r[0] != 0xA0 || r[1] != 0x02 {
            return None;
        }
        let mut info = KeychronInfo {
            protocol_version: u16::from_be_bytes([r[2], r[3]]),
            ..Default::default()
        };
        if let Ok(r) = self.send(&[0xA1]) && r[0] == 0xA1 {
            let end = r[1..].iter().position(|&b| b == 0).unwrap_or(31);
            info.firmware_version = String::from_utf8_lossy(&r[1..1 + end]).trim().to_owned();
        }
        if let Ok(r) = self.send(&[0xA2]) && r[0] == 0xA2 {
            info.features = u16::from_le_bytes([r[1], r[2]]);
        }
        if info.has(feat::BLUETOOTH) || info.has(feat::P24G) {
            if let Ok(r) = self.send(&[0xAC]) && r[0] == 0xAC {
                info.battery = Some(r[1]);
            }
        }
        if let Ok(r) = self.send(&[0xA7, 0x0D]) && r[0] == 0xA7 && r[1] == 0x0D {
            info.report_rate = Some(r[2]);
        }
        if info.has(feat::NKRO) && let Ok(r) = self.send(&[0xA7, 0x12]) && r[0] == 0xA7 && r[1] == 0x12 {
            info.nkro = Some(r[2] != 0);
        }
        if info.has(feat::DYNAMIC_DEBOUNCE) && let Ok(r) = self.send(&[0xA7, 0x05]) && r[0] == 0xA7 && r[1] == 0x05 {
            info.debounce = Some((r[2], r[3]));
        }
        if info.has(feat::ANALOG_MATRIX) && let Ok(r) = self.send(&[0xA9, 0x10]) && r[0] == 0xA9 && r[1] == 0x10 {
            info.he_profile = Some(r[2]);
        }
        Some(info)
    }

    pub fn keychron_set_report_rate(&mut self, div: u8) -> Result<()> {
        let r = self.send(&[0xA7, 0x0E, div])?;
        if r[0] != 0xA7 {
            return Err(Error::Definition("keychron report rate rejected".into()));
        }
        if let Some(kc) = &mut self.ex.keychron {
            kc.report_rate = Some(div);
        }
        Ok(())
    }

    pub fn keychron_set_nkro(&mut self, on: bool) -> Result<()> {
        let r = self.send(&[0xA7, 0x13, u8::from(on)])?;
        if r[0] != 0xA7 {
            return Err(Error::Definition("keychron nkro rejected".into()));
        }
        if let Some(kc) = &mut self.ex.keychron {
            kc.nkro = Some(on);
        }
        Ok(())
    }

    pub fn keychron_select_he_profile(&mut self, profile: u8) -> Result<()> {
        let r = self.send(&[0xA9, 0x11, profile])?;
        if r[0] != 0xA9 {
            return Err(Error::Definition("keychron HE profile rejected".into()));
        }
        if let Some(kc) = &mut self.ex.keychron {
            kc.he_profile = Some(profile);
        }
        Ok(())
    }

    pub fn keychron_set_he_travel(&mut self, act_x10: u8, rt_x10: u8, rt_on: bool) -> Result<()> {
        let mode = if rt_on { 2 } else { 1 };
        let r = self.send(&[0xA9, 0x15, 0xFF, 0xFF, mode, act_x10, rt_x10, rt_x10])?;
        if r[0] != 0xA9 {
            return Err(Error::Definition("keychron HE travel rejected".into()));
        }
        Ok(())
    }

    pub fn keychron_calibrate_he(&mut self) -> Result<()> {
        let r = self.send(&[0xA9, 0x40, 0x01])?;
        if r[0] != 0xA9 {
            return Err(Error::Definition("keychron HE calibrate rejected".into()));
        }
        Ok(())
    }

    pub fn keychron_set_lpm(&mut self, backlit_s: u16, idle_s: u16) -> Result<()> {
        let [bl_lo, bl_hi] = backlit_s.max(5).to_le_bytes();
        let [id_lo, id_hi] = idle_s.max(60).to_le_bytes();
        let r = self.send(&[0xA7, 0x0C, bl_lo, bl_hi, id_lo, id_hi])?;
        if r[0] != 0xA7 {
            return Err(Error::Definition("keychron LPM rejected".into()));
        }
        Ok(())
    }

    pub fn keychron_set_debounce(&mut self, mode: u8, ms: u8) -> Result<()> {
        let r = self.send(&[0xA7, 0x06, mode, ms])?;
        if r[0] != 0xA7 {
            return Err(Error::Definition("keychron debounce rejected".into()));
        }
        if let Some(kc) = &mut self.ex.keychron {
            kc.debounce = Some((mode, ms));
        }
        Ok(())
    }

    pub fn keychron_set_per_key_rgb_type(&mut self, kind: u8) -> Result<()> {
        let r = self.send(&[0xA8, 0x08, kind])?;
        if r[0] != 0xA8 {
            return Err(Error::Definition("keychron per-key RGB rejected".into()));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_rate_labels_cover_8k() {
        assert_eq!(report_rate_label(0), "8000 Hz");
        assert_eq!(report_rate_label(3), "1000 Hz");
    }
}
