#!/bin/sh
# Installs MCQ Advanced for the current user only: no root, nothing outside $HOME.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
bin="$HOME/.local/bin"
data="${XDG_DATA_HOME:-$HOME/.local/share}"
apps="$data/applications"
icons="$data/icons/hicolor"
mkdir -p "$bin" "$apps" "$icons/256x256/apps" "$icons/scalable/apps"
# Up to 0.5.1 a candidate program came along; up to 0.5.0, other menu entries.
rm -f "$bin/mcq-player" "$apps/mcq-candidate.desktop" "$icons/256x256/apps/mcq-candidate.png" "$icons/scalable/apps/mcq-candidate.svg"
rm -f "$apps/mcq-advanced-studio.desktop" "$apps/mcq-advanced-player.desktop"
install -m 755 "$here/mcq-studio" "$bin/mcq-studio"
install -m 644 "$here/icons/mcq-studio.png" "$icons/256x256/apps/mcq-studio.png"
install -m 644 "$here/icons/mcq-studio.svg" "$icons/scalable/apps/mcq-studio.svg"
cat > "$apps/mcq-studio.desktop" <<ENTRY
[Desktop Entry]
Type=Application
Name=MCQ Advanced Studio
Comment=Write a multiple-choice paper, give it to a class, read its results
Exec=$bin/mcq-studio
Icon=mcq-studio
Terminal=false
Categories=Education;
StartupWMClass=mcq-studio
ENTRY
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$apps" >/dev/null 2>&1 || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1 && [ -f "$icons/index.theme" ]; then
    gtk-update-icon-cache -q "$icons" 2>/dev/null || true
fi
echo "MCQ Advanced installed in $bin."
echo "Open it from your applications menu, or run: $bin/mcq-studio"
