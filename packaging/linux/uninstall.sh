#!/bin/sh
# Removes what install.sh added. Drafts and settings in ~/.local/share/mcq-* are kept.
set -eu
bin="$HOME/.local/bin"
data="${XDG_DATA_HOME:-$HOME/.local/share}"
apps="$data/applications"
icons="$data/icons/hicolor"
rm -f "$bin/mcq-studio" "$bin/mcq-player" "$apps/mcq-studio.desktop" "$apps/mcq-candidate.desktop"
# The candidate program, installed up to 0.5.1, goes too.
for icon in mcq-studio mcq-candidate; do
    rm -f "$icons/256x256/apps/$icon.png" "$icons/scalable/apps/$icon.svg"
done
# What 0.5.0 and earlier installed.
rm -f "$apps/mcq-advanced-studio.desktop" "$apps/mcq-advanced-player.desktop"
rm -f "$icons/256x256/apps/mcq-advanced.png" "$icons/scalable/apps/mcq-advanced.svg"
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$apps" >/dev/null 2>&1 || true
fi
echo "MCQ Advanced removed."
