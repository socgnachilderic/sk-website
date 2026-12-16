"""Shared toolkit for the character scripts: matcap materials, mesh helpers,
parts skinned to an armature, preview renders and glTF export. Runs inside
Blender's Python.
"""

import math
from pathlib import Path

import bmesh
import bpy
import numpy as np
from mathutils import Euler, Matrix, Vector
from mathutils.bvhtree import BVHTree


def srgb_to_linear(c: float) -> float:
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


def hex_rgba(value: str) -> tuple[float, float, float, float]:
    value = value.lstrip("#")
    r, g, b = (srgb_to_linear(int(value[i : i + 2], 16) / 255) for i in (0, 2, 4))
    return (r, g, b, 1.0)


def matcap_chain(tree, image, tint=None) -> bpy.types.NodeSocket:
    """Emission shader reading a matcap with the camera-space normal, optionally
    multiplied by a colour socket (a vertex colour)."""
    nodes, links = tree.nodes, tree.links
    geometry = nodes.new("ShaderNodeNewGeometry")
    to_camera = nodes.new("ShaderNodeVectorTransform")
    to_camera.vector_type = "NORMAL"
    to_camera.convert_from = "WORLD"
    to_camera.convert_to = "CAMERA"
    links.new(geometry.outputs["Normal"], to_camera.inputs["Vector"])
    scale = nodes.new("ShaderNodeVectorMath")
    scale.operation = "MULTIPLY_ADD"
    scale.inputs[1].default_value = (0.495, 0.495, 0.0)
    scale.inputs[2].default_value = (0.5, 0.5, 0.0)
    links.new(to_camera.outputs["Vector"], scale.inputs[0])
    texture = nodes.new("ShaderNodeTexImage")
    texture.image = image
    texture.extension = "EXTEND"
    links.new(scale.outputs["Vector"], texture.inputs["Vector"])
    emission = nodes.new("ShaderNodeEmission")
    color = texture.outputs["Color"]
    if tint is not None:
        multiply = nodes.new("ShaderNodeVectorMath")
        multiply.operation = "MULTIPLY"
        links.new(color, multiply.inputs[0])
        links.new(tint, multiply.inputs[1])
        color = multiply.outputs["Vector"]
    links.new(color, emission.inputs["Color"])
    return emission.outputs["Emission"]


COLOR = "Color"  # vertex colour every material is multiplied by: the hair's tint, the baked occlusion


