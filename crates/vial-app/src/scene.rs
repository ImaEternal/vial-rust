
use crate::theme::Theme;
use vial_core::{Key, Placed};

pub type Pt = (f32, f32);

pub type KeyRef = (usize, usize);

#[derive(Clone)]
pub struct Face {
    pub poly: Vec<Pt>,

    pub fill: u32,
    pub line: u32,

    pub hit: Option<KeyRef>,

    pub owner: Option<KeyRef>,

    pub label: Option<Label>,
}

#[derive(Clone, Copy)]
pub struct Label {
    pub quad: [Pt; 4],
    pub w: f32,
    pub h: f32,
}

pub struct Ctx<'a> {
    pub keys: &'a [Key],
    pub placed: &'a [Placed],
    pub area: (f32, f32, f32, f32),
    pub theme: Theme,
    pub layer: usize,
    pub layers: usize,
    pub hover: Option<KeyRef>,
    pub sel: Option<KeyRef>,

    pub lit: &'a [bool],

    pub ranks: &'a [f32],
}

#[derive(Clone, Copy, PartialEq)]
pub struct Cam {
    pub yaw: f32,
    pub pitch: f32,
}

#[derive(Default)]
pub struct Cache {
    input: Option<SceneInput>,
    faces: std::sync::Arc<Vec<Face>>,
}
#[derive(PartialEq)]
struct SceneInput {
    keys: Vec<Key>,
    placed: Vec<Placed>,
    area: (f32, f32, f32, f32),
    theme: Theme,
    layer: usize,
    layers: usize,
    hover: Option<KeyRef>,
    sel: Option<KeyRef>,
    lit: Vec<bool>,
    ranks: Vec<f32>,
    cam: Option<Cam>,
}
impl Cache {
    pub fn get(&mut self, c: &Ctx, cam: Option<Cam>) -> std::sync::Arc<Vec<Face>> {
        let same = self.input.as_ref().is_some_and(|p| {
            p.keys == c.keys && p.placed == c.placed && p.area == c.area && p.theme == c.theme
                && p.layer == c.layer && p.layers == c.layers && p.hover == c.hover && p.sel == c.sel
                && p.lit == c.lit && p.ranks == c.ranks && p.cam == cam
        });
        if !same {
            self.faces = std::sync::Arc::new(match cam { Some(cam) => orbit(c, cam), None => flat(c) });
            self.input = Some(SceneInput {
                keys: c.keys.to_vec(), placed: c.placed.to_vec(), area: c.area, theme: c.theme,
                layer: c.layer, layers: c.layers, hover: c.hover, sel: c.sel,
                lit: c.lit.to_vec(), ranks: c.ranks.to_vec(), cam,
            });
        }
        self.faces.clone()
    }
}

impl Default for Cam {
    fn default() -> Self {
        Self { yaw: -0.35, pitch: 0.95 }
    }
}

fn polys(c: &Ctx, p: &Placed) -> Vec<[Pt; 4]> {
    c.keys[p.key].polys(p.shift)
}

fn bounds(c: &Ctx) -> (f32, f32, f32, f32) {
    let mut b = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for p in c.placed {
        for q in polys(c, p).iter().flatten() {
            b = (b.0.min(q.0), b.1.min(q.1), b.2.max(q.0), b.3.max(q.1));
        }
    }
    if b.0 > b.2 { (0.0, 0.0, 1.0, 1.0) } else { b }
}

fn inset_axis(poly: &[Pt], by: f32) -> [Pt; 4] {
    let n = poly.len() as f32;
    let (cx, cy) = (poly.iter().map(|p| p.0).sum::<f32>() / n, poly.iter().map(|p| p.1).sum::<f32>() / n);
    let mv = |v: f32, c: f32| if (v - c).abs() <= by { c } else { v - (v - c).signum() * by };
    let q: Vec<Pt> = poly.iter().map(|p| (mv(p.0, cx), mv(p.1, cy))).collect();
    [q[0], q[1], q[2], q[3]]
}

