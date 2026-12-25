//! A resource pack's `core/sky`, `core/stars`, and Minecraft 26.4 ("Deep Freeze")
//! `core/sky_occluder` shaders: the overworld's sky disc, stars, and lower-hemisphere celestial
//! occluder drawn with the pack's GLSL (`SkyRenderer.renderSkyDisc`, `renderStars`,
//! `sky_occluder`), or the built-in WGSL occluder. Without a pack override, the sky disc and
//! stars draw natively (`fs_sky` in terrain.wgsl, stars.rs).

use crate::core_shader::{CoreProgram, Glue};
use glam::Mat4;
use wgpu::util::DeviceExt;

/// `DefaultVertexFormat.POSITION`: the disc's, stars', and sky occluder's vertices.
pub(crate) const GLUE: Glue = Glue {
    inputs: &[("Position", "vec3")],
    prelude: "layout(location = 0) in vec3 hz_position;",
    setup: "Position = hz_position;",
    // 26.3's ProjMat already has wgpu's reversed 0 to 1 depth (Projection: zZeroToOne).
    finish: "",
    vertex_id: "int(gl_VertexIndex)",
};

/// Each uniform block's offset in the one buffer (`core_shader::BLOCKS` order).
const BLOCK_OFFSETS: [u64; 4] = [0, 256, 512, 768];
const BLOCK_SIZES: [u64; 4] = [48, 64, 160, 48];

/// Radius of the Overworld sky disc and lower-hemisphere celestial occluder.
pub(crate) const OCCLUDER_RADIUS: f32 = 512.0;
/// Horizon plane height (`y = 0`) for the Overworld celestial occluder rim.
pub(crate) const OCCLUDER_HORIZON_Y: f32 = 0.0;
/// Nadir apex height (`y = -512`) closing the lower hemisphere below the camera.
pub(crate) const OCCLUDER_NADIR_Y: f32 = -512.0;
/// Number of azimuthal sectors around the occluder's horizon rim (22.5° per sector).
pub(crate) const OCCLUDER_SEGMENTS: usize = 16;
/// Elevation sine below which celestial bodies are 100% occluded by horizon fog (`~-2.3°`).
pub(crate) const OCCLUDER_BORDER_START_SIN: f32 = -0.04;
/// Elevation sine at or above which occlusion reaches 0 (preserving sunrise/sunset glow).
pub(crate) const OCCLUDER_BORDER_END_SIN: f32 = 0.0;

/// Built-in WGSL shader for Minecraft 26.4's Overworld lower skybox celestial occluder
/// (`sky_occluder.vsh` / `sky_occluder.fsh`). Uses the same 4-block std140 uniform layout as
/// [`uniforms`] and smoothly blends the lower hemisphere into `fog.fog_color` below `y = 0`.
pub(crate) const SKY_OCCLUDER_WGSL: &str = r#"
struct Globals {
    data0: vec4<f32>,
    data1: vec4<f32>,
    data2: vec4<f32>,
}

struct Projection {
    proj_mat: mat4x4<f32>,
}

struct DynamicTransforms {
    model_view_mat: mat4x4<f32>,
    texture_mat: mat4x4<f32>,
    color_modulator: vec4<f32>,
    model_offset: vec4<f32>,
}

struct Fog {
    fog_color: vec4<f32>,
    env_render: vec4<f32>,
    sky_clouds: vec4<f32>,
}

@group(0) @binding(0) var<uniform> globals: Globals;
@group(0) @binding(1) var<uniform> projection: Projection;
@group(0) @binding(2) var<uniform> transforms: DynamicTransforms;
@group(0) @binding(3) var<uniform> fog: Fog;

struct OccluderOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
}

const BORDER_START_SIN: f32 = -0.04;
const BORDER_END_SIN: f32 = 0.0;

@vertex fn vs_sky_occluder(@location(0) position: vec3<f32>) -> OccluderOut {
    let clip = projection.proj_mat * transforms.model_view_mat * vec4<f32>(position, 1.0);
    return OccluderOut(clip, position);
}

@fragment fn fs_sky_occluder(in: OccluderOut) -> @location(0) vec4<f32> {
    let dir = normalize(in.world_pos);
    let alpha = (1.0 - smoothstep(BORDER_START_SIN, BORDER_END_SIN, dir.y))
        * transforms.color_modulator.a;
    if alpha <= 0.0 {
        discard;
    }
    return vec4<f32>(fog.fog_color.rgb, alpha);
}
"#;

/// Dimension sky type for Minecraft 26.4's `minecraft:visual/has_sky_occluder` environment
/// attribute.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SkyDimension {
    Overworld,
    Nether,
    End,
}

