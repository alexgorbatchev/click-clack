use crate::{renderer::*, scene::*};

pub fn gpu() -> Renderer {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = pollster::block_on(instance.request_adapter(&Default::default()))
        .expect("GPU for scene tests");
    let (device, queue) =
        pollster::block_on(adapter.request_device(&Default::default())).expect("wgpu device");
    Renderer::new(device, queue)
}

pub fn capture(
    renderer: &mut Renderer,
    scene: &mut Scene,
    name: &str,
) -> (image::RgbaImage, Stats) {
    let (_, stats) = renderer.draw(scene);
    println!("{name} {stats:?}");
    assert!(stats.triangles <= TRIANGLE_LIMIT && stats.omitted == 0);
    let pixels = renderer.photograph().expect("GPU readback");
    assert!(pixels.pixels().any(|p| p[0] > 165 && p[1] > 50));
    if let Some(dir) = std::env::var_os("SCENE_DIR") {
        std::fs::create_dir_all(&dir).unwrap();
        pixels
            .save(std::path::Path::new(&dir).join(format!("{name}.png")))
            .unwrap();
    }
    (pixels, stats)
}

use crate::mechanisms::*;
use glam::{Vec2, vec2};

fn swipe(toy: &mut dyn Toy, a: Vec2, b: Vec2, cancel: bool, fx: &mut Sounds) {
    let mut hand = Touch::new(a);
    toy.press(a, fx);
    if hand.update(b) {
        toy.drag(hand, fx);
    }
    toy.release(hand, cancel, fx);
}
fn tap(toy: &mut dyn Toy, x: f32, y: f32, fx: &mut Sounds) {
    let p = vec2(x, y);
    swipe(toy, p, p, false, fx);
}

#[test]
fn locks_and_hinges() {
    let mut door = crate::door::Door::default();
    let mut fx = Sounds::default();
    let mut renderer = gpu();
    let mut frame = |door: &crate::door::Door, name| {
        let mut scene = Scene::new([600, 1014], 1.5);
        scene.group(size(1.5, 1.5, 1.), |s| {
            s.put("walnut", at(0., 0., -100.));
            door.draw(s);
        });
        capture(&mut renderer, &mut scene, name);
    };
    frame(&door, "door");
    tap(&mut door, 150., 100., &mut fx);
    tap(&mut door, 278., 520., &mut fx);
    assert!(door.shake > 0. && door.peek > 0.);
    swipe(&mut door, vec2(191., 372.), vec2(80., 372.), false, &mut fx);
    tap(&mut door, 270., 520., &mut fx);
    assert_eq!(door.swing.target, 0.);
    tap(&mut door, 116., 530., &mut fx);
    tap(&mut door, 270., 520., &mut fx);
    door.step(0.42, &mut fx);
    frame(&door, "swing");
    door.step(1., &mut fx);
    assert_eq!(door.swing.value, 1.);
    frame(&door, "opened");
    swipe(&mut door, vec2(25., 300.), vec2(308., 300.), false, &mut fx);
    assert_eq!(door.friend, 1);
    door.step(1., &mut fx);
    assert!(!door.moving());
    swipe(&mut door, vec2(100., 525.), vec2(3., 575.), false, &mut fx);
    tap(&mut door, 189., 371., &mut fx);
    door.step(1., &mut fx);
    assert_eq!((door.key.value, door.bolt.value), (1., 1.));
}
fn board(toy: &dyn Toy, name: &str) {
    let mut scene = Scene::new([600, 1014], 1.5);
    scene.group(size(1.5, 1.5, 1.), |s| {
        s.put("walnut", at(0., 0., -410.));
        toy.draw(s);
    });
    capture(&mut gpu(), &mut scene, name);
}

