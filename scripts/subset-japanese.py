"""Rebuild the embedded Japanese UI font from the Noto Sans JP variable TTF."""
import json
import sys
from pathlib import Path

from fontTools import subset
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

ROOT = Path(__file__).resolve().parents[1]
FONTS = ROOT / "assets" / "fonts"


def build(source):
    messages = json.loads((ROOT / "locales/ja.json").read_text(encoding="utf-8"))
    required = {ord(ch) for value in messages.values() for ch in value if ch.isprintable()}
    required.update(range(32, 127))
    # Keep common punctuation and non-Japanese process names legible as well.
    extras = set(range(160, 256)) | set(range(0x400, 0x500))
    extras.update(map(ord, "、。，．・：；？！ー〜～「」『』（）［］｛｝〈〉《》【】〔〕〝〟“”‘’…‥—–−%％≥≤✓→←↑↓↔×＋＝／"))
    font = TTFont(source, recalcTimestamp=False)
    supported = set(font.getBestCmap())
    missing = required - supported
    if missing:
        raise ValueError(f"Source font lacks {sorted(map(chr, missing))}")

    options = subset.Options()
    options.layout_features = ["*"]
    options.name_IDs = ["*"]
    options.name_languages = ["*"]
    options.notdef_outline = True
    options.recommended_glyphs = True
    options.glyph_names = True
    subsetter = subset.Subsetter(options=options)
    subsetter.populate(unicodes=required | (extras & supported))
    subsetter.subset(font)

    for style, weight in (("Regular", 400), ("Medium", 500), ("SemiBold", 600)):
        face = instantiateVariableFont(font, {"wght": weight}, static=True)
        face.recalcTimestamp = False
        face["OS/2"].usWeightClass = weight
        names = {
            1: "Tasker JP", 2: style, 4: f"Tasker JP {style}",
            6: f"TaskerJP-{style}", 16: "Tasker JP", 17: style,
        }
        for record in face["name"].names:
            if record.nameID in names:
                record.string = names[record.nameID].encode(record.getEncoding())
        output = FONTS / f"TaskerJP-{style}.ttf"
        face.save(output)
        with TTFont(output) as saved:
            if not required.issubset(saved.getBestCmap()):
                raise ValueError(f"Incomplete glyph coverage in {output}")
        print(output.name, weight, output.stat().st_size)


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit("Usage: python scripts/subset-japanese.py /path/to/NotoSansJP[wght].ttf")
    build(sys.argv[1])
