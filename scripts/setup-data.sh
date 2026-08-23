#!/usr/bin/env bash
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$script_dir/common.sh"

if ! command -v wine >/dev/null 2>&1 || ! command -v winepath >/dev/null 2>&1; then
    echo "Wine is required to run Grim Dawn's ArchiveTool.exe." >&2
    echo "Install Wine, then run this script again." >&2
    exit 1
fi

if ! game_dir="$(find_grim_dawn)"; then
    echo "Could not find Grim Dawn." >&2
    echo "Run again with GRIM_DAWN_DIR='/path/to/Grim Dawn' ./setup-data.sh" >&2
    exit 1
fi

data_home="${XDG_DATA_HOME:-$HOME/.local/share}"
destination="${GD_ITEM_ASSISTANT_DATA_DIR:-$data_home/grim-dawn-item-assistant/gd-data}"
parent="$(dirname "$destination")"
mkdir -p "$parent"
temporary="$(mktemp -d "$parent/.gd-data.XXXXXX")"
trap 'rm -rf -- "$temporary"' EXIT
mkdir -p "$temporary/database" "$temporary/text/base" "$temporary/text/gdx1" "$temporary/text/gdx2" "$temporary/text/gdx3"

archive_tool="$(winepath -w "$game_dir/ArchiveTool.exe")"

extract_database() {
    local archive="$1"
    [[ -f "$archive" ]] || return 0
    echo "Extracting $(basename "$archive")..."
    WINEDEBUG=-all wine "$archive_tool" "$(winepath -w "$archive")" \
        -database "$(winepath -w "$temporary/database")"
}

extract_text() {
    local archive="$1" output="$2"
    [[ -f "$archive" ]] || return 0
    echo "Extracting $(basename "$archive")..."
    WINEDEBUG=-all wine "$archive_tool" "$(winepath -w "$archive")" \
        -extract "$(winepath -w "$output")"
}

extract_database "$game_dir/database/database.arz"
extract_database "$game_dir/gdx1/database/GDX1.arz"
extract_database "$game_dir/gdx2/database/GDX2.arz"
extract_database "$game_dir/gdx3/database/GDX3.arz"

extract_text "$game_dir/resources/Text_EN.arc" "$temporary/text/base"
extract_text "$game_dir/gdx1/resources/Text_EN.arc" "$temporary/text/gdx1"
extract_text "$game_dir/gdx2/resources/Text_EN.arc" "$temporary/text/gdx2"
extract_text "$game_dir/gdx3/resources/Text_EN.arc" "$temporary/text/gdx3"

if [[ ! -d "$temporary/database/records/items" ]]; then
    echo "ArchiveTool did not produce the expected database records." >&2
    exit 1
fi

if [[ -e "$destination" ]]; then
    backup="$destination.backup-$(date +%Y%m%d-%H%M%S)"
    echo "Moving existing data to $backup"
    mv -- "$destination" "$backup"
fi
mv -- "$temporary" "$destination"
trap - EXIT

echo "Game data prepared at: $destination"
echo "You can now start Grim Dawn Item Assistant."