#[test]
fn train() {
    let mut train = crate::railway::Railway::default();
    let mut fx = Sounds::default();
    board(&train, "train");
    tap(&mut train, 90., 158., &mut fx);
    train.step(1., &mut fx);
    assert_eq!(train.speed, 126.);
    tap(&mut train, 30., 158., &mut fx);
    train.step(1., &mut fx);
    let before = train.travel;
    swipe(
        &mut train,
        vec2(280., 233.),
        vec2(190., 240.),
        false,
        &mut fx,
    );
    assert_eq!(train.travel, before + 90.);
    assert!(train.speed > 0.);
    swipe(
        &mut train,
        vec2(210., 250.),
        vec2(360., 230.),
        true,
        &mut fx,
    );
    assert_eq!(train.speed, 0.);
    swipe(
        &mut train,
        vec2(300., 370.),
        vec2(184., 127.),
        false,
        &mut fx,
    );
    train.step(1.5, &mut fx);
    assert_eq!(train.arm.value, 0.);
    tap(&mut train, 90., 500., &mut fx);
    tap(&mut train, 260., 544., &mut fx);
    train.step(0.2, &mut fx);
    assert!(train.moving() && train.ring > 0.);
    train.step(1.5, &mut fx);
    assert!(!train.moving());
    train.travel = 410.;
    board(&train, "coaches");
}
#[test]
fn marbles() {
    let mut run = crate::marbles::Marbles::default();
    let mut fx = Sounds::default();
    board(&run, "marbles");
    swipe(&mut run, vec2(126., 455.), vec2(312., 455.), false, &mut fx);
    swipe(&mut run, vec2(278., 467.), vec2(118., 467.), false, &mut fx);
    assert_eq!(
        fx.cues.iter().map(|c| c.0).collect::<Vec<_>>(),
        ["low", "mid", "high", "high", "mid", "low"]
    );
    swipe(&mut run, vec2(250., 302.), vec2(125., 302.), false, &mut fx);
    assert!(run.wheel().angvel() < 0.);
    tap(&mut run, 222., 600., &mut fx);
    for _ in 0..7 {
        tap(&mut run, 206., 70., &mut fx);
        run.step(1., &mut fx);
    }
    assert_eq!(run.balls.len(), 6);
    assert_eq!(run.balls[0].ball.color, 3);
    assert!(run.balls.iter().all(|b| run.resting(b)));
    assert!(!run.moving());
    board(&run, "queued");
    let mut peak = 0_f32;
    tap(&mut run, 291., 160., &mut fx);
    for _ in 0..360 {
        run.step(1. / 120., &mut fx);
        peak = peak.max(run.wheel().angvel());
    }
    assert!(peak > 1., "the marbles never turned the wheel");
    board(&run, "rolling");
    run.step(12., &mut fx);
    assert!(!run.moving() && run.balls.is_empty());
    assert_eq!(fx.cues.iter().filter(|c| c.0 == "chime").count(), 6);
}
#[test]
fn wheel() {
    let mut w = crate::wheel::Wheel::default();
    let mut fx = Sounds::default();
    board(&w, "wheel");
    for y in [455., 533., 611.] {
        tap(&mut w, 305., y, &mut fx);
    }
    w.step(0.8, &mut fx);
    assert_eq!(w.glow, [1.; 12]);
    swipe(&mut w, vec2(200., 80.), vec2(312., 186.), false, &mut fx);
    assert_eq!(w.speed, 520.);
    w.step(0.44, &mut fx);
    assert!(w.burst > 0. && w.hop.iter().all(|h| *h > 0.));
    board(&w, "spinning");
    let p = vec2(115., 530.);
    w.press(p, &mut fx);
    w.step(1.2, &mut fx);
    w.release(Touch::new(p), false, &mut fx);
    assert_eq!(w.speed, 0.);
    tap(&mut w, 115., 530., &mut fx);
    assert_eq!(w.speed, 190.);
    tap(&mut w, 200., 40., &mut fx);
    assert_eq!(w.gong.speed.abs(), 420.);
    swipe(&mut w, vec2(241., 455.), vec2(321., 455.), false, &mut fx);
    assert!(w.on[0]);
    w.step(18., &mut fx);
    assert!(!w.moving());
}
#[test]
fn lift() {
    let mut lift = crate::lift::Lift::default();
    let mut fx = Sounds::default();
    board(&lift, "lift");
    for y in [152., 152., 292.] {
        tap(&mut lift, 340., y, &mut fx);
    }
    assert_eq!(lift.calls.len(), 2);
    lift.step(1.4, &mut fx);
    assert!(lift.floor < 3. && lift.door.value < 0.03);
    board(&lift, "riding");
    lift.step(11., &mut fx);
    assert_eq!(lift.rider, Some(2));
    assert_eq!(lift.rooms, [Some(0), Some(1), Some(3), None]);
    assert!(!lift.moving());
    tap(&mut lift, 213., 565., &mut fx);
    tap(&mut lift, 213., 432., &mut fx);
    tap(&mut lift, 340., 50., &mut fx);
    tap(&mut lift, 87., 292., &mut fx);
    let mut hand = Touch::new(vec2(87., 292.));
    lift.press(hand.point, &mut fx);
    hand.update(vec2(87., 576.));
    lift.drag(hand, &mut fx);
    lift.step(0.7, &mut fx);
    lift.release(hand, false, &mut fx);
    lift.step(5., &mut fx);
    assert_eq!(lift.floor, 3.);
    assert_eq!(lift.rider, None);
    assert_eq!(lift.rooms[3], Some(2));
}
#[test]
fn latches() {
    let mut l = crate::latches::Latches::default();
    let mut fx = Sounds::default();
    board(&l, "latches");
    tap(&mut l, 109., 73., &mut fx);
    swipe(&mut l, vec2(117., 240.), vec2(118., 120.), false, &mut fx);
    let trace = |toy: &mut dyn Toy, start: Vec2, path: &[Vec2], fx: &mut Sounds| {
        let mut hand = Touch::new(start);
        toy.press(start, fx);
        for &p in path {
            hand.update(p);
            toy.drag(hand, fx);
        }
        toy.release(hand, false, fx);
    };
    trace(
        &mut l,
        vec2(289., 272.),
        &[vec2(247., 228.), vec2(289., 186.)],
        &mut fx,
    );
    for (x, y) in [(66., 532.), (128., 532.), (97., 586.)] {
        tap(&mut l, x, y, &mut fx);
    }
    trace(
        &mut l,
        vec2(252., 598.),
        &[vec2(252., 522.), vec2(326., 522.), vec2(326., 598.)],
        &mut fx,
    );
    l.step(1.8, &mut fx);
    assert!(l.swing.iter().all(|s| s.value > 0.1 && s.value < 0.2));
    board(&l, "ajar");
    for (x, y) in [(90., 160.), (285., 160.), (90., 490.), (285., 490.)] {
        tap(&mut l, x, y, &mut fx);
    }
    l.step(0.64, &mut fx);
    assert!(l.party > 0.);
    board(&l, "party");
    tap(&mut l, 95., 490., &mut fx);
    l.step(2., &mut fx);
    swipe(&mut l, vec2(89., 169.), vec2(210., 169.), false, &mut fx);
    l.step(2., &mut fx);
    assert_eq!(l.friend, [2, 1, 0, 3]);
    assert_eq!(l.down, [false; 3]);
    assert!(!l.moving());
}
#[test]
fn space_balls_transfer_momentum_on_contact() {
    let mut rocket = crate::rocket::Rocket::default();
    let mut fx = Sounds::default();
    let ship = rocket.flight();
    rocket.space.drop(ship, vec2(140., 115.), vec2(320., 0.));
    rocket.space.drop(ship, vec2(255., 115.), vec2(-200., 0.));
    rocket.step(0.25, &mut fx);
    let balls = &rocket.space.balls;
    let bodies = &rocket.space.world.bodies;
    let a = &bodies[balls[0].ball.body];
    let b = &bodies[balls[1].ball.body];
    assert!(
        a.translation().x + 25. <= b.translation().x,
        "glowing balls crossed"
    );
    assert!(a.linvel().x < 0. && b.linvel().x > 0.);
    assert!(a.linvel().y > 100. && b.linvel().y > 100.);
    assert!(fx.cues.iter().any(|(cue, _)| *cue == "tap"));
}

