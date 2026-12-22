"""Build the owner's character, skinned to an armature, then render previews and/or export it.

    blender --background --factory-startup --python figurine.py -- \
        --source BASE.fbx --textures ../assets/textures [--render OUT_DIR] [--poses] [--export FILE.glb]
        [--shirt black|red] [--beard]

Head: "Base Mesh - 01" by Ncubate Studios, CC BY 4.0
(https://sketchfab.com/3d-models/base-mesh-01-7fd03337ae85486192094b506722375c).
The FBX is not stored in the repository; pass its path with --source. Only its
head is used: this script sculpts a soft face relief on it (nose, cheeks, muzzle,
chin), and adds a short faded haircut with waves and a sharp line-up, glasses and
a 2D sprite face. The body (shirt, belted trousers, shoes, arms) is modelled in
outfit.py. Every material is a matcap multiplied by the vertex colour, which
carries the hair's tint and an ambient occlusion baked at rest.

One mesh, skinned to an armature: Body (the hips, root), Spine (the chest), Head,
and for each arm Arm, Forearm and Hand. The head, hair, face and glasses follow
the Head bone; the neck, shoulders, elbows and wrists blend between bones. Z up,
the character faces -Y and stands about one unit tall.
"""

import argparse
import math
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Matrix, Vector
from mathutils.bvhtree import BVHTree
from mathutils.kdtree import KDTree

sys.path.insert(0, str(Path(__file__).resolve().parent))

from outfit import (  # noqa: E402  (path set above: Blender runs this file as a script)
    NECK_Z,
    POCKET_EMPTY,
    arm_joints,
    arm_pose,
    body_joints,
    build_arm,
    build_body,
    lower_arms,
    lowest_hand_point,
    pocket_hand,
    pocket_pose,
    shorten_legs,
)
from toolkit import (  # noqa: E402
    COLOR,
    Materials,
    Part,
    Surface,
    bake_animation,
    bake_morphs,
    bake_occlusion,
    build_armature,
    export_glb,
    offset_pose,
    patch,
    pose_armature,
    render_view,
    round_box,
    setup_render,
    skinned_object,
    smoothstep,
    superellipse,
    tube,
)

PALETTE = {
    "ink": "#111110",
    "paper": "#F7F7F4",
    "skin": "#5A3526",
    "vermilion": "#D7261E",
    "shirt": "#141413",
    "trousers": "#121211",
    "button": "#5E5C57",
    "leather": "#151413",
    "metal": "#B9B8B3",
}
SHIRTS = {"black": "shirt", "red": "vermilion"}  # black chosen; red kept to compare on the page
OCCLUSION_DISTANCE, OCCLUSION_STRENGTH = 0.05, 0.7  # baked into the vertex colour, at rest

# --- Source head (FBX units after import) --------------------------------------------
HEAD_PIVOT = Vector((0.0, -0.0105, 0.201))  # centre of the neck joint, under the chin
HEAD_CENTER = Vector((0.0, 0.012, 0.345))
HEAD_RADII = Vector((0.14, 0.135, 0.14))  # skull without the ears
HAIR_TOP = 0.009  # thickest hair, added on top of the skull

# --- Face sprite (make_textures.py) ---------------------------------------------------
TILE_PX = 256
EYE_PX = (70, 116)
EYE_Z = 0.317
EYE_SPACING = 0.104  # source distance between the two eye centres
FACE_SIZE = EYE_SPACING * TILE_PX / (TILE_PX - 2 * EYE_PX[0])
FACE_TOP = EYE_Z + EYE_PX[1] / TILE_PX * FACE_SIZE

# --- Haircut: short waves on top, high fade on the sides, sharp line-up ----------------
# Curves give, for an azimuth |phi| (0 at the front, pi at the back), the height of
# a direction from the head centre (unit-sphere z, in head units).
LINE_UP = [(0.0, 0.30), (0.62, 0.30), (0.70, 0.10), (1.20, 0.00), (1.25, -0.30), (1.45, -0.30), (1.50, -0.12), (1.90, -0.12), (2.15, -0.32), (2.60, -0.50), (math.pi, -0.58)]
TOP = [(0.0, 0.30), (0.62, 0.30), (0.78, 0.22), (1.20, 0.12), (1.57, 0.10), (2.40, 0.00), (math.pi, -0.08)]
CROWN = Vector((0.0, 0.35, 0.94)).normalized()
CROWN_X = Vector((1.0, 0.0, 0.0))
CROWN_Y = CROWN.cross(CROWN_X)
# The hair is the skin's material darkened by a vertex colour, so the fade runs
# into the cap without a seam: this tint (linear, per channel) turns the skin's
# matcap into the hair's colour.
HAIR_TINT = (0.075, 0.145, 0.225)

