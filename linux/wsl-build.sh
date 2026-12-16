#!/usr/bin/env bash
set -euo pipefail
source_dir=$1; mode=$2
case "$mode" in linux|appimage|android|prepare) ;; *) exit 2;; esac
workspace="$HOME/.cache/mito-games-clip/source"
mkdir -p "$workspace" "$source_dir/release"
tar -C "$source_dir" --exclude=target --exclude=release --exclude=build --exclude=dist --exclude=dist-linux --exclude=package --exclude=package-online --exclude=.git --exclude=.gradle --exclude=local.properties --exclude=jniLibs -cf - . | tar -C "$workspace" -xf -
cd "$workspace"
case "$mode" in
 prepare) bash linux/prepare.sh;;
 linux) bash linux/prepare.sh; bash linux/build.sh;;
 appimage) bash linux/prepare.sh; bash linux/build.sh --appimage;;
 android) bash android/build.sh;;
esac
if [[ -d release ]]; then cp -a release/. "$source_dir/release/"; fi