class Materials:
    """One material per palette entry (base colour for glTF, matcap for previews),
    each multiplied by the vertex colour, plus the face."""

    def __init__(self, textures: Path, colors: dict[str, str]) -> None:
        self.textures = textures
        self.colors = colors
        self.items: dict[str, bpy.types.Material] = {}
        self.preview_links: dict[str, tuple] = {}
        for name in colors:
            self.add(name, name)
        self.items["face"] = self._face()

    def __getitem__(self, name: str) -> bpy.types.Material:
        return self.items[name]

    def add(self, name: str, base: str) -> bpy.types.Material:
        """Material `name`, with the colour and matcap of palette entry `base`."""
        material = bpy.data.materials.new(name)
        material.use_nodes = True
        tree = material.node_tree
        nodes, links = tree.nodes, tree.links
        tint = nodes.new("ShaderNodeVertexColor")
        tint.layer_name = COLOR
        base_color = nodes.new("ShaderNodeMix")
        base_color.data_type = "RGBA"
        base_color.blend_type = "MULTIPLY"
        base_color.inputs[0].default_value = 1.0
        base_color.inputs[6].default_value = hex_rgba(self.colors[base])
        links.new(tint.outputs["Color"], base_color.inputs[7])
        bsdf = nodes["Principled BSDF"]
        links.new(base_color.outputs[2], bsdf.inputs["Base Color"])
        bsdf.inputs["Roughness"].default_value = 0.6
        image = bpy.data.images.load(str(self.textures / f"matcap-{base}.png"), check_existing=True)
        self.preview_links[name] = (bsdf.outputs["BSDF"], matcap_chain(tree, image, tint.outputs["Color"]))
        self.items[name] = material
        return material

    def _face(self) -> bpy.types.Material:
        material = bpy.data.materials.new("face")
        material.use_nodes = True
        tree = material.node_tree
        nodes, links = tree.nodes, tree.links
        bsdf = nodes["Principled BSDF"]
        image = bpy.data.images.load(str(self.textures / "face.png"))
        uv = nodes.new("ShaderNodeUVMap")
        uv.uv_map = "UVMap"
        self.face_mapping = nodes.new("ShaderNodeMapping")
        links.new(uv.outputs["UV"], self.face_mapping.inputs["Vector"])
        texture = nodes.new("ShaderNodeTexImage")
        texture.image = image
        links.new(self.face_mapping.outputs["Vector"], texture.inputs["Vector"])
        links.new(texture.outputs["Color"], bsdf.inputs["Base Color"])
        links.new(texture.outputs["Alpha"], bsdf.inputs["Alpha"])
        emission = nodes.new("ShaderNodeEmission")
        links.new(texture.outputs["Color"], emission.inputs["Color"])
        transparent = nodes.new("ShaderNodeBsdfTransparent")
        mix = nodes.new("ShaderNodeMixShader")
        links.new(texture.outputs["Alpha"], mix.inputs["Fac"])
        links.new(transparent.outputs["BSDF"], mix.inputs[1])
        links.new(emission.outputs["Emission"], mix.inputs[2])
        self.preview_links["face"] = (bsdf.outputs["BSDF"], mix.outputs["Shader"])
        return material

    def preview(self, enabled: bool) -> None:
        for name, (export_socket, preview_socket) in self.preview_links.items():
            tree = self.items[name].node_tree
            tree.links.new(preview_socket if enabled else export_socket, tree.nodes["Material Output"].inputs["Surface"])

    def face_frame(self, index: int) -> None:
        """Offset the face UVs (laid out on tile 0) onto another tile of the 4x4 sheet."""
        self.face_mapping.inputs["Location"].default_value = ((index % 4) * 0.25, -(index // 4) * 0.25, 0)


# --------------------------------------------------------------------------
# Geometry helpers (bmesh, world coordinates).
# --------------------------------------------------------------------------
def smoothstep(a: float, b: float, x: float) -> float:
    t = min(1.0, max(0.0, (x - a) / (b - a)))
    return t * t * (3 - 2 * t)


def superellipse(angle: float, rx: float, ry: float, exponent: float) -> tuple[float, float]:
    c, s = math.cos(angle), math.sin(angle)
    p = 2.0 / exponent
    return (rx * math.copysign(abs(c) ** p, c), ry * math.copysign(abs(s) ** p, s))


def round_box(center, size, bevel: float, segments: int = 5, taper_top: float = 1.0) -> bmesh.types.BMesh:
    """A soft toy block: a box with every edge rounded; optionally narrower at the top."""
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    bmesh.ops.transform(bm, matrix=Matrix.Diagonal((*size, 1.0)), verts=bm.verts)
    bmesh.ops.bevel(bm, geom=list(bm.verts) + list(bm.edges), offset=bevel, segments=segments, profile=0.5, affect="EDGES", clamp_overlap=True)
    if taper_top != 1.0:
        half = size[2] / 2
        for v in bm.verts:
            v.co.x *= 1 + (taper_top - 1) * (v.co.z + half) / size[2]
    bmesh.ops.transform(bm, matrix=Matrix.Translation(center), verts=bm.verts)
    return bm


def merged(pieces) -> bmesh.types.BMesh:
    """One bmesh holding all the pieces (consumes them)."""
    out = bmesh.new()
    for piece in pieces:
        mesh = bpy.data.meshes.new("tmp")
        piece.to_mesh(mesh)
        piece.free()
        out.from_mesh(mesh)
        bpy.data.meshes.remove(mesh)
    return out


def evaluated(bm: bmesh.types.BMesh, modifiers) -> bmesh.types.BMesh:
    """The mesh after a stack of modifiers, each given as (type, {property: value})."""
    mesh = bpy.data.meshes.new("evaluated")
    bm.to_mesh(mesh)
    obj = bpy.data.objects.new("evaluated", mesh)
    bpy.context.scene.collection.objects.link(obj)
    for kind, settings in modifiers:
        modifier = obj.modifiers.new(kind.lower(), kind)
        for key, value in settings.items():
            setattr(modifier, key, value)
    result = bmesh.new()
    result.from_object(obj, bpy.context.evaluated_depsgraph_get())
    bpy.data.objects.remove(obj)
    bpy.data.meshes.remove(mesh)
    return result


def fused(pieces, voxel: float, smoothing: int, faces: int) -> bmesh.types.BMesh:
    """One organic surface from overlapping closed pieces: their union is remeshed
    on a voxel grid, the creases where they meet are rounded off (keeping the
    volume), then the surface is reduced to about `faces` triangles. Smooth input
    pieces: the grid is fine enough to keep their facets."""
    bm = merged(pieces)
    union = evaluated(bm, [
        ("REMESH", {"mode": "VOXEL", "voxel_size": voxel}),
        ("LAPLACIANSMOOTH", {"iterations": smoothing, "lambda_factor": 0.8, "use_volume_preserve": True, "use_normalized": True}),
    ])
    bm.free()
    triangles = sum(len(face.verts) - 2 for face in union.faces)
    result = evaluated(union, [("DECIMATE", {"ratio": min(1.0, faces / triangles)})])
    union.free()
    result.normal_update()
    return result


def transformed(bm: bmesh.types.BMesh, matrix: Matrix) -> bmesh.types.BMesh:
    bmesh.ops.transform(bm, matrix=matrix, verts=bm.verts)
    return bm


def loft(rings, segments: int = 24, exponent: float = 2.0) -> bmesh.types.BMesh:
    """Closed tube through rings of (z, rx, ry[, cx, cy]), capped by two poles."""
    bm = bmesh.new()
    loops = []
    for ring in rings:
        z, rx, ry = ring[:3]
        cx, cy = (ring[3], ring[4]) if len(ring) > 3 else (0.0, 0.0)
        loops.append([bm.verts.new((cx + px, cy + py, z)) for px, py in (superellipse(2 * math.pi * i / segments, rx, ry, exponent) for i in range(segments))])
    for a, b in zip(loops, loops[1:]):
        for i in range(segments):
            j = (i + 1) % segments
            bm.faces.new((a[i], a[j], b[j], b[i]))
    for loop, ring, flip in ((loops[0], rings[0], True), (loops[-1], rings[-1], False)):
        cx, cy = (ring[3], ring[4]) if len(ring) > 3 else (0.0, 0.0)
        pole = bm.verts.new((cx, cy, ring[0]))
        for i in range(segments):
            j = (i + 1) % segments
            bm.faces.new((loop[j], loop[i], pole) if flip else (loop[i], loop[j], pole))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    return bm


def ring_mesh(rings) -> bmesh.types.BMesh:
    """Closed surface through rings of points (each the same length), its two ends
    closed by a pole at the end ring's centre."""
    bm = bmesh.new()
    loops = [[bm.verts.new(p) for p in ring] for ring in rings]
    n = len(loops[0])
    for a, b in zip(loops, loops[1:]):
        for i in range(n):
            j = (i + 1) % n
            bm.faces.new((a[i], a[j], b[j], b[i]))
    for loop, ring in ((loops[0], rings[0]), (loops[-1], rings[-1])):
        pole = bm.verts.new(sum(ring, Vector()) / n)
        for i in range(n):
            bm.faces.new((loop[i], loop[(i + 1) % n], pole))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    return bm


def capsule(x: float, top: float, bottom: float, radius_top: float, radius_bottom: float, segments: int = 20) -> bmesh.types.BMesh:
    """Vertical capsule centred on x, from `top` down to `bottom` (hemispherical ends)."""
    rings = []
    for k in range(1, 6):
        a = math.pi / 2 * k / 5
        r = radius_bottom * math.sin(a)
        rings.append((bottom - radius_bottom * math.cos(a), r, r, x, 0.0))
    for k in range(5, 0, -1):
        a = math.pi / 2 * k / 5
        r = radius_top * math.sin(a)
        rings.append((top + radius_top * math.cos(a), r, r, x, 0.0))
    bm = loft(rings, segments)
    for v in bm.verts:
        if v.co.z < bottom - radius_bottom * 0.99 and abs(v.co.x - x) < 1e-6:
            v.co.z = bottom - radius_bottom
        elif v.co.z > top + radius_top * 0.99 and abs(v.co.x - x) < 1e-6:
            v.co.z = top + radius_top
    return bm


def ellipsoid(center, radii, segments: int = 20, rings: int = 12, rotation=(0, 0, 0), facing=None) -> bmesh.types.BMesh:
    """Ellipsoid; with `facing`, its local -Y points along that normal."""
    bm = bmesh.new()
    bmesh.ops.create_uvsphere(bm, u_segments=segments, v_segments=rings, radius=1.0)
    turn = Vector((0, -1, 0)).rotation_difference(facing).to_matrix().to_4x4() if facing is not None else Matrix()
    matrix = Matrix.Translation(center) @ turn @ Euler([math.radians(a) for a in rotation]).to_matrix().to_4x4() @ Matrix.Diagonal((*radii, 1.0))
    bmesh.ops.transform(bm, matrix=matrix, verts=bm.verts)
    return bm


def tube(points, radius: float, segments: int = 10, closed: bool = False) -> bmesh.types.BMesh:
    """Sweep a circle along a polyline; open ends are rounded."""
    bm = bmesh.new()
    pts = [Vector(p) for p in points]
    count = len(pts)
    ref = None
    rings = []
    for i, p in enumerate(pts):
        t = (pts[(i + 1) % count] - pts[i - 1]) if closed else (pts[min(i + 1, count - 1)] - pts[max(i - 1, 0)])
        t.normalize()
        if ref is None:
            ref = t.cross(Vector((0, 0, 1)) if abs(t.z) < 0.9 else Vector((1, 0, 0))).normalized()
        ref = (ref - t * ref.dot(t)).normalized()
        side = t.cross(ref)
        rings.append([bm.verts.new(p + (ref * math.cos(a) + side * math.sin(a)) * radius) for a in (2 * math.pi * k / segments for k in range(segments))])
    pairs = list(zip(rings, rings[1:])) + ([(rings[-1], rings[0])] if closed else [])
    for a, b in pairs:
        for k in range(segments):
            j = (k + 1) % segments
            bm.faces.new((a[k], a[j], b[j], b[k]))
    if not closed:
        for loop, p, d, flip in ((rings[0], pts[0], pts[0] - pts[1], True), (rings[-1], pts[-1], pts[-1] - pts[-2], False)):
            pole = bm.verts.new(p + d.normalized() * radius * 0.8)
            for k in range(segments):
                j = (k + 1) % segments
                bm.faces.new((loop[j], loop[k], pole) if flip else (loop[k], loop[j], pole))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    return bm


def spline(keys):
    """Smooth curve through (t, value) keys without overshoot (monotone cubic Hermite)."""
    ts = [k[0] for k in keys]
    vs = [k[1] for k in keys]
    slopes = [(vs[i + 1] - vs[i]) / (ts[i + 1] - ts[i]) for i in range(len(ts) - 1)]
    tangents = [slopes[0]]
    for left, right in zip(slopes, slopes[1:]):
        tangents.append(0.0 if left * right <= 0 else 2 / (1 / left + 1 / right))
    tangents.append(slopes[-1])

    def value(t: float) -> float:
        if t <= ts[0]:
            return vs[0]
        if t >= ts[-1]:
            return vs[-1]
        i = next(j for j in range(len(ts) - 1) if t <= ts[j + 1])
        h = ts[i + 1] - ts[i]
        u = (t - ts[i]) / h
        h00, h10, h01, h11 = 2 * u**3 - 3 * u**2 + 1, u**3 - 2 * u**2 + u, -2 * u**3 + 3 * u**2, u**3 - u**2
        return h00 * vs[i] + h10 * h * tangents[i] + h01 * vs[i + 1] + h11 * h * tangents[i + 1]

    return value


def catmull_rom(points, samples: int):
    """Points evenly spread (in parameter) on a Catmull-Rom curve through `points`."""
    pts = [Vector(p) for p in points]
    ext = [2 * pts[0] - pts[1], *pts, 2 * pts[-1] - pts[-2]]
    out = []
    for k in range(samples + 1):
        s = k / samples * (len(pts) - 1)
        i = min(int(s), len(pts) - 2)
        u = s - i
        p0, p1, p2, p3 = ext[i], ext[i + 1], ext[i + 2], ext[i + 3]
        out.append(0.5 * (2 * p1 + (-p0 + p2) * u + (2 * p0 - 5 * p1 + 4 * p2 - p3) * u**2 + (-p0 + 3 * p1 - 3 * p2 + p3) * u**3))
    return out


def sweep(points, radii, segments: int = 20, start_cap: bool = True, end_cap: bool = True, cap_rings: int = 5) -> bmesh.types.BMesh:
    """Circle of varying radius swept along a path (parallel-transport frames).

    A cap is a hemisphere of the end radius centred on the end point, so a part
    rotating about that point keeps a closed, round joint.
    """
    pts = [Vector(p) for p in points]
    tangents = []
    for i in range(len(pts)):
        t = pts[min(i + 1, len(pts) - 1)] - pts[max(i - 1, 0)]
        tangents.append(t.normalized())
    ref = tangents[0].cross(Vector((0, 0, 1)) if abs(tangents[0].z) < 0.9 else Vector((1, 0, 0))).normalized()
    frames = []
    for t in tangents:
        ref = (ref - t * ref.dot(t)).normalized()
        frames.append((ref.copy(), t.cross(ref)))

    rings_spec = []  # (centre, radius, u, v)
    if start_cap:
        u, v = frames[0]
        for k in range(cap_rings, 0, -1):
            a = math.pi / 2 * k / (cap_rings + 1)
            rings_spec.append((pts[0] - tangents[0] * radii[0] * math.sin(a), radii[0] * math.cos(a), u, v))
    for p, r, (u, v) in zip(pts, radii, frames):
        rings_spec.append((p, r, u, v))
    if end_cap:
        u, v = frames[-1]
        for k in range(1, cap_rings + 1):
            a = math.pi / 2 * k / (cap_rings + 1)
            rings_spec.append((pts[-1] + tangents[-1] * radii[-1] * math.sin(a), radii[-1] * math.cos(a), u, v))

    bm = bmesh.new()
    loops = []
    for centre, r, u, v in rings_spec:
        loops.append([bm.verts.new(centre + (u * math.cos(a) + v * math.sin(a)) * r) for a in (2 * math.pi * k / segments for k in range(segments))])
    for a, b in zip(loops, loops[1:]):
        for k in range(segments):
            j = (k + 1) % segments
            bm.faces.new((a[k], a[j], b[j], b[k]))
    first_tip = pts[0] - tangents[0] * radii[0] if start_cap else rings_spec[0][0]
    last_tip = pts[-1] + tangents[-1] * radii[-1] if end_cap else rings_spec[-1][0]
    for loop, tip, flip in ((loops[0], first_tip, True), (loops[-1], last_tip, False)):
        pole = bm.verts.new(tip)
        for k in range(segments):
            j = (k + 1) % segments
            bm.faces.new((loop[j], loop[k], pole) if flip else (loop[k], loop[j], pole))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    return bm


def frame_matrix(origin, x_axis, z_axis) -> Matrix:
    """Matrix placing local X and Z on the given directions (Y completes the right-handed frame)."""
    z = Vector(z_axis).normalized()
    x = (Vector(x_axis) - z * Vector(x_axis).dot(z)).normalized()
    y = z.cross(x)
    m = Matrix((x, y, z)).transposed().to_4x4()
    m.translation = Vector(origin)
    return m


class Surface:
    """Ray-cast helper to place details on a mesh, seen from the front or a side."""

    def __init__(self, bm: bmesh.types.BMesh) -> None:
        self.tree = BVHTree.FromBMesh(bm)

    def front(self, x: float, z: float):
        hit, normal, _, _ = self.tree.ray_cast(Vector((x, -2.0, z)), Vector((0, 1, 0)))
        if hit is None:
            raise ValueError(f"no surface at x={x:.3f} z={z:.3f}")
        return hit, normal

    def half_width(self, z: float) -> float:
        """Largest |x| at which a frontal ray at height z still hits the mesh."""
        low, high = 0.0, 2.0
        for _ in range(24):
            mid = (low + high) / 2
            hit, _, _, _ = self.tree.ray_cast(Vector((mid, -2.0, z)), Vector((0, 1, 0)))
            low, high = (mid, high) if hit is not None else (low, mid)
        return low

    def side(self, sign: float, y: float, z: float):
        hit, normal, _, _ = self.tree.ray_cast(Vector((sign * 2.0, y, z)), Vector((-sign, 0, 0)))
        if hit is None:
            raise ValueError(f"no side surface at y={y:.3f} z={z:.3f}")
        return hit, normal


def patch(surface: Surface, rows, columns: int, offset: float, thickness: float = 0.0, uv=None) -> bmesh.types.BMesh:
    """A sheet draped on the front of a surface; rows are (z, x_left, x_right).

    `offset` lifts the sheet off the surface: a number, or a function of (x, z).
    With `uv(x, z)`, the sheet gets texture coordinates (used by the face decal).
    """
    bm = bmesh.new()
    grid, coords = [], {}
    lift = offset if callable(offset) else (lambda _x, _z: offset)
    for z, x0, x1 in rows:
        line = []
        for k in range(columns + 1):
            x = x0 + (x1 - x0) * k / columns
            hit, normal = surface.front(x, z)
            vert = bm.verts.new(hit + normal * lift(x, z))
            coords[vert] = (x, z)
            line.append(vert)
        grid.append(line)
    for a, b in zip(grid, grid[1:]):
        for k in range(columns):
            bm.faces.new((a[k], b[k], b[k + 1], a[k + 1]))
    bm.normal_update()
    if sum(f.normal.y for f in bm.faces) > 0:
        bmesh.ops.reverse_faces(bm, faces=list(bm.faces))
    if uv is not None:
        layer = bm.loops.layers.uv.new("UVMap")
        for face in bm.faces:
            for loop in face.loops:
                loop[layer].uv = uv(*coords[loop.vert])
    if thickness:
        bmesh.ops.solidify(bm, geom=list(bm.faces), thickness=thickness)
    return bm


WEIGHT_EPSILON = 1e-4


class Part:
    """Sub-meshes merged into one mesh, one material slot each. A part becomes an
    object of its own, rigid about its pivot (`build`), or a piece of a skinned
    mesh (`skinned_object`): then `weights(point)` gives each new vertex its bone
    weights, {bone name: weight}, from its position where it is modelled.
    """

    def __init__(self, name: str, pivot=(0.0, 0.0, 0.0), weights=None) -> None:
        self.name = name
        self.pivot = Vector(pivot)
        self.weights = weights
        self.bm = bmesh.new()
        self.materials: list[bpy.types.Material] = []
        self.groups: list[str] = []  # bone names, in the order of the deform layer's indices

    def add(self, piece: bmesh.types.BMesh, material: bpy.types.Material, smooth: bool = True, weights=None) -> None:
        """Merge a piece; `weights` overrides the part's own weight function. A piece
        without a vertex colour is white."""
        if COLOR not in piece.verts.layers.float_color:
            layer = piece.verts.layers.float_color.new(COLOR)
            for v in piece.verts:
                v[layer] = (1.0, 1.0, 1.0, 1.0)
        if material not in self.materials:
            self.materials.append(material)
        index = self.materials.index(material)
        mesh = bpy.data.meshes.new("tmp")
        piece.to_mesh(mesh)
        piece.free()
        faces_before, verts_before = len(self.bm.faces), len(self.bm.verts)
        self.bm.from_mesh(mesh)
        bpy.data.meshes.remove(mesh)
        self.bm.faces.ensure_lookup_table()
        for face in self.bm.faces[faces_before:]:
            face.material_index = index
            face.smooth = smooth
        weights = weights or self.weights
        if weights is None:
            return
        layer = self.bm.verts.layers.deform.verify()
        self.bm.verts.ensure_lookup_table()
        for v in self.bm.verts[verts_before:]:
            for bone, w in weights(v.co).items():
                if w > WEIGHT_EPSILON:
                    if bone not in self.groups:
                        self.groups.append(bone)
                    v[layer][self.groups.index(bone)] = w

    def build(self, parent=None, parent_pivot=(0, 0, 0), transform=None) -> bpy.types.Object:
        """Create the object; `transform` (point -> point) reshapes geometry and pivot first."""
        if transform is not None:
            for v in self.bm.verts:
                v.co = transform(v.co)
            self.pivot = transform(self.pivot)
        bmesh.ops.transform(self.bm, matrix=Matrix.Translation(-self.pivot), verts=self.bm.verts)
        mesh = bpy.data.meshes.new(self.name)
        self.bm.to_mesh(mesh)
        self.bm.free()
        for material in self.materials:
            mesh.materials.append(material)
        obj = bpy.data.objects.new(self.name, mesh)
        bpy.context.scene.collection.objects.link(obj)
        obj.rotation_mode = "ZYX"
        obj.location = self.pivot - Vector(parent_pivot)
        obj.parent = parent
        return obj


def add_contact_shadow(textures: Path, ink: str, radius: tuple[float, float]) -> None:
    """A soft ink ellipse under the feet, as the page will draw it."""
    shadow = bpy.data.materials.new("Shadow")
    shadow.use_nodes = True
    nodes, links = shadow.node_tree.nodes, shadow.node_tree.links
    nodes.remove(nodes["Principled BSDF"])
    image = nodes.new("ShaderNodeTexImage")
    image.image = bpy.data.images.load(str(textures / "shadow.png"))
    transparent = nodes.new("ShaderNodeBsdfTransparent")
    color = nodes.new("ShaderNodeEmission")
    color.inputs["Color"].default_value = hex_rgba(ink)
    strength = nodes.new("ShaderNodeMath")
    strength.operation = "MULTIPLY"
    strength.inputs[1].default_value = 0.22
    links.new(image.outputs["Alpha"], strength.inputs[0])
    mix = nodes.new("ShaderNodeMixShader")
    links.new(strength.outputs["Value"], mix.inputs["Fac"])
    links.new(transparent.outputs["BSDF"], mix.inputs[1])
    links.new(color.outputs["Emission"], mix.inputs[2])
    links.new(mix.outputs["Shader"], nodes["Material Output"].inputs["Surface"])
    mesh = bpy.data.meshes.new("Shadow")
    bm = bmesh.new()
    rx, ry = radius
    corners = [bm.verts.new((x * rx, y * ry, 0)) for x, y in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    face = bm.faces.new(corners)
    uv = bm.loops.layers.uv.new("UVMap")
    for loop in face.loops:
        loop[uv].uv = (loop.vert.co.x / (2 * rx) + 0.5, loop.vert.co.y / (2 * ry) + 0.5)
    bm.to_mesh(mesh)
    bm.free()
    mesh.materials.append(shadow)
    obj = bpy.data.objects.new("Shadow", mesh)
    obj.location = (0, -0.02, 0.0005)
    bpy.context.scene.collection.objects.link(obj)


def setup_render(textures: Path, ink: str, shadow_radius: tuple[float, float]) -> None:
    scene = bpy.context.scene
    scene.render.engine = "BLENDER_EEVEE"
    scene.render.resolution_x = 1000
    scene.render.resolution_y = 1000
    scene.render.film_transparent = True
    scene.view_settings.view_transform = "Standard"
    scene.world = bpy.data.worlds.new("World")
    add_contact_shadow(textures, ink, shadow_radius)


def render_view(name: str, out_dir: str, azimuth_deg: float, elevation_deg: float = 8, distance: float = 2.6, target_z: float = 0.5, lens: float = 60) -> None:
    scene = bpy.context.scene
    cam = bpy.data.objects.new(name, bpy.data.cameras.new(name))
    cam.data.lens = lens
    scene.collection.objects.link(cam)
    az, el = math.radians(azimuth_deg), math.radians(elevation_deg)
    target = Vector((0, -0.02, target_z))
    cam.location = target + Vector((math.sin(az) * math.cos(el), -math.cos(az) * math.cos(el), math.sin(el))) * distance
    cam.rotation_euler = (target - cam.location).to_track_quat("-Z", "Y").to_euler()
    scene.camera = cam
    scene.render.filepath = f"{out_dir}/{name}.png"
    bpy.ops.render.render(write_still=True)


MORPH_PREFIX = "morph."


def add_morph(bm: bmesh.types.BMesh, name: str, positions) -> None:
    """Record another shape of a piece, its vertices at `positions` (in vertex
    order): it becomes a shape key, a glTF morph target, of the skinned object."""
    layer = bm.verts.layers.float_vector.new(MORPH_PREFIX + name)
    for v, p in zip(bm.verts, positions, strict=True):
        v[layer] = p - v.co


def skinned_object(name: str, parts, armature: bpy.types.Object) -> bpy.types.Object:
    """One mesh object deformed by `armature`, merged from (part, transform) pairs:
    `transform` (point -> point, or None) reshapes a part where it is modelled
    into the armature's space. Vertex groups follow the armature's bone order;
    shapes recorded with `add_morph` become shape keys.
    """
    bones = [bone.name for bone in armature.data.bones]
    merged = bmesh.new()
    materials: list[bpy.types.Material] = []
    for part, transform in parts:
        bm = part.bm
        layer = bm.verts.layers.deform.verify()
        morphs = [m for key, m in bm.verts.layers.float_vector.items() if key.startswith(MORPH_PREFIX)]
        for v in bm.verts:
            if transform is not None:
                moved = transform(v.co)
                for morph in morphs:
                    v[morph] = transform(v.co + v[morph]) - moved
                v.co = moved
            groups = list(v[layer].items())
            if not groups:
                raise ValueError(f"{part.name}: a vertex has no bone weight")
            v[layer].clear()
            total = sum(w for _, w in groups)
            for group, w in groups:
                v[layer][bones.index(part.groups[group])] = w / total
        for material in part.materials:
            if material not in materials:
                materials.append(material)
        for face in bm.faces:
            face.material_index = materials.index(part.materials[face.material_index])
        mesh = bpy.data.meshes.new("tmp")
        bm.to_mesh(mesh)
        bm.free()
        merged.from_mesh(mesh)
        bpy.data.meshes.remove(mesh)
    mesh = bpy.data.meshes.new(name)
    merged.to_mesh(mesh)
    merged.free()
    for material in materials:
        mesh.materials.append(material)
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(obj)
    for bone in bones:
        obj.vertex_groups.new(name=bone)
    obj.parent = armature
    obj.modifiers.new("Armature", "ARMATURE").object = armature
    morphs = [a.name for a in mesh.attributes if a.name.startswith(MORPH_PREFIX)]
    if morphs:
        basis = [0.0] * (3 * len(mesh.vertices))
        mesh.vertices.foreach_get("co", basis)
        obj.shape_key_add(name="Basis", from_mix=False)
        for attribute in morphs:
            offsets = [0.0] * len(basis)
            mesh.attributes[attribute].data.foreach_get("vector", offsets)
            key = obj.shape_key_add(name=attribute.removeprefix(MORPH_PREFIX), from_mix=False)
            key.data.foreach_set("co", [b + o for b, o in zip(basis, offsets)])
            key.value = 0.0  # a new key starts fully applied
            mesh.attributes.remove(mesh.attributes[attribute])
    return obj


def bake_occlusion(obj: bpy.types.Object, distance: float, strength: float, ignore=(), rays: int = 64, smoothing: int = 3) -> None:
    """Multiply the vertex colour by ambient occlusion at the current pose: the
    creases (collar, cuffs, belt, between the fingers and the legs) darken softly,
    which a matcap cannot do by itself. Each vertex casts `rays` over its
    hemisphere (cosine-weighted, turned at random about the normal); a hit counts
    for less the farther it is, nothing beyond `distance`. Faces whose material is
    in `ignore` (overlays such as the face sprite and the glasses) cast no
    occlusion. `strength` 1 keeps the full occlusion, 0 none."""
    depsgraph = bpy.context.evaluated_depsgraph_get()
    evaluated = obj.evaluated_get(depsgraph)
    mesh = evaluated.to_mesh()
    skip = {i for i, material in enumerate(obj.data.materials) if material.name in ignore}
    points = [v.co.copy() for v in mesh.vertices]
    normals = [v.normal.copy() for v in mesh.vertices]
    tree = BVHTree.FromPolygons(points, [tuple(p.vertices) for p in mesh.polygons if p.material_index not in skip])
    edges = np.zeros(2 * len(mesh.edges), dtype=np.int64)
    mesh.edges.foreach_get("vertices", edges)
    evaluated.to_mesh_clear()

    golden = math.pi * (3.0 - math.sqrt(5.0))
    hemisphere = []
    for i in range(rays):
        r = math.sqrt((i + 0.5) / rays)
        hemisphere.append((r * math.cos(i * golden), r * math.sin(i * golden), math.sqrt(1.0 - r * r)))
    random = np.random.default_rng(7)
    visible = np.ones(len(points))
    for index, (point, normal) in enumerate(zip(points, normals)):
        tangent = normal.orthogonal().normalized()
        tangent.rotate(Matrix.Rotation(random.uniform(0.0, 2.0 * math.pi), 3, normal))
        bitangent = normal.cross(tangent)
        origin = point + normal * 1e-4
        blocked = 0.0
        for x, y, z in hemisphere:
            hit = tree.ray_cast(origin, tangent * x + bitangent * y + normal * z, distance)[3]
            if hit is not None:
                blocked += 1.0 - (hit / distance) ** 2
        visible[index] = 1.0 - blocked / rays
    edges = edges.reshape(-1, 2)
    for _ in range(smoothing):
        total, count = visible.copy(), np.ones(len(points))
        for target, source in ((edges[:, 0], edges[:, 1]), (edges[:, 1], edges[:, 0])):
            np.add.at(total, target, visible[source])
            np.add.at(count, target, 1.0)
        visible = total / count

    colors = obj.data.color_attributes[COLOR]
    rgba = np.zeros(4 * len(points))
    colors.data.foreach_get("color", rgba)
    rgba = rgba.reshape(-1, 4)
    rgba[:, :3] *= (1.0 - strength * (1.0 - visible))[:, None]
    colors.data.foreach_set("color", rgba.ravel())


def build_armature(name: str, joints) -> bpy.types.Object:
    """Armature from (bone, parent or None, head, tail), parents first. Each head
    is the joint the bone turns about."""
    data = bpy.data.armatures.new(name)
    rig = bpy.data.objects.new(name, data)
    bpy.context.scene.collection.objects.link(rig)
    bpy.context.view_layer.objects.active = rig
    bpy.ops.object.mode_set(mode="EDIT")
    for bone, parent, head, tail in joints:
        edit = data.edit_bones.new(bone)
        edit.head, edit.tail = Vector(head), Vector(tail)
        if parent is not None:
            edit.parent = data.edit_bones[parent]
    bpy.ops.object.mode_set(mode="OBJECT")
    for bone in rig.pose.bones:
        bone.rotation_mode = "QUATERNION"
    return rig


def pose_armature(rig: bpy.types.Object, pose) -> None:
    """Pose bones by joint rotations: {bone: (x, y, z) degrees, Euler ZYX}, each in
    its parent's frame, whose axes are the world axes at rest. A bone missing from
    the pose is at rest."""
    for bone in rig.pose.bones:
        rest = bone.bone.matrix_local.to_3x3()
        local = Euler([math.radians(a) for a in pose.get(bone.name, (0.0, 0.0, 0.0))], "ZYX").to_matrix()
        bone.rotation_quaternion = (rest.transposed() @ local @ rest).to_quaternion()


def offset_pose(rest, base, deltas):
    out = dict(base)
    for name, d in deltas.items():
        a = out.get(name, rest[name])
        out[name] = (a[0] + d[0], a[1] + d[1], a[2] + d[2])
    return out


def bake_animation(rig: bpy.types.Object, name: str, frames) -> None:
    """One action keying every bone at each (frame, pose), kept in an NLA track
    named after the animation, so each animation sets the whole pose."""
    rig.animation_data_create()
    action = bpy.data.actions.new(name)
    rig.animation_data.action = action
    previous = {}
    for frame, pose in frames:
        pose_armature(rig, pose)
        for bone in rig.pose.bones:
            turn = bone.rotation_quaternion.copy()
            if bone.name in previous:
                turn.make_compatible(previous[bone.name])  # interpolate the short way round
            bone.rotation_quaternion = previous[bone.name] = turn
            bone.keyframe_insert("rotation_quaternion", frame=frame)
    keep_in_track(rig, name, action, int(frames[0][0]))


def bake_morphs(obj: bpy.types.Object, name: str, frames) -> None:
    """Key the object's shape keys at each (frame, {shape key: value}), in an NLA
    track named after the animation: the exporter merges it with the armature's."""
    keys = obj.data.shape_keys
    keys.animation_data_create()
    action = bpy.data.actions.new(f"{name}.morphs")
    keys.animation_data.action = action
    for frame, values in frames:
        for key, value in values.items():
            block = keys.key_blocks[key]
            block.value = value
            block.keyframe_insert("value", frame=frame)
    keep_in_track(keys, name, action, int(frames[0][0]))


def keep_in_track(owner, name: str, action: bpy.types.Action, start: int) -> None:
    """Store an action in its own NLA track, muted: the scene stays at rest (the
    exported default pose and shape key values), and the exporter still exports it."""
    track = owner.animation_data.nla_tracks.new()
    track.name = name
    strip = track.strips.new(name, start, action)
    strip.name = name
    track.mute = True
    owner.animation_data.action = None


def bytes_color(mesh: bpy.types.Mesh) -> None:
    """Store the vertex colour as bytes: the exporter writes it as normalized
    integers rather than floats, a quarter of the size before compression."""
    colors = mesh.color_attributes[COLOR]
    if colors.data_type == "BYTE_COLOR":
        return
    values = np.zeros(4 * len(colors.data))
    colors.data.foreach_get("color", values)
    domain = colors.domain
    mesh.color_attributes.remove(colors)
    colors = mesh.color_attributes.new(COLOR, "BYTE_COLOR", domain)
    colors.data.foreach_set("color", values)
    mesh.color_attributes.active_color = colors


def export_glb(path: str, mats: Materials) -> None:
    mats.preview(False)
    mats.face_frame(0)
    for obj in list(bpy.context.scene.objects):
        if obj.type == "CAMERA" or obj.name == "Shadow":
            bpy.data.objects.remove(obj)
        elif obj.type == "MESH" and COLOR in obj.data.color_attributes:
            bytes_color(obj.data)
    bpy.ops.export_scene.gltf(
        filepath=path,
        export_format="GLB",
        export_yup=True,
        export_apply=False,  # the only modifier is the armature; applying would drop the shape keys
        export_normals=True,
        export_texcoords=True,
        export_materials="EXPORT",
        export_vertex_color="NAME",
        export_vertex_color_name=COLOR,
        export_all_vertex_colors=False,
        export_animations=True,
        export_animation_mode="NLA_TRACKS",
        export_force_sampling=True,
        export_optimize_animation_size=True,
        export_frame_step=1,
    )
