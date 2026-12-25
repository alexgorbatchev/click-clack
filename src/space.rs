use crate::{marbles::NOTES, mechanisms::*, scene::*};
use glam::{Vec2, vec2};
use std::f32::consts::PI;

const WORLDS: [(f32, f32, f32, f32); 3] = [
    (112., 34., 0.3, 210.),
    (311., 40., 0.16, 330.),
    (296., 27., 0.42, 620.),
];
const HOME: [Vec2; 2] = [vec2(76., 84.), vec2(326., 196.)];
const LIGHTS: [u32; 4] = [0xff5038, 0x48a8ff, 0x70f060, 0xffc840];

#[derive(Clone, Copy)]
pub struct Flight {
    pub center: Vec2,
    pub height: f32,
    pub drift: f32,
}
impl Flight {
    pub fn depth(self) -> f32 {
        clamp(self.height * 3. - 0.6)
    }
    pub fn planet(self, i: usize) -> Vec2 {
        let (x, _, pace, offset) = WORLDS[i];
        vec2(x, (self.drift * pace + offset).rem_euclid(900.) - 100.)
    }
}

#[derive(Default)]
pub struct Saucer {
    pub pos: Vec2,
    away: Vec2,
    pub turn: f32,
    pub hop: f32,
    wait: f32,
    pub held: bool,
}
impl Saucer {
    fn poke(&mut self, fx: &mut Sounds) {
        if self.wait > 0. {
            return;
        }
        self.wait = 0.4;
        self.turn = 1.;
        self.hop = 1.;
        fx.play("beep");
    }
}

pub struct Glow {
    pub color: usize,
    pub pos: Vec2,
    pub velocity: Vec2,
    pub left: f32,
    wait: f32,
}
impl Glow {
    fn fly(&mut self, dt: f32, depth: f32, fx: &mut Sounds) {
        self.left -= dt;
        fade(&mut self.wait, dt);
        self.velocity.y += dt * 620. * (1. - depth);
        self.velocity = self.velocity.clamp_length_max(520.);
        self.pos += dt * self.velocity;
        if !(16. ..=384.).contains(&self.pos.x) {
            self.pos.x = self.pos.x.clamp(16., 384.);
            self.velocity.x *= -1.;
        }
        if self.pos.y < 16. {
            self.pos.y = 16.;
            self.velocity.y = self.velocity.y.abs();
        }
        if self.pos.y > 398. {
            self.pos.y = 398.;
            if self.velocity.y > 90. {
                fx.play("tap");
            }
            self.velocity.y = if self.velocity.y < 40. && depth < 0.5 {
                0.
            } else {
                -self.velocity.y.abs() * (0.72 + 0.28 * depth)
            };
            if depth < 0.5 {
                self.velocity.x *= 0.9;
            }
        }
    }
    fn bounce(&mut self, center: Vec2, r: f32, fx: &mut Sounds) -> bool {
        let v = self.pos - center;
        let d = v.length();
        if d >= r || d < 0.01 {
            return false;
        }
        let normal = v / d;
        self.pos = center + normal * r;
        let into = -self.velocity.dot(normal);
        if into <= 0. {
            return false;
        }
        self.velocity += 1.8 * into * normal;
        if into < 60. || self.wait > 0. {
            return false;
        }
        self.wait = 0.25;
        fx.play("tap");
        true
    }
}

pub struct Burst {
    pub pos: Vec2,
    pub age: f32,
    pub color: usize,
}

pub struct Space {
    pub saucers: [Saucer; 2],
    pub worlds: [Spring; 3],
    pub balls: Vec<Glow>,
    pub bursts: Vec<Burst>,
    pub twinkles: Vec<(Vec2, f32)>,
    pub grab: f32,
    pub aim: f32,
    pub length: f32,
    prey: usize,
    note: usize,
    hue: usize,
    roam: f32,
    random: Sequence,
}

impl Default for Space {
    fn default() -> Self {
        Self {
            saucers: HOME.map(|pos| Saucer {
                pos,
                ..Default::default()
            }),
            worlds: Default::default(),
            balls: Vec::new(),
            bursts: Vec::new(),
            twinkles: Vec::new(),
            grab: -1.,
            aim: 0.,
            length: 0.,
            prey: 0,
            note: 0,
            hue: 0,
            roam: 0.,
            random: Sequence::new(11),
        }
    }
}

