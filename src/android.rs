//! Android supplies a surface and raw pointers. The GPUI render thread owns the
//! full game and the shared wgpu device, including across a surface replacement.
use crate::{game::*, renderer::Renderer};
use async_channel::{Receiver, Sender};
use glam::vec2;
use gpui::{App, AppContext, Context, IntoElement, Render, Styled, Task, Window, canvas};
use gpui_mobile::android::{host, jni as platform};
use gpui_wgpu::{Underlay, set_underlay};
use jni::{
    EnvUnowned,
    errors::{Result as JniResult, ThrowRuntimeExAndDefault},
    jni_sig, jni_str,
    objects::{JObject, JValue},
};
use ndk::native_window::NativeWindow;
use std::{
    sync::{LazyLock, Mutex, Once},
    time::{Duration, Instant},
};

// singleTask keeps one identity when a fold, rotation or system dialog swaps surfaces.
const HOST: u64 = 1;
static CLOCK: LazyLock<Instant> = LazyLock::new(Instant::now);
// Android can reopen the Activity without replacing the process. A finished
// window must never consume pointers or lifecycle events for its successor.
static EVENTS: Mutex<Option<Sender<Event>>> = Mutex::new(None);

enum Event {
    Pointer(Action, i32, f32, f32, Duration),
    Playback(bool, bool),
    SurfaceAttached,
    Resize(Display),
    #[cfg(feature = "glossary")]
    Shoot(crate::camera::Request),
}

fn send(event: Event) {
    if let Some(input) = EVENTS.lock().expect("game input").as_ref()
        && let Err(error) = input.try_send(event)
    {
        log::error!("Game input failed: {error}");
    }
}

// GPUI paints on its own stacks. Enter ART only on a regular native thread.
// Keep selections, feedback and the first-frame acknowledgment in order.
enum Callback {
    Gpu(i32),
    Save(Selection),
    Panel,
    FirstFrame,
    Sound(&'static str, bool),
}
fn tell_android(callback: Callback) {
    static CALLBACKS: LazyLock<std::sync::mpsc::Sender<Callback>> = LazyLock::new(|| {
        let (tx, rx) = std::sync::mpsc::channel::<Callback>();
        std::thread::spawn(move || {
            for callback in rx {
                if let Err(error) = callback.deliver() {
                    log::warn!("Android callback failed: {error}");
                }
            }
        });
        tx
    });
    if let Err(err) = CALLBACKS.send(callback) {
        log::error!("Android feedback unavailable: {err}");
    }
}
impl Callback {
    fn deliver(self) -> Result<(), String> {
        platform::with_env(|env| {
            let activity = platform::activity(env)?;
            let result = match self {
                Self::Gpu(status) => env.call_method(
                    &activity,
                    jni_str!("gpuStatus"),
                    jni_sig!("(I)V"),
                    &[JValue::Int(status)],
                ),
                Self::Save(next) => env.call_method(
                    &activity,
                    jni_str!("remember"),
                    jni_sig!("(III)V"),
                    &[
                        JValue::Int(next.focus as i32),
                        JValue::Int(next.board as i32),
                        JValue::Int(next.other as i32),
                    ],
                ),
                Self::Panel => {
                    env.call_method(&activity, jni_str!("openPanel"), jni_sig!("()V"), &[])
                }
                Self::FirstFrame => {
                    env.call_method(&activity, jni_str!("firstFrame"), jni_sig!("()V"), &[])
                }
                Self::Sound(sample, haptic) => {
                    let name = env.new_string(sample).map_err(|e| e.to_string())?;
                    env.call_method(
                        &activity,
                        jni_str!("feedback"),
                        jni_sig!("(Ljava/lang/String;Z)V"),
                        &[JValue::Object(&name), JValue::Bool(haptic)],
                    )
                }
            };
            if result.is_err() {
                env.exception_describe();
                env.exception_clear();
            }
            result.map(|_| ()).map_err(|e| e.to_string())
        })
    }
}

fn gpu_status(outcome: host::GpuOutcome) {
    tell_android(Callback::Gpu(match outcome {
        host::GpuOutcome::Vulkan => 0,
        host::GpuOutcome::Gl | host::GpuOutcome::GlAfterVulkanFailed => 1,
        host::GpuOutcome::Failed => 2,
    }));
}

struct Play {
    game: Game,
    renderer: Option<Renderer>,
    saved: Selection,
    surface_attached: bool,
    _events: Task<()>,
    #[cfg(feature = "glossary")]
    camera: Option<crate::camera::Request>,
}

impl Play {
    fn new(
        saved: Selection,
        pending: Receiver<Event>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let display = Display {
            pixels: [1, 1],
            density: 1.,
            insets: [0.; 3],
        };
        let input = pending.clone();
        let events = cx.spawn_in(window, async move |this, cx| {
            while let Ok(event) = input.recv().await {
                let result = this.update(cx, |play, cx| {
                    play.event(event);
                    while let Ok(event) = input.try_recv() {
                        play.event(event);
                    }
                    play.feedback();
                    cx.notify();
                });
                if result.is_err() {
                    return;
                }
            }
            // The mobile host drops the native surface. Retire the GPUI root too,
            // so its renderer and scene buffers cannot accumulate across launches.
            if let Err(error) = cx.update(|window, _| window.remove_window()) {
                log::debug!("Window already closed: {error}");
            }
        });
        let mut play = Self {
            game: Game::new(display, saved),
            renderer: None,
            saved,
            surface_attached: false,
            _events: events,
            #[cfg(feature = "glossary")]
            camera: None,
        };
        while let Ok(event) = pending.try_recv() {
            play.event(event);
        }
        play
    }
    fn event(&mut self, event: Event) {
        match event {
            Event::Pointer(action, id, x, y, now) => self.game.pointer(action, id, vec2(x, y), now),
            Event::Playback(active, resting) => self.game.playback(active, resting),
            Event::Resize(display) => self.game.resize(display),
            Event::SurfaceAttached => self.surface_attached = true,
            #[cfg(feature = "glossary")]
            Event::Shoot(request) => self.camera = Some(request),
        }
    }

