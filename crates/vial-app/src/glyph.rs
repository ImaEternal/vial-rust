
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use ttf_parser::{Face, OutlineBuilder};

static FONT: &[u8] = include_bytes!("../assets/JetBrainsMono-Bold.ttf");
pub type Pt = (f32, f32);

pub const CAP: f32 = 0.73;

type LayoutKey = (String, u32, u32);
type Contours = Arc<Vec<Vec<Pt>>>;
thread_local! {
    static LAYOUTS: std::cell::RefCell<HashMap<LayoutKey, Contours>> = std::cell::RefCell::new(HashMap::new());
}
pub fn cached_layout(text: &str, w: f32, h: f32) -> Contours {
    LAYOUTS.with(|cache| {
        let mut cache = cache.borrow_mut();
        let key = (text.to_owned(), w.to_bits(), h.to_bits());
        if let Some(value) = cache.get(&key) { return value.clone(); }
        if cache.len() >= 512 { cache.clear(); }
        let value = Arc::new(layout(text, w, h));
        cache.insert(key, value.clone());
        value
    })
}

#[test]
#[ignore = "manual CPU benchmark"]
fn benchmark_layout() {
    let start = std::time::Instant::now();
    let mut count = 0;
    for _ in 0..10000 {
        count += std::hint::black_box(cached_layout("Backspace", 2.0, 1.0)).len();
    }
    println!("legend layout: {:?} for 10000 labels; {count} contours", start.elapsed());
}

pub struct Glyph {

    pub contours: Vec<Vec<Pt>>,
    pub advance: f32,
}

struct Flatten {
    out: Vec<Vec<Pt>>,
    cur: Vec<Pt>,
    scale: f32,
}

impl Flatten {
    fn p(&self, x: f32, y: f32) -> Pt {
        (x * self.scale, y * self.scale)
    }
    fn last(&self) -> Pt {
        self.cur.last().copied().unwrap_or((0.0, 0.0))
    }
}

impl OutlineBuilder for Flatten {
    fn move_to(&mut self, x: f32, y: f32) {
        self.close();
        let p = self.p(x, y);
        self.cur.push(p);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        let p = self.p(x, y);
        self.cur.push(p);
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let (a, c, b) = (self.last(), self.p(x1, y1), self.p(x, y));
        for i in 1..=8 {
            let t = i as f32 / 8.0;
            let u = 1.0 - t;
            self.cur.push((u * u * a.0 + 2.0 * u * t * c.0 + t * t * b.0, u * u * a.1 + 2.0 * u * t * c.1 + t * t * b.1));
        }
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let (a, c1, c2, b) = (self.last(), self.p(x1, y1), self.p(x2, y2), self.p(x, y));
        for i in 1..=10 {
            let t = i as f32 / 10.0;
            let u = 1.0 - t;
            let w = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
            self.cur.push((w.0 * a.0 + w.1 * c1.0 + w.2 * c2.0 + w.3 * b.0, w.0 * a.1 + w.1 * c1.1 + w.2 * c2.1 + w.3 * b.1));
        }
    }
    fn close(&mut self) {
        if self.cur.len() > 2 {
            self.out.push(std::mem::take(&mut self.cur));
        } else {
            self.cur.clear();
        }
    }
}

fn face() -> &'static Face<'static> {
    static F: OnceLock<Face<'static>> = OnceLock::new();
    F.get_or_init(|| Face::parse(FONT, 0).expect("bundled font parses"))
}

pub fn glyph(c: char) -> Arc<Glyph> {
    static CACHE: OnceLock<Mutex<HashMap<char, Arc<Glyph>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(Default::default);
    if let Some(g) = cache.lock().ok().and_then(|m| m.get(&c).cloned()) {
        return g;
    }
    let f = face();
    let scale = 1.0 / f32::from(f.units_per_em());
    let id = f.glyph_index(c).or_else(|| f.glyph_index('?'));
    let mut b = Flatten { out: vec![], cur: vec![], scale };
    if let Some(id) = id {
        f.outline_glyph(id, &mut b);
        b.close();
    }
    let advance = id.and_then(|i| f.glyph_hor_advance(i)).map_or(0.6, |a| f32::from(a) * scale);
    let g = Arc::new(Glyph { contours: b.out, advance });
    if let Ok(mut m) = cache.lock() {
        m.insert(c, g.clone());
    }
    g
}

pub fn width(text: &str) -> f32 {
    text.chars().map(|c| glyph(c).advance).sum()
}

pub struct Homography([f32; 8]);

