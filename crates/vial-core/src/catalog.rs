use crate::Profile;
use std::sync::OnceLock;

#[derive(Clone, Debug)]
pub struct Entry {
    pub vendor_id: u16,
    pub product_id: u16,
    pub name: String,
    pub path: String,
    offset: usize,
    length: usize,
}

pub fn entries() -> &'static [Entry] {
    static ENTRIES: OnceLock<Vec<Entry>> = OnceLock::new();
    ENTRIES.get_or_init(|| {
        let data: serde_json::Value = serde_json::from_str(include_str!("../data/via_catalog.json")).expect("bundled VIA index");
        data["entries"].as_array().unwrap().iter().map(|v| Entry {
            vendor_id: v[0].as_u64().unwrap() as u16,
            product_id: v[1].as_u64().unwrap() as u16,
            name: v[2].as_str().unwrap().into(),
            path: v[3].as_str().unwrap().into(),
            offset: v[4].as_u64().unwrap() as usize,
            length: v[5].as_u64().unwrap() as usize,
        }).collect()
    })
}

impl Entry {
    pub fn profile(&self) -> Result<Profile, String> {
        let bytes = include_bytes!("../data/via_catalog.bin");
        let packed = bytes.get(self.offset..self.offset + self.length).ok_or("Invalid catalogue entry")?;
        let json = miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(packed, 2 * 1024 * 1024).map_err(|_| "Invalid catalogue data")?;
        Profile::parse(std::str::from_utf8(&json).map_err(|_| "Invalid catalogue text")?)
    }
}

pub fn matching(vid: u16, pid: u16) -> Vec<Profile> {
    entries().iter().filter(|e| (e.vendor_id, e.product_id) == (vid, pid)).filter_map(|e| e.profile().ok()).collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn catalogue_profiles_are_valid_and_match_the_index() {
        assert!(super::entries().len() > 2000);
        for entry in super::entries() {
            let p = entry.profile().unwrap_or_else(|e| panic!("{}: {e}", entry.path));
            assert_eq!((p.vendor_id, p.product_id), (entry.vendor_id, entry.product_id));
        }
    }
}
