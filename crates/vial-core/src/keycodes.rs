
use crate::keycodes_gen::{V5, V6};

#[derive(Debug, Clone, Copy)]
pub struct Kc {
    pub group: &'static str,
    pub id: &'static str,
    pub label: &'static str,
    pub tip: &'static str,
    pub code: u16,

    pub masked: bool,
}

pub struct Proto {
    pub to: u16,
    pub mo: u16,
    pub df: u16,
    pub tg: u16,
    pub osl: u16,
    pub tt: u16,
    pub td: u16,
    pub macro_: u16,
    pub mt: u16,
    pub keycodes: &'static [Kc],
}

pub fn proto(vial_protocol: i32) -> &'static Proto {
    if vial_protocol >= 6 { &V6 } else { &V5 }
}

pub const GROUPS: &[(&str, &str)] = &[
    ("basic", "Basic"), ("shifted", "Shifted"), ("iso", "ISO/JIS"), ("layers", "Layers"), ("modifiers", "Modifiers"),
    ("media", "Media"), ("quantum", "Quantum"), ("backlight", "Lighting"), ("boot", "Boot"), ("special", "Special"),
    ("midi_basic", "MIDI"),
];

impl Proto {
    pub fn in_group<'a>(&'a self, group: &'a str) -> impl Iterator<Item = &'static Kc> + 'a {
        self.keycodes.iter().filter(move |k| k.group == group)
    }

    fn layer_ops(&self) -> [(u16, &'static str); 6] {
        [(self.to, "TO"), (self.mo, "MO"), (self.df, "DF"), (self.tg, "TG"), (self.osl, "OSL"), (self.tt, "TT")]
    }

    pub fn layer_keys(&self, layers: usize) -> Vec<(u16, String)> {
        self.layer_ops()
            .iter()
            .flat_map(|&(base, name)| {
                let cap = if name == "TO" && self.to == 0x5000 { 16 } else { 32 };
                (0..layers.min(cap) as u16).map(move |n| (base + n, format!("{name}({n})")))
            })
            .collect()
    }

    pub fn find(&self, id: &str) -> Option<&'static Kc> {
        self.keycodes.iter().find(|k| k.id == id)
    }

    pub fn label(&self, code: u16) -> String {
        if code == 0x5300 {
            return "Apple Fn".into();
        }
        if let Some(k) = self.keycodes.iter().find(|k| k.code == code && !k.masked) {
            return if k.label.is_empty() {
                if code == 0 { String::new() } else { k.id.into() }
            } else {
                k.label.replace('\n', " ")
            };
        }
        for (base, name) in self.layer_ops() {
            if (base..base + 0x20).contains(&code) {
                return format!("{name}({})", code - base);
            }
        }
        if (self.td..self.td + 0x100).contains(&code) {
            return format!("TD({})", code - self.td);
        }
        if (self.macro_..self.macro_.saturating_add(0x80)).contains(&code) {
            return format!("M{}", code - self.macro_);
        }
        if (0x4000..0x5000).contains(&code) {
            return format!("LT({}, {})", (code >> 8) & 0xF, self.label(code & 0xFF));
        }
        if (self.mt..self.mt + 0x2000).contains(&code) {
            return format!("MT({:X}, {})", (code >> 8) & 0x1F, self.label(code & 0xFF));
        }
        if let Some(k) = self.keycodes.iter().find(|k| k.masked && k.code == code & 0xFF00) {
            return k.id.replace("kc", &self.label(code & 0xFF));
        }
        format!("0x{code:04X}")
    }
}

fn alias(short: &str) -> Option<&'static str> {
    Some(match short {
        "LCTL" => "LCTRL",
        "RCTL" => "RCTRL",
        "LSFT" => "LSHIFT",
        "RSFT" => "RSHIFT",
        "RGHT" => "RIGHT",
        "COMM" => "COMMA",
        "ESC" => "ESCAPE",
        "CAPS" => "CAPSLOCK",
        "BSPC" => "BSPACE",
        "SPC" => "SPACE",
        "ENT" => "ENTER",
        "DEL" => "DELETE",
        "MINS" => "MINUS",
        "EQL" => "EQUAL",
        "LBRC" => "LBRACKET",
        "RBRC" => "RBRACKET",
        "BSLS" => "BSLASH",
        "SCLN" => "SCOLON",
        "QUOT" => "QUOTE",
        "SLSH" => "SLASH",
        "GRV" => "GRAVE",
        "PGDN" => "PGDOWN",
        "PSCR" => "PSCREEN",
        "APP" => "APPLICATION",
        "PPLS" => "KP_PLUS",
        "PMNS" => "KP_MINUS",
        _ => return None,
    })
}

