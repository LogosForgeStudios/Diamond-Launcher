pub mod jni_bridge;
#[cfg(feature = "gpu-wgpu")]
pub mod native_surface;

use mc264_assets::{DecodedTexture, Mc264Jar};
use mc264_audio::{AudioMixer, PcmRingBuffer};
use mc264_core::{MC_VERSION_ID, PROTOCOL_VERSION, TickRateManager, Vec3, WORLD_VERSION};
use mc264_entity::{
    BrittleIceTracker, CombatState, DamageKind, EntityId, EntityStore, IceBallProjectile,
};
use mc264_physics::PlayerPhysicsState;
use mc264_protocol::ConnectionState;
use mc264_registry::{BootstrappedStaticRegistries, Mc264DataPack};
use mc264_render::MaliG52Config;
use mc264_render::camera::CameraState;
use mc264_ui::{HudState, PlayerInventory, UiBatcher};
use mc264_world::{
    Chunk, DensityGraph, LevelDat, StructurePack, WorldStorage,
    generate_overworld_chunk,
};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

pub const INPUT_RING_CAPACITY: usize = 256;
pub const GAMEPAD_RADIAL_DEADZONE: f32 = 0.15;
pub const CHUNK_VIEW_RADIUS: i32 = 2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum InputEvent {
    TouchDown { pointer_id: i32, x: f32, y: f32 },
    TouchMove { pointer_id: i32, x: f32, y: f32 },
    TouchUp { pointer_id: i32, x: f32, y: f32 },
    Key { key_code: i32, pressed: bool },
    PointerDelta { dx: f32, dy: f32 },
    GamepadAxis { x: f32, y: f32 },
}

pub fn apply_gamepad_deadzone(x: f32, y: f32) -> (f32, f32) {
    let mag = (x * x + y * y).sqrt();
    if mag < GAMEPAD_RADIAL_DEADZONE {
        return (0.0, 0.0);
    }
    let norm = ((mag - GAMEPAD_RADIAL_DEADZONE) / (1.0 - GAMEPAD_RADIAL_DEADZONE)).clamp(0.0, 1.0);
    let curved = norm * norm * norm;
    let scale = curved / mag;
    (x * scale, y * scale)
}

pub struct InputRingBuffer {
    slots: [Option<InputEvent>; INPUT_RING_CAPACITY],
    head: AtomicUsize,
    tail: AtomicUsize,
}

impl Default for InputRingBuffer {
    fn default() -> Self {
        Self::new()
    }
}

impl InputRingBuffer {
    pub fn new() -> Self {
        Self {
            slots: [None; INPUT_RING_CAPACITY],
            head: AtomicUsize::new(0),
            tail: AtomicUsize::new(0),
        }
    }

    pub fn push(&mut self, ev: InputEvent) -> bool {
        let head = self.head.load(Ordering::Relaxed);
        let next = (head + 1) % INPUT_RING_CAPACITY;
        if next == self.tail.load(Ordering::Acquire) {
            return false;
        }
        self.slots[head] = Some(ev);
        self.head.store(next, Ordering::Release);
        true
    }

    pub fn pop(&mut self) -> Option<InputEvent> {
        let tail = self.tail.load(Ordering::Relaxed);
        if tail == self.head.load(Ordering::Acquire) {
            return None;
        }
        let ev = self.slots[tail].take();
        self.tail
            .store((tail + 1) % INPUT_RING_CAPACITY, Ordering::Release);
        ev
    }
}

fn decode_jar_png(jar: &mut Mc264Jar, entry: &str) -> Option<DecodedTexture> {
    let bytes = jar.read_bytes(entry).ok()?;
    DecodedTexture::decode_png(entry, &bytes).ok()
}

