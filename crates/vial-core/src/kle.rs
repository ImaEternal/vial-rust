
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Target {
    Matrix(usize, usize),
    Encoder(usize, usize),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Key {
    pub target: Target,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub x2: f32,
    pub y2: f32,
    pub w2: f32,
    pub h2: f32,
    pub rot: f32,
    pub rx: f32,
    pub ry: f32,

    pub layout: Option<(usize, usize)>,
}

type Pt = (f32, f32);

impl Key {
    fn rotate(&self, p: Pt, shift: Pt) -> Pt {
        let (p, c) = ((p.0 + shift.0, p.1 + shift.1), (self.rx + shift.0, self.ry + shift.1));
        let (s, co) = self.rot.to_radians().sin_cos();
        let (dx, dy) = (p.0 - c.0, p.1 - c.1);
        (c.0 + dx * co - dy * s, c.1 + dx * s + dy * co)
    }

    pub fn polys(&self, shift: Pt) -> Vec<[Pt; 4]> {
        let rect = |x: f32, y: f32, w: f32, h: f32| {
            [(x, y), (x + w, y), (x + w, y + h), (x, y + h)].map(|p| self.rotate(p, shift))
        };
        let mut v = vec![rect(self.x, self.y, self.w, self.h)];
        if (self.w2, self.h2, self.x2, self.y2) != (self.w, self.h, 0.0, 0.0) && self.w2 > 0.0 {
            v.push(rect(self.x + self.x2, self.y + self.y2, self.w2, self.h2));
        }
        v
    }

    pub fn top_left(&self) -> Pt {
        self.polys((0.0, 0.0)).iter().flatten().fold((f32::MAX, f32::MAX), |a, p| (a.0.min(p.0), a.1.min(p.1)))
    }

    pub fn outline(&self, shift: Pt) -> Vec<Pt> {
        let ps = self.polys(shift);
        if ps.len() == 1 || self.rot.abs() > 1e-4 {
            return ps.into_iter().next().unwrap_or_default().to_vec();
        }
        let (ax0, ay0) = (self.x + shift.0, self.y + shift.1);
        let (ax1, ay1) = (ax0 + self.w, ay0 + self.h);
        let (bx0, by0) = (ax0 + self.x2, ay0 + self.y2);
        let (bx1, by1) = (bx0 + self.w2, by0 + self.h2);
        let mut xs = vec![ax0, ax1, bx0, bx1];
        let mut ys = vec![ay0, ay1, by0, by1];
        xs.sort_by(f32::total_cmp);
        xs.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
        ys.sort_by(f32::total_cmp);
        ys.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
        if xs.len() < 2 || ys.len() < 2 {
            return ps[0].to_vec();
        }
        let has = |ix: usize, iy: usize| -> bool {
            let (cx, cy) = ((xs[ix] + xs[ix + 1]) * 0.5, (ys[iy] + ys[iy + 1]) * 0.5);
            (cx >= ax0 && cx <= ax1 && cy >= ay0 && cy <= ay1) || (cx >= bx0 && cx <= bx1 && cy >= by0 && cy <= by1)
        };
        let (nx, ny) = (xs.len() - 1, ys.len() - 1);
        let mut edges: Vec<((usize, usize), (usize, usize))> = Vec::new();
        for ix in 0..nx {
            for iy in 0..ny {
                if !has(ix, iy) {
                    continue;
                }
                if iy == 0 || !has(ix, iy - 1) { edges.push(((ix, iy), (ix + 1, iy))); }
                if ix + 1 == nx || !has(ix + 1, iy) { edges.push(((ix + 1, iy), (ix + 1, iy + 1))); }
                if iy + 1 == ny || !has(ix, iy + 1) { edges.push(((ix + 1, iy + 1), (ix, iy + 1))); }
                if ix == 0 || !has(ix - 1, iy) { edges.push(((ix, iy + 1), (ix, iy))); }
            }
        }
        let Some(first) = edges.first().copied() else { return ps[0].to_vec() };
        let mut loop_pts = vec![(xs[first.0.0], ys[first.0.1])];
        let mut cur = first.1;
        while cur != first.0 {
            loop_pts.push((xs[cur.0], ys[cur.1]));
            let Some(next) = edges.iter().find(|e| e.0 == cur) else { break };
            cur = next.1;
            if loop_pts.len() > 16 {
                break;
            }
        }
        loop_pts
    }
}

const LABEL_MAP: [[i8; 12]; 8] = [
    [0, 6, 2, 8, 9, 11, 3, 5, 1, 4, 7, 10],
    [1, 7, -1, -1, 9, 11, 4, -1, -1, -1, -1, 10],
    [3, -1, 5, -1, 9, 11, -1, -1, 4, -1, -1, 10],
    [4, -1, -1, -1, 9, 11, -1, -1, -1, -1, -1, 10],
    [0, 6, 2, 8, 10, -1, 3, 5, 1, 4, 7, -1],
    [1, 7, -1, -1, 10, -1, 4, -1, -1, -1, -1, -1],
    [3, -1, 5, -1, 10, -1, -1, -1, 4, -1, -1, -1],
    [4, -1, -1, -1, 10, -1, -1, -1, -1, -1, -1, -1],
];

fn reorder(text: &str, align: usize) -> [Option<String>; 12] {
    let mut out: [Option<String>; 12] = Default::default();
    for (i, l) in text.split('\n').enumerate().take(12) {
        let slot = LABEL_MAP[align.min(7)][i];
        if !l.is_empty() && slot >= 0 {
            out[slot as usize] = Some(l.to_owned());
        }
    }
    out
}

fn pair(s: &str) -> Option<(usize, usize)> {
    let (a, b) = s.split_once(',')?;
    Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
}

pub fn parse(keymap: &Value, rows: usize, cols: usize) -> Result<Vec<Key>, String> {
    let bad = |m: &str| m.to_string();
    let mut keys = Vec::new();
    let (mut x, mut y, mut w, mut h) = (0f32, 0f32, 1f32, 1f32);
    let (mut x2, mut y2, mut w2, mut h2) = (0f32, 0f32, 0f32, 0f32);
    let (mut rot, mut rx, mut ry) = (0f32, 0f32, 0f32);
    let (mut cluster_x, mut cluster_y) = (0f32, 0f32);
    let (mut decal, mut align) = (false, 4usize);
    for (r, row) in keymap.as_array().ok_or_else(|| bad("layouts.keymap is not an array"))?.iter().enumerate() {
        let Some(row) = row.as_array() else {
            if r != 0 {
                return Err("keyboard metadata must be the first element".into());
            }
            continue;
        };
        for (_k, item) in row.iter().enumerate() {
            if let Some(text) = item.as_str() {
                let labels = reorder(text, align);
                let (ww2, hh2) = (if w2 == 0.0 { w } else { w2 }, if h2 == 0.0 { h } else { h2 });
                let target = if labels[4].as_deref() == Some("e") {
                    labels[0].as_deref().and_then(pair).map(|(i, d)| Target::Encoder(i, d))
                } else if !decal {
                    labels[0].as_deref().and_then(pair).map(|(r, c)| Target::Matrix(r, c))
                } else {
                    None
                };
                if let Some(target) = target {
                    if let Target::Matrix(r, c) = target {
                        if r >= rows || c >= cols {
                            return Err(format!("key {r},{c} outside the {rows}x{cols} matrix"));
                        }
                    }
                    keys.push(Key {
                        target,
                        x,
                        y,
                        w,
                        h,
                        x2,
                        y2,
                        w2: ww2,
                        h2: hh2,
                        rot,
                        rx,
                        ry,
                        layout: labels[8].as_deref().and_then(pair),
                    });
                }
                x += w;
                (w, h, x2, y2, w2, h2, decal) = (1.0, 1.0, 0.0, 0.0, 0.0, 0.0, false);
            } else if let Some(p) = item.as_object() {
                let f = |n: &str| p.get(n).and_then(Value::as_f64).map(|v| v as f32);
                if let Some(v) = f("r") {
                    rot = v;
                }
                if let Some(v) = f("rx") {
                    (rx, cluster_x) = (v, v);
                    (x, y) = (cluster_x, cluster_y);
                }
                if let Some(v) = f("ry") {
                    (ry, cluster_y) = (v, v);
                    (x, y) = (cluster_x, cluster_y);
                }
                if let Some(v) = p.get("a").and_then(Value::as_u64) {
                    align = v as usize;
                }
                x += f("x").unwrap_or(0.0);
                y += f("y").unwrap_or(0.0);
                if let Some(v) = f("w") {
                    (w, w2) = (v, v);
                }
                if let Some(v) = f("h") {
                    (h, h2) = (v, v);
                }
                x2 = f("x2").unwrap_or(x2);
                y2 = f("y2").unwrap_or(y2);
                w2 = f("w2").unwrap_or(w2);
                h2 = f("h2").unwrap_or(h2);
                if let Some(d) = p.get("d").and_then(Value::as_bool) {
                    decal = d;
                }
            }
        }
        y += 1.0;
        x = rx;
    }
    Ok(keys)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn geometry_decals_encoders_layouts() {
        let km = json!([
            [{"w": 1.5}, "0,0", "0,1", {"x": 0.5}, "0,2"],
            [{"y": 0.25}, "1,0", {"d": true}, "decal", "0,0\n\n\n\n\n\n\n\n\ne", "1,1\n\n\n2,1"]
        ]);
        let k = parse(&km, 4, 4).unwrap();
        assert_eq!(k.len(), 6);
        assert_eq!((k[1].x, k[1].w), (1.5, 1.0));
        assert_eq!(k[2].x, 3.0);
        assert_eq!((k[4].target, k[4].y), (Target::Encoder(0, 0), 1.25));
        assert_eq!(k[5].layout, Some((2, 1)));
    }

    #[test]
    fn rotation_moves_corners() {
        let km = json!([[{"r": 90, "rx": 5, "ry": 0, "x": 0}, "0,0"]]);
        let k = &parse(&km, 1, 1).unwrap()[0];
        let c = k.polys((0.0, 0.0))[0][1];
        assert!((c.0 - 5.0).abs() < 1e-5 && (c.1 - 1.0).abs() < 1e-5, "{c:?}");
    }

    #[test]
    fn supports_rotation_changes_within_a_row() {
        let km = json!([["0,0", {"r":15,"rx":4,"ry":1}, "0,1"]]);
        let k = parse(&km, 1, 2).unwrap();
        assert_eq!(k.len(), 2);
        assert_eq!((k[1].x, k[1].y), (4.0, 1.0));
        assert_eq!(k[1].target, Target::Matrix(0, 1));
    }

    #[test]
    fn rejects_out_of_matrix_key() {
        assert!(parse(&json!([["9,9"]]), 2, 2).is_err());
    }
}
