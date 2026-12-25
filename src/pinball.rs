//! The chain wall. The pin, angle and dimensions of each moving part are in
//! board coordinates so that drawing, tapping and collision all agree.
use crate::physics::{self, Ball, Hinge, rail};
use glam::{Vec2, vec2};
use rapier2d::prelude::*;

pub const LID: Vec2 = vec2(381., 304.);
pub const SLICES: [Vec2; 2] = [vec2(-22., 0.), vec2(22., 4.)];
pub const SEE: Vec2 = vec2(215., 215.);
pub const FAN: Vec2 = vec2(352., 440.);
pub const BELL: Vec2 = vec2(280., 422.);
const BELL_MOUNT: Vec2 = vec2(280., 424.);
pub const BELL_SCALE: f32 = 0.78;
pub const FIRST_PIN: f32 = 27.;
pub const PITCH: f32 = 24.;
pub fn tile_pin(i: usize) -> f32 {
    FIRST_PIN + PITCH * i as f32
}
pub const BUMPS: [Vec2; 3] = [vec2(150., 120.), vec2(235., 92.), vec2(318., 130.)];
pub const RADIUS: f32 = 12.;
pub const TILT: f32 = 15.;
pub const TRAP: [Vec2; 2] = [vec2(195., 550.), vec2(297., 550.)];
pub const FLAP: Vec2 = vec2(76., 24.);
pub const ROW: Vec2 = vec2(78., 459.);
pub const SLOPE: f32 = 6.;
pub const TILE: Vec2 = vec2(-6., -25.);

// The hinges support the tiles, which are slightly in front of the shelf.
// Tiles collide with each other and shots. The return runs behind the doors.
const HARDWARE: InteractionGroups =
    InteractionGroups::new(Group::GROUP_2, Group::GROUP_1, InteractionTestMode::And);
const DOORS: InteractionGroups =
    InteractionGroups::new(Group::GROUP_4, Group::GROUP_1, InteractionTestMode::And);

pub struct Shot {
    pub ball: Ball,
    pub idle: f32,
    pub age: f32,
    pub ringing: bool,
    pub returning: bool,
}

pub struct Table {
    pub world: Box<PhysicsWorld>,
    pub seesaw: Hinge,
    pub doors: [Hinge; 2],
    pub flap: Hinge,
    pub tiles: [Hinge; 6],
    bumpers: [ColliderHandle; 3],
    fan: ColliderHandle,
    pub bell: Hinge,
    bell_mount: ColliderHandle,
    toaster: ColliderHandle,
    jack: ColliderHandle,
    pub lid: Hinge,
    pub toast: Plunger,
    pub guest: Plunger,
}

/// A spring-loaded slide under the slices or the animal. A ball resting
/// on top rides up on the same body that carries the model.
pub struct Plunger {
    body: RigidBodyHandle,
    joint: ImpulseJointHandle,
    origin: Vec2,
    travel: f32,
}

impl Plunger {
    fn new(world: &mut PhysicsWorld, origin: Vec2, travel: f32, shape: ColliderBuilder) -> Self {
        let mount = world.insert_body(RigidBodyBuilder::fixed().translation(origin));
        let (body, _) = world.insert(
            RigidBodyBuilder::dynamic()
                .gravity_scale(0.)
                .translation(origin)
                .sleeping(true)
                .ccd_enabled(true),
            shape.mass(3.).restitution(0.3).collision_groups(HARDWARE),
        );
        let joint = world.insert_impulse_joint(
            mount,
            body,
            PrismaticJointBuilder::new(-Vec2::Y)
                .limits([0., travel + 10.])
                .motor_position(0., 860., 29.)
                .motor_max_force(160_000.),
        );
        world.bodies[body].activation_mut().time_until_sleep = 0.25;
        Self {
            body,
            joint,
            origin,
            travel,
        }
    }

    pub fn position(&self, world: &PhysicsWorld) -> Vec2 {
        world.bodies[self.body].translation()
    }

    pub fn extension(&self, world: &PhysicsWorld) -> f32 {
        (self.origin.y - self.position(world).y) / self.travel
    }

    pub fn raise(&self, world: &mut PhysicsWorld, up: bool) {
        let height = if up { self.travel } else { 0. };
        let motor = world
            .impulse_joints
            .get_mut(self.joint, true)
            .expect("guided plunger");
        motor
            .data
            .set_motor_position(JointAxis::LinX, height, 860., 29.);
        world.bodies[self.body].wake_up(true);
    }
}

