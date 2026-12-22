"""The character's body below the head, modelled procedurally in its final units:
a fitted shirt with an open collar and rolled-up sleeves, tucked into belted
trousers cut as one surface from the waist to the hems, leather derbies on a
heeled sole, and arms that bend at the shoulder, elbow and wrist. Each bare
forearm and its hand are one organic surface: palm, fingers and thumb are fused
on a voxel grid, so no seam shows at the wrist or between the fingers.
The garments use the design system's colours: a black shirt (vermilion as an
option) over a white crew-neck undershirt, black trousers, belt and shoes.

Coordinates: Z up, the figurine faces -Y, its feet stand on Z = 0 and the top
of its head reaches about Z = 1. The character's left is +X.

The body is one skinned surface: each vertex gets bone weights from where it is
modelled, so pieces that overlap (sleeve, cuff, forearm, watch, hand) bend
together and no joint shows. Arms are modelled straight and hanging (the bind
pose); poses are given as world directions and turned into joint rotations here
(`arm_pose`, `reach`). The trousers bulge over the hand in the pocket, and carry
a shape key (POCKET_EMPTY) that flattens them when the hand comes out.
"""

import functools
import math

import bmesh
from mathutils import Euler, Matrix, Vector
from mathutils.kdtree import KDTree

from folds import Fold, FoldField, displace
from toolkit import Materials, Part, Surface, add_morph, catmull_rom, ellipsoid, frame_matrix, fused, loft, merged, patch, ring_mesh, round_box, smoothstep, spline, superellipse, sweep, transformed, tube

NECK_Z = 0.592  # pivot of the head, on top of the neck

# --- Shoulders -------------------------------------------------------------------
# The sleeve head is rounded about the shoulder pivot (the deltoid); the shirt's
# shoulder line runs straight from the neck and touches it.
SHOULDER = Vector((0.106, 0.006, 0.492))  # left shoulder pivot (mirrored for the right)
SHOULDER_RADIUS = 0.046
NECK = (0.044, 0.040, 0.568)  # shirt neckline: half width, half depth, z


def shoulder_tangent() -> tuple[float, float]:
    """Front-view point where the line from the neck touches the sleeve head."""
    nx, _, nz = NECK
    dx, dz = SHOULDER.x - nx, SHOULDER.z - nz
    distance = math.hypot(dx, dz)
    along = math.sqrt(distance**2 - SHOULDER_RADIUS**2)
    angle = math.atan2(dz, dx) + math.asin(SHOULDER_RADIUS / distance)
    return nx + along * math.cos(angle), nz + along * math.sin(angle)


def lerp(a: float, b: float, t: float) -> float:
    return a + (b - a) * t


# --- Shirt --------------------------------------------------------------------------
# Cross-sections up to the shoulders: (z, half width, half depth, centre y). The
# shirt is tucked under the belt and blouses a little above it.
LOWER_TORSO = [
    (0.298, 0.103, 0.077, 0.002),  # tucked in
    (0.318, 0.109, 0.082, 0.000),  # belt top
    (0.334, 0.114, 0.086, -0.001),  # blousing over the belt
    (0.364, 0.112, 0.084, -0.003),  # waist
    (0.420, 0.117, 0.087, -0.006),  # chest
    (0.468, 0.119, 0.085, -0.005),
    (0.500, 0.118, 0.081, -0.002),  # under the sleeve head
]


def torso_sections():
    """All sections, the shoulder slope included, each with a row parameter t that
    follows the front outline's length, so rows are evenly spaced along it."""
    tx, tz = shoulder_tangent()
    sections = list(LOWER_TORSO)
    for k in range(5):
        f = k / 4
        sections.append((lerp(tz, NECK[2], f), lerp(tx, NECK[0], f), lerp(0.078, NECK[1], f), lerp(0.0, 0.006, f)))
    lengths = [0.0]
    for (z0, a0, *_), (z1, a1, *_) in zip(sections, sections[1:]):
        lengths.append(lengths[-1] + math.hypot(z1 - z0, a1 - a0))
    return [(length / lengths[-1], *section) for length, section in zip(lengths, sections)]


TORSO = torso_sections()
SECTION_EXPONENT = 2.3

ROW_Z = spline([(t, z) for t, z, *_ in TORSO])
ROW_A = spline([(t, a) for t, _, a, _, _ in TORSO])
ROW_B = spline([(t, b) for t, _, _, b, _ in TORSO])
ROW_Y = spline([(t, y) for t, _, _, _, y in TORSO])

# Open collar: the two top buttons are undone, the fronts part in a V over a
# white undershirt, whose round neckline sits below the base of the neck.
V_BOTTOM = 0.502
UNDERSHIRT_NECK = 0.548
UNDERSHIRT_INSET = 0.004  # under the shirt
NECK_EDGE = NECK[2]
PLACKET = 0.0075  # half width of the button strip
BUTTONS = (0.340, 0.386, 0.432, 0.478)
# Collar leaf seen from the front (|x|, z): its point, then its outer edge up to
# the neck; its lower edge runs from the point back to the opening.
COLLAR_POINT = (0.080, 0.511)
COLLAR_CORNER_Z = 0.527
COLLAR_OUTLINE = [COLLAR_POINT, (0.068, 0.540), (0.054, 0.560)]  # then the band takes over


def opening(z: float) -> float:
    if z <= V_BOTTOM:
        return 0.0
    return NECK[0] * ((z - V_BOTTOM) / (NECK_EDGE - V_BOTTOM)) ** 0.9


def row_at(z: float) -> float:
    """Row parameter t of the torso at height z."""
    low, high = 0.0, 1.0
    for _ in range(40):
        mid = (low + high) / 2
        low, high = (mid, high) if ROW_Z(mid) < z else (low, mid)
    return (low + high) / 2


def section_point(theta: float, a: float, b: float, cy: float, z: float) -> Vector:
    s, c = math.sin(theta), math.cos(theta)
    p = 2.0 / SECTION_EXPONENT
    return Vector((a * math.copysign(abs(s) ** p, s), cy - b * math.copysign(abs(c) ** p, c), z))


def torso_surface(rows: int, columns: int, inset: float, t_from: float = 0.0, with_opening: bool = True, t_to: float = 1.0) -> bmesh.types.BMesh:
    """Quad grid on the torso sections; with the opening, each row is an arc that
    starts and ends exactly on the shirt's front edges, so those edges are clean."""
    bm = bmesh.new()
    grid = []
    for r in range(rows + 1):
        t = lerp(t_from, t_to, r / rows)
        z, a, b, cy = ROW_Z(t), ROW_A(t) - inset, ROW_B(t) - inset, ROW_Y(t)
        w = opening(z) if with_opening else 0.0
        start = math.asin(min(1.0, w / a) ** (SECTION_EXPONENT / 2)) if w > 0 else 0.0
        grid.append([bm.verts.new(section_point(lerp(start, 2 * math.pi - start, c / columns), a, b, cy, z)) for c in range(columns + 1)])
    for lower, upper in zip(grid, grid[1:]):
        for c in range(columns):
            bm.faces.new((lower[c], lower[c + 1], upper[c + 1], upper[c]))
    # Weld the seam on rows where the arc closes on itself.
    bmesh.ops.remove_doubles(bm, verts=[v for line in grid for v in (line[0], line[-1])], dist=1e-7)
    bm.normal_update()
    probe = max(bm.faces, key=lambda f: -f.calc_center_median().y)
    if probe.normal.y > 0:
        bmesh.ops.reverse_faces(bm, faces=list(bm.faces))
    return bm


