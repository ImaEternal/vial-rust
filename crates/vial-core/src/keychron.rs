use crate::{Error, Keyboard, Result, MSG_LEN};
mod he;
pub use he::{Dks, HeCapabilities, HeKey, HeProfile, Socd, SOCD_MODES, DKS_ACTIONS};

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Transport;
    use std::collections::VecDeque;
    use std::sync::{Arc, Mutex};

    type Step = (Vec<u8>, [u8; MSG_LEN]);
    struct Script(Arc<Mutex<VecDeque<Step>>>);
    impl Transport for Script {
        fn exchange(&mut self, msg: &[u8]) -> Result<[u8; MSG_LEN]> {
            let (request, response) = self.0.lock().unwrap().pop_front().expect("unexpected HID request");
            assert_eq!(msg, request);
            Ok(response)
        }
    }
    fn step(request: &[u8], response: &[u8]) -> Step {
        let mut r = [0; MSG_LEN];
        r[..response.len()].copy_from_slice(response);
        (request.to_vec(), r)
    }
    fn board(steps: Vec<Step>) -> (Keyboard, Arc<Mutex<VecDeque<Step>>>) {
        let script = Arc::new(Mutex::new(steps.into()));
        let mut kb = Keyboard::demo();
        kb.dev = Box::new(Script(script.clone()));
        kb.ex.keychron = Some(KeychronInfo {
            he_profile: Some(1), he_profiles: 3, nkro: Some(false), nkro_writable: true,
            report_rates: 0x78, sleep: Some((60, 300)), ..Default::default()
        });
        (kb, script)
    }
    #[test]
    fn probe_decodes_status_offsets_and_capability_masks() {
        let (mut kb, script) = board(vec![
            step(&[0xA0], &[0xA0, 2, 0, 2]),
            step(&[0xA1], &[0xA1, b'v', b'1']),
            step(&[0xA2], &[0xA2, 0, 0x26, 2]),
            step(&[0xA7, 1], &[0xA7, 1, 0, 2, 0, 0xB4]),
            step(&[0xA7, 0x0D], &[0xA7, 0x0D, 0, 3, 0x78]),
            step(&[0xA7, 0x12], &[0xA7, 0x12, 0, 3]),
            step(&[0xA7, 5], &[0xA7, 5, 0, 0, 4, 7]),
            step(&[0xA7, 0x0B], &[0xA7, 0x0B, 0, 60, 0, 44, 1]),
        ]);
        let info = kb.probe_keychron().unwrap();
        assert_eq!(info.features, 0x226);
        assert_eq!(info.report_rate, Some(3));
        assert_eq!(info.nkro, Some(true));
        assert!(info.nkro_writable);
        assert_eq!(info.debounce, Some((4, 7)));
        assert_eq!(info.sleep, Some((60, 300)));
        assert!(script.lock().unwrap().is_empty());
    }
    #[test]
    fn rejected_write_does_not_change_state() {
        let (mut kb, _) = board(vec![step(&[0xA7, 0x13, 1], &[0xA7, 0x13, 1])]);
        assert!(kb.keychron_set_nkro(true).is_err());
        assert_eq!(kb.ex.keychron.as_ref().unwrap().nkro, Some(false));
    }
    #[test]
    fn unsupported_values_send_nothing() {
        let (mut kb, script) = board(vec![]);
        assert!(kb.keychron_set_report_rate(0).is_err());
        assert!(kb.keychron_set_report_rate(255).is_err());
        assert!(kb.keychron_select_he_profile(3).is_err());
        assert!(kb.keychron_set_he_travel(40, 2, true).is_err());
        assert!(kb.keychron_set_lpm(0, 0).is_err());
        assert!(script.lock().unwrap().is_empty());
    }
    #[test]
    fn he_uses_profile_and_row_masks_then_explicit_save() {
        let (mut kb, script) = board(vec![
            step(&[0xA9, 0x14, 1, 2, 15, 2, 3, 0, 0, 0, 0, 4, 0, 0], &[0xA9, 0x14, 0]),
            step(&[0xA9, 0x1F, 1], &[0xA9, 0x1F, 0]),
            step(&[0xA9, 0x11, 2], &[0xA9, 0x11, 0]),
        ]);
        kb.rows = 2; kb.cols = 3;
        kb.keychron_set_he_keys(&[(1, 2)], 15, 2, 3, true).unwrap();
        assert!(kb.ex.keychron.as_ref().unwrap().he_dirty);
        assert!(kb.keychron_select_he_profile(2).is_err());
        kb.keychron_save_he().unwrap();
        kb.keychron_select_he_profile(2).unwrap();
        assert_eq!(kb.ex.keychron.as_ref().unwrap().he_profile, Some(2));
        assert!(script.lock().unwrap().is_empty());
    }
    #[test]
    fn calibration_uses_manual_start_and_save_exit() {
        let (mut kb, script) = board(vec![
            step(&[0xA9, 0x40, 2], &[0xA9, 0x40, 0]),
            step(&[0xA9, 0x40, 4], &[0xA9, 0x40, 0]),
        ]);
        kb.keychron_calibrate_he().unwrap();
        assert!(kb.ex.keychron.as_ref().unwrap().calibrating);
        kb.keychron_finish_calibration().unwrap();
        assert!(!kb.ex.keychron.as_ref().unwrap().calibrating);
        assert!(script.lock().unwrap().is_empty());
    }
    #[test]
    fn rgb_reads_in_nine_led_chunks_and_maps_missing_leds() {
        let mut first = vec![0xA8, 9, 0];
        first.extend(0..27);
        let (mut kb, script) = board(vec![
            step(&[0xA8, 1], &[0xA8, 1, 0, 1, 0]),
            step(&[0xA8, 5], &[0xA8, 5, 0, 10]),
            step(&[0xA8, 7], &[0xA8, 7, 0, 2]),
            step(&[0xA8, 6, 0, 255, 255, 255], &[0xA8, 6, 0, 9, 255]),
            step(&[0xA8, 9, 0, 9], &first),
            step(&[0xA8, 9, 9, 1], &[0xA8, 9, 0, 7, 8, 9]),
            step(&[0xA8, 10, 9, 1, 4, 5, 6], &[0xA8, 10, 0]),
            step(&[0xA8, 2], &[0xA8, 2, 0]),
        ]);
        kb.rows = 1; kb.cols = 2;
        let rgb = kb.keychron_load_rgb().unwrap();
        assert_eq!(rgb.colors[9], [7, 8, 9]);
        assert_eq!(rgb.leds, vec![Some(9), None]);
        kb.ex.keychron.as_mut().unwrap().rgb = Some(rgb);
        assert!(kb.keychron_set_rgb(10, [0; 3]).is_err());
        kb.keychron_set_rgb(9, [4, 5, 6]).unwrap();
        assert!(kb.ex.keychron.as_ref().unwrap().rgb.as_ref().unwrap().dirty);
        kb.keychron_save_rgb().unwrap();
        assert!(!kb.ex.keychron.as_ref().unwrap().rgb.as_ref().unwrap().dirty);
        assert!(script.lock().unwrap().is_empty());
    }
    #[test]
    fn unknown_protocol_and_wrong_command_are_rejected() {
        let (mut kb, _) = board(vec![step(&[0xA0], &[0xA0, 3, 0, 2])]);
        assert!(kb.probe_keychron().is_none());
        let (mut kb, _) = board(vec![step(&[0xA7, 0x13, 1], &[0xA7, 0x12, 0])]);
        assert!(kb.keychron_set_nkro(true).is_err());
    }
    #[test]
    fn legacy_he_discovery_does_not_send_modern_misc_commands() {
        let (mut kb, script) = board(vec![
            step(&[0xA0], &[0xA0, 2]),
            step(&[0xA1], &[0xA1, b'v', b'1']),
            step(&[0xA2], &[0xA2, 0, 0x0F]),
            step(&[0xA9, 0x10], &[0xA9, 0x10, 1, 3]),
            step(&[0xA9, 0x41], &[0xA9, 0x41, 0, 3]),
        ]);
        let info = kb.probe_keychron().unwrap();
        assert_eq!(info.command_set, 0);
        assert_eq!(info.he_profile, Some(1));
        assert_eq!(info.he_profiles, 3);
        assert!(info.calibrating);
        assert!(script.lock().unwrap().is_empty());
    }
    #[test]
    fn notifications_do_not_steal_unrelated_command_responses() {
        let mut packet = [0; MSG_LEN];
        packet[0] = 0xA3;
        assert!(is_notification(&packet, &[0xA7, 1]));
        assert!(!is_notification(&packet, &[0xA3]));
        packet[..2].copy_from_slice(&[0xA7, 0x0D]);
        assert!(is_notification(&packet, &[0xA8, 9]));
        assert!(!is_notification(&packet, &[0xA7, 0x0D]));
        packet[..2].copy_from_slice(&[0xA8, 9]);
        assert!(!is_notification(&packet, &[0xA8, 9]));
    }
    #[test]
    fn bundled_matrix_effects_have_valid_ids() {
        let mut count = 0;
        for p in crate::builtin_profiles() {
            if let Some(effects) = matrix_effects(&p.definition["menus"]) {
                assert!(!effects.is_empty());
                let mut seen = std::collections::BTreeSet::new();
                for (id, name) in effects {
                    assert!(seen.insert(id), "duplicate effect ID in {}", p.definition["name"]);
                    assert!(!name.is_empty());
                }
                count += 1;
            }
        }
        assert!(count >= 197);
    }
    #[test]
    fn advanced_he_packets_and_rejections_preserve_other_keys() {
        let dks = Dks { travel: [10, 8, 30, 28], codes: [4, 5, 0, 0], actions: [[2, 1, 0, 0], [0, 0, 2, 1], [0; 4], [0; 4]] };
        let mut request = vec![0xA9, 0x15, 1, 1, 0, 0, 0, 10, 8, 30, 28];
        request.extend([4, 0, 5, 0, 0, 0, 0, 0, 0x12, 0, 0, 0x12, 0, 0, 0, 0]);
        let (mut kb, script) = board(vec![
            step(&request, &[0xA9, 0x15, 0]),
            step(&[0xA9, 0x16, 1, 0, 0, 0, 1, 0, 3], &[0xA9, 0x16, 0]),
            step(&[0xA9, 0x15, 1, 3, 0, 1, 0], &[0xA9, 0x15, 1]),
            step(&[0xA9, 0x13, 1, 4, b'G', b'a', b'm', b'e'], &[0xA9, 0x13, 0]),
        ]);
        kb.rows = 1; kb.cols = 2;
        let kc = kb.ex.keychron.as_mut().unwrap();
        kc.he_caps = Some(HeCapabilities { profile_size: 66, dks_slots: 1, socd_slots: 1 });
        kc.he_data = Some(HeProfile { keys: vec![HeKey::default(); 2], dks: vec![Dks::default()], socd: vec![Socd::default()], ..HeProfile::default() });
        kb.keychron_set_he_advanced((0, 0), 1, 0, Some(dks)).unwrap();
        assert_eq!(kb.ex.keychron.as_ref().unwrap().he_data.as_ref().unwrap().keys[0].advanced, 3);
        assert!(kb.keychron_set_he_advanced((0, 1), 1, 0, Some(dks)).is_err());
        assert!(kb.keychron_set_socd(0, Socd { first: (0, 0), second: (0, 0), mode: 3 }).is_err());
        let pair = Socd { first: (0, 0), second: (0, 1), mode: 3 };
        kb.keychron_set_socd(0, pair).unwrap();
        assert!(kb.keychron_set_he_advanced((0, 1), 3, 0, None).is_err());
        assert_eq!(kb.ex.keychron.as_ref().unwrap().he_data.as_ref().unwrap().keys[1].advanced, 0);
        assert!(kb.keychron_name_he_profile(&"é".repeat(15)).is_err());
        kb.keychron_name_he_profile("Game").unwrap();
        assert_eq!(kb.ex.keychron.as_ref().unwrap().he_data.as_ref().unwrap().name, "Game");
        assert!(script.lock().unwrap().is_empty());
    }
    #[test]
    fn he_profile_chunks_are_verified_before_switching() {
        let caps = HeCapabilities { profile_size: 66, dks_slots: 1, socd_slots: 1 };
        let mut bytes = [0u8; 66];
        bytes[34..38].copy_from_slice(b"Test");
        let mut steps = Vec::new();
        for offset in (0..66usize).step_by(26) {
            let count = (66 - offset).min(26);
            let request = [0xA9, 0x12, 2, offset as u8, 0, count as u8];
            let mut response = request.to_vec();
            response.extend(&bytes[offset..offset + count]);
            steps.push(step(&request, &response));
        }
        steps.push(step(&[0xA9, 0x11, 2], &[0xA9, 0x11, 0]));
        let (mut kb, script) = board(steps);
        kb.rows = 1; kb.cols = 2;
        kb.ex.keychron.as_mut().unwrap().he_caps = Some(caps);
        kb.keychron_select_he_profile(2).unwrap();
        assert_eq!(kb.ex.keychron.as_ref().unwrap().he_data.as_ref().unwrap().name, "Test");
        assert!(script.lock().unwrap().is_empty());
        let (mut kb, _) = board(vec![step(&[0xA9, 0x12, 2, 0, 0, 26], &[0xA9, 0x12, 1, 0, 0, 26])]);
        kb.rows = 1; kb.cols = 2;
        kb.ex.keychron.as_mut().unwrap().he_caps = Some(caps);
        assert!(kb.keychron_select_he_profile(2).is_err());
        assert_eq!(kb.ex.keychron.as_ref().unwrap().he_profile, Some(1));
    }
    #[test]
    fn controller_changes_use_readback_and_validate_curve_bounds() {
        let curve = [[0, 0], [10, 31], [30, 95], [40, 127]];
        let (mut kb, script) = board(vec![
            step(&[0xA9, 0x23, 3], &[0xA9, 0x23, 3]),
            step(&[0xA9, 0x22], &[0xA9, 0x22, 0, 3]),
            step(&[0xA9, 0x21, 0, 0, 10, 31, 30, 95, 40, 127], &[0xA9, 0x21, 0]),
            step(&[0xA9, 0x20], &[0xA9, 0x20, 0, 0, 10, 31, 30, 95, 40, 127]),
        ]);
        let kc = kb.ex.keychron.as_mut().unwrap();
        kc.controller_mode = Some(0);
        kc.controller_curve = Some(curve);
        assert!(kb.keychron_set_controller_mode(4).is_err());
        assert!(kb.keychron_set_controller_curve([[0, 0], [10, 31], [10, 95], [40, 127]]).is_err());
        assert!(kb.keychron_set_controller_curve([[0, 0], [10, 31], [30, 95], [41, 127]]).is_err());
        kb.keychron_set_controller_mode(3).unwrap();
        kb.keychron_set_controller_curve(curve).unwrap();
        assert_eq!(kb.ex.keychron.as_ref().unwrap().controller_mode, Some(3));
        assert!(script.lock().unwrap().is_empty());
    }
    #[test]
    fn snap_click_load_write_save_and_validation() {
        let (mut kb, script) = board(vec![
            step(&[0xA7, 7], &[0xA7, 7, 0, 2]),
            step(&[0xA7, 8, 0, 2], &[0xA7, 8, 0, 2, 4, 7, 0, 0, 0]),
            step(&[0xA7, 9, 1, 1, 5, 4, 7], &[0xA7, 9, 0]),
            step(&[0xA7, 10], &[0xA7, 10, 1]),
            step(&[0xA7, 10], &[0xA7, 10, 0]),
        ]);
        let pairs = kb.keychron_load_snap_click().unwrap();
        assert_eq!(pairs[0], SnapPair { mode: 2, keys: [4, 7] });
        kb.ex.keychron.as_mut().unwrap().snap_click = pairs;
        assert!(kb.keychron_set_snap_click(2, SnapPair::default()).is_err());
        assert!(kb.keychron_set_snap_click(0, SnapPair { mode: 2, keys: [4, 4] }).is_err());
        assert!(kb.keychron_set_snap_click(0, SnapPair { mode: 2, keys: [0, 4] }).is_err());
        kb.keychron_set_snap_click(1, SnapPair { mode: 5, keys: [4, 7] }).unwrap();
        assert!(kb.keychron_save_snap_click().is_err());
        assert!(kb.ex.keychron.as_ref().unwrap().snap_dirty);
        kb.keychron_save_snap_click().unwrap();
        assert!(!kb.ex.keychron.as_ref().unwrap().snap_dirty);
        assert!(script.lock().unwrap().is_empty());
    }
    #[test]
    fn controller_readback_disagreement_updates_the_observed_state() {
        let (mut kb, _) = board(vec![
            step(&[0xA9, 0x23, 3], &[0xA9, 0x23, 3]),
            step(&[0xA9, 0x22], &[0xA9, 0x22, 0, 2]),
        ]);
        kb.ex.keychron.as_mut().unwrap().controller_mode = Some(0);
        assert!(kb.keychron_set_controller_mode(3).is_err());
        assert_eq!(kb.ex.keychron.as_ref().unwrap().controller_mode, Some(2));
    }
    #[test]
    fn matrix_uses_board_defined_effect_ids_and_via_v3_packets() {
        let definition = serde_json::json!({"menus": [{"content": [
            {"content": ["id_qmk_rgb_matrix_effect", 3, 2], "options": [["Off", 0], ["Per Key RGB", 23]]}
        ]}]});
        let effects = matrix_effects(&definition).unwrap();
        assert_eq!(effects[1], (23, "Per Key RGB".into()));
        let (mut kb, script) = board(vec![
            step(&[8, 3, 1], &[8, 3, 1, 200]),
            step(&[8, 3, 2], &[8, 3, 2, 0]),
            step(&[8, 3, 3], &[8, 3, 3, 100]),
            step(&[8, 3, 4], &[8, 3, 4, 30, 255]),
            step(&[7, 3, 2, 23], &[7, 3, 2, 23]),
            step(&[9, 3], &[9, 3]),
        ]);
        let matrix = kb.keychron_load_matrix(effects).unwrap();
        assert_eq!(matrix.color, [30, 255]);
        kb.ex.keychron = None;
        kb.ex.via_rgb_matrix = Some(matrix);
        assert!(kb.keychron_set_matrix(2, &[24]).is_err());
        kb.keychron_set_matrix(2, &[23]).unwrap();
        kb.keychron_save_matrix().unwrap();
        assert!(script.lock().unwrap().is_empty());
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct KeychronRgb {
    pub kind: u8,
    pub colors: Vec<[u8; 3]>,
    pub leds: Vec<Option<u8>>,
    pub dirty: bool,
}
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SnapPair {
    pub mode: u8,
    pub keys: [u8; 2],
}
pub const SNAP_MODES: [&str; 6] = ["Off", "Normal", "Last key", "First key priority", "Second key priority", "Neutral"];
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MatrixLighting {
    pub effects: Vec<(u8, String)>,
    pub brightness: u8,
    pub effect: u8,
    pub speed: u8,
    pub color: [u8; 2],
}
pub(crate) fn matrix_effects(value: &serde_json::Value) -> Option<Vec<(u8, String)>> {
    if value["content"][0].as_str() == Some("id_qmk_rgb_matrix_effect")
        && value["content"][1].as_u64() == Some(3) && value["content"][2].as_u64() == Some(2)
    {
        return Some(value["options"].as_array()?.iter().enumerate().filter_map(|(i, option)| {
            if let Some(name) = option.as_str() { Some((u8::try_from(i).ok()?, name.to_owned())) }
            else { Some((u8::try_from(option[1].as_u64()?).ok()?, option[0].as_str()?.to_owned())) }
        }).collect());
    }
    match value {
        serde_json::Value::Array(items) => items.iter().find_map(matrix_effects),
        serde_json::Value::Object(items) => items.values().find_map(matrix_effects),
        _ => None,
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct KeychronInfo {
    pub protocol_version: u16,
    pub command_set: u8,
    pub firmware_version: String,
    pub features: u16,
    pub report_rate: Option<u8>,
    pub report_rates: u8,
    pub nkro: Option<bool>,
    pub nkro_writable: bool,
    pub debounce: Option<(u8, u8)>,
    pub sleep: Option<(u16, u16)>,
    pub snap_click: Vec<SnapPair>,
    pub snap_dirty: bool,
    pub he_profile: Option<u8>,
    pub he_profiles: u8,
    pub he_caps: Option<HeCapabilities>,
    pub he_data: Option<HeProfile>,
    pub controller_mode: Option<u8>,
    pub controller_curve: Option<[[u8; 2]; 4]>,
    pub he_dirty: bool,
    pub calibrating: bool,
    pub rgb: Option<KeychronRgb>,
    pub warnings: Vec<String>,
}
impl KeychronInfo {
    pub fn has(&self, flag: u16) -> bool { self.features & flag != 0 }
}
pub fn report_rate_label(div: u8) -> &'static str {
    match div {
        0 => "8000 Hz", 1 => "4000 Hz", 2 => "2000 Hz", 3 => "1000 Hz",
        4 => "500 Hz", 5 => "250 Hz", 6 => "125 Hz", _ => "Unknown",
    }
}
fn invalid(message: &str) -> Error { Error::Definition(format!("Keychron: {message}")) }
pub(crate) fn is_notification(packet: &[u8; MSG_LEN], request: &[u8]) -> bool {
    match (packet[0], packet[1]) {
        (0xA3, _) => request.first() != Some(&0xA3),
        (0xA7, 0x0D | 0x11) => request.get(..2) != Some(&packet[..2]),
        _ => false,
    }
}

impl Keyboard {
    fn kc_exchange(&mut self, msg: &[u8], status: bool) -> Result<[u8; MSG_LEN]> {
        if msg.len() > MSG_LEN || msg.len() < 2 { return Err(invalid("invalid packet length")); }
        let r = self.send(msg)?;
        if r[..2] != msg[..2] { return Err(invalid("unexpected command response")); }
        if status && r[2] != 0 { return Err(invalid("firmware rejected the request")); }
        Ok(r)
    }
    pub(crate) fn probe_keychron(&mut self) -> Option<KeychronInfo> {
        let r = self.send(&[0xA0]).ok()?;
        if r[0] != 0xA0 || r[1] != 2 || r[2] != 0 || !matches!(r[3], 0..=2) { return None; }
        let mut info = KeychronInfo { protocol_version: u16::from(r[1]), command_set: r[3], ..Default::default() };
        if let Ok(r) = self.send(&[0xA1]) && r[0] == 0xA1 {
            let end = r[1..].iter().position(|&b| b == 0).unwrap_or(31);
            info.firmware_version = String::from_utf8_lossy(&r[1..1 + end]).trim().to_owned();
        }
        if let Ok(r) = self.send(&[0xA2]) && r[0] == 0xA2 && r[1] == 0 {
            info.features = u16::from_le_bytes([r[2], r[3]]);
        }
        if info.command_set != 0 && let Ok(misc) = self.kc_exchange(&[0xA7, 1], true) {
            let version = u16::from_le_bytes([misc[3], misc[4]]);
            if matches!(version, 1 | 2) {
                let flags = misc[5];
                if flags & (1 << 5) != 0 {
                    match self.kc_exchange(&[0xA7, 0x0D], true) {
                        Ok(r) if r[3] < 7 && r[4] & (1 << r[3]) != 0 => {
                            info.report_rate = Some(r[3]); info.report_rates = r[4] & 0x7F;
                        }
                        _ => info.warnings.push("Polling rate could not be read.".into()),
                    }
                }
                if flags & (1 << 7) != 0 {
                    match self.kc_exchange(&[0xA7, 0x12], true) {
                        Ok(r) => { info.nkro = Some(r[3] & 1 != 0); info.nkro_writable = r[3] & 2 != 0; }
                        _ => info.warnings.push("NKRO could not be read.".into()),
                    }
                }
                if flags & (1 << 2) != 0 {
                    match self.kc_exchange(&[0xA7, 5], true) {
                        Ok(r) if r[3] == 0 => info.debounce = Some((r[4], r[5])),
                        _ => info.warnings.push("Debounce could not be read.".into()),
                    }
                }
                if flags & (1 << 4) != 0 {
                    match self.kc_exchange(&[0xA7, 0x0B], true) {
                        Ok(r) => info.sleep = Some((u16::from_le_bytes([r[3], r[4]]), u16::from_le_bytes([r[5], r[6]]))),
                        _ => info.warnings.push("Wireless sleep settings could not be read.".into()),
                    }
                }
                if flags & (1 << 3) != 0 {
                    match self.keychron_load_snap_click() {
                        Ok(pairs) => info.snap_click = pairs,
                        Err(e) => info.warnings.push(e.to_string()),
                    }
                }
            } else {
                info.warnings.push(format!("Unsupported device-settings protocol {version}."));
            }
        }
        if info.has(feat::ANALOG_MATRIX) {
            match self.kc_exchange(&[0xA9, 0x10], false) {
                Ok(r) if r[3] > 0 && r[3] <= 16 && r[2] < r[3] => {
                    info.he_profile = Some(r[2]); info.he_profiles = r[3];
                    let caps = HeCapabilities { profile_size: u16::from_le_bytes([r[4], r[5]]), dks_slots: r[6], socd_slots: r[7] };
                    if caps.profile_size != 0 {
                        match self.kc_exchange(&[0xA9, 1], false) {
                            Ok(version) if version[2] == 4 => {
                                match self.read_he_profile(r[2], caps) {
                                    Ok(data) => { info.he_caps = Some(caps); info.he_data = Some(data); }
                                    Err(e) => info.warnings.push(e.to_string()),
                                }
                                if let Ok(mode) = self.kc_exchange(&[0xA9, 0x22], true) && mode[3] <= 3 {
                                    info.controller_mode = Some(mode[3]);
                                }
                                if let Ok(curve) = self.kc_exchange(&[0xA9, 0x20], false) {
                                    info.controller_curve = Some(std::array::from_fn(|i| [curve[2 + i * 2], curve[3 + i * 2]]));
                                }
                            }
                            _ => info.warnings.push("Advanced HE profile format is unsupported.".into()),
                        }
                    }
                    if let Ok(state) = self.kc_exchange(&[0xA9, 0x41], false) {
                        info.calibrating = matches!(state[3], 2 | 3);
                    }
                }
                _ => info.warnings.push("Hall-effect profiles could not be read.".into()),
            }
        }
        if info.has(feat::KEYCHRON_RGB) {
            match self.keychron_load_rgb() {
                Ok(rgb) => info.rgb = Some(rgb),
                Err(e) => info.warnings.push(e.to_string()),
            }
        }
        Some(info)
    }
    fn kc_info(&self) -> Result<&KeychronInfo> {
        self.ex.keychron.as_ref().ok_or_else(|| invalid("device does not expose the supported Keychron protocol"))
    }
    pub fn keychron_set_report_rate(&mut self, div: u8) -> Result<()> {
        if div >= 7 || self.kc_info()?.report_rates & (1 << div) == 0 { return Err(invalid("unsupported polling rate")); }
        self.kc_exchange(&[0xA7, 0x0E, div], true)?;
        self.ex.keychron.as_mut().unwrap().report_rate = Some(div);
        Ok(())
    }
    pub fn keychron_set_nkro(&mut self, on: bool) -> Result<()> {
        if !self.kc_info()?.nkro_writable { return Err(invalid("NKRO is managed by firmware")); }
        self.kc_exchange(&[0xA7, 0x13, u8::from(on)], true)?;
        self.ex.keychron.as_mut().unwrap().nkro = Some(on);
        if let Some(value) = self.ex.settings.get_mut(&21) { *value = (*value & !(1 << 7)) | (u32::from(on) << 7); }
        Ok(())
    }
    pub fn keychron_set_debounce(&mut self, mode: u8, ms: u8) -> Result<()> {
        if self.kc_info()?.debounce.is_none_or(|(m, _)| m != mode) { return Err(invalid("unsupported debounce mode")); }
        self.kc_exchange(&[0xA7, 6, mode, ms], true)?;
        self.ex.keychron.as_mut().unwrap().debounce = Some((mode, ms));
        Ok(())
    }
    pub fn keychron_set_lpm(&mut self, backlit_s: u16, idle_s: u16) -> Result<()> {
        if self.kc_info()?.sleep.is_none() || backlit_s < 5 || idle_s < 60 { return Err(invalid("unsupported sleep setting")); }
        let [bl, bh] = backlit_s.to_le_bytes();
        let [il, ih] = idle_s.to_le_bytes();
        self.kc_exchange(&[0xA7, 0x0C, bl, bh, il, ih], true)?;
        self.ex.keychron.as_mut().unwrap().sleep = Some((backlit_s, idle_s));
        Ok(())
    }
    fn keychron_load_snap_click(&mut self) -> Result<Vec<SnapPair>> {
        let count = usize::from(self.kc_exchange(&[0xA7, 7], true)?[3]);
        let mut pairs = Vec::with_capacity(count);
        for start in (0..count).step_by(9) {
            let n = (count - start).min(9);
            let r = self.kc_exchange(&[0xA7, 8, start as u8, n as u8], true)?;
            for pair in r[3..3 + n * 3].chunks_exact(3) {
                if pair[0] >= SNAP_MODES.len() as u8 { return Err(invalid("unknown Snap Click mode")); }
                pairs.push(SnapPair { mode: pair[0], keys: [pair[1], pair[2]] });
            }
        }
        Ok(pairs)
    }
    pub fn keychron_set_snap_click(&mut self, slot: u8, pair: SnapPair) -> Result<()> {
        if slot as usize >= self.kc_info()?.snap_click.len() || pair.mode >= SNAP_MODES.len() as u8
            || (pair.mode != 0 && (pair.keys.contains(&0) || pair.keys[0] == pair.keys[1])) {
            return Err(invalid("Snap Click needs a valid slot, priority and two different basic keys"));
        }
        self.kc_exchange(&[0xA7, 9, slot, 1, pair.mode, pair.keys[0], pair.keys[1]], true)?;
        let kc = self.ex.keychron.as_mut().unwrap();
        kc.snap_click[slot as usize] = pair;
        kc.snap_dirty = true;
        Ok(())
    }
    pub fn keychron_save_snap_click(&mut self) -> Result<()> {
        if self.kc_info()?.snap_click.is_empty() { return Err(invalid("Snap Click unavailable")); }
        self.kc_exchange(&[0xA7, 10], true)?;
        self.ex.keychron.as_mut().unwrap().snap_dirty = false;
        Ok(())
    }
    pub fn keychron_select_he_profile(&mut self, profile: u8) -> Result<()> {
        if profile >= self.kc_info()?.he_profiles { return Err(invalid("invalid HE profile")); }
        if self.kc_info()?.he_dirty { return Err(invalid("save the current HE profile before switching")); }
        let data = match self.kc_info()?.he_caps {
            Some(caps) => Some(self.read_he_profile(profile, caps)?),
            None => None,
        };
        self.kc_exchange(&[0xA9, 0x11, profile], true)?;
        let kc = self.ex.keychron.as_mut().unwrap();
        kc.he_profile = Some(profile);
        kc.he_data = data;
        Ok(())
    }
    pub fn keychron_set_he_travel(&mut self, act: u8, rt: u8, rapid: bool) -> Result<()> {
        self.keychron_set_he_keys(&[], act, rt, rt, rapid)
    }
    pub fn keychron_set_he_keys(&mut self, keys: &[(usize, usize)], act: u8, press: u8, release: u8, rapid: bool) -> Result<()> {
        let profile = self.kc_info()?.he_profile.ok_or_else(|| invalid("HE unavailable"))?;
        if act > 39 || press > 39 || release > 39 || (rapid && (press == 0 || release == 0)) {
            return Err(invalid("travel must be 0–3.9 mm, rapid-trigger sensitivity 0.1–3.9 mm"));
        }
        let mut msg = vec![0xA9, 0x14, profile, if rapid { 2 } else { 1 }, act, press, release, u8::from(keys.is_empty())];
        if !keys.is_empty() {
            if self.rows > 8 || self.cols > 24 { return Err(invalid("matrix exceeds HE selection packet limits")); }
            msg.resize(8 + self.rows * 3, 0);
            for &(row, col) in keys {
                if row >= self.rows || col >= self.cols { return Err(invalid("key outside matrix")); }
                msg[8 + row * 3 + col / 8] |= 1 << (col % 8);
            }
        }
        self.kc_exchange(&msg, true)?;
        let kc = self.ex.keychron.as_mut().unwrap();
        kc.he_dirty = true;
        if let Some(data) = &mut kc.he_data {
            let update = |k: &mut HeKey| {
                k.mode = if rapid { 2 } else { 1 }; k.actuation = act; k.press = press; k.release = release;
            };
            if keys.is_empty() { update(&mut data.global); }
            else { for &(row, col) in keys { update(&mut data.keys[row * self.cols + col]); } }
        }
        Ok(())
    }
    pub fn keychron_save_he(&mut self) -> Result<()> {
        let profile = self.kc_info()?.he_profile.ok_or_else(|| invalid("HE unavailable"))?;
        self.kc_exchange(&[0xA9, 0x1F, profile], true)?;
        self.ex.keychron.as_mut().unwrap().he_dirty = false;
        Ok(())
    }
    pub fn keychron_calibrate_he(&mut self) -> Result<()> {
        if self.kc_info()?.he_profile.is_none() { return Err(invalid("HE unavailable")); }
        self.kc_exchange(&[0xA9, 0x40, 2], true)?;
        self.ex.keychron.as_mut().unwrap().calibrating = true;
        Ok(())
    }
    pub fn keychron_finish_calibration(&mut self) -> Result<()> {
        if !self.kc_info()?.calibrating { return Err(invalid("calibration has not started")); }
        self.kc_exchange(&[0xA9, 0x40, 4], true)?;
        self.ex.keychron.as_mut().unwrap().calibrating = false;
        Ok(())
    }
    fn keychron_load_rgb(&mut self) -> Result<KeychronRgb> {
        let r = self.kc_exchange(&[0xA8, 1], true)?;
        if u16::from_le_bytes([r[3], r[4]]) != 1 { return Err(invalid("unsupported per-key RGB protocol")); }
        if self.rows > 255 || self.cols > 24 { return Err(invalid("matrix exceeds RGB mapping packet limits")); }
        let count = usize::from(self.kc_exchange(&[0xA8, 5], true)?[3]);
        if count == 0 { return Err(invalid("firmware reported no RGB LEDs")); }
        let kind = self.kc_exchange(&[0xA8, 7], true)?[3];
        let mut rgb = KeychronRgb { kind, colors: Vec::with_capacity(count), leds: Vec::with_capacity(self.rows * self.cols), dirty: false };
        for row in 0..self.rows {
            let r = self.kc_exchange(&[0xA8, 6, row as u8, 0xFF, 0xFF, 0xFF], true)?;
            rgb.leds.extend(r[3..3 + self.cols].iter().map(|&led| (usize::from(led) < count).then_some(led)));
        }
        for start in (0..count).step_by(9) {
            let n = (count - start).min(9);
            let r = self.kc_exchange(&[0xA8, 9, start as u8, n as u8], true)?;
            rgb.colors.extend(r[3..3 + n * 3].chunks_exact(3).map(|p| [p[0], p[1], p[2]]));
        }
        Ok(rgb)
    }
    pub fn keychron_set_per_key_rgb_type(&mut self, kind: u8) -> Result<()> {
        if self.kc_info()?.rgb.is_none() || kind >= 5 { return Err(invalid("unsupported per-key effect")); }
        self.kc_exchange(&[0xA8, 8, kind], true)?;
        let rgb = self.ex.keychron.as_mut().unwrap().rgb.as_mut().unwrap();
        rgb.kind = kind; rgb.dirty = true;
        Ok(())
    }
    pub fn keychron_set_rgb(&mut self, led: u8, hsv: [u8; 3]) -> Result<()> {
        let count = self.kc_info()?.rgb.as_ref().ok_or_else(|| invalid("per-key RGB unavailable"))?.colors.len();
        if usize::from(led) >= count { return Err(invalid("LED outside range")); }
        self.kc_exchange(&[0xA8, 10, led, 1, hsv[0], hsv[1], hsv[2]], true)?;
        let rgb = self.ex.keychron.as_mut().unwrap().rgb.as_mut().unwrap();
        rgb.colors[usize::from(led)] = hsv; rgb.dirty = true;
        Ok(())
    }
    pub fn keychron_save_rgb(&mut self) -> Result<()> {
        if self.kc_info()?.rgb.is_none() { return Err(invalid("per-key RGB unavailable")); }
        self.kc_exchange(&[0xA8, 2], true)?;
        if self.ex.via_rgb_matrix.is_some() { self.keychron_save_matrix()?; }
        self.ex.keychron.as_mut().unwrap().rgb.as_mut().unwrap().dirty = false;
        Ok(())
    }
    fn kc_matrix_exchange(&mut self, msg: &[u8]) -> Result<[u8; MSG_LEN]> {
        let r = self.kc_exchange(msg, false)?;
        if msg.len() >= 3 && r[2] != msg[2] { return Err(invalid("unexpected RGB matrix value")); }
        Ok(r)
    }
    pub(crate) fn load_via_rgb_matrix(&mut self) -> Result<()> {
        let effects = matrix_effects(&self.definition["menus"]).ok_or_else(|| invalid("RGB matrix is not declared in the definition"))?;
        self.ex.via_rgb_matrix = Some(self.keychron_load_matrix(effects)?);
        Ok(())
    }
    fn keychron_load_matrix(&mut self, effects: Vec<(u8, String)>) -> Result<MatrixLighting> {
        let brightness = self.kc_matrix_exchange(&[8, 3, 1])?[3];
        let effect = self.kc_matrix_exchange(&[8, 3, 2])?[3];
        let speed = self.kc_matrix_exchange(&[8, 3, 3])?[3];
        let color = self.kc_matrix_exchange(&[8, 3, 4])?;
        Ok(MatrixLighting { effects, brightness, effect, speed, color: [color[3], color[4]] })
    }
    pub fn keychron_set_matrix(&mut self, id: u8, value: &[u8]) -> Result<()> {
        let matrix = self.ex.via_rgb_matrix.as_ref().ok_or_else(|| invalid("RGB matrix unavailable"))?;
        if !(1..=4).contains(&id) || value.len() != if id == 4 { 2 } else { 1 } {
            return Err(invalid("invalid RGB matrix value"));
        }
        if id == 2 && !matrix.effects.iter().any(|(n, _)| *n == value[0]) { return Err(invalid("effect absent from this board's definition")); }
        let mut msg = vec![7, 3, id];
        msg.extend(value);
        self.kc_matrix_exchange(&msg)?;
        let matrix = self.ex.via_rgb_matrix.as_mut().unwrap();
        match id { 1 => matrix.brightness = value[0], 2 => matrix.effect = value[0], 3 => matrix.speed = value[0], _ => matrix.color.copy_from_slice(value) }
        Ok(())
    }
    pub fn keychron_save_matrix(&mut self) -> Result<()> {
        if self.ex.via_rgb_matrix.is_none() { return Err(invalid("RGB matrix unavailable")); }
        self.kc_matrix_exchange(&[9, 3])?;
        Ok(())
    }
}
