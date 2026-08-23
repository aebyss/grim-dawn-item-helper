#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
version="${1:-0.1.0}"
name="grim-dawn-item-helper-$version-linux-x86_64"
package="$root/dist/$name"

cargo build --release --manifest-path "$root/Cargo.toml"
if [[ ! -f "$root/hook/build/winmm.dll" ]]; then
    echo "Missing hook/build/winmm.dll; run hook/build-hook.sh first." >&2
    exit 1
fi

rm -rf -- "$package"
mkdir -p "$package"
install -m 0755 "$root/target/release/grim-dawn-item-assistant" "$package/"
install -m 0644 "$root/hook/build/winmm.dll" "$package/"
install -m 0755 "$root/scripts/common.sh" "$package/"
install -m 0755 "$root/scripts/setup-data.sh" "$package/"
install -m 0755 "$root/scripts/install-hook.sh" "$package/"
install -m 0755 "$root/scripts/run.sh" "$package/"
install -m 0644 "$root/README.md" "$package/"
install -m 0644 "$root/THIRD_PARTY_NOTICES.md" "$package/"
mkdir -p "$package/docs"
cp -a "$root/docs/screenshots" "$package/docs/"

tar -C "$root/dist" -czf "$root/dist/$name.tar.gz" "$name"
(cd "$root/dist" && sha256sum "$name.tar.gz" > "$name.tar.gz.sha256")
echo "Created $root/dist/$name.tar.gz"
