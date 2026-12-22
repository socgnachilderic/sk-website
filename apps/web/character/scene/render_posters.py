"""Render the character's posters: the still image shown before the 3D, or
instead of it. One per look: day, night, and the architect's view (schema).

    python3 render_posters.py PUBLIC_DIR SCENE_URL OUT_DIR

Serves PUBLIC_DIR (the site's public/ folder, where the character's files were
just published) and this folder on a local port, opens poster.html in headless
Chrome (software WebGL) and saves a transparent PNG per look.
"""

import asyncio
import base64
import functools
import http.server
import json
import subprocess
import sys
import tempfile
import threading
import time
import urllib.request
from pathlib import Path

import websockets

VARIANTS = ("day", "night", "schema")
SIZE = (160, 240)  # CSS pixels, the character's box on the page is 2:3
SCALE = 2
CHROME_PORT = 9341

here = Path(__file__).resolve().parent


class Handler(http.server.SimpleHTTPRequestHandler):
    """The site's public files, plus poster.html from this folder."""

    def translate_path(self, path):
        if path.split("?")[0] == "/poster.html":
            return str(here / "poster.html")
        return super().translate_path(path)

    def log_message(self, *args):
        pass


def serve(root: Path) -> int:
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(Handler, directory=str(root)))
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server.server_address[1]


def target(port: int) -> str:
    for _ in range(100):
        try:
            request = urllib.request.Request(f"http://127.0.0.1:{port}/json/new?about:blank", method="PUT")
            return json.load(urllib.request.urlopen(request))["webSocketDebuggerUrl"]
        except OSError:
            time.sleep(0.1)
    raise RuntimeError("Chrome did not start")


async def render(socket_url: str, base: str, scene: str, out: Path) -> None:
    async with websockets.connect(socket_url, max_size=2**26) as ws:
        counter = 0

        async def send(method, **params):
            nonlocal counter
            counter += 1
            await ws.send(json.dumps({"id": counter, "method": method, "params": params}))
            while True:
                message = json.loads(await ws.recv())
                if message.get("id") == counter:
                    if "error" in message:
                        raise RuntimeError(message["error"])
                    return message.get("result", {})

        await send("Emulation.setDeviceMetricsOverride", width=SIZE[0], height=SIZE[1], deviceScaleFactor=SCALE, mobile=False)
        await send("Emulation.setDefaultBackgroundColorOverride", color={"r": 0, "g": 0, "b": 0, "a": 0})
        for variant in VARIANTS:
            await send("Page.navigate", url=f"{base}/poster.html?variant={variant}&scene={scene}")
            for _ in range(200):
                result = await send("Runtime.evaluate", expression="window.ready === true", returnByValue=True)
                if result["result"].get("value"):
                    break
                await asyncio.sleep(0.1)
            else:
                raise RuntimeError(f"the {variant} poster never rendered")
            shot = await send("Page.captureScreenshot", format="png", clip={"x": 0, "y": 0, "width": SIZE[0], "height": SIZE[1], "scale": 1})
            (out / f"poster-{variant}.png").write_bytes(base64.b64decode(shot["data"]))


def main() -> None:
    public, scene, out = Path(sys.argv[1]), sys.argv[2], Path(sys.argv[3])
    out.mkdir(parents=True, exist_ok=True)
    port = serve(public)
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as profile:
        chrome = subprocess.Popen(
            ["google-chrome", "--headless=new", f"--remote-debugging-port={CHROME_PORT}", f"--user-data-dir={profile}",
             "--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--no-first-run", "--hide-scrollbars", "about:blank"],
            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
        )
        try:
            asyncio.run(render(target(CHROME_PORT), f"http://127.0.0.1:{port}", scene, out))
        finally:
            chrome.terminate()
            chrome.wait()


if __name__ == "__main__":
    main()
