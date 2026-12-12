#!/usr/bin/env python3
"""Stamp content hashes into a built web page's asset URLs (cache busting).

GitHub Pages serves every file with `Cache-Control: max-age=600` and the
asset names never change (pkg/orb_web.js, pkg/orb_web_bg.wasm,
orb_worklet.wasm), so a phone that opened the app before a deploy can keep
running the old module from its disk cache / restored tab long after the new
build is live (seen 2026-12-12: the new RBR 707 row was deployed and the
phone still showed the old one). Appending `?v=<sha256 prefix>` of the
file's own bytes makes each deploy's URLs new to the browser while the
server ignores the query and serves the same file, so even a stale cached
index.html (at most max-age old) still loads working assets.

Usage: stamp-web-assets.py INDEX_HTML URL_PATH=FILE [URL_PATH=FILE ...]
Each URL_PATH must appear in INDEX_HTML; a missing one is an error, so a
renamed asset fails the build instead of silently losing the stamp.
"""

import hashlib
import pathlib
import sys


def main(argv):
    if len(argv) < 3:
        print(__doc__)
        return 2
    index = pathlib.Path(argv[1])
    html = index.read_text(encoding="utf-8")
    for pair in argv[2:]:
        url, _, path = pair.partition("=")
        if not url or not path:
            print(f"stamp-web-assets: bad pair {pair!r}, want URL_PATH=FILE")
            return 2
        digest = hashlib.sha256(pathlib.Path(path).read_bytes()).hexdigest()[:12]
        stamped = f"{url}?v={digest}"
        if url not in html:
            print(f"stamp-web-assets: {url} not found in {index}")
            return 1
        html = html.replace(url, stamped)
        print(f"stamped {stamped}")
    index.write_text(html, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
