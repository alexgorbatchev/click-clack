//! Wrecking Yard. The winch and blocks share one play plane in front of the skyline.
use crate::{
    mechanisms::*,
    physics::{self, Hinge, rail},
    scene::*,
};
use glam::{Vec2, vec2};
use rapier2d::prelude::*;
use std::f32::consts::{PI, TAU};

const PIN: Vec2 = vec2(200., 147.);
const REACH: f32 = 240.;
const RADIUS: f32 = 45.;
const LIMIT: f32 = 34.2;
const FLOOR: f32 = 533.;
const SIDE: f32 = 54.;
const KEY_Y: f32 = 609.;
const KEYS: [f32; 3] = [79., 200., 321.];
const BLOCKS: [&str; 4] = ["yd_block0", "yd_block1", "yd_block2", "yd_block3"];

struct Block {
    body: RigidBodyHandle,
    mesh: &'static str,
}

struct Rig {
    world: Box<PhysicsWorld>,
    arm: Hinge,
    blocks: Vec<Block>,
}

impl Rig {
    fn new(plan: usize) -> Self {
        let mut world = physics::board(980.);
        // Stiff contacts keep the lowest blocks flush with the floor when
        // the ball drives a column down onto them.
        world
            .integration_parameters
            .contact_softness
            .natural_frequency = 600.;
        world
            .integration_parameters
            .static_contact_softness
            .natural_frequency = 900.;
        world.integration_parameters.normalized_allowed_linear_error = 0.001;
        world.integration_parameters.normalized_prediction_distance = 0.06;
        world.integration_parameters.num_solver_iterations = 8;
        for (a, b) in [
            (vec2(6., FLOOR + 10.), vec2(394., FLOOR + 10.)),
            (vec2(6., 167.), vec2(394., 167.)),
            (vec2(6., 167.), vec2(6., FLOOR + 10.)),
            (vec2(394., 167.), vec2(394., FLOOR + 10.)),
        ] {
            world.insert_collider(rail(a, b, 10.).friction(0.6), None);
        }
        let stop = LIMIT.to_radians();
        let arm = Hinge::new(
            &mut world,
            PIN,
            RigidBodyBuilder::dynamic()
                .rotation(stop)
                .angular_damping(0.5)
                .ccd_enabled(true)
                .soft_ccd_prediction(11.),
            ColliderBuilder::ball(RADIUS)
                .translation(vec2(0., REACH))
                .mass(8.)
                .restitution(0.4)
                .friction(0.32),
            RevoluteJointBuilder::new()
                .limits([-stop, stop])
                .motor_position(stop, 180., 26.)
                .motor_max_force(8_000_000.),
        );
        // The weight carries the mass. The chain still deflects thrown blocks.
        world.insert_collider(
            rail(vec2(0., 48.), vec2(0., 195.), 8.).density(0.),
            Some(arm.body),
        );
        // No stepping until the first gesture. Begin with every block awake
        // so a hit travels through the whole stack in the same step.
        let mut blocks = Vec::with_capacity(12);
        let rows: &[usize] = match plan {
            0 => &[3, 2, 1, 1, 1],
            1 => &[2, 2, 2, 2, 2, 1],
            _ => &[3, 2, 2, 2, 1],
        };
        for (level, &count) in rows.iter().enumerate() {
            for col in 0..count {
                let pos = vec2(
                    217. + (col as f32 - (count - 1) as f32 * 0.5) * (SIDE + 2.),
                    FLOOR - SIDE * (level as f32 + 0.5),
                );
                let half = SIDE * 0.5 - 6.;
                let (body, _) = world.insert(
                    RigidBodyBuilder::dynamic()
                        .translation(pos)
                        .ccd_enabled(true)
                        .soft_ccd_prediction(11.),
                    ColliderBuilder::round_cuboid(half, half, 6.)
                        .mass(1.)
                        .friction(0.26)
                        .restitution(0.72),
                );
                let mesh = BLOCKS[(col + 3 - level % 4 + plan) % 4];
                blocks.push(Block { body, mesh });
            }
        }
        Self { world, arm, blocks }
    }

    fn ball(&self) -> Vec2 {
        self.world.colliders[self.arm.collider(&self.world)].translation()
    }

