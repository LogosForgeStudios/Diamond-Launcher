pub mod shaders;
pub use shaders::{ENTITY_WGSL, UI_BATCH_WGSL};
pub mod atlas_packer;
pub mod camera;
pub mod culling_and_atmosphere;
pub mod greedy;
pub mod mesher;
pub mod render_graph;
pub mod sky_occluder;
pub mod tbdr;
pub mod visgraph;

pub use camera::{CameraState, mul_mat4, mul_mat4_vec4};
pub use atlas_packer::{AtlasAllocation, PackedAtlas, SkylineAtlasPacker};
pub use culling_and_atmosphere::{FogUniforms, Frustum, Lightmap16x16, Plane};
pub use greedy::{GreedyChunkMesh, greedy_mesh_top_faces};
pub use mesher::{ChunkMesh, Face, SectionSnapshot, TierAVertex, TierBVertex, mesh_section};
pub use render_graph::{
    CHUNK_OPAQUE_WGSL, DrawCommand, EntityModelBox, FreezingParticle, MaliG52SinglePassPlan,
    RenderStage, frostbite_model_parts,
};
pub use sky_occluder::SKY_OCCLUDER_WGSL;
pub use tbdr::{DepthConvention, MaliG52Config};
pub use visgraph::{VisibilitySet, compute_section_visibility};

#[cfg(feature = "gpu-wgpu")]
pub mod wgpu_backend;
