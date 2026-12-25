//! The archive is generated at authoring time. There is no Blender or mesh construction
//! dependency on the phone. Index offsets are global so GLES needs no base-vertex support.
use bytemuck::{Pod, Zeroable};
use glam::vec3;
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

pub struct Meshes {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub parts: HashMap<String, Range<u32>>,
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
    pub fn load() -> Self {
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
            meshes.indices.extend(
                bytemuck::cast_slice::<_, u32>(bytes)
                    .iter()
                    .map(|i| i + base),
            );
            meshes
                .parts
                .insert(name.to_owned(), start..meshes.indices.len() as u32);
        }
        assert!(input.is_empty());
        meshes.patch("plane", 1);
        meshes.patch("plush", 48);
        meshes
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
        self.parts
            .insert(name.to_owned(), start..self.indices.len() as u32);
    }
}
