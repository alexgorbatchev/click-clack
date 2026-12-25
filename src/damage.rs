//! Track where this frame can differ from the last one. The camera is orthographic,
//! so a transformed box bounds every fragment, including parts swinging out of plane.
use crate::{
    meshes::Part,
    scene::{Instance, Item},
};
use glam::{Mat4, UVec2, Vec2, vec2};
use std::cmp::Ordering;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Rect {
    pub min: UVec2,
    pub max: UVec2,
}

impl Rect {
    pub fn screen(pixels: [u32; 2]) -> Self {
        Self {
            min: UVec2::ZERO,
            max: pixels.into(),
        }
    }

    pub fn project(part: &Part, pose: &Instance) -> Self {
        let m = Mat4::from_cols_array_2d(&pose.model);
        let center = m.transform_point3(part.center).truncate();
        let axis = |column: glam::Vec4| column.truncate().truncate().abs();
        let extent = axis(m.x_axis) * part.half.x
            + axis(m.y_axis) * part.half.y
            + axis(m.z_axis) * part.half.z;
        let [left, top, right, bottom] = pose.clip;
        // Leave a pixel for rasterizer subpixel rounding on both backends.
        let min = (center - extent).max(vec2(left, top)) - Vec2::ONE;
        let max = (center + extent).min(vec2(right, bottom)) + Vec2::ONE;
        Self {
            min: min.floor().as_uvec2(),
            max: max.ceil().as_uvec2(),
        }
    }

    pub fn empty(self) -> bool {
        self.min.cmpge(self.max).any()
    }

    pub fn intersects(self, other: Self) -> bool {
        self.min.max(other.min).cmplt(self.max.min(other.max)).all()
    }

    pub fn union(mut self, other: Self) -> Self {
        self.include(other);
        self
    }

    fn include(&mut self, other: Self) {
        if other.empty() {
            return;
        }
        if self.empty() {
            *self = other;
        } else {
            self.min = self.min.min(other.min);
            self.max = self.max.max(other.max);
        }
    }

    /// The outermost depth tap in finish.wgsl is (-7.2, -15.8). The contour
    /// reaches at least two pixels even on a small screen. First grow the
    /// output for cast shadows, then the inputs for the taps of that output.
    pub fn padded(self, unit: f32, screen: Self) -> Self {
        if !self.intersects(screen) {
            return Self::default();
        }
        let margin = (vec2(7.2, 15.8) * unit).ceil().as_uvec2() + UVec2::splat(2);
        Self {
            min: self.min.saturating_sub(margin),
            max: self.max.saturating_add(margin).min(screen.max),
        }
    }
}

pub(crate) struct Placement {
    pub item: Item,
    pub bounds: Rect,
}

/// Keep two hands on opposite sides from invalidating the shelf between them.
/// A part crossing the middle belongs to one region with its complete bounds.
pub(crate) fn changed(mut old: &[Placement], mut new: &[Placement], middle: u32) -> [Rect; 2] {
    let mut areas = [Rect::default(); 2];
    let mut add = |bounds: Rect| {
        areas[usize::from(bounds.min.x >= middle)].include(bounds);
    };
    // Merge in draw order. Adding a ball must not invalidate every later mesh.
    while let ([a, rest_a @ ..], [b, rest_b @ ..]) = (old, new) {
        match a.item.sort_key().cmp(&b.item.sort_key()) {
            Ordering::Less => {
                add(a.bounds);
                old = rest_a;
            }
            Ordering::Greater => {
                add(b.bounds);
                new = rest_b;
            }
            Ordering::Equal => {
                if a.item != b.item {
                    add(a.bounds);
                    add(b.bounds);
                }
                old = rest_a;
                new = rest_b;
            }
        }
    }
    for extra in old.iter().chain(new) {
        add(extra.bounds);
    }
    areas
}
