//! Emulator-only camera. Each take starts from a new Game and advances by a fixed
//! amount per recorded frame, regardless of how fast the emulator can present.
#[path = "scenes.rs"]
mod scenes;
use crate::renderer::Renderer;
use glam::vec2;
use std::{fs, io::Write, path::PathBuf, time::Duration};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
pub struct Request {
    pub directory: PathBuf,
    pub scenes: String,
    pub fps: u32,
}

impl Request {
    pub fn run(self, device: wgpu::Device, queue: wgpu::Queue) {
        // This is the live GPUI device. Keep PNG encoding and GPU readback off
        // the platform event loop, which has its own surface to manage.
        std::thread::spawn(move || {
            let status = match self.take(&mut Renderer::new(device, queue)) {
                Ok(()) => "PASS".to_owned(),
                Err(error) => format!("Capture failed: {error}"),
            };
            let temp = self.directory.join("finished");
            if let Err(e) = fs::write(&temp, status)
                .and_then(|_| fs::rename(&temp, self.directory.join("result")))
            {
                log::error!("Writing capture result: {e}");
            }
        });
    }

    fn take(&self, renderer: &mut Renderer) -> Result<()> {
        let mut list = fs::File::create(self.directory.join("list"))?;
        for name in self.scenes.split(',') {
            if name == "icon" {
                // The adaptive icon was rendered from the installed Android resource.
                writeln!(list, "icon 2 320 320")?;
                continue;
            }
            if !name.bytes().all(|b| b.is_ascii_lowercase() || b == b'-') {
                return Err(format!("invalid scene {name}").into());
            }
            log::info!("Photographing {name}");
            let (mut game, clip) = scenes::prepare(name)?;
            let mut pixels = game.layout.display.pixels;
            let mut unit = game.layout.scale;
            let mut count = 1;
            let frames = self.directory.join("frames").join(name);
            let mut origin = None;
            if let Some(shot) = &clip {
                fs::create_dir_all(&frames)?;
                let [x, y, w, h] = shot.bounds.map(f32::from);
                origin = Some(game.layout.shelves[0].origin + vec2(x, y) * unit);
                unit = 640. / w.max(h);
                pixels = [w, h].map(|n| (n * unit * 0.5).round() as u32 * 2);
                count = (shot.seconds * self.fps as f32).round() as u32;
            }
            writeln!(
                list,
                "{name} {unit} {} {}",
                pixels[0] as f32 / unit,
                pixels[1] as f32 / unit
            )?;
            for index in 0..count {
                if let Some(shot) = &clip {
                    let now = Duration::from_secs_f64(index as f64 / self.fps as f64);
                    shot.act(&mut game, index, self.fps, now);
                    game.tick(now);
                    game.cues().for_each(drop);
                }
                let mut scene = game.scene();
                if let Some(p) = origin {
                    scene.reframe(p, pixels, unit);
                }
                let (_, stats) = renderer.draw(&mut scene);
                if stats.omitted != 0 {
                    return Err(format!(
                        "scene {name} exceeded the triangle budget at frame {index}"
                    )
                    .into());
                }
                let image = renderer.photograph()?;
                let still = self.directory.join(format!("{name}.png"));
                if clip.is_some() {
                    let path = frames.join(format!("{index:04}.png"));
                    image.save(&path)?;
                    if index == 0 {
                        fs::copy(path, still)?;
                    }
                } else {
                    image.save(still)?;
                }
            }
        }
        Ok(())
    }
}
