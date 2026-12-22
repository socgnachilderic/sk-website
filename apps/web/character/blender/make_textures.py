"""Generate the figurine's textures: one matcap per material and the face sprite sheet.

    python3 make_textures.py OUT_DIR

A matcap is a lit sphere seen from the camera: the shader reads it with the
view-space normal, so the model needs no lights at runtime (cheap on phones).
Each matcap is written twice: PNG for Blender's previews, WebP for the web page
(a smooth gradient: about 1.5 KB instead of 20).
The face is a 4x4 sprite sheet (256 px tiles) drawn on a decal over the head.
"""

import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

SIZE = 256
WEBP_QUALITY = 92  # lower bands the gradients


def hex_rgb(value: str) -> np.ndarray:
    value = value.lstrip("#")
    return np.array([int(value[i : i + 2], 16) for i in (0, 2, 4)], dtype=np.float64) / 255


def matcap(light: str, dark: str, rim: str, spec: float, out: Path) -> None:
    """Soft studio sphere: key light from the top left, warm bounce from below, thin rim."""
    ys, xs = np.mgrid[0:SIZE, 0:SIZE]
    x = (xs + 0.5) / SIZE * 2 - 1
    y = 1 - (ys + 0.5) / SIZE * 2
    r2 = np.clip(x * x + y * y, 0, 1)
    z = np.sqrt(1 - r2)
    n = np.stack([x, y, z], axis=-1)
    key = np.array([-0.45, 0.65, 0.62])
    key /= np.linalg.norm(key)
    lambert = np.clip((n @ key + 0.35) / 1.35, 0, 1)
    shade = lambert**1.3
    color = hex_rgb(dark) * (1 - shade[..., None]) + hex_rgb(light) * shade[..., None]
    fresnel = (1 - z) ** 3
    color = color * (1 - 0.6 * fresnel[..., None]) + hex_rgb(rim) * 0.6 * fresnel[..., None]
    half = n + np.array([0, 0, 1.0])
    half /= np.linalg.norm(half, axis=-1, keepdims=True)
    highlight = np.clip(half @ ((key + np.array([0, 0, 1.0])) / np.linalg.norm(key + np.array([0, 0, 1.0]))), 0, 1) ** 60
    color += spec * highlight[..., None]
    image = Image.fromarray((np.clip(color, 0, 1) * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(0.6))
    image.save(out)
    image.save(out.with_suffix(".webp"), quality=WEBP_QUALITY, method=6)


# Face sprite sheet ---------------------------------------------------------
TILE = 256
SCALE = 4  # supersampling for smooth edges
BROWN = (30, 16, 10, 255)
MOUTH = (22, 10, 6, 255)
INK = (17, 17, 16, 255)
WHITE = (255, 255, 255, 255)

# Tile coordinates (0..256) of the eye centres; they must match the glasses'
# rims, which build_figurine.py derives from the same numbers.
EYE_X = (70, 186)
EYE_Y = 116
MOUTH_Y = 174
BLUSH = (214, 96, 72, 46)


def draw_eye(d: ImageDraw.ImageDraw, cx: float, cy: float, openness: float, look: tuple[float, float]) -> None:
    s = SCALE
    w, h = 31, 34 * openness
    if openness < 0.15:
        d.rounded_rectangle([(cx - 20) * s, (cy - 3.5) * s, (cx + 20) * s, (cy + 4.5) * s], radius=4 * s, fill=BROWN)
        return
    # White of the eye, then a large brown iris clipped to it, then two catch-lights.
    eye = Image.new("L", d.im.size, 0)
    ImageDraw.Draw(eye).ellipse([(cx - w) * s, (cy - h) * s, (cx + w) * s, (cy + h) * s], fill=255)
    iris = Image.new("L", d.im.size, 0)
    ix, iy = cx + look[0], cy + 3 + look[1]
    ImageDraw.Draw(iris).ellipse([(ix - 24) * s, (iy - 27) * s, (ix + 24) * s, (iy + 27) * s], fill=255)
    d.ellipse([(cx - w) * s, (cy - h) * s, (cx + w) * s, (cy + h) * s], fill=WHITE)
    canvas = d._image
    canvas.paste(Image.new("RGBA", canvas.size, BROWN), (0, 0), Image.fromarray(np.minimum(np.asarray(eye), np.asarray(iris))))
    if openness > 0.6:
        d.ellipse([(ix + 2) * s, (iy - 19) * s, (ix + 17) * s, (iy - 4) * s], fill=WHITE)
        d.ellipse([(ix - 14) * s, (iy + 8) * s, (ix - 6) * s, (iy + 16) * s], fill=WHITE)


def draw_happy_eye(d: ImageDraw.ImageDraw, cx: float, cy: float) -> None:
    s = SCALE
    d.arc([(cx - 20) * s, (cy - 10) * s, (cx + 20) * s, (cy + 22) * s], 200, 340, fill=BROWN, width=9 * s)


def draw_brow(d: ImageDraw.ImageDraw, cx: float, cy: float, side: int, lift: float) -> None:
    s = SCALE
    y = cy - 58 - lift
    d.line([((cx - 16 * side) * s, (y + 3) * s), (cx * s, (y - 1) * s), ((cx + 15 * side) * s, (y + 2) * s)], fill=INK, width=9 * s, joint="curve")
    for px, py in ((cx - 16 * side, y + 3), (cx + 15 * side, y + 2)):
        d.ellipse([(px - 4.5) * s, (py - 4.5) * s, (px + 4.5) * s, (py + 4.5) * s], fill=INK)


def blush_layer() -> Image.Image:
    """Soft warm cheeks under the outer corners of the eyes."""
    s = SCALE
    layer = Image.new("RGBA", (TILE * s, TILE * s), (0, 0, 0, 0))
    d = ImageDraw.Draw(layer)
    for side, ex in zip((-1, 1), EYE_X):
        cx, cy = ex + 6 * side, EYE_Y + 46
        d.ellipse([(cx - 22) * s, (cy - 12) * s, (cx + 22) * s, (cy + 12) * s], fill=BLUSH)
    return layer.filter(ImageFilter.GaussianBlur(7 * s))


def draw_mouth(d: ImageDraw.ImageDraw, kind: str) -> None:
    s = SCALE
    cx = (EYE_X[0] + EYE_X[1]) / 2
    if kind == "smile":
        d.arc([(cx - 26) * s, (MOUTH_Y - 22) * s, (cx + 26) * s, (MOUTH_Y + 8) * s], 30, 150, fill=MOUTH, width=9 * s)
    elif kind == "grin":
        d.chord([(cx - 26) * s, (MOUTH_Y - 16) * s, (cx + 26) * s, (MOUTH_Y + 18) * s], 0, 180, fill=MOUTH)
        d.chord([(cx - 19) * s, (MOUTH_Y - 4) * s, (cx + 19) * s, (MOUTH_Y + 5) * s], 0, 180, fill=WHITE)
    elif kind == "focus":
        d.rounded_rectangle([(cx - 10) * s, (MOUTH_Y - 3) * s, (cx + 10) * s, (MOUTH_Y + 4) * s], radius=3 * s, fill=MOUTH)


FRAMES = {
    # index: (openness, look, brow lift, mouth, happy eyes)
    0: (1.0, (0, 0), 0, "smile", False),  # default
    1: (0.55, (0, 0), -2, "smile", False),  # blink, half
    2: (0.05, (0, 0), -3, "smile", False),  # blink, closed
    3: (1.0, (0, 0), 4, "grin", True),  # wave: happy
    4: (0.8, (0, 7), -3, "focus", False),  # typing: looking down
    5: (1.0, (-5, 0), 2, "smile", False),  # looking aside
}


def face_sheet(out: Path) -> None:
    sheet = Image.new("RGBA", (TILE * 4 * SCALE, TILE * 4 * SCALE), (0, 0, 0, 0))
    d = ImageDraw.Draw(sheet)
    for index, (openness, look, lift, mouth, happy) in FRAMES.items():
        ox, oy = (index % 4) * TILE, (index // 4) * TILE
        tile = blush_layer()
        td = ImageDraw.Draw(tile)
        for side, ex in zip((-1, 1), EYE_X):
            if happy:
                draw_happy_eye(td, ex, EYE_Y)
            else:
                draw_eye(td, ex, EYE_Y, openness, look)
            draw_brow(td, ex, EYE_Y, side, lift)
        draw_mouth(td, mouth)
        sheet.paste(tile, (ox * SCALE, oy * SCALE))
    del d
    sheet.resize((TILE * 4, TILE * 4), Image.LANCZOS).save(out, optimize=True)


def contact_shadow(out: Path) -> None:
    ys, xs = np.mgrid[0:128, 0:128]
    r = np.hypot((xs - 63.5) / 64, (ys - 63.5) / 64)
    alpha = np.clip(1 - r, 0, 1) ** 2.2
    image = np.zeros((128, 128, 4), dtype=np.uint8)
    image[..., 3] = (alpha * 255).astype(np.uint8)
    Image.fromarray(image).save(out, optimize=True)


MATCAPS = {
    "ink": ("#3A3936", "#0F0F0E", "#4E4D49", 0.08),
    "shirt": ("#4C4B47", "#0F0F0E", "#65635E", 0.06),
    "trousers": ("#45443F", "#0E0E0D", "#5C5A55", 0.05),
    "button": ("#8E8B84", "#3A3936", "#A5A29A", 0.14),
    "leather": ("#4A4845", "#0A0A09", "#5C5A56", 0.30),
    "metal": ("#F2F2F0", "#5C5B58", "#FFFFFF", 0.45),
    "paper": ("#FFFFFF", "#D9D7CF", "#FFFFFF", 0.06),
    "skin": ("#93624A", "#55301F", "#A06C54", 0.06),
    "vermilion": ("#F2483A", "#A81B12", "#FF6A58", 0.08),
    # The night outfit (web page only): a red shirt, cream trousers and buttons.
    "shirt-night": ("#E0402F", "#7E140D", "#F25C49", 0.05),
    "trousers-night": ("#F1ECE2", "#9F988B", "#FFFFFF", 0.04),
}


def chalk(ground: str, line: str, out: Path) -> None:
    """The architect's view: a dark sphere lit only on its outline, so that the
    character reads as a light stroke on the schema's ink (web page only)."""
    ys, xs = np.mgrid[0:SIZE, 0:SIZE]
    x = (xs + 0.5) / SIZE * 2 - 1
    y = 1 - (ys + 0.5) / SIZE * 2
    z = np.sqrt(1 - np.clip(x * x + y * y, 0, 1))
    edge = np.clip(((1 - z) - 0.3) / 0.5, 0, 1) ** 1.6
    color = hex_rgb(ground) * (1 - edge[..., None]) + hex_rgb(line) * edge[..., None]
    image = Image.fromarray((np.clip(color, 0, 1) * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(0.6))
    image.save(out.with_suffix(".webp"), quality=WEBP_QUALITY, method=6)


def main() -> None:
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    for name, (light, dark, rim, spec) in MATCAPS.items():
        matcap(light, dark, rim, spec, out / f"matcap-{name}.png")
    chalk("#151412", "#EFEBE3", out / "matcap-chalk.webp")
    face_sheet(out / "face.png")
    contact_shadow(out / "shadow.png")


if __name__ == "__main__":
    main()
