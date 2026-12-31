//! The GPU side: shadow map, scene, shutter average, film finish, readback.
use crate::{Options, Result, Scene, lens, math, mesh::{Mesh, Vertex}};
use bytemuck::{Pod, Zeroable};
use glam::Vec2;
use std::{io::Write, sync::mpsc, time::Duration};
use wgpu::util::DeviceExt;

const HDR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
const RGBA8: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const SHADOW_SIZE: u32 = 4096;
const BATCH_BYTES: u64 = 256 * 1024 * 1024;

// Matches G in g.wgsl.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct G {
    vp: [[f32; 4]; 4],
    inv: [[f32; 4]; 4],
    sun: [[f32; 4]; 4],
    eye: [f32; 4],
    light: [f32; 4],
    res: [f32; 4],
    lens: [f32; 4],
    p: [[f32; 4]; 8],
}
const G_BYTES: u64 = 384;
const _: () = assert!(std::mem::size_of::<G>() == G_BYTES as usize);

impl G {
    fn new(scene: &dyn Scene, size: [u32; 3], t: f32, sample: u32, jitter: Vec2) -> Result<Self> {
        let [width, height, samples] = size;
        let optics = lens::at_sample(scene.camera(t), sample, samples)?;
        let shot = optics.shot;
        let (vp, inv) = optics.matrices(width, height, jitter);
        let sun = shot.light;
        let mut p = scene.params(t);
        p[7] = [sample as f32, samples as f32, shot.fov, shot.blur];
        Ok(Self {
            vp: vp.to_cols_array_2d(), inv: inv.to_cols_array_2d(),
            sun: optics.sun_matrix().to_cols_array_2d(),
            eye: [shot.eye.x, shot.eye.y, shot.eye.z, t],
            light: [sun.x, sun.y, sun.z, 2.0 * shot.radius / SHADOW_SIZE as f32],
            res: [width as f32, height as f32, (t * lens::FPS).floor(), optics.tan_half_fov],
            lens: [shot.focus, shot.aperture, shot.exposure, shot.bloom], p,
        })
    }
}

struct GpuMesh {
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    count: u32,
}

impl GpuMesh {
    fn upload(device: &wgpu::Device, vertices: &[Vertex], indices: &[u32]) -> Result<Self> {
        Ok(Self {
            vertices: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("static vertices"), contents: bytemuck::cast_slice(vertices),
                usage: wgpu::BufferUsages::VERTEX,
            }),
            indices: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("static triangle indices"), contents: bytemuck::cast_slice(indices),
                usage: wgpu::BufferUsages::INDEX,
            }),
            count: u32::try_from(indices.len())?,
        })
    }

    fn buffer(device: &wgpu::Device, bytes: u64, usage: wgpu::BufferUsages) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("reusable animated mesh buffer"), size: bytes.max(4),
            usage: usage | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false,
        })
    }

    fn dynamic(device: &wgpu::Device) -> Self {
        Self {
            vertices: Self::buffer(device, 4, wgpu::BufferUsages::VERTEX),
            indices: Self::buffer(device, 4, wgpu::BufferUsages::INDEX), count: 0,
        }
    }

    fn update(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, mesh: &Mesh) -> Result<()> {
        if !mesh.idx.len().is_multiple_of(3) { return Err("animated mesh has a partial triangle".into()); }
        if mesh.idx.iter().any(|&i| i as usize >= mesh.verts.len()) {
            return Err("animated mesh has an out-of-range index".into());
        }
        let limit = device.limits().max_buffer_size;
        for (buffer, data, usage) in [
            (&mut self.vertices, bytemuck::cast_slice::<Vertex, u8>(&mesh.verts), wgpu::BufferUsages::VERTEX),
            (&mut self.indices, bytemuck::cast_slice::<u32, u8>(&mesh.idx), wgpu::BufferUsages::INDEX),
        ] {
            let bytes = data.len() as u64;
            if bytes > limit { return Err(format!("animated buffer exceeds {limit} bytes").into()); }
            if bytes > buffer.size() {
                *buffer = Self::buffer(device, bytes.next_power_of_two().min(limit), usage);
            }
            if bytes > 0 { queue.write_buffer(buffer, 0, data); }
        }
        self.count = u32::try_from(mesh.idx.len())?;
        Ok(())
    }

    fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.count == 0 { return; }
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(0..self.count, 0, 0..1);
    }
}

