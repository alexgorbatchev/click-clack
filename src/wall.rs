use crate::{marbles::NOTES, mechanisms::*, pinball::*, scene::*, space::bounce};
use glam::{Vec2, vec2};
use std::f32::consts::PI;

const STAR: Vec2 = vec2(344., 606.);
const MUZZLE: Vec2 = vec2(43., 560.);

#[derive(Default)]
struct Timers {
    toast: f32,
    jack: f32,
    trap: f32,
    stand: f32,
    tilt: f32,
    bell: f32,
    quiet: f32,
    reload: f32,
}

pub(crate) struct Wall {
    pub balls: Vec<Ball>,
    pub sparks: Vec<(Vec2, f32)>,
    pub tilt: Spring,
    pub recoil: Spring,
    pub bell: Spring,
    pub toast: Spring,
    pub jack: Spring,
    pub trap: Spring,
    pub star: Spring,
    pub bump: [f32; 3],
    pub fallen: [f32; 6],
    falling: [f32; 6],
    pub friend: usize,
    pub guest: usize,
    pub fan: f32,
    pub spin: f32,
    pub hop: f32,
    pub flap: f32,
    pub wave: f32,
    random: Sequence,
    hue: usize,
    wait: Timers,
    firing: bool,
    dropping: Option<Vec2>,
}

impl Default for Wall {
    fn default() -> Self {
        Self {
            balls: Vec::new(),
            sparks: Vec::new(),
            tilt: Spring::new(-1.),
            recoil: Spring::default(),
            bell: Spring::default(),
            toast: Spring::default(),
            jack: Spring::default(),
            trap: Spring::default(),
            star: Spring::default(),
            bump: [0.; 3],
            fallen: [0.; 6],
            falling: [0.; 6],
            friend: 2,
            guest: 0,
            fan: 0.,
            spin: 0.,
            hop: 0.,
            flap: 0.,
            wave: -1.,
            random: Sequence::new(29),
            hue: 0,
            wait: Timers::default(),
            firing: false,
            dropping: None,
        }
    }
}

impl Wall {
    fn drop(&mut self, pos: Vec2, fx: &mut Sounds) {
        self.dropping = Some(pos);
        let speed = self.random.unit() * 80. - 40.;
        let b = self.add(pos);
        b.velocity.x = speed;
        b.out = pos.x > 76.;
        fx.play("pop");
    }