fn toast(world: &mut PhysicsWorld) -> Plunger {
    let slice = SharedShape::convex_hull(&[
        vec2(-15., 20.),
        vec2(-18., -10.),
        vec2(-15., -19.),
        vec2(0., -22.),
        vec2(15., -19.),
        vec2(18., -10.),
        vec2(15., 20.),
    ])
    .expect("solid slice");
    let shapes = SLICES.map(|p| (Pose::new(p, 0.), slice.clone()));
    Plunger::new(
        world,
        vec2(126., 306.),
        42.,
        ColliderBuilder::compound(shapes.into()),
    )
}

fn rails(world: &mut PhysicsWorld) {
    let mut mount = |shape: ColliderBuilder| {
        world.insert_collider(shape.collision_groups(HARDWARE), None);
    };
    for (a, b) in [
        (vec2(72., 158.), vec2(72., 594.)),
        (vec2(78., 464.), vec2(262., 483.3)),
        (vec2(386., 528.), vec2(300., 548.)),
        (vec2(189., 524.), vec2(189., 550.)),
        (vec2(300., 548.), vec2(300., 592.)),
        (vec2(78., 648.), vec2(300., 592.)),
    ] {
        mount(rail(a, b, 5.));
    }
    mount(rail(vec2(391., 20.), vec2(391., 550.), 5.));
    mount(rail(vec2(88., 15.), vec2(386., 15.), 5.));
    // A polished quarter-circle turns shots out of the launch lane. The
    // segments follow the same five-degree facets as the red rim.
    let mut last = vec2(18., 650.);
    for i in 0..=18 {
        let next = vec2(88., 90.) - 70. * Vec2::from_angle((i as f32 * 5.).to_radians());
        mount(
            rail(last, next, 0.5)
                .friction(0.)
                .restitution(0.)
                .friction_combine_rule(CoefficientCombineRule::Min)
                .restitution_combine_rule(CoefficientCombineRule::Min),
        );
        last = next;
    }
}

fn domino(world: &mut PhysicsWorld, i: usize) -> Hinge {
    let axis = Vec2::from_angle(SLOPE.to_radians());
    let pin = ROW + axis * tile_pin(i);
    let limit = SLOPE + if i == 5 { 84. } else { 66. };
    let contacts = InteractionGroups::new(
        Group::GROUP_3,
        Group::GROUP_1 | Group::GROUP_3 | Group::GROUP_5,
        InteractionTestMode::And,
    );
    Hinge::new(
        world,
        pin,
        RigidBodyBuilder::dynamic()
            .rotation(SLOPE.to_radians())
            .angular_damping(0.4),
        ColliderBuilder::round_cuboid(4., 23., 2.)
            .mass(0.28)
            .translation(TILE)
            .friction(0.22)
            .collision_groups(contacts),
        RevoluteJointBuilder::new().limits([SLOPE.to_radians(), limit.to_radians()]),
    )
}

// The lip sweeps past the last tile and stops short of the fan cage.
// Use the same pivot, dome, skirt, rolled rim and weight as the brass model.
fn bell(world: &mut PhysicsWorld) -> Hinge {
    let s = BELL_SCALE;
    let at = |y| Pose::translation(0., y * s);
    let shape = ColliderBuilder::compound(vec![
        (at(6.), SharedShape::capsule_y(5. * s, 3. * s)),
        (at(28.), SharedShape::ball(19.5 * s)),
        (at(34.), SharedShape::round_cuboid(17.5 * s, 4. * s, 3. * s)),
        (at(43.), SharedShape::capsule_x(22.5 * s, 3.5 * s)),
        (at(48.), SharedShape::ball(7.5 * s)),
    ]);
    let contacts = InteractionGroups::new(
        Group::GROUP_5,
        Group::GROUP_1 | Group::GROUP_3,
        InteractionTestMode::And,
    );
    let stop = 25_f32.to_radians();
    let bell = Hinge::new(
        world,
        BELL,
        RigidBodyBuilder::dynamic()
            .gravity_scale(0.)
            .ccd_enabled(true),
        shape
            .mass(0.025)
            .friction(0.08)
            .restitution(0.24)
            .collision_groups(contacts),
        RevoluteJointBuilder::new()
            .limits([-stop, stop])
            .motor_position(0., 450., 46.),
    );
    world.bodies[bell.body].activation_mut().angular_threshold = 0.06;
    bell
}

