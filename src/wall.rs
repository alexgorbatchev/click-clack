use crate::{marbles::NOTES, mechanisms::*, physics::Ball, pinball::*, scene::*, space::bounce};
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
    pub table: Table,
    pub balls: Vec<Shot>,
    pub sparks: Vec<(Vec2, f32)>,
    tilt: f32,
    pub recoil: Spring,
    struck: bool,
    pub star: Spring,
    pub bump: [f32; 3],
    resetting: bool,
    repeat: Option<usize>,
    pub friend: usize,
    pub guest: usize,
    pub fan: f32,
    pub spin: f32,
    pub hop: f32,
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
            table: Table::default(),
            balls: Vec::new(),
            sparks: Vec::new(),
            tilt: -1.,
            recoil: Spring::default(),
            struck: false,
            star: Spring::default(),
            bump: [0.; 3],
            resetting: false,
            repeat: None,
            friend: 2,
            guest: 0,
            fan: 0.,
            spin: 0.,
            hop: 0.,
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
        if let Some(p) = self.table.drop_point(pos) {
            let speed = self.random.unit() * 80. - 40.;
            self.add(p, vec2(speed, 0.));
            fx.play("pop");
        }
    }

    fn add(&mut self, pos: Vec2, velocity: Vec2) {
        if self.balls.len() >= 12 {
            let old = self.balls.remove(0);
            self.spark(old.ball.center(&self.table.world));
            self.table.world.remove_body(old.ball.body);
        }
        self.balls.push(Shot {
            ball: Ball::new(&mut self.table.world, self.hue, pos, velocity, RADIUS, 0.42),
            idle: 0.,
            age: 0.,
            ringing: false,
            returning: false,
        });
        self.hue = (self.hue + 1) % 4;
    }
    fn spark(&mut self, pos: Vec2) {
        if self.sparks.len() >= 15 {
            self.sparks.remove(0);
        }
        self.sparks.push((pos, 1.));
    }
    fn fire(&mut self, fx: &mut Sounds) {
        self.wait.reload = 0.34;
        // A tap and the star sequence can fire in the same frame.
        let Some(start) = self.table.drop_point(MUZZLE) else {
            return;
        };
        self.recoil.speed = 16.;
        let speed = 945. + 150. * self.random.unit();
        self.add(start, vec2(0., -speed));
        self.spark(MUZZLE - vec2(0., 14.));
        fx.play("boom");
    }
    fn flip(&mut self, side: f32, fx: &mut Sounds) {
        if side == self.tilt {
            return;
        }
        self.tilt = side;
        self.table
            .seesaw
            .drive(&mut self.table.world, side * TILT, 240., 16.);
        self.wait.tilt = 0.45;
        fx.play("slide");
    }
    fn thump(&mut self, i: usize, fx: &mut Sounds) {
        self.bump[i] = 1.;
        fx.play(NOTES[i]);
        for shot in &self.balls {
            let body = &mut self.table.world.bodies[shot.ball.body];
            let offset = body.translation() - BUMPS[i];
            if offset.length() < 66. {
                let n = offset.normalize_or_zero();
                let impulse = (400. - body.linvel().dot(n)).max(0.);
                body.apply_impulse(impulse * n, true);
            }
        }
    }
    fn push_toast(&mut self, fx: &mut Sounds) {
        if self.wait.toast > 0. {
            return;
        }
        self.wait.toast = 1.1;
        self.table.toast.raise(&mut self.table.world, true);
        fx.play("boing");
    }
    fn pop_jack(&mut self, fx: &mut Sounds) {
        if self.wait.jack > 0. {
            return;
        }
        self.wait.jack = 1.5;
        if self.table.guest.extension(&self.table.world) < 0.1 {
            self.friend = (self.friend + 1) % 4;
        }
        self.table.lid.drive(&mut self.table.world, 84., 1750., 68.);
        self.table.guest.raise(&mut self.table.world, true);
        fx.play("boing");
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
        fx.play("bell");
        self.cheer();
    }
    fn topple(&mut self, first: usize, fx: &mut Sounds) {
        if self.table.leans()[first] > 20. {
            self.wait.stand = 0.01;
        } else if self.resetting {
            // A tile can look upright before all six pins are free.
            self.repeat = Some(first);
        } else {
            let tile = self.table.tiles[first];
            self.table.world.bodies[tile.body].apply_torque_impulse(1700., true);
            fx.play("click");
        }
    }
    fn open_trap(&mut self, fx: &mut Sounds) {
        if self.wait.trap > 0. {
            return;
        }
        self.wait.trap = 0.9;
        self.table.trap(true);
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
            1 => self.flip(-self.tilt, fx),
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
    fn dominoes(&mut self, before: [f32; 6], dt: f32, fx: &mut Sounds) {
        let angles = self.table.leans();
        if self.resetting {
            if angles.iter().all(|v| *v < 1.) {
                for tile in self.table.tiles {
                    tile.free(&mut self.table.world);
                }
                self.resetting = false;
                self.struck = false;
                if let Some(first) = self.repeat.take() {
                    self.topple(first, fx);
                }
            }
            return;
        }
        // Only the tapped tile receives a push. A neighbour must actually
        // knock the next tile over before its click (or the bell) sounds.
        for (i, angle) in angles.into_iter().enumerate() {
            // A glancing shot can leave a tile off its stop without
            // knocking it over. Reset the row without ringing the bell.
            if before[i] < 1. && angle >= 1. {
                self.wait.stand = 1.8;
            }
            if before[i] < 18. && angle >= 18. {
                self.wait.stand = 1.8;
                if i != 5 {
                    fx.play("click");
                }
            }
        }
        if !self.struck && self.table.strikes_bell() {
            self.struck = true;
            self.ring(fx);
        }
        if self.wait.stand > 0. {
            fade(&mut self.wait.stand, dt);
            if self.wait.stand == 0. && angles.iter().any(|angle| *angle >= 1.) {
                self.resetting = true;
                for tile in self.table.tiles {
                    tile.drive(&mut self.table.world, SLOPE, 280., 31.);
                }
                fx.play("ratchet");
            }
        }
    }

    fn react(&mut self, hits: Hits, fx: &mut Sounds) {
        if let Some(side) = hits.flip
            && self.wait.tilt == 0.
        {
            self.flip(side, fx);
        }
        for (i, hit) in hits.bumped.into_iter().enumerate() {
            if hit && self.bump[i] < 0.7 {
                self.thump(i, fx);
            }
        }
        if hits.fan && self.fan < 1. {
            self.blow(fx);
        }
        if hits.loud && self.wait.quiet == 0. {
            self.wait.quiet = 0.07;
            fx.play("tap");
        }
        if hits.bell && self.wait.bell == 0. {
            self.ring(fx);
        }
        if hits.toast {
            self.push_toast(fx);
        }
        if hits.jack {
            self.pop_jack(fx);
        }
    }

    fn roll(&mut self, dt: f32, fx: &mut Sounds) {
        if dt <= 0.
            || (self.balls.is_empty()
                && !self.table.moving()
                && self.wait.stand == 0.
                && !self.resetting)
        {
            return;
        }
        let angles = self.table.leans();
        let world = &mut self.table.world;
        if self.fan > 0. {
            for shot in &self.balls {
                let body = &mut world.bodies[shot.ball.body];
                let p = body.translation();
                if (392. ..486.).contains(&p.y) && p.x < 330. {
                    let gust = dt * 1500. * clamp(self.fan) * (0.4 + 0.6 * p.x / 330.);
                    body.apply_impulse(vec2(-gust, 0.), true);
                }
            }
        }
        world.integration_parameters.dt = dt;
        world.step();
        self.dominoes(angles, dt, fx);
        let mut hits = Hits::default();
        let mut waiting = 0;
        let mut late = false;
        let closed = self.table.doors[0].degrees(&self.table.world) < 25.;
        for i in (0..self.balls.len()).rev() {
            let shot = &mut self.balls[i];
            self.table.hit(shot, self.tilt, &mut hits);
            self.table.enter_return(shot);
            let body = &self.table.world.bodies[shot.ball.body];
            let p = body.translation();
            shot.age += dt;
            let resting = body.linvel().length() < 26.;
            shot.idle = if resting { shot.idle + dt } else { 0. };
            let pocket = closed && (500. ..550.).contains(&p.y) && (188. ..306.).contains(&p.x);
            if pocket && shot.idle > 0.2 {
                waiting += 1;
                late |= shot.idle > 2.5;
            }
            let returned = (p.x < 68. && p.y > MUZZLE.y - 6. && body.linvel().y > 0.)
                || (p.x < 92. && p.y > 612.);
            if returned || shot.age > 30. || (shot.idle > 3. && !pocket) {
                self.table.world.remove_body(shot.ball.body);
                self.balls.remove(i);
                if returned {
                    self.recoil.speed += 5.;
                } else {
                    self.spark(p);
                }
            }
        }
        if waiting >= 4 || late {
            self.open_trap(fx);
        }
        self.react(hits, fx);
    }
}
fn tile_at(x: f32) -> usize {
    (((x - ROW.x - FIRST_PIN - TILE.x) / PITCH).round() as usize).min(5)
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
            self.table.world.bodies[self.table.bell.body].set_angvel(-7., true);
            self.ring(fx);
        } else if (x - SEE.x).abs() < 92. && (y - SEE.y).abs() < 38. {
            self.flip(-self.tilt, fx);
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
        self.recoil.advance(dt, 24., 0.4);
        self.star.advance(dt, 25., 0.6);
        for b in &mut self.bump {
            fade(b, dt * 3.);
        }
        fade(&mut self.hop, dt * 1.4);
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
        if self.wait.toast > 0.4 && self.wait.toast - dt <= 0.4 {
            self.table.toast.raise(&mut self.table.world, false);
        }
        if self.wait.jack > 0.5 && self.wait.jack - dt <= 0.5 {
            self.table.guest.raise(&mut self.table.world, false);
        }
        if self.wait.jack > 0.35 && self.wait.jack - dt <= 0.35 {
            self.table.lid.drive(&mut self.table.world, 0., 600., 38.);
        }
        fade(&mut self.wait.toast, dt);
        fade(&mut self.wait.jack, dt);
        let open = self.wait.trap > 0.25;
        fade(&mut self.wait.trap, dt);
        if open && self.wait.trap <= 0.25 {
            // A ball rolling off the hinge may trail the others. Let it
            // clear the lip before the motor starts lifting the doors.
            if self.balls.iter().any(|shot| {
                let p = shot.ball.center(&self.table.world);
                !shot.returning && (188. ..300.).contains(&p.x) && p.y >= 530.
            }) {
                self.wait.trap = 0.35;
            } else {
                self.table.trap(false);
            }
        }
        fade(&mut self.fan, dt);
        self.spin = (self.spin + dt * 900. * clamp(self.fan)) % 360.;
        self.sparks.retain_mut(|(_, left)| {
            *left -= dt * 2.2;
            *left > 0.
        });
        if self.wave >= 0. && dt > 0. {
            self.chorus(dt, fx);
        }
        self.roll(dt, fx);
    }
    fn moving(&self) -> bool {
        !self.balls.is_empty()
            || !self.sparks.is_empty()
            || self.firing
            || self.wave >= 0.
            || self.fan + self.hop > 0.
            || self.bump != [0.; 3]
            || self.table.moving()
            || self.resetting
            || self.wait.stand + self.wait.toast + self.wait.jack + self.wait.trap > 0.
            || [self.recoil, self.star].iter().any(Spring::moving)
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
        let world = &self.table.world;
        for (i, p) in TRAP.into_iter().enumerate() {
            let side = if i == 0 { 1. } else { -1. };
            s.put(
                "wl_trap",
                at(p.x, p.y, 22.) * spin(self.table.doors[i].degrees(world)) * size(side, 1., 1.),
            );
        }
        s.put(
            "wl_flap",
            at(FLAP.x, FLAP.y, 16.) * spin(self.table.flap.degrees(world)),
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
            at(SEE.x, SEE.y, 24.) * spin(self.table.seesaw.degrees(world)),
        );
        s.put("pivot", at(SEE.x, SEE.y, 49.) * scale(0.62));
        for shot in &self.balls {
            let p = shot.ball.center(world);
            let spin_deg = world.bodies[shot.ball.body].rotation().angle().to_degrees();
            let z = if shot.returning { -7. } else { 120. };
            s.marble(shot.ball.color, p, z, RADIUS);
            s.put(
                "star",
                at(p.x, p.y, z + RADIUS) * spin(spin_deg) * at(5., -1., 0.) * scale(0.16),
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
        s.group(at(ROW.x, ROW.y, 36.) * spin(SLOPE), |s| {
            for (i, lean) in self.table.leans().into_iter().enumerate() {
                let pivot = at(tile_pin(i), 0., -3. * i as f32);
                s.put(
                    ["wl_tile0", "wl_tile1", "wl_tile2", "wl_tile3"][i % 4],
                    pivot * spin(lean) * at(TILE.x, TILE.y, 0.),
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
        let bell = &self.table.world.bodies[self.table.bell.body];
        let ring = clamp(bell.angvel().abs() / 7. + self.wait.bell * 3.);
        if ring > 0.03 {
            s.glow(GOLD, BELL.x, BELL.y + 24., 2., 52., 0.6 * ring);
        }
        s.put(
            "sb_gong",
            at(BELL.x, BELL.y, 32.)
                * spin(self.table.bell.degrees(&self.table.world))
                * scale(BELL_SCALE),
        );
    }

    fn appliances(&self, s: &mut Scene) {
        let world = &self.table.world;
        let up = self.table.toast.extension(world);
        for offset in SLICES {
            let p = self.table.toast.position(world) + offset;
            s.put("wl_toast", at(p.x, p.y, 14.));
        }
        s.put("wl_toaster", at(126., 325., 42.));
        s.put("wl_lever", at(150., 341. - 18. * clamp(up), 72.));
        s.put(
            "wl_lid",
            at(LID.x, LID.y, 26.) * spin(self.table.lid.degrees(world)),
        );
        if self.table.guest.extension(world) > 0.02 {
            let top = self.table.guest.position(world).y - 12.;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_restack_releases_the_row_for_the_next_tap() {
        for fps in [30, 60, 90, 120, 144] {
            let mut wall = Wall::default();
            let mut fx = Sounds::default();
            for start in [0, 0, 3, 5, 0] {
                fx.cues.clear();
                let touch = vec2(ROW.x + tile_pin(start) + TILE.x, 440.);
                wall.press(touch, &mut fx);
                wall.release(Touch::new(touch), false, &mut fx);
                let mut peak = [0_f32; 6];
                for frame in 0..fps * 6 {
                    wall.step(1. / fps as f32, &mut fx);
                    for (value, angle) in peak.iter_mut().zip(wall.table.leans()) {
                        *value = value.max(angle);
                    }
                    if frame > 0 && !wall.moving() {
                        break;
                    }
                }
                assert!(
                    peak[start..].iter().all(|v| *v > 25.),
                    "{fps}Hz from {start}: {peak:?}"
                );
                assert!(
                    peak[..start].iter().all(|v| *v < 1.),
                    "{fps}Hz from {start}: {peak:?}"
                );
                assert_eq!(
                    fx.cues.iter().filter(|cue| cue.0 == "bell").count(),
                    1,
                    "{fps}Hz from {start}: {peak:?}"
                );
                assert!(wall.table.leans().iter().all(|v| v.abs() < 1.));
                assert!(!wall.moving());
            }
        }
    }

    #[test]
    fn tapping_as_the_tiles_stand_starts_one_more_cascade() {
        let mut wall = Wall::default();
        let mut fx = Sounds::default();
        let tap = vec2(104., 440.);
        wall.press(tap, &mut fx);
        for _ in 0..480 {
            wall.step(1. / 120., &mut fx);
            if wall.resetting && wall.table.leans()[0] < 8. {
                wall.press(tap, &mut fx);
                break;
            }
        }
        wall.step(5., &mut fx);
        assert_eq!(fx.cues.iter().filter(|cue| cue.0 == "bell").count(), 2);
        assert!(wall.table.bell.degrees(&wall.table.world).abs() < 1.);
        assert!(!wall.moving());
    }

    #[test]
    fn the_last_tile_must_touch_and_move_the_bell_to_ring_it() {
        for enabled in [true, false] {
            let mut wall = Wall::default();
            let mut fx = Sounds::default();
            wall.table.world.bodies[wall.table.bell.body].set_enabled(enabled);
            wall.topple(5, &mut fx);
            let mut swing = 0_f32;
            for _ in 0..180 {
                fx.cues.clear();
                wall.step(1. / 120., &mut fx);
                let table = &wall.table;
                let world = &table.world;
                if fx.cues.iter().any(|cue| cue.0 == "bell") {
                    assert!(enabled && table.strikes_bell());
                }
                if enabled {
                    swing = swing.max(table.bell.degrees(world).abs());
                    let tile = &world.colliders[table.tiles[5].collider(world)];
                    let bell = &world.colliders[table.bell.collider(world)];
                    if let Some(contact) = rapier2d::parry::query::contact(
                        tile.position(),
                        tile.shape(),
                        bell.position(),
                        bell.shape(),
                        0.,
                    )
                    .unwrap()
                    {
                        assert!(contact.dist >= -1., "overlap {}", -contact.dist);
                    }
                }
            }
            assert_eq!(wall.struck, enabled);
            assert_eq!(swing > 6., enabled);
            assert!(wall.table.leans()[5] > 65.);
        }
    }

    #[test]
    fn a_ball_dropped_on_the_brass_bell_cannot_go_through_it() {
        let mut wall = Wall::default();
        let mut fx = Sounds::default();
        wall.add(vec2(280., 389.), vec2(0., 225.));
        for _ in 0..45 {
            wall.step(1. / 120., &mut fx);
            let p = wall.balls[0].ball.center(&wall.table.world);
            assert!(p.y < 402., "ball crossed the mount at {p}");
        }
        assert!(fx.cues.iter().any(|cue| cue.0 == "bell"));
    }

    #[test]
    fn the_pop_up_toys_lift_a_ball_only_on_contact() {
        for p in [vec2(104., 272.), vec2(336., 286.5)] {
            let mut wall = Wall::default();
            let mut fx = Sounds::default();
            wall.add(p, Vec2::ZERO);
            wall.press(vec2(p.x, 334.), &mut fx);
            let ball = &wall.balls[0].ball;
            assert_eq!(wall.table.world.bodies[ball.body].linvel(), Vec2::ZERO);
            let mut peak = p.y;
            for _ in 0..30 {
                wall.step(1. / 120., &mut fx);
                let ball = &wall.balls[0].ball;
                peak = peak.min(ball.center(&wall.table.world).y);
            }
            assert!(peak < p.y - 40., "ball at {p} reached {peak}");
        }
    }

    #[test]
    fn raised_toast_lid_and_guest_block_ball_drops() {
        let mut wall = Wall::default();
        let mut fx = Sounds::default();
        wall.pop_jack(&mut fx);
        wall.push_toast(&mut fx);
        wall.step(0.45, &mut fx);
        for p in [vec2(104., 262.), vec2(373., 236.), vec2(332., 274.)] {
            assert_ne!(wall.table.drop_point(p), Some(p), "inside gadget at {p}");
        }
    }

    #[test]
    fn the_star_fires_three_shots_even_on_a_cold_start() {
        let mut wall = Wall::default();
        let mut fx = Sounds::default();
        wall.press(STAR, &mut fx);
        wall.release(Touch::new(STAR), false, &mut fx);
        wall.step(0., &mut fx);
        wall.step(1., &mut fx);
        assert_eq!(fx.cues.iter().filter(|cue| cue.0 == "boom").count(), 3);
    }

    #[test]
    fn the_flap_lets_a_shot_leave_the_lane_then_swings_shut() {
        for speed in [945., 1020., 1095.] {
            let mut wall = Wall::default();
            let mut fx = Sounds::default();
            assert!(!wall.moving());
            wall.add(MUZZLE, vec2(0., -speed));
            let mut angle: f32 = 0.;
            let mut right: f32 = 0.;
            for _ in 0..180 {
                wall.step(1. / 120., &mut fx);
                let world = &wall.table.world;
                angle = angle.min(wall.table.flap.degrees(world));
                if let Some(b) = wall.balls.first() {
                    let p = b.ball.center(world);
                    right = right.max(p.x);
                    assert!((25. ..380.).contains(&p.x) && p.y > 23., "{p}");
                }
            }
            assert!(
                right > 125. && angle < -30.,
                "speed {speed}, x {right}, flap {angle}"
            );
            wall.step(1., &mut fx);
            assert!(wall.table.flap.degrees(&wall.table.world).abs() < 2.);
        }
    }

    #[test]
    fn repeated_shots_return_to_idle() {
        for fps in [30, 60, 90, 120, 144] {
            let mut wall = Wall::default();
            let mut fx = Sounds::default();
            let base = wall.table.world.bodies.len();
            wall.press(STAR, &mut fx);
            wall.release(Touch::new(STAR), false, &mut fx);
            wall.press(MUZZLE, &mut fx);
            for frame in 0..fps * 50 {
                if frame == fps * 6 {
                    wall.release(Touch::new(MUZZLE), false, &mut fx);
                }
                wall.step(1. / fps as f32, &mut fx);
                for shot in &wall.balls {
                    let p = shot.ball.center(&wall.table.world);
                    assert!(
                        (21. ..382.).contains(&p.x) && (21. ..670.).contains(&p.y),
                        "{fps} / {frame} at {p}"
                    );
                }
                assert_eq!(wall.table.world.bodies.len(), base + wall.balls.len());
                if !wall.moving() {
                    break;
                }
            }
            assert!(
                !wall.moving() && wall.balls.is_empty(),
                "{fps}: leans {:?}, remaining {}, resetting {}",
                wall.table.leans(),
                wall.balls.len(),
                wall.resetting
            );
            let leans = wall.table.leans();
            assert!(leans.iter().all(|v| v.abs() < 1.), "{fps}: {leans:?}");
        }
    }

    #[test]
    fn it_takes_a_hit_to_trigger_a_gadget() {
        for (start, velocity, cue) in [
            (vec2(235., 38.), vec2(0., 205.), "mid"),
            (vec2(275., 140.), vec2(0., 300.), "slide"),
            (vec2(126., 250.), vec2(0., 190.), "boing"),
            (vec2(340., 248.), vec2(0., 190.), "boing"),
            (vec2(280., 389.), vec2(0., 225.), "bell"),
            (vec2(281., 418.), vec2(290., 0.), "whirr"),
        ] {
            let mut wall = Wall::default();
            let mut fx = Sounds::default();
            wall.add(start, velocity);
            wall.step(0.025, &mut fx);
            assert!(fx.cues.iter().all(|v| v.0 != cue));
            wall.step(0.20, &mut fx);
            assert!(
                fx.cues.iter().any(|v| v.0 == cue),
                "at {start}: {:?}",
                fx.cues
            );
        }
    }

    #[test]
    fn a_tap_empties_a_partly_filled_pocket() {
        let mut wall = Wall::default();
        let mut fx = Sounds::default();
        for x in [225., 250., 275.] {
            let p = vec2(x, 505.);
            wall.press(p, &mut fx);
            wall.release(Touch::new(p), false, &mut fx);
            wall.step(0.3, &mut fx);
        }
        assert_eq!(wall.balls.len(), 3);
        wall.step(0.3, &mut fx);
        let p = vec2(246., 552.);
        wall.press(p, &mut fx);
        wall.release(Touch::new(p), false, &mut fx);
        wall.step(1.5, &mut fx);
        assert!(wall.balls.iter().all(|s| s.returning));
        wall.step(4., &mut fx);
        assert!(!wall.moving() && wall.balls.is_empty());
    }

    #[test]
    fn trapdoor_releases_the_waiting_balls_then_shuts() {
        let mut wall = Wall::default();
        let mut fx = Sounds::default();
        for x in [207., 233., 259., 285.] {
            wall.add(vec2(x, 508.), Vec2::ZERO);
        }
        wall.step(1.2, &mut fx);
        let angles = wall.table.doors.map(|door| door.degrees(&wall.table.world));
        assert!(angles[0] > 40. && angles[1] < -40., "{angles:?}");
        wall.step(0.4, &mut fx);
        assert!(wall.balls.iter().all(|shot| shot.returning));
        for _ in 0..60 {
            wall.step(0.1, &mut fx);
            assert!(
                wall.balls
                    .iter()
                    .all(|shot| shot.ball.center(&wall.table.world).y > 550.)
            );
        }
        assert!(wall.balls.is_empty() && !wall.moving());
        assert!(
            wall.table
                .doors
                .iter()
                .all(|d| d.degrees(&wall.table.world).abs() < 1.)
        );
    }
}
