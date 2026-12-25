use crate::{railway::Railway, scene::*};
use glam::{Vec2, vec2};

pub const GEAR: usize = 9;
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Display {
    pub pixels: [u32; 2],
    pub density: f32,
    /// Top, bottom, larger of the two side cutouts, in physical pixels.
    pub insets: [f32; 3],
}

#[derive(Clone, Copy)]
pub struct Layout {
    pub display: Display,
    pub dual: bool,
    pub width: f32,
    pub scale: f32,
    pub shelves: [Shelf; 2],
}

#[derive(Clone, Copy)]
pub struct Shelf {
    pub origin: Vec2,
    middle: Vec2,
    step: Vec2,
    size: f32,
    beside: bool,
}

impl Display {
    pub fn layout(self) -> Layout {
        let [w, h] = self.pixels.map(|n| n as f32);
        let [top, bottom, side] = self.insets;
        let shorter = w.min(h);
        let roomy = shorter >= 600. * self.density && 4. * shorter >= 3. * w.max(h);
        let dual = roomy || 2. * w >= 3. * h;
        let pane = if dual { w * 0.5 } else { w };
        let width = (pane - if dual { side } else { 2. * side }).max(1.);
        let height = h - bottom;
        let safe = (height - top).max(1.);
        let upright = (width / 410.).min(height.max(1.) / 842.).min(safe / 818.);
        let sideways = (width / 640.).min(safe / 684.);
        let scale = upright.max(sideways);
        let shelves = [0, 1].map(|i| {
            if sideways > upright {
                let y = top + (safe - 676. * scale) * 0.5;
                let room = width / scale - 420.;
                let before = dual && i == 0;
                let x = if before {
                    pane - 410. * scale
                } else {
                    (if dual { pane } else { side }) + 10. * scale
                };
                let step = (room * 0.5).min(126.);
                Shelf {
                    origin: vec2(x, y),
                    middle: vec2(
                        if before {
                            -room * 0.5
                        } else {
                            400. + room * 0.5
                        },
                        338.,
                    ),
                    step: vec2(step, 135.),
                    size: (step / 112.).min(1.1),
                    beside: true,
                }
            } else {
                let extra = height / scale - 842.;
                let y = (top - 24. * scale).max(scale * (4. + extra * 0.25));
                let room = (height - y) / scale - 676.;
                let step = ((room - 6.) * 0.5).clamp(76., 92.);
                let edge = if dual && i == 1 { pane } else { side };
                Shelf {
                    origin: vec2(edge + (width - 400. * scale) * 0.5, y),
                    middle: vec2(200., 676. + room * 0.5),
                    step: vec2(80., step),
                    size: 0.72,
                    beside: false,
                }
            }
        });
        Layout {
            display: self,
            dual,
            width: pane,
            scale,
            shelves,
        }
    }
}

impl Layout {
    pub fn sides(self, focus: usize) -> std::ops::Range<usize> {
        if self.dual { 0..2 } else { focus..focus + 1 }
    }
    pub fn local(self, side: usize, p: Vec2) -> Vec2 {
        (p - self.shelves[side].origin) / self.scale
    }
    pub fn background(self, s: &mut Scene, resting: bool) {
        let [w, h] = self.display.pixels.map(|n| n as f32);
        if resting {
            let side = (w * 1.28).max(h * 1.32);
            let r = w.min(h) * 0.18;
            s.sky(w * 0.5, h - side * 0.5, -150., side);
            s.glow(GOLD, w * 0.5, h * 0.37, -120., r * 1.45, 0.26);
            s.put(
                "moon",
                at(w * 0.5, h * 0.37, 0.) * size(r / 75., r / 75., r / (75. * self.scale)),
            );
        } else {
            let (mesh, x, y) = if self.width > 0.8 * h {
                ("walnutwide", 840., 720.)
            } else {
                ("walnut", 440., 1020.)
            };
            for i in 0..=usize::from(self.dual) {
                let left = i as f32 * self.width;
                s.window([left, 0., self.width, h], |s| {
                    s.put(mesh, at(left, 0., -410.) * size(self.width / x, h / y, 1.))
                });
            }
        }
    }
    pub fn with_pane(self, s: &mut Scene, side: usize, build: impl FnOnce(&mut Scene, Shelf)) {
        let shelf = self.shelves[side];
        let offset = if self.dual {
            side as f32 * self.width
        } else {
            0.
        };
        let origin = shelf.origin;
        s.window(
            [offset, 0., self.width, self.display.pixels[1] as f32],
            |s| {
                s.group(
                    at(origin.x, origin.y, 0.) * size(self.scale, self.scale, 1.),
                    |s| build(s, shelf),
                );
            },
        );
    }
}

impl Shelf {
    pub fn center(self, index: usize) -> Vec2 {
        let along = (index % 5) as f32 - 2.;
        let across = (index / 5) as f32 - 0.5;
        self.middle
            + self.step
                * if self.beside {
                    vec2(across, along)
                } else {
                    vec2(along, across)
                }
    }
    pub fn slot(self, p: Vec2) -> Option<usize> {
        (0..=GEAR).find(|&i| (p - self.center(i)).abs().cmple(self.step * 0.5).all())
    }
    pub fn draw(self, s: &mut Scene, toy: usize, with_gear: bool, resting: bool, progress: f32) {
        if !resting {
            for i in 0..GEAR {
                let p = self.center(i);
                s.group(at(p.x, p.y, 12.) * scale(self.size), |s| {
                    s.put(if i == toy { "active" } else { "idle" }, at(0., 0., 0.));
                    s.group(at(0., 0., 38.), |s| icon(s, i));
                });
            }
        }
        let p = self.center(GEAR);
        if with_gear {
            s.group(at(p.x, p.y, 27.) * scale(self.size / 0.8), |s| {
                s.put("cog", spin(60. * progress));
                if progress > 0. {
                    s.arc(progress);
                }
            });
        } else if !resting {
            s.put("stud", at(p.x, p.y, 1.));
        }
    }
}

fn icon(s: &mut Scene, i: usize) {
    match i {
        0 => s.friend(0, 0., 28., 2., 66.),
        1 => s.group(at(-36., -31., 5.) * scale(0.295), |s| {
            Railway::engine(s, 0., 0.)
        }),
        2 => {
            for (j, p) in [vec2(-15., 5.), vec2(15., 5.), vec2(0., -18.)]
                .into_iter()
                .enumerate()
            {
                s.marble(j, p, 8., 15.);
            }
        }
        3 => s.put("sb_icon", at(0., -5., 5.) * scale(0.65)),
        4 => s.put("icon_lift", at(0., -5., 1.) * scale(0.9)),
        5 => s.put("icon_latch", at(0., -5., 1.) * scale(0.85)),
        6 => s.group(at(0., -5., 4.) * spin(24.) * scale(0.315), |s| {
            s.pearl(0x175379, Vec2::ZERO, 0., 34.);
            s.put("rk_ship", at(0., 0., 0.));
        }),
        7 => {
            s.put("wl_star", at(0., -5., 0.) * scale(0.7));
            s.marble(2, vec2(24., -27.), 15., 9.);
            s.marble(1, vec2(-23., 18.), 15., 9.);
        }
        8 => s.put("yd_icon", at(0., -3., 0.)),
        _ => unreachable!("shelf button is not a toy"),
    }
}