fn seesaw(world: &mut PhysicsWorld) -> Hinge {
    Hinge::new(
        world,
        SEE,
        RigidBodyBuilder::dynamic()
            .rotation(-TILT.to_radians())
            .gravity_scale(0.),
        ColliderBuilder::capsule_x(82., 6.)
            .mass(2.)
            .collision_groups(HARDWARE),
        RevoluteJointBuilder::new()
            .limits([-TILT.to_radians(), TILT.to_radians()])
            .motor_position(-TILT.to_radians(), 240., 16.)
            .motor_max_force(350_000.),
    )
}

impl Default for Table {
    fn default() -> Self {
        let mut world = physics::board(760.);
        rails(&mut world);
        let seesaw = seesaw(&mut world);
        let doors = std::array::from_fn(|i| {
            let side = if i == 0 { 1. } else { -1. };
            let limit = side * 82_f32.to_radians();
            Hinge::new(
                &mut world,
                TRAP[i],
                RigidBodyBuilder::dynamic().gravity_scale(0.),
                rail(vec2(side * 4., 0.), vec2(side * 44., 0.), 5.)
                    .mass(1.5)
                    .collision_groups(DOORS),
                RevoluteJointBuilder::new()
                    .limits([limit.min(0.), limit.max(0.)])
                    .motor_position(0., 800., 44.)
                    .motor_max_force(260_000.),
            )
        });
        let flap = Hinge::new(
            &mut world,
            FLAP,
            RigidBodyBuilder::dynamic(),
            rail(vec2(0., 3.), vec2(0., 122.), 3.)
                .mass(0.003)
                .friction(0.)
                .collision_groups(HARDWARE),
            RevoluteJointBuilder::new()
                .limits([-86_f32.to_radians(), 0.])
                .motor_position(0., 80., 12.),
        );
        let tiles = std::array::from_fn(|i| domino(&mut world, i));
        let bell = bell(&mut world);
        let lid = Hinge::new(
            &mut world,
            LID,
            RigidBodyBuilder::dynamic()
                .gravity_scale(0.)
                .ccd_enabled(true),
            rail(vec2(-87.5, 0.), vec2(-4.5, 0.), 5.5)
                .mass(2.)
                .collision_groups(HARDWARE),
            RevoluteJointBuilder::new()
                .limits([0., 84_f32.to_radians()])
                .motor_position(0., 1750., 68.)
                .motor_max_force(7_500_000.),
        );
        let toast = toast(&mut world);
        let guest = Plunger::new(
            &mut world,
            vec2(332., 340.),
            68.,
            ColliderBuilder::ball(34.),
        );
        let mut mount =
            |shape: ColliderBuilder| world.insert_collider(shape.collision_groups(HARDWARE), None);
        let bumpers = BUMPS.map(|p| mount(ColliderBuilder::ball(27.).translation(p)));
        let fan = mount(ColliderBuilder::ball(39.).translation(FAN));
        let bell_mount = mount(ColliderBuilder::ball(11.).translation(BELL_MOUNT));
        let toaster =
            mount(ColliderBuilder::round_cuboid(29., 13., 20.).translation(vec2(126., 325.)));
        let jack = mount(ColliderBuilder::round_cuboid(39., 30., 7.).translation(vec2(340., 341.)));
        Self {
            world,
            seesaw,
            doors,
            flap,
            tiles,
            bumpers,
            fan,
            bell,
            bell_mount,
            toaster,
            jack,
            lid,
            toast,
            guest,
        }
    }
}

#[derive(Default)]
pub struct Hits {
    pub loud: bool,
    pub flip: Option<f32>,
    pub bumped: [bool; 3],
    pub fan: bool,
    pub toast: bool,
    pub jack: bool,
    pub bell: bool,
}

impl Table {
    pub fn moving(&self) -> bool {
        self.tiles
            .iter()
            .chain(&self.doors)
            .chain([&self.seesaw, &self.flap, &self.bell, &self.lid])
            .any(|joint| joint.moving(&self.world))
            || !self.world.bodies[self.toast.body].is_sleeping()
            || !self.world.bodies[self.guest.body].is_sleeping()
    }