    fn feedback(&mut self) {
        let next = self.game.selection();
        if next != self.saved {
            tell_android(Callback::Save(next));
            self.saved = next;
        }
        if std::mem::take(&mut self.game.show_settings) {
            tell_android(Callback::Panel);
        }
        for (sample, haptic) in self.game.cues() {
            tell_android(Callback::Sound(sample, haptic));
        }
    }

    fn paint(&mut self, area: [f32; 4]) {
        let Some(platform) = platform::platform() else {
            return;
        };
        let context = platform.gpu_context();
        let context = context.borrow();
        let Some(context) = context.as_ref() else {
            return;
        };
        if self
            .renderer
            .as_ref()
            .is_some_and(|r| r.device() != context.device.as_ref())
        {
            set_underlay(None);
            self.renderer = None;
        }
        let first = self.renderer.is_none();
        let renderer = self.renderer.get_or_insert_with(|| {
            Renderer::new((*context.device).clone(), (*context.queue).clone())
        });
        #[cfg(feature = "glossary")]
        if let Some(request) = self.camera.take() {
            request.run((*context.device).clone(), (*context.queue).clone());
        }
        let mut scene = self.game.scene();
        let (view, stats) = renderer.draw(&mut scene);
        if first || stats.omitted != 0 {
            log::info!("Click Clack {:?} {stats:?}", self.game.layout.display);
        }
        set_underlay(Some(Underlay { view, bounds: area }));
        if std::mem::take(&mut self.surface_attached) || first {
            tell_android(Callback::FirstFrame);
        }
    }
}

impl Drop for Play {
    fn drop(&mut self) {
        set_underlay(None);
    }
}

impl Render for Play {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.game.tick(CLOCK.elapsed()) && window.is_window_active() {
            window.request_animation_frame();
        }
        self.feedback();
        let entity = cx.entity();
        canvas(
            |_, _, _| {},
            move |bounds, (), window, cx| {
                let density = window.scale_factor();
                // Android GPUI suppresses frames with no GPUI primitives, even when the
                // GPU underlay has content. Draw the top lip of the case in GPUI.
                let mut rim = bounds;
                rim.size.height = gpui::px(1.);
                window.paint_quad(gpui::fill(rim, gpui::rgba(0x30160370)));
                let rect = [
                    bounds.origin.x,
                    bounds.origin.y,
                    bounds.size.width,
                    bounds.size.height,
                ]
                .map(|v| f32::from(v) * density);
                entity.update(cx, |play, _| play.paint(rect));
            },
        )
        .size_full()
    }
}

fn open_window(cx: &mut App, saved: Selection, input: Receiver<Event>) {
    if let Err(error) = cx.open_window(Default::default(), |window, cx| {
        cx.new(|cx| Play::new(saved, input, window, cx))
    }) {
        log::error!("Opening game failed: {error}");
        gpu_status(host::GpuOutcome::Failed);
    }
}

