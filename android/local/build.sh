#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
NDK="${ANDROID_NDK_HOME:-${ANDROID_HOME}/ndk/27.2.12479018}"
WORK="${RUNNER_TEMP:-/tmp}/hatoriel-android-local"
git clone --depth 1 --branch b10488 https://github.com/ggml-org/llama.cpp.git "$WORK/source"
test "$(git -C "$WORK/source" describe --tags --exact-match)" = b10488
cmake -S "$ROOT/android/local" -B "$WORK/build" -G Ninja \
  -DLLAMA_SOURCE="$WORK/source" -DCMAKE_TOOLCHAIN_FILE="$NDK/build/cmake/android.toolchain.cmake" \
  -DANDROID_ABI=arm64-v8a -DANDROID_PLATFORM=android-26 -DANDROID_STL=c++_static \
  -DCMAKE_BUILD_TYPE=Release -DBUILD_SHARED_LIBS=OFF -DGGML_NATIVE=OFF -DGGML_OPENMP=OFF \
  -DGGML_CPU_ARM_ARCH=armv8-a -DLLAMA_OPENSSL=OFF -DLLAMA_BUILD_COMMON=OFF \
  -DLLAMA_BUILD_TESTS=OFF -DLLAMA_BUILD_EXAMPLES=OFF -DLLAMA_BUILD_TOOLS=OFF -DLLAMA_BUILD_SERVER=OFF
cmake --build "$WORK/build" --target hatoriel_local --parallel 3
OUT="$ROOT/android/app/src/main/jniLibs/arm64-v8a"
ASSETS="$ROOT/android/app/src/main/assets"
mkdir -p "$OUT" "$ASSETS"
cp "$WORK/build/libhatoriel_local.so" "$OUT/"
cp "$WORK/source/LICENSE" "$ASSETS/llama-LICENSE.txt"
MODEL=qwen2.5-0.5b-instruct-q4_k_m.gguf
curl --fail --location --retry 3 -o "$ASSETS/$MODEL" "https://huggingface.co/Qwen/Qwen2.5-0.5B-Instruct-GGUF/resolve/main/$MODEL"
echo "74a4da8c9fdbcd15bd1f6d01d621410d31c6fc00986f5eb687824e7b93d7a9db  $ASSETS/$MODEL" | sha256sum -c -
curl --fail --location --retry 3 -o "$ASSETS/Qwen-LICENSE.txt" https://huggingface.co/Qwen/Qwen2.5-0.5B-Instruct-GGUF/resolve/main/LICENSE
file "$OUT/libhatoriel_local.so" | grep -E 'ELF 64-bit.*ARM aarch64'
"$NDK/toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-nm" -D "$OUT/libhatoriel_local.so" | grep Java_com_hatoriel_app_LocalRuntime_nativeGenerate