fn wobble(w: &mut Spring, fx: &mut Sounds) {
    if w.speed.abs() <= 6. {
        w.speed = 14.;
        fx.play("boing");
    }
}
pub fn bounce(hop: f32) -> f32 {
    ((1. - hop) * PI * 2.5).sin().abs() * hop
}

impl Space {
    pub fn sing(&mut self, fx: &mut Sounds) {
        self.note = (self.note + 1) % 3;
        fx.play(NOTES[self.note]);
    }

    pub fn touch(&mut self, p: Vec2, ship: Flight, fx: &mut Sounds) -> bool {
        for ball in &mut self.balls {
            if ball.pos.distance(p) > 30. {
                continue;
            }
            ball.velocity = vec2(
                (ball.pos.x - p.x) * 6. + self.random.unit() * 120. - 60.,
                -330.,
            );
            self.sing(fx);
            return true;
        }
        for saucer in &mut self.saucers {
            if saucer.pos.distance(p) > 48. {
                continue;
            }
            saucer.poke(fx);
            let pos = saucer.pos + vec2(0., 24.);
            let vx = self.random.unit() * 160. - 80.;
            self.drop(pos, vec2(vx, 60.));
            return true;
        }
        if ship.depth() > 0.4 {
            for (i, w) in self.worlds.iter_mut().enumerate() {
                if ship.planet(i).distance(p) <= WORLDS[i].1 + 14. {
                    wobble(w, fx);
                    return true;
                }
            }
        }
        false
    }

    pub fn twinkle(&mut self, p: Vec2) {
        if self.twinkles.len() >= 17 {
            self.twinkles.remove(0);
        }
        self.twinkles.push((p, 1.));
    }
    pub fn drop(&mut self, pos: Vec2, velocity: Vec2) {
        if self.balls.len() >= 12 {
            self.balls.remove(0);
        }
        self.balls.push(Glow {
            color: self.hue,
            pos,
            velocity,
            left: 14.,
            wait: 0.,
        });
        self.hue = (self.hue + 1) % 4;
    }
    pub fn spill(&mut self, ship: Flight, fx: &mut Sounds) {
        for side in [-1., 1.] {
            let speed = 170. + 80. * self.random.unit();
            self.drop(
                ship.center + vec2(side * 66., 0.),
                vec2(side * speed, -120.),
            );
        }
        let vx = self.random.unit() * 120. - 60.;
        self.drop(ship.center - vec2(0., 122.), vec2(vx, -210.));
        fx.play("pop");
    }

