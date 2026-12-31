"""Stage Tasker's runtime files and consolidate third-party notices."""
import argparse
from pathlib import Path
from shutil import copyfile

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / "assets" / "licenses"
GPUI_NOTICE = """Tasker includes a modified version of GPUI from Zed Industries.
https://github.com/zed-industries/zed
Tasker changes window controls, hit testing and grid sizing."""


def section(label, source):
    text = source.read_text(encoding="utf-8-sig").strip()
    if not text:
        raise ValueError(f"Empty license file: {source}")
    return f"===== {label} =====\n\n{text}"


def notices(unix, legacy):
    # Some attributions refer to other license files by name. Keep the names as headings.
    gpui = legacy / "gpui-APACHE.txt" if legacy else ROOT / "vendor/gpui/LICENSE-APACHE"
    parts = ["Tasker third-party notices", GPUI_NOTICE, section("gpui-APACHE.txt", gpui)]
    if unix:
        parts.append("Tasker includes xattr with a compatibility change for errno handling.")
        for license_id in ("MIT", "APACHE"):
            parts.append(section(f"xattr-{license_id}.txt", ROOT / f"vendor/xattr/LICENSE-{license_id}"))

    # An older Windows ZIP has the font and icon licenses for that specific version.
    for source in sorted((legacy or ASSETS).glob("*.txt")):
        if source.name != "gpui-APACHE.txt":
            parts.append(section(source.name, source))
    return ("\n\n".join(parts) + "\n").encode("utf-8")


def stage_windows(folder, exe):
    # Only clean old build outputs in these two managed folders. Never follow a junction.
    if (folder.parent != ROOT / "dist" or folder.resolve() != folder
            or folder.name not in ("Tasker-Windows-x86_64", "Tasker-Windows-aarch64")):
        raise ValueError(f"Unexpected Windows staging directory: {folder}")
    folder.mkdir(parents=True, exist_ok=True)
    for name in ("Tasker.exe", "THIRD-PARTY-NOTICES.txt"):
        if (folder / name).resolve() != folder / name:
            raise ValueError(f"Unexpected link in Windows staging directory: {name}")
    copyfile(exe, folder / "Tasker.exe")
    # Old versions copied these repository files alongside the executable.
    legacy = ["build.md", "licenses/gpui-APACHE.txt", "licenses/gpui-changes.md"]
    legacy.extend(p.relative_to(ROOT) for p in ROOT.glob("README*.md"))
    legacy.extend(p.relative_to(ROOT) for p in (ROOT / "docs").rglob("*") if p.is_file())
    legacy.extend(f"assets/apps/{name}.png" for name in ("tasker", "windows", "linux", "apple"))
    legacy.extend(f"licenses/{p.name}" for p in ASSETS.glob("*.txt"))
    for name in legacy:
        path = folder / name
        if path.is_file() and path.resolve() == path:
            path.unlink()
    for name in ("docs/releases", "docs/screenshots", "docs", "assets/apps", "assets", "licenses"):
        path = folder / name
        if path.is_dir() and path.resolve() == path and not any(path.iterdir()):
            path.rmdir()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    targets = parser.add_mutually_exclusive_group(required=True)
    targets.add_argument("--windows-exe", type=Path, help="Stage a portable Windows executable")
    targets.add_argument("--unix", action="store_true", help="Include the xattr licenses")
    targets.add_argument("--legacy-windows", type=Path, metavar="LICENSES",
                         help="Collect notices from a previous portable ZIP")
    args = parser.parse_args()
    content = notices(args.unix, args.legacy_windows)
    folder = args.folder.absolute()
    if args.windows_exe:
        stage_windows(folder, args.windows_exe)
    (folder / "THIRD-PARTY-NOTICES.txt").write_bytes(content)


if __name__ == "__main__":
    main()
