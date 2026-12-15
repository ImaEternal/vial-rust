
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

mod console;
pub use console::Console;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tool {
    DfuProgrammer,
    DfuUtil,
    Wb32,
    Teensy,
    BootloadHid,
    Avrdude,
    HidBootloader,
    MdLoader,
    Uf2,
}

impl Tool {
    pub fn program(self) -> Option<&'static str> {
        Some(match self {
            Tool::DfuProgrammer => "dfu-programmer",
            Tool::DfuUtil => "dfu-util",
            Tool::Wb32 => "wb32-dfu-updater_cli",
            Tool::Teensy => "teensy_loader_cli",
            Tool::BootloadHid => "bootloadHID",
            Tool::Avrdude => "avrdude",
            Tool::HidBootloader => "hid_bootloader_cli",
            Tool::MdLoader => "mdloader",
            Tool::Uf2 => return None,
        })
    }

    pub fn hint(self) -> &'static str {
        match self {
            Tool::DfuProgrammer => "Install dfu-programmer (winget install dfu-programmer, or your package manager).",
            Tool::DfuUtil => "Install dfu-util (https://dfu-util.sourceforge.net, or your package manager).",
            Tool::Wb32 => "Get wb32-dfu-updater_cli from https://github.com/WestberryTech/wb32-dfu-updater.",
            Tool::Teensy => "Get teensy_loader_cli from https://www.pjrc.com/teensy/loader_cli.html.",
            Tool::BootloadHid => "Get bootloadHID from https://www.obdev.at/products/vusb/bootloadhid.html.",
            Tool::Avrdude => "Install avrdude (winget install avrdude, or your package manager).",
            Tool::HidBootloader => "Use Install flash tools in the QMK Toolbox tab.",
            Tool::MdLoader => "Use Install flash tools in the QMK Toolbox tab.",
            Tool::Uf2 => "",
        }
    }

    pub fn accepts(self) -> &'static [&'static str] {
        match self {
            Tool::DfuProgrammer | Tool::Teensy | Tool::BootloadHid | Tool::Avrdude | Tool::HidBootloader => &["hex"],
            Tool::DfuUtil | Tool::Wb32 | Tool::MdLoader => &["bin"],
            Tool::Uf2 => &["uf2"],
        }
    }
}

pub struct Bootloader {
    pub name: &'static str,
    pub vid: u16,
    pub pid: u16,
    pub tool: Tool,

    pub mcu: Option<&'static str>,
}

const fn b(name: &'static str, vid: u16, pid: u16, tool: Tool, mcu: Option<&'static str>) -> Bootloader {
    Bootloader { name, vid, pid, tool, mcu }
}

pub const TABLE: &[Bootloader] = &[
    b("Atmel DFU (AT90USB162)", 0x03EB, 0x2FFA, Tool::DfuProgrammer, Some("at90usb162")),
    b("Atmel DFU (ATmega8U2)", 0x03EB, 0x2FEE, Tool::DfuProgrammer, Some("atmega8u2")),
    b("Atmel DFU (AT90USB82)", 0x03EB, 0x2FF7, Tool::DfuProgrammer, Some("at90usb82")),
    b("QMK HID bootloader", 0x03EB, 0x2067, Tool::HidBootloader, None),
    b("Massdrop / SAM-BA bootloader", 0x03EB, 0x6124, Tool::MdLoader, None),
    b("STM32duino bootloader", 0x1EAF, 0x0003, Tool::DfuUtil, None),
    b("Caterina (Arduino Leonardo, Arduino.org)", 0x2A03, 0x0036, Tool::Avrdude, Some("atmega32u4")),
    b("Caterina (Arduino Micro, Arduino.org)", 0x2A03, 0x0037, Tool::Avrdude, Some("atmega32u4")),
    b("Caterina (SparkFun Pro Micro 5V, old)", 0x1B4F, 0x9204, Tool::Avrdude, Some("atmega32u4")),
    b("Caterina (SparkFun Pro Micro 3.3V, old)", 0x1B4F, 0x9206, Tool::Avrdude, Some("atmega32u4")),
    b("Atmel DFU (ATmega16U2)", 0x03EB, 0x2FEF, Tool::DfuProgrammer, Some("atmega16u2")),
    b("Atmel DFU (ATmega32U2)", 0x03EB, 0x2FF0, Tool::DfuProgrammer, Some("atmega32u2")),
    b("Atmel DFU (ATmega16U4)", 0x03EB, 0x2FF3, Tool::DfuProgrammer, Some("atmega16u4")),
    b("Atmel DFU (ATmega32U4)", 0x03EB, 0x2FF4, Tool::DfuProgrammer, Some("atmega32u4")),
    b("Atmel DFU (AT90USB64)", 0x03EB, 0x2FF9, Tool::DfuProgrammer, Some("at90usb646")),
    b("Atmel DFU (AT90USB128)", 0x03EB, 0x2FFB, Tool::DfuProgrammer, Some("at90usb1286")),
    b("STM32 DFU", 0x0483, 0xDF11, Tool::DfuUtil, None),
    b("APM32 DFU", 0x314B, 0x0106, Tool::DfuUtil, None),
    b("GD32V DFU", 0x28E9, 0x0189, Tool::DfuUtil, None),
    b("AT32 DFU", 0x2E3C, 0xDF11, Tool::DfuUtil, None),
    b("Kiibohd DFU", 0x1C11, 0xB007, Tool::DfuUtil, None),
    b("WB32 DFU", 0x342D, 0xDFA0, Tool::Wb32, None),
    b("Teensy (HalfKay)", 0x16C0, 0x0478, Tool::Teensy, Some("atmega32u4")),
    b("HID bootloader (bootloadHID)", 0x16C0, 0x05DF, Tool::BootloadHid, None),
    b("Caterina (Arduino Leonardo/Micro)", 0x2341, 0x0036, Tool::Avrdude, Some("atmega32u4")),
    b("Caterina (Arduino Micro)", 0x2341, 0x0037, Tool::Avrdude, Some("atmega32u4")),
    b("Caterina (SparkFun Pro Micro 3.3V)", 0x1B4F, 0x9203, Tool::Avrdude, Some("atmega32u4")),
    b("Caterina (SparkFun Pro Micro 5V)", 0x1B4F, 0x9205, Tool::Avrdude, Some("atmega32u4")),
    b("Caterina (SparkFun LilyPad)", 0x1B4F, 0x9207, Tool::Avrdude, Some("atmega32u4")),
    b("Caterina (Adafruit Feather 32u4)", 0x239A, 0x000C, Tool::Avrdude, Some("atmega32u4")),
    b("RP2040 bootloader (UF2)", 0x2E8A, 0x0003, Tool::Uf2, None),
];