/// Triangle-preserving remap: no vertex/index allocation exceeds 256 MiB, and
/// each batch's combined vertex+index payload is bounded too. Topology and
/// packed material/wind bytes survive unchanged across boundaries.
fn static_batches(device: &wgpu::Device, mesh: &Mesh) -> Result<Vec<GpuMesh>> {
    if !mesh.idx.len().is_multiple_of(3) { return Err("static mesh has a partial triangle".into()); }
    if mesh.idx.iter().any(|&i| i as usize >= mesh.verts.len()) {
        return Err("static mesh has an out-of-range index".into());
    }
    if mesh.idx.is_empty() { return Ok(Vec::new()); }
    let cap = device.limits().max_buffer_size.min(BATCH_BYTES);
    let size = (mesh.verts.len() * std::mem::size_of::<Vertex>() + mesh.idx.len() * 4) as u64;
    if size <= cap { return Ok(vec![GpuMesh::upload(device, &mesh.verts, &mesh.idx)?]); }
    let mut batches = Vec::new();
    let mut remap = vec![u32::MAX; mesh.verts.len()];
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    for tri in mesh.idx.chunks_exact(3) {
        // Assume three new vertices to keep the bound conservative and simple.
        let next = ((vertices.len() + 3) * std::mem::size_of::<Vertex>() + (indices.len() + 3) * 4) as u64;
        if next > cap && !indices.is_empty() {
            batches.push(GpuMesh::upload(device, &vertices, &indices)?);
            vertices.clear(); indices.clear(); remap.fill(u32::MAX);
        }
        for &source in tri {
            let mapped = &mut remap[source as usize];
            if *mapped == u32::MAX {
                *mapped = u32::try_from(vertices.len())?;
                vertices.push(mesh.verts[source as usize]);
            }
            indices.push(*mapped);
        }
    }
    if !indices.is_empty() { batches.push(GpuMesh::upload(device, &vertices, &indices)?); }
    Ok(batches)
}

fn uniform_entry(binding: u32, size: u64) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding, visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false,
            min_binding_size: wgpu::BufferSize::new(size),
        }, count: None,
    }
}

fn texture_entry(binding: u32, depth: bool) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding, visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture {
            sample_type: if depth { wgpu::TextureSampleType::Depth }
                else { wgpu::TextureSampleType::Float { filterable: true } },
            view_dimension: wgpu::TextureViewDimension::D2, multisampled: false,
        }, count: None,
    }
}

fn volume_entry(binding: u32, view_dimension: wgpu::TextureViewDimension) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding, visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension, multisampled: false,
        }, count: None,
    }
}

/// Upload f32 data as a 2D array (layers) or a 3D volume.
fn baked(device: &wgpu::Device, queue: &wgpu::Queue, size: [usize; 3], format: wgpu::TextureFormat,
    dimension: wgpu::TextureDimension, data: &[u8]) -> wgpu::Texture {
    device.create_texture_with_data(queue, &wgpu::TextureDescriptor {
        label: Some("baked procedural field"),
        size: wgpu::Extent3d { width: size[0] as u32, height: size[1] as u32, depth_or_array_layers: size[2] as u32 },
        mip_level_count: 1, sample_count: 1, dimension, format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING, view_formats: &[],
    }, wgpu::util::TextureDataOrder::LayerMajor, data)
}

fn sampler_entry(binding: u32, comparison: bool) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding, visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Sampler(if comparison { wgpu::SamplerBindingType::Comparison }
            else { wgpu::SamplerBindingType::Filtering }), count: None,
    }
}

fn texture_binding(binding: u32, view: &wgpu::TextureView) -> wgpu::BindGroupEntry<'_> {
    wgpu::BindGroupEntry { binding, resource: wgpu::BindingResource::TextureView(view) }
}