    fn hit(&self, point: Vec2) -> Option<RigidBodyHandle> {
        self.blocks
            .iter()
            .map(|b| b.body)
            .filter_map(|body| {
                let collider = &self.world.colliders[self.world.bodies[body].colliders()[0]];
                let d = collider
                    .shape()
                    .distance_to_point(collider.position(), point, true);
                (d < 9.).then_some((body, d))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(body, _)| body)
    }

    fn launch(&mut self) {
        let angle = self.arm.degrees(&self.world);
        let tangent = Vec2::from_angle(angle.to_radians());
        self.arm.free(&mut self.world);
        let arm = &mut self.world.bodies[self.arm.body];
        // Launch tangent to the arc. Bound the speed even under repeated taps.
        let speed = if angle < 0. { -805. } else { 805. };
        arm.set_linvel(tangent * speed, true);
        arm.set_angvel(-speed / REACH, true);
    }
}

#[derive(Clone, Copy)]
enum Grip {
    Cable,
    Block(RigidBodyHandle, Vec2),
}

pub(crate) struct Yard {
    rig: Rig,
    grip: Option<Grip>,
    plan: usize,
    reset: f32,
    idle: f32,
    rewind: f32,
    keys: [f32; 3],
    beacon: f32,
    impact: Vec2,
    burst: f32,
    knock: f32,
}

impl Default for Yard {
    fn default() -> Self {
        Self {
            rig: Rig::new(0),
            grip: None,
            plan: 0,
            reset: 0.,
            idle: 0.,
            rewind: 0.,
            keys: [0.; 3],
            beacon: 0.,
            impact: Vec2::ZERO,
            burst: 0.,
            knock: 0.,
        }
    }
}

const REBUILD_AFTER: f32 = 3.5;
const RESET: f32 = 0.38;
const GROW: f32 = 0.23;
const BURST: f32 = 0.5;

impl Yard {
    fn strike(&mut self, fx: &mut Sounds) {
        self.keys[0] = 0.23;
        self.beacon = 0.8;
        self.idle = REBUILD_AFTER;
        self.rewind = 0.38;
        self.rig.launch();
        fx.play("whirr");
    }

    fn rebuild(&mut self, fx: &mut Sounds) {
        self.idle = 0.;
        self.rewind = 0.;
        self.reset = RESET;
        self.burst = 0.;
        self.keys[2] = 0.24;
        fx.play("ratchet");
    }

    fn next_stack(&mut self) {
        self.plan = (self.plan + 1) % 3;
        self.rig = Rig::new(self.plan);
    }

    fn simulate(&mut self, dt: f32, fx: &mut Sounds) {
        let world = &mut self.rig.world;
        if self.rewind > 0. {
            fade(&mut self.rewind, dt);
            if self.rewind == 0. {
                self.rig.arm.drive(world, LIMIT, 5100., 1100.);
            }
        }
        if let Some(Grip::Block(handle, target)) = self.grip {
            let body = &mut world.bodies[handle];
            // A capped spring keeps a grabbed block in the solver, even when a
            // finger jumps across the screen faster than it can move.
            let speed = ((target - body.translation()) * 19.).clamp_length_max(850.);
            let impulse = (speed - body.linvel()) * (40. * dt) - world.gravity * dt;
            body.apply_impulse(impulse.clamp_length_max(11_000. * dt), true);
        }
        world.integration_parameters.dt = dt;
        world.step();
        self.collisions(fx);
    }

