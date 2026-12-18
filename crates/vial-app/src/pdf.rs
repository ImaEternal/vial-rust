
pub struct KeyBox {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub poly: Vec<(f32, f32)>,
    pub label: String,
}

fn escape(s: &str) -> String {
    s.chars().map(|c| if c.is_ascii() && !c.is_control() { c } else { '?' }).flat_map(|c| if matches!(c, '(' | ')' | '\\') { vec!['\\', c] } else { vec![c] }).collect()
}

pub fn keymap_pages(pages: &[(String, Vec<KeyBox>)]) -> Vec<u8> {
    const W: f32 = 842.0;
    const H: f32 = 595.0;
    const M: f32 = 40.0;
    let mut objs: Vec<String> = vec![String::new(); 3 + pages.len() * 2];
    objs[0] = "<< /Type /Catalog /Pages 2 0 R >>".into();
    let kids: String = (0..pages.len()).map(|i| format!("{} 0 R ", 5 + i * 2)).collect();
    objs[1] = format!("<< /Type /Pages /Kids [{kids}] /Count {} >>", pages.len());
    objs[2] = "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".into();
    for (n, (heading, keys)) in pages.iter().enumerate() {
        let (mut x1, mut y1) = (0.1f32, 0.1f32);
        for k in keys {
            x1 = x1.max(k.x + k.w);
            y1 = y1.max(k.y + k.h);
            for (px, py) in &k.poly {
                x1 = x1.max(*px);
                y1 = y1.max(*py);
            }
        }
        let unit = ((W - 2.0 * M) / x1).min((H - 2.0 * M - 20.0) / y1);
        let mut c = format!("BT /F1 14 Tf {M} {} Td ({}) Tj ET\n0.5 w\n", H - M + 8.0, escape(heading));
        for k in keys {
            let (x, y, w, h) = (M + k.x * unit, H - M - 20.0 - (k.y + k.h) * unit, k.w * unit, k.h * unit);
            if k.poly.len() >= 3 {
                for (i, (px, py)) in k.poly.iter().enumerate() {
                    let sx = M + px * unit;
                    let sy = H - M - 20.0 - py * unit;
                    c += &format!("{sx:.2} {sy:.2} {} ", if i == 0 { "m" } else { "l" });
                }
                c += "h S\n";
            } else {
                c += &format!("{x:.2} {y:.2} {w:.2} {h:.2} re S\n");
            }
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

pub fn keymap_svg(title: &str, keys: &[KeyBox]) -> String {
    const U: f32 = 54.0;
    const M: f32 = 24.0;
    let (mut max_x, mut max_y) = (1.0f32, 1.0f32);
    for k in keys {
        max_x = max_x.max(k.x + k.w);
        max_y = max_y.max(k.y + k.h);
        for (px, py) in &k.poly {
            max_x = max_x.max(*px);
            max_y = max_y.max(*py);
        }
    }
    let w = max_x * U + M * 2.0;
    let h = max_y * U + M * 2.0 + 24.0;
    let esc = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    let mut s = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w:.1} {h:.1}\" width=\"{w:.0}\" height=\"{h:.0}\">\n<rect width=\"100%\" height=\"100%\" fill=\"#111216\"/>\n<text x=\"{M}\" y=\"26\" fill=\"#f4f4f6\" font-family=\"sans-serif\" font-size=\"15\" font-weight=\"600\">{}</text>\n", esc(title));
    for k in keys {
        let top = M + 24.0;
        if k.poly.len() >= 3 {
            let pts: Vec<String> = k.poly.iter().map(|(px, py)| format!("{:.1},{:.1}", M + px * U, top + py * U)).collect();
            s += &format!("<polygon points=\"{}\" fill=\"#1c1e24\" stroke=\"#3a3d48\" stroke-width=\"1.2\"/>\n", pts.join(" "));
        } else {
            s += &format!("<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"5\" fill=\"#1c1e24\" stroke=\"#3a3d48\" stroke-width=\"1.2\"/>\n", M + k.x * U, top + k.y * U, k.w * U - 2.0, k.h * U - 2.0);
        }
        if !k.label.is_empty() {
            let tx = M + (k.x + k.w * 0.5) * U;
            let ty = top + (k.y + k.h * 0.5) * U + 4.0;
            s += &format!("<text x=\"{tx:.1}\" y=\"{ty:.1}\" text-anchor=\"middle\" fill=\"#e4e4ea\" font-family=\"sans-serif\" font-size=\"11\">{}</text>\n", esc(&k.label));
        }
    }
    s + "</svg>\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_a_page_per_layer() {
        let k = |l: &str| vec![KeyBox { x: 0.0, y: 0.0, w: 1.0, h: 1.0, poly: vec![], label: l.into() }];
        let pdf = keymap_pages(&[("Demo - layer 0".into(), k("A")), ("Demo - layer 1".into(), k("B)"))]);
        let s = String::from_utf8(pdf).unwrap();
        assert!(s.starts_with("%PDF-1.4") && s.trim_end().ends_with("%%EOF"));
        assert_eq!(s.matches("/Type /Page ").count(), 2);
        assert!(s.contains("(B\\))"));
    }
}
