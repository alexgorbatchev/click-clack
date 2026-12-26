//! One GPUI window hosts one or two independently operated toys.
pub use crate::shelf::{Display, Layout};
use crate::{
    door::Door, latches::Latches, lift::Lift, marbles::Marbles, mechanisms::*, railway::Railway,
    rocket::Rocket, scene::Scene, shelf::GEAR, wall::Wall, wheel::Wheel, yard::Yard,
};
use glam::Vec2;
use std::time::Duration;

#[derive(Default)]
pub(crate) struct Toys {
    pub door: Door,
    pub train: Railway,
    pub marbles: Marbles,
    pub wheel: Wheel,
    pub lift: Lift,
    pub latches: Latches,
    pub rocket: Rocket,
    pub wall: Wall,
    pub yard: Yard,
}

impl Toys {
    fn get(&mut self, index: usize) -> &mut dyn Toy {
        match index {
            0 => &mut self.door,
            1 => &mut self.train,
            2 => &mut self.marbles,
            3 => &mut self.wheel,
            4 => &mut self.lift,
            5 => &mut self.latches,
            6 => &mut self.rocket,
            7 => &mut self.wall,
            8 => &mut self.yard,
            _ => unreachable!("shelf button is not a toy"),
        }
    }
}

#[derive(Clone, Copy)]
enum Target {
    Board,
    Gear,
    Tab,
}
#[derive(Clone, Copy)]
struct Hand {
    id: i32,
    target: Target,
    touch: Touch,
}

#[derive(Clone, Copy, Debug)]
pub enum Action {
    Press,
    Move,
    Release,
    Cancel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Selection {
    pub focus: usize,
    pub board: usize,
    pub other: usize,
}

impl Default for Selection {
    fn default() -> Self {
        Self {
            focus: 0,
            board: 0,
            other: 1,
        }
    }
}

pub struct Game {
    pub(crate) toys: Toys,
    pub layout: Layout,
    focus: usize,
    boards: [usize; 2],
    hands: [Option<Hand>; 2],
    hold: Option<Duration>,
    progress: f32,
    last: Option<Duration>,
    active: bool,
    resting: bool,
    sounds: Sounds,
    pub show_settings: bool,
    pub outlines: bool,
}

impl Game {
    pub fn new(display: Display, saved: Selection) -> Self {
        let focus = saved.focus.min(1);
        let board = if saved.board < GEAR { saved.board } else { 0 };
        let other = if saved.other >= GEAR || saved.other == board {
            (board + 1) % GEAR
        } else {
            saved.other
        };
        let boards = if focus == 0 {
            [board, other]
        } else {
            [other, board]
        };
        Self {
            toys: Toys::default(),
            layout: display.layout(),
            focus,
            boards,
            hands: [None, None],
            hold: None,
            progress: 0.,
            last: None,
            active: true,
            resting: false,
            sounds: Sounds::default(),
            show_settings: false,
            outlines: false,
        }
    }

    pub fn selection(&self) -> Selection {
        Selection {
            focus: self.focus,
            board: self.boards[self.focus],
            other: self.boards[1 - self.focus],
        }
    }

    pub fn resize(&mut self, display: Display) {
        if display == self.layout.display {
            return;
        }
        self.cancel();
        self.layout = display.layout();
    }

    pub fn playback(&mut self, active: bool, resting: bool) {
        if active != self.active || resting != self.resting {
            self.cancel();
        }
        self.active = active;
        self.resting = resting;
    }