impl SkyDimension {
    /// Default value of `minecraft:visual/has_sky_occluder`: `true` for the Overworld,
    /// `false` for the Nether and the End.
    #[allow(dead_code)]
    pub(crate) const fn has_sky_occluder(self) -> bool {
        matches!(self, Self::Overworld)
    }
}

/// Whether the lower-hemisphere celestial occluder should run for this frame.
///
/// Disabled on the title panorama and in Nether/End skies unless explicitly overridden by the
/// `minecraft:visual/has_sky_occluder` environment attribute.
#[allow(dead_code)]
pub(crate) fn should_draw_sky_occluder(
    dimension: SkyDimension,
    has_sky_occluder_override: Option<bool>,
    is_title: bool,
) -> bool {
    !is_title && horizon_version::active_protocol_id() >= 778 && has_sky_occluder_override.unwrap_or_else(|| dimension.has_sky_occluder())
}

/// Smooth occlusion alpha in `[0.0, 1.0]` for a normalized view-ray elevation sine (`dir.y`).
///
/// Mirrors `fs_sky_occluder`:
/// - `elevation_sin >= OCCLUDER_BORDER_END_SIN` (at or above the horizon): `0.0`, preserving
///   sunrise/sunset glow and above-horizon celestial bodies.
/// - `elevation_sin <= OCCLUDER_BORDER_START_SIN` (below the horizon border): `1.0`, masking
///   sun, moon, and stars cleanly into the horizon fog color.
/// - Between the two bounds: cubic Hermite fade (`1.0 - smoothstep(start, end, elevation_sin)`).
#[allow(dead_code)]
pub(crate) fn occluder_alpha_at_elevation(elevation_sin: f32) -> f32 {
    let t = ((elevation_sin - OCCLUDER_BORDER_START_SIN)
        / (OCCLUDER_BORDER_END_SIN - OCCLUDER_BORDER_START_SIN))
        .clamp(0.0, 1.0);
    let smooth = t * t * (3.0 - 2.0 * t);
    1.0 - smooth
}

/// Smooth occlusion alpha in `[0.0, 1.0]` along an arbitrary view-ray direction.
#[allow(dead_code)]
pub(crate) fn occluder_alpha_for_direction(dir: [f32; 3]) -> f32 {
    let len_sq = dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2];
    if len_sq <= f32::EPSILON {
        return 0.0;
    }
    occluder_alpha_at_elevation(dir[1] / len_sq.sqrt())
}

/// Blends a celestial color (sun, moon, or stars) into `fog_rgb` using the Overworld celestial
/// occluder mask when `enabled` is true. Leaves Nether/End skies untouched when `enabled` is false.
#[allow(dead_code)]
pub(crate) fn occlude_celestial_color(
    celestial_rgb: [f32; 3],
    fog_rgb: [f32; 3],
    dir: [f32; 3],
    enabled: bool,
) -> [f32; 3] {
    if !enabled {
        return celestial_rgb;
    }
    let alpha = occluder_alpha_for_direction(dir);
    [
        celestial_rgb[0] * (1.0 - alpha) + fog_rgb[0] * alpha,
        celestial_rgb[1] * (1.0 - alpha) + fog_rgb[1] * alpha,
        celestial_rgb[2] * (1.0 - alpha) + fog_rgb[2] * alpha,
    ]
}

/// `SkyRenderer.buildSkyDisc(16)`: a fan around the point 16 above the camera, out to 512 every
/// 45 degrees, as a triangle list.
pub(crate) fn disc_triangles() -> Vec<[f32; 3]> {
    let rim: Vec<[f32; 3]> = (-180..=180)
        .step_by(45)
        .map(|i: i32| {
            let a = (i as f32).to_radians();
            [512.0 * a.cos(), 16.0, 512.0 * a.sin()]
        })
        .collect();
    rim.windows(2)
        .flat_map(|edge| [[0.0, 16.0, 0.0], edge[0], edge[1]])
        .collect()
}

/// Minecraft 26.4 ("Deep Freeze") lower-hemisphere celestial occluder mesh (`sky_occluder`):
/// a closed 16-sector inverted cone from the nadir `(0, -512, 0)` up to the Overworld horizon
/// rim (`y = 0`, radius `512`), with inward-facing winding toward the camera origin.
///
/// Every view ray below the horizon plane (`dir.y < 0`) intersects this shell, while all vertices
/// sit at `y <= 0` so above-horizon sky and sunrise/sunset glow are never clipped.
#[allow(dead_code)]
pub(crate) fn occluder_triangles() -> Vec<[f32; 3]> {
    let step = 360.0 / OCCLUDER_SEGMENTS as f32;
    let rim: Vec<[f32; 3]> = (0..=OCCLUDER_SEGMENTS)
        .map(|i| {
            let a = (-180.0 + i as f32 * step).to_radians();
            [
                OCCLUDER_RADIUS * a.cos(),
                OCCLUDER_HORIZON_Y,
                OCCLUDER_RADIUS * a.sin(),
            ]
        })
        .collect();
    let nadir = [0.0, OCCLUDER_NADIR_Y, 0.0];
    rim.windows(2)
        .flat_map(|edge| [nadir, edge[1], edge[0]])
        .collect()
}

