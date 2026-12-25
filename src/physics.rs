//! The toys are solid models but their loose parts travel in the board's plane.
//! Use the same coordinates as the meshes, with positive Y down and 100 units/m.
use glam::{Vec2, vec2};
use rapier2d::prelude::*;

pub fn board(gravity: f32) -> Box<PhysicsWorld> {
    let mut world = Box::new(PhysicsWorld::new());
    world.gravity = vec2(0., gravity);
    world.integration_parameters.length_unit = 100.;
    world.integration_parameters.max_ccd_substeps = 2;
    world
}

pub fn rail(a: Vec2, b: Vec2, radius: f32) -> ColliderBuilder {
    ColliderBuilder::capsule_from_endpoints(a, b, radius)
}

/// A second tap can arrive before a ball has cleared its source. Try the
/// requested spot, then search outwards without moving any existing bodies.
pub fn free_spot(
    world: &PhysicsWorld,
    origin: Vec2,
    radius: f32,
    rings: usize,
    within: impl Fn(Vec2) -> bool,
) -> Option<Vec2> {
    let nearby = (1..=rings).flat_map(|step| {
        (0..8).map(move |i| {
            let axis = Vec2::from_angle((i as f32 * 45. - 90.).to_radians());
            origin + axis * (radius * step as f32)
        })
    });
    std::iter::once(origin).chain(nearby).find(|&p| {
        within(p)
            && world.colliders.iter().all(|(_, c)| {
                c.is_sensor()
                    || c.parent().is_some_and(|h| !world.bodies[h].is_enabled())
                    || c.shape().distance_to_point(c.position(), p, true) >= radius
            })
    })
}

/// The solver owns the pose, spin and velocity. A unit mass makes a contact
/// impulse directly comparable to the speed change in board units per second.
pub struct Ball {
    pub color: usize,
    pub body: RigidBodyHandle,
    pub collider: ColliderHandle,
}

impl Ball {
    pub fn new(
        world: &mut PhysicsWorld,
        color: usize,
        pos: Vec2,
        velocity: Vec2,
        radius: f32,
        bounce: f32,
    ) -> Self {
        let (body, collider) = world.insert(
            RigidBodyBuilder::dynamic()
                .translation(pos)
                .linvel(velocity)
                .ccd_enabled(true),
            ColliderBuilder::ball(radius)
                .mass(1.)
                .friction(0.35)
                .restitution(bounce),
        );
        world.bodies[body].activation_mut().time_until_sleep = 0.25;
        Self {
            color,
            body,
            collider,
        }
    }

    pub fn center(&self, world: &PhysicsWorld) -> Vec2 {
        world.bodies[self.body].translation()
    }

    pub fn contacts<'a>(
        &self,
        world: &'a PhysicsWorld,
    ) -> impl Iterator<Item = (ColliderHandle, f32)> + 'a {
        let own = self.collider;
        world.contact_pairs_with(own).filter_map(move |pair| {
            let other = if pair.collider1 == own {
                pair.collider2
            } else {
                pair.collider1
            };
            // A ball may have drained earlier in this frame. Rapier retires
            // its contact pairs at the beginning of the following step.
            world.colliders.get(other)?;
            pair.has_any_active_contact()
                .then(|| (other, pair.total_impulse_magnitude()))
        })
    }
}

/// A pivot on the board, with the collider positioned relative to the pin.
/// Both the mesh and the collision shape use the joint's actual angle.
#[derive(Clone, Copy)]
pub struct Hinge {
    pub body: RigidBodyHandle,
    joint: ImpulseJointHandle,
}

impl Hinge {
    pub fn new(
        world: &mut PhysicsWorld,
        pin: Vec2,
        body: RigidBodyBuilder,
        shape: ColliderBuilder,
        joint: RevoluteJointBuilder,
    ) -> Self {
        let mount = world.insert_body(RigidBodyBuilder::fixed().translation(pin));
        let (body, _) = world.insert(body.translation(pin).sleeping(true), shape);
        let joint = world.insert_impulse_joint(mount, body, joint);
        world.bodies[body].activation_mut().time_until_sleep = 0.25;
        Self { body, joint }
    }

    pub fn degrees(self, world: &PhysicsWorld) -> f32 {
        world.bodies[self.body].rotation().angle().to_degrees()
    }

    pub fn moving(self, world: &PhysicsWorld) -> bool {
        !world.bodies[self.body].is_sleeping()
    }

    pub fn collider(self, world: &PhysicsWorld) -> ColliderHandle {
        world.bodies[self.body].colliders()[0]
    }

    /// Zero gains still leave a zero-velocity constraint. Release the axis itself.
    pub fn free(self, world: &mut PhysicsWorld) {
        let joint = world
            .impulse_joints
            .get_mut(self.joint, true)
            .expect("mounted hinge");
        joint.data.motor_axes.remove(JointAxesMask::ANG_X);
        world.bodies[self.body].wake_up(true);
    }

    pub fn drive(self, world: &mut PhysicsWorld, degrees: f32, stiffness: f32, damping: f32) {
        let joint = world
            .impulse_joints
            .get_mut(self.joint, true)
            .expect("mounted hinge");
        joint
            .data
            .set_motor_position(JointAxis::AngX, degrees.to_radians(), stiffness, damping);
        world.bodies[self.body].wake_up(true);
    }
}
