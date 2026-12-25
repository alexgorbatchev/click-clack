use crate::{mechanisms::*, scene::*};
use glam::Vec2;
use std::collections::VecDeque;

const TOP: f32 = 152.;
const STOREY: f32 = 140.;
const SHAFT: f32 = 87.;
const ROOM: f32 = 220.;
const BUTTONS: [[&str; 2]; 4] = [
    ["lift_redoff", "lift_redon"],
    ["lift_sunoff", "lift_sunon"],
    ["lift_skyoff", "lift_skyon"],
    ["lift_leafoff", "lift_leafon"],
];

pub(crate) struct Lift {
    pub rooms: [Option<usize>; 4],
    pub rider: Option<usize>,
    pub calls: VecDeque<usize>,
    pub door: Spring,
    pub bell: Spring,
    pub caps: [Spring; 4],
    pub hop: [f32; 4],
    pub floor: f32,
    pub speed: f32,
    pub walk: f32,
    offset: Option<f32>,
    aim: Option<f32>,
    arrived: bool,
}
impl Default for Lift {
    fn default() -> Self {
        Self {
            rooms: [Some(1), Some(2), Some(3), None],
            rider: Some(0),
            calls: VecDeque::new(),
            door: Spring::new(1.),
            bell: Spring::default(),
            caps: [Spring::default(); 4],
            hop: [0.; 4],
            floor: 3.,
            speed: 0.,
            walk: 0.,
            offset: None,
            aim: None,
            arrived: false,
        }
    }
}
fn level(y: f32) -> f32 {
    ((y - TOP) / STOREY).clamp(0., 3.)
}
fn height(floor: f32) -> f32 {
    TOP + STOREY * floor
}

impl Lift {
    fn cheer(&mut self, friend: Option<usize>, fx: &mut Sounds) {
        if let Some(i) = friend {
            self.hop[i] = 1.;
            fx.play("pop");
        } else {
            fx.play("knock");
        }
    }
    fn ding(&mut self, fx: &mut Sounds) {
        self.bell.speed = 420.;
        fx.play("bell");
    }
    pub fn call(&mut self, floor: usize, fx: &mut Sounds) {
        fx.play("click");
        if !self.calls.contains(&floor) {
            self.calls.push_back(floor);
        }
    }
    fn travel(&mut self, distance: f32, fx: &mut Sounds) {
        let before = self.floor;
        self.floor += distance;
        if (self.floor * 4.).floor() != (before * 4.).floor() {
            fx.play("ratchet");
        }
    }
    fn arrive(&mut self, fx: &mut Sounds) {
        self.speed = 0.;
        self.calls.pop_front();
        self.arrived = true;
        if self.door.target == 0. {
            fx.play("slide");
        }
        self.door.target = 1.;
        self.ding(fx);
        if let Some(i) = self.rider {
            self.hop[i] = 1.;
        }
    }
    fn ride(&mut self, dt: f32, floor: f32, fx: &mut Sounds) {
        let left = floor - self.floor;
        if left == 0. {
            self.arrive(fx);
        } else if self.door.value > 0.03 {
            if self.door.target == 1. {
                fx.play("slide");
            }
            self.door.target = 0.;
        } else {
            let limit = ((3.4 * left.abs()).sqrt() + 0.04).min(1.3);
            self.speed = (self.speed + 2.4 * dt).min(limit);
            if self.speed * dt < left.abs() {
                self.travel((self.speed * dt).copysign(left), fx);
            } else {
                self.floor = floor;
                self.arrive(fx);
            }
        }
    }
    fn passenger(&self, s: &mut Scene, animal: Option<usize>, x: f32, y: f32, z: f32) {
        if let Some(i) = animal {
            let left = self.hop[i];
            let bounce = ((1. - left) * std::f32::consts::PI * 2.5).sin().abs() * left * 11.
                + (self.walk * std::f32::consts::PI * 3.).sin().abs() * 4.;
            s.friend(i, x, y + 53. - bounce, z, 104.);
        }
    }
}

