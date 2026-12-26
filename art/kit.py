"""Shared solids, materials and mobile tessellation limits, in board units."""

import math
from math import cos, pi, radians, sin

import bpy as B
from geometry import pack
from mathutils import Matrix

B.ops.wm.read_factory_settings(use_empty=True)
scene = B.context.scene


def mat(name, c, metal=0, rough=0.36, coat=0.1, grain=0, axis="x", emission=0):
    m = B.data.materials.new(name)
    m["tint"] = c
    m["surface"] = [float(x) for x in (metal, rough, coat, grain, emission)]
    m["axis"] = {"x": 0, "y": 1, "all": 2}[axis]
    return m


def segments(r):
    return 10 if r <= 3 else 14 if r <= 7 else 20 if r <= 14 else 28 if r <= 26 else 40 if r <= 48 else 56


gold = mat("Satin brass", "E6AC58", 0.88, 0.29, 0.12, 0.38)
bright = mat("Polished edging", "FFCA69", 0.85, 0.22, 0.15, 0.15)
bronze = mat("Antiqued brass", "95521F", 0.78, 0.35, 0.1, 0.42)
teal = mat("Lagoon", "038988", 0, 0.43, 0.15, 0.56, "y")
wood = mat("Honey", "D69854", 0, 0.45, 0.12, 0.58)
red = mat("Vermilion", "DB2617", 0.03, 0.31, 0.33, 0.36, "x")


def finish(o, m, bevel=0, smooth=True):
    if m:
        o.data.materials.append(m)
    if smooth:
        for poly in o.data.polygons:
            poly.use_smooth = True
    if bevel:
        be = o.modifiers.new("Soft edge", "BEVEL")
        be.width = bevel
        be.segments = 2 if bevel < 3 else 3
        be.harden_normals = True
        be.limit_method = "ANGLE"
        wt = o.modifiers.new("Studio normals", "WEIGHTED_NORMAL")
        wt.keep_sharp = True
    return o


def cube(x, y, z, w, h, d, b, m):
    B.ops.mesh.primitive_cube_add(size=1, location=(x, -y, z))
    o = B.context.object
    o.dimensions = w, h, d
    B.ops.object.transform_apply(location=False, rotation=False, scale=True)
    return finish(o, m, b)