#[test]
fn rocket() {
    let mut toy = crate::rocket::Rocket::default();
    let mut fx = Sounds::default();
    board(&toy, "rocket");
    tap(&mut toy, 76., 84., &mut fx);
    assert_eq!(toy.space.balls.len(), 1);
    tap(&mut toy, 76., 108., &mut fx);
    assert!(
        toy.space.world.bodies[toy.space.balls[0].ball.body]
            .linvel()
            .y
            < 0.
    );
    tap(&mut toy, 324., 584., &mut fx);
    assert_eq!(toy.lever.target, 0.);
    toy.step(1., &mut fx);
    tap(&mut toy, 324., 584., &mut fx);
    toy.step(0.5, &mut fx);
    assert!(toy.height > 0. && toy.boost > 1.);
    board(&toy, "launch");
    toy.step(2.5, &mut fx);
    swipe(&mut toy, vec2(200., 206.), vec2(380., 206.), false, &mut fx);
    assert_eq!(toy.steer.target, 105.);
    for x in [158., 218., 278., 338.] {
        tap(&mut toy, x, 482., &mut fx);
    }
    toy.step(0.57, &mut fx);
    assert!(toy.space.saucers.iter().any(|s| s.held));
    for x in [159., 223.] {
        tap(&mut toy, x, 586., &mut fx);
    }
    toy.step(0.42, &mut fx);
    board(&toy, "space");
    for _ in 0..6 {
        tap(&mut toy, 223., 586., &mut fx);
        tap(&mut toy, 159., 586., &mut fx);
    }
    assert_eq!((toy.space.balls.len(), toy.space.bursts.len()), (12, 12));
    toy.step(2.4, &mut fx);
    assert!(toy.space.bursts.is_empty() && toy.space.grab < 0.);
    swipe(&mut toy, vec2(76., 470.), vec2(76., 612.), false, &mut fx);
    toy.step(16., &mut fx);
    assert_eq!(toy.friend, 1);
    assert!(!toy.moving());
    assert!(fx.cues.contains(&("knock", true)));
}
#[test]
fn wall_guests_stay_inside_the_brass_ring() {
    let mut toy = crate::wall::Wall::default();
    let mut renderer = gpu();
    let mut photo = |guest, hop| {
        toy.guest = guest;
        toy.hop = hop;
        let mut scene = Scene::new([240, 240], 2.);
        scene.group(size(2., 2., 1.) * at(-68., -485., 0.), |s| toy.draw(s));
        let (_, stats) = renderer.draw(&mut scene);
        assert_eq!(stats.omitted, 0);
        renderer.photograph().unwrap()
    };
    let still = photo(0, 0.);
    for guest in 0..4 {
        let jumping = photo(guest, 0.5);
        let mut changed = 0;
        for (x, y, pixel) in still.enumerate_pixels() {
            let other = jumping.get_pixel(x, y);
            // Ignore the subtle variation in contact shadows as the animal moves.
            if pixel.0.iter().zip(other.0).any(|(a, b)| a.abs_diff(b) > 32) {
                let p = vec2(x as f32 + 0.5, y as f32 + 0.5) * 0.5;
                assert!(
                    p.distance(vec2(60., 60.)) <= 44.,
                    "guest {guest} escaped at {p}"
                );
                changed += 1;
            }
        }
        assert!(changed > 100, "no visible hop for guest {guest}");
    }
}

