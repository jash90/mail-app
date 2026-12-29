# Variables for a 64-bit Linux build from macOS. Needs cargo-zigbuild 0.22 and zig 0.16:
#   source tools/env-x86_64-unknown-linux-gnu.sh && cargo zigbuild --release --target x86_64-unknown-linux-gnu.2.28
# The number after the target is the oldest glibc the program runs with.
# llama.cpp reads GGML_* only at its first configure: after a change here run
#   cargo clean -p llama-cpp-sys-2 --release --target x86_64-unknown-linux-gnu

# When it cross-compiles, ggml uses nothing newer than SSE2 unless told so. A CPU
# without these gets a message from mail-llm instead of a crash.
export GGML_AVX2=ON GGML_FMA=ON GGML_F16C=ON GGML_BMI2=ON
