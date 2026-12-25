#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
JNI_LIBS_DIR="$SCRIPT_DIR/../app/src/main/jniLibs"

mkdir -p "$JNI_LIBS_DIR"

cargo ndk \
  -t arm64-v8a \
  -t armeabi-v7a \
  -P 26 \
  -o "$JNI_LIBS_DIR" \
  build --profile android -p horizon-android-jni