#[test]
fn yard() {
    let mut toy = crate::yard::Yard::default();
    let mut fx = Sounds::default();
    board(&toy, "yard");
    tap(&mut toy, 79., 609., &mut fx);
    toy.step(0.23, &mut fx);
    assert!(toy.moving());
    assert!(fx.cues.contains(&("boom", true)));
    board(&toy, "yard-swing");
    toy.step(0.4, &mut fx);
    board(&toy, "yard-tumble");
}

#[test]
fn wall() {
    let mut toy = crate::wall::Wall::default();
    let mut fx = Sounds::default();
    board(&toy, "wall");
    tap(&mut toy, 104., 440., &mut fx);
    assert!(toy.moving());
    toy.step(1.5, &mut fx);
    let leans = toy.table.leans();
    assert!(
        leans.iter().all(|a| *a > 25.) && leans[5] > 65.,
        "{leans:?}"
    );
    assert!(fx.cues.contains(&("bell", true)));
    tap(&mut toy, 104., 440., &mut fx);
    toy.step(5., &mut fx);
    assert!(!toy.moving());
    tap(&mut toy, 344., 606., &mut fx);
    toy.step(1.2, &mut fx);
    assert!(
        toy.table.toast.extension(&toy.table.world) > 0.
            && toy.table.guest.extension(&toy.table.world) > 0.
            && toy.fan > 0.
    );
    assert!(
        toy.balls
            .iter()
            .any(|b| b.ball.center(&toy.table.world).x > 92.)
    );
    board(&toy, "chorus");
    toy.step(0.3, &mut fx);
    assert!(toy.table.doors[0].degrees(&toy.table.world) > 30.);
    for p in [
        vec2(130., 545.),
        vec2(350., 440.),
        vec2(126., 330.),
        vec2(340., 328.),
        vec2(280., 446.),
        vec2(240., 540.),
        vec2(215., 215.),
        vec2(150., 120.),
    ] {
        tap(&mut toy, p.x, p.y, &mut fx);
    }
    swipe(&mut toy, vec2(160., 42.), vec2(320., 42.), false, &mut fx);
    let p = vec2(43., 585.);
    toy.press(p, &mut fx);
    let mut peak = 0;
    for _ in 0..360 {
        toy.step(1. / 60., &mut fx);
        peak = peak.max(toy.balls.len());
    }
    toy.release(Touch::new(p), false, &mut fx);
    // Balls drain during the volley, including on its last frame.
    assert_eq!(peak, 12);
    assert!(toy.balls.iter().all(|b| {
        let body = &toy.table.world.bodies[b.ball.body];
        body.translation().is_finite() && body.linvel().is_finite()
    }));
    board(&toy, "pinball");
}
use crate::game::*;
use std::time::Duration;
const PHONE: Display = Display {
    pixels: [540, 1171],
    density: 1.25,
    insets: [48., 0., 0.],
};
const OPEN: Display = Display {
    pixels: [1038, 1076],
    density: 1.16,
    insets: [36., 0., 0.],
};
const WIDE: Display = Display {
    pixels: [1171, 540],
    density: 1.25,
    insets: [0., 0., 24.],
};

