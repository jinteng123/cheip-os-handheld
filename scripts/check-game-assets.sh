#!/usr/bin/env bash
set -euo pipefail

bad=0
while IFS= read -r -d '' path; do
    case "$path" in
        */roms/*|*/bios/*|*/emulators/*|*mgba*|*retroarch*|*melonDS*|*pcsx*)
            printf 'forbidden game asset or emulator path: %s\n' "$path" >&2
            bad=1
            ;;
        *.gba|*.gb|*.gbc|*.nds|*.nes|*.sfc|*.smc|*.chd|*.cue|*.gdi|*.wbfs)
            printf 'forbidden ROM file: %s\n' "$path" >&2
            bad=1
            ;;
    esac
done < <(git ls-files -z)

if ((bad)); then
    printf '%s\n' 'Game Center assets must stay outside the repository.' >&2
    exit 1
fi
