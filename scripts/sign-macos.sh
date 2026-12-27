#!/bin/bash
# Called in two different steps. Only "sign" receives the environment secrets.
set +x
set -euo pipefail
export PATH=/usr/bin:/bin:/usr/sbin:/sbin

[[ "$RUNNER_ENVIRONMENT" == github-hosted && "$GITHUB_REF" == refs/heads/main ]]
[[ "$GITHUB_REPOSITORY" == dvislobokov/tasker && "$GITHUB_EVENT_NAME" == workflow_dispatch ]]
[[ "$ARCH" == "$(uname -m)" && ( "$ARCH" == arm64 || "$ARCH" == x86_64 ) ]]
name="Tasker-macOS-$ARCH"
stage="$RUNNER_TEMP/tasker-image"
app="$stage/Tasker.app"
bundle_id=org.tasker.Tasker

if [[ "$1" == prepare ]]; then
    image="input/$name.dmg"
    expected="$(awk -v file="$name.dmg" '$2 == file { print $1 }' input/SHA256SUMS.txt)"
    [[ "$expected" =~ ^[0-9a-f]{64}$ ]]
    printf '%s  %s\n' "$expected" "$image" | shasum -a 256 -c -
    volume="$(mktemp -d "$RUNNER_TEMP/tasker-volume.XXXXXXXX")"
    hdiutil attach -nobrowse -readonly -mountpoint "$volume" "$image"
    trap 'hdiutil detach "$volume" >/dev/null' EXIT
    mkdir "$stage"
    [[ -d "$volume/Tasker.app" && ! -L "$volume/Tasker.app" ]]
    links="$(find "$volume/Tasker.app" -type l -print)"
    [[ -z "$links" ]]
    ditto "$volume/Tasker.app" "$app"
    codesign --verify --deep --strict "$app"
    plist="$app/Contents/Info.plist"
    version="$(awk -F '"' '/^version = / {print $2; exit}' Cargo.toml)"
    [[ "$(plutil -extract CFBundleShortVersionString raw -o - "$plist")" == "$version" ]]
    [[ "$(plutil -extract CFBundleIdentifier raw -o - "$plist")" == "$bundle_id" ]]
    [[ "$(plutil -extract CFBundleExecutable raw -o - "$plist")" == Tasker ]]
    [[ "$(lipo -archs "$app/Contents/MacOS/Tasker")" == "$ARCH" ]]
    echo "Verified source Tasker $version ($ARCH) without executing it."
    exit 0
fi

[[ "$1" == sign && -d "$app" ]]
umask 077
private="$(mktemp -d "$RUNNER_TEMP/tasker-signing.XXXXXXXX")"
keychain="$private/developer-id.keychain-db"
cleanup() {
    security delete-keychain "$keychain" >/dev/null 2>&1 || true
    rm -rf -- "$private"
}
trap cleanup EXIT
trap 'exit 1' HUP INT TERM

# Keep the raw credentials out of subprocess environments and the workspace.
p12="$APPLE_DEVELOPER_ID_P12_BASE64"
password="$APPLE_DEVELOPER_ID_PASSWORD"
team="$APPLE_TEAM_ID"
p8="$APPLE_API_KEY_P8_BASE64"
api=(--key "$private/api.p8" --key-id "$APPLE_API_KEY_ID" --issuer "$APPLE_API_ISSUER_ID")
unset APPLE_DEVELOPER_ID_P12_BASE64 APPLE_DEVELOPER_ID_PASSWORD APPLE_TEAM_ID
unset APPLE_API_KEY_P8_BASE64 APPLE_API_KEY_ID APPLE_API_ISSUER_ID
[[ "$team" =~ ^[A-Z0-9]{10}$ && -n "$password" ]]
printf '%s' "$p12" | base64 -D > "$private/developer-id.p12"
printf '%s' "$p8" | base64 -D > "$private/api.p8"
unset p12 p8

keychain_password="$(openssl rand -hex 32)"
security create-keychain -p "$keychain_password" "$keychain"
security set-keychain-settings -lut 21600 "$keychain"
security unlock-keychain -p "$keychain_password" "$keychain"
security import "$private/developer-id.p12" -f pkcs12 -k "$keychain" -P "$password" -T /usr/bin/codesign >/dev/null
unset password
rm -f -- "$private/developer-id.p12"
security set-key-partition-list -S apple-tool:,apple:,codesign: -s -k "$keychain_password" "$keychain" >/dev/null
unset keychain_password
security list-keychains -d user -s "$keychain"
identity="$(security find-identity -v -p codesigning "$keychain" |
    awk -v team="($team)" '/Developer ID Application:/ && index($0, team) {print $2}')"
if ! [[ "$identity" =~ ^[A-Fa-f0-9]{40}$ ]]; then
    echo 'Expected exactly one valid Developer ID Application identity for this team.' >&2
    exit 1
fi

notarize() {
    local upload="$1" target="$2" result="$private/submission.json" status submission delay
    echo "Waiting for Apple to notarize $(basename "$target")"
    if ! xcrun notarytool submit "$upload" "${api[@]}" --wait --timeout 120m --output-format json > "$result"; then
        echo 'The Apple notary service did not complete the submission.' >&2
        return 1
    fi
    status="$(plutil -extract status raw -o - "$result")"
    if [[ "$status" != Accepted ]]; then
        echo "Apple returned $status" >&2
        submission="$(plutil -extract id raw -o - "$result")"
        xcrun notarytool log "$submission" "${api[@]}" "$private/issues.json" &&
            plutil -extract issues.0.message raw -o - "$private/issues.json" >&2
        return 1
    fi
    echo "Apple accepted $(basename "$target")"
    for delay in 0 5 15 30 60; do
        if (( delay )); then sleep "$delay"; fi
        if xcrun stapler staple "$target" && xcrun stapler validate "$target"; then
            return 0
        fi
    done
    echo 'The accepted ticket could not be stapled and verified.' >&2
    return 1
}

umask 022
mkdir signed
codesign --force --timestamp --options runtime --keychain "$keychain" --sign "$identity" "$app"
codesign --verify --deep --strict "$app"
details="$(codesign -dvvv "$app" 2>&1)"
grep -Fxq "TeamIdentifier=$team" <<< "$details"
grep -Eq '^CodeDirectory .*flags=.*runtime' <<< "$details"
grep -q '^Timestamp=' <<< "$details"
echo "Verified Developer ID, team, hardened runtime and trusted timestamp ($ARCH)."

# A ZIP cannot carry a ticket. Staple the app before creating either final container.
ditto -c -k --keepParent "$app" "$private/submission.zip"
notarize "$private/submission.zip" "$app"
ditto -c -k --keepParent "$app" "signed/$name.zip"
ln -s /Applications "$stage/Applications"
dmg="$PWD/signed/$name.dmg"
hdiutil create -quiet -volname Tasker -srcfolder "$stage" -format UDZO "$dmg"
codesign --timestamp --identifier "$bundle_id.dmg" --keychain "$keychain" --sign "$identity" "$dmg"
codesign --verify --strict "$dmg"
notarize "$dmg" "$dmg"
hdiutil verify "$dmg"
codesign --verify --strict "$dmg"
