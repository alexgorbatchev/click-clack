use crate::scene::Scene;
use glam::Vec2;

#[derive(Default)]
pub(crate) struct Sounds {
    pub quiet_motor: bool,
    pub cues: Vec<(&'static str, bool)>,
}

impl Sounds {
    pub fn play(&mut self, name: &'static str) {
        self.cues.push((
            name,
            !self.quiet_motor && !matches!(name, "tap" | "roll" | "chuff" | "rumble"),
        ));
    }
}

#[derive(Clone, Copy, Default, Debug)]
pub(crate) struct Touch {
    pub start: Vec2,
    pub point: Vec2,
    pub moved: bool,
}
impl Touch {
    pub fn new(point: Vec2) -> Self {
        Self {
            start: point,
            point,
            moved: false,
        }
    }
    pub fn delta(self) -> Vec2 {
        self.point - self.start
    }
    pub fn update(&mut self, point: Vec2) -> bool {
        if point == self.point {
            return false;
        }
        self.point = point;
        self.moved |= self.delta().length() >= 9.;
        self.moved
    }
}

#[derive(Clone, Copy, Default, Debug)]
pub(crate) struct Spring {
    pub value: f32,
    pub target: f32,
    pub speed: f32,
}

impl Spring {
    pub const fn new(value: f32) -> Self {
        Self {
            value,
            target: value,
            speed: 0.,
        }
    }
    pub fn set(&mut self, value: f32) {
        *self = Self::new(value);
    }
    pub fn advance(&mut self, dt: f32, rate: f32, damping: f32) {
        self.speed += dt * rate * (rate * (self.target - self.value) - 2. * damping * self.speed);
        self.value += dt * self.speed;
        if (self.value - self.target).abs() < 0.001 && self.speed.abs() < 0.02 {
            self.set(self.target);
        }
    }
    pub fn settle(&mut self, moved: bool, fx: &mut Sounds) {
        let v = self.target;
        self.target = if !moved {
            switch(v < 0.5)
        } else if v < 0.22 {
            0.
        } else if v > 0.78 {
            1.
        } else {
            v
        };
        fx.play("click");
    }
    pub fn moving(&self) -> bool {
        self.value != self.target || self.speed != 0.
    }
}

pub fn switch(on: bool) -> f32 {
    if on { 1. } else { 0. }
}
pub fn clamp(x: f32) -> f32 {
    x.clamp(0., 1.)
}
pub fn ease(x: f32) -> f32 {
    let t = clamp(x);
    t * t * (3. - 2. * t)
}
pub fn fade(t: &mut f32, dt: f32) {
    *t = (*t - dt).max(0.);
}
pub fn approach(value: f32, goal: f32, step: f32) -> f32 {
    value + (goal - value).clamp(-step, step)
}

pub(crate) trait Toy {
    fn press(&mut self, at: Vec2, fx: &mut Sounds);
    fn drag(&mut self, hand: Touch, fx: &mut Sounds);
    fn release(&mut self, hand: Touch, cancel: bool, fx: &mut Sounds);
    fn advance(&mut self, dt: f32, fx: &mut Sounds);
    fn moving(&self) -> bool;
    fn draw(&self, s: &mut Scene);

    fn step(&mut self, seconds: f32, fx: &mut Sounds) {
        // Bound each integration step, even after a missed display refresh.
        let count = (seconds * 120.).ceil().max(1.) as usize;
        for _ in 0..count {
            self.advance(seconds / count as f32, fx);
        }
    }
}
/// Match the original toy sequences, including the first volley of balls.
pub struct Sequence(u64);
impl Sequence {
    const FACTOR: u64 = 0x5deece66d;
    pub fn new(seed: u64) -> Self {
        Self(seed ^ Self::FACTOR)
    }
    pub fn unit(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(Self::FACTOR).wrapping_add(11) & ((1 << 48) - 1);
        (self.0 >> 24) as f32 / 16_777_216.
    }
}
