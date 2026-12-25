use std::collections::BTreeMap;

pub const MAX_WORLD_QUADS_PER_FRAME: usize = 4096;
pub const VERTICES_PER_QUAD: usize = 4;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HudLayerDef {
    pub id: String,
    pub owner_mod: String,
    pub anchor: String,
    pub order: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransientBlockEntry {
    pub pos: [i32; 3],
    pub block_state: String,
    pub expires_at_ms: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WorldQuadBatch {
    pub render_layer: i32,
    pub texture: String,
    pub vertices: Vec<[f32; 9]>,
}

impl WorldQuadBatch {
    pub fn new(render_layer: i32, texture: impl Into<String>, vertices: Vec<[f32; 9]>) -> Self {
        Self {
            render_layer,
            texture: texture.into(),
            vertices,
        }
    }

    pub fn quad_count(&self) -> usize {
        self.vertices.len() / VERTICES_PER_QUAD
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PipelineProviderDef {
    pub id: String,
    pub owner_mod: String,
    pub kind: String,
    pub priority: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PassHookDef {
    pub id: String,
    pub owner_mod: String,
    pub pass_name: String,
    pub stage: i32,
    pub callback: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HudRenderTargetDraw {
    pub target_id: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub alpha: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FrameUniformSnapshot {
    pub view_proj: [f32; 16],
    pub camera_pos: [f32; 3],
    pub sun_dir: [f32; 3],
    pub time_secs: f32,
    pub rain_strength: f32,
    pub thunder_strength: f32,
    pub viewport_w: u32,
    pub viewport_h: u32,
    pub dimension: i32,
}

impl Default for FrameUniformSnapshot {
    fn default() -> Self {
        Self {
            view_proj: [
                1.0, 0.0, 0.0, 0.0,
                0.0, 1.0, 0.0, 0.0,
                0.0, 0.0, 1.0, 0.0,
                0.0, 0.0, 0.0, 1.0,
            ],
            camera_pos: [0.0; 3],
            sun_dir: [0.0, 1.0, 0.0],
            time_secs: 0.0,
            rain_strength: 0.0,
            thunder_strength: 0.0,
            viewport_w: 1280,
            viewport_h: 720,
            dimension: 0,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct RenderAssetHub {
    pub resource_assets: BTreeMap<String, Vec<u8>>,
    pub hud_layers: Vec<HudLayerDef>,
    pub block_colors: BTreeMap<String, String>,
    pub item_colors: BTreeMap<String, String>,
    pub transient_blocks: Vec<TransientBlockEntry>,
    pub entity_post_effects: BTreeMap<String, bool>,
    pub world_quads: Vec<WorldQuadBatch>,
    pub pipeline_providers: Vec<PipelineProviderDef>,
    pub pass_hooks: Vec<PassHookDef>,
    pub hud_render_targets: Vec<HudRenderTargetDraw>,
    pub frame_uniforms: FrameUniformSnapshot,
    pub gpu_capabilities_json: String,
}

impl RenderAssetHub {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_asset(&mut self, path: impl Into<String>, bytes: Vec<u8>) {
        self.resource_assets.insert(path.into(), bytes);
    }

    pub fn read_asset(&self, path: &str) -> Option<&[u8]> {
        self.resource_assets.get(path).map(Vec::as_slice)
    }

    pub fn list_assets_with_prefix(&self, prefix: &str) -> Vec<&str> {
        self.resource_assets
            .keys()
            .filter(|key| key.starts_with(prefix))
            .map(String::as_str)
            .collect()
    }

    pub fn register_hud_layer(&mut self, layer: HudLayerDef) {
        if let Some(existing) = self.hud_layers.iter_mut().find(|item| item.id == layer.id) {
            *existing = layer;
        } else {
            self.hud_layers.push(layer);
        }
        self.hud_layers.sort_by(|a, b| {
            a.anchor
                .cmp(&b.anchor)
                .then_with(|| a.order.cmp(&b.order))
                .then_with(|| a.id.cmp(&b.id))
        });
    }

    pub fn remove_hud_layer(&mut self, id: &str) -> bool {
        let before = self.hud_layers.len();
        self.hud_layers.retain(|layer| layer.id != id);
        self.hud_layers.len() != before
    }

    pub fn remove_hud_layers_for_mod(&mut self, owner_mod: &str) -> usize {
        let before = self.hud_layers.len();
        self.hud_layers.retain(|layer| layer.owner_mod != owner_mod);
        before.saturating_sub(self.hud_layers.len())
    }

    pub fn set_block_color(&mut self, block_id: impl Into<String>, color: impl Into<String>) {
        self.block_colors.insert(block_id.into(), color.into());
    }

    pub fn get_block_color(&self, block_id: &str) -> Option<&str> {
        self.block_colors.get(block_id).map(String::as_str)
    }

    pub fn set_item_color(&mut self, item_id: impl Into<String>, color: impl Into<String>) {
        self.item_colors.insert(item_id.into(), color.into());
    }

    pub fn get_item_color(&self, item_id: &str) -> Option<&str> {
        self.item_colors.get(item_id).map(String::as_str)
    }

    pub fn set_transient_block(
        &mut self,
        x: i32,
        y: i32,
        z: i32,
        state: impl Into<String>,
        now_ms: u64,
        ttl_ms: u64,
    ) {
        let pos = [x, y, z];
        let block_state = state.into();
        let expires_at_ms = now_ms.saturating_add(ttl_ms);
        if let Some(existing) = self.transient_blocks.iter_mut().find(|entry| entry.pos == pos) {
            existing.block_state = block_state;
            existing.expires_at_ms = expires_at_ms;
        } else {
            self.transient_blocks.push(TransientBlockEntry {
                pos,
                block_state,
                expires_at_ms,
            });
        }
    }

    pub fn tick_expire(&mut self, now_ms: u64) -> usize {
        let before = self.transient_blocks.len();
        self.transient_blocks
            .retain(|entry| entry.expires_at_ms > now_ms);
        before.saturating_sub(self.transient_blocks.len())
    }

    pub fn set_entity_post_effect(&mut self, effect_id: impl Into<String>, enabled: bool) {
        self.entity_post_effects.insert(effect_id.into(), enabled);
    }

    pub fn is_entity_post_effect_enabled(&self, effect_id: &str) -> bool {
        self.entity_post_effects
            .get(effect_id)
            .copied()
            .unwrap_or(false)
    }

    pub fn queued_world_quad_count(&self) -> usize {
        self.world_quads.iter().map(WorldQuadBatch::quad_count).sum()
    }

    pub fn android_gpu_budget_ok(&self, quad_count: usize) -> bool {
        self.queued_world_quad_count()
            .saturating_add(quad_count)
            <= MAX_WORLD_QUADS_PER_FRAME
    }

    pub fn submit_world_quads(&mut self, batch: WorldQuadBatch) -> bool {
        let quad_count = batch.quad_count();
        if !self.android_gpu_budget_ok(quad_count) {
            return false;
        }
        if !batch.vertices.is_empty() {
            self.world_quads.push(batch);
        }
        true
    }

    pub fn drain_world_quads(&mut self) -> Vec<WorldQuadBatch> {
        let mut drained = std::mem::take(&mut self.world_quads);
        drained.sort_by_key(|batch| batch.render_layer);
        drained
    }

    pub fn register_pipeline_provider(&mut self, def: PipelineProviderDef) {
        if let Some(existing) = self.pipeline_providers.iter_mut().find(|p| p.id == def.id) {
            *existing = def;
        } else {
            self.pipeline_providers.push(def);
        }
        self.pipeline_providers.sort_by(|a, b| b.priority.cmp(&a.priority).then_with(|| a.id.cmp(&b.id)));
    }

    pub fn register_pass_hook(&mut self, def: PassHookDef) {
        if let Some(existing) = self.pass_hooks.iter_mut().find(|p| p.id == def.id) {
            *existing = def;
        } else {
            self.pass_hooks.push(def);
        }
        self.pass_hooks.sort_by(|a, b| a.stage.cmp(&b.stage).then_with(|| a.id.cmp(&b.id)));
    }

    pub fn push_hud_render_target(&mut self, draw: HudRenderTargetDraw) {
        if self.hud_render_targets.len() < 64 {
            self.hud_render_targets.push(draw);
        }
    }

    pub fn drain_hud_render_targets(&mut self) -> Vec<HudRenderTargetDraw> {
        std::mem::take(&mut self.hud_render_targets)
    }

    pub fn set_frame_uniforms(&mut self, snapshot: FrameUniformSnapshot) {
        self.frame_uniforms = snapshot;
    }

    pub fn frame_uniforms_json(&self) -> String {
        let u = &self.frame_uniforms;
        format!(
            "{{\"view_proj\":{:?},\"camera_pos\":{:?},\"sun_dir\":{:?},\"time_secs\":{},\"rain_strength\":{},\"thunder_strength\":{},\"viewport_w\":{},\"viewport_h\":{},\"dimension\":{}}}",
            u.view_proj,
            u.camera_pos,
            u.sun_dir,
            u.time_secs,
            u.rain_strength,
            u.thunder_strength,
            u.viewport_w,
            u.viewport_h,
            u.dimension
        )
    }

    pub fn capabilities_json(&self) -> &str {
        if self.gpu_capabilities_json.is_empty() {
            r#"{"api_version":"1.0.100","backend":"wgpu","max_texture_size":4096,"supports_mrt":true,"supports_f16":true,"supports_compute":false}"#
        } else {
            &self.gpu_capabilities_json
        }
    }

    pub fn set_gpu_capabilities_json(&mut self, json: impl Into<String>) {
        self.gpu_capabilities_json = json.into();
    }

    pub fn clear(&mut self) {
        self.resource_assets.clear();
        self.hud_layers.clear();
        self.block_colors.clear();
        self.item_colors.clear();
        self.transient_blocks.clear();
        self.entity_post_effects.clear();
        self.world_quads.clear();
        self.pipeline_providers.clear();
        self.pass_hooks.clear();
        self.hud_render_targets.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_quad_vertices(quad_count: usize) -> Vec<[f32; 9]> {
        vec![[0.0; 9]; quad_count * VERTICES_PER_QUAD]
    }

    #[test]
    fn test_hud_layer_ordering() {
        let mut hub = RenderAssetHub::new();
        hub.register_hud_layer(HudLayerDef {
            id: "top_late".to_string(),
            owner_mod: "mod_b".to_string(),
            anchor: "top_left".to_string(),
            order: 20,
        });
        hub.register_hud_layer(HudLayerDef {
            id: "bottom_first".to_string(),
            owner_mod: "mod_a".to_string(),
            anchor: "bottom_center".to_string(),
            order: 5,
        });
        hub.register_hud_layer(HudLayerDef {
            id: "top_early".to_string(),
            owner_mod: "mod_a".to_string(),
            anchor: "top_left".to_string(),
            order: 10,
        });

        let ids: Vec<&str> = hub.hud_layers.iter().map(|layer| layer.id.as_str()).collect();
        assert_eq!(ids, vec!["bottom_first", "top_early", "top_late"]);

        hub.register_hud_layer(HudLayerDef {
            id: "top_late".to_string(),
            owner_mod: "mod_b".to_string(),
            anchor: "top_left".to_string(),
            order: 1,
        });
        let updated_ids: Vec<&str> = hub.hud_layers.iter().map(|layer| layer.id.as_str()).collect();
        assert_eq!(updated_ids, vec!["bottom_first", "top_late", "top_early"]);
    }

    #[test]
    fn test_transient_block_ttl_expiry() {
        let mut hub = RenderAssetHub::new();
        hub.set_transient_block(10, 64, -5, "minecraft:glowstone", 1000, 500);
        hub.set_transient_block(12, 65, -5, "minecraft:glass", 1000, 1200);

        assert_eq!(hub.tick_expire(1499), 0);
        assert_eq!(hub.transient_blocks.len(), 2);

        assert_eq!(hub.tick_expire(1500), 1);
        assert_eq!(hub.transient_blocks.len(), 1);
        assert_eq!(hub.transient_blocks[0].pos, [12, 65, -5]);

        hub.set_transient_block(12, 65, -5, "minecraft:tinted_glass", 1600, 1000);
        assert_eq!(hub.transient_blocks.len(), 1);
        assert_eq!(hub.transient_blocks[0].block_state, "minecraft:tinted_glass");
        assert_eq!(hub.transient_blocks[0].expires_at_ms, 2600);

        assert_eq!(hub.tick_expire(2599), 0);
        assert_eq!(hub.tick_expire(2600), 1);
        assert!(hub.transient_blocks.is_empty());
    }

    #[test]
    fn test_mobile_quad_budget_cap() {
        let mut hub = RenderAssetHub::new();
        assert!(hub.android_gpu_budget_ok(MAX_WORLD_QUADS_PER_FRAME));
        assert!(!hub.android_gpu_budget_ok(MAX_WORLD_QUADS_PER_FRAME + 1));

        let batch_a = WorldQuadBatch::new(10, "atlas:blocks", make_quad_vertices(3000));
        assert!(hub.submit_world_quads(batch_a));
        assert_eq!(hub.queued_world_quad_count(), 3000);
        assert!(hub.android_gpu_budget_ok(1096));
        assert!(!hub.android_gpu_budget_ok(1097));

        let batch_over = WorldQuadBatch::new(5, "atlas:effects", make_quad_vertices(1097));
        assert!(!hub.submit_world_quads(batch_over));
        assert_eq!(hub.queued_world_quad_count(), 3000);

        let batch_b = WorldQuadBatch::new(2, "atlas:cutout", make_quad_vertices(1096));
        assert!(hub.submit_world_quads(batch_b));
        assert_eq!(hub.queued_world_quad_count(), MAX_WORLD_QUADS_PER_FRAME);

        let drained = hub.drain_world_quads();
        assert_eq!(drained.len(), 2);
        assert_eq!(drained[0].render_layer, 2);
        assert_eq!(drained[1].render_layer, 10);
        assert_eq!(hub.queued_world_quad_count(), 0);
        assert!(hub.android_gpu_budget_ok(MAX_WORLD_QUADS_PER_FRAME));
    }

    #[test]
    fn test_resource_asset_overlay_lookup() {
        let mut hub = RenderAssetHub::new();
        hub.register_asset("textures/block/stone.png", vec![1, 2, 3]);
        hub.register_asset("textures/item/sword.png", vec![4, 5, 6]);
        hub.register_asset("shaders/core/terrain.fsh", vec![7, 8]);

        assert_eq!(
            hub.read_asset("textures/block/stone.png"),
            Some([1_u8, 2, 3].as_slice())
        );

        hub.register_asset("textures/block/stone.png", vec![9, 10, 11, 12]);
        assert_eq!(
            hub.read_asset("textures/block/stone.png"),
            Some([9_u8, 10, 11, 12].as_slice())
        );

        assert_eq!(
            hub.list_assets_with_prefix("textures/"),
            vec!["textures/block/stone.png", "textures/item/sword.png"]
        );
        assert!(hub.read_asset("textures/missing.png").is_none());
    }

    #[test]
    fn test_colors_and_post_effects() {
        let mut hub = RenderAssetHub::new();
        hub.set_block_color("minecraft:grass_block", "#7CBD6B");
        hub.set_item_color("minecraft:diamond_sword", "#4AEDD9");
        hub.set_entity_post_effect("minecraft:creeper", true);

        assert_eq!(hub.get_block_color("minecraft:grass_block"), Some("#7CBD6B"));
        assert_eq!(hub.get_item_color("minecraft:diamond_sword"), Some("#4AEDD9"));
        assert!(hub.is_entity_post_effect_enabled("minecraft:creeper"));
        assert!(!hub.is_entity_post_effect_enabled("minecraft:zombie"));
    }
}
