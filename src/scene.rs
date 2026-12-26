//! Model transforms use the original 400 × 676 workbench, with +z towards the player.
use bytemuck::{Pod, Zeroable};
use glam::{Mat3, Mat4, Vec2, Vec3, Vec4, vec3, vec4};

pub fn at(x: f32, y: f32, z: f32) -> Mat4 {
    Mat4::from_translation(vec3(x, y, z))
}
pub fn size(x: f32, y: f32, z: f32) -> Mat4 {
    Mat4::from_scale(vec3(x, y, z))
}
pub fn scale(s: f32) -> Mat4 {
    Mat4::from_scale(Vec3::splat(s))
}
pub fn spin(degrees: f32) -> Mat4 {
    Mat4::from_rotation_z(degrees.to_radians())
}
pub fn yaw(degrees: f32) -> Mat4 {
    Mat4::from_rotation_y(degrees.to_radians())
}
pub fn pitch(degrees: f32) -> Mat4 {
    Mat4::from_rotation_x(degrees.to_radians())
}

pub const GOLD: u32 = 0xffbe48;
pub const RED: u32 = 0xff3730;
pub const GREEN: u32 = 0x80ff70;
pub const BALLS: [&str; 4] = ["redball", "blueball", "greenball", "yellowball"];
pub const BELLS: [&str; 3] = ["redbell", "bluebell", "greenbell"];

pub fn color(rgb: u32, alpha: f32) -> Vec4 {
    vec4(
        (rgb >> 16 & 255) as f32 / 255.,
        (rgb >> 8 & 255) as f32 / 255.,
        (rgb & 255) as f32 / 255.,
        alpha,
    )
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Pod, Zeroable)]
pub(crate) struct Instance {
    pub(crate) model: [[f32; 4]; 4],
    normal: [[f32; 4]; 3],
    pub(crate) clip: [f32; 4],
    tint: [f32; 4],
    pub(crate) params: [f32; 4],
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Item {
    pub name: &'static str,
    pub instance: Instance,
    pub blend: bool,
}

impl Item {
    // Opaque parts batch by mesh. All translucent parts retain their compositing order.
    pub fn sort_key(&self) -> (bool, &'static str) {
        if self.blend {
            (true, "")
        } else {
            (false, self.name)
        }
    }
}

/// A frame contains all visible toys, so there is one budget even on an open foldable.
pub struct Scene {
    pub(crate) items: Vec<Item>,
    base: Mat4,
    clip: Vec4,
    radius: f32,
    outline_id: u8,
    pub(crate) unit: f32,
    pub(crate) pixels: [u32; 2],
}

impl Scene {
    pub fn new(pixels: [u32; 2], unit: f32) -> Self {
        Self {
            items: Vec::with_capacity(256),
            base: Mat4::IDENTITY,
            clip: vec4(0., 0., pixels[0] as f32, pixels[1] as f32),
            radius: 0.,
            outline_id: 0,
            unit,
            pixels,
        }
    }

    pub fn reset(&mut self, pixels: [u32; 2], unit: f32) {
        self.items.clear();
        self.base = Mat4::IDENTITY;
        self.clip = vec4(0., 0., pixels[0] as f32, pixels[1] as f32);
        self.radius = 0.;
        self.outline_id = 0;
        self.unit = unit;
        self.pixels = pixels;
    }

    /// Reframe an emulator clip before rasterization, preserving all local clipping.
    #[cfg(all(target_os = "android", feature = "glossary"))]
    pub(crate) fn reframe(&mut self, origin: Vec2, pixels: [u32; 2], unit: f32) {
        let ratio = unit / self.unit;
        self.unit = unit;
        self.pixels = pixels;
        let matrix = size(ratio, ratio, 1.) * at(-origin.x, -origin.y, 0.);
        for item in &mut self.items {
            let v = &mut item.instance;
            v.model = (matrix * Mat4::from_cols_array_2d(&v.model)).to_cols_array_2d();
            for (i, edge) in v.clip.iter_mut().enumerate() {
                *edge = (*edge - origin[i % 2]) * ratio;
            }
            v.params[2] *= ratio;
        }
    }

    pub fn group(&mut self, transform: Mat4, build: impl FnOnce(&mut Self)) {
        let old = self.base;
        self.base *= transform;
        build(self);
        self.base = old;
    }

    pub fn with_outlines(&mut self, enabled: bool, build: impl FnOnce(&mut Self)) {
        let old = self.outline_id;
        self.outline_id = u8::from(enabled);
        build(self);
        self.outline_id = old;
    }

    /// A viewport in the current (axis-aligned) workbench.
    pub fn window(&mut self, bounds: [f32; 4], build: impl FnOnce(&mut Self)) {
        self.rounded_window(bounds, 0., build);
    }

    pub fn rounded_window(&mut self, bounds: [f32; 4], radius: f32, build: impl FnOnce(&mut Self)) {
        let old = self.clip;
        let old_radius = self.radius;
        self.radius = radius * self.unit;
        let [x, y, w, h] = bounds;
        let p = self.base.transform_point3(vec3(x, y, 0.));
        let q = self.base.transform_point3(vec3(x + w, y + h, 0.));
        self.clip = vec4(
            old.x.max(p.x),
            old.y.max(p.y),
            old.z.min(q.x),
            old.w.min(q.y),
        );
        build(self);
        self.clip = old;
        self.radius = old_radius;
    }