#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub name: String,
    pub vid: u16,
    pub pid: u16,
    pub tool: Tool,
    pub mcu: Option<&'static str>,

    pub port: Option<String>,

    pub drive: Option<PathBuf>,
}

pub fn detect() -> Vec<Found> {
    let mut out = Vec::new();
    let ports = serialport::available_ports().unwrap_or_default();
    if let Ok(devs) = nusb::list_devices() {
        for d in devs {
            let Some(bl) = TABLE.iter().find(|t| t.vid == d.vendor_id() && t.pid == d.product_id()) else { continue };
            let port = ports.iter().find_map(|p| match &p.port_type {
                serialport::SerialPortType::UsbPort(u) if u.vid == bl.vid && u.pid == bl.pid => Some(p.port_name.clone()),
                _ => None,
            });
            out.push(Found { name: bl.name.to_owned(), vid: bl.vid, pid: bl.pid, tool: bl.tool, mcu: bl.mcu, port, drive: None });
        }
    }
    for drive in uf2_drives() {
        if !out.iter().any(|f| f.drive.as_ref() == Some(&drive)) {
            out.push(Found { name: format!("UF2 drive {}", drive.display()), vid: 0, pid: 0, tool: Tool::Uf2, mcu: None, port: None, drive: Some(drive) });
        }
    }

    let has_drive = out.iter().any(|f| f.drive.is_some());
    out.retain(|f| !(f.tool == Tool::Uf2 && f.drive.is_none() && has_drive));
    out
}

pub fn uf2_drives() -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = Vec::new();
    if cfg!(windows) {
        roots.extend((b'A'..=b'Z').map(|c| PathBuf::from(format!("{}:\\", c as char))));
    } else {
        let user = std::env::var("USER").unwrap_or_default();
        for base in [format!("/media/{user}"), format!("/run/media/{user}"), "/mnt".to_owned(), "/Volumes".to_owned()] {
            if let Ok(rd) = std::fs::read_dir(base) {
                roots.extend(rd.flatten().map(|e| e.path()));
            }
        }
    }
    roots.into_iter().filter(|r| r.join("INFO_UF2.TXT").exists()).collect()
}

pub fn find_tool(tool: Tool, tools_dir: Option<&Path>) -> Option<PathBuf> {
    let name = tool.program()?;
    let exe = if cfg!(windows) { format!("{name}.exe") } else { name.to_owned() };
    let dirs = std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect::<Vec<_>>()).unwrap_or_default();
    dirs.into_iter().chain(tools_dir.map(Path::to_path_buf)).map(|d| d.join(&exe)).find(|p| p.is_file())
}

#[derive(Debug, PartialEq)]
pub struct Step {
    pub program: String,
    pub args: Vec<String>,
}

fn step(program: &str, args: &[&str]) -> Step {
    Step { program: program.to_owned(), args: args.iter().map(|a| (*a).to_owned()).collect() }
}