fn finger(game: &mut Game, side: usize, action: Action, point: Vec2) {
    let pos = game.layout.shelves[side].origin + point * game.layout.scale;
    game.pointer(action, side as i32, pos, Duration::ZERO);
}
fn slot(game: &mut Game, side: usize, index: usize) {
    let p = game.layout.shelves[side].center(index);
    finger(game, side, Action::Press, p);
    finger(game, side, Action::Release, p);
}

#[test]
fn outlines_leave_a_steep_face_clear_and_trace_its_silhouette() {
    let mut renderer = gpu();
    let mut plate = |outlines| {
        let mut scene = Scene::new([128, 128], 1.);
        scene.with_outlines(outlines, |s| {
            s.put("plane", at(64., 64., 0.) * yaw(75.) * size(240., 96., 1.));
        });
        renderer.draw(&mut scene);
        renderer.photograph().unwrap()
    };
    let plain = plate(false);
    let ink = plate(true);
    for y in 20..108 {
        for x in 36..92 {
            assert_eq!(plain.get_pixel(x, y), ink.get_pixel(x, y));
        }
        for x in [33, 94] {
            let [r, g, b, _] = ink.get_pixel(x, y).0;
            assert!(
                (100..=140).contains(&r) && (200..=225).contains(&g) && b >= 245,
                "expected a light blue edge at {x}, {y}, got {r}, {g}, {b}"
            );
        }
    }
}

#[test]
fn outlines_separate_touching_parts_at_the_same_depth() {
    let mut renderer = gpu();
    let mut scene = Scene::new([128, 128], 1.);
    scene.with_outlines(true, |s| {
        for center in [32., 96.] {
            s.put("plane", at(center, 64., 0.) * size(64., 96., 1.));
        }
    });
    renderer.draw(&mut scene);
    let ink = renderer.photograph().unwrap();
    for x in [63, 64] {
        let [r, g, b, _] = ink.get_pixel(x, 64).0;
        assert!(r < 140 && g >= 200 && b >= 245, "lost the seam at {x}");
    }
}

#[test]
fn outlines_follow_both_toys_without_changing_the_shelf_or_budget() {
    let mut renderer = gpu();
    let mut game = Game::new(OPEN, Selection::default());
    assert!(!game.outlines);
    game.toys.door.bolt.set(0.);
    game.toys.door.key.set(0.);
    game.toys.door.swing.set(0.55);
    let (plain, before) = capture(&mut renderer, &mut game.scene(), "fold-plain");
    game.outlines = true;
    let (ink, repaint) = capture(&mut renderer, &mut game.scene(), "fold-outlines");
    let mut full = gpu();
    let (_, after) = full.draw(&mut game.scene());
    assert!(ink == full.photograph().unwrap());
    assert_eq!(repaint.triangles, after.triangles);
    assert!(repaint.draws <= after.draws);
    assert_eq!(
        (before.triangles, before.draws),
        (after.triangles, after.draws)
    );
    let mut changed = [0; 2];
    for (x, y, pixel) in plain.enumerate_pixels() {
        let side = usize::from(x >= plain.width() / 2);
        let local = game.layout.local(side, vec2(x as f32, y as f32));
        if pixel != ink.get_pixel(x, y) {
            assert!(local.y < 680., "outline on the shelf at {x}, {y}");
            changed[side] += 1;
        }
    }
    for count in changed {
        assert!((5000..100000).contains(&count), "{count} changed pixels");
    }
    game.outlines = false;
    let (restored, _) = capture(&mut renderer, &mut game.scene(), "fold-restored");
    assert!(plain == restored);
    game.playback(true, true);
    let (rest, _) = capture(&mut renderer, &mut game.scene(), "sleep-plain");
    game.outlines = true;
    let (moon, _) = capture(&mut renderer, &mut game.scene(), "sleep-outlines");
    assert!(rest == moon);
}

