#!/bin/bash
# Installs YA! Font's .deb (as root), checks that it kept the program made for this computer's
# processor, linked it as «yafont», added it to the applications menu with its icon and the .fcl
# file type, and that it starts; then removes it and checks nothing is left.
#
#   sudo packaging/linux/check-deb.sh [target/dist/yafont_<version>_all.deb]
set -euo pipefail
APP="$(cd "$(dirname "$0")/../.." && pwd)"
DEB="${1:-$(ls -t "$APP"/target/dist/yafont_*_all.deb | head -n 1)}"
# apt installs a file only when its path has a folder in it.
case "$DEB" in /*) ;; *) DEB="$PWD/$DEB" ;; esac
ARCH="$(dpkg --print-architecture)"
case "$ARCH" in amd64) OTHER=arm64 WANT=62 ;; arm64) OTHER=amd64 WANT=183 ;; *) echo "Equipo $ARCH: YA! Font no se instala aquí." >&2; exit 1 ;; esac
export DEBIAN_FRONTEND=noninteractive
apt-get install -y --no-install-recommends "$DEB" >/dev/null

ok=1
check() { if eval "$2"; then echo "✓ $1"; else echo "✗ $1"; ok=0; fi; }
KEPT="/usr/lib/yafont/$ARCH/YAFont"
# The processor an ELF program is for: e_machine, 62 for x86-64 and 183 for ARM64.
MACHINE="$(od -An -tu2 -j18 -N2 "$KEPT" 2>/dev/null | tr -d ' ')"
check "equipo $ARCH: se conserva su programa ($KEPT)" "[ -x '$KEPT' ] && [ '$MACHINE' = '$WANT' ]"
check "el programa de $OTHER se quitó" "[ ! -e /usr/lib/yafont/$OTHER/YAFont ]"
check "«yafont» abre ese programa" "[ \"\$(readlink -f /usr/bin/yafont)\" = '$KEPT' ]"
check "está en el menú de aplicaciones, con su icono" "[ -f /usr/share/applications/yafont.desktop ] && [ -f /usr/share/icons/hicolor/256x256/apps/yafont.png ]"
check "las bibliotecas .fcl tienen su tipo de archivo" "[ -f /usr/share/mime/packages/yafont-library.xml ]"
VERSION_TEXT="$(yafont --version 2>/dev/null || true)"
check "arranca: ${VERSION_TEXT:-no}" "[ -n \"\$VERSION_TEXT\" ]"

apt-get remove -y yafont >/dev/null
check "al desinstalarlo no queda nada" "[ ! -e /usr/bin/yafont ] && [ ! -e /usr/lib/yafont ]"
if [ "$ok" = 1 ]; then echo "Todo bien."; else echo "Hay problemas."; exit 1; fi