fn blit_tile(
    atlas: &mut [u8],
    tile_id: usize,
    tex: Option<&DecodedTexture>,
    tint: [f32; 3],
    fallback_rgb: [u8; 3],
) {
    let tx = (tile_id % 8) * 16;
    let ty = (tile_id / 8) * 16;
    for y in 0..16usize {
        for x in 0..16usize {
            let dst_idx = ((ty + y) * 128 + (tx + x)) * 4;
            let (r, g, b) = if let Some(t) = tex
                && t.width >= 16
                && t.height >= 16
            {
                let sx = (x * t.width as usize / 16).min(t.width as usize - 1);
                let sy = (y * (t.width as usize) / 16).min(t.height as usize - 1);
                let si = (sy * t.width as usize + sx) * 4;
                if si + 3 < t.rgba8.len() {
                    let sr = (t.rgba8[si] as f32 * tint[0]).clamp(0.0, 255.0) as u8;
                    let sg = (t.rgba8[si + 1] as f32 * tint[1]).clamp(0.0, 255.0) as u8;
                    let sb = (t.rgba8[si + 2] as f32 * tint[2]).clamp(0.0, 255.0) as u8;
                    (sr, sg, sb)
                } else {
                    (fallback_rgb[0], fallback_rgb[1], fallback_rgb[2])
                }
            } else {
                (fallback_rgb[0], fallback_rgb[1], fallback_rgb[2])
            };
            atlas[dst_idx] = r;
            atlas[dst_idx + 1] = g;
            atlas[dst_idx + 2] = b;
            atlas[dst_idx + 3] = 255;
        }
    }
}

fn composite_tile_overlay(
    atlas: &mut [u8],
    tile_id: usize,
    overlay: Option<&DecodedTexture>,
    tint: [f32; 3],
) {
    let Some(t) = overlay else { return };
    if t.width < 16 || t.height < 16 {
        return;
    }
    let tx = (tile_id % 8) * 16;
    let ty = (tile_id / 8) * 16;
    for y in 0..16usize {
        for x in 0..16usize {
            let sx = (x * t.width as usize / 16).min(t.width as usize - 1);
            let sy = (y * t.width as usize / 16).min(t.height as usize - 1);
            let si = (sy * t.width as usize + sx) * 4;
            if si + 3 >= t.rgba8.len() {
                continue;
            }
            let alpha = t.rgba8[si + 3] as f32 / 255.0;
            if alpha <= 0.01 {
                continue;
            }
            let dst_idx = ((ty + y) * 128 + (tx + x)) * 4;
            let or = t.rgba8[si] as f32 * tint[0];
            let og = t.rgba8[si + 1] as f32 * tint[1];
            let ob = t.rgba8[si + 2] as f32 * tint[2];
            atlas[dst_idx] =
                (or * alpha + atlas[dst_idx] as f32 * (1.0 - alpha)).clamp(0.0, 255.0) as u8;
            atlas[dst_idx + 1] =
                (og * alpha + atlas[dst_idx + 1] as f32 * (1.0 - alpha)).clamp(0.0, 255.0) as u8;
            atlas[dst_idx + 2] =
                (ob * alpha + atlas[dst_idx + 2] as f32 * (1.0 - alpha)).clamp(0.0, 255.0) as u8;
            atlas[dst_idx + 3] = 255;
        }
    }
}