# --- Optional short beard: darker, slightly raised skin below a crisp cheek line,
# joining the sideburns, with the mouth left clear -----------------------------------
CHEEK_LINE = [(0.0, -0.50), (0.25, -0.52), (0.45, -0.60), (0.75, -0.55), (1.05, -0.40), (1.30, -0.31), (1.50, -0.36), (1.62, -0.55), (1.80, -1.30), (math.pi, -1.30)]
MOUTH_PX = (128, 179)  # centre of every mouth drawing in the sprite (make_textures.py)
MOUTH_CLEAR_PX = (30, 13)  # half width and half height kept free of beard
WAVE_LENGTH = 0.19  # radians between two waves
WAVE_DEPTH = 0.0016
WAVE_WANDER = [(3, 0.7, 0.030), (5, 2.1, 0.018)]  # (lobes, phase, radians) the rings wander by

# --- Face relief under the sprite: soft volumes, so the face is not a flat disc.
# (x, z, half width, half height, height[, half height below]), source units seen
# from the front, mirrored when x is not 0. The nose sits between the eyes and the
# mouth (sprite: eyes at z 0.317, mouth from z 0.249 to 0.267), the cheeks under
# the blush.
FACE_RELIEF = [
    (0.0, 0.281, 0.0085, 0.0075, 0.0055, 0.0050),  # tip of the nose, steeper underneath
    (0.0, 0.296, 0.0055, 0.0120, 0.0022),  # bridge, up between the eyes
    (0.0085, 0.2775, 0.0050, 0.0045, 0.0018),  # nostril wings
    (0.0, 0.262, 0.0300, 0.0160, 0.0030),  # the mouth's muzzle
    (0.0, 0.234, 0.0200, 0.0120, 0.0040),  # chin
    (0.058, 0.268, 0.0300, 0.0240, 0.0060),  # cheeks
    (0.050, 0.356, 0.0300, 0.0080, 0.0014),  # brow ridge
]
NOSE_AREA = (0.045, 0.215, 0.322)  # |x| and z range refined for the nose and chin


def curve(points, phi: float) -> float:
    a = abs(phi)
    for (p0, z0), (p1, z1) in zip(points, points[1:]):
        if a <= p1:
            return z0 + (z1 - z0) * (a - p0) / (p1 - p0)
    return points[-1][1]


def head_dir(p: Vector) -> tuple[float, float, float]:
    """(azimuth, height, |x|) of a point, in head units seen from the head centre."""
    u = Vector(((p.x - HEAD_CENTER.x) / HEAD_RADII.x, (p.y - HEAD_CENTER.y) / HEAD_RADII.y, (p.z - HEAD_CENTER.z) / HEAD_RADII.z))
    d = u.normalized()
    return math.atan2(d.x, -d.y), d.z, abs(u.x)


def in_region(lower, upper=None):
    def test(p: Vector) -> bool:
        phi, z, ax = head_dir(p)
        if ax >= 1.02:  # ears
            return False
        return z > curve(lower, phi) and (upper is None or z <= curve(upper, phi))

    return test


def head_transform(scale: float, target: Vector):
    def apply(p: Vector) -> Vector:
        return target + (p - HEAD_PIVOT) * scale

    return apply


# --- Mesh utilities ----------------------------------------------------------------------
def load_head(path: str) -> bmesh.types.BMesh:
    bpy.ops.import_scene.fbx(filepath=path)
    head = None
    for obj in list(bpy.context.scene.objects):
        if obj.type == "MESH" and obj.name == "Head":
            head = bmesh.new()
            head.from_mesh(obj.data)
            head.transform(obj.matrix_world)
            for layer in list(head.loops.layers.uv.values()):  # unused; the face decal has its own
                head.loops.layers.uv.remove(layer)
        bpy.data.objects.remove(obj)
    if head is None:
        raise ValueError("no 'Head' mesh in the source file")
    return head