    pub fn put(&mut self, name: &'static str, transform: Mat4) {
        self.surface(name, transform, Vec4::ONE, Vec4::ZERO);
    }

    pub fn tint(&mut self, name: &'static str, transform: Mat4, tint: Vec4) {
        self.surface(name, transform, tint, Vec4::ZERO);
    }

    pub fn steam(&mut self, transform: Mat4, alpha: f32) {
        self.surface(
            "puff",
            transform,
            color(0xffffff, alpha),
            vec4(5., 0., 0., 0.),
        );
    }

    fn surface(&mut self, name: &'static str, transform: Mat4, mut tint: Vec4, mut params: Vec4) {
        params.z = self.radius;
        if tint.w <= 0. || transform.determinant().abs() < 1e-9 {
            return;
        }
        // Normals are in board space. The camera's conversion to pixels is not a deformation.
        let model = self.base * transform;
        let inv_unit = 1. / self.unit;
        let m3 = Mat3::from_cols(
            vec3(
                model.x_axis.x * inv_unit,
                model.x_axis.y * inv_unit,
                model.x_axis.z,
            ),
            vec3(
                model.y_axis.x * inv_unit,
                model.y_axis.y * inv_unit,
                model.y_axis.z,
            ),
            vec3(
                model.z_axis.x * inv_unit,
                model.z_axis.y * inv_unit,
                model.z_axis.z,
            ),
        );
        let normal = m3.inverse().transpose();
        let blend = tint.w < 1. || params.x >= 3. || (params.x == 1. && params.y > 0.);
        // The opaque pass has a spare byte per pixel. Label each visible part
        // within its toy, reserving zero for the shelf and disabled outlines.
        if !blend {
            tint.w = f32::from(self.outline_id) / 255.;
            if self.outline_id != 0 {
                self.outline_id = self.outline_id.wrapping_add(1).max(1);
            }
        }
        self.items.push(Item {
            name,
            blend,
            instance: Instance {
                model: model.to_cols_array_2d(),
                normal: [
                    [normal.x_axis.x, normal.x_axis.y, normal.x_axis.z, 0.],
                    [normal.y_axis.x, normal.y_axis.y, normal.y_axis.z, 0.],
                    [normal.z_axis.x, normal.z_axis.y, normal.z_axis.z, 0.],
                ],
                clip: self.clip.to_array(),
                tint: tint.to_array(),
                params: params.to_array(),
            },
        });
    }

    pub fn horizon(&mut self, away: f32) {
        let fade = away.min(110.) / 426.;
        self.surface(
            "plane",
            at(200., 213. + away, -140.) * size(400., 426., 1.),
            Vec4::ONE,
            vec4(1., fade, 0., 0.),
        );
    }

    pub fn sky(&mut self, x: f32, y: f32, z: f32, side: f32) {
        self.surface(
            "plane",
            at(x, y, z) * size(side, side, 1.),
            Vec4::ONE,
            vec4(1., 0., 0., 0.),
        );
    }

    pub fn friend(&mut self, animal: usize, x: f32, feet: f32, z: f32, side: f32) {
        self.plush(
            animal,
            at(x, feet - side * 0.467, z) * size(side, side, side * 0.13),
        );
    }

    pub fn plush(&mut self, animal: usize, model: Mat4) {
        self.surface(
            "plush",
            model,
            Vec4::ONE,
            vec4(2., (animal % 4) as f32, 0., 0.),
        );
    }

    pub fn glow(&mut self, rgb: u32, x: f32, y: f32, z: f32, r: f32, alpha: f32) {
        self.surface(
            "plane",
            at(x, y, z) * size(2. * r, 2. * r, 1.),
            color(rgb, alpha),
            vec4(3., 0., 0., 0.),
        );
    }

    pub fn arc(&mut self, progress: f32) {
        self.surface(
            "plane",
            at(0., 0., 38.) * size(76., 76., 1.),
            color(0xffd56a, 1.),
            vec4(4., progress, 0., 0.),
        );
    }

    pub fn marble(&mut self, index: usize, point: Vec2, z: f32, r: f32) {
        self.put(BALLS[index % 4], at(point.x, point.y, z) * scale(r / 18.));
    }

    pub fn pearl(&mut self, rgb: u32, point: Vec2, z: f32, r: f32) {
        self.tint(
            "pearl",
            at(point.x, point.y, z) * scale(r / 10.),
            color(rgb, 1.),
        );
    }

    pub fn line(&mut self, rgb: u32, a: Vec2, b: Vec2, z: f32, thickness: f32) {
        let v = b - a;
        let center = (a + b) * 0.5;
        self.tint(
            "plane",
            at(center.x, center.y, z)
                * Mat4::from_rotation_z(v.to_angle())
                * size(v.length(), thickness, 1.),
            color(rgb, 1.),
        );
    }
}
