#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DepthConvention {
    ReversedZ,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MaliG52Config {
    pub tile_budget_bytes_per_px: u32,
    pub active_tile_bytes_per_px: u32,
    pub max_vanilla_atlas_dim: u32,
    pub hard_atlas_dim_cap: u32,
    pub atlas_mip_levels: u32,
    pub max_upload_bytes_per_frame: usize,
    pub gpu_mesh_arena_cap_bytes: usize,
    pub max_draw_calls_per_frame: u32,
    pub depth_convention: DepthConvention,
    pub depth_clear_value: u32,
    pub msaa_samples: u32,
    pub desired_frame_latency: u32,
}

impl MaliG52Config {
    pub const HELIO_G85_DEFAULT: Self = Self {
        tile_budget_bytes_per_px: 32,
        active_tile_bytes_per_px: 8,
        max_vanilla_atlas_dim: 2048,
        hard_atlas_dim_cap: 4096,
        atlas_mip_levels: 4,
        max_upload_bytes_per_frame: 2 * 1024 * 1024,
        gpu_mesh_arena_cap_bytes: 144 * 1024 * 1024,
        max_draw_calls_per_frame: 300,
        depth_convention: DepthConvention::ReversedZ,
        depth_clear_value: 0,
        msaa_samples: 1,
        desired_frame_latency: 2,
    };

    pub const fn depth_clear_f32(&self) -> f32 {
        match self.depth_convention {
            DepthConvention::ReversedZ => 0.0,
        }
    }

    pub const fn within_tile_budget(&self) -> bool {
        self.active_tile_bytes_per_px <= self.tile_budget_bytes_per_px
    }
}