def subdivide(bm: bmesh.types.BMesh, levels: int) -> bmesh.types.BMesh:
    """Catmull-Clark subdivision through a temporary modifier."""
    mesh = bpy.data.meshes.new("subdiv")
    bm.to_mesh(mesh)
    obj = bpy.data.objects.new("subdiv", mesh)
    bpy.context.scene.collection.objects.link(obj)
    modifier = obj.modifiers.new("subdiv", "SUBSURF")
    modifier.levels = levels
    depsgraph = bpy.context.evaluated_depsgraph_get()
    result = bmesh.new()
    result.from_object(obj, depsgraph)
    bpy.data.objects.remove(obj)
    bpy.data.meshes.remove(mesh)
    return result


def extract(bm: bmesh.types.BMesh, keep) -> bmesh.types.BMesh:
    """Copy of the faces whose centre satisfies `keep`."""
    out = bm.copy()
    bmesh.ops.delete(out, geom=[f for f in out.faces if not keep(f.calc_center_median())], context="FACES")
    bmesh.ops.delete(out, geom=[v for v in out.verts if not v.link_faces], context="VERTS")
    return out


def point_tree(points) -> KDTree:
    points = [p for p in points if p is not None]
    tree = KDTree(len(points))
    for k, p in enumerate(points):
        tree.insert(p, k)
    tree.balance()
    return tree


def curve_points(skin: BVHTree, points, samples: int = 2400) -> KDTree:
    """A head curve laid on the skin, sampled densely for nearest-point queries."""
    hits = []
    for k in range(samples):
        phi = -math.pi + 2 * math.pi * k / samples
        z = curve(points, phi)
        r = math.sqrt(max(0.0, 1 - z * z))
        direction = Vector((HEAD_RADII.x * r * math.sin(phi), -HEAD_RADII.y * r * math.cos(phi), HEAD_RADII.z * z)).normalized()
        hits.append(skin.ray_cast(HEAD_CENTER, direction)[0])
    return point_tree(hits)


def sprite_to_head(px: float, py: float) -> tuple[float, float]:
    """Source (x, z) of a sprite pixel, as the face decal lays it on the head."""
    return -FACE_SIZE / 2 + px / TILE_PX * FACE_SIZE, FACE_TOP - py / TILE_PX * FACE_SIZE


def in_mouth(p: Vector) -> bool:
    mx, mz = sprite_to_head(*MOUTH_PX)
    hw, hh = (v / TILE_PX * FACE_SIZE for v in MOUTH_CLEAR_PX)
    return p.y < HEAD_CENTER.y and ((p.x - mx) / hw) ** 2 + ((p.z - mz) / hh) ** 2 < 1


def conform(region: bmesh.types.BMesh, skin: BVHTree, edges: list[KDTree]) -> bmesh.types.BMesh:
    """Lay a finer region on the coarser skin, and pull its border onto the given curves."""
    border = {v for e in region.edges if e.is_boundary for v in e.verts}
    for v in region.verts:
        if v in border and head_dir(v.co)[2] < 1.0:
            v.co = min((tree.find(v.co) for tree in edges), key=lambda found: found[2])[0]
        v.co = skin.find_nearest(v.co)[0]
    region.normal_update()
    return region


def raise_cap(region: bmesh.types.BMesh, height) -> bmesh.types.BMesh:
    """Lift a region off the skin by height(point) and close its border with a wall
    down to the skin, so the hair has a clean, crisp edge and no gap under it."""
    border_edges = [e for e in region.edges if e.is_boundary]
    foot = {}
    for e in border_edges:
        for v in e.verts:
            if v not in foot:
                foot[v] = region.verts.new(v.co)
    moves = [(v, v.normal * height(v.co)) for v in region.verts if v not in foot.values()]
    for v, move in moves:
        v.co += move
    for e in border_edges:
        a, b = e.link_loops[0].vert, e.link_loops[0].link_loop_next.vert
        region.faces.new((b, a, foot[a], foot[b]))
    bmesh.ops.split_edges(region, edges=border_edges)
    return region


def refine(bm: bmesh.types.BMesh, inside, cuts: int) -> bmesh.types.BMesh:
    """Subdivide, smoothly, the faces whose centre is `inside`, for finer relief."""
    faces = [f for f in bm.faces if inside(f.calc_center_median())]
    edges = list({e for f in faces for e in f.edges})
    bmesh.ops.subdivide_edges(bm, edges=edges, cuts=cuts, use_grid_fill=True, smooth=1.0)
    bm.normal_update()
    return bm


