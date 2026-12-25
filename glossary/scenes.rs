//! Shots for the glossary. Bounds and gestures use the same 400 × 676 board
//! coordinates as the toys. Input follows the production two-hand dispatcher.
use super::Result;
use crate::{game::*, mechanisms::*};
use glam::{Vec2, vec2};
use std::time::Duration;

pub struct Shot {
    pub seconds: f32,
    pub bounds: [i16; 4],
    hands: &'static [Gesture],
}

enum Gesture {
    Tap(f32, i16, i16),
    Drag(f32, f32, [i16; 2], [i16; 2]),
    Turn(f32, f32, [i16; 2], i16, i16, i16),
    Slot,
    HoldGear,
}
use Gesture::*;
impl Shot {
    pub fn act(&self, game: &mut Game, index: u32, fps: u32, now: Duration) {
        let time = index as f32 / fps as f32;
        let frame = |t: f32| (t * fps as f32).round() as u32;
        let point = |p: [i16; 2]| Vec2::from_array(p.map(f32::from));
        for hand in self.hands {
            let (from, to) = match *hand {
                Tap(t, ..) => (t, t + 0.1),
                Drag(t, end, ..) | Turn(t, end, ..) => (t, end),
                Slot => (0.3, 1.9),
                HoldGear => (0., 2.1),
            };
            if index < frame(from) || index > frame(to) {
                continue;
            }
            let t = clamp((time - from) / (to - from));
            let local = match *hand {
                Tap(_, x, y) => point([x, y]),
                Drag(_, _, a, b) => point(a).lerp(point(b), ease(t)),
                Turn(_, _, center, r, start, turn) => {
                    point(center)
                        + Vec2::from_angle((start as f32 + turn as f32 * t).to_radians()) * r as f32
                }
                Slot => {
                    let along = 228. * clamp((time - 0.3) / 1.5);
                    vec2(
                        252. + (along - 76.).clamp(0., 74.),
                        (598. - along).max(370. + along).max(522.),
                    )
                }
                HoldGear => game.layout.shelves[0].center(crate::shelf::GEAR),
            };
            let p = game.layout.shelves[0].origin + local * game.layout.scale;
            let action = if index == frame(from) {
                Action::Press
            } else if index == frame(to) {
                Action::Release
            } else {
                Action::Move
            };
            // A 2s clip shows the 1.8s ring just before the dialog opens.
            let delay = if matches!(hand, HoldGear) {
                Duration::from_millis(240)
            } else {
                Duration::ZERO
            };
            game.pointer(action, 0, p, now + delay);
        }
    }
}

fn tap(toy: &mut dyn Toy, x: f32, y: f32) {
    let p = vec2(x, y);
    let mut fx = Sounds::default();
    toy.press(p, &mut fx);
    toy.release(Touch::new(p), false, &mut fx);
}
fn advance(toy: &mut dyn Toy, seconds: f32) {
    toy.step(seconds, &mut Sounds::default());
}

fn until<T: Toy>(toy: &mut T, ready: impl Fn(&T) -> bool) -> Result<()> {
    for _ in 0..2_000 {
        if ready(toy) {
            return Ok(());
        }
        advance(toy, 0.05);
    }
    Err("the toy did not reach its starting position".into())
}

fn launch(rocket: &mut crate::rocket::Rocket, seconds: f32) {
    rocket.lever.set(1.);
    rocket.legs.target = 0.;
    advance(rocket, seconds);
}

fn show_space(toys: &mut Toys) {
    launch(&mut toys.rocket, 4.);
    tap(&mut toys.rocket, 223., 586.);
    tap(&mut toys.rocket, 159., 586.);
    advance(&mut toys.rocket, 0.76);
    tap(&mut toys.wall, 344., 606.);
    advance(&mut toys.wall, 1.12);
}

