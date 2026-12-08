#!/usr/bin/env bash
# Regenerates src-tauri/icons/ from the two source images.
#
# app-icon.png keeps the artwork inside Apple's 824px / 185px-radius rounded rectangle with a
# 100px transparent margin: macOS 26 shrinks an icon whose outline does not match that shape onto a
# gray plate in Finder. Windows draws app icons edge to edge and does not judge the outline, so the
# files only Windows reads come from app-icon-windows.png, which has no margin.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
icons="$root/src-tauri/icons"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

cd "$root"
pnpm tauri icon src-tauri/app-icon.png
pnpm tauri icon src-tauri/app-icon-windows.png --output "$tmp"
cp "$tmp/icon.ico" "$tmp"/Square*Logo.png "$tmp/StoreLogo.png" "$icons/"
# No mobile target exists, so the Android and iOS outputs are not kept.
rm -rf "$icons/android" "$icons/ios"