/// One of the sky's pack or built-in pipelines with its vertices and uniforms.
struct Part {
    pipeline: wgpu::RenderPipeline,
    group: wgpu::BindGroup,
    uniform: wgpu::Buffer,
    vertices: wgpu::Buffer,
    count: u32,
}

impl Part {
    fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        program: &CoreProgram,
        name: &str,
        blend: Option<wgpu::BlendState>,
        triangles: &[[f32; 3]],
    ) -> Option<Self> {
        // A pack's shader is untrusted: the backend failing to compile it is an internal error.
        let validation = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let internal = device.push_error_scope(wgpu::ErrorFilter::Internal);
        let module = |stage, module: &naga::Module| {
            device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(&format!("Resource pack {name} ({stage})")),
                source: wgpu::ShaderSource::Naga(std::borrow::Cow::Owned(module.clone())),
            })
        };
        let vertex = module("vertex", &program.vertex);
        let fragment = module("fragment", &program.fragment);
        Self::from_modules(
            device,
            format,
            (&vertex, "main"),
            (&fragment, "main"),
            name,
            blend,
            triangles,
            validation,
            internal,
        )
    }

    #[allow(dead_code)]
    fn new_builtin_occluder(device: &wgpu::Device, format: wgpu::TextureFormat) -> Option<Self> {
        let validation = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let internal = device.push_error_scope(wgpu::ErrorFilter::Internal);
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Built-in sky_occluder"),
            source: wgpu::ShaderSource::Wgsl(SKY_OCCLUDER_WGSL.into()),
        });
        Self::from_modules(
            device,
            format,
            (&shader, "vs_sky_occluder"),
            (&shader, "fs_sky_occluder"),
            "sky_occluder",
            Some(wgpu::BlendState::ALPHA_BLENDING),
            &occluder_triangles(),
            validation,
            internal,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn from_modules(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        (vertex, vertex_entry): (&wgpu::ShaderModule, &str),
        (fragment, fragment_entry): (&wgpu::ShaderModule, &str),
        name: &str,
        blend: Option<wgpu::BlendState>,
        triangles: &[[f32; 3]],
        validation: wgpu::ErrorScopeGuard,
        internal: wgpu::ErrorScopeGuard,
    ) -> Option<Self> {
        // Vanilla's SKY, STARS, and SKY_OCCLUDER pipelines have no samplers: a pack that reads
        // one is not used.
        let entries: Vec<wgpu::BindGroupLayoutEntry> = (0..4)
            .map(|binding| wgpu::BindGroupLayoutEntry {
                binding,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: wgpu::BufferSize::new(BLOCK_SIZES[binding as usize]),
                },
                count: None,
            })
            .collect();
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some(name),
            entries: &entries,
        });
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(name),
            size: 1024,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let resources: Vec<wgpu::BindGroupEntry> = (0..4)
            .map(|i| wgpu::BindGroupEntry {
                binding: i as u32,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &uniform,
                    offset: BLOCK_OFFSETS[i],
                    size: wgpu::BufferSize::new(BLOCK_SIZES[i]),
                }),
            })
            .collect();
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(name),
            layout: &layout,
            entries: &resources,
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(name),
            bind_group_layouts: &[Some(&layout)],
            ..Default::default()
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(name),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: vertex,
                entry_point: Some(vertex_entry),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 12,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x3],
                })],
            },
            primitive: wgpu::PrimitiveState::default(),
            // The sky is drawn first, behind everything: no depth test, no depth write.
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(false),
                depth_compare: Some(wgpu::CompareFunction::Always),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: fragment,
                entry_point: Some(fragment_entry),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let internal = pollster::block_on(internal.pop());
        if let Some(e) = internal.or(pollster::block_on(validation.pop())) {
            log::warn!("the {name} shader is not used: {e}");
            return None;
        }
        let vertices = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some(name),
            contents: bytemuck::cast_slice(triangles),
            usage: wgpu::BufferUsages::VERTEX,
        });
        Some(Self {
            pipeline,
            group,
            uniform,
            vertices,
            count: triangles.len() as u32,
        })
    }

    fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.group, &[]);
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.draw(0..self.count, 0..1);
    }
}

/// Standalone Overworld lower-hemisphere celestial occluder pass (`sky_occluder`), usable either
/// with Minecraft 26.4's built-in WGSL shader or a resource pack's `core/sky_occluder` program.
#[allow(dead_code)]
pub(crate) struct SkyOccluder {
    part: Part,
}

