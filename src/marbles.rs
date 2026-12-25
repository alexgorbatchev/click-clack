use crate::{
    mechanisms::*,
    physics::{self, Ball, Hinge, rail},
    scene::*,
};
use glam::{Vec2, vec2};
use rapier2d::prelude::{
    ColliderBuilder, ColliderHandle, PhysicsWorld, RevoluteJointBuilder, RigidBodyBuilder,
};

const FEED: Vec2 = vec2(63., 143.);
const PIVOT: Vec2 = vec2(291., 156.);
const THROW: f32 = -86.;
const RADIUS: f32 = 18.;
const BELL_X: [f32; 3] = [126., 202., 278.];
pub const NOTES: [&str; 3] = ["low", "mid", "high"];
const GRAVITY: f32 = 1120.;

#[derive(Default)]
pub(crate) struct Marbles {
    open: bool,
    pub button: Spring,
    pub cup: Spring,
    pub bells: [Spring; 3],
    pub clappers: [Spring; 3],
    pub balls: Vec<Marble>,
    track: Track,
    pub next: usize,
    pub spin: f32,
    pub angle: f32,
    pub sparkle: f32,
    pub feed: f32,
    bell: Option<usize>,
    hand: Option<f32>,
}

pub(crate) struct Marble {
    pub ball: Ball,
    strikes: [bool; 4],
}

struct Track {
    world: Box<PhysicsWorld>,
    gate: Hinge,
    instruments: [ColliderHandle; 4],
    cup: ColliderHandle,
}

impl Default for Track {
    fn default() -> Self {
        let mut world = physics::board(GRAVITY);
        for (start, end) in [
            (vec2(48., 171.), vec2(303., 235.)),
            (vec2(350., 330.), vec2(94., 397.)),
            (vec2(50., 488.), vec2(302., 551.)),
        ] {
            world.insert_collider(rail(start, end, 12.), None);
        }
        for (x, y, side) in [(372., 262., 1.), (28., 420., -1.)] {
            let wire = [(-7., -56.), (0., -39.), (0., 15.), (-3., 42.), (-20., 62.)]
                .map(|(dx, dy)| vec2(x + side * dx, y + dy));
            for edge in wire.windows(2) {
                world.insert_collider(rail(edge[0], edge[1], 5.).friction(0.1), None);
            }
        }
        // The left edge under the feed and the lip inside the brass cup.
        world.insert_collider(rail(vec2(25., 92.), vec2(25., 175.), 6.), None);
        world.insert_collider(rail(vec2(392., 490.), vec2(374., 620.), 7.), None);
        // A torque limit lets the arm yield when shut against a moving marble.
        let gate = Hinge::new(
            &mut world,
            PIVOT,
            RigidBodyBuilder::dynamic().gravity_scale(0.),
            rail(Vec2::ZERO, vec2(0., 54.), 9.).mass(1.5),
            RevoluteJointBuilder::new()
                .limits([THROW.to_radians(), 0.])
                .motor_position(0., 1100., 68.)
                .motor_max_force(125_000.),
        );
        // The paddle and bell clappers are behind the rolling surface. Their
        // tips can be struck without blocking the marble's path down the rail.
        let instruments = [
            vec2(198., 345.),
            vec2(126., 466.),
            vec2(202., 484.),
            vec2(278., 502.),
        ]
        .map(|p| {
            world.insert_collider(ColliderBuilder::ball(7.).translation(p).sensor(true), None)
        });
        let cup = world.insert_collider(
            ColliderBuilder::cuboid(46., 12.)
                .translation(vec2(330., 612.))
                .sensor(true),
            None,
        );
        Self {
            world,
            gate,
            instruments,
            cup,
        }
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
                .iter()
                .any(|m| self.center(m).distance(FEED) < 2. * RADIUS + 3.)
        {
            fx.play("knock");
            return;
        }
        self.balls.push(Marble {
            ball: Ball::new(
                &mut self.track.world,
                self.next,
                FEED,
                Vec2::ZERO,
                RADIUS,
                0.19,
            ),
            strikes: [false; 4],
        });
        self.next = (self.next + 1) % 4;
        self.feed = 0.22;
        fx.play("pop");
    }

    pub fn center(&self, m: &Marble) -> Vec2 {
        m.ball.center(&self.track.world)
    }

    pub fn resting(&self, m: &Marble) -> bool {
        self.track.world.bodies[m.ball.body].is_sleeping()
    }

    pub fn toggle_gate(&mut self) {
        self.open = !self.open;
        let track = &mut self.track;
        let target = if self.open { THROW } else { 0. };
        track.gate.drive(&mut track.world, target, 1100., 68.);
        for marble in &self.balls {
            track.world.bodies[marble.ball.body].wake_up(true);
        }
    }

