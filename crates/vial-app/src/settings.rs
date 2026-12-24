
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(PartialEq, Clone, Copy, Debug)]
pub enum WidgetEdge {
    Left,
    Right,
    Top,
    Bottom,
}

impl WidgetEdge {
    pub const ALL: [WidgetEdge; 4] = [WidgetEdge::Left, WidgetEdge::Right, WidgetEdge::Top, WidgetEdge::Bottom];
    pub fn name(self) -> &'static str {
        match self {
            Self::Left => "Left",
            Self::Right => "Right",
            Self::Top => "Top",
            Self::Bottom => "Bottom",
        }
    }
    pub fn next(self) -> Self {
        match self {
            Self::Right => Self::Bottom,
            Self::Bottom => Self::Left,
            Self::Left => Self::Top,
            Self::Top => Self::Right,
        }
    }
}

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

    pub visual_key_picker: bool,

    pub online_definitions: bool,

    pub toolbox: bool,

    pub keypeek: bool,

    pub peek_size: u8,

    pub auto_lock_mins: u16,

    pub win_bounds: Option<[i32; 4]>,

    pub autostart: bool,

    pub tutorial_done: bool,

    pub show_demo: bool,

    pub last_seen_version: String,

    pub star_dismissed: bool,

    pub launch_count: u32,

    pub battery_enabled: bool,

    pub battery_low_pct: u8,

    pub battery_alerts: bool,

    pub battery_tray: bool,

    pub battery_hid_probe: bool,

    pub battery_widget: bool,

    pub battery_widget_edge: WidgetEdge,

    pub battery_widget_pinned: bool,

    pub battery_connect_notice: bool,

    pub battery_listen_only: bool,

    pub battery_names: BTreeMap<String, String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: ThemeMode::Auto,
            lang: Lang::Qwerty,
            auto_update: true,
            show_hex: false,
            visual_key_picker: false,
            online_definitions: false,
            toolbox: true,
            keypeek: false,
            peek_size: 60,
            auto_lock_mins: 0,
            win_bounds: None,
            autostart: false,
            tutorial_done: false,
            show_demo: false,
            last_seen_version: String::new(),
            star_dismissed: false,
            launch_count: 0,
            battery_enabled: true,
            battery_low_pct: 20,
            battery_alerts: true,
            battery_tray: true,
            battery_hid_probe: true,
            battery_widget: true,
            battery_widget_edge: WidgetEdge::Right,
            battery_widget_pinned: false,
            battery_connect_notice: true,
            battery_listen_only: false,
            battery_names: BTreeMap::new(),
        }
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
                "auto_lock_mins" => s.auto_lock_mins = v.parse::<u16>().unwrap_or(0),
                "win_bounds" => {
                    let nums: Vec<i32> = v.split(',').filter_map(|n| n.trim().parse().ok()).collect();
                    if nums.len() == 4 && nums[2] >= 640 && nums[3] >= 480 {
                        s.win_bounds = Some([nums[0], nums[1], nums[2], nums[3]]);
                    }
                }
                "autostart" => s.autostart = v == "true",
                "tutorial_done" => s.tutorial_done = v == "true",
                "show_demo" => s.show_demo = v == "true",
                "online_definitions" => s.online_definitions = v == "true",
                "visual_key_picker" => s.visual_key_picker = v == "true",
                "last_seen_version" => s.last_seen_version = v.to_owned(),
                "star_dismissed" => s.star_dismissed = v == "true",
                "launch_count" => s.launch_count = v.parse::<u32>().unwrap_or(0),
                "battery_enabled" => s.battery_enabled = v != "false",
                "battery_low_pct" => s.battery_low_pct = v.parse::<u8>().unwrap_or(20).clamp(5, 50),
                "battery_alerts" => s.battery_alerts = v != "false",
                "battery_tray" => s.battery_tray = v != "false",
                "battery_hid_probe" => s.battery_hid_probe = v != "false",
                "battery_widget" => s.battery_widget = v != "false",
                "battery_widget_right" => s.battery_widget_edge = if v == "false" { WidgetEdge::Left } else { WidgetEdge::Right },
                "battery_widget_edge" => s.battery_widget_edge = match v { "left" => WidgetEdge::Left, "top" => WidgetEdge::Top, "bottom" => WidgetEdge::Bottom, _ => WidgetEdge::Right },
                "battery_widget_pinned" => s.battery_widget_pinned = v == "true",
                "battery_connect_notice" => s.battery_connect_notice = v != "false",
                "battery_listen_only" => s.battery_listen_only = v == "true",
                _ if k.starts_with("bat_name.") => {
                    let dk = k.trim_start_matches("bat_name.").trim();
                    if !dk.is_empty() && !v.is_empty() {
                        s.battery_names.insert(dk.to_owned(), v.to_owned());
                    }
                }
                _ => {}
            }
        }
        s
    }

    fn render(&self) -> String {
        let theme = match self.theme { ThemeMode::Auto => "auto", ThemeMode::Dark => "dark", ThemeMode::Light => "light" };
        let wb = self.win_bounds.map(|b| format!("win_bounds={},{},{},{}\n", b[0], b[1], b[2], b[3])).unwrap_or_default();
        let mut names = String::new();
        for (k, v) in &self.battery_names {
            let clean = v.replace(['\r', '\n'], " ");
            if !clean.trim().is_empty() {
                names.push_str(&format!("bat_name.{k}={}\n", clean.trim()));
            }
        }
        format!(
            "theme={theme}\nlang={}\nauto_update={}\nshow_hex={}\ntoolbox={}\nkeypeek={}\npeek_size={}\nauto_lock_mins={}\nautostart={}\ntutorial_done={}\nshow_demo={}\nvisual_key_picker={}\nonline_definitions={}\nlast_seen_version={}\nstar_dismissed={}\nlaunch_count={}\nbattery_enabled={}\nbattery_low_pct={}\nbattery_alerts={}\nbattery_tray={}\nbattery_hid_probe={}\nbattery_widget={}\nbattery_widget_edge={}\nbattery_widget_pinned={}\nbattery_connect_notice={}\nbattery_listen_only={}\n{names}{wb}",
            self.lang.name(),
            self.auto_update,
            self.show_hex,
            self.toolbox,
            self.keypeek,
            self.peek_size,
            self.auto_lock_mins,
            self.autostart,
            self.tutorial_done,
            self.show_demo,
            self.visual_key_picker,
            self.online_definitions,
            self.last_seen_version,
            self.star_dismissed,
            self.launch_count,
            self.battery_enabled,
            self.battery_low_pct,
            self.battery_alerts,
            self.battery_tray,
            self.battery_hid_probe,
            self.battery_widget,
            self.battery_widget_edge.name().to_ascii_lowercase(),
            self.battery_widget_pinned,
            self.battery_connect_notice,
            self.battery_listen_only,
        )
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

#[cfg(windows)]
pub fn set_autostart(on: bool) {
    use winreg::{RegKey, enums::HKEY_CURRENT_USER};
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    if let Ok((key, _)) = hkcu.create_subkey("Software\\Microsoft\\CurrentVersion\\Run") {
        if on {
            if let Ok(exe) = std::env::current_exe() {
                let _ = key.set_value("Vial", &format!("\"{}\"", exe.display()));
            }
        } else {
            let _ = key.delete_value("Vial");
        }
    }
}

#[cfg(target_os = "macos")]
pub fn set_autostart(on: bool) {
    let Some(home) = dirs::home_dir() else { return };
    let plist = home.join("Library/LaunchAgents/io.github.ImaEternal.Vial.plist");
    if on {
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = plist.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let body = format!(
                "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\"><dict><key>Label</key><string>io.github.ImaEternal.Vial</string><key>ProgramArguments</key><array><string>{}</string></array><key>RunAtLoad</key><true/></dict></plist>\n",
                exe.display()
            );
            let _ = std::fs::write(plist, body);
        }
    } else {
        let _ = std::fs::remove_file(plist);
    }
}

