use crate::TITLEBAR;

pub struct Layout {
    pub sidebar: f32,
    pub x: f32,
    pub width: f32,
    pub top: f32,
    pub bottom: f32,
    pub picker: f32,
}

impl Layout {
    pub fn new(width: f32, height: f32, picker: bool) -> Self {
        let sidebar = (width * 0.18).clamp(192.0, 236.0);
        let picker = if picker { (height * 0.44).clamp(248.0, 420.0) } else { 0.0 };
        Self { sidebar, x: sidebar + 16.0, width: (width - sidebar - 32.0).max(1.0), top: TITLEBAR + 72.0, bottom: height - 12.0 - picker, picker }
    }

    pub fn toolbar_height(&self, options: bool) -> f32 {
        64.0 + if self.width < 1000.0 { 36.0 } else { 0.0 } + if options { 36.0 } else { 0.0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn content_fits_supported_window_sizes() {
        for (w, h) in [(900.0, 600.0), (1024.0, 768.0), (1320.0, 860.0), (1920.0, 1080.0), (2560.0, 1440.0)] {
            for picker in [false, true] {
                let l = Layout::new(w, h, picker);
                assert!(l.x > l.sidebar && l.x + l.width < w);
                assert!(l.bottom - l.top - l.toolbar_height(true) >= 60.0);
                assert!(l.bottom + l.picker < h);
            }
        }
    }
}