#[cfg(feature = "glossary")]
#[unsafe(no_mangle)]
extern "system" fn Java_com_alexgorbatchev_clickclack_Photos_shoot<'a>(
    mut env: EnvUnowned<'a>,
    _: JObject<'a>,
    directory: jni::objects::JString<'a>,
    scenes: jni::objects::JString<'a>,
    fps: i32,
) {
    env.with_env(|env| -> JniResult<()> {
        send(Event::Shoot(crate::camera::Request {
            directory: directory.try_to_string(env)?.into(),
            scenes: scenes.try_to_string(env)?,
            fps: fps.clamp(1, 60) as u32,
        }));
        Ok(())
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

// android-activity links this symbol even though the Java SurfaceView is our entry point.
#[unsafe(no_mangle)]
fn android_main(_: android_activity::AndroidApp) {
    log::error!("Click Clack requires its SurfaceView host");
}

#[unsafe(no_mangle)]
extern "system" fn Java_com_alexgorbatchev_clickclack_Game_startHost<'a>(
    mut env: EnvUnowned<'a>,
    activity: JObject<'a>,
    focus: i32,
    board: i32,
    other: i32,
    gl: bool,
) -> bool {
    static START: Once = Once::new();
    env.with_env(|env| -> JniResult<bool> {
        gpui_mobile::android::init_logger();
        if let Err(reason) = host::set_activity(env, HOST, &activity) {
            log::error!("Registering game failed: {reason}");
            return Ok(false);
        }
        let saved = Selection {
            focus: focus as usize,
            board: board as usize,
            other: other as usize,
        };
        EVENTS.lock().expect("game input").get_or_insert_with(|| {
            let (tx, rx) = async_channel::unbounded();
            host::on_open_window(move |_, cx| open_window(cx, saved, rx.clone()));
            tx
        });
        START.call_once(|| {
            platform::install_panic_hook();
            host::set_gpu_backend(if gl {
                host::GpuBackend::Gl
            } else {
                host::GpuBackend::Auto
            });
            host::on_gpu_outcome(gpu_status);
            host::start(|_| {});
        });
        Ok(true)
    })
    .resolve::<ThrowRuntimeExAndDefault>()
}

#[unsafe(no_mangle)]
extern "system" fn Java_com_alexgorbatchev_clickclack_Game_surface(
    env: EnvUnowned<'_>,
    _: JObject<'_>,
    surface: JObject<'_>,
    density: f32,
    attached: bool,
) {
    // SAFETY: SurfaceHolder supplies a live surface and JNI environment. The NDK
    // takes its own reference until GPUI relinquishes the surface on destruction.
    let window =
        unsafe { NativeWindow::from_surface(env.as_raw().cast(), surface.as_raw().cast()) };
    match (window, attached) {
        (Some(window), true) => {
            host::surface_created(HOST, window, density);
            send(Event::SurfaceAttached);
        }
        (Some(window), false) => host::surface_destroyed_for(HOST, window.ptr().as_ptr()),
        (None, false) => host::surface_destroyed(HOST),
        (None, true) => gpu_status(host::GpuOutcome::Failed),
    }
}

#[unsafe(no_mangle)]
extern "system" fn Java_com_alexgorbatchev_clickclack_Game_resize(
    _: EnvUnowned<'_>,
    _: JObject<'_>,
    width: i32,
    height: i32,
    density: f32,
    top: i32,
    bottom: i32,
    side: i32,
) {
    if width > 0 && height > 0 {
        send(Event::Resize(Display {
            pixels: [width as u32, height as u32],
            density,
            insets: [top as f32, bottom as f32, side as f32],
        }));
    }
}

#[unsafe(no_mangle)]
extern "system" fn Java_com_alexgorbatchev_clickclack_Game_lifecycle(
    _: EnvUnowned<'_>,
    _: JObject<'_>,
    state: i32,
) {
    match state {
        1 => host::resumed(HOST),
        0 => host::paused(HOST),
        _ => {
            EVENTS.lock().expect("game input").take();
            host::host_destroyed(HOST);
        }
    }
}

#[unsafe(no_mangle)]
extern "system" fn Java_com_alexgorbatchev_clickclack_Game_configuration(
    _: EnvUnowned<'_>,
    _: JObject<'_>,
    mode: i32,
) {
    host::configuration_changed(mode);
}

#[unsafe(no_mangle)]
extern "system" fn Java_com_alexgorbatchev_clickclack_Game_playback(
    _: EnvUnowned<'_>,
    _: JObject<'_>,
    active: bool,
    resting: bool,
) {
    send(Event::Playback(active, resting));
}

#[unsafe(no_mangle)]
extern "system" fn Java_com_alexgorbatchev_clickclack_Game_touch(
    _: EnvUnowned<'_>,
    _: JObject<'_>,
    kind: i32,
    id: i32,
    x: f32,
    y: f32,
) {
    let action = match kind {
        0 | 5 => Action::Press,
        1 | 6 => Action::Release,
        2 => Action::Move,
        _ => Action::Cancel,
    };
    send(Event::Pointer(action, id, x, y, CLOCK.elapsed()));
}
