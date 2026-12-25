use crate::{
    mechanisms::*,
    scene::*,
    space::{Flight, Space, bounce},
};
use glam::Vec2;

const IGNITION: f32 = 0.06;
const CRUISE: f32 = 0.16;
const LOOP: f32 = 2.3;

#[derive(Default)]
enum Handle {
    #[default]
    None,
    Steering {
        offset: f32,
        trail: Vec2,
    },
    Throttle(f32),
}

pub(crate) struct Rocket {
    pub lever: Spring,
    pub cover: Spring,
    pub button: Spring,
    pub legs: Spring,
    pub steer: Spring,
    pub plays: [Spring; 4],
    pub space: Space,
    pub lamp: bool,
    pub friend: usize,
    pub height: f32,
    pub climb: f32,
    pub burn: f32,
    pub boost: f32,
    pub drift: f32,
    pub dust: f32,
    pub hop: f32,
    pub toot: f32,
    pub flicker: f32,
    hum: f32,
    handle: Handle,
}
impl Default for Rocket {
    fn default() -> Self {
        Self {
            lever: Spring::default(),
            cover: Spring::default(),
            button: Spring::default(),
            legs: Spring::new(1.),
            steer: Spring::default(),
            plays: Default::default(),
            space: Space::default(),
            lamp: false,
            friend: 0,
            height: 0.,
            climb: 0.,
            burn: 0.,
            boost: 0.,
            drift: 0.,
            dust: 0.,
            hop: 0.,
            toot: 0.,
            flicker: 0.,
            hum: 0.,
            handle: Handle::None,
        }
    }
}
impl Rocket {
    pub fn flight(&self) -> Flight {
        let roll = 360. * ease(1. - self.boost / LOOP) + (self.steer.speed * 0.12).clamp(-24., 24.);
        let jitter = self.burn * if self.height < CRUISE { 1.6 } else { 0.6 };
        let x = 200. + self.steer.value + jitter * (self.flicker * 71.).sin();
        // Keep the turning fins and feet a ball diameter from the rim.
        let (sin, cos) = roll.to_radians().sin_cos();
        let extension = clamp(self.legs.value);
        let clearance =
            (60. + 12. * extension) * cos.abs() + (115. + 8. * extension) * sin.abs() + 30.;
        Flight {
            center: Vec2::new(
                x.clamp(clearance, 400. - clearance),
                268. - 62. * clamp(self.height / CRUISE),
            ),
            roll,
            fold: 1. - extension,
            height: self.height,
            drift: self.drift,
        }
    }

    fn play(&mut self, i: usize, fx: &mut Sounds) {
        self.plays[i].target = 1.;
        self.plays[i].speed = 15.;
        let ship = self.flight();
        match i {
            0 => {
                self.toot = 1.;
                self.hop = 1.;
                fx.play("horn");
                self.space.startle(ship);
            }
            1 => self.space.reach(ship, fx),
            2 => self.space.fireworks(),
            _ => self.space.spill(ship, fx),
        }
    }

    fn fly(&mut self, dt: f32, fx: &mut Sounds) {
        if self.height == 0. && self.lever.value < IGNITION {
            return;
        }
        let before = self.height;
        self.climb += dt * (5.5 * (self.lever.value - self.height) - 3.6 * self.climb);
        self.height = (self.height + dt * self.climb).min(1.);
        if before == 0. && self.height > 0. {
            self.dust = 1.;
        }
        if self.height < 0.3 && self.climb < -0.02 {
            self.legs.target = 1.;
        }
        if self.height <= 0. || (self.height < 0.012 && self.lever.target < IGNITION) {
            self.height = 0.;
            self.climb = 0.;
            if before > 0. {
                self.dust = 1.;
                self.friend = (self.friend + 1) % 4;
                self.hop = 1.;
                fx.play("knock");
            }
        }
        self.drift = (self.drift
            + dt * (620. * self.climb + 70. * self.height + 420. * clamp(self.boost)))
        .rem_euclid(90_000.);
    }
}
impl Toy for Rocket {
    fn press(&mut self, p: Vec2, fx: &mut Sounds) {
        let Vec2 { x, y } = p;
        let ship = self.flight();
        if y < 412. {
            if self.space.touch(p, ship, fx) {
                return;
            }
            if (x - ship.center.x).abs() < 74. && (y - ship.center.y).abs() < 125. {
                self.hop = 1.;
                fx.play("pop");
            } else {
                self.space.twinkle(p);
                self.space.sing(fx);
            }
            self.handle = Handle::Steering {
                offset: self.steer.value - x,
                trail: p,
            };
        } else if x < 122. {
            self.handle = Handle::Throttle(self.lever.value);
        } else if y < 530. {
            if x < 188. {
                self.lamp = !self.lamp;
                fx.play(if self.lamp { "high" } else { "click" });
            } else if x < 248. {
                self.legs.target = 1. - self.legs.target;
                fx.play("slide");
            } else {
                self.play(if x < 308. { 0 } else { 1 }, fx);
            }
        } else if x < 256. {
            self.play(if x < 194. { 2 } else { 3 }, fx);
        } else if self.cover.target == 0. || y < 545. {
            self.cover.target = 1. - self.cover.target;
            fx.play("slide");
        } else {
            self.button.target = 1.;
            self.button.speed = 15.;
            self.lever.target = 1.;
            self.legs.target = 0.;
            if self.boost < 0.5 {
                self.boost = LOOP;
            }
            self.hum = 0.8;
            fx.play("rumble");
        }
    }