fn texture(device: &wgpu::Device, label: &str, width: u32, height: u32,
    format: wgpu::TextureFormat, mips: u32, usage: wgpu::TextureUsages) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label), size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: mips, sample_count: 1, dimension: wgpu::TextureDimension::D2,
        format, usage, view_formats: &[],
    })
}

fn shader(device: &wgpu::Device, name: &str, source: &str, trusted: bool) -> wgpu::ShaderModule {
    let descriptor = wgpu::ShaderModuleDescriptor { label: Some(name), source: wgpu::ShaderSource::Wgsl(source.into()) };
    // SAFETY: the scene promised, through Scene::trusted, that indices stay in range and loops end.
    if trusted { unsafe { device.create_shader_module_trusted(descriptor, wgpu::ShaderRuntimeChecks::unchecked()) } }
    else { device.create_shader_module(descriptor) }
}

fn depth_state(bias: bool) -> wgpu::DepthStencilState {
    wgpu::DepthStencilState {
        format: DEPTH, depth_write_enabled: Some(true), depth_compare: Some(wgpu::CompareFunction::LessEqual),
        stencil: Default::default(),
        bias: if bias { wgpu::DepthBiasState { constant: 2, slope_scale: 1.25, clamp: 0.0 } }
            else { Default::default() },
    }
}

#[allow(clippy::too_many_arguments)]
fn pipeline(device: &wgpu::Device, name: &str, module: &wgpu::ShaderModule,
    bindings: &wgpu::BindGroupLayout, vertex: &str, fragment: Option<&str>,
    geometry: bool, depth_stencil: Option<wgpu::DepthStencilState>,
    format: wgpu::TextureFormat, blend: Option<wgpu::BlendState>) -> wgpu::RenderPipeline {
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some(name), bind_group_layouts: &[Some(bindings)], immediate_size: 0,
    });
    let attributes = wgpu::vertex_attr_array![0 => Float32x3, 1 => Snorm8x4, 2 => Unorm8x4, 3 => Float32x2];
    let buffers = [Some(wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<Vertex>() as u64,
        step_mode: wgpu::VertexStepMode::Vertex, attributes: &attributes,
    })];
    let targets = [Some(wgpu::ColorTargetState { format, blend, write_mask: wgpu::ColorWrites::ALL })];
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(name), layout: Some(&layout),
        vertex: wgpu::VertexState {
            module, entry_point: Some(vertex), compilation_options: Default::default(),
            buffers: if geometry { &buffers } else { &[] },
        },
        primitive: wgpu::PrimitiveState { cull_mode: None, ..Default::default() },
        depth_stencil, multisample: Default::default(),
        fragment: fragment.map(|entry| wgpu::FragmentState {
            module, entry_point: Some(entry), compilation_options: Default::default(), targets: &targets,
        }),
        multiview_mask: None, cache: None,
    })
}

fn attachment(view: &wgpu::TextureView, load: wgpu::LoadOp<wgpu::Color>) -> wgpu::RenderPassColorAttachment<'_> {
    wgpu::RenderPassColorAttachment {
        view, depth_slice: None, resolve_target: None,
        ops: wgpu::Operations { load, store: wgpu::StoreOp::Store },
    }
}

/// Used when a scene does not define its own.
const DEFAULTS: [(&str, &str); 3] = [
    ("windPose", "\nfn windPose(a:Vertex)->Pose { return Pose(a.p,a.n.xyz); }"),
    ("frameLight", "\nfn frameLight()->FrameLight { return FrameLight(vec3f(0.),vec3f(0.)); }"),
    ("shade", "\nfn shade(a:Varying,n:vec3f,v:vec3f,visibility:f32)->vec3f { return a.tint*visibility*sat(dot(n,g.light.xyz)); }"),
];

// Small utility passes.
const SCREEN: &str = r#"
struct Pixel { @builtin(position) p: vec4f, @location(0) uv: vec2f, };
@vertex fn screen(@builtin(vertex_index) i: u32) -> Pixel {
    let corners = array<vec2f, 3>(vec2f(-1., -1.), vec2f(3., -1.), vec2f(-1., 3.));
    var o: Pixel;
    o.p = vec4f(corners[i], 0., 1.);
    o.uv = corners[i] * vec2f(0.5, -0.5) + vec2f(0.5);
    return o;
}
"#;