    pub fn fireworks(&mut self) {
        for i in 0..4 {
            if self.bursts.len() >= 12 {
                self.bursts.remove(0);
            }
            self.bursts.push(Burst {
                pos: vec2(
                    45. + 310. * self.random.unit(),
                    45. + 200. * self.random.unit(),
                ),
                age: -0.17 * i as f32,
                color: (self.hue + i) % 4,
            });
        }
        self.hue = (self.hue + 1) % 4;
    }
    pub fn startle(&mut self, ship: Flight) {
        for ufo in &mut self.saucers {
            ufo.hop = 1.;
        }
        if ship.depth() > 0.4 {
            for w in &mut self.worlds {
                w.speed = 9.;
            }
        }
    }
    pub fn reach(&mut self, ship: Flight, fx: &mut Sounds) {
        if self.grab >= 0. {
            return;
        }
        self.prey = usize::from(
            self.saucers[0].pos.distance(ship.center) >= self.saucers[1].pos.distance(ship.center),
        );
        self.grab = 0.;
        fx.play("slide");
    }
    pub fn angle(&self) -> f32 {
        self.aim
            + if self.grab > 1. && self.grab < 2. {
                0.5 * ((self.grab - 1.) * 12.).sin()
            } else {
                0.
            }
    }
    // The moving shoulder follows the ship while the claw waves its passenger.
    fn arm(&mut self, dt: f32, ship: Flight, fx: &mut Sounds) {
        let pivot = ship.center + vec2(0., 20.);
        let before = self.grab;
        self.grab += dt;
        let angle = self.angle();
        let ufo = &mut self.saucers[self.prey];
        if self.grab < 0.5 {
            let offset = ufo.pos - pivot;
            self.aim = offset.to_angle();
            self.length = (offset.length() - 26.).max(0.) * self.grab * 2.;
        } else if self.grab < 2. {
            if before < 0.5 {
                ufo.held = true;
                ufo.hop = 1.;
                fx.play("click");
            }
            self.length += (104. - self.length) * (1. - (-7. * dt).exp());
            let delta = pivot + (self.length + 26.) * Vec2::from_angle(angle) - ufo.pos;
            ufo.away += delta;
            ufo.pos += delta;
        } else {
            if ufo.held {
                ufo.held = false;
                ufo.wait = 0.;
                ufo.poke(fx);
            }
            fade(&mut self.length, dt * 320.);
            if self.length == 0. {
                self.grab = -1.;
            }
        }
    }
    pub fn advance(&mut self, dt: f32, ship: Flight, fx: &mut Sounds) {
        if ship.height > 0. {
            self.roam = (self.roam + dt) % 6283.;
        }
        for (i, ufo) in self.saucers.iter_mut().enumerate() {
            fade(&mut ufo.turn, dt * 1.3);
            fade(&mut ufo.hop, dt * 1.5);
            fade(&mut ufo.wait, dt);
            if !ufo.held {
                ufo.away *= (-2.4 * dt).exp();
                if ufo.away.length() < 0.1 {
                    ufo.away = Vec2::ZERO;
                }
            }
            let shift = i as f32 * 0.2;
            ufo.pos = HOME[i]
                + ufo.away
                + vec2(
                    26. * (self.roam * (0.7 + shift)).sin(),
                    18. * (self.roam * (1.1 - shift)).sin(),
                );
        }
        if self.grab >= 0. {
            self.arm(dt, ship, fx);
        }
        for w in &mut self.worlds {
            w.advance(dt, 13., 0.16);
        }
        self.twinkles.retain_mut(|(_, left)| {
            *left -= dt * 1.8;
            *left > 0.
        });
        for burst in &mut self.bursts {
            let before = burst.age;
            burst.age += dt;
            if before > 0. || burst.age <= 0. {
                continue;
            }
            fx.play("boom");
            for ufo in &mut self.saucers {
                if ufo.pos.distance(burst.pos) < 90. {
                    ufo.poke(fx);
                }
            }
            for ball in &mut self.balls {
                let v = ball.pos - burst.pos;
                let d = v.length().max(20.);
                if d <= 130. {
                    ball.velocity += v / d * 260.;
                }
            }
        }
        self.bursts.retain(|b| b.age <= 1.3);
        for ball in &mut self.balls {
            ball.fly(dt, ship.depth(), fx);
            ball.bounce(ship.center - vec2(0., 42.), 48., fx);
            ball.bounce(ship.center + vec2(0., 42.), 54., fx);
            for ufo in &mut self.saucers {
                if ball.bounce(ufo.pos, 42., fx) {
                    ufo.poke(fx);
                }
            }
            if ship.depth() > 0.5 {
                for (i, w) in self.worlds.iter_mut().enumerate() {
                    if ball.bounce(ship.planet(i), WORLDS[i].1 + 10., fx) {
                        wobble(w, fx);
                    }
                }
            }
        }
        self.balls.retain(|b| b.left > 0.);
    }
    pub fn moving(&self) -> bool {
        self.grab >= 0.
            || !self.balls.is_empty()
            || !self.bursts.is_empty()
            || !self.twinkles.is_empty()
            || self
                .saucers
                .iter()
                .any(|s| s.turn + s.hop + s.wait > 0. || s.away != Vec2::ZERO)
            || self.worlds.iter().any(Spring::moving)
    }
}
impl Space {
    pub fn sky(&self, s: &mut Scene, ship: Flight) {
        let depth = ship.depth();
        s.tint(
            "plane",
            at(200., 230., -290.) * size(400., 470., 1.),
            color(0x002031, 1.),
        );
        if depth == 0. {
            return;
        }
        s.glow(0x6a3cc8, 90., 130., -284., 330., 0.34 * depth);
        s.glow(0x6a3cc8, 360., 340., -284., 240., 0.2 * depth);
        for i in 0..26 {
            let near = 0.35 + (i * 7 % 10) as f32 * 0.065;
            let diameter = 5. + 13. * near * if i % 3 == 0 { 1. } else { 0.5 };
            let x = 14. + (i * 230 % 372) as f32;
            let y = ((i * 191) as f32 + ship.drift * near).rem_euclid(450.) - 20.;
            s.tint(
                "star",
                at(x, y, -272.) * scale(diameter / 50.),
                color(0xffffff, depth),
            );
        }
        for (i, w) in self.worlds.iter().enumerate() {
            let p = ship.planet(i);
            let r = WORLDS[i].1;
            if p.y < -r - 20. || p.y > 430. + r {
                continue;
            }
            let swell = w.value;
            let model = at(p.x, p.y, -210.)
                * size(1. + 0.16 * swell, 1. - 0.16 * swell, 0.6)
                * spin(16. * swell);
            if swell.abs() > 0.02 {
                s.glow(
                    0xffa02c,
                    p.x,
                    p.y,
                    -252.,
                    r * 2.,
                    0.5 * clamp(swell.abs()) * depth,
                );
            }
            let name = ["rk_world0", "rk_planet", "rk_world1"][i];
            s.tint(
                name,
                model * scale(if i == 1 { 1. } else { r / 30. }),
                color(0xffffff, depth),
            );
        }
        let y = (ship.drift * 0.16 + 700.).rem_euclid(900.) - 64.;
        s.glow(0xffa02c, 68., y, -248., 90., 0.3 * depth);
        s.tint(
            "moon",
            at(68., y, -235.) * scale(0.6),
            color(0xffffff, depth),
        );
    }

