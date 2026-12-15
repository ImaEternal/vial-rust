
pub struct KeyBox {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub label: String,
}

fn escape(s: &str) -> String {
    s.chars().map(|c| if c.is_ascii() && !c.is_control() { c } else { '?' }).flat_map(|c| if matches!(c, '(' | ')' | '\\') { vec!['\\', c] } else { vec![c] }).collect()
}

pub fn keymap(title: &str, layers: &[Vec<KeyBox>]) -> Vec<u8> {
    const W: f32 = 842.0;
    const H: f32 = 595.0;
    const M: f32 = 40.0;
    let mut objs: Vec<String> = vec![String::new(); 3 + layers.len() * 2];
    objs[0] = "<< /Type /Catalog /Pages 2 0 R >>".into();
    let kids: String = (0..layers.len()).map(|i| format!("{} 0 R ", 5 + i * 2)).collect();
    objs[1] = format!("<< /Type /Pages /Kids [{kids}] /Count {} >>", layers.len());
    objs[2] = "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".into();
    for (n, keys) in layers.iter().enumerate() {
        let (mut x1, mut y1) = (0.1f32, 0.1f32);
        for k in keys {
            x1 = x1.max(k.x + k.w);
            y1 = y1.max(k.y + k.h);
        }
        let unit = ((W - 2.0 * M) / x1).min((H - 2.0 * M - 20.0) / y1);
        let mut c = format!("BT /F1 14 Tf {M} {} Td ({}) Tj ET\n0.5 w\n", H - M + 8.0, escape(&format!("{title} - layer {n}")));
        for k in keys {
            let (x, y, w, h) = (M + k.x * unit, H - M - 20.0 - (k.y + k.h) * unit, k.w * unit, k.h * unit);
            c += &format!("{x:.2} {y:.2} {w:.2} {h:.2} re S\n");
            let label: String = k.label.chars().take(((w / 4.5) as usize).max(3)).collect();
            if !label.is_empty() {
                c += &format!("BT /F1 8 Tf {:.2} {:.2} Td ({}) Tj ET\n", x + 3.0, y + h / 2.0 - 3.0, escape(&label));
            }
        }
        objs[3 + n * 2] = format!("<< /Length {} >>\nstream\n{c}endstream", c.len());
        objs[4 + n * 2] = format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {W} {H}] /Contents {} 0 R /Resources << /Font << /F1 3 0 R >> >> >>", 4 + n * 2);
    }

    let mut out = b"%PDF-1.4\n".to_vec();
    let mut offsets = Vec::new();
    for (i, o) in objs.iter().enumerate() {
        offsets.push(out.len());
        out.extend(format!("{} 0 obj\n{o}\nendobj\n", i + 1).bytes());
    }
    let xref = out.len();
    out.extend(format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1).bytes());
    for o in offsets {
        out.extend(format!("{o:010} 00000 n \n").bytes());
    }
    out.extend(format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", objs.len() + 1).bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_a_page_per_layer() {
        let k = |l: &str| vec![KeyBox { x: 0.0, y: 0.0, w: 1.0, h: 1.0, label: l.into() }];
        let pdf = keymap("Demo (65%)", &[k("A"), k("B)")]);
        let s = String::from_utf8(pdf).unwrap();
        assert!(s.starts_with("%PDF-1.4") && s.trim_end().ends_with("%%EOF"));
        assert_eq!(s.matches("/Type /Page ").count(), 2);
        assert!(s.contains("(B\\))"));
    }
}
