"""Sculpted cloth folds, the way a stylised character's clothes are sculpted: a few
broad, soft folds placed where real cloth folds (gathered at the belt, bunched
above a rolled cuff, behind a bent knee, stacked on the shoes), rather than the
fine wrinkles a cloth simulation gives, which do not read at this scale.

A fold runs along a path on the garment; its cross-section is a rounded crest
flanked by soft hollows, and it fades toward its ends. A seam is a narrow groove.
Folds displace a garment's vertices along their normals.
"""

import math
from dataclasses import dataclass

import bmesh
from mathutils import Vector, noise


@dataclass(frozen=True)
class Fold:
    path: tuple[Vector, ...]  # points on the garment, in modelling space
    width: float  # half width of the crest
    height: float  # crest height; for a seam, its depth
    seam: bool = False  # a narrow groove instead of a crest
    fan: bool = False  # strongest at the path's start (cloth gathered at a seam), fading along it
    closed: bool = False  # a full ring: no fading at the ends
    uneven: float = 0.0  # how much the height wanders along the fold (0 to 1)

    def cross_section(self, x: float) -> float:
        """Profile across the fold, x in half widths from its middle."""
        if self.seam:
            return -math.exp(-x * x)
        return math.exp(-x * x) - 0.55 * math.exp(-(((x - 1.5) / 0.45) ** 2))

    def along(self, t: float) -> float:
        """Strength along the path, t from 0 (start) to 1 (end)."""
        if self.closed:
            return 1.0
        if self.fan:
            return min(1.0, t / 0.08) * (1 - t) ** 1.3
        return math.sin(math.pi * t) ** 0.6


class FoldField:
    """The summed displacement of folds at any point."""

    def __init__(self, folds) -> None:
        self.items = []
        for fold in folds:
            points = list(fold.path) + ([fold.path[0]] if fold.closed else [])
            segments, total = [], 0.0
            for a, b in zip(points, points[1:]):
                segments.append((a, b, total))
                total += (b - a).length
            reach = fold.width * 3.2
            low = Vector([min(p[k] for p in points) - reach for k in range(3)])
            high = Vector([max(p[k] for p in points) + reach for k in range(3)])
            self.items.append((fold, segments, total, low, high))

    def __call__(self, p: Vector) -> float:
        lift = 0.0
        for fold, segments, total, low, high in self.items:
            if any(p[k] < low[k] or p[k] > high[k] for k in range(3)):
                continue
            distance, at = min(nearest_on_segment(p, a, b, start) for a, b, start in segments)
            x = distance / fold.width
            if x > 3.2:
                continue
            height = fold.height
            if fold.uneven:
                height *= 1 + fold.uneven * noise.noise(p * 60.0)
            lift += height * fold.along(at / total) * fold.cross_section(x)
        return lift


def nearest_on_segment(p: Vector, a: Vector, b: Vector, start: float) -> tuple[float, float]:
    """Distance from p to segment ab, and the path length at the nearest point."""
    ab = b - a
    length_sq = ab.length_squared
    t = 0.0 if length_sq == 0 else max(0.0, min(1.0, (p - a).dot(ab) / length_sq))
    return (p - (a + ab * t)).length, start + t * math.sqrt(length_sq)


def displace(bm: bmesh.types.BMesh, lift_of) -> bmesh.types.BMesh:
    """Move every vertex along its normal by lift_of(position)."""
    bm.normal_update()
    moves = [(v, v.normal * lift_of(v.co)) for v in bm.verts]
    for v, move in moves:
        v.co += move
    bm.normal_update()
    return bm