#[test]
fn shelf() {
    let mut renderer = gpu();
    let mut game = Game::new(PHONE, Selection::default());
    assert!(!game.layout.dual);
    capture(&mut renderer, &mut game.scene(), "upright");
    for i in 0..crate::shelf::GEAR {
        slot(&mut game, 0, i);
        assert_eq!(game.selection().board, i);
    }
    slot(&mut game, 0, 7);
    game.resize(OPEN);
    assert!(game.layout.dual);
    slot(&mut game, 1, 3);
    slot(&mut game, 0, 3);
    assert_eq!(
        game.selection(),
        Selection {
            focus: 0,
            board: 3,
            other: 7
        }
    );
    capture(&mut renderer, &mut game.scene(), "fold");
    game.resize(WIDE);
    slot(&mut game, 0, 6);
    let a = vec2(76., 610.);
    let b = vec2(43., 570.);
    finger(&mut game, 0, Action::Press, a);
    finger(&mut game, 1, Action::Press, b);
    finger(&mut game, 0, Action::Move, vec2(76., 464.));
    assert_eq!(game.toys.rocket.lever.target, 1.);
    finger(&mut game, 0, Action::Release, vec2(76., 464.));
    for i in 0..60 {
        assert!(game.tick(Duration::from_millis(i * 20)));
    }
    assert!(game.toys.wall.balls.len() >= 3);
    assert!(game.toys.rocket.height > 0.5);
    capture(&mut renderer, &mut game.scene(), "horizontal");
    game.resize(PHONE);
    assert_eq!(game.selection().focus, 1);
    assert_eq!(game.selection().board, 7);
    slot(&mut game, 1, 4);
    assert_eq!(game.selection().board, 4);
    game.playback(true, true);
    slot(&mut game, 1, 0);
    assert_eq!(game.selection().board, 4);
    let p = game.layout.shelves[1].center(crate::shelf::GEAR);
    finger(&mut game, 1, Action::Press, p);
    assert!(game.tick(Duration::from_secs(1)));
    capture(&mut renderer, &mut game.scene(), "resting");
    finger(&mut game, 1, Action::Move, p - vec2(72., 0.));
    assert!(!game.tick(Duration::from_secs(2)));
    assert!(!game.show_settings);
    game.pointer(Action::Cancel, 0, Vec2::ZERO, Duration::ZERO);
    finger(&mut game, 1, Action::Press, p);
    assert!(!game.tick(Duration::from_millis(1800)));
    assert!(game.show_settings);
    game.playback(false, false);
    assert!(!game.tick(Duration::from_secs(3)));
}
#[test]
fn rocket_returns_to_idle_if_boost_is_cut_short() {
    for t in [0., 0.11, 0.28] {
        let mut toy = crate::rocket::Rocket::default();
        let mut fx = Sounds::default();
        tap(&mut toy, 324., 584., &mut fx);
        tap(&mut toy, 324., 584., &mut fx);
        toy.step(t, &mut fx);
        assert!(toy.height < 0.16 && toy.boost > 0.);
        swipe(&mut toy, vec2(76., 470.), vec2(76., 612.), false, &mut fx);
        toy.step(8., &mut fx);
        assert!(
            toy.height == 0. && !toy.moving(),
            "cut throttle at {t}s, burn {}",
            toy.burn
        );
    }
}