def torso_point(theta: float, z: float) -> Vector:
    """Point of the shirt at height z, theta degrees round from the front toward the left."""
    t = row_at(z)
    return section_point(math.radians(theta), ROW_A(t), ROW_B(t), ROW_Y(t), z)


def shirt_folds() -> FoldField:
    """The shirt rolls over the belt and is gathered into it; it pulls from the waist
    toward the armpits, hangs in long folds down the back, and shows its seams."""
    folds = [
        # The roll over the belt: overlapping arcs, each at its own height.
        *(Fold(tuple(torso_point(theta, z + 0.002 * math.sin(math.radians(3 * theta))) for theta in range(start, end + 1, 8)), 0.0048, height, uneven=0.6)
          for start, end, z, height in ((-80, 40, 0.330, 0.0030), (10, 140, 0.333, 0.0034), (110, 250, 0.335, 0.0038), (220, 300, 0.331, 0.0032))),
        Fold(tuple(torso_point(theta, 0.3205) for theta in range(0, 360, 8)), 0.0016, 0.0009, seam=True, closed=True),
    ]
    # Pleats gathered into the belt: (angle, length, lean in degrees, height).
    for theta, length, lean, height in ((-41, 0.046, -6, 0.0042), (-23, 0.030, -3, 0.0030), (25, 0.036, 4, 0.0036), (44, 0.052, 7, 0.0044), (-73, 0.040, -5, 0.0040), (69, 0.034, 4, 0.0034), (-104, 0.046, 0, 0.0038), (111, 0.050, 2, 0.0041), (149, 0.056, 6, 0.0045), (171, 0.062, 2, 0.0040), (193, 0.050, -3, 0.0044), (215, 0.056, -7, 0.0039)):
        path = tuple(torso_point(theta + lean * f, 0.322 + length * f) for f in (0.0, 0.5, 1.0))
        folds.append(Fold(path, 0.0050, height, fan=True))
    for side in (-1, 1):
        folds.append(Fold((torso_point(side * 27, 0.350), torso_point(side * 47, 0.392), torso_point(side * 63, 0.434)), 0.0060, 0.0026))  # drag toward the armpit
        folds.append(Fold((torso_point(side * 81, 0.470), torso_point(side * 63, 0.441)), 0.0045, 0.0022))  # armpit, front
        folds.append(Fold((torso_point(side * 99, 0.470), torso_point(side * 118, 0.438)), 0.0045, 0.0020))  # armpit, back
        folds.append(Fold((torso_point(side * 90, 0.326), torso_point(side * 90, 0.472)), 0.0011, 0.0004, seam=True))  # side seam
    folds.append(Fold((torso_point(160, 0.468), torso_point(163, 0.405), torso_point(167, 0.345)), 0.0070, 0.0032))  # down the back
    folds.append(Fold((torso_point(201, 0.470), torso_point(198, 0.402), torso_point(194, 0.350)), 0.0070, 0.0029))
    folds.append(Fold(tuple(torso_point(theta, 0.486) for theta in range(116, 246, 6)), 0.0013, 0.0006, seam=True))  # back yoke
    return FoldField(folds)


def edge_interval(z: float, outline) -> float:
    """|x| of a front-view polyline [(x, z), ...] (z increasing) at height z."""
    for (x0, z0), (x1, z1) in zip(outline, outline[1:]):
        if z0 <= z <= z1:
            return lerp(x0, x1, (z - z0) / (z1 - z0))
    raise ValueError(f"z={z:.3f} outside the outline")


def collar_inner(z: float) -> float:
    """Inner edge of a collar leaf: its lower edge, then the opening."""
    if z < COLLAR_CORNER_Z:
        return lerp(COLLAR_POINT[0], opening(COLLAR_CORNER_Z), (z - COLLAR_POINT[1]) / (COLLAR_CORNER_Z - COLLAR_POINT[1]))
    return opening(z) + 0.0007


def collar_leaf(surface: Surface, side: int) -> bmesh.types.BMesh:
    rows = []
    for k in range(17):
        z = lerp(COLLAR_POINT[1] + 0.0008, COLLAR_OUTLINE[-1][1], k / 16)
        outer = edge_interval(z, COLLAR_OUTLINE)
        inner = min(collar_inner(z), outer - 0.0006)
        rows.append((z, side * inner, side * outer) if side > 0 else (z, -outer, -inner))

    def lift(x: float, z: float) -> float:
        outer = edge_interval(z, COLLAR_OUTLINE)
        inner = min(collar_inner(z), outer - 0.0006)
        u = min(1.0, max(0.0, (abs(x) - inner) / (outer - inner)))
        return 0.0016 + 0.0022 * (1 - u) ** 1.5 + 0.0018 * smoothstep(0.540, COLLAR_OUTLINE[-1][1], z)

    return patch(surface, rows, 6, lift, 0.0018)


def collar_band() -> bmesh.types.BMesh:
    """The collar around the back of the neck: stand and fall in one rolled band
    that thins out toward the front, where the leaves take over."""
    band = bmesh.new()
    rings = []
    base = (-0.004, NECK[0] + 0.001, NECK[1] + 0.002, 0.006)
    for ring in (base, (0.010, NECK[0] + 0.003, NECK[1] + 0.004, 0.008), (0.012, NECK[0] + 0.009, NECK[1] + 0.009, 0.010), (0.004, NECK[0] + 0.014, NECK[1] + 0.013, 0.012)):
        line = []
        for k in range(29):
            theta = lerp(1.05, 2 * math.pi - 1.05, k / 28)
            f = smoothstep(1.05, 1.9, min(theta, 2 * math.pi - theta))
            dz, a, b, cy = (lerp(base[i], ring[i], f) for i in range(4))
            line.append(band.verts.new(section_point(theta, a, b, cy, NECK_EDGE + dz)))
        rings.append(line)
    for lower, upper in zip(rings, rings[1:]):
        for k in range(28):
            band.faces.new((lower[k], lower[k + 1], upper[k + 1], upper[k]))
    band.normal_update()
    if sum(f.normal.y for f in band.faces) < 0:
        bmesh.ops.reverse_faces(band, faces=list(band.faces))
    bmesh.ops.solidify(band, geom=list(band.faces), thickness=0.0022)
    return band


# --- Arms ---------------------------------------------------------------------------
# Modelled straight and hanging (the bind pose); every pose, the rest pose
# included, is a rotation of the shoulder, elbow and wrist.
UPPER_ARM, FOREARM = 0.110, 0.104
ARM_SPREAD, ARM_FORWARD = 8.0, 2.0  # degrees
SLEEVE_RADII = [(0.0, SHOULDER_RADIUS), (0.25, 0.0405), (0.70, 0.0372), (1.0, 0.0362)]
ROLL = (0.006, 0.030)  # rolled cuff, from and to this distance below the elbow
FOREARM_RADII = [(0.0, 0.0268), (0.35, 0.0258), (1.0, 0.0212)]
HAND_SCALE = 1.85
HAND_TURN = 35.0  # degrees: at rest the back of the hand shows a little from the front
WATCH_SIDE = 1  # a watch on the left wrist, a bracelet (the one vermilion accent) on the right
# Skin: distances along the straight arm over which a bone takes over from the
# previous one. The forearm has taken over before the rolled cuff, which stays on it.
SHOULDER_BLEND = (-0.030, 0.050)
ELBOW_BLEND = (UPPER_ARM - 0.026, UPPER_ARM + 0.010)
WRIST_BLEND = (UPPER_ARM + FOREARM - 0.013, UPPER_ARM + FOREARM + 0.022)  # wide: the skin runs on into the hand


