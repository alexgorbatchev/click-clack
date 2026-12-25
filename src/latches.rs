use crate::{marbles::NOTES, mechanisms::*, scene::*};
use glam::{Vec2, vec2};

const ORIGINS: [Vec2; 4] = [
    vec2(22., 20.),
    vec2(214., 20.),
    vec2(22., 352.),
    vec2(214., 352.),
];
const BUTTONS: [Vec2; 3] = [vec2(44., 180.), vec2(106., 180.), vec2(75., 234.)];
const LEAVES: [&str; 4] = ["cub_hook", "cub_dial", "cub_buttons", "cub_maze"];
const KEYS: [[&str; 2]; 3] = [
    ["cub_redoff", "cub_redon"],
    ["cub_sunoff", "cub_sunon"],
    ["cub_skyoff", "cub_skyon"],
];
const HOOK: usize = 0;
const DIAL: usize = 1;
const KEYPAD: usize = 2;
const MAZE: usize = 3;
const CENTER: Vec2 = vec2(75., 208.);
const AJAR: f32 = 0.13;

#[derive(Default)]
enum Grip {
    Door(usize, f32),
    Latch {
        index: usize,
        start: f32,
        last: Vec2,
        offset: Vec2,
    },
    #[default]
    None,
}

pub(crate) struct Latches {
    pub latch: [Spring; 4],
    pub swing: [Spring; 4],
    pub caps: [Spring; 3],
    pub down: [bool; 3],
    pub friend: [usize; 4],
    pub hop: [f32; 4],
    pub shake: [f32; 4],
    pub party: f32,
    pub turned: f32,
    seen: [bool; 4],
    celebrated: bool,
    grip: Grip,
}

impl Default for Latches {
    fn default() -> Self {
        Self {
            latch: [Spring::new(1.); 4],
            swing: [Spring::default(); 4],
            caps: [Spring::default(); 3],
            down: [false; 3],
            friend: [0, 1, 2, 3],
            hop: [0.; 4],
            shake: [0.; 4],
            party: 0.,
            turned: 1.,
            seen: [false; 4],
            celebrated: false,
            grip: Grip::None,
        }
    }
}

fn slot(value: f32) -> Vec2 {
    let along = (1. - value) * 226.;
    vec2(
        38. + (along - 76.).clamp(0., 74.),
        170f32.max(246. - along).max(20. + along),
    )
}

impl Latches {
    fn push(&mut self, i: usize, fx: &mut Sounds) {
        self.down[i] = !self.down[i];
        self.caps[i].target = switch(self.down[i]);
        self.caps[i].speed = 14.;
        fx.play("click");
        if self.down[i] {
            fx.play(NOTES[i]);
        }
        self.latch[KEYPAD].target = switch(!self.down.iter().all(|on| *on));
    }
    fn turn(&mut self, from: Vec2, to: Vec2, fx: &mut Sounds) {
        let angle = from.perp_dot(to).atan2(from.dot(to)).to_degrees();
        let push = angle * clamp(to.length() / 24.);
        let dial = &mut self.latch[DIAL];
        if dial.value > 0.99 && push != 0. {
            self.turned = -push.signum();
        }
        let before = dial.value;
        dial.set(clamp(before + push * self.turned / 180.));
        if (before * 9.).floor() != (dial.value * 9.).floor() {
            fx.play("ratchet");
        }
    }
    fn slide(&mut self, p: Vec2, fx: &mut Sounds) {
        // Search along the slot from the current position, never across its gap.
        let knob = &mut self.latch[MAZE];
        let mut best = knob.value;
        let mut nearest = p.distance(slot(best));
        for direction in [-1., 1.] {
            let mut closest = nearest;
            let mut value = knob.value;
            while (0.0..=1.).contains(&value) {
                let gap = p.distance(slot(value));
                if gap > closest + 14. {
                    break;
                }
                closest = closest.min(gap);
                if gap < nearest {
                    nearest = gap;
                    best = value;
                }
                value += direction * 0.01;
            }
        }
        if (best * 7.).floor() != (knob.value * 7.).floor() {
            fx.play("ratchet");
        }
        knob.set(if best < 0.02 {
            0.
        } else if best > 0.98 {
            1.
        } else {
            best
        });
    }
    fn shut(&mut self, i: usize, fx: &mut Sounds) {
        self.latch[i].target = 1.;
        self.shake[i] = 0.3;
        if i == KEYPAD {
            self.down.fill(false);
            for cap in &mut self.caps {
                cap.target = 0.;
            }
        }
        if self.seen[i] {
            for step in 1..4 {
                let j = (i + step) % 4;
                if self.swing[j].value <= 0. {
                    self.friend.swap(i, j);
                    break;
                }
            }
        }
        self.seen[i] = false;
        self.celebrated = false;
        fx.play("knock");
    }
    fn holding(&self, i: usize) -> bool {
        matches!(self.grip,Grip::Door(leaf,_) if leaf==i)
    }
}

