MCQ Advanced for Linux (x86_64)

Write a multiple-choice paper, give it to a class, read what the class understood. Students need
nothing installed: they take the paper in the browser of any device.

Install for your user only, without root:

  sh install.sh

The program then appears in your applications menu. Remove it with: sh uninstall.sh

It needs the WebKitGTK 4.1 and GTK 3 libraries, already present on most desktops.
If it does not start, install them:

  Debian, Ubuntu:  sudo apt install libwebkit2gtk-4.1-0 libgtk-3-0 libxdo3
  Fedora:          sudo dnf install webkit2gtk4.1 gtk3 libxdo

Built on Ubuntu 22.04: works on Ubuntu 22.04, Debian 12, Fedora 37 and later.

MCQ Advanced is free software under the GNU General Public License, version 3 (LICENSE.txt).
The libraries it includes are listed with their licenses in THIRD-PARTY-NOTICES.txt.
Source code: https://github.com/Chmyke/mcq-advanced