pub fn prepare(name: &str) -> Result<(Game, Option<Shot>)> {
    let group = name.split('-').next().unwrap_or_default();
    let mut pixels = [1080, 2342];
    let mut other = 1;
    let board = match group {
        "sideways" | "wide" => {
            pixels = [2342, 1080];
            if name == "wide" {
                other = 7;
                6
            } else {
                other = 6;
                4
            }
        }
        "unfolded" | "fold" => {
            pixels = [2076, 2152];
            if name == "fold" {
                other = 7;
                6
            } else {
                other = 3;
                0
            }
        }
        "gear" | "moon" | "door" => 0,
        "train" => 1,
        "marbles" => 2,
        "wheel" => 3,
        "lift" => 4,
        "latches" => 5,
        "rocket" => 6,
        "wall" => 7,
        "yard" => 8,
        _ => return Err(format!("unknown board {group}").into()),
    };
    let display = Display {
        pixels,
        density: if pixels[0] == 2076 {
            2.325
        } else {
            399. / 160.
        },
        insets: [0.; 3],
    };
    let mut game = Game::new(
        display,
        Selection {
            focus: 0,
            board,
            other,
        },
    );
    if name == "moon" {
        game.playback(true, true);
    }
    let toys = &mut game.toys;
    match name {
        "fold" | "wide" | "rocket-demo" | "wall-demo" => show_space(toys),
        "door-open" | "door-swing" | "door-outlined" => {
            toys.door.bolt.set(0.);
            toys.door.key.set(0.);
            if name == "door-open" {
                toys.door.swing.set(1.);
            } else if name == "door-outlined" {
                game.outlines = true;
                toys.door.swing.set(0.68);
            }
        }
        "train-coaches" | "train-pass" => {
            let r = &mut toys.train;
            r.travel = if name == "train-pass" { 700. } else { 330. };
            r.running = true;
            r.speed = 126.;
            if name == "train-coaches" {
                advance(r, 0.5);
            }
        }
        "marbles-waiting" | "marbles-trip" | "marbles-catch" => {
            let m = &mut toys.marbles;
            if name == "marbles-catch" {
                m.toggle_gate();
                tap(m, 212., 74.);
                until(m, |m| {
                    m.balls
                        .first()
                        .is_some_and(|b| m.center(b).y >= 480. && m.center(b).x >= 222.)
                })?;
            } else {
                for _ in 0..if name == "marbles-trip" { 1 } else { 3 } {
                    tap(m, 212., 74.);
                    advance(m, 2.);
                }
            }
        }
        _ if group == "wheel" && name != "wheel-bulbs" => {
            for i in 0..3 {
                if name == "wheel-lit" && i == 1 {
                    continue;
                }
                tap(&mut toys.wheel, 260., 455. + 78. * i as f32);
            }
            advance(&mut toys.wheel, 1.);
        }
        "lift-called" => {
            tap(&mut toys.lift, 340., 152.);
            tap(&mut toys.lift, 340., 432.);
        }
        "lift-swap" => {
            tap(&mut toys.lift, 340., 152.);
            until(&mut toys.lift, |l| l.walk != 0.)?;
        }
        "latches-open" | "latches-close" | "latches-stars" => {
            let k = &mut toys.latches;
            for i in 0..if name == "latches-stars" { 3 } else { 1 } {
                k.latch[i].set(0.);
                k.swing[i].set(1.);
            }
            if name == "latches-stars" {
                k.latch[3].set(0.);
            }
            advance(k, 3.);
        }
        "rocket-lit" | "rocket-launch" | "rocket-loop" => {
            let r = &mut toys.rocket;
            r.cover.set(1.);
            if name == "rocket-lit" {
                tap(r, 158., 484.);
            }
            if name == "rocket-loop" {
                tap(r, 320., 590.);
                until(r, |r| r.height > 0.16)?;
            }
        }
        "rocket-space" => launch(&mut toys.rocket, 6.),
        "rocket-steer" | "rocket-landing" | "rocket-arm" | "rocket-balls" | "rocket-planet"
        | "rocket-twinkle" => {
            let r = &mut toys.rocket;
            launch(r, 4.);
            if name == "rocket-landing" {
                r.lever.target = 0.;
                until(r, |r| r.height <= 0.2)?;
            }
            if name == "rocket-planet" {
                until(r, |r| (82.0..=88.0).contains(&r.flight().planet(1).y))?;
            }
        }
        "wall-trapdoor" => {
            for x in [225., 250., 275.] {
                tap(&mut toys.wall, x, 505.);
                advance(&mut toys.wall, 0.3);
            }
        }
        _ => {}
    }
    Ok((game, clip(name)?))
}