pub fn build_block_atlas_from_jar(jar: &mut Mc264Jar) -> Vec<u8> {
    let mut atlas = vec![255u8; 128 * 128 * 4];
    let white = [1.0, 1.0, 1.0];
    let grass_tint = [121.0 / 255.0, 192.0 / 255.0, 90.0 / 255.0];
    let water_tint = [63.0 / 255.0, 118.0 / 255.0, 228.0 / 255.0];
    let oak_leaf_tint = [89.0 / 255.0, 174.0 / 255.0, 48.0 / 255.0];
    let spruce_leaf_tint = [74.0 / 255.0, 139.0 / 255.0, 80.0 / 255.0];

    let specs: [(usize, &str, [f32; 3], [u8; 3]); 18] = [
        (0, "assets/minecraft/textures/block/bedrock.png", white, [62, 62, 66]),
        (1, "assets/minecraft/textures/block/deepslate.png", white, [76, 78, 86]),
        (2, "assets/minecraft/textures/block/stone.png", white, [125, 125, 129]),
        (3, "assets/minecraft/textures/block/dirt.png", white, [134, 96, 67]),
        (4, "assets/minecraft/textures/block/grass_block_top.png", grass_tint, [121, 192, 90]),
        (5, "assets/minecraft/textures/block/grass_block_side.png", white, [118, 140, 82]),
        (6, "assets/minecraft/textures/block/water_still.png", water_tint, [63, 118, 228]),
        (7, "assets/minecraft/textures/block/packed_ice.png", white, [141, 180, 250]),
        (8, "assets/minecraft/textures/block/blue_ice.png", white, [116, 167, 253]),
        (9, "assets/minecraft/textures/block/snow.png", white, [244, 248, 252]),
        (10, "assets/minecraft/textures/block/oak_log.png", white, [109, 85, 50]),
        (11, "assets/minecraft/textures/block/oak_log_top.png", white, [156, 127, 78]),
        (12, "assets/minecraft/textures/block/oak_leaves.png", oak_leaf_tint, [89, 174, 48]),
        (13, "assets/minecraft/textures/block/sand.png", white, [219, 207, 163]),
        (14, "assets/minecraft/textures/block/cobblestone.png", white, [127, 127, 127]),
        (15, "assets/minecraft/textures/block/oak_planks.png", white, [162, 130, 78]),
        (16, "assets/minecraft/textures/block/spruce_log.png", white, [58, 37, 16]),
        (17, "assets/minecraft/textures/block/spruce_leaves.png", spruce_leaf_tint, [74, 139, 80]),
    ];

    for (tile_id, entry, tint, fallback) in specs {
        let mut tex = decode_jar_png(jar, entry);
        if tex.is_none() && tile_id == 8 {
            tex = decode_jar_png(jar, "assets/minecraft/textures/block/ice.png");
        }
        blit_tile(&mut atlas, tile_id, tex.as_ref(), tint, fallback);
    }

    let grass_overlay = decode_jar_png(jar, "assets/minecraft/textures/block/grass_block_side_overlay.png");
    composite_tile_overlay(&mut atlas, 5, grass_overlay.as_ref(), grass_tint);

    atlas
}

pub struct Mc264EngineSession {
    pub render_config: MaliG52Config,
    pub tick_manager: TickRateManager,
    pub player_id: EntityId,
    pub player_physics: PlayerPhysicsState,
    pub player_combat: CombatState,
    pub player_yaw: f32,
    pub player_pitch: f32,
    pub move_strafe: f32,
    pub move_forward: f32,
    pub jump_held: bool,
    pub sneak_held: bool,
    pub selected_place_block: u32,
    pub entities: EntityStore,
    pub projectiles: Vec<IceBallProjectile>,
    pub brittle_ice: BrittleIceTracker,
    pub audio: AudioMixer,
    pub pcm_ring: PcmRingBuffer,
    pub inventory: PlayerInventory,
    pub hud: HudState,
    pub ui: UiBatcher,
    pub connection_state: ConnectionState,
    pub input_ring: InputRingBuffer,
    pub loaded_chunks: Vec<Chunk>,
    pub center_chunk: (i32, i32),
    pub chunks_dirty: bool,
    pub atlas_rgba8: Vec<u8>,
    pub atlas_dirty: bool,
    pub jar_path: Option<PathBuf>,
    pub instance_dir: Option<PathBuf>,
    pub surface_ready: bool,
    pub surface_width: u32,
    pub surface_height: u32,
    pub drawn_sections: u32,
    pub gpu_status: String,
    pub world_seed: i64,
    pub datapack: Option<Mc264DataPack>,
    pub static_registries: Option<BootstrappedStaticRegistries>,
    pub structures: Option<StructurePack>,
    pub density_graph: Option<DensityGraph>,
}

