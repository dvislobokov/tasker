"""Point the repository guides and READMEs at the version in Cargo.toml."""

import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
VERSION = r"\d+\.\d+\.\d+"
PIN = re.compile(rf"(releases/download/v|releases/|tasker_|tasker-)({VERSION})(?=/|\.md|_amd64\.deb|-1\.x86_64\.rpm)")
# Only v0.1.0 has a separate checksum list for the installers added after release.
SUPPLEMENT = re.compile(
    r"\[[^\]\n]+\]\(https://github\.com/dvislobokov/tasker/releases/download/"
    r"v0\.1\.0/SHA256SUMS-Windows\.txt\) · "
)


def main():
    manifest = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    version = re.search(rf'^version = "({VERSION})"$', manifest, re.MULTILINE).group(1)
    if not (ROOT / "docs" / "releases" / f"{version}.md").is_file():
        raise SystemExit(f"Missing release notes for {version}")
    pages = [*ROOT.glob("README*.md"), *(ROOT / "docs").glob("guide*.md")]
    for page in pages:
        original = page.read_bytes().decode("utf-8")
        text = PIN.sub(lambda match: match[1] + version, SUPPLEMENT.sub("", original))
        if text != original:
            page.write_bytes(text.encode("utf-8"))
            print(f"{page.name} now links to v{version}")


if __name__ == "__main__":
    main()