class ArmFrame:
    """The straight, hanging arm the parts are modelled in."""

    def __init__(self, side: int) -> None:
        self.side = side
        self.shoulder = Vector((side * SHOULDER.x, SHOULDER.y, SHOULDER.z))
        spread, forward = math.radians(ARM_SPREAD), math.radians(ARM_FORWARD)
        self.down = Vector((side * math.sin(spread), -math.sin(forward), -1.0)).normalized()
        self.elbow = self.shoulder + self.down * UPPER_ARM
        self.wrist = self.elbow + self.down * FOREARM
        # The elbow bends the forearm toward the front.
        self.hinge = self.down.cross(Vector((0, -1, 0))).normalized()
        thumb = Matrix.Rotation(math.radians(-side * HAND_TURN), 3, "Z") @ Vector((0, -1, 0))
        self.hand = frame_matrix(self.wrist, thumb, -self.down).to_3x3()  # local x toward the thumb, z up the arm


def arm_weights(side: int):
    """Bone weights of a point of the arm, from where it falls along the straight arm."""
    frame = ArmFrame(side)
    tag = "L" if side > 0 else "R"

    def weights(p: Vector) -> dict[str, float]:
        s = (p - frame.shoulder).dot(frame.down)
        arm, fore, hand = smoothstep(*SHOULDER_BLEND, s), smoothstep(*ELBOW_BLEND, s), smoothstep(*WRIST_BLEND, s)
        return {"Spine": 1 - arm, f"Arm.{tag}": arm * (1 - fore), f"Forearm.{tag}": arm * fore * (1 - hand), f"Hand.{tag}": arm * fore * hand}

    return weights


def arm_joints(side: int):
    """Bones of an arm (name, parent, head, tail), in the body's final space."""
    frame = ArmFrame(side)
    tag = "L" if side > 0 else "R"
    shoulder, elbow, wrist = (lower_arms(p) for p in (frame.shoulder, frame.elbow, frame.wrist))
    return [
        (f"Arm.{tag}", "Spine", shoulder, elbow),
        (f"Forearm.{tag}", f"Arm.{tag}", elbow, wrist),
        (f"Hand.{tag}", f"Forearm.{tag}", wrist, wrist + frame.down * 0.05),
    ]


def degrees(rotation: Matrix) -> tuple[float, float, float]:
    return tuple(round(math.degrees(a), 3) for a in rotation.to_euler("ZYX"))


def basis(x: Vector, y: Vector) -> Matrix:
    x = x.normalized()
    y = (y - x * y.dot(x)).normalized()
    return Matrix((x, y, x.cross(y))).transposed()


def arm_rotations(side: int, upper, fore, thumb=None, fingers=None) -> tuple[Matrix, Matrix, Matrix]:
    """Shoulder, elbow and wrist rotations (each in its parent's frame) pointing the
    upper arm and the forearm along world directions; the hand follows the
    forearm unless a thumb direction (and optionally a finger direction) is given."""
    frame = ArmFrame(side)
    u, f = Vector(upper).normalized(), Vector(fore).normalized()
    bend = u.angle(f)
    hinge = u.cross(f).normalized() if bend > 1e-4 else frame.down.rotation_difference(u) @ frame.hinge
    shoulder = basis(u, hinge) @ basis(frame.down, frame.hinge).transposed()
    elbow = Matrix.Rotation(bend, 3, frame.hinge)
    wrist = Matrix.Identity(3)
    if thumb is not None:
        up = -(Vector(fingers).normalized() if fingers is not None else f)  # the hand's local z
        x = (Vector(thumb) - up * Vector(thumb).dot(up)).normalized()
        target = Matrix((x, up.cross(x), up)).transposed()
        wrist = (shoulder @ elbow).transposed() @ target @ frame.hand.transposed()
    return shoulder, elbow, wrist


def arm_pose(side: int, upper, fore, thumb=None, fingers=None) -> dict[str, tuple[float, float, float]]:
    tag = "L" if side > 0 else "R"
    shoulder, elbow, wrist = arm_rotations(side, upper, fore, thumb, fingers)
    return {f"Arm.{tag}": degrees(shoulder), f"Forearm.{tag}": degrees(elbow), f"Hand.{tag}": degrees(wrist)}


def reach(side: int, wrist, pole) -> tuple[Vector, Vector]:
    """Upper arm and forearm directions putting the wrist on a point, the elbow
    pointing toward `pole` (two-bone inverse kinematics)."""
    frame = ArmFrame(side)
    to_wrist = Vector(wrist) - frame.shoulder
    d = min(to_wrist.length, UPPER_ARM + FOREARM - 1e-4)
    axis = to_wrist.normalized()
    cos_a = (UPPER_ARM**2 + d**2 - FOREARM**2) / (2 * UPPER_ARM * d)
    p = Vector(pole) - axis * Vector(pole).dot(axis)
    upper = axis * cos_a + p.normalized() * math.sqrt(max(0.0, 1 - cos_a**2))
    elbow = frame.shoulder + upper * UPPER_ARM
    return upper, (frame.shoulder + axis * d - elbow).normalized()


# Hand in the left front pocket, elbow out and back.
# The wrist rests in the pocket opening; the hand goes down into the pocket,
# against the thigh, and the cloth bulges over it (fit_pocket).
POCKET_WRIST = Vector((0.090, -0.049, 0.288))
POCKET_POLE = Vector((0.8, 1.0, 0.0))
POCKET_FINGERS = Vector((-0.30, 0.38, -0.87))


def pocket_pose() -> dict[str, tuple[float, float, float]]:
    upper, fore = reach(1, POCKET_WRIST, POCKET_POLE)
    return arm_pose(1, upper, fore, thumb=Vector((0.1, -1.0, 0.2)), fingers=POCKET_FINGERS)


def hand_matrix(frame: ArmFrame) -> Matrix:
    place = frame.hand.to_4x4() @ Matrix.Diagonal((HAND_SCALE,) * 3 + (1.0,))
    place.translation = frame.wrist
    return place


def sleeve_point(frame: ArmFrame, angle: float, s: float) -> Vector:
    """Point of the sleeve s along the arm, `angle` degrees round from its front
    toward the outside of the arm."""
    front = Vector((0.0, -1.0, 0.0))
    front = (front - frame.down * front.dot(frame.down)).normalized()
    outward = frame.down.cross(front) * -frame.side
    a = math.radians(angle)
    return frame.shoulder + frame.down * s + (front * math.cos(a) + outward * math.sin(a)) * spline(SLEEVE_RADII)(s / UPPER_ARM)


def sleeve_folds(frame: ArmFrame) -> FoldField:
    """The sleeve is pushed up the forearm and bunches above the rolled cuff, in
    broken, tilted rings; a long fold hangs down the back of the upper arm."""
    turn = 25 * frame.side  # the two sleeves bunch a little differently
    folds = []
    # Broken rings (distance above the cuff, arc, tilt, phase, height, width), each
    # tilted its own way, and a diagonal fold running between two of them.
    for above, start, end, tilt, phase, height, width in ((0.005, -140, 160, 0.005, 30, 0.0032, 0.0038), (0.020, -40, 210, 0.008, 160, 0.0026, 0.0040), (0.037, 60, 300, 0.007, 260, 0.0018, 0.0046)):
        path = tuple(sleeve_point(frame, a + turn, UPPER_ARM - above + tilt * math.sin(math.radians(a + phase))) for a in range(start, end + 1, 12))
        folds.append(Fold(path, width, height, uneven=0.5))
    folds.append(Fold((sleeve_point(frame, -100 + turn, UPPER_ARM - 0.011), sleeve_point(frame, -40 + turn, UPPER_ARM - 0.022), sleeve_point(frame, 20 + turn, UPPER_ARM - 0.031)), 0.0036, 0.0022))
    folds.append(Fold((sleeve_point(frame, 120, 0.025), sleeve_point(frame, 135, 0.050), sleeve_point(frame, 142, 0.078)), 0.0060, 0.0022))
    return FoldField(folds)


