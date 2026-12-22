
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use gpui_kit::*;
use vial_toolbox::{Console, Found, Tool};

use crate::pages::shell;
use crate::ui::{caption, chip, ic, panel, tap};
use crate::{Kind, VialApp};

const CHIPS: [&str; 4] = ["atmega32u4", "atmega16u2", "atmega32u2", "at90usb1286"];

#[derive(Default)]
pub struct ToolboxState {
    pub file: Option<PathBuf>,
    pub found: Vec<Found>,
    pub log: Arc<Mutex<Vec<String>>>,
    pub console: Option<Console>,
    pub flashing: bool,
    pub mcu: Option<&'static str>,
    pub scanning: bool,
}

impl ToolboxState {
    fn say(&self, line: impl Into<String>) {
        if let Ok(mut l) = self.log.lock() {
            l.push(line.into());
        }
    }
}

fn tools_dir() -> Option<PathBuf> {
    dirs::data_local_dir().map(|d| d.join("Vial").join("tools"))
}

const TOOL_FILES: [&str; 14] = [
    "dfu-programmer.exe", "dfu-util.exe", "avrdude.exe", "wb32-dfu-updater_cli.exe", "teensy_loader_cli.exe", "bootloadHID.exe", "hid_bootloader_cli.exe", "mdloader.exe",
    "libusb-0-1-4.dll", "libusb-1.0.dll", "libftdi1.dll", "libhidapi-0.dll", "libwinpthread-1.dll", "drivers.txt",
];
const RAW: &str = "https://raw.githubusercontent.com/qmk/qmk_toolbox/0.3.4/windows/QMK%20Toolbox/Resources/";

