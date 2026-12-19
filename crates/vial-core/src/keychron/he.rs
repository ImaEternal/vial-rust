use super::{invalid, Keyboard, Result};

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct HeCapabilities {
    pub profile_size: u16,
    pub dks_slots: u8,
    pub socd_slots: u8,
}
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct HeKey {
    pub mode: u8,
    pub actuation: u8,
    pub press: u8,
    pub release: u8,
    pub advanced: u8,
    pub data: u8,
}
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Dks {
    pub travel: [u8; 4],
    pub codes: [u16; 4],
    pub actions: [[u8; 4]; 4],
}
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Socd {
    pub first: (u8, u8),
    pub second: (u8, u8),
    pub mode: u8,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HeProfile {
    pub name: String,
    pub global: HeKey,
    pub keys: Vec<HeKey>,
    pub dks: Vec<Dks>,
    pub socd: Vec<Socd>,
}
pub const SOCD_MODES: [&str; 7] = ["Off", "Deeper press", "Deeper press, single key", "Last key", "First key priority", "Second key priority", "Neutral"];
pub const DKS_ACTIONS: [(u8, &str); 5] = [(0, "None"), (1, "Release"), (2, "Press"), (6, "Tap"), (7, "Release and tap")];

fn decode_key(data: &[u8]) -> HeKey {
    let bits = u32::from_le_bytes(data[..4].try_into().unwrap());
    HeKey { mode: (bits & 3) as u8, actuation: ((bits >> 2) & 63) as u8, press: ((bits >> 8) & 63) as u8,
        release: ((bits >> 14) & 63) as u8, advanced: ((bits >> 20) & 15) as u8, data: (bits >> 24) as u8 }
}
fn profile_size(rows: usize, cols: usize, caps: HeCapabilities) -> Option<usize> {
    rows.checked_mul(cols)?.checked_add(1)?.checked_mul(4)?
        .checked_add(usize::from(caps.dks_slots) * 19 + usize::from(caps.socd_slots) * 3 + 32)
}
fn decode_profile(raw: &[u8], rows: usize, cols: usize, caps: HeCapabilities) -> Result<HeProfile> {
    if profile_size(rows, cols, caps) != Some(raw.len()) || raw.len() != usize::from(caps.profile_size) {
        return Err(invalid("unsupported HE profile layout"));
    }
    let global = decode_key(raw);
    let key_end = 4 + rows * cols * 4;
    let keys = raw[4..key_end].chunks_exact(4).map(decode_key).collect();
    let dks_end = key_end + usize::from(caps.dks_slots) * 19;
    let mut dks = Vec::new();
    for bytes in raw[key_end..dks_end].chunks_exact(19) {
        let bits = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], 0]);
        let travel = std::array::from_fn(|i| ((bits >> (i * 6)) & 63) as u8);
        let codes = std::array::from_fn(|i| u16::from_le_bytes([bytes[3 + i * 2], bytes[4 + i * 2]]));
        let actions = std::array::from_fn(|i| {
            let bits = u16::from_le_bytes([bytes[11 + i * 2], bytes[12 + i * 2]]);
            std::array::from_fn(|j| ((bits >> (j * 4)) & 15) as u8)
        });
        dks.push(Dks { travel, codes, actions });
    }
    let socd_end = dks_end + usize::from(caps.socd_slots) * 3;
    let socd = raw[dks_end..socd_end].chunks_exact(3).map(|p| Socd {
        first: (p[0] & 7, p[0] >> 3), second: (p[1] & 7, p[1] >> 3), mode: p[2],
    }).collect();
    let name = &raw[socd_end..socd_end + 30];
    let end = name.iter().position(|&n| n == 0).unwrap_or(30);
    Ok(HeProfile { name: String::from_utf8_lossy(&name[..end]).into(), global, keys, dks, socd })
}
impl Keyboard {
    pub(super) fn read_he_profile(&mut self, index: u8, caps: HeCapabilities) -> Result<HeProfile> {
        if profile_size(self.rows, self.cols, caps) != Some(usize::from(caps.profile_size)) || caps.profile_size > 16384 {
            return Err(invalid("unsupported HE profile size"));
        }
        let mut raw = Vec::with_capacity(usize::from(caps.profile_size));
        for offset in (0..caps.profile_size).step_by(26) {
            let count = (caps.profile_size - offset).min(26) as u8;
            let [lo, hi] = offset.to_le_bytes();
            let msg = [0xA9, 0x12, index, lo, hi, count];
            let r = self.kc_exchange(&msg, false)?;
            if r[..6] != msg { return Err(invalid("unexpected HE profile chunk")); }
            raw.extend_from_slice(&r[6..6 + usize::from(count)]);
        }
        decode_profile(&raw, self.rows, self.cols, caps)
    }
    fn he_target(&self, key: (usize, usize)) -> Result<(u8, u8, u8)> {
        let kc = self.kc_info()?;
        if kc.he_data.is_none() { return Err(invalid("load a supported HE profile first")); }
        if key.0 >= self.rows || key.1 >= self.cols || key.0 > 255 || key.1 > 255 { return Err(invalid("key outside matrix")); }
        Ok((kc.he_profile.ok_or_else(|| invalid("HE unavailable"))?, key.0 as u8, key.1 as u8))
    }
    pub fn keychron_reload_he(&mut self) -> Result<()> {
        let kc = self.kc_info()?;
        let profile = kc.he_profile.ok_or_else(|| invalid("HE unavailable"))?;
        let caps = kc.he_caps.ok_or_else(|| invalid("unsupported HE profile layout"))?;
        let data = self.read_he_profile(profile, caps)?;
        self.ex.keychron.as_mut().unwrap().he_data = Some(data);
        Ok(())
    }
    pub fn keychron_inherit_he_key(&mut self, key: (usize, usize)) -> Result<()> {
        let (profile, _, _) = self.he_target(key)?;
        if self.rows > 8 || self.cols > 24 { return Err(invalid("matrix exceeds HE selection packet limits")); }
        let mut msg = vec![0xA9, 0x14, profile, 0, 0, 0, 0, 0];
        msg.resize(8 + self.rows * 3, 0);
        msg[8 + key.0 * 3 + key.1 / 8] |= 1 << (key.1 % 8);
        self.kc_exchange(&msg, true)?;
        let kc = self.ex.keychron.as_mut().unwrap();
        let k = &mut kc.he_data.as_mut().unwrap().keys[key.0 * self.cols + key.1];
        k.mode = 0; k.actuation = 0; k.press = 0; k.release = 0;
        kc.he_dirty = true;
        Ok(())
    }
    pub fn keychron_set_he_advanced(&mut self, key: (usize, usize), mode: u8, index: u8, dks: Option<Dks>) -> Result<()> {
        let (profile, row, col) = self.he_target(key)?;
        if mode > 3 { return Err(invalid("unknown advanced mode")); }
        let kc = self.kc_info()?;
        let mut msg = vec![0xA9, 0x15, profile, mode, row, col, index];
        if mode == 1 {
            let dks = dks.ok_or_else(|| invalid("DKS settings missing"))?;
            let caps = kc.he_caps.ok_or_else(|| invalid("DKS unavailable"))?;
            if index >= caps.dks_slots { return Err(invalid("DKS slot outside range")); }
            let used = kc.he_data.as_ref().unwrap().keys.iter().enumerate().any(|(i, k)| {
                i != key.0 * self.cols + key.1 && k.advanced == 3 && k.data == index
            });
            if used { return Err(invalid("DKS slot belongs to another key; choose a free slot")); }
            let [sa, sr, da, dr] = dks.travel;
            if dks.travel.iter().any(|&v| v > 39) || sr >= sa || sa >= da || dr >= da || sr >= dr {
                return Err(invalid("DKS release thresholds must precede their press thresholds, with shallow before deep"));
            }
            if dks.codes.iter().any(|&c| c > 255) || dks.actions.iter().flatten().any(|a| !DKS_ACTIONS.iter().any(|(v, _)| v == a)) {
                return Err(invalid("DKS accepts basic keys, modifiers and supported actions only"));
            }
            msg.extend(dks.travel);
            for code in dks.codes { msg.extend(code.to_le_bytes()); }
            for action in dks.actions {
                let bits = action.iter().enumerate().fold(0u16, |v, (n, &a)| v | (u16::from(a) << (n * 4)));
                msg.extend(bits.to_le_bytes());
            }
        } else if mode == 2 && (index == 12 || index >= 45 || (kc.controller_mode.is_some_and(|m| m & 1 != 0) && index >= 29)) {
            return Err(invalid("invalid game-controller axis or button"));
        }
        self.kc_exchange(&msg, true)?;
        let kc = self.ex.keychron.as_mut().unwrap();
        let data = kc.he_data.as_mut().unwrap();
        let entry = &mut data.keys[key.0 * self.cols + key.1];
        entry.advanced = match mode { 1 => 3, 2 => 4, 3 => 5, _ => 0 };
        entry.data = if matches!(mode, 1 | 2) { index } else { 0 };
        if mode == 1 { data.dks[index as usize] = dks.unwrap(); }
        kc.he_dirty = true;
        Ok(())
    }
    pub fn keychron_set_socd(&mut self, index: u8, value: Socd) -> Result<()> {
        let kc = self.kc_info()?;
        let caps = kc.he_caps.ok_or_else(|| invalid("SOCD unavailable"))?;
        let profile = kc.he_profile.ok_or_else(|| invalid("HE unavailable"))?;
        if kc.he_data.is_none() || index >= caps.socd_slots || value.mode >= SOCD_MODES.len() as u8 {
            return Err(invalid("invalid SOCD slot or priority"));
        }
        for (r, c) in [value.first, value.second] {
            if r >= 8 || c >= 32 || usize::from(r) >= self.rows || usize::from(c) >= self.cols { return Err(invalid("SOCD key outside matrix")); }
        }
        if value.mode != 0 && value.first == value.second { return Err(invalid("SOCD needs two different keys")); }
        let (r1, c1) = value.first; let (r2, c2) = value.second;
        self.kc_exchange(&[0xA9, 0x16, profile, r1, c1, r2, c2, index, value.mode], true)?;
        let kc = self.ex.keychron.as_mut().unwrap();
        kc.he_data.as_mut().unwrap().socd[index as usize] = if value.mode == 0 { Socd::default() } else { value };
        kc.he_dirty = true;
        Ok(())
    }
    pub fn keychron_name_he_profile(&mut self, name: &str) -> Result<()> {
        let kc = self.kc_info()?;
        let profile = kc.he_profile.ok_or_else(|| invalid("HE unavailable"))?;
        if kc.he_data.is_none() || name.len() > 28 || name.contains('\0') { return Err(invalid("profile names must be at most 28 UTF-8 bytes")); }
        let mut msg = vec![0xA9, 0x13, profile, name.len() as u8];
        msg.extend_from_slice(name.as_bytes());
        self.kc_exchange(&msg, true)?;
        let kc = self.ex.keychron.as_mut().unwrap();
        kc.he_data.as_mut().unwrap().name = name.into();
        kc.he_dirty = true;
        Ok(())
    }
    pub fn keychron_reset_he_profile(&mut self) -> Result<()> {
        let profile = self.kc_info()?.he_profile.ok_or_else(|| invalid("HE unavailable"))?;
        self.kc_exchange(&[0xA9, 0x1E, profile], true)?;
        let kc = self.ex.keychron.as_mut().unwrap();
        kc.he_dirty = false;
        kc.he_data = None;
        self.keychron_reload_he()
    }
    pub fn keychron_set_controller_mode(&mut self, mode: u8) -> Result<()> {
        if mode > 3 || self.kc_info()?.controller_mode.is_none() { return Err(invalid("controller mode unavailable")); }
        self.kc_exchange(&[0xA9, 0x23, mode], false)?;
        let r = self.kc_exchange(&[0xA9, 0x22], true)?;
        self.ex.keychron.as_mut().unwrap().controller_mode = (r[3] <= 3).then_some(r[3]);
        if r[3] != mode { return Err(invalid("controller mode did not change")); }
        Ok(())
    }
    pub fn keychron_set_controller_curve(&mut self, curve: [[u8; 2]; 4]) -> Result<()> {
        if self.kc_info()?.controller_curve.is_none() { return Err(invalid("controller curve unavailable")); }
        if curve.iter().any(|p| p[0] > 40 || p[1] > 127) || curve[0][0] != 0 || curve[3][0] != 40 || curve.windows(2).any(|p| p[0][0] >= p[1][0] || p[0][1] > p[1][1]) { return Err(invalid("curve travel points must increase")); }
        let mut msg = vec![0xA9, 0x21];
        msg.extend(curve.into_iter().flatten());
        self.kc_exchange(&msg, true)?;
        let r = self.kc_exchange(&[0xA9, 0x20], false)?;
        let actual = std::array::from_fn(|i| [r[2 + i * 2], r[3 + i * 2]]);
        self.ex.keychron.as_mut().unwrap().controller_curve = Some(actual);
        if r[2..10] != msg[2..10] { return Err(invalid("controller curve readback differs")); }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn profile_decodes_packed_fields_and_rejects_wrong_size() {
        let caps = HeCapabilities { profile_size: 62, dks_slots: 1, socd_slots: 1 };
        let mut raw = vec![0; 62];
        let bits = 2u32 | (15 << 2) | (2 << 8) | (3 << 14) | (3 << 20);
        raw[4..8].copy_from_slice(&bits.to_le_bytes());
        let travel = 10u32 | (8 << 6) | (30 << 12) | (28 << 18);
        raw[8..11].copy_from_slice(&travel.to_le_bytes()[..3]);
        raw[11..13].copy_from_slice(&0x04u16.to_le_bytes());
        raw[19..21].copy_from_slice(&0x6120u16.to_le_bytes());
        raw[27..30].copy_from_slice(&[0, 0, 6]);
        raw[30..34].copy_from_slice(b"Game");
        let p = decode_profile(&raw, 1, 1, caps).unwrap();
        assert_eq!(p.keys[0], HeKey { mode: 2, actuation: 15, press: 2, release: 3, advanced: 3, data: 0 });
        assert_eq!(p.dks[0].travel, [10, 8, 30, 28]);
        assert_eq!(p.dks[0].codes[0], 4);
        assert_eq!(p.dks[0].actions[0], [0, 2, 1, 6]);
        assert_eq!(p.name, "Game");
        assert!(decode_profile(&raw[..61], 1, 1, caps).is_err());
    }
}