fn inset(poly: &[Pt; 4], by: f32) -> Vec<Pt> {
    inset_vec(poly, by)
}

fn inset_vec(poly: &[Pt], by: f32) -> Vec<Pt> {
    let n = poly.len() as f32;
    let (cx, cy) = (poly.iter().map(|p| p.0).sum::<f32>() / n, poly.iter().map(|p| p.1).sum::<f32>() / n);
    poly.iter()
        .map(|p| {
            let (dx, dy) = (p.0 - cx, p.1 - cy);
            let d = (dx * dx + dy * dy).sqrt().max(1e-4);
            let k = (d - by).max(d * 0.2) / d;
            (cx + dx * k, cy + dy * k)
        })
        .collect()
}

fn rounded(poly: &[Pt], r: f32) -> Vec<Pt> {
    let n = poly.len();
    let mut out = Vec::new();
    for i in 0..n {
        let (p, c, q) = (poly[(i + n - 1) % n], poly[i], poly[(i + 1) % n]);
        let len = |a: Pt, b: Pt| ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt().max(1e-3);
        let (tp, tq) = ((r / len(p, c)).min(0.45), (r / len(q, c)).min(0.45));
        let a = (c.0 + (p.0 - c.0) * tp, c.1 + (p.1 - c.1) * tp);
        let b = (c.0 + (q.0 - c.0) * tq, c.1 + (q.1 - c.1) * tq);
        for k in 0..=5 {
            let t = k as f32 / 5.0;
            let (u, v) = ((1.0 - t) * (1.0 - t), t * t);
            let w = 2.0 * t * (1.0 - t);
            out.push((u * a.0 + w * c.0 + v * b.0, u * a.1 + w * c.1 + v * b.1));
        }
    }
    out
}

pub fn flat(c: &Ctx) -> Vec<Face> {
    let (x0, y0, x1, y1) = bounds(c);
    let (bw, bh) = ((x1 - x0).max(0.1), (y1 - y0).max(0.1));
    let (ax, ay, aw, ah) = c.area;
    let unit = (aw / bw).min(ah / bh).min(64.0);
    let (ox, oy) = (ax + (aw - bw * unit) / 2.0 - x0 * unit, ay + (ah - bh * unit) / 2.0 - y0 * unit);
    let mut faces = Vec::new();
    for p in c.placed {
        let kr = (c.layer, p.key);
        for (n, poly) in polys(c, p).iter().enumerate() {
            let scr = poly.map(|q| (ox + q.0 * unit, oy + q.1 * unit));
            let lit = c.lit.get(p.key).copied().unwrap_or(false);
            let key = &c.keys[p.key];
            let (sel, hov) = (c.sel == Some(kr), c.hover == Some(kr));
            let body = inset_axis(&scr, 2.0);
            let r = unit * 0.14;

            faces.push(Face {
                poly: rounded(&body, r),
                fill: if lit { c.theme.key_lit() } else { c.theme.key_side(1.0) },
                line: if lit { c.theme.lime(1.0) } else { c.theme.key_line(sel, hov, 1.0) },
                hit: Some(kr),
                owner: Some(kr),
                label: None,
            });
            let top: [Pt; 4] = inset_axis(&body, unit * 0.07);
            faces.push(Face {
                poly: rounded(&top, r * 0.8),
                fill: if lit { c.theme.key_lit() } else { c.theme.key_fill(sel, hov, 1.0) },
                line: 0,
                hit: Some(kr),
                owner: Some(kr),
                label: (n == 0).then_some(Label { quad: top, w: key.w, h: key.h }),
            });
        }
    }
    faces
}

const GAP: f32 = 2.6;
const CAP: f32 = 0.42;

