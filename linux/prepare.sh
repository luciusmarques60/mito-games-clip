#!/usr/bin/env bash
set -euo pipefail
sudo apt-get update
sudo apt-get install -y build-essential pkg-config curl ca-certificates git python3 python3-venv unzip zip file libfontconfig1-dev libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libx11-dev libxcb1-dev libx11-xcb-dev libgl1-mesa-dev libdbus-1-dev libudev-dev ffmpeg libasound2-dev libxcb-shape0-dev libxcb-xfixes0-dev
if [[ ! -x "$HOME/.cargo/bin/rustup" ]]; then
 t=$(mktemp); curl --proto '=https' --tlsv1.2 -fsSL https://sh.rustup.rs -o "$t"; sh "$t" -y --profile minimal; rm -f "$t"
fi
"$HOME/.cargo/bin/rustup" toolchain install stable --profile minimal
