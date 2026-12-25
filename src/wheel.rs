use crate::{marbles::NOTES, mechanisms::*, scene::*};
use glam::{Vec2, vec2};

const HUB: Vec2 = vec2(200., 196.);
const CRANK: Vec2 = vec2(104., 533.);
const RADIUS: f32 = 116.;
const RATIO: f32 = 4.;
const PERIOD: f32 = 360. * RATIO;
const BRAKE: f32 = 0.28;
const ROWS: [f32; 3] = [455., 533., 611.];
const HALOS: [u32; 3] = [0xff2410, 0xffa51e, 0x2f90ff];
const CARS: [&str; 4] = ["sb_fox", "sb_bunny", "sb_bear", "sb_raccoon"];
const TIPS: [&str; 3] = ["sb_tipred", "sb_tipsun", "sb_tipsky"];
const BULBS: [[&str; 2]; 4] = [
    ["sb_redoff", "sb_redon"],
    ["sb_sunoff", "sb_sunon"],
    ["sb_skyoff", "sb_skyon"],
    ["sb_beadoff", "sb_beadon"],
];

#[derive(Default)]
enum Grip {
    Switch(usize, f32),
    Turn {
        center: Vec2,
        ratio: f32,
        last: Vec2,
        held: f32,
        aim: Option<f32>,
    },
    #[default]
    None,
}

pub(crate) struct Wheel {
    pub levers: [Spring; 3],
    pub on: [bool; 3],
    pub glow: [f32; 12],
    pub flash: [f32; 12],
    pub tilt: [f32; 4],
    pub hop: [f32; 4],
    pub gong: Spring,
    pub grip: Spring,
    pub turn: f32,
    pub speed: f32,
    pub power: f32,
    pub burst: f32,
    since: [f32; 3],
    tilt_speed: [f32; 4],
    quiet: f32,
    ready: bool,
    hand: Grip,
}
impl Default for Wheel {
    fn default() -> Self {
        Self {
            levers: [Spring::default(); 3],
            on: [false; 3],
            glow: [0.; 12],
            flash: [0.; 12],
            tilt: [0.; 4],
            hop: [0.; 4],
            gong: Spring::default(),
            grip: Spring::default(),
            turn: 0.,
            speed: 0.,
            power: 0.,
            burst: 0.,
            since: [9.; 3],
            tilt_speed: [0.; 4],
            quiet: 0.,
            ready: true,
            hand: Grip::None,
        }
    }
}

fn bulb_angle(i: usize) -> f32 {
    15. + 30. * i as f32
}
fn hue(i: usize) -> usize {
    2 - i % 3
}

