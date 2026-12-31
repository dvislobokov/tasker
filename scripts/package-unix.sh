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
mkdir -p dist
work="$(mktemp -d dist/.tasker.XXXXXXXX)"
trap 'rm -rf "$work"' EXIT
case "$(uname -s)" in
    Linux)
        name="Tasker-Linux-$arch"
        package="$work/$name"
        mkdir "$package"
        cp "$target/release/tasker" "$package/tasker"
        chmod +x "$package/tasker"
        python3 scripts/stage-package.py --unix "$package"
        tar -czf "dist/$name.tar.gz" -C "$work" "$name"
        printf '%s\n' "dist/$name.tar.gz"
        ;;
    Darwin)
        stage="$work/image"
        app="$stage/Tasker.app/Contents"
        resources="$app/Resources"
        mkdir -p "$app/MacOS" "$resources" "$work/Tasker.iconset"
        cp "$target/release/tasker" "$app/MacOS/Tasker"
        chmod +x "$app/MacOS/Tasker"
        cp packaging/Tasker.plist "$app/Info.plist"
        plutil -replace CFBundleShortVersionString -string "$version" "$app/Info.plist"
        plutil -replace CFBundleVersion -string "$version" "$app/Info.plist"
        plutil -lint "$app/Info.plist"
        python3 scripts/stage-package.py --unix "$resources"
        for size in 16 32 128 256 512; do
            base="$work/Tasker.iconset/icon_${size}x$size"
            sips -z "$size" "$size" assets/apps/tasker.png --out "$base.png" >/dev/null
            double=$((size * 2))
            sips -z "$double" "$double" assets/apps/tasker.png --out "$base@2x.png" >/dev/null
        done
        iconutil -c icns "$work/Tasker.iconset" -o "$resources/Tasker.icns"
        codesign --force --sign - "$stage/Tasker.app"
        codesign --verify --strict "$stage/Tasker.app"
        test "$(lipo -archs "$app/MacOS/Tasker")" = "$arch"
        ditto -c -k --keepParent "$stage/Tasker.app" "$work/Tasker.zip"
        ln -s /Applications "$stage/Applications"
        image="dist/Tasker-macOS-$arch.dmg"
        hdiutil create -quiet -ov -volname Tasker -srcfolder "$stage" -format UDZO "$image"
        hdiutil verify "$image"
        mv "$work/Tasker.zip" "dist/Tasker-macOS-$arch.zip"
        # Publish the same clean, signed bundle used in the ZIP and disk image.
        if [ -e dist/Tasker.app ] || [ -L dist/Tasker.app ]; then
            mv dist/Tasker.app "$work/previous.app"
        fi
        mv "$stage/Tasker.app" dist/Tasker.app
        printf '%s\n' "dist/Tasker-macOS-$arch.zip" "$image"
        ;;
    *) printf '%s\n' "Tasker packaging supports Linux and macOS." >&2; exit 1 ;;
esac