impl Toy for Lift {
    fn press(&mut self, p: Vec2, fx: &mut Sounds) {
        let floor = level(p.y).round() as usize;
        if p.y < 84. {
            self.ding(fx);
        } else if p.x > 288. {
            self.caps[floor].target = 1.;
            self.caps[floor].speed = 16.;
            self.call(floor, fx);
        } else if p.x > 154. {
            self.cheer(self.rooms[floor], fx);
        } else if (p.y - height(self.floor)).abs() < 74. {
            self.offset = Some(p.y - height(self.floor));
        } else {
            self.call(floor, fx);
        }
    }
    fn drag(&mut self, hand: Touch, fx: &mut Sounds) {
        if let Some(offset) = self.offset
            && self.walk == 0.
        {
            if self.aim.is_none() {
                self.arrived = false;
                self.calls.clear();
                self.door.target = 0.;
                fx.play("slide");
            }
            self.aim = Some(level(hand.point.y - offset));
        }
    }
    fn release(&mut self, h: Touch, cancel: bool, fx: &mut Sounds) {
        for cap in &mut self.caps {
            cap.target = 0.;
        }
        if self.aim.take().is_some() {
            self.calls.push_front(self.floor.round() as usize);
        } else if self.offset.is_some() && !h.moved && !cancel {
            self.cheer(self.rider, fx);
            if self.calls.is_empty() && self.walk == 0. && !self.arrived {
                self.door.target = 1. - self.door.target;
                fx.play("slide");
            }
        }
        self.offset = None;
    }
    fn advance(&mut self, dt: f32, fx: &mut Sounds) {
        self.door.advance(dt, 9., 0.9);
        self.bell.advance(dt, 17., 0.16);
        for cap in &mut self.caps {
            cap.advance(dt, 28., 0.6);
        }
        for h in &mut self.hop {
            fade(h, dt * 1.7);
        }
        let room = self.floor.round() as usize;
        if self.walk > 0. {
            self.walk = clamp(self.walk + dt / 0.85);
            if self.walk == 1. {
                std::mem::swap(&mut self.rider, &mut self.rooms[room]);
                self.walk = 0.;
            }
        } else if let Some(aim) = self.aim {
            self.travel((aim - self.floor) * (1. - (-18. * dt).exp()), fx);
        } else if self.arrived {
            if self.door.value > 0.9 {
                self.arrived = false;
                if self.rider.is_some() || self.rooms[room].is_some() {
                    self.walk = f32::MIN_POSITIVE;
                }
            }
        } else if let Some(floor) = self.calls.front() {
            self.ride(dt, *floor as f32, fx);
        }
    }
    fn moving(&self) -> bool {
        self.walk > 0.
            || self.arrived
            || !self.calls.is_empty()
            || self.aim.is_some_and(|a| (a - self.floor).abs() > 0.001)
            || self.door.moving()
            || self.bell.moving()
            || self.caps.iter().any(Spring::moving)
            || self.hop.iter().any(|h| *h > 0.)
    }
    fn draw(&self, s: &mut Scene) {
        s.put("lift_back", at(0., 0., 0.));
        let y = height(self.floor);
        s.put(
            "lift_cable",
            at(SHAFT, (y + 4.) / 2., -23.) * size(1., (y - 136.).max(1.) / 60., 1.),
        );
        s.put("lift_cabin", at(SHAFT, y + 2., -18.));
        s.glow(GOLD, SHAFT, y - 30., 0., 62., 0.3);
        let across = (ROOM - SHAFT) * ease(self.walk);
        for (i, animal) in self.rooms.iter().enumerate() {
            let x = if i == self.floor.round() as usize {
                ROOM - across
            } else {
                ROOM
            };
            self.passenger(s, *animal, x, height(i as f32), 0.);
        }
        self.passenger(s, self.rider, SHAFT + across, y, 13.);
        s.window([SHAFT - 49., y - 50., 98., 104.], |s| {
            for side in [-1., 1.] {
                s.put(
                    "lift_door",
                    at(SHAFT + side * (24. + 46. * self.door.value), y + 2., 33.),
                );
            }
        });
        s.put("lift_frame", at(SHAFT, y, 43.));
        s.put("lift_front", at(0., 0., 102.));
        s.put(
            "lift_needle",
            at(SHAFT, 60., 133.) * spin(60. - 40. * self.floor),
        );
        s.put("sb_gong", at(340., 20., 122.) * spin(self.bell.value));
        for (i, buttons) in BUTTONS.iter().enumerate() {
            let y = height(i as f32);
            let down = self.caps[i].value;
            let lit = self.calls.contains(&i);
            s.put(
                buttons[usize::from(lit)],
                at(340., y + 3. * down, 136. - 4. * down) * scale(1. - down * 1.8 / 39.),
            );
            if lit {
                s.glow(GOLD, 340., y, 161., 66., 0.65);
            }
        }
    }
}
