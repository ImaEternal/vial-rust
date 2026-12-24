<p align="center">
  <img src="assets/banner.png" alt="Vial Rust">
</p>

<p align="center">
  <b>A fast native desktop configurator for Vial, VIA, and XAP keyboards.</b><br>
  Built in Rust with GPUI. Remap keys, build macros, control lighting, and flash firmware without Python or Electron.
</p>

<p align="center">
  <a href="https://github.com/ImaEternal/vial-rust/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/ImaEternal/vial-rust?style=flat&color=5b8cff"></a>
  <img alt="Windows" src="https://img.shields.io/badge/Windows-10%2F11-0078d4?style=flat&logo=windows&logoColor=white">
  <img alt="macOS" src="https://img.shields.io/badge/macOS-11%2B-000000?style=flat&logo=apple&logoColor=white">
  <img alt="Linux" src="https://img.shields.io/badge/Linux-x86__64-FCC624?style=flat&logo=linux&logoColor=black">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-2024-000000?style=flat&logo=rust&logoColor=white">
  <img alt="GPUI" src="https://img.shields.io/badge/UI-GPUI-5b8cff?style=flat">
  <img alt="License" src="https://img.shields.io/badge/License-GPL--3.0--or--later-green?style=flat">
  <a href="https://buymeacoffee.com/imaeternal"><img alt="Buy Me a Coffee" src="https://img.shields.io/badge/Buy%20Me%20a%20Coffee-imaeternal-FFDD00?style=flat&logo=buy-me-a-coffee&logoColor=black"></a>
</p>

<p align="center">
  <img src="docs/img/keymap-3d.png" alt="Layered 3D keymap" width="860">
</p>

## Table of Contents

