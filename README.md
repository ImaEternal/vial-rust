<p align="center">
  <img src="assets/banner.png" alt="Vial Rust">
</p>

<p align="center">
  <b>A Rust rewrite of <a href="https://github.com/vial-kb/vial-gui">vial-gui</a>, the open-source keyboard configurator.</b><br>
  Glass UI, 2D and layered 3D views, a live typing overlay, a firmware flasher and a tray icon. Runs on Windows and Linux.
</p>

<p align="center">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-2024-orange?logo=rust">
  <img alt="UI" src="https://img.shields.io/badge/UI-GPUI-5b8cff">
  <img alt="Platforms" src="https://img.shields.io/badge/Windows%20%7C%20Linux-supported-0078d4">
  <img alt="License" src="https://img.shields.io/badge/license-GPL--3.0--or--later-green">
</p>

<p align="center">
  <img src="docs/img/keymap-3d.png" alt="Layered 3D keymap" width="860">
</p>

## Install

| System | Download | How |
|---|---|---|
| Windows 10/11 | `Vial-Installer.exe` from [Releases](../../releases/latest) | Double-click it. It installs for your user only and doesn't ask for admin rights. |
| Linux x86-64 | `vial-linux-x86_64.tar.gz` from [Releases](../../releases/latest) | `tar xzf vial-linux-x86_64.tar.gz && ./vial-linux-x86_64/install.sh` |

On Linux the installer prints one `sudo` command. Run it once. It adds a udev rule so Vial can talk to your keyboard and flash it without root.

