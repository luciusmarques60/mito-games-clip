#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
root=$(pwd)
export PATH="$HOME/.cargo/bin:$PATH"
sudo apt-get update
sudo apt-get install -y build-essential pkg-config curl ca-certificates unzip zip python3 python3-venv openjdk-17-jdk-headless
if [[ -z ${MITO_BUILD_PYTHON:-} ]]; then
 if ! command -v python3.13 >/dev/null; then echo 'Python 3.13 necessario para o build Android. Use GitHub Actions ou instale Python 3.13.' >&2; exit 1; fi
 export MITO_BUILD_PYTHON=$(command -v python3.13)
fi
"$MITO_BUILD_PYTHON" -c 'import sys; assert sys.version_info[:2] == (3, 13), "Python 3.13 necessario"'
export JAVA_HOME=$(dirname "$(dirname "$(readlink -f "$(command -v javac)")")")
export ANDROID_HOME=${ANDROID_HOME:-${ANDROID_SDK_ROOT:-$HOME/Android/Sdk}}
export ANDROID_SDK_ROOT="$ANDROID_HOME"
export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/27.2.12479018"
export ANDROID_NDK_ROOT="$ANDROID_NDK_HOME"
export ANDROID_NDK="$ANDROID_NDK_HOME"
mkdir -p "$ANDROID_HOME/cmdline-tools" "$HOME/.cache/mito-clip" "$HOME/.mito-clip" "$root/../release"
if ! command -v rustup >/dev/null; then t=$(mktemp); curl -fsSL https://sh.rustup.rs -o "$t"; sh "$t" -y --profile minimal; rm -f "$t"; fi
rustup toolchain install stable --profile minimal
rustup target add aarch64-linux-android --toolchain stable
if [[ ! -x "$ANDROID_HOME/cmdline-tools/latest/bin/sdkmanager" ]]; then
 tmp=$(mktemp -d); curl -fL --retry 3 https://dl.google.com/android/repository/commandlinetools-linux-11076708_latest.zip -o "$tmp/tools.zip"
 unzip -q "$tmp/tools.zip" -d "$tmp"; mv "$tmp/cmdline-tools" "$ANDROID_HOME/cmdline-tools/latest"; rm -rf "$tmp"
fi
sdk="$ANDROID_HOME/cmdline-tools/latest/bin/sdkmanager"
echo 'Leia e aceite as licencas do SDK Android para continuar.'
if [[ ${CI:-} == true ]]; then set +o pipefail; yes | "$sdk" --sdk_root="$ANDROID_HOME" --licenses >/dev/null; set -o pipefail; else "$sdk" --sdk_root="$ANDROID_HOME" --licenses; fi
"$sdk" --sdk_root="$ANDROID_HOME" 'platforms;android-35' 'build-tools;35.0.0' 'ndk;27.2.12479018' 'platform-tools'
# Slint/android-build: use explicit SDK files instead of platform auto-discovery.
# API 35 is the Java compile SDK; API 29 remains the native minimum target.
export ANDROID_PLATFORM=android-35
export ANDROID_JAR="$ANDROID_HOME/platforms/android-35/android.jar"
export ANDROID_BUILD_TOOLS_VERSION=35.0.0
export ANDROID_D8_JAR="$ANDROID_HOME/build-tools/35.0.0/lib/d8.jar"
unset ANDROID_SDK_EXTENSION
for required in "$ANDROID_JAR" "$ANDROID_D8_JAR" "$ANDROID_NDK_HOME/source.properties"; do
 if [[ ! -s "$required" || ! -r "$required" ]]; then
  echo "::error::Componente do SDK ausente ou ilegivel: $required" >&2
  exit 1
 fi
done
# Confirm that both JAR files are valid ZIP archives before spending build time.
unzip -tq "$ANDROID_JAR" >/dev/null
unzip -tq "$ANDROID_D8_JAR" >/dev/null
printf 'SDK: %s\nJava compile SDK: %s\nAndroid JAR: %s\nD8 JAR: %s\nNDK: %s\n' "$ANDROID_HOME" "$ANDROID_PLATFORM" "$ANDROID_JAR" "$ANDROID_D8_JAR" "$ANDROID_NDK_HOME"
if ! command -v cargo-ndk >/dev/null; then cargo +stable install cargo-ndk --version 4.1.2 --locked; fi
mkdir -p app/src/main/jniLibs
(cd native; env -u MITO_STOREPASS -u MITO_KEYSTORE cargo +stable ndk -t arm64-v8a --platform 29 -o ../app/src/main/jniLibs build --release)
cache="$HOME/.cache/mito-clip"
if [[ ! -x "$cache/gradle-8.9/bin/gradle" ]]; then curl -fL --retry 3 https://services.gradle.org/distributions/gradle-8.9-bin.zip -o "$cache/gradle.zip"; unzip -q "$cache/gradle.zip" -d "$cache"; rm "$cache/gradle.zip"; fi
# Preserve signing key across builds; never include it in the release ZIP.
export MITO_KEYSTORE=${MITO_KEYSTORE:-$HOME/.mito-clip/signing.p12}
if [[ -z ${MITO_STOREPASS:-} ]]; then
 if [[ ! -s "$HOME/.mito-clip/signing.pass" ]]; then (umask 077; python3 -c 'import secrets; print(secrets.token_hex(24))' > "$HOME/.mito-clip/signing.pass"); fi
 export MITO_STOREPASS=$(cat "$HOME/.mito-clip/signing.pass")
fi
if [[ ! -f "$MITO_KEYSTORE" ]]; then
 (umask 077; keytool -genkeypair -storetype PKCS12 -keystore "$MITO_KEYSTORE" -storepass:env MITO_STOREPASS -keypass:env MITO_STOREPASS -alias mitoclip -keyalg RSA -keysize 3072 -validity 10000 -dname 'CN=Mito Games Clip Local Build')
fi
"$cache/gradle-8.9/bin/gradle" --no-daemon assembleRelease
apk="$root/../release/MitoGamesClip-Android-arm64.apk"
cp app/build/outputs/apk/release/app-release.apk "$apk"
"$ANDROID_HOME/build-tools/35.0.0/apksigner" verify --verbose "$apk"
(cd "$root/../release"; sha256sum MitoGamesClip-Android-arm64.apk > android.sha256)
echo "APK: $apk. Guarde sua chave e senha em $HOME/.mito-clip (nao distribua)."
