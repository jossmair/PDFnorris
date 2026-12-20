"""Run corpus_blur_probe in isolated processes, logging only aggregate counts.

Usage: python scripts/check_blur.py TEST_EXE SOURCES INSERT_REPORT [ORACLE_DIR [characters]]
Optional PDFium comparison uses the original insert report's fixed masks.
"""
import collections
from ctypes import byref, c_double
import hashlib
import json
from math import hypot
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import p0_corpus

def digest(path):
    with path.open('rb') as f:
        return hashlib.file_digest(f, 'sha256').hexdigest()

def compare(path, folder, oracle, entry):
    pdf = folder / 'result.pdf'
    if not pdf.exists():
        return 'no_copy'
    if 'mask_view' not in entry:
        return 'no_mask'
    record = folder / 'mask.json'
    record.write_text(json.dumps(dict(page=entry['page'], mask_view=entry['mask_view'])))
    diff = p0_corpus.run([sys.executable, p0_corpus.__file__, '--oracle-dir', oracle,
                          '--compare', str(path), str(pdf), str(record)], 120)
    if diff.get('changed_pixels_over_2', 0):
        return 'outside_pixels'
    if diff.get('pages_with_glyph_displacement', 0):
        return 'geometry_only'
    return diff['status']


def compare_characters(folder, oracle):
    """Match complete visible rows and measure every matched glyph origin in PDF points."""
    sys.path.insert(0, str(Path(oracle).resolve()))
    import pypdfium2 as pdfium
    import pypdfium2_raw as raw

    evidence = json.loads((folder / "glyphs.json").read_text(encoding="utf8"))
    actual = []
    with pdfium.PdfDocument(folder / "result.pdf") as document:
        page = document[evidence["page"]]
        text = page.get_textpage()
        for index in range(text.count_chars()):
            value = raw.FPDFText_GetUnicode(text, index)
            if not 0 < value <= 0x10ffff or chr(value).isspace():
                continue
            x, y = c_double(), c_double()
            if raw.FPDFText_GetCharOrigin(text, index, byref(x), byref(y)):
                actual.append((chr(value), (x.value, y.value)))

    sequence = "".join(ch for ch, _ in actual)
    used = set()
    counts = collections.Counter()
    for row in evidence["rows"]:
        row = [(ch, pos) for ch, pos in row if not ch.isspace()]
        expected = "".join(ch for ch, _ in row)
        starts = []
        start = sequence.find(expected)
        while start >= 0:
            end = start + len(row)
            if used.isdisjoint(range(start, end)):
                starts.append(start)
            start = sequence.find(expected, start + 1)
        if not starts:
            counts["unmatched"] += len(row)
            continue
        def distances(start):
            return [hypot(x - u, y - v)
                    for (_, (x, y)), (_, (u, v)) in zip(row, actual[start:start + len(row)])]
        start = min(starts, key=lambda offset: sum(distances(offset)))
        used.update(range(start, start + len(row)))
        for delta in distances(start):
            band = "exact" if delta <= 0.01 else "subpixel" if delta <= 0.5 else "shift"
            counts[band] += 1
    return counts


def main(binary, sources, cohort, oracle=None, mode=None):
    job = p0_corpus.memory_job()
    files = {digest(p):p for p in Path(sources).glob('*.pdf')}
    counts = collections.Counter()
    visuals = collections.Counter()
    origins = collections.Counter()
    characters = collections.Counter()
    for entry in json.loads(Path(cohort).read_text(encoding="utf8")):
        path = files[entry['sha256']]
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp)
            try:
                result = subprocess.run([binary, 'corpus_blur_probe', '--ignored', '--nocapture'],
                    env=dict(os.environ, PDFNORRIS_BLUR_PDF=str(path.resolve()),
                             PDFNORRIS_BLUR_OUTPUT=tmp),
                    capture_output=True, timeout=120)
                status = re.search(rb'BLUR ([a-z_]+)', result.stdout)
                origin = re.search(rb"ORIGIN ([a-z_]+)", result.stdout)
                if origin and not result.returncode:
                    origins[origin[1].decode()] += 1
                key = status[1].decode() if status and not result.returncode else 'failed'
            except subprocess.TimeoutExpired:
                key = "timeout"
            if oracle and key != 'no_candidate':
                if mode == "characters":
                    try:
                        characters.update(compare_characters(folder, oracle))
                    except (OSError, ValueError, RuntimeError) as error:
                        characters[f"error_{type(error).__name__}"] += 1
                else:
                    visuals[compare(path, folder, oracle, entry)] += 1
        counts[key] += 1
        if digest(path) != entry['sha256']:
            raise RuntimeError("Source changed")
        print(counts.total(),dict(counts),dict(visuals),dict(origins),dict(characters),flush=True)

if __name__ == '__main__':
    main(*sys.argv[1:])
