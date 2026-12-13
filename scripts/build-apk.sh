#!/usr/bin/env bash
# Build a sideload-ready Android APK of ChatCraft (demo backend, arm64).
#
# The Android build runs the offline demo backend only, like the web build.
# It ships as a NativeActivity shared library; the entry point is
# `android_main` in crates/chatcraft-app/src/lib.rs.
#
# Requirements:
#   rustup target add aarch64-linux-android
#   cargo install cargo-apk
#   Android SDK + NDK installed, with:
#     export ANDROID_HOME=/path/to/android-sdk
#     export ANDROID_NDK_ROOT="$ANDROID_HOME/ndk/<version>"
#
# cargo-apk can produce a debug-signed APK on its own
# (`cargo apk build --lib`). This script instead packages the *release*
# (stripped) library and signs it with a throwaway keystore, so no signing
# password ever lands in Cargo.toml.
set -euo pipefail

: "${ANDROID_HOME:?set ANDROID_HOME to your Android SDK}"
: "${ANDROID_NDK_ROOT:?set ANDROID_NDK_ROOT to your NDK, e.g. \$ANDROID_HOME/ndk/26.3.11579264}"
export ANDROID_SDK_ROOT="$ANDROID_HOME"
export ANDROID_NDK_HOME="$ANDROID_NDK_ROOT"

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

# Pick the newest installed build-tools.
BT_DIR="$(ls -d "$ANDROID_HOME"/build-tools/*/ | sort -V | tail -1)"
BT="${BT_DIR%/}"

TRIPLE="aarch64-linux-android"
ABI="arm64-v8a"
OUT="$ROOT/target/chatcraft-release.apk"
WORK="$ROOT/target/apk-stage"

echo ">> Building base APK (debug) for its NativeActivity manifest…"
# cargo-apk gives us a correct AndroidManifest.xml / NativeActivity to reuse.
cargo apk build --lib -p chatcraft >/dev/null

echo ">> Building stripped release library (under the NDK environment)…"
# `cargo apk --` runs plain cargo with the detected NDK linker/env set up.
cargo apk -- build --target "$TRIPLE" -p chatcraft --lib --release >/dev/null

BASE_APK="$ROOT/target/debug/apk/chatcraft.apk"
SO="$ROOT/target/$TRIPLE/release/libchatcraft.so"

rm -rf "$WORK"; mkdir -p "$WORK/lib/$ABI"
cp "$BASE_APK" "$WORK/base.apk"
cp "$SO" "$WORK/lib/$ABI/libchatcraft.so"
( cd "$WORK"
  # Replace the debug library with the stripped release one, drop old sigs.
  zip -d base.apk "lib/$ABI/libchatcraft.so" "META-INF/*" >/dev/null 2>&1 || true
  zip -0 -X base.apk "lib/$ABI/libchatcraft.so" >/dev/null
  "$BT/zipalign" -f -p 4 base.apk aligned.apk
  # Throwaway self-signed key (kept under target/, never committed).
  PASS="chatcraft-demo-$(date +%s)"
  keytool -genkeypair -keystore release.jks -alias chatcraft -keyalg RSA \
    -keysize 2048 -validity 10000 -storepass "$PASS" -keypass "$PASS" \
    -dname "CN=ChatCraft Demo, O=ChatCraft, C=DE" >/dev/null 2>&1
  "$BT/apksigner" sign --ks release.jks --ks-pass "pass:$PASS" \
    --key-pass "pass:$PASS" --out "$OUT" aligned.apk >/dev/null 2>&1
)
"$BT/apksigner" verify "$OUT" >/dev/null 2>&1 && echo ">> Signed OK"
echo ">> APK: $OUT"
ls -la "$OUT"