const MIP: &str = r#"
@group(0) @binding(0) var source: texture_2d<f32>;
@group(0) @binding(1) var linear: sampler;
@fragment fn downsample(p: Pixel) -> @location(0) vec4f {
    let d = 0.5 / vec2f(textureDimensions(source));
    return 0.25 * (textureSampleLevel(source, linear, p.uv + vec2f(-d.x, -d.y), 0.)
        + textureSampleLevel(source, linear, p.uv + vec2f(d.x, -d.y), 0.)
        + textureSampleLevel(source, linear, p.uv + vec2f(-d.x, d.y), 0.)
        + textureSampleLevel(source, linear, p.uv + vec2f(d.x, d.y), 0.));
}
"#;

const ACCUMULATE: &str = r#"
@group(0) @binding(0) var source: texture_2d<f32>;
@group(0) @binding(1) var<uniform> weight: vec4f;
@fragment fn accumulate(p: Pixel) -> @location(0) vec4f {
    let radiance = max(textureLoad(source, vec2i(p.p.xy), 0).rgb, vec3f(0.));
    return vec4f(radiance, 1.) * weight.x;
}
@fragment fn resolve(p: Pixel) -> @location(0) vec4f {
    let c = textureLoad(source, vec2i(p.p.xy), 0).rgb;
    // Isolate hot glints before averaging the mip chain. The finish can then
    // distinguish tiny emitters from diffuse surfaces of the same average RGB.
    let energy = mix(dot(c, vec3f(0.2126, 0.7152, 0.0722)), max(c.r, max(c.g, c.b)), 0.20);
    let excess = max(energy - 1., 0.);
    let hot = smoothstep(1.25, 3.1, energy) * excess / (1. + 0.14 * excess);
    return vec4f(c, hot);
}
"#;

const PACK: &str = r#"
@group(0) @binding(0) var source: texture_2d<f32>;
@fragment fn pack(p: Pixel) -> @location(0) vec4f {
    let c = max(textureLoad(source, vec2i(p.p.xy), 0).rgb, vec3f(0.));
    let s = select(1.055 * pow(c, vec3f(1. / 2.4)) - 0.055, c * 12.92, c <= vec3f(0.0031308));
    return vec4f(clamp(s, vec3f(0.), vec3f(1.)), 1.);
}
"#;

pub struct Renderer {
    size: [u32; 3],
    device: wgpu::Device,
    queue: wgpu::Queue,
    uniform: wgpu::Buffer,
    shadow_bind: wgpu::BindGroup,
    scene_bind: wgpu::BindGroup,
    finish_bind: wgpu::BindGroup,
    mip_binds: Vec<wgpu::BindGroup>,
    accumulate_bind: wgpu::BindGroup,
    pack_bind: wgpu::BindGroup,
    resolve_bind: wgpu::BindGroup,
    shadow_pipeline: wgpu::RenderPipeline,
    scene_pipeline: wgpu::RenderPipeline,
    sky_pipeline: wgpu::RenderPipeline,
    resolve_pipeline: wgpu::RenderPipeline,
    finish_pipeline: wgpu::RenderPipeline,
    mip_pipeline: wgpu::RenderPipeline,
    accumulate_pipeline: wgpu::RenderPipeline,
    pack_pipeline: wgpu::RenderPipeline,
    shadow: wgpu::TextureView,
    depth: wgpu::TextureView,
    hdr_levels: Vec<wgpu::TextureView>,
    composed: wgpu::TextureView,
    accumulation: wgpu::TextureView,
    output: wgpu::Texture,
    output_view: wgpu::TextureView,
    readback: wgpu::Buffer,
    row_bytes: u32,
    static_meshes: Vec<GpuMesh>,
    dynamic_mesh: GpuMesh,
}

