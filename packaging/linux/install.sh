#!/bin/sh
# Installs MCQ Advanced for the current user only: no root, nothing outside $HOME. Installs the
# programs this archive holds: the teacher's archive has the Studio and the candidate program,
# the candidate's archive the candidate program alone.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
bin="$HOME/.local/bin"
data="${XDG_DATA_HOME:-$HOME/.local/share}"
apps="$data/applications"
icons="$data/icons/hicolor"
mkdir -p "$bin" "$apps" "$icons/256x256/apps" "$icons/scalable/apps"
# Up to 0.5.0: other menu entries, and the candidate program was "MCQ Advanced Player".
rm -f "$apps/mcq-advanced-studio.desktop" "$apps/mcq-advanced-player.desktop"
# program, icon, name, French name, comment
entry() {
    install -m 755 "$here/$1" "$bin/$1"
    install -m 644 "$here/icons/$2.png" "$icons/256x256/apps/$2.png"
    install -m 644 "$here/icons/$2.svg" "$icons/scalable/apps/$2.svg"
    cat > "$apps/$2.desktop" <<ENTRY
[Desktop Entry]
Type=Application
Name=$3
Name[fr]=$4
Comment=$5
Exec=$bin/$1
Icon=$2
Terminal=false
Categories=Education;
StartupWMClass=$1
ENTRY
}
if [ -f "$here/mcq-studio" ]; then
    entry mcq-studio mcq-studio "MCQ Advanced Studio" "MCQ Advanced Studio" "Write, publish and correct multiple-choice papers"
fi
entry mcq-player mcq-candidate "MCQ Advanced Candidate" "MCQ Advanced Candidat" "Take a multiple-choice paper"
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$apps" >/dev/null 2>&1 || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1 && [ -f "$icons/index.theme" ]; then
    gtk-update-icon-cache -q "$icons" 2>/dev/null || true
fi
echo "MCQ Advanced installed in $bin."
if [ -f "$here/mcq-studio" ]; then
    echo "Open it from your applications menu, or run: $bin/mcq-studio (teacher) or $bin/mcq-player (candidate)"
else
    echo "Open it from your applications menu, or run: $bin/mcq-player"
fi
