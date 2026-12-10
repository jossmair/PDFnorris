"""Check that an exported scan retains visible text against a flat paper background."""
import argparse
import json
from pathlib import Path
from statistics import median

from PIL import Image, ImageChops


def foreground_fraction(path: Path) -> float:
    with Image.open(path) as source:
        image = source.convert("L")
    width, height = image.size
    corners = [image.getpixel(p) for p in ((0, 0), (width - 1, 0),
                                          (0, height - 1), (width - 1, height - 1))]
    background = Image.new("L", image.size, round(median(corners)))
    differences = ImageChops.difference(image, background).histogram()
    return sum(differences[16:]) / (width * height)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("reference", type=Path)
    parser.add_argument("export", type=Path)
    args = parser.parse_args()
    reference = foreground_fraction(args.reference)
    if reference < 0.001:
        parser.error("The reference needs visible ink on a flat background")
    exported = foreground_fraction(args.export)
    visible = exported >= reference * 0.5
    print(json.dumps({"reference_ink": reference, "export_ink": exported,
                      "scan_visible": visible}, indent=2))
    return int(not visible)


if __name__ == "__main__":
    raise SystemExit(main())