pub fn plan(file: &Path, found: &Found, mcu_override: Option<&str>) -> Result<Vec<Step>, String> {
    let ext = file.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    if !found.tool.accepts().contains(&ext.as_str()) {
        return Err(format!("{} needs a .{} file, but you picked a .{ext} file.", found.name, found.tool.accepts().join(" or .")));
    }
    let f = file.to_string_lossy().into_owned();
    let mcu = mcu_override.or(found.mcu);
    Ok(match found.tool {
        Tool::DfuProgrammer => {
            let m = mcu.ok_or("Pick the chip first.")?;
            vec![step("dfu-programmer", &[m, "erase", "--force"]), step("dfu-programmer", &[m, "flash", "--force", &f]), step("dfu-programmer", &[m, "reset"])]
        }
        Tool::DfuUtil => vec![step("dfu-util", &["-a", "0", "-d", &format!("{:04X}:{:04X}", found.vid, found.pid), "-s", "0x08000000:leave", "-D", &f])],
        Tool::Wb32 => vec![step("wb32-dfu-updater_cli", &["-t", "-s", "0x08000000", "-D", &f])],
        Tool::Teensy => vec![step("teensy_loader_cli", &[&format!("-mmcu={}", mcu.ok_or("Pick the chip first.")?), "-w", "-v", &f])],
        Tool::BootloadHid => vec![step("bootloadHID", &["-r", &f])],
        Tool::Avrdude => {
            let port = found.port.clone().ok_or("The bootloader's serial port is not visible yet. Wait a second and try again.")?;
            vec![step("avrdude", &["-p", mcu.unwrap_or("atmega32u4"), "-c", "avr109", "-P", &port, "-U", &format!("flash:w:{f}:i")])]
        }
        Tool::HidBootloader => vec![step("hid_bootloader_cli", &[&format!("-mmcu={}", mcu.unwrap_or("atmega32u4")), "-w", "-v", &f])],
        Tool::MdLoader => vec![step("mdloader", &["--first", "--download", &f, "--restart"])],
        Tool::Uf2 => vec![],
    })
}

pub fn flash(file: &Path, found: &Found, mcu_override: Option<&str>, tools_dir: Option<&Path>, log: &mut dyn FnMut(String)) -> Result<(), String> {
    if found.tool == Tool::Uf2 {
        let drive = found.drive.as_ref().ok_or("The UF2 drive is not mounted. Wait a moment and try again.")?;
        let dest = drive.join(file.file_name().ok_or("Bad file name.")?);
        log(format!("Copying {} to {}", file.display(), drive.display()));
        std::fs::copy(file, dest).map_err(|e| format!("Could not copy: {e}"))?;
        log("Done. The keyboard restarts by itself.".into());
        return Ok(());
    }
    let steps = plan(file, found, mcu_override)?;
    for s in steps {
        let exe = find_tool(found.tool, tools_dir).ok_or_else(|| format!("{} is not installed. {}", found.tool.program().unwrap_or(""), found.tool.hint()))?;
        log(format!("> {} {}", s.program, s.args.join(" ")));

        match run(&exe, &s.args, log) {
            Err(_) if s.args.last().is_some_and(|a| a == "reset") => log("The keyboard restarted.".into()),
            r => r?,
        }
    }
    Ok(())
}

fn run(exe: &Path, args: &[String], log: &mut dyn FnMut(String)) -> Result<(), String> {
    let mut cmd = Command::new(exe);
    cmd.args(args).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut cmd, 0x0800_0000);
    let mut child = cmd.spawn().map_err(|e| format!("Could not start {}: {e}", exe.display()))?;
    let err = child.stderr.take().map(|s| std::thread::spawn(move || BufReader::new(s).lines().map_while(Result::ok).collect::<Vec<_>>()));
    if let Some(out) = child.stdout.take() {
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            log(line);
        }
    }
    for line in err.and_then(|h| h.join().ok()).unwrap_or_default() {
        log(line);
    }
    let status = child.wait().map_err(|e| e.to_string())?;
    if status.success() { Ok(()) } else { Err(format!("{} stopped with an error ({status}).", exe.display())) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(tool: Tool, mcu: Option<&'static str>) -> Found {
        Found { name: "x".into(), vid: 0x0483, pid: 0xDF11, tool, mcu, port: Some("COM5".into()), drive: None }
    }

    #[test]
    fn dfu_programmer_erases_flashes_and_resets() {
        let p = plan(Path::new("fw.hex"), &found(Tool::DfuProgrammer, Some("atmega32u4")), None).unwrap();
        assert_eq!(p.len(), 3);
        assert_eq!(p[1].args, ["atmega32u4", "flash", "--force", "fw.hex"]);
    }

    #[test]
    fn dfu_util_uses_the_usb_id() {
        let p = plan(Path::new("fw.bin"), &found(Tool::DfuUtil, None), None).unwrap();
        assert!(p[0].args.contains(&"0483:DF11".to_owned()));
    }

    #[test]
    fn wrong_file_type_is_explained() {
        let e = plan(Path::new("fw.hex"), &found(Tool::DfuUtil, None), None).unwrap_err();
        assert!(e.contains(".bin"));
    }

    #[test]
    fn caterina_needs_a_port() {
        let mut f = found(Tool::Avrdude, Some("atmega32u4"));
        f.port = None;
        assert!(plan(Path::new("fw.hex"), &f, None).is_err());
    }

    #[test]
    fn table_has_unique_ids() {
        for (i, a) in TABLE.iter().enumerate() {
            assert!(TABLE.iter().skip(i + 1).all(|b| (a.vid, a.pid) != (b.vid, b.pid)), "{}", a.name);
        }
    }
}
