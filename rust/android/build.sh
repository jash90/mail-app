#!/usr/bin/env bash
# Builds the Android app. Needs JDK 17, ANDROID_HOME with platform 36 and
# NDK 29.0.14206865, and `rustup target add aarch64-linux-android`:
#   android/build.sh debug     quick to build, slow to run
#   android/build.sh preview   optimised, signed with the debug key as well
#   android/build.sh check     only type checks the Rust code
# What follows goes to Gradle. Without a network:
#   CARGO_NET_OFFLINE=true android/build.sh debug --offline
# Install and start:
#   adb install -r android/build/outputs/apk/debug/Mail-debug.apk
#   adb shell am start -n com.jash.mailapp.rust/.MainActivity
set -euo pipefail
cd "$(dirname "$0")/.."
source tools/env-aarch64-linux-android.sh

mode=${1:-debug}
shift || true
target=aarch64-linux-android
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}" CARGO_INCREMENTAL=0
cargo=(--locked --target "$target" -p mail-android)
case "$mode" in
  check) exec cargo check "${cargo[@]}" ;;
  debug) profile=debug task=assembleDebug ;;
  preview) profile=release task=assemblePreview cargo+=(--release) ;;
  *) sed -n '2,11s/^# \{0,1\}//p' android/build.sh >&2; exit 2 ;;
esac
cargo build "${cargo[@]}"

# The symbols stay in the target folder: they are many times the size of the code.
library=android/build-native/$profile/arm64-v8a/libmail_android.so
mkdir -p "$(dirname "$library")"
"${AR_aarch64_linux_android%ar}strip" -o "$library" \
  "$CARGO_TARGET_DIR/$target/$profile/libmail_android.so"
cd android
./gradlew "$task" "$@"
