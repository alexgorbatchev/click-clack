"""Serialize evaluated Blender meshes, with split normals and material data."""

from struct import Struct
from struct import pack as binary
from zlib import compress

import bpy

parts = {}
vertex = Struct("<4h4b8B")
position = Struct("<3h")
pos_nz = Struct("<3h2x2xb")
pos_n = Struct("<3h2x3b")

# Parts that ever tilt out of plane (yaw/pitch) or are translucent/two-sided keep all faces.
KEEP_BACK = {
    "strap",
    "rk_cover",
    "sb_shaft",
    "sb_tipred",
    "sb_tipsun",
    "sb_tipsky",
    "star",
    "puff",
    "moon",
    "rk_planet",
    "rk_world0",
    "rk_world1",
    "bellcap",
}

# Hinged doors and hardware only yaw up to -79 deg: flat -Z back caps never face the player.
HINGED_79 = {
    "leaf",
    "locked",
    "unlocked",
    "key",
    "boltrod",
    "boltknob",
    "sleeve",
    "pull",
    "cub_hook",
    "cub_dial",
    "cub_buttons",
    "cub_maze",
    "cub_tongue",
    "cub_arm",
    "cub_knob",
    "cub_redoff",
    "cub_redon",
    "cub_sunoff",
    "cub_sunon",
    "cub_skyoff",
    "cub_skyon",
    "cub_slider",
}


def faces_away(a, b, c):
    ax, ay, _, anz = pos_nz.unpack_from(a)
    if anz >= 0:
        return False
    bx, by, _, bnz = pos_nz.unpack_from(b)
    if bnz >= 0:
        return False
    cx, cy, _, cnz = pos_nz.unpack_from(c)
    if cnz >= 0:
        return False
    return (bx - ax) * (cy - ay) > (by - ay) * (cx - ax)


def flat_back_cap(a, b, c):
    for corner in (a, b, c):
        _, _, _, nx, ny, nz = pos_n.unpack_from(corner)
        if nz >= -115 or abs(nx) > 8 or abs(ny) > 8:
            return False
    return faces_away(a, b, c)


def byte(value):
    return min(255, max(0, round(255 * value)))


# Blended parts need back-to-front triangle order; opaque parts sort front-to-back for Early-Z.
BLENDED_PARTS = {"star", "puff", "moon", "rk_planet", "rk_world0", "rk_world1"}


def face_key(f, front_to_back):
    x, y, z = position.unpack_from(f[0])
    return (-z if front_to_back else z, y, x, f)


def pack(name, scene):
    graph = bpy.context.evaluated_depsgraph_get()
    vertices = {}
    indices = bytearray()
    bounds = []
    cull_back = name not in KEEP_BACK and name not in HINGED_79
    cull_flat_back = name in HINGED_79
    for source in scene.objects:
        obj = source.evaluated_get(graph)
        mesh = obj.to_mesh()
        matrix = obj.matrix_world
        normals = matrix.to_3x3().inverted().transposed()
        material = mesh.materials[0]
        rgb = bytes.fromhex(material["tint"])
        metal, rough, coat, grain, emission = material["surface"]
        surface = (
            material["axis"],
            *rgb,
            byte(metal),
            byte(rough),
            byte(coat),
            byte(grain),
            byte(emission / 4),
        )
        positions = [matrix @ p.co for p in mesh.vertices]
        bounds.extend(positions)
        corners = []
        for loop, normal in zip(mesh.loops, mesh.corner_normals, strict=True):
            x, y, z = positions[loop.vertex_index]
            nx, ny, nz = (normals @ normal.vector).normalized()
            data = vertex.pack(
                round(x * 24),
                round(-y * 24),
                round(z * 24),
                0,
                round(nx * 127),
                round(-ny * 127),
                round(nz * 127),
                *surface,
            )
            corners.append(data)

        # Blender can enumerate the same sphere in a different order on each run.
        # Keep adjacent faces together and preserve winding when choosing the first corner.
        mesh.calc_loop_triangles()
        faces = []
        for triangle in mesh.loop_triangles:
            a, b, c = (corners[i] for i in triangle.loops)
            if a != b and b != c and a != c:
                if cull_back and faces_away(a, b, c):
                    continue
                if cull_flat_back and flat_back_cap(a, b, c):
                    continue
                faces.append(min((a, b, c), (b, c, a), (c, a, b)))
        front_to_back = name not in BLENDED_PARTS
        for face in sorted(faces, key=lambda f: face_key(f, front_to_back)):
            indices.extend(binary("<HHH", *(vertices.setdefault(v, len(vertices)) for v in face)))
        obj.to_mesh_clear()

    assert name not in parts and indices and len(name) < 24 and len(vertices) <= 65535
    header = binary("<24sII", name.encode(), len(vertices), len(indices) // 2)
    parts[name] = header + b"".join(vertices) + indices
    span = " ".join(f"{min(col):.1f}..{max(col):.1f}" for col in zip(*bounds))
    print(f"{name:18} {len(indices) // 6:7} {span}", flush=True)


def write(path):
    data = b"CC3D" + binary("<I", len(parts)) + b"".join(parts.values())
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(compress(data, level=9))
    print(f"{len(parts)} parts, {len(data):,} bytes decoded")
