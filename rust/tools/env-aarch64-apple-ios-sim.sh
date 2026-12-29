# Variables for the iOS simulator on an Apple silicon Mac. Needs Xcode:
#   source tools/env-aarch64-apple-ios-sim.sh && cargo build --release --target aarch64-apple-ios-sim
# llama.cpp reads both only at its first configure: after a change here run
#   cargo clean -p llama-cpp-sys-2 --release --target aarch64-apple-ios-sim

# Without it llama.cpp is built for the newest iOS and rustc links for iOS 14. 16.4 is
# the floor of llama.cpp's own iOS build. MinimumOSVersion in Info.plist has to agree.
export IPHONEOS_DEPLOYMENT_TARGET=16.4
# Metal computes wrong numbers in the simulator and reports no error.
export GGML_METAL=OFF