#[allow(dead_code)]
impl SkyOccluder {
    /// Builds the default built-in WGSL Overworld celestial occluder pipeline.
    pub(crate) fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Option<Self> {
        Part::new_builtin_occluder(device, format).map(|part| Self { part })
    }

    /// Builds the celestial occluder pipeline from a resource pack's `core/sky_occluder` program.
    pub(crate) fn from_program(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        program: &CoreProgram,
    ) -> Option<Self> {
        Part::new(
            device,
            format,
            program,
            "sky_occluder",
            Some(wgpu::BlendState::ALPHA_BLENDING),
            &occluder_triangles(),
        )
        .map(|part| Self { part })
    }

    /// Uploads the sky uniform block (`uniforms(...)`) containing camera rotation, projection,
    /// and horizon fog color.
    pub(crate) fn prepare(
        &self,
        uploads: &mut super::upload::Uploads,
        encoder: &mut wgpu::CommandEncoder,
        sky: &[u8],
    ) {
        uploads.buffer(encoder, &self.part.uniform, 0, sky);
    }

    /// Draws the lower-hemisphere occluder over sun, moon, and stars so they never bleed below
    /// the Overworld horizon plane. The caller sets its own group 0 again after.
    pub(crate) fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        self.part.draw(pass);
    }
}

/// The packs' sky disc, stars, and celestial occluder pipelines, each present when enabled.
pub(super) struct CoreSky {
    disc: Option<Part>,
    stars: Option<Part>,
    occluder: Option<Part>,
}

impl CoreSky {
    /// `None` when neither shader is replaced or neither builds.
    #[allow(dead_code)]
    pub(super) fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        disc: Option<&CoreProgram>,
        stars: Option<&CoreProgram>,
    ) -> Option<Self> {
        Self::with_occluder(device, format, disc, stars, None)
    }

    /// Builds pack sky disc, stars, and optional pack `core/sky_occluder` pipelines.
    /// Returns `None` when no stage is replaced or none builds.
    #[allow(dead_code)]
    pub(super) fn with_occluder(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        disc: Option<&CoreProgram>,
        stars: Option<&CoreProgram>,
        occluder: Option<&CoreProgram>,
    ) -> Option<Self> {
        let disc = disc.and_then(|program| {
            // RenderPipelines.SKY: ColorTargetState.DEFAULT, no blending.
            Part::new(device, format, program, "sky", None, &disc_triangles())
        });
        let stars = stars.and_then(|program| {
            // RenderPipelines.STARS: BlendFunction.OVERLAY (src alpha and one; alpha one, zero).
            let overlay = wgpu::BlendState {
                color: wgpu::BlendComponent {
                    src_factor: wgpu::BlendFactor::SrcAlpha,
                    dst_factor: wgpu::BlendFactor::One,
                    operation: wgpu::BlendOperation::Add,
                },
                alpha: wgpu::BlendComponent {
                    src_factor: wgpu::BlendFactor::One,
                    dst_factor: wgpu::BlendFactor::Zero,
                    operation: wgpu::BlendOperation::Add,
                },
            };
            let triangles = super::stars::star_triangles();
            Part::new(device, format, program, "stars", Some(overlay), &triangles)
        });
        let occluder = occluder.and_then(|program| {
            Part::new(
                device,
                format,
                program,
                "sky_occluder",
                Some(wgpu::BlendState::ALPHA_BLENDING),
                &occluder_triangles(),
            )
        });
        (disc.is_some() || stars.is_some() || occluder.is_some()).then_some(Self {
            disc,
            stars,
            occluder,
        })
    }

    /// Builds pack sky disc/stars together with the built-in 26.4 Overworld celestial occluder.
    #[allow(dead_code)]
    pub(super) fn with_builtin_occluder(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        disc: Option<&CoreProgram>,
        stars: Option<&CoreProgram>,
    ) -> Option<Self> {
        let mut core = Self::with_occluder(device, format, disc, stars, None).unwrap_or(Self {
            disc: None,
            stars: None,
            occluder: None,
        });
        core.occluder = Part::new_builtin_occluder(device, format);
        (core.disc.is_some() || core.stars.is_some() || core.occluder.is_some()).then_some(core)
    }

    pub(super) fn draws_disc(&self) -> bool {
        self.disc.is_some()
    }

    pub(super) fn draws_stars(&self) -> bool {
        self.stars.is_some()
    }

    #[allow(dead_code)]
    pub(super) fn draws_occluder(&self) -> bool {
        self.occluder.is_some()
    }

    /// Uploads the disc's, occluder's, and stars' blocks: `sky` and `stars` from [`uniforms`].
    pub(super) fn prepare(
        &self,
        uploads: &mut super::upload::Uploads,
        encoder: &mut wgpu::CommandEncoder,
        sky: &[u8],
        stars: Option<&[u8]>,
    ) {
        if let Some(disc) = &self.disc {
            uploads.buffer(encoder, &disc.uniform, 0, sky);
        }
        if let Some(occluder) = &self.occluder {
            uploads.buffer(encoder, &occluder.uniform, 0, sky);
        }
        if let (Some(part), Some(data)) = (&self.stars, stars) {
            uploads.buffer(encoder, &part.uniform, 0, data);
        }
    }

    /// The disc, in place of the native sky colour. The caller sets its own group 0 again after.
    pub(super) fn draw_disc(&self, pass: &mut wgpu::RenderPass<'_>) {
        if let Some(disc) = &self.disc {
            disc.draw(pass);
        }
    }

    /// The stars, in place of the native ones. The caller sets its own group 0 again after.
    pub(super) fn draw_stars(&self, pass: &mut wgpu::RenderPass<'_>) {
        if let Some(stars) = &self.stars {
            stars.draw(pass);
        }
    }

    /// The Overworld lower-hemisphere celestial occluder, drawn after sun, moon, and stars so
    /// they never bleed below the horizon plane. The caller sets its own group 0 again after.
    #[allow(dead_code)]
    pub(super) fn draw_occluder(&self, pass: &mut wgpu::RenderPass<'_>) {
        if let Some(occluder) = &self.occluder {
            occluder.draw(pass);
        }
    }
}

