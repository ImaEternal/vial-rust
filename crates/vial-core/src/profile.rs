
use serde_json::Value;

include!(concat!(env!("OUT_DIR"), "/profiles.rs"));

#[derive(Debug, Clone)]
pub struct Profile {
    pub vendor_id: u16,
    pub product_id: u16,
    pub definition: Value,
}

fn id(v: &Value) -> Option<u16> {
    match v {
        Value::Number(n) => n.as_u64().and_then(|n| u16::try_from(n).ok()),
        Value::String(s) => u16::from_str_radix(s.trim().trim_start_matches("0x").trim_start_matches("0X"), 16).ok(),
        _ => None,
    }
}

impl Profile {
    pub fn parse(text: &str) -> Result<Self, String> {
        let definition: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let vendor_id = id(&definition["vendorId"]).ok_or("vendorId missing")?;
        let product_id = id(&definition["productId"]).ok_or("productId missing")?;
        if !definition["matrix"]["rows"].is_u64() || !definition["matrix"]["cols"].is_u64() || !definition["layouts"]["keymap"].is_array() {
            return Err("matrix or layouts.keymap missing".into());
        }
        let rows = definition["matrix"]["rows"].as_u64().unwrap();
        let cols = definition["matrix"]["cols"].as_u64().unwrap();
        if rows == 0 || cols == 0 || rows > 64 || cols > 64 || rows * cols > 4096 {
            return Err("Matrix dimensions must be between 1 and 64".into());
        }
        crate::kle::parse(&definition["layouts"]["keymap"], rows as usize, cols as usize)?;
        Ok(Self { vendor_id, product_id, definition })
    }
}

pub fn builtin_profiles() -> Vec<Profile> {
    BUILTIN.iter().filter_map(|t| Profile::parse(t).ok()).collect()
}