After that Vial updates itself. See [Updates](#updates).

## What it does

### Layers and keys

You can view the keymap flat or as a 3D stack of layers. Pick a layer and it rises to the top of the stack while its legends fade in. Every layer keeps its legends, so nothing goes blank while you switch.

![Switching layers in 3D](docs/img/layers.gif)

Click a key and the view zooms in on it. The rest dims behind a lime frame and the new legend is engraved onto the key. Scroll to zoom and press `Esc` to go back. If you click a key on a lower layer, that layer comes to the top first, so a click never edits a layer you weren't looking at.

![Zoom and engrave](docs/img/zoom.gif)

### Use cases

Common layouts are ready made. Open **Choose a key → Use cases** and apply one to the selected layer: Vim arrows on `H J K L`, a number pad under the right hand, media keys on the F row, Caps Lock as Ctrl or Escape, or no Windows keys for gaming.

**Reset layer** puts a layer back the way it was when you connected. It asks twice.

![Use cases](docs/img/use-cases.gif)

![Use cases in the picker](docs/img/use-cases.png)

### Tester

The tester tab has two tests:

- **Typing test** shows the keys your computer receives and keeps them lit until you clear them.
- **Switch test** reads the keyboard's own switch matrix. The keyboard has to be unlocked.

![Typing test](docs/img/tester.gif)

![Tester](docs/img/tester.png)

### QMK Toolbox

Flashing is built in, so you don't need a second program. Vial finds keyboards sitting in a bootloader (Atmel DFU, QMK HID, Massdrop, STM32, APM32, GD32V, AT32, Kiibohd, WB32, Teensy, Caterina, bootloadHID, RP2040 UF2), picks the right command, runs it and shows the output. It can also show the firmware's debug console.

You can hide the tab in **Preferences**. On Windows, Vial downloads the same flashing programs QMK Toolbox ships (`dfu-programmer`, `dfu-util`, `avrdude`, `hid_bootloader_cli`, `mdloader`, `wb32-dfu-updater_cli`, `teensy_loader_cli`, `bootloadHID`) the first time you flash, or when you press **Install flash tools**. **Install USB drivers** runs QMK's driver installer, which DFU bootloaders need once. On Linux, install the programs with your package manager. UF2 boards need nothing extra.

![QMK Toolbox](docs/img/toolbox.png)

### Preferences

Key labels for QWERTY, AZERTY, QWERTZ, Dvorak and Colemak (the keys still send the same codes), hex codes under the legends, the Toolbox switch and the update settings. Light or dark follows your system.

![Preferences](docs/img/preferences.png)

### KeyPeek overlay and tray

Turn on **KeyPeek overlay** in Preferences and your keyboard's keys float above the taskbar, centred on the screen. You only see the keys. There's no panel or title bar, and mouse clicks go straight through. Keys light up lime as you type, and the overlay fades out a moment after you stop and comes back when you type again. A size slider in Preferences shows a live preview of where it will sit.

The overlay stays hidden while Vial's own window is in front and in full-screen games and apps. Once enabled it keeps running in the background, including from the tray. It uses the same layout and legends as the editor, with a glass effect on the lit keys.

- It works with any connected keyboard and follows the keys you hold on the computer (the base layer).
- With the [`keypeek_layer_notify`](https://github.com/srwi/qmk-modules) firmware module it also follows layer changes live, and transparent keys resolve through the layers below. Preferences has a button that copies the four setup steps. The idea comes from [KeyPeek](https://github.com/srwi/keypeek). This is a Rust version in Vial's style.

On Windows, closing the window sends Vial to the system tray. Click the tray icon to bring it back, or right-click for Show, Preferences, Check for updates and Quit.

### VIA-only keyboards

Boards that run plain VIA firmware work through layout profiles. A profile is a JSON file, either built in (the `profiles/` folder) or in your own `Vial/profiles` folder. See [profiles/README.md](profiles/README.md) to add one.

### XAP keyboards

Boards running QMK's experimental XAP firmware show up in the device list with "(XAP)" after the name. Vial reads the layout from the board itself, so no profile is needed. You can view and change keys. Writes need the board unlocked: hold the unlock keys when asked, then try again.

### Macros

Build a macro from steps: type text, tap keys, hold and release keys, wait, or record keys straight from your keyboard. **Paste as text** adds whatever is on your clipboard as a new step, and `Ctrl+V` pastes into a text step. A meter shows how much of the board's macro space you have used.

![Editing a macro](docs/img/macros.gif)

![Macros page](docs/img/macros.png)

### Lighting

VialRGB, underglow and backlight live on one page. Brightness stops at the maximum your keyboard reports, and nothing above it is written.

![Lighting](docs/img/lighting.gif)

![Lighting page](docs/img/lighting.png)

### Tap dance, combos and the rest

One key, up to four actions, depending on how you tap or hold it. Combos, key overrides, alt repeat and QMK settings each have their own page.

![Tap dance](docs/img/tap-dance.png)

![Combos](docs/img/combos.png)

![Key overrides](docs/img/key-overrides.png)

![QMK settings](docs/img/qmk-settings.png)

### Everything else

Keymap, macros (with key recording), tap dance, combos, key overrides, alt repeat, QMK settings, lighting (VialRGB, underglow, backlight), unlock and lock, `.vil` save and load, a printable PDF of every layer, layout options, and an `Any` box that accepts typed keycodes such as `LCTL(KC_C)` or `MO(1)`.

## Updates

Vial checks the latest GitHub release each time it starts. You can turn that off. If there's a newer version, a prompt offers to install it with **Install** or **Later**, and the same option lives in **Preferences**. Installing downloads the installer for your system, starts it and closes Vial. The installer ends every running copy of Vial, including one hidden in the tray, replaces the app, removes files left by older versions and reopens Vial.

## Status

| Area | State |
|---|---|
| Connection, definition, keymap, layout options | verified on hardware |
| Macros, tap dance, combos, overrides, alt repeat, QMK settings, lighting, unlock, switch test | byte-level tests; writes not yet verified on hardware |
| Layer presets, Reset layer | checked on the demo keyboard; hardware writes use the same path as key edits |
| KeyPeek overlay, tray menu | typing overlay and close-to-tray checked; not yet tried with KeyPeek firmware or the tray menu |
| QMK Toolbox | flashing checked on an ATmega32U4 DFU board; other bootloaders only have unit-tested flash plans |
| VIA-only keyboards | unit-tested with a mock board; not yet tried on hardware |
| XAP keyboards | unit-tested with a mock board; not yet tried on hardware |
| Windows installer and updater | working |
| Linux build, installer and updater | built by CI; not yet run on a real Linux desktop (no glass backdrop there, and icons are plain symbols) |

## Project layout

```
crates/vial-core       Vial/VIA protocol: HID transport, definition, KLE parser, keymap
crates/vial-toolbox    Bootloader detection, flash commands, firmware console
crates/vial-app        GPUI application
crates/vial-installer  Windows installer that embeds the release app
packaging/linux        install.sh, desktop entry, udev rules
profiles               Layout profiles for VIA-only keyboards
```

## Build

```sh
cargo test -p vial-core -p vial-toolbox
cargo run  -p vial-app

# Windows installer (embeds the release app)
cargo build -p vial-app --release
VIAL_PAYLOAD=$PWD/target/release/vial-app.exe cargo build -p vial-installer --release
```

You need a recent stable Rust toolchain. On Windows that also means the MSVC build tools. On Linux, the package list is in `.github/workflows/release.yml`.

## Credits

- [vial-kb/vial-gui](https://github.com/vial-kb/vial-gui) for the original application and protocol (GPL-2.0-or-later).
- [GPUI](https://gpui.rs), Zed's GPU UI framework.
- [KeyPeek](https://github.com/srwi/keypeek) for the live-layer protocol the overlay speaks.
- [QMK Toolbox](https://github.com/qmk/qmk_toolbox) for the bootloader IDs and flash commands the toolbox tab follows.

## License

GPL-3.0-or-later. vial-gui is GPL-2.0-or-later, which allows this. See [LICENSE](LICENSE).