    fn gate_moving(&self) -> bool {
        self.track.gate.moving(&self.track.world)
    }

    fn roll(&mut self, dt: f32, fx: &mut Sounds) {
        if dt <= 0. || (self.balls.is_empty() && !self.gate_moving()) {
            return;
        }
        let track = &mut self.track;
        let world = &mut track.world;
        world.integration_parameters.dt = dt;
        world.step();
        let mut notes = [false; 3];
        self.balls.retain_mut(|m| {
            let ball = &m.ball;
            if world.intersection_pair(ball.collider, track.cup) == Some(true) {
                self.sparkle = 0.58;
                self.cup.speed = 135.;
                fx.play("chime");
                world.remove_body(ball.body);
                return false;
            }
            let body = &world.bodies[ball.body];
            if !body.is_sleeping() {
                for (i, sensor) in track.instruments.iter().enumerate() {
                    if !m.strikes[i]
                        && world.intersection_pair(ball.collider, *sensor) == Some(true)
                    {
                        m.strikes[i] = true;
                        if i == 0 {
                            self.spin = (body.linvel().length() * 1.6).clamp(100., 530.);
                        } else {
                            notes[i - 1] = true;
                        }
                    }
                }
                for (other, impulse) in ball.contacts(world) {
                    if impulse > 85. {
                        let click = world.colliders[other].parent().is_some();
                        fx.play(if click { "click" } else { "knock" });
                        break;
                    }
                }
            }
            true
        });
        for (i, struck) in notes.into_iter().enumerate() {
            if struck {
                self.ring(i, 1., fx);
            }
        }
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
            self.toggle_gate();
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
        self.roll(dt, fx);
    }
    fn moving(&self) -> bool {
        self.spin != 0.
            || self.feed + self.sparkle > 0.
            || self.gate_moving()
            || self.button.moving()
            || self.cup.moving()
            || self.bells.iter().chain(&self.clappers).any(Spring::moving)
            || self.balls.iter().any(|b| !self.resting(b))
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
        s.put(
            "gate",
            at(PIVOT.x, PIVOT.y, 31.) * spin(self.track.gate.degrees(&self.track.world)),
        );
        s.marble(if self.open { 2 } else { 0 }, PIVOT, 46., 19.);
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
        for m in &self.balls {
            let p = self.center(m);
            let rotation = self.track.world.bodies[m.ball.body]
                .rotation()
                .angle()
                .to_degrees();
            s.marble(m.ball.color, p, 76., RADIUS);
            s.put(
                "star",
                at(p.x, p.y, 93.) * spin(rotation) * at(8., 0., 0.) * yaw(25.) * scale(0.21),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_marble_rings_the_bells_and_lands_in_the_cup() {
        for fps in [30, 60, 90, 120, 144] {
            let mut m = Marbles::default();
            let mut fx = Sounds::default();
            for frame in 0..fps * 15 {
                if frame < fps * 6 && frame % fps == 0 {
                    m.launch(&mut fx);
                    m.button.target = 0.;
                }
                if frame == fps * 6 {
                    m.toggle_gate();
                }
                m.step(1. / fps as f32, &mut fx);
            }
            let count = |name| fx.cues.iter().filter(|c| c.0 == name).count();
            assert_eq!(
                ["pop", "low", "mid", "high", "chime"].map(count),
                [6; 5],
                "{fps}Hz"
            );
            assert!(m.balls.is_empty() && !m.moving());
            assert_eq!(m.track.world.bodies.len(), 2);
        }
    }

    #[test]
    fn cycling_the_gate_cannot_eject_or_trap_marbles() {
        for period in [7, 15, 26, 39, 57, 90] {
            let mut m = Marbles::default();
            let mut fx = Sounds::default();
            for frame in 0..60 * 20 {
                if frame < 60 * 9 {
                    if frame % 9 == 0 {
                        m.launch(&mut fx);
                        m.button.target = 0.;
                    }
                    if frame % period == 0 {
                        m.toggle_gate();
                    }
                } else if !m.open {
                    m.toggle_gate();
                }
                m.step(if frame % 17 == 0 { 0.08 } else { 1. / 60. }, &mut fx);
                for marble in &m.balls {
                    let p = m.center(marble);
                    assert!(
                        (18. ..382.).contains(&p.x) && (96. ..620.).contains(&p.y),
                        "{period} / {frame} at {p}"
                    );
                }
            }
            let count = |name| fx.cues.iter().filter(|c| c.0 == name).count();
            assert_eq!(
                count("pop"),
                count("chime"),
                "period {period}: {:?}",
                m.balls.iter().map(|b| m.center(b)).collect::<Vec<_>>()
            );
            assert!(!m.moving());
        }
    }
}
