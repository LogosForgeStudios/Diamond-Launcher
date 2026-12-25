use crate::tbdr::{DepthConvention, MaliG52Config};

pub const CHUNK_OPAQUE_WGSL: &str = r#"
struct CameraUniforms {
    view_proj: mat4x4<f32>,
    camera_pos_fog: vec4<f32>,
    sky_color: vec4<f32>,
};
@group(0) @binding(0) var<uniform> cam: CameraUniforms;
@group(0) @binding(1) var atlas_tex: texture_2d<f32>;
@group(0) @binding(2) var atlas_sampler: sampler;

struct SectionUniforms {
    origin: vec4<f32>,
};
@group(1) @binding(0) var<uniform> sec: SectionUniforms;

struct VertexIn {
    @location(0) packed_pos_norm_light: u32,
    @location(1) packed_sprite_tiles: u32,
    @location(2) packed_tint_ao: u32,
};

struct VertexOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) shade: f32,
    @location(2) dist: f32,
};

@vertex
fn vs_main(v: VertexIn) -> VertexOut {
    let x = f32(v.packed_pos_norm_light & 31u);
    let y = f32((v.packed_pos_norm_light >> 5u) & 31u);
    let z = f32((v.packed_pos_norm_light >> 10u) & 31u);
    let face = (v.packed_pos_norm_light >> 15u) & 7u;

    let world = sec.origin.xyz + vec3<f32>(x, y, z);

    var shade = 1.0;
    if (face == 1u) {
        shade = 0.55;
    } else if (face == 2u || face == 3u) {
        shade = 0.78;
    } else if (face == 4u || face == 5u) {
        shade = 0.88;
    }
    let ao_bits = (v.packed_tint_ao >> 24u) & 3u;
    let ao = 0.72 + 0.0933 * f32(ao_bits);

    let tile_id = v.packed_sprite_tiles & 63u;
    let col = f32(tile_id & 7u);
    let row = f32((tile_id >> 3u) & 7u);
    let u_bit = f32((v.packed_sprite_tiles >> 6u) & 1u);
    let v_bit = f32((v.packed_sprite_tiles >> 7u) & 1u);
    let pad = 0.002;
    let u = (col + mix(pad, 1.0 - pad, u_bit)) / 8.0;
    let vv = (row + mix(pad, 1.0 - pad, v_bit)) / 8.0;

    let delta = world - cam.camera_pos_fog.xyz;
    var out: VertexOut;
    out.clip_pos = cam.view_proj * vec4<f32>(world, 1.0);
    out.uv = vec2<f32>(u, vv);
    out.shade = shade * ao;
    out.dist = length(delta);
    return out;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let texel = textureSample(atlas_tex, atlas_sampler, in.uv);
    let lit = texel.rgb * in.shade;
    let fog_start = cam.camera_pos_fog.w * 0.52;
    let fog_end = cam.camera_pos_fog.w;
    let fog_t = clamp((in.dist - fog_start) / max(fog_end - fog_start, 1.0), 0.0, 1.0);
    let final_col = mix(lit, cam.sky_color.rgb, fog_t);
    return vec4<f32>(final_col, 1.0);
}
"#;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RenderStage {
    SkyAndOccluder = 0,
    OpaqueChunks = 1,
    CutoutChunks = 2,
    Entities = 3,
    CloudsAndWeather = 4,
    TranslucentChunks = 5,
    FirstPersonHand = 6,
    HudAndUi = 7,
}

#[derive(Debug, Clone)]
pub struct DrawCommand {
    pub stage: RenderStage,
    pub vertex_count: u32,
    pub index_count: u32,
}

#[derive(Debug, Clone)]
pub struct MaliG52SinglePassPlan {
    pub config: MaliG52Config,
    pub draws: Vec<DrawCommand>,
}

impl MaliG52SinglePassPlan {
    pub fn new(config: MaliG52Config) -> Self {
        assert_eq!(config.depth_convention, DepthConvention::ReversedZ);
        assert!(config.within_tile_budget());
        Self {
            config,
            draws: Vec::new(),
        }
    }

    pub fn push(&mut self, stage: RenderStage, vertex_count: u32, index_count: u32) {
        self.draws.push(DrawCommand {
            stage,
            vertex_count,
            index_count,
        });
    }

    pub fn sort_for_single_pass_fpk(&mut self) {
        self.draws.sort_by_key(|d| d.stage);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct FreezingParticle {
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    pub age_ticks: u16,
    pub max_age_ticks: u16,
}

impl FreezingParticle {
    pub fn sprite_frame(&self) -> u8 {
        if self.max_age_ticks == 0 {
            return 0;
        }
        (((self.age_ticks as u32) * 6) / (self.max_age_ticks as u32)).min(5) as u8
    }

    pub fn tick(&mut self) -> bool {
        self.pos[0] += self.vel[0];
        self.pos[1] += self.vel[1];
        self.pos[2] += self.vel[2];
        self.age_ticks += 1;
        self.age_ticks < self.max_age_ticks
    }
}

#[derive(Debug, Clone, Copy)]
pub struct EntityModelBox {
    pub name: &'static str,
    pub size: [f32; 3],
    pub inflate: f32,
}

pub fn frostbite_model_parts() -> [EntityModelBox; 7] {
    [
        EntityModelBox { name: "head", size: [8.0, 8.0, 8.0], inflate: 0.0 },
        EntityModelBox { name: "body", size: [8.0, 12.0, 4.0], inflate: 0.0 },
        EntityModelBox { name: "left_arm", size: [4.0, 12.0, 4.0], inflate: 0.0 },
        EntityModelBox { name: "right_arm", size: [4.0, 12.0, 4.0], inflate: 0.0 },
        EntityModelBox { name: "left_leg", size: [4.0, 12.0, 4.0], inflate: 0.0 },
        EntityModelBox { name: "right_leg", size: [4.0, 12.0, 4.0], inflate: 0.0 },
        EntityModelBox { name: "outer_layer", size: [8.0, 12.0, 4.0], inflate: 0.25 },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_pass_plan_orders_stages_and_frostbite_model_has_outer_layer() {
        let mut plan = MaliG52SinglePassPlan::new(MaliG52Config::HELIO_G85_DEFAULT);
        plan.push(RenderStage::HudAndUi, 24, 36);
        plan.push(RenderStage::SkyAndOccluder, 3, 3);
        plan.push(RenderStage::OpaqueChunks, 400, 600);
        plan.sort_for_single_pass_fpk();
        assert_eq!(plan.draws[0].stage, RenderStage::SkyAndOccluder);
        assert_eq!(plan.draws[1].stage, RenderStage::OpaqueChunks);
        assert_eq!(plan.draws[2].stage, RenderStage::HudAndUi);

        let mut p = FreezingParticle {
            pos: [0.0; 3],
            vel: [0.0, 0.02, 0.0],
            age_ticks: 0,
            max_age_ticks: 12,
        };
        for _ in 0..6 {
            assert!(p.tick());
        }
        assert_eq!(p.sprite_frame(), 3);
        assert_eq!(frostbite_model_parts()[6].name, "outer_layer");
    }
}