    pub fn add(&mut self, pos: Vec2) -> &mut Ball {
        if self.balls.len() >= 12 {
            let old = self.balls.remove(0);
            self.spark(old.pos);
        }
        self.balls.push(Ball::new(self.hue, pos));
        self.hue = (self.hue + 1) % 4;
        self.balls.last_mut().expect("just added ball")
    }
    fn spark(&mut self, pos: Vec2) {
        if self.sparks.len() >= 15 {
            self.sparks.remove(0);
        }
        self.sparks.push((pos, 1.));
    }
    fn fire(&mut self, fx: &mut Sounds) {
        self.wait.reload = 0.34;
        self.recoil.speed = 16.;
        let speed = 945. + 150. * self.random.unit();
        self.add(MUZZLE).velocity.y = -speed;
        self.spark(MUZZLE - vec2(0., 14.));
        fx.play("boom");
    }
    fn flip(&mut self, side: f32, fx: &mut Sounds) {
        if side == self.tilt.target {
            return;
        }
        self.tilt.target = side;
        self.wait.tilt = 0.45;
        fx.play("slide");
    }
    fn thump(&mut self, i: usize, fx: &mut Sounds) {
        self.bump[i] = 1.;
        fx.play(NOTES[i]);
        for b in &mut self.balls {
            if b.pos.distance(BUMPS[i]) < 66. {
                b.kick(i);
            }
        }
    }
    fn push_toast(&mut self, fx: &mut Sounds) {
        if self.wait.toast > 0. {
            return;
        }
        self.wait.toast = 1.1;
        self.toast.target = 1.;
        self.toast.speed = 26.;
        fx.play("boing");
        self.throw_up(74., 186., 292., 70., 230.);
    }
    fn pop_jack(&mut self, fx: &mut Sounds) {
        if self.wait.jack > 0. {
            return;
        }
        self.wait.jack = 1.5;
        if self.jack.value < 0.1 {
            self.friend = (self.friend + 1) % 4;
        }
        self.jack.target = 1.;
        self.jack.speed = 22.;
        fx.play("boing");
        self.throw_up(280., 386., 306., -80., -250.);
    }
    fn throw_up(&mut self, left: f32, right: f32, top: f32, slow: f32, fast: f32) {
        for b in &mut self.balls {
            if !(left..=right).contains(&b.pos.x) || !(top - 46. ..=top).contains(&b.pos.y) {
                continue;
            }
            b.velocity.y = -430. - 160. * self.random.unit();
            b.velocity.x = slow + (fast - slow) * self.random.unit();
        }
    }
    fn blow(&mut self, fx: &mut Sounds) {
        if self.fan < 0.5 {
            fx.play("whirr");
        }
        self.fan = 3.2;
    }
    fn cheer(&mut self) {
        if self.hop == 0. {
            self.guest = (self.guest + 1) % 4;
        }
        self.hop = 1.;
    }
    fn ring(&mut self, fx: &mut Sounds) {
        self.wait.bell = 0.3;
        self.bell.speed = 640.;
        fx.play("bell");
        self.cheer();
    }
    fn topple(&mut self, first: usize, fx: &mut Sounds) {
        if self.fallen[first] > 0.9 {
            self.wait.stand = 0.01;
        } else if self.falling[first] == 0. {
            self.falling[first] = 1.4;
            fx.play("click");
        }
    }
    fn open_trap(&mut self, fx: &mut Sounds) {
        if self.wait.trap > 0. {
            return;
        }
        self.wait.trap = 0.9;
        self.trap.target = 1.;
        fx.play("slide");
    }

