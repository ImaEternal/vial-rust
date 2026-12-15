
use std::path::PathBuf;

#[derive(PartialEq, Clone, Copy, Debug)]
pub enum ThemeMode {
    Auto,
    Dark,
    Light,
}

#[derive(PartialEq, Clone, Copy, Debug)]
pub enum Lang {
    Qwerty,
    Azerty,
    Qwertz,
    Dvorak,
    Colemak,
}

impl Lang {
    pub const ALL: [Lang; 5] = [Lang::Qwerty, Lang::Azerty, Lang::Qwertz, Lang::Dvorak, Lang::Colemak];
    pub fn name(self) -> &'static str {
        match self {
            Lang::Qwerty => "QWERTY",
            Lang::Azerty => "AZERTY",
            Lang::Qwertz => "QWERTZ",
            Lang::Dvorak => "Dvorak",
            Lang::Colemak => "Colemak",
        }
    }

    fn rows(self) -> [&'static str; 3] {
        match self {
            Lang::Qwerty => ["QWERTYUIOP", "ASDFGHJKL;", "ZXCVBNM"],
            Lang::Azerty => ["AZERTYUIOP", "QSDFGHJKLM", "WXCVBN,"],
            Lang::Qwertz => ["QWERTZUIOP", "ASDFGHJKL;", "YXCVBNM"],
            Lang::Dvorak => ["',.PYFGCRL", "AOEUIDHTNS", ";QJKXBM"],
            Lang::Colemak => ["QWFPGJLUY;", "ARSTDHNEIO", "ZXCVBKM"],
        }
    }

    pub fn relabel(self, code: u16) -> Option<String> {
        if self == Lang::Qwerty {
            return None;
        }

        let qwerty = "QWERTYUIOPASDFGHJKL;ZXCVBNM";
        let pos = |ch: char| qwerty.find(ch);
        let physical = match code {
            0x04..=0x1D => char::from(b'A' + (code - 0x04) as u8),
            0x33 => ';',
            _ => return None,
        };
        let i = pos(physical)?;
        let [a, b, c] = self.rows();
        let all: Vec<char> = a.chars().chain(b.chars()).chain(c.chars()).collect();
        all.get(i).map(|ch| ch.to_string())
    }
}

#[derive(Clone, Debug)]
pub struct Settings {
    pub theme: ThemeMode,
    pub lang: Lang,

    pub auto_update: bool,

    pub show_hex: bool,

    pub toolbox: bool,

    pub keypeek: bool,

    pub peek_size: u8,
}

impl Default for Settings {
    fn default() -> Self {
        Self { theme: ThemeMode::Auto, lang: Lang::Qwerty, auto_update: true, show_hex: false, toolbox: true, keypeek: false, peek_size: 60 }
    }
}

fn path() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join("Vial").join("settings"))
}

impl Settings {
    pub fn load() -> Self {
        let text = path().and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
        Self::parse(&text)
    }

    fn parse(text: &str) -> Self {
        let mut s = Self::default();
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            let (k, v) = (k.trim(), v.trim());
            match k {
                "theme" => s.theme = match v { "dark" => ThemeMode::Dark, "light" => ThemeMode::Light, _ => ThemeMode::Auto },
                "lang" => s.lang = Lang::ALL.into_iter().find(|l| l.name().eq_ignore_ascii_case(v)).unwrap_or(Lang::Qwerty),
                "auto_update" => s.auto_update = v != "false",
                "show_hex" => s.show_hex = v == "true",
                "toolbox" => s.toolbox = v != "false",
                "keypeek" => s.keypeek = v == "true",
                "peek_size" => s.peek_size = v.parse::<u8>().unwrap_or(60).clamp(30, 95),
                _ => {}
            }
        }
        s
    }

    fn render(&self) -> String {
        let theme = match self.theme { ThemeMode::Auto => "auto", ThemeMode::Dark => "dark", ThemeMode::Light => "light" };
        format!("theme={theme}\nlang={}\nauto_update={}\nshow_hex={}\ntoolbox={}\nkeypeek={}\npeek_size={}\n", self.lang.name(), self.auto_update, self.show_hex, self.toolbox, self.keypeek, self.peek_size)
    }

    pub fn save(&self) {
        if let Some(p) = path() {
            if let Some(dir) = p.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = std::fs::write(p, self.render());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips() {
        let s = Settings { theme: ThemeMode::Light, lang: Lang::Dvorak, auto_update: false, show_hex: true, toolbox: false, keypeek: true, peek_size: 45 };
        let back = Settings::parse(&s.render());
        assert_eq!((back.theme, back.lang, back.auto_update, back.show_hex, back.toolbox, back.keypeek), (ThemeMode::Light, Lang::Dvorak, false, true, false, true));
        assert_eq!(back.peek_size, 45);
    }

    #[test]
    fn layouts_move_letters() {
        assert_eq!(Lang::Azerty.relabel(0x14), Some("A".into()));
        assert_eq!(Lang::Dvorak.relabel(0x1A), Some(",".into()));
        assert_eq!(Lang::Qwerty.relabel(0x14), None);
        assert_eq!(Lang::Colemak.relabel(0x08), Some("F".into()));
        assert_eq!(Lang::Qwertz.relabel(0x1D), Some("Y".into()));
        assert_eq!(Lang::Azerty.relabel(0x2C), None);
    }
}
