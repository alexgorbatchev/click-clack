//! The archive is generated at authoring time. There is no Blender or mesh construction
//! dependency on the phone. Index offsets are global so GLES needs no base-vertex support.
use bytemuck::{Pod, Zeroable};
use glam::{Vec3, vec3};
use miniz_oxide::inflate::decompress_to_vec_zlib_with_limit;
use std::{collections::HashMap, ops::Range};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Vertex {
    position: [i16; 4],
    normal: [i8; 4],
    tint: [u8; 4],
    surface: [u8; 4],
}

// Y points down in the archive. Keep seams, edge-on faces and bevels unless
// both the projected winding and all three normals face away from the player.
fn faces_away(face: [&Vertex; 3]) -> bool {
    if face.iter().any(|v| v.normal[2] >= 0) {
        return false;
    }
    let [[x, y, ..], [u, v, ..], [s, t, ..]] = face.map(|v| v.position.map(i64::from));
    (u - x) * (t - y) > (v - y) * (s - x)
}

/// Local bounds include the exact quantized positions consumed by the vertex shader.
pub struct Part {
    pub indices: Range<u32>,
    pub front: Range<u32>,
    pub center: Vec3,
    pub half: Vec3,
}

impl Part {
    fn new(front: Range<u32>, end: u32, vertices: &[Vertex]) -> Self {
        let mut low = Vec3::splat(f32::INFINITY);
        let mut high = Vec3::splat(f32::NEG_INFINITY);
        for v in vertices {
            let [x, y, z, grid] = v.position;
            let divisor = if grid == 1 { 2400. } else { 24. };
            let p = vec3(x as f32, y as f32, z as f32) / divisor;
            low = low.min(p);
            high = high.max(p);
        }
        Self {
            indices: front.start..end,
            front,
            center: (low + high) * 0.5,
            half: (high - low) * 0.5,
        }
    }
}

pub struct Meshes {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub parts: HashMap<String, Part>,
}

fn count(input: &mut &[u8]) -> usize {
    u32::from_le_bytes(
        input
            .split_off(..4)
            .unwrap()
            .try_into()
            .expect("mesh count"),
    ) as usize
}

impl Meshes {
    pub fn load(cull: bool) -> Self {
        let data =
            decompress_to_vec_zlib_with_limit(include_bytes!("../assets/toys.mesh"), 64 << 20)
                .expect("embedded mesh archive");
        let mut input = data.as_slice();
        assert_eq!(input.split_off(..4), Some(b"CC3D".as_slice()));
        let mut meshes = Self {
            vertices: Vec::with_capacity(data.len() / 40),
            indices: Vec::with_capacity(data.len() / 7),
            parts: HashMap::new(),
        };
        let mut back = Vec::new();
        for _ in 0..count(&mut input) {
            let key = input.split_off(..24).expect("mesh name");
            let name = std::str::from_utf8(key)
                .expect("ASCII part")
                .trim_end_matches('\0');
            let n = count(&mut input);
            let k = count(&mut input);
            let base = meshes.vertices.len() as u32;
            let start = meshes.indices.len() as u32;
            let bytes = input
                .split_off(..n * size_of::<Vertex>())
                .expect("vertex span");
            meshes
                .vertices
                .extend_from_slice(bytemuck::cast_slice(bytes));
            let bytes = input.split_off(..k * 4).expect("index span");
            // Blended stars, planets and steam need the original face order.
            // The thin door leaf and bell cap expose both sides at their seams.
            let two_sided = !cull
                || matches!(
                    name,
                    "star"
                        | "puff"
                        | "moon"
                        | "rk_planet"
                        | "rk_world0"
                        | "rk_world1"
                        | "leaf"
                        | "bellcap"
                );
            for face in bytemuck::cast_slice::<_, [u32; 3]>(bytes) {
                let tri = face.map(|i| i + base);
                if !two_sided && faces_away(tri.map(|i| &meshes.vertices[i as usize])) {
                    back.extend(tri);
                } else {
                    meshes.indices.extend(tri);
                }
            }
            // Upright parts draw just the prefix. A tilted part can expose the
            // back too, so keep it in the same buffer, after the visible faces.
            let end = meshes.indices.len() as u32;
            meshes.indices.append(&mut back);
            meshes.add_part(name, base, start..end);
        }
        assert!(input.is_empty());
        meshes.patch("plane", 1);
        meshes.patch("plush", 48);
        meshes
    }

    fn add_part(&mut self, name: &str, base: u32, front: Range<u32>) {
        let part = Part::new(
            front,
            self.indices.len() as u32,
            &self.vertices[base as usize..],
        );
        self.parts.insert(name.to_owned(), part);
    }

    // The fabric is stretched across a padded belly, head and muzzle. A regular
    // grid keeps the cutout's UVs fixed while light and occlusion follow its relief.
    fn patch(&mut self, name: &str, steps: u32) {
        let start = self.indices.len() as u32;
        let base = self.vertices.len() as u32;
        let height = |x: f32, y: f32| {
            let mound = |cx: f32, cy: f32, w: f32, h: f32| {
                (-((x - cx) / w).powi(2) - ((y - cy) / h).powi(2)).exp()
            };
            if steps == 1 {
                0.
            } else {
                0.58 * mound(0., -0.11, 0.36, 0.28)
                    + 0.3 * mound(0., 0.01, 0.15, 0.11)
                    + 0.52 * mound(0., 0.24, 0.29, 0.22)
            }
        };
        for row in 0..=steps {
            for col in 0..=steps {
                let x = col as f32 / steps as f32 - 0.5;
                let y = row as f32 / steps as f32 - 0.5;
                let p = vec3(x, y, height(x, y));
                let n = vec3(
                    height(x - 0.01, y) - height(x + 0.01, y),
                    height(x, y - 0.01) - height(x, y + 0.01),
                    0.02,
                )
                .normalize();
                self.vertices.push(Vertex {
                    position: [
                        (p.x * 2400.).round() as i16,
                        (p.y * 2400.).round() as i16,
                        (p.z * 2400.).round() as i16,
                        1,
                    ],
                    normal: [
                        (n.x * 127.) as i8,
                        (n.y * 127.) as i8,
                        (n.z * 127.) as i8,
                        0,
                    ],
                    tint: [255, 255, 255, 0],
                    surface: [220, 0, 0, 0],
                });
                if row < steps && col < steps {
                    let i = base + row * (steps + 1) + col;
                    self.indices.extend([
                        i,
                        i + steps + 1,
                        i + 1,
                        i + 1,
                        i + steps + 1,
                        i + steps + 2,
                    ]);
                }
            }
        }
        self.add_part(name, base, start..self.indices.len() as u32);
    }
}