impl Default for Mc264EngineSession {
    fn default() -> Self {
        Self::new()
    }
}

impl Mc264EngineSession {
    pub fn new() -> Self {
        Self {
            render_config: MaliG52Config::HELIO_G85_DEFAULT,
            tick_manager: TickRateManager::new(),
            player_id: EntityId(1),
            player_physics: PlayerPhysicsState::default(),
            player_combat: CombatState::new(20.0),
            player_yaw: 25.0,
            player_pitch: -12.0,
            move_strafe: 0.0,
            move_forward: 0.0,
            jump_held: false,
            sneak_held: false,
            selected_place_block: mc264_world::terrain::BLOCK_COBBLESTONE,
            entities: EntityStore::new(),
            projectiles: Vec::new(),
            brittle_ice: BrittleIceTracker::default(),
            audio: AudioMixer::new(),
            pcm_ring: PcmRingBuffer::new(),
            inventory: PlayerInventory::default(),
            hud: HudState::default(),
            ui: UiBatcher::default(),
            connection_state: ConnectionState::Handshaking,
            input_ring: InputRingBuffer::new(),
            loaded_chunks: Vec::new(),
            center_chunk: (0, 0),
            chunks_dirty: false,
            atlas_rgba8: Vec::new(),
            atlas_dirty: false,
            jar_path: None,
            instance_dir: None,
            surface_ready: false,
            surface_width: 1280,
            surface_height: 720,
            drawn_sections: 0,
            gpu_status: "Idle".to_string(),
            world_seed: 26_400,
            datapack: None,
            static_registries: None,
            structures: None,
            density_graph: None,
        }
    }

    pub fn version_banner() -> String {
        format!(
            "mc264-engine (MC {}, world {}, protocol {})",
            MC_VERSION_ID, WORLD_VERSION, PROTOCOL_VERSION
        )
    }

    pub fn load_official_26_4_jar(&mut self, jar_path: impl AsRef<Path>) -> Result<(), String> {
        let p = jar_path.as_ref().to_path_buf();
        let mut jar = Mc264Jar::open(&p).map_err(|e| e.to_string())?;
        let dp = Mc264DataPack::load_from_jar(&mut jar).map_err(|e| e.to_string())?;
        let static_regs = BootstrappedStaticRegistries::bootstrap_from_26_4_jar(&mut jar);
        let structures = StructurePack::load_from_jar(&mut jar).map_err(|e| e.to_string())?;
        let density_graph = DensityGraph::load_from_jar(&mut jar)?;
        let atlas = build_block_atlas_from_jar(&mut jar);
        self.jar_path = Some(p);
        self.datapack = Some(dp);
        self.static_registries = Some(static_regs);
        self.structures = Some(structures);
        self.density_graph = Some(density_graph);
        self.atlas_rgba8 = atlas;
        self.atlas_dirty = true;
        Ok(())
    }

    pub fn spawn_singleplayer_world(&mut self, seed: i64) {
        self.world_seed = seed;
        self.loaded_chunks.clear();
        self.center_chunk = (0, 0);
        for cx in -CHUNK_VIEW_RADIUS..=CHUNK_VIEW_RADIUS {
            for cz in -CHUNK_VIEW_RADIUS..=CHUNK_VIEW_RADIUS {
                self.loaded_chunks
                    .push(generate_overworld_chunk(seed as u64, cx, cz));
            }
        }
        let ground_y = self.find_surface_y(0, 0).max(64) as f64;
        self.player_physics.pos = Vec3::new(0.5, ground_y + 1.0, 0.5);
        self.player_physics.vel = Vec3::new(0.0, 0.0, 0.0);
        self.player_physics.on_ground = true;
        self.chunks_dirty = true;
    }