    fn chorus(&mut self, dt: f32, fx: &mut Sounds) {
        let before = (self.wave / 0.13) as usize;
        self.wave += dt;
        let now = (self.wave / 0.13) as usize;
        if now == before && self.wave > dt {
            return;
        }
        if matches!(now, 0 | 3 | 6) {
            self.fire(fx);
        }
        match now {
            1 => self.flip(-self.tilt.target, fx),
            2..=4 => self.thump(now - 2, fx),
            5 => self.pop_jack(fx),
            7 => self.push_toast(fx),
            8 => self.blow(fx),
            9 => self.topple(0, fx),
            10 => self.open_trap(fx),
            11.. => self.wave = -1.,
            _ => {}
        }
    }
    fn dominoes(&mut self, dt: f32, fx: &mut Sounds) {
        let mut still = true;
        for i in 0..6 {
            if self.falling[i] <= 0. {
                continue;
            }
            still = false;
            let before = self.fallen[i];
            self.falling[i] += dt * 30. * (0.25 + before);
            self.fallen[i] = (before + dt * self.falling[i]).min(1.);
            if before < 0.3 && self.fallen[i] >= 0.3 {
                if i == 5 {
                    self.ring(fx);
                } else {
                    self.topple(i + 1, fx);
                }
            }
            if self.fallen[i] == 1. {
                self.falling[i] = 0.;
            }
        }
        if self.fallen == [0.; 6] {
            self.wait.stand = 0.;
        } else if !still {
            self.wait.stand = 1.8;
        } else if self.wait.stand > 0. {
            fade(&mut self.wait.stand, dt);
            if self.wait.stand == 0. {
                fx.play("ratchet");
            }
        } else if let Some(tile) = self.fallen.iter_mut().rev().find(|t| **t > 0.) {
            fade(tile, dt * 7.);
        }
    }
}
impl Wall {
    fn roll(&mut self, index: usize, dt: f32, fx: &mut Sounds) -> bool {
        let ball = &mut self.balls[index];
        ball.travel(dt, self.fan, self.trap.value, &mut self.flap);
        if let Some(side) = ball.seesaw(self.tilt)
            && self.wait.tilt == 0.
        {
            self.flip(side, fx);
        }
        for (i, bumper) in BUMPS.iter().enumerate() {
            if self.balls[index].pos.distance(*bumper) < 38. {
                self.balls[index].kick(i);
                if self.bump[i] < 0.7 {
                    self.thump(i, fx);
                }
            }
        }
        if self.balls[index].hit(FAN, FAN, 34.) > 0. && self.fan < 1. {
            self.blow(fx);
        }
        if self.balls[index].loud() && self.wait.quiet == 0. {
            self.wait.quiet = 0.07;
            fx.play("tap");
        }
        let pos = self.balls[index].pos;
        if pos.distance(BELL) < 30. && self.wait.bell == 0. {
            self.ring(fx);
        }
        let Vec2 { x, y } = pos;
        if y > 420. && y < 480. && x > 92. && x < 246. {
            let near = tile_at(x);
            if self.fallen[near] == 0. && self.balls[index].velocity.length() > 30. {
                self.topple(near, fx);
            }
        }
        if y > 268. && y < 292. && x > 78. && x < 176. {
            self.push_toast(fx);
        }
        if y > 282. && y < 306. && x > 290. {
            self.pop_jack(fx);
        }
        let ball = &mut self.balls[index];
        ball.idle = if ball.velocity.length() < 26. {
            ball.idle + dt
        } else {
            0.
        };
        let pocket = y > 500. && x > 184. && x < 306. && self.trap.value < 0.3;
        if ball.idle > 0.8 && !pocket {
            ball.velocity = vec2(self.random.unit() * 260. - 130., -190.);
            ball.idle = 0.;
        }
        if x < 68. && y > MUZZLE.y - 6. && ball.velocity.y > 0. {
            return false;
        }
        x > 92. || y < 612.
    }
}
fn tile_at(x: f32) -> usize {
    (((x - 104.) / 26.).round() as usize).min(5)
}