#[cfg(all(not(windows), not(target_os = "macos")))]
pub fn set_autostart(on: bool) {
    let Some(cfg) = dirs::config_dir() else { return };
    let desktop = cfg.join("autostart/vial.desktop");
    if on {
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = desktop.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let body = format!("[Desktop Entry]\nType=Application\nName=Vial\nExec={}\n", exe.display());
            let _ = std::fs::write(desktop, body);
        }
    } else {
        let _ = std::fs::remove_file(desktop);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips() {
        let s = Settings { theme: ThemeMode::Light, lang: Lang::Dvorak, auto_update: false, show_hex: true, toolbox: false, keypeek: true, peek_size: 45, tutorial_done: true, show_demo: true, ..Settings::default() };
        let back = Settings::parse(&s.render());
        assert_eq!((back.theme, back.lang, back.auto_update, back.show_hex, back.toolbox, back.keypeek, back.tutorial_done, back.show_demo), (ThemeMode::Light, Lang::Dvorak, false, true, false, true, true, true));
        assert_eq!(back.peek_size, 45);
        assert!(!Settings::parse("").visual_key_picker);
        assert!(!Settings::parse("").online_definitions);
        let visual = Settings { visual_key_picker: true, online_definitions: true, ..Settings::default() };
        assert!(Settings::parse(&visual.render()).visual_key_picker);
        assert!(Settings::parse(&visual.render()).online_definitions);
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