def arm_pieces(side: int, shirt: str) -> list[tuple[bmesh.types.BMesh, str]]:
    """The arm's pieces, straight and hanging, with their material names."""
    frame = ArmFrame(side)
    down = frame.down

    # Sleeve: one tube from the shoulder, over the elbow, into the rolled cuff.
    length = UPPER_ARM + ROLL[0] + 0.006
    rings = 72
    radius = spline(SLEEVE_RADII)
    path = [frame.shoulder + down * (length * k / rings) for k in range(rings + 1)]
    sleeve = sweep(path, [radius(length * k / rings / UPPER_ARM) for k in range(rings + 1)], 48, start_cap=True, end_cap=False)
    pieces = [(displace(sleeve, sleeve_folds(frame)), shirt)]

    # Rolled cuff, then bare skin down to the wrist.
    roll_profile = [(0.0, 0.0352), (0.18, 0.0400), (0.5, 0.0392), (0.82, 0.0405), (1.0, 0.0352)]
    roll_radius = spline(roll_profile)
    roll = [frame.elbow + down * lerp(*ROLL, k / 12) for k in range(13)]
    pieces.append((sweep(roll, [roll_radius(k / 12) for k in range(13)], 32, start_cap=True, end_cap=True, cap_rings=3), shirt))
    pieces.append((forearm_and_hand(side).copy(), "skin"))
    pieces += watch(frame) if side == WATCH_SIDE else bracelet(frame, "ink" if shirt == "vermilion" else "vermilion")
    return pieces


def build_arm(side: int, mats: Materials, shirt: str) -> Part:
    tag = "L" if side > 0 else "R"
    arm = Part(f"Arm.{tag}", ArmFrame(side).shoulder, arm_weights(side))
    for piece, material in arm_pieces(side, shirt):
        arm.add(piece, mats[material])
    return arm


def arm_deformations(side: int, pose: dict) -> dict[str, Matrix]:
    """Where each bone carries the arm in a pose (the trunk at rest), as matrices in
    the arm's modelling space."""
    tag = "L" if side > 0 else "R"
    frame = ArmFrame(side)

    def turn(name: str, pivot: Vector) -> Matrix:
        rotation = Euler([math.radians(a) for a in pose[f"{name}.{tag}"]], "ZYX").to_matrix().to_4x4()
        return Matrix.Translation(pivot) @ rotation @ Matrix.Translation(-pivot)

    arm = turn("Arm", frame.shoulder)
    forearm = arm @ turn("Forearm", frame.elbow)
    return {"Spine": Matrix.Identity(4), f"Arm.{tag}": arm, f"Forearm.{tag}": forearm, f"Hand.{tag}": forearm @ turn("Hand", frame.wrist)}


def posed_arm(side: int, pose: dict, beyond: float = -math.inf) -> bmesh.types.BMesh:
    """The arm in a pose, skinned as the armature does it (each vertex follows its
    bones, blended by its weights), in the arm's modelling space; only what lies
    `beyond` that distance along the straight arm."""
    frame = ArmFrame(side)
    bones = arm_deformations(side, pose)
    weights = arm_weights(side)
    arm = merged(piece for piece, _ in arm_pieces(side, "shirt"))
    bmesh.ops.delete(arm, geom=[v for v in arm.verts if (v.co - frame.shoulder).dot(frame.down) < beyond], context="VERTS")
    for v in arm.verts:
        v.co = sum((bones[bone] @ v.co * w for bone, w in weights(v.co).items()), Vector())
    arm.normal_update()
    return arm


# Bands around the forearm: (distance along the arm, lift off the skin). Their
# rounded edges dip steeply into the skin, so they stay crisp when the wrist bends;
# both sit above the wrist, where the skin follows the forearm alone.
STRAP = [(-0.0040, -0.0006), (-0.0034, 0.0006), (-0.0028, 0.0010), (0.0028, 0.0010), (0.0034, 0.0006), (0.0040, -0.0006)]
BRACELET = [(-0.0032, -0.0006), (-0.0026, 0.0008), (-0.0016, 0.0015), (0.0016, 0.0015), (0.0026, 0.0008), (0.0032, -0.0006)]
WATCH_CASE = [(0.0, 0.0080, 0.0080), (0.0006, 0.0087, 0.0087), (0.0030, 0.0087, 0.0087), (0.0036, 0.0079, 0.0079)]  # (height, radii)
DIAL_RADIUS = 0.0068
WATCH_HANDS = [(305.0, 0.0038), (60.0, 0.0055)]  # (clock angle in degrees, length): ten past ten


def on_forearm(frame: ArmFrame, at: float) -> tuple[Vector, float]:
    """Point of the forearm's axis `at` below the elbow, and the forearm's radius there."""
    return frame.elbow + frame.down * at, spline(FOREARM_RADII)(at / FOREARM)


def band(frame: ArmFrame, centre: Vector, radius: float, profile) -> bmesh.types.BMesh:
    path = [centre + frame.down * d for d, _ in profile]
    return sweep(path, [radius + lift for _, lift in profile], 32, start_cap=False, end_cap=False)


def watch(frame: ArmFrame) -> list[tuple[bmesh.types.BMesh, str]]:
    """A watch on the back of the wrist: black leather strap, metal case, white dial."""
    centre, r = on_forearm(frame, FOREARM - 0.019)
    back = (frame.hand.col[2].cross(frame.hand.col[0]) * frame.side).normalized()  # opposite the palm
    place = frame_matrix(centre + back * (r - 0.0010), frame.down, back)  # local x: 3 o'clock, toward the hand
    top = WATCH_CASE[-1][0]
    pieces = [
        (band(frame, centre, r, STRAP), "leather"),
        (transformed(loft(WATCH_CASE, 32), place), "metal"),
        (transformed(loft([(top - 0.0002, DIAL_RADIUS, DIAL_RADIUS), (top + 0.0003, DIAL_RADIUS, DIAL_RADIUS)], 32), place), "paper"),
    ]
    for angle, length in WATCH_HANDS:
        a = math.radians(angle)
        tip = Vector((math.sin(a) * length, math.cos(a) * length, top + 0.0006))
        pieces.append((transformed(tube([Vector((0.0, 0.0, top + 0.0006)), tip], 0.00045, 6), place), "ink"))
    return pieces


def bracelet(frame: ArmFrame, color: str) -> list[tuple[bmesh.types.BMesh, str]]:
    """A rounded band on the wrist; it carries the one vermilion accent, unless the shirt already does."""
    centre, r = on_forearm(frame, FOREARM - 0.0145)
    return [(band(frame, centre, r, BRACELET), color)]


