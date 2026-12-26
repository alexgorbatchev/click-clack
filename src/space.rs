use crate::{
    marbles::NOTES,
    mechanisms::*,
    physics::{self, Ball},
    scene::*,
};
use glam::{Vec2, vec2};
use rapier2d::prelude::{ColliderBuilder, PhysicsWorld, Pose, RigidBodyBuilder, RigidBodyHandle};
use std::f32::consts::PI;

const WORLDS: [(f32, f32, f32, f32); 3] = [
    (112., 34., 0.3, 210.),
    (300., 38., 0.16, 330.),
    (296., 27., 0.42, 620.),
];
const HOME: [Vec2; 2] = [vec2(76., 84.), vec2(326., 196.)];
const RADIUS: f32 = 13.;
// A spinning saucer sweeps a 47-unit radius. Leave one ball diameter
// between it and the window rim, even when the claw waves it around.
const MARGIN: f32 = 47. + 2. * RADIUS + 4.;
const LIGHTS: [u32; 4] = [0xff5038, 0x48a8ff, 0x70f060, 0xffc840];

#[derive(Clone, Copy)]
pub struct Flight {
    pub center: Vec2,
    pub roll: f32,
    pub fold: f32,
    pub height: f32,
    pub drift: f32,
}
impl Flight {
    pub fn depth(self) -> f32 {
        clamp(self.height * 3. - 0.6)
    }
    pub fn leg(self, side: f32) -> (Vec2, f32) {
        (
            vec2(side * (26. - 12. * self.fold), 72. - 18. * self.fold),
            side * 58. * self.fold,
        )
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
    fn center(&self) -> Vec2 {
        (self.pos - vec2(0., 14. * bounce(self.hop)))
            .clamp(Vec2::splat(MARGIN), vec2(400., 414.) - MARGIN)
    }
    fn roll(&self) -> f32 {
        360. * ease(self.turn)
    }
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
    pub ball: Ball,
    pub left: f32,
    wait: f32,
}

struct Sky {
    ship: RigidBodyHandle,
    legs: [RigidBodyHandle; 2],
    saucers: [RigidBodyHandle; 2],
    planets: [RigidBodyHandle; 3],
    synced: bool,
}

fn oval(radii: Vec2) -> ColliderBuilder {
    let boundary: [Vec2; 24] =
        std::array::from_fn(|i| radii * Vec2::from_angle(i as f32 * PI / 12.));
    ColliderBuilder::convex_hull(&boundary).expect("solid oval")
}

impl Sky {
    fn new(world: &mut PhysicsWorld) -> Self {
        // Leave room for the controls beneath the window.
        for (p, w, h) in [
            (vec2(-47., 207.), 50., 250.),
            (vec2(447., 207.), 50., 250.),
            (vec2(200., -47.), 200., 50.),
            (vec2(200., 461.), 200., 50.),
        ] {
            world.insert_collider(
                ColliderBuilder::cuboid(w, h).translation(p).friction(0.),
                None,
            );
        }

        // The lathed hull and two fins turn together through the boost loop.
        let profile = [
            (-92., 2.),
            (-84., 11.),
            (-66., 24.),
            (-44., 35.),
            (-16., 42.),
            (14., 44.),
            (46., 41.),
            (76., 34.),
            (94., 28.),
        ];
        let hull = profile
            .map(|(y, x)| [vec2(x, y), vec2(-x, y)])
            .as_flattened()
            .to_vec();
        let (ship, _) = world.insert(
            RigidBodyBuilder::kinematic_position_based(),
            ColliderBuilder::convex_hull(&hull).expect("solid rocket hull"),
        );
        // Nose light, nozzle and the small centre fin extend beyond the lathe.
        for shape in [
            ColliderBuilder::ball(6.).translation(vec2(0., -94.)),
            ColliderBuilder::round_cuboid(24., 4., 2.5).translation(vec2(0., 101.)),
            ColliderBuilder::capsule_y(4., 6.).translation(vec2(0., 105.)),
        ] {
            world.insert_collider(shape, Some(ship));
        }
        let legs = [-1., 1.].map(|side| {
            let fin =
                [(30., 42.), (60., 82.), (60., 112.), (27., 96.)].map(|(x, y)| vec2(side * x, y));
            world.insert_collider(
                ColliderBuilder::convex_hull(&fin).expect("solid fin"),
                Some(ship),
            );
            let (leg, _) = world.insert(
                RigidBodyBuilder::kinematic_position_based(),
                physics::rail(Vec2::ZERO, vec2(side * 30., 42.), 4.5),
            );
            world.insert_collider(
                ColliderBuilder::capsule_x(8.5, 4.5).translation(vec2(side * 33., 46.)),
                Some(leg),
            );
            leg
        });
        let saucers = HOME.map(|p| {
            let (body, _) = world.insert(
                RigidBodyBuilder::kinematic_position_based().translation(p),
                oval(vec2(46., 15.6)).translation(vec2(0., 10.)),
            );
            world.insert_collider(
                ColliderBuilder::ball(21.).translation(vec2(0., -14.)),
                Some(body),
            );
            for side in [-1., 1.] {
                world.insert_collider(
                    physics::rail(vec2(7. * side, -31.), vec2(12.6 * side, -41.), 3.7),
                    Some(body),
                );
            }
            body
        });
        let planets = WORLDS.map(|(_, r, _, _)| {
            world
                .insert(
                    RigidBodyBuilder::kinematic_position_based(),
                    ColliderBuilder::ball(r),
                )
                .0
        });
        world.insert_collider(oval(vec2(68., 21.)), Some(planets[1]));
        Self {
            ship,
            legs,
            saucers,
            planets,
            synced: false,
        }
    }

