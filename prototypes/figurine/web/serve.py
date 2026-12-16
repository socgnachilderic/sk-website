"""Serve the test page on the local network, compressed as the site will be
(brotli, else gzip), so that the page measures realistic transfer sizes.

    python3 serve.py [PORT]

Serves this directory only, without caching, then prints the addresses to open
from a phone on the same Wi-Fi. Stop it with Ctrl+C.
"""

import gzip
import socket
import sys
from functools import lru_cache
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

import brotli

ROOT = Path(__file__).resolve().parent
COMPRESSED = {".html", ".js", ".glb", ".css", ".json", ".svg"}  # images are compressed already
DEFAULT_PORT = 8137


@lru_cache(maxsize=64)
def compressed(path: str, _modified: int, encoding: str) -> bytes:
    """`_modified` is the file's mtime: a new version gets a new cache entry."""
    data = Path(path).read_bytes()
    return brotli.compress(data, quality=11) if encoding == "br" else gzip.compress(data, compresslevel=9)


class Handler(SimpleHTTPRequestHandler):
    extensions_map = {
        **SimpleHTTPRequestHandler.extensions_map,
        ".js": "text/javascript",
        ".glb": "model/gltf-binary",
        ".webp": "image/webp",
    }

    def __init__(self, *args, **kwargs) -> None:
        super().__init__(*args, directory=str(ROOT), **kwargs)

    def end_headers(self) -> None:
        self.send_header("Cache-Control", "no-store")
        super().end_headers()

    def do_GET(self) -> None:
        path = Path(self.translate_path(self.path))
        if path.is_dir() and self.path.split("?")[0].endswith("/"):
            path = path / "index.html"
        accepted = self.headers.get("Accept-Encoding", "")
        encoding = "br" if "br" in accepted else "gzip" if "gzip" in accepted else None
        if encoding is None or path.suffix not in COMPRESSED or not path.is_file():
            super().do_GET()
            return
        body = compressed(str(path), path.stat().st_mtime_ns, encoding)
        self.send_response(200)
        self.send_header("Content-Type", self.guess_type(str(path)))
        self.send_header("Content-Encoding", encoding)
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Vary", "Accept-Encoding")
        self.end_headers()
        self.wfile.write(body)


def lan_address() -> str:
    """The address other devices on the network reach this one at (no packet is sent)."""
    with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as probe:
        probe.connect(("10.255.255.255", 1))
        return probe.getsockname()[0]


def main() -> None:
    port = int(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_PORT
    server = ThreadingHTTPServer(("0.0.0.0", port), Handler)
    print(f"http://127.0.0.1:{port}/  ·  on the phone: http://{lan_address()}:{port}/", flush=True)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass
    finally:
        server.server_close()


if __name__ == "__main__":
    main()
