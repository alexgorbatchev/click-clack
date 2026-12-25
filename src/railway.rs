use crate::{mechanisms::*, scene::*};
use glam::{Vec2, vec2};

// Five whole driver turns put the tail clear of the screen at the wrap.
const PERIOD: f32 = 300. * std::f32::consts::PI;
const HINGE: Vec2 = vec2(62., 370.);
const ARC: f32 = 64.;

#[derive(Default)]
enum Grip {
    Barrier(f32),
    Lever(f32),
    Train {
        last: f32,
        elapsed: f32,
        pushing: bool,
    },
    #[default]
    None,
}

pub(crate) struct Railway {
    pub lever: Spring,
    pub arm: Spring,
    pub button: Spring,
    pub speed: f32,
    pub travel: f32,
    pub steam: f32,
    pub ring: f32,
    pub whistle: f32,
    wheel_distance: f32,
    pub running: bool,
    grip: Grip,
}

impl Default for Railway {
    fn default() -> Self {
        Self {
            lever: Spring::new(1.),
            arm: Spring::new(1.),
            button: Spring::default(),
            speed: 0.,
            travel: 0.,
            steam: 0.,
            ring: 0.,
            whistle: 0.,
            wheel_distance: 0.,
            running: false,
            grip: Grip::None,
        }
    }
}

impl Railway {
    fn angle(&self) -> f32 {
        -ARC * (1. - self.arm.value)
    }
    fn touches(&self, p: Vec2) -> bool {
        let v = Vec2::from_angle(-self.angle().to_radians()).rotate(p - HINGE);
        (-26.0..=338.).contains(&v.x) && v.y.abs() < 34.
    }
    fn position(p: Vec2) -> f32 {
        let d = p - HINGE;
        1. + d.y.atan2(d.x.max(1.)).to_degrees() / ARC
    }
    fn roll(&mut self, distance: f32, fx: &mut Sounds) {
        self.travel = (self.travel + distance).rem_euclid(PERIOD);
        self.wheel_distance += distance.abs();
        if self.wheel_distance >= PERIOD / 10. {
            self.wheel_distance %= PERIOD / 10.;
            fx.play("chuff");
        }
    }

    pub fn engine(s: &mut Scene, rotation: f32, bob: f32) {
        s.put("engine", at(0., bob, 0.));
        for x in [66., 132., 198.] {
            s.put("wheel", at(x, 151., 49.) * spin(rotation));
        }
        let a = rotation.to_radians();
        s.put("rod", at(66. - 11. * a.sin(), 151. + 11. * a.cos(), 82.));
    }

    fn train(&self, s: &mut Scene, x: f32) {
        let speed = self.speed / 126.;
        let rotation = -(self.travel / 30.).to_degrees();
        let bob = (self.travel / 15.).sin() * 1.35 * speed.abs()
            - self.whistle * 3. * ((0.86 - self.whistle) * 27.).sin();
        s.group(at(x, 137., 25.), |s| {
            if (-280.0..400.).contains(&x) {
                for i in (0..6).rev() {
                    let t = (self.steam + i as f32) / 6.;
                    let factor = (23. + 46. * t + self.whistle * 17.) / 64.;
                    let dx = 60. + t * (56. + 50. * speed) + 4. * (t * 17.).sin();
                    let dy = 17. - t * (118. + self.whistle * 24.);
                    s.steam(at(dx, dy, -24.) * scale(factor), 0.98 * (1. - t * t));
                }
                Self::engine(s, rotation, bob);
                s.glow(GOLD, 32., 84. + bob, 65., 41., 0.46 + self.whistle * 0.45);
            }
            for (j, car) in ["coachblue", "coachgreen"].iter().enumerate() {
                let start = 257. + 201. * j as f32;
                if !(-203.0..=420.).contains(&(x + start)) {
                    continue;
                }
                let y = 27. + (self.travel / 19. + j as f32).sin() * speed.abs() * 1.5;
                s.put(car, at(start, y, 0.));
                s.window([start + 69., y + 61., 42., 46.], |s| {
                    s.friend(j + 1, start + 90., y + 114., 34., 52.)
                });
                for offset in [31., 149.] {
                    s.put(
                        "wheel",
                        at(start + offset, 159., 35.)
                            * spin(rotation * 64. / 46.)
                            * scale(46. / 64.),
                    );
                }
            }
        });
    }
}

