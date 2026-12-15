
use gpui_kit::*;

type P = (f32, f32);
const OUT: [P; 8] = [(40.0, 8.0), (60.0, 8.0), (60.0, 36.0), (86.0, 78.0), (78.0, 90.0), (22.0, 90.0), (14.0, 78.0), (40.0, 36.0)];
const LIQ: [P; 2] = [(30.0, 67.0), (66.0, 60.0)];
const BUB: [[P; 4]; 2] = [[(46.0, 80.0), (50.0, 76.0), (54.0, 80.0), (50.0, 84.0)], [(60.0, 72.0), (63.0, 69.0), (66.0, 72.0), (63.0, 75.0)]];
const STROKE: f32 = 6.5;

fn trace(pts: &[P], closed: bool, frac: f32) -> Vec<P> {
    let mut all = pts.to_vec();
    if closed {
        all.push(pts[0]);
    }
    let len = |a: P, b: P| ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
    let mut left = all.windows(2).map(|w| len(w[0], w[1])).sum::<f32>() * frac.clamp(0.0, 1.0);
    let mut out = vec![all[0]];
    for w in all.windows(2) {
        let l = len(w[0], w[1]);
        if left >= l {
            out.push(w[1]);
            left -= l;
        } else {
            let f = if l > 0.0 { left / l } else { 0.0 };
            out.push((w[0].0 + (w[1].0 - w[0].0) * f, w[0].1 + (w[1].1 - w[0].1) * f));
            break;
        }
    }
    out
}

pub fn paint(window: &mut Window, cx: f32, cy: f32, size: f32, color: Rgba, draw: f32) {
    let k = size / 86.0;
    let map = |p: P| point(px(cx + (p.0 - 50.0) * k), px(cy + (p.1 - 49.0) * k));
    let mut stroke = |pts: &[P], closed: bool, frac: f32| {
        if frac <= 0.0 || pts.len() < 2 {
            return;
        }
        let t = trace(pts, closed, frac);
        if t.len() < 2 {
            return;
        }
        let mut pb = PathBuilder::stroke(px(STROKE * k));
        pb.move_to(map(t[0]));
        for p in &t[1..] {
            pb.line_to(map(*p));
        }
        if let Ok(path) = pb.build() {
            window.paint_path(path, color);
        }
    };
    stroke(&OUT, true, draw / 0.6);
    stroke(&LIQ, false, (draw - 0.55) / 0.2);
    for b in &BUB {
        stroke(b, true, (draw - 0.75) / 0.25);
    }
}