def relief(p: Vector) -> float:
    """Height of the face relief at a point of the skin, before fading off the front."""
    lift = 0.0
    for x, z, half_width, half_height, height, *below in FACE_RELIEF:
        for cx in {x, -x}:
            dz = (p.z - z) / (below[0] if below and p.z < z else half_height)
            lift += height * math.exp(-(((p.x - cx) / half_width) ** 2) - dz * dz)
    return lift


def sculpt_face(skin: bmesh.types.BMesh) -> bmesh.types.BMesh:
    """Raise the face relief on the front of the head, along the skin's normals."""
    x_max, z_min, z_max = NOSE_AREA
    refine(skin, lambda c: abs(c.x) < x_max and z_min < c.z < z_max and c.y < HEAD_CENTER.y - 0.06, 2)
    moves = [(v, v.normal * relief(v.co) * smoothstep(0.3, 0.7, -v.normal.y)) for v in skin.verts]
    for v, move in moves:
        v.co += move
    skin.normal_update()
    return skin


def set_color(bm: bmesh.types.BMesh, color_of) -> bmesh.types.BMesh:
    layer = bm.verts.layers.float_color.new(COLOR)
    for v in bm.verts:
        v[layer] = color_of(v.co)
    return bm


# --- Head --------------------------------------------------------------------------------
def head_weights(_p: Vector) -> dict[str, float]:
    return {"Head": 1.0}


def waves(p: Vector) -> float:
    """Height of the waves, from 0 in a trough to at most 1 on a crest: rings round
    the crown that wander and swell unevenly, like brushed hair, and swirl at the
    crown."""
    d = Vector(((p.x - HEAD_CENTER.x) / HEAD_RADII.x, (p.y - HEAD_CENTER.y) / HEAD_RADII.y, (p.z - HEAD_CENTER.z) / HEAD_RADII.z)).normalized()
    angle = math.acos(max(-1.0, min(1.0, d.dot(CROWN))))
    psi = math.atan2(d.dot(CROWN_Y), d.dot(CROWN_X))
    angle += sum(amount * math.sin(lobes * psi + phase) for lobes, phase, amount in WAVE_WANDER) * smoothstep(0.0, 0.3, angle)
    depth = 0.75 + 0.25 * math.sin(2 * psi + 1.0)
    return depth * 0.5 * (1 + math.cos(2 * math.pi * angle / WAVE_LENGTH))


def on_top(p: Vector) -> float:
    """How far into the cap a point is: 0 on its border, 1 a little way in."""
    phi, z, _ = head_dir(p)
    return smoothstep(0.0, 0.12, z - curve(TOP, phi))


def hair_height(p: Vector) -> float:
    phi, z, _ = head_dir(p)
    top = curve(TOP, phi)
    edge = 0.0050 + (0.0008 - 0.0050) * smoothstep(0.62, 0.95, abs(phi))
    body = edge + (HAIR_TOP - edge) * smoothstep(0.0, 0.35, z - top)
    return body + WAVE_DEPTH * on_top(p) * waves(p)


def hair_color(darkness: float, shade: float = 1.0) -> tuple[float, float, float, float]:
    """Vertex colour from bare skin (0) to hair (1), interpolated geometrically so
    the fade darkens evenly to the eye; `shade` darkens it further."""
    return (*(shade * tint**darkness for tint in HAIR_TINT), 1.0)


def cap_color(p: Vector):
    """Hair, a little darker in the troughs between the waves."""
    return hair_color(1.0, 1.0 - 0.3 * on_top(p) * (1.0 - waves(p)))


def fade_color(beard: bool):
    """The faded hair: a crisp line-up on the forehead and temples, fading to bare
    skin behind and, without a beard, down the sideburns."""

    def color(p: Vector):
        phi, z, _ = head_dir(p)
        low, high = curve(LINE_UP, phi), curve(TOP, phi)
        q = min(1.0, max(0.0, (z - low) / max(high - low, 1e-6)))
        soft = smoothstep(1.30, 1.65, abs(phi))
        if not beard:
            soft = max(soft, smoothstep(0.02, -0.28, z))
        edge = 0.55 + (0.04 - 0.55) * soft  # how dark the line-up is
        return hair_color(edge + (1.0 - edge) * q**0.8)

    return color


def beard_color(p: Vector):
    phi, z, _ = head_dir(p)
    return hair_color(0.80 + (0.40 - 0.80) * smoothstep(1.0, 1.25, abs(phi)) * smoothstep(-0.45, -0.32, z))


