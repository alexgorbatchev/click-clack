//! A single GPU scene shared by GPUI, the Android glossary camera and host tests.
pub use crate::scene::Scene;
use crate::{
    damage::{Placement, Rect, changed},
    meshes::{Meshes, Part, Vertex},
    scene::{Instance, Item},
};
use std::{collections::HashMap, ops::Range};
use wgpu::{
    util::{BufferInitDescriptor, DeviceExt},
    *,
};

pub const TRIANGLE_LIMIT: u32 = 2_000_000;
const PAINT: TextureFormat = TextureFormat::Rgba8Unorm;
const DEPTH: TextureFormat = TextureFormat::Depth32Float;
const OUTPUT: TextureFormat = TextureFormat::Rgba8UnormSrgb;

struct Batch {
    indices: Range<u32>,
    start: u64,
    count: u32,
    blend: bool,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Stats {
    /// Total triangle cost of the visible scene, before reuse.
    pub triangles: u32,
    pub omitted: usize,
    /// Commands, triangles and finish pixels for the actual repaint.
    pub draws: usize,
    pub submitted: u32,
    pub shaded: u32,
}

#[derive(Default)]
struct Commands {
    batches: Vec<Batch>,
    data: Vec<Instance>,
    placements: Vec<Placement>,
}

impl Commands {
    fn encode(
        &mut self,
        scene: &mut Scene,
        parts: &HashMap<String, Part>,
        frame: &mut Frame,
    ) -> (Stats, Rect, [Rect; 2]) {
        self.batches.clear();
        self.data.clear();
        self.placements.clear();
        scene.items.sort_by_key(Item::sort_key);
        // Budget the complete scene before culling. Otherwise a part omitted
        // on a full repaint could appear when only its neighbour moves.
        let mut stats = Stats {
            triangles: 4, // finish, underlay and two triangles for the GPUI rim
            ..Default::default()
        };
        for &item in &scene.items {
            let part = &parts[item.name];
            let cost = part.indices.len() as u32 / 3;
            if stats.triangles + cost > TRIANGLE_LIMIT {
                stats.omitted += 1;
                continue;
            }
            stats.triangles += cost;
            self.placements.push(Placement {
                item,
                bounds: Rect::project(part, &item.instance),
            });
        }

        let screen = Rect::screen(scene.pixels);
        let mut output = if frame.unit == Some(scene.unit) {
            changed(&frame.previous, &self.placements, screen.max.x / 2)
                .map(|bounds| bounds.padded(scene.unit, screen))
        } else {
            [screen, Rect::default()]
        };
        frame.unit = Some(scene.unit);
        std::mem::swap(&mut frame.previous, &mut self.placements);
        if output[0].empty() {
            output.swap(0, 1);
        }
        if output[0].empty() {
            return (stats, Rect::default(), output);
        }
        // The second finish triangle also counts toward the shared cap.
        if output[0].intersects(output[1]) || stats.triangles == TRIANGLE_LIMIT {
            output = [output[0].union(output[1]), Rect::default()];
        }
        let [left, right] = output.map(|area| area.padded(scene.unit, screen));
        // Submit each mesh just once, even when both hands move over the same part.
        let input = left.union(right);
        stats.shaded = output
            .iter()
            .map(|area| (area.max - area.min).element_product())
            .sum();
        let extra = u32::from(!output[1].empty());
        stats.submitted = 4 + extra;
        for Placement { item, bounds } in &frame.previous {
            if !bounds.intersects(left) && !bounds.intersects(right) {
                continue;
            }
            let part = &parts[item.name];
            let [x, y, z, _] = item.instance.model[2];
            let span = if !item.blend && x == 0. && y == 0. && z > 0. {
                &part.front
            } else {
                &part.indices
            };
            stats.submitted += span.len() as u32 / 3;
            if let Some(last) = self
                .batches
                .last_mut()
                .filter(|last| last.indices == *span && last.blend == item.blend)
            {
                last.count += 1;
            } else {
                self.batches.push(Batch {
                    indices: span.clone(),
                    start: (self.data.len() * size_of::<Instance>()) as u64,
                    count: 1,
                    blend: item.blend,
                });
            }
            self.data.push(item.instance);
        }
        stats.draws = self.batches.len() + 2 + extra as usize;
        (stats, input, output)
    }
}

pub struct Renderer {
    device: Device,
    queue: Queue,
    solid: RenderPipeline,
    lights: RenderPipeline,
    finish: RenderPipeline,
    material: BindGroup,
    globals: Buffer,
    vertices: Buffer,
    indices: Buffer,
    instances: Buffer,
    parts: HashMap<String, Part>,
    commands: Commands,
    frame: Option<Frame>,
}

struct Frame {
    previous: Vec<Placement>,
    unit: Option<f32>,
    paint: TextureView,
    depth: TextureView,
    output: Texture,
    display: TextureView,
    source: BindGroup,
}

fn texture(
    device: &Device,
    format: TextureFormat,
    [width, height]: [u32; 2],
    usage: TextureUsages,
) -> Texture {
    device.create_texture(&TextureDescriptor {
        label: Some("workbench"),
        size: Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format,
        usage: usage | TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    })
}

fn upload(device: &Device, queue: &Queue) -> TextureView {
    let atlas = texture(device, PAINT, [2048, 2048], TextureUsages::COPY_DST);
    let blit = |x, y, width, height, bytes: &[u8]| {
        queue.write_texture(
            TexelCopyTextureInfo {
                origin: Origin3d { x, y, z: 0 },
                ..atlas.as_image_copy()
            },
            bytes,
            TexelCopyBufferLayout {
                bytes_per_row: Some(width * 4),
                ..Default::default()
            },
            Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
    };
    for (x, y, side, bytes) in [
        (0, 0, 1254, include_bytes!("../assets/night.png").as_slice()),
        (1260, 0, 627, include_bytes!("../assets/pal0.webp")),
        (1260, 630, 627, include_bytes!("../assets/pal1.webp")),
        (0, 1260, 627, include_bytes!("../assets/pal2.webp")),
        (630, 1260, 627, include_bytes!("../assets/pal3.webp")),
    ] {
        let img = image::load_from_memory(bytes)
            .expect("embedded texture")
            .into_rgba8();
        assert_eq!(img.dimensions(), (side, side));
        blit(x, y, side, side, &img);
    }
    blit(1280, 1280, 768, 768, &grain());
    atlas.create_view(&Default::default())
}

// Generate one tile of streaks and fine pores. Its coordinates follow the model
// instead of the screen, including while a gate or lever rotates under a finger.
fn grain() -> Vec<u8> {
    let mut seed = 128u32;
    let mut random = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as f32 / 16777216. - 0.5
    };
    let mut tile = vec![0.; 768 * 768];
    for (cols, rows, weight) in [
        (3, 32, 0.23),
        (9, 127, 0.26),
        (21, 358, 0.31),
        (68, 695, 0.21),
    ] {
        let noise: Vec<_> = (0..cols * rows).map(|_| random()).collect();
        let sample = |x: usize, y: usize| noise[(y % rows) * cols + x % cols];
        for (offset, v) in tile.iter_mut().enumerate() {
            let x = (offset % 768) as f32 / 768.;
            let wave = (x * std::f32::consts::TAU).sin();
            let y = (offset / 768) as f32 / 768. + 0.003 * wave + 0.002 * wave.sin();
            let (u, t) = (x * cols as f32, (y + 1.) * rows as f32);
            let (a, b) = (u as usize, t as usize);
            let line = |j| sample(a, j) * (1. - u.fract()) + sample(a + 1, j) * u.fract();
            *v += weight * (line(b) * (1. - t.fract()) + line(b + 1) * t.fract());
        }
    }
    tile.into_iter()
        .flat_map(|s| {
            [
                (127. + 280. * s) as u8,
                (127. + random() * 255.) as u8,
                0,
                255,
            ]
        })
        .collect()
}

fn bindings(
    device: &Device,
    layout: &BindGroupLayout,
    globals: &Buffer,
    a: BindingResource,
    b: BindingResource,
) -> BindGroup {
    device.create_bind_group(&BindGroupDescriptor {
        label: None,
        layout,
        entries: &[
            BindGroupEntry {
                binding: 0,
                resource: globals.as_entire_binding(),
            },
            BindGroupEntry {
                binding: 1,
                resource: a,
            },
            BindGroupEntry {
                binding: 2,
                resource: b,
            },
        ],
    })
}

fn attributes() -> [VertexBufferLayout<'static>; 2] {
    const GEOMETRY: [VertexAttribute; 4] =
        vertex_attr_array![0=>Sint16x4,1=>Snorm8x4,2=>Unorm8x4,3=>Unorm8x4];
    const POSE: [VertexAttribute; 10] = vertex_attr_array![4=>Float32x4,5=>Float32x4,6=>Float32x4,7=>Float32x4,8=>Float32x4,9=>Float32x4,10=>Float32x4,11=>Float32x4,12=>Float32x4,13=>Float32x4];
    [
        VertexBufferLayout {
            array_stride: size_of::<Vertex>() as u64,
            step_mode: VertexStepMode::Vertex,
            attributes: &GEOMETRY,
        },
        VertexBufferLayout {
            array_stride: size_of::<Instance>() as u64,
            step_mode: VertexStepMode::Instance,
            attributes: &POSE,
        },
    ]
}

fn pipeline(
    device: &Device,
    shader: &ShaderModule,
    layout: Option<&PipelineLayout>,
    post: bool,
    blend: bool,
) -> RenderPipeline {
    let buffers = attributes().map(Some);
    device.create_render_pipeline(&RenderPipelineDescriptor {
        label: Some(if post {
            "shadow"
        } else if blend {
            "light"
        } else {
            "wood and metal"
        }),
        layout,
        vertex: VertexState {
            module: shader,
            entry_point: Some("vertex"),
            buffers: if post { &[] } else { &buffers },
            compilation_options: Default::default(),
        },
        fragment: Some(FragmentState {
            module: shader,
            entry_point: Some("fragment"),
            targets: &[Some(ColorTargetState {
                format: if post { OUTPUT } else { PAINT },
                blend: blend.then_some(BlendState::ALPHA_BLENDING),
                // Light and steam blend over the toy without replacing its outline mask.
                write_mask: if blend {
                    ColorWrites::COLOR
                } else {
                    ColorWrites::ALL
                },
            })],
            compilation_options: Default::default(),
        }),
        depth_stencil: (!post).then_some(DepthStencilState {
            format: DEPTH,
            depth_write_enabled: Some(!blend),
            depth_compare: Some(CompareFunction::LessEqual),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        primitive: Default::default(),
        multisample: Default::default(),
        multiview_mask: None,
        cache: None,
    })
}

fn attachment(view: &TextureView, load: LoadOp<Color>) -> Option<RenderPassColorAttachment<'_>> {
    Some(RenderPassColorAttachment {
        view,
        depth_slice: None,
        resolve_target: None,
        ops: Operations {
            load,
            store: StoreOp::Store,
        },
    })
}

fn instance_buffer(device: &Device, bytes: u64) -> Buffer {
    device.create_buffer(&BufferDescriptor {
        label: Some("poses"),
        size: bytes.next_power_of_two(),
        usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

impl Renderer {
    pub fn new(device: Device, queue: Queue) -> Self {
        Self::build(device, queue, true)
    }

    fn build(device: Device, queue: Queue, cull: bool) -> Self {
        let solid_shader = device.create_shader_module(include_wgsl!("solid.wgsl"));
        let final_shader = device.create_shader_module(include_wgsl!("finish.wgsl"));
        let finish = pipeline(&device, &final_shader, None, true, false);
        let visibility = ShaderStages::FRAGMENT;
        let group = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                BindGroupLayoutEntry {
                    binding: 0,
                    visibility: ShaderStages::VERTEX_FRAGMENT,
                    ty: BindingType::Buffer {
                        ty: BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                BindGroupLayoutEntry {
                    binding: 1,
                    visibility,
                    ty: BindingType::Texture {
                        sample_type: TextureSampleType::Float { filterable: true },
                        view_dimension: TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                BindGroupLayoutEntry {
                    binding: 2,
                    visibility,
                    ty: BindingType::Sampler(SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            bind_group_layouts: &[Some(&group)],
            ..Default::default()
        });
        let solid = pipeline(&device, &solid_shader, Some(&layout), false, false);
        let lights = pipeline(&device, &solid_shader, Some(&layout), false, true);
        let globals = device.create_buffer(&BufferDescriptor {
            label: Some("camera"),
            size: 16,
            usage: BufferUsages::COPY_DST | BufferUsages::UNIFORM,
            mapped_at_creation: false,
        });
        let sampler = device.create_sampler(&SamplerDescriptor {
            min_filter: FilterMode::Linear,
            mag_filter: FilterMode::Linear,
            ..Default::default()
        });
        let atlas = upload(&device, &queue);
        let material = bindings(
            &device,
            &group,
            &globals,
            BindingResource::TextureView(&atlas),
            BindingResource::Sampler(&sampler),
        );
        let meshes = Meshes::load(cull);
        let init = |usage, contents| {
            device.create_buffer_init(&BufferInitDescriptor {
                label: None,
                usage,
                contents,
            })
        };
        let vertices = init(BufferUsages::VERTEX, bytemuck::cast_slice(&meshes.vertices));
        let indices = init(BufferUsages::INDEX, bytemuck::cast_slice(&meshes.indices));
        let instances = instance_buffer(&device, 65536);
        Self {
            device,
            queue,
            solid,
            lights,
            finish,
            material,
            globals,
            vertices,
            indices,
            instances,
            parts: meshes.parts,
            commands: Commands::default(),
            frame: None,
        }
    }

    fn resize(&mut self, pixels: [u32; 2]) {
        let usage = TextureUsages::RENDER_ATTACHMENT;
        let target =
            |format| texture(&self.device, format, pixels, usage).create_view(&Default::default());
        let paint = target(PAINT);
        let depth = target(DEPTH);
        let output = texture(
            &self.device,
            OUTPUT,
            pixels,
            usage | TextureUsages::COPY_SRC,
        );
        let display = output.create_view(&Default::default());
        let source = bindings(
            &self.device,
            &self.finish.get_bind_group_layout(0),
            &self.globals,
            BindingResource::TextureView(&paint),
            BindingResource::TextureView(&depth),
        );
        self.frame = Some(Frame {
            previous: Vec::new(),
            unit: None,
            paint,
            depth,
            output,
            display,
            source,
        });
    }

    pub fn device(&self) -> &Device {
        &self.device
    }

    pub fn draw(&mut self, scene: &mut Scene) -> (TextureView, Stats) {
        let [w, h] = scene.pixels;
        if self
            .frame
            .as_ref()
            .is_none_or(|f| f.output.width() != w || f.output.height() != h)
        {
            self.resize(scene.pixels);
        }
        let frame = self.frame.as_mut().expect("sized render target");
        let (stats, input, output) = self.commands.encode(scene, &self.parts, frame);
        if input.empty() {
            return (frame.display.clone(), stats);
        }
        self.queue.write_buffer(
            &self.globals,
            0,
            bytemuck::cast_slice(&[w as f32, h as f32, scene.unit, 0.]),
        );
        let data = bytemuck::cast_slice(&self.commands.data);
        if self.instances.size() < data.len() as u64 {
            self.instances = instance_buffer(&self.device, data.len() as u64);
        }
        self.queue.write_buffer(&self.instances, 0, data);
        let mut encoder = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("solid toys"),
                color_attachments: &[attachment(&frame.paint, LoadOp::Clear(Color::TRANSPARENT))],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: &frame.depth,
                    depth_ops: Some(Operations {
                        load: LoadOp::Clear(1.),
                        store: StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            let size = input.max - input.min;
            pass.set_scissor_rect(input.min.x, input.min.y, size.x, size.y);
            pass.set_pipeline(&self.solid);
            pass.set_bind_group(0, &self.material, &[]);
            pass.set_index_buffer(self.indices.slice(..), IndexFormat::Uint32);
            pass.set_vertex_buffer(0, self.vertices.slice(..));
            let mut lights = false;
            for batch in &self.commands.batches {
                if batch.blend && !lights {
                    pass.set_pipeline(&self.lights);
                    lights = true;
                }
                pass.set_vertex_buffer(1, self.instances.slice(batch.start..));
                pass.draw_indexed(batch.indices.clone(), 0, 0..batch.count);
            }
        }
        {
            // Paint and depth are scratch targets. Only the finished image
            // survives between frames, including the pixels outside the scissor.
            let load = if output[0] == Rect::screen(scene.pixels) {
                LoadOp::Clear(Color::TRANSPARENT)
            } else {
                LoadOp::Load
            };
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("finish"),
                color_attachments: &[attachment(&frame.display, load)],
                ..Default::default()
            });
            pass.set_pipeline(&self.finish);
            pass.set_bind_group(0, &frame.source, &[]);
            for area in output.into_iter().filter(|area| !area.empty()) {
                let size = area.max - area.min;
                pass.set_scissor_rect(area.min.x, area.min.y, size.x, size.y);
                pass.draw(0..3, 0..1);
            }
        }
        self.queue.submit([encoder.finish()]);
        (frame.display.clone(), stats)
    }

    /// Only the test camera ever takes a frame off the device.
    #[cfg(any(feature = "glossary", test))]
    pub fn photograph(&self) -> Result<image::RgbaImage, Box<dyn std::error::Error>> {
        let texture = &self.frame.as_ref().ok_or("no frame")?.output;
        let extent = texture.size();
        let row = extent.width * 4;
        let stride = row.next_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = self.device.create_buffer(&BufferDescriptor {
            label: Some("photograph"),
            size: stride as u64 * extent.height as u64,
            usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            texture.as_image_copy(),
            TexelCopyBufferInfo {
                buffer: &buffer,
                layout: TexelCopyBufferLayout {
                    bytes_per_row: Some(stride),
                    ..Default::default()
                },
            },
            extent,
        );
        self.queue.submit([encoder.finish()]);
        let (tx, rx) = std::sync::mpsc::sync_channel(1);
        buffer.slice(..).map_async(MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        self.device.poll(PollType::wait_indefinitely())?;
        rx.recv()??;
        let mapped = buffer.slice(..).get_mapped_range()?;
        let mut pixels = Vec::with_capacity((row * extent.height) as usize);
        for bytes in mapped.chunks_exact(stride as usize) {
            pixels.extend_from_slice(&bytes[..row as usize]);
        }
        Ok(
            image::RgbaImage::from_raw(extent.width, extent.height, pixels)
                .ok_or("invalid frame size")?,
        )
    }
}

#[test]
fn motion_matches_a_full_repaint() {
    use crate::game::{Action, Display, Game, Selection};
    use glam::vec2;
    use std::time::Duration;

    let mut retained = crate::acceptance::gpu();
    // Preserve the archive order and repaint every pixel for the reference.
    let mut reference = Renderer::build(retained.device.clone(), retained.queue.clone(), false);
    let mut compare = |mut scene: Scene, board, time| {
        if let Some(frame) = &mut reference.frame {
            frame.unit = None;
        }
        retained.draw(&mut scene);
        reference.draw(&mut scene);
        let got = retained.photograph().unwrap();
        let expected = reference.photograph().unwrap();
        if got != expected {
            let delta = got
                .enumerate_pixels()
                .filter(|(x, y, p)| *p != expected.get_pixel(*x, *y))
                .map(|(x, y, _)| (x, y))
                .collect::<Vec<_>>();
            panic!(
                "Board {board} at {time} ms changed {} pixels, first at {:?}",
                delta.len(),
                delta[0]
            );
        }
    };
    let display = Display {
        pixels: [1280, 800],
        density: 1.33,
        insets: [0., 0., 73.],
    };
    for (board, other, left, right) in [
        (2, 7, vec2(212., 74.), vec2(104., 440.)),
        (1, 0, vec2(90., 158.), vec2(200., 182.)),
        (3, 6, vec2(104., 533.), vec2(76., 612.)),
        (4, 5, vec2(340., 152.), vec2(66., 532.)),
        (8, 7, vec2(79., 609.), vec2(340., 606.)),
    ] {
        let mut game = Game::new(
            display,
            Selection {
                board,
                other,
                focus: 0,
            },
        );
        compare(game.scene(), board, 0);
        for (side, point) in [left, right].into_iter().enumerate() {
            let pos = game.layout.shelves[side].origin + point * game.layout.scale;
            for action in [Action::Press, Action::Release] {
                game.pointer(action, side as i32, pos, Duration::ZERO);
            }
        }
        for t in [
            0, 16, 81, 210, 402, 615, 859, 1000, 1250, 1499, 1700, 1945, 2164, 2350, 2587, 2830,
        ] {
            game.outlines = (210..2350).contains(&t);
            game.tick(Duration::from_millis(t));
            compare(game.scene(), board, t);
        }
        game.playback(true, true);
        compare(game.scene(), board, 3000);
    }
}
