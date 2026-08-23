#!/usr/bin/env bash

find_grim_dawn() {
    if [[ -n "${GRIM_DAWN_DIR:-}" && -f "$GRIM_DAWN_DIR/ArchiveTool.exe" ]]; then
        printf '%s\n' "$GRIM_DAWN_DIR"
        return 0
    fi

    local steam_roots=(
        "$HOME/.local/share/Steam"
        "$HOME/.steam/steam"
        "$HOME/.steam/root"
    )
    local root library manifest
    for root in "${steam_roots[@]}"; do
        [[ -d "$root" ]] || continue
        while IFS= read -r library; do
            library="${library//\\\\/\\}"
            [[ -d "$library/steamapps" ]] || continue
            manifest="$library/steamapps/appmanifest_219990.acf"
            if [[ -f "$manifest" && -f "$library/steamapps/common/Grim Dawn/ArchiveTool.exe" ]]; then
                printf '%s\n' "$library/steamapps/common/Grim Dawn"
                return 0
            fi
        done < <(
            printf '%s\n' "$root"
            if [[ -f "$root/steamapps/libraryfolders.vdf" ]]; then
                sed -n 's/^[[:space:]]*"path"[[:space:]]*"\(.*\)"[[:space:]]*$/\1/p' \
                    "$root/steamapps/libraryfolders.vdf"
            fi
        )
    done

    for root in /mnt /run/media; do
        [[ -d "$root" ]] || continue
        manifest="$(find "$root" -maxdepth 5 -type f -name appmanifest_219990.acf -print -quit 2>/dev/null || true)"
        if [[ -n "$manifest" ]]; then
            library="$(dirname "$(dirname "$manifest")")"
            if [[ -f "$library/steamapps/common/Grim Dawn/ArchiveTool.exe" ]]; then
                printf '%s\n' "$library/steamapps/common/Grim Dawn"
                return 0
            fi
        fi
    done

    return 1
}