def beard_height(p: Vector) -> float:
    """A short beard: slightly raised, flush with the sideburns where it meets them."""
    phi, z, _ = head_dir(p)
    return 0.0018 * (1 - smoothstep(1.05, 1.3, abs(phi)) * smoothstep(-0.42, -0.32, z))


def is_beard(p: Vector) -> bool:
    phi, z, ax = head_dir(p)
    return ax < 1.02 and z < curve(CHEEK_LINE, phi) and not in_mouth(p)


def build_head(head_bm: bmesh.types.BMesh, mats: Materials, beard: bool) -> tuple[Part, Part, Part, Part]:
    skin = sculpt_face(subdivide(head_bm, 1))
    skin_tree = BVHTree.FromBMesh(skin)
    surface = Surface(skin)
    head = Part("Head", HEAD_PIVOT, head_weights)
    head.add(skin.copy(), mats["skin"])

    # Hair: a raised cap on top (finer, for the waves), and a darkened fade on the
    # sides down to the line-up.
    fine = subdivide(head_bm, 2)
    line_up, top = curve_points(skin_tree, LINE_UP), curve_points(skin_tree, TOP)
    hair = Part("Hair", HEAD_PIVOT, head_weights)
    cap = raise_cap(conform(extract(fine, in_region(TOP)), skin_tree, [top]), hair_height)
    hair.add(set_color(cap, cap_color), mats["hair"])
    fade = conform(extract(skin, in_region(LINE_UP, TOP)), skin_tree, [line_up, top])
    for v in fade.verts:
        v.co += v.normal * 0.0004
    hair.add(set_color(fade, fade_color(beard)), mats["hair"])
    if beard:
        mx, mz = sprite_to_head(*MOUTH_PX)
        hw, hh = (v / TILE_PX * FACE_SIZE for v in MOUTH_CLEAR_PX)
        mouth_edge = point_tree(surface.front(mx + hw * math.cos(a), mz + hh * math.sin(a))[0] for a in (2 * math.pi * k / 400 for k in range(400)))
        cheeks = curve_points(skin_tree, CHEEK_LINE)
        stubble = raise_cap(conform(extract(skin, is_beard), skin_tree, [cheeks, mouth_edge]), beard_height)
        hair.add(set_color(stubble, beard_color), mats["hair"])

    # Face decal (sprite tile 0), clipped to the face so it never overhangs.
    x0 = -FACE_SIZE / 2
    bottom = FACE_TOP - FACE_SIZE
    rows = []
    for k in range(49):  # fine enough to follow the relief
        z = FACE_TOP - FACE_SIZE * k / 48
        half = min(-x0, 0.9 * surface.half_width(z))
        if half > 0.01:
            rows.append((z, -half, half))
    face = Part("Face", HEAD_PIVOT, head_weights)
    face.add(
        patch(surface, rows, 48, 0.0008, uv=lambda x, z: ((x - x0) / FACE_SIZE * 0.25, 0.75 + (z - bottom) / FACE_SIZE * 0.25)),
        mats["face"],
    )

    # Glasses: planar rounded-square rims around the sprite's eyes, bridge, temples.
    glasses = Part("Glasses", HEAD_PIVOT, head_weights)
    eye_radius = 31 / TILE_PX * FACE_SIZE
    rim_w, rim_h = eye_radius * 1.3, eye_radius * 1.22
    rims = {}
    for sx in (-1, 1):
        hit, normal = surface.front(sx * EYE_SPACING / 2, EYE_Z)
        facing = (normal + Vector((0, -2.0, 0))).normalized()
        center = hit + facing * 0.01
        right = Vector((0, 0, 1)).cross(facing).normalized()
        up = facing.cross(right).normalized()
        loop = [center + right * dx + up * dz for dx, dz in (superellipse(2 * math.pi * k / 32, rim_w, rim_h, 3.4) for k in range(32))]
        glasses.add(tube(loop, 0.0028, closed=True), mats["glasses"])
        rims[sx] = (center - right * rim_w * sx, center + right * rim_w * sx)
    glasses.add(tube([rims[-1][0], (rims[1][0] + rims[-1][0]) / 2 + Vector((0, -0.001, 0.004)), rims[1][0]], 0.0024), mats["glasses"])
    for sx in (-1, 1):
        outer = rims[sx][1]
        path = [outer]
        for y in (outer.y + 0.02, HEAD_CENTER.y - 0.03, HEAD_CENTER.y - 0.005):
            hit, normal = surface.side(sx, y, outer.z + 0.002)
            path.append(hit + normal * 0.0065)
        glasses.add(tube(path, 0.0022), mats["glasses"])
    return head, hair, face, glasses