impl Homography {
    pub fn new(q: [Pt; 4]) -> Self {
        let [a, b, c, d] = q;
        let (sx, sy) = (a.0 - b.0 + c.0 - d.0, a.1 - b.1 + c.1 - d.1);
        if sx.abs() < 1e-6 && sy.abs() < 1e-6 {
            return Self([b.0 - a.0, d.0 - a.0, a.0, b.1 - a.1, d.1 - a.1, a.1, 0.0, 0.0]);
        }
        let (dx1, dx2, dy1, dy2) = (b.0 - c.0, d.0 - c.0, b.1 - c.1, d.1 - c.1);
        let den = dx1 * dy2 - dx2 * dy1;
        let (g, h) = if den.abs() < 1e-9 { (0.0, 0.0) } else { ((sx * dy2 - dx2 * sy) / den, (dx1 * sy - sx * dy1) / den) };
        Self([b.0 - a.0 + g * b.0, d.0 - a.0 + h * d.0, a.0, b.1 - a.1 + g * b.1, d.1 - a.1 + h * d.1, a.1, g, h])
    }
    pub fn map(&self, u: f32, v: f32) -> Pt {
        let m = &self.0;
        let w = m[6] * u + m[7] * v + 1.0;
        ((m[0] * u + m[1] * v + m[2]) / w, (m[3] * u + m[4] * v + m[5]) / w)
    }
}

pub fn layout(text: &str, w: f32, h: f32) -> Vec<Vec<Pt>> {
    const BASE: f32 = 0.40;
    let (aw, ah) = (w * 0.84, h * 0.8);
    let text = text.replace('\n', " ");
    let mut lines = vec![text.clone()];
    let mut size = BASE.min(aw / width(&text).max(0.01)).min(ah / CAP);
    if size < 0.24 && text.chars().count() > 3 {

        let chars: Vec<char> = text.chars().collect();
        let mid = chars.len() / 2;
        let at = (1..chars.len())
            .filter(|&i| matches!(chars[i - 1], ' ' | ',' | '(') || chars[i] == ' ')
            .min_by_key(|i| i.abs_diff(mid))
            .unwrap_or(mid);
        let (l1, l2): (String, String) = (chars[..at].iter().collect(), chars[at..].iter().collect());
        lines = vec![l1.trim().to_owned(), l2.trim().to_owned()];
        let widest = lines.iter().map(|l| width(l)).fold(0.01, f32::max);
        size = 0.34f32.min(aw / widest).min(ah / (CAP + 1.05));
    }
    let size = size.max(0.03);
    let line_h = size * 1.05;
    let total = if lines.len() == 2 { line_h + CAP * size } else { CAP * size };
    let top = (h - total) / 2.0;
    let mut out = Vec::new();
    for (n, line) in lines.iter().enumerate() {
        let lw = width(line) * size;
        let mut x = (w - lw) / 2.0;
        let base_y = top + CAP * size + n as f32 * line_h;
        for ch in line.chars() {
            let g = glyph(ch);
            for c in &g.contours {
                out.push(c.iter().map(|p| (x + p.0 * size, base_y - p.1 * size)).collect());
            }
            x += g.advance * size;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outlines_have_holes_and_widths() {
        assert_eq!(glyph('O').contours.len(), 2);
        assert_eq!(glyph('l').contours.len(), 1);
        assert!(width("AB") > width("A"));
        assert!(glyph('A').contours.iter().all(|c| c.len() > 3));
    }

    #[test]
    fn homography_hits_the_corners() {
        let q = [(10.0, 10.0), (90.0, 20.0), (80.0, 70.0), (0.0, 60.0)];
        let h = Homography::new(q);
        for (i, (u, v)) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)].into_iter().enumerate() {
            let p = h.map(u, v);
            assert!((p.0 - q[i].0).abs() < 1e-3 && (p.1 - q[i].1).abs() < 1e-3, "corner {i}: {p:?}");
        }
    }

    #[test]
    fn long_labels_stay_inside_the_key() {
        for text in ["Caps Lock", "LShift", "A", "MO(1)", "LT(1,KC_A)", "MT(MOD_LCTL,KC_ESC)", "Page Up", "Print Screen", "Hold\nme"] {
            let pts: Vec<Pt> = layout(text, 1.0, 1.0).into_iter().flatten().collect();
            assert!(pts.iter().all(|p| p.0 >= 0.0 && p.0 <= 1.0 && p.1 >= 0.0 && p.1 <= 1.0), "{text}");
        }
    }
}