#[test]
fn all_board_pairs_share_one_budget() {
    let mut renderer = gpu();
    let mut peak = (0, 0, 0);
    for board in 0..crate::shelf::GEAR {
        for other in (board + 1)..crate::shelf::GEAR {
            let mut game = Game::new(
                OPEN,
                Selection {
                    focus: 0,
                    board,
                    other,
                },
            );
            let (_, stats) = renderer.draw(&mut game.scene());
            assert_eq!(stats.omitted, 0, "{board} and {other}");
            peak = peak.max((stats.triangles, board, other));
        }
    }
    println!("Largest starting pair: {peak:?}");
    assert!(peak.0 <= TRIANGLE_LIMIT);
    let mut scene = Scene::new([100, 100], 1.);
    for _ in 0..200 {
        scene.put("signal", at(0., 0., 0.));
    }
    let (_, stats) = renderer.draw(&mut scene);
    assert!(stats.triangles <= TRIANGLE_LIMIT && stats.omitted > 0);
    assert!(stats.triangles > TRIANGLE_LIMIT - 20_000);
}
#[test]
fn quiet_boards_stop_requesting_frames() {
    // Each of these is a finite gesture. Running the train or holding the
    // throttle in flight deliberately keeps a board in motion.
    for (board, p) in [
        vec2(200., 182.),
        vec2(269., 536.),
        vec2(212., 74.),
        vec2(104., 533.),
        vec2(340., 152.),
        vec2(66., 532.),
        vec2(163., 586.),
        vec2(340., 606.),
        vec2(79., 609.),
    ]
    .into_iter()
    .enumerate()
    {
        let mut game = Game::new(
            PHONE,
            Selection {
                board,
                ..Default::default()
            },
        );
        assert!(!game.tick(Duration::ZERO), "initial board {board}");
        finger(&mut game, 0, Action::Press, p);
        finger(&mut game, 0, Action::Release, p);
        assert!(
            game.tick(Duration::from_secs(5)),
            "unresponsive board {board}"
        );
        let idle_at = (1..=3600).find(|frame| !game.tick(Duration::from_millis(5000 + frame * 17)));
        assert!(
            idle_at.is_some(),
            "still drawing board {board} after a minute"
        );
        assert!(
            !game.tick(Duration::from_secs(70)),
            "board {board} restarted"
        );
    }
    let mut game = Game::new(
        PHONE,
        Selection {
            board: 1,
            ..Default::default()
        },
    );
    let signal = vec2(90., 158.);
    finger(&mut game, 0, Action::Press, signal);
    finger(&mut game, 0, Action::Release, signal);
    assert!(game.tick(Duration::ZERO));
    slot(&mut game, 0, 2);
    assert!(
        !game.tick(Duration::from_secs(1)),
        "hidden train kept animating"
    );
    slot(&mut game, 0, 1);
    assert!(game.tick(Duration::from_secs(2)));
    game.playback(false, false);
    assert!(
        !game.tick(Duration::from_secs(3)),
        "background train kept animating"
    );
    game.playback(true, true);
    assert!(
        !game.tick(Duration::from_secs(4)),
        "sleeping train kept animating"
    );
}
#[test]
fn dragging_throttle_starts_flight_from_rest() {
    let mut game = Game::new(
        PHONE,
        Selection {
            board: 6,
            ..Default::default()
        },
    );
    assert!(!game.tick(Duration::ZERO));
    finger(&mut game, 0, Action::Press, vec2(76., 612.));
    game.tick(Duration::from_secs(5));
    for frame in 1..=20 {
        finger(
            &mut game,
            0,
            Action::Move,
            vec2(76., 612. - frame as f32 * 5.),
        );
        game.tick(Duration::from_millis(5000 + frame * 50));
    }
    finger(&mut game, 0, Action::Release, vec2(76., 512.));
    assert!(
        game.toys.rocket.height > 0.1,
        "the ship must follow the lever during the drag"
    );
    assert!(game.tick(Duration::from_secs(7)));
    assert!(game.toys.rocket.burn > 0.);
}
#[test]
fn dragging_a_latch_to_its_stop_wakes_the_hinge() {
    // An exact drag can set a latch to its final position without ever
    // starting its spring. The door must still open from an idle board.
    for (i, path) in [
        &[(180., 216.), (120., 110.)][..],
        &[(289., 278.), (239., 228.), (289., 178.), (300., 180.)],
        &[(66., 532.), (128., 532.), (97., 586.)],
        &[(252., 598.), (252., 522.), (326., 522.), (326., 598.)],
    ]
    .iter()
    .enumerate()
    {
        let mut game = Game::new(
            PHONE,
            Selection {
                board: 5,
                ..Default::default()
            },
        );
        assert!(!game.tick(Duration::ZERO));
        for (frame, &(x, y)) in path.iter().enumerate() {
            let point = vec2(x, y);
            let action = if frame == 0 || i == 2 {
                Action::Press
            } else {
                Action::Move
            };
            finger(&mut game, 0, action, point);
            if i == 2 || frame == path.len() - 1 {
                finger(&mut game, 0, Action::Release, point);
            }
            game.tick(Duration::from_millis((frame + 1) as u64 * 50));
        }
        for frame in 5..=40 {
            game.tick(Duration::from_millis(frame * 50));
        }
        assert!(game.toys.latches.swing[i].value > 0.1, "door {i}");
    }
}

#[test]
fn flight_and_lit_wheel_share_the_display() {
    let mut game = Game::new(
        OPEN,
        Selection {
            focus: 0,
            board: 6,
            other: 3,
        },
    );
    let mut fx = Sounds::default();
    let ship = &mut game.toys.rocket;
    tap(ship, 76., 612., &mut fx);
    ship.step(3., &mut fx);
    assert!(ship.height > 0.9);
    let wheel = &mut game.toys.wheel;
    for y in [455., 533., 611.] {
        tap(wheel, 305., y, &mut fx);
    }
    wheel.step(0.8, &mut fx);
    swipe(wheel, vec2(200., 80.), vec2(312., 186.), false, &mut fx);
    wheel.step(0.44, &mut fx);
    assert!(wheel.burst > 0. && wheel.glow == [1.; 12]);
    for _ in 0..6 {
        tap(ship, 223., 586., &mut fx);
        tap(ship, 159., 586., &mut fx);
    }
    ship.step(0.29, &mut fx);
    assert_eq!((ship.space.balls.len(), ship.space.bursts.len()), (12, 12));
    let mut renderer = gpu();
    capture(&mut renderer, &mut game.scene(), "wheel-and-flight");
}