impl Toy for Latches {
    fn press(&mut self, p: Vec2, fx: &mut Sounds) {
        let i = usize::from(p.x >= 200.) + 2 * usize::from(p.y >= 338.);
        let local = p - ORIGINS[i];
        if self.swing[i].value > 0. || self.swing[i].target > 0. {
            self.grip = Grip::Door(i, self.swing[i].value);
        } else if local.y < 128. {
            self.hop[i] = 1.;
            fx.play("knock");
        } else if i == KEYPAD {
            let range = |j: usize| local.distance_squared(BUTTONS[j]);
            let key = (0..3)
                .min_by(|&a, &b| range(a).total_cmp(&range(b)))
                .expect("three buttons");
            self.push(key, fx);
        } else {
            let start = self.latch[i].value;
            self.grip = Grip::Latch {
                index: i,
                start,
                last: local,
                offset: local - slot(start),
            };
        }
    }
    fn drag(&mut self, h: Touch, fx: &mut Sounds) {
        match &mut self.grip {
            Grip::Door(i, start) => self.swing[*i].set(clamp(*start - h.delta().x / 118.)),
            Grip::Latch {
                index,
                start,
                last,
                offset,
            } => {
                let p = h.point - ORIGINS[*index];
                let prev = std::mem::replace(last, p);
                let relative = p - *offset;
                match *index {
                    HOOK => self.latch[HOOK].set(clamp(*start + h.delta().y / 104.)),
                    DIAL => self.turn(prev - CENTER, p - CENTER, fx),
                    _ => self.slide(relative, fx),
                }
            }
            Grip::None => {}
        }
    }
    fn release(&mut self, h: Touch, cancel: bool, fx: &mut Sounds) {
        match std::mem::take(&mut self.grip) {
            Grip::Door(i, _) => {
                let leaf = &mut self.swing[i];
                let open = leaf.value > 0.5;
                leaf.target = switch(if h.moved || cancel { open } else { !open });
                if !cancel {
                    fx.play(if leaf.target == 1. { "chime" } else { "slide" });
                }
                if leaf.value == 0. && leaf.target == 0. {
                    self.shut(i, fx);
                }
            }
            Grip::Latch { index, .. } => {
                let lock = &mut self.latch[index];
                lock.target = if h.moved || cancel {
                    lock.value.round()
                } else {
                    1. - lock.target.round()
                };
                if !cancel {
                    fx.play("click");
                }
            }
            Grip::None => {}
        }
    }
    fn advance(&mut self, dt: f32, fx: &mut Sounds) {
        fade(&mut self.party, dt * 0.7);
        for cap in &mut self.caps {
            cap.advance(dt, 28., 0.55);
        }
        for i in 0..4 {
            fade(&mut self.hop[i], dt * 1.5);
            fade(&mut self.shake[i], dt);
            self.latch[i].advance(
                dt,
                if i == HOOK || i == KEYPAD { 15. } else { 9. },
                if i == HOOK { 0.5 } else { 0.8 },
            );
            if self.swing[i].value == 0.
                && self.swing[i].target == 0.
                && self.latch[i].target == 0.
                && self.latch[i].value < 0.04
            {
                self.swing[i].target = AJAR;
                if matches!(self.grip,Grip::Latch{index,..} if index==i) {
                    self.grip = Grip::None;
                }
                fx.play("pop");
            }
            if !self.holding(i) {
                let door = &mut self.swing[i];
                let previous = door.value;
                door.advance(dt, 7.5, 0.62);
                if previous > 0. && door.value <= 0. {
                    door.value = 0.;
                    if door.target == 0. {
                        door.set(0.);
                        self.shut(i, fx);
                    }
                }
            }
            if self.swing[i].value > 0.55 && !self.seen[i] {
                self.seen[i] = true;
                self.hop[i] = 1.;
            }
        }
        if !self.celebrated && self.swing.iter().all(|door| door.value > 0.9) {
            self.celebrated = true;
            self.party = 1.;
            self.hop.fill(1.);
            fx.play("bell");
        }
    }
    fn moving(&self) -> bool {
        self.party > 0.
            || self.caps.iter().any(Spring::moving)
            || (0..4).any(|i| {
                self.hop[i] + self.shake[i] > 0.
                    || self.latch[i].moving()
                    || (!self.holding(i) && self.swing[i].moving())
            })
    }
    fn draw(&self, s: &mut Scene) {
        s.put("cub_frame", at(0., 0., 0.));
        for (i, p) in ORIGINS.iter().enumerate() {
            s.group(at(p.x, p.y, 0.), |s| self.cubby(s, i));
        }
        if self.party > 0. {
            let t = 1. - self.party;
            let out = 1. - self.party * self.party;
            for i in 0..14 {
                let (sin, cos) = (i as f32 * 360. / 14. + 40. * t).to_radians().sin_cos();
                let (width, angle) = if i % 2 == 0 {
                    (44., 200.)
                } else {
                    (30., -160.)
                };
                let model = at(200. + 210. * out * cos, 338. + 330. * out * sin, 250.)
                    * spin(t * angle)
                    * scale(width / 49.);
                s.tint("star", model, color(0xffffff, clamp(2.4 * self.party)));
            }
        }
    }
}

