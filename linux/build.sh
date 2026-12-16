#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
cargo test
cargo build --release
mkdir -p release dist-linux
install -m755 target/release/mito-games-clip dist-linux/mito-games-clip
install -m755 linux/Componentes.sh dist-linux/Componentes.sh
cp README.md dist-linux/
tar -czf release/MitoGamesClip-linux-x86_64.tar.gz -C dist-linux .
# Optional Debian package: runtime media tools remain separate.
deb="$PWD/build/deb"
mkdir -p "$deb/DEBIAN" "$deb/usr/bin" "$deb/usr/share/mito-games-clip" "$deb/usr/share/applications" "$deb/usr/share/icons/hicolor/256x256/apps"
install -m755 target/release/mito-games-clip "$deb/usr/bin/mito-games-clip"
install -m755 linux/Componentes.sh "$deb/usr/share/mito-games-clip/Componentes.sh"
cp linux/mito-games-clip.desktop "$deb/usr/share/applications/"
cp ui/icon.png "$deb/usr/share/icons/hicolor/256x256/apps/mito-games-clip.png"
cat > "$deb/DEBIAN/control" <<'CONTROL'
Package: mito-games-clip
Version: 5.0.0
Architecture: amd64
Maintainer: Mito Games <local-build@localhost>
Depends: libc6 (>= 2.35), libgcc-s1, libfontconfig1, libxkbcommon0, libxkbcommon-x11-0, libwayland-client0, libx11-6, libxcb1, libgl1
Recommends: ffmpeg, xdg-utils, xdg-desktop-portal, curl
Section: video
Priority: optional
Description: Mito Games Clip - Universal Edition
 Rust and Slint media downloader and local library.
CONTROL
dpkg-deb --root-owner-group --build "$deb" release/MitoGamesClip-amd64.deb
if [[ ${1:-} != --appimage ]]; then (cd release; sha256sum MitoGamesClip-amd64.deb MitoGamesClip-linux-x86_64.tar.gz > linux.sha256); exit 0; fi
appdir="$PWD/build/AppDir"; mkdir -p "$appdir/usr/bin" "$appdir/usr/share/mito-games-clip" "$appdir/usr/share/icons/hicolor/256x256/apps"
install -m755 target/release/mito-games-clip "$appdir/usr/bin/mito-games-clip"
install -m755 linux/Componentes.sh "$appdir/usr/share/mito-games-clip/Componentes.sh"
cp linux/mito-games-clip.desktop "$appdir/"
cp ui/icon.png "$appdir/mito-games-clip.png"
cp ui/icon.png "$appdir/usr/share/icons/hicolor/256x256/apps/mito-games-clip.png"
cp linux/AppRun "$appdir/AppRun"; chmod +x "$appdir/AppRun"
mkdir -p build/tools
if [[ ! -x build/tools/appimagetool ]]; then curl -fL --retry 3 https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage -o build/tools/appimagetool; chmod +x build/tools/appimagetool; fi
ARCH=x86_64 APPIMAGE_EXTRACT_AND_RUN=1 build/tools/appimagetool "$appdir" "$PWD/release/MitoGamesClip-x86_64.AppImage"
chmod +x release/MitoGamesClip-x86_64.AppImage
(cd release; sha256sum MitoGamesClip-x86_64.AppImage MitoGamesClip-amd64.deb MitoGamesClip-linux-x86_64.tar.gz > linux.sha256)