    fn collisions(&mut self, fx: &mut Sounds) {
        let rig = &self.rig;
        let ball = rig.arm.collider(&rig.world);
        for pair in rig.world.contact_pairs() {
            if !pair.has_any_active_contact() {
                continue;
            }
            let impulse = pair.total_impulse_magnitude();
            if impulse <= 125. {
                continue;
            }
            // A motor can exert a large sustained force on a stationary pile.
            // Sound and stars need motion as well as contact.
            let moving = [pair.collider1, pair.collider2].into_iter().any(|h| {
                rig.world.colliders[h].parent().is_some_and(|body| {
                    rig.world.bodies[body].linvel().length_squared() > 55. * 55.
                })
            });
            if !moving {
                continue;
            }
            if (pair.collider1 == ball || pair.collider2 == ball)
                && impulse > 180.
                && self.burst < 0.21
            {
                let other = if pair.collider1 == ball {
                    pair.collider2
                } else {
                    pair.collider1
                };
                let center = rig.ball();
                self.impact = center
                    + (rig.world.colliders[other].translation() - center).normalize_or_zero()
                        * RADIUS;
                self.burst = BURST;
                self.beacon = 0.7;
                self.knock = 0.12;
                fx.play("boom");
            } else if self.knock == 0. {
                self.knock = 0.12;
                fx.play("knock");
            }
        }
    }
}

impl Toy for Yard {
    fn press(&mut self, p: Vec2, fx: &mut Sounds) {
        self.grip = None;
        if p.y > 551. && p.x > 260. {
            self.rebuild(fx);
            return;
        }
        if (p.y > 551. && p.x > 139.)
            || (p.x < 142. && p.y < 176.)
            || p.distance(vec2(291., 28.)) < 41.
        {
            self.keys[1] = 0.24;
            self.beacon = 0.8;
            fx.play("horn");
            return;
        }
        // A child needn't wait for the growing stack to finish appearing.
        if self.reset > GROW {
            self.next_stack();
        }
        self.reset = 0.;
        if p.y > 551. {
            self.strike(fx);
        } else if let Some(handle) = self.rig.hit(p) {
            let body = &self.rig.world.bodies[handle];
            self.grip = Some(Grip::Block(handle, body.translation()));
            fx.play("tap");
        } else {
            self.grip = Some(Grip::Cable);
            self.keys[0] = 0.23;
            fx.play("click");
        }
    }

    fn drag(&mut self, hand: Touch, _: &mut Sounds) {
        if self.grip.is_some() {
            self.idle = REBUILD_AFTER;
        }
        match self.grip {
            Some(Grip::Block(handle, _)) => {
                let target = hand.point.clamp(vec2(43., 204.), vec2(357., FLOOR - 27.));
                self.grip = Some(Grip::Block(handle, target));
            }
            Some(Grip::Cable) => {
                self.rewind = 0.;
                let offset = hand.point - PIN;
                let angle = (-offset.x)
                    .atan2(offset.y.max(1.))
                    .to_degrees()
                    .clamp(-LIMIT, LIMIT);
                self.rig.arm.drive(&mut self.rig.world, angle, 440., 40.);
            }
            None => {}
        }
    }

    fn release(&mut self, hand: Touch, cancel: bool, fx: &mut Sounds) {
        let Some(grip) = self.grip.take() else {
            return;
        };
        if hand.moved {
            if matches!(grip, Grip::Cable) {
                self.rig.arm.free(&mut self.rig.world);
                self.rewind = 1.;
            }
            self.idle = REBUILD_AFTER;
        } else if !cancel {
            match grip {
                Grip::Cable => self.strike(fx),
                Grip::Block(handle, _) => {
                    let body = &mut self.rig.world.bodies[handle];
                    let side = (200. - body.translation().x).signum();
                    body.apply_impulse(vec2(180. * side, -540.), true);
                    body.apply_torque_impulse(2200. * side, true);
                    self.idle = REBUILD_AFTER;
                    fx.play("boing");
                }
            }
        }
    }

    fn advance(&mut self, dt: f32, fx: &mut Sounds) {
        for t in &mut self.keys {
            fade(t, dt);
        }
        fade(&mut self.beacon, dt);
        fade(&mut self.burst, dt);
        fade(&mut self.knock, dt);
        if self.reset > 0. {
            let previous = self.reset;
            fade(&mut self.reset, dt);
            if previous > GROW && self.reset <= GROW {
                self.next_stack();
                fx.play("pop");
            }
            return;
        }
        if dt == 0. || self.idle == 0. {
            return;
        }
        if self.grip.is_none() {
            fade(&mut self.idle, dt);
            if self.idle == 0. {
                self.rebuild(fx);
                return;
            }
        }
        // During a swing or throw the fast bodies can cross a whole rounded
        // corner in 1/120 s. Use smaller steps until the initial impacts pass.
        if self.idle > REBUILD_AFTER - 1.1 && dt > 1. / 240. {
            self.simulate(dt * 0.5, fx);
            self.simulate(dt * 0.5, fx);
        } else {
            self.simulate(dt, fx);
        }
    }

    fn moving(&self) -> bool {
        self.idle > 0. || self.reset > 0. || self.beacon > 0. || self.keys.iter().any(|t| *t > 0.)
    }

