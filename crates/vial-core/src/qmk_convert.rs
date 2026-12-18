use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::{Error, Profile, Result};

fn f32_field(v: &Value, key: &str, default: f32) -> f32 {
    v[key].as_f64().map(|n| n as f32).unwrap_or(default)
}

fn round4(v: f32) -> f64 {
    ((v as f64) * 10000.0).round() / 10000.0
}

fn qmk_layout_to_kle(keys: &[Value]) -> (Vec<Value>, usize, usize, Vec<(usize, usize)>) {
    let mut items: Vec<(f32, f32, f32, f32, usize, usize)> = Vec::new();
    let (mut max_r, mut max_c) = (0usize, 0usize);
    for k in keys {
        let Some(m) = k["matrix"].as_array() else { continue };
        let (Some(r), Some(c)) = (m.first().and_then(Value::as_u64), m.get(1).and_then(Value::as_u64)) else { continue };
        let (r, c) = (r as usize, c as usize);
        max_r = max_r.max(r);
        max_c = max_c.max(c);
        items.push((f32_field(k, "x", 0.0), f32_field(k, "y", 0.0), f32_field(k, "w", 1.0), f32_field(k, "h", 1.0), r, c));
    }
    items.sort_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.total_cmp(&b.0)));

    let mut rows: Vec<Vec<(f32, f32, f32, f32, usize, usize)>> = Vec::new();
    for item in items {
        if let Some(last) = rows.last_mut() && (item.1 - last[0].1).abs() < 0.05 {
            last.push(item);
        } else {
            rows.push(vec![item]);
        }
    }

    let mut kle_rows: Vec<Value> = Vec::new();
    let mut coords: Vec<(usize, usize)> = Vec::new();
    let mut cur_y = 0.0f32;
    for row in rows {
        let row_y = row[0].1;
        let mut kle_row: Vec<Value> = Vec::new();
        let mut cur_x = 0.0f32;
        let dy = row_y - cur_y;
        cur_y = row_y;
        for (i, (kx, _, kw, kh, r, c)) in row.into_iter().enumerate() {
            let mut props = serde_json::Map::new();
            if i == 0 && dy.abs() > 0.001 {
                props.insert("y".into(), json!(round4(dy)));
            }
            let dx = kx - cur_x;
            if dx.abs() > 0.001 {
                props.insert("x".into(), json!(round4(dx)));
            }
            if (kw - 1.0).abs() > 0.001 {
                props.insert("w".into(), json!(round4(kw)));
            }
            if (kh - 1.0).abs() > 0.001 {
                props.insert("h".into(), json!(round4(kh)));
            }
            if !props.is_empty() {
                kle_row.push(Value::Object(props));
            }
            kle_row.push(Value::String(format!("{r},{c}")));
            coords.push((r, c));
            cur_x = kx + kw;
        }
        cur_y += 1.0;
        kle_rows.push(Value::Array(kle_row));
    }
    (kle_rows, max_r + 1, max_c + 1, coords)
}

fn uid_bytes(seed: &str) -> [u8; 8] {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in seed.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x100000001b3);
    }
    h.to_le_bytes()
}