#[test]
fn a_local_movement_does_not_redraw_both_boards() {
    let mut renderer = gpu();
    let mut game = Game::new(
        Display {
            pixels: [1280, 800],
            density: 1.33,
            insets: [0.; 3],
        },
        Selection {
            focus: 0,
            board: 7,
            other: 3,
        },
    );
    let (_, full) = renderer.draw(&mut game.scene());
    let tile = vec2(104., 440.);
    finger(&mut game, 0, Action::Press, tile);
    finger(&mut game, 0, Action::Release, tile);
    assert!(game.tick(Duration::ZERO));
    assert!(game.tick(Duration::from_millis(32)));
    let (_, motion) = renderer.draw(&mut game.scene());
    assert!(motion.draws < full.draws / 2, "{motion:?} vs {full:?}");
    assert!(motion.submitted < full.submitted / 4);
    assert!(motion.shaded < full.shaded / 8);
    assert_eq!(motion.triangles, full.triangles);
    let (_, held) = renderer.draw(&mut game.scene());
    assert_eq!((held.draws, held.submitted, held.shaded), (0, 0, 0));
}

#[test]
fn slow_display_frames_keep_up_without_replaying_a_pause() {
    let run = |millis: u64| {
        let mut game = Game::new(
            PHONE,
            Selection {
                board: 1,
                ..Default::default()
            },
        );
        for action in [Action::Press, Action::Release] {
            finger(&mut game, 0, action, vec2(90., 158.));
        }
        for i in 0..=2000 / millis {
            assert!(game.tick(Duration::from_millis(i * millis)));
        }
        game
    };
    let reference = run(20).toys.train.travel;
    let mut slow = run(200);
    let distance = slow.toys.train.travel;
    assert!(
        (distance - reference).abs() < 0.25,
        "{distance} vs {reference}"
    );

    slow.playback(false, false);
    slow.playback(true, false);
    assert!(slow.tick(Duration::from_secs(120)));
    assert_eq!(slow.toys.train.travel, distance);
    assert!(slow.tick(Duration::from_secs(180)));
    let extra = slow.toys.train.travel - distance;
    assert!((extra - 126. * 0.25).abs() < 0.01, "{extra}");
}

#[test]
fn slow_display_frames_still_drop_six_marbles() {
    let mut game = Game::new(
        PHONE,
        Selection {
            board: 2,
            ..Default::default()
        },
    );
    for frame in 0..=32 {
        if frame < 24 && frame % 4 == 0 {
            let pos = game.layout.shelves[0].origin + vec2(212., 74.) * game.layout.scale;
            for action in [Action::Press, Action::Release] {
                game.pointer(action, 0, pos, Duration::from_millis(frame * 200));
            }
            assert_eq!(game.toys.marbles.balls.len() as u64, 1 + frame / 4);
        }
        game.tick(Duration::from_millis(frame * 200));
    }
    assert_eq!(game.toys.marbles.balls.len(), 6);
}

#[test]
fn two_moving_toys_leave_the_shelf_between_them_alone() {
    let mut renderer = gpu();
    let mut frame = |offset: f32| {
        let mut scene = Scene::new([1280, 800], 1.);
        scene.put("redball", at(100. + offset, 100., 0.) * scale(2.));
        scene.put("blueball", at(1100. - offset, 700., 0.) * scale(2.));
        renderer.draw(&mut scene).1
    };
    let full = frame(0.);
    let moving = frame(12.);
    assert!(moving.shaded < full.shaded / 10, "{moving:?}");
    assert!(moving.submitted <= TRIANGLE_LIMIT);
}

#[test]
fn catching_up_on_a_second_tap_does_not_commit_a_cancelled_gear_hold() {
    let mut game = Game::new(OPEN, Selection::default());
    let gear = game.layout.shelves[1].center(crate::shelf::GEAR);
    finger(&mut game, 1, Action::Press, gear);
    assert!(game.tick(Duration::from_secs(1)));
    let at = Duration::from_millis(1820);
    let pos = game.layout.shelves[0].origin + vec2(200., 182.) * game.layout.scale;
    game.pointer(Action::Press, 0, pos, at);
    game.pointer(Action::Cancel, 0, Vec2::ZERO, at);
    game.tick(Duration::from_secs(2));
    assert!(!game.show_settings);
}