    pub fn strikes_bell(&self) -> bool {
        self.world
            .contact_pair(
                self.tiles[5].collider(&self.world),
                self.bell.collider(&self.world),
            )
            .is_some_and(|pair| {
                pair.has_any_active_contact() && pair.total_impulse_magnitude() > 0.
            })
    }

    pub fn leans(&self) -> [f32; 6] {
        self.tiles.map(|tile| tile.degrees(&self.world) - SLOPE)
    }

    pub fn trap(&mut self, open: bool) {
        let angle = if open { 82. } else { 0. };
        self.doors[0].drive(&mut self.world, angle, 800., 44.);
        self.doors[1].drive(&mut self.world, -angle, 800., 44.);
    }

    pub fn drop_point(&self, p: Vec2) -> Option<Vec2> {
        // A finger can cover both the wood and a rail. Find a clear spot
        // nearby instead of spawning a deeply overlapping pair of solids.
        physics::free_spot(&self.world, p, RADIUS, 3, |p| {
            (31. ..=374.).contains(&p.x)
                && (33. ..=625.).contains(&p.y)
                && (p.x >= 88. || p.y >= 90. || p.distance(vec2(88., 90.)) < 57.)
                && p.y
                    < if p.x > 300. {
                        531. - 0.233 * (p.x - 300.)
                    } else {
                        575. + 0.252 * (300. - p.x)
                    }
        })
    }

    pub fn enter_return(&mut self, shot: &mut Shot) {
        let p = shot.ball.center(&self.world);
        // Clear the lip before dropping behind the hinges. Keep collisions
        // with the other balls and the ramp as the doors swing shut.
        if !shot.returning && p.y > TRAP[0].y + RADIUS + 5. && (188. ..300.).contains(&p.x) {
            shot.returning = true;
            self.world.colliders[shot.ball.collider].set_collision_groups(InteractionGroups::new(
                Group::GROUP_1,
                Group::ALL & !Group::GROUP_4,
                InteractionTestMode::And,
            ));
        }
    }

    pub fn hit(&self, shot: &mut Shot, tilt: f32, hits: &mut Hits) {
        let ball = &shot.ball;
        let p = ball.center(&self.world);
        let mut ringing = false;
        for (other, impulse) in ball.contacts(&self.world) {
            ringing |= other == self.bell_mount || other == self.bell.collider(&self.world);
            hits.loud |= impulse > 210.;
            if impulse < 24. {
                continue;
            }
            if let Some(i) = self.bumpers.iter().position(|&h| h == other) {
                hits.bumped[i] = true;
            } else if (other == self.toaster
                || self.world.colliders[other].parent() == Some(self.toast.body))
                && p.y < 292.
            {
                hits.toast = true;
            } else if (other == self.jack || other == self.lid.collider(&self.world)) && p.y < 306.
            {
                hits.jack = true;
            } else if other == self.fan {
                hits.fan = true;
            } else if self.world.colliders[other].parent() == Some(self.seesaw.body) {
                let axis = Vec2::from_angle(self.seesaw.degrees(&self.world).to_radians());
                let along = (p - SEE).dot(axis);
                if impulse > 120. && (p - SEE).dot(axis.perp()) < 0. && along * tilt < -20. {
                    hits.flip = Some(along.signum());
                }
            }
        }
        hits.bell |= ringing && !shot.ringing;
        shot.ringing = ringing;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dominoes_only_fall_across_a_gap_they_can_reach() {
        // A 50-unit tile reaches across one missing tile (36 clear units),
        // but cannot cross a double gap (60 clear units).
        for gap in [1, 2] {
            let mut table = Table::default();
            for tile in &table.tiles[2..2 + gap] {
                table.world.remove_body(tile.body);
            }
            table.world.bodies[table.tiles[0].body].apply_torque_impulse(1700., true);
            table.world.integration_parameters.dt = 1. / 120.;
            for _ in 0..240 {
                table.world.step();
            }
            assert!(table.tiles[1].degrees(&table.world) > 40.);
            for tile in &table.tiles[2 + gap..] {
                let angle = tile.degrees(&table.world) - SLOPE;
                assert!(if gap == 1 {
                    angle > 40.
                } else {
                    angle.abs() < 1.
                });
            }
        }
    }
}
