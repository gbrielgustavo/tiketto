#!/usr/bin/env bash
set -euo pipefail

BIN_PATH="$HOME/.local/bin/tiketto"
DESKTOP_PATH="$HOME/.local/share/applications/tiketto.desktop"
ICON_PATH="$HOME/.local/share/icons/hicolor/256x256/apps/tiketto.png"

rm -f "$BIN_PATH" "$DESKTOP_PATH" "$ICON_PATH"

if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$HOME/.local/share/applications" || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -f -t "$HOME/.local/share/icons/hicolor" || true
fi

echo "Uninstalled Tiketto from user launcher and ~/.local/bin."
