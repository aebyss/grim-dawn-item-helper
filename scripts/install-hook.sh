#!/usr/bin/env bash
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$script_dir/common.sh"

hook_source="$script_dir/winmm.dll"
if [[ ! -f "$hook_source" ]]; then
    echo "winmm.dll is missing from the release package." >&2
    exit 1
fi
if ! game_dir="$(find_grim_dawn)"; then
    echo "Could not find Grim Dawn." >&2
    echo "Run again with GRIM_DAWN_DIR='/path/to/Grim Dawn' ./install-hook.sh" >&2
    exit 1
fi

destination="$game_dir/x64/winmm.dll"
if [[ -f "$destination" ]] && ! cmp -s "$hook_source" "$destination"; then
    backup="$destination.backup-$(date +%Y%m%d-%H%M%S)"
    cp -- "$destination" "$backup"
    echo "Backed up the existing DLL to $backup"
fi
install -m 0644 "$hook_source" "$destination"

echo "Installed pickup hook at: $destination"
echo 'Steam launch options:'
echo 'DXVK_CONFIG="dxgi.maxFrameRate = 120; d3d9.maxFrameRate = 120" WINEDLLOVERRIDES="winmm=n,b" %command%'
