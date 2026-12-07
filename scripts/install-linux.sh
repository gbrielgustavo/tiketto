#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
if [ -f "$ROOT_DIR/tiketto" ]; then
    BIN_SRC="$ROOT_DIR/tiketto"
else
    BIN_SRC="$ROOT_DIR/target/release/tiketto"
fi
ICON_SRC="$ROOT_DIR/assets/icon.png"

if [ ! -f "$BIN_SRC" ]; then
    echo "Release binary not found. Running build-linux.sh first..."
    "$ROOT_DIR/scripts/build-linux.sh"
fi

BIN_DIR="$HOME/.local/bin"
APP_DIR="$HOME/.local/share/applications"
ICON_DIR="$HOME/.local/share/icons/hicolor/256x256/apps"

mkdir -p "$BIN_DIR" "$APP_DIR" "$ICON_DIR"

cp "$BIN_SRC" "$BIN_DIR/tiketto"
chmod +x "$BIN_DIR/tiketto"
cp "$ICON_SRC" "$ICON_DIR/tiketto.png"

cat > "$APP_DIR/tiketto.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Tiketto
Comment=Lightweight focus & Pomodoro desktop timer
Exec=$BIN_DIR/tiketto
Icon=tiketto
Terminal=false
Categories=Utility;Office;Clock;
StartupWMClass=tiketto
EOF

if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$APP_DIR" || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -f -t "$HOME/.local/share/icons/hicolor" || true
fi

echo "Installed to $BIN_DIR/tiketto and registered desktop entry."