    pub fn update_chunk_streaming(&mut self) {
        let pcx = (self.player_physics.pos.x.floor() as i32).div_euclid(16);
        let pcz = (self.player_physics.pos.z.floor() as i32).div_euclid(16);
        if (pcx, pcz) == self.center_chunk {
            return;
        }
        self.center_chunk = (pcx, pcz);
        self.loaded_chunks.retain(|c| {
            (c.x - pcx).abs() <= CHUNK_VIEW_RADIUS && (c.z - pcz).abs() <= CHUNK_VIEW_RADIUS
        });
        for cx in (pcx - CHUNK_VIEW_RADIUS)..=(pcx + CHUNK_VIEW_RADIUS) {
            for cz in (pcz - CHUNK_VIEW_RADIUS)..=(pcz + CHUNK_VIEW_RADIUS) {
                if !self.loaded_chunks.iter().any(|c| c.x == cx && c.z == cz) {
                    self.loaded_chunks
                        .push(generate_overworld_chunk(self.world_seed as u64, cx, cz));
                }
            }
        }
        self.chunks_dirty = true;
    }

    pub fn get_block(&self, wx: i32, wy: i32, wz: i32) -> u32 {
        let cx = wx.div_euclid(16);
        let cz = wz.div_euclid(16);
        let lx = wx.rem_euclid(16) as usize;
        let lz = wz.rem_euclid(16) as usize;
        for chunk in &self.loaded_chunks {
            if chunk.x == cx && chunk.z == cz {
                return chunk.get_block(lx, wy, lz);
            }
        }
        0
    }

    pub fn set_block(&mut self, wx: i32, wy: i32, wz: i32, block_id: u32) -> bool {
        let cx = wx.div_euclid(16);
        let cz = wz.div_euclid(16);
        let lx = wx.rem_euclid(16) as usize;
        let lz = wz.rem_euclid(16) as usize;
        for chunk in &mut self.loaded_chunks {
            if chunk.x == cx && chunk.z == cz {
                chunk.set_block(lx, wy, lz, block_id);
                self.chunks_dirty = true;
                return true;
            }
        }
        false
    }

    fn is_solid_block(&self, wx: i32, wy: i32, wz: i32) -> bool {
        let b = self.get_block(wx, wy, wz);
        b != 0 && b != 6
    }

    fn find_surface_y(&self, wx: i32, wz: i32) -> i32 {
        for wy in (0..=160).rev() {
            if self.get_block(wx, wy, wz) != 0 {
                return wy;
            }
        }
        70
    }

    pub fn camera_state(&self) -> CameraState {
        let eye_offset = if self.sneak_held { 1.27 } else { 1.62 };
        let aspect = (self.surface_width.max(1) as f32) / (self.surface_height.max(1) as f32);
        CameraState {
            position: [
                self.player_physics.pos.x,
                self.player_physics.pos.y + eye_offset,
                self.player_physics.pos.z,
            ],
            yaw_deg: self.player_yaw,
            pitch_deg: self.player_pitch,
            fov_y_deg: 72.0,
            aspect,
            near: 0.05,
            far: 192.0,
        }
    }

    pub fn raycast_and_modify_block(&mut self, is_place: bool) -> bool {
        let cam = self.camera_state();
        let dir = cam.forward();
        let mut prev_cell: Option<(i32, i32, i32)> = None;
        for step in 1..=55 {
            let t = step as f64 * 0.1;
            let px = (cam.position[0] + dir[0] as f64 * t).floor() as i32;
            let py = (cam.position[1] + dir[1] as f64 * t).floor() as i32;
            let pz = (cam.position[2] + dir[2] as f64 * t).floor() as i32;
            let b = self.get_block(px, py, pz);
            if b != 0 && b != 6 {
                if is_place {
                    if let Some((ax, ay, az)) = prev_cell {
                        let place_id = self.selected_place_block.max(1);
                        return self.set_block(ax, ay, az, place_id);
                    }
                    return false;
                } else {
                    return self.set_block(px, py, pz, 0);
                }
            }
            prev_cell = Some((px, py, pz));
        }
        false
    }