    pub fn draw(&self, s: &mut Scene, ship: Flight) {
        for b in &self.bursts {
            if b.age <= 0. {
                continue;
            }
            let t = b.age / 1.3;
            let out = 1. - (1. - t).powi(2);
            let fade = 1. - t * t;
            s.glow(
                LIGHTS[b.color],
                b.pos.x,
                b.pos.y,
                -88.,
                30. + 60. * out,
                0.8 * (1. - t),
            );
            for i in 0..18 {
                let ring = if i % 3 == 0 { 0.55 } else { 1. };
                let p = b.pos
                    + Vec2::from_angle(PI * i as f32 / 9.) * (78. * out * ring)
                    + vec2(0., 34. * t * t);
                s.glow(
                    LIGHTS[(b.color + i % 2) % 4],
                    p.x,
                    p.y,
                    -84.,
                    13. - 6. * t,
                    fade,
                );
                if i % 2 == 0 {
                    s.tint(
                        "star",
                        at(p.x, p.y, -82.) * scale((11. - 5. * t) / 50.),
                        color(0xffffff, fade),
                    );
                }
            }
        }
        for (i, ufo) in self.saucers.iter().enumerate() {
            let p = ufo.pos;
            s.glow(
                LIGHTS[2 + i],
                p.x,
                p.y + 20.,
                -76.,
                48.,
                0.25 + 0.5 * ufo.hop,
            );
            s.put(
                ["rk_ufo0", "rk_ufo1"][i],
                at(p.x, p.y - 14. * bounce(ufo.hop), -32.) * spin(360. * ease(ufo.turn)),
            );
        }
        if self.grab >= 0. {
            s.group(
                at(ship.center.x, ship.center.y + 20., 8.) * spin(self.angle().to_degrees()),
                |s| {
                    s.put(
                        "rk_reach",
                        at(self.length * 0.5, 0., 0.) * size(self.length / 80., 1., 1.),
                    );
                    s.put("rk_claw", at(self.length, 0., 1.));
                },
            );
        }
    }

    pub fn lights(&self, s: &mut Scene) {
        for b in &self.balls {
            let r = 13. * clamp(b.left * 2.);
            s.glow(LIGHTS[b.color], b.pos.x, b.pos.y, 110., 2.6 * r, 0.75);
            s.marble(b.color, b.pos, 127., r);
        }
        for &(p, left) in &self.twinkles {
            let diameter = 30. * (PI * left).sin().max(0.);
            s.glow(0xffa02c, p.x, p.y, 144., diameter, 0.6 * left);
            s.put("star", at(p.x, p.y, 147.) * scale(diameter / 50.));
        }
    }
}
