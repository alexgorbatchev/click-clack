use crate::{
    mechanisms::*,
    physics::{self, Ball, Hinge, rail},
    scene::*,
};
use glam::{Vec2, vec2};
use rapier2d::prelude::*;

const FEED: Vec2 = vec2(63., 143.);
const PIVOT: Vec2 = vec2(291., 156.);
const THROW: f32 = -86.;
const RADIUS: f32 = 18.;
const WHEEL: Vec2 = vec2(198., 278.);
const WHEEL_SCALE: f32 = 0.70;
const BELL_X: [f32; 3] = [126., 202., 278.];
pub const NOTES: [&str; 3] = ["low", "mid", "high"];
const GRAVITY: f32 = 1120.;

#[derive(Default)]
pub(crate) struct Marbles {
    open: bool,
    pub button: Spring,
    pub cup: Spring,
    glow: [f32; 3],
    pub balls: Vec<Marble>,
    track: Track,
    pub next: usize,
    pub sparkle: f32,
    pub feed: f32,
    bell: Option<usize>,
    hand: Option<f32>,
}

pub(crate) struct Marble {
    pub ball: Ball,
    strikes: [bool; 3],
}

struct Track {
    world: Box<PhysicsWorld>,
    gate: Hinge,
    wheel: RigidBodyHandle,
    bells: [Hinge; 3],
    cup: ColliderHandle,
}

// The axle has a little vertical play. The paddles lift clear of the
// marble even when the next arm points straight at the sloping track.
fn pinwheel(world: &mut PhysicsWorld) -> RigidBodyHandle {
    let s = WHEEL_SCALE;
    let arms = (0..4)
        .map(|i| {
            (
                Pose::rotation((45. * i as f32).to_radians()),
                SharedShape::capsule_y(54.5 * s, 12. * s),
            )
        })
        .collect();
    let mount = world.insert_body(RigidBodyBuilder::fixed().translation(WHEEL));
    let (wheel, _) = world.insert(
        RigidBodyBuilder::dynamic()
            .translation(WHEEL)
            .gravity_scale(0.)
            .angular_damping(3.5)
            .sleeping(true),
        ColliderBuilder::compound(arms).mass(0.035).friction(0.45),
    );
    world.insert_impulse_joint(
        mount,
        wheel,
        GenericJointBuilder::new(JointAxesMask::LIN_X)
            .limits(JointAxis::LinY, [-8., 0.])
            .motor_position(JointAxis::LinY, 0., 1350., 60.),
    );
    world.bodies[wheel].activation_mut().time_until_sleep = 0.25;
    wheel
}

fn bell_pin(i: usize) -> Vec2 {
    vec2(BELL_X[i], 415. + 18. * i as f32)
}

// The lower rail falls 19 units between notes, the brackets only 18.
fn clapper_length(i: usize) -> f32 {
    38. + i as f32
}

fn bell(world: &mut PhysicsWorld, i: usize) -> Hinge {
    let shape = ColliderBuilder::compound(vec![
        (Pose::translation(0., 22.), SharedShape::ball(15.)),
        (
            Pose::translation(0., 29.75),
            SharedShape::capsule_x(18., 3.),
        ),
        (
            Pose::translation(0., clapper_length(i)),
            SharedShape::ball(7.3),
        ),
    ]);
    let stop = 64_f32.to_radians();
    let bell = Hinge::new(
        world,
        bell_pin(i),
        RigidBodyBuilder::dynamic()
            .gravity_scale(0.)
            .ccd_enabled(true),
        shape.mass(0.014).friction(0.1),
        RevoluteJointBuilder::new()
            .limits([-stop, stop])
            .motor_position(0., 950., 42.),
    );
    world.bodies[bell.body].activation_mut().angular_threshold = 0.06;
    bell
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
            // Sample the rounded centreline of the moulded guide, including
            // the bow between its control points. The tube radius is ten.
            let wire = [
                (-7., -56.),
                (0., -39.),
                (1.5, -29.),
                (2., -20.5),
                (1.5, -4.),
                (0., 15.),
                (-0.5, 33.),
                (-1.35, 37.35),
                (-3., 42.),
                (-6., 47.3),
                (-10., 52.),
                (-15.5, 57.6),
                (-20., 62.),
            ]
            .map(|(dx, dy)| vec2(x + side * dx, y + dy));
            for edge in wire.windows(2) {
                world.insert_collider(rail(edge[0], edge[1], 10.).friction(0.1), None);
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
        let wheel = pinwheel(&mut world);
        let bells = std::array::from_fn(|i| bell(&mut world, i));
        let cup = world.insert_collider(
            ColliderBuilder::cuboid(46., 12.)
                .translation(vec2(330., 612.))
                .sensor(true),
            None,
        );
        Self {
            world,
            gate,
            wheel,
            bells,
            cup,
        }
    }
}

