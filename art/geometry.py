"""Serialize evaluated Blender meshes, with split normals and material data."""

from struct import Struct
from struct import pack as binary
from zlib import compress

import bpy

parts = {}
vertex = Struct("<4h4b8B")
position = Struct("<3h")


def byte(value):
    return min(255, max(0, round(255 * value)))


def pack(name, scene):
    graph = bpy.context.evaluated_depsgraph_get()
    vertices = {}
    indices = bytearray()
    bounds = []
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
                faces.append(min((a, b, c), (b, c, a), (c, a, b)))
        for face in sorted(faces, key=lambda f: (position.unpack_from(f[0])[::-1], f)):
            indices.extend(binary("<III", *(vertices.setdefault(v, len(vertices)) for v in face)))
        obj.to_mesh_clear()

    assert name not in parts and indices and len(name) < 24
    header = binary("<24sII", name.encode(), len(vertices), len(indices) // 4)
    parts[name] = header + b"".join(vertices) + indices
    span = " ".join(f"{min(col):.1f}..{max(col):.1f}" for col in zip(*bounds))
    print(f"{name:18} {len(indices) // 12:7} {span}", flush=True)


def write(path):
    data = b"CC3D" + binary("<I", len(parts)) + b"".join(parts.values())
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(compress(data, level=7))
    print(f"{len(parts)} parts, {len(data):,} bytes decoded")