# Hand, in a local frame: x toward the thumb, z up the forearm (the hand hangs
# toward -z), the palm on the `palm` side of y; sizes before HAND_SCALE. A relaxed
# hand: the palm widens and flattens from the wrist to the knuckles, padded on the
# palm side; tapered fingers, a little fanned and curled; the thumb springs from the
# heel of the palm. Palm sections: (z, half width, half thickness).
PALM = [(0.014, 0.0123, 0.0123), (0.006, 0.0119, 0.0110), (0.000, 0.0121, 0.0098), (-0.007, 0.0140, 0.0086), (-0.015, 0.0152, 0.0080), (-0.022, 0.0155, 0.0073), (-0.0255, 0.0145, 0.0064), (-0.028, 0.0125, 0.0052), (-0.030, 0.0090, 0.0036)]
PALM_EXPONENT = 2.2
FINGER_BASE_Z = -0.0205
FINGER_JOINTS = (0.45, 0.32, 0.23)  # share of a finger's length taken by each phalanx
# x at the knuckle, length, radius at the base and at the tip, fan and curl at each joint (degrees).
FINGERS = [(0.0102, 0.0213, 0.0047, 0.0036, 8.0, 10.0), (0.0035, 0.0238, 0.0048, 0.0037, 2.5, 8.0), (-0.0033, 0.0224, 0.0046, 0.0035, -3.0, 11.0), (-0.0098, 0.0175, 0.0041, 0.0031, -9.0, 15.0)]
THUMB = [(0.0085, 0.0030, -0.004), (0.0145, 0.0048, -0.0120), (0.0180, 0.0056, -0.0190), (0.0194, 0.0060, -0.0255)]  # joints (x, y toward the palm, z)
THUMB_RADII = (0.0062, 0.0044)
PADS = [((0.0065, 0.0050, -0.011), (0.0070, 0.0040, 0.0100)), ((-0.0085, 0.0047, -0.015), (0.0055, 0.0034, 0.0085))]  # (centre, radii): ball of the thumb, heel of the hand


def hand_pieces(side: int):
    palm = -side
    rows = sorted(PALM)
    width, thickness = spline([(z, w) for z, w, _ in rows]), spline([(z, t) for z, _, t in rows])
    heights = [lerp(rows[-1][0], rows[0][0], k / 31) for k in range(32)]
    pieces = [loft([(z, width(z), thickness(z)) for z in heights], 48, PALM_EXPONENT)]
    for (x, y, z), radii in PADS:
        pieces.append(ellipsoid((x, palm * y, z), radii, 32, 20))
    for x, length, r0, r1, fan, curl in FINGERS:
        joint, points = Vector((x, 0.0, FINGER_BASE_Z)), []
        points.append(joint.copy())
        for k, share in enumerate(FINGER_JOINTS):
            bend, spread = math.radians(curl * (k + 1)), math.radians(fan)
            joint += Vector((math.sin(spread) * math.cos(bend), palm * math.sin(bend), -math.cos(spread) * math.cos(bend))) * length * share
            points.append(joint.copy())
        path = catmull_rom(points, 12)
        pieces.append(sweep(path, [lerp(r0, r1, k / (len(path) - 1)) for k in range(len(path))], 24, True, True, 6))
    path = catmull_rom([Vector((x, palm * y, z)) for x, y, z in THUMB], 12)
    pieces.append(sweep(path, [lerp(*THUMB_RADII, k / (len(path) - 1)) for k in range(len(path))], 24, True, True, 6))
    return pieces


@functools.cache
def forearm_and_hand(side: int) -> bmesh.types.BMesh:
    """The bare forearm and the hand as one surface: no seam at the wrist or where
    the fingers join the palm. Copy it before use."""
    frame = ArmFrame(side)
    radius = spline(FOREARM_RADII)
    start, end = ROLL[0] + 0.01, FOREARM - 0.016  # from under the rolled cuff; the palm makes the wrist
    path = [frame.elbow + frame.down * lerp(start, end, k / 32) for k in range(33)]
    forearm = sweep(path, [radius(lerp(start, end, k / 32) / FOREARM) for k in range(33)], 64, cap_rings=8)
    hand = [transformed(piece, hand_matrix(frame)) for piece in hand_pieces(side)]
    return fused([forearm, *hand], voxel=0.0011, smoothing=6, faces=6000)


# --- Trousers, belt and shoes -----------------------------------------------------------
# Hips (z, half width, half depth) from the seat up to the waist, sitting a little
# back from the thighs lower down. The legs part at the crotch; from there up to the
# seat, the sections blend from the two thighs into the hips.
PELVIS = [(0.232, 0.111, 0.075), (0.256, 0.112, 0.080), (0.290, 0.109, 0.080), (0.318, 0.107, 0.079)]
PELVIS_EXPONENT = 2.5
HIP_BACK = [(0.232, 0.006), (0.290, 0.0)]
CROTCH_Z, SEAT_Z = 0.198, 0.252
HEM_FALL = 0.010  # the hems hang lower at the back, over the heels
BELT = (0.302, 0.316)
# Leg rings (z, half width, half depth, shift back): tapered to the ankle, then a
# slight break where the trousers rest on the shoe; fuller at the top, toward the
# seat, so the thigh continues it.
LEG = [(0.050, 0.0430, 0.0460, 0.0), (0.062, 0.0466, 0.0496, 0.0), (0.074, 0.0458, 0.0488, 0.0), (0.110, 0.0440, 0.0470, 0.0), (0.170, 0.0478, 0.0522, 0.001), (0.240, 0.0548, 0.0640, 0.004), (0.290, 0.0565, 0.0680, 0.003)]
# Leg axes (x, y, z) from the hip to the ankle: the weight rests on the right leg;
# the left one is relaxed, knee forward and foot turned out.
LEG_AXIS = {
    -1: [(-0.052, 0.000, 0.290), (-0.054, -0.002, 0.165), (-0.056, 0.000, 0.050)],
    1: [(0.052, 0.000, 0.290), (0.062, -0.014, 0.165), (0.074, -0.012, 0.050)],
}
SHOE_TURN = {-1: -7.0, 1: 18.0}  # toe turn-out, degrees
# Front-view grooves (|x|, z) on the trousers: slanted pockets and the fly.
POCKET_LINE = ((0.072, 0.300), (0.106, 0.250))
FLY_LINE = ((0.012, 0.300), (0.012, 0.258))
# Everything is modelled with longer legs, then shortened between ankle and hip.
LEG_SHORTENING, ANKLE_Z, HIP_Z = 0.026, 0.075, 0.250


def shorten_legs(p: Vector) -> Vector:
    if p.z <= ANKLE_Z:
        return p.copy()
    f = min(1.0, (p.z - ANKLE_Z) / (HIP_Z - ANKLE_Z))
    return Vector((p.x, p.y, p.z - LEG_SHORTENING * f))


def lengthen_legs(p: Vector) -> Vector:
    """Inverse of shorten_legs."""
    k = LEG_SHORTENING / (HIP_Z - ANKLE_Z)
    if p.z <= ANKLE_Z:
        return p.copy()
    if p.z >= HIP_Z - LEG_SHORTENING:
        return Vector((p.x, p.y, p.z + LEG_SHORTENING))
    return Vector((p.x, p.y, (p.z - k * ANKLE_Z) / (1 - k)))


def lower_arms(p: Vector) -> Vector:
    """The arms hang from above the hips: they move down in one piece when the legs
    are shortened (shortening them would squash a hanging hand)."""
    return Vector((p.x, p.y, p.z - LEG_SHORTENING))