pub fn orbit(c: &Ctx, cam: Cam) -> Vec<Face> {
    let (x0, y0, x1, y1) = bounds(c);
    let (mx, my) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let stack = (c.layers.saturating_sub(1)) as f32 * GAP / 2.0;
    let (sy, cy) = cam.yaw.sin_cos();
    let (sp, cp) = cam.pitch.sin_cos();
    const DIST: f32 = 30.0;

    let proj = |x: f32, y: f32, z: f32| -> (f32, f32, f32) {
        let (x, y) = (x - mx, y - my);
        let (x1, y1) = (x * cy - y * sy, x * sy + y * cy);
        let (y2, z2) = (y1 * cp - z * sp, y1 * sp + z * cp);
        let f = DIST / (DIST - z2);
        (x1 * f, y2 * f, z2)
    };
    let z_of = |layer: usize| stack - c.ranks.get(layer).copied().unwrap_or(layer as f32) * GAP;

    struct Item {
        depth: f32,
        faces: Vec<Face>,
    }
    let shapes: Vec<_> = c.placed.iter().map(|p| polys(c, p).iter().map(|poly| inset(poly, 0.07)).collect::<Vec<_>>()).collect();
    let mut layer_items: Vec<(f32, Vec<Item>)> = Vec::new();
    for layer in 0..c.layers {
        let z = z_of(layer);
        let active = layer == c.layer;
        let alpha = if active { 1.0 } else { 0.42 };
        let mut items = Vec::new();

        let (pad, corners) = (0.45, [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]);
        let plate: Vec<Pt> = corners
            .iter()
            .map(|&(x, y)| {
                let (px, py) = (x + (x - mx).signum() * pad, y + (y - my).signum() * pad);
                let p = proj(px, py, z);
                (p.0, p.1)
            })
            .collect();
        let plate_depth = proj(mx, my, z).2;
        layer_items.push((plate_depth, Vec::new()));
        items.push(Item { depth: -1e6, faces: vec![Face { poly: plate, fill: c.theme.plate(active), line: c.theme.key_line(false, false, alpha), hit: None, owner: None, label: None }] });
        for (p, shapes) in c.placed.iter().zip(&shapes) {
            let kr = (layer, p.key);
            for (n, poly) in shapes.iter().enumerate() {
                let c3 = |q: Pt, zz: f32| proj(q.0, q.1, zz);
                let (sel, hov) = (c.sel == Some(kr), c.hover == Some(kr));
                let base = poly.iter().map(|&q| c3(q, z + 0.02)).collect::<Vec<_>>();
                let top = poly.iter().map(|&q| c3(q, z + CAP)).collect::<Vec<_>>();
                let depth = top.iter().map(|q| q.2).sum::<f32>() / 4.0;
                let mut faces = Vec::new();
                for i in 0..4 {
                    let j = (i + 1) % 4;
                    faces.push(Face {
                        poly: vec![(base[i].0, base[i].1), (base[j].0, base[j].1), (top[j].0, top[j].1), (top[i].0, top[i].1)],
                        fill: c.theme.key_side(alpha),
                        line: c.theme.key_line(false, false, alpha * 0.6),
                        hit: None,
                        owner: Some(kr),
                        label: None,
                    });
                }
                faces.push(Face {
                    poly: top.iter().map(|q| (q.0, q.1)).collect(),
                    fill: c.theme.key_fill(sel, hov, alpha),
                    line: c.theme.key_line(sel, hov, alpha),
                    hit: Some(kr),
                    owner: Some(kr),
                    label: (n == 0).then(|| Label { quad: [top[0], top[1], top[2], top[3]].map(|q| (q.0, q.1)), w: c.keys[p.key].w, h: c.keys[p.key].h }),
                });
                items.push(Item { depth, faces });
            }
        }
        items.sort_by(|a, b| a.depth.total_cmp(&b.depth));
        layer_items.last_mut().unwrap().1 = items;
    }
    layer_items.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut faces: Vec<Face> = layer_items.into_iter().flat_map(|(_, items)| items.into_iter().flat_map(|i| i.faces)).collect();

    let (mut lo, mut hi) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
    for q in faces.iter().flat_map(|f| f.poly.iter()) {
        lo = (lo.0.min(q.0), lo.1.min(q.1));
        hi = (hi.0.max(q.0), hi.1.max(q.1));
    }
    let (ax, ay, aw, ah) = c.area;
    let s = (aw / (hi.0 - lo.0).max(0.1)).min(ah / (hi.1 - lo.1).max(0.1)) * 0.94;
    let (ox, oy) = (ax + aw / 2.0 - (lo.0 + hi.0) / 2.0 * s, ay + ah / 2.0 - (lo.1 + hi.1) / 2.0 * s);
    for f in &mut faces {
        for q in &mut f.poly {
            *q = (ox + q.0 * s, oy + q.1 * s);
        }
        if let Some(l) = &mut f.label {
            for q in &mut l.quad {
                *q = (ox + q.0 * s, oy + q.1 * s);
            }
        }
    }
    faces
}