fn clip(name: &str) -> Result<Option<Shot>> {
    let (seconds, bounds, hands): (f32, [i16; 4], &'static [Gesture]) = match name {
        "sideways" | "unfolded" | "moon" | "door-shut" | "door-open" | "door-outlined"
        | "train-stopped" | "train-coaches" | "marbles-waiting" | "wheel-lit" | "lift-called"
        | "latches-shut" | "latches-open" | "rocket-pad" | "rocket-lit" | "rocket-space"
        | "wall-rest" | "yard-rest" | "wide" | "fold" | "rocket-demo" | "wall-demo" => {
            return Ok(None);
        }
        "gear" => (2., [300, 754, 106, 106], &[HoldGear]),
        "door-peek" => (1.4, [50, 20, 300, 300], &[Tap(0.2, 200, 180)]),
        "door-bolt" => (
            2.6,
            [40, 186, 370, 370],
            &[Drag(0.3, 1.1, [195, 371], [85, 371]), Tap(1.8, 90, 371)],
        ),
        "door-key" => (
            2.6,
            [-5, 420, 240, 240],
            &[Drag(0.3, 1.1, [80, 560], [175, 560]), Tap(1.8, 116, 545)],
        ),
        "door-rattle" => (1.4, [40, 300, 370, 370], &[Tap(0.3, 250, 545)]),
        "door-swing" => (
            4.6,
            [-5, -10, 410, 696],
            &[Drag(0.3, 1.6, [260, 540], [20, 540]), Tap(2.8, 150, 300)],
        ),
        "train-pass" => (5., [0, 30, 400, 400], &[]),
        "train-whistle" => (1.6, [100, 50, 300, 300], &[Tap(0.3, 210, 250)]),
        "train-barrier" => (
            3.4,
            [0, 76, 400, 600],
            &[
                Drag(0.3, 1.3, [95, 604], [95, 478]),
                Drag(2., 2.8, [95, 480], [95, 606]),
            ],
        ),
        "train-bell" => (1.6, [139, 410, 261, 261], &[Tap(0.3, 269, 536)]),
        "marbles-dispenser" => (2., [20, 15, 310, 310], &[Tap(0.3, 212, 74)]),
        "marbles-trip" => (5.6, [0, 0, 400, 676], &[Tap(0.3, 291, 160)]),
        "marbles-pinwheel" => (1.8, [94, 174, 208, 208], &[Tap(0.3, 220, 300)]),
        "marbles-bells" => (
            2.6,
            [52, 330, 300, 300],
            &[Drag(0.3, 0.9, [126, 446], [278, 482])],
        ),
        "marbles-catch" => (1.8, [160, 430, 240, 240], &[]),
        "wheel-bulbs" => (1.6, [-5, 0, 410, 676], &[Tap(0.3, 260, 533)]),
        "wheel-crank" => (
            3.,
            [0, 420, 240, 240],
            &[Turn(0.3, 2.3, [104, 533], 54, 0, 540)],
        ),
        "wheel-border" => (
            3.,
            [0, 0, 400, 400],
            &[Tap(0.3, 104, 533), Tap(0.6, 104, 533)],
        ),
        "wheel-party" => (
            3.,
            [0, 0, 400, 400],
            &[
                Tap(0.1, 104, 533),
                Tap(0.4, 104, 533),
                Tap(0.7, 104, 533),
                Tap(1., 104, 533),
            ],
        ),
        "wheel-hop" => (1.6, [80, 20, 240, 240], &[Tap(0.3, 200, 122)]),
        "lift-ride" => (4.6, [0, 0, 400, 676], &[Tap(0.3, 340, 152)]),
        "lift-swap" => (1.4, [0, 20, 290, 290], &[]),
        "latches-hook" => (
            2.,
            [-5, 15, 320, 320],
            &[Drag(0.3, 1.1, [180, 216], [120, 110])],
        ),
        "latches-dial" => (
            2.6,
            [85, 15, 320, 320],
            &[Turn(0.3, 1.7, [289, 228], 50, 90, 185)],
        ),
        "latches-buttons" => (
            2.8,
            [-5, 347, 320, 320],
            &[Tap(0.3, 66, 532), Tap(0.8, 128, 532), Tap(1.3, 97, 586)],
        ),
        "latches-slot" => (2.8, [85, 347, 320, 320], &[Slot]),
        "latches-close" => (2., [-5, 15, 320, 320], &[Tap(0.3, 97, 200)]),
        "latches-stars" => (2.8, [0, 0, 400, 676], &[Tap(0.2, 289, 552)]),
        "rocket-legs" => (
            2.6,
            [0, 130, 400, 546],
            &[Tap(0.3, 218, 484), Tap(1.5, 218, 484)],
        ),
        "rocket-throttle" => (
            3.,
            [0, 0, 400, 676],
            &[Drag(0.3, 1.2, [76, 612], [76, 510])],
        ),
        "rocket-guard" => (
            2.6,
            [220, 480, 180, 180],
            &[Tap(0.3, 320, 590), Tap(1.5, 320, 538)],
        ),
        "rocket-launch" => (1.8, [0, 0, 400, 676], &[Tap(0.3, 320, 590)]),
        "rocket-loop" => (2.6, [0, 0, 400, 412], &[]),
        "rocket-steer" => (
            3.,
            [0, 0, 400, 412],
            &[
                Drag(0.3, 1.1, [200, 300], [290, 300]),
                Drag(1.4, 2.4, [290, 300], [110, 300]),
            ],
        ),
        "rocket-landing" => (3.4, [0, 0, 400, 412], &[]),
        "rocket-horn" => (1.8, [0, 0, 400, 540], &[Tap(0.3, 278, 484)]),
        "rocket-arm" => (3.2, [0, 0, 400, 540], &[Tap(0.3, 338, 484)]),
        "rocket-fireworks" => (2.6, [0, 0, 400, 676], &[Tap(0.3, 163, 586)]),
        "rocket-balls" => (
            4.,
            [0, 0, 400, 676],
            &[Tap(0.3, 225, 586), Tap(0.9, 225, 586)],
        ),
        "rocket-saucer" => (2., [200, 60, 200, 200], &[Tap(0.3, 326, 196)]),
        "rocket-planet" => (2., [190, 5, 210, 210], &[Tap(0.3, 310, 90)]),
        "rocket-twinkle" => (
            2.,
            [0, 0, 400, 412],
            &[Drag(0.3, 1.5, [60, 330], [330, 330])],
        ),
        "wall-cannon" => (2.4, [0, 0, 400, 676], &[Tap(0.3, 43, 600)]),
        "wall-bumpers" => (
            2.,
            [100, 20, 280, 200],
            &[Tap(0.1, 150, 120), Tap(0.5, 318, 130), Tap(0.9, 235, 92)],
        ),
        "wall-seesaw" => (2.4, [90, 120, 260, 200], &[Tap(0.3, 285, 197)]),
        "wall-toaster" => (2., [70, 220, 160, 160], &[Tap(0.3, 126, 330)]),
        "wall-box" => (2.2, [230, 205, 170, 190], &[Tap(0.3, 340, 340)]),
        "wall-dominoes" => (
            6.6,
            [74, 380, 240, 120],
            &[Tap(0.3, 104, 440), Tap(3.6, 104, 440)],
        ),
        "wall-fan" => (
            3.,
            [74, 380, 326, 220],
            &[Tap(0.2, 352, 440), Tap(0.5, 285, 398), Tap(1.1, 285, 398)],
        ),
        "wall-trapdoor" => (2., [80, 490, 230, 170], &[Tap(0.3, 246, 552)]),
        "wall-window" => (1.6, [76, 492, 104, 104], &[Tap(0.3, 128, 545)]),
        "wall-star" => (5., [0, 0, 400, 676], &[Tap(0.2, 340, 606)]),
        "wall-drop" => (
            2.4,
            [70, 20, 320, 400],
            &[Drag(0.2, 1.2, [110, 180], [350, 240])],
        ),
        "yard-swing" => (
            2.6,
            [0, 104, 400, 450],
            &[Drag(0.2, 1.45, [65, 345], [328, 345])],
        ),
        "yard-blocks" => (
            2.8,
            [0, 163, 400, 389],
            &[Drag(0.2, 0.95, [217, 290], [327, 223]), Tap(1.6, 217, 344)],
        ),
        "yard-star" => (4.6, [0, 0, 400, 676], &[Tap(0.25, 79, 609)]),
        "yard-horn" => (
            1.8,
            [0, 0, 400, 676],
            &[Tap(0.25, 200, 609), Tap(1.0, 200, 609)],
        ),
        "yard-stack" => (
            2.8,
            [0, 0, 400, 676],
            &[Tap(0.15, 79, 609), Tap(0.95, 321, 609), Tap(1.95, 321, 609)],
        ),
        "yard-cab" => (
            2.,
            [0, 0, 335, 185],
            &[Tap(0.25, 78, 92), Tap(1.05, 291, 28)],
        ),
        _ => return Err(format!("unknown capture {name}").into()),
    };
    Ok(Some(Shot {
        seconds,
        bounds,
        hands,
    }))
}