def lowest_hand_point(side: int, pose: dict) -> Vector:
    """The lowest point of the hand in a pose, in the arm's modelling space."""
    hand = posed_arm(side, pose, UPPER_ARM + FOREARM)
    low = min((v.co.copy() for v in hand.verts), key=lambda p: p.z)
    hand.free()
    return low


POCKET_FROM = UPPER_ARM + FOREARM - 0.012  # the wrist and hand go into the pocket, the watch stays out
POCKET_EMPTY = "PocketEmpty"  # shape key: the trousers without the hand in the pocket


def pocket_hand() -> bmesh.types.BMesh:
    """The hand in the pocket at rest, skinned as rendered, in the body's modelling space."""
    hand = posed_arm(1, pocket_pose(), POCKET_FROM)
    for v in hand.verts:
        v.co = lengthen_legs(lower_arms(v.co))
    hand.normal_update()
    return hand


class LegFrame:
    """A trouser leg's axis and section, from the hip down to the ankle."""

    def __init__(self, side: int) -> None:
        self.side = side
        keys = sorted(LEG_AXIS[side], key=lambda p: p[2])
        self.cx = spline([(z, x) for x, _, z in keys])
        self.cy = spline([(z, y) for _, y, z in keys])
        self.a = spline([(z, a) for z, a, _, _ in LEG])
        self.b = spline([(z, b) for z, _, b, _ in LEG])
        self.back = spline([(z, back) for z, _, _, back in LEG])

    def centre(self, z: float) -> tuple[float, float]:
        return self.cx(z), self.cy(z) + self.back(z)

    def point(self, angle: float, z: float) -> Vector:
        """Point of the leg at height z, `angle` degrees round from its front toward its outside."""
        a = math.radians(angle)
        x, y = self.centre(z)
        return Vector((x + self.side * self.a(z) * math.sin(a), y - self.b(z) * math.cos(a), z))


def leg_folds(side: int) -> FoldField:
    """Trouser folds: whiskers from the crotch, folds under the seat and behind the
    knee (deeper on the bent left leg), and the break stacked on the shoe."""
    leg = LegFrame(side)
    bent = side == 1

    def ring(z: float, start: int, end: int, tilt: float) -> tuple[Vector, ...]:
        return tuple(leg.point(a, z + tilt * math.sin(math.radians(a))) for a in range(start, end + 1, 12))

    folds = [
        Fold(ring(0.086, -110, 110, 0.003), 0.0042, 0.0027, uneven=0.4),  # break on the shoe
        Fold(ring(0.101, -80, 85, -0.004), 0.0045, 0.0019, uneven=0.4),
        Fold(ring(0.090, 140, 230, 0.002), 0.0040, 0.0014),
        Fold((leg.point(-84, 0.226), leg.point(-48, 0.214), leg.point(-16, 0.200)), 0.0034, 0.0016),  # whiskers, below the crotch
        Fold((leg.point(-78, 0.212), leg.point(-44, 0.201), leg.point(-14, 0.189)), 0.0034, 0.0012),
        Fold((leg.point(150, 0.214), leg.point(180, 0.208), leg.point(215, 0.206)), 0.0036, 0.0016),  # under the seat
        Fold(ring(0.168, 135, 225, 0.002), 0.0036, 0.0024 if bent else 0.0012),  # behind the knee
    ]
    if bent:
        folds.append(Fold(ring(0.181, 140, 220, -0.002), 0.0036, 0.0017))
        folds.append(Fold((leg.point(-50, 0.150), leg.point(0, 0.160), leg.point(45, 0.174)), 0.0060, 0.0013))  # pull across the knee
    return FoldField(folds)


def trousers(step: float = 0.003, segments: int = 56) -> bmesh.types.BMesh:
    """Hips and legs as one surface, cut like trousers: each leg is a tube up to the
    crotch, where the two meet at a single point and become the hips. Every section
    above blends from the two thighs into the hips, so the seat and the fly curve
    into the legs with no ledge."""
    frames = {side: LegFrame(side) for side in (-1, 1)}
    half_width = spline([(z, w) for z, w, _ in PELVIS])
    half_depth = spline([(z, d) for z, _, d in PELVIS])
    hip_back = spline(HIP_BACK)
    inner = {side: frames[side].point(-90, CROTCH_Z) for side in (-1, 1)}
    crotch = (inner[-1] + inner[1]) / 2

    def thigh(side: int, angle: float, z: float) -> Vector:
        """A point of the leg, its inside drawn to the crotch point so the legs meet there."""
        p = frames[side].point(angle, z)
        pull = max(0.0, -math.sin(math.radians(angle))) ** 4 * smoothstep(CROTCH_Z - 0.025, CROTCH_Z, z)
        p.x += (crotch.x - inner[side].x) * pull
        p.y += (crotch.y - inner[side].y) * pull
        if side * p.x < 0.0:  # the thighs overlap above the crotch: keep each to its side
            p.x = 0.0
        return p

    def hip(theta: float, z: float) -> Vector:
        t = math.radians(theta)
        s, c = math.sin(t), math.cos(t)
        e = 2.0 / PELVIS_EXPONENT
        return Vector((half_width(z) * math.copysign(abs(s) ** e, s), hip_back(z) - half_depth(z) * math.copysign(abs(c) ** e, c), z))

    def leg_section(side: int, z: float) -> list[Vector]:
        """`segments` points from the inside of the leg, round by its front."""
        fall = HEM_FALL * (1 - smoothstep(LEG[0][0], LEG[0][0] + 0.03, z))
        points = []
        for k in range(segments):
            angle = -90.0 + side * 360.0 * k / segments
            p = thigh(side, angle, z)
            p.z -= fall * (1 - math.cos(math.radians(angle))) / 2
            points.append(p)
        return points

    def hip_section(z: float) -> list[Vector]:
        """2 * `segments` points from the middle front, round by the left hip: the left
        thigh's points, then the right one's, blended into the hips."""
        w = smoothstep(CROTCH_Z, SEAT_Z, z)
        points = []
        for j in range(2 * segments):
            theta = 180.0 * j / segments
            side, angle = (1, -90.0 + 2 * theta) if j <= segments else (-1, 270.0 - 2 * theta)
            points.append(thigh(side, angle, z).lerp(hip(theta, z), w))
        return points

    bm = bmesh.new()

    def tube_faces(rows: list[list]) -> None:
        for low, high in zip(rows, rows[1:]):
            n = len(low)
            for i in range(n):
                bm.faces.new((low[i], low[(i + 1) % n], high[(i + 1) % n], high[i]))

    def cap(ring: list, at: Vector) -> None:
        pole = bm.verts.new(at)
        for i in range(len(ring)):
            bm.faces.new((ring[i], ring[(i + 1) % len(ring)], pole))

    first = bm.verts.new(crotch)
    waist = [first if j % segments == 0 else bm.verts.new(p) for j, p in enumerate(hip_section(CROTCH_Z))]
    hem, top = LEG[0][0], PELVIS[-1][0]
    count = round((CROTCH_Z - hem) / step)
    for side in (-1, 1):
        start = 0 if side > 0 else segments  # where the leg's section begins in the hips'
        rows = [[bm.verts.new(p) for p in leg_section(side, lerp(hem, CROTCH_Z, i / count))] for i in range(count)]
        rows.append([waist[start + k] for k in range(segments)])
        tube_faces(rows)
        cap(rows[0], Vector((*frames[side].centre(hem), hem - HEM_FALL / 2)))
    count = round((top - CROTCH_Z) / step)
    rows = [waist] + [[bm.verts.new(p) for p in hip_section(lerp(CROTCH_Z, top, i / count))] for i in range(1, count + 1)]
    tube_faces(rows)
    cap(rows[-1], Vector((0.0, 0.0, PELVIS[-1][0])))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)

    folds = {side: leg_folds(side) for side in (-1, 1)}

    def lift(p: Vector) -> float:
        side = 1 if p.x >= 0.0 else -1
        x, y = frames[side].centre(p.z)
        d = Vector((p.x - x, p.y - y))
        angle = math.atan2(side * d.x, -d.y) if d.length > 1e-6 else math.pi  # 0 at the front of the leg
        crease = 0.0010 * ridge(angle, 0.12) * smoothstep(0.062, 0.09, p.z) * (1 - smoothstep(0.24, 0.28, p.z))
        return crease + folds[side](p) + pockets_and_fly(p)

    return displace(bm, lift)