    fn follow(
        &mut self,
        world: &mut PhysicsWorld,
        ship: Flight,
        saucers: &[Saucer; 2],
        planets: &[Spring; 3],
    ) {
        let mut guide = |handle, pos, degrees: f32, active| {
            let body = &mut world.bodies[handle];
            let pose = Pose::new(pos, degrees.to_radians());
            // Reappearing and wrapping at the edge must never sweep across the window.
            if !self.synced || !body.is_enabled() || body.translation().distance(pos) > 100. {
                body.set_position(pose, true);
            }
            body.set_enabled(active);
            body.set_next_kinematic_position(pose);
        };
        guide(self.ship, ship.center, ship.roll, true);
        let axis = Vec2::from_angle(ship.roll.to_radians());
        for (handle, side) in self.legs.into_iter().zip([-1., 1.]) {
            let (offset, angle) = ship.leg(side);
            guide(
                handle,
                ship.center + axis.rotate(offset),
                ship.roll + angle,
                true,
            );
        }
        for (body, ufo) in self.saucers.into_iter().zip(saucers) {
            guide(body, ufo.center(), ufo.roll(), true);
        }
        for (i, body) in self.planets.into_iter().enumerate() {
            guide(
                body,
                ship.planet(i),
                16. * planets[i].value,
                ship.depth() > 0.5,
            );
        }
        self.synced = true;
    }
}

pub struct Burst {
    pub pos: Vec2,
    pub age: f32,
    pub color: usize,
}

pub struct Space {
    pub world: Box<PhysicsWorld>,
    sky: Sky,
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
        let mut world = physics::board(620.);
        Self {
            sky: Sky::new(&mut world),
            world,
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
            let pos = ball.ball.center(&self.world);
            if pos.distance(p) > 30. {
                continue;
            }
            let vx = (pos.x - p.x) * 6. + self.random.unit() * 120. - 60.;
            self.world.bodies[ball.ball.body].set_linvel(vec2(vx, -330.), true);
            self.sing(fx);
            return true;
        }
        for saucer in &mut self.saucers {
            if saucer.center().distance(p) > 48. {
                continue;
            }
            saucer.poke(fx);
            let pos = saucer.center() + vec2(0., 39.);
            let vx = self.random.unit() * 160. - 80.;
            self.drop(ship, pos, vec2(vx, 60.));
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
    pub fn drop(&mut self, ship: Flight, pos: Vec2, velocity: Vec2) {
        let world = &mut *self.world;
        if !self.sky.synced {
            // The sky keeps moving while the empty physics world is asleep.
            self.sky.follow(world, ship, &self.saucers, &self.worlds);
            world
                .bodies
                .propagate_modified_body_positions_to_colliders(&mut world.colliders);
        }
        let Some(pos) = physics::free_spot(world, pos, RADIUS, 8, |p| {
            (16. ..=384.).contains(&p.x) && (16. ..=398.).contains(&p.y)
        }) else {
            return;
        };
        if self.balls.len() >= 12 {
            let old = self.balls.remove(0);
            world.remove_body(old.ball.body);
        }
        self.balls.push(Glow {
            ball: Ball::new(world, self.hue, pos, velocity, RADIUS, 0.86),
            left: 14.,
            wait: 0.,
        });
        self.hue = (self.hue + 1) % 4;
    }
    pub fn spill(&mut self, ship: Flight, fx: &mut Sounds) {
        let axis = Vec2::from_angle(ship.roll.to_radians());
        for side in [-1., 1.] {
            let speed = 170. + 80. * self.random.unit();
            self.drop(
                ship,
                ship.center + axis * (side * 66.),
                axis.rotate(vec2(side * speed, -120.)),
            );
        }
        let vx = self.random.unit() * 120. - 60.;
        self.drop(
            ship,
            ship.center - axis.perp() * 115.,
            axis.rotate(vec2(vx, -210.)),
        );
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
            let direction = Vec2::from_angle(angle);
            // Retract before the claw itself goes past the passenger.
            let available = if direction.x > 0. {
                400. - MARGIN - pivot.x
            } else {
                pivot.x - MARGIN
            };
            self.length = self
                .length
                .min((available / direction.x.abs().max(0.001) - 26.).max(0.));
            let delta = pivot + (self.length + 26.) * direction - ufo.pos;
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
            let sweep = 13. * (1. - (self.roam * (0.7 + shift)).cos());
            ufo.pos = HOME[i]
                + ufo.away
                + vec2(
                    if i == 0 { sweep } else { -sweep },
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
                let v = ball.ball.center(&self.world) - burst.pos;
                let d = v.length().max(20.);
                if d <= 130. {
                    self.world.bodies[ball.ball.body].apply_impulse(v / d * 260., true);
                }
            }
        }
        self.bursts.retain(|b| b.age <= 1.3);
        self.collide(dt, ship, fx);
    }

