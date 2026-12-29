#!/usr/bin/env python3
"""Serves the built app to this machine only.

    python3 web/serve.py [--port 18840] [folder]

Without a folder it takes the one that build.sh fills. Port 0 takes a free one.
The address is printed.
"""

import argparse
import os
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SITE = ROOT / os.environ.get("CARGO_TARGET_DIR", "target/web") / "site"


class Handler(SimpleHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    # Python asks the system for the rest, and not every system knows these.
    extensions_map = SimpleHTTPRequestHandler.extensions_map | {
        ".js": "text/javascript",
        ".wasm": "application/wasm",
    }

    def end_headers(self):
        # Threads in the browser need both. The stricter "require-corp" would
        # block the pictures that a mail loads from the web. The first one also
        # cuts off the popup of a sign-in: where one is needed, Chrome gives the
        # same with "Document-Isolation-Policy: isolate-and-credentialless" alone.
        self.send_header("Cross-Origin-Opener-Policy", "same-origin")
        self.send_header("Cross-Origin-Embedder-Policy", "credentialless")
        self.send_header("Cache-Control", "no-cache")
        super().end_headers()

    def log_message(self, *_):
        pass


def main():
    parser = argparse.ArgumentParser(description="Serves the built app to this machine only.")
    parser.add_argument("--port", type=int, default=18840)
    parser.add_argument("folder", nargs="?", type=Path, default=SITE)
    options = parser.parse_args()
    if not (options.folder / "index.html").is_file():
        parser.error(f"{options.folder} has no index.html, run web/build.sh first")
    handler = partial(Handler, directory=options.folder)
    with ThreadingHTTPServer(("127.0.0.1", options.port), handler) as server:
        print(f"http://127.0.0.1:{server.server_port}/", flush=True)
        try:
            server.serve_forever()
        except KeyboardInterrupt:
            pass


if __name__ == "__main__":
    main()
