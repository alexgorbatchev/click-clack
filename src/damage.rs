//! Track where this frame can differ from the last one. The camera is orthographic,
//! so a transformed box bounds every fragment, including parts swinging out of plane.
use crate::{
    meshes::Part,
    scene::{Instance, Item},
};
use glam::{Mat4, UVec2, Vec2, vec2};
use std::cmp::Ordering;

pub(crate) const MAX_RECTS: usize = 16;

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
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

    pub fn project_with_clip(part: &Part, pose: &Instance, screen: Self) -> (Self, bool) {
        let m = Mat4::from_cols_array_2d(&pose.model);
        let center = m.transform_point3(part.center).truncate();
        let axis = |column: glam::Vec4| column.truncate().truncate().abs();
        let extent = axis(m.x_axis) * part.half.x
            + axis(m.y_axis) * part.half.y
            + axis(m.z_axis) * part.half.z;
        let [left, top, right, bottom] = pose.clip;
        let raw_min = center - extent;
        let raw_max = center + extent;
        let clipped =
            raw_min.x < left || raw_min.y < top || raw_max.x > right || raw_max.y > bottom;
        // Leave a pixel for rasterizer subpixel rounding on both backends, then clamp to screen
        // so every placement and static-repair scissor rect stays within the render target.
        let min = (raw_min.max(vec2(left, top)) - Vec2::ONE)
            .max(Vec2::ZERO)
            .min(screen.max.as_vec2());
        let max = (raw_max.min(vec2(right, bottom)) + Vec2::ONE)
            .max(Vec2::ZERO)
            .min(screen.max.as_vec2());
        (
            Self {
                min: min.floor().as_uvec2().min(screen.max),
                max: max.ceil().as_uvec2().min(screen.max),
            },
            clipped,
        )
    }

    pub fn empty(self) -> bool {
        self.min.cmpge(self.max).any()
    }

    pub fn area(self) -> u64 {
        if self.empty() {
            0
        } else {
            let s = self.max - self.min;
            u64::from(s.x) * u64::from(s.y)
        }
    }

    pub fn intersects(self, other: Self) -> bool {
        self.min.max(other.min).cmplt(self.max.min(other.max)).all()
    }

    pub fn union(mut self, other: Self) -> Self {
        self.include(other);
        self
    }

    pub fn include(&mut self, other: Self) {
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

    fn expand(self, low: UVec2, high: UVec2, screen: Self) -> Self {
        if !self.intersects(screen) {
            return Self::default();
        }
        Self {
            min: self.min.saturating_sub(low).min(screen.max),
            max: self.max.saturating_add(high).min(screen.max),
        }
    }

    /// Output pixels affected by a changed surface: shadows in `finish.wgsl` sample
    /// offsets in `[-7.2..2.32, -15.8..1.8]`, so a caster at `q` reaches `q - offset`,
    /// plus the symmetric outline/AA contour radius.
    pub fn pad_output(self, unit: f32, screen: Self) -> Self {
        let low = (vec2(2.32, 1.8) * unit).ceil().as_uvec2() + UVec2::splat(2);
        let high = (vec2(7.2, 15.8) * unit).ceil().as_uvec2() + UVec2::splat(2);
        self.expand(low, high, screen)
    }

    /// Paint/depth pixels sampled by `finish.wgsl` when shading an output region:
    /// an output pixel at `p` reads `p + offset`.
    pub fn pad_input(self, unit: f32, screen: Self) -> Self {
        let low = (vec2(7.2, 15.8) * unit).ceil().as_uvec2() + UVec2::splat(2);
        let high = (vec2(2.32, 1.8) * unit).ceil().as_uvec2() + UVec2::splat(2);
        self.expand(low, high, screen)
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Placement {
    pub item: Item,
    pub bounds: Rect,
    pub clipped: bool,
}

/// Insert `rect` into a disjoint list of up to `limit` dirty regions, merging overlapping
/// rectangles or nearby ones whose union wastes less than a small per-rect pass overhead.
pub(crate) fn insert_rect(rects: &mut Vec<Rect>, mut rect: Rect, limit: usize) {
    if rect.empty() {
        return;
    }
    const MERGE_SLACK: u64 = 12_000;
    loop {
        let mut merged = false;
        let mut i = 0;
        while i < rects.len() {
            let existing = rects[i];
            let combined = rect.union(existing);
            if rect.intersects(existing)
                || combined.area() <= rect.area() + existing.area() + MERGE_SLACK
            {
                rect = combined;
                rects.swap_remove(i);
                merged = true;
            } else {
                i += 1;
            }
        }
        if !merged {
            break;
        }
    }
    rects.push(rect);
    coalesce(rects, limit);
}

pub(crate) fn coalesce(rects: &mut Vec<Rect>, limit: usize) {
    let cap = limit.max(1);
    if rects.len() > cap {
        let mut best = (0, 1, u64::MAX);
        for i in 0..rects.len() {
            for j in i + 1..rects.len() {
                let u = rects[i].union(rects[j]);
                let waste = u.area().saturating_sub(rects[i].area() + rects[j].area());
                if waste < best.2 {
                    best = (i, j, waste);
                }
            }
        }
        let (i, j, _) = best;
        let merged = rects[i].union(rects[j]);
        rects.swap_remove(j);
        rects[i] = merged;
        // Re-absorb any third rect now overlapped by the union.
        let re = rects.swap_remove(i);
        insert_rect(rects, re, cap);
    }
}

/// Collect disjoint output-padded dirty rectangles between two sorted placement lists.
pub(crate) fn changed(
    mut old: &[Placement],
    mut new: &[Placement],
    unit: f32,
    screen: Rect,
    out: &mut Vec<Rect>,
) {
    out.clear();
    let mut add = |bounds: Rect| {
        let padded = bounds.pad_output(unit, screen);
        insert_rect(out, padded, MAX_RECTS);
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
}