impl Marbles {
    fn ring(&mut self, index: usize, direction: f32, fx: &mut Sounds) {
        let body = self.track.bells[index].body;
        self.track.world.bodies[body].set_angvel(-15. * direction, true);
        self.glow[index] = 1.;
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
            strikes: [false; 3],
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

    fn moving_parts(&self) -> bool {
        let t = &self.track;
        t.gate.moving(&t.world)
            || !t.world.bodies[t.wheel].is_sleeping()
            || t.bells.iter().any(|b| b.moving(&t.world))
    }

    fn spin_wheel(&mut self, speed: f32) {
        self.track.world.bodies[self.track.wheel].set_angvel(speed.to_radians(), true);
    }

    pub fn wheel(&self) -> &RigidBody {
        &self.track.world.bodies[self.track.wheel]
    }

    fn roll(&mut self, dt: f32, fx: &mut Sounds) {
        if dt <= 0. || (self.balls.is_empty() && !self.moving_parts()) {
            return;
        }
        let track = &mut self.track;
        let world = &mut track.world;
        world.integration_parameters.dt = dt;
        world.step();
        let bells = track.bells.map(|bell| bell.collider(world));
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
                let mut impact = None;
                for (other, impulse) in ball.contacts(world) {
                    if let Some(i) = bells.iter().position(|&h| h == other) {
                        if !m.strikes[i] && impulse > 0. {
                            m.strikes[i] = true;
                            self.glow[i] = 1.;
                            fx.play(NOTES[i]);
                        }
                    } else if impulse > 85. {
                        let click = world.colliders[other].parent().is_some();
                        impact = Some(if click { "click" } else { "knock" });
                    }
                }
                if let Some(cue) = impact {
                    fx.play(cue);
                }
            }
            true
        });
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
        } else if y < 260. && x > 160. && p.distance(self.wheel().translation()) > 50. {
            self.toggle_gate();
            fx.play("click");
        } else if y > 404. && y < 495. + (x - 126.) * 0.24 && x > 85. && x < 322. {
            let i = ((x - 126.) / 76.).round().clamp(0., 2.) as usize;
            self.bell = Some(i);
            self.ring(i, 1., fx);
        } else {
            self.hand = Some(x);
            self.spin_wheel(430.);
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
            if dx.abs() > 1. {
                self.spin_wheel(325f32.copysign(dx));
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
        for glow in &mut self.glow {
            fade(glow, dt * 2.8);
        }
        self.roll(dt, fx);
    }
    fn moving(&self) -> bool {
        self.feed + self.sparkle > 0.
            || self.moving_parts()
            || self.button.moving()
            || self.cup.moving()
            || self.glow != [0.; 3]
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
        let axle = self.wheel().translation();
        s.put(
            "paddle",
            at(axle.x, axle.y, 33.)
                * spin(self.wheel().rotation().angle().to_degrees())
                * scale(WHEEL_SCALE),
        );
        s.put("pivot", at(axle.x, axle.y, 63.) * scale(0.56));
        s.put(
            "gate",
            at(PIVOT.x, PIVOT.y, 31.) * spin(self.track.gate.degrees(&self.track.world)),
        );
        s.marble(if self.open { 2 } else { 0 }, PIVOT, 46., 19.);
        for (i, name) in BELLS.iter().enumerate() {
            let Vec2 { x, y } = bell_pin(i);
            let strength = self.glow[i];
            if strength > 0.02 {
                s.glow(GOLD, x, y + 28., 32., 60., 0.7 * strength);
            }
            let angle = spin(self.track.bells[i].degrees(&self.track.world));
            s.put(
                "clapper",
                at(x, y, 32.) * angle * size(1., clapper_length(i) / 42., 1.),
            );
            s.put(name, at(x, y, 44.) * angle * size(1., 0.85, 1.));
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
    fn the_yellow_guides_and_each_instrument_are_solid() {
        let track = Track::default();
        for p in [
            vec2(365., 277.),
            vec2(35., 435.),
            vec2(198., 317.),
            vec2(126., 454.),
            vec2(202., 473.),
            vec2(278., 492.),
        ] {
            assert!(
                track
                    .world
                    .colliders
                    .iter()
                    .any(|(_, c)| { !c.is_sensor() && c.shape().contains_point(c.position(), p) }),
                "marble can pass through the surface at {p}"
            );
        }
    }

    #[test]
    fn every_marble_rings_the_bells_and_lands_in_the_cup() {
        for fps in [30, 60, 90, 120, 144] {
            let mut m = Marbles::default();
            let mut fx = Sounds::default();
            let base = m.track.world.bodies.len();
            let mut touched = std::collections::HashSet::new();
            for frame in 0..fps * 15 {
                if frame < fps * 6 && frame % fps == 0 {
                    m.launch(&mut fx);
                    m.button.target = 0.;
                }
                if frame == fps * 6 {
                    m.toggle_gate();
                }
                m.step(1. / fps as f32, &mut fx);
                let t = &m.track;
                for marble in &m.balls {
                    let p = m.center(marble);
                    for (h, c) in t.world.colliders.iter() {
                        if h == marble.ball.collider || c.is_sensor() {
                            continue;
                        }
                        let overlap = RADIUS - c.shape().distance_to_point(c.position(), p, true);
                        if c.parent() == Some(t.wheel) && overlap > -0.5 {
                            touched.insert(marble.ball.body);
                        }
                        assert!(
                            overlap < 1.,
                            "{fps}Hz {frame}: {overlap} units inside {h:?} at {p}"
                        );
                    }
                }
            }
            assert_eq!(touched.len(), 6, "{fps}Hz");
            let count = |name| fx.cues.iter().filter(|c| c.0 == name).count();
            assert_eq!(
                ["pop", "low", "mid", "high", "chime"].map(count),
                [6; 5],
                "{fps}Hz"
            );
            assert!(m.balls.is_empty() && !m.moving());
            assert_eq!(m.track.world.bodies.len(), base);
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