pub fn convert_qmk_dir(dir: &Path) -> Result<PathBuf> {
    let kb_path = ["keyboard.json", "info.json"]
        .into_iter()
        .map(|f| dir.join(f))
        .find(|p| p.is_file())
        .ok_or_else(|| Error::Definition("keyboard.json or info.json not found".into()))?;
    let text = std::fs::read_to_string(&kb_path).map_err(|e| Error::Definition(e.to_string()))?;
    let info: Value = serde_json::from_str(&text).map_err(|e| Error::Definition(e.to_string()))?;

    let name = info["keyboard_name"]
        .as_str()
        .or_else(|| info["name"].as_str())
        .or_else(|| dir.file_name().and_then(|n| n.to_str()))
        .unwrap_or("Keyboard");
    let vid = info["usb"]["vid"].as_str().or_else(|| info["vendorId"].as_str()).unwrap_or("0xFEED");
    let pid = info["usb"]["pid"].as_str().or_else(|| info["productId"].as_str()).unwrap_or("0x0000");

    let layouts = info["layouts"].as_object().ok_or_else(|| Error::Definition("layouts missing".into()))?;
    let (layout_name, layout_obj) = layouts
        .get_key_value("LAYOUT")
        .or_else(|| layouts.iter().next())
        .ok_or_else(|| Error::Definition("no layout entries".into()))?;
    let layout_keys = layout_obj["layout"].as_array().ok_or_else(|| Error::Definition("layout array missing".into()))?;
    let (kle_rows, inf_rows, inf_cols, coords) = qmk_layout_to_kle(layout_keys);

    let rows = info["matrix_pins"]["rows"].as_array().map(Vec::len).or_else(|| info["matrix"]["rows"].as_u64().map(|n| n as usize)).unwrap_or(inf_rows).max(inf_rows);
    let cols = info["matrix_pins"]["cols"].as_array().map(Vec::len).or_else(|| info["matrix"]["cols"].as_u64().map(|n| n as usize)).unwrap_or(inf_cols).max(inf_cols);

    let has_rgb_matrix = info["features"]["rgb_matrix"].as_bool() == Some(true) || info["rgb_matrix"]["driver"].is_string();
    let has_rgblight = info["features"]["rgblight"].as_bool() == Some(true) || info["rgblight"].is_object();
    let has_backlight = info["features"]["backlight"].as_bool() == Some(true);

    let mut vial = json!({
        "name": name,
        "vendorId": vid,
        "productId": pid,
        "matrix": { "rows": rows, "cols": cols },
        "layouts": { "keymap": kle_rows }
    });
    if has_rgb_matrix {
        vial["lighting"] = json!("vialrgb");
    } else if has_rgblight {
        vial["lighting"] = json!("qmk_rgblight");
    } else if has_backlight {
        vial["lighting"] = json!("qmk_backlight");
    }

    let vial_json = serde_json::to_string_pretty(&vial).map_err(|e| Error::Definition(e.to_string()))?;
    Profile::parse(&vial_json).map_err(Error::Definition)?;

    let out_dir = dir.join("keymaps").join("vial");
    std::fs::create_dir_all(&out_dir).map_err(|e| Error::Definition(e.to_string()))?;
    std::fs::write(out_dir.join("vial.json"), format!("{vial_json}\n")).map_err(|e| Error::Definition(e.to_string()))?;

    let uid = uid_bytes(&format!("{name}:{vid}:{pid}"));
    let uid_fmt: Vec<String> = uid.iter().map(|b| format!("0x{b:02X}")).collect();
    let (r0, c0) = coords.first().copied().unwrap_or((0, 0));
    let (r1, c1) = coords.last().copied().unwrap_or((0, 0));
    let config_h = format!(
        "#pragma once\n\n#define VIAL_KEYBOARD_UID {{{}}}\n#define VIAL_UNLOCK_COMBO_ROWS {{ {r0}, {r1} }}\n#define VIAL_UNLOCK_COMBO_COLS {{ {c0}, {c1} }}\n",
        uid_fmt.join(", ")
    );
    std::fs::write(out_dir.join("config.h"), config_h).map_err(|e| Error::Definition(e.to_string()))?;

    let mut rules = String::from("VIA_ENABLE = yes\nVIAL_ENABLE = yes\n");
    if has_rgb_matrix {
        rules.push_str("VIALRGB_ENABLE = yes\n");
    }
    std::fs::write(out_dir.join("rules.mk"), rules).map_err(|e| Error::Definition(e.to_string()))?;

    let existing_keymap = ["via", "default"].into_iter().map(|k| dir.join("keymaps").join(k).join("keymap.c")).find(|p| p.is_file());
    if let Some(src) = existing_keymap {
        std::fs::copy(src, out_dir.join("keymap.c")).map_err(|e| Error::Definition(e.to_string()))?;
    } else {
        let kc_list = vec!["KC_NO"; coords.len().max(1)].join(", ");
        let keymap_c = format!(
            "#include QMK_KEYBOARD_H\n\nconst uint16_t PROGMEM keymaps[][MATRIX_ROWS][MATRIX_COLS] = {{\n    [0] = {layout_name}({kc_list})\n}};\n"
        );
        std::fs::write(out_dir.join("keymap.c"), keymap_c).map_err(|e| Error::Definition(e.to_string()))?;
    }

    let kb_slug = dir.file_name().and_then(|n| n.to_str()).unwrap_or("keyboard");
    let readme = format!(
        "# {name} (Vial)\n\nGenerated Vial keymap folder.\n\n## Build\n\n```sh\nqmk compile -kb {kb_slug} -km vial\n```\n"
    );
    std::fs::write(out_dir.join("README.md"), readme).map_err(|e| Error::Definition(e.to_string()))?;
    Ok(out_dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_keyboard_json_to_vial_folder() {
        let tmp = std::env::temp_dir().join(format!("vial_qmk_conv_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let kb = json!({
            "keyboard_name": "TestBoard",
            "usb": { "vid": "0xFEED", "pid": "0x1234" },
            "features": { "rgb_matrix": true },
            "layouts": {
                "LAYOUT": {
                    "layout": [
                        { "matrix": [0, 0], "x": 0, "y": 0 },
                        { "matrix": [0, 1], "x": 1, "y": 0, "w": 1.5 },
                        { "matrix": [1, 0], "x": 0, "y": 1 }
                    ]
                }
            }
        });
        std::fs::write(tmp.join("keyboard.json"), serde_json::to_string(&kb).unwrap()).unwrap();
        let out = convert_qmk_dir(&tmp).unwrap();
        assert!(out.join("vial.json").is_file());
        assert!(out.join("config.h").is_file());
        assert!(out.join("rules.mk").is_file());
        assert!(out.join("keymap.c").is_file());
        assert!(out.join("README.md").is_file());
        let p = Profile::parse(&std::fs::read_to_string(out.join("vial.json")).unwrap()).unwrap();
        assert_eq!((p.vendor_id, p.product_id), (0xFEED, 0x1234));
        assert!(std::fs::read_to_string(out.join("rules.mk")).unwrap().contains("VIALRGB_ENABLE = yes"));
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
