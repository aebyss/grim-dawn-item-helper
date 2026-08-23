#!/usr/bin/env bash
set -euo pipefail
root_dir="$(cd "$(dirname "$0")/.." && pwd)"
compiler="${MINGW_CXX:-$root_dir/work/llvm-mingw/bin/x86_64-w64-mingw32-clang++}"
minhook="${MINHOOK_DIR:-$root_dir/work/minhook-reference}"
output="$root_dir/hook/build"
mkdir -p "$output"
"$compiler" -O2 -shared -static -std=c++17 \
  -I"$minhook/include" -I"$minhook/src" \
  "$root_dir/hook/observer.cpp" "$root_dir/hook/winmm.def" \
  "$minhook/src/buffer.c" "$minhook/src/hook.c" "$minhook/src/trampoline.c" "$minhook/src/hde/hde64.c" \
  -lws2_32 -o "$output/winmm.dll"
echo "Built $output/winmm.dll"
