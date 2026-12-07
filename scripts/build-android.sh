#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

ANDROID_SDK="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-$HOME/Android/Sdk}}"
NDK_DIR="$(ls -1d "$ANDROID_SDK/ndk"/* 2>/dev/null | sort -V | tail -n 1 || true)"

if [ -z "$NDK_DIR" ]; then
    echo "Android NDK not found under $ANDROID_SDK/ndk"
    exit 1
fi

HOST_TAG="linux-x86_64"
if [[ "$(uname -s)" == "Darwin" ]]; then
    HOST_TAG="darwin-x86_64"
fi
NDK_BIN="$NDK_DIR/toolchains/llvm/prebuilt/$HOST_TAG/bin"

echo "Ensuring aarch64-linux-android Rust target..."
rustup target add aarch64-linux-android

export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$NDK_BIN/aarch64-linux-android26-clang"
export CC_aarch64_linux_android="$NDK_BIN/aarch64-linux-android26-clang"
export AR_aarch64_linux_android="$NDK_BIN/llvm-ar"

echo "Compiling libpomodoro_android.so (arm64-v8a)..."
cargo build --release -p pomodoro-android --target aarch64-linux-android

JNI_DIR="$ROOT_DIR/android/app/src/main/jniLibs/arm64-v8a"
mkdir -p "$JNI_DIR"
cp "$ROOT_DIR/target/aarch64-linux-android/release/libpomodoro_android.so" "$JNI_DIR/libpomodoro_android.so"

echo "Building Android APK (release)..."
cd "$ROOT_DIR/android"
if [ -x "./gradlew" ]; then
    ./gradlew assembleRelease --no-daemon
else
    gradle assembleRelease --no-daemon
fi

echo "Done! APK: $ROOT_DIR/android/app/build/outputs/apk/release/app-release.apk"
