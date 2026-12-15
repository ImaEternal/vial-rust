
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Theme {
    pub dark: bool,
}

fn a(rgb: u32, alpha: f32) -> u32 {
    (rgb << 8) | (alpha.clamp(0.0, 1.0) * 255.0).round() as u32
}

impl Theme {

    fn ink(self) -> u32 {
        if self.dark { 0xFFFFFF } else { 0x000000 }
    }

    fn paper(self) -> u32 {
        if self.dark { 0x000000 } else { 0xFFFFFF }
    }
    pub fn text(self) -> u32 {
        a(self.ink(), 0.92)
    }
    pub fn muted(self) -> u32 {
        a(self.ink(), 0.55)
    }

    pub fn on_ink(self) -> u32 {
        a(self.paper(), 0.95)
    }

    pub fn wash(self) -> u32 {
        a(self.paper(), if self.dark { 0.30 } else { 0.28 })
    }

    pub fn solid(self) -> u32 {
        if self.dark { 0x0A0A0B_FF } else { 0xF5F5F6_FF }
    }
    pub fn panel(self) -> u32 {
        a(self.ink(), 0.06)
    }
    pub fn panel_hover(self) -> u32 {
        a(self.ink(), 0.12)
    }
    pub fn border(self) -> u32 {
        a(self.ink(), 0.14)
    }
    pub fn chip_on(self) -> u32 {
        a(self.ink(), 0.88)
    }
    pub fn key_fill(self, sel: bool, hover: bool, alpha: f32) -> u32 {
        if sel {
            a(self.ink(), 0.82 * alpha.max(0.5))
        } else {
            a(self.ink(), (if hover { 0.17 } else { 0.08 }) * alpha)
        }
    }
    pub fn key_line(self, sel: bool, hover: bool, alpha: f32) -> u32 {
        a(self.ink(), (if sel { 0.95 } else if hover { 0.55 } else { 0.22 }) * alpha)
    }

    pub fn lime(self, alpha: f32) -> u32 {
        a(0xA3FF12, alpha)
    }
    pub fn key_lit(self) -> u32 {
        a(0xA3FF12, 0.55)
    }

    pub fn legend(self, sel: bool) -> u32 {
        if sel { self.on_ink() } else { self.text() }
    }
    pub fn key_side(self, alpha: f32) -> u32 {
        a(self.ink(), 0.05 * alpha)
    }
    pub fn plate(self, active: bool) -> u32 {
        a(self.ink(), if active { 0.07 } else { 0.03 })
    }
}
