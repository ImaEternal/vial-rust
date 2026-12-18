<p align="center">
  <img src="assets/banner.png" alt="Vial Rust">
</p>

<p align="center">
  <b>A fast, lightweight desktop app to remap your keyboard, set up macros, and control RGB lighting.</b><br>
  Replaces the old Python Vial app with a single native program for Windows, Linux, and macOS.
</p>

<p align="center">
  <a href="https://github.com/ImaEternal/vial-rust/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/ImaEternal/vial-rust?color=5b8cff"></a>
  <img alt="Platforms" src="https://img.shields.io/badge/Windows%20%7C%20Linux%20%7C%20macOS-supported-0078d4">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-2024-orange?logo=rust">
  <img alt="UI" src="https://img.shields.io/badge/UI-GPUI-5b8cff">
  <img alt="License" src="https://img.shields.io/badge/license-GPL--3.0--or--later-green">
</p>

<p align="center">
  <img src="docs/img/keymap-3d.png" alt="Layered 3D keymap" width="860">
</p>

## What this is

Most custom mechanical keyboards let you change what every key does without needing to write code or reflash firmware every time. Vial is the app that talks to your keyboard over USB so you can swap keys, build shortcuts, record macros, and change lighting on the spot. Your changes are saved straight onto the keyboard itself, so they work on any computer you plug it into.

This is a ground-up Rust rewrite of the original Python `vial-gui` app. It starts fast, needs no Python or extra runtime installed, and works with Vial, VIA, and XAP keyboards.

## Install

| System | Download | How |
|---|---|---|
| Windows 10/11 | `Vial-Installer.exe` from [Releases](../../releases/latest) | Double-click it. Installs for your user only, no admin prompt. |
| macOS 11+ | `Vial-macOS.dmg` from [Releases](../../releases/latest) | Open the disk image and drag Vial to Applications. |
| Linux x86-64 | `vial-linux-x86_64.tar.gz` from [Releases](../../releases/latest) | `tar xzf vial-linux-x86_64.tar.gz && ./vial-linux-x86_64/install.sh` |

On Linux, the installer prints one `sudo` command. Run it once so Vial can talk to your keyboard and flash firmware without needing root.

After the first install, Vial checks for updates on its own.

## What you can do

### Remap keys and layers

Plug in your keyboard and it shows up automatically (even if you plug in a new board while Vial is already open). You can view your layout flat in 2D or as a 3D stack of layers. Hover a layer button to peek at what is on it, or click a key to zoom in and pick a new action.

- `Ctrl+click` (or `Cmd+click` on Mac) lets you select several keys at once and assign them together.
- Middle-click any key to undo your last change to it, or use `Ctrl+Z` / `Ctrl+Y` (`Cmd+Z` on Mac) to step back and forward.
- `Ctrl+F` searches all keycodes by name.
- `Tab` and `Shift+Tab` step through keys one by one.
- `Ctrl+O` opens a saved `.vil` or `.json` layout, `Ctrl+S` saves one, and `Ctrl+P` exports a printable PDF.

![Switching layers in 3D](docs/img/layers.gif)

![Zoom and engrave](docs/img/zoom.gif)

### Quick presets

If you don't want to build a layer from scratch, open **Choose a key → Use cases** for ready-made setups: Vim arrows on `H J K L`, a numpad under your right hand, media keys on the F row, Caps Lock as Ctrl or Escape, or disabling the Windows key for gaming.

![Use cases](docs/img/use-cases.gif)

![Use cases in the picker](docs/img/use-cases.png)

### Test your keys and switches

The **Tester** tab gives you two ways to check your board:

- **Typing test**: shows every key your computer receives and keeps it lit until you clear it.
- **Switch test**: reads the keyboard's switch matrix directly so you can spot dead switches or chatter (requires unlocking the board first).

![Typing test](docs/img/tester.gif)

![Tester](docs/img/tester.png)

### Built-in firmware flasher

You don't need a separate flashing tool. When a board is in bootloader mode (Atmel DFU, QMK HID, Massdrop, STM32, APM32, GD32V, AT32, Kiibohd, WB32, Teensy, Caterina, bootloadHID, or RP2040 UF2), Vial detects it, picks the right flasher, and shows the live output and debug console.

On Windows, Vial can download the flashing tools and run the QMK USB driver installer for you from the **QMK Toolbox** tab. You can also hide that tab in **Preferences** if you never flash firmware.

![QMK Toolbox](docs/img/toolbox.png)

### KeyPeek live overlay and tray

Turn on **KeyPeek overlay** in **Preferences** to float a transparent mini-keyboard above your taskbar that lights up as you type and fades away when you stop. Mouse clicks pass right through it, and it hides itself when Vial is in front or when you are in a full-screen game.

- Works out of the box on your base layer with any keyboard.
- With the [`keypeek_layer_notify`](https://github.com/srwi/qmk-modules) QMK module, it also follows layer switches live.

On Windows, closing the window minimizes Vial to the system tray. You can also turn on **Start Vial when Windows starts** in Preferences.

![Preferences](docs/img/preferences.png)

### VIA, XAP, and Mac support

- **VIA keyboards**: boards with plain VIA firmware show up in the device list. If Vial doesn't already have a profile for your board, it asks for the keyboard's `.json` definition file once and remembers it.
- **XAP keyboards**: boards running QMK XAP show up with `(XAP)` in the sidebar and load their layout straight from the keyboard.
- **macOS**: supports `Cmd` shortcuts (`Cmd+O`, `Cmd+S`, `Cmd+P`, `Cmd+F`, `Cmd+Z`, `Cmd+Q`), system dark mode, and the `Apple Fn` (`0x5300` / `AP_FN`) keycode for QMK Apple Fn builds or Karabiner Elements setups.

### Macros, lighting, and advanced features

Build macros from typed text, key taps, holds, delays, or live key recording (holding a key for 200ms+ records a press-and-hold instead of a tap). Vial also supports **Tap Dance**, **Combos**, **Key Overrides**, **Alt Repeat**, **QMK Settings**, **VialRGB / underglow / backlight**, bulk JSON copy/paste, and exporting QMK `keymap.c` files.

![Editing a macro](docs/img/macros.gif)

![Lighting](docs/img/lighting.gif)

![Tap dance](docs/img/tap-dance.png)

![Combos](docs/img/combos.png)

![Key overrides](docs/img/key-overrides.png)

![QMK settings](docs/img/qmk-settings.png)

## Build from source

```sh
cargo test --workspace
cargo run -p vial-app

# Windows installer
cargo build -p vial-app --release
VIAL_PAYLOAD=$PWD/target/release/vial-app.exe cargo build -p vial-installer --release
```

Requires a recent stable Rust toolchain (MSVC build tools on Windows; GTK/HID dev libs in `.github/workflows/release.yml` on Linux).

## Credits

- [vial-kb/vial-gui](https://github.com/vial-kb/vial-gui) for the original Vial app and protocol (GPL-2.0-or-later).
- [GPUI](https://gpui.rs) for the GPU UI framework.
- [KeyPeek](https://github.com/srwi/keypeek) for the live-layer overlay protocol.
- [QMK Toolbox](https://github.com/qmk/qmk_toolbox) for bootloader IDs and flash commands.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
