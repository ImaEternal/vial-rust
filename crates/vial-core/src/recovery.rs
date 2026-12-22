use crate::{DeviceInfo, Error, HidTransport, Profile, Result, Transport, be16, open_path_retry};
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone, Debug)]
pub struct Cell {
    pub row: u8,
    pub col: u8,
    pub code: u16,
}

pub fn protocol(api: &hidapi::HidApi, info: &DeviceInfo) -> Result<u16> {
    let mut dev = HidTransport(open_path_retry(api, &info.path)?);
    check_protocol(&mut dev)
}

fn check_protocol(dev: &mut impl Transport) -> Result<u16> {
    let r = dev.exchange(&[1])?;
    let version = be16(&r[1..3]);
    if r[0] != 1 || !(9..=12).contains(&version) {
        return Err(Error::Protocol { via: version as i32, vial: -1 });
    }
    Ok(version)
}

pub fn scan(api: &hidapi::HidApi, info: &DeviceInfo, cancel: &AtomicBool) -> Result<Vec<Cell>> {
    scan_transport(&mut HidTransport(open_path_retry(api, &info.path)?), cancel)
}

fn scan_transport(dev: &mut impl Transport, cancel: &AtomicBool) -> Result<Vec<Cell>> {
    check_protocol(dev)?;
    let mut cells = Vec::new();
    for row in 0..32 {
        for col in 0..32 {
            if cancel.load(Ordering::Relaxed) {
                return Err(Error::Definition("Recovery cancelled".into()));
            }
            let r = dev.exchange(&[4, 0, row, col])?;
            if r[..4] != [4, 0, row, col] {
                return Err(Error::Definition("This firmware does not support individual key reads".into()));
            }
            let code = be16(&r[4..6]);
            if code != 0 && code != 0xFFFF {
                cells.push(Cell { row, col, code });
            }
        }
    }
    if cells.is_empty() {
        return Err(Error::Definition("No assigned keys found on layer 0. Import a definition or use firmware with a readable keymap.".into()));
    }
    Ok(cells)
}

pub fn profile(info: &DeviceInfo, cells: &[Cell], positions: &[(f32, f32, f32)]) -> std::result::Result<Profile, String> {
    if cells.is_empty() || cells.len() != positions.len() {
        return Err("Each recovered key needs a position".into());
    }
    let rows = cells.iter().map(|c| c.row as usize + 1).max().unwrap();
    let cols = cells.iter().map(|c| c.col as usize + 1).max().unwrap();
    let mut keys = Vec::new();
    let mut previous_y = 0.0;
    for (i, (cell, &(x, y, w))) in cells.iter().zip(positions).enumerate() {
        if !x.is_finite() || !y.is_finite() || !w.is_finite() || x < 0.0 || y < 0.0 || w <= 0.0 {
            return Err("Invalid key position".into());
        }
        keys.push(serde_json::json!([{ "x": x, "y": y - previous_y - if i == 0 { 0.0 } else { 1.0 }, "w": w }, format!("{},{}", cell.row, cell.col)]));
        previous_y = y;
    }
    Profile::parse(&serde_json::json!({
        "name": format!("{} (recovered)", info.title), "vendorId": info.vendor_id, "productId": info.product_id,
        "matrix": { "rows": rows, "cols": cols }, "layouts": { "keymap": keys },
        "vialRecovery": { "directKeycodes": true, "scanLayer": 0, "scanLimit": 32 }
    }).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exported_definition_preserves_adjusted_positions_and_coordinates() {
        let info = DeviceInfo { path: std::ffi::CString::new("test").unwrap(), vendor_id: 1, product_id: 2, title: "Old VIA board".into(), is_vial: false, xap: false };
        let cells = [Cell { row: 2, col: 7, code: 4 }, Cell { row: 0, col: 1, code: 5 }];
        let p = profile(&info, &cells, &[(3.25, 1.5, 2.0), (0.0, 0.0, 1.0)]).unwrap();
        let keys = crate::kle::parse(&p.definition["layouts"]["keymap"], 3, 8).unwrap();
        assert_eq!((keys[0].x, keys[0].y, keys[0].w), (3.25, 1.5, 2.0));
        assert_eq!((keys[1].x, keys[1].y), (0.0, 0.0));
        assert_eq!(keys[0].target, crate::Target::Matrix(2, 7));
        assert_eq!(p.definition["vialRecovery"]["directKeycodes"], true);
        assert!(profile(&info, &cells, &[(f32::NAN, 0.0, 1.0), (0.0, 0.0, 1.0)]).is_err());
    }

    struct Board;
    impl Transport for Board {
        fn exchange(&mut self, msg: &[u8]) -> Result<[u8; 32]> {
            assert!(matches!(msg[0], 1 | 4), "recovery must never write");
            let mut out = [0; 32];
            out[..msg.len()].copy_from_slice(msg);
            if msg[0] == 1 { out[2] = 12; }
            if msg == [4, 0, 2, 7] { out[5] = 4; }
            Ok(out)
        }
    }
    #[test]
    fn scan_reads_coordinates_without_writes_or_stride_assumptions() {
        let cells = scan_transport(&mut Board, &AtomicBool::new(false)).unwrap();
        assert_eq!((cells[0].row, cells[0].col, cells[0].code), (2, 7, 4));
        assert_eq!(cells.len(), 1);
        assert!(scan_transport(&mut Board, &AtomicBool::new(true)).is_err());
    }
}
