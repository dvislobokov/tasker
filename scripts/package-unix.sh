#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
cargo build --release --locked --bin tasker
target="target"
if [ -n "$(printenv CARGO_TARGET_DIR || true)" ]; then target="$CARGO_TARGET_DIR"; fi
arch="$(uname -m)"
version="$("$target/release/tasker" --version)"
version="${version#Tasker }"
test -n "$version"
case "$(uname -s)" in
    Linux)
        name="Tasker-Linux-$arch"
        package="dist/$name"
        mkdir -p "$package/licenses" "$package/assets/apps"
        cp "$target/release/tasker" "$package/tasker"
        chmod +x "$package/tasker"
        cp README*.md build.md packaging/tasker.desktop assets/apps/tasker.png "$package/"
        cp -R docs "$package/"
        for icon in tasker windows linux apple; do
            cp "assets/apps/$icon.png" "$package/assets/apps/"
        done
        cp assets/licenses/* "$package/licenses/"
        cp vendor/gpui/LICENSE-APACHE "$package/licenses/gpui-APACHE.txt"
        cp vendor/gpui/TASKER.md "$package/licenses/gpui-changes.md"
        cp vendor/xattr/LICENSE-MIT "$package/licenses/xattr-MIT.txt"
        cp vendor/xattr/LICENSE-APACHE "$package/licenses/xattr-APACHE.txt"
        tar -czf "dist/$name.tar.gz" -C dist "$name"
        printf '%s\n' "dist/$name.tar.gz"
        ;;
    Darwin)
        app="dist/Tasker.app/Contents"
        resources="$app/Resources"
        mkdir -p "$app/MacOS" "$resources/licenses" dist/Tasker.iconset
        cp "$target/release/tasker" "$app/MacOS/Tasker"
        chmod +x "$app/MacOS/Tasker"
        cp packaging/Tasker.plist "$app/Info.plist"
        plutil -replace CFBundleShortVersionString -string "$version" "$app/Info.plist"
        plutil -replace CFBundleVersion -string "$version" "$app/Info.plist"
        plutil -lint "$app/Info.plist"
        cp assets/licenses/* "$resources/licenses/"
        cp vendor/gpui/LICENSE-APACHE "$resources/licenses/gpui-APACHE.txt"
        cp vendor/gpui/TASKER.md "$resources/licenses/gpui-changes.md"
        cp vendor/xattr/LICENSE-MIT "$resources/licenses/xattr-MIT.txt"
        cp vendor/xattr/LICENSE-APACHE "$resources/licenses/xattr-APACHE.txt"
        for size in 16 32 128 256 512; do
            base="$(printf 'dist/Tasker.iconset/icon_%sx%s' "$size" "$size")"
            sips -z "$size" "$size" assets/apps/tasker.png --out "$base.png" >/dev/null
            double=$((size * 2))
            sips -z "$double" "$double" assets/apps/tasker.png --out "$base@2x.png" >/dev/null
        done
        iconutil -c icns dist/Tasker.iconset -o "$resources/Tasker.icns"
        codesign --force --sign - dist/Tasker.app
        codesign --verify --strict dist/Tasker.app
        test "$(lipo -archs "$app/MacOS/Tasker")" = "$arch"
        ditto -c -k --keepParent dist/Tasker.app "dist/Tasker-macOS-$arch.zip"
        stage="$(mktemp -d)"
        trap 'rm -rf "$stage"' EXIT
        ditto dist/Tasker.app "$stage/Tasker.app"
        ln -s /Applications "$stage/Applications"
        image="dist/Tasker-macOS-$arch.dmg"
        hdiutil create -quiet -ov -volname Tasker -srcfolder "$stage" -format UDZO "$image"
        hdiutil verify "$image"
        printf '%s\n' "dist/Tasker-macOS-$arch.zip" "$image"
        ;;
    *) printf '%s\n' "Tasker packaging supports Linux and macOS." >&2; exit 1 ;;
esac
