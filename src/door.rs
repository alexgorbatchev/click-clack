use crate::{mechanisms::*, scene::*};
use glam::Vec2;

#[derive(Default)]
enum Grip {
    Bolt(f32),
    Key(f32),
    Handle(f32),
    #[default]
    None,
}

pub(crate) struct Door {
    pub bolt: Spring,
    pub key: Spring,
    pub swing: Spring,
    pub pull: Spring,
    pub friend: usize,
    pub shake: f32,
    pub peek: f32,
    pub revealed: bool,
    grip: Grip,
}

impl Default for Door {
    fn default() -> Self {
        Self {
            bolt: Spring::new(1.),
            key: Spring::new(1.),
            swing: Spring::default(),
            pull: Spring::default(),
            friend: 0,
            shake: 0.,
            peek: 0.,
            revealed: false,
            grip: Grip::None,
        }
    }
}

impl Door {
    fn locked(&self) -> bool {
        self.bolt.target > 0.04 || self.key.target > 0.04
    }
    fn grab(&mut self) {
        self.grip = Grip::Handle(self.swing.value);
        self.pull.target = 1.;
    }
    fn close(&mut self, fx: &mut Sounds) {
        if self.revealed {
            self.friend = (self.friend + 1) % 4;
        }
        self.revealed = false;
        self.peek = 0.42;
        fx.play("click");
    }
}

impl Toy for Door {
    fn press(&mut self, p: Vec2, fx: &mut Sounds) {
        if self.swing.value > 0. || self.swing.target > 0. {
            self.grab();
        } else if p.y < 300. {
            self.peek = 0.65;
            fx.play("knock");
        } else if p.y < 446. {
            self.grip = Grip::Bolt(self.bolt.value);
        } else if p.x < 184. {
            self.grip = Grip::Key(self.key.value);
        } else if self.locked() {
            self.shake = 0.5;
            self.pull.speed = 20.;
            fx.play("rattle");
        } else {
            self.grab();
        }
    }
    fn drag(&mut self, hand: Touch, _: &mut Sounds) {
        let d = hand.delta();
        match self.grip {
            Grip::Bolt(start) => self.bolt.set(clamp(start + d.x / 106.)),
            Grip::Key(start) => self.key.set(clamp(start + (d.y - d.x) / 90.)),
            Grip::Handle(start) => {
                self.swing.set(clamp(start - d.x / 235.));
                self.revealed |= self.swing.value > 0.55;
            }
            Grip::None => {}
        }
    }
    fn release(&mut self, hand: Touch, cancel: bool, fx: &mut Sounds) {
        match std::mem::take(&mut self.grip) {
            Grip::Bolt(_) if !cancel => self.bolt.settle(hand.moved, fx),
            Grip::Key(_) if !cancel => self.key.settle(hand.moved, fx),
            Grip::Handle(_) => {
                self.pull.target = 0.;
                self.swing.target = if hand.moved || cancel {
                    switch(self.swing.value > 0.5)
                } else {
                    1. - self.swing.target
                };
                if !cancel {
                    fx.play(if self.swing.target == 1. {
                        "chime"
                    } else {
                        "knock"
                    });
                }
                if self.swing.value == 0. && self.swing.target == 0. && self.revealed {
                    self.close(fx);
                }
            }
            _ => {}
        }
    }
    fn advance(&mut self, dt: f32, fx: &mut Sounds) {
        fade(&mut self.shake, dt);
        fade(&mut self.peek, dt);
        self.bolt.advance(dt, 20., 0.68);
        self.key.advance(dt, 18., 0.63);
        self.pull.advance(dt, 25., 0.56);
        if matches!(self.grip, Grip::Handle(_)) || self.bolt.value > 0.05 || self.key.value > 0.05 {
            return;
        }
        let last = self.swing.value;
        self.swing.advance(dt, 4.95, 0.66);
        self.revealed |= self.swing.value > 0.55;
        if self.swing.value >= 1. && self.swing.target == 1. {
            self.swing.set(1.);
        }
        if last > 0. && self.swing.value <= 0. && self.swing.target == 0. {
            self.swing.set(0.);
            self.close(fx);
        }
    }
    fn moving(&self) -> bool {
        self.shake + self.peek > 0.
            || self.pull.moving()
            || self.key.moving()
            || self.bolt.moving()
            || (!matches!(self.grip, Grip::Handle(_)) && self.swing.moving())
    }
    fn draw(&self, s: &mut Scene) {
        let t = clamp(self.swing.value);
        s.put("doorframe", at(0., 0., -15.));
        let reveal = ease((t - 0.18) * 1.45);
        for i in [-1f32, 0., 1.] {
            let factor = if i == 0. { 1. } else { 0.69 };
            s.put(
                "star",
                at(200. + i * 59., 74. + i.abs() * 6., 3.) * scale(factor * reveal),
            );
        }
        let hop = (self.peek * 19.).sin().abs() * self.peek * 14.;
        let down = ease((t - 0.1) * 1.7);
        s.friend(
            self.friend,
            200. + 36. * down,
            283. + 156. * down - hop,
            -14.,
            234. + 30. * down,
        );

        // The barrel sits in front of the panel. Every piece of hardware follows
        // one rigid transform, including the back of the handle and the bolt.
        let hinge = at(27., 0., 86.) * yaw(-79. * t);
        s.group(hinge * at(-27., 0., -60.), |s| {
            let jiggle = (self.shake * 61.).sin() * self.shake * 9.;
            let locked = self.key.target > 0.04;
            let x = 89. + 106. * self.bolt.value + jiggle;
            let turn = 90. * self.key.value + if locked { jiggle } else { 0. };
            let lift = self.pull.value;
            s.put("leaf", at(0., 0., 0.));
            s.put(
                if locked { "locked" } else { "unlocked" },
                at(116., 460., 19.),
            );
            s.put("key", at(116., 545., 40.) * spin(turn));
            s.put("boltrod", at(x, 372., 24.));
            s.put("boltknob", at(x - 4., 371., 54.) * size(1., 1., 0.8));
            s.put("sleeve", at(0., 0., 0.));
            s.put(
                "pull",
                at(269. + jiggle, 521. - 5. * lift, 31. + 6. * lift) * pitch(5. * lift),
            );
        });
        for y in [98., 578.] {
            s.put("strap", hinge * at(0., y, 0.) * yaw(90.));
            s.put("hinge", at(0., y, 61.));
        }
        s.put("keeper", at(0., 0., 26.));
    }
}