def ball(x, y, z, r, m, dep=1, segs=None, rings=None):
    s = segs if segs is not None else min(24, segments(r))
    rc = rings if rings is not None else min(14, max(7, s // 2))
    B.ops.mesh.primitive_uv_sphere_add(segments=s, ring_count=rc, radius=r, location=(x, -y, z))
    o = B.context.object
    o.scale.z = dep
    return finish(o, m)


def disc(x, y, z, r, d, b, m, axis="z"):
    B.ops.mesh.primitive_cylinder_add(
        vertices=segments(r),
        radius=r,
        depth=d,
        location=(x, -y, z),
        rotation=(0, pi / 2 if axis == "x" else 0, 0) if axis != "y" else (pi / 2, 0, 0),
    )
    return finish(B.context.object, m, b)


def outline(w, h, r, steps=None):
    if steps is None:
        steps = 4 if r <= 12 else 6
    pts = []
    for cx, cy, off in [
        (w / 2 - r, h / 2 - r, 0),
        (-w / 2 + r, h / 2 - r, 90),
        (-w / 2 + r, -h / 2 + r, 180),
        (w / 2 - r, -h / 2 + r, 270),
    ]:
        for i in range(steps + 1):
            a = radians(i * 90 / steps + off)
            pt = (cx + r * cos(a), cy + r * sin(a))
            if pts and (pt[0] - pts[-1][0]) ** 2 + (pt[1] - pts[-1][1]) ** 2 < 0.00001:
                continue
            pts.append(pt)
    if (pts[0][0] - pts[-1][0]) ** 2 + (pts[0][1] - pts[-1][1]) ** 2 < 0.00001:
        pts.pop()
    return pts


def mesh(x, y, z, verts, faces, b, m):
    me = B.data.meshes.new("Toy")
    me.from_pydata(verts, [], faces)
    me.update()
    o = B.data.objects.new("Part", me)
    scene.collection.objects.link(o)
    o.location = (x, -y, z)
    return finish(o, m, b)


def slab(x, y, z, pts, d, b, m):
    n = len(pts)
    verts = [(u, v, t) for t in [-d / 2, d / 2] for u, v in pts]
    faces = [tuple(reversed(range(n))), tuple(range(n, n * 2))]
    faces.extend((i, (i + 1) % n, n + (i + 1) % n, n + i) for i in range(n))
    return mesh(x, y, z, verts, faces, b, m)


def plate(x, y, z, w, h, d, r, b, m):
    return slab(x, y, z, outline(w, h, r), d, b, m)


def hollow(x, y, z, outer, inner, d, b, m):
    n = len(outer)
    assert len(inner) == n
    verts = [
        (u, v, t)
        for t, pts in [(-d / 2, outer), (d / 2, outer), (d / 2, inner), (-d / 2, inner)]
        for u, v in pts
    ]
    faces = []
    for j in range(4):
        a = j * n
        k = ((j + 1) % 4) * n
        for i in range(n):
            faces.append((a + i, a + (i + 1) % n, k + (i + 1) % n, k + i))
    return mesh(x, y, z, verts, faces, b, m)


def rim(x, y, z, w, h, r, d, wall, b, m):
    steps = 4 if r <= 12 else 6
    return hollow(
        x,
        y,
        z,
        outline(w, h, r, steps),
        outline(w - 2 * wall, h - 2 * wall, max(0.1, r - wall), steps),
        d,
        b,
        m,
    )


def circle(r, n):
    return [(cos(i * 2 * pi / n) * r, sin(i * 2 * pi / n) * r) for i in range(n)]


def ring(x, y, z, r, t, d, b, m):
    return hollow(x, y, z, circle(r, segments(r)), circle(r - t, segments(r)), d, b, m)


def wire(x, y, z, pts, r, m):
    curve = B.data.curves.new("Tube", "CURVE")
    curve.dimensions = "3D"
    curve.resolution_u = 4
    curve.bevel_depth = r
    curve.bevel_resolution = 2
    curve.use_fill_caps = True
    sp = curve.splines.new("BEZIER")
    sp.bezier_points.add(len(pts) - 1)
    for bp, v in zip(sp.bezier_points, pts):
        bp.co = v[0], -v[1], v[2] if len(v) > 2 else 0
        bp.handle_left_type = "AUTO"
        bp.handle_right_type = "AUTO"
    o = B.data.objects.new("Pipe", curve)
    scene.collection.objects.link(o)
    o.location = (x, -y, z)
    curve.materials.append(m)
    return o


def cut(o, remove):
    bo = o.modifiers.new("Carve", "BOOLEAN")
    bo.operation = "DIFFERENCE"
    bo.solver = "EXACT"
    bo.object = remove
    B.context.view_layer.objects.active = o
    while o.modifiers.find(bo.name) > 0:
        B.ops.object.modifier_move_up(modifier=bo.name)
    B.ops.object.modifier_apply(modifier=bo.name)
    B.data.objects.remove(remove, do_unlink=True)
    return o


def twist(o, degrees):
    o.rotation_euler.z -= radians(degrees)
    return o


def bolt(x, y, z, r=9, ang=None):
    disc(x, y, z + 0.4, r * 1.14, 1.7, 0.7, bronze)
    disc(x, y, z + 1, r, 2.4, 0.9, gold)
    ball(x, y, z + 1.85, r * 0.99, bright, 0.67)
    if ang is not None:
        # Dark brass slot wraps the domed fastener.
        line = wire(
            x,
            y,
            z + 1.86,
            [
                (-r * 0.86, 0, r * 0.34),
                (-r * 0.48, 0, r * 0.58),
                (0, 0, 0.66 * r),
                (r * 0.48, 0, r * 0.58),
                (r * 0.86, 0, 0.34 * r),
            ],
            r * 0.103,
            dark,
        )
        twist(line, ang)


def clear():
    for o in list(scene.objects):
        if o.type in ["MESH", "CURVE"]:
            B.data.objects.remove(o, do_unlink=True)


dark = mat("Bakelite", "242230", 0.15, 0.38, 0.16, 0.3)

turq = mat("Turquoise", "068982", 0, 0.44, 0.17, 0.56)
petrol = mat("Pacific", "005452", 0, 0.42, 0.2, 0.55, "y")
chestnut = mat("Chestnut", "784627", 0, 0.44, 0.1, 0.7, "y")
walnut = mat("Polished walnut", "9D5930", 0, 0.4, 0.15, 0.72)
umber = mat("Shadow", "311710", 0, 0.69, 0.1, 0.55)
yellow = mat("School bus", "FFB309", 0.025, 0.34, 0.31, 0.35)
cobalt = mat("Blueberry", "086DC3", 0.04, 0.29, 0.38, 0.32, "y")
black = mat("Iron", "171821", 0.42, 0.36, 0.15, 0.28)
marine = mat("Harbor", "243E57", 0.065, 0.4, 0.2, 0.47)
pine = mat("Light pine", "F0C086", 0, 0.45, 0.11, 0.49)
cream = mat("Birch", "FFE2B3", 0.02, 0.36, 0.19, 0.31)
emerald = mat("Peapod", "41AC3E", 0, 0.31, 0.23, 0.35)
ink = mat("Slot", "151018", 0.02, 0.56, 0.01, 0.28)
brown = mat("Maple", "C17032", 0.01, 0.4, 0.22, 0.53)
silver = mat("Foot", "928880", 0.85, 0.3, 0.15, 0.25)
jade = mat("Jade", "08716B", 0.02, 0.37, 0.27, 0.42)
ribbon = mat("Berry", "C82012", 0, 0.34, 0.33, 0.41)
copper = mat("Copper", "CD8542", 0.8, 0.35, 0.15, 0.4)
orange = mat("Marmalade", "E88420", 0.03, 0.33, 0.28, 0.38)
lemon = mat("Burnished yellow", "EB9815", 0.07, 0.36, 0.2, 0.44)


def shifted(func, x, y, z, ang=0):
    old = set(scene.objects)
    func()
    for o in set(scene.objects) - old:
        o.matrix_world = (
            Matrix.Translation((x, -y, z))
            @ Matrix.Rotation(radians(-ang), 4, "Z")
            @ Matrix.Translation(o.location)
            @ o.rotation_euler.to_matrix().to_4x4()
            @ Matrix.Diagonal((*o.scale, 1))
        )


def shape(x, y, z, coords, d, b, m):
    # Clockwise in design coordinates.
    pts = [(a, -v) for a, v in coords]
    if sum(a * f - c * v for (a, v), (c, f) in zip(pts, pts[1:] + pts[:1])) < 0:
        pts.reverse()
    return slab(x, y, z, pts, d, b, m)


def bar(x, y, z, u, v, width, d, b, m):
    return twist(
        plate((x + u) / 2, (y + v) / 2, z, math.hypot(u - x, v - y) + width, width, d, width / 2, b, m),
        math.degrees(math.atan2(v - y, u - x)),
    )


def star(x, y, z, r, m):
    pts = []
    for j in range(10):
        a = pi * j / 5 + pi / 2
        rad = r if j % 2 == 0 else r * 0.56
        pts.append((cos(a) * rad, sin(a) * rad))
    return slab(x, y, z, pts, r * 0.5, r * 0.135, m)


def group(name, build):
    clear()
    build()
    pack(name, scene)