    pub fn save_world_snapshot(&self, dir: &Path, world_name: &str) -> Result<(), String> {
        let _storage = WorldStorage::open_or_create(dir).map_err(|e| e.to_string())?;
        let mut level = LevelDat::new_26_4(world_name, self.world_seed);
        level.day_time = self.tick_manager.tick_count() as i64;
        level.save_atomic(dir).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn on_surface_created(&mut self) {
        self.surface_ready = true;
    }

    pub fn on_surface_destroyed(&mut self) {
        self.surface_ready = false;
    }

    pub fn step_tick(&mut self) -> bool {
        while let Some(ev) = self.input_ring.pop() {
            match ev {
                InputEvent::PointerDelta { dx, dy } => {
                    self.player_yaw = (self.player_yaw + dx * 0.22) % 360.0;
                    self.player_pitch = (self.player_pitch + dy * 0.22).clamp(-89.0, 89.0);
                }
                InputEvent::GamepadAxis { x, y } => {
                    let (gx, gy) = apply_gamepad_deadzone(x, y);
                    self.move_strafe = gx;
                    self.move_forward = gy;
                }
                InputEvent::Key { key_code, pressed } => match key_code {
                    51 => self.move_forward = if pressed { 1.0 } else { 0.0 },
                    47 => self.move_forward = if pressed { -1.0 } else { 0.0 },
                    29 => self.move_strafe = if pressed { -1.0 } else { 0.0 },
                    32 => self.move_strafe = if pressed { 1.0 } else { 0.0 },
                    62 => self.jump_held = pressed,
                    59 | 60 => self.sneak_held = pressed,
                    _ => {}
                },
                InputEvent::TouchDown { .. }
                | InputEvent::TouchMove { .. }
                | InputEvent::TouchUp { .. } => {}
            }
        }

        let yaw_rad = (self.player_yaw as f64).to_radians();
        let fwd_x = -yaw_rad.sin();
        let fwd_z = yaw_rad.cos();
        let right_x = -fwd_z;
        let right_z = fwd_x;

        let speed = if self.sneak_held { 0.08 } else { 0.18 };
        let wish_x = (fwd_x * self.move_forward as f64 + right_x * self.move_strafe as f64) * speed;
        let wish_z = (fwd_z * self.move_forward as f64 + right_z * self.move_strafe as f64) * speed;

        if !self.loaded_chunks.is_empty() {
            let feet_block = self.get_block(
                self.player_physics.pos.x.floor() as i32,
                self.player_physics.pos.y.floor() as i32,
                self.player_physics.pos.z.floor() as i32,
            );
            let in_water = feet_block == 6;

            if self.jump_held {
                if self.player_physics.on_ground {
                    self.player_physics.vel.y = 0.42;
                    self.player_physics.on_ground = false;
                } else if in_water {
                    self.player_physics.vel.y = 0.14;
                }
            }

            self.player_physics.vel.y = if in_water {
                (self.player_physics.vel.y - 0.02).clamp(-0.15, 0.25)
            } else {
                (self.player_physics.vel.y - 0.045).clamp(-1.2, 0.8)
            };

            let next_x = self.player_physics.pos.x + wish_x;
            let foot_y = self.player_physics.pos.y.floor() as i32;
            let head_y = (self.player_physics.pos.y + 1.5).floor() as i32;
            let cur_z = self.player_physics.pos.z.floor() as i32;
            if !self.is_solid_block(next_x.floor() as i32, foot_y, cur_z)
                && !self.is_solid_block(next_x.floor() as i32, head_y, cur_z)
            {
                self.player_physics.pos.x = next_x;
            }

            let next_z = self.player_physics.pos.z + wish_z;
            let cur_x = self.player_physics.pos.x.floor() as i32;
            if !self.is_solid_block(cur_x, foot_y, next_z.floor() as i32)
                && !self.is_solid_block(cur_x, head_y, next_z.floor() as i32)
            {
                self.player_physics.pos.z = next_z;
            }

            let next_y = self.player_physics.pos.y + self.player_physics.vel.y;
            let bx = self.player_physics.pos.x.floor() as i32;
            let bz = self.player_physics.pos.z.floor() as i32;
            if self.player_physics.vel.y <= 0.0 {
                let below_y = next_y.floor() as i32;
                if self.is_solid_block(bx, below_y, bz) {
                    self.player_physics.pos.y = (below_y + 1) as f64;
                    self.player_physics.vel.y = 0.0;
                    self.player_physics.on_ground = true;
                } else {
                    self.player_physics.pos.y = next_y.max(2.0);
                    self.player_physics.on_ground = false;
                }
            } else {
                let top_y = (next_y + 1.75).floor() as i32;
                if self.is_solid_block(bx, top_y, bz) {
                    self.player_physics.vel.y = 0.0;
                } else {
                    self.player_physics.pos.y = next_y;
                }
            }

            self.update_chunk_streaming();
        }

        let p = self.player_physics.pos;
        let player_pos = [p.x, p.y, p.z];
        for proj in &mut self.projectiles {
            proj.step();
            if let Some(hit) = proj.try_hit_target(self.player_id, player_pos, 0.3, 1.8) {
                self.player_combat.hurt_server(hit.damage, DamageKind::Freeze);
                self.player_combat.frozen_ticks =
                    (self.player_combat.frozen_ticks + hit.freeze_ticks).min(140);
            }
        }
        self.projectiles.retain(|p| p.alive);
        let _shattered = self.brittle_ice.tick();
        self.hud.health = self.player_combat.health;
        self.hud.frozen_ticks = self.player_combat.frozen_ticks;
        self.tick_manager.tick()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_boots_all_11_crates_generates_world_steps_deep_freeze_and_saves() {
        let mut session = Mc264EngineSession::new();
        assert_eq!(
            Mc264EngineSession::version_banner(),
            "mc264-engine (MC 26.4, world 5136, protocol 778)"
        );
        assert!(session.render_config.within_tile_budget());
        session.on_surface_created();
        assert!(session.surface_ready);

        session.spawn_singleplayer_world(26_400);
        assert_eq!(session.loaded_chunks.len(), 25);

        let p = session.player_physics.pos;
        session.projectiles.push(IceBallProjectile::spawn(
            EntityId(99),
            [p.x, p.y + 0.5, p.z],
            [0.0, 0.0, 0.0],
        ));
        assert!(session.step_tick());
        assert!(session.player_combat.frozen_ticks >= 60);
        assert!(session.hud.health < 20.0);

        let tmp = std::env::temp_dir().join("mc264_session_smoke_test");
        let _ = std::fs::remove_dir_all(&tmp);
        session.save_world_snapshot(&tmp, "DeepFreezeTest").unwrap();
        assert!(tmp.join("level.dat").exists());
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn gamepad_deadzone_zeros_drift_and_preserves_full_deflection() {
        assert_eq!(apply_gamepad_deadzone(0.05, -0.05), (0.0, 0.0));
        let (x, y) = apply_gamepad_deadzone(1.0, 0.0);
        assert!((x - 1.0).abs() < 1e-4 && y.abs() < 1e-4);
    }

    #[test]
    fn input_ring_buffer_fifo() {
        let mut ring = InputRingBuffer::new();
        assert!(ring.push(InputEvent::Key {
            key_code: 17,
            pressed: true
        }));
        assert!(ring.push(InputEvent::PointerDelta { dx: 1.5, dy: -0.5 }));
        assert!(matches!(
            ring.pop(),
            Some(InputEvent::Key {
                key_code: 17,
                pressed: true
            })
        ));
        assert!(matches!(
            ring.pop(),
            Some(InputEvent::PointerDelta { .. })
        ));
        assert!(ring.pop().is_none());
    }
}
