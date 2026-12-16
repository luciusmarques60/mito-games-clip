#!/usr/bin/env bash
set -euo pipefail
mode=${1:---install}
[[ "$mode" == --install || "$mode" == --update ]] || exit 2
if ! command -v ffmpeg >/dev/null || ! command -v ffprobe >/dev/null || ! command -v ffplay >/dev/null || ! command -v curl >/dev/null; then
 if command -v apt-get >/dev/null; then sudo apt-get update; sudo apt-get install -y ffmpeg curl ca-certificates
 elif command -v dnf >/dev/null; then sudo dnf install -y ffmpeg curl ca-certificates
 elif command -v pacman >/dev/null; then sudo pacman -S --needed ffmpeg curl ca-certificates
 else echo 'Instale FFmpeg, FFprobe, FFplay e curl pelo gerenciador de sua distribuicao.'; exit 1; fi
fi
mkdir -p "$HOME/.local/bin"
if [[ "$mode" == --update ]] || ! command -v yt-dlp >/dev/null && [[ ! -x "$HOME/.local/bin/yt-dlp" ]]; then
 tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
 base=https://github.com/yt-dlp/yt-dlp/releases/latest/download
 curl -fL --retry 3 "$base/yt-dlp_linux" -o "$tmp/yt-dlp_linux"
 curl -fL --retry 3 "$base/SHA2-256SUMS" -o "$tmp/SHA2-256SUMS"
 (cd "$tmp"; grep -E ' [*]?yt-dlp_linux$' SHA2-256SUMS | sha256sum -c -)
 install -m 755 "$tmp/yt-dlp_linux" "$HOME/.local/bin/yt-dlp"
fi
if ! command -v deno >/dev/null && [[ ! -x "$HOME/.deno/bin/deno" ]]; then echo 'Deno opcional, mas recomendado para YouTube: https://docs.deno.com/runtime/getting_started/installation/'; fi
printf '\nComponentes verificados. Abra novamente o aplicativo.\n'
if [[ -t 0 && -z ${CI:-} ]]; then read -r -p 'Enter para fechar...' || true; fi