fn mod_bits(text: &str) -> Option<u16> {
    let mut bits = 0u16;
    for part in text.split('|') {
        let part = part.trim().to_uppercase();
        let part = part.strip_prefix("MOD_").unwrap_or(&part);
        bits |= match part {
            "LCTL" => 0x01,
            "LSFT" => 0x02,
            "LALT" => 0x04,
            "LGUI" => 0x08,
            "RCTL" => 0x11,
            "RSFT" => 0x12,
            "RALT" => 0x14,
            "RGUI" => 0x18,
            "HYPR" => 0x0F,
            "MEH" => 0x07,
            n => parse_num(n)?,
        };
    }
    Some(bits & 0x1F)
}

fn parse_num(t: &str) -> Option<u16> {
    match t.trim().strip_prefix("0x").or_else(|| t.trim().strip_prefix("0X")) {
        Some(h) => u16::from_str_radix(h, 16).ok(),
        None => t.trim().parse().ok(),
    }
}

fn split_args(t: &str) -> Vec<&str> {
    let (mut depth, mut start, mut out) = (0, 0, Vec::new());
    for (i, ch) in t.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => depth -= 1,
            ',' if depth == 0 => {
                out.push(t[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(t[start..].trim());
    out
}

impl Proto {

    pub fn parse(&self, text: &str) -> Option<u16> {
        let t = text.trim();
        if t.is_empty() {
            return None;
        }
        if t.eq_ignore_ascii_case("QK_APPLE_FN") || t.eq_ignore_ascii_case("AP_FN") || t.eq_ignore_ascii_case("APPLE_FN") {
            return Some(0x5300);
        }
        if let Some(n) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
            if let Ok(v) = u16::from_str_radix(n, 16) {
                return Some(v);
            }
        }
        if let Ok(v) = t.parse::<u16>() {
            return Some(v);
        }
        if split_top(t, '|').len() > 1 || split_top(t, '^').len() > 1 || split_top(t, '&').len() > 1 || split_top(t, '+').len() > 1 || split_top(t, '-').len() > 1 || t.contains("<<") || t.contains(">>") {
            return self.eval_expr(t);
        }
        let up = t.to_uppercase();
        let plain = |id: &str| self.keycodes.iter().find(|k| !k.masked && k.id.eq_ignore_ascii_case(id)).map(|k| k.code);
        let bare = up.strip_prefix("KC_").unwrap_or(&up);
        if let Some(c) = plain(&up).or_else(|| plain(&format!("KC_{bare}"))).or_else(|| alias(bare).and_then(|l| plain(&format!("KC_{l}")))) {
            return Some(c);
        }
        if let Some(n) = up.strip_prefix('M').and_then(|n| n.parse::<u16>().ok()).filter(|n| *n < 128) {
            return Some(self.macro_ + n);
        }
        let open = up.find('(')?;
        if !up.ends_with(')') {
            return None;
        }
        let (name, inner) = (up[..open].trim(), &up[open + 1..up.len() - 1]);
        let args = split_args(inner);
        let layer = |a: &str| parse_num(a).filter(|n| *n < 32);
        match (name, args.as_slice()) {
            ("TO" | "MO" | "DF" | "TG" | "OSL" | "TT", [l]) => {
                let base = self.layer_ops().iter().find(|(_, n)| *n == name)?.0;
                Some(base + layer(l)?)
            }
            ("TD", [n]) => parse_num(n).filter(|n| *n < 256).map(|n| self.td + n),
            ("LT", [l, k]) => Some(0x4000 | (layer(l).filter(|n| *n < 16)? << 8) | (self.parse(k)? & 0xFF)),
            ("MT", [m, k]) => Some(self.mt | (mod_bits(m)? << 8) | (self.parse(k)? & 0xFF)),
            (_, [k]) => {
                let outer = self.keycodes.iter().find(|c| c.masked && c.id.to_uppercase().starts_with(&format!("{name}(")))?;
                Some(outer.code | (self.parse(k)? & 0xFF))
            }
            _ => None,
        }
    }

    fn eval_expr(&self, expr: &str) -> Option<u16> {
        let mut acc = 0u32;
        for or_part in split_top(expr, '|') {
            let mut xor_acc = 0u32;
            for (i, xor_part) in split_top(or_part, '^').into_iter().enumerate() {
                let mut and_acc = u32::MAX;
                for and_part in split_top(xor_part, '&') {
                    let v = self.eval_shift(and_part)?;
                    and_acc &= v;
                }
                if i == 0 { xor_acc = and_acc; } else { xor_acc ^= and_acc; }
            }
            acc |= xor_acc;
        }
        u16::try_from(acc & 0xFFFF).ok()
    }

    fn eval_shift(&self, s: &str) -> Option<u32> {
        if let Some((a, b)) = s.split_once("<<") {
            return Some(self.eval_add(a)?.wrapping_shl(self.eval_add(b)?));
        }
        if let Some((a, b)) = s.split_once(">>") {
            return Some(self.eval_add(a)?.wrapping_shr(self.eval_add(b)?));
        }
        self.eval_add(s)
    }

    fn eval_add(&self, s: &str) -> Option<u32> {
        let s = s.trim();
        if let Some((a, b)) = s.rsplit_once('+') {
            return Some(self.eval_add(a)?.wrapping_add(self.eval_atom(b)?));
        }
        if let Some((a, b)) = s.rsplit_once('-') && !a.trim().is_empty() {
            return Some(self.eval_add(a)?.wrapping_sub(self.eval_atom(b)?));
        }
        self.eval_atom(s)
    }

    fn eval_atom(&self, s: &str) -> Option<u32> {
        let t = s.trim();
        if let Some(inner) = t.strip_prefix('(').and_then(|x| x.strip_suffix(')')) {
            return self.eval_expr(inner).map(u32::from);
        }
        self.parse(t).map(u32::from)
    }
}

fn split_top(s: &str, sep: char) -> Vec<&str> {
    let (mut depth, mut start, mut out) = (0usize, 0, Vec::new());
    for (i, ch) in s.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            c if c == sep && depth == 0 => {
                out.push(s[start..i].trim());
                start = i + ch.len_utf8();
            }
            _ => {}
        }
    }
    out.push(s[start..].trim());
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_follow_the_protocol() {
        let (v5, v6) = (proto(5), proto(6));
        assert_eq!(v6.label(0x04), "A");
        assert_eq!(v6.label(0), "");
        assert_eq!(v6.label(0x5221), "MO(1)");
        assert_eq!(v5.label(0x5101), "MO(1)");
        assert_eq!(v6.label(0x0204), "LSFT(A)");
        assert_eq!(v5.label(0x5F12 + 3), "M3");
        assert_eq!(v6.label(0x7703), "M3");
        assert!(v6.label(0xFFFF).starts_with("0x"));
        assert_eq!(v5.label(0x5C16), v5.find("KC_GESC").unwrap().label.replace('\n', " "));
        assert!(v6.keycodes.len() > 500);
    }

    #[test]
    fn typed_keycodes_parse() {
        let v6 = proto(6);
        assert_eq!(v6.parse("KC_A"), Some(0x04));
        assert_eq!(v6.parse("a"), Some(0x04));
        assert_eq!(v6.parse("MO(1)"), Some(0x5221));
        assert_eq!(v6.parse("LSFT(KC_A)"), Some(0x0204));
        assert_eq!(v6.parse("LT(1, KC_A)"), Some(0x4104));
        assert_eq!(v6.parse("M3"), Some(0x7703));
        assert_eq!(v6.parse("0x5C00"), Some(0x5C00));
        assert_eq!(v6.parse("MT(MOD_LCTL | MOD_LSFT, KC_A)"), Some(v6.mt | (3 << 8) | 4));
        assert_eq!(v6.parse("KC_ESC"), v6.parse("KC_ESCAPE"));
        assert_eq!(v6.parse("KC_BSPC"), v6.parse("KC_BSPACE"));
        assert!(v6.parse("KC_CAPS").is_some());
        assert_eq!(v6.parse("nonsense"), None);
    }
}