impl Toy for Wall {
    fn press(&mut self, p: Vec2, fx: &mut Sounds) {
        let Vec2 { x, y } = p;
        if p.distance(STAR) < 52. {
            self.star.target = 1.;
            self.star.speed = 15.;
            self.wave = 0.;
            fx.play("chime");
        } else if x < 76. && y > 470. {
            self.firing = true;
            self.fire(fx);
        } else if y > 502. && y < 588. && x < 184. {
            self.cheer();
            fx.play("pop");
        } else if y > 512. && x > 184. && x < 300. {
            self.open_trap(fx);
        } else if p.distance(FAN) < 50. {
            self.blow(fx);
        } else if y > 280. && y < 372. && x > 74. && x < 184. {
            self.push_toast(fx);
        } else if y > 262. && y < 388. && x > 284. {
            self.pop_jack(fx);
        } else if y > 404. && y < 486. && x < 256. {
            self.topple(tile_at(x), fx);
        } else if y > 410. && y < 490. {
            self.ring(fx);
        } else if (x - SEE.x).abs() < 92. && (y - SEE.y).abs() < 38. {
            self.flip(-self.tilt.target, fx);
        } else if let Some(i) = BUMPS.iter().position(|b| p.distance(*b) < 38.) {
            self.thump(i, fx);
        } else {
            self.drop(p, fx);
        }
    }
    fn drag(&mut self, h: Touch, fx: &mut Sounds) {
        let Vec2 { x, y } = h.point;
        if let Some(last) = self.dropping
            && x > 0.
            && x < 400.
            && y > 0.
            && y < 640.
            && last.distance(h.point) > 62.
        {
            self.drop(h.point, fx);
        }
    }
    fn release(&mut self, _: Touch, _: bool, _: &mut Sounds) {
        self.firing = false;
        self.dropping = None;
        self.star.target = 0.;
    }
    fn advance(&mut self, dt: f32, fx: &mut Sounds) {
        self.tilt.advance(dt, 15., 0.5);
        self.recoil.advance(dt, 24., 0.4);
        self.bell.advance(dt, 16., 0.18);
        self.toast.advance(dt, 17., 0.36);
        self.jack.advance(dt, 15., 0.22);
        self.trap.advance(dt, 17., 0.6);
        self.star.advance(dt, 25., 0.6);
        for b in &mut self.bump {
            fade(b, dt * 3.);
        }
        fade(&mut self.hop, dt * 1.4);
        fade(&mut self.flap, dt * 2.5);
        for wait in [
            &mut self.wait.quiet,
            &mut self.wait.tilt,
            &mut self.wait.bell,
            &mut self.wait.reload,
        ] {
            fade(wait, dt);
        }
        if self.firing && self.wait.reload == 0. {
            self.fire(fx);
        }
        for (wait, close, control) in [
            (&mut self.wait.toast, 0.4, &mut self.toast),
            (&mut self.wait.jack, 0.5, &mut self.jack),
            (&mut self.wait.trap, 0.25, &mut self.trap),
        ] {
            if *wait > 0. {
                fade(wait, dt);
                if *wait < close {
                    control.target = 0.;
                }
            }
        }
        fade(&mut self.fan, dt);
        self.spin = (self.spin + dt * 900. * clamp(self.fan)) % 360.;
        self.sparks.retain_mut(|(_, left)| {
            *left -= dt * 2.2;
            *left > 0.
        });
        self.dominoes(dt, fx);
        if self.wave >= 0. {
            self.chorus(dt, fx);
        }
        let mut waiting = 0;
        let mut late = false;
        for i in (0..self.balls.len()).rev() {
            if !self.roll(i, dt, fx) {
                self.balls.remove(i);
                self.recoil.speed += 5.;
                continue;
            }
            let b = &self.balls[i];
            if b.pos.y > 500. && b.pos.y < 550. && b.pos.x > 188. && b.idle > 0.2 {
                waiting += 1;
                late |= b.idle > 2.5;
            }
        }
        if waiting >= 4 || late {
            self.open_trap(fx);
        }
        collide(&mut self.balls);
    }
    fn moving(&self) -> bool {
        !self.balls.is_empty()
            || !self.sparks.is_empty()
            || self.firing
            || self.wave >= 0.
            || self.fan + self.hop + self.flap > 0.
            || self.bump != [0.; 3]
            || self.fallen != [0.; 6]
            || self.falling != [0.; 6]
            || self.wait.toast + self.wait.jack + self.wait.trap > 0.
            || [
                self.tilt,
                self.recoil,
                self.bell,
                self.toast,
                self.jack,
                self.trap,
                self.star,
            ]
            .iter()
            .any(Spring::moving)
    }
    fn draw(&self, s: &mut Scene) {
        s.put("wl_back", at(0., 0., -32.));
        // Clip beneath the brass rim, including the ears at the top of a hop.
        s.rounded_window([90., 507., 76., 76.], 38., |s| {
            s.friend(self.guest, 128., 583. - bounce(self.hop) * 12., 0., 78.);
        });
        s.put("wl_ring", at(128., 545., 20.));
        self.row(s);
        self.appliances(s);
        for (x, side) in [(195., 1.), (297., -1.)] {
            s.put(
                "wl_trap",
                at(x, 550., 22.) * size(side, 1., 1.) * spin(82. * self.trap.value),
            );
        }
        s.put(
            "wl_flap",
            at(76., 24., 16.) * spin(-62. * self.flap * self.flap),
        );
        for (i, p) in BUMPS.into_iter().enumerate() {
            let lit = self.bump[i];
            let r = 29. + 5. * lit * (lit * PI).sin();
            s.glow(GOLD, p.x, p.y, 1., 66., 0.8 * lit);
            s.put(
                ["wl_bump_red", "wl_bump_sun", "wl_bump_sky"][i],
                at(p.x, p.y, 29.) * scale(r / 29.),
            );
            s.glow(GOLD, p.x, p.y, 64., 34., 0.6 * lit);
        }
        s.put(
            "wl_plank",
            at(SEE.x, SEE.y, 24.) * spin(15. * self.tilt.value),
        );
        s.put("pivot", at(SEE.x, SEE.y, 49.) * scale(0.62));
        for b in &self.balls {
            s.marble(b.color, b.pos, 120., RADIUS);
            s.put(
                "star",
                at(b.pos.x, b.pos.y, 132.) * spin(b.rotation) * at(5., -1., 0.) * scale(0.16),
            );
        }
        s.put(
            "wl_cannon",
            at(43., 599. + 12. * clamp(self.recoil.value.abs()), 157.),
        );
        if self.wave >= 0. {
            s.glow(GOLD, STAR.x, STAR.y, 118., 90., 0.6);
        }
        s.put(
            "wl_star",
            at(
                STAR.x,
                STAR.y + 4. * self.star.value,
                150. - 5. * self.star.value,
            ) * scale(0.88 - 0.05 * self.star.value),
        );
        for &(p, left) in &self.sparks {
            let t = 1. - left;
            s.tint(
                "puff",
                at(p.x, p.y - 12. * t, 192.) * scale((26. + 34. * t) / 60.),
                color(0xffffff, 0.86 * left),
            );
        }
    }
}
impl Wall {
    fn row(&self, s: &mut Scene) {
        s.group(at(78., 459., 36.) * spin(6.), |s| {
            for (i, &t) in self.fallen.iter().enumerate() {
                let lean = if i == 5 { 84. } else { 66. };
                let pivot = at(32. + 26. * i as f32, 0., -3. * i as f32);
                s.put(
                    ["wl_tile0", "wl_tile1", "wl_tile2", "wl_tile3"][i % 4],
                    pivot * spin(lean * t * t) * at(-6., -25., 0.),
                );
            }
        });
        s.put("wl_fan", at(FAN.x, FAN.y, 19.) * spin(self.spin));
        s.put("wl_cage", at(FAN.x, FAN.y, 41.));
        let gust = clamp(self.fan);
        if gust > 0. {
            for i in 0..6 {
                let i = i as f32;
                let t = (self.fan * 1.7 + i * 0.37) % 1.;
                let y = 404. + 13. * i + 4. * (t * 9. + i).sin();
                s.tint(
                    "puff",
                    at(117. + 205. * t, y, 85.) * size(0.55, 0.22, 0.3),
                    color(0xffffff, 0.59 * gust * (PI * t).sin()),
                );
            }
        }
        let ring = clamp(self.bell.speed.abs() / 640.);
        if ring > 0.03 {
            s.glow(GOLD, BELL.x, BELL.y, 2., 52., 0.6 * ring);
        }
        s.put(
            "sb_gong",
            at(BELL.x, 422., 32.) * spin(self.bell.value) * scale(0.86),
        );
    }

    fn appliances(&self, s: &mut Scene) {
        let up = self.toast.value;
        for (x, lift) in [(104., 42.), (148., 36.)] {
            s.put("wl_toast", at(x, 306. - lift * up, 14.));
        }
        s.put("wl_toaster", at(126., 325., 42.));
        s.put("wl_lever", at(150., 341. - 18. * clamp(up), 72.));
        let up = self.jack.value.max(0.);
        s.put("wl_lid", at(381., 304., 26.) * spin(84. * clamp(up * 1.6)));
        if up > 0.02 {
            let top = 308. - 48. * up;
            s.window([270., 120., 122., 192.], |s| {
                s.put(
                    "wl_coil",
                    at(332., (top + 330.) * 0.5, 33.) * size(1., (330. - top) / 90., 1.),
                );
                s.friend(self.friend, 332., top + 12., 56., 72.);
            });
        }
        s.put("wl_box", at(340., 341., 67.));
    }
}
