# Variables for a 64-bit ARM Android build from macOS or Linux. Needs ANDROID_HOME with NDK 29.0.14206865:
#   source tools/env-aarch64-linux-android.sh && cargo build --release --target aarch64-linux-android
# llama.cpp reads GGML_* and ANDROID_* only at its first configure: after a change here run
#   cargo clean -p llama-cpp-sys-2 --release --target aarch64-linux-android

# llama-cpp-sys-2 does not know ANDROID_NDK_HOME. NDK 29 links with the 16 KB pages that Google Play asks for.
export ANDROID_NDK_ROOT="${ANDROID_HOME:?Set ANDROID_HOME}/ndk/29.0.14206865"
# minSdk of the app. Without it llama.cpp would be built for 28.
export ANDROID_API_LEVEL=26
# Quantized models are several times slower without the dot product instructions. A CPU
# without them (before about 2019) gets a message from mail-llm instead of a crash.
export GGML_CPU_ARM_ARCH=armv8.2-a+dotprod+fp16

# For crates with C and C++ code such as ring and android-activity, and for rustc's linker.
if ! mail_ndk_bin="$(cd "$ANDROID_NDK_ROOT"/toolchains/llvm/prebuilt/*/bin && pwd)"; then
  echo "NDK 29.0.14206865 is missing: sdkmanager 'ndk;29.0.14206865'" >&2
  return 1
fi
export CC_aarch64_linux_android="$mail_ndk_bin/aarch64-linux-android$ANDROID_API_LEVEL-clang"
export CXX_aarch64_linux_android="$CC_aarch64_linux_android++"
export AR_aarch64_linux_android="$mail_ndk_bin/llvm-ar"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$CC_aarch64_linux_android"
unset mail_ndk_bin
