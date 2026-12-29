# Variables for a 64-bit Windows build from macOS. Needs cargo-xwin 0.22 and Homebrew's llvm and ninja:
#   source tools/env-x86_64-pc-windows-msvc.sh && cargo xwin build --release --target x86_64-pc-windows-msvc
# The first build downloads Microsoft's SDK and C runtime (600 MB on the disk) and accepts their licence.
# llama.cpp reads GGML_* and LLAMA_* only at its first configure: after a change here run
#   cargo clean -p llama-cpp-sys-2 --release --target x86_64-pc-windows-msvc

# The default also downloads the arm64 libraries.
export XWIN_ARCH=x86_64
# The newest SDK, 10.0.26100, names its files with "/", and cargo-xwin 0.22 looks for "\".
export XWIN_SDK_VERSION=10.0.22621
# crt-static and LLAMA_STATIC_CRT put the C and C++ runtime into the program. Without
# them it does not start on a PC that lacks the Visual C++ Redistributable.
# 4099 stands for a hundred warnings that Microsoft's runtime has no debug files.
export CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS="-C target-feature=+crt-static -C link-arg=/ignore:4099"
export LLAMA_STATIC_CRT=1
# When it cross-compiles, ggml uses nothing newer than SSE2 unless told so. A CPU
# without AVX2 gets a message from mail-llm instead of a crash.
export GGML_AVX2=ON