    pub fn cues(&mut self) -> impl Iterator<Item = (&'static str, bool)> + '_ {
        self.sounds.cues.drain(..)
    }

    fn select(&mut self, side: usize, index: usize) {
        if self.boards[1 - side] == index {
            self.finish(1 - side, true);
            self.boards[1 - side] = self.boards[side];
        }
        self.boards[side] = index;
        self.focus = side;
    }

    pub fn pointer(&mut self, action: Action, id: i32, pos: Vec2, now: Duration) {
        if !self.active {
            return;
        }
        match action {
            Action::Cancel => self.cancel(),
            Action::Press => {
                let side = if self.layout.dual {
                    usize::from(pos.x >= self.layout.width)
                } else {
                    self.focus
                };
                if self.hands[side].is_some() {
                    return;
                }
                // A moving toy can have cleared a chute or finished a reset
                // since the last display frame. Hit-test at the tap's time.
                if !self.resting && self.last.is_some_and(|last| last < now) {
                    self.advance_toys(now);
                    self.last = Some(now);
                }
                let point = self.layout.local(side, pos);
                let target = if (0. ..=400.).contains(&point.x) && (0. ..=676.).contains(&point.y) {
                    if self.resting {
                        return;
                    }
                    let index = self.boards[side];
                    self.select(side, index);
                    self.sounds.quiet_motor = false;
                    self.toys.get(index).press(point, &mut self.sounds);
                    Target::Board
                } else {
                    match self.layout.shelves[side].slot(point) {
                        Some(GEAR) if !self.layout.dual || side == 1 => {
                            self.hold = Some(now);
                            Target::Gear
                        }
                        Some(index) if index < GEAR && !self.resting => {
                            self.select(side, index);
                            self.sounds.quiet_motor = false;
                            self.sounds.play("click");
                            Target::Tab
                        }
                        _ => return,
                    }
                };
                self.hands[side] = Some(Hand {
                    id,
                    target,
                    touch: Touch::new(point),
                });
            }
            Action::Move | Action::Release => {
                for side in 0..2 {
                    let Some(hand) = self.hands[side].as_mut().filter(|hand| hand.id == id) else {
                        continue;
                    };
                    let point = self.layout.local(side, pos);
                    if hand.touch.update(point) {
                        match hand.target {
                            Target::Gear if hand.touch.delta().length() > 48. => {
                                self.hold = None;
                                self.progress = 0.;
                            }
                            Target::Board if !self.resting => {
                                self.sounds.quiet_motor = false;
                                self.toys
                                    .get(self.boards[side])
                                    .drag(hand.touch, &mut self.sounds);
                            }
                            _ => {}
                        }
                    }
                    if matches!(action, Action::Release) {
                        self.finish(side, self.resting);
                    }
                }
            }
        }
    }

    fn finish(&mut self, side: usize, cancel: bool) {
        let Some(hand) = self.hands[side].take() else {
            return;
        };
        match hand.target {
            Target::Board => {
                self.sounds.quiet_motor = false;
                self.toys
                    .get(self.boards[side])
                    .release(hand.touch, cancel, &mut self.sounds);
            }
            Target::Gear => {
                self.hold = None;
                self.progress = 0.;
            }
            Target::Tab => {}
        }
    }

    pub fn cancel(&mut self) {
        self.finish(0, true);
        self.finish(1, true);
        self.last = None;
        self.sounds.cues.clear();
    }

    /// A hold uses the clock. Physics uses bounded time steps and freezes off-screen.
    pub fn tick(&mut self, now: Duration) -> bool {
        if !self.active {
            return false;
        }
        let mut animate = self.hold.is_some();
        if let Some(start) = self.hold {
            self.progress = now.saturating_sub(start).as_secs_f32() / 1.8;
            if self.progress >= 1. {
                self.cancel();
                self.show_settings = true;
                return false;
            }
        }
        if !self.resting {
            animate |= self.advance_toys(now);
        }
        self.last = animate.then_some(now);
        animate
    }

    fn advance_toys(&mut self, now: Duration) -> bool {
        let mut moving = false;
        // Slow tablets can miss several refreshes in a row. Catch up
        // through 4 fps, bounding a stall at 30 integration steps per toy.
        let dt = now
            .saturating_sub(self.last.unwrap_or(now))
            .as_secs_f32()
            .min(0.25);
        for side in self.layout.sides(self.focus) {
            let index = self.boards[side];
            self.sounds.quiet_motor = index >= 6 && self.hands.iter().all(Option::is_none);
            let toy = self.toys.get(index);
            toy.step(dt, &mut self.sounds);
            moving |= toy.moving();
        }
        moving
    }

    pub fn scene(&mut self) -> Scene {
        let mut scene = Scene::new(self.layout.display.pixels, self.layout.scale);
        self.fill_scene(&mut scene);
        scene
    }

    pub fn fill_scene(&mut self, scene: &mut Scene) {
        let layout = self.layout;
        scene.reset(layout.display.pixels, layout.scale);
        layout.background(scene, self.resting);
        for side in layout.sides(self.focus) {
            layout.with_pane(scene, side, |s, shelf| {
                let index = self.boards[side];
                if !self.resting {
                    s.with_outlines(self.outlines, |s| self.toys.get(index).draw(s));
                }
                shelf.draw(
                    s,
                    index,
                    !layout.dual || side == 1,
                    self.resting,
                    self.progress,
                );
            });
        }
    }
}