pub fn focus(faces: &mut [Face], target: KeyRef, t: f32, area: (f32, f32, f32, f32), mul: f32) -> Option<(f32, f32, f32, f32)> {
    let top: Vec<Pt> = faces.iter().filter(|f| f.hit == Some(target)).flat_map(|f| f.poly.iter().copied()).collect();
    if top.is_empty() {
        return None;
    }
    let b = bbox(&top);
    let (k, c) = (((b.0 + b.2) / 2.0, (b.1 + b.3) / 2.0), (area.0 + area.2 / 2.0, area.1 + area.3 / 2.0));
    let zoom = (area.3 * 0.55 / (b.3 - b.1).max(1.0)).min(area.2 * 0.3 / (b.2 - b.0).max(1.0)).clamp(1.0, 7.0);

    let fit = (area.3 * 0.92 / (b.3 - b.1).max(1.0)).min(area.2 * 0.92 / (b.2 - b.0).max(1.0)).max(1.0);
    let zoom = (zoom * mul).clamp(1.0, fit.min(14.0));
    let s = 1.0 + (zoom - 1.0) * t;
    let tf = |q: Pt| ((q.0 - k.0) * s + k.0 + (c.0 - k.0) * t, (q.1 - k.1) * s + k.1 + (c.1 - k.1) * t);
    for f in faces.iter_mut() {
        f.poly.iter_mut().for_each(|q| *q = tf(*q));
        if let Some(l) = &mut f.label {
            l.quad.iter_mut().for_each(|q| *q = tf(*q));
        }
    }
    let top: Vec<Pt> = faces.iter().filter(|f| f.hit == Some(target)).flat_map(|f| f.poly.iter().copied()).collect();
    Some(bbox(&top))
}

pub fn hit(faces: &[Face], p: Pt) -> Option<KeyRef> {
    faces.iter().rev().find(|f| f.hit.is_some() && contains(&f.poly, p)).and_then(|f| f.hit)
}

pub fn contains(poly: &[Pt], p: Pt) -> bool {
    let mut inside = false;
    let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[j]);
        if (a.1 > p.1) != (b.1 > p.1) && p.0 < (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1) + a.0 {
            inside = !inside;
        }
        j = i;
    }
    inside
}

