pub const ROWS: &[&[(u16, f32, &str)]] = &[
    &[(0x35, 1.0, "`"), (0x1E, 1.0, "1"), (0x1F, 1.0, "2"), (0x20, 1.0, "3"), (0x21, 1.0, "4"), (0x22, 1.0, "5"), (0x23, 1.0, "6"), (0x24, 1.0, "7"), (0x25, 1.0, "8"), (0x26, 1.0, "9"), (0x27, 1.0, "0"), (0x2D, 1.0, "-"), (0x2E, 1.0, "="), (0x2A, 2.0, "Back")],
    &[(0x2B, 1.5, "Tab"), (0x14, 1.0, "Q"), (0x1A, 1.0, "W"), (0x08, 1.0, "E"), (0x15, 1.0, "R"), (0x17, 1.0, "T"), (0x1C, 1.0, "Y"), (0x18, 1.0, "U"), (0x0C, 1.0, "I"), (0x12, 1.0, "O"), (0x13, 1.0, "P"), (0x2F, 1.0, "["), (0x30, 1.0, "]"), (0x31, 1.5, "\\")],
    &[(0x39, 1.75, "Caps"), (0x04, 1.0, "A"), (0x16, 1.0, "S"), (0x07, 1.0, "D"), (0x09, 1.0, "F"), (0x0A, 1.0, "G"), (0x0B, 1.0, "H"), (0x0D, 1.0, "J"), (0x0E, 1.0, "K"), (0x0F, 1.0, "L"), (0x33, 1.0, ";"), (0x34, 1.0, "'"), (0x28, 2.25, "Enter")],
    &[(0xE1, 2.25, "Shift"), (0x1D, 1.0, "Z"), (0x1B, 1.0, "X"), (0x06, 1.0, "C"), (0x19, 1.0, "V"), (0x05, 1.0, "B"), (0x11, 1.0, "N"), (0x10, 1.0, "M"), (0x36, 1.0, ","), (0x37, 1.0, "."), (0x38, 1.0, "/"), (0xE5, 2.75, "Shift")],
    &[(0xE0, 1.25, "Ctrl"), (0xE3, 1.25, "GUI"), (0xE2, 1.25, "Alt"), (0x2C, 6.25, "Space"), (0xE6, 1.25, "Alt"), (0xE7, 1.25, "GUI"), (0x65, 1.25, "Menu"), (0xE4, 1.25, "Ctrl")],
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyboard_has_unique_codes_and_aligned_rows() {
        let mut codes = std::collections::HashSet::new();
        for row in ROWS {
            assert_eq!(row.iter().map(|key| key.1).sum::<f32>(), 15.0);
            for &(code, _, _) in *row {
                assert!(codes.insert(code));
                assert!(vial_core::keycodes::proto(6).keycodes.iter().any(|key| key.code == code && !key.masked));
            }
        }
        assert!((0x04..=0x1D).all(|code| codes.contains(&code)));
    }
}
