#!/bin/bash
# Builds Mail.app for the iOS simulator, on an Apple silicon Mac with Xcode:
#   ios/build-sim.sh [cargo options] [device id]
# Prints the path of the app. With the id of a booted device it also installs
# and starts it there. Useful options: --release, without which a model is far
# too slow, and --features=eframe/accesskit, which names the controls of egui
# to tools that drive the simulator.
#
# A device without a window on the screen:
#   id=$(xcrun simctl create "Mail iPhone" com.apple.CoreSimulator.SimDeviceType.iPhone-17)
#   xcrun simctl bootstatus "$id" -b
# The log of the app from its start (the default level is warn):
#   SIMCTL_CHILD_RUST_LOG=info xcrun simctl launch --console-pty \
#     --terminate-running-process "$id" com.jash.mailapp.rust
set -euo pipefail
cd "$(dirname "$0")/.."

target=aarch64-apple-ios-sim
profile=debug
options=()
while [[ ${1:-} == --* ]]; do
    if [[ $1 == --release ]]; then profile=release; fi
    options+=("$1")
    shift
done
device=${1:-}

if [[ -f tools/env-aarch64-apple-ios-sim.sh ]]; then
    source tools/env-aarch64-apple-ios-sim.sh
fi
# The oldest iOS is named once, in the plist.
IPHONEOS_DEPLOYMENT_TARGET=$(plutil -extract MinimumOSVersion raw ios/Info.plist)
export IPHONEOS_DEPLOYMENT_TARGET

out=${CARGO_TARGET_DIR:-target}/$target/$profile
mkdir -p "$out"
out=$(cd "$out" && pwd)

# Cargo links again only when its arguments change, so the name of the object
# carries the checksum of its source.
scene=$out/Scene-$(cksum <ios/Scene.m | cut -d' ' -f1).o
xcrun --sdk iphonesimulator clang -target "arm64-apple-ios$IPHONEOS_DEPLOYMENT_TARGET-simulator" \
    -fobjc-arc -O2 -Wall -Wextra -Wno-unused-parameter -Werror -c ios/Scene.m -o "$scene"
cargo rustc --locked -p mail-app --bin mail-app --target "$target" ${options[@]+"${options[@]}"} \
    -- -C "link-arg=$scene" -l framework=WebKit

app=$out/Mail.app
rm -rf "$app"
mkdir "$app"
cp "$out/mail-app" ios/Info.plist "$app/"
codesign --force --sign - "$app"
echo "$app"

if [[ -n $device ]]; then
    xcrun simctl install "$device" "$app"
    xcrun simctl launch --terminate-running-process "$device" \
        "$(plutil -extract CFBundleIdentifier raw ios/Info.plist)"
fi
