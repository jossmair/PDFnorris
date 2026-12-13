"""Compare single-letter corrections from p0_corpus.py --phase text --keep.

Run locally with PyMuPDF installed. Only aggregate counts go to stdout.
Input documents, hashes, extracted text and reports remain private.
"""
import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path
import unicodedata

import fitz


def letters(page):
    # Keep extraction order. Retain the origin even for glyphs whose font
    # maps to a ligature. Ignore whitespace here and count it separately.
    glyphs = []
    spaces = 0
    lines = 0
    for block in page.get_text("rawdict", flags=0)["blocks"]:
        for line in block.get("lines", []):
            lines += 1
            for span in line["spans"]:
                style = (span["font"], span["flags"], span["color"], round(span["size"], 2))
                for char in span["chars"]:
                    for letter in unicodedata.normalize("NFKC", char["c"]):
                        if letter.isspace():
                            spaces += 1
                        else:
                            glyphs.append((letter, style, char["origin"]))
    return glyphs, spaces, lines


def nearby_text(page, before, after, box):
    # Check every original non-space glyph outside the edit, even when
    # extraction order changes. Match each occurrence at most once.
    remaining = Counter((c, style, round(x * 100), round(y * 100))
                        for c, style, (x, y) in after)
    left, top, right, bottom = box
    checked = 0
    rotation = page.rotation_matrix
    for c, style, (x, y) in before:
        point = fitz.Point(x, y) * rotation
        if left - 2 <= point.x <= right + 2 and top - 2 <= point.y <= bottom + 2:
            continue
        checked += 1
        key = (c, style, round(x * 100), round(y * 100))
        if not remaining[key]:
            key = next((candidate for dx in range(-5, 6) for dy in range(-5, 6)
                        if remaining[candidate := (c, style, key[2] + dx, key[3] + dy)]), None)
            if key is None:
                return "neighbour_difference"
        remaining[key] -= 1
    return "neighbours_preserved" if checked else "no_neighbours"


def measure(source, copy, page, record, insertion):
    with fitz.open(source) as a, fitz.open(copy) as b:
        before, spaces, lines = letters(a[page])
        after, new_spaces, new_lines = letters(b[page])
        status = nearby_text(a[page], before, after, record["mask_view"])
    metrics = Counter({status: 1})
    if insertion:
        if record.get("words_match") and status == "neighbours_preserved":
            metrics["words_and_neighbours"] += 1
        if new_spaces == spaces + 1:
            metrics["one_more_space"] += 1
        if lines == new_lines:
            metrics["same_line_count"] += 1
        return metrics
    if spaces != new_spaces:
        metrics["space_count_changed"] += 1
    if lines != new_lines:
        metrics["line_count_changed"] += 1
    if len(before) != len(after) or sum(a[0] != b[0] for a, b in zip(before, after)) != 1:
        metrics["other_text_difference"] += 1
        return metrics
    metrics["single_substitution"] += 1
    if all(a[1] == b[1] for a, b in zip(before, after)):
        metrics["same_styles"] += 1
    if all(abs(a[2][1] - b[2][1]) <= 0.05 for a, b in zip(before, after)):
        metrics["same_y"] += 1
    if all(max(abs(x - y) for x, y in zip(a[2], b[2])) <= 0.05 for a, b in zip(before, after)):
        metrics["same_xy"] += 1
    return metrics


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--sources", type=Path, required=True)
    parser.add_argument("--results", type=Path, nargs="+", required=True)
    args = parser.parse_args()
    fitz.TOOLS.mupdf_display_errors(False)
    fitz.TOOLS.mupdf_display_warnings(False)
    files = {}
    for path in args.sources.rglob("*.pdf"):
        with path.open("rb") as stream:
            files[hashlib.file_digest(stream, "sha256").hexdigest()] = path
    reports = [json.loads((d / "report.json").read_text(encoding="utf8")) for d in args.results]
    shared = set.intersection(*({r["sha256"] for r in rows if r["status"] == "ok"} for rows in reports))
    for directory, rows in zip(args.results, reports):
        insertion = json.loads((directory / "environment.json").read_text(encoding="utf8"))["phase"] == "insert"
        counts = Counter()
        common = Counter()
        for i, row in enumerate(rows, 1):
            if row["status"] != "ok":
                counts["not_measured"] += 1
                continue
            if row["id"] != f"case-{i:04d}":
                raise ValueError("Unexpected report order")
            try:
                result = measure(files[row["sha256"]], directory / row["id"] / "result.pdf", row["page"], row, insertion)
            except Exception:
                counts["reader_error"] += 1
            else:
                counts["measured"] += 1
                counts.update(result)
                if row["sha256"] in shared:
                    common["measured"] += 1
                    common.update(result)
        print(json.dumps({"pymupdf": fitz.VersionBind, "common": dict(common), **counts}, sort_keys=True), flush=True)


if __name__ == "__main__":
    main()