impl Wheel {
    fn rim(&self, degrees: f32) -> Vec2 {
        let (sin, cos) = (degrees + self.turn / RATIO).to_radians().sin_cos();
        HUB + RADIUS * vec2(sin, -cos)
    }
    fn take(&mut self, center: Vec2, ratio: f32, last: Vec2) {
        self.hand = Grip::Turn {
            center,
            ratio,
            last,
            held: 0.,
            aim: None,
        };
    }
    fn flip(&mut self, i: usize, lit: bool, fx: &mut Sounds) {
        if self.on[i] == lit {
            return;
        }
        self.on[i] = lit;
        self.since[i] = 0.;
        fx.play("click");
        if lit {
            fx.play(NOTES[i]);
        }
    }
    fn strike(&mut self, force: f32) {
        self.gong.speed = force.copysign(self.gong.speed);
    }
    fn rotate(&mut self, dt: f32, fx: &mut Sounds) {
        let old = self.turn;
        if let Grip::Turn { aim: Some(aim), .. } = self.hand {
            self.speed += dt * 27. * (27. * (aim - self.turn) - 1.84 * self.speed);
            self.speed = self.speed.clamp(-1100., 1100.);
            if (aim - self.turn).abs() < 0.02 && self.speed.abs() < 1. {
                self.speed = 0.;
            }
        } else {
            let brake = if let Grip::Turn { held, .. } = &mut self.hand {
                *held += dt;
                *held >= BRAKE
            } else {
                false
            };
            let drag = if brake {
                420. + 4. * self.speed.abs()
            } else {
                30. + 0.22 * self.speed.abs()
            };
            self.speed = approach(self.speed, 0., dt * drag);
        }
        self.turn += self.speed * dt;
        if matches!(self.hand, Grip::Turn { aim: Some(_), .. })
            && self.quiet == 0.
            && (self.turn / 45.).floor() != (old / 45.).floor()
        {
            self.quiet = 0.055;
            fx.play("ratchet");
        }
        for i in 0..12 {
            let laps = |turn: f32| ((turn / RATIO + bulb_angle(i)) / 360.).floor();
            if laps(self.turn) != laps(old) && self.on[hue(i)] && self.flash[i] <= 0.5 {
                self.flash[i] = 1.;
                self.strike(150.);
                fx.play(NOTES[hue(i)]);
            }
        }
        let laps = (self.turn / PERIOD).floor() * PERIOD;
        self.turn -= laps;
        if let Grip::Turn { aim: Some(aim), .. } = &mut self.hand {
            *aim -= laps;
        }
    }
    fn sway(&mut self, dt: f32, omega: f32, push: f32) {
        for i in 0..4 {
            let (sin, cos) = (90. * i as f32 + self.turn / RATIO).to_radians().sin_cos();
            let sideways = RADIUS * 0.28 * (push * cos - omega * omega * sin);
            let t = self.tilt[i];
            self.tilt_speed[i] -=
                dt * ((900. * t.sin() + sideways * t.cos()) / 60. + 1.5 * self.tilt_speed[i]);
            self.tilt[i] = (t + dt * self.tilt_speed[i]).clamp(-0.6, 0.6);
            if self.speed == 0. && self.tilt[i].abs() < 0.002 && self.tilt_speed[i].abs() < 0.01 {
                self.tilt[i] = 0.;
                self.tilt_speed[i] = 0.;
            }
            fade(&mut self.hop[i], dt * 1.7);
        }
    }
}