pub fn bbox(poly: &[Pt]) -> (f32, f32, f32, f32) {
    poly.iter().fold((f32::MAX, f32::MAX, f32::MIN, f32::MIN), |b, q| (b.0.min(q.0), b.1.min(q.1), b.2.max(q.0), b.3.max(q.1)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use vial_core::Keyboard;

    fn ctx<'a>(kb: &'a Keyboard, placed: &'a [Placed]) -> Ctx<'a> {
        Ctx { keys: &kb.keys, placed, area: (0.0, 0.0, 900.0, 400.0), theme: Theme { dark: true }, layer: 0, layers: kb.layers, hover: None, sel: None, lit: &[], ranks: &[] }
    }

    #[test]
    fn flat_fits_area_and_hits_keys() {
        let kb = Keyboard::demo();
        let placed = kb.placed();
        let c = ctx(&kb, &placed);
        let faces = flat(&c);
        assert_eq!(faces.len(), kb.keys.len() * 2);
        let all = faces.iter().flat_map(|f| f.poly.iter());
        assert!(all.clone().all(|q| q.0 >= -1.0 && q.0 <= 901.0 && q.1 >= -1.0 && q.1 <= 401.0));
        let f = &faces[5];
        let (x0, y0, x1, y1) = bbox(&f.poly);
        assert_eq!(hit(&faces, ((x0 + x1) / 2.0, (y0 + y1) / 2.0)), f.hit);
        assert_eq!(hit(&faces, (-50.0, -50.0)), None);
    }

    #[test]
    fn orbit_fits_and_only_clicks_top_faces() {
        let kb = Keyboard::demo();
        let placed = kb.placed();
        let c = ctx(&kb, &placed);
        let faces = orbit(&c, Cam::default());
        assert!(faces.iter().flat_map(|f| f.poly.iter()).all(|q| q.0 >= -1.0 && q.0 <= 901.0 && q.1 >= -1.0 && q.1 <= 401.0));
        assert!(faces.iter().any(|f| f.label.is_some() && f.hit.map(|h| h.0) == Some(0)));

        for l in 0..kb.layers {
            assert!(faces.iter().any(|f| f.hit.map(|h| h.0) == Some(l)), "layer {l}");
        }
    }

    #[test]
    fn point_in_polygon() {
        let sq = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)];
        assert!(contains(&sq, (5.0, 5.0)) && !contains(&sq, (11.0, 5.0)));
    }

    #[test]
    fn cache_reuses_faces_and_invalidates_for_camera_and_input_changes() {
        use std::sync::Arc;
        let kb = Keyboard::demo();
        let placed = kb.placed();
        let mut c = ctx(&kb, &placed);
        let mut cache = Cache::default();
        let first = cache.get(&c, Some(Cam::default()));
        assert!(Arc::ptr_eq(&first, &cache.get(&c, Some(Cam::default()))));
        c.area.2 = 500.0;
        let resized = cache.get(&c, Some(Cam::default()));
        assert!(!Arc::ptr_eq(&first, &resized));
        c.hover = Some((0, 0));
        let hovered = cache.get(&c, Some(Cam::default()));
        assert!(!Arc::ptr_eq(&resized, &hovered));
        let rotated = cache.get(&c, Some(Cam { yaw: 0.2, pitch: 0.7 }));
        assert!(!Arc::ptr_eq(&hovered, &rotated));
        let flat = cache.get(&c, None);
        assert!(!Arc::ptr_eq(&rotated, &flat));
        c.layer = 1;
        assert!(!Arc::ptr_eq(&flat, &cache.get(&c, None)));
    }
}
    #[test]
    #[ignore = "manual CPU benchmark"]
    fn benchmark_orbit() {
        let kb = vial_core::Keyboard::demo();
        let placed = kb.placed();
        let c = Ctx { keys: &kb.keys, placed: &placed, area: (0.0, 0.0, 900.0, 400.0), theme: Theme { dark: true }, layer: 0, layers: kb.layers, hover: None, sel: None, lit: &[], ranks: &[] };
        let start = std::time::Instant::now();
        let mut count = 0;
        for i in 0..500 {
            let mut cam = Cam::default();
            cam.yaw += i as f32 * 0.001;
            count += std::hint::black_box(orbit(&c, cam)).len();
        }
        println!("orbit: {:?} for 500 frames; {} faces/frame", start.elapsed(), count / 500);
    }
