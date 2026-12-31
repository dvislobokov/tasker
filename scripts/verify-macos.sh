#!/bin/bash
# Run only after downloading the signed packages on a separate, native runner.
set -euo pipefail

[[ "$ARCH" == "$(uname -m)" && ( "$ARCH" == arm64 || "$ARCH" == x86_64 ) ]]
name="Tasker-macOS-$ARCH"
dmg="signed/$name.dmg"
zip="signed/$name.zip"
version="$(awk -F '"' '/^version = / {print $2; exit}' Cargo.toml)"
[[ -n "$version" && -s "$dmg" && -s "$zip" ]]

verify_app() {
    local app="$1" exe="$1/Contents/MacOS/Tasker" details
    test -s "$app/Contents/Resources/THIRD-PARTY-NOTICES.txt"
    test -z "$(find "$app" -iname '*.md' -print)"
    codesign --verify --deep --strict "$app"
    details="$(codesign -dvvv "$app" 2>&1)"
    grep -q '^Authority=Developer ID Application:' <<< "$details"
    grep -Fxq 'Identifier=org.tasker.Tasker' <<< "$details"
    grep -Eq '^CodeDirectory .*flags=.*runtime' <<< "$details"
    grep -q '^Timestamp=' <<< "$details"
    xcrun stapler validate "$app"
    spctl --assess --type execute "$app"
    [[ "$(lipo -archs "$exe")" == "$ARCH" ]]
    [[ "$("$exe" --version)" == "Tasker $version" ]]
    [[ "$("$exe" --language ja --print-language)" == ja ]]
    echo "Verified Developer ID, hardened runtime, ticket, Gatekeeper and Tasker $version ($ARCH)."
}

hdiutil verify "$dmg"
codesign --verify --strict "$dmg"
image_details="$(codesign -dvvv "$dmg" 2>&1)"
grep -q '^Authority=Developer ID Application:' <<< "$image_details"
grep -q '^Timestamp=' <<< "$image_details"
xcrun stapler validate "$dmg"
spctl --assess --type open --context context:primary-signature "$dmg"
volume="$(mktemp -d "$RUNNER_TEMP/tasker-mount.XXXXXXXX")"
hdiutil attach -nobrowse -readonly -mountpoint "$volume" "$dmg"
trap 'hdiutil detach "$volume" >/dev/null' EXIT
[[ "$(readlink "$volume/Applications")" == /Applications ]]
verify_app "$volume/Tasker.app"

extracted="$(mktemp -d "$RUNNER_TEMP/tasker-zip.XXXXXXXX")"
ditto -x -k "$zip" "$extracted"
verify_app "$extracted/Tasker.app"
cmp "$volume/Tasker.app/Contents/MacOS/Tasker" "$extracted/Tasker.app/Contents/MacOS/Tasker"
echo "The ZIP and DMG contain the same signed executable."