impl Toy for Wheel {
    fn press(&mut self, p: Vec2, fx: &mut Sounds) {
        if p.y < 404. {
            if p.y < 70. && (p.x - HUB.x).abs() < 44. {
                self.strike(420.);
                fx.play("bell");
                return;
            }
            self.take(HUB, RATIO, p);
            for i in 0..4 {
                let delta = p - self.rim(i as f32 * 90.);
                if delta.x.abs() < 50. && (delta.y - 42.).abs() < 56. {
                    self.hop[i] = 1.;
                    self.tilt_speed[i] += 3.4f32.copysign(delta.x);
                    fx.play("pop");
                    return;
                }
            }
            fx.play("click");
        } else if p.x < 208. {
            self.take(CRANK, 1., p);
            self.grip.target = 1.;
            self.grip.speed = 12.;
            fx.play("click");
        } else {
            let i = if p.y < 494. {
                0
            } else if p.y < 572. {
                1
            } else {
                2
            };
            let start = switch(!self.on[i]);
            self.hand = Grip::Switch(i, start);
            self.flip(i, !self.on[i], fx);
            self.levers[i].target = start;
        }
    }
    fn drag(&mut self, h: Touch, fx: &mut Sounds) {
        match &mut self.hand {
            Grip::Switch(i, start) => {
                let i = *i;
                let at = clamp(*start + h.delta().x / 64.);
                self.levers[i].target = at;
                if at > 0.6 || at < 0.4 {
                    self.flip(i, at > 0.6, fx);
                }
            }
            Grip::Turn {
                center,
                ratio,
                last,
                aim,
                ..
            } => {
                // Tangential displacement, damped near the axle where the angle is ill-defined.
                let radius = (h.point + *last) / 2. - *center;
                let arc = radius.perp_dot(h.point - *last) / radius.length_squared().max(34. * 34.);
                *aim.get_or_insert(self.turn) += *ratio * arc.clamp(-1.2, 1.2).to_degrees();
                *last = h.point;
            }
            Grip::None => {}
        }
    }
    fn release(&mut self, _: Touch, cancel: bool, fx: &mut Sounds) {
        match std::mem::take(&mut self.hand) {
            Grip::Switch(i, _) => self.levers[i].target = switch(self.on[i]),
            Grip::Turn { aim, held, .. } => {
                if !cancel {
                    if let Some(aim) = aim {
                        let pending = (aim - self.turn) * 12.;
                        if pending.abs() > self.speed.abs() {
                            self.speed = pending;
                        }
                    } else if held < BRAKE {
                        self.speed += if self.speed < -20. { -190. } else { 190. };
                        fx.play("roll");
                    }
                }
                self.speed = self.speed.clamp(-520., 520.);
            }
            Grip::None => {}
        }
        self.grip.target = 0.;
    }
    fn advance(&mut self, dt: f32, fx: &mut Sounds) {
        if dt <= 0. {
            return;
        }
        for lever in &mut self.levers {
            lever.advance(dt, 34., 0.5);
        }
        self.grip.advance(dt, 30., 0.6);
        self.gong.advance(dt, 17., 0.16);
        fade(&mut self.burst, dt * 1.1);
        fade(&mut self.quiet, dt);
        let before = self.speed;
        self.rotate(dt, fx);
        let goal = clamp(self.speed.abs() / 460.);
        let rate = if goal > self.power { 7. } else { 1.7 };
        self.power += (goal - self.power) * (1. - (-dt * rate).exp());
        if self.power < 0.004 && self.speed == 0. {
            self.power = 0.;
        }
        if self.power > 0.93 && self.ready {
            self.ready = false;
            self.burst = 1.;
            self.strike(620.);
            self.hop.fill(1.);
            fx.play("bell");
        } else if self.power < 0.6 {
            self.ready = true;
        }
        for t in &mut self.since {
            *t = (*t + dt).min(9.);
        }
        for i in 0..12 {
            let c = hue(i);
            if self.since[c] >= (i / 3) as f32 * 0.075 {
                self.glow[i] = approach(
                    self.glow[i],
                    switch(self.on[c]),
                    dt * if self.on[c] { 11. } else { 6. },
                );
            }
            fade(&mut self.flash[i], dt * 2.6);
        }
        self.sway(
            dt,
            (self.speed / RATIO).to_radians(),
            ((self.speed - before) / RATIO).to_radians() / dt,
        );
    }
    fn moving(&self) -> bool {
        let held = match self.hand {
            Grip::Turn { aim: Some(aim), .. } => (aim - self.turn).abs() > 0.02,
            Grip::Turn { held, .. } => held < BRAKE,
            _ => false,
        };
        held || self.speed != 0.
            || self.power + self.burst > 0.
            || self.gong.moving()
            || self.grip.moving()
            || self.levers.iter().any(Spring::moving)
            || (0..12).any(|i| self.flash[i] > 0. || self.glow[i] != switch(self.on[hue(i)]))
            || (0..4).any(|i| self.hop[i] > 0. || self.tilt[i] != 0. || self.tilt_speed[i] != 0.)
    }
    fn draw(&self, s: &mut Scene) {
        s.put("sb_back", at(0., 0., 0.));
        s.window([20., 0., 360., 403.], |s| {
            s.glow(GOLD, HUB.x, HUB.y, 45., 235., 0.34 * self.power);
            s.put("sb_wheel", at(HUB.x, HUB.y, 54.) * spin(self.turn / RATIO));
            for i in 0..12 {
                let p = self.rim(bulb_angle(i));
                let flash = self.flash[i];
                let level = self.glow[i] * (0.7 + 0.3 * self.power) + flash * 0.9;
                s.put(
                    BULBS[hue(i)][usize::from(self.glow[i] >= 0.5)],
                    at(p.x, p.y, 78.) * scale((14. + 3.5 * flash) / 21.),
                );
                s.glow(
                    HALOS[hue(i)],
                    p.x,
                    p.y,
                    94.,
                    52. * (1. + 0.55 * flash),
                    0.85 * level,
                );
            }
            for (i, car) in CARS.iter().enumerate() {
                let p = self.rim(90. * i as f32);
                let jump = ((1. - self.hop[i]) * std::f32::consts::PI * 2.5)
                    .sin()
                    .abs()
                    * self.hop[i]
                    * 13.;
                s.group(at(p.x, p.y, 116.) * spin(-self.tilt[i].to_degrees()), |s| {
                    s.friend(i, 0., 82. - jump, -16., 74.);
                    s.put(car, at(0., 0., 0.));
                });
            }
        });
        self.marquee(s);
        self.controls(s);
    }
}
impl Wheel {
    fn marquee(&self, s: &mut Scene) {
        let lamps = [
            (12., 376.),
            (12., 331.),
            (12., 286.),
            (12., 241.),
            (12., 196.),
            (12., 151.),
            (12., 106.),
            (12., 61.),
            (30., 28.),
            (72., 12.),
            (117., 12.),
            (160., 12.),
        ];
        for (i, (left, y)) in lamps.into_iter().enumerate() {
            let flicker = 0.86 + 0.14 * (self.turn * 0.07 + i as f32 * 1.7).sin();
            let level = clamp(clamp(self.power * 12.8 - i as f32) * flicker + self.burst * 0.5);
            for x in [left, 400. - left] {
                s.put(
                    BULBS[3][usize::from(level > 0.36)],
                    at(x, y, 60.) * scale(9.5 / 21.),
                );
                s.glow(GOLD, x, y, 70., 25. + 9. * self.burst, 0.7 * level);
            }
        }
        s.glow(GOLD, 200., 52., 175., 70., 0.8 * self.burst);
        s.put("sb_gong", at(200., 16., 180.) * spin(self.gong.value));
        if self.burst > 0. {
            let t = 1. - self.burst;
            for i in 0..9 {
                let (sin, cos) = (-20. + i as f32 * 27.5).to_radians().sin_cos();
                let out = 34. + 96. * (1. - self.burst * self.burst);
                let (span, rotation) = if i % 2 == 0 {
                    (26., 170.)
                } else {
                    (18., -130.)
                };
                let transform = at(200. + 1.25 * out * cos, 46. + 0.8 * out * sin, 217.)
                    * spin(t * rotation)
                    * scale(span * (1. - 0.5 * t) / 49.);
                s.tint("star", transform, color(0xffffff, clamp(2.2 * self.burst)));
            }
        }
    }
    fn controls(&self, s: &mut Scene) {
        s.put(
            "sb_pinion",
            at(171.8, 457.7, 61.) * spin(10.5 - 3. * self.turn),
        );
        s.put("sb_gear", at(CRANK.x, CRANK.y, 61.) * spin(self.turn));
        let angle = self.turn - 140.;
        s.put("sb_arm", at(CRANK.x, CRANK.y, 84.) * spin(angle));
        let p = CRANK + 54. * Vec2::from_angle(angle.to_radians());
        let down = self.grip.value;
        s.put(
            "sb_grip",
            at(p.x, p.y - 3. + 2. * down, 118. - 6. * down) * scale(1. - down * 2. / 33.),
        );
        for (i, y) in ROWS.into_iter().enumerate() {
            let lean = 35. * (2. * self.levers[i].value - 1.);
            let lit = self.glow[2 - i];
            s.put(
                BULBS[i][usize::from(lit > 0.5)],
                at(349., y, 65.) * scale(15. / 21.),
            );
            s.glow(HALOS[i], 349., y, 85., 48., 0.84 * lit);
            let pivot = at(276., y, 48.) * yaw(lean);
            s.put("sb_shaft", pivot * yaw(-90.) * size(1.3, 1., 1.));
            s.put(TIPS[i], pivot * at(0., -2., 52.));
        }
    }
}