- [Installation](#installation)
  - [Windows](#windows)
  - [macOS](#macos)
  - [Linux](#linux)
- [Quick Start](#quick-start)
- [Features](#features)
  - [Keymap, 3D Layers & Shortcuts](#keymap-3d-layers--shortcuts)
  - [Presets](#presets)
  - [Tester](#tester)
  - [QMK Toolbox & QMK-to-Vial Converter](#qmk-toolbox--qmk-to-vial-converter)
  - [KeyPeek Overlay & Tray](#keypeek-overlay--tray)
  - [VIA, XAP & macOS Apple Fn](#via-xap--macos-apple-fn)
  - [Macros, Lighting & Advanced](#macros-lighting--advanced)
- [Updating](#updating)
- [Development & Architecture](#development--architecture)
- [Support](#support)
- [Credits](#credits)
- [License](#license)

## Installation

Download the latest build for your system:

- **Windows (x64)**  
  https://github.com/ImaEternal/vial-rust/releases/latest/download/Vial-Installer.exe
- **macOS (Universal/ARM64)**  
  https://github.com/ImaEternal/vial-rust/releases/latest/download/Vial-macOS.dmg
- **Linux (x86_64)**  
  https://github.com/ImaEternal/vial-rust/releases/latest/download/vial-linux-x86_64.tar.gz

### Windows

Double-click `Vial-Installer.exe`. It installs per user without asking for administrator rights. Windows 10 and 11 use built-in icon fonts, and the app and installer include the C runtime. Windows 10 uses an opaque background; desktop glass is available on Windows 11 when supported. If Windows SmartScreen warns about an unsigned binary, choose **More info → Run anyway**.

### macOS

Open `Vial-macOS.dmg` and drag **Vial** into **Applications**. Requires macOS 11 or later. Because the app is not notarized with a paid Apple Developer ID, run `xattr -cr /Applications/Vial.app` once in Terminal if macOS says the app is damaged or cannot be opened.

### Linux

```sh
tar xzf vial-linux-x86_64.tar.gz && ./vial-linux-x86_64/install.sh
```

The installer prints one `sudo` command to install `50-vial.rules` so Vial can access USB HID devices and bootloaders without root.

## Quick Start

1. Plug in your Vial, VIA, or XAP keyboard over USB.
2. Launch Vial (new boards are detected automatically without relaunching).
3. Pick a layer and click any key to reassign it—changes save straight to the keyboard.
4. Use `Ctrl+S` (`Cmd+S` on Mac) to back up your `.vil` layout, or `Ctrl+O` (`Cmd+O`) to load a `.vil` or `.json` file.

## Features

### Keymap, 3D Layers & Shortcuts

Resize or maximize the window to fit your screen. The keyboard, controls, and tutorial adjust with it. In **Preferences → Key picker**, choose **Keyboard layout** for a visual keyboard or **Alphabetical** for the original list.

View your keyboard flat in 2D or as a stacked 3D layer view. Hover a layer button to preview it, or click a key to zoom in and engrave its new legend.

- `Ctrl+click` (`Cmd+click`): select multiple keys and assign them together.
- Middle-click / `Ctrl+Z` / `Ctrl+Y`: undo and redo keymap edits.
- `Ctrl+F`: search all keycodes by name.
- `Tab` / `Shift+Tab`: step through keys in visual order.
- `Ctrl+O` / `Ctrl+S` / `Ctrl+P`: open `.vil`/`.json` layouts, save `.vil`, or export a multi-page PDF (including ISO/stepped key outlines and all layout options).
- **Export SVG** & **Export keymap.c**: save clean vector SVG diagrams or QMK C keymap files.
- **Copy / Paste layer**: works both on the same board and across different keyboards by matching physical key positions.

![Switching layers in 3D](docs/img/layers.gif)

![Zoom and engrave](docs/img/zoom.gif)

### Presets

Open **Choose a key → Use cases** to apply ready-made layouts to the active layer: Vim arrows on `H J K L`, a numpad under your right hand, media keys on the F row, Caps Lock as Ctrl or Escape, or disabling Windows keys for gaming.

![Use cases](docs/img/use-cases.gif)

### Tester

- **Typing test**: lights up keys your OS receives.
- **Switch test**: polls the keyboard's switch matrix directly (requires unlocking the board).

![Typing test](docs/img/tester.gif)

### QMK Toolbox & QMK-to-Vial Converter

Built-in bootloader detection and flashing for Atmel DFU, QMK HID, Massdrop, STM32, APM32, GD32V, AT32, Kiibohd, WB32, Teensy, Caterina, bootloadHID, and RP2040 UF2, plus a live firmware debug console. On Windows, Vial downloads the CLI flash tools and runs QMK's USB driver installer on demand. Can be hidden in **Preferences**.

- **Convert QMK -> Vial**: pick any QMK keyboard folder containing `keyboard.json` or `info.json` and Vial generates a ready-to-compile `keymaps/vial/` folder (`vial.json`, `config.h`, `rules.mk`, `keymap.c`, and `README.md`).
- **Extract `vial.json`**: export the active keyboard's `vial.json` directly from the sidebar (`--export-definition <file>` on CLI), or extract the embedded `vial.json` offline from any `.bin`, `.uf2`, or `.hex` Vial firmware file.

![QMK Toolbox](docs/img/toolbox.png)

### KeyPeek Overlay & Tray

Enable **KeyPeek overlay** in **Preferences** to float a click-through mini-keyboard above your taskbar that lights up as you type and fades when idle. Supports live layer tracking with [`keypeek_layer_notify`](https://github.com/srwi/qmk-modules). On Windows, closing the window minimizes to the system tray, and **Start Vial when Windows starts** is available in Preferences.

![Preferences](docs/img/preferences.png)

### VIA, Keychron, XAP & macOS Apple Fn

- **VIA definitions**: non-Vial `0xFF60:0x61` keyboards appear in the sidebar. The app checks saved definitions, built-in Keychron and GMMK3 profiles, and a bundled catalogue of 2,104 official VIA definitions, including older boards. If several layouts share USB IDs, choose the correct one. Optional online lookup downloads the latest official catalogue; successful definitions are saved locally for offline use.
- **Offline recovery**: if no definition exists, use **Recover offline** to read assigned keys on layer 0 without changing the board. Start with a matrix grid or suggested ANSI layout, adjust positions and widths, then review, save, and export the definition. Recovery scans up to 32 rows by 32 columns and reads discovered coordinates individually on every layer. It cannot infer physical case geometry, keys disabled on layer 0, encoders, or custom controls. Full support still needs the original definition.
- **Keychron hardware controls**: supported polling rates, NKRO, debounce, wireless sleep, and Hall-effect profiles live in **Settings → Device**. HE controls include per-key actuation, separate press/release rapid-trigger sensitivity, calibration, and explicit profile saving. **Lighting** reads effect IDs from each board's VIA definition and supports per-key HSV colours and saving when the firmware exposes Keychron RGB.
- **Compatibility**: controls follow firmware capabilities, including the older HE command set. The bundled Keychron definitions cover 279 USB VID/PID pairs. Configure over the board's available raw-HID interface, normally USB; Bluetooth and receiver configuration are not verified. Version 4 HE profiles support DKS, SOCD, toggle keys and controller mappings with editable response curves. Legacy proprietary boards without a supported raw-HID protocol remain unsupported. Battery values are not shown without a verified telemetry source.
- **Split battery & CLI export**: reads split keyboard left/right battery percentages when supported, and supports headless `--export-layout <file>` CLI exports.
- **XAP keyboards**: QMK XAP boards appear with `(XAP)` and read their definition directly from the device.
- **macOS**: supports `Cmd` shortcuts, `Cmd+Q` quit, system dark mode, and the `Apple Fn` (`0x5300` / `AP_FN`) keycode under **Special** for QMK Apple Fn builds or Karabiner Elements workflows.

### Macros, Lighting & Advanced

- **Macros**: text, tap/hold/up/delay steps, per-macro edit icon opening a JSON editor modal (**Copy** / **Replace with clipboard**, compatible with `vial-gui`), and live key recording (holding 200ms+ records `Down` + `Delay` + `Up`).
- **Dynamic entries & settings**: Tap Dance, Combos, Key Overrides, Alt Repeat, and QMK Settings, with **Copy JSON** / **Paste JSON** for bulk editing. QMK settings include plain-language descriptions, numeric units and ranges, labelled adjustment steps, and confirmation before resetting all settings. The tutorial explains these controls and VIA definition recovery.
- **Lighting**: VialRGB, underglow, and backlight controls clamped to firmware maximums.
- **Exports & safety**: `keymap.c` export, transactional `.vil` rollback on write failure, UID mismatch warnings, and configurable idle auto-lock.
- **Wireless battery monitor & edge widget**: tracks battery levels for Bluetooth devices, XInput/PlayStation controllers, Logitech HID++ (with model names), Razer, ATK/VXE/Pulsar/Compx, AULA, and wireless Keychron boards across Windows, macOS, and Linux, with a draggable edge widget (pin, auto-hide in fullscreen, 4-edge snap), tray hover summary, connect/low-battery notices, custom device renaming, and listen-only mode in **Preferences**.
- **Release notes**: shows a centered changelog popup fetched from GitHub Releases after updating, also accessible from **Preferences → What's new**.

![Editing a macro](docs/img/macros.gif)

![Lighting](docs/img/lighting.gif)

![Tap dance](docs/img/tap-dance.png)

![QMK settings](docs/img/qmk-settings.png)

## Updating

Vial checks GitHub Releases on startup (toggleable in **Preferences**). When a new version is out, clicking **Install** downloads the release installer, replaces the old binary, and relaunches Vial.

## Development & Architecture

```
crates/vial-core       Vial/VIA/XAP HID transport, LZMA/XZ definition loader, KLE parser, keycodes
crates/vial-toolbox    Bootloader detection, flash command plans, HID debug console
crates/vial-app        GPUI desktop UI, 2D/3D scene renderer, KeyPeek overlay, tray
crates/vial-installer  Windows self-extracting installer embedding release vial-app.exe
packaging/linux        install.sh, uninstall.sh, .desktop entry, udev rules
packaging/macos        Info.plist and .dmg packaging script
profiles               Built-in VIA JSON layout profiles
```

### Build from source

```sh
cargo test --workspace
cargo run -p vial-app

# Windows installer
cargo build -p vial-app --release
VIAL_PAYLOAD=$PWD/target/release/vial-app.exe cargo build -p vial-installer --release
```

Requires a recent stable Rust toolchain (MSVC build tools on Windows; GTK/HID dev packages in `.github/workflows/release.yml` on Linux; Xcode CLT on macOS).

Refresh the bundled VIA catalogue with `python tools/update-via-catalog.py`. Pass a commit as the first argument to reproduce a specific snapshot; the bundled index records its source revision.

## Support

If Vial Rust is useful to you, you can support the project at [buymeacoffee.com/imaeternal](https://buymeacoffee.com/imaeternal).

## Credits

- [vial-kb/vial-gui](https://github.com/vial-kb/vial-gui) for the original Vial application and protocol (GPL-2.0-or-later).
- [the-via/keyboards](https://github.com/the-via/keyboards) for the bundled VIA definition catalogue (GPL-3.0; license included in `crates/vial-core/data/VIA-LICENSE`).
- [GPUI](https://gpui.rs) for the GPU UI framework.
- [KeyPeek](https://github.com/srwi/keypeek) for the live-layer overlay protocol.
- [QMK Toolbox](https://github.com/qmk/qmk_toolbox) for bootloader IDs and flash commands.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
