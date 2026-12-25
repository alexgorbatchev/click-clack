use crate::mechanisms::{Spring, clamp};
use glam::{Vec2, vec2};

pub const SEE: Vec2 = vec2(215., 215.);
pub const FAN: Vec2 = vec2(352., 440.);
pub const BELL: Vec2 = vec2(280., 446.);
pub const BUMPS: [Vec2; 3] = [vec2(150., 120.), vec2(235., 92.), vec2(318., 130.)];
pub const RADIUS: f32 = 12.;

const SOLID: [(Vec2, Vec2, f32); 11] = [
    (vec2(72., 158.), vec2(72., 594.), 5.),
    (vec2(80., 292.), vec2(172., 292.), 6.),
    (vec2(172., 292.), vec2(172., 356.), 6.),
    (vec2(80., 356.), vec2(172., 356.), 6.),
    (vec2(294., 306.), vec2(386., 306.), 6.),
    (vec2(294., 306.), vec2(294., 376.), 6.),
    (vec2(294., 376.), vec2(386., 376.), 6.),
    (vec2(78., 464.), vec2(262., 483.3), 5.),
    (vec2(386., 528.), vec2(300., 548.), 5.),
    (vec2(189., 524.), vec2(189., 550.), 5.),
    (vec2(300., 548.), vec2(300., 590.), 5.),
];

#[derive(Default)]
pub struct Ball {
    pub color: usize,
    pub pos: Vec2,
    pub velocity: Vec2,
    pub rotation: f32,
    pub idle: f32,
    pub out: bool,
    impact: f32,
}

impl Ball {
    pub fn new(color: usize, pos: Vec2) -> Self {
        Self {
            color,
            pos,
            ..Default::default()
        }
    }

    pub fn kick(&mut self, i: usize) {
        let v = self.pos - BUMPS[i];
        self.velocity = v / v.length().max(1.) * 400.;
    }

    pub fn travel(&mut self, dt: f32, fan: f32, trap: f32, flap: &mut f32) {
        self.impact = 0.;
        if fan > 0. && self.pos.y > 392. && self.pos.y < 486. && self.pos.x < 330. {
            self.velocity.x -= dt * 1500. * clamp(fan) * (0.4 + 0.6 * self.pos.x / 330.);
        }
        self.velocity.y += dt * 760.;
        self.velocity = self.velocity.clamp_length_max(1200.);
        self.pos += dt * self.velocity;
        self.rotation = (self.rotation + dt * self.velocity.x * 4.8) % 360.;
        for (a, b, r) in SOLID {
            self.hit(a, b, r);
        }
        if self.out {
            self.hit(vec2(72., 158.), vec2(78., 18.), 2.);
        } else if self.pos.x > 92. {
            self.out = true;
            *flap = 1.;
        }
        self.edges();
        if trap < 0.3 {
            self.hit(vec2(196., 550.), vec2(296., 550.), 5.);
        }
    }

    fn edges(&mut self) {
        if self.pos.x < 30. {
            self.wall(Vec2::X, 30. - self.pos.x);
        }
        if self.pos.x > 374. {
            self.wall(Vec2::NEG_X, self.pos.x - 374.);
        }
        if self.pos.y < 32. {
            self.wall(Vec2::Y, 32. - self.pos.y);
        }
        let Vec2 { x, y } = self.pos;
        if x > 76. && x < 172. && y > 292. && y < 356. {
            self.pos.y = 274.;
        }
        if x > 294. && y > 306. && y < 376. {
            self.pos.y = 288.;
        }
        let delta = vec2(88., 90.) - self.pos;
        if delta.x > 0. && delta.y > 0. && delta.length() > 58. {
            self.wall(delta.normalize(), delta.length() - 58.);
        }
        let x = self.pos.x;
        let (floor, lean) = if x > 300. {
            (548. - 0.2326 * (x - 300.), -0.2265)
        } else {
            (592. + 0.2523 * (300. - x), -0.2446)
        };
        let depth = (self.pos.y + RADIUS + 5. - floor) * 0.97;
        if depth > 0. {
            self.wall(vec2(lean, -0.97), depth);
        }
    }

    fn wall(&mut self, normal: Vec2, depth: f32) -> f32 {
        self.pos += normal * depth;
        self.bounce(normal, 0.)
    }

    pub fn hit(&mut self, a: Vec2, b: Vec2, thickness: f32) -> f32 {
        let line = b - a;
        let length = line.length_squared();
        let along = if length == 0. {
            0.
        } else {
            clamp((self.pos - a).dot(line) / length)
        };
        let v = self.pos - a - along * line;
        let gap = v.length();
        if gap >= RADIUS + thickness || gap < 0.001 {
            return 0.;
        }
        self.wall(v / gap, RADIUS + thickness - gap)
    }

    fn bounce(&mut self, normal: Vec2, push: f32) -> f32 {
        let into = push - self.velocity.dot(normal);
        if into <= 0. {
            return 0.;
        }
        // The curved launch lane turns a shot without slowing it.
        self.velocity += normal * into * if into > 60. && self.out { 1.42 } else { 1. };
        self.impact = self.impact.max(into);
        into
    }
    pub fn loud(&self) -> bool {
        self.impact > 170.
    }

    pub fn seesaw(&mut self, tilt: Spring) -> Option<f32> {
        let axis = Vec2::from_angle((15. * tilt.value).to_radians());
        let normal = vec2(axis.y, -axis.x);
        let along = (self.pos - SEE).dot(axis);
        let above = (self.pos - SEE).dot(normal);
        if along.abs() > 88. || above.abs() > RADIUS + 6. {
            return None;
        }
        let side = above.signum();
        self.pos += normal * (RADIUS + 6. - above.abs()) * side;
        let turning = (15. * tilt.speed).to_radians() * along;
        let into = self.bounce(normal * side, -side * turning);
        (side > 0. && into > 130. && along * tilt.value < -20.).then_some(along.signum())
    }
}

pub fn collide(balls: &mut [Ball]) {
    for i in 1..balls.len() {
        let (previous, tail) = balls.split_at_mut(i);
        let a = &mut tail[0];
        for b in previous {
            let delta = a.pos - b.pos;
            let gap = delta.length();
            if !(0.001..2. * RADIUS).contains(&gap) {
                continue;
            }
            let n = delta / gap;
            let push = n * (RADIUS - gap * 0.5);
            let meet = (b.velocity - a.velocity).dot(n);
            a.pos += push;
            b.pos -= push;
            if meet > 0. {
                let impulse = n * meet * if meet > 40. { 0.68 } else { 0.5 };
                a.velocity += impulse;
                b.velocity -= impulse;
            }
        }
    }
}
