# Keyboard profiles

Keyboards that run plain VIA firmware have no layout stored inside them, so Vial cannot draw them by itself. A profile is the VIA layout file for one board. Drop it in this folder and the app lists and edits that keyboard.

A profile is a JSON file with:

- `vendorId` and `productId` (hex, for example `"0xFEED"`)
- `matrix` with `rows` and `cols`
- `layouts.keymap` in the usual keyboard-layout-editor format, each key labelled `row,col`

Add your own without rebuilding: put the file in `%LOCALAPPDATA%\Vial\profiles` (Windows) or `~/.local/share/Vial/profiles` (Linux). Files there win over the ones in this folder. Boards that already carry a Vial definition ignore profiles.

To share a board, open a pull request that adds one `.json` file here.