def pockets_and_fly(p: Vector) -> float:
    """Front grooves of the trousers: the slanted pockets, with a lip, and the fly."""
    front = smoothstep(-0.03, -0.06, p.y)
    if front <= 0.0:
        return 0.0
    pocket, t = segment_distance(abs(p.x), p.z, *POCKET_LINE)
    fly, _ = segment_distance(p.x, p.z, *FLY_LINE)
    groove = -0.0014 * ridge(pocket, 0.0014) * (0.3 + 0.7 * math.sin(math.pi * min(1.0, t * 1.2)))
    lip = 0.0009 * ridge(pocket - 0.0028, 0.0022) * (1 - t) if abs(p.x) < lerp(POCKET_LINE[0][0], POCKET_LINE[1][0], t) + 0.004 else 0.0
    return front * (groove + lip - 0.0007 * ridge(fly, 0.0012))


def fit_pocket(bm: bmesh.types.BMesh, hand: bmesh.types.BMesh, margin: float = 0.002) -> bmesh.types.BMesh:
    """Bulge the trousers over a hand in the pocket, so the cloth covers it: each
    vertex rises above the hand beneath it (fading softly sideways), then the rise
    spreads out smoothly over the neighbouring cloth."""
    tree = KDTree(len(hand.verts))
    for k, v in enumerate(hand.verts):
        tree.insert(v.co, k)
    tree.balance()
    bm.normal_update()
    rise = {}
    for v in bm.verts:
        need = 0.0
        if v.co.z < BELT[0] - 0.004:
            for p, _, _ in tree.find_range(v.co, 0.04):
                offset = p - v.co
                depth = offset.dot(v.normal)
                side = (offset - v.normal * depth).length
                need = max(need, (depth + margin) * (1 - smoothstep(0.004, 0.012, side)))
        rise[v] = need
    for _ in range(12):
        spread = {}
        for v in bm.verts:
            around = [e.other_vert(v) for e in v.link_edges]
            spread[v] = max(rise[v], 0.94 * sum(rise[u] for u in around) / len(around)) if around else rise[v]
        rise = spread
    for v in bm.verts:
        v.co += v.normal * rise[v]
    bm.normal_update()
    return bm


def belt(mats: Materials) -> list[tuple[bmesh.types.BMesh, str]]:
    a = spline([(z, w) for z, w, _ in PELVIS])
    b = spline([(z, d) for z, _, d in PELVIS])
    z0, z1 = BELT
    thick = 0.0028
    rings = [(z0, a(z0) + 0.0008, b(z0) + 0.0008), (z0 + 0.0007, a(z0) + thick, b(z0) + thick), (z1 - 0.0007, a(z1) + thick, b(z1) + thick), (z1, a(z1) + 0.0008, b(z1) + 0.0008)]
    pieces = [(loft(rings, 64, PELVIS_EXPONENT), "leather")]
    mid = (z0 + z1) / 2
    front = -(b(mid) + thick)
    # Buckle: a rounded frame and its prong.
    frame = [Vector((x, front - 0.0024, mid + z)) for x, z in (superellipse(2 * math.pi * k / 28, 0.0125, 0.0098, 4.0) for k in range(28))]
    pieces.append((tube(frame, 0.0019, 10, closed=True), "metal"))
    pieces.append((tube([Vector((-0.0125, front - 0.0026, mid)), Vector((0.004, front - 0.0032, mid))], 0.0012, 8), "metal"))
    # Belt loops, standing on the trousers' waistband.
    for angle in (-2.3, -1.2, -0.55, 0.55, 1.2, 2.3, math.pi):
        s, c = math.sin(angle), math.cos(angle)
        point = Vector((a(mid) * math.copysign(abs(s) ** (2 / PELVIS_EXPONENT), s), -b(mid) * math.copysign(abs(c) ** (2 / PELVIS_EXPONENT), c), mid))
        normal = Vector((point.x / a(mid) ** 2, point.y / b(mid) ** 2, 0)).normalized()
        loop = round_box((0, 0, 0), (0.0075, 0.0026, 0.024), 0.0011, 2)
        place = frame_matrix(point + normal * (thick + 0.0012), normal.cross(Vector((0, 0, 1))), Vector((0, 0, 1)))
        pieces.append((transformed(loop, place), "ink"))
    return pieces


# Shoes: leather derbies on a thin sole with a low heel, in the foot's frame: d runs
# along the foot from the heel to the toe, x across it, heights from the ground.
# Plan half widths and top of the upper; the sole (d, bottom, top) is thicker under
# the heel, lifts under the arch, and springs up a little at the toe.
SHOE_WIDTH = [(-0.055, 0.0005), (-0.053, 0.016), (-0.049, 0.024), (-0.040, 0.029), (-0.022, 0.0315), (0.000, 0.0335), (0.024, 0.0375), (0.046, 0.0400), (0.066, 0.0390), (0.081, 0.0350), (0.093, 0.0280), (0.101, 0.0200), (0.106, 0.0108), (0.108, 0.0005)]
SHOE_TOP = [(-0.055, 0.030), (-0.050, 0.047), (-0.040, 0.057), (-0.015, 0.061), (0.015, 0.058), (0.040, 0.0525), (0.055, 0.042), (0.070, 0.033), (0.085, 0.027), (0.097, 0.023), (0.104, 0.018), (0.108, 0.013)]
WELT = 0.0020  # how far the sole stands out around the upper
SOLE = [(-0.055 - WELT, 0.0, 0.013), (-0.018, 0.0, 0.013), (-0.010, 0.005, 0.0105), (0.022, 0.003, 0.009), (0.040, 0.0, 0.007), (0.082, 0.0, 0.007), (0.108 + WELT, 0.005, 0.0115)]
LACES = (0.047, 0.054)  # the lace bars showing below the trousers
FOOT_TO_WORLD = Matrix(((1, 0, 0), (0, 0, -1), (0, 1, 0))).to_4x4()  # foot (x, height, d) to world: d runs toward the toe (-Y)


def foot_matrix(side: int) -> Matrix:
    x, y, _ = LEG_AXIS[side][-1]
    return Matrix.Translation((x, y - 0.006, 0.0)) @ Matrix.Rotation(math.radians(SHOE_TURN[side]), 4, "Z") @ FOOT_TO_WORLD


