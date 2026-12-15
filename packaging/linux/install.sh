#!/bin/sh
set -e
here="$(cd "$(dirname "$0")" && pwd)"
bin="$HOME/.local/bin"
share="$HOME/.local/share"
mkdir -p "$bin" "$share/applications" "$share/icons/hicolor/256x256/apps" "$share/vial"

rm -f "$bin/vial"
cp "$here/vial" "$bin/vial"
chmod +x "$bin/vial"
cp "$here/vial.png" "$share/icons/hicolor/256x256/apps/vial.png"
cp "$here/vial.desktop" "$share/applications/vial.desktop"
sed -i "s|^Exec=.*|Exec=$bin/vial|" "$share/applications/vial.desktop"
cp "$here/uninstall.sh" "$share/vial/uninstall.sh"
cp "$here/50-vial.rules" "$share/vial/50-vial.rules"
command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$share/applications" || true

if [ ! -f /etc/udev/rules.d/50-vial.rules ] && [ "$1" != "--update" ]; then
  echo "Keyboards need a udev rule so Vial can talk to them without root."
  echo "Run once:  sudo cp $share/vial/50-vial.rules /etc/udev/rules.d/ && sudo udevadm control --reload-rules && sudo udevadm trigger"
fi
echo "Vial installed to $bin/vial"
if [ "$1" = "--update" ]; then
  sleep 1
  nohup "$bin/vial" >/dev/null 2>&1 &
fi
