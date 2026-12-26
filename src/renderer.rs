//! A single GPU scene shared by GPUI, the Android glossary camera and host tests.
pub use crate::scene::Scene;
use crate::{
    damage::{MAX_RECTS, Placement, Rect, changed, coalesce, insert_rect},
    meshes::{Meshes, Part, Vertex},
    scene::{Instance, Item},
};
use std::{cell::Cell, cmp::Ordering, collections::HashMap, ops::Range};
use wgpu::{
    util::{BufferInitDescriptor, DeviceExt},
    *,
};

pub const TRIANGLE_LIMIT: u32 = 2_000_000;
const PAINT: TextureFormat = TextureFormat::Rgba8Unorm;
const DEPTH: TextureFormat = TextureFormat::Depth16Unorm;
const OUTPUT: TextureFormat = TextureFormat::Rgba8Unorm;

#[derive(Clone, Copy, PartialEq, Eq)]
enum PassKind {
    Opaque,
    Clipped,
    Blend,
}

struct Batch {
    vertex_offset: u64,
    indices: Range<u32>,
    start: u64,
    count: u32,
    kind: PassKind,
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

struct ScissoredDraw {
    rect: Rect,
    batches: Range<usize>,
}

#[derive(Default)]
struct Commands {
    batches: Vec<Batch>,
    data: Vec<Instance>,
    placements: Vec<Placement>,
    out_rects: Vec<Rect>,
    in_rects: Vec<Rect>,
    kept_static: Vec<Placement>,
    repair_rects: Vec<Rect>,
    dynamic: Vec<Placement>,
    repairs: Vec<ScissoredDraw>,
    dynamic_draws: Vec<ScissoredDraw>,
    full_static_batches: Range<usize>,
    full_static_rebuild: bool,
    direct_finish: bool,
}

impl Commands {
    fn emit_batches(
        &mut self,
        items: &[Placement],
        parts: &HashMap<String, Part>,
        region: Rect,
        stats: &mut Stats,
    ) -> Range<usize> {
        let start_batch = self.batches.len();
        for &Placement {
            item,
            bounds,
            clipped,
        } in items
        {
            if !bounds.intersects(region) {
                continue;
            }
            let part = &parts[item.name];
            let [x, y, z, _] = item.instance.model[2];
            let span = if !item.blend && x == 0. && y == 0. && z > 0. {
                &part.front
            } else {
                &part.indices
            };
            let kind = if item.blend {
                PassKind::Blend
            } else if !clipped && item.instance.params[0] == 0. && item.instance.params[2] == 0. {
                PassKind::Opaque
            } else {
                PassKind::Clipped
            };
            stats.submitted += span.len() as u32 / 3;
            if let Some(last) = self.batches[start_batch..].last_mut().filter(|last| {
                last.vertex_offset == part.vertex_offset
                    && last.indices == *span
                    && last.kind == kind
            }) {
                last.count += 1;
            } else {
                self.batches.push(Batch {
                    vertex_offset: part.vertex_offset,
                    indices: span.clone(),
                    start: (self.data.len() * size_of::<Instance>()) as u64,
                    count: 1,
                    kind,
                });
            }
            self.data.push(item.instance);
        }
        start_batch..self.batches.len()
    }