class Last:
    """The shoe's shape, as a shoemaker's last: sections across the foot."""

    def __init__(self, side: int) -> None:
        self.side = side
        self.width = spline(SHOE_WIDTH)
        self.top = spline(SHOE_TOP)
        self.sole_bottom = spline([(d, b) for d, b, _ in SOLE])
        self.sole_top = spline([(d, t) for d, _, t in SOLE])

    def centre(self, d: float) -> float:
        """The toe box leans toward the big toe."""
        return -self.side * 0.003 * smoothstep(0.03, 0.105, d)

    def upper(self, d: float, angle: float) -> Vector:
        """Point of the upper's section at d; angle 0 on the outer x side, pi/2 on top.
        The walls stand straight up from the sole, the top is rounded."""
        bottom = self.sole_top(d) - 0.0015
        mid = bottom + min(0.006, 0.3 * (self.top(d) - bottom))
        c, s = math.cos(angle), math.sin(angle)
        e = 2.4 if s >= 0 else 4.0
        half = self.top(d) - mid if s >= 0 else mid - bottom
        x = self.width(d) * math.copysign(abs(c) ** (2 / e), c)
        return Vector((self.centre(d) + x, mid + half * math.copysign(abs(s) ** (2 / e), s), d))

    def sole_width(self, d: float) -> float:
        """Half width of the upper's outline grown by the welt all round, ends included."""
        start, end = SHOE_WIDTH[0][0], SHOE_WIDTH[-1][0]
        near = (min(max(d + WELT * k / 8, start), end) for k in range(-8, 9))
        return max(self.width(e) + math.sqrt(max(0.0, WELT * WELT - (d - e) ** 2)) for e in near)

    def sole(self, d: float, angle: float) -> Vector:
        bottom, top = self.sole_bottom(d), self.sole_top(d)
        x, y = superellipse(angle, self.sole_width(d), (top - bottom) / 2, 6.0)
        return Vector((self.centre(d) + x, (top + bottom) / 2 + y, d))


def stations(start: float, end: float, count: int) -> list[float]:
    """Somewhat closer together toward both ends, where the shape turns fastest."""
    return [start + (end - start) * (k / count + (1 - math.cos(math.pi * k / count)) / 2) / 2 for k in range(count + 1)]


def shoe(side: int) -> list[tuple[bmesh.types.BMesh, str]]:
    last = Last(side)
    rings = [[last.upper(d, 2 * math.pi * k / 32) for k in range(32)] for d in stations(SHOE_WIDTH[0][0], SHOE_WIDTH[-1][0], 44)]
    upper = ring_mesh(rings)
    rings = [[last.sole(d, 2 * math.pi * k / 24) for k in range(24)] for d in stations(SOLE[0][0], SOLE[-1][0], 40)]
    pieces = [(upper, "leather"), (ring_mesh(rings), "ink")]
    for d in LACES:
        bar = [last.upper(d, a) + Vector((0.0, 0.0011, 0.0)) for a in (math.pi * (0.5 + 0.13 * t) for t in (-1, -0.5, 0, 0.5, 1))]
        pieces.append((tube(catmull_rom(bar, 8), 0.0011, 8), "ink"))
    return [(transformed(piece, foot_matrix(side)), material) for piece, material in pieces]


# --- Body ---------------------------------------------------------------------------
BUTTONS_ON = {"shirt": "button", "vermilion": "ink"}  # button material per shirt
SPINE_Z = 0.330  # the chest bends from just above the belt
WAIST_BLEND = (0.318, 0.400)  # heights over which the chest takes over from the hips


def body_weights(p: Vector) -> dict[str, float]:
    chest = smoothstep(*WAIST_BLEND, p.z)
    return {"Body": 1 - chest, "Spine": chest}


def neck_weights(p: Vector) -> dict[str, float]:
    head = smoothstep(NECK_Z - 0.035, NECK_Z + 0.005, p.z)
    return {"Spine": 1 - head, "Head": head}


def body_joints():
    """Bones of the trunk (name, parent, head, tail), in the body's final space."""
    return [
        ("Body", None, Vector((0.0, 0.0, 0.0)), Vector((0.0, 0.0, 0.1))),
        ("Spine", "Body", shorten_legs(Vector((0.0, 0.0, SPINE_Z))), shorten_legs(Vector((0.0, 0.0, NECK_EDGE)))),
    ]


def build_body(mats: Materials, shirt: str, pocket_hand: bmesh.types.BMesh) -> Part:
    """`shirt` names the shirt's material; the trousers bulge over `pocket_hand`,
    the posed mesh of the hand in the pocket."""
    body = Part("Body", (0.0, 0.0, 0.0), body_weights)

    # Shirt: a single sheet (seen from both sides), over a chest and neck seen in
    # the open collar.
    shell = displace(torso_surface(96, 160, 0.0), shirt_folds())
    surface = Surface(shell)
    body.add(shell, mats[shirt])
    neckline = row_at(UNDERSHIRT_NECK)
    body.add(torso_surface(8, 48, UNDERSHIRT_INSET, row_at(V_BOTTOM - 0.012), with_opening=False, t_to=neckline), mats["paper"])
    rib = [section_point(2 * math.pi * k / 64, ROW_A(neckline) - UNDERSHIRT_INSET, ROW_B(neckline) - UNDERSHIRT_INSET, ROW_Y(neckline), ROW_Z(neckline)) for k in range(64)]
    body.add(tube(rib, 0.0016, 8, closed=True), mats["paper"])
    body.add(torso_surface(4, 40, UNDERSHIRT_INSET + 0.0005, row_at(UNDERSHIRT_NECK - 0.004), with_opening=False), mats["skin"])
    neck = [Vector((0, 0.004, lerp(NECK_EDGE - 0.05, NECK_Z + 0.02, k / 8))) for k in range(9)]
    body.add(sweep(neck, [0.037] * 9, 28, False, False), mats["skin"], weights=neck_weights)

    # Open collar, button strip and buttons.
    body.add(collar_band(), mats[shirt])
    for side in (-1, 1):
        body.add(collar_leaf(surface, side), mats[shirt])
    strip = [(z, -PLACKET, PLACKET) for z in (lerp(LOWER_TORSO[1][0], V_BOTTOM + 0.002, k / 24) for k in range(25))]
    body.add(patch(surface, strip, 4, 0.0009, 0.0012), mats[shirt])
    button = BUTTONS_ON[shirt]
    for z in BUTTONS:
        hit, normal = surface.front(0.0, z)
        body.add(ellipsoid(hit + normal * 0.0024, (0.0042, 0.0042, 0.0014), 16, 6, facing=normal), mats[button])

    # Trousers, belt and shoes. The left hand goes into the front pocket: the cloth
    # bulges over it, and lies flat again (morph POCKET_EMPTY) when the hand is out.
    cloth = trousers()
    flat = [v.co.copy() for v in cloth.verts]
    fit_pocket(cloth, pocket_hand)
    add_morph(cloth, POCKET_EMPTY, flat)
    body.add(cloth, mats["trousers"])
    for side in (-1, 1):
        for piece, material in shoe(side):
            body.add(piece, mats[material])
    for piece, material in belt(mats):
        body.add(piece, mats[material])
    return body


# --- Helpers ------------------------------------------------------------------------------
def ridge(distance: float, width: float) -> float:
    return math.exp(-((distance / width) ** 2))


def segment_distance(px: float, pz: float, a, b) -> tuple[float, float]:
    """Distance from a front-view point to a segment, and where it falls along it (0..1)."""
    dx, dz = b[0] - a[0], b[1] - a[1]
    t = max(0.0, min(1.0, ((px - a[0]) * dx + (pz - a[1]) * dz) / (dx * dx + dz * dz)))
    return math.hypot(px - (a[0] + t * dx), pz - (a[1] + t * dz)), t