impl Toy for Railway {
    fn press(&mut self, p: Vec2, fx: &mut Sounds) {
        if self.touches(p) {
            self.arm.set(clamp(self.arm.value));
            self.lever.set(self.arm.value);
            self.grip = Grip::Barrier(self.arm.value - Self::position(p));
        } else if p.y < 416. {
            if p.x < 137. && p.y < 219. {
                self.running = !self.running;
                fx.play("click");
            } else {
                if p.y > 115. && p.y < 338. {
                    self.grip = Grip::Train {
                        last: p.x,
                        elapsed: 0.,
                        pushing: false,
                    };
                }
                self.whistle = 0.86;
                fx.play("whistle");
            }
        } else if p.x < 171. {
            self.grip = Grip::Lever(self.lever.value);
        } else {
            self.button.target = 1.;
            self.button.speed = 14.;
            self.ring = 0.86;
            fx.play("bell");
        }
    }
    fn drag(&mut self, hand: Touch, fx: &mut Sounds) {
        match &mut self.grip {
            Grip::Lever(start) => self.lever.set(clamp(*start + hand.delta().y / 124.)),
            Grip::Barrier(offset) => {
                self.arm.set(clamp(*offset + Self::position(hand.point)));
                self.lever.set(self.arm.value);
            }
            Grip::Train {
                last,
                elapsed,
                pushing,
            } if *pushing || hand.delta().x.abs() >= 9. => {
                let distance = *last - hand.point.x;
                if distance == 0. {
                    return;
                }
                *last = hand.point.x;
                if !*pushing {
                    self.speed = 0.;
                }
                *pushing = true;
                // Integrate the push over its sampling interval so a hitch cannot amplify a fling.
                let impulse = if *elapsed > 0. {
                    -(-12. * *elapsed).exp_m1() / *elapsed
                } else {
                    12.
                };
                *elapsed = 0.;
                self.speed = (self.speed + impulse * distance).clamp(-240., 240.);
                self.roll(distance, fx);
            }
            _ => {}
        }
    }
    fn release(&mut self, hand: Touch, cancel: bool, fx: &mut Sounds) {
        match std::mem::take(&mut self.grip) {
            Grip::Lever(_) | Grip::Barrier(_) if !cancel => self.lever.settle(hand.moved, fx),
            Grip::Train { pushing: true, .. } if cancel => self.speed = 0.,
            _ => {}
        }
        self.button.target = 0.;
    }
    fn advance(&mut self, dt: f32, fx: &mut Sounds) {
        self.lever.advance(dt, 15., 0.69);
        self.arm.target = self.lever.value;
        self.arm.advance(dt, 19., 0.64);
        self.button.advance(dt, 25., 0.6);
        fade(&mut self.ring, dt);
        fade(&mut self.whistle, dt);
        if let Grip::Train { elapsed, .. } = &mut self.grip {
            *elapsed += dt;
        }
        if matches!(self.grip, Grip::Train { pushing: true, .. }) {
            self.speed *= (-12. * dt).exp();
            if self.speed.abs() < 0.5 {
                self.speed = 0.;
            }
        } else {
            let motor = 126. * switch(self.running);
            let rate = if self.running && self.speed >= 0. && self.speed < motor {
                185.
            } else {
                270.
            };
            self.speed = approach(self.speed, motor, rate * dt);
            self.roll(self.speed * dt, fx);
        }
        if self.speed != 0. || self.whistle > 0. {
            self.steam =
                (self.steam + dt * (0.55 + self.speed.abs() / 160. + self.whistle * 1.7)) % 1.;
        }
    }
    fn moving(&self) -> bool {
        (self.running && !matches!(self.grip, Grip::Train { pushing: true, .. }))
            || self.speed != 0.
            || self.ring + self.whistle > 0.
            || self.button.moving()
            || self.lever.moving()
            || self.arm.moving()
    }
    fn draw(&self, s: &mut Scene) {
        s.rounded_window([2., 2., 396., 505.], 32., |s| {
            s.sky(200., 212., -65., 426.);
            s.put("track", at(0., 0., -19.));
            let x = 138. - self.travel;
            self.train(s, x);
            if x + PERIOD < 405. {
                self.train(s, x + PERIOD);
            }
            s.put("signal", at(0., 0., 125.));
            s.put(
                if self.running { "redoff" } else { "stop" },
                at(34., 158., 180.),
            );
            s.put(
                if self.running { "go" } else { "greenoff" },
                at(90., 158., 180.),
            );
            let (light, x) = if self.running {
                (GREEN, 90.)
            } else {
                (RED, 34.)
            };
            s.glow(light, x, 158., 190., 43., 0.68);
            s.put("arm", at(HINGE.x, HINGE.y, 198.) * spin(self.angle()));
            s.put("pivot", at(HINGE.x, HINGE.y, 219.));
        });
        s.put("trim", at(0., 0., 111.));
        s.put("console", at(0., 0., 254.));
        let cy = 480. + self.lever.value * 124.;
        let length = (cy - 542.).abs() + 38.;
        s.put(
            "lever",
            at(95., (cy + 542.) / 2., 300.) * size(1., length / 112., 1.),
        );
        s.put("knob", at(95., cy, 327.));
        let down = self.button.value;
        s.group(
            at(269., 536. + 7. * down, 316. - down * 5.) * scale(1. - 0.049 * down),
            |s| {
                s.put("bellcap", at(0., 0., 0.));
                s.put(
                    "bellmark",
                    at(0., 0., 25.) * spin(self.ring * 24. * (self.ring * 34.).sin()),
                );
            },
        );
        let t = self.ring / 0.86;
        for sign in [-1., 1.] {
            let x = 269. + sign * (81. + (1. - t) * 22.);
            s.tint(
                "star",
                at(x, 495. - 38. * (1. - t), 355.) * scale((8. + 14. * t) / 49.),
                color(0xffffff, t),
            );
        }
    }
}