/// The std140 blocks for one sky draw: `Globals`, `Projection` (`projection`, far enough for the
/// disc's 512-block rim), `DynamicTransforms` (`model_view`: the camera's rotation, times the
/// stars' rotation for them; `color`: the sky colour, or the star brightness in every channel)
/// and `Fog` (`fog_color`, `fog`: environmental start and end, render distance start and end,
/// sky end, clouds end).
pub(super) fn uniforms(
    globals: [u8; 48],
    projection: Mat4,
    model_view: Mat4,
    color: [f32; 4],
    fog_color: [f32; 4],
    fog: [f32; 6],
) -> Vec<u8> {
    let mut data = vec![0f32; 256];
    data[64..80].copy_from_slice(&projection.to_cols_array());
    let transforms = 128;
    data[transforms..transforms + 16].copy_from_slice(&model_view.to_cols_array());
    data[transforms + 16..transforms + 32].copy_from_slice(&Mat4::IDENTITY.to_cols_array());
    data[transforms + 32..transforms + 36].copy_from_slice(&color);
    data[192..196].copy_from_slice(&fog_color);
    data[196..202].copy_from_slice(&fog);
    let mut bytes: Vec<u8> = bytemuck::cast_slice(&data).to_vec();
    bytes[..48].copy_from_slice(&globals);
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;

    /// `buildSkyDisc(16)`: eight triangles from the point above the camera to the rim, which
    /// starts and ends at x -512 (cos 180°) and passes through z -512, x 512 and z 512.
    #[test]
    fn the_disc_is_vanillas_fan_as_triangles() {
        let triangles = disc_triangles();
        assert_eq!(triangles.len(), 24);
        assert!(triangles.chunks(3).all(|t| t[0] == [0.0, 16.0, 0.0]));
        let rim: Vec<[f32; 3]> = triangles.chunks(3).map(|t| t[1]).collect();
        let near = |a: [f32; 3], b: [f32; 3]| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-3);
        assert!(near(rim[0], [-512.0, 16.0, 0.0]));
        assert!(near(rim[2], [0.0, 16.0, -512.0]));
        assert!(near(rim[4], [512.0, 16.0, 0.0]));
        assert!(near(rim[6], [0.0, 16.0, 512.0]));
        assert!(near(triangles[23], [-512.0, 16.0, 0.0]));
    }

    /// Minecraft 26.4 `sky_occluder` geometry: a closed 16-sector lower cone from nadir
    /// `(0, -512, 0)` up to the horizon plane (`y = 0`, radius `512`) with inward-facing normals.
    #[test]
    fn sky_occluder_geometry_closes_lower_hemisphere_at_horizon_plane() {
        let triangles = occluder_triangles();
        assert_eq!(triangles.len(), OCCLUDER_SEGMENTS * 3);

        let near = |a: f32, b: f32| (a - b).abs() < 1e-3;
        for tri in triangles.chunks_exact(3) {
            // Vertex 0 is always the nadir apex.
            assert_eq!(tri[0], [0.0, OCCLUDER_NADIR_Y, 0.0]);
            // Rim vertices sit exactly on the horizon plane y = 0 at radius 512.
            for rim in [tri[1], tri[2]] {
                assert!(near(rim[1], OCCLUDER_HORIZON_Y), "rim y={}", rim[1]);
                let r = (rim[0] * rim[0] + rim[2] * rim[2]).sqrt();
                assert!(near(r, OCCLUDER_RADIUS), "rim radius={r}");
            }
            // All vertices lie at or below the horizon plane so above-horizon sky is untouched.
            assert!(tri.iter().all(|v| v[1] <= OCCLUDER_HORIZON_Y));
            // Inward-facing winding: normal points upward (+Y) and toward the origin (0, 0, 0).
            let v0 = Vec3::from(tri[0]);
            let v1 = Vec3::from(tri[1]);
            let v2 = Vec3::from(tri[2]);
            let normal = (v1 - v0).cross(v2 - v0);
            assert!(normal.y > 0.0, "normal should point upward: {normal:?}");
            let centroid = (v0 + v1 + v2) / 3.0;
            assert!(
                normal.dot(-centroid) > 0.0,
                "normal should face camera origin: {normal:?} vs {centroid:?}"
            );
        }

        // The rim closes seamlessly around 360° (first sector's trailing edge == last sector's leading edge).
        let first_start = triangles[2];
        let last_end = triangles[triangles.len() - 2];
        for i in 0..3 {
            assert!(
                near(first_start[i], last_end[i]),
                "rim seam mismatch at axis {i}: {first_start:?} vs {last_end:?}"
            );
        }
    }

    /// Ray-triangle intersection check: every downward ray below the Overworld horizon hits the
    /// occluder mesh, while every upward ray above the horizon misses it completely.
    #[test]
    fn sky_occluder_mesh_intercepts_all_below_horizon_rays_and_no_above_horizon_rays() {
        let triangles = occluder_triangles();
        let hits_occluder = |dir: Vec3| -> bool {
            let d = dir.normalize();
            triangles.chunks_exact(3).any(|tri| {
                let v0 = Vec3::from(tri[0]);
                let v1 = Vec3::from(tri[1]);
                let v2 = Vec3::from(tri[2]);
                let e1 = v1 - v0;
                let e2 = v2 - v0;
                let h = d.cross(e2);
                let a = e1.dot(h);
                if a.abs() < 1e-6 {
                    return false;
                }
                let f = 1.0 / a;
                let s = -v0; // ray origin is (0, 0, 0)
                let u = f * s.dot(h);
                if !(-1e-5..=1.0 + 1e-5).contains(&u) {
                    return false;
                }
                let q = s.cross(e1);
                let v = f * d.dot(q);
                if v < -1e-5 || u + v > 1.0 + 1e-5 {
                    return false;
                }
                f * e2.dot(q) > 0.0
            })
        };

        // Straight down (nadir) and every azimuth at downward pitches must hit.
        assert!(hits_occluder(Vec3::new(0.0, -1.0, 0.0)));
        for deg in (0..360).step_by(15) {
            let az = (deg as f32).to_radians();
            for pitch_y in [-0.01f32, -0.1, -0.5, -0.95] {
                let horiz = (1.0 - pitch_y * pitch_y).sqrt();
                let ray = Vec3::new(horiz * az.cos(), pitch_y, horiz * az.sin());
                assert!(hits_occluder(ray), "expected hit for downward ray {ray:?}");
            }
            for pitch_y in [0.01f32, 0.1, 0.5, 0.99] {
                let horiz = (1.0 - pitch_y * pitch_y).sqrt();
                let ray = Vec3::new(horiz * az.cos(), pitch_y, horiz * az.sin());
                assert!(!hits_occluder(ray), "expected miss for upward ray {ray:?}");
            }
        }
        assert!(!hits_occluder(Vec3::new(0.0, 1.0, 0.0)));
    }

    /// Horizon masking logic: smooth occlusion border below `y = 0`, zero occlusion at/above the
    /// horizon (preserving sunrise/sunset glow), and disabled for Nether/End skies.
    #[test]
    fn sky_occluder_horizon_masking_and_dimension_rules() {
        // Dimension defaults match `minecraft:visual/has_sky_occluder`.
        assert!(SkyDimension::Overworld.has_sky_occluder());
        assert!(!SkyDimension::Nether.has_sky_occluder());
        assert!(!SkyDimension::End.has_sky_occluder());

        assert!(should_draw_sky_occluder(
            SkyDimension::Overworld,
            None,
            false
        ));
        assert!(!should_draw_sky_occluder(SkyDimension::Nether, None, false));
        assert!(!should_draw_sky_occluder(SkyDimension::End, None, false));
        assert!(!should_draw_sky_occluder(
            SkyDimension::Overworld,
            None,
            true
        ));
        // Explicit environment attribute override takes precedence when not on title screen.
        assert!(should_draw_sky_occluder(
            SkyDimension::End,
            Some(true),
            false
        ));
        assert!(!should_draw_sky_occluder(
            SkyDimension::Overworld,
            Some(false),
            false
        ));

        // Above and right at the horizon: zero occlusion (sunrise/sunset glow preserved).
        assert_eq!(occluder_alpha_at_elevation(0.5), 0.0);
        assert_eq!(occluder_alpha_at_elevation(0.01), 0.0);
        assert_eq!(occluder_alpha_at_elevation(OCCLUDER_BORDER_END_SIN), 0.0);

        // Smooth monotonic transition across the horizon border band.
        let mid = 0.5 * (OCCLUDER_BORDER_START_SIN + OCCLUDER_BORDER_END_SIN);
        let alpha_mid = occluder_alpha_at_elevation(mid);
        assert!((alpha_mid - 0.5).abs() < 1e-6, "mid alpha={alpha_mid}");
        assert!(occluder_alpha_at_elevation(-0.01) < alpha_mid);
        assert!(occluder_alpha_at_elevation(-0.03) > alpha_mid);

        // Below the border band: full occlusion (1.0) so sun/moon/stars never bleed underneath.
        assert_eq!(occluder_alpha_at_elevation(OCCLUDER_BORDER_START_SIN), 1.0);
        assert_eq!(occluder_alpha_at_elevation(-0.2), 1.0);
        assert_eq!(occluder_alpha_at_elevation(-1.0), 1.0);

        // Color compositing: below horizon becomes fog color in Overworld, untouched in Nether/End.
        let sun = [1.0, 0.95, 0.8];
        let fog = [0.2, 0.3, 0.4];
        assert_eq!(
            occlude_celestial_color(sun, fog, [0.0, -0.5, -1.0], true),
            fog
        );
        assert_eq!(
            occlude_celestial_color(sun, fog, [0.0, 0.25, -1.0], true),
            sun
        );
        assert_eq!(
            occlude_celestial_color(sun, fog, [0.0, -0.5, -1.0], false),
            sun
        );
    }

    /// The built-in WGSL `sky_occluder` shader parses and passes Naga validation cleanly.
    #[test]
    fn builtin_sky_occluder_wgsl_validates() {
        let module = naga::front::wgsl::parse_str(SKY_OCCLUDER_WGSL).unwrap_or_else(|e| {
            panic!("{}", e.emit_to_string(SKY_OCCLUDER_WGSL));
        });
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::default(),
        )
        .validate(&module)
        .expect("SKY_OCCLUDER_WGSL should validate cleanly");
    }

    /// GPU integration check (when an adapter is available): drawing the built-in `sky_occluder`
    /// over a bright celestial background masks pixels below the horizon with fog color while
    /// leaving pixels above the horizon (sunrise/sunset & upper sky) untouched.
    #[test]
    fn builtin_sky_occluder_masks_below_horizon_and_preserves_above_horizon() {
        let instance = crate::gfx::test_gpu::instance();
        let Some((device, queue)) =
            pollster::block_on(instance.request_adapter(&Default::default()))
                .ok()
                .and_then(|adapter| {
                    pollster::block_on(adapter.request_device(&Default::default())).ok()
                })
        else {
            eprintln!("no GPU: skipping");
            return;
        };
        const SIZE: u32 = 64;
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let occluder = SkyOccluder::new(&device, format).expect("the sky occluder pipeline");
        let projection = crate::gfx::world_projection(90.0, 1.0, 2048.0);
        let fog_color = [0.25, 0.5, 0.75, 1.0];
        let data = uniforms(
            [0; 48],
            projection,
            Mat4::IDENTITY,
            [1.0, 1.0, 1.0, 1.0],
            fog_color,
            [1e6; 6],
        );
        queue.write_buffer(&occluder.part.uniform, 0, &data);
        let target = |format, usage| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d {
                    width: SIZE,
                    height: SIZE,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | usage,
                view_formats: &[],
            })
        };
        let color = target(format, wgpu::TextureUsages::COPY_SRC);
        let depth = target(
            wgpu::TextureFormat::Depth32Float,
            wgpu::TextureUsages::empty(),
        );
        let read = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: u64::from(SIZE * SIZE * 4),
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let color_view = color.create_view(&Default::default());
            let depth_view = depth.create_view(&Default::default());
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &color_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        // Simulate bright celestial / sunrise pixels already in the target.
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 1.0,
                            g: 0.5,
                            b: 0.0,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(0.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            occluder.draw(&mut pass);
        }
        encoder.copy_texture_to_buffer(
            color.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &read,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(SIZE * 4),
                    rows_per_image: Some(SIZE),
                },
            },
            color.size(),
        );
        queue.submit([encoder.finish()]);
        read.slice(..)
            .map_async(wgpu::MapMode::Read, |r| r.unwrap());
        device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        let pixels = read.slice(..).get_mapped_range().unwrap().to_vec();
        let at = |x: usize, y: usize| pixels[(y * 64 + x) * 4..(y * 64 + x) * 4 + 4].to_vec();
        // Top half (above horizon): untouched sunrise/celestial color (255, 128, 0, 255).
        let top = at(32, 4);
        assert!(
            top.iter()
                .zip([255u8, 128, 0, 255])
                .all(|(&p, w)| p.abs_diff(w) <= 1),
            "above-horizon pixel should stay untouched: {top:?}"
        );
        // Bottom half (below horizon): masked cleanly to fog color (64, 128, 191, 255).
        let bottom = at(32, 60);
        assert!(
            bottom
                .iter()
                .zip([64u8, 128, 191, 255])
                .all(|(&p, w)| p.abs_diff(w) <= 1),
            "below-horizon pixel should be occluded by fog color: {bottom:?}"
        );
    }

    /// The prepared resources (`HORIZON_RESOURCES`, or `.local/horizon-client/<version>`), where
    /// vanilla's sky shader and its includes are.
    fn resources() -> std::path::PathBuf {
        std::env::var_os("HORIZON_RESOURCES")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| {
                std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                    .join("../../.local/horizon-client")
                    .join(horizon_core::VANILLA_VERSION)
            })
    }

    /// Vanilla's `sky.vsh` with a pack's fragment shader that paints `ColorModulator` (the sky
    /// colour) where the disc is: looking at the horizon, the top half of the target is the
    /// disc, the bottom half stays clear.
    #[test]
    fn a_pack_sky_shader_paints_the_disc_above_the_horizon() {
        let root = resources();
        let Ok(vertex) =
            std::fs::read_to_string(root.join("assets/minecraft/shaders/core/sky.vsh"))
        else {
            eprintln!("skipping: no prepared resources at {}", root.display());
            return;
        };
        let include = |id: &str| {
            let (namespace, path) = id.split_once(':')?;
            std::fs::read_to_string(root.join(format!("assets/{namespace}/{path}"))).ok()
        };
        let fragment = "#version 330\n#include <minecraft:dynamictransforms.glsl>\n\
            layout(location = 0) out vec4 fragColor;\n\
            void main() {\n    fragColor = ColorModulator;\n}\n";
        let program = crate::core_shader::translate_core(&vertex, fragment, &[], &include, &GLUE)
            .expect("the sky shaders translate");
        let instance = crate::gfx::test_gpu::instance();
        let Some((device, queue)) =
            pollster::block_on(instance.request_adapter(&Default::default()))
                .ok()
                .and_then(|adapter| {
                    pollster::block_on(adapter.request_device(&Default::default())).ok()
                })
        else {
            eprintln!("no GPU: skipping");
            return;
        };
        const SIZE: u32 = 64;
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let sky = CoreSky::new(&device, format, Some(&program), None).expect("the sky pipeline");
        let projection = crate::gfx::world_projection(90.0, 1.0, 2048.0);
        let data = uniforms(
            [0; 48],
            projection,
            Mat4::IDENTITY,
            [0.25, 0.5, 1.0, 1.0],
            [0.0; 4],
            [1e6; 6],
        );
        queue.write_buffer(&sky.disc.as_ref().unwrap().uniform, 0, &data);
        let target = |format, usage| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d {
                    width: SIZE,
                    height: SIZE,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | usage,
                view_formats: &[],
            })
        };
        let color = target(format, wgpu::TextureUsages::COPY_SRC);
        let depth = target(
            wgpu::TextureFormat::Depth32Float,
            wgpu::TextureUsages::empty(),
        );
        let read = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: u64::from(SIZE * SIZE * 4),
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let color_view = color.create_view(&Default::default());
            let depth_view = depth.create_view(&Default::default());
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &color_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(0.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            sky.draw_disc(&mut pass);
        }
        encoder.copy_texture_to_buffer(
            color.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &read,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(SIZE * 4),
                    rows_per_image: Some(SIZE),
                },
            },
            color.size(),
        );
        queue.submit([encoder.finish()]);
        read.slice(..)
            .map_async(wgpu::MapMode::Read, |r| r.unwrap());
        device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        let pixels = read.slice(..).get_mapped_range().unwrap().to_vec();
        let at = |x: usize, y: usize| pixels[(y * 64 + x) * 4..(y * 64 + x) * 4 + 4].to_vec();
        // Row 0 is the top: the disc, in the sky colour; the bottom row is below the horizon.
        let top = at(32, 4);
        assert!(
            top.iter()
                .zip([64u8, 128, 255, 255])
                .all(|(&p, w)| p.abs_diff(w) <= 1),
            "{top:?}"
        );
        assert_eq!(at(32, 60), vec![0, 0, 0, 0]);
    }
}