    fn encode(
        &mut self,
        scene: &mut Scene,
        parts: &HashMap<String, Part>,
        frame: &mut Frame,
    ) -> Stats {
        self.batches.clear();
        self.data.clear();
        self.placements.clear();
        self.out_rects.clear();
        self.in_rects.clear();
        self.kept_static.clear();
        self.repair_rects.clear();
        self.dynamic.clear();
        self.repairs.clear();
        self.dynamic_draws.clear();
        self.full_static_batches = 0..0;
        self.full_static_rebuild = false;
        self.direct_finish = false;

        scene.items.sort_by_key(Item::sort_key);
        // Budget the complete scene before culling. Otherwise a part omitted
        // on a full repaint could appear when only its neighbour moves.
        let mut stats = Stats {
            triangles: 4, // finish, underlay and two triangles for the GPUI rim
            ..Default::default()
        };
        let screen = Rect::screen(scene.pixels);
        for &item in &scene.items {
            let part = &parts[item.name];
            let cost = part.indices.len() as u32 / 3;
            if stats.triangles + cost > TRIANGLE_LIMIT {
                stats.omitted += 1;
                continue;
            }
            stats.triangles += cost;
            let (bounds, clipped) = Rect::project_with_clip(part, &item.instance, screen);
            self.placements.push(Placement {
                item,
                bounds,
                clipped,
            });
        }

        let full_reset = frame.unit != Some(scene.unit);
        if full_reset {
            self.out_rects.push(screen);
            frame.static_valid = false;
            frame.static_items.clear();
        } else {
            changed(
                &frame.previous,
                &self.placements,
                scene.unit,
                screen,
                &mut self.out_rects,
            );
        }
        frame.unit = Some(scene.unit);
        std::mem::swap(&mut frame.previous, &mut self.placements);
        if self.out_rects.is_empty() {
            return stats;
        }
        let allowed = (TRIANGLE_LIMIT - stats.triangles) as usize + 1;
        if self.out_rects.len() > allowed {
            coalesce(&mut self.out_rects, allowed.min(MAX_RECTS));
        }

        stats.shaded = self.out_rects.iter().map(|r| r.area() as u32).sum();
        let extra = self.out_rects.len().saturating_sub(1) as u32;
        stats.submitted = 4 + extra;

        let screen_area = screen.area();
        if !frame.static_valid {
            frame.static_items.clear();
            for &p in &frame.previous {
                if !p.item.blend {
                    frame.static_items.push(p);
                } else {
                    self.dynamic.push(p);
                }
            }
            frame.static_valid = true;
            self.full_static_rebuild = true;
            self.full_static_batches =
                self.emit_batches(&frame.static_items, parts, screen, &mut stats);
        } else {
            let mut si = 0;
            let mut ni = 0;
            let mut removed_area = 0u64;
            let static_slice = &frame.static_items;
            let new_slice = &frame.previous;
            while si < static_slice.len() && ni < new_slice.len() {
                let s = static_slice[si];
                let n = new_slice[ni];
                if n.item.blend {
                    self.dynamic.push(n);
                    ni += 1;
                    continue;
                }
                match s.item.sort_key().cmp(&n.item.sort_key()) {
                    Ordering::Less => {
                        removed_area += s.bounds.area();
                        insert_rect(&mut self.repair_rects, s.bounds, MAX_RECTS);
                        si += 1;
                    }
                    Ordering::Greater => {
                        self.dynamic.push(n);
                        ni += 1;
                    }
                    Ordering::Equal => {
                        if s.item == n.item {
                            self.kept_static.push(s);
                        } else {
                            insert_rect(&mut self.repair_rects, s.bounds, MAX_RECTS);
                            self.dynamic.push(n);
                        }
                        si += 1;
                        ni += 1;
                    }
                }
            }
            while si < static_slice.len() {
                removed_area += static_slice[si].bounds.area();
                insert_rect(&mut self.repair_rects, static_slice[si].bounds, MAX_RECTS);
                si += 1;
            }
            while ni < new_slice.len() {
                self.dynamic.push(new_slice[ni]);
                ni += 1;
            }

            let repair_area: u64 = self.repair_rects.iter().map(|r| r.area()).sum();
            if repair_area * 10 > screen_area * 4 {
                if removed_area * 10 > screen_area * 3 || self.kept_static.is_empty() {
                    // Whole board replaced (toy switch or resting screen): bake new opaque scene.
                    frame.static_items.clear();
                    self.dynamic.clear();
                    self.repair_rects.clear();
                    for &p in &frame.previous {
                        if !p.item.blend {
                            frame.static_items.push(p);
                        } else {
                            self.dynamic.push(p);
                        }
                    }
                } else {
                    // Large moving foreground (door leaf, Ferris wheel): keep only unchanged
                    // backdrop in static cache so subsequent frames skip it completely.
                    std::mem::swap(&mut frame.static_items, &mut self.kept_static);
                    self.repair_rects.clear();
                }
                self.full_static_rebuild = true;
                self.full_static_batches =
                    self.emit_batches(&frame.static_items, parts, screen, &mut stats);
            } else if !self.repair_rects.is_empty() {
                std::mem::swap(&mut frame.static_items, &mut self.kept_static);
                for idx in 0..self.repair_rects.len() {
                    let rect = self.repair_rects[idx];
                    let batches = self.emit_batches(&frame.static_items, parts, rect, &mut stats);
                    stats.submitted += 1;
                    self.repairs.push(ScissoredDraw { rect, batches });
                }
            }
        }

        // Compute disjoint padded input rects needed to shade out_rects.
        for &out_r in &self.out_rects {
            insert_rect(
                &mut self.in_rects,
                out_r.pad_input(scene.unit, screen),
                MAX_RECTS,
            );
        }

        // Check whether any dynamic item actually intersects any input rect.
        let mut any_dynamic = false;
        for idx in 0..self.in_rects.len() {
            let rect = self.in_rects[idx];
            let start_batch = self.batches.len();
            for i in 0..self.dynamic.len() {
                let Placement {
                    item,
                    bounds,
                    clipped,
                } = self.dynamic[i];
                if !bounds.intersects(rect) {
                    continue;
                }
                let part = &parts[item.name];
                let [mx, my, mz, _] = item.instance.model[2];
                let span = if !item.blend && mx == 0. && my == 0. && mz > 0. {
                    &part.front
                } else {
                    &part.indices
                };
                let kind = if item.blend {
                    PassKind::Blend
                } else if !clipped && item.instance.params[0] == 0. && item.instance.params[2] == 0.
                {
                    PassKind::Opaque
                } else {
                    PassKind::Clipped
                };
                stats.submitted += span.len() as u32 / 3;
                if let Some(last) = self.batches[start_batch..].last_mut().filter(|last| {
                    last.vertex_offset == part.vertex_offset
                        && last.indices == *span
                        && last.kind == kind
                }) {
                    last.count += 1;
                } else {
                    self.batches.push(Batch {
                        vertex_offset: part.vertex_offset,
                        indices: span.clone(),
                        start: (self.data.len() * size_of::<Instance>()) as u64,
                        count: 1,
                        kind,
                    });
                }
                self.data.push(item.instance);
            }
            let batches = start_batch..self.batches.len();
            any_dynamic |= !batches.is_empty();
            self.dynamic_draws.push(ScissoredDraw { rect, batches });
        }

        if !any_dynamic {
            self.direct_finish = true;
            self.dynamic_draws.clear();
            stats.draws = self.batches.len() + self.repairs.len() + self.out_rects.len() + 1;
        } else {
            stats.draws = self.batches.len()
                + self.repairs.len()
                + self.dynamic_draws.len()
                + self.out_rects.len()
                + 1;
        }
        stats
    }
}

pub struct Renderer {
    device: Device,
    queue: Queue,
    solid_opaque: RenderPipeline,
    solid_clip: RenderPipeline,
    lights: RenderPipeline,
    clear_static: RenderPipeline,
    seed_scratch: RenderPipeline,
    finish: RenderPipeline,
    material: BindGroup,
    globals: Buffer,
    last_globals: [f32; 4],
    vertices: Buffer,
    indices: Buffer,
    instances: Buffer,
    parts: HashMap<String, Part>,
    commands: Commands,
    recorded: Cell<bool>,
    frame: Option<Frame>,
}

struct Frame {
    previous: Vec<Placement>,
    static_items: Vec<Placement>,
    static_valid: bool,
    unit: Option<f32>,
    static_paint_view: TextureView,
    static_depth_view: TextureView,
    paint_view: TextureView,
    depth_view: TextureView,
    output: Texture,
    display: TextureView,
    static_source: BindGroup,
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
        (
            0,
            0,
            1254,
            include_bytes!("../assets/night.webp").as_slice(),
        ),
        (1260, 0, 627, include_bytes!("../assets/pal0.webp")),
        (1260, 630, 627, include_bytes!("../assets/pal1.webp")),
        (0, 1260, 627, include_bytes!("../assets/pal2.webp")),
        (630, 1260, 627, include_bytes!("../assets/pal3.webp")),
    ] {
        let img = image::load_from_memory(bytes)
            .expect("embedded texture")
            .into_rgba8();
        crate::meshes::evict_rodata(bytes);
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
    entry: &str,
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
            entry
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
            entry_point: Some(entry),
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

fn seed_pipeline(
    device: &Device,
    shader: &ShaderModule,
    layout: &PipelineLayout,
) -> RenderPipeline {
    device.create_render_pipeline(&RenderPipelineDescriptor {
        label: Some("seed_scratch"),
        layout: Some(layout),
        vertex: VertexState {
            module: shader,
            entry_point: Some("vertex"),
            buffers: &[],
            compilation_options: Default::default(),
        },
        fragment: Some(FragmentState {
            module: shader,
            entry_point: Some("seed"),
            targets: &[Some(ColorTargetState {
                format: PAINT,
                blend: None,
                write_mask: ColorWrites::ALL,
            })],
            compilation_options: Default::default(),
        }),
        depth_stencil: Some(DepthStencilState {
            format: DEPTH,
            depth_write_enabled: Some(true),
            depth_compare: Some(CompareFunction::Always),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        primitive: Default::default(),
        multisample: Default::default(),
        multiview_mask: None,
        cache: None,
    })
}

fn clear_pipeline(device: &Device, shader: &ShaderModule) -> RenderPipeline {
    let layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
        label: Some("clear_layout"),
        bind_group_layouts: &[],
        ..Default::default()
    });
    device.create_render_pipeline(&RenderPipelineDescriptor {
        label: Some("clear_static"),
        layout: Some(&layout),
        vertex: VertexState {
            module: shader,
            entry_point: Some("clear_vertex"),
            buffers: &[],
            compilation_options: Default::default(),
        },
        fragment: Some(FragmentState {
            module: shader,
            entry_point: Some("clear_fragment"),
            targets: &[Some(ColorTargetState {
                format: PAINT,
                blend: None,
                write_mask: ColorWrites::ALL,
            })],
            compilation_options: Default::default(),
        }),
        depth_stencil: Some(DepthStencilState {
            format: DEPTH,
            depth_write_enabled: Some(true),
            depth_compare: Some(CompareFunction::Always),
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
        let finish_group = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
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
                        sample_type: TextureSampleType::Float { filterable: false },
                        view_dimension: TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                BindGroupLayoutEntry {
                    binding: 2,
                    visibility,
                    ty: BindingType::Texture {
                        sample_type: TextureSampleType::Float { filterable: false },
                        view_dimension: TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
            ],
        });
        let layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            bind_group_layouts: &[Some(&group)],
            ..Default::default()
        });
        let finish_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            bind_group_layouts: &[Some(&finish_group)],
            ..Default::default()
        });
        let solid_opaque = pipeline(
            &device,
            &solid_shader,
            Some(&layout),
            "fragment_opaque",
            false,
            false,
        );
        let solid_clip = pipeline(
            &device,
            &solid_shader,
            Some(&layout),
            "fragment",
            false,
            false,
        );
        let lights = pipeline(
            &device,
            &solid_shader,
            Some(&layout),
            "fragment",
            false,
            true,
        );
        let clear_static = clear_pipeline(&device, &solid_shader);
        let seed_scratch = seed_pipeline(&device, &final_shader, &finish_layout);
        let finish = pipeline(
            &device,
            &final_shader,
            Some(&finish_layout),
            "fragment",
            true,
            false,
        );
        let globals = device.create_buffer(&BufferDescriptor {
            label: Some("view"),
            size: 16,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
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
        let Meshes {
            vertices: verts,
            indices: inds,
            parts,
        } = Meshes::load(cull);
        let vertices = device.create_buffer_init(&BufferInitDescriptor {
            label: None,
            usage: BufferUsages::VERTEX,
            contents: bytemuck::cast_slice(&verts),
        });
        drop(verts);
        let indices = device.create_buffer_init(&BufferInitDescriptor {
            label: None,
            usage: BufferUsages::INDEX,
            contents: bytemuck::cast_slice(&inds),
        });
        drop(inds);
        let instances = instance_buffer(&device, 65536);
        Self {
            device,
            queue,
            solid_opaque,
            solid_clip,
            lights,
            clear_static,
            seed_scratch,
            finish,
            material,
            globals,
            last_globals: [0.; 4],
            vertices,
            indices,
            instances,
            parts,
            commands: Commands::default(),
            recorded: Cell::new(true),
            frame: None,
        }
    }

    fn resize(&mut self, pixels: [u32; 2]) {
        let usage = TextureUsages::RENDER_ATTACHMENT;
        let target =
            |format| texture(&self.device, format, pixels, usage).create_view(&Default::default());
        let static_paint_view = target(PAINT);
        let static_depth_view = target(DEPTH);
        let paint_view = target(PAINT);
        let depth_view = target(DEPTH);
        let output = texture(
            &self.device,
            OUTPUT,
            pixels,
            usage | TextureUsages::COPY_SRC,
        );
        let display = output.create_view(&Default::default());
        let finish_layout = self.finish.get_bind_group_layout(0);
        let static_source = bindings(
            &self.device,
            &finish_layout,
            &self.globals,
            BindingResource::TextureView(&static_paint_view),
            BindingResource::TextureView(&static_depth_view),
        );
        let source = bindings(
            &self.device,
            &finish_layout,
            &self.globals,
            BindingResource::TextureView(&paint_view),
            BindingResource::TextureView(&depth_view),
        );
        self.frame = Some(Frame {
            previous: Vec::new(),
            static_items: Vec::new(),
            static_valid: false,
            unit: None,
            static_paint_view,
            static_depth_view,
            paint_view,
            depth_view,
            output,
            display,
            static_source,
            source,
        });
    }

    pub fn device(&self) -> &Device {
        &self.device
    }

    fn draw_batches<'a>(&'a self, pass: &mut RenderPass<'a>, range: Range<usize>) {
        if range.is_empty() {
            return;
        }
        pass.set_bind_group(0, &self.material, &[]);
        pass.set_index_buffer(self.indices.slice(..), IndexFormat::Uint16);
        let mut active: Option<PassKind> = None;
        let mut vbo_offset: Option<u64> = None;
        for batch in &self.commands.batches[range] {
            if active != Some(batch.kind) {
                let pipe = match batch.kind {
                    PassKind::Opaque => &self.solid_opaque,
                    PassKind::Clipped => &self.solid_clip,
                    PassKind::Blend => &self.lights,
                };
                pass.set_pipeline(pipe);
                active = Some(batch.kind);
            }
            if vbo_offset != Some(batch.vertex_offset) {
                pass.set_vertex_buffer(0, self.vertices.slice(batch.vertex_offset..));
                vbo_offset = Some(batch.vertex_offset);
            }
            pass.set_vertex_buffer(1, self.instances.slice(batch.start..));
            pass.draw_indexed(batch.indices.clone(), 0, 0..batch.count);
        }
    }

    pub fn draw(&mut self, scene: &mut Scene) -> (TextureView, Stats) {
        let (view, stats, has_work) = self.prepare(scene);
        if has_work {
            let mut encoder = self.device.create_command_encoder(&Default::default());
            self.record(&mut encoder);
            self.queue.submit([encoder.finish()]);
        }
        (view, stats)
    }

    pub fn prepare(&mut self, scene: &mut Scene) -> (TextureView, Stats, bool) {
        let [w, h] = scene.pixels;
        if self
            .frame
            .as_ref()
            .is_none_or(|f| f.output.width() != w || f.output.height() != h)
        {
            self.resize(scene.pixels);
        }
        if !self.recorded.get()
            && let Some(frame) = &mut self.frame
        {
            frame.unit = None;
        }
        let stats = {
            let frame = self.frame.as_mut().expect("sized render target");
            self.commands.encode(scene, &self.parts, frame)
        };
        if self.commands.out_rects.is_empty() {
            let view = self.frame.as_ref().expect("frame").display.clone();
            return (view, stats, false);
        }
        self.recorded.set(false);

        let globals = [w as f32, h as f32, scene.unit, 0.];
        if globals != self.last_globals {
            self.queue
                .write_buffer(&self.globals, 0, bytemuck::cast_slice(&globals));
            self.last_globals = globals;
        }
        let data = bytemuck::cast_slice(&self.commands.data);
        if !data.is_empty() {
            let len = data.len() as u64;
            if self.instances.size() < len {
                self.instances = instance_buffer(&self.device, len);
            }
            self.queue.write_buffer(&self.instances, 0, data);
        }
        let view = self.frame.as_ref().expect("frame").display.clone();
        (view, stats, true)
    }

    pub fn record(&self, encoder: &mut CommandEncoder) {
        self.recorded.set(true);
        let frame = self.frame.as_ref().expect("frame");

        if self.commands.full_static_rebuild {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("static bake"),
                color_attachments: &[attachment(
                    &frame.static_paint_view,
                    LoadOp::Clear(Color::TRANSPARENT),
                )],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: &frame.static_depth_view,
                    depth_ops: Some(Operations {
                        load: LoadOp::Clear(1.),
                        store: StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            self.draw_batches(&mut pass, self.commands.full_static_batches.clone());
        } else if !self.commands.repairs.is_empty() {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("static repair"),
                color_attachments: &[attachment(&frame.static_paint_view, LoadOp::Load)],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: &frame.static_depth_view,
                    depth_ops: Some(Operations {
                        load: LoadOp::Load,
                        store: StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            for repair in &self.commands.repairs {
                let sz = repair.rect.max - repair.rect.min;
                pass.set_scissor_rect(repair.rect.min.x, repair.rect.min.y, sz.x, sz.y);
                pass.set_pipeline(&self.clear_static);
                pass.draw(0..3, 0..1);
                self.draw_batches(&mut pass, repair.batches.clone());
            }
        }

        if !self.commands.direct_finish {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("dynamic toys"),
                color_attachments: &[attachment(
                    &frame.paint_view,
                    LoadOp::DontCare(unsafe { LoadOpDontCare::enabled() }),
                )],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: &frame.depth_view,
                    depth_ops: Some(Operations {
                        load: LoadOp::DontCare(unsafe { LoadOpDontCare::enabled() }),
                        store: StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            for draw in &self.commands.dynamic_draws {
                let sz = draw.rect.max - draw.rect.min;
                pass.set_scissor_rect(draw.rect.min.x, draw.rect.min.y, sz.x, sz.y);
                pass.set_pipeline(&self.seed_scratch);
                pass.set_bind_group(0, &frame.static_source, &[]);
                pass.draw(0..3, 0..1);
                self.draw_batches(&mut pass, draw.batches.clone());
            }
        }

        {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("contact shadows"),
                color_attachments: &[attachment(&frame.display, LoadOp::Load)],
                ..Default::default()
            });
            pass.set_pipeline(&self.finish);
            pass.set_bind_group(
                0,
                if self.commands.direct_finish {
                    &frame.static_source
                } else {
                    &frame.source
                },
                &[],
            );
            for area in &self.commands.out_rects {
                let size = area.max - area.min;
                pass.set_scissor_rect(area.min.x, area.min.y, size.x, size.y);
                pass.draw(0..3, 0..1);
            }
        }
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
            let (fx, fy) = delta[0];
            panic!(
                "Board {board} at {time} ms changed {} pixels, first at {:?}: got={:?} exp={:?}",
                delta.len(),
                delta[0],
                got.get_pixel(fx, fy),
                expected.get_pixel(fx, fy),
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

#[test]
fn offscreen_and_edge_repair_matches_a_full_repaint() {
    use crate::game::{Action, Display, Game, Selection};
    use glam::vec2;
    use std::time::Duration;

    let mut retained = crate::acceptance::gpu();
    let mut reference = Renderer::build(retained.device.clone(), retained.queue.clone(), false);
    // Zoomed portrait viewport where parts touch and extend past the screen edge.
    let display = Display {
        pixels: [360, 420],
        density: 1.0,
        insets: [0., 0., 0.],
    };
    let mut game = Game::new(
        display,
        Selection {
            board: 6,
            other: 0,
            focus: 0,
        },
    );
    let pos = game.layout.shelves[0].origin + vec2(76., 612.) * game.layout.scale;
    for action in [Action::Press, Action::Release] {
        game.pointer(action, 0, pos, Duration::ZERO);
    }
    for t in [0, 16, 120, 400, 900, 1600] {
        game.tick(Duration::from_millis(t));
        let mut scene = game.scene();
        // Shift half the board past the bottom/right edges so placements clip to the target.
        for item in &mut scene.items {
            item.instance.model[3][0] += 80.;
            item.instance.model[3][1] += 180.;
            item.instance.clip = [0., 0., 440., 600.];
        }
        if let Some(frame) = &mut reference.frame {
            frame.unit = None;
        }
        retained.draw(&mut scene);
        reference.draw(&mut scene);
        assert_eq!(
            retained.photograph().unwrap(),
            reference.photograph().unwrap(),
            "mismatch at {t} ms"
        );
    }
}
