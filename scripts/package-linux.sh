#!/usr/bin/env bash
# Build the three x86-64 packages from the same locked release binary.
set -euo pipefail
cd "$(dirname "$0")/.."
[[ "$(uname -sm)" == "Linux x86_64" ]]
cargo build --locked --release --bin tasker
bin="$(realpath "${CARGO_TARGET_DIR:-target}/release/tasker")"
version="$("$bin" --version)"
version="${version#Tasker }"
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
out="$PWD/dist"
stage="$work/stage"
mkdir -p "$out"
install -Dm755 "$bin" "$stage/usr/bin/tasker"
install -Dm644 packaging/tasker.desktop "$stage/usr/share/applications/tasker.desktop"
install -Dm644 assets/icons/tasker.svg "$stage/usr/share/icons/hicolor/scalable/apps/tasker.svg"
sed -i 's/#171d29/#2055d6/' "$stage/usr/share/icons/hicolor/scalable/apps/tasker.svg"
install -d "$stage/usr/share/doc/tasker/assets/apps" "$stage/usr/share/licenses/tasker"
install -m644 README*.md build.md "$stage/usr/share/doc/tasker/"
cp -a docs "$stage/usr/share/doc/tasker/"
install -m644 assets/apps/{tasker,windows,linux,apple}.png "$stage/usr/share/doc/tasker/assets/apps/"
licenses="$stage/usr/share/licenses/tasker"
install -m644 assets/licenses/* "$licenses/"
install -m644 vendor/gpui/LICENSE-APACHE "$licenses/gpui-APACHE.txt"
install -m644 vendor/gpui/TASKER.md "$licenses/gpui-changes.md"
install -m644 vendor/xattr/LICENSE-MIT "$licenses/xattr-MIT.txt"
install -m644 vendor/xattr/LICENSE-APACHE "$licenses/xattr-APACHE.txt"
desktop-file-validate "$stage/usr/share/applications/tasker.desktop"

# Link-time requirements come from the actual ELF binary. GPUI also loads
# Vulkan and desktop libraries dynamically, so list those explicitly.
mkdir -p "$work/debian" "$stage/DEBIAN"
cat > "$work/debian/control" <<'CONTROL'
Source: tasker
Section: utils
Priority: optional
Maintainer: Tasker <196775686+dvislobokov@users.noreply.github.com>

Package: tasker
Architecture: amd64
Description: Native desktop task manager
CONTROL
deps="$(cd "$work" && dpkg-shlibdeps -O -e"$bin")"
[[ "$deps" == shlibs:Depends=* ]]
cat > "$stage/DEBIAN/control" <<CONTROL
Package: tasker
Version: $version
Architecture: amd64
Section: utils
Priority: optional
Maintainer: Tasker <196775686+dvislobokov@users.noreply.github.com>
Homepage: https://github.com/dvislobokov/tasker
Installed-Size: $(du -sk "$stage/usr" | cut -f1)
Depends: ${deps#shlibs:Depends=}, libvulkan1, libwayland-client0, libfontconfig1, libx11-xcb1
Description: Native process, service and resource monitor
 Inspect processes, hardware activity, system services and network sockets.
CONTROL
deb="$out/tasker_${version}_amd64.deb"
dpkg-deb --root-owner-group --build "$stage" "$deb"
[[ "$(dpkg-deb --field "$deb" Architecture)" == amd64 ]]
[[ "$(dpkg-deb --field "$deb" Version)" == "$version" ]]
dpkg-deb --extract "$deb" "$work/deb"
cmp "$bin" "$work/deb/usr/bin/tasker"

rpmbuild -bb --define "_topdir $work/rpmbuild" \
  --define "tasker_stage $stage" --define "tasker_version $version" packaging/tasker.spec
rpmfile="$out/tasker-$version-1.x86_64.rpm"
cp "$work/rpmbuild/RPMS/x86_64/$(basename "$rpmfile")" "$rpmfile"
rpm -K "$rpmfile"
[[ "$(rpm -qp --qf '%{VERSION} %{ARCH}' "$rpmfile")" == "$version x86_64" ]]
mkdir "$work/rpm"
(cd "$work/rpm" && rpm2cpio "$rpmfile" | cpio -id --quiet)
[[ "$("$work/rpm/usr/bin/tasker" --version)" == "Tasker $version" ]]

# Pin the packager and the embedded runtime separately. Neither download
# is executed or inserted into an image until its published hash matches.
fetch() {
  curl --proto '=https' --tlsv1.2 -fsSL --retry 4 "$1" -o "$2"
  printf '%s  %s\n' "$3" "$2" | sha256sum --check -
}
fetch https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage \
  "$work/appimagetool" ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0
fetch https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64 \
  "$work/runtime" 2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d
chmod +x "$work/appimagetool"
appdir="$work/Tasker.AppDir"
mkdir "$appdir"
cp -a "$stage/usr" "$appdir/"
# Keep keyboard support available even on minimal desktops. Limit the
# loader search path to this image so launched programs keep their own ABI.
libdir="$appdir/usr/lib"
bundle_lib() {
  local name="$1" package="$2"
  install -Dm644 "/usr/lib/x86_64-linux-gnu/$name" "$libdir/$name"
  install -Dm644 "/usr/share/doc/$package/copyright" \
    "$appdir/usr/share/licenses/tasker/$package.txt"
}
bundle_lib libxkbcommon.so.0 libxkbcommon0
bundle_lib libxkbcommon-x11.so.0 libxkbcommon-x11-0
bundle_lib libxcb-xkb.so.1 libxcb-xkb1
patchelf --set-rpath '$ORIGIN/../lib' "$appdir/usr/bin/tasker"
patchelf --set-rpath '$ORIGIN' "$libdir/libxkbcommon-x11.so.0"
check_bundled() {
  local resolved
  resolved="$(ldd "$1" | awk -v lib="$2" '$1 == lib {print $3}')"
  [[ -n "$resolved" && "$resolved" -ef "$libdir/$2" ]]
}
check_bundled "$appdir/usr/bin/tasker" libxkbcommon-x11.so.0
check_bundled "$libdir/libxkbcommon-x11.so.0" libxcb-xkb.so.1
check_bundled "$libdir/libxkbcommon-x11.so.0" libxkbcommon.so.0
ln -s usr/bin/tasker "$appdir/AppRun"
ln -s usr/share/applications/tasker.desktop "$appdir/tasker.desktop"
ln -s usr/share/icons/hicolor/scalable/apps/tasker.svg "$appdir/tasker.svg"
image="$out/Tasker-Linux-x86_64.AppImage"
ARCH=x86_64 VERSION="$version" "$work/appimagetool" --appimage-extract-and-run \
  --runtime-file "$work/runtime" "$appdir" "$image"
chmod +x "$image"
[[ "$("$image" --appimage-extract-and-run --version)" == "Tasker $version" ]]
[[ "$(LANGUAGE=ja_JP.UTF-8 "$image" --appimage-extract-and-run --print-language)" == ja ]]
printf '%s\n' "$image" "$deb" "$rpmfile"