fn download(dir: &std::path::Path, files: &[&str], log: &mut dyn FnMut(String)) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("Could not create {}: {e}", dir.display()))?;
    for f in files.iter().filter(|f| !dir.join(f).is_file()) {
        log(format!("Downloading {f}"));
        let resp = ureq::get(&format!("{RAW}{f}")).call().map_err(|e| format!("Could not download {f}: {e}"))?;
        let part = dir.join(format!("{f}.part"));
        let mut file = std::fs::File::create(&part).map_err(|e| e.to_string())?;
        std::io::copy(&mut resp.into_reader(), &mut file).map_err(|e| format!("Could not download {f}: {e}"))?;
        drop(file);
        std::fs::rename(&part, dir.join(f)).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn ensure_tools(tool: Tool, log: &mut dyn FnMut(String)) -> Result<(), String> {
    let dir = tools_dir();
    if vial_toolbox::find_tool(tool, dir.as_deref()).is_some() || tool == Tool::Uf2 {
        return Ok(());
    }
    if !cfg!(windows) {
        return Err(format!("{} is not installed. {}", tool.program().unwrap_or(""), tool.hint()));
    }
    download(&dir.ok_or("No place to keep the tools.")?, &TOOL_FILES, log)
}

impl VialApp {

    pub fn start_toolbox_scan(cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(std::time::Duration::from_secs(2)).await;
                let Ok(go) = this.update(cx, |s, _| s.page == crate::Page::Toolbox && !s.toolbox.flashing && !s.toolbox.scanning) else { break };
                if !go {
                    continue;
                }
                this.update(cx, |s, _| s.toolbox.scanning = true).ok();
                let found = cx.background_executor().spawn(async { vial_toolbox::detect() }).await;
                this.update(cx, |s, cx| {
                    s.toolbox.scanning = false;
                    if s.toolbox.found != found {
                        for f in found.iter().filter(|f| !s.toolbox.found.contains(f)) {
                            s.toolbox.say(format!("Bootloader found: {}", f.name));
                        }
                        s.toolbox.found = found;
                        cx.notify();
                    }
                })
                .ok();
            }
        })
        .detach();
    }

    fn pick_firmware(&mut self, cx: &mut Context<Self>) {
        let task = cx.background_executor().spawn(async { rfd::FileDialog::new().add_filter("Firmware", &["hex", "bin", "uf2"]).pick_file() });
        cx.spawn(async move |this, cx| {
            if let Some(p) = task.await {
                this.update(cx, |s, cx| {
                    s.toolbox.say(format!("Selected {}", p.display()));
                    s.toolbox.file = Some(p);
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }

    fn flash_now(&mut self, cx: &mut Context<Self>) {
        let (Some(file), Some(found)) = (self.toolbox.file.clone(), self.toolbox.found.first().cloned()) else {
            self.say(Kind::Warn, "Pick a firmware file and put a keyboard in bootloader mode first.");
            return;
        };
        self.toolbox.flashing = true;
        let (log, mcu) = (self.toolbox.log.clone(), self.toolbox.mcu);
        let task = cx.background_executor().spawn(async move {
            let sink = log.clone();
            let mut put = |l: String| {
                if let Ok(mut g) = sink.lock() {
                    g.push(l);
                }
            };
            ensure_tools(found.tool, &mut put)?;
            vial_toolbox::flash(&file, &found, mcu, tools_dir().as_deref(), &mut put)
        });
        cx.spawn(async move |this, cx| {
            let r = task.await;
            this.update(cx, |s, cx| {
                s.toolbox.flashing = false;
                match r {
                    Ok(()) => {
                        s.toolbox.say("Flashing finished.");
                        s.say(Kind::Ok, "Firmware flashed.");
                    }
                    Err(e) => {
                        s.toolbox.say(format!("Failed: {e}"));
                        s.say(Kind::Err, e);
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    fn extract_vial_from_firmware(&mut self, cx: &mut Context<Self>) {
        let task = cx.background_executor().spawn(async move {
            let Some(src) = rfd::FileDialog::new().set_title("Select Vial firmware (.bin, .uf2, .hex)").add_filter("Firmware", &["bin", "uf2", "hex"]).pick_file() else { return Ok(None) };
            let raw = std::fs::read(&src).map_err(|e| e.to_string())?;
            let def = vial_core::extract_vial_json_from_firmware(&raw).map_err(|e| e.to_string())?;
            let text = serde_json::to_string_pretty(&def).map_err(|e| e.to_string())?;
            let name = def["name"].as_str().unwrap_or("vial").replace(' ', "_");
            let Some(dst) = rfd::FileDialog::new().set_file_name(format!("{name}_vial.json")).add_filter("Vial definition", &["json"]).save_file() else { return Ok(None) };
            std::fs::write(&dst, format!("{text}\n")).map_err(|e| e.to_string())?;
            Ok::<_, String>(Some(dst))
        });
        cx.spawn(async move |this, cx| {
            let r = task.await;
            this.update(cx, |s, cx| {
                match r {
                    Ok(Some(p)) => {
                        s.toolbox.say(format!("Extracted vial.json to {}", p.display()));
                        s.say(Kind::Ok, format!("Extracted vial.json to {}", p.display()));
                    }
                    Ok(None) => {}
                    Err(e) => {
                        s.toolbox.say(format!("Extract failed: {e}"));
                        s.say(Kind::Err, format!("Could not extract vial.json: {e}"));
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn convert_qmk_folder(&mut self, cx: &mut Context<Self>) {
        let task = cx.background_executor().spawn(async move {
            let Some(dir) = rfd::FileDialog::new().set_title("Select QMK keyboard folder").pick_folder() else { return Ok(None) };
            vial_core::convert_qmk_dir(&dir).map(Some).map_err(|e| e.to_string())
        });
        cx.spawn(async move |this, cx| {
            let r = task.await;
            this.update(cx, |s, cx| {
                match r {
                    Ok(Some(out)) => {
                        s.toolbox.say(format!("Created Vial keymap folder: {}", out.display()));
                        s.say(Kind::Ok, format!("Generated {}", out.display()));
                    }
                    Ok(None) => {}
                    Err(e) => {
                        s.toolbox.say(format!("Convert failed: {e}"));
                        s.say(Kind::Err, format!("Could not convert QMK folder: {e}"));
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn install_tools(&mut self, drivers: bool, cx: &mut Context<Self>) {
        if !cfg!(windows) {
            self.say(Kind::Info, "On Linux, install dfu-programmer, dfu-util and avrdude with your package manager. Add QMK's udev rules so flashing works without root.");
            return;
        }
        self.toolbox.flashing = true;
        let log = self.toolbox.log.clone();
        let task = cx.background_executor().spawn(async move {
            let mut put = |l: String| {
                if let Ok(mut g) = log.lock() {
                    g.push(l);
                }
            };
            let dir = tools_dir().ok_or("No place to keep the tools.")?;
            let mut files: Vec<&str> = TOOL_FILES.to_vec();
            if drivers {
                files.push("qmk_driver_installer.exe");
            }
            download(&dir, &files, &mut put)?;
            if drivers {
                put("Starting the USB driver installer. Accept the Windows prompt.".into());
                let script = format!("Start-Process -FilePath '{}' -ArgumentList '--all','--force','drivers.txt' -WorkingDirectory '{}' -Verb RunAs -Wait", dir.join("qmk_driver_installer.exe").display(), dir.display());
                let mut cmd = std::process::Command::new("powershell");
                cmd.args(["-NoProfile", "-Command", &script]);
                #[cfg(windows)]
                std::os::windows::process::CommandExt::creation_flags(&mut cmd, 0x0800_0000);
                let st = cmd.status().map_err(|e| e.to_string())?;
                if !st.success() {
                    return Err("The driver installer was cancelled or failed.".to_owned());
                }
            }
            Ok::<(), String>(())
        });
        cx.spawn(async move |this, cx| {
            let r = task.await;
            this.update(cx, |s, cx| {
                s.toolbox.flashing = false;
                match r {
                    Ok(()) => {
                        s.toolbox.say(if drivers { "Flash tools and USB drivers are ready." } else { "Flash tools are ready." });
                        s.say(Kind::Ok, "Flash tools installed.");
                    }
                    Err(e) => {
                        s.toolbox.say(format!("Failed: {e}"));
                        s.say(Kind::Err, e);
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    pub fn page_toolbox(&self, cx: &mut Context<Self>, r: (f32, f32, f32, f32)) -> Div {
        let t = self.theme;
        let tb = &self.toolbox;
        let file = tb.file.as_ref().and_then(|p| p.file_name()).map_or("No file chosen".to_owned(), |n| n.to_string_lossy().into_owned());
        let needs_mcu = tb.found.first().is_some_and(|f| matches!(f.tool, Tool::DfuProgrammer | Tool::Teensy) && f.mcu.is_none());
        let mut chips = div().flex().flex_wrap().gap_2();
        if needs_mcu {
            for (i, c) in CHIPS.into_iter().enumerate() {
                chips = chips.child(tap(chip(t, None, c, tb.mcu == Some(c)).id(("mcu", i)), cx, move |s, _| s.toolbox.mcu = Some(c)));
            }
        }
        let status = match tb.found.as_slice() {
            [] => "No keyboard in bootloader mode. Press the keyboard's reset button, or the RESET key, and it appears here.".to_owned(),
            [f, ..] => format!("{} ready{}", f.name, tb.found.get(1).map_or(String::new(), |_| " (flashing the first one)".into())),
        };
        let lines: Vec<String> = tb.log.lock().map(|l| l.iter().rev().take(200).rev().cloned().collect()).unwrap_or_default();
        let mut console = div().id("tb-log").min_h(px(100.0)).flex_1().flex().flex_col().overflow_y_scroll().p_2().rounded_lg().bg(rgba(t.panel())).font_family(crate::ui::MONO);
        for l in lines {
            console = console.child(div().text_xs().text_color(rgba(t.text())).child(l));
        }
        shell(r).child(
            panel(t)
                .id("toolbox-body").overflow_y_scroll()
                .flex_1()
                .flex()
                .flex_col()
                .gap_3()
                .child(caption(t, "FIRMWARE FILE"))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_3()
                        .child(tap(chip(t, Some(ic::OPEN), "Choose file", false).id("tb-open"), cx, |s, cx| s.pick_firmware(cx)))
                        .child(div().flex_1().min_w(px(0.0)).truncate().text_sm().text_color(rgba(t.text())).child(file)),
                )
                .child(caption(t, "KEYBOARD"))
                .child(div().text_sm().text_color(rgba(t.text())).child(status))
                .child(chips)
                .child(
                    div()
                        .flex().flex_wrap()
                        .gap_2()
                        .child(tap(chip(t, Some(ic::PLAY), if tb.flashing { "Flashing…" } else { "Flash" }, !tb.flashing && tb.file.is_some() && !tb.found.is_empty()).id("tb-flash"), cx, |s, cx| if !s.toolbox.flashing { s.flash_now(cx) }))
                        .child(tap(chip(t, Some(ic::DIAG), if tb.console.is_some() { "Stop console" } else { "Show keyboard console" }, tb.console.is_some()).id("tb-console"), cx, |s, _| {
                            s.toolbox.console = if s.toolbox.console.is_some() { None } else { Some(Console::start(s.toolbox.log.clone())) };
                        }))
                        .child(tap(chip(t, Some(ic::SAVE), "Install flash tools", false).id("tb-tools"), cx, |s, cx| if !s.toolbox.flashing { s.install_tools(false, cx) }))
                        .child(tap(chip(t, Some(ic::SAVE), "Install USB drivers", false).id("tb-drivers"), cx, |s, cx| if !s.toolbox.flashing { s.install_tools(true, cx) }))
                        .child(tap(chip(t, Some(ic::OPEN), "Convert QMK -> Vial", false).id("tb-convert"), cx, |s, cx| s.convert_qmk_folder(cx)))
                        .child(tap(chip(t, Some(ic::SAVE), "Extract vial.json", false).id("tb-extract"), cx, |s, cx| s.extract_vial_from_firmware(cx)))
                        .child(tap(chip(t, Some(ic::SYNC), "Clear log", false).id("tb-clear"), cx, |s, _| {
                            if let Ok(mut l) = s.toolbox.log.lock() {
                                l.clear();
                            }
                        })),
                )
                .child(caption(t, "LOG"))
                .child(console),
        )
    }
}
