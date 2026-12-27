"""Check the language switcher, local assets and release links without a network."""

import re
from pathlib import Path
from urllib.parse import unquote, urlsplit

ROOT = Path(__file__).resolve().parents[1]
RELEASES = "https://github.com/dvislobokov/tasker/releases/download/"
LINK = re.compile(r'(?:\b(?:href|src)="|\]\()([^")]+)[")]')
HEADING = re.compile(r"^#{1,6}\s+(.+)$", re.MULTILINE)


def headings(path):
    text = path.read_text(encoding="utf-8")
    return {re.sub(r"[^\w -]", "", h.lower()).replace(" ", "-") for h in HEADING.findall(text)}


def main():
    languages = {p.stem for p in (ROOT / "locales").glob("*.json")}
    languages.add("en")
    pages = {code: "README" + ("" if code == "en" else "." + code) + ".md" for code in languages}
    reference = set(LINK.findall((ROOT / "README.md").read_text(encoding="utf-8")))
    packages = {url for url in reference if url.startswith(RELEASES)}
    errors = []

    for name in sorted(pages.values()):
        page = ROOT / name
        links = set(LINK.findall(page.read_text(encoding="utf-8")))
        for other in set(pages.values()) - {name} - links:
            errors.append(f"{name}: missing language link to {other}")
        for url in packages ^ {url for url in links if url.startswith(RELEASES)}:
            errors.append(f"{name}: release link differs from English: {url}")

        for url in links:
            target = urlsplit(url)
            if target.scheme or target.netloc:
                continue
            path = ROOT / unquote(target.path) if target.path else page
            if not path.is_file():
                errors.append(f"{name}: missing file {url}")
            elif target.fragment and unquote(target.fragment) not in headings(path):
                errors.append(f"{name}: missing heading {url}")

    if errors:
        raise SystemExit("\n".join(sorted(errors)))
    print(f"Checked {len(pages)} READMEs with {len(packages)} shared release links each.")


if __name__ == "__main__":
    main()