impl Latches {
    fn cubby(&self, s: &mut Scene, i: usize) {
        let open = clamp(self.swing[i].value);
        let jiggle = (self.shake[i] * 70.).sin() * self.shake[i] * 8.;
        let down = ease(open * 1.5);
        let left = self.hop[i];
        let hop = ((1. - left) * std::f32::consts::PI * 2.5).sin().abs() * left * 9.;
        s.friend(
            self.friend[i],
            75. + 16. * down,
            124. + 103. * down - hop,
            -20.,
            106. + 12. * down,
        );
        let hinge = at(3., 0., 44.) * yaw(-79. * open);
        for y in [40., 264.] {
            s.put(
                "strap",
                hinge * at(0., y, 0.) * yaw(90.) * size(0.47, 0.35, 0.4),
            );
            s.put("cub_hinge", at(0., y, 31.));
        }
        if i == HOOK {
            s.put("cub_eye", at(171., 204., 18.));
        } else {
            s.put("cub_strike", at(171., 208., 10.));
        }
        s.group(hinge * at(-3., 0., -30.), |s| {
            let value = self.latch[i].value;
            if i != HOOK {
                s.put("cub_tongue", at(118. + 40. * value, 208., -4.));
            }
            s.put(LEAVES[i], at(0., 0., 0.));
            match i {
                HOOK => s.put(
                    "cub_arm",
                    at(74., 196., 24.) * spin(-135. * (1. - value) + jiggle) * scale(0.9),
                ),
                DIAL => s.put(
                    "cub_knob",
                    at(75., 208., 23.) * spin(self.turned * 180. * value + jiggle * 3.),
                ),
                KEYPAD => {
                    for (b, p) in BUTTONS.iter().enumerate() {
                        let v = self.caps[b].value;
                        s.put(
                            KEYS[b][usize::from(self.down[b])],
                            at(p.x, p.y, 29. - 9. * v) * scale((25.5 - 1.4 * v) / 28.),
                        );
                        if self.down[b] {
                            s.glow(GOLD, p.x, p.y, 44., 40., 0.5 * (1. - open));
                        }
                    }
                }
                _ => {
                    let p = slot(value);
                    s.put("cub_slider", at(p.x, p.y, 12.));
                }
            }
        });
    }
}