    fn drag(&mut self, h: Touch, _: &mut Sounds) {
        match &mut self.handle {
            Handle::Throttle(start) => self.lever.set(clamp(*start - h.delta().y / 142.)),
            Handle::Steering { offset, trail } => {
                if self.height > 0. {
                    self.steer.target = (*offset + h.point.x).clamp(-105., 105.);
                }
                if h.point.y < 412. && trail.distance(h.point) > 34. {
                    self.space.twinkle(h.point);
                    *trail = h.point;
                }
            }
            Handle::None => {}
        }
    }

    fn release(&mut self, h: Touch, cancel: bool, fx: &mut Sounds) {
        if matches!(self.handle, Handle::Throttle(_)) && !cancel {
            self.lever.settle(h.moved, fx);
        }
        self.handle = Handle::None;
        self.button.target = 0.;
        for p in &mut self.plays {
            p.target = 0.;
        }
    }

    fn advance(&mut self, dt: f32, fx: &mut Sounds) {
        self.lever.advance(dt, 9., 0.85);
        self.cover.advance(dt, 13., 0.5);
        self.button.advance(dt, 25., 0.6);
        self.legs.advance(dt, 9., 0.7);
        for p in &mut self.plays {
            p.advance(dt, 25., 0.6);
        }
        fade(&mut self.toot, dt * 1.2);
        if self.height < 0.22
            && self.lever.value < 0.22
            && !matches!(self.handle, Handle::Steering { .. })
        {
            self.steer.target = 0.;
        }
        self.steer.advance(dt, 8., 0.75);
        fade(&mut self.hop, dt * 1.6);
        fade(&mut self.dust, dt * 1.1);
        if self.height > CRUISE {
            fade(&mut self.boost, dt);
        }
        self.fly(dt, fx);
        if self.height == 0. && self.lever.target < IGNITION {
            self.boost = 0.;
        }
        let target = if self.height == 0. && self.lever.value < IGNITION {
            0.
        } else {
            0.3 + 0.4 * self.lever.value + 1.2 * self.climb
        };
        let target = clamp(target + 0.5 * switch(self.boost > 0.));
        self.burn += (target - self.burn) * (1. - (-9. * dt).exp());
        if self.burn < 0.01 && target == 0. {
            self.burn = 0.;
        }
        self.flicker = (self.flicker + dt) % 60.;
        fade(&mut self.hum, dt);
        if self.hum == 0. && self.climb > 0.06 {
            self.hum = 0.8;
            fx.play("rumble");
        }
        self.space.advance(dt, self.flight(), fx);
    }
    fn moving(&self) -> bool {
        self.lever.value >= IGNITION
            || self.height > 0.
            || self.burn + self.dust + self.hop + self.toot > 0.
            || self.space.moving()
            || self.plays.iter().any(Spring::moving)
            || [self.lever, self.cover, self.button, self.legs, self.steer]
                .iter()
                .any(Spring::moving)
    }
    fn draw(&self, s: &mut Scene) {
        let ship = self.flight();
        s.rounded_window([3., 2., 394., 424.], 32., |s| {
            let away = 1100. * (self.height - CRUISE).max(0.);
            self.space.sky(s, ship);
            if away < 430. {
                s.horizon(away);
                s.put("rk_pad", at(0., 374. + away, -64.));
                if self.dust > 0. {
                    let t = 1. - self.dust;
                    for i in [-3., -2., -1., 1., 2., 3.] {
                        let x = 200. + i * (24. + 34. * t);
                        s.steam(
                            at(x, 388. - 16. * t + away, -33.) * scale((30. + 46. * t) / 60.),
                            0.92 * self.dust * self.dust,
                        );
                    }
                }
            }
            self.space.draw(s, ship);
            self.ship(s, ship);
            self.space.lights(s);
        });
        s.put("rk_frame", at(0., 0., 180.));
        s.put("rk_panel", at(0., 0., 215.));
        self.controls(s);
    }
}
impl Rocket {
    fn ship(&self, s: &mut Scene, ship: Flight) {
        s.group(
            at(ship.center.x, ship.center.y, 45.) * spin(ship.roll),
            |s| {
                if self.burn > 0. {
                    let wave =
                        1. + 0.09 * (self.flicker * 47.).sin() + 0.06 * (self.flicker * 83.).sin();
                    let h = 124. * self.burn * wave;
                    s.glow(
                        0xffa02c,
                        0.,
                        112. + h * 0.35,
                        -27.,
                        40. + 70. * self.burn,
                        0.7 * self.burn,
                    );
                    s.put(
                        "rk_flame",
                        at(0., 101., -20.) * size(0.6 + 0.45 * self.burn, h / 100., 1.),
                    );
                }
                for side in [-1., 1.] {
                    let (p, angle) = ship.leg(side);
                    s.put(
                        "rk_leg",
                        at(p.x, p.y, -20.) * spin(angle) * size(side, 1., 1.),
                    );
                }
                s.pearl(
                    if self.lamp { 0xc9822e } else { 0x2c1a24 },
                    Vec2::ZERO,
                    -53.,
                    36.,
                );
                s.friend(self.friend, 0., 35. - 9. * bounce(self.hop), -14., 72.);
                s.put("rk_ship", at(0., 0., 0.));
                if self.lamp {
                    for (x, y, r, a) in [
                        (0., 0., 62., 0.3),
                        (0., -94., 30., 0.9),
                        (-52., 90., 26., 0.7),
                        (52., 90., 26., 0.7),
                    ] {
                        s.glow(0xffa02c, x, y, 48., r, a);
                    }
                }
                if self.toot > 0. {
                    for i in 0..3 {
                        let t = 1. - self.toot - 0.13 * i as f32;
                        if t > 0. {
                            s.group(
                                at(0., -100., 12.)
                                    * spin(-55.)
                                    * size(120. * t / 33., 120. * t / 33., 1.),
                                |s| s.arc(110. / 360.),
                            );
                        }
                    }
                }
            },
        );
    }
    fn controls(&self, s: &mut Scene) {
        s.put(
            "boltknob",
            at(76., 612. - 142. * self.lever.value, 280.) * scale(0.89),
        );
        let down = self.legs.target == 1.;
        for (x, lit, mesh) in [
            (
                158.,
                self.lamp,
                if self.lamp { "rk_lampon" } else { "rk_lampoff" },
            ),
            (218., down, if down { "rk_legon" } else { "rk_legoff" }),
        ] {
            if lit {
                s.glow(0xffa02c, x, 482., 246., 50., 0.3);
            }
            s.put(mesh, at(x, 482., 259.) * scale(0.84));
        }
        for (i, (name, x, y)) in [
            ("rk_horn", 278., 482.),
            ("rk_grab", 338., 482.),
            ("rk_burst", 159., 586.),
            ("rk_balls", 223., 586.),
        ]
        .into_iter()
        .enumerate()
        {
            let down = self.plays[i].value;
            s.put(
                name,
                at(x, y + 3. * down, 255. - 6. * down) * scale(1. - 0.06 * down),
            );
        }
        let down = self.button.value;
        s.put(
            "rk_launch",
            at(324., 584. + 4. * down, 260. - 6. * down) * scale(0.72 * (1. - 0.05 * down)),
        );
        s.put(
            "rk_cover",
            at(324., 531., 290.) * pitch(100. * self.cover.value) * scale(0.72),
        );
    }
}