    fn collide(&mut self, dt: f32, ship: Flight, fx: &mut Sounds) {
        if self.balls.is_empty() || dt <= 0. {
            self.sky.synced = false;
            return;
        }
        let world = &mut self.world;
        self.sky.follow(world, ship, &self.saucers, &self.worlds);
        world.gravity.y = 620. * (1. - ship.depth());
        world.integration_parameters.dt = dt;
        world.step();
        self.balls.retain_mut(|glow| {
            glow.left -= dt;
            let ball = &glow.ball;
            if glow.left <= 0. {
                world.remove_body(ball.body);
                return false;
            }
            let body = &mut world.bodies[ball.body];
            if body.linvel().length_squared() > 520. * 520. {
                body.set_linvel(body.linvel().clamp_length_max(520.), true);
            }
            fade(&mut glow.wait, dt);
            if glow.wait == 0. {
                for (other, impulse) in ball.contacts(world) {
                    if impulse < 70. {
                        continue;
                    }
                    if let Some(parent) = world.colliders[other].parent() {
                        if let Some(i) = self.sky.saucers.iter().position(|&h| h == parent) {
                            self.saucers[i].poke(fx);
                        } else if let Some(i) = self.sky.planets.iter().position(|&h| h == parent) {
                            wobble(&mut self.worlds[i], fx);
                        } else if world.bodies[parent].is_dynamic()
                            && parent.into_raw_parts().0 < ball.body.into_raw_parts().0
                        {
                            continue; // One tap per pair.
                        }
                    }
                    fx.play("tap");
                    glow.wait = 0.25;
                    break;
                }
            }
            true
        });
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
            let model = at(p.x, p.y, -210.) * size(1., 1., 0.6) * spin(16. * swell);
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
            }
            for i in (0..18).step_by(2) {
                let ring = if i % 3 == 0 { 0.55 } else { 1. };
                let p = b.pos
                    + Vec2::from_angle(PI * i as f32 / 9.) * (78. * out * ring)
                    + vec2(0., 34. * t * t);
                s.tint(
                    "star",
                    at(p.x, p.y, -82.) * scale((11. - 5. * t) / 50.),
                    color(0xffffff, fade),
                );
            }
        }
        for (i, ufo) in self.saucers.iter().enumerate() {
            let p = ufo.center();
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
                at(p.x, p.y, -32.) * spin(ufo.roll()),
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
            let r = RADIUS * clamp(b.left * 2.);
            let p = b.ball.center(&self.world);
            s.glow(LIGHTS[b.ball.color], p.x, p.y, 110., 2.6 * r, 0.75);
            s.marble(b.ball.color, p, 127., r);
        }
        for &(p, left) in &self.twinkles {
            let diameter = 30. * (PI * left).sin().max(0.);
            s.glow(0xffa02c, p.x, p.y, 144., diameter, 0.6 * left);
            s.put("star", at(p.x, p.y, 147.) * scale(diameter / 50.));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rocket::Rocket;

    #[test]
    fn the_rocket_light_engine_and_folding_feet_are_solid() {
        for fold in [0., 0.5, 1.] {
            let mut space = Space::default();
            let ship = Flight {
                fold,
                ..Rocket::default().flight()
            };
            space
                .sky
                .follow(&mut space.world, ship, &space.saucers, &space.worlds);
            space
                .world
                .bodies
                .propagate_modified_body_positions_to_colliders(&mut space.world.colliders);
            let solid = |offset| {
                let p = ship.center + offset;
                space
                    .world
                    .colliders
                    .iter()
                    .any(|(_, c)| c.shape().contains_point(c.position(), p))
            };
            for offset in [vec2(0., -98.), vec2(22., 104.), vec2(0., 112.)] {
                assert!(solid(offset), "passing through hull at {offset}");
            }
            for side in [-1., 1.] {
                let (pin, degrees) = ship.leg(side);
                let foot =
                    pin + Vec2::from_angle(degrees.to_radians()).rotate(vec2(41. * side, 46.));
                assert!(solid(foot), "unprotected foot at {foot}");
                assert_eq!(solid(vec2(side * 67., 118.)), fold == 0.);
            }
        }
    }

    #[test]
    fn climbing_activates_planet_contacts_and_removes_gravity() {
        for height in [0., 1.] {
            let mut space = Space::default();
            let mut fx = Sounds::default();
            let ship = Flight {
                height,
                ..Rocket::default().flight()
            };
            space.drop(ship, vec2(185., 110.), vec2(-230., 0.));
            for _ in 0..24 {
                space.advance(1. / 120., ship, &mut fx);
            }
            let v = space.world.bodies[space.balls[0].ball.body].linvel();
            if height == 0. {
                assert!(v.x < 0. && v.y > 100.);
                assert!(!space.worlds[0].moving());
            } else {
                assert!(v.x > 0. && v.y.abs() < 1.);
                assert!(space.worlds[0].moving());
            }
        }
    }

    #[test]
    fn a_second_release_clears_the_first_balls() {
        let mut rocket = Rocket::default();
        let mut fx = Sounds::default();
        for _ in 0..4 {
            rocket.space.spill(rocket.flight(), &mut fx);
            rocket.step(0.05, &mut fx);
        }
        let space = &rocket.space;
        assert_eq!(space.balls.len(), 12);
        for (i, a) in space.balls.iter().enumerate() {
            let p = a.ball.center(&space.world);
            for b in &space.balls[..i] {
                let q = b.ball.center(&space.world);
                assert!(p.distance(q) > 25., "overlap at {p} and {q}");
            }
        }
    }

    #[test]
    fn spinning_hardware_cannot_drive_the_balls_out_of_the_window() {
        for fps in [30, 60, 90, 120, 144] {
            let mut rocket = Rocket::default();
            let mut fx = Sounds::default();
            let base = rocket.space.world.bodies.len();
            rocket.lever.set(1.);
            for frame in 0..1800 {
                if frame % 42 == 0 {
                    rocket.steer.target = if frame % 84 == 0 { 105. } else { -105. };
                    rocket.space.spill(rocket.flight(), &mut fx);
                    rocket.space.fireworks();
                    rocket.space.reach(rocket.flight(), &mut fx);
                }
                if frame == 100 || frame == 340 {
                    rocket.press(vec2(324., 584.), &mut fx);
                    rocket.release(Touch::default(), false, &mut fx);
                }
                rocket.step(1. / fps as f32, &mut fx);
                for glow in &rocket.space.balls {
                    let p = glow.ball.center(&rocket.space.world);
                    assert!(
                        (8. ..392.).contains(&p.x) && (8. ..409.).contains(&p.y),
                        "{fps} frame {frame}: {p}"
                    );
                }
                assert_eq!(
                    rocket.space.world.bodies.len(),
                    base + rocket.space.balls.len()
                );
            }
            rocket.lever.set(0.);
            rocket.step(16., &mut fx);
            assert!(!rocket.moving());
            assert_eq!(rocket.space.world.bodies.len(), base);
        }
    }
}
