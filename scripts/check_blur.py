"""Run corpus_blur_probe in isolated processes, logging only aggregate counts."""
import collections
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import p0_corpus

def digest(path):
    with path.open('rb') as f:
        return hashlib.file_digest(f, 'sha256').hexdigest()

def main(binary, sources, cohort):
    job = p0_corpus.memory_job()
    files = {digest(p):p for p in Path(sources).glob('*.pdf')}
    counts = collections.Counter()
    for entry in json.loads(Path(cohort).read_text(encoding="utf8")):
        path = files[entry['sha256']]
        try:
            result = subprocess.run([binary, 'corpus_blur_probe', '--ignored', '--nocapture'],
                env=dict(os.environ, PDFNORRIS_BLUR_PDF=str(path.resolve())),
                capture_output=True, timeout=120)
            status = re.search(rb'BLUR ([a-z_]+)', result.stdout)
            key = status[1].decode() if status and not result.returncode else 'failed'
        except subprocess.TimeoutExpired:
            key = "timeout"
        counts[key] += 1
        if digest(path) != entry['sha256']:
            raise RuntimeError("Source changed")
        print(counts.total(),dict(counts),flush=True)

if __name__ == '__main__':
    main(*sys.argv[1:])