    fn draw(&self, s: &mut Scene) {
        s.rounded_window([0., 0., 400., 676.], 34., |s| {
            s.put("yd_board", at(0., 0., 0.))
        });
        s.put("yd_crane", at(0., 0., 0.));
        let bounce = (self.beacon * PI * 3.75).sin().abs() * self.beacon;
        s.rounded_window([33., 52., 90., 84.], 10., |s| {
            s.friend(2, 78., 142. - bounce * 10., 23., 94.);
        });
        s.put("yd_hat", at(78., 69. - bounce * 10., 39.));
        s.glow(GOLD, 291., 28., 40., 50., 1.3 * bounce);
        let k = if self.reset > GROW {
            ease((self.reset - GROW) / (RESET - GROW))
        } else {
            ease(1. - self.reset / GROW)
        };
        let rig = &self.rig;
        let arm = &rig.world.bodies[rig.arm.body];
        let pin = arm.translation();
        let angle = rig.arm.degrees(&rig.world);
        let ball = pin.lerp(rig.ball(), k);
        s.put("yd_cable", at(pin.x, pin.y, 20.) * spin(angle) * scale(k));
        s.put("yd_ball", at(ball.x, ball.y, 34.) * spin(angle) * scale(k));
        for block in &rig.blocks {
            let body = &rig.world.bodies[block.body];
            let p = body.translation();
            if matches!(self.grip, Some(Grip::Block(h, _)) if h == block.body) {
                s.glow(GOLD, p.x, p.y, 0., 56., 0.7);
            }
            s.put(
                block.mesh,
                at(p.x, p.y, 27.) * spin(body.rotation().angle().to_degrees()) * scale(k),
            );
        }
        for (i, name) in ["yd_key0", "yd_key1", "yd_key2"].into_iter().enumerate() {
            let down = ease(self.keys[i] * 8.);
            s.put(
                name,
                at(KEYS[i], KEY_Y + 3. * down, 45. - 9. * down) * scale(1. - 0.08 * down),
            );
        }
        if self.burst > 0. {
            let t = 1. - self.burst / BURST;
            s.glow(
                GOLD,
                self.impact.x,
                self.impact.y,
                94.,
                85.,
                1. - ease(4. * t),
            );
            for i in 0..9 {
                let a = TAU * i as f32 / 9.;
                let r = 35. + (i % 3) as f32 * 27.;
                let p = self.impact
                    + Vec2::from_angle(a) * r * (1. - (1. - t).powi(3))
                    + vec2(0., 75. * t * t - 55. * t);
                s.tint(
                    "spark",
                    at(p.x, p.y, 100.)
                        * spin(a.to_degrees() + 180. * t)
                        * scale(1.5 * (1. - t * t)),
                    color(if i % 2 == 0 { GOLD } else { 0xfff1b4 }, 1.),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SWING: Vec2 = vec2(79., KEY_Y);
    const STACK: Vec2 = vec2(321., KEY_Y);

    fn tap(yard: &mut Yard, point: Vec2, fx: &mut Sounds) {
        yard.press(point, fx);
        yard.release(Touch::new(point), false, fx);
    }

    fn check_contacts(rig: &Rig) {
        assert!((rig.ball().distance(PIN) - REACH).abs() < 0.5);
        for b in &rig.blocks {
            let p = rig.world.bodies[b.body].translation();
            assert!(
                (41. ..=359.).contains(&p.x) && (202. ..=508.).contains(&p.y),
                "{p}"
            );
        }
        for pair in rig.world.contact_pairs() {
            if let Some((_, contact)) = pair.find_deepest_contact() {
                assert!(contact.dist >= -2., "overlap of {}", -contact.dist);
            }
        }
    }

    #[test]
    fn every_tower_tumbles_on_one_tap_and_rebuilds_without_more_input() {
        let mut yard = Yard::default();
        for fps in [120, 5] {
            for plan in 0..3 {
                assert_eq!(yard.plan, plan);
                let mut fx = Sounds::default();
                let rig = &yard.rig;
                let start: Vec<_> = rig
                    .blocks
                    .iter()
                    .map(|b| rig.world.bodies[b.body].translation())
                    .collect();
                let point = [SWING, rig.ball(), vec2(315., 236.)][plan];
                tap(&mut yard, point, &mut fx);
                assert!(!fx.cues.contains(&("boom", true)));
                let mut displaced = 0;
                for _ in 0..2 * fps {
                    yard.step(1. / fps as f32, &mut fx);
                    let rig = &yard.rig;
                    check_contacts(rig);
                    displaced = displaced.max(
                        rig.blocks
                            .iter()
                            .zip(&start)
                            .filter(|(b, p)| {
                                rig.world.bodies[b.body].translation().distance(**p) > SIDE
                            })
                            .count(),
                    );
                }
                assert!(fx.cues.contains(&("boom", true)));
                assert!(
                    displaced >= 4,
                    "{displaced} blocks at {fps} Hz on tower {plan}"
                );
                yard.step(2., &mut fx);
                assert_eq!(yard.plan, (plan + 1) % 3);
                assert!(!yard.moving());
            }
        }
    }

    #[test]
    fn rapid_taps_work_even_during_each_half_of_a_rebuild() {
        let mut yard = Yard::default();
        let mut fx = Sounds::default();
        for (plan, delay) in [(1, 0.06), (2, 0.24)] {
            tap(&mut yard, STACK, &mut fx);
            yard.step(delay, &mut fx);
            fx.cues.clear();
            for _ in 0..10 {
                tap(&mut yard, SWING, &mut fx);
                for _ in 0..14 {
                    yard.step(1. / 120., &mut fx);
                    check_contacts(&yard.rig);
                }
            }
            assert_eq!(yard.plan, plan);
            assert!(fx.cues.contains(&("boom", true)));
        }
        yard.step(4., &mut fx);
        assert!(!yard.moving());
    }

    #[test]
    fn the_ball_can_be_steered_and_released_without_aiming() {
        let mut yard = Yard::default();
        let mut fx = Sounds::default();
        let mut hand = Touch::new(yard.rig.ball());
        yard.press(hand.point, &mut fx);
        yard.release(hand, true, &mut fx);
        yard.step(1., &mut fx);
        assert_eq!(yard.rig.ball(), hand.point);
        assert!(!yard.moving());
        yard.press(hand.point, &mut fx);
        assert!(hand.update(vec2(420., 336.)));
        yard.drag(hand, &mut fx);
        yard.step(1., &mut fx);
        // The tower stops a drag. Holding against the rubble must not
        // produce a stream of impacts once the blocks stop moving.
        assert!(yard.rig.ball().x > hand.start.x + SIDE);
        assert!(fx.cues.contains(&("boom", true)));
        yard.step(1., &mut fx);
        fx.cues.clear();
        yard.step(1., &mut fx);
        assert!(fx.cues.is_empty(), "{:?}", fx.cues);
        yard.release(hand, false, &mut fx);
        assert!(yard.grip.is_none());
        yard.step(2., &mut fx);
        assert!(yard.rig.ball().x < hand.start.x + 12.);
        yard.step(2., &mut fx);
        assert!(!yard.moving());
    }

    #[test]
    fn blocks_jump_on_tap_and_follow_a_drag_until_released() {
        for moved in [true, false] {
            let mut yard = Yard::default();
            let mut fx = Sounds::default();
            let mut hand = Touch::new(vec2(217., 290.));
            let top = yard.rig.hit(hand.point).unwrap();
            yard.press(hand.point, &mut fx);
            if moved {
                assert!(hand.update(vec2(334., 228.)));
                yard.drag(hand, &mut fx);
                yard.step(0.6, &mut fx);
                let p = yard.rig.world.bodies[top].translation();
                assert!(p.distance(hand.point) < 2., "{p}");
            }
            yard.release(hand, false, &mut fx);
            yard.step(0.16, &mut fx);
            let p = yard.rig.world.bodies[top].translation();
            if moved {
                assert!(p.y > hand.point.y + 5.);
            } else {
                assert!(p.y < hand.start.y - 40.);
                assert!(fx.cues.contains(&("boing", true)));
            }
            yard.step(4., &mut fx);
            assert!(!yard.moving());
        }
    }

    #[test]
    fn horn_driver_and_lamp_leave_the_stack_untouched() {
        let mut yard = Yard::default();
        let top = yard.rig.blocks.last().unwrap().body;
        let initial = yard.rig.world.bodies[top].translation();
        for p in [vec2(200., KEY_Y), vec2(78., 96.), vec2(290., 29.)] {
            let mut fx = Sounds::default();
            tap(&mut yard, p, &mut fx);
            assert!(yard.moving() && yard.beacon > 0.);
            assert_eq!(fx.cues, [("horn", true)]);
            yard.step(1., &mut fx);
            assert_eq!(yard.rig.world.bodies[top].translation(), initial);
            assert!(!yard.moving());
        }
    }
}