impl Renderer {
    pub async fn new(scene: &dyn Scene, options: &Options, first: u32) -> Result<Self> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let adapter = instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            force_fallback_adapter: false, compatible_surface: None, apply_limit_buckets: false,
        }).await?;
        let info = adapter.get_info();
        let available = adapter.limits();
        if options.width.max(options.height).max(SHADOW_SIZE) > available.max_texture_dimension_2d {
            return Err("requested image or 4096-square sun map exceeds adapter texture limit".into());
        }
        let limits = wgpu::Limits {
            max_texture_dimension_2d: available.max_texture_dimension_2d,
            max_buffer_size: available.max_buffer_size,
            ..Default::default()
        };
        let heights = scene.heights();
        let (device, queue) = adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("unfilmed"), required_limits: limits,
            required_features: if heights.is_some() { wgpu::Features::FLOAT32_FILTERABLE } else { wgpu::Features::empty() },
            ..Default::default()
        }).await?;
        eprintln!("{} ({}) | {}x{} | {} samples", info.name, info.backend, options.width, options.height, options.samples);

        let size = [options.width, options.height, options.samples];
        let initial = G::new(scene, size, lens::sample_time(scene.clock() + first, 0, options.samples), 0, Vec2::ZERO)?;
        let uniform = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("shared uniform"), contents: bytemuck::bytes_of(&initial),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let shadow_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("shadow only accesses G"), entries: &[uniform_entry(0, G_BYTES)],
        });
        let scene_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("world exact bindings 0..2"),
            entries: &[uniform_entry(0, G_BYTES), texture_entry(1, true), sampler_entry(2, true),
                volume_entry(3, wgpu::TextureViewDimension::D2Array), volume_entry(4, wgpu::TextureViewDimension::D3),
                sampler_entry(5, false), volume_entry(6, wgpu::TextureViewDimension::D3),
                volume_entry(7, wgpu::TextureViewDimension::D3)],
        });
        let finish_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("finish exact bindings 0..4"),
            entries: &[uniform_entry(0, G_BYTES), texture_entry(1, true), sampler_entry(2, true),
                texture_entry(3, false), sampler_entry(4, false)],
        });
        let mip_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("mip utility"), entries: &[texture_entry(0, false), sampler_entry(1, false)],
        });
        let accumulate_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("linear sample accumulation"), entries: &[texture_entry(0, false), uniform_entry(1, 16)],
        });
        let pack_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("display pack"), entries: &[texture_entry(0, false)],
        });

        let readable = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING;
        let shadow = texture(&device, "4096 true sun depth", SHADOW_SIZE, SHADOW_SIZE,
            DEPTH, 1, readable).create_view(&Default::default());
        let depth = texture(&device, "camera depth", options.width, options.height, DEPTH, 1,
            wgpu::TextureUsages::RENDER_ATTACHMENT).create_view(&Default::default());
        let mips = options.width.max(options.height).ilog2() + 1;
        let hdr = texture(&device, "HDR scene-linear radiance", options.width, options.height,
            HDR, mips, readable);
        let hdr_view = hdr.create_view(&Default::default());
        let hdr_levels: Vec<_> = (0..mips).map(|level| hdr.create_view(&wgpu::TextureViewDescriptor {
            label: Some("isolated HDR mip"), base_mip_level: level, mip_level_count: Some(1),
            ..Default::default()
        })).collect();
        let composed = texture(&device, "linear display finish", options.width, options.height,
            HDR, 1, readable).create_view(&Default::default());
        let accumulation = texture(&device, "scene-linear HDR shutter accumulation", options.width,
            options.height, HDR, 1, readable).create_view(&Default::default());
        // Rgba8Unorm, deliberately NOT an sRGB render target: pack encodes sRGB.
        let output = texture(&device, "packed display RGBA8", options.width, options.height, RGBA8, 1,
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC);
        let output_view = output.create_view(&Default::default());
        let linear = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("linear trilinear clamp"), mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear, mipmap_filter: wgpu::MipmapFilterMode::Linear,
            address_mode_u: wgpu::AddressMode::ClampToEdge, address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge, ..Default::default()
        });
        let pcf = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("sun linear PCF LessEqual"), compare: Some(wgpu::CompareFunction::LessEqual),
            mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear,
            address_mode_u: wgpu::AddressMode::ClampToEdge, address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge, ..Default::default()
        });
        let heights = match heights {
            Some(h) if h.metres.len() != h.size * h.size * h.layers => return Err("Heights needs size * size * layers values".into()),
            Some(h) => baked(&device, &queue, [h.size, h.size, h.layers], wgpu::TextureFormat::R32Float,
                wgpu::TextureDimension::D2, bytemuck::cast_slice(&h.metres)),
            None => baked(&device, &queue, [1; 3], wgpu::TextureFormat::R8Unorm, wgpu::TextureDimension::D2, &[0]),
        };
        let field = math::volume();
        let one = |c: usize| {
            let data: Vec<u8> = field.iter().map(|v| v[c]).collect();
            baked(&device, &queue, [math::VOLUME; 3], wgpu::TextureFormat::R8Unorm, wgpu::TextureDimension::D3, &data).create_view(&Default::default())
        };
        let noise = baked(&device, &queue, [math::VOLUME; 3], RGBA8, wgpu::TextureDimension::D3, bytemuck::cast_slice(&field));
        let (soft, fine) = (one(2), one(3));
        let heights = heights.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() });
        let noise = noise.create_view(&Default::default());
        let tile = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("linear repeat"), mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear, mipmap_filter: wgpu::MipmapFilterMode::Linear,
            address_mode_u: wgpu::AddressMode::Repeat, address_mode_v: wgpu::AddressMode::Repeat,
            address_mode_w: wgpu::AddressMode::Repeat, ..Default::default()
        });
        let shadow_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("depth-only G without sampled sun attachment"), layout: &shadow_layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: uniform.as_entire_binding() }],
        });
        let scene_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("world G, sun, PCF"), layout: &scene_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: uniform.as_entire_binding() },
                texture_binding(1, &shadow),
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&pcf) },
                texture_binding(3, &heights), texture_binding(4, &noise),
                wgpu::BindGroupEntry { binding: 5, resource: wgpu::BindingResource::Sampler(&tile) },
                texture_binding(6, &soft), texture_binding(7, &fine),
            ],
        });
        let finish_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("finish G, sun, PCF, mipmapped HDR, linear"), layout: &finish_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: uniform.as_entire_binding() },
                texture_binding(1, &shadow),
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&pcf) },
                texture_binding(3, &hdr_view),
                wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::Sampler(&linear) },
            ],
        });
        let mip_binds: Vec<_> = hdr_levels.iter().take(mips as usize - 1).map(|view| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("read previous disjoint mip"), layout: &mip_layout,
                entries: &[texture_binding(0, view),
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&linear) }],
            })
        }).collect();
        let weight = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("reciprocal shutter sample count"),
            contents: bytemuck::cast_slice(&[1.0 / options.samples as f32, 0.0, 0.0, 0.0]),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let accumulate_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("sample and weight"), layout: &accumulate_layout,
            entries: &[texture_binding(0, &hdr_levels[0]),
                wgpu::BindGroupEntry { binding: 1, resource: weight.as_entire_binding() }],
        });
        let pack_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("completed shutter integration"), layout: &pack_layout,
            entries: &[texture_binding(0, &composed)],
        });

        let resolve_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("integrated HDR resolve source"), layout: &pack_layout,
            entries: &[texture_binding(0, &accumulation)],
        });

        // Validation errors are collected during initial compilation, before any
        // raw frames are written. Pipelines are then reused for the entire run.
        let compile_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let g = include_str!("g.wgsl");
        let mut world_source = format!("{g}\n{}\n{}", include_str!("common.wgsl"), scene.shader());
        for (name, code) in DEFAULTS { if !world_source.contains(&format!("fn {name}(")) { world_source += code; } }
        let world = shader(&device, "scene", &world_source, scene.trusted());
        let finish = shader(&device, "finish.wgsl", &format!("{g}\n{}", include_str!("finish.wgsl")), false);
        let mip_shader = shader(&device, "mip utility", &format!("{SCREEN}\n{MIP}"), false);
        let accumulate_shader = shader(&device, "accumulation utility", &format!("{SCREEN}\n{ACCUMULATE}"), false);
        let pack_shader = shader(&device, "pack utility", &format!("{SCREEN}\n{PACK}"), false);
        let shadow_pipeline = pipeline(&device, "sun shadow depth", &world, &shadow_layout,
            "shadow_vertex", None, true, Some(depth_state(true)), HDR, None);
        let scene_pipeline = pipeline(&device, "scene / surface", &world, &scene_layout,
            "scene", Some("surface"), true, Some(depth_state(false)), HDR, None);
        let mut sky_depth = depth_state(false);
        sky_depth.depth_write_enabled = Some(false);
        let sky_pipeline = pipeline(&device, "scene sky behind geometry", &world, &scene_layout,
            "sky_vertex", Some("sky_fragment"), false, Some(sky_depth), HDR, None);
        let resolve_pipeline = pipeline(&device, "integrated HDR to mip base", &accumulate_shader,
            &pack_layout, "screen", Some("resolve"), false, None, HDR, None);
        let finish_entry = "compose";
        let finish_pipeline = pipeline(&device, "screen / compose", &finish, &finish_layout,
            "screen", Some(finish_entry), false, None, HDR, None);
        let mip_pipeline = pipeline(&device, "HDR mipchain", &mip_shader, &mip_layout,
            "screen", Some("downsample"), false, None, HDR, None);
        let add = wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One,
            operation: wgpu::BlendOperation::Add,
        };
        let accumulate_pipeline = pipeline(&device, "linear shutter integration", &accumulate_shader,
            &accumulate_layout, "screen", Some("accumulate"), false, None, HDR,
            Some(wgpu::BlendState { color: add, alpha: add }));
        let pack_pipeline = pipeline(&device, "RGBA8 pack", &pack_shader, &pack_layout,
            "screen", Some("pack"), false, None, RGBA8, None);
        if let Some(error) = compile_scope.pop().await {
            return Err(format!("the shader did not compile: {error}").into());
        }

        let row_bytes = (options.width * 4).div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT)
            * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let readback_size = u64::from(row_bytes) * u64::from(options.height);
        if readback_size > device.limits().max_buffer_size {
            return Err("readback exceeds adapter buffer limit".into());
        }
        let readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("aligned native RGBA readback"), size: readback_size,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false,
        });
        let mut world_mesh = Mesh::default();
        scene.build(&mut world_mesh);
        let static_meshes = static_batches(&device, &world_mesh)?;
        eprintln!("world: {} vertices, {} triangles, {} GPU batches | pipelines compiled",
            world_mesh.verts.len(), world_mesh.idx.len() / 3, static_meshes.len());
        drop(world_mesh);
        let dynamic_mesh = GpuMesh::dynamic(&device);
        Ok(Self {
            size, device, queue, uniform, shadow_bind, scene_bind, finish_bind, mip_binds,
            accumulate_bind, pack_bind, resolve_bind, shadow_pipeline, scene_pipeline, sky_pipeline,
            resolve_pipeline, finish_pipeline,
            mip_pipeline, accumulate_pipeline, pack_pipeline, shadow, depth, hdr_levels,
            composed, accumulation, output, output_view, readback, row_bytes,
            static_meshes, dynamic_mesh,
        })
    }

    pub fn render(&mut self, scene: &dyn Scene, frame: u32, jitters: &[Vec2],
        dynamic: &mut Mesh, output: &mut dyn Write) -> Result<()> {
        let [width, height, samples] = self.size;
        for sample in 0..samples {
            let time = lens::sample_time(scene.clock() + frame, sample, samples);
            let g = G::new(scene, self.size, time, sample, jitters[sample as usize])?;
            self.queue.write_buffer(&self.uniform, 0, bytemuck::bytes_of(&g));
            dynamic.clear();
            scene.animate(dynamic, time);
            self.dynamic_mesh.update(&self.device, &self.queue, dynamic)?;

            let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("one shutter sample: sun, scene, HDR integration"),
            });
            {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("true sun shadow: static wind and animated meshes"), color_attachments: &[],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view: &self.shadow,
                        depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                        stencil_ops: None,
                    }), ..Default::default()
                });
                pass.set_pipeline(&self.shadow_pipeline);
                pass.set_bind_group(0, &self.shadow_bind, &[]);
                for mesh in &self.static_meshes { mesh.draw(&mut pass); }
                self.dynamic_mesh.draw(&mut pass);
            }
            {
                // The sky is a real scene-owned background behind all geometry.
                let colors = [Some(attachment(&self.hdr_levels[0], wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT)))];
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("scene-linear geometry and background"), color_attachments: &colors,
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view: &self.depth,
                        depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Discard }),
                        stencil_ops: None,
                    }), ..Default::default()
                });
                pass.set_bind_group(0, &self.scene_bind, &[]);
                pass.set_pipeline(&self.scene_pipeline);
                for mesh in &self.static_meshes { mesh.draw(&mut pass); }
                self.dynamic_mesh.draw(&mut pass);
                // Far-depth sky: preserve all geometry and allow early depth rejection.
                pass.set_pipeline(&self.sky_pipeline);
                pass.draw(0..3, 0..1);
            }
            {
                let load = if sample == 0 { wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT) } else { wgpu::LoadOp::Load };
                let colors = [Some(attachment(&self.accumulation, load))];
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("weighted scene-linear HDR integration"), color_attachments: &colors, ..Default::default()
                });
                pass.set_pipeline(&self.accumulate_pipeline);
                pass.set_bind_group(0, &self.accumulate_bind, &[]);
                pass.draw(0..3, 0..1);
            }
            // Submit before changing G or streamed geometry; queue ordering
            // preserves each sample without a CPU/GPU round trip per sample.
            self.queue.submit([encoder.finish()]);
        }
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("pack integrated frame and readback"),
        });
        {
            let colors = [Some(attachment(&self.hdr_levels[0], wgpu::LoadOp::Clear(wgpu::Color::BLACK)))];
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("resolve shutter-integrated HDR"), color_attachments: &colors, ..Default::default()
            });
            pass.set_pipeline(&self.resolve_pipeline);
            pass.set_bind_group(0, &self.resolve_bind, &[]);
            pass.draw(0..3, 0..1);
        }
        for (level, bind) in self.mip_binds.iter().enumerate() {
            let colors = [Some(attachment(&self.hdr_levels[level + 1], wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT)))];
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("integrated HDR bloom mipchain"), color_attachments: &colors, ..Default::default()
            });
            pass.set_pipeline(&self.mip_pipeline);
            pass.set_bind_group(0, bind, &[]);
            pass.draw(0..3, 0..1);
        }
        {
            let colors = [Some(attachment(&self.composed, wgpu::LoadOp::Clear(wgpu::Color::BLACK)))];
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("neutral film finish after shutter integration"), color_attachments: &colors, ..Default::default()
            });
            pass.set_pipeline(&self.finish_pipeline);
            pass.set_bind_group(0, &self.finish_bind, &[]);
            pass.draw(0..3, 0..1);
        }
        {
            let colors = [Some(attachment(&self.output_view, wgpu::LoadOp::Clear(wgpu::Color::BLACK)))];
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("sRGB RGBA8, opaque alpha"), color_attachments: &colors, ..Default::default()
            });
            pass.set_pipeline(&self.pack_pipeline);
            pass.set_bind_group(0, &self.pack_bind, &[]);
            pass.draw(0..3, 0..1);
        }
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &self.output, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &self.readback,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0, bytes_per_row: Some(self.row_bytes), rows_per_image: Some(height),
                },
            },
            wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        );
        let submission = self.queue.submit([encoder.finish()]);
        let (sender, receiver) = mpsc::sync_channel(1);
        self.readback.slice(..).map_async(wgpu::MapMode::Read, move |result| { let _ = sender.send(result); });
        self.device.poll(wgpu::PollType::Wait {
            submission_index: Some(submission), timeout: Some(Duration::from_secs(60)),
        })?;
        receiver.recv_timeout(Duration::from_secs(60))??;
        let mapped = self.readback.slice(..).get_mapped_range()?;
        let write_result: std::io::Result<()> = (|| {
            for row in mapped.chunks_exact(self.row_bytes as usize).take(height as usize) {
                output.write_all(&row[..width as usize * 4])?;
            }
            Ok(())
        })();
        drop(mapped);
        self.readback.unmap();
        write_result?;
        Ok(())
    }
}