# --- Poses: joint rotations in degrees (Euler ZYX), arms aimed by world directions ----------
# At rest the weight is on the right leg, the left hand is in the pocket and the
# right arm hangs loosely, the head turned and tilted. Animations start and end on it.
def relaxed_arm(side: int):
    return arm_pose(side, (side * 0.13, 0.05, -1.0), (side * 0.06, -0.28, -1.0))


REST = {"Body": (0, 0, 0), "Head": (2, -3, 6), **pocket_pose(), **relaxed_arm(-1)}
WAVE_UPPER = Vector((-0.80, -0.22, -0.40))  # right upper arm out to the side
WAVE_FORE = Vector((-0.12, -0.18, 1.0))  # forearm up, palm to the front


def wave_pose(swing: float):
    """The raised right hand, the forearm swung by `swing` degrees about the elbow."""
    fore = Matrix.Rotation(math.radians(swing), 3, "Y") @ WAVE_FORE
    return {**arm_pose(-1, WAVE_UPPER, fore, thumb=Vector((1.0, 0.0, 0.0)), fingers=fore), "Head": (0, -4, 8)}


def typing_pose(dip_left: float = 0.0, dip_right: float = 0.0):
    """Upper arms down, forearms forward, palms down over the keys; a dip lowers the fingers."""
    pose = {"Head": (14, 0, 0)}
    for side, dip in ((1, dip_left), (-1, dip_right)):
        fore = Vector((-side * 0.30, -0.95, -0.02))
        fingers = (fore.normalized() + Vector((0, 0, -0.45 - dip))).normalized()
        pose.update(arm_pose(side, (side * 0.10, -0.32, -0.95), fore, thumb=Vector((-side, 0, 0)), fingers=fingers))
    return pose


WAVE, TYPING = wave_pose(0.0), typing_pose()
FACE_DEFAULT, FACE_HAPPY, FACE_FOCUS = 0, 3, 4
FPS = 30


def keyframes_wave():
    frames, t = [(0, REST), (12, {**REST, **WAVE})], 12
    for i in range(4):
        t += 8
        frames.append((t, {**REST, **wave_pose(16 if i % 2 == 0 else -12)}))
    frames += [(t + 8, {**REST, **WAVE}), (t + 22, REST)]
    return frames


def keyframes_idle():
    """A slow breath: the body sways a little on its feet, the free arm and the head follow."""
    out = offset_pose(REST, REST, {"Body": (0, 1.2, 0), "Head": (-2, 2, -3), "Arm.R": (-1.5, -1, 0), "Forearm.R": (2, 0, 0)})
    return [(0, REST), (60, out), (120, REST)]


def keyframes_typing():
    pattern = [(1, 0), (0, 1), (1, 0), (0, 0), (0, 1), (1, 1), (0, 0), (1, 0)]
    frames = [(i * 4, {**REST, **typing_pose(0.25 * left, 0.25 * right)}) for i, (left, right) in enumerate(pattern)]
    frames.append((len(pattern) * 4, frames[0][1]))
    return frames


def bake_animations(rig: bpy.types.Object, character: bpy.types.Object) -> None:
    """Idle, Wave and Typing, each one NLA track on the armature and one on the
    shape keys: the left hand stays in the pocket, except when typing."""
    bpy.context.scene.frame_start = 0
    for name, frames, pocket_empty in (("Idle", keyframes_idle(), 0.0), ("Wave", keyframes_wave(), 0.0), ("Typing", keyframes_typing(), 1.0)):
        bake_animation(rig, name, frames)
        bake_morphs(character, name, [(frames[0][0], {POCKET_EMPTY: pocket_empty}), (frames[-1][0], {POCKET_EMPTY: pocket_empty})])
    character.data.shape_keys.key_blocks[POCKET_EMPTY].value = 0.0
    pose_armature(rig, REST)


