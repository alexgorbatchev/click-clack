use crate::{mechanisms::*, scene::*};
use glam::{Vec2, vec2};

const PATH: [Vec2; 7] = [
    vec2(61., 143.),
    vec2(303., 204.),
    vec2(346., 301.),
    vec2(94., 367.),
    vec2(54., 458.),
    vec2(303., 521.),
    vec2(331., 594.),
];
const BELL_X: [f32; 3] = [126., 202., 278.];
pub const NOTES: [&str; 3] = ["low", "mid", "high"];
const GRAVITY: f32 = 1120.;

#[derive(Default)]
pub(crate) struct Marbles {
    pub gate: Spring,
    pub button: Spring,
    pub cup: Spring,
    pub bells: [Spring; 3],
    pub clappers: [Spring; 3],
    pub balls: Vec<Ball>,
    pub next: usize,
    pub spin: f32,
    pub angle: f32,
    pub sparkle: f32,
    pub feed: f32,
    bell: Option<usize>,
    hand: Option<f32>,
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Ball {
    pub color: usize,
    pub segment: usize,
    pub distance: f32,
    pub speed: f32,
    pub height: f32,
    pub bounce: f32,
    pub rotation: f32,
    air: f32,
    flight: f32,
    pub waiting: bool,
}
impl Ball {
    fn falling(self) -> bool {
        self.segment % 2 == 1
    }
    fn span(self) -> Vec2 {
        PATH[self.segment + 1] - PATH[self.segment]
    }
    fn length(self) -> f32 {
        if self.falling() {
            self.span().y
        } else {
            self.span().length()
        }
    }
    fn center(self) -> Vec2 {
        let t = self.distance / self.length();
        let along = if self.falling() {
            1. - (1. - clamp(self.air / self.flight)).powi(2)
        } else {
            t
        };
        PATH[self.segment] + self.span() * vec2(along, t) - vec2(0., self.height)
    }
    pub fn drop(&mut self) {
        self.speed *= 0.24;
        self.air = 0.;
        self.flight = ((self.speed * self.speed + 2. * GRAVITY * self.length()).sqrt()
            - self.speed)
            / GRAVITY;
    }
    // Leaders move first. Leave room on both sides of a corner for the bounce.
    fn limit(self, gate: f32, leader: Option<Self>) -> f32 {
        let length = self.length();
        let mut limit = if self.segment == 0 && gate < 0.8 && self.distance <= 209. {
            209.
        } else {
            length
        };
        if let Some(front) = leader {
            if front.segment == self.segment {
                limit = limit.min(front.distance - 39.);
            } else if front.segment == self.segment + 1 {
                let clearance = front.distance * if front.falling() { 0.48 } else { 1. };
                limit = limit.min(length - 39. + clearance);
            }
        }
        limit
    }
}

impl Marbles {
    fn ring(&mut self, index: usize, direction: f32, fx: &mut Sounds) {
        self.bells[index].speed = 690. * direction;
        fx.play(NOTES[index]);
    }
    pub fn launch(&mut self, fx: &mut Sounds) {
        self.button.target = 1.;
        self.button.speed = 15.;
        if self.balls.len() >= 8
            || self
                .balls
                .last()
                .is_some_and(|b| b.segment == 0 && b.distance < 39.)
        {
            fx.play("knock");
            return;
        }
        self.balls.push(Ball {
            color: self.next,
            ..Default::default()
        });
        self.next = (self.next + 1) % 4;
        self.feed = 0.22;
        fx.play("pop");
    }
    fn roll(&mut self, b: &mut Ball, leader: Option<Ball>, dt: f32, fx: &mut Sounds) -> bool {
        let length = b.length();
        let limit = b.limit(self.gate.value, leader);
        let fall = b.falling();
        b.speed = (b.speed + dt * if fall { GRAVITY } else { 183. }).min(530.);
        let old = b.distance;
        b.distance = (old + dt * b.speed).min(limit).max(old);
        b.waiting = b.distance == limit && limit < length;
        let moved = b.distance - old;
        if fall {
            b.air += moved / b.speed.max(0.01);
        } else {
            b.rotation += (moved / 18.).to_degrees() * if b.segment == 2 { -1. } else { 1. };
            if b.height > 0. || b.bounce > 0. {
                b.bounce -= dt * GRAVITY;
                b.height = (b.height + dt * b.bounce).max(0.);
                if b.height == 0. {
                    b.bounce = 0.;
                }
            }
            if b.segment == 2 && old < 137. && b.distance >= 137. {
                self.spin = 380.;
            }
            if b.segment == 4 {
                for (j, x) in BELL_X.iter().enumerate() {
                    let crossing = (x - PATH[4].x) * length / b.span().x;
                    if old < crossing && b.distance >= crossing {
                        self.ring(j, 1., fx);
                    }
                }
            }
        }
        if b.distance == length {
            b.distance = 0.;
            b.segment += 1;
            if b.segment == PATH.len() - 1 {
                return false;
            }
            if fall {
                b.bounce = b.speed * 0.26;
                b.speed *= 0.28;
                fx.play("knock");
            } else {
                b.drop();
            }
        } else if b.waiting {
            if b.speed > 40. {
                fx.play("click");
            }
            b.speed = 0.;
        }
        true
    }
}
impl Toy for Marbles {
    fn press(&mut self, p: Vec2, fx: &mut Sounds) {
        let (x, y) = (p.x, p.y);
        if y > 550. && x < 263. {
            self.next = ((x - 63.) / 54.).round().clamp(0., 3.) as usize;
            fx.play("click");
        } else if !(125.0..=565.).contains(&y) {
            self.launch(fx);
        } else if y < 260. && x > 160. {
            self.gate.target = 1. - self.gate.target;
            fx.play("click");
        } else if y > 404. && y < 495. + (x - 126.) * 0.24 && x > 85. && x < 322. {
            let i = ((x - 126.) / 76.).round().clamp(0., 2.) as usize;
            self.bell = Some(i);
            self.ring(i, 1., fx);
        } else {
            self.hand = Some(x);
            self.spin = 430.;
            fx.play("roll");
        }
    }
    fn drag(&mut self, hand: Touch, fx: &mut Sounds) {
        let p = hand.point;
        if let Some(mut i) = self.bell
            && p.y > 383.
            && p.y < 544.
        {
            // Cross every note on a fast sweep. Overlap prevents finger jitter from retriggering it.
            while i < 2 && p.x > BELL_X[i] + 44. {
                i += 1;
                self.ring(i, 1., fx);
            }
            while i > 0 && p.x < BELL_X[i] - 44. {
                i -= 1;
                self.ring(i, -1., fx);
            }
            self.bell = Some(i);
        }
        if let Some(last) = self.hand {
            let dx = p.x - last;
            self.angle += dx * 1.7;
            if dx.abs() > 1. {
                self.spin = 325f32.copysign(dx);
            }
            self.hand = Some(p.x);
        }
    }
    fn release(&mut self, _: Touch, _: bool, _: &mut Sounds) {
        self.hand = None;
        self.bell = None;
        self.button.target = 0.;
    }
    fn advance(&mut self, dt: f32, fx: &mut Sounds) {
        self.gate.advance(dt, 16., 0.68);
        self.button.advance(dt, 25., 0.61);
        self.cup.advance(dt, 23., 0.44);
        fade(&mut self.sparkle, dt);
        fade(&mut self.feed, dt);
        for (shell, weight) in self.bells.iter_mut().zip(&mut self.clappers) {
            shell.advance(dt, 16., 0.25);
            weight.advance(dt, 22., 0.19);
            let gap = weight.value - shell.value;
            if gap.abs() > 23. {
                weight.value = shell.value + 23f32.copysign(gap);
                weight.speed = shell.speed - 0.52 * (weight.speed - shell.speed);
            }
        }
        self.angle += self.spin * dt;
        self.spin = approach(self.spin, 0., dt * 435.);
        let mut leader = None;
        let mut balls = std::mem::take(&mut self.balls);
        balls.retain_mut(|b| {
            if self.roll(b, leader, dt, fx) {
                leader = Some(*b);
                true
            } else {
                self.sparkle = 0.58;
                self.cup.speed = 135.;
                fx.play("chime");
                false
            }
        });
        self.balls = balls;
    }
    fn moving(&self) -> bool {
        self.spin != 0.
            || self.feed + self.sparkle > 0.
            || self.gate.moving()
            || self.button.moving()
            || self.cup.moving()
            || self.bells.iter().chain(&self.clappers).any(Spring::moving)
            || self.balls.iter().any(|b| !b.waiting || b.height > 0.)
    }
    fn draw(&self, s: &mut Scene) {
        s.put("runway", at(0., 0., 0.));
        s.window([39., 36., 48., 85.], |s| {
            for i in 0..4 {
                s.marble(
                    self.next + i,
                    vec2(63., 112. - 34. * i as f32 - 34. * self.feed / 0.22),
                    31.,
                    17.,
                );
            }
        });
        s.put("chute", at(0., 0., 33.));
        let y = 74. + 6. * self.button.value;
        s.put("drop", at(224., y, 42. - self.button.value * 5.));
        s.marble(self.next, vec2(182., y), 76., 18.);
        s.put("paddle", at(198., 287., 33.) * spin(self.angle));
        s.put("pivot", at(198., 287., 68.) * scale(0.75));
        s.put("gate", at(291., 156., 31.) * spin(-86. * self.gate.value));
        s.marble(
            if self.gate.target == 1. { 2 } else { 0 },
            vec2(291., 156.),
            46.,
            19.,
        );
        for (i, x) in BELL_X.iter().copied().enumerate() {
            let y = 424. + i as f32 * 18.;
            let shell = self.bells[i];
            let strength = clamp((shell.speed.abs() + 16. * shell.value.abs()) / 690.);
            if strength > 0.02 {
                s.glow(GOLD, x, y + 28., 32., 60., 0.7 * strength);
            }
            s.put("clapper", at(x, y, 32.) * spin(-self.clappers[i].value));
            s.put(
                BELLS[i],
                at(x, y, 44.) * spin(-shell.value) * size(1.17, 0.93, 1.),
            );
        }
        for i in 0..4 {
            let x = 63. + i as f32 * 54.;
            if i == self.next {
                s.put("choice", at(x, 594., 39.));
            }
            s.marble(
                i,
                vec2(x, 594.),
                43.,
                if i == self.next { 21. } else { 18. },
            );
        }
        for ball in &self.balls {
            let p = ball.center();
            s.marble(ball.color, p, 76., 18.);
            s.put(
                "star",
                at(p.x, p.y, 93.) * spin(ball.rotation) * at(8., 0., 0.) * yaw(25.) * scale(0.21),
            );
        }
        s.put("cup", at(330., 592. + self.cup.value, 112.));
        if self.sparkle > 0. {
            let t = 1. - self.sparkle / 0.58;
            for i in -2..=2 {
                let x = 330. + i as f32 * (9. + 21. * t);
                let y = 571. - (t * 2.35).sin() * (84. - 12. * (i as f32).abs());
                s.tint(
                    "star",
                    at(x, y, 148.) * scale((18. - 8. * t) / 49.),
                    color(0xffffff, 1. - t * t),
                );
            }
        }
    }
}