# --- Scene -----------------------------------------------------------------------------------
def build_scene(source: str, textures: Path, beard: bool, shirt: str):
    """The armature, the skinned character at rest, and a keyboard for the typing pose."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    head_bm = load_head(source)
    head_top = max(v.co.z for v in head_bm.verts)
    head_pivot = shorten_legs(Vector((0.0, 0.004, NECK_Z)))
    to_head = head_transform((1.0 - NECK_Z) / (head_top + HAIR_TOP - HEAD_PIVOT.z), head_pivot)

    joints = body_joints() + [("Head", "Spine", head_pivot, head_pivot + Vector((0.0, 0.0, 0.25)))]
    for side in (1, -1):
        joints += arm_joints(side)
    rig = build_armature("Rig", joints)

    mats = Materials(textures, PALETTE)
    mats.add("hair", "skin")
    mats.add("glasses", "ink")
    hand = pocket_hand()
    parts = [(build_body(mats, shirt, hand), shorten_legs)]
    hand.free()
    parts += [(part, to_head) for part in build_head(head_bm, mats, beard)]
    parts += [(build_arm(side, mats, shirt), lower_arms) for side in (1, -1)]
    character = skinned_object("Character", parts, rig)

    keyboard = Part("Keyboard", (0.0, -0.2, 0.33))
    keyboard.add(round_box((0, -0.2, 0.33), (0.24, 0.09, 0.016), 0.007, 3), mats["ink"])
    for row in range(3):
        for col in range(8):
            keyboard.add(round_box((-0.091 + col * 0.026, -0.225 + row * 0.025, 0.34), (0.018, 0.018, 0.008), 0.0035, 2), mats["paper"])
    keyboard_obj = keyboard.build()
    keyboard_obj.hide_render = True
    place_keyboard(keyboard_obj)
    pose_armature(rig, REST)
    bake_occlusion(character, OCCLUSION_DISTANCE, OCCLUSION_STRENGTH, ignore={"face", "glasses"})
    return rig, character, keyboard_obj, mats


def place_keyboard(keyboard: bpy.types.Object) -> None:
    """Put the keyboard just under the fingertips of the typing pose."""
    pose = {**REST, **TYPING}
    lows = [lower_arms(lowest_hand_point(side, pose)) for side in (1, -1)]
    under = (lows[0] + lows[1]) / 2
    keyboard.location = (0.0, under.y + 0.012, under.z - 0.012)


def main() -> None:
    argv = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    parser = argparse.ArgumentParser()
    parser.add_argument("--source", required=True)
    parser.add_argument("--textures", required=True)
    parser.add_argument("--render")
    parser.add_argument("--poses", action="store_true")
    parser.add_argument("--export")
    parser.add_argument("--beard", action="store_true")
    parser.add_argument("--shirt", choices=SHIRTS, default="black")
    args = parser.parse_args(argv)
    textures = Path(args.textures).resolve()

    rig, character, keyboard, mats = build_scene(args.source, textures, args.beard, SHIRTS[args.shirt])
    bpy.context.scene.render.fps = FPS
    print(f"[character] {len(rig.data.bones)} bones, {sum(len(p.vertices) - 2 for p in character.data.polygons)} triangles")

    if args.render:
        setup_render(textures, PALETTE["ink"], (0.24, 0.17))
        mats.preview(True)
        render_view("front", args.render, 0, 8, 1.95)
        render_view("three_quarter", args.render, 35, 8, 1.95)
        render_view("profile", args.render, 90, 8, 1.95)
        render_view("back", args.render, 160, 8, 1.95)
        render_view("face", args.render, 15, 4, 1.3, 0.78, 85)
        render_view("torso", args.render, 20, 6, 1.2, 0.42, 85)
        if args.poses:
            pose_armature(rig, {**REST, **WAVE})
            mats.face_frame(FACE_HAPPY)
            render_view("pose_wave", args.render, 20, 8, 1.95)
            render_view("pose_wave_close", args.render, 25, 10, 1.0, 0.45, 85)
            keyboard.hide_render = False
            pose_armature(rig, {**REST, **TYPING})
            character.data.shape_keys.key_blocks[POCKET_EMPTY].value = 1.0
            mats.face_frame(FACE_FOCUS)
            render_view("pose_typing", args.render, 30, 16, 1.95)
            render_view("pose_typing_close", args.render, 50, 14, 1.0, 0.40, 85)
            keyboard.hide_render = True
            pose_armature(rig, REST)
            mats.face_frame(FACE_DEFAULT)

    if args.export:
        bake_animations(rig, character)
        export_glb(args.export, mats)


if __name__ == "__main__":
    main()
