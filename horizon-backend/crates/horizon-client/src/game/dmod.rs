
fn read_guest_str(caller: &mut Caller<'_, DmodHostState>, ptr: i32, len: i32) -> Option<String> {
    if ptr <= 0 || len <= 0 || len > 65536 {
        return None;
    }
    let Some(wasmi::Extern::Memory(mem)) = caller.get_export("memory") else {
        return None;
    };
    let mut buf = vec![0u8; len as usize];
    mem.read(&*caller, ptr as usize, &mut buf).ok()?;
    String::from_utf8(buf).ok()
}

fn write_guest_bytes(caller: &mut Caller<'_, DmodHostState>, ptr: i32, cap: i32, data: &[u8]) -> i32 {
    if ptr <= 0 || cap <= 0 || data.is_empty() {
        return 0;
    }
    let to_write = data.len().min(cap as usize);
    if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
        if mem.write(caller, ptr as usize, &data[..to_write]).is_ok() {
            return to_write as i32;
        }
    }
    0
}
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use wasmi::{Caller, Engine, Extern, Instance, Linker, Module, Store};

pub struct DmodResourceLimiter {
    pub max_memory_bytes: usize,
    pub max_table_elements: usize,
}

impl Default for DmodResourceLimiter {
    fn default() -> Self {
        #[cfg(target_pointer_width = "32")]
        let max_memory_bytes = 16 * 1024 * 1024;
        #[cfg(not(target_pointer_width = "32"))]
        let max_memory_bytes = 32 * 1024 * 1024;
        Self {
            max_memory_bytes,
            max_table_elements: 10_000,
        }
    }
}

impl wasmi::ResourceLimiter for DmodResourceLimiter {
    fn memory_growing(
        &mut self,
        _current: usize,
        desired: usize,
        _maximum: Option<usize>,
    ) -> Result<bool, wasmi::errors::MemoryError> {
        Ok(desired <= self.max_memory_bytes)
    }

    fn table_growing(
        &mut self,
        _current: u32,
        desired: u32,
        _maximum: Option<u32>,
    ) -> Result<bool, wasmi::errors::TableError> {
        Ok((desired as usize) <= self.max_table_elements)
    }
}

fn refill_fuel(store: &mut Store<DmodHostState>) {
    let _ = store.set_fuel(2_000_000);
}

fn record_trap(
    inst: &mut DmodInstance,
    load_errors: &mut HashMap<String, String>,
    hook: &str,
    err: wasmi::Error,
) {
    log::error!("[dmod:{}:{}] trap: {}", inst.manifest.id, hook, err);
    inst.trap_count = inst.trap_count.saturating_add(1);
    if inst.trap_count >= 5 {
        inst.active = false;
        load_errors.insert(
            inst.manifest.id.clone(),
            format!("Quarantined after {} traps (last in {}: {})", inst.trap_count, hook, err),
        );
    }
}

fn record_init_trap(
    inst: &mut DmodInstance,
    load_errors: &mut HashMap<String, String>,
    hook: &str,
    err: wasmi::Error,
) {
    log::error!("[dmod:{}:{}] init trap (quarantining): {}", inst.manifest.id, hook, err);
    inst.trap_count = inst.trap_count.saturating_add(1);
    inst.active = false;
    load_errors.insert(
        inst.manifest.id.clone(),
        format!("Quarantined on init trap in {}: {}", hook, err),
    );
}

struct GuestAllocScope<'a> {
    instance: &'a wasmi::Instance,
    store: &'a mut wasmi::Store<DmodHostState>,
    allocs: Vec<(i32, i32)>,
}

impl<'a> GuestAllocScope<'a> {
    fn new(instance: &'a wasmi::Instance, store: &'a mut wasmi::Store<DmodHostState>) -> Self {
        Self {
            instance,
            store,
            allocs: Vec::new(),
        }
    }

    fn alloc_bytes(&mut self, bytes: &[u8]) -> Result<i32, &'static str> {
        let Ok(alloc_fn) = self.instance.get_typed_func::<i32, i32>(&*self.store, "dmod_alloc") else {
            log::warn!(
                "[dmod:{}] ABI error: missing dmod_alloc export; refusing unsafe memory write",
                self.store.data().mod_id
            );
            return Err("missing dmod_alloc export");
        };
        let alloc_len = (bytes.len().max(1)).min(i32::MAX as usize) as i32;
        refill_fuel(self.store);
        let ptr = match alloc_fn.call(&mut *self.store, alloc_len) {
            Ok(p) if p > 0 => p,
            _ => {
                log::warn!(
                    "[dmod:{}] ABI error: dmod_alloc({}) returned invalid pointer",
                    self.store.data().mod_id,
                    alloc_len
                );
                return Err("dmod_alloc failed");
            }
        };
        self.allocs.push((ptr, alloc_len));
        let Some(Extern::Memory(mem)) = self.instance.get_export(&*self.store, "memory") else {
            return Err("missing guest memory export");
        };
        if !bytes.is_empty() && mem.write(&mut *self.store, ptr as usize, bytes).is_err() {
            return Err("guest memory write out of bounds");
        }
        Ok(ptr)
    }

    fn store_mut(&mut self) -> &mut wasmi::Store<DmodHostState> {
        self.store
    }
}

impl Drop for GuestAllocScope<'_> {
    fn drop(&mut self) {
        if self.allocs.is_empty() {
            return;
        }
        if let Ok(free_fn) = self.instance.get_typed_func::<(i32, i32), ()>(&*self.store, "dmod_free")
            .or_else(|_| self.instance.get_typed_func::<(i32, i32), ()>(&*self.store, "dmod_dealloc"))
        {
            for &(ptr, len) in self.allocs.iter().rev() {
                refill_fuel(self.store);
                let _ = free_fn.call(&mut *self.store, (ptr, len));
            }
        } else if let Ok(free_fn) = self.instance.get_typed_func::<i32, ()>(&*self.store, "dmod_free")
            .or_else(|_| self.instance.get_typed_func::<i32, ()>(&*self.store, "dmod_dealloc"))
        {
            for &(ptr, _) in self.allocs.iter().rev() {
                refill_fuel(self.store);
                let _ = free_fn.call(&mut *self.store, ptr);
            }
        }
    }
}

#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
pub struct DmodManifest {
    pub id: String,
    #[serde(default)]
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default = "default_entry")]
    pub entry: String,
    #[serde(default, deserialize_with = "super::dmod_loader::deserialize_opt_api_version")]
    pub api_version: Option<String>,
    #[serde(default)]
    pub depends_on: Vec<String>,
    #[serde(default)]
    pub load_after: Vec<String>,
}

fn default_entry() -> String {
    "mod.wasm".to_string()
}

#[derive(Clone, Debug, Default)]
pub struct DmodHudRect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub argb: u32,
}

#[derive(Clone, Debug, Default)]
pub struct DmodHudText {
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub argb: u32,
    pub scale: f32,
}

#[derive(Clone, Debug)]
pub struct DmodSettingButton {
    pub id: i32,
    pub mod_id: String,
    pub key: String,
    pub label: String,
}

#[derive(Clone, Debug)]
pub struct DeclarativeSettingSpec {
    pub key: String,
    pub label: String,
    pub field_type: String,
    pub default_value: String,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub options: Vec<String>,
}

impl DeclarativeSettingSpec {
    fn format_button_label(&self, current_val: &str) -> String {
        let display = match self.field_type.as_str() {
            "toggle" => {
                let on = matches!(
                    current_val.trim().to_ascii_lowercase().as_str(),
                    "true" | "1" | "on" | "yes"
                );
                if on { "ON".to_string() } else { "OFF".to_string() }
            }
            _ => current_val.to_string(),
        };
        format!("{}: {}", self.label, display)
    }

    fn next_value(&self, current_val: &str) -> String {
        match self.field_type.as_str() {
            "toggle" => {
                let on = matches!(
                    current_val.trim().to_ascii_lowercase().as_str(),
                    "true" | "1" | "on" | "yes"
                );
                if on { "false".to_string() } else { "true".to_string() }
            }
            "select" => {
                if self.options.is_empty() {
                    current_val.to_string()
                } else {
                    let cur_idx = self
                        .options
                        .iter()
                        .position(|o| o.eq_ignore_ascii_case(current_val.trim()))
                        .unwrap_or(0);
                    self.options[(cur_idx + 1) % self.options.len()].clone()
                }
            }
            "int_slider" => {
                let step = if self.step > 0.0 { self.step } else { 1.0 };
                let cur = current_val.trim().parse::<f64>().unwrap_or(self.min);
                let mut next = cur + step;
                if next > self.max + 1e-6 {
                    next = self.min;
                }
                format!("{}", next.round() as i64)
            }
            "float_slider" => {
                let step = if self.step > 0.0 { self.step } else { 0.1 };
                let cur = current_val.trim().parse::<f64>().unwrap_or(self.min);
                let mut next = cur + step;
                if next > self.max + 1e-6 {
                    next = self.min;
                }
                format!("{:.2}", next)
            }
            _ => current_val.to_string(),
        }
    }
}

fn parse_declarative_settings_from_archive(archive_path: &Path) -> Vec<DeclarativeSettingSpec> {
    let raw_json = if archive_path.is_dir() {
        ["dmod.json", "diamond.mod.json", "mod.json"]
            .iter()
            .find_map(|name| std::fs::read_to_string(archive_path.join(name)).ok())
    } else if archive_path.is_file() {
        std::fs::File::open(archive_path).ok().and_then(|f| {
            let mut z = zip::ZipArchive::new(f).ok()?;
            for name in ["dmod.json", "diamond.mod.json", "mod.json"] {
                if let Ok(mut entry) = z.by_name(name) {
                    let mut s = String::new();
                    if std::io::Read::read_to_string(&mut entry, &mut s).is_ok() {
                        return Some(s);
                    }
                }
            }
            None
        })
    } else {
        None
    };
    let Some(raw) = raw_json else {
        return Vec::new();
    };
    let Ok(root) = serde_json::from_str::<serde_json::Value>(&raw) else {
        return Vec::new();
    };
    let Some(arr) = root.get("settings").and_then(|v| v.as_array()) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for item in arr {
        let Some(obj) = item.as_object() else { continue; };
        let Some(key) = obj.get("key").and_then(|v| v.as_str()).map(|s| s.trim().to_string()).filter(|s| !s.is_empty()) else {
            continue;
        };
        let label = obj
            .get("label")
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| key.clone());
        let field_type = obj
            .get("type")
            .and_then(|v| v.as_str())
            .unwrap_or("toggle")
            .trim()
            .to_ascii_lowercase();
        let default_value = obj
            .get("default")
            .or_else(|| obj.get("default_value"))
            .map(|v| match v {
                serde_json::Value::String(s) => s.clone(),
                serde_json::Value::Bool(b) => if *b { "true".to_string() } else { "false".to_string() },
                serde_json::Value::Number(n) => n.to_string(),
                other => other.to_string(),
            })
            .unwrap_or_default();
        let min = obj.get("min").and_then(|v| v.as_f64()).unwrap_or(0.0);
        let max = obj.get("max").and_then(|v| v.as_f64()).unwrap_or(100.0);
        let step = obj.get("step").and_then(|v| v.as_f64()).unwrap_or(1.0);
        let options = obj
            .get("options")
            .and_then(|v| v.as_array())
            .map(|opts| {
                opts.iter()
                    .filter_map(|o| o.as_str().map(|s| s.to_string()))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        out.push(DeclarativeSettingSpec {
            key,
            label,
            field_type,
            default_value,
            min,
            max,
            step,
            options,
        });
    }
    out
}

#[derive(Clone, Debug)]
pub struct DmodHudSprite {
    pub name: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub u1: f32,
    pub v1: f32,
    pub u2: f32,
    pub v2: f32,
    pub argb: u32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct DmodFoodInfo {
    pub is_food: bool,
    pub nutrition: u32,
    pub saturation: f32,
    pub can_always_eat: bool,
    pub is_rotten: bool,
    pub regen_hp: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct DmodWorldLine {
    pub a: [f64; 3],
    pub b: [f64; 3],
    pub rgba: [f32; 4],
}

#[derive(Clone, Debug, Default)]
pub struct DmodSlotState {
    pub slot_id: i32,
    pub item_id: i32,
    pub count: i32,
    pub max_stack: i32,
    pub is_result: bool,
    pub is_player_inv: bool,
    pub item_name: String,
}

#[derive(Clone, Copy, Debug)]
pub struct DmodContainerOp {
    pub slot: i32,
    pub button: i32,
    pub action: i32,
}

static DMOD_FLUID_FLOW_BLOCKED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static DMOD_FIRE_SPREAD_BLOCKED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static DMOD_BLOCK_CHANGES: std::sync::OnceLock<std::sync::Mutex<Vec<([i32; 3], u32, u32)>>> = std::sync::OnceLock::new();
static DMOD_FLUID_CHANGES: std::sync::OnceLock<std::sync::Mutex<Vec<([i32; 3], i32, i32)>>> = std::sync::OnceLock::new();

pub fn push_world_block_change(pos: [i32; 3], old_id: u32, new_id: u32) {
    let q = DMOD_BLOCK_CHANGES.get_or_init(|| std::sync::Mutex::new(Vec::new()));
    if let Ok(mut g) = q.lock() {
        if g.len() < 256 { g.push((pos, old_id, new_id)); }
    }
}

pub fn push_world_fluid_change(pos: [i32; 3], from_lvl: i32, to_lvl: i32) {
    let q = DMOD_FLUID_CHANGES.get_or_init(|| std::sync::Mutex::new(Vec::new()));
    if let Ok(mut g) = q.lock() {
        if g.len() < 256 { g.push((pos, from_lvl, to_lvl)); }
    }
}

pub fn is_fluid_flow_blocked() -> bool {
    DMOD_FLUID_FLOW_BLOCKED.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn is_fire_spread_blocked() -> bool {
    DMOD_FIRE_SPREAD_BLOCKED.load(std::sync::atomic::Ordering::Relaxed)
}

#[derive(Clone, Debug)]
pub struct DmodWorldText {
    pub text: String,
    pub pos: [f64; 3],
    pub rot: [f32; 2],
    pub scale: f32,
    pub color: u32,
    pub glowing: bool,
}

#[derive(Clone, Debug)]
pub struct DmodWorldCuboid {
    pub sprite: String,
    pub pos: [f64; 3],
    pub size: [f32; 3],
    pub rot: [f32; 3],
    pub tint: u32,
}

pub struct DmodWorldModel {
    pub model: String,
    pub pos: [f64; 3],
    pub rot: [f32; 3],
    pub scale: [f32; 3],
    pub tint: u32,
}

#[derive(Clone, Debug)]
pub struct DmodScreenButton {
    pub id: i32,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub label: String,
}

#[derive(Clone, Debug)]
pub struct DmodSubvoxelBox {
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub argb: u32,
}

#[derive(Clone, Debug)]
pub struct DmodSubvoxelGrid {
    pub bits: Vec<u16>,
    pub palette_colors: HashMap<u16, u32>,
    pub cached_boxes: Vec<DmodSubvoxelBox>,
    pub dirty: bool,
}

impl DmodSubvoxelGrid {
    pub fn new() -> Self {
        Self {
            bits: vec![0u16; 4096],
            palette_colors: HashMap::new(),
            cached_boxes: Vec::new(),
            dirty: true,
        }
    }

    pub fn rebuild_mesh(&mut self) -> usize {
        self.cached_boxes.clear();
        let mut visited = [false; 4096];
        for y in 0..16usize {
            for z in 0..16usize {
                for x in 0..16usize {
                    let idx = (y << 8) | (z << 4) | x;
                    let st = self.bits[idx];
                    if st == 0 || visited[idx] {
                        continue;
                    }
                    let mut wx = 1usize;
                    while x + wx < 16 {
                        let nidx = (y << 8) | (z << 4) | (x + wx);
                        if self.bits[nidx] == st && !visited[nidx] {
                            wx += 1;
                        } else {
                            break;
                        }
                    }
                    let mut wz = 1usize;
                    'zloop: while z + wz < 16 {
                        for dx in 0..wx {
                            let nidx = (y << 8) | ((z + wz) << 4) | (x + dx);
                            if self.bits[nidx] != st || visited[nidx] {
                                break 'zloop;
                            }
                        }
                        wz += 1;
                    }
                    let mut wy = 1usize;
                    'yloop: while y + wy < 16 {
                        for dz in 0..wz {
                            for dx in 0..wx {
                                let nidx = ((y + wy) << 8) | ((z + dz) << 4) | (x + dx);
                                if self.bits[nidx] != st || visited[nidx] {
                                    break 'yloop;
                                }
                            }
                        }
                        wy += 1;
                    }
                    for dy in 0..wy {
                        for dz in 0..wz {
                            for dx in 0..wx {
                                visited[((y + dy) << 8) | ((z + dz) << 4) | (x + dx)] = true;
                            }
                        }
                    }
                    let argb = self.palette_colors.get(&st).copied().unwrap_or(0xFFCCCCCC);
                    self.cached_boxes.push(DmodSubvoxelBox {
                        min: [x as f32 / 16.0, y as f32 / 16.0, z as f32 / 16.0],
                        max: [(x + wx) as f32 / 16.0, (y + wy) as f32 / 16.0, (z + wz) as f32 / 16.0],
                        argb,
                    });
                }
            }
        }
        self.dirty = false;
        self.cached_boxes.len()
    }
}

#[derive(Clone, Debug, Default)]
pub struct DmodCustomMenuSlot {
    pub item_id: String,
    pub count: i32,
    pub argb: u32,
}

#[derive(Clone, Debug)]
pub struct DmodCustomMenu {
    pub menu_id: String,
    pub title: String,
    pub cols: usize,
    pub slots: Vec<DmodCustomMenuSlot>,
}

pub struct DmodHostState {
    pub mod_id: String,
    pub fps: i32,
    pub window_width: i32,
    pub window_height: i32,
    pub in_world: bool,
    pub screen_id: i32,
    pub world_time: i64,
    pub player_flags: i32,
    pub player_hp: f32,
    pub player_max_hp: f32,
    pub player_pos: [f64; 3],
    pub player_vel: [f64; 3],
    pub player_rot: [f32; 2],
    pub mouse_delta: [f32; 2],
    pub keys_held: HashSet<i32>,
    pub mouse_buttons_held: HashSet<i32>,

    pub camera_yaw_offset: f32,
    pub camera_pitch_offset: f32,
    pub camera_roll_deg: f32,
    pub camera_pos_offset: [f32; 3],
    pub fov_scale: f32,
    pub hud_rects: Vec<DmodHudRect>,
    pub hud_sprites: Vec<DmodHudSprite>,
    pub hud_texts: Vec<DmodHudText>,
    pub player_saturation: f32,
    pub player_exhaustion: f32,
    pub player_absorption: f32,
    pub tick_count: i64,
    pub is_hardcore: bool,
    pub player_status_mask: i32,
    pub player_armor: i32,
    pub mounted_with_health: bool,
    pub held_food: [DmodFoodInfo; 2],
    pub slot_foods: Vec<DmodFoodInfo>,
    pub debug_lines: Vec<String>,
    pub world_lines: Vec<DmodWorldLine>,
    pub chat_messages: Vec<String>,
    pub setting_buttons: Vec<DmodSettingButton>,
    pub next_button_id: i32,
    pub sound_clicks: u32,
    pub pending_sounds: Vec<(String, f32, f32)>,
    pub pending_stop_sounds: bool,
    pub kv_file: Option<PathBuf>,
    pub player_xp_level: i32,
    pub player_xp_progress: f32,

    pub motion_blur_enabled: bool,
    pub motion_blur_strength: f32,
    pub fog_density: f32,
    pub fog_color: [f32; 4],
    pub sky_override: Option<[f32; 3]>,
    pub vignette: [f32; 4],
    pub gamma: f32,
    pub saturation: f32,
    pub player_freeze_ticks: i32,
    pub player_fire_ticks: i32,
    pub player_fall_distance: f32,
    pub biome_temperature: f32,
    pub simulation_distance: i32,
    pub active_instance_name: String,
    pub pending_actionbar: Option<String>,
    pub grayscale: bool,
    pub fullbright: bool,
    pub player_hunger: i32,
    pub player_air: i32,
    pub player_gamemode: i32,
    pub selected_slot: i32,
    pub dimension: i32,
    pub light_level: i32,
    pub particle_density: f32,
    pub render_distance: i32,
    pub culling_flags: i32,
    pub fps_limit: i32,
    pub is_multiplayer: bool,
    pub kv_store: HashMap<String, String>,
    pub container_type: i32,
    pub container_slot_count: i32,
    pub hovered_slot: i32,
    pub cursor_x: f32,
    pub cursor_y: f32,
    pub shift_down: bool,
    pub ctrl_down: bool,
    pub alt_down: bool,
    pub carried_item_id: i32,
    pub carried_item_count: i32,
    pub carried_max_stack: i32,
    pub carried_item_name: String,
    pub slots: Vec<DmodSlotState>,
    pub pending_container_ops: Vec<DmodContainerOp>,
    pub mouse_tweaks_flags: u32,
    pub targeted_block: [i32; 5],
    pub targeted_face: i32,
    pub targeted_block_name: String,
    pub targeted_block_state: String,
    pub targeted_entity_id: i32,
    pub targeted_entity_health: f32,
    pub targeted_entity_max_health: f32,
    pub targeted_entity_name: String,
    pub targeted_entity_custom_name: String,
    pub targeted_fluid: [i32; 4],
    pub targeted_fluid_name: String,
    pub targeted_fluid_state: String,
    pub held_item_name: String,
    pub held_item_count: i32,
    pub offhand_item_name: String,
    pub offhand_item_count: i32,
    pub attack_held: bool,
    pub use_held: bool,
    pub using_item: bool,
    pub use_item_ticks: i32,
    pub use_item_remaining_ticks: i32,
    pub used_hand: i32,
    pub blocking: bool,
    pub swing_progress: [f32; 2],
    pub attack_strength: f32,
    pub crossbow_charged: [bool; 2],
    pub fishing_rod_cast: bool,
    pub main_hand_left: bool,
    pub biome_name: String,
    pub sky_light: i32,
    pub block_light: i32,
    pub pending_chat_sends: Vec<String>,
    pub pending_velocity_add: Option<[f32; 3]>,
    pub pending_player_angles: Option<[f32; 2]>,
    pub pending_hotbar_slot: Option<i32>,
    pub pending_swing_arm: bool,
    pub subscribed_events: u32,
    pub custom_blocks: Vec<(String, f32, i32)>,
    pub custom_items: Vec<(String, i32)>,
    pub pending_payloads: Vec<(String, Vec<u8>)>,
    pub loaded_mod_ids: HashSet<String>,
    pub difficulty: i32,
    pub is_raining: bool,
    pub is_thundering: bool,
    pub gui_ticks: i32,
    pub world_was_in: bool,
    pub server_address: String,
    pub client_commands: Vec<String>,
    pub keybinds: Vec<(String, String, String, i32)>,
    pub tooltip_extra_lines: Vec<(String, u32)>,
    pub attachments: HashMap<String, String>,
    pub attachments_file: Option<PathBuf>,
    pub data_pack_files: Vec<(String, Vec<u8>)>,
    pub pending_particles: Vec<(String, [f64; 3], [f64; 3])>,
    pub world_models: Vec<DmodWorldModel>,
    pub screen_buttons: Vec<DmodScreenButton>,
    pub pending_world_commands: Vec<String>,
    pub pending_world_sounds: Vec<(String, [f64; 3], f32, f32)>,
    pub world_cuboids: Vec<DmodWorldCuboid>,
    pub local_blocks: HashMap<(i32, i32, i32), String>,
    pub nearby_entity_count: i32,
    pub nearest_entity: Option<(i32, [f64; 3], f32)>,
    pub world_texts: Vec<DmodWorldText>,
    pub keybinds_file: Option<PathBuf>,
    pub slot_components: HashMap<(i32, String), String>,
    pub resource_assets: HashMap<String, Vec<u8>>,
    pub creative_tabs: Vec<(String, String, String)>,
    pub creative_tab_items: HashMap<String, Vec<String>>,
    pub payload_channels: HashMap<String, i32>,
    pub pending_imc: Vec<(String, String, String)>,
    pub mod_versions: HashMap<String, String>,
    pub data_component_types: HashMap<String, String>,
    pub block_entity_types: HashMap<String, String>,
    pub block_entities: HashMap<(i32, i32, i32), (String, Vec<u8>)>,
    pub block_entities_file: Option<PathBuf>,
    pub subvoxel_grids: HashMap<(i32, i32, i32), DmodSubvoxelGrid>,
    pub custom_collision_boxes: HashMap<(i32, i32, i32), Vec<[f32; 6]>>,
    pub last_subvoxel_hit: [i32; 9],
    pub registered_menus: HashMap<String, (usize, usize)>,
    pub active_custom_menu: Option<DmodCustomMenu>,
    pub container_input_policy: u32,
    pub event_priorities: HashMap<i32, i32>,
    pub event_cancelled: bool,
    pub custom_entities: HashMap<String, String>,
    pub custom_fluids: HashMap<String, String>,
    pub fluid_interactions: Vec<(String, String, String)>,
    pub custom_sounds: HashSet<String>,
    pub custom_particles: HashSet<String>,
    pub custom_status_effects: HashMap<String, (i32, i32)>,
    pub custom_registries: HashMap<String, HashMap<String, String>>,
    pub data_maps: HashMap<String, String>,
    pub scoped_attachments: HashMap<(i32, i64, String), String>,
    pub tx_next_id: i32,
    pub active_txs: HashSet<i32>,
    pub capability_providers: Vec<(i32, String)>,
    pub hud_layers: Vec<(String, String, i32)>,
    pub hud_scissor_stack: Vec<[f32; 4]>,
    pub block_color_providers: HashSet<String>,
    pub item_color_providers: HashSet<String>,
    pub transient_blocks: Vec<(i32, i32, i32, String, i32)>,
    pub entity_post_effects: HashMap<String, bool>,
    pub typed_configs: HashMap<String, String>,
    pub declarative_settings: Vec<DeclarativeSettingSpec>,
    pub config_file: Option<PathBuf>,
    pub limiter: DmodResourceLimiter,
    pub command_schemas: Vec<(i32, String)>,
    pub loot_modifiers: HashMap<String, (String, String)>,
    pub biome_modifiers: HashMap<String, String>,
    pub ime_focus_wanted: bool,
    pub custom_metadata: serde_json::Value,
    pub active_hook: Option<super::dmod_events::HookContext>,
    pub event_subscriptions: HashMap<i32, (i32, bool, String)>,
    pub shared_registries: std::sync::Arc<std::sync::Mutex<super::dmod_registries::SharedRegistryHub>>,
    pub shared_render: std::sync::Arc<std::sync::Mutex<super::dmod_render::RenderAssetHub>>,
    pub shared_attachments: std::sync::Arc<std::sync::Mutex<super::dmod_data_net::AttachmentStore>>,
    pub shared_transfers: std::sync::Arc<std::sync::Mutex<super::dmod_data_net::TransferTxManager>>,
    pub shared_router: std::sync::Arc<std::sync::Mutex<super::dmod_data_net::PayloadRouter>>,
    pub parity: super::dmod_parity::DmodParityState,
    pub vfs_archives: HashMap<i32, Vec<u8>>,
    pub vfs_next_handle: i32,
    pub entrypoint_providers: HashMap<String, Vec<(String, String)>>,
    pub pending_entrypoint_invocations: Vec<(String, String, String)>,
    pub dmod_archive_path: Option<PathBuf>,
    pub pending_shader_pack_change: Option<String>,
    pub pending_shader_reload: bool,
    pub active_shader_pack: String,
}

impl Default for DmodHostState {
    fn default() -> Self {
        Self {
            mod_id: String::new(),
            fps: 60,
            window_width: 1920,
            window_height: 1080,
            in_world: false,
            screen_id: 0,
            world_time: 0,
            player_flags: 0,
            player_hp: 20.0,
            player_max_hp: 20.0,
            player_pos: [0.0; 3],
            player_vel: [0.0; 3],
            player_rot: [0.0; 2],
            mouse_delta: [0.0; 2],
            keys_held: HashSet::new(),
            mouse_buttons_held: HashSet::new(),
            camera_yaw_offset: 0.0,
            camera_pitch_offset: 0.0,
            camera_roll_deg: 0.0,
            camera_pos_offset: [0.0; 3],
            fov_scale: 1.0,
            hud_rects: Vec::new(),
            hud_sprites: Vec::new(),
            hud_texts: Vec::new(),
            player_saturation: 5.0,
            player_exhaustion: 0.0,
            player_absorption: 0.0,
            tick_count: 0,
            is_hardcore: false,
            player_status_mask: 0,
            player_armor: 0,
            mounted_with_health: false,
            held_food: [DmodFoodInfo::default(); 2],
            slot_foods: Vec::new(),
            debug_lines: Vec::new(),
            world_lines: Vec::new(),
            chat_messages: Vec::new(),
            setting_buttons: Vec::new(),
            next_button_id: 0,
            sound_clicks: 0,
            pending_sounds: Vec::new(),
            pending_stop_sounds: false,
            kv_file: None,
            player_xp_level: 0,
            player_xp_progress: 0.0,
            motion_blur_enabled: false,
            motion_blur_strength: 0.0,
            fog_density: 0.0,
            fog_color: [0.0; 4],
            sky_override: None,
            vignette: [0.0; 4],
            gamma: 1.0,
            saturation: 1.0,
            player_freeze_ticks: 0,
            player_fire_ticks: 0,
            player_fall_distance: 0.0,
            biome_temperature: 0.5,
            simulation_distance: 6,
            active_instance_name: std::env::var("HORIZON_ACTIVE_VERSION")
                .ok()
                .filter(|v| !v.trim().is_empty())
                .unwrap_or_else(|| String::from(crate::entry::active_game_version().version_name())),
            pending_actionbar: None,
            grayscale: false,
            fullbright: false,
            player_hunger: 20,
            player_air: 300,
            player_gamemode: 0,
            selected_slot: 0,
            dimension: 0,
            light_level: 15,
            particle_density: 1.0,
            render_distance: 0,
            culling_flags: 7,
            fps_limit: 0,
            is_multiplayer: false,
            kv_store: HashMap::new(),
            container_type: 0,
            container_slot_count: 0,
            hovered_slot: -1,
            cursor_x: 0.0,
            cursor_y: 0.0,
            shift_down: false,
            ctrl_down: false,
            alt_down: false,
            carried_item_id: 0,
            carried_item_count: 0,
            carried_max_stack: 64,
            carried_item_name: String::new(),
            slots: Vec::new(),
            pending_container_ops: Vec::new(),
            mouse_tweaks_flags: 0,
            targeted_block: [0; 5],
            targeted_face: 0,
            targeted_block_name: String::new(),
            targeted_block_state: String::new(),
            targeted_entity_id: -1,
            targeted_entity_health: 0.0,
            targeted_entity_max_health: 0.0,
            targeted_entity_name: String::new(),
            targeted_entity_custom_name: String::new(),
            targeted_fluid: [0; 4],
            targeted_fluid_name: String::new(),
            targeted_fluid_state: String::new(),
            held_item_name: String::new(),
            held_item_count: 0,
            offhand_item_name: String::new(),
            offhand_item_count: 0,
            attack_held: false,
            use_held: false,
            using_item: false,
            use_item_ticks: 0,
            use_item_remaining_ticks: 0,
            used_hand: -1,
            blocking: false,
            swing_progress: [0.0; 2],
            attack_strength: 1.0,
            crossbow_charged: [false; 2],
            fishing_rod_cast: false,
            main_hand_left: false,
            biome_name: String::from("minecraft:plains"),
            sky_light: 15,
            block_light: 0,
            pending_chat_sends: Vec::new(),
            pending_velocity_add: None,
            pending_player_angles: None,
            pending_hotbar_slot: None,
            pending_swing_arm: false,
            subscribed_events: 0,
            custom_blocks: Vec::new(),
            custom_items: Vec::new(),
            pending_payloads: Vec::new(),
            loaded_mod_ids: HashSet::new(),
            difficulty: 2,
            is_raining: false,
            is_thundering: false,
            gui_ticks: 0,
            world_was_in: false,
            server_address: String::new(),
            client_commands: Vec::new(),
            keybinds: Vec::new(),
            tooltip_extra_lines: Vec::new(),
            attachments: HashMap::new(),
            attachments_file: None,
            data_pack_files: Vec::new(),
            pending_particles: Vec::new(),
            world_models: Vec::new(),
            screen_buttons: Vec::new(),
            pending_world_commands: Vec::new(),
            pending_world_sounds: Vec::new(),
            world_cuboids: Vec::new(),
            local_blocks: HashMap::new(),
            nearby_entity_count: 0,
            nearest_entity: None,
            world_texts: Vec::new(),
            keybinds_file: None,
            slot_components: HashMap::new(),
            resource_assets: HashMap::new(),
            creative_tabs: Vec::new(),
            creative_tab_items: HashMap::new(),
            payload_channels: HashMap::new(),
            pending_imc: Vec::new(),
            mod_versions: HashMap::new(),
            data_component_types: HashMap::new(),
            block_entity_types: HashMap::new(),
            block_entities: HashMap::new(),
            block_entities_file: None,
            subvoxel_grids: HashMap::new(),
            custom_collision_boxes: HashMap::new(),
            last_subvoxel_hit: [0; 9],
            registered_menus: HashMap::new(),
            active_custom_menu: None,
            container_input_policy: 0,
            event_priorities: HashMap::new(),
            event_cancelled: false,
            custom_entities: HashMap::new(),
            custom_fluids: HashMap::new(),
            fluid_interactions: Vec::new(),
            custom_sounds: HashSet::new(),
            custom_particles: HashSet::new(),
            custom_status_effects: HashMap::new(),
            custom_registries: HashMap::new(),
            data_maps: HashMap::new(),
            scoped_attachments: HashMap::new(),
            tx_next_id: 1,
            active_txs: HashSet::new(),
            capability_providers: Vec::new(),
            hud_layers: Vec::new(),
            hud_scissor_stack: Vec::new(),
            block_color_providers: HashSet::new(),
            item_color_providers: HashSet::new(),
            transient_blocks: Vec::new(),
            entity_post_effects: HashMap::new(),
            typed_configs: HashMap::new(),
            declarative_settings: Vec::new(),
            config_file: None,
            limiter: DmodResourceLimiter::default(),
            command_schemas: Vec::new(),
            loot_modifiers: HashMap::new(),
            biome_modifiers: HashMap::new(),
            ime_focus_wanted: false,
            custom_metadata: serde_json::Value::Null,
            active_hook: None,
            event_subscriptions: HashMap::new(),
            shared_registries: std::sync::Arc::new(std::sync::Mutex::new(super::dmod_registries::SharedRegistryHub::new_with_builtin_registries())),
            shared_render: std::sync::Arc::new(std::sync::Mutex::new(super::dmod_render::RenderAssetHub::default())),
            shared_attachments: std::sync::Arc::new(std::sync::Mutex::new(super::dmod_data_net::AttachmentStore::default())),
            shared_transfers: std::sync::Arc::new(std::sync::Mutex::new(super::dmod_data_net::TransferTxManager::default())),
            shared_router: std::sync::Arc::new(std::sync::Mutex::new(super::dmod_data_net::PayloadRouter::default())),
            parity: super::dmod_parity::DmodParityState::default(),
            vfs_archives: HashMap::new(),
            vfs_next_handle: 1,
            entrypoint_providers: HashMap::new(),
            pending_entrypoint_invocations: Vec::new(),
            dmod_archive_path: None,
            pending_shader_pack_change: None,
            pending_shader_reload: false,
            active_shader_pack: String::new(),
        }
    }
}

pub struct DmodInstance {
    pub manifest: DmodManifest,
    pub entrypoints: std::collections::BTreeMap<String, Vec<String>>,
    pub store: Store<DmodHostState>,
    pub instance: Instance,
    pub active: bool,
    pub initialized: bool,
    pub trap_count: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DmodHandVisuals {
    pub hand_poses: [Option<[f32; 7]>; 2],
    pub arm_poses: [Option<[f32; 7]>; 2],
    pub item_poses: [Option<[f32; 7]>; 2],
    pub overrides: [i32; 2],
}

fn compose_hand_pose(acc: &mut Option<[f32; 7]>, next: [f32; 7]) {
    if !next.iter().all(|v| v.is_finite()) {
        return;
    }
    let scale = if next[6] > 0.0 { next[6] } else { 1.0 };
    let clean = [next[0], next[1], next[2], next[3], next[4], next[5], scale];
    match acc {
        Some(cur) => {
            cur[0] += clean[0];
            cur[1] += clean[1];
            cur[2] += clean[2];
            cur[3] += clean[3];
            cur[4] += clean[4];
            cur[5] += clean[5];
            cur[6] *= clean[6];
        }
        None => *acc = Some(clean),
    }
}

pub struct DmodManager {
    pub game_dir: PathBuf,
    pub shared_registries: std::sync::Arc<std::sync::Mutex<super::dmod_registries::SharedRegistryHub>>,
    pub shared_render: std::sync::Arc<std::sync::Mutex<super::dmod_render::RenderAssetHub>>,
    pub shared_attachments: std::sync::Arc<std::sync::Mutex<super::dmod_data_net::AttachmentStore>>,
    pub shared_transfers: std::sync::Arc<std::sync::Mutex<super::dmod_data_net::TransferTxManager>>,
    pub shared_router: std::sync::Arc<std::sync::Mutex<super::dmod_data_net::PayloadRouter>>,
    pub instances: Vec<DmodInstance>,
    pub disabled_ids: HashSet<String>,
    pub installed_manifests: Vec<DmodManifest>,
    pub tick_count: i32,
    pub cached_debug_lines: Vec<String>,
    pub load_errors: HashMap<String, String>,
    pub camera_yaw_offset: f32,
    pub camera_pitch_offset: f32,
    pub camera_roll_deg: f32,
    pub camera_pos_offset: [f32; 3],
    pub fov_scale: f32,
    pub fog_density: f32,
    pub fog_color: [f32; 4],
    pub sky_override: Option<[f32; 3]>,
    pub vignette: [f32; 4],
    pub fullbright_override: bool,
    pub gamma_override: Option<f32>,
    pub hand_visuals: DmodHandVisuals,
    pub last_container_hash: u64,
}

fn add_host_funcs(
    linker: &mut Linker<DmodHostState>,
    module_name: &str,
    variant_mask: u8,
) -> Result<(), wasmi::Error> {
    if (variant_mask & 1) == 0 {
        linker.func_wrap(
            module_name,
            "log",
            |caller: Caller<'_, DmodHostState>, ptr: i32, len: i32| {
                if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                    let mut buf = vec![0u8; (len.max(0) as usize).min(4096)];
                    if mem.read(&caller, ptr as usize, &mut buf).is_ok() {
                        if let Ok(msg) = std::str::from_utf8(&buf) {
                            log::info!("[dmod:{}] {}", caller.data().mod_id, msg);
                        }
                    }
                }
                Ok(())
            },
        )?;
    } else {
        linker.func_wrap(
            module_name,
            "log",
            |caller: Caller<'_, DmodHostState>, _level: i32, ptr: i32, len: i32| {
                if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                    let mut buf = vec![0u8; (len.max(0) as usize).min(4096)];
                    if mem.read(&caller, ptr as usize, &mut buf).is_ok() {
                        if let Ok(msg) = std::str::from_utf8(&buf) {
                            log::info!("[dmod:{}] {}", caller.data().mod_id, msg);
                        }
                    }
                }
                Ok(())
            },
        )?;
    }

    linker.func_wrap(
        module_name,
        "log_level",
        |caller: Caller<'_, DmodHostState>, _level: i32, ptr: i32, len: i32| {
            if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                let mut buf = vec![0u8; (len.max(0) as usize).min(4096)];
                if mem.read(&caller, ptr as usize, &mut buf).is_ok() {
                    if let Ok(msg) = std::str::from_utf8(&buf) {
                        log::info!("[dmod:{}] {}", caller.data().mod_id, msg);
                    }
                }
            }
            Ok(())
        },
    )?;

    linker.func_wrap(module_name, "get_api_version", |_caller: Caller<'_, DmodHostState>| -> i32 {
        diamond_dmod_core::CURRENT_API_VERSION_CODE as i32
    })?;

    linker.func_wrap(module_name, "get_fps", |caller: Caller<'_, DmodHostState>| -> i32 {
        caller.data().fps
    })?;

    linker.func_wrap(module_name, "get_frame_time_ms", |caller: Caller<'_, DmodHostState>| -> f32 {
        let fps = caller.data().fps.max(1) as f32;
        1000.0 / fps
    })?;

    linker.func_wrap(module_name, "get_time_ms", |_caller: Caller<'_, DmodHostState>| -> i64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_millis() as i64)
    })?;

    linker.func_wrap(
        module_name,
        "get_window_size",
        |mut caller: Caller<'_, DmodHostState>, out_w: i32, out_h: i32| {
            let w = caller.data().window_width;
            let h = caller.data().window_height;
            if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                let _ = mem.write(&mut caller, out_w as usize, &w.to_le_bytes());
                let _ = mem.write(&mut caller, out_h as usize, &h.to_le_bytes());
            }
            Ok(())
        },
    )?;

    linker.func_wrap(module_name, "is_in_world", |caller: Caller<'_, DmodHostState>| -> i32 {
        if caller.data().in_world { 1 } else { 0 }
    })?;

    linker.func_wrap(module_name, "get_screen_id", |caller: Caller<'_, DmodHostState>| -> i32 {
        caller.data().screen_id
    })?;

    linker.func_wrap(module_name, "get_world_time", |caller: Caller<'_, DmodHostState>| -> i64 {
        caller.data().world_time
    })?;

    linker.func_wrap(module_name, "get_player_flags", |caller: Caller<'_, DmodHostState>| -> i32 {
        caller.data().player_flags
    })?;

    linker.func_wrap(
        module_name,
        "get_player_health",
        |mut caller: Caller<'_, DmodHostState>, out_hp: i32, out_max: i32| {
            let hp = caller.data().player_hp;
            let max_hp = caller.data().player_max_hp;
            if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                let _ = mem.write(&mut caller, out_hp as usize, &hp.to_le_bytes());
                let _ = mem.write(&mut caller, out_max as usize, &max_hp.to_le_bytes());
            }
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_player_pos",
        |mut caller: Caller<'_, DmodHostState>, out_xyz: i32| {
            let pos = caller.data().player_pos;
            if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                let mut bytes = [0u8; 24];
                bytes[0..8].copy_from_slice(&pos[0].to_le_bytes());
                bytes[8..16].copy_from_slice(&pos[1].to_le_bytes());
                bytes[16..24].copy_from_slice(&pos[2].to_le_bytes());
                let _ = mem.write(&mut caller, out_xyz as usize, &bytes);
            }
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_player_vel",
        |mut caller: Caller<'_, DmodHostState>, out_xyz: i32| {
            let vel = caller.data().player_vel;
            if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                let mut bytes = [0u8; 24];
                bytes[0..8].copy_from_slice(&vel[0].to_le_bytes());
                bytes[8..16].copy_from_slice(&vel[1].to_le_bytes());
                bytes[16..24].copy_from_slice(&vel[2].to_le_bytes());
                let _ = mem.write(&mut caller, out_xyz as usize, &bytes);
            }
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_player_rot",
        |mut caller: Caller<'_, DmodHostState>, out_rot: i32| {
            let rot = caller.data().player_rot;
            if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                let mut bytes = [0u8; 8];
                bytes[0..4].copy_from_slice(&rot[0].to_le_bytes());
                bytes[4..8].copy_from_slice(&rot[1].to_le_bytes());
                let _ = mem.write(&mut caller, out_rot as usize, &bytes);
            }
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_mouse_delta",
        |mut caller: Caller<'_, DmodHostState>, out_xy: i32| {
            let d = caller.data().mouse_delta;
            if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                let mut bytes = [0u8; 8];
                bytes[0..4].copy_from_slice(&d[0].to_le_bytes());
                bytes[4..8].copy_from_slice(&d[1].to_le_bytes());
                let _ = mem.write(&mut caller, out_xy as usize, &bytes);
            }
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "is_key_down",
        |caller: Caller<'_, DmodHostState>, key: i32| -> i32 {
            if caller.data().keys_held.contains(&key) { 1 } else { 0 }
        },
    )?;

    if (variant_mask & 8) == 0 {
        linker.func_wrap(
            module_name,
            "set_camera_pose",
            |mut caller: Caller<'_, DmodHostState>, yaw: f32, pitch: f32, roll: f32| {
                caller.data_mut().camera_yaw_offset = yaw;
                caller.data_mut().camera_pitch_offset = pitch;
                caller.data_mut().camera_roll_deg = roll;
                Ok(())
            },
        )?;
    } else {
        linker.func_wrap(
            module_name,
            "set_camera_pose",
            |mut caller: Caller<'_, DmodHostState>,
             dx: f32,
             dy: f32,
             dz: f32,
             yaw: f32,
             pitch: f32,
             roll: f32| {
                caller.data_mut().camera_pos_offset = [dx, dy, dz];
                caller.data_mut().camera_yaw_offset = yaw;
                caller.data_mut().camera_pitch_offset = pitch;
                caller.data_mut().camera_roll_deg = roll;
                Ok(())
            },
        )?;
    }

    linker.func_wrap(
        module_name,
        "set_camera_pose_full",
        |mut caller: Caller<'_, DmodHostState>,
         dx: f32,
         dy: f32,
         dz: f32,
         yaw: f32,
         pitch: f32,
         roll: f32| {
            caller.data_mut().camera_pos_offset = [dx, dy, dz];
            caller.data_mut().camera_yaw_offset = yaw;
            caller.data_mut().camera_pitch_offset = pitch;
            caller.data_mut().camera_roll_deg = roll;
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "add_camera_shake",
        |mut caller: Caller<'_, DmodHostState>, pitch: f32, yaw: f32, roll: f32| {
            caller.data_mut().camera_pitch_offset += pitch;
            caller.data_mut().camera_yaw_offset += yaw;
            caller.data_mut().camera_roll_deg += roll;
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "set_fov_scale",
        |mut caller: Caller<'_, DmodHostState>, scale: f32| {
            caller.data_mut().fov_scale = scale.clamp(0.1, 3.0);
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "hud_rect",
        |mut caller: Caller<'_, DmodHostState>, x: f32, y: f32, w: f32, h: f32, argb: i32| {
            if caller.data().hud_rects.len() < 4096 {
                caller.data_mut().hud_rects.push(DmodHudRect {
                    x,
                    y,
                    w,
                    h,
                    argb: argb as u32,
                });
            }
            Ok(())
        },
    )?;

    if (variant_mask & 2) == 0 {
        linker.func_wrap(
            module_name,
            "hud_text",
            |mut caller: Caller<'_, DmodHostState>,
             x: f32,
             y: f32,
             ptr: i32,
             len: i32,
             argb: i32,
             scale: f32| {
                if ptr < 0 || len <= 0 {
                    return Ok(());
                }
                if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                    let mut buf = vec![0u8; (len as usize).min(1024)];
                    if mem.read(&caller, ptr as usize, &mut buf).is_ok() {
                        if let Ok(text) = std::str::from_utf8(&buf) {
                            if caller.data().hud_texts.len() < 512 {
                                caller.data_mut().hud_texts.push(DmodHudText {
                                    x,
                                    y,
                                    text: text.to_string(),
                                    argb: argb as u32,
                                    scale: if scale <= 0.0 { 1.0 } else { scale },
                                });
                            }
                        }
                    }
                }
                Ok(())
            },
        )?;
    } else {
        linker.func_wrap(
            module_name,
            "hud_text",
            |mut caller: Caller<'_, DmodHostState>,
             x: f32,
             y: f32,
             ptr: i32,
             len: i32,
             argb: i32,
             _shadow: i32| {
                if ptr < 0 || len <= 0 {
                    return Ok(());
                }
                if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                    let mut buf = vec![0u8; (len as usize).min(1024)];
                    if mem.read(&caller, ptr as usize, &mut buf).is_ok() {
                        if let Ok(text) = std::str::from_utf8(&buf) {
                            if caller.data().hud_texts.len() < 512 {
                                caller.data_mut().hud_texts.push(DmodHudText {
                                    x,
                                    y,
                                    text: text.to_string(),
                                    argb: argb as u32,
                                    scale: 1.0,
                                });
                            }
                        }
                    }
                }
                Ok(())
            },
        )?;
    }

    linker.func_wrap(
        module_name,
        "hud_text_scaled",
        |mut caller: Caller<'_, DmodHostState>,
         x: f32,
         y: f32,
         ptr: i32,
         len: i32,
         argb: i32,
         scale: f32,
         _shadow: i32| {
            if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                let mut buf = vec![0u8; (len.max(0) as usize).min(1024)];
                if mem.read(&caller, ptr as usize, &mut buf).is_ok() {
                    if let Ok(text) = std::str::from_utf8(&buf) {
                        let text = text.to_string();
                        caller.data_mut().hud_texts.push(DmodHudText {
                            x,
                            y,
                            text,
                            argb: argb as u32,
                            scale: if scale <= 0.0 { 1.0 } else { scale },
                        });
                    }
                }
            }
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "chat_local",
        |mut caller: Caller<'_, DmodHostState>, ptr: i32, len: i32| {
            if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                let mut buf = vec![0u8; (len.max(0) as usize).min(1024)];
                if mem.read(&caller, ptr as usize, &mut buf).is_ok() {
                    if let Ok(msg) = std::str::from_utf8(&buf) {
                        caller.data_mut().chat_messages.push(msg.to_string());
                    }
                }
            }
            Ok(())
        },
    )?;

    if (variant_mask & 4) == 0 {
        linker.func_wrap(
            module_name,
            "register_setting_button",
            |mut caller: Caller<'_, DmodHostState>,
             id_ptr: i32,
             id_len: i32,
             label_ptr: i32,
             label_len: i32|
             -> i32 {
                let mut key = String::new();
                let mut label = String::new();
                if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                    let mut k_buf = vec![0u8; (id_len.max(0) as usize).min(128)];
                    if mem.read(&caller, id_ptr as usize, &mut k_buf).is_ok() {
                        if let Ok(k) = std::str::from_utf8(&k_buf) {
                            key = k.to_string();
                        }
                    }
                    let mut l_buf = vec![0u8; (label_len.max(0) as usize).min(128)];
                    if mem.read(&caller, label_ptr as usize, &mut l_buf).is_ok() {
                        if let Ok(l) = std::str::from_utf8(&l_buf) {
                            label = l.to_string();
                        }
                    }
                }
                let mod_id = caller.data().mod_id.clone();
                let btn_id = caller.data().next_button_id;
                caller.data_mut().next_button_id += 1;
                let up = label.to_uppercase();
                let def_str = if up.contains(": ON") || up.contains(": ENABLED") {
                    String::from("true")
                } else if up.contains(": OFF") || up.contains(": DISABLED") {
                    String::from("false")
                } else {
                    String::new()
                };
                let field_key = if key.is_empty() {
                    format!("setting_{btn_id}")
                } else {
                    key.clone()
                };
                caller.data_mut().setting_buttons.push(DmodSettingButton {
                    id: btn_id,
                    mod_id,
                    key,
                    label: label.clone(),
                });
                super::dmod_parity::record_runtime_setting_field(
                    caller.data_mut(),
                    super::dmod_parity::ParitySettingField {
                        id: btn_id,
                        key: field_key,
                        label,
                        field_type: String::from("button"),
                        default: def_str,
                        min: None,
                        max: None,
                        step: None,
                        options: None,
                    },
                );
                btn_id
            },
        )?;
    } else {
        linker.func_wrap(
            module_name,
            "register_setting_button",
            |mut caller: Caller<'_, DmodHostState>, label_ptr: i32, label_len: i32| -> i32 {
                let mut label = String::new();
                if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                    let mut l_buf = vec![0u8; (label_len.max(0) as usize).min(128)];
                    if mem.read(&caller, label_ptr as usize, &mut l_buf).is_ok() {
                        if let Ok(l) = std::str::from_utf8(&l_buf) {
                            label = l.to_string();
                        }
                    }
                }
                let mod_id = caller.data().mod_id.clone();
                let btn_id = caller.data().next_button_id;
                caller.data_mut().next_button_id += 1;
                let up = label.to_uppercase();
                let def_str = if up.contains(": ON") || up.contains(": ENABLED") {
                    String::from("true")
                } else if up.contains(": OFF") || up.contains(": DISABLED") {
                    String::from("false")
                } else {
                    String::new()
                };
                let key = format!("btn_{btn_id}");
                caller.data_mut().setting_buttons.push(DmodSettingButton {
                    id: btn_id,
                    mod_id,
                    key: key.clone(),
                    label: label.clone(),
                });
                super::dmod_parity::record_runtime_setting_field(
                    caller.data_mut(),
                    super::dmod_parity::ParitySettingField {
                        id: btn_id,
                        key,
                        label,
                        field_type: String::from("button"),
                        default: def_str,
                        min: None,
                        max: None,
                        step: None,
                        options: None,
                    },
                );
                btn_id
            },
        )?;
    }

    linker.func_wrap(
        module_name,
        "update_setting_button",
        |mut caller: Caller<'_, DmodHostState>, btn_id: i32, label_ptr: i32, label_len: i32| {
            let mut label = String::new();
            if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                let mut l_buf = vec![0u8; (label_len.max(0) as usize).min(128)];
                if mem.read(&caller, label_ptr as usize, &mut l_buf).is_ok() {
                    if let Ok(l) = std::str::from_utf8(&l_buf) {
                        label = l.to_string();
                    }
                }
            }
            if let Some(btn) = caller
                .data_mut()
                .setting_buttons
                .iter_mut()
                .find(|b| b.id == btn_id)
            {
                btn.label = label;
            }
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "set_motion_blur",
        |mut caller: Caller<'_, DmodHostState>, enabled: i32, strength: f32| {
            caller.data_mut().motion_blur_enabled = enabled != 0;
            caller.data_mut().motion_blur_strength = strength.clamp(0.0, 1.0);
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "set_fog_density",
        |mut caller: Caller<'_, DmodHostState>, density: f32| {
            caller.data_mut().fog_density = density.max(0.0);
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "set_fog_color",
        |mut caller: Caller<'_, DmodHostState>, r: f32, g: f32, b: f32, a: f32| {
            caller.data_mut().fog_color = [r, g, b, a];
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "set_sky_color",
        |mut caller: Caller<'_, DmodHostState>, r: f32, g: f32, b: f32| {
            caller.data_mut().sky_override = Some([r, g, b]);
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "reset_sky_color",
        |mut caller: Caller<'_, DmodHostState>| {
            caller.data_mut().sky_override = None;
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "clear_sky_color",
        |mut caller: Caller<'_, DmodHostState>| {
            caller.data_mut().sky_override = None;
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "set_vignette",
        |mut caller: Caller<'_, DmodHostState>, r: f32, g: f32, b: f32, strength: f32| {
            caller.data_mut().vignette = [r, g, b, strength.clamp(0.0, 1.0)];
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "set_vignette_intensity",
        |mut caller: Caller<'_, DmodHostState>, strength: f32| {
            caller.data_mut().vignette[3] = strength.clamp(0.0, 1.0);
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "set_gamma",
        |mut caller: Caller<'_, DmodHostState>, gamma: f32| {
            caller.data_mut().gamma = gamma.clamp(0.1, 10.0);
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "set_saturation",
        |mut caller: Caller<'_, DmodHostState>, saturation: f32| {
            caller.data_mut().saturation = saturation.clamp(0.0, 3.0);
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "set_grayscale",
        |mut caller: Caller<'_, DmodHostState>, enabled: i32| {
            caller.data_mut().grayscale = enabled != 0;
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "set_fullbright",
        |mut caller: Caller<'_, DmodHostState>, enabled: i32| {
            caller.data_mut().fullbright = enabled != 0;
            Ok(())
        },
    )?;



    linker.func_wrap(
        module_name,
        "set_dynamic_shadows",
        |_caller: Caller<'_, DmodHostState>, enabled: i32| {
            horizon_client_render::gfx::set_dynamic_shadows(enabled != 0);
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "set_vhs_fisheye",
        |_caller: Caller<'_, DmodHostState>, enabled: i32, strength: f32| {
            horizon_client_render::gfx::set_vhs_fisheye(enabled != 0);
            horizon_client_render::gfx::set_vhs_fisheye_strength(strength);
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "set_post_affect_ui",
        |_caller: Caller<'_, DmodHostState>, enabled: i32| {
            horizon_client_render::gfx::set_post_affect_ui(enabled != 0);
            Ok(())
        },
    )?;
    let _ = linker.func_wrap(
        module_name,
        "register_post_shader",
        |mut caller: Caller<'_, DmodHostState>, wgsl_ptr: i32, wgsl_len: i32| -> i32 {
            let Some(src) = read_guest_str(&mut caller, wgsl_ptr, wgsl_len) else {
                return 0;
            };
            if src.is_empty() || src.len() > 65536 {
                return 0;
            }
            horizon_client_render::gfx::register_custom_post_shader(src) as i32
        },
    );
    let _ = linker.func_wrap(
        module_name,
        "set_post_shader_enabled",
        |_caller: Caller<'_, DmodHostState>, enabled: i32, affect_ui: i32| {
            horizon_client_render::gfx::set_custom_post_enabled(enabled != 0, affect_ui != 0);
        },
    );
    let _ = linker.func_wrap(
        module_name,
        "set_post_shader_param",
        |_caller: Caller<'_, DmodHostState>, index: i32, value: f32| {
            if (0..8).contains(&index) {
                horizon_client_render::gfx::set_custom_post_param(index as usize, value);
            }
        },
    );
    let _ = linker.func_wrap(
        module_name,
        "set_post_shader_strength",
        |_caller: Caller<'_, DmodHostState>, strength: f32| {
            horizon_client_render::gfx::set_custom_post_strength(strength);
        },
    );
    let _ = linker.func_wrap(
        module_name,
        "clear_post_shader",
        |_caller: Caller<'_, DmodHostState>| {
            horizon_client_render::gfx::clear_custom_post_shader();
        },
    );
    let _ = linker.func_wrap(
        module_name,
        "show_actionbar",
        |mut caller: Caller<'_, DmodHostState>, ptr: i32, len: i32| {
            if let Some(msg) = read_guest_str(&mut caller, ptr, len) {
                if !msg.is_empty() {
                    caller.data_mut().chat_messages.push(msg);
                }
            }
        },
    );

    linker.func_wrap(
        module_name,
        "set_resolution_scale",
        |_caller: Caller<'_, DmodHostState>, scale_percent: i32| {
            crate::entry::set_android_resolution_scale(scale_percent.clamp(25, 200) as u32);
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "set_culling_flags",
        |mut caller: Caller<'_, DmodHostState>, flags: i32| {
            caller.data_mut().culling_flags = flags;
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "set_fps_limit",
        |mut caller: Caller<'_, DmodHostState>, max_fps: i32| {
            caller.data_mut().fps_limit = max_fps;
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_camera_pos",
        |mut caller: Caller<'_, DmodHostState>, out_xyz: i32| {
            let pos = caller.data().player_pos;
            if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                let mut bytes = [0u8; 24];
                bytes[0..8].copy_from_slice(&pos[0].to_le_bytes());
                bytes[8..16].copy_from_slice(&pos[1].to_le_bytes());
                bytes[16..24].copy_from_slice(&pos[2].to_le_bytes());
                let _ = mem.write(&mut caller, out_xyz as usize, &bytes);
            }
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_camera_rot",
        |mut caller: Caller<'_, DmodHostState>, out_rot: i32| {
            let rot = caller.data().player_rot;
            if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                let mut bytes = [0u8; 8];
                bytes[0..4].copy_from_slice(&rot[0].to_le_bytes());
                bytes[4..8].copy_from_slice(&rot[1].to_le_bytes());
                let _ = mem.write(&mut caller, out_rot as usize, &bytes);
            }
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "set_camera_pos_offset",
        |mut caller: Caller<'_, DmodHostState>, x: f32, y: f32, z: f32| {
            caller.data_mut().camera_pos_offset = [x, y, z];
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_player_hunger",
        |caller: Caller<'_, DmodHostState>| -> i32 { caller.data().player_hunger },
    )?;

    linker.func_wrap(
        module_name,
        "get_player_air",
        |caller: Caller<'_, DmodHostState>| -> i32 { caller.data().player_air },
    )?;

    linker.func_wrap(
        module_name,
        "get_player_gamemode",
        |caller: Caller<'_, DmodHostState>| -> i32 { caller.data().player_gamemode },
    )?;

    linker.func_wrap(
        module_name,
        "get_selected_slot",
        |caller: Caller<'_, DmodHostState>| -> i32 { caller.data().selected_slot },
    )?;

    linker.func_wrap(
        module_name,
        "set_selected_slot",
        |mut caller: Caller<'_, DmodHostState>, slot: i32| {
            let clamped = slot.clamp(0, 8);
            caller.data_mut().selected_slot = clamped;
            caller.data_mut().pending_hotbar_slot = Some(clamped);
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_dimension",
        |caller: Caller<'_, DmodHostState>| -> i32 { caller.data().dimension },
    )?;

    linker.func_wrap(
        module_name,
        "get_light_level",
        |caller: Caller<'_, DmodHostState>, _x: i32, _y: i32, _z: i32| -> i32 {
            caller.data().light_level
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_block_id",
        |caller: Caller<'_, DmodHostState>, x: i32, y: i32, z: i32| -> i32 {
            let tb = caller.data().targeted_block;
            if tb[0] != 0 && tb[1] == x && tb[2] == y && tb[3] == z {
                tb[4]
            } else {
                0
            }
        },
    )?;

    linker.func_wrap(
        module_name,
        "is_sneaking",
        |caller: Caller<'_, DmodHostState>| -> i32 {
            if (caller.data().player_flags & 4) != 0 { 1 } else { 0 }
        },
    )?;

    linker.func_wrap(
        module_name,
        "is_sprinting",
        |caller: Caller<'_, DmodHostState>| -> i32 {
            if (caller.data().player_flags & 2) != 0 { 1 } else { 0 }
        },
    )?;

    linker.func_wrap(
        module_name,
        "is_swimming",
        |caller: Caller<'_, DmodHostState>| -> i32 {
            if (caller.data().player_flags & 8) != 0 { 1 } else { 0 }
        },
    )?;

    linker.func_wrap(
        module_name,
        "is_gliding",
        |caller: Caller<'_, DmodHostState>| -> i32 {
            if (caller.data().player_flags & 16) != 0 { 1 } else { 0 }
        },
    )?;

    linker.func_wrap(
        module_name,
        "is_burning",
        |caller: Caller<'_, DmodHostState>| -> i32 {
            if (caller.data().player_flags & 32) != 0 { 1 } else { 0 }
        },
    )?;

    linker.func_wrap(
        module_name,
        "register_event_listener",
        |mut caller: Caller<'_, DmodHostState>, event_mask: i32| {
            caller.data_mut().subscribed_events |= event_mask as u32;
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "register_custom_block",
        |mut caller: Caller<'_, DmodHostState>, id_ptr: i32, id_len: i32, hardness: f32, light_emission: i32| -> i32 {
            let Some(id) = read_guest_str(&mut caller, id_ptr, id_len) else {
                return -1;
            };
            if id.is_empty() {
                return -1;
            }
            let d = caller.data_mut();
            if let Some(pos) = d.custom_blocks.iter().position(|(k, _, _)| k == &id) {
                d.custom_blocks[pos] = (id, hardness.max(0.0), light_emission.clamp(0, 15));
                return (pos as i32) + 10000;
            }
            let next_id = (d.custom_blocks.len() as i32) + 10000;
            d.custom_blocks.push((id, hardness.max(0.0), light_emission.clamp(0, 15)));
            next_id
        },
    )?;

    linker.func_wrap(
        module_name,
        "register_custom_item",
        |mut caller: Caller<'_, DmodHostState>, id_ptr: i32, id_len: i32, max_stack: i32| -> i32 {
            let Some(id) = read_guest_str(&mut caller, id_ptr, id_len) else {
                return -1;
            };
            if id.is_empty() {
                return -1;
            }
            let stack = max_stack.clamp(1, 99);
            let d = caller.data_mut();
            if let Some(pos) = d.custom_items.iter().position(|(k, _)| k == &id) {
                d.custom_items[pos] = (id, stack);
                return (pos as i32) + 20000;
            }
            let next_id = (d.custom_items.len() as i32) + 20000;
            d.custom_items.push((id, stack));
            next_id
        },
    )?;

    linker.func_wrap(
        module_name,
        "send_custom_payload",
        |mut caller: Caller<'_, DmodHostState>, ch_ptr: i32, ch_len: i32, data_ptr: i32, data_len: i32| -> i32 {
            if ch_ptr < 0 || ch_len <= 0 || data_ptr < 0 || data_len < 0 {
                return 0;
            }
            if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                let mut ch_buf = vec![0u8; (ch_len as usize).min(128)];
                let mut payload = vec![0u8; (data_len as usize).min(32768)];
                if mem.read(&caller, ch_ptr as usize, &mut ch_buf).is_ok()
                    && mem.read(&caller, data_ptr as usize, &mut payload).is_ok()
                {
                    if let Ok(ch) = std::str::from_utf8(&ch_buf) {
                        if caller.data().pending_payloads.len() < 64 {
                            caller.data_mut().pending_payloads.push((ch.to_string(), payload));
                            return 1;
                        }
                    }
                }
            }
            0
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_loaded_mod_count",
        |caller: Caller<'_, DmodHostState>| -> i32 {
            caller.data().loaded_mod_ids.len() as i32
        },
    )?;

    linker.func_wrap(
        module_name,
        "is_mod_loaded",
        |caller: Caller<'_, DmodHostState>, id_ptr: i32, id_len: i32| -> i32 {
            if id_ptr < 0 || id_len <= 0 {
                return 0;
            }
            if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                let mut buf = vec![0u8; (id_len as usize).min(128)];
                if mem.read(&caller, id_ptr as usize, &mut buf).is_ok() {
                    if let Ok(id_str) = std::str::from_utf8(&buf) {
                        return i32::from(caller.data().loaded_mod_ids.contains(id_str.trim()));
                    }
                }
            }
            0
        },
    )?;

    linker.func_wrap(
        module_name,
        "is_mouse_button_down",
        |caller: Caller<'_, DmodHostState>, btn: i32| -> i32 {
            if caller.data().mouse_buttons_held.contains(&btn) { 1 } else { 0 }
        },
    )?;

    linker.func_wrap(
        module_name,
        "hud_line",
        |mut caller: Caller<'_, DmodHostState>,
         x1: f32,
         y1: f32,
         x2: f32,
         y2: f32,
         width: f32,
         argb: i32| {
            let dx = x2 - x1;
            let dy = y2 - y1;
            let thickness = width.max(1.0);
            let dist = (dx * dx + dy * dy).sqrt();
            let steps = (dist / (thickness * 0.75).max(1.0)).ceil().clamp(1.0, 256.0) as i32;
            let rects = &mut caller.data_mut().hud_rects;
            for s in 0..=steps {
                let t = if steps == 0 { 0.0 } else { s as f32 / steps as f32 };
                rects.push(DmodHudRect {
                    x: x1 + dx * t - thickness * 0.5,
                    y: y1 + dy * t - thickness * 0.5,
                    w: thickness,
                    h: thickness,
                    argb: argb as u32,
                });
            }
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "hud_circle",
        |mut caller: Caller<'_, DmodHostState>, cx: f32, cy: f32, radius: f32, argb: i32| {
            let r = radius.clamp(0.5, 256.0);
            let bands = (r.ceil() as i32).clamp(1, 64);
            let rects = &mut caller.data_mut().hud_rects;
            for i in -bands..bands {
                let y0 = i as f32;
                let mid = (y0 + 0.5).abs();
                if mid < r {
                    let half_w = (r * r - mid * mid).sqrt();
                    rects.push(DmodHudRect {
                        x: cx - half_w,
                        y: cy + y0,
                        w: half_w * 2.0,
                        h: 1.0,
                        argb: argb as u32,
                    });
                }
            }
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "hud_texture",
        |mut caller: Caller<'_, DmodHostState>,
         ptr: i32,
         len: i32,
         x: f32,
         y: f32,
         w: f32,
         h: f32,
         u1: f32,
         v1: f32,
         u2: f32,
         v2: f32| {
            if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                let mut buf = vec![0u8; (len.max(0) as usize).min(256)];
                if mem.read(&caller, ptr as usize, &mut buf).is_ok() {
                    let name = String::from_utf8_lossy(&buf).into_owned();
                    caller.data_mut().hud_sprites.push(DmodHudSprite {
                        name, x, y, w, h, u1, v1, u2, v2, argb: u32::MAX,
                    });
                }
            }
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "hud_sprite",
        |mut caller: Caller<'_, DmodHostState>,
         ptr: i32,
         len: i32,
         x: f32,
         y: f32,
         w: f32,
         h: f32,
         u1: f32,
         v1: f32,
         u2: f32,
         v2: f32,
         argb: i32| {
            if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                let mut buf = vec![0u8; (len.max(0) as usize).min(256)];
                if mem.read(&caller, ptr as usize, &mut buf).is_ok() {
                    let name = String::from_utf8_lossy(&buf).into_owned();
                    caller.data_mut().hud_sprites.push(DmodHudSprite {
                        name, x, y, w, h, u1, v1, u2, v2, argb: argb as u32,
                    });
                }
            }
            Ok(())
        },
    )?;

    linker.func_wrap(module_name, "get_player_saturation", |caller: Caller<'_, DmodHostState>| -> f32 {
        caller.data().player_saturation
    })?;
    linker.func_wrap(module_name, "get_player_exhaustion", |caller: Caller<'_, DmodHostState>| -> f32 {
        caller.data().player_exhaustion
    })?;
    linker.func_wrap(module_name, "get_player_absorption", |caller: Caller<'_, DmodHostState>| -> f32 {
        caller.data().player_absorption
    })?;
    linker.func_wrap(module_name, "get_tick_count", |caller: Caller<'_, DmodHostState>| -> i64 {
        caller.data().tick_count
    })?;
    linker.func_wrap(module_name, "is_hardcore", |caller: Caller<'_, DmodHostState>| -> i32 {
        i32::from(caller.data().is_hardcore)
    })?;
    linker.func_wrap(module_name, "get_player_status_mask", |caller: Caller<'_, DmodHostState>| -> i32 {
        caller.data().player_status_mask
    })?;
    linker.func_wrap(module_name, "get_player_armor", |caller: Caller<'_, DmodHostState>| -> i32 {
        caller.data().player_armor
    })?;
    linker.func_wrap(module_name, "is_mounted_with_health", |caller: Caller<'_, DmodHostState>| -> i32 {
        i32::from(caller.data().mounted_with_health)
    })?;
    linker.func_wrap(module_name, "get_difficulty", |caller: Caller<'_, DmodHostState>| -> i32 {
        caller.data().difficulty
    })?;
    linker.func_wrap(module_name, "get_gui_ticks", |caller: Caller<'_, DmodHostState>| -> i32 {
        caller.data().gui_ticks
    })?;
    linker.func_wrap(module_name, "is_raining", |caller: Caller<'_, DmodHostState>| -> i32 {
        i32::from(caller.data().is_raining)
    })?;
    linker.func_wrap(module_name, "is_thundering", |caller: Caller<'_, DmodHostState>| -> i32 {
        i32::from(caller.data().is_thundering)
    })?;
    linker.func_wrap(module_name, "get_server_address", |mut caller: Caller<'_, DmodHostState>, out_ptr: i32, max_len: i32| -> i32 {
        let addr = caller.data().server_address.clone();
        if addr.is_empty() || out_ptr <= 0 || max_len <= 0 { return 0; }
        let bytes = addr.as_bytes();
        let n = bytes.len().min(max_len as usize);
        if let Some(wasmi::Extern::Memory(mem)) = caller.get_export("memory") {
            if mem.write(&mut caller, out_ptr as usize, &bytes[..n]).is_ok() {
                return n as i32;
            }
        }
        0
    })?;
    linker.func_wrap(module_name, "register_client_command", |mut caller: Caller<'_, DmodHostState>, ptr: i32, len: i32| -> i32 {
        if let Some(name) = read_guest_str(&mut caller, ptr, len) {
            let clean = name.trim().trim_start_matches('/').to_ascii_lowercase();
            if !clean.is_empty() {
                let cmds = &mut caller.data_mut().client_commands;
                if !cmds.contains(&clean) { cmds.push(clean); }
                return 1;
            }
        }
        0
    })?;
    linker.func_wrap(module_name, "register_keybind", |mut caller: Caller<'_, DmodHostState>, id_p: i32, id_l: i32, lbl_p: i32, lbl_l: i32, cat_p: i32, cat_l: i32, key_code: i32| -> i32 {
        let id = read_guest_str(&mut caller, id_p, id_l).unwrap_or_default();
        let lbl = read_guest_str(&mut caller, lbl_p, lbl_l).unwrap_or_default();
        let cat = read_guest_str(&mut caller, cat_p, cat_l).unwrap_or_else(|| "key.categories.misc".to_string());
        if id.is_empty() { return 0; }
        let kbs = &mut caller.data_mut().keybinds;
        if let Some(existing) = kbs.iter_mut().find(|k| k.0 == id) {
            existing.1 = lbl; existing.2 = cat; existing.3 = key_code;
        } else {
            kbs.push((id, lbl, cat, key_code));
        }
        1
    })?;
    linker.func_wrap(module_name, "tooltip_add_line", |mut caller: Caller<'_, DmodHostState>, ptr: i32, len: i32, argb: i32| {
        if let Some(text) = read_guest_str(&mut caller, ptr, len) {
            if !text.is_empty() {
                caller.data_mut().tooltip_extra_lines.push((text, argb as u32));
            }
        }
    })?;
    linker.func_wrap(module_name, "attachment_get", |mut caller: Caller<'_, DmodHostState>, k_p: i32, k_l: i32, out_p: i32, max_l: i32| -> i32 {
        let Some(key) = read_guest_str(&mut caller, k_p, k_l) else { return -1; };
        let val = caller.data().attachments.get(&key).cloned();
        let Some(v) = val else { return -1; };
        let bytes = v.as_bytes();
        let n = bytes.len().min(max_l.max(0) as usize);
        if n > 0 && out_p > 0 {
            if let Some(wasmi::Extern::Memory(mem)) = caller.get_export("memory") {
                if mem.write(&mut caller, out_p as usize, &bytes[..n]).is_ok() {
                    return n as i32;
                }
            }
        }
        0
    })?;
    linker.func_wrap(module_name, "attachment_set", |mut caller: Caller<'_, DmodHostState>, k_p: i32, k_l: i32, v_p: i32, v_l: i32| {
        let Some(key) = read_guest_str(&mut caller, k_p, k_l) else { return; };
        let val = read_guest_str(&mut caller, v_p, v_l).unwrap_or_default();
        let data = caller.data_mut();
        data.attachments.insert(key, val);
        if let Some(ref path) = data.attachments_file {
            if let Some(parent) = path.parent() { let _ = std::fs::create_dir_all(parent); }
            if let Ok(json) = serde_json::to_string_pretty(&data.attachments) {
                let _ = std::fs::write(path, json);
            }
        }
    })?;
    linker.func_wrap(module_name, "register_data_pack_json", |mut caller: Caller<'_, DmodHostState>, p_ptr: i32, p_len: i32, j_ptr: i32, j_len: i32| -> i32 {
        let Some(path) = read_guest_str(&mut caller, p_ptr, p_len) else { return 0; };
        let Some(json) = read_guest_str(&mut caller, j_ptr, j_len) else { return 0; };
        if path.is_empty() || json.is_empty() { return 0; }
        let files = &mut caller.data_mut().data_pack_files;
        if let Some(existing) = files.iter_mut().find(|(p, _)| p == &path) {
            existing.1 = json.into_bytes();
        } else {
            files.push((path, json.into_bytes()));
        }
        1
    })?;
    linker.func_wrap(module_name, "get_api_capabilities_mask", |_caller: Caller<'_, DmodHostState>| -> i64 {
        0x0001_FFFF_FFFF_FFFF_i64
    })?;
    linker.func_wrap(module_name, "get_slot_durability", |caller: Caller<'_, DmodHostState>, slot: i32| -> i32 {
        caller.data().slot_components
            .get(&(slot, "minecraft:damage".to_string()))
            .and_then(|v| v.parse::<i32>().ok())
            .unwrap_or(0)
    })?;
    linker.func_wrap(module_name, "get_slot_max_durability", |caller: Caller<'_, DmodHostState>, slot: i32| -> i32 {
        caller.data().slot_components
            .get(&(slot, "minecraft:max_damage".to_string()))
            .and_then(|v| v.parse::<i32>().ok())
            .unwrap_or(0)
    })?;
    linker.func_wrap(module_name, "get_slot_enchantment_count", |caller: Caller<'_, DmodHostState>, slot: i32| -> i32 {
        caller.data().slot_components
            .get(&(slot, "minecraft:enchantments".to_string()))
            .map(|raw| raw.matches(':').count() as i32)
            .unwrap_or(0)
    })?;
    linker.func_wrap(module_name, "get_slot_component_json", |mut caller: Caller<'_, DmodHostState>, slot: i32, k_ptr: i32, k_len: i32, o_ptr: i32, o_cap: i32| -> i32 {
        let Some(key) = read_guest_str(&mut caller, k_ptr, k_len) else { return 0; };
        let val = caller.data().slot_components.get(&(slot, key)).cloned().unwrap_or_default();
        if val.is_empty() { return 0; }
        write_guest_bytes(&mut caller, o_ptr, o_cap, val.as_bytes())
    })?;
    linker.func_wrap(module_name, "set_slot_component_json", |mut caller: Caller<'_, DmodHostState>, slot: i32, k_ptr: i32, k_len: i32, v_ptr: i32, v_len: i32| -> i32 {
        let Some(key) = read_guest_str(&mut caller, k_ptr, k_len) else { return 0; };
        let Some(val) = read_guest_str(&mut caller, v_ptr, v_len) else { return 0; };
        if key.is_empty() { return 0; }
        caller.data_mut().slot_components.insert((slot, key), val);
        1
    })?;
    linker.func_wrap(module_name, "register_resource_asset", |mut caller: Caller<'_, DmodHostState>, p_ptr: i32, p_len: i32, b_ptr: i32, b_len: i32| -> i32 {
        let Some(path) = read_guest_str(&mut caller, p_ptr, p_len) else { return 0; };
        if path.is_empty() || b_len <= 0 || b_len > 8 * 1024 * 1024 { return 0; }
        let mut buf = vec![0u8; b_len as usize];
        let ok = if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
            mem.read(&caller, b_ptr as usize, &mut buf).is_ok()
        } else {
            false
        };
        if !ok { return 0; }
        caller.data_mut().resource_assets.insert(path, buf);
        1
    })?;
    linker.func_wrap(module_name, "read_resource_asset", |mut caller: Caller<'_, DmodHostState>, p_ptr: i32, p_len: i32, o_ptr: i32, o_cap: i32| -> i32 {
        let Some(path) = read_guest_str(&mut caller, p_ptr, p_len) else { return 0; };
        let bytes = caller.data().resource_assets.get(&path).cloned().unwrap_or_default();
        if bytes.is_empty() { return 0; }
        write_guest_bytes(&mut caller, o_ptr, o_cap, &bytes)
    })?;
    linker.func_wrap(module_name, "register_recipe_json", |mut caller: Caller<'_, DmodHostState>, id_ptr: i32, id_len: i32, j_ptr: i32, j_len: i32| -> i32 {
        let Some(id) = read_guest_str(&mut caller, id_ptr, id_len) else { return 0; };
        let Some(json) = read_guest_str(&mut caller, j_ptr, j_len) else { return 0; };
        if id.is_empty() || json.is_empty() { return 0; }
        let (ns, name) = id.split_once(':').unwrap_or(("diamond", id.as_str()));
        let path = format!("data/{ns}/recipe/{name}.json");
        caller.data_mut().data_pack_files.push((path, json.into_bytes()));
        1
    })?;
    linker.func_wrap(module_name, "register_loot_table_json", |mut caller: Caller<'_, DmodHostState>, id_ptr: i32, id_len: i32, j_ptr: i32, j_len: i32| -> i32 {
        let Some(id) = read_guest_str(&mut caller, id_ptr, id_len) else { return 0; };
        let Some(json) = read_guest_str(&mut caller, j_ptr, j_len) else { return 0; };
        if id.is_empty() || json.is_empty() { return 0; }
        let (ns, name) = id.split_once(':').unwrap_or(("diamond", id.as_str()));
        let path = format!("data/{ns}/loot_table/{name}.json");
        caller.data_mut().data_pack_files.push((path, json.into_bytes()));
        1
    })?;
    linker.func_wrap(module_name, "register_tag_json", |mut caller: Caller<'_, DmodHostState>, r_ptr: i32, r_len: i32, id_ptr: i32, id_len: i32, j_ptr: i32, j_len: i32| -> i32 {
        let Some(reg) = read_guest_str(&mut caller, r_ptr, r_len) else { return 0; };
        let Some(id) = read_guest_str(&mut caller, id_ptr, id_len) else { return 0; };
        let Some(json) = read_guest_str(&mut caller, j_ptr, j_len) else { return 0; };
        if reg.is_empty() || id.is_empty() || json.is_empty() { return 0; }
        let (ns, name) = id.split_once(':').unwrap_or(("diamond", id.as_str()));
        let path = format!("data/{ns}/tags/{reg}/{name}.json");
        caller.data_mut().data_pack_files.push((path, json.into_bytes()));
        1
    })?;
    linker.func_wrap(module_name, "register_creative_tab", |mut caller: Caller<'_, DmodHostState>, id_ptr: i32, id_len: i32, t_ptr: i32, t_len: i32, ic_ptr: i32, ic_len: i32| -> i32 {
        let Some(id) = read_guest_str(&mut caller, id_ptr, id_len) else { return 0; };
        let Some(title) = read_guest_str(&mut caller, t_ptr, t_len) else { return 0; };
        let Some(icon) = read_guest_str(&mut caller, ic_ptr, ic_len) else { return 0; };
        if id.is_empty() { return 0; }
        if let Ok(mut hub) = caller.data().shared_registries.lock() {
            hub.add_creative_tab(&id, &title, &icon, Vec::new());
        }
        caller.data_mut().creative_tabs.push((id, title, icon));
        1
    })?;
    linker.func_wrap(module_name, "add_item_to_creative_tab", |mut caller: Caller<'_, DmodHostState>, tab_ptr: i32, tab_len: i32, item_ptr: i32, item_len: i32| -> i32 {
        let Some(tab) = read_guest_str(&mut caller, tab_ptr, tab_len) else { return 0; };
        let Some(item) = read_guest_str(&mut caller, item_ptr, item_len) else { return 0; };
        if tab.is_empty() || item.is_empty() { return 0; }
        caller.data_mut().creative_tab_items.entry(tab).or_default().push(item);
        1
    })?;
    linker.func_wrap(module_name, "register_payload_channel", |mut caller: Caller<'_, DmodHostState>, c_ptr: i32, c_len: i32, dir: i32| -> i32 {
        let Some(ch) = read_guest_str(&mut caller, c_ptr, c_len) else { return 0; };
        if ch.is_empty() { return 0; }
        caller.data_mut().payload_channels.insert(ch, dir.clamp(0, 2));
        1
    })?;
    linker.func_wrap(module_name, "is_payload_channel_registered", |mut caller: Caller<'_, DmodHostState>, c_ptr: i32, c_len: i32| -> i32 {
        let Some(ch) = read_guest_str(&mut caller, c_ptr, c_len) else { return 0; };
        if caller.data().payload_channels.contains_key(&ch) { 1 } else { 0 }
    })?;
    linker.func_wrap(module_name, "get_highest_block_y", |caller: Caller<'_, DmodHostState>, x: i32, z: i32| -> i32 {
        let mut highest = -64i32;
        for ((bx, by, bz), id) in &caller.data().local_blocks {
            if *bx == x && *bz == z && id != "minecraft:air" && *by > highest {
                highest = *by;
            }
        }
        highest
    })?;
    linker.func_wrap(module_name, "is_chunk_loaded", |caller: Caller<'_, DmodHostState>, cx: i32, cz: i32| -> i32 {
        if !caller.data().in_world { return 0; }
        let px = (caller.data().player_pos[0].floor() as i32).div_euclid(16);
        let pz = (caller.data().player_pos[2].floor() as i32).div_euclid(16);
        let rd = caller.data().render_distance.max(2);
        if (cx - px).abs() <= rd && (cz - pz).abs() <= rd { 1 } else { 0 }
    })?;
    linker.func_wrap(module_name, "get_day_count", |caller: Caller<'_, DmodHostState>| -> i32 {
        (caller.data().world_time / 24000).max(0) as i32
    })?;
    linker.func_wrap(module_name, "get_moon_phase", |caller: Caller<'_, DmodHostState>| -> i32 {
        ((caller.data().world_time / 24000).rem_euclid(8)) as i32
    })?;
    linker.func_wrap(module_name, "get_mod_version", |mut caller: Caller<'_, DmodHostState>, m_ptr: i32, m_len: i32, o_ptr: i32, o_cap: i32| -> i32 {
        let Some(id) = read_guest_str(&mut caller, m_ptr, m_len) else { return 0; };
        let ver = caller.data().mod_versions.get(&id).cloned().unwrap_or_default();
        if ver.is_empty() { return 0; }
        write_guest_bytes(&mut caller, o_ptr, o_cap, ver.as_bytes())
    })?;
    linker.func_wrap(module_name, "send_imc_message", |mut caller: Caller<'_, DmodHostState>, t_ptr: i32, t_len: i32, m_ptr: i32, m_len: i32, p_ptr: i32, p_len: i32| -> i32 {
        let Some(target) = read_guest_str(&mut caller, t_ptr, t_len) else { return 0; };
        let Some(method) = read_guest_str(&mut caller, m_ptr, m_len) else { return 0; };
        let payload = read_guest_str(&mut caller, p_ptr, p_len).unwrap_or_default();
        if target.is_empty() || method.is_empty() { return 0; }
        let list = &mut caller.data_mut().pending_imc;
        if list.len() < 64 {
            list.push((target, method, payload));
            1
        } else {
            0
        }
    })?;
    linker.func_wrap(module_name, "spawn_particle", |mut caller: Caller<'_, DmodHostState>, n_ptr: i32, n_len: i32, x: f64, y: f64, z: f64, vx: f64, vy: f64, vz: f64| -> i32 {
        let Some(name) = read_guest_str(&mut caller, n_ptr, n_len) else { return 0; };
        if name.is_empty() { return 0; }
        let list = &mut caller.data_mut().pending_particles;
        if list.len() < 256 {
            list.push((name, [x, y, z], [vx, vy, vz]));
            return 1;
        }
        0
    })?;
    linker.func_wrap(module_name, "draw_world_model", |mut caller: Caller<'_, DmodHostState>, m_ptr: i32, m_len: i32, x: f64, y: f64, z: f64, rx: f32, ry: f32, rz: f32, sx: f32, sy: f32, sz: f32, tint: i32| -> i32 {
        let Some(model) = read_guest_str(&mut caller, m_ptr, m_len) else { return 0; };
        if model.is_empty() { return 0; }
        let list = &mut caller.data_mut().world_models;
        if list.len() < 512 {
            list.push(DmodWorldModel {
                model,
                pos: [x, y, z],
                rot: [rx, ry, rz],
                scale: [if sx == 0.0 { 1.0 } else { sx }, if sy == 0.0 { 1.0 } else { sy }, if sz == 0.0 { 1.0 } else { sz }],
                tint: (tint as u32) & 0x00FF_FFFF,
            });
            return 1;
        }
        0
    })?;
    linker.func_wrap(module_name, "screen_add_button", |mut caller: Caller<'_, DmodHostState>, id: i32, x: f32, y: f32, w: f32, h: f32, lbl_p: i32, lbl_l: i32| {
        let label = read_guest_str(&mut caller, lbl_p, lbl_l).unwrap_or_default();
        let btns = &mut caller.data_mut().screen_buttons;
        if btns.len() < 64 {
            btns.push(DmodScreenButton { id, x, y, w, h, label });
        }
    })?;
    linker.func_wrap(module_name, "set_block_at", |mut caller: Caller<'_, DmodHostState>, x: i32, y: i32, z: i32, id_p: i32, id_l: i32| -> i32 {
        let Some(bid) = read_guest_str(&mut caller, id_p, id_l) else { return 0; };
        let clean = bid.trim();
        if clean.is_empty() || clean.contains('\n') || clean.contains('\r') { return 0; }
        caller.data_mut().pending_world_commands.push(format!("setblock {x} {y} {z} {clean}"));
        1
    })?;
    linker.func_wrap(module_name, "spawn_entity", |mut caller: Caller<'_, DmodHostState>, t_p: i32, t_l: i32, x: f64, y: f64, z: f64| -> i32 {
        let Some(eid) = read_guest_str(&mut caller, t_p, t_l) else { return 0; };
        let clean = eid.trim();
        if clean.is_empty() || clean.contains('\n') || clean.contains('\r') { return 0; }
        caller.data_mut().pending_world_commands.push(format!("summon {clean} {x:.3} {y:.3} {z:.3}"));
        1
    })?;
    linker.func_wrap(module_name, "play_world_sound", |mut caller: Caller<'_, DmodHostState>, n_p: i32, n_l: i32, x: f64, y: f64, z: f64, vol: f32, pitch: f32| -> i32 {
        let Some(name) = read_guest_str(&mut caller, n_p, n_l) else { return 0; };
        if name.is_empty() { return 0; }
        caller.data_mut().pending_world_sounds.push((name, [x, y, z], vol.clamp(0.0, 4.0), pitch.clamp(0.25, 4.0)));
        1
    })?;
    linker.func_wrap(module_name, "draw_world_cuboid", |mut caller: Caller<'_, DmodHostState>, s_p: i32, s_l: i32, x: f64, y: f64, z: f64, w: f32, h: f32, d: f32, rx: f32, ry: f32, rz: f32, tint: i32| -> i32 {
        let Some(sprite) = read_guest_str(&mut caller, s_p, s_l) else { return 0; };
        if sprite.is_empty() { return 0; }
        let list = &mut caller.data_mut().world_cuboids;
        if list.len() < 1024 {
            list.push(DmodWorldCuboid {
                sprite,
                pos: [x, y, z],
                size: [w.max(0.001), h.max(0.001), d.max(0.001)],
                rot: [rx, ry, rz],
                tint: (tint as u32) & 0x00FF_FFFF,
            });
            return 1;
        }
        0
    })?;
    linker.func_wrap(module_name, "get_block_at", |mut caller: Caller<'_, DmodHostState>, x: i32, y: i32, z: i32, out_p: i32, max_l: i32| -> i32 {
        let name = caller.data().local_blocks.get(&(x, y, z)).cloned();
        let Some(s) = name else { return 0; };
        let bytes = s.as_bytes();
        let n = bytes.len().min(max_l.max(0) as usize);
        if n > 0 && out_p > 0 {
            if let Some(wasmi::Extern::Memory(mem)) = caller.get_export("memory") {
                if mem.write(&mut caller, out_p as usize, &bytes[..n]).is_ok() {
                    return n as i32;
                }
            }
        }
        0
    })?;
    linker.func_wrap(module_name, "get_nearby_entity_count", |caller: Caller<'_, DmodHostState>| -> i32 {
        caller.data().nearby_entity_count
    })?;
    linker.func_wrap(module_name, "get_nearest_entity", |mut caller: Caller<'_, DmodHostState>, out_p: i32| -> i32 {
        let Some((id, pos, dist)) = caller.data().nearest_entity else { return 0; };
        if out_p <= 0 { return 0; }
        let mut buf = [0u8; 32];
        buf[0..4].copy_from_slice(&id.to_le_bytes());
        buf[4..12].copy_from_slice(&pos[0].to_le_bytes());
        buf[12..20].copy_from_slice(&pos[1].to_le_bytes());
        buf[20..28].copy_from_slice(&pos[2].to_le_bytes());
        buf[28..32].copy_from_slice(&dist.to_le_bytes());
        if let Some(wasmi::Extern::Memory(mem)) = caller.get_export("memory") {
            if mem.write(&mut caller, out_p as usize, &buf).is_ok() {
                return 1;
            }
        }
        0
    })?;
    linker.func_wrap(module_name, "draw_world_text", |mut caller: Caller<'_, DmodHostState>, t_p: i32, t_l: i32, x: f64, y: f64, z: f64, yaw: f32, pitch: f32, scale: f32, color: i32, glowing: i32| -> i32 {
        let Some(text) = read_guest_str(&mut caller, t_p, t_l) else { return 0; };
        if text.is_empty() { return 0; }
        let list = &mut caller.data_mut().world_texts;
        if list.len() < 256 {
            list.push(DmodWorldText {
                text,
                pos: [x, y, z],
                rot: [yaw, pitch],
                scale: if scale <= 0.0 { 0.025 } else { scale },
                color: (color as u32) & 0x00FF_FFFF,
                glowing: glowing != 0,
            });
            return 1;
        }
        0
    })?;
    linker.func_wrap(module_name, "set_keybind", |mut caller: Caller<'_, DmodHostState>, id_p: i32, id_l: i32, key_code: i32| -> i32 {
        let Some(id) = read_guest_str(&mut caller, id_p, id_l) else { return 0; };
        let data = caller.data_mut();
        let mut found = false;
        for kb in &mut data.keybinds {
            if kb.0 == id {
                kb.3 = key_code;
                found = true;
            }
        }
        if found {
            if let Some(ref path) = data.keybinds_file {
                let mut map: HashMap<String, i32> = std::fs::read_to_string(path)
                    .ok()
                    .and_then(|s| serde_json::from_str(&s).ok())
                    .unwrap_or_default();
                map.insert(id, key_code);
                if let Ok(json) = serde_json::to_string_pretty(&map) {
                    let _ = std::fs::write(path, json);
                }
            }
            return 1;
        }
        0
    })?;
    linker.func_wrap(module_name, "get_keybind", |mut caller: Caller<'_, DmodHostState>, id_p: i32, id_l: i32| -> i32 {
        let Some(id) = read_guest_str(&mut caller, id_p, id_l) else { return -1; };
        caller.data().keybinds.iter().find(|k| k.0 == id).map_or(-1, |k| k.3)
    })?;
    linker.func_wrap(module_name, "set_fluid_flow_blocked", |_caller: Caller<'_, DmodHostState>, blocked: i32| {
        DMOD_FLUID_FLOW_BLOCKED.store(blocked != 0, std::sync::atomic::Ordering::Relaxed);
    })?;
    linker.func_wrap(module_name, "set_fire_spread_blocked", |_caller: Caller<'_, DmodHostState>, blocked: i32| {
        DMOD_FIRE_SPREAD_BLOCKED.store(blocked != 0, std::sync::atomic::Ordering::Relaxed);
    })?;
    linker.func_wrap(module_name, "get_held_food_info", |mut caller: Caller<'_, DmodHostState>, hand: i32, out_ptr: i32| -> i32 {
        let info = caller.data().held_food.get(hand.clamp(0, 1) as usize).copied().unwrap_or_default();
        if !info.is_food {
            return 0;
        }
        let vals = [
            1i32,
            info.nutrition as i32,
            info.saturation.to_bits() as i32,
            i32::from(info.can_always_eat),
            i32::from(info.is_rotten),
            info.regen_hp.to_bits() as i32,
        ];
        if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
            let mut bytes = [0u8; 24];
            for (i, v) in vals.iter().enumerate() {
                bytes[i * 4..(i + 1) * 4].copy_from_slice(&v.to_le_bytes());
            }
            let _ = mem.write(&mut caller, out_ptr as usize, &bytes);
        }
        1
    })?;
    linker.func_wrap(module_name, "get_slot_food_info", |mut caller: Caller<'_, DmodHostState>, slot: i32, out_ptr: i32| -> i32 {
        let info = if slot >= 0 {
            caller.data().slot_foods.get(slot as usize).copied().unwrap_or_default()
        } else {
            DmodFoodInfo::default()
        };
        if !info.is_food {
            return 0;
        }
        let vals = [
            1i32,
            info.nutrition as i32,
            info.saturation.to_bits() as i32,
            i32::from(info.can_always_eat),
            i32::from(info.is_rotten),
            info.regen_hp.to_bits() as i32,
        ];
        if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
            let mut bytes = [0u8; 24];
            for (i, v) in vals.iter().enumerate() {
                bytes[i * 4..(i + 1) * 4].copy_from_slice(&v.to_le_bytes());
            }
            let _ = mem.write(&mut caller, out_ptr as usize, &bytes);
        }
        1
    })?;
    linker.func_wrap(module_name, "add_debug_line", |mut caller: Caller<'_, DmodHostState>, ptr: i32, len: i32| {
        if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
            let mut buf = vec![0u8; (len.max(0) as usize).min(512)];
            if mem.read(&caller, ptr as usize, &mut buf).is_ok() {
                let line = String::from_utf8_lossy(&buf).into_owned();
                caller.data_mut().debug_lines.push(line);
            }
        }
        Ok(())
    })?;

    linker.func_wrap(
        module_name,
        "draw_world_line",
        |mut caller: Caller<'_, DmodHostState>,
         x1: f32,
         y1: f32,
         z1: f32,
         x2: f32,
         y2: f32,
         z2: f32,
         argb: i32| {
            let u = argb as u32;
            let a = ((u >> 24) & 0xFF) as f32 / 255.0;
            let r = ((u >> 16) & 0xFF) as f32 / 255.0;
            let g = ((u >> 8) & 0xFF) as f32 / 255.0;
            let b = (u & 0xFF) as f32 / 255.0;
            caller.data_mut().world_lines.push(DmodWorldLine {
                a: [x1 as f64, y1 as f64, z1 as f64],
                b: [x2 as f64, y2 as f64, z2 as f64],
                rgba: [r, g, b, a],
            });
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "draw_world_box",
        |mut caller: Caller<'_, DmodHostState>,
         min_x: f32,
         min_y: f32,
         min_z: f32,
         max_x: f32,
         max_y: f32,
         max_z: f32,
         argb: i32| {
            let u = argb as u32;
            let a = ((u >> 24) & 0xFF) as f32 / 255.0;
            let r = ((u >> 16) & 0xFF) as f32 / 255.0;
            let g = ((u >> 8) & 0xFF) as f32 / 255.0;
            let b = (u & 0xFF) as f32 / 255.0;
            let rgba = [r, g, b, a];
            let (x0, y0, z0) = (min_x as f64, min_y as f64, min_z as f64);
            let (x1, y1, z1) = (max_x as f64, max_y as f64, max_z as f64);
            let edges = [
                ([x0, y0, z0], [x1, y0, z0]),
                ([x1, y0, z0], [x1, y0, z1]),
                ([x1, y0, z1], [x0, y0, z1]),
                ([x0, y0, z1], [x0, y0, z0]),
                ([x0, y1, z0], [x1, y1, z0]),
                ([x1, y1, z0], [x1, y1, z1]),
                ([x1, y1, z1], [x0, y1, z1]),
                ([x0, y1, z1], [x0, y1, z0]),
                ([x0, y0, z0], [x0, y1, z0]),
                ([x1, y0, z0], [x1, y1, z0]),
                ([x1, y0, z1], [x1, y1, z1]),
                ([x0, y0, z1], [x0, y1, z1]),
            ];
            let lines = &mut caller.data_mut().world_lines;
            for (pa, pb) in edges {
                lines.push(DmodWorldLine { a: pa, b: pb, rgba });
            }
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "play_sound",
        |mut caller: Caller<'_, DmodHostState>, ptr: i32, len: i32, vol: f32, pitch: f32| {
            let mut sound_id = String::new();
            if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                let mut buf = vec![0u8; (len.max(0) as usize).min(256)];
                if mem.read(&caller, ptr as usize, &mut buf).is_ok() {
                    sound_id = String::from_utf8_lossy(&buf).into_owned();
                }
            }
            if !sound_id.is_empty() {
                caller.data_mut().pending_sounds.push((sound_id, vol.clamp(0.0, 4.0), pitch.clamp(0.25, 4.0)));
            } else {
                caller.data_mut().sound_clicks += 1;
            }
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "play_sound_local",
        |mut caller: Caller<'_, DmodHostState>, ptr: i32, len: i32, vol: f32, pitch: f32| {
            let mut sound_id = String::new();
            if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                let mut buf = vec![0u8; (len.max(0) as usize).min(256)];
                if mem.read(&caller, ptr as usize, &mut buf).is_ok() {
                    sound_id = String::from_utf8_lossy(&buf).into_owned();
                }
            }
            if !sound_id.is_empty() {
                caller.data_mut().pending_sounds.push((sound_id, vol.clamp(0.0, 4.0), pitch.clamp(0.25, 4.0)));
            } else {
                caller.data_mut().sound_clicks += 1;
            }
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "stop_all_sounds",
        |mut caller: Caller<'_, DmodHostState>| {
            caller.data_mut().pending_stop_sounds = true;
            Ok(())
        },
    )?;

    linker.func_wrap(module_name, "get_player_xp_level", |caller: Caller<'_, DmodHostState>| -> i32 {
        caller.data().player_xp_level
    })?;
    linker.func_wrap(module_name, "get_player_xp_progress", |caller: Caller<'_, DmodHostState>| -> f32 {
        caller.data().player_xp_progress
    })?;

    linker.func_wrap(
        module_name,
        "kv_get",
        |mut caller: Caller<'_, DmodHostState>,
         key_ptr: i32,
         key_len: i32,
         out_ptr: i32,
         out_max: i32|
         -> i32 {
            let mut key = String::new();
            if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                let mut k_buf = vec![0u8; (key_len.max(0) as usize).min(256)];
                if mem.read(&caller, key_ptr as usize, &mut k_buf).is_ok() {
                    if let Ok(k) = std::str::from_utf8(&k_buf) {
                        key = k.to_string();
                    }
                }
            }
            if let Some(val) = caller.data().kv_store.get(&key).cloned() {
                if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                    let bytes = val.as_bytes();
                    let write_len = bytes.len().min(out_max.max(0) as usize);
                    let _ = mem.write(&mut caller, out_ptr as usize, &bytes[..write_len]);
                    return write_len as i32;
                }
            }
            -1
        },
    )?;

    linker.func_wrap(
        module_name,
        "kv_set",
        |mut caller: Caller<'_, DmodHostState>,
         key_ptr: i32,
         key_len: i32,
         val_ptr: i32,
         val_len: i32| {
            let mut key = String::new();
            let mut val = String::new();
            if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                let mut k_buf = vec![0u8; (key_len.max(0) as usize).min(256)];
                if mem.read(&caller, key_ptr as usize, &mut k_buf).is_ok() {
                    if let Ok(k) = std::str::from_utf8(&k_buf) {
                        key = k.to_string();
                    }
                }
                let mut v_buf = vec![0u8; (val_len.max(0) as usize).min(4096)];
                if mem.read(&caller, val_ptr as usize, &mut v_buf).is_ok() {
                    if let Ok(v) = std::str::from_utf8(&v_buf) {
                        val = v.to_string();
                    }
                }
            }
            if !key.is_empty() {
                let data = caller.data_mut();
                data.kv_store.insert(key, val);
                if let Some(path) = data.kv_file.clone() {
                    if let Some(parent) = path.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    if let Ok(text) = serde_json::to_string_pretty(&data.kv_store) {
                        let _ = std::fs::write(&path, text);
                    }
                }
            }
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "set_particle_density",
        |mut caller: Caller<'_, DmodHostState>, density: f32| {
            caller.data_mut().particle_density = density.clamp(0.0, 2.0);
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "set_render_distance",
        |mut caller: Caller<'_, DmodHostState>, distance: i32| {
            caller.data_mut().render_distance = distance.clamp(2, 32);
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "is_multiplayer",
        |caller: Caller<'_, DmodHostState>| -> i32 {
            if caller.data().is_multiplayer { 1 } else { 0 }
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_open_container_type",
        |caller: Caller<'_, DmodHostState>| -> i32 { caller.data().container_type },
    )?;

    linker.func_wrap(
        module_name,
        "get_container_slot_count",
        |caller: Caller<'_, DmodHostState>| -> i32 { caller.data().container_slot_count },
    )?;

    linker.func_wrap(
        module_name,
        "get_hovered_slot",
        |caller: Caller<'_, DmodHostState>| -> i32 { caller.data().hovered_slot },
    )?;

    linker.func_wrap(
        module_name,
        "get_cursor_x",
        |caller: Caller<'_, DmodHostState>| -> f32 { caller.data().cursor_x },
    )?;

    linker.func_wrap(
        module_name,
        "get_cursor_y",
        |caller: Caller<'_, DmodHostState>| -> f32 { caller.data().cursor_y },
    )?;

    linker.func_wrap(
        module_name,
        "is_shift_down",
        |caller: Caller<'_, DmodHostState>| -> i32 { i32::from(caller.data().shift_down) },
    )?;

    linker.func_wrap(
        module_name,
        "is_ctrl_down",
        |caller: Caller<'_, DmodHostState>| -> i32 { i32::from(caller.data().ctrl_down) },
    )?;

    linker.func_wrap(
        module_name,
        "is_alt_down",
        |caller: Caller<'_, DmodHostState>| -> i32 { i32::from(caller.data().alt_down) },
    )?;

    linker.func_wrap(
        module_name,
        "get_slot_id_at_index",
        |caller: Caller<'_, DmodHostState>, idx: i32| -> i32 {
            caller
                .data()
                .slots
                .get(idx.max(0) as usize)
                .map_or(-1, |s| s.slot_id)
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_slot_item_id",
        |caller: Caller<'_, DmodHostState>, slot: i32| -> i32 {
            caller
                .data()
                .slots
                .iter()
                .find(|s| s.slot_id == slot)
                .map_or(0, |s| s.item_id)
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_slot_item_count",
        |caller: Caller<'_, DmodHostState>, slot: i32| -> i32 {
            caller
                .data()
                .slots
                .iter()
                .find(|s| s.slot_id == slot)
                .map_or(0, |s| s.count)
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_slot_max_stack",
        |caller: Caller<'_, DmodHostState>, slot: i32| -> i32 {
            caller
                .data()
                .slots
                .iter()
                .find(|s| s.slot_id == slot)
                .map_or(64, |s| s.max_stack)
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_slot_item_name",
        |mut caller: Caller<'_, DmodHostState>, slot: i32, out_ptr: i32, out_max: i32| -> i32 {
            let name = caller
                .data()
                .slots
                .iter()
                .find(|s| s.slot_id == slot)
                .map(|s| s.item_name.clone())
                .unwrap_or_default();
            if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                let bytes = name.as_bytes();
                let write_len = bytes.len().min(out_max.max(0) as usize);
                let _ = mem.write(&mut caller, out_ptr as usize, &bytes[..write_len]);
                return write_len as i32;
            }
            0
        },
    )?;

    linker.func_wrap(
        module_name,
        "is_slot_crafting_output",
        |caller: Caller<'_, DmodHostState>, slot: i32| -> i32 {
            caller
                .data()
                .slots
                .iter()
                .find(|s| s.slot_id == slot)
                .map_or(0, |s| i32::from(s.is_result))
        },
    )?;

    linker.func_wrap(
        module_name,
        "is_slot_player_inventory",
        |caller: Caller<'_, DmodHostState>, slot: i32| -> i32 {
            caller
                .data()
                .slots
                .iter()
                .find(|s| s.slot_id == slot)
                .map_or(0, |s| i32::from(s.is_player_inv))
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_carried_item_id",
        |caller: Caller<'_, DmodHostState>| -> i32 { caller.data().carried_item_id },
    )?;

    linker.func_wrap(
        module_name,
        "get_carried_item_count",
        |caller: Caller<'_, DmodHostState>| -> i32 { caller.data().carried_item_count },
    )?;

    linker.func_wrap(
        module_name,
        "get_carried_max_stack",
        |caller: Caller<'_, DmodHostState>| -> i32 { caller.data().carried_max_stack },
    )?;

    linker.func_wrap(
        module_name,
        "get_carried_item_name",
        |mut caller: Caller<'_, DmodHostState>, out_ptr: i32, out_max: i32| -> i32 {
            let name = caller.data().carried_item_name.clone();
            if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                let bytes = name.as_bytes();
                let write_len = bytes.len().min(out_max.max(0) as usize);
                let _ = mem.write(&mut caller, out_ptr as usize, &bytes[..write_len]);
                return write_len as i32;
            }
            0
        },
    )?;

    linker.func_wrap(
        module_name,
        "are_slots_compatible",
        |caller: Caller<'_, DmodHostState>, slot_a: i32, slot_b: i32| -> i32 {
            let d = caller.data();
            let id_of = |s: i32| -> i32 {
                if s < 0 {
                    d.carried_item_id
                } else {
                    d.slots.iter().find(|x| x.slot_id == s).map_or(0, |x| x.item_id)
                }
            };
            let a = id_of(slot_a);
            let b = id_of(slot_b);
            if a == 0 || b == 0 || a == b { 1 } else { 0 }
        },
    )?;

    linker.func_wrap(
        module_name,
        "container_click",
        |mut caller: Caller<'_, DmodHostState>, slot: i32, button: i32, action: i32| -> i32 {
            caller.data_mut().pending_container_ops.push(DmodContainerOp {
                slot,
                button,
                action,
            });
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "container_put_one",
        |mut caller: Caller<'_, DmodHostState>, slot: i32| -> i32 {
            caller.data_mut().pending_container_ops.push(DmodContainerOp {
                slot,
                button: 1,
                action: 5,
            });
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "container_quick_move",
        |mut caller: Caller<'_, DmodHostState>, slot: i32| -> i32 {
            caller.data_mut().pending_container_ops.push(DmodContainerOp {
                slot,
                button: 0,
                action: 1,
            });
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "container_sort",
        |mut caller: Caller<'_, DmodHostState>| -> i32 {
            caller.data_mut().pending_container_ops.push(DmodContainerOp {
                slot: -1,
                button: 0,
                action: 7,
            });
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "set_mouse_tweaks_config",
        |mut caller: Caller<'_, DmodHostState>, rmb: i32, lmb_item: i32, lmb_shift: i32, wheel: i32| {
            let mut flags = 0u32;
            if rmb != 0 { flags |= 1; }
            if lmb_item != 0 { flags |= 2; }
            if lmb_shift != 0 { flags |= 4; }
            if wheel != 0 { flags |= 8; }
            caller.data_mut().mouse_tweaks_flags = flags;
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_targeted_block_x",
        |caller: Caller<'_, DmodHostState>| -> i32 { caller.data().targeted_block[1] },
    )?;

    linker.func_wrap(
        module_name,
        "get_targeted_block_y",
        |caller: Caller<'_, DmodHostState>| -> i32 { caller.data().targeted_block[2] },
    )?;

    linker.func_wrap(
        module_name,
        "get_targeted_block_z",
        |caller: Caller<'_, DmodHostState>| -> i32 { caller.data().targeted_block[3] },
    )?;

    linker.func_wrap(
        module_name,
        "get_targeted_block_id",
        |caller: Caller<'_, DmodHostState>| -> i32 {
            if caller.data().targeted_block[0] != 0 {
                caller.data().targeted_block[4]
            } else {
                0
            }
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_targeted_block_face",
        |caller: Caller<'_, DmodHostState>| -> i32 { caller.data().targeted_face },
    )?;

    linker.func_wrap(
        module_name,
        "get_targeted_block_name",
        |mut caller: Caller<'_, DmodHostState>, out_ptr: i32, out_max: i32| -> i32 {
            let name = caller.data().targeted_block_name.clone();
            if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                let bytes = name.as_bytes();
                let write_len = bytes.len().min(out_max.max(0) as usize);
                let _ = mem.write(&mut caller, out_ptr as usize, &bytes[..write_len]);
                return write_len as i32;
            }
            0
        },
    )?;

    linker.func_wrap(
        module_name,
        "raycast_block",
        |mut caller: Caller<'_, DmodHostState>, _max_dist: f32, out_ptr: i32| -> i32 {
            let tb = caller.data().targeted_block;
            let face = caller.data().targeted_face;
            if tb[0] == 0 {
                return 0;
            }
            if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                let words = [tb[1], tb[2], tb[3], face, tb[4]];
                let mut bytes = [0u8; 20];
                for (i, w) in words.iter().enumerate() {
                    bytes[i * 4..(i + 1) * 4].copy_from_slice(&w.to_le_bytes());
                }
                let _ = mem.write(&mut caller, out_ptr as usize, &bytes);
            }
            1
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_targeted_entity_id",
        |caller: Caller<'_, DmodHostState>| -> i32 { caller.data().targeted_entity_id },
    )?;

    linker.func_wrap(
        module_name,
        "get_targeted_entity_health",
        |caller: Caller<'_, DmodHostState>| -> f32 { caller.data().targeted_entity_health },
    )?;

    linker.func_wrap(
        module_name,
        "get_targeted_entity_name",
        |mut caller: Caller<'_, DmodHostState>, out_ptr: i32, out_max: i32| -> i32 {
            let name = caller.data().targeted_entity_name.clone();
            if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                let bytes = name.as_bytes();
                let write_len = bytes.len().min(out_max.max(0) as usize);
                let _ = mem.write(&mut caller, out_ptr as usize, &bytes[..write_len]);
                return write_len as i32;
            }
            0
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_targeted_entity_max_health",
        |caller: Caller<'_, DmodHostState>| -> f32 { caller.data().targeted_entity_max_health },
    )?;

    linker.func_wrap(
        module_name,
        "get_targeted_entity_custom_name",
        |mut caller: Caller<'_, DmodHostState>, out_ptr: i32, out_max: i32| -> i32 {
            let name = caller.data().targeted_entity_custom_name.clone();
            if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                let bytes = name.as_bytes();
                let write_len = bytes.len().min(out_max.max(0) as usize);
                let _ = mem.write(&mut caller, out_ptr as usize, &bytes[..write_len]);
                return write_len as i32;
            }
            0
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_targeted_block_state",
        |mut caller: Caller<'_, DmodHostState>, out_ptr: i32, out_max: i32| -> i32 {
            let props = caller.data().targeted_block_state.clone();
            if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                let bytes = props.as_bytes();
                let write_len = bytes.len().min(out_max.max(0) as usize);
                let _ = mem.write(&mut caller, out_ptr as usize, &bytes[..write_len]);
                return write_len as i32;
            }
            0
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_targeted_fluid_x",
        |caller: Caller<'_, DmodHostState>| -> i32 {
            if caller.data().targeted_fluid[0] != 0 { caller.data().targeted_fluid[1] } else { 0 }
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_targeted_fluid_y",
        |caller: Caller<'_, DmodHostState>| -> i32 {
            if caller.data().targeted_fluid[0] != 0 { caller.data().targeted_fluid[2] } else { 0 }
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_targeted_fluid_z",
        |caller: Caller<'_, DmodHostState>| -> i32 {
            if caller.data().targeted_fluid[0] != 0 { caller.data().targeted_fluid[3] } else { 0 }
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_targeted_fluid_name",
        |mut caller: Caller<'_, DmodHostState>, out_ptr: i32, out_max: i32| -> i32 {
            let name = caller.data().targeted_fluid_name.clone();
            if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                let bytes = name.as_bytes();
                let write_len = bytes.len().min(out_max.max(0) as usize);
                let _ = mem.write(&mut caller, out_ptr as usize, &bytes[..write_len]);
                return write_len as i32;
            }
            0
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_targeted_fluid_state",
        |mut caller: Caller<'_, DmodHostState>, out_ptr: i32, out_max: i32| -> i32 {
            let props = caller.data().targeted_fluid_state.clone();
            if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                let bytes = props.as_bytes();
                let write_len = bytes.len().min(out_max.max(0) as usize);
                let _ = mem.write(&mut caller, out_ptr as usize, &bytes[..write_len]);
                return write_len as i32;
            }
            0
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_held_item_name",
        |mut caller: Caller<'_, DmodHostState>, out_ptr: i32, out_max: i32| -> i32 {
            let name = caller.data().held_item_name.clone();
            if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                let bytes = name.as_bytes();
                let write_len = bytes.len().min(out_max.max(0) as usize);
                let _ = mem.write(&mut caller, out_ptr as usize, &bytes[..write_len]);
                return write_len as i32;
            }
            0
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_held_item_count",
        |caller: Caller<'_, DmodHostState>| -> i32 { caller.data().held_item_count },
    )?;

    linker.func_wrap(
        module_name,
        "get_offhand_item_name",
        |mut caller: Caller<'_, DmodHostState>, out_ptr: i32, out_max: i32| -> i32 {
            let name = caller.data().offhand_item_name.clone();
            if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                let bytes = name.as_bytes();
                let write_len = bytes.len().min(out_max.max(0) as usize);
                let _ = mem.write(&mut caller, out_ptr as usize, &bytes[..write_len]);
                return write_len as i32;
            }
            0
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_offhand_item_count",
        |caller: Caller<'_, DmodHostState>| -> i32 { caller.data().offhand_item_count },
    )?;

    linker.func_wrap(
        module_name,
        "is_attack_held",
        |caller: Caller<'_, DmodHostState>| -> i32 { i32::from(caller.data().attack_held) },
    )?;

    linker.func_wrap(
        module_name,
        "is_use_held",
        |caller: Caller<'_, DmodHostState>| -> i32 { i32::from(caller.data().use_held) },
    )?;

    linker.func_wrap(
        module_name,
        "is_using_item",
        |caller: Caller<'_, DmodHostState>| -> i32 { i32::from(caller.data().using_item) },
    )?;

    linker.func_wrap(
        module_name,
        "get_use_item_ticks",
        |caller: Caller<'_, DmodHostState>| -> i32 { caller.data().use_item_ticks },
    )?;

    linker.func_wrap(
        module_name,
        "get_use_item_remaining_ticks",
        |caller: Caller<'_, DmodHostState>| -> i32 { caller.data().use_item_remaining_ticks },
    )?;

    linker.func_wrap(
        module_name,
        "get_used_hand",
        |caller: Caller<'_, DmodHostState>| -> i32 { caller.data().used_hand },
    )?;

    linker.func_wrap(
        module_name,
        "is_blocking",
        |caller: Caller<'_, DmodHostState>| -> i32 { i32::from(caller.data().blocking) },
    )?;

    linker.func_wrap(
        module_name,
        "get_swing_progress",
        |caller: Caller<'_, DmodHostState>, hand: i32| -> f32 {
            match hand {
                0 => caller.data().swing_progress[0],
                1 => caller.data().swing_progress[1],
                _ => 0.0,
            }
        },
    )?;

    linker.func_wrap(
        module_name,
        "get_attack_strength",
        |caller: Caller<'_, DmodHostState>| -> f32 { caller.data().attack_strength },
    )?;

    linker.func_wrap(
        module_name,
        "is_crossbow_charged",
        |caller: Caller<'_, DmodHostState>, hand: i32| -> i32 {
            match hand {
                0 => i32::from(caller.data().crossbow_charged[0]),
                1 => i32::from(caller.data().crossbow_charged[1]),
                _ => 0,
            }
        },
    )?;

    linker.func_wrap(
        module_name,
        "is_fishing_rod_cast",
        |caller: Caller<'_, DmodHostState>| -> i32 { i32::from(caller.data().fishing_rod_cast) },
    )?;

    linker.func_wrap(
        module_name,
        "is_main_hand_left",
        |caller: Caller<'_, DmodHostState>| -> i32 { i32::from(caller.data().main_hand_left) },
    )?;

    linker.func_wrap(
        module_name,
        "get_sky_light_level",
        |caller: Caller<'_, DmodHostState>| -> i32 { caller.data().sky_light },
    )?;

    linker.func_wrap(
        module_name,
        "get_block_light_level",
        |caller: Caller<'_, DmodHostState>| -> i32 { caller.data().block_light },
    )?;

    linker.func_wrap(
        module_name,
        "get_biome_name",
        |mut caller: Caller<'_, DmodHostState>, out_ptr: i32, out_max: i32| -> i32 {
            let name = caller.data().biome_name.clone();
            if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                let bytes = name.as_bytes();
                let write_len = bytes.len().min(out_max.max(0) as usize);
                let _ = mem.write(&mut caller, out_ptr as usize, &bytes[..write_len]);
                return write_len as i32;
            }
            0
        },
    )?;

    linker.func_wrap(
        module_name,
        "set_player_angles",
        |mut caller: Caller<'_, DmodHostState>, yaw: f32, pitch: f32| {
            caller.data_mut().pending_player_angles = Some([yaw, pitch.clamp(-90.0, 90.0)]);
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "add_player_velocity",
        |mut caller: Caller<'_, DmodHostState>, vx: f32, vy: f32, vz: f32| {
            let prev = caller.data().pending_velocity_add.unwrap_or([0.0; 3]);
            caller.data_mut().pending_velocity_add = Some([prev[0] + vx, prev[1] + vy, prev[2] + vz]);
            Ok(())
        },
    )?;



    linker.func_wrap(
        module_name,
        "swing_arm",
        |mut caller: Caller<'_, DmodHostState>| {
            caller.data_mut().pending_swing_arm = true;
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "send_chat",
        |mut caller: Caller<'_, DmodHostState>, ptr: i32, len: i32| {
            if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                let mut buf = vec![0u8; (len.max(0) as usize).min(256)];
                if mem.read(&caller, ptr as usize, &mut buf).is_ok() {
                    if let Ok(s) = std::str::from_utf8(&buf) {
                        caller.data_mut().pending_chat_sends.push(s.to_string());
                    }
                }
            }
            Ok(())
        },
    )?;

    linker.func_wrap(
        module_name,
        "set_window_aspect",
        |_caller: Caller<'_, DmodHostState>, aspect_milli: i32, stretch: i32| {
            horizon_client_render::gfx::set_window_aspect_mode(
                aspect_milli.max(0) as u32,
                stretch != 0,
            );
            Ok(())
        },
    )?;
    let _ = linker.func_wrap(
        module_name,
        "get_player_health_f32",
            |caller: Caller<'_, DmodHostState>| -> f32 { caller.data().player_hp },
        );
        let _ = linker.func_wrap(
            module_name,
            "get_player_max_health",
            |caller: Caller<'_, DmodHostState>| -> f32 { caller.data().player_max_hp.max(1.0) },
        );
        let _ = linker.func_wrap(
            module_name,
            "is_player_on_ground",
            |caller: Caller<'_, DmodHostState>| -> i32 { if (caller.data().player_flags & 1) != 0 { 1 } else { 0 } },
        );
        let _ = linker.func_wrap(
            module_name,
            "is_player_sneaking",
            |caller: Caller<'_, DmodHostState>| -> i32 { if (caller.data().player_flags & 4) != 0 { 1 } else { 0 } },
        );
        let _ = linker.func_wrap(
            module_name,
            "is_player_sprinting",
            |caller: Caller<'_, DmodHostState>| -> i32 { if (caller.data().player_flags & 2) != 0 { 1 } else { 0 } },
        );
        let _ = linker.func_wrap(
            module_name,
            "is_player_in_water",
            |caller: Caller<'_, DmodHostState>| -> i32 { if (caller.data().player_flags & 8) != 0 { 1 } else { 0 } },
        );
        // ---- DiamondAPI v6: Custom Registry, Block Entities, 16x16x16 Sub-Voxels, Custom Collision/Raycast & Custom Container Menus ----
        let _ = linker.func_wrap(
            module_name,
            "register_data_component_type",
            |mut caller: Caller<'_, DmodHostState>, id_ptr: i32, id_len: i32, def_ptr: i32, def_len: i32| -> i32 {
                let Some(id) = read_guest_str(&mut caller, id_ptr, id_len) else { return 0; };
                let def = read_guest_str(&mut caller, def_ptr, def_len).unwrap_or_default();
                if id.is_empty() { return 0; }
                caller.data_mut().data_component_types.insert(id, def);
                1
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "get_custom_block_count",
            |caller: Caller<'_, DmodHostState>| -> i32 {
                caller.data().custom_blocks.len() as i32
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "get_custom_item_count",
            |caller: Caller<'_, DmodHostState>| -> i32 {
                caller.data().custom_items.len() as i32
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "register_block_entity_type",
            |mut caller: Caller<'_, DmodHostState>, id_ptr: i32, id_len: i32, blk_ptr: i32, blk_len: i32| -> i32 {
                let Some(id) = read_guest_str(&mut caller, id_ptr, id_len) else { return 0; };
                let blk = read_guest_str(&mut caller, blk_ptr, blk_len).unwrap_or_default();
                if id.is_empty() { return 0; }
                caller.data_mut().block_entity_types.insert(id, blk);
                1
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "set_block_entity_data",
            |mut caller: Caller<'_, DmodHostState>, x: i32, y: i32, z: i32, ty_ptr: i32, ty_len: i32, data_ptr: i32, data_len: i32| -> i32 {
                let Some(ty) = read_guest_str(&mut caller, ty_ptr, ty_len) else { return 0; };
                let n = (data_len.max(0) as usize).min(65536);
                let mut buf = vec![0u8; n];
                if n > 0 {
                    if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                        if mem.read(&caller, data_ptr as usize, &mut buf).is_err() {
                            return 0;
                        }
                    } else {
                        return 0;
                    }
                }
                caller.data_mut().block_entities.insert((x, y, z), (ty, buf));
                1
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "get_block_entity_data",
            |mut caller: Caller<'_, DmodHostState>, x: i32, y: i32, z: i32, out_ptr: i32, out_cap: i32| -> i32 {
                let data = caller.data().block_entities.get(&(x, y, z)).map(|(_, b)| b.clone());
                let Some(bytes) = data else { return -1; };
                write_guest_bytes(&mut caller, out_ptr, out_cap, &bytes)
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "remove_block_entity_data",
            |mut caller: Caller<'_, DmodHostState>, x: i32, y: i32, z: i32| -> i32 {
                if caller.data_mut().block_entities.remove(&(x, y, z)).is_some() { 1 } else { 0 }
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "list_block_entities_in_chunk",
            |mut caller: Caller<'_, DmodHostState>, cx: i32, cz: i32, out_ptr: i32, out_cap: i32| -> i32 {
                let coords: Vec<(i32, i32, i32)> = caller
                    .data()
                    .block_entities
                    .keys()
                    .copied()
                    .filter(|(x, _, z)| x.div_euclid(16) == cx && z.div_euclid(16) == cz)
                    .collect();
                let mut raw = Vec::with_capacity(coords.len() * 12);
                for (x, y, z) in &coords {
                    raw.extend_from_slice(&x.to_le_bytes());
                    raw.extend_from_slice(&y.to_le_bytes());
                    raw.extend_from_slice(&z.to_le_bytes());
                }
                let _ = write_guest_bytes(&mut caller, out_ptr, out_cap, &raw);
                coords.len() as i32
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "save_block_entities_to_disk",
            |caller: Caller<'_, DmodHostState>| -> i32 {
                let Some(path) = caller.data().block_entities_file.clone() else { return 0; };
                if let Some(parent) = path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                let mut out = Vec::new();
                let count = caller.data().block_entities.len() as u32;
                out.extend_from_slice(&count.to_le_bytes());
                for ((x, y, z), (ty, bytes)) in &caller.data().block_entities {
                    out.extend_from_slice(&x.to_le_bytes());
                    out.extend_from_slice(&y.to_le_bytes());
                    out.extend_from_slice(&z.to_le_bytes());
                    let tb = ty.as_bytes();
                    out.extend_from_slice(&(tb.len() as u32).to_le_bytes());
                    out.extend_from_slice(tb);
                    out.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
                    out.extend_from_slice(bytes);
                }
                if std::fs::write(&path, out).is_ok() { 1 } else { 0 }
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "set_subvoxel_bit",
            |mut caller: Caller<'_, DmodHostState>, bx: i32, by: i32, bz: i32, sx: i32, sy: i32, sz: i32, state_id: i32, argb: i32| -> i32 {
                if !(0..16).contains(&sx) || !(0..16).contains(&sy) || !(0..16).contains(&sz) {
                    return 0;
                }
                let st = state_id.clamp(0, 65535) as u16;
                let grid = caller.data_mut().subvoxel_grids.entry((bx, by, bz)).or_insert_with(DmodSubvoxelGrid::new);
                let idx = ((sy as usize) << 8) | ((sz as usize) << 4) | (sx as usize);
                grid.bits[idx] = st;
                if st != 0 && argb != 0 {
                    grid.palette_colors.insert(st, argb as u32);
                }
                grid.dirty = true;
                1
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "get_subvoxel_bit",
            |caller: Caller<'_, DmodHostState>, bx: i32, by: i32, bz: i32, sx: i32, sy: i32, sz: i32| -> i32 {
                if !(0..16).contains(&sx) || !(0..16).contains(&sy) || !(0..16).contains(&sz) {
                    return 0;
                }
                let Some(grid) = caller.data().subvoxel_grids.get(&(bx, by, bz)) else { return 0; };
                let idx = ((sy as usize) << 8) | ((sz as usize) << 4) | (sx as usize);
                i32::from(grid.bits[idx])
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "set_subvoxel_grid",
            |mut caller: Caller<'_, DmodHostState>, bx: i32, by: i32, bz: i32, grid_ptr: i32, grid_len: i32| -> i32 {
                if grid_len < 8192 {
                    return 0;
                }
                let mut buf = vec![0u8; 8192];
                if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                    if mem.read(&caller, grid_ptr as usize, &mut buf).is_err() {
                        return 0;
                    }
                } else {
                    return 0;
                }
                let grid = caller.data_mut().subvoxel_grids.entry((bx, by, bz)).or_insert_with(DmodSubvoxelGrid::new);
                for i in 0..4096usize {
                    grid.bits[i] = u16::from_le_bytes([buf[i * 2], buf[i * 2 + 1]]);
                }
                grid.dirty = true;
                1
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "get_subvoxel_grid",
            |mut caller: Caller<'_, DmodHostState>, bx: i32, by: i32, bz: i32, out_ptr: i32, out_cap: i32| -> i32 {
                let raw: Option<Vec<u8>> = caller.data().subvoxel_grids.get(&(bx, by, bz)).map(|g| {
                    let mut v = Vec::with_capacity(8192);
                    for &b in &g.bits {
                        v.extend_from_slice(&b.to_le_bytes());
                    }
                    v
                });
                let Some(bytes) = raw else { return 0; };
                write_guest_bytes(&mut caller, out_ptr, out_cap, &bytes)
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "clear_subvoxel_grid",
            |mut caller: Caller<'_, DmodHostState>, bx: i32, by: i32, bz: i32| -> i32 {
                if caller.data_mut().subvoxel_grids.remove(&(bx, by, bz)).is_some() { 1 } else { 0 }
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "rebuild_subvoxel_mesh",
            |mut caller: Caller<'_, DmodHostState>, bx: i32, by: i32, bz: i32| -> i32 {
                let Some(grid) = caller.data_mut().subvoxel_grids.get_mut(&(bx, by, bz)) else { return 0; };
                grid.rebuild_mesh() as i32
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "get_subvoxel_mesh_quad_count",
            |caller: Caller<'_, DmodHostState>, bx: i32, by: i32, bz: i32| -> i32 {
                caller.data().subvoxel_grids.get(&(bx, by, bz)).map_or(0, |g| (g.cached_boxes.len() * 6) as i32)
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "set_block_collision_boxes",
            |mut caller: Caller<'_, DmodHostState>, bx: i32, by: i32, bz: i32, ptr: i32, box_count: i32| -> i32 {
                let cnt = (box_count.max(0) as usize).min(256);
                let mut raw = vec![0u8; cnt * 24];
                if cnt > 0 {
                    if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                        if mem.read(&caller, ptr as usize, &mut raw).is_err() {
                            return 0;
                        }
                    } else {
                        return 0;
                    }
                }
                let mut boxes = Vec::with_capacity(cnt);
                for i in 0..cnt {
                    let o = i * 24;
                    let b = [
                        f32::from_le_bytes(raw[o..o+4].try_into().unwrap_or([0; 4])),
                        f32::from_le_bytes(raw[o+4..o+8].try_into().unwrap_or([0; 4])),
                        f32::from_le_bytes(raw[o+8..o+12].try_into().unwrap_or([0; 4])),
                        f32::from_le_bytes(raw[o+12..o+16].try_into().unwrap_or([0; 4])),
                        f32::from_le_bytes(raw[o+16..o+20].try_into().unwrap_or([0; 4])),
                        f32::from_le_bytes(raw[o+20..o+24].try_into().unwrap_or([0; 4])),
                    ];
                    boxes.push(b);
                }
                caller.data_mut().custom_collision_boxes.insert((bx, by, bz), boxes);
                1
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "clear_block_collision_boxes",
            |mut caller: Caller<'_, DmodHostState>, bx: i32, by: i32, bz: i32| -> i32 {
                if caller.data_mut().custom_collision_boxes.remove(&(bx, by, bz)).is_some() { 1 } else { 0 }
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "get_block_collision_box_count",
            |caller: Caller<'_, DmodHostState>, bx: i32, by: i32, bz: i32| -> i32 {
                caller.data().custom_collision_boxes.get(&(bx, by, bz)).map_or(0, |v| v.len() as i32)
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "raycast_subvoxel_at_cursor",
            |mut caller: Caller<'_, DmodHostState>, max_dist: f32| -> i32 {
                let d = caller.data();
                let eye = [d.player_pos[0] as f32, d.player_pos[1] as f32 + 1.62, d.player_pos[2] as f32];
                let yaw = d.player_rot[0].to_radians();
                let pitch = d.player_rot[1].to_radians();
                let dir = [
                    -yaw.sin() * pitch.cos(),
                    -pitch.sin(),
                    yaw.cos() * pitch.cos(),
                ];
                let max_t = max_dist.clamp(0.5, 16.0);
                let mut best_t = max_t + 1.0;
                let mut best_hit = [0i32; 9];
                for (&(bx, by, bz), grid) in &d.subvoxel_grids {
                    let bmin = [bx as f32, by as f32, bz as f32];
                    let bmax = [bmin[0] + 1.0, bmin[1] + 1.0, bmin[2] + 1.0];
                    let mut tmin = 0.0f32;
                    let mut tmax = max_t;
                    let mut ok = true;
                    for a in 0..3 {
                        if dir[a].abs() < 1e-6 {
                            if eye[a] < bmin[a] || eye[a] > bmax[a] { ok = false; break; }
                        } else {
                            let inv = 1.0 / dir[a];
                            let mut t1 = (bmin[a] - eye[a]) * inv;
                            let mut t2 = (bmax[a] - eye[a]) * inv;
                            if t1 > t2 { std::mem::swap(&mut t1, &mut t2); }
                            tmin = tmin.max(t1);
                            tmax = tmax.min(t2);
                            if tmin > tmax { ok = false; break; }
                        }
                    }
                    if !ok || tmin > best_t { continue; }
                    let steps = ((tmax - tmin) * 32.0).ceil().clamp(1.0, 256.0) as usize;
                    for step in 0..=steps {
                        let t = tmin + (tmax - tmin) * (step as f32 / steps as f32);
                        if t >= best_t { break; }
                        let px = eye[0] + dir[0] * t - bmin[0];
                        let py = eye[1] + dir[1] * t - bmin[1];
                        let pz = eye[2] + dir[2] * t - bmin[2];
                        let sx = (px * 16.0).floor() as i32;
                        let sy = (py * 16.0).floor() as i32;
                        let sz = (pz * 16.0).floor() as i32;
                        if (0..16).contains(&sx) && (0..16).contains(&sy) && (0..16).contains(&sz) {
                            let idx = ((sy as usize) << 8) | ((sz as usize) << 4) | (sx as usize);
                            let st = grid.bits[idx];
                            if st != 0 {
                                let face = if dir[1].abs() >= dir[0].abs() && dir[1].abs() >= dir[2].abs() {
                                    if dir[1] > 0.0 { 0 } else { 1 }
                                } else if dir[2].abs() >= dir[0].abs() {
                                    if dir[2] > 0.0 { 2 } else { 3 }
                                } else if dir[0] > 0.0 {
                                    4
                                } else {
                                    5
                                };
                                best_t = t;
                                best_hit = [1, bx, by, bz, sx, sy, sz, face, i32::from(st)];
                                break;
                            }
                        }
                    }
                }
                caller.data_mut().last_subvoxel_hit = best_hit;
                best_hit[0]
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "get_subvoxel_hit_info",
            |mut caller: Caller<'_, DmodHostState>, out_ptr: i32| -> i32 {
                let hit = caller.data().last_subvoxel_hit;
                let mut raw = [0u8; 36];
                for i in 0..9 {
                    raw[i * 4..(i + 1) * 4].copy_from_slice(&hit[i].to_le_bytes());
                }
                write_guest_bytes(&mut caller, out_ptr, 36, &raw);
                hit[0]
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "register_menu_type",
            |mut caller: Caller<'_, DmodHostState>, id_ptr: i32, id_len: i32, slot_count: i32, cols: i32| -> i32 {
                let Some(id) = read_guest_str(&mut caller, id_ptr, id_len) else { return 0; };
                if id.is_empty() { return 0; }
                let sc = slot_count.clamp(1, 128) as usize;
                let c = cols.clamp(1, 12) as usize;
                caller.data_mut().registered_menus.insert(id, (sc, c));
                1
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "open_custom_menu",
            |mut caller: Caller<'_, DmodHostState>, id_ptr: i32, id_len: i32, title_ptr: i32, title_len: i32| -> i32 {
                let Some(id) = read_guest_str(&mut caller, id_ptr, id_len) else { return 0; };
                let title = read_guest_str(&mut caller, title_ptr, title_len).unwrap_or_else(|| id.clone());
                let (sc, cols) = caller.data().registered_menus.get(&id).copied().unwrap_or((27, 9));
                caller.data_mut().active_custom_menu = Some(DmodCustomMenu {
                    menu_id: id,
                    title,
                    cols,
                    slots: vec![DmodCustomMenuSlot::default(); sc],
                });
                1
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "close_custom_menu",
            |mut caller: Caller<'_, DmodHostState>| -> i32 {
                caller.data_mut().active_custom_menu = None;
                1
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "is_custom_menu_open",
            |caller: Caller<'_, DmodHostState>| -> i32 {
                if caller.data().active_custom_menu.is_some() { 1 } else { 0 }
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "set_custom_menu_slot",
            |mut caller: Caller<'_, DmodHostState>, slot_idx: i32, item_ptr: i32, item_len: i32, count: i32, argb: i32| -> i32 {
                let item_id = read_guest_str(&mut caller, item_ptr, item_len).unwrap_or_default();
                let Some(menu) = caller.data_mut().active_custom_menu.as_mut() else { return 0; };
                if slot_idx < 0 || (slot_idx as usize) >= menu.slots.len() { return 0; }
                menu.slots[slot_idx as usize] = DmodCustomMenuSlot {
                    item_id,
                    count: count.max(0),
                    argb: argb as u32,
                };
                1
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "get_custom_menu_slot",
            |mut caller: Caller<'_, DmodHostState>, slot_idx: i32, out_ptr: i32, out_cap: i32| -> i32 {
                let text = caller.data().active_custom_menu.as_ref().and_then(|m| {
                    m.slots.get(slot_idx as usize).map(|s| format!("{}|{}", s.item_id, s.count))
                });
                let Some(s) = text else { return 0; };
                write_guest_bytes(&mut caller, out_ptr, out_cap, s.as_bytes())
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "set_custom_menu_title",
            |mut caller: Caller<'_, DmodHostState>, title_ptr: i32, title_len: i32| -> i32 {
                let Some(title) = read_guest_str(&mut caller, title_ptr, title_len) else { return 0; };
                let Some(menu) = caller.data_mut().active_custom_menu.as_mut() else { return 0; };
                menu.title = title;
                1
            },
        );
        // ---- DiamondAPI v7: Full Generic Fabric/NeoForge 26.3 Non-Mixin Parity ----
        let _ = linker.func_wrap(
            module_name,
            "register_event_handler",
            |mut caller: Caller<'_, DmodHostState>, event_id: i32, priority: i32, _p_ptr: i32, _p_len: i32| -> i32 {
                caller.data_mut().event_priorities.insert(event_id, priority);
                1
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "set_event_cancelled",
            |mut caller: Caller<'_, DmodHostState>, cancelled: i32| {
                caller.data_mut().event_cancelled = cancelled != 0;
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "is_event_cancelled",
            |caller: Caller<'_, DmodHostState>| -> i32 {
                i32::from(caller.data().event_cancelled)
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "set_container_input_policy",
            |mut caller: Caller<'_, DmodHostState>, flags: i32| -> i32 {
                caller.data_mut().container_input_policy = flags as u32;
                1
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "register_custom_entity",
            |mut caller: Caller<'_, DmodHostState>, id_p: i32, id_l: i32, prop_p: i32, prop_l: i32| -> i32 {
                let Some(id) = read_guest_str(&mut caller, id_p, id_l) else { return 0; };
                let props = read_guest_str(&mut caller, prop_p, prop_l).unwrap_or_default();
                if id.is_empty() { return 0; }
                caller.data_mut().custom_entities.insert(id, props);
                1
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "register_custom_fluid",
            |mut caller: Caller<'_, DmodHostState>, id_p: i32, id_l: i32, prop_p: i32, prop_l: i32| -> i32 {
                let Some(id) = read_guest_str(&mut caller, id_p, id_l) else { return 0; };
                let props = read_guest_str(&mut caller, prop_p, prop_l).unwrap_or_default();
                if id.is_empty() { return 0; }
                caller.data_mut().custom_fluids.insert(id, props);
                1
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "register_fluid_interaction",
            |mut caller: Caller<'_, DmodHostState>, a_p: i32, a_l: i32, b_p: i32, b_l: i32, r_p: i32, r_l: i32| -> i32 {
                let Some(fa) = read_guest_str(&mut caller, a_p, a_l) else { return 0; };
                let Some(fb) = read_guest_str(&mut caller, b_p, b_l) else { return 0; };
                let res = read_guest_str(&mut caller, r_p, r_l).unwrap_or_default();
                if let Ok(mut hub) = caller.data().shared_registries.lock() {
                    hub.add_fluid_interaction(&fa, &fb, &res);
                }
                caller.data_mut().fluid_interactions.push((fa, fb, res));
                1
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "register_sound_event",
            |mut caller: Caller<'_, DmodHostState>, id_p: i32, id_l: i32| -> i32 {
                let Some(id) = read_guest_str(&mut caller, id_p, id_l) else { return 0; };
                if id.is_empty() { return 0; }
                caller.data_mut().custom_sounds.insert(id);
                1
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "register_particle_type",
            |mut caller: Caller<'_, DmodHostState>, id_p: i32, id_l: i32, _override_lim: i32| -> i32 {
                let Some(id) = read_guest_str(&mut caller, id_p, id_l) else { return 0; };
                if id.is_empty() { return 0; }
                caller.data_mut().custom_particles.insert(id);
                1
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "register_status_effect",
            |mut caller: Caller<'_, DmodHostState>, id_p: i32, id_l: i32, category: i32, color_rgb: i32| -> i32 {
                let Some(id) = read_guest_str(&mut caller, id_p, id_l) else { return 0; };
                if id.is_empty() { return 0; }
                caller.data_mut().custom_status_effects.insert(id, (category, color_rgb));
                1
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "register_custom_registry",
            |mut caller: Caller<'_, DmodHostState>, id_p: i32, id_l: i32, _sync: i32| -> i32 {
                let Some(id) = read_guest_str(&mut caller, id_p, id_l) else { return 0; };
                if id.is_empty() { return 0; }
                caller.data_mut().custom_registries.entry(id).or_default();
                1
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "registry_put",
            |mut caller: Caller<'_, DmodHostState>, r_p: i32, r_l: i32, e_p: i32, e_l: i32, j_p: i32, j_l: i32| -> i32 {
                let Some(reg) = read_guest_str(&mut caller, r_p, r_l) else { return 0; };
                let Some(ent) = read_guest_str(&mut caller, e_p, e_l) else { return 0; };
                let val = read_guest_str(&mut caller, j_p, j_l).unwrap_or_default();
                let owner = caller.data().mod_id.clone();
                if let Ok(mut hub) = caller.data().shared_registries.lock() {
                    let _ = hub.register_custom_registry(&reg, true);
                    let _ = hub.put_entry(&reg, &ent, &owner, &val);
                }
                caller.data_mut().custom_registries.entry(reg).or_default().insert(ent, val);
                1
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "registry_get",
            |mut caller: Caller<'_, DmodHostState>, r_p: i32, r_l: i32, e_p: i32, e_l: i32, out_p: i32, out_c: i32| -> i32 {
                let Some(reg) = read_guest_str(&mut caller, r_p, r_l) else { return -1; };
                let Some(ent) = read_guest_str(&mut caller, e_p, e_l) else { return -1; };
                let shared_found = caller
                    .data()
                    .shared_registries
                    .lock()
                    .ok()
                    .and_then(|hub| hub.get_entry(&reg, &ent).map(|e| e.metadata_json.clone()));
                let found = shared_found.or_else(|| caller.data().custom_registries.get(&reg).and_then(|m| m.get(&ent)).cloned());
                let Some(val) = found else { return -1; };
                write_guest_bytes(&mut caller, out_p, out_c, val.as_bytes())
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "register_data_map_json",
            |mut caller: Caller<'_, DmodHostState>, r_p: i32, r_l: i32, m_p: i32, m_l: i32, j_p: i32, j_l: i32| -> i32 {
                let Some(reg) = read_guest_str(&mut caller, r_p, r_l) else { return 0; };
                let Some(mid) = read_guest_str(&mut caller, m_p, m_l) else { return 0; };
                let json = read_guest_str(&mut caller, j_p, j_l).unwrap_or_default();
                if let Ok(mut hub) = caller.data().shared_registries.lock() {
                    hub.put_data_map(&reg, &mid, &json);
                }
                caller.data_mut().data_maps.insert(format!("{reg}:{mid}"), json);
                1
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "query_tag_contains",
            |mut caller: Caller<'_, DmodHostState>, r_p: i32, r_l: i32, t_p: i32, t_l: i32, e_p: i32, e_l: i32| -> i32 {
                let Some(reg) = read_guest_str(&mut caller, r_p, r_l) else { return 0; };
                let Some(tag) = read_guest_str(&mut caller, t_p, t_l) else { return 0; };
                let Some(ent) = read_guest_str(&mut caller, e_p, e_l) else { return 0; };
                let key_suffix = format!("tags/{reg}/{tag}.json");
                let hit = caller.data().data_pack_files.iter().any(|(p, b)| {
                    p.ends_with(&key_suffix) && std::str::from_utf8(b).is_ok_and(|t| t.contains(&ent))
                });
                i32::from(hit)
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "register_attachment_type",
            |mut caller: Caller<'_, DmodHostState>, id_p: i32, id_l: i32, _target: i32, _flags: i32| -> i32 {
                let Some(id) = read_guest_str(&mut caller, id_p, id_l) else { return 0; };
                if id.is_empty() { return 0; }
                caller.data_mut().attachments.entry(format!("__schema:{id}")).or_default();
                1
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "scoped_attachment_get",
            |mut caller: Caller<'_, DmodHostState>, kind: i32, target_id: i64, k_p: i32, k_l: i32, out_p: i32, out_c: i32| -> i32 {
                let Some(key) = read_guest_str(&mut caller, k_p, k_l) else { return -1; };
                let found = caller.data().scoped_attachments.get(&(kind, target_id, key)).cloned();
                let Some(val) = found else { return -1; };
                write_guest_bytes(&mut caller, out_p, out_c, val.as_bytes())
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "scoped_attachment_set",
            |mut caller: Caller<'_, DmodHostState>, kind: i32, target_id: i64, k_p: i32, k_l: i32, v_p: i32, v_l: i32| -> i32 {
                let Some(key) = read_guest_str(&mut caller, k_p, k_l) else { return 0; };
                let val = read_guest_str(&mut caller, v_p, v_l).unwrap_or_default();
                caller.data_mut().scoped_attachments.insert((kind, target_id, key), val);
                1
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "transfer_begin_tx",
            |caller: Caller<'_, DmodHostState>| -> i32 {
                caller
                    .data()
                    .shared_transfers
                    .lock()
                    .map_or(0, |mut tm| tm.begin_tx() as i32)
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "transfer_commit_tx",
            |caller: Caller<'_, DmodHostState>, tx_id: i32| -> i32 {
                caller
                    .data()
                    .shared_transfers
                    .lock()
                    .map_or(0, |mut tm| i32::from(tm.commit_tx(tx_id.max(0) as u64).is_ok()))
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "transfer_abort_tx",
            |caller: Caller<'_, DmodHostState>, tx_id: i32| {
                if let Ok(mut tm) = caller.data().shared_transfers.lock() {
                    let _ = tm.abort_tx(tx_id.max(0) as u64);
                }
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "transfer_move_resource",
            |mut caller: Caller<'_, DmodHostState>, tx_id: i32, _kind: i32, src: i64, dst: i64, rp: i32, rl: i32, max_amt: i64| -> i64 {
                let res_id = read_guest_str(&mut caller, rp, rl).unwrap_or_default();
                caller
                    .data()
                    .shared_transfers
                    .lock()
                    .map_or(0, |mut tm| {
                        tm.move_resource(
                            tx_id.max(0) as u64,
                            src,
                            dst,
                            &res_id,
                            max_amt.max(0) as u64,
                        )
                        .unwrap_or(0) as i64
                    })
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "register_capability_provider",
            |mut caller: Caller<'_, DmodHostState>, cap_kind: i32, t_p: i32, t_l: i32| -> i32 {
                let Some(target) = read_guest_str(&mut caller, t_p, t_l) else { return 0; };
                caller.data_mut().capability_providers.push((cap_kind, target));
                1
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "send_payload_to_player",
            |mut caller: Caller<'_, DmodHostState>, _pid: i32, c_p: i32, c_l: i32, d_p: i32, d_l: i32| -> i32 {
                let Some(ch) = read_guest_str(&mut caller, c_p, c_l) else { return 0; };
                let n = (d_l.max(0) as usize).min(65536);
                let mut buf = vec![0u8; n];
                if n > 0 {
                    if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                        if mem.read(&caller, d_p as usize, &mut buf).is_err() { return 0; }
                    } else { return 0; }
                }
                caller.data_mut().pending_payloads.push((ch, buf));
                1
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "send_payload_to_all",
            |mut caller: Caller<'_, DmodHostState>, c_p: i32, c_l: i32, d_p: i32, d_l: i32| -> i32 {
                let Some(ch) = read_guest_str(&mut caller, c_p, c_l) else { return 0; };
                let n = (d_l.max(0) as usize).min(65536);
                let mut buf = vec![0u8; n];
                if n > 0 {
                    if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                        if mem.read(&caller, d_p as usize, &mut buf).is_err() { return 0; }
                    } else { return 0; }
                }
                caller.data_mut().pending_payloads.push((ch, buf));
                1
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "send_payload_tracking_chunk",
            |mut caller: Caller<'_, DmodHostState>, _cx: i32, _cz: i32, c_p: i32, c_l: i32, d_p: i32, d_l: i32| -> i32 {
                let Some(ch) = read_guest_str(&mut caller, c_p, c_l) else { return 0; };
                let n = (d_l.max(0) as usize).min(65536);
                let mut buf = vec![0u8; n];
                if n > 0 {
                    if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                        if mem.read(&caller, d_p as usize, &mut buf).is_err() { return 0; }
                    } else { return 0; }
                }
                caller.data_mut().pending_payloads.push((ch, buf));
                1
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "send_payload_near",
            |mut caller: Caller<'_, DmodHostState>, _x: f64, _y: f64, _z: f64, _r: f64, c_p: i32, c_l: i32, d_p: i32, d_l: i32| -> i32 {
                let Some(ch) = read_guest_str(&mut caller, c_p, c_l) else { return 0; };
                let n = (d_l.max(0) as usize).min(65536);
                let mut buf = vec![0u8; n];
                if n > 0 {
                    if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                        if mem.read(&caller, d_p as usize, &mut buf).is_err() { return 0; }
                    } else { return 0; }
                }
                caller.data_mut().pending_payloads.push((ch, buf));
                1
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "hud_register_layer",
            |mut caller: Caller<'_, DmodHostState>, id_p: i32, id_l: i32, an_p: i32, an_l: i32, order: i32| -> i32 {
                let Some(id) = read_guest_str(&mut caller, id_p, id_l) else { return 0; };
                let anchor = read_guest_str(&mut caller, an_p, an_l).unwrap_or_else(|| "vanilla:hotbar".to_string());
                caller.data_mut().hud_layers.push((id, anchor, order));
                1
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "hud_push_scissor",
            |mut caller: Caller<'_, DmodHostState>, x: f32, y: f32, w: f32, h: f32| {
                caller.data_mut().hud_scissor_stack.push([x, y, w, h]);
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "hud_pop_scissor",
            |mut caller: Caller<'_, DmodHostState>| {
                caller.data_mut().hud_scissor_stack.pop();
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "register_block_color_provider",
            |mut caller: Caller<'_, DmodHostState>, id_p: i32, id_l: i32| -> i32 {
                let Some(id) = read_guest_str(&mut caller, id_p, id_l) else { return 0; };
                caller.data_mut().block_color_providers.insert(id);
                1
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "register_item_color_provider",
            |mut caller: Caller<'_, DmodHostState>, id_p: i32, id_l: i32| -> i32 {
                let Some(id) = read_guest_str(&mut caller, id_p, id_l) else { return 0; };
                caller.data_mut().item_color_providers.insert(id);
                1
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "set_transient_block",
            |mut caller: Caller<'_, DmodHostState>, x: i32, y: i32, z: i32, s_p: i32, s_l: i32, ttl_ms: i32| -> i32 {
                let Some(st) = read_guest_str(&mut caller, s_p, s_l) else { return 0; };
                caller.data_mut().transient_blocks.push((x, y, z, st, ttl_ms.max(50)));
                1
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "set_entity_post_effect",
            |mut caller: Caller<'_, DmodHostState>, id_p: i32, id_l: i32, enabled: i32| -> i32 {
                let Some(id) = read_guest_str(&mut caller, id_p, id_l) else { return 0; };
                caller.data_mut().entity_post_effects.insert(id, enabled != 0);
                1
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "register_keybind_ex",
            |mut caller: Caller<'_, DmodHostState>, id_p: i32, id_l: i32, lb_p: i32, lb_l: i32, c_p: i32, c_l: i32, code: i32, _mods: i32, _ctx: i32| -> i32 {
                let Some(id) = read_guest_str(&mut caller, id_p, id_l) else { return 0; };
                let lbl = read_guest_str(&mut caller, lb_p, lb_l).unwrap_or_else(|| id.clone());
                let cat = read_guest_str(&mut caller, c_p, c_l).unwrap_or_else(|| "key.categories.misc".to_string());
                caller.data_mut().keybinds.push((id, lbl, cat, code));
                1
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "set_text_input_focus",
            |mut caller: Caller<'_, DmodHostState>, active: i32| {
                caller.data_mut().ime_focus_wanted = active != 0;
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "register_config_entry",
            |mut caller: Caller<'_, DmodHostState>, k_p: i32, k_l: i32, _kind: i32, d_p: i32, d_l: i32, _min: f64, _max: f64, _flags: i32| -> i32 {
                let Some(k) = read_guest_str(&mut caller, k_p, k_l) else { return 0; };
                let def = read_guest_str(&mut caller, d_p, d_l).unwrap_or_default();
                caller.data_mut().typed_configs.entry(k).or_insert(def);
                1
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "config_get_str",
            |mut caller: Caller<'_, DmodHostState>, k_p: i32, k_l: i32, out_p: i32, out_c: i32| -> i32 {
                let Some(k) = read_guest_str(&mut caller, k_p, k_l) else { return -1; };
                let found = caller.data().typed_configs.get(&k).cloned();
                let Some(val) = found else { return -1; };
                write_guest_bytes(&mut caller, out_p, out_c, val.as_bytes())
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "config_set_str",
            |mut caller: Caller<'_, DmodHostState>, k_p: i32, k_l: i32, v_p: i32, v_l: i32| -> i32 {
                let Some(k) = read_guest_str(&mut caller, k_p, k_l) else { return 0; };
                let val = read_guest_str(&mut caller, v_p, v_l).unwrap_or_default();
                let state = caller.data_mut();
                state.typed_configs.insert(k, val);
                if let Some(ref path) = state.config_file {
                    if let Some(parent) = path.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    if let Ok(json) = serde_json::to_string_pretty(&state.typed_configs) {
                        let _ = std::fs::write(path, json);
                    }
                }
                1
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "register_command_schema",
            |mut caller: Caller<'_, DmodHostState>, side: i32, j_p: i32, j_l: i32| -> i32 {
                let Some(json) = read_guest_str(&mut caller, j_p, j_l) else { return 0; };
                caller.data_mut().command_schemas.push((side, json));
                1
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "check_permission",
            |_caller: Caller<'_, DmodHostState>, _entity_id: i32, _n_p: i32, _n_l: i32, default_op: i32| -> i32 {
                i32::from(default_op <= 0)
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "register_loot_modifier",
            |mut caller: Caller<'_, DmodHostState>, id_p: i32, id_l: i32, pat_p: i32, pat_l: i32, j_p: i32, j_l: i32| -> i32 {
                let Some(id) = read_guest_str(&mut caller, id_p, id_l) else { return 0; };
                let pat = read_guest_str(&mut caller, pat_p, pat_l).unwrap_or_default();
                let json = read_guest_str(&mut caller, j_p, j_l).unwrap_or_default();
                let owner = caller.data().mod_id.clone();
                if let Ok(mut hub) = caller.data().shared_registries.lock() {
                    hub.add_loot_modifier(&id, &owner, &pat, &json);
                }
                caller.data_mut().loot_modifiers.insert(id, (pat, json));
                1
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "register_biome_modifier",
            |mut caller: Caller<'_, DmodHostState>, id_p: i32, id_l: i32, j_p: i32, j_l: i32| -> i32 {
                let Some(id) = read_guest_str(&mut caller, id_p, id_l) else { return 0; };
                let json = read_guest_str(&mut caller, j_p, j_l).unwrap_or_default();
                let owner = caller.data().mod_id.clone();
                if let Ok(mut hub) = caller.data().shared_registries.lock() {
                    hub.add_biome_modifier(&id, &owner, &json);
                }
                caller.data_mut().biome_modifiers.insert(id, json);
                1
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "get_custom_metadata",
            |mut caller: Caller<'_, DmodHostState>, key_ptr: i32, key_len: i32, out_ptr: i32, out_cap: i32| -> i32 {
                if caller.data().custom_metadata.is_null() {
                    return 0;
                }
                let val_opt = if key_len <= 0 {
                    Some(caller.data().custom_metadata.clone())
                } else {
                    let Some(key) = read_guest_str(&mut caller, key_ptr, key_len) else {
                        return 0;
                    };
                    let meta = &caller.data().custom_metadata;
                    if let Some(direct) = meta.get(&key) {
                        Some(direct.clone())
                    } else {
                        let mut cur = meta;
                        let mut found = true;
                        for seg in key.split('.') {
                            if let Some(next) = cur.get(seg) {
                                cur = next;
                            } else {
                                found = false;
                                break;
                            }
                        }
                        if found { Some(cur.clone()) } else { None }
                    }
                };
                let Some(val) = val_opt else {
                    return 0;
                };
                if val.is_null() {
                    return 0;
                }
                let serialized = match val {
                    serde_json::Value::String(s) => s,
                    other => other.to_string(),
                };
                write_guest_bytes(&mut caller, out_ptr, out_cap, serialized.as_bytes())
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "register_event_handler_ex",
            |mut caller: Caller<'_, DmodHostState>, event_id: i32, priority: i32, receive_cancelled: i32, p_ptr: i32, p_len: i32| -> i32 {
                let phase = read_guest_str(&mut caller, p_ptr, p_len).unwrap_or_else(|| "normal".to_string());
                let d = caller.data_mut();
                d.event_priorities.insert(event_id, priority);
                d.event_subscriptions.insert(event_id, (priority, receive_cancelled != 0, phase));
                1
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "hook_get_f32",
            |caller: Caller<'_, DmodHostState>, idx: i32| -> f32 {
                let i = idx.clamp(0, 7) as usize;
                caller.data().active_hook.as_ref().map_or(0.0, |h| h.f32_params[i])
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "hook_set_f32",
            |mut caller: Caller<'_, DmodHostState>, idx: i32, val: f32| -> i32 {
                let i = idx.clamp(0, 7) as usize;
                if let Some(h) = caller.data_mut().active_hook.as_mut() {
                    h.f32_params[i] = val;
                    1
                } else {
                    0
                }
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "hook_get_i32",
            |caller: Caller<'_, DmodHostState>, idx: i32| -> i32 {
                let i = idx.clamp(0, 7) as usize;
                caller.data().active_hook.as_ref().map_or(0, |h| h.i32_params[i])
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "hook_set_i32",
            |mut caller: Caller<'_, DmodHostState>, idx: i32, val: i32| -> i32 {
                let i = idx.clamp(0, 7) as usize;
                if let Some(h) = caller.data_mut().active_hook.as_mut() {
                    h.i32_params[i] = val;
                    1
                } else {
                    0
                }
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "hook_set_tristate",
            |mut caller: Caller<'_, DmodHostState>, state: i32| -> i32 {
                if let Some(h) = caller.data_mut().active_hook.as_mut() {
                    h.tri_state = super::dmod_events::TriState::from_i32(state);
                    1
                } else {
                    0
                }
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "hook_get_tristate",
            |caller: Caller<'_, DmodHostState>| -> i32 {
                caller.data().active_hook.as_ref().map_or(0, |h| h.tri_state.as_i32())
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "hook_collect_str",
            |mut caller: Caller<'_, DmodHostState>, ptr: i32, len: i32| -> i32 {
                let Some(val) = read_guest_str(&mut caller, ptr, len) else { return 0; };
                if let Some(h) = caller.data_mut().active_hook.as_mut() {
                    if h.collected_strings.len() < 256 {
                        h.collected_strings.push(val);
                    }
                    1
                } else {
                    0
                }
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "hook_claim",
            |mut caller: Caller<'_, DmodHostState>| -> i32 {
                let mod_id = caller.data().mod_id.clone();
                if let Some(h) = caller.data_mut().active_hook.as_mut() {
                    i32::from(h.try_claim(&mod_id))
                } else {
                    0
                }
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "transfer_set_pool",
            |mut caller: Caller<'_, DmodHostState>, pool_id: i64, capacity: i64, rp: i32, rl: i32, amount: i64| -> i32 {
                let res_id = read_guest_str(&mut caller, rp, rl).unwrap_or_default();
                if let Ok(mut tm) = caller.data().shared_transfers.lock() {
                    let cap = capacity.max(0) as u64;
                    let pool = tm.storages.entry(pool_id).or_insert_with(|| super::dmod_data_net::ResourcePool::new(cap));
                    pool.capacity = cap;
                    if !res_id.is_empty() {
                        pool.set_amount(res_id, amount.max(0) as u64);
                    }
                    1
                } else {
                    0
                }
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "submit_world_quads",
            |mut caller: Caller<'_, DmodHostState>, render_layer: i32, verts_ptr: i32, vert_count: i32, tex_p: i32, tex_l: i32| -> i32 {
                let tex = read_guest_str(&mut caller, tex_p, tex_l).unwrap_or_default();
                let cnt = (vert_count.max(0) as usize).min(16384);
                let mut raw = vec![0u8; cnt * 36];
                if cnt > 0 {
                    if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                        if mem.read(&caller, verts_ptr as usize, &mut raw).is_err() {
                            return 0;
                        }
                    } else {
                        return 0;
                    }
                }
                let mut verts = Vec::with_capacity(cnt);
                for i in 0..cnt {
                    let o = i * 36;
                    let mut v = [0.0f32; 9];
                    for k in 0..9 {
                        let s0 = o + k * 4;
                        v[k] = f32::from_le_bytes(raw[s0..s0 + 4].try_into().unwrap_or([0; 4]));
                    }
                    verts.push(v);
                }
                caller
                    .data()
                    .shared_render
                    .lock()
                    .map_or(0, |mut hub| i32::from(hub.submit_world_quads(super::dmod_render::WorldQuadBatch {
                        render_layer,
                        texture: tex,
                        vertices: verts,
                    })))
            },
        );
        let _ = linker.func_wrap(
            module_name,
            "reload_dynamic_registries",
            |caller: Caller<'_, DmodHostState>| -> i32 {
                if let Ok(mut hub) = caller.data().shared_registries.lock() {
                    hub.reload_dynamic_registries();
                    1
                } else {
                    0
                }
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "screen_register_menu_entry",
            |mut caller: Caller<'_, DmodHostState>,
             screen_ptr: i32,
             screen_len: i32,
             id_ptr: i32,
             id_len: i32,
             label_ptr: i32,
             label_len: i32,
             cb_ptr: i32,
             cb_len: i32|
             -> i32 {
                let Some(screen) = read_guest_str(&mut caller, screen_ptr, screen_len) else {
                    return 0;
                };
                let Some(id) = read_guest_str(&mut caller, id_ptr, id_len) else {
                    return 0;
                };
                let Some(label) = read_guest_str(&mut caller, label_ptr, label_len) else {
                    return 0;
                };
                let Some(callback) = read_guest_str(&mut caller, cb_ptr, cb_len) else {
                    return 0;
                };
                let owner_mod = caller.data().mod_id.clone();
                let screen_norm = screen.trim().to_ascii_lowercase();
                if screen_norm.is_empty() || id.trim().is_empty() || label.trim().is_empty() {
                    return 0;
                }
                horizon_hooks::pages::register_dynamic_menu_entry(
                    horizon_hooks::pages::DynamicMenuEntry {
                        id,
                        owner_mod,
                        screen: screen_norm,
                        label,
                        callback,
                        order: 0,
                    },
                );
                1
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "vfs_list_dir",
            |mut caller: Caller<'_, DmodHostState>,
             path_ptr: i32,
             path_len: i32,
             out_ptr: i32,
             out_cap: i32|
             -> i32 {
                let Some(rel) = read_guest_str(&mut caller, path_ptr, path_len) else {
                    return -1;
                };
                let Some(game_dir) = caller.data().parity.game_dir.clone() else {
                    return -1;
                };
                let Some(target) = resolve_sandboxed_vfs_path(&game_dir, &rel) else {
                    return -1;
                };
                let Ok(read_dir) = std::fs::read_dir(&target) else {
                    return -1;
                };
                let mut entries: Vec<String> = Vec::new();
                for entry in read_dir.flatten() {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if entry.path().is_dir() {
                        entries.push(format!("{name}/"));
                    } else {
                        entries.push(name);
                    }
                    if entries.len() >= 1024 {
                        break;
                    }
                }
                entries.sort();
                let Ok(json) = serde_json::to_string(&entries) else {
                    return -1;
                };
                write_guest_bytes(&mut caller, out_ptr, out_cap, json.as_bytes())
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "vfs_open_archive",
            |mut caller: Caller<'_, DmodHostState>, path_ptr: i32, path_len: i32| -> i32 {
                let Some(rel) = read_guest_str(&mut caller, path_ptr, path_len) else {
                    return -1;
                };
                let Some(game_dir) = caller.data().parity.game_dir.clone() else {
                    return -1;
                };
                if caller.data().vfs_archives.len() >= 16 {
                    return -1;
                }
                let Some(target) = resolve_sandboxed_vfs_path(&game_dir, &rel) else {
                    return -1;
                };
                let Ok(meta) = std::fs::metadata(&target) else {
                    return -1;
                };
                if !meta.is_file() || meta.len() > 64 * 1024 * 1024 {
                    return -1;
                }
                let Ok(bytes) = std::fs::read(&target) else {
                    return -1;
                };
                if zip::ZipArchive::new(std::io::Cursor::new(bytes.as_slice())).is_err() {
                    return -1;
                }
                let data = caller.data_mut();
                let handle = data.vfs_next_handle;
                data.vfs_next_handle = data.vfs_next_handle.saturating_add(1).max(1);
                data.vfs_archives.insert(handle, bytes);
                handle
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "vfs_archive_list",
            |mut caller: Caller<'_, DmodHostState>, handle: i32, out_ptr: i32, out_cap: i32| -> i32 {
                let Some(bytes) = caller.data().vfs_archives.get(&handle).cloned() else {
                    return -1;
                };
                let Ok(mut archive) = zip::ZipArchive::new(std::io::Cursor::new(bytes.as_slice())) else {
                    return -1;
                };
                let mut names: Vec<String> = Vec::new();
                for i in 0..archive.len().min(4096) {
                    if let Ok(entry) = archive.by_index(i) {
                        if let Ok(name) = entry.name() {
                            names.push(name.into_owned());
                        }
                    }
                }
                let Ok(json) = serde_json::to_string(&names) else {
                    return -1;
                };
                write_guest_bytes(&mut caller, out_ptr, out_cap, json.as_bytes())
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "vfs_archive_read",
            |mut caller: Caller<'_, DmodHostState>,
             handle: i32,
             entry_ptr: i32,
             entry_len: i32,
             out_ptr: i32,
             out_cap: i32|
             -> i32 {
                if out_cap <= 0 {
                    return -1;
                }
                let Some(raw_entry) = read_guest_str(&mut caller, entry_ptr, entry_len) else {
                    return -1;
                };
                let entry_name = super::dmod_loader::normalize_rel_path(&raw_entry);
                if !super::dmod_loader::is_safe_rel_path(&entry_name) {
                    return -1;
                }
                let Some(bytes) = caller.data().vfs_archives.get(&handle).cloned() else {
                    return -1;
                };
                let Ok(mut archive) = zip::ZipArchive::new(std::io::Cursor::new(bytes.as_slice())) else {
                    return -1;
                };
                let Ok(file) = archive.by_name(&entry_name) else {
                    return -1;
                };
                let max_read = (out_cap as usize).min(16 * 1024 * 1024);
                let mut out_buf = Vec::new();
                if std::io::Read::read_to_end(&mut std::io::Read::take(file, max_read as u64), &mut out_buf).is_err() {
                    return -1;
                }
                write_guest_bytes(&mut caller, out_ptr, out_cap, &out_buf)
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "vfs_close_archive",
            |mut caller: Caller<'_, DmodHostState>, handle: i32| -> i32 {
                i32::from(caller.data_mut().vfs_archives.remove(&handle).is_some())
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "gfx_get_capabilities",
            |mut caller: Caller<'_, DmodHostState>, out_ptr: i32, out_cap: i32| -> i32 {
                let json = caller
                    .data()
                    .shared_render
                    .lock()
                    .map(|hub| hub.capabilities_json().to_string())
                    .unwrap_or_default();
                write_guest_bytes(&mut caller, out_ptr, out_cap, json.as_bytes())
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "gfx_register_pipeline_provider",
            |mut caller: Caller<'_, DmodHostState>,
             id_ptr: i32,
             id_len: i32,
             kind_ptr: i32,
             kind_len: i32,
             priority: i32|
             -> i32 {
                let Some(id) = read_guest_str(&mut caller, id_ptr, id_len) else {
                    return 0;
                };
                let Some(kind) = read_guest_str(&mut caller, kind_ptr, kind_len) else {
                    return 0;
                };
                let owner_mod = caller.data().mod_id.clone();
                if let Ok(mut hub) = caller.data().shared_render.lock() {
                    hub.register_pipeline_provider(super::dmod_render::PipelineProviderDef {
                        id,
                        owner_mod,
                        kind,
                        priority,
                    });
                    1
                } else {
                    0
                }
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "gfx_register_pass_hook",
            |mut caller: Caller<'_, DmodHostState>,
             pass_ptr: i32,
             pass_len: i32,
             stage: i32,
             cb_ptr: i32,
             cb_len: i32|
             -> i32 {
                let Some(pass_name) = read_guest_str(&mut caller, pass_ptr, pass_len) else {
                    return 0;
                };
                let Some(callback) = read_guest_str(&mut caller, cb_ptr, cb_len) else {
                    return 0;
                };
                let owner_mod = caller.data().mod_id.clone();
                let id = format!("{owner_mod}:{pass_name}:{stage}:{callback}");
                if let Ok(mut hub) = caller.data().shared_render.lock() {
                    hub.register_pass_hook(super::dmod_render::PassHookDef {
                        id,
                        owner_mod,
                        pass_name,
                        stage,
                        callback,
                    });
                    1
                } else {
                    0
                }
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "gfx_read_frame_uniforms",
            |mut caller: Caller<'_, DmodHostState>, out_ptr: i32, out_cap: i32| -> i32 {
                let json = caller
                    .data()
                    .shared_render
                    .lock()
                    .map(|hub| hub.frame_uniforms_json())
                    .unwrap_or_default();
                write_guest_bytes(&mut caller, out_ptr, out_cap, json.as_bytes())
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "hud_draw_render_target",
            |mut caller: Caller<'_, DmodHostState>,
             target_ptr: i32,
             target_len: i32,
             x: f32,
             y: f32,
             w: f32,
             h: f32,
             alpha: f32|
             -> i32 {
                let Some(target_id) = read_guest_str(&mut caller, target_ptr, target_len) else {
                    return 0;
                };
                if let Ok(mut hub) = caller.data().shared_render.lock() {
                    hub.push_hud_render_target(super::dmod_render::HudRenderTargetDraw {
                        target_id,
                        x,
                        y,
                        w,
                        h,
                        alpha: alpha.clamp(0.0, 1.0),
                    });
                    1
                } else {
                    0
                }
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "get_entrypoint_providers",
            |mut caller: Caller<'_, DmodHostState>,
             key_ptr: i32,
             key_len: i32,
             out_ptr: i32,
             out_cap: i32|
             -> i32 {
                let Some(key) = read_guest_str(&mut caller, key_ptr, key_len) else {
                    return 0;
                };
                let list: Vec<serde_json::Value> = caller
                    .data()
                    .entrypoint_providers
                    .get(&key)
                    .map(|items| {
                        items
                            .iter()
                            .map(|(m, e)| serde_json::json!({"mod_id": m, "export": e}))
                            .collect()
                    })
                    .unwrap_or_default();
                let Ok(json) = serde_json::to_string(&list) else {
                    return 0;
                };
                write_guest_bytes(&mut caller, out_ptr, out_cap, json.as_bytes())
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "invoke_mod_entrypoint",
            |mut caller: Caller<'_, DmodHostState>,
             mod_ptr: i32,
             mod_len: i32,
             ep_ptr: i32,
             ep_len: i32,
             payload_ptr: i32,
             payload_len: i32|
             -> i32 {
                let Some(target_mod) = read_guest_str(&mut caller, mod_ptr, mod_len) else {
                    return 0;
                };
                let Some(export_name) = read_guest_str(&mut caller, ep_ptr, ep_len) else {
                    return 0;
                };
                let payload = if payload_ptr > 0 && payload_len > 0 {
                    read_guest_str(&mut caller, payload_ptr, payload_len).unwrap_or_default()
                } else {
                    String::new()
                };
                let data = caller.data_mut();
                if !data.loaded_mod_ids.contains(&target_mod) {
                    return 0;
                }
                if data.pending_entrypoint_invocations.len() >= 128 {
                    return 0;
                }
                data.pending_entrypoint_invocations
                    .push((target_mod, export_name, payload));
                1
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "dmod_list_self_assets",
            |mut caller: Caller<'_, DmodHostState>, out_ptr: i32, out_cap: i32| -> i32 {
                let Some(archive_path) = caller.data().dmod_archive_path.clone() else {
                    return -1;
                };
                let mut names: Vec<String> = Vec::new();
                if archive_path.is_dir() {
                    let mut stack = vec![archive_path.clone()];
                    while let Some(dir) = stack.pop() {
                        if names.len() >= 4096 {
                            break;
                        }
                        if let Ok(entries) = std::fs::read_dir(&dir) {
                            for entry in entries.flatten() {
                                if names.len() >= 4096 {
                                    break;
                                }
                                let p = entry.path();
                                if p.is_dir() {
                                    stack.push(p);
                                } else if let Ok(rel) = p.strip_prefix(&archive_path) {
                                    let norm = rel.to_string_lossy().replace('\\', "/");
                                    names.push(norm);
                                }
                            }
                        }
                    }
                    names.sort();
                } else if archive_path.is_file() {
                    let Ok(file) = std::fs::File::open(&archive_path) else {
                        return -1;
                    };
                    let Ok(mut archive) = zip::ZipArchive::new(file) else {
                        return -1;
                    };
                    for i in 0..archive.len().min(4096) {
                        if let Ok(entry) = archive.by_index(i) {
                            if let Ok(name) = entry.name() {
                                names.push(name.into_owned());
                            }
                        }
                    }
                } else {
                    return -1;
                }
                let Ok(json) = serde_json::to_string(&names) else {
                    return -1;
                };
                write_guest_bytes(&mut caller, out_ptr, out_cap, json.as_bytes())
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "dmod_read_self_asset",
            |mut caller: Caller<'_, DmodHostState>,
             path_ptr: i32,
             path_len: i32,
             out_ptr: i32,
             out_cap: i32|
             -> i32 {
                if out_cap <= 0 {
                    return -1;
                }
                let Some(raw_entry) = read_guest_str(&mut caller, path_ptr, path_len) else {
                    return -1;
                };
                let entry_name = super::dmod_loader::normalize_rel_path(&raw_entry);
                if !super::dmod_loader::is_safe_rel_path(&entry_name) {
                    return -1;
                }
                let Some(archive_path) = caller.data().dmod_archive_path.clone() else {
                    return -1;
                };
                let max_read = (out_cap as usize).min(16 * 1024 * 1024);
                let mut out_buf = Vec::new();
                if archive_path.is_dir() {
                    let target = archive_path.join(&entry_name);
                    let Ok(file) = std::fs::File::open(&target) else {
                        return -1;
                    };
                    if std::io::Read::read_to_end(
                        &mut std::io::Read::take(file, max_read as u64),
                        &mut out_buf,
                    )
                    .is_err()
                    {
                        return -1;
                    }
                } else if archive_path.is_file() {
                    let Ok(file) = std::fs::File::open(&archive_path) else {
                        return -1;
                    };
                    let Ok(mut archive) = zip::ZipArchive::new(file) else {
                        return -1;
                    };
                    let Ok(entry) = archive.by_name(&entry_name) else {
                        return -1;
                    };
                    if std::io::Read::read_to_end(
                        &mut std::io::Read::take(entry, max_read as u64),
                        &mut out_buf,
                    )
                    .is_err()
                    {
                        return -1;
                    }
                } else {
                    return -1;
                }
                write_guest_bytes(&mut caller, out_ptr, out_cap, &out_buf)
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "dmod_register_settings_page",
            |mut caller: Caller<'_, DmodHostState>,
             page_id_ptr: i32,
             page_id_len: i32,
             title_ptr: i32,
             title_len: i32,
             icon_ptr: i32,
             icon_len: i32|
             -> i32 {
                let Some(page_id) = read_guest_str(&mut caller, page_id_ptr, page_id_len) else {
                    return 0;
                };
                let Some(title) = read_guest_str(&mut caller, title_ptr, title_len) else {
                    return 0;
                };
                let page_id = page_id.trim().to_string();
                let title = title.trim().to_string();
                if page_id.is_empty() || title.is_empty() {
                    return 0;
                }
                let icon = if icon_ptr > 0 && icon_len > 0 {
                    read_guest_str(&mut caller, icon_ptr, icon_len)
                        .unwrap_or_default()
                        .trim()
                        .to_string()
                } else {
                    String::new()
                };
                super::dmod_parity::record_runtime_settings_page(
                    caller.data_mut(),
                    super::dmod_parity::ParitySettingsPage {
                        id: page_id,
                        title,
                        icon,
                    },
                );
                1
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "set_shader_pack",
            |mut caller: Caller<'_, DmodHostState>, name_ptr: i32, name_len: i32| -> i32 {
                let name = if name_len == 0 {
                    String::new()
                } else {
                    let Some(s) = read_guest_str(&mut caller, name_ptr, name_len) else {
                        return 0;
                    };
                    s.trim().to_string()
                };
                if name.contains("..") || name.contains('\\') || name.starts_with('/') {
                    return 0;
                }
                let data = caller.data_mut();
                data.pending_shader_pack_change = Some(name.clone());
                data.active_shader_pack = name;
                1
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "reload_shader_pack",
            |mut caller: Caller<'_, DmodHostState>| -> i32 {
                caller.data_mut().pending_shader_reload = true;
                1
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "get_active_shader_pack",
            |mut caller: Caller<'_, DmodHostState>, out_ptr: i32, out_cap: i32| -> i32 {
                let active = caller.data().active_shader_pack.clone();
                if active.is_empty() {
                    return 0;
                }
                write_guest_bytes(&mut caller, out_ptr, out_cap, active.as_bytes())
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "set_shader_option",
            |mut caller: Caller<'_, DmodHostState>,
             pack_ptr: i32,
             pack_len: i32,
             key_ptr: i32,
             key_len: i32,
             val_ptr: i32,
             val_len: i32|
             -> i32 {
                let Some(pack) = read_guest_str(&mut caller, pack_ptr, pack_len) else {
                    return 0;
                };
                let Some(key) = read_guest_str(&mut caller, key_ptr, key_len) else {
                    return 0;
                };
                let val = if val_len == 0 {
                    String::new()
                } else {
                    let Some(v) = read_guest_str(&mut caller, val_ptr, val_len) else {
                        return 0;
                    };
                    v
                };
                let pack = pack.trim();
                let key = key.trim();
                if pack.is_empty()
                    || key.is_empty()
                    || pack.contains("..")
                    || pack.contains('/')
                    || pack.contains('\\')
                    || key.contains('\n')
                    || key.contains('\r')
                    || key.contains('=')
                    || val.contains('\n')
                    || val.contains('\r')
                {
                    return 0;
                }
                let Some(game_dir) = caller.data().parity.game_dir.clone() else {
                    return 0;
                };
                let dir = horizon_client::shader_pack_list::effective_dir(
                    &game_dir.join(horizon_client::shader_pack_list::DIR),
                );
                if std::fs::create_dir_all(&dir).is_err() {
                    return 0;
                }
                let file = dir.join(horizon_shaders::chosen_file(pack));
                let mut chosen = std::fs::read_to_string(&file)
                    .map(|text| horizon_shaders::parse_chosen(&text))
                    .unwrap_or_default();
                if val.is_empty() {
                    chosen.remove(key);
                } else {
                    chosen.insert(key.to_string(), val);
                }
                let write_res = if chosen.is_empty() {
                    std::fs::remove_file(&file).or_else(|e| match e.kind() {
                        std::io::ErrorKind::NotFound => Ok(()),
                        _ => Err(e),
                    })
                } else {
                    std::fs::write(&file, horizon_shaders::chosen_text(&chosen))
                };
                i32::from(write_res.is_ok())
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "get_shader_option",
            |mut caller: Caller<'_, DmodHostState>,
             pack_ptr: i32,
             pack_len: i32,
             key_ptr: i32,
             key_len: i32,
             out_ptr: i32,
             out_cap: i32|
             -> i32 {
                let Some(pack) = read_guest_str(&mut caller, pack_ptr, pack_len) else {
                    return 0;
                };
                let Some(key) = read_guest_str(&mut caller, key_ptr, key_len) else {
                    return 0;
                };
                let pack = pack.trim();
                let key = key.trim();
                if pack.is_empty()
                    || key.is_empty()
                    || pack.contains("..")
                    || pack.contains('/')
                    || pack.contains('\\')
                {
                    return 0;
                }
                let Some(game_dir) = caller.data().parity.game_dir.clone() else {
                    return 0;
                };
                let file = horizon_client::shader_pack_list::effective_dir(
                    &game_dir.join(horizon_client::shader_pack_list::DIR),
                )
                .join(horizon_shaders::chosen_file(pack));
                let Ok(text) = std::fs::read_to_string(&file) else {
                    return 0;
                };
                let chosen = horizon_shaders::parse_chosen(&text);
                let Some(val) = chosen.get(key) else {
                    return 0;
                };
                write_guest_bytes(&mut caller, out_ptr, out_cap, val.as_bytes())
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "list_shader_packs",
            |mut caller: Caller<'_, DmodHostState>, out_ptr: i32, out_cap: i32| -> i32 {
                let Some(game_dir) = caller.data().parity.game_dir.clone() else {
                    return 0;
                };
                let dir = horizon_client::shader_pack_list::effective_dir(
                    &game_dir.join(horizon_client::shader_pack_list::DIR),
                );
                let mut names: Vec<String> = std::fs::read_dir(&dir)
                    .ok()
                    .into_iter()
                    .flatten()
                    .filter_map(|e| e.ok())
                    .filter_map(|e| {
                        let name = e.file_name().to_string_lossy().into_owned();
                        if name.starts_with('.') || name.ends_with(".txt") || name.ends_with(".properties") {
                            return None;
                        }
                        if e.path().is_dir() || name.to_ascii_lowercase().ends_with(".zip") {
                            Some(name)
                        } else {
                            None
                        }
                    })
                    .collect();
                names.sort();
                let json = serde_json::to_string(&names).unwrap_or_else(|_| "[]".to_string());
                write_guest_bytes(&mut caller, out_ptr, out_cap, json.as_bytes())
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "get_shader_pack_options_json",
            |mut caller: Caller<'_, DmodHostState>,
             pack_ptr: i32,
             pack_len: i32,
             out_ptr: i32,
             out_cap: i32|
             -> i32 {
                let Some(pack) = read_guest_str(&mut caller, pack_ptr, pack_len) else {
                    return 0;
                };
                let pack = pack.trim();
                if pack.is_empty() || pack.contains("..") || pack.contains('/') || pack.contains('\\') {
                    return 0;
                }
                let Some(game_dir) = caller.data().parity.game_dir.clone() else {
                    return 0;
                };
                let file = horizon_client::shader_pack_list::effective_dir(
                    &game_dir.join(horizon_client::shader_pack_list::DIR),
                )
                .join(horizon_shaders::chosen_file(pack));
                let chosen = std::fs::read_to_string(&file)
                    .map(|text| horizon_shaders::parse_chosen(&text))
                    .unwrap_or_default();
                let json = serde_json::to_string(&chosen).unwrap_or_else(|_| "{}".to_string());
                write_guest_bytes(&mut caller, out_ptr, out_cap, json.as_bytes())
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "object_share_set",
            |mut caller: Caller<'_, DmodHostState>,
             k_ptr: i32,
             k_len: i32,
             v_ptr: i32,
             v_len: i32|
             -> i32 {
                let Some(k) = read_guest_str(&mut caller, k_ptr, k_len) else {
                    return 0;
                };
                let v = if v_len <= 0 {
                    String::new()
                } else {
                    read_guest_str(&mut caller, v_ptr, v_len).unwrap_or_default()
                };
                let ok = global_object_share()
                    .lock()
                    .map(|mut s| s.set(k, v).is_ok())
                    .unwrap_or(false);
                i32::from(ok)
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "object_share_get",
            |mut caller: Caller<'_, DmodHostState>,
             k_ptr: i32,
             k_len: i32,
             out_ptr: i32,
             out_cap: i32|
             -> i32 {
                let Some(k) = read_guest_str(&mut caller, k_ptr, k_len) else {
                    return 0;
                };
                let val = global_object_share()
                    .lock()
                    .ok()
                    .and_then(|s| s.get(&k).map(str::to_string));
                let Some(v) = val else {
                    return 0;
                };
                write_guest_bytes(&mut caller, out_ptr, out_cap, v.as_bytes())
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "object_share_has",
            |mut caller: Caller<'_, DmodHostState>, k_ptr: i32, k_len: i32| -> i32 {
                let Some(k) = read_guest_str(&mut caller, k_ptr, k_len) else {
                    return 0;
                };
                let has = global_object_share()
                    .lock()
                    .map(|s| s.contains(&k))
                    .unwrap_or(false);
                i32::from(has)
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "hook_register",
            |mut caller: Caller<'_, DmodHostState>,
             target_ptr: i32,
             target_len: i32,
             phase: i32,
             priority: i32,
             exp_ptr: i32,
             exp_len: i32|
             -> i32 {
                let Some(target) = read_guest_str(&mut caller, target_ptr, target_len) else {
                    return 0;
                };
                let Some(export_fn) = read_guest_str(&mut caller, exp_ptr, exp_len) else {
                    return 0;
                };
                let mod_id = caller.data().mod_id.clone();
                let phase_enum = match phase {
                    0 => diamond_dmod_core::HookPhase::Pre,
                    1 => diamond_dmod_core::HookPhase::ModifyValue,
                    _ => diamond_dmod_core::HookPhase::Post,
                };
                let ok = global_hook_bus()
                    .lock()
                    .map(|mut bus| {
                        bus.register(diamond_dmod_core::HookEntry {
                            mod_id,
                            target,
                            phase: phase_enum,
                            priority,
                            export_fn,
                        })
                        .is_ok()
                    })
                    .unwrap_or(false);
                i32::from(ok)
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "hook_cancel",
            |mut caller: Caller<'_, DmodHostState>| -> i32 {
                caller.data_mut().event_cancelled = true;
                1
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "hook_set_return_f64",
            |_caller: Caller<'_, DmodHostState>, val: f64| {
                LAST_HOOK_RETURN_BITS.store(val.to_bits(), std::sync::atomic::Ordering::Relaxed);
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "access_capability_check",
            |mut caller: Caller<'_, DmodHostState>, cap_ptr: i32, cap_len: i32| -> i32 {
                let Some(cap) = read_guest_str(&mut caller, cap_ptr, cap_len) else {
                    return 0;
                };
                let mod_id = caller.data().mod_id.clone();
                let ok = global_capability_gate()
                    .lock()
                    .map(|g| g.check(&mod_id, &cap).is_ok())
                    .unwrap_or(false);
                i32::from(ok)
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "get_device_capabilities_json",
            |mut caller: Caller<'_, DmodHostState>, out_ptr: i32, out_cap: i32| -> i32 {
                let refresh_hz = DEVICE_REFRESH_HZ.load(std::sync::atomic::Ordering::Relaxed);
                let thermal = DEVICE_THERMAL_HEADROOM_MILLI.load(std::sync::atomic::Ordering::Relaxed) as f32 / 1000.0;
                let ram_mb = DEVICE_TOTAL_RAM_MB.load(std::sync::atomic::Ordering::Relaxed);
                let low_ram = ram_mb > 0 && ram_mb <= 6144;
                let high_refresh = refresh_hz >= 90;
                let json = serde_json::json!({
                    "refresh_hz": refresh_hz,
                    "thermal_headroom": thermal,
                    "total_ram_mb": ram_mb,
                    "low_ram_tier": low_ram,
                    "high_refresh_tier": high_refresh
                })
                .to_string();
                write_guest_bytes(&mut caller, out_ptr, out_cap, json.as_bytes())
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "get_display_refresh_hz",
            |_caller: Caller<'_, DmodHostState>| -> i32 {
                DEVICE_REFRESH_HZ.load(std::sync::atomic::Ordering::Relaxed) as i32
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "get_thermal_headroom",
            |_caller: Caller<'_, DmodHostState>| -> f32 {
                DEVICE_THERMAL_HEADROOM_MILLI.load(std::sync::atomic::Ordering::Relaxed) as f32 / 1000.0
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "get_api_version_str",
            |mut caller: Caller<'_, DmodHostState>, out_ptr: i32, out_cap: i32| -> i32 {
                write_guest_bytes(&mut caller, out_ptr, out_cap, diamond_dmod_core::CURRENT_API_VERSION_STR.as_bytes())
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "get_device_ram_mb",
            |_caller: Caller<'_, DmodHostState>| -> i32 {
                DEVICE_TOTAL_RAM_MB.load(std::sync::atomic::Ordering::Relaxed) as i32
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "get_active_instance_name",
            |mut caller: Caller<'_, DmodHostState>, out_ptr: i32, out_cap: i32| -> i32 {
                let name = caller.data().active_instance_name.clone();
                write_guest_bytes(&mut caller, out_ptr, out_cap, name.as_bytes())
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "get_player_freeze_ticks",
            |caller: Caller<'_, DmodHostState>| -> i32 {
                caller.data().player_freeze_ticks
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "set_player_freeze_ticks",
            |mut caller: Caller<'_, DmodHostState>, ticks: i32| {
                caller.data_mut().player_freeze_ticks = ticks.clamp(0, 140);
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "is_player_frozen",
            |caller: Caller<'_, DmodHostState>| -> i32 {
                if caller.data().player_freeze_ticks >= 140 { 1 } else { 0 }
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "get_player_fire_ticks",
            |caller: Caller<'_, DmodHostState>| -> i32 {
                caller.data().player_fire_ticks
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "get_player_fall_distance",
            |caller: Caller<'_, DmodHostState>| -> f32 {
                caller.data().player_fall_distance
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "is_player_on_ground",
            |caller: Caller<'_, DmodHostState>| -> i32 {
                if (caller.data().player_flags & 1) != 0 { 1 } else { 0 }
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "is_player_sneaking",
            |caller: Caller<'_, DmodHostState>| -> i32 {
                if (caller.data().player_flags & 2) != 0 { 1 } else { 0 }
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "is_player_sprinting",
            |caller: Caller<'_, DmodHostState>| -> i32 {
                if (caller.data().player_flags & 4) != 0 { 1 } else { 0 }
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "is_player_in_water",
            |caller: Caller<'_, DmodHostState>| -> i32 {
                if (caller.data().player_flags & 8) != 0 { 1 } else { 0 }
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "get_biome_temperature",
            |caller: Caller<'_, DmodHostState>| -> f32 {
                caller.data().biome_temperature
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "get_dimension_min_y",
            |caller: Caller<'_, DmodHostState>| -> i32 {
                if caller.data().dimension == 0 { -64 } else { 0 }
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "get_dimension_height",
            |caller: Caller<'_, DmodHostState>| -> i32 {
                if caller.data().dimension == 0 { 384 } else { 256 }
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "get_render_distance",
            |caller: Caller<'_, DmodHostState>| -> i32 {
                caller.data().render_distance
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "get_simulation_distance",
            |caller: Caller<'_, DmodHostState>| -> i32 {
                caller.data().simulation_distance
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "get_camera_fov_scale",
            |caller: Caller<'_, DmodHostState>| -> f32 {
                caller.data().fov_scale
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "get_fog_density",
            |caller: Caller<'_, DmodHostState>| -> f32 {
                caller.data().fog_density
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "get_gamma",
            |caller: Caller<'_, DmodHostState>| -> f32 {
                caller.data().gamma
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "get_entity_freeze_ticks",
            |_caller: Caller<'_, DmodHostState>, _entity_id: i32| -> i32 { 0 },
        );

        let _ = linker.func_wrap(
            module_name,
            "get_entity_fire_ticks",
            |_caller: Caller<'_, DmodHostState>, _entity_id: i32| -> i32 { 0 },
        );

        let _ = linker.func_wrap(
            module_name,
            "send_actionbar_text",
            |mut caller: Caller<'_, DmodHostState>, ptr: i32, len: i32| -> i32 {
                if ptr <= 0 || len <= 0 || len > 1024 {
                    return 0;
                }
                if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                    let mut buf = vec![0u8; len as usize];
                    if mem.read(&caller, ptr as usize, &mut buf).is_ok() {
                        if let Ok(text) = String::from_utf8(buf) {
                            caller.data_mut().pending_actionbar = Some(text);
                            return 1;
                        }
                    }
                }
                0
            },
        );

        let _ = linker.func_wrap(
            module_name,
            "spawn_particle_at",
            |mut caller: Caller<'_, DmodHostState>, ptr: i32, len: i32, x: f64, y: f64, z: f64, vx: f32, vy: f32, vz: f32| -> i32 {
                if ptr <= 0 || len <= 0 || len > 256 {
                    return 0;
                }
                if let Some(Extern::Memory(mem)) = caller.get_export("memory") {
                    let mut buf = vec![0u8; len as usize];
                    if mem.read(&caller, ptr as usize, &mut buf).is_ok() {
                        if let Ok(particle_id) = String::from_utf8(buf) {
                            if caller.data().pending_particles.len() < 128 {
                                caller.data_mut().pending_particles.push((particle_id, [x, y, z], [vx as f64, vy as f64, vz as f64]));
                                return 1;
                            }
                        }
                    }
                }
                0
            },
        );

    Ok(())
}

static GLOBAL_OBJECT_SHARE: std::sync::OnceLock<std::sync::Mutex<diamond_dmod_core::ObjectShare>> =
    std::sync::OnceLock::new();
static GLOBAL_HOOK_BUS: std::sync::OnceLock<std::sync::Mutex<diamond_dmod_core::HookBus>> =
    std::sync::OnceLock::new();
static GLOBAL_CAPABILITY_GATE: std::sync::OnceLock<std::sync::Mutex<diamond_dmod_core::CapabilityGate>> =
    std::sync::OnceLock::new();
static LAST_HOOK_RETURN_BITS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static DEVICE_REFRESH_HZ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(60);
static DEVICE_THERMAL_HEADROOM_MILLI: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1000);
static DEVICE_TOTAL_RAM_MB: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

fn global_object_share() -> &'static std::sync::Mutex<diamond_dmod_core::ObjectShare> {
    GLOBAL_OBJECT_SHARE.get_or_init(|| std::sync::Mutex::new(diamond_dmod_core::ObjectShare::default()))
}

fn global_hook_bus() -> &'static std::sync::Mutex<diamond_dmod_core::HookBus> {
    GLOBAL_HOOK_BUS.get_or_init(|| std::sync::Mutex::new(diamond_dmod_core::HookBus::default()))
}

fn global_capability_gate() -> &'static std::sync::Mutex<diamond_dmod_core::CapabilityGate> {
    GLOBAL_CAPABILITY_GATE.get_or_init(|| std::sync::Mutex::new(diamond_dmod_core::CapabilityGate::default()))
}

pub fn set_device_telemetry(refresh_hz: u32, thermal_headroom: f32, total_ram_mb: u32) {
    DEVICE_REFRESH_HZ.store(refresh_hz.clamp(30, 240), std::sync::atomic::Ordering::Relaxed);
    let milli = (thermal_headroom.clamp(0.0, 2.0) * 1000.0) as u32;
    DEVICE_THERMAL_HEADROOM_MILLI.store(milli, std::sync::atomic::Ordering::Relaxed);
    DEVICE_TOTAL_RAM_MB.store(total_ram_mb, std::sync::atomic::Ordering::Relaxed);
}

fn resolve_sandboxed_vfs_path(game_dir: &Path, raw_rel: &str) -> Option<PathBuf> {
    let norm = super::dmod_loader::normalize_rel_path(raw_rel);
    let trimmed = norm.trim_end_matches('/');
    if trimmed.is_empty() || trimmed.len() > 512 {
        return None;
    }
    if trimmed.starts_with('/') || trimmed.starts_with('\\') || trimmed.contains('\\') {
        return None;
    }
    if trimmed.bytes().any(|b| b == 0 || b < 0x20 || b == 0x7f) {
        return None;
    }
    let bytes = trimmed.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return None;
    }
    let mut parts = trimmed.split('/');
    let root = parts.next()?;
    if root != "shaderpacks" && root != "config" {
        return None;
    }
    let effective_game_dir = resolve_effective_game_dir(game_dir);
    let mut out = effective_game_dir.join(root);
    for seg in parts {
        if seg.is_empty() || seg == "." || seg == ".." {
            return None;
        }
        out.push(seg);
    }
    Some(out)
}

fn is_safe_relative_entry_path(entry: &str) -> bool {
    let trimmed = entry.trim();
    !trimmed.is_empty()
        && !trimmed.starts_with('/')
        && !trimmed.starts_with('\\')
        && !trimmed.contains("..")
        && !trimmed.contains(':')
}

fn register_wasi_preview1_shim(
    linker: &mut Linker<DmodHostState>,
) -> Result<(), wasmi::Error> {
    const WASI_MOD: &str = "wasi_snapshot_preview1";
    static WASI_RNG_COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

    linker.func_wrap(
        WASI_MOD,
        "fd_write",
        |mut caller: Caller<'_, DmodHostState>,
         fd: i32,
         iovs_ptr: i32,
         iovs_len: i32,
         nwritten_ptr: i32|
         -> i32 {
            if fd != 1 && fd != 2 {
                return 8;
            }
            if iovs_ptr <= 0 || iovs_len < 0 || nwritten_ptr <= 0 {
                return 28;
            }
            let Some(Extern::Memory(mem)) = caller.get_export("memory") else {
                return 28;
            };
            let count = (iovs_len as usize).min(64);
            let mut total: u32 = 0;
            let mut collected: Vec<u8> = Vec::new();
            for i in 0..count {
                let mut hdr = [0u8; 8];
                let off = (iovs_ptr as usize).saturating_add(i.saturating_mul(8));
                if mem.read(&caller, off, &mut hdr).is_err() {
                    return 21;
                }
                let buf_ptr = u32::from_le_bytes([hdr[0], hdr[1], hdr[2], hdr[3]]) as usize;
                let buf_len = u32::from_le_bytes([hdr[4], hdr[5], hdr[6], hdr[7]]) as usize;
                let capped = buf_len.min(4096usize.saturating_sub(collected.len()));
                if capped > 0 {
                    let mut tmp = vec![0u8; capped];
                    if mem.read(&caller, buf_ptr, &mut tmp).is_err() {
                        return 21;
                    }
                    collected.extend_from_slice(&tmp);
                }
                total = total.saturating_add(buf_len as u32);
            }
            if !collected.is_empty() {
                let text = String::from_utf8_lossy(&collected);
                let trimmed = text.trim_end_matches(['\r', '\n']);
                if !trimmed.is_empty() {
                    if fd == 2 {
                        log::warn!("[dmod:{}:stderr] {}", caller.data().mod_id, trimmed);
                    } else {
                        log::info!("[dmod:{}:stdout] {}", caller.data().mod_id, trimmed);
                    }
                }
            }
            if mem.write(&mut caller, nwritten_ptr as usize, &total.to_le_bytes()).is_err() {
                return 21;
            }
            0
        },
    )?;

    linker.func_wrap(
        WASI_MOD,
        "clock_time_get",
        |mut caller: Caller<'_, DmodHostState>, clock_id: i32, _precision: i64, out_ptr: i32| -> i32 {
            if out_ptr <= 0 || (clock_id != 0 && clock_id != 1) {
                return 28;
            }
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0u64, |d| d.as_nanos() as u64);
            let Some(Extern::Memory(mem)) = caller.get_export("memory") else {
                return 28;
            };
            if mem.write(&mut caller, out_ptr as usize, &nanos.to_le_bytes()).is_err() {
                return 21;
            }
            0
        },
    )?;

    linker.func_wrap(
        WASI_MOD,
        "random_get",
        |mut caller: Caller<'_, DmodHostState>, buf_ptr: i32, buf_len: i32| -> i32 {
            if buf_ptr <= 0 || buf_len < 0 {
                return 28;
            }
            let len = (buf_len as usize).min(65536);
            let Some(Extern::Memory(mem)) = caller.get_export("memory") else {
                return 28;
            };
            let seed_time = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0x9E37_79B9_7F4A_7C15u64, |d| d.as_nanos() as u64);
            let ctr = WASI_RNG_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let mut state = seed_time ^ ctr.wrapping_mul(0xBF58_476D_1CE4_E5B9);
            if state == 0 {
                state = 0x2545_F491_4F6C_DD1D;
            }
            let mut buf = vec![0u8; len];
            for chunk in buf.chunks_mut(8) {
                state ^= state >> 12;
                state ^= state << 25;
                state ^= state >> 27;
                let out = state.wrapping_mul(0x2545_F491_4F6C_DD1D).to_le_bytes();
                chunk.copy_from_slice(&out[..chunk.len()]);
            }
            if mem.write(&mut caller, buf_ptr as usize, &buf).is_err() {
                return 21;
            }
            0
        },
    )?;

    linker.func_wrap(
        WASI_MOD,
        "proc_exit",
        |caller: Caller<'_, DmodHostState>, code: i32| -> Result<(), wasmi::Error> {
            Err(wasmi::Error::new(format!(
                "wasi proc_exit({}) from mod {}",
                code,
                caller.data().mod_id
            )))
        },
    )?;

    linker.func_wrap(
        WASI_MOD,
        "environ_sizes_get",
        |mut caller: Caller<'_, DmodHostState>, count_ptr: i32, size_ptr: i32| -> i32 {
            if count_ptr <= 0 || size_ptr <= 0 {
                return 28;
            }
            let Some(Extern::Memory(mem)) = caller.get_export("memory") else {
                return 28;
            };
            let zero = 0u32.to_le_bytes();
            if mem.write(&mut caller, count_ptr as usize, &zero).is_err()
                || mem.write(&mut caller, size_ptr as usize, &zero).is_err()
            {
                return 21;
            }
            0
        },
    )?;

    linker.func_wrap(
        WASI_MOD,
        "environ_get",
        |_caller: Caller<'_, DmodHostState>, _environ_ptr: i32, _buf_ptr: i32| -> i32 {
            0
        },
    )?;

    linker.func_wrap(
        WASI_MOD,
        "args_sizes_get",
        |mut caller: Caller<'_, DmodHostState>, count_ptr: i32, size_ptr: i32| -> i32 {
            if count_ptr <= 0 || size_ptr <= 0 {
                return 28;
            }
            let Some(Extern::Memory(mem)) = caller.get_export("memory") else {
                return 28;
            };
            let zero = 0u32.to_le_bytes();
            if mem.write(&mut caller, count_ptr as usize, &zero).is_err()
                || mem.write(&mut caller, size_ptr as usize, &zero).is_err()
            {
                return 21;
            }
            0
        },
    )?;

    linker.func_wrap(
        WASI_MOD,
        "args_get",
        |_caller: Caller<'_, DmodHostState>, _argv_ptr: i32, _buf_ptr: i32| -> i32 {
            0
        },
    )?;

    Ok(())
}

fn load_extended_dmod_bytes(
    path: &Path,
) -> Result<(super::dmod_loader::ExtendedDmodManifest, Vec<u8>, Option<Vec<u8>>), String> {
    const MAX_MANIFEST_BYTES: u64 = 1024 * 1024;
    const MAX_WASM_BYTES: u64 = 16 * 1024 * 1024;

    if path.is_dir() {
        let manifest_path = if path.join("dmod.json").is_file() {
            path.join("dmod.json")
        } else if path.join("diamond.mod.json").is_file() {
            path.join("diamond.mod.json")
        } else if path.join("fabric.mod.json").is_file() {
            path.join("fabric.mod.json")
        } else if path.join("mod.json").is_file() {
            path.join("mod.json")
        } else {
            return Err("directory missing dmod.json, diamond.mod.json, fabric.mod.json, and mod.json".to_string());
        };
        let manifest_raw = std::fs::read_to_string(&manifest_path).map_err(|e| e.to_string())?;
        if manifest_raw.len() as u64 > MAX_MANIFEST_BYTES {
            return Err("mod manifest exceeds maximum allowed size".to_string());
        }
        let manifest = super::dmod_loader::ExtendedDmodManifest::parse_json(&manifest_raw)?;
        if !is_safe_relative_entry_path(&manifest.entry) {
            return Err(format!("Unsafe manifest entry path: {}", manifest.entry));
        }
        let wasm_path = path.join(&manifest.entry);
        let wasm_bytes = std::fs::read(&wasm_path).map_err(|e| e.to_string())?;
        if wasm_bytes.len() as u64 > MAX_WASM_BYTES {
            return Err("WASM module exceeds maximum allowed size".to_string());
        }
        return Ok((manifest, wasm_bytes, None));
    }

    let archive_bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let mut archive =
        zip::ZipArchive::new(std::io::Cursor::new(archive_bytes.as_slice())).map_err(|e| e.to_string())?;
    let manifest = super::dmod_loader::read_manifest_from_archive(&mut archive)?;
    if !is_safe_relative_entry_path(&manifest.entry) {
        return Err(format!("Unsafe manifest entry path: {}", manifest.entry));
    }
    let mut wasm_bytes = Vec::new();
    {
        let wasm_file = archive
            .by_name(&manifest.entry)
            .map_err(|e| e.to_string())?;
        if wasm_file.size() > MAX_WASM_BYTES {
            return Err("WASM module in archive exceeds maximum allowed size".to_string());
        }
        std::io::Read::read_to_end(
            &mut std::io::Read::take(wasm_file, MAX_WASM_BYTES),
            &mut wasm_bytes,
        )
        .map_err(|e| e.to_string())?;
    }
    Ok((manifest, wasm_bytes, Some(archive_bytes)))
}

fn unified_mod_config_path(game_dir: &Path, mod_id: &str) -> PathBuf {
    let safe_id = super::dmod_parity::sanitize_mod_id(mod_id);
    game_dir.join("config").join(format!("{safe_id}.json"))
}

fn load_and_migrate_mod_config(game_dir: &Path, mod_id: &str) -> (PathBuf, serde_json::Map<String, serde_json::Value>) {
    let safe_id = super::dmod_parity::sanitize_mod_id(mod_id);
    let primary = unified_mod_config_path(game_dir, mod_id);
    let mut result = serde_json::Map::new();
    let legacy_candidates = [
        game_dir.join("diamond_mod_configs").join(format!("{mod_id}.json")),
        game_dir.join("diamond_mod_configs").join(format!("{safe_id}.json")),
        game_dir.join("diamond-mod-configs").join(format!("{mod_id}.json")),
        game_dir.join("diamond-mod-configs").join(format!("{safe_id}.json")),
    ];
    let mut migrated_raw: Option<String> = None;
    for path in &legacy_candidates {
        if let Ok(raw) = std::fs::read_to_string(path) {
            if let Ok(serde_json::Value::Object(obj)) = serde_json::from_str::<serde_json::Value>(&raw) {
                for (k, v) in obj {
                    result.insert(k, v);
                }
                if !primary.exists() {
                    migrated_raw = Some(raw);
                }
            }
        }
    }
    let primary_candidates = [
        game_dir.join("config").join(format!("{mod_id}.json")),
        primary.clone(),
    ];
    for path in &primary_candidates {
        if let Ok(raw) = std::fs::read_to_string(path) {
            if let Ok(serde_json::Value::Object(obj)) = serde_json::from_str::<serde_json::Value>(&raw) {
                for (k, v) in obj {
                    result.insert(k, v);
                }
            }
        }
    }
    if let Some(raw) = migrated_raw {
        if let Some(parent) = primary.parent() {
            if let Err(err) = std::fs::create_dir_all(parent) {
                log::warn!("dmod: failed to create config dir '{}': {err}", parent.display());
            }
        }
        if let Err(err) = std::fs::write(&primary, raw) {
            log::warn!("dmod: failed to migrate config '{}': {err}", primary.display());
        }
    }
    (primary, result)
}

/// Resolves the effective per-version game root directory.
///
/// Honors `HORIZON_GAME_DIR` when set and non-empty (e.g. `instances/<versionId>/`)
/// so `.dmod` mods, configs, and shaderpacks stay strictly isolated per Minecraft
/// version and never leak across versions. Falls back to `fallback` when unset.
fn resolve_effective_game_dir(fallback: &Path) -> PathBuf {
    if let Some(env_dir) = std::env::var_os("HORIZON_GAME_DIR").filter(|v| !v.is_empty()) {
        return PathBuf::from(env_dir);
    }
    fallback.to_path_buf()
}

/// Returns the isolated per-version mod directories rooted strictly inside the active
/// game directory (`HORIZON_GAME_DIR` when set), creating `mods/` cleanly if absent
/// and never scanning another version's folder.
fn isolated_mod_dirs(game_dir: &Path) -> [PathBuf; 3] {
    let effective = resolve_effective_game_dir(game_dir);
    let primary_mods_dir = effective.join("mods");
    if !effective.as_os_str().is_empty() {
        let _ = std::fs::create_dir_all(&primary_mods_dir);
    }
    [
        primary_mods_dir,
        effective.join("diamond-mods"),
        effective.join("horizon-mods"),
    ]
}

fn read_disabled_mod_ids(game_dir: &Path) -> HashSet<String> {
    let mut disabled = HashSet::new();
    for file_name in ["diamond-mods.txt", "horizon-mods.txt"] {
        let path = game_dir.join(file_name);
        if let Ok(text) = std::fs::read_to_string(&path) {
            for raw_line in text.lines() {
                let line = raw_line.trim();
                if line.is_empty() || line.starts_with('#') {
                    continue;
                }
                let stripped = line.strip_prefix("mod.").unwrap_or(line);
                if let Some((id, state)) = stripped.split_once(':') {
                    let id = id.trim();
                    let state = state.trim();
                    if state.eq_ignore_ascii_case("false") || state == "0" {
                        disabled.insert(id.to_string());
                    } else if state.eq_ignore_ascii_case("true") || state == "1" {
                        disabled.remove(id);
                    }
                } else if let Some(rest) = stripped.strip_prefix('!') {
                    disabled.insert(rest.trim().to_string());
                } else {
                    disabled.remove(stripped);
                }
            }
        }
    }
    disabled
}

impl DmodManager {
    pub fn scan_manifests(game_dir: &Path) -> Vec<DmodManifest> {
        let candidate_dirs = isolated_mod_dirs(game_dir);
        let mut out = Vec::new();
        for dir in &candidate_dirs {
            if let Ok(entries) = std::fs::read_dir(dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    let is_dmod_file = path.extension().is_some_and(|e| e == "dmod");
                    let is_dmod_dir = path.is_dir()
                        && (path.join("dmod.json").exists()
                            || path.join("diamond.mod.json").exists()
                            || path.join("fabric.mod.json").exists()
                            || path.join("mod.json").exists());
                    if is_dmod_file || is_dmod_dir {
                        if let Ok((ext, _, _)) = load_extended_dmod_bytes(&path) {
                            let manifest = DmodManifest {
                                id: ext.id.clone(),
                                name: ext.display_name().to_string(),
                                version: ext.version.clone(),
                                author: ext.author.clone().or_else(|| ext.authors.first().cloned()),
                                description: ext.description.clone(),
                                entry: ext.entry.clone(),
                                api_version: ext.api_version,
                                depends_on: ext.depends_on.clone(),
                                load_after: ext.load_after.clone(),
                            };
                            if !out.iter().any(|m: &DmodManifest| m.id == manifest.id) {
                                out.push(manifest);
                            }
                        }
                    }
                }
            }
        }
        out
    }

    pub fn new(game_dir: PathBuf) -> Self {
        let game_dir = resolve_effective_game_dir(&game_dir);
        let mut manager = Self {
            game_dir,
            shared_registries: std::sync::Arc::new(std::sync::Mutex::new(super::dmod_registries::SharedRegistryHub::new_with_builtin_registries())),
            shared_render: std::sync::Arc::new(std::sync::Mutex::new(super::dmod_render::RenderAssetHub::default())),
            shared_attachments: std::sync::Arc::new(std::sync::Mutex::new(super::dmod_data_net::AttachmentStore::default())),
            shared_transfers: std::sync::Arc::new(std::sync::Mutex::new(super::dmod_data_net::TransferTxManager::default())),
            shared_router: std::sync::Arc::new(std::sync::Mutex::new(super::dmod_data_net::PayloadRouter::default())),
            instances: Vec::new(),
            disabled_ids: HashSet::new(),
            installed_manifests: Vec::new(),
            tick_count: 0,
            cached_debug_lines: Vec::new(),
            load_errors: HashMap::new(),
            camera_yaw_offset: 0.0,
            camera_pitch_offset: 0.0,
            camera_roll_deg: 0.0,
            camera_pos_offset: [0.0; 3],
            fov_scale: 1.0,
            fog_density: 0.0,
            fog_color: [0.0; 4],
            sky_override: None,
            vignette: [0.0; 4],
            fullbright_override: false,
            gamma_override: None,
            hand_visuals: DmodHandVisuals::default(),
            last_container_hash: 0,
        };
        manager.reload();
        manager
    }

    fn sync_loaded_mod_metadata(&mut self) {
        let mut active_ids: HashSet<String> = self
            .instances
            .iter()
            .filter(|i| i.active)
            .map(|i| i.manifest.id.clone())
            .collect();
        let mut active_versions: HashMap<String, String> = self
            .instances
            .iter()
            .filter(|i| i.active)
            .map(|i| (i.manifest.id.clone(), i.manifest.version.clone()))
            .collect();
        for (vid, vver) in super::dmod_loader::virtual_container_versions() {
            active_ids.insert(vid.clone());
            active_versions.entry(vid).or_insert_with(|| vver.to_string());
        }
        let mut ep_providers: HashMap<String, Vec<(String, String)>> = HashMap::new();
        for inst in &self.instances {
            if !inst.active {
                continue;
            }
            for (ep_key, exports) in &inst.entrypoints {
                let list = ep_providers.entry(ep_key.clone()).or_default();
                for ex in exports {
                    list.push((inst.manifest.id.clone(), ex.clone()));
                }
            }
        }
        for inst in &mut self.instances {
            let d = inst.store.data_mut();
            d.loaded_mod_ids = active_ids.clone();
            d.mod_versions = active_versions.clone();
            d.entrypoint_providers = ep_providers.clone();
        }
    }

    pub fn dispatch_pending_entrypoints(&mut self) {
        let mut queue: Vec<(String, String, String)> = Vec::new();
        for inst in &mut self.instances {
            if !inst.active {
                continue;
            }
            let pending = &mut inst.store.data_mut().pending_entrypoint_invocations;
            if !pending.is_empty() {
                queue.extend(pending.drain(..));
            }
        }
        let load_errors = &mut self.load_errors;
        for (target_mod, export_name, payload) in queue {
            for inst in &mut self.instances {
                if !inst.active || inst.manifest.id != target_mod {
                    continue;
                }
                if let Ok(func) = inst.instance.get_typed_func::<(i32, i32), i32>(&inst.store, &export_name) {
                    let bytes = payload.as_bytes();
                    let call_res = {
                        let mut scope = GuestAllocScope::new(&inst.instance, &mut inst.store);
                        if let Ok(ptr) = scope.alloc_bytes(bytes) {
                            refill_fuel(scope.store_mut());
                            Some(func.call(scope.store_mut(), (ptr, bytes.len() as i32)))
                        } else {
                            None
                        }
                    };
                    if let Some(Err(err)) = call_res {
                        record_trap(inst, load_errors, &export_name, err);
                    }
                } else if let Ok(func) = inst.instance.get_typed_func::<(), ()>(&inst.store, &export_name) {
                    refill_fuel(&mut inst.store);
                    if let Err(err) = func.call(&mut inst.store, ()) {
                        record_trap(inst, load_errors, &export_name, err);
                    }
                }
            }
        }
    }

    pub fn invoke_menu_entry_callback(&mut self, mod_id: &str, callback: &str) -> bool {
        let load_errors = &mut self.load_errors;
        for inst in &mut self.instances {
            if !inst.active || inst.manifest.id != mod_id {
                continue;
            }
            if let Ok(func) = inst.instance.get_typed_func::<(), ()>(&inst.store, callback) {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, ()) {
                    record_trap(inst, load_errors, callback, err);
                }
                return true;
            }
        }
        false
    }

    pub fn update_frame_uniforms(&self, snapshot: super::dmod_render::FrameUniformSnapshot) {
        if let Ok(mut hub) = self.shared_render.lock() {
            hub.set_frame_uniforms(snapshot);
        }
    }

    fn ordered_active_indices(&self, event_id: i32) -> Vec<usize> {
        let mut indices: Vec<usize> = self
            .instances
            .iter()
            .enumerate()
            .filter_map(|(i, inst)| if inst.active { Some(i) } else { None })
            .collect();
        indices.sort_by(|&a, &b| {
            let pa = self.instances[a]
                .store
                .data()
                .event_priorities
                .get(&event_id)
                .copied()
                .unwrap_or(0);
            let pb = self.instances[b]
                .store
                .data()
                .event_priorities
                .get(&event_id)
                .copied()
                .unwrap_or(0);
            pb.cmp(&pa).then_with(|| self.instances[a].manifest.id.cmp(&self.instances[b].manifest.id))
        });
        indices
    }

    pub fn reload(&mut self) {
        self.dispatch_shutdown();
        DMOD_FLUID_FLOW_BLOCKED.store(false, std::sync::atomic::Ordering::Relaxed);
        DMOD_FIRE_SPREAD_BLOCKED.store(false, std::sync::atomic::Ordering::Relaxed);

        self.instances.clear();
        self.installed_manifests.clear();
        self.load_errors.clear();
        if let Ok(mut bus) = global_hook_bus().lock() {
            bus.clear();
        }
        horizon_hooks::pages::clear_dynamic_menu_entries();
        self.camera_yaw_offset = 0.0;
        self.camera_pitch_offset = 0.0;
        self.camera_roll_deg = 0.0;
        self.camera_pos_offset = [0.0; 3];
        self.fov_scale = 1.0;
        self.fog_density = 0.0;
        self.fog_color = [0.0; 4];
        self.sky_override = None;
        self.vignette = [0.0; 4];
        self.fullbright_override = false;
        self.gamma_override = None;
        self.hand_visuals = DmodHandVisuals::default();

        self.game_dir = resolve_effective_game_dir(&self.game_dir);
        let candidate_dirs = isolated_mod_dirs(&self.game_dir);

        self.disabled_ids = read_disabled_mod_ids(&self.game_dir);

        let mut ext_discovered: Vec<super::dmod_loader::DiscoveredMod> = Vec::new();
        let mut nested_errors: Vec<(String, String)> = Vec::new();
        for dir in &candidate_dirs {
            if let Ok(entries) = std::fs::read_dir(dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    let is_dmod_file = path.extension().is_some_and(|e| e == "dmod");
                    let is_dmod_dir = path.is_dir()
                        && (path.join("dmod.json").exists()
                            || path.join("diamond.mod.json").exists()
                            || path.join("fabric.mod.json").exists()
                            || path.join("mod.json").exists());
                    if is_dmod_file || is_dmod_dir {
                        match load_extended_dmod_bytes(&path) {
                            Ok((ext_manifest, wasm_bytes, archive_bytes_opt)) => {
                                if let Some(ref archive_bytes) = archive_bytes_opt {
                                    if !ext_manifest.jars.is_empty() {
                                        super::dmod_loader::extract_nested_jars_from_zip(
                                            archive_bytes,
                                            &ext_manifest.id,
                                            0,
                                            &mut ext_discovered,
                                            &mut nested_errors,
                                        );
                                    }
                                }
                                ext_discovered.push(super::dmod_loader::DiscoveredMod {
                                    manifest: ext_manifest,
                                    wasm_bytes,
                                    source_label: path.display().to_string(),
                                    is_nested: false,
                                });
                            }
                            Err(e) => {
                                let key = path
                                    .file_name()
                                    .and_then(|s| s.to_str())
                                    .unwrap_or("unknown")
                                    .to_string();
                                log::warn!("[dmod] Failed to load {}: {}", path.display(), e);
                                self.load_errors.insert(key, format!("Load error: {e}"));
                            }
                        }
                    }
                }
            }
        }
        for (k, msg) in nested_errors {
            log::warn!("[dmod] Nested JAR error ({}): {}", k, msg);
            self.load_errors.insert(k, msg);
        }

        let resolution = super::dmod_loader::resolve_mods(
            ext_discovered,
            super::dmod_loader::LoaderSide::Client,
            &self.disabled_ids,
            diamond_dmod_core::CURRENT_API_VERSION_STR,
        );
        for w in resolution.warnings {
            log::warn!("[dmod] {}", w);
        }
        for (k, err) in resolution.errors {
            log::error!("[dmod] Resolution error ({}): {}", k, err);
            self.load_errors.insert(k, err);
        }

        let mut discovered: Vec<(
            PathBuf,
            DmodManifest,
            Vec<u8>,
            serde_json::Value,
            std::collections::BTreeMap<String, Vec<String>>,
        )> = Vec::new();
        for dm in resolution.accepted {
            let legacy_mf = DmodManifest {
                id: dm.manifest.id.clone(),
                name: dm.manifest.display_name().to_string(),
                version: dm.manifest.version.clone(),
                author: dm.manifest.author.clone().or_else(|| dm.manifest.authors.first().cloned()),
                description: dm.manifest.description.clone(),
                entry: dm.manifest.entry.clone(),
                api_version: dm.manifest.api_version,
                depends_on: dm.manifest.depends_on.clone(),
                load_after: dm.manifest.load_after.clone(),
            };
            if !dm.manifest.hooks.is_empty() {
                if let Ok(mut bus) = global_hook_bus().lock() {
                    for h in &dm.manifest.hooks {
                        let phase = match h.phase.trim().to_ascii_lowercase().as_str() {
                            "pre" => diamond_dmod_core::HookPhase::Pre,
                            "modify_value" => diamond_dmod_core::HookPhase::ModifyValue,
                            _ => diamond_dmod_core::HookPhase::Post,
                        };
                        let export_fn = if h.export.trim().is_empty() {
                            "dmod_on_hook".to_string()
                        } else {
                            h.export.trim().to_string()
                        };
                        if let Err(err) = bus.register(diamond_dmod_core::HookEntry {
                            mod_id: dm.manifest.id.clone(),
                            target: h.target.clone(),
                            phase,
                            priority: h.priority,
                            export_fn,
                        }) {
                            let msg = format!(
                                "dmod '{}': failed to register hook '{}': {err}",
                                dm.manifest.id, h.target
                            );
                            log::warn!("{msg}");
                            self.load_errors.insert(dm.manifest.id.clone(), msg);
                        }
                    }
                }
            }
            self.installed_manifests.push(legacy_mf.clone());
            discovered.push((
                PathBuf::from(&dm.source_label),
                legacy_mf,
                dm.wasm_bytes,
                dm.manifest.custom,
                dm.manifest.entrypoints,
            ));
        }

        let mut cfg = wasmi::Config::default();
        cfg.consume_fuel(true);
        let engine = Engine::new(&cfg);
        for (source_path, manifest, wasm_bytes, custom_meta, entrypoints) in discovered {
            if let Some(ref v) = manifest.api_version {
                if !diamond_dmod_core::is_supported_api_version(v) {
                    let msg = format!(
                        "Unsupported api_version {} (current supported: {})",
                        v,
                        diamond_dmod_core::CURRENT_API_VERSION_STR
                    );
                    log::warn!("[dmod] Skipping {}: {}", manifest.id, msg);
                    self.load_errors.insert(manifest.id.clone(), msg);
                    continue;
                }
            }

            let module = match Module::new(&engine, &wasm_bytes) {
                Ok(m) => m,
                Err(e) => {
                    log::warn!("[dmod] Failed to compile {}: {}", manifest.id, e);
                    self.load_errors.insert(manifest.id.clone(), format!("Wasm compile error: {e}"));
                    continue;
                }
            };

            let mut preferred_mask = 0u8;
            for imp in module.imports() {
                if let wasmi::ExternType::Func(ft) = imp.ty() {
                    let params = ft.params();
                    match imp.name() {
                        "log" if params.len() == 3 => preferred_mask |= 1,
                        "hud_text" if params.len() == 6 && params[5] == wasmi::core::ValType::I32 => preferred_mask |= 2,
                        "register_setting_button" if params.len() == 2 => preferred_mask |= 4,
                        "set_camera_pose" if params.len() == 6 => preferred_mask |= 8,
                        _ => {}
                    }
                }
            }
            let mut masks = vec![preferred_mask];
            for m in 0u8..16u8 {
                if m != preferred_mask {
                    masks.push(m);
                }
            }
            let mut instantiated: Option<(Store<DmodHostState>, Instance)> = None;
            let mut last_err = String::new();
            for mask in masks {
                let mut linker = Linker::<DmodHostState>::new(&engine);
                if let Err(e) = register_wasi_preview1_shim(&mut linker) {
                    log::warn!("[dmod] register_wasi_preview1_shim failed for {}: {}", manifest.id, e);
                }
                if let Err(e) = add_host_funcs(&mut linker, "diamond", mask) {
                    log::warn!("[dmod] add_host_funcs(diamond) failed for {}: {}", manifest.id, e);
                }
                if let Err(e) = add_host_funcs(&mut linker, "env", mask) {
                    log::warn!("[dmod] add_host_funcs(env) failed for {}: {}", manifest.id, e);
                }
                if let Err(e) = super::dmod_parity::register_parity_host_functions(&mut linker, "diamond") {
                    log::warn!("[dmod] register_parity_host_functions(diamond) failed for {}: {}", manifest.id, e);
                }
                if let Err(e) = super::dmod_parity::register_parity_host_functions(&mut linker, "env") {
                    log::warn!("[dmod] register_parity_host_functions(env) failed for {}: {}", manifest.id, e);
                }

                let mut host_state = DmodHostState::default();
                host_state.mod_id = manifest.id.clone();
                host_state.dmod_archive_path = Some(source_path.clone());
                host_state.parity.game_dir = Some(self.game_dir.clone());
                host_state.shared_registries = self.shared_registries.clone();
                host_state.shared_render = self.shared_render.clone();
                host_state.shared_attachments = self.shared_attachments.clone();
                host_state.shared_transfers = self.shared_transfers.clone();
                host_state.shared_router = self.shared_router.clone();
                host_state.custom_metadata = custom_meta.clone();
                let safe_mod_id = super::dmod_parity::sanitize_mod_id(&manifest.id);
                let kv_path = self.game_dir.join("diamond-mod-kv").join(format!("{safe_mod_id}.json"));
                let legacy_kv_path = self.game_dir.join("diamond-mod-kv").join(format!("{}.json", manifest.id));
                for candidate in [&legacy_kv_path, &kv_path] {
                    if let Ok(raw) = std::fs::read_to_string(candidate) {
                        if let Ok(map) = serde_json::from_str::<HashMap<String, String>>(&raw) {
                            host_state.kv_store.extend(map);
                        }
                    }
                }
                host_state.kv_file = Some(kv_path);
                let (cfg_path, cfg_map) = load_and_migrate_mod_config(&self.game_dir, &manifest.id);
                for (k, v) in cfg_map {
                    let s = match v {
                        serde_json::Value::String(st) => st,
                        other => other.to_string(),
                    };
                    host_state.typed_configs.insert(k, s);
                }
                host_state.config_file = Some(cfg_path);
                let decl_specs = parse_declarative_settings_from_archive(&source_path);
                for spec in &decl_specs {
                    host_state
                        .typed_configs
                        .entry(spec.key.clone())
                        .or_insert_with(|| spec.default_value.clone());
                }
                host_state.declarative_settings = decl_specs;
                let att_path = self.game_dir.join("diamond-attachments").join(format!("{}.json", manifest.id));
                if let Ok(raw_att) = std::fs::read_to_string(&att_path) {
                    if let Ok(map) = serde_json::from_str::<HashMap<String, String>>(&raw_att) {
                        host_state.attachments = map;
                    }
                }
                host_state.attachments_file = Some(att_path);
                host_state.keybinds_file = Some(self.game_dir.join("diamond-keybinds.json"));
                let be_path = self.game_dir.join("dmod-block-entities").join(format!("{}.bin", manifest.id));
                if let Ok(raw_be) = std::fs::read(&be_path) {
                    if raw_be.len() >= 4 {
                        let count = u32::from_le_bytes(raw_be[0..4].try_into().unwrap_or([0; 4])) as usize;
                        let mut off = 4usize;
                        for _ in 0..count.min(65536) {
                            if off + 16 > raw_be.len() { break; }
                            let bx = i32::from_le_bytes(raw_be[off..off+4].try_into().unwrap_or([0; 4]));
                            let by = i32::from_le_bytes(raw_be[off+4..off+8].try_into().unwrap_or([0; 4]));
                            let bz = i32::from_le_bytes(raw_be[off+8..off+12].try_into().unwrap_or([0; 4]));
                            let tlen = u32::from_le_bytes(raw_be[off+12..off+16].try_into().unwrap_or([0; 4])) as usize;
                            off += 16;
                            if off + tlen + 4 > raw_be.len() { break; }
                            let ty = String::from_utf8_lossy(&raw_be[off..off+tlen]).into_owned();
                            off += tlen;
                            let dlen = u32::from_le_bytes(raw_be[off..off+4].try_into().unwrap_or([0; 4])) as usize;
                            off += 4;
                            if off + dlen > raw_be.len() { break; }
                            let data = raw_be[off..off+dlen].to_vec();
                            off += dlen;
                            host_state.block_entities.insert((bx, by, bz), (ty, data));
                        }
                    }
                }
                host_state.block_entities_file = Some(be_path);

                let mut store = Store::new(&engine, host_state);
                store.limiter(|s| &mut s.limiter);
                refill_fuel(&mut store);
                match linker.instantiate(&mut store, &module) {
                    Ok(pre) => match pre.start(&mut store) {
                        Ok(started) => {
                            instantiated = Some((store, started));
                            break;
                        }
                        Err(e) => {
                            last_err = e.to_string();
                        }
                    },
                    Err(e) => {
                        last_err = e.to_string();
                    }
                }
            }

            let Some((store, instance)) = instantiated else {
                log::error!("[dmod] Failed to instantiate {}: {}", manifest.id, last_err);
                self.load_errors.insert(manifest.id.clone(), format!("Wasm link/start error: {last_err}"));
                continue;
            };

            let active = !self.disabled_ids.contains(&manifest.id);
            self.instances.push(DmodInstance {
                manifest,
                entrypoints,
                store,
                instance,
                active,
                initialized: false,
                trap_count: 0,
            });
        }

        self.sync_loaded_mod_metadata();

        let game_dir = self.game_dir.clone();
        let load_errors = &mut self.load_errors;
        let mut any_quarantined = false;

        for inst in &mut self.instances {
            if !inst.active || inst.initialized {
                continue;
            }
            if let Ok(pre_func) = inst.instance.get_typed_func::<(), ()>(&inst.store, "dmod_pre_launch") {
                refill_fuel(&mut inst.store);
                if let Err(err) = pre_func.call(&mut inst.store, ()) {
                    record_init_trap(inst, load_errors, "dmod_pre_launch", err);
                    any_quarantined = true;
                }
            }
            if inst.active {
                let extra: Vec<String> = inst.entrypoints.get("preLaunch").cloned().unwrap_or_default();
                for ep in extra {
                    if !inst.active { break; }
                    if ep == "dmod_pre_launch" { continue; }
                    if let Ok(f) = inst.instance.get_typed_func::<(), ()>(&inst.store, &ep) {
                        refill_fuel(&mut inst.store);
                        if let Err(err) = f.call(&mut inst.store, ()) {
                            record_init_trap(inst, load_errors, &ep, err);
                            any_quarantined = true;
                        }
                    }
                }
            }
        }

        for inst in &mut self.instances {
            if !inst.active || inst.initialized {
                continue;
            }
            if let Ok(init_func) = inst.instance.get_typed_func::<(), ()>(&inst.store, "dmod_init") {
                refill_fuel(&mut inst.store);
                if let Err(err) = init_func.call(&mut inst.store, ()) {
                    record_init_trap(inst, load_errors, "dmod_init", err);
                    any_quarantined = true;
                }
            }
            if inst.active {
                let extra: Vec<String> = inst.entrypoints.get("main").cloned().unwrap_or_default();
                for ep in extra {
                    if !inst.active { break; }
                    if ep == "dmod_init" { continue; }
                    if let Ok(f) = inst.instance.get_typed_func::<(), ()>(&inst.store, &ep) {
                        refill_fuel(&mut inst.store);
                        if let Err(err) = f.call(&mut inst.store, ()) {
                            record_init_trap(inst, load_errors, &ep, err);
                            any_quarantined = true;
                        }
                    }
                }
            }
        }

        for inst in &mut self.instances {
            if !inst.active || inst.initialized {
                continue;
            }
            if let Ok(client_func) = inst.instance.get_typed_func::<(), ()>(&inst.store, "dmod_client_init") {
                refill_fuel(&mut inst.store);
                if let Err(err) = client_func.call(&mut inst.store, ()) {
                    record_init_trap(inst, load_errors, "dmod_client_init", err);
                    any_quarantined = true;
                }
            }
            if inst.active {
                let extra: Vec<String> = inst.entrypoints.get("client").cloned().unwrap_or_default();
                for ep in extra {
                    if !inst.active { break; }
                    if ep == "dmod_client_init" { continue; }
                    if let Ok(f) = inst.instance.get_typed_func::<(), ()>(&inst.store, &ep) {
                        refill_fuel(&mut inst.store);
                        if let Err(err) = f.call(&mut inst.store, ()) {
                            record_init_trap(inst, load_errors, &ep, err);
                            any_quarantined = true;
                        }
                    }
                }
            }
            if inst.active {
                if let Ok(server_func) = inst.instance.get_typed_func::<(), ()>(&inst.store, "dmod_server_init") {
                    refill_fuel(&mut inst.store);
                    if let Err(err) = server_func.call(&mut inst.store, ()) {
                        record_init_trap(inst, load_errors, "dmod_server_init", err);
                        any_quarantined = true;
                    }
                }
            }
            if inst.active {
                if let Ok(inst_func) = inst.instance.get_typed_func::<(), ()>(&inst.store, "dmod_on_instance_load") {
                    refill_fuel(&mut inst.store);
                    if let Err(err) = inst_func.call(&mut inst.store, ()) {
                        record_init_trap(inst, load_errors, "dmod_on_instance_load", err);
                        any_quarantined = true;
                    }
                }
            }
            if inst.active {
                let extra: Vec<String> = inst.entrypoints.get("server").cloned().unwrap_or_default();
                for ep in extra {
                    if !inst.active { break; }
                    if ep == "dmod_server_init" { continue; }
                    if let Ok(f) = inst.instance.get_typed_func::<(), ()>(&inst.store, &ep) {
                        refill_fuel(&mut inst.store);
                        if let Err(err) = f.call(&mut inst.store, ()) {
                            record_init_trap(inst, load_errors, &ep, err);
                            any_quarantined = true;
                        }
                    }
                }
            }
            inst.initialized = true;
            log::info!(
                "[dmod] Loaded {} v{} (active={})",
                inst.manifest.id,
                inst.manifest.version,
                inst.active
            );
        }
        if any_quarantined {
            self.sync_loaded_mod_metadata();
        }

        for inst in &mut self.instances {
            if inst.active {
                Self::reapply_saved_settings_for(&game_dir, &inst.manifest.id, &inst.instance, &mut inst.store);
            }
        }

        self.dispatch_imc_messages();
        self.dispatch_load_complete();

        let err_file = self.game_dir.join("dmod-load-errors.txt");
        if self.load_errors.is_empty() {
            let _ = std::fs::remove_file(&err_file);
        } else {
            let mut lines = Vec::new();
            for (mod_id, reason) in &self.load_errors {
                let clean = reason.replace('\n', " ").replace('|', "/");
                lines.push(format!("{mod_id}|{clean}"));
            }
            let _ = std::fs::write(&err_file, lines.join("\n"));
        }
    }

    pub fn hot_reload(&mut self) -> String {
        self.reload();
        let active_count = self.instances.iter().filter(|i| i.active).count();
        format!(
            "[dmod] Reloaded {} active mod(s) ({} error(s))",
            active_count,
            self.load_errors.len()
        )
    }

    pub fn status_summary(&self) -> Vec<String> {
        let mut lines = Vec::new();
        let active_count = self.instances.iter().filter(|i| i.active).count();
        let total_count = self.instances.len();
        lines.push(format!(
            "[dmod] {} active / {} total mod(s), {} error(s)",
            active_count,
            total_count,
            self.load_errors.len()
        ));
        for inst in &self.instances {
            let state = if inst.active { "active" } else { "disabled" };
            lines.push(format!(
                "[dmod] - {} v{} [{}]",
                inst.manifest.id,
                inst.manifest.version,
                state
            ));
        }
        let mut errs: Vec<(&String, &String)> = self.load_errors.iter().collect();
        errs.sort_by(|a, b| a.0.cmp(b.0));
        for (mod_id, reason) in errs {
            lines.push(format!("[dmod] ERROR {}: {}", mod_id, reason));
        }
        lines
    }

    pub fn sync_disabled(&mut self, disabled: & std::collections::BTreeSet<String>) {
        let mut any_changed = false;
        for inst in &mut self.instances {
            let next = !disabled.contains(&inst.manifest.id);
            if inst.active != next {
                inst.active = next;
                if !next {
                    let d = inst.store.data_mut();
                    d.fog_density = 0.0;
                    d.fog_color = [0.0; 4];
                    d.vignette = [0.0; 4];
                    d.sky_override = None;
                    d.fullbright = false;
                    d.camera_yaw_offset = 0.0;
                    d.camera_pitch_offset = 0.0;
                    d.camera_roll_deg = 0.0;
                    d.camera_pos_offset = [0.0; 3];
                    d.fov_scale = 1.0;
                    d.hud_rects.clear();
                    d.hud_sprites.clear();
                    d.hud_texts.clear();
                }
                any_changed = true;
            }
        }
        if any_changed {
            horizon_client_render::gfx::set_vhs_fisheye(false);
            horizon_client_render::gfx::set_post_affect_ui(false);
            horizon_client_render::gfx::clear_custom_post_shader();
            horizon_client_render::gfx::set_builtin_shader(false, 0.0);
            self.sync_loaded_mod_metadata();
            let game_dir = self.game_dir.clone();
            let load_errors = &mut self.load_errors;
            let mut any_quarantined = false;
            for inst in &mut self.instances {
                if inst.active {
                    if !inst.initialized {
                        if let Ok(init_fn) = inst.instance.get_typed_func::<(), ()>(&inst.store, "dmod_init") {
                            refill_fuel(&mut inst.store);
                            if let Err(err) = init_fn.call(&mut inst.store, ()) {
                                record_init_trap(inst, load_errors, "dmod_init", err);
                            }
                        }
                        inst.initialized = true;
                    }
                    if inst.active {
                        Self::reapply_saved_settings_for(&game_dir, &inst.manifest.id, &inst.instance, &mut inst.store);
                    } else {
                        any_quarantined = true;
                    }
                }
            }
            if any_quarantined {
                self.sync_loaded_mod_metadata();
            }
        }
    }

    pub fn dispatch_chunk_load(&mut self, chunk_x: i32, chunk_z: i32) {
        let load_errors = &mut self.load_errors;
        for inst in &mut self.instances {
            if !inst.active {
                continue;
            }
            if let Ok(func) = inst.instance.get_typed_func::<(i32, i32), ()>(&inst.store, "dmod_on_chunk_load") {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, (chunk_x, chunk_z)) {
                    record_trap(inst, load_errors, "dmod_on_chunk_load", err);
                }
            }
        }
    }

    pub fn dispatch_shutdown(&mut self) {
        let load_errors = &mut self.load_errors;
        for inst in &mut self.instances {
            if !inst.active {
                continue;
            }
            if let Ok(func) = inst.instance.get_typed_func::<(), ()>(&inst.store, "dmod_on_shutdown") {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, ()) {
                    record_trap(inst, load_errors, "dmod_on_shutdown", err);
                }
            } else if let Ok(func) = inst.instance.get_typed_func::<(), ()>(&inst.store, "dmod_shutdown") {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, ()) {
                    record_trap(inst, load_errors, "dmod_shutdown", err);
                }
            }
        }
    }

    pub fn dispatch_hook(
        &mut self,
        target: &str,
        phase: diamond_dmod_core::HookPhase,
        initial_value: f64,
    ) -> diamond_dmod_core::HookDispatchResult {
        let listeners: Vec<diamond_dmod_core::HookEntry> = global_hook_bus()
            .lock()
            .map(|bus| bus.listeners(target, phase).to_vec())
            .unwrap_or_default();
        if listeners.is_empty() {
            return diamond_dmod_core::HookDispatchResult {
                cancelled: false,
                return_value: initial_value,
                invoked_count: 0,
            };
        }
        let mut current_val = initial_value;
        let mut invoked_count = 0usize;
        let load_errors = &mut self.load_errors;
        for entry in listeners {
            let Some(inst) = self
                .instances
                .iter_mut()
                .find(|i| i.active && i.manifest.id == entry.mod_id)
            else {
                continue;
            };
            inst.store.data_mut().event_cancelled = false;
            LAST_HOOK_RETURN_BITS.store(current_val.to_bits(), std::sync::atomic::Ordering::Relaxed);
            let called = if let Ok(func) = inst
                .instance
                .get_typed_func::<(f64,), f64>(&inst.store, &entry.export_fn)
            {
                refill_fuel(&mut inst.store);
                match func.call(&mut inst.store, (current_val,)) {
                    Ok(v) => {
                        current_val = v;
                        true
                    }
                    Err(err) => {
                        record_trap(inst, load_errors, &entry.export_fn, err);
                        true
                    }
                }
            } else if let Ok(func) = inst
                .instance
                .get_typed_func::<(), ()>(&inst.store, &entry.export_fn)
            {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, ()) {
                    record_trap(inst, load_errors, &entry.export_fn, err);
                } else {
                    let next_bits = LAST_HOOK_RETURN_BITS.load(std::sync::atomic::Ordering::Relaxed);
                    current_val = f64::from_bits(next_bits);
                }
                true
            } else {
                false
            };
            if called {
                invoked_count += 1;
                if inst.store.data().event_cancelled {
                    return diamond_dmod_core::HookDispatchResult {
                        cancelled: true,
                        return_value: current_val,
                        invoked_count,
                    };
                }
            }
        }
        diamond_dmod_core::HookDispatchResult {
            cancelled: false,
            return_value: current_val,
            invoked_count,
        }
    }

    pub fn dispatch_imc_messages(&mut self) {
        let mut queue: Vec<(String, String, String, String)> = Vec::new();
        for inst in &mut self.instances {
            if !inst.active { continue; }
            let sender = inst.manifest.id.clone();
            for (target, method, payload) in inst.store.data_mut().pending_imc.drain(..) {
                queue.push((sender.clone(), target, method, payload));
            }
        }
        let load_errors = &mut self.load_errors;
        for (sender, target, method, payload) in queue {
            for inst in &mut self.instances {
                if !inst.active || (target != "*" && inst.manifest.id != target) {
                    continue;
                }
                if let Ok(func) = inst.instance.get_typed_func::<(i32, i32, i32, i32, i32, i32), ()>(&inst.store, "dmod_on_imc_message") {
                    let sb = sender.as_bytes();
                    let mb = method.as_bytes();
                    let pb = payload.as_bytes();
                    let call_res = {
                        let mut scope = GuestAllocScope::new(&inst.instance, &mut inst.store);
                        match (scope.alloc_bytes(sb), scope.alloc_bytes(mb), scope.alloc_bytes(pb)) {
                            (Ok(o1), Ok(o2), Ok(o3)) => {
                                refill_fuel(scope.store_mut());
                                Some(func.call(
                                    scope.store_mut(),
                                    (o1, sb.len() as i32, o2, mb.len() as i32, o3, pb.len() as i32),
                                ))
                            }
                            _ => None,
                        }
                    };
                    if let Some(Err(err)) = call_res {
                        record_trap(inst, load_errors, "dmod_on_imc_message", err);
                    }
                }
            }
        }
    }

    pub fn dispatch_custom_payload(&mut self, channel: &str, payload: &[u8]) {
        let load_errors = &mut self.load_errors;
        for inst in &mut self.instances {
            if !inst.active {
                continue;
            }
            if let Ok(func) = inst.instance.get_typed_func::<(i32, i32, i32, i32), ()>(&inst.store, "dmod_on_custom_payload").or_else(|_| inst.instance.get_typed_func::<(i32, i32, i32, i32), ()>(&inst.store, "dmod_on_packet")) {
                let ch_bytes = channel.as_bytes();
                let ch_len = ch_bytes.len().min(128);
                let pl_len = payload.len().min(4096);
                let call_res = {
                    let mut scope = GuestAllocScope::new(&inst.instance, &mut inst.store);
                    match (scope.alloc_bytes(&ch_bytes[..ch_len]), scope.alloc_bytes(&payload[..pl_len])) {
                        (Ok(ch_ptr), Ok(pl_ptr)) => {
                            refill_fuel(scope.store_mut());
                            Some(func.call(scope.store_mut(), (ch_ptr, ch_len as i32, pl_ptr, pl_len as i32)))
                        }
                        _ => None,
                    }
                };
                if let Some(Err(err)) = call_res {
                    record_trap(inst, load_errors, "dmod_on_custom_payload", err);
                }
            }
        }
    }

    pub fn load_error_for(&self, mod_id: &str) -> Option<&str> {
        self.load_errors.get(mod_id).map(|s| s.as_str())
    }

    pub fn drain_sounds(&mut self) -> (Vec<(String, f32, f32)>, bool) {
        let mut sounds = Vec::new();
        let mut stop_all = false;
        for inst in &mut self.instances {
            if !inst.active { continue; }
            let d = inst.store.data_mut();
            sounds.extend(d.pending_sounds.drain(..));
            if d.pending_stop_sounds {
                d.pending_stop_sounds = false;
                stop_all = true;
            }
        }
        (sounds, stop_all)
    }

    pub fn tick(&mut self) {
        self.tick_with_debug(false);
    }

    fn process_android_mod_settings(&mut self) {
        let pending = crate::entry::drain_android_mod_settings();
        let reload_all = crate::entry::take_android_mod_config_reload();
        if pending.is_empty() && !reload_all {
            return;
        }
        let game_dir = self.game_dir.clone();
        let load_errors = &mut self.load_errors;

        for (mod_id, key, value) in pending {
            if value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("false") {
                let bool_val = value.eq_ignore_ascii_case("true");
                let settings_path = game_dir.join("diamond-mod-settings.json");
                let mut root = std::fs::read_to_string(&settings_path)
                    .ok()
                    .and_then(|t| serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(&t).ok())
                    .unwrap_or_default();
                if !mod_id.is_empty() && mod_id != "*" {
                    root.insert(format!("{}.{}", mod_id, key), serde_json::Value::Bool(bool_val));
                }
                root.insert(key.clone(), serde_json::Value::Bool(bool_val));
                if let Ok(json_text) = serde_json::to_string_pretty(&root) {
                    let _ = std::fs::write(&settings_path, json_text);
                }
            }
            for inst in &mut self.instances {
                if !inst.active {
                    continue;
                }
                if !mod_id.is_empty() && mod_id != "*" && inst.manifest.id != mod_id {
                    continue;
                }
                {
                    let state = inst.store.data_mut();
                    state.typed_configs.insert(key.clone(), value.clone());
                    if let Ok(json) = serde_json::to_string_pretty(&state.typed_configs) {
                        if let Some(ref path) = state.config_file {
                            if let Some(parent) = path.parent() {
                                let _ = std::fs::create_dir_all(parent);
                            }
                            let _ = std::fs::write(path, &json);
                        }
                        let unified_path = unified_mod_config_path(&game_dir, &inst.manifest.id);
                        if let Some(parent) = unified_path.parent() {
                            let _ = std::fs::create_dir_all(parent);
                        }
                        let _ = std::fs::write(&unified_path, &json);
                    }
                }
                let mut notified = false;
                if let Ok(func) = inst
                    .instance
                    .get_typed_func::<(i32, i32, i32, i32), ()>(&inst.store, "dmod_on_config_changed")
                {
                    let k_bytes = key.as_bytes();
                    let v_bytes = value.as_bytes();
                    let call_res = {
                        let mut scope = GuestAllocScope::new(&inst.instance, &mut inst.store);
                        match (scope.alloc_bytes(k_bytes), scope.alloc_bytes(v_bytes)) {
                            (Ok(k_ptr), Ok(v_ptr)) => {
                                refill_fuel(scope.store_mut());
                                Some(func.call(
                                    scope.store_mut(),
                                    (k_ptr, k_bytes.len() as i32, v_ptr, v_bytes.len() as i32),
                                ))
                            }
                            _ => None,
                        }
                    };
                    if let Some(res) = call_res {
                        if let Err(err) = res {
                            record_trap(inst, load_errors, "dmod_on_config_changed", err);
                        }
                        notified = true;
                    }
                } else if let Ok(func) = inst
                    .instance
                    .get_typed_func::<(), ()>(&inst.store, "dmod_on_config_changed")
                {
                    refill_fuel(&mut inst.store);
                    if let Err(err) = func.call(&mut inst.store, ()) {
                        record_trap(inst, load_errors, "dmod_on_config_changed", err);
                    }
                    notified = true;
                }
                if !notified {
                    if let Ok(func) = inst
                        .instance
                        .get_typed_func::<(i32, i32, i32, i32), ()>(&inst.store, "dmod_on_setting_changed")
                    {
                        let k_bytes = key.as_bytes();
                        let v_bytes = value.as_bytes();
                        let call_res = {
                            let mut scope = GuestAllocScope::new(&inst.instance, &mut inst.store);
                            match (scope.alloc_bytes(k_bytes), scope.alloc_bytes(v_bytes)) {
                                (Ok(k_ptr), Ok(v_ptr)) => {
                                    refill_fuel(scope.store_mut());
                                    Some(func.call(
                                        scope.store_mut(),
                                        (k_ptr, k_bytes.len() as i32, v_ptr, v_bytes.len() as i32),
                                    ))
                                }
                                _ => None,
                            }
                        };
                        if let Some(res) = call_res {
                            if let Err(err) = res {
                                record_trap(inst, load_errors, "dmod_on_setting_changed", err);
                            }
                            notified = true;
                        }
                    } else if let Ok(func) = inst
                        .instance
                        .get_typed_func::<(), ()>(&inst.store, "dmod_on_setting_changed")
                    {
                        refill_fuel(&mut inst.store);
                        if let Err(err) = func.call(&mut inst.store, ()) {
                            record_trap(inst, load_errors, "dmod_on_setting_changed", err);
                        }
                        notified = true;
                    }
                }
                if !notified {
                    if let Ok(func) = inst
                        .instance
                        .get_typed_func::<(), ()>(&inst.store, "dmod_on_settings_reload")
                    {
                        refill_fuel(&mut inst.store);
                        if let Err(err) = func.call(&mut inst.store, ()) {
                            record_trap(inst, load_errors, "dmod_on_settings_reload", err);
                        }
                    }
                }
                Self::reapply_saved_settings_for(&game_dir, &inst.manifest.id, &inst.instance, &mut inst.store);
            }
        }

        if reload_all {
            for inst in &mut self.instances {
                if !inst.active {
                    continue;
                }
                let (_, cfg_map) = load_and_migrate_mod_config(&game_dir, &inst.manifest.id);
                let typed = &mut inst.store.data_mut().typed_configs;
                for (k, v) in cfg_map {
                    let s = match v {
                        serde_json::Value::String(st) => st,
                        other => other.to_string(),
                    };
                    typed.insert(k, s);
                }
                if let Ok(func) = inst
                    .instance
                    .get_typed_func::<(), ()>(&inst.store, "dmod_on_settings_reload")
                {
                    refill_fuel(&mut inst.store);
                    if let Err(err) = func.call(&mut inst.store, ()) {
                        record_trap(inst, load_errors, "dmod_on_settings_reload", err);
                    }
                } else if let Ok(func) = inst
                    .instance
                    .get_typed_func::<(), ()>(&inst.store, "dmod_on_config_changed")
                {
                    refill_fuel(&mut inst.store);
                    if let Err(err) = func.call(&mut inst.store, ()) {
                        record_trap(inst, load_errors, "dmod_on_config_changed", err);
                    }
                } else if let Ok(func) = inst
                    .instance
                    .get_typed_func::<(), ()>(&inst.store, "dmod_on_setting_changed")
                {
                    refill_fuel(&mut inst.store);
                    if let Err(err) = func.call(&mut inst.store, ()) {
                        record_trap(inst, load_errors, "dmod_on_setting_changed", err);
                    }
                }
                Self::reapply_saved_settings_for(&game_dir, &inst.manifest.id, &inst.instance, &mut inst.store);
            }
        }
    }

    pub fn tick_with_debug(&mut self, debug_open: bool) {
        self.process_android_mod_settings();
        self.tick_count = self.tick_count.wrapping_add(1);
        let tc = self.tick_count;
        let load_errors = &mut self.load_errors;
        for inst in &mut self.instances {
            if !inst.active {
                continue;
            }
            super::dmod_parity::sync_parity_entities_from_host(inst.store.data_mut());
            if let Ok(func) = inst.instance.get_typed_func::<(i32,), ()>(&inst.store, "dmod_tick") {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, (tc,)) {
                    record_trap(inst, load_errors, "dmod_tick", err);
                }
            } else if let Ok(func) = inst.instance.get_typed_func::<(), ()>(&inst.store, "dmod_tick") {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, ()) {
                    record_trap(inst, load_errors, "dmod_tick", err);
                }
            }
            if inst.active {
                if let Ok(func) = inst.instance.get_typed_func::<(i32,), ()>(&inst.store, "dmod_client_tick") {
                    refill_fuel(&mut inst.store);
                    if let Err(err) = func.call(&mut inst.store, (tc,)) {
                        record_trap(inst, load_errors, "dmod_client_tick", err);
                    }
                } else if let Ok(func) = inst.instance.get_typed_func::<(), ()>(&inst.store, "dmod_client_tick") {
                    refill_fuel(&mut inst.store);
                    if let Err(err) = func.call(&mut inst.store, ()) {
                        record_trap(inst, load_errors, "dmod_client_tick", err);
                    }
                }
            }
        }
        self.flush_shader_pack_requests();
        if debug_open {
            self.cached_debug_lines = self.debug_lines();
        } else if !self.cached_debug_lines.is_empty() {
            self.cached_debug_lines.clear();
        }
    }

    pub fn flush_shader_pack_requests(&mut self) -> bool {
        let mut pending_pack: Option<String> = None;
        let mut pending_reload = false;
        for inst in &mut self.instances {
            let data = inst.store.data_mut();
            if let Some(pack) = data.pending_shader_pack_change.take() {
                pending_pack = Some(pack);
            }
            if data.pending_shader_reload {
                data.pending_shader_reload = false;
                pending_reload = true;
            }
        }
        let mut changed = false;
        if let Some(pack) = pending_pack {
            self.set_active_shader_pack(&pack);
            crate::entry::set_android_shader_pack(pack);
            changed = true;
        }
        if pending_reload {
            crate::entry::request_android_shader_pack_reload();
            changed = true;
        }
        changed
    }

    pub fn set_active_shader_pack(&mut self, pack: &str) {
        for inst in &mut self.instances {
            let data = inst.store.data_mut();
            if data.active_shader_pack != pack {
                data.active_shader_pack.clear();
                data.active_shader_pack.push_str(pack);
            }
        }
    }

    pub fn camera(&mut self, partial: f32) {
        self.camera_yaw_offset = 0.0;
        self.camera_pitch_offset = 0.0;
        self.camera_roll_deg = 0.0;
        self.camera_pos_offset = [0.0; 3];
        self.fov_scale = 1.0;
        self.fog_density = 0.0;
        self.fog_color = [0.0; 4];
        self.sky_override = None;
        self.vignette = [0.0; 4];
        self.fullbright_override = false;
        self.gamma_override = None;
        self.hand_visuals = DmodHandVisuals::default();

        let load_errors = &mut self.load_errors;
        for inst in &mut self.instances {
            if !inst.active {
                continue;
            }
            let (speed, on_ground, sneaking) = {
                let d = inst.store.data();
                let v = d.player_vel;
                let spd = ((v[0] * v[0] + v[2] * v[2]).sqrt()) as f32;
                let gnd = if (d.player_flags & 1) != 0 { 1 } else { 0 };
                let snk = if (d.player_flags & 4) != 0 { 1 } else { 0 };
                (spd, gnd, snk)
            };
            if let Ok(func) = inst
                .instance
                .get_typed_func::<(f32, f32, i32, i32), ()>(&inst.store, "dmod_camera")
            {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, (partial, speed, on_ground, sneaking)) {
                    record_trap(inst, load_errors, "dmod_camera", err);
                }
            } else if let Ok(func) = inst
                .instance
                .get_typed_func::<(f32,), ()>(&inst.store, "dmod_camera")
            {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, (partial,)) {
                    record_trap(inst, load_errors, "dmod_camera", err);
                }
            } else if let Ok(func) = inst
                .instance
                .get_typed_func::<(), ()>(&inst.store, "dmod_camera")
            {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, ()) {
                    record_trap(inst, load_errors, "dmod_camera", err);
                }
            }

            if !inst.active {
                continue;
            }
            super::dmod_parity::sync_parity_entities_from_host(inst.store.data_mut());
            if let Ok(wfunc) = inst
                .instance
                .get_typed_func::<(f32,), ()>(&inst.store, "dmod_world_render")
                .or_else(|_| inst.instance.get_typed_func::<(f32,), ()>(&inst.store, "dmod_render_world"))
            {
                refill_fuel(&mut inst.store);
                if let Err(err) = wfunc.call(&mut inst.store, (partial,)) {
                    record_trap(inst, load_errors, "dmod_world_render", err);
                }
            } else if let Ok(wfunc) = inst
                .instance
                .get_typed_func::<(), ()>(&inst.store, "dmod_world_render")
                .or_else(|_| inst.instance.get_typed_func::<(), ()>(&inst.store, "dmod_render_world"))
            {
                refill_fuel(&mut inst.store);
                if let Err(err) = wfunc.call(&mut inst.store, ()) {
                    record_trap(inst, load_errors, "dmod_world_render", err);
                }
            }

            let data = inst.store.data();
            self.camera_yaw_offset += data.camera_yaw_offset;
            self.camera_pitch_offset += data.camera_pitch_offset;
            self.camera_roll_deg += data.camera_roll_deg;
            self.camera_pos_offset[0] += data.camera_pos_offset[0];
            self.camera_pos_offset[1] += data.camera_pos_offset[1];
            self.camera_pos_offset[2] += data.camera_pos_offset[2];
            self.fov_scale *= data.fov_scale;
            if data.fog_density > self.fog_density {
                self.fog_density = data.fog_density;
                self.fog_color = data.fog_color;
            }
            if let Some(sky) = data.sky_override {
                self.sky_override = Some(sky);
            }
            if data.vignette[3] > self.vignette[3] {
                self.vignette = data.vignette;
            }
            if data.fullbright {
                self.fullbright_override = true;
            }
            if (data.gamma - 1.0).abs() > 0.01 {
                self.gamma_override = Some(data.gamma);
            }
            for hand_idx in 0..2usize {
                let key = hand_idx as i32;
                if let Some(&pose) = data.parity.hand_poses.get(&key) {
                    compose_hand_pose(&mut self.hand_visuals.hand_poses[hand_idx], pose);
                }
                if let Some(&pose) = data.parity.arm_poses.get(&key) {
                    compose_hand_pose(&mut self.hand_visuals.arm_poses[hand_idx], pose);
                }
                if let Some(&pose) = data.parity.item_poses.get(&key) {
                    compose_hand_pose(&mut self.hand_visuals.item_poses[hand_idx], pose);
                }
                if let Some(&flags) = data.parity.hand_overrides.get(&key) {
                    self.hand_visuals.overrides[hand_idx] |= flags;
                }
            }
        }
    }

    pub fn hud(&mut self) -> (Vec<DmodHudRect>, Vec<DmodHudText>) {
        let (r, _, t) = self.hud_sized_full(0.0, 0.0);
        (r, t)
    }

    pub fn hud_sized(&mut self, sw: f32, sh: f32) -> (Vec<DmodHudRect>, Vec<DmodHudText>) {
        let (r, _, t) = self.hud_sized_full(sw, sh);
        (r, t)
    }

    pub fn hud_sized_full(&mut self, sw: f32, sh: f32) -> (Vec<DmodHudRect>, Vec<DmodHudSprite>, Vec<DmodHudText>) {
        let mut all_rects = Vec::new();
        let mut all_sprites = Vec::new();
        let mut all_texts = Vec::new();

        let load_errors = &mut self.load_errors;
        for inst in &mut self.instances {
            if !inst.active {
                continue;
            }
            let w = if sw > 0.0 {
                sw
            } else {
                inst.store.data().window_width as f32
            };
            let h = if sh > 0.0 {
                sh
            } else {
                inst.store.data().window_height as f32
            };
            inst.store.data_mut().hud_rects.clear();
            inst.store.data_mut().hud_sprites.clear();
            inst.store.data_mut().hud_texts.clear();

            if let Ok(func) = inst
                .instance
                .get_typed_func::<(f32, f32), ()>(&inst.store, "dmod_hud")
            {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, (w, h)) {
                    record_trap(inst, load_errors, "dmod_hud", err);
                }
            } else if let Ok(func) = inst
                .instance
                .get_typed_func::<(), ()>(&inst.store, "dmod_hud")
            {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, ()) {
                    record_trap(inst, load_errors, "dmod_hud", err);
                }
            } else if let Ok(func) = inst
                .instance
                .get_typed_func::<(f32, f32), ()>(&inst.store, "dmod_render_hud")
            {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, (w, h)) {
                    record_trap(inst, load_errors, "dmod_render_hud", err);
                }
            } else if let Ok(func) = inst
                .instance
                .get_typed_func::<(), ()>(&inst.store, "dmod_render_hud")
            {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, ()) {
                    record_trap(inst, load_errors, "dmod_render_hud", err);
                }
            }
            let data = inst.store.data_mut();
            all_rects.extend(data.hud_rects.drain(..));
            all_sprites.extend(data.hud_sprites.drain(..));
            all_texts.extend(data.hud_texts.drain(..));
        }
        let mut combined_fov = 1.0f32;
        for inst in &self.instances {
            if inst.active {
                combined_fov *= inst.store.data().fov_scale;
            }
        }
        self.fov_scale = combined_fov.clamp(0.1, 3.0);
        (all_rects, all_sprites, all_texts)
    }

    pub fn pre_hud_sized_full(&mut self, sw: f32, sh: f32) -> (Vec<DmodHudRect>, Vec<DmodHudSprite>, Vec<DmodHudText>) {
        let mut all_rects = Vec::new();
        let mut all_sprites = Vec::new();
        let mut all_texts = Vec::new();
        let load_errors = &mut self.load_errors;
        for inst in &mut self.instances {
            if !inst.active { continue; }
            let w = if sw > 0.0 { sw } else { inst.store.data().window_width as f32 };
            let h = if sh > 0.0 { sh } else { inst.store.data().window_height as f32 };
            inst.store.data_mut().hud_rects.clear();
            inst.store.data_mut().hud_sprites.clear();
            inst.store.data_mut().hud_texts.clear();
            if let Ok(func) = inst.instance.get_typed_func::<(f32, f32), ()>(&inst.store, "dmod_pre_hud") {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, (w, h)) {
                    record_trap(inst, load_errors, "dmod_pre_hud", err);
                }
            } else if let Ok(func) = inst.instance.get_typed_func::<(), ()>(&inst.store, "dmod_pre_hud") {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, ()) {
                    record_trap(inst, load_errors, "dmod_pre_hud", err);
                }
            }
            let data = inst.store.data_mut();
            all_rects.extend(data.hud_rects.drain(..));
            all_sprites.extend(data.hud_sprites.drain(..));
            all_texts.extend(data.hud_texts.drain(..));
        }
        (all_rects, all_sprites, all_texts)
    }

    pub fn screen_render_full(&mut self, sw: f32, sh: f32, screen_id: i32) -> (Vec<DmodHudRect>, Vec<DmodHudSprite>, Vec<DmodHudText>) {
        let mut all_rects = Vec::new();
        let mut all_sprites = Vec::new();
        let mut all_texts = Vec::new();
        let load_errors = &mut self.load_errors;
        for inst in &mut self.instances {
            if !inst.active { continue; }
            let w = if sw > 0.0 { sw } else { inst.store.data().window_width as f32 };
            let h = if sh > 0.0 { sh } else { inst.store.data().window_height as f32 };
            inst.store.data_mut().hud_rects.clear();
            inst.store.data_mut().hud_sprites.clear();
            inst.store.data_mut().hud_texts.clear();
            inst.store.data_mut().screen_buttons.clear();
            if let Ok(func) = inst.instance.get_typed_func::<(f32, f32, i32), ()>(&inst.store, "dmod_on_screen_render") {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, (w, h, screen_id)) {
                    record_trap(inst, load_errors, "dmod_on_screen_render", err);
                }
            } else if let Ok(func) = inst.instance.get_typed_func::<(f32, f32, i32), ()>(&inst.store, "dmod_render_screen") {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, (w, h, screen_id)) {
                    record_trap(inst, load_errors, "dmod_render_screen", err);
                }
            }
            let data = inst.store.data_mut();
            all_rects.extend(data.hud_rects.drain(..));
            all_sprites.extend(data.hud_sprites.drain(..));
            all_texts.extend(data.hud_texts.drain(..));
        }
        (all_rects, all_sprites, all_texts)
    }

    pub fn update_world_env(&mut self, difficulty: i32, raining: bool, thundering: bool, gui_ticks: i32, server_addr: &str) {
        for inst in &mut self.instances {
            let d = inst.store.data_mut();
            d.difficulty = difficulty;
            d.is_raining = raining;
            d.is_thundering = thundering;
            d.gui_ticks = gui_ticks;
            if d.server_address != server_addr {
                d.server_address.clear();
                d.server_address.push_str(server_addr);
            }
        }
    }

    pub fn on_chat_receive(&mut self, msg: &str) -> bool {
        let mut cancelled = false;
        let bytes = msg.as_bytes();
        let n = bytes.len().min(2048);
        let order = self.ordered_active_indices(1);
        let load_errors = &mut self.load_errors;
        for idx in order {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            inst.store.data_mut().event_cancelled = false;
            if let Ok(func) = inst.instance.get_typed_func::<(i32, i32), i32>(&inst.store, "dmod_on_chat_receive").or_else(|_| inst.instance.get_typed_func::<(i32, i32), i32>(&inst.store, "dmod_on_chat")) {
                let call_res = {
                    let mut scope = GuestAllocScope::new(&inst.instance, &mut inst.store);
                    if let Ok(ptr) = scope.alloc_bytes(&bytes[..n]) {
                        refill_fuel(scope.store_mut());
                        Some(func.call(scope.store_mut(), (ptr, n as i32)))
                    } else {
                        None
                    }
                };
                if let Some(res) = call_res {
                    match res {
                        Ok(r) => {
                            if r != 0 || inst.store.data().event_cancelled {
                                cancelled = true;
                                break;
                            }
                        }
                        Err(err) => record_trap(inst, load_errors, "dmod_on_chat_receive", err),
                    }
                }
            }
        }
        cancelled
    }

    pub fn on_chat_send(&mut self, msg: &str) -> bool {
        let mut cancelled = false;
        let bytes = msg.as_bytes();
        let n = bytes.len().min(2048);
        let order = self.ordered_active_indices(2);
        let load_errors = &mut self.load_errors;
        for idx in order {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            inst.store.data_mut().event_cancelled = false;
            if let Ok(func) = inst.instance.get_typed_func::<(i32, i32), i32>(&inst.store, "dmod_on_chat_send") {
                let call_res = {
                    let mut scope = GuestAllocScope::new(&inst.instance, &mut inst.store);
                    if let Ok(ptr) = scope.alloc_bytes(&bytes[..n]) {
                        refill_fuel(scope.store_mut());
                        Some(func.call(scope.store_mut(), (ptr, n as i32)))
                    } else {
                        None
                    }
                };
                if let Some(res) = call_res {
                    match res {
                        Ok(r) => {
                            if r != 0 || inst.store.data().event_cancelled {
                                cancelled = true;
                                break;
                            }
                        }
                        Err(err) => record_trap(inst, load_errors, "dmod_on_chat_send", err),
                    }
                }
            }
        }
        cancelled
    }

    pub fn on_attack_block(&mut self, x: i32, y: i32, z: i32, face: i32) -> bool {
        let mut cancelled = false;
        let order = self.ordered_active_indices(3);
        let load_errors = &mut self.load_errors;
        for idx in order {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            inst.store.data_mut().event_cancelled = false;
            if let Ok(func) = inst.instance.get_typed_func::<(i32, i32, i32, i32), i32>(&inst.store, "dmod_on_attack_block") {
                refill_fuel(&mut inst.store);
                match func.call(&mut inst.store, (x, y, z, face)) {
                    Ok(res) => {
                        if res != 0 || inst.store.data().event_cancelled {
                            cancelled = true;
                            break;
                        }
                    }
                    Err(err) => record_trap(inst, load_errors, "dmod_on_attack_block", err),
                }
            }
        }
        cancelled
    }

    pub fn on_use_item(&mut self, hand: i32) -> bool {
        let mut cancelled = false;
        let order = self.ordered_active_indices(4);
        let load_errors = &mut self.load_errors;
        for idx in order {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            inst.store.data_mut().event_cancelled = false;
            if let Ok(func) = inst.instance.get_typed_func::<i32, i32>(&inst.store, "dmod_on_use_item").or_else(|_| inst.instance.get_typed_func::<i32, i32>(&inst.store, "dmod_on_item_use")) {
                refill_fuel(&mut inst.store);
                match func.call(&mut inst.store, hand) {
                    Ok(res) => {
                        if res != 0 || inst.store.data().event_cancelled {
                            cancelled = true;
                            break;
                        }
                    }
                    Err(err) => record_trap(inst, load_errors, "dmod_on_use_item", err),
                }
            }
        }
        cancelled
    }

    pub fn drain_pending_payloads(&mut self) -> Vec<(String, Vec<u8>)> {
        let mut out = Vec::new();
        for inst in &mut self.instances {
            if !inst.active { continue; }
            out.extend(inst.store.data_mut().pending_payloads.drain(..));
        }
        out
    }

    pub fn drain_pending_titles(&mut self) -> Vec<super::dmod_parity::ParityTitlePacket> {
        let mut out = Vec::new();
        for inst in &mut self.instances {
            if !inst.active { continue; }
            out.extend(inst.store.data_mut().parity.pending_titles.drain(..));
        }
        out
    }

    pub fn drain_pending_dimension_teleports(&mut self) -> Vec<(i32, String, [f64; 3], [f32; 2])> {
        let mut out = Vec::new();
        for inst in &mut self.instances {
            if !inst.active { continue; }
            out.extend(inst.store.data_mut().parity.pending_dimension_teleports.drain(..));
        }
        out
    }

    pub fn drain_pending_tracking_payloads(&mut self) -> Vec<(i32, String, Vec<u8>)> {
        let mut out = Vec::new();
        for inst in &mut self.instances {
            if !inst.active { continue; }
            out.extend(inst.store.data_mut().parity.pending_tracking_payloads.drain(..));
        }
        out
    }

    pub fn freeze_static_registries(&mut self) {
        if let Ok(mut hub) = self.shared_registries.lock() {
            hub.freeze_static_registries();
        }
    }

    pub fn try_client_command(&mut self, raw: &str) -> bool {
        let trimmed = raw.trim();
        let mut parts = trimmed.splitn(2, char::is_whitespace);
        let cmd = parts.next().unwrap_or("").to_ascii_lowercase();
        let args = parts.next().unwrap_or("").trim();
        if cmd.is_empty() { return false; }
        let load_errors = &mut self.load_errors;
        for inst in &mut self.instances {
            if !inst.active { continue; }
            if !inst.store.data().client_commands.contains(&cmd) { continue; }
            if let Ok(func) = inst.instance.get_typed_func::<(i32, i32, i32, i32), i32>(&inst.store, "dmod_on_client_command").or_else(|_| inst.instance.get_typed_func::<(i32, i32, i32, i32), i32>(&inst.store, "dmod_on_command")) {
                if let Some(wasmi::Extern::Memory(mem)) = inst.instance.get_export(&inst.store, "memory") {
                    let cb = cmd.as_bytes();
                    let ab = args.as_bytes();
                    let cn = cb.len().min(256);
                    let an = ab.len().min(1024);
                    if mem.write(&mut inst.store, 4096, &cb[..cn]).is_ok()
                        && mem.write(&mut inst.store, 4352, &ab[..an]).is_ok()
                    {
                        refill_fuel(&mut inst.store);
                        match func.call(&mut inst.store, (4096, cn as i32, 4352, an as i32)) {
                            Ok(res) => {
                                if res != 0 { return true; }
                            }
                            Err(err) => record_trap(inst, load_errors, "dmod_on_client_command", err),
                        }
                    }
                }
            }
        }
        false
    }

    pub fn dispatch_keybind(&mut self, key_code: i32) -> bool {
        let mut handled = false;
        let load_errors = &mut self.load_errors;
        for inst in &mut self.instances {
            if !inst.active { continue; }
            let matched: Vec<String> = inst.store.data().keybinds.iter()
                .filter(|k| k.3 == key_code)
                .map(|k| k.0.clone())
                .collect();
            if matched.is_empty() { continue; }
            if let Ok(func) = inst.instance.get_typed_func::<(i32, i32), ()>(&inst.store, "dmod_on_keybind") {
                if let Some(wasmi::Extern::Memory(mem)) = inst.instance.get_export(&inst.store, "memory") {
                    for id in matched {
                        if !inst.active { break; }
                        let b = id.as_bytes();
                        let n = b.len().min(256);
                        if mem.write(&mut inst.store, 4096, &b[..n]).is_ok() {
                            refill_fuel(&mut inst.store);
                            if let Err(err) = func.call(&mut inst.store, (4096, n as i32)) {
                                record_trap(inst, load_errors, "dmod_on_keybind", err);
                            } else {
                                handled = true;
                            }
                        }
                    }
                }
            }
        }
        handled
    }

    pub fn item_tooltip_lines(&mut self, item_id: &str, count: i32, shift: bool, advanced: bool) -> Vec<(String, u32)> {
        let mut out = Vec::new();
        let flags = (i32::from(shift)) | (i32::from(advanced) << 1) | (i32::from(shift || advanced) << 2);
        let bytes = item_id.as_bytes();
        let n = bytes.len().min(256);
        let load_errors = &mut self.load_errors;
        for inst in &mut self.instances {
            if !inst.active { continue; }
            inst.store.data_mut().tooltip_extra_lines.clear();
            if let Ok(func) = inst.instance.get_typed_func::<(i32, i32, i32, i32), ()>(&inst.store, "dmod_on_item_tooltip").or_else(|_| inst.instance.get_typed_func::<(i32, i32, i32, i32), ()>(&inst.store, "dmod_on_tooltip")) {
                if let Some(wasmi::Extern::Memory(mem)) = inst.instance.get_export(&inst.store, "memory") {
                    if mem.write(&mut inst.store, 4096, &bytes[..n]).is_ok() {
                        refill_fuel(&mut inst.store);
                        if let Err(err) = func.call(&mut inst.store, (4096, n as i32, count, flags)) {
                            record_trap(inst, load_errors, "dmod_on_item_tooltip", err);
                        }
                    }
                }
            }
            out.extend(inst.store.data_mut().tooltip_extra_lines.drain(..));
        }
        out
    }

    pub fn collect_data_pack_files(&self, out: &mut Vec<(String, Vec<u8>)>) {
        for inst in &self.instances {
            if !inst.active { continue; }
            for (path, bytes) in &inst.store.data().data_pack_files {
                out.push((path.clone(), bytes.clone()));
            }
        }
    }

    pub fn drain_particles(&mut self) -> Vec<(String, [f64; 3], [f64; 3])> {
        let mut out = Vec::new();
        for inst in &mut self.instances {
            if !inst.active { continue; }
            out.extend(inst.store.data_mut().pending_particles.drain(..));
        }
        out
    }

    pub fn on_block_break(&mut self, x: i32, y: i32, z: i32) -> bool {
        let mut cancelled = false;
        let order = self.ordered_active_indices(5);
        let load_errors = &mut self.load_errors;
        for idx in order {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            inst.store.data_mut().event_cancelled = false;
            if let Ok(func) = inst.instance.get_typed_func::<(i32, i32, i32), i32>(&inst.store, "dmod_on_block_break") {
                refill_fuel(&mut inst.store);
                match func.call(&mut inst.store, (x, y, z)) {
                    Ok(res) => {
                        if res != 0 || inst.store.data().event_cancelled {
                            cancelled = true;
                            break;
                        }
                    }
                    Err(err) => record_trap(inst, load_errors, "dmod_on_block_break", err),
                }
            }
        }
        cancelled
    }

    pub fn on_interact_entity(&mut self, entity_id: i32, kind: &str, hand: i32) -> bool {
        let mut claimed = false;
        let bytes = kind.as_bytes();
        let n = bytes.len().min(256);
        let order = self.ordered_active_indices(6);
        let load_errors = &mut self.load_errors;
        for idx in order {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            inst.store.data_mut().event_cancelled = false;
            if let Ok(func) = inst.instance.get_typed_func::<(i32, i32, i32, i32), i32>(&inst.store, "dmod_on_interact_entity") {
                if let Some(wasmi::Extern::Memory(mem)) = inst.instance.get_export(&inst.store, "memory") {
                    if mem.write(&mut inst.store, 4096, &bytes[..n]).is_ok() {
                        refill_fuel(&mut inst.store);
                        match func.call(&mut inst.store, (entity_id, 4096, n as i32, hand)) {
                            Ok(res) => {
                                if res != 0 || inst.store.data().event_cancelled {
                                    claimed = true;
                                    break;
                                }
                            }
                            Err(err) => record_trap(inst, load_errors, "dmod_on_interact_entity", err),
                        }
                    }
                }
            }
        }
        claimed
    }

    pub fn world_render(&mut self, partial: f32) -> (Vec<DmodWorldModel>, Vec<DmodWorldCuboid>, Vec<DmodWorldText>) {
        let mut out_m = Vec::new();
        let mut out_c = Vec::new();
        let mut out_t = Vec::new();
        let load_errors = &mut self.load_errors;
        for inst in &mut self.instances {
            if !inst.active { continue; }
            super::dmod_parity::sync_parity_entities_from_host(inst.store.data_mut());
            inst.store.data_mut().world_models.clear();
            inst.store.data_mut().world_cuboids.clear();
            inst.store.data_mut().world_texts.clear();
            if let Ok(func) = inst.instance.get_typed_func::<f32, ()>(&inst.store, "dmod_world_render")
                .or_else(|_| inst.instance.get_typed_func::<f32, ()>(&inst.store, "dmod_render_world"))
            {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, partial) {
                    record_trap(inst, load_errors, "dmod_render_world", err);
                }
            } else if let Ok(func) = inst.instance.get_typed_func::<(), ()>(&inst.store, "dmod_world_render")
                .or_else(|_| inst.instance.get_typed_func::<(), ()>(&inst.store, "dmod_render_world"))
            {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, ()) {
                    record_trap(inst, load_errors, "dmod_render_world", err);
                }
            }
            if inst.active {
                if let Ok(func) = inst.instance.get_typed_func::<f32, ()>(&inst.store, "dmod_render_before_entities") {
                    refill_fuel(&mut inst.store);
                    if let Err(err) = func.call(&mut inst.store, partial) {
                        record_trap(inst, load_errors, "dmod_render_before_entities", err);
                    }
                } else if let Ok(func) = inst.instance.get_typed_func::<(), ()>(&inst.store, "dmod_render_before_entities") {
                    refill_fuel(&mut inst.store);
                    if let Err(err) = func.call(&mut inst.store, ()) {
                        record_trap(inst, load_errors, "dmod_render_before_entities", err);
                    }
                }
            }
            if inst.active {
                if let Ok(er_func) = inst.instance.get_typed_func::<(i32, f32), ()>(&inst.store, "dmod_on_entity_render") {
                    let mut entity_ids: Vec<i32> = inst.store.data().parity.entities.keys().copied().collect();
                    entity_ids.sort_unstable();
                    for eid in entity_ids {
                        if !inst.active { break; }
                        refill_fuel(&mut inst.store);
                        if let Err(err) = er_func.call(&mut inst.store, (eid, partial)) {
                            record_trap(inst, load_errors, "dmod_on_entity_render", err);
                        }
                    }
                }
            }
            for stage_hook in ["dmod_render_after_entities", "dmod_render_after_translucent", "dmod_render_last"] {
                if !inst.active { break; }
                if let Ok(func) = inst.instance.get_typed_func::<f32, ()>(&inst.store, stage_hook) {
                    refill_fuel(&mut inst.store);
                    if let Err(err) = func.call(&mut inst.store, partial) {
                        record_trap(inst, load_errors, stage_hook, err);
                    }
                } else if let Ok(func) = inst.instance.get_typed_func::<(), ()>(&inst.store, stage_hook) {
                    refill_fuel(&mut inst.store);
                    if let Err(err) = func.call(&mut inst.store, ()) {
                        record_trap(inst, load_errors, stage_hook, err);
                    }
                }
            }
            let d = inst.store.data_mut();
            out_m.extend(d.world_models.drain(..));
            out_c.extend(d.world_cuboids.drain(..));
            out_t.extend(d.world_texts.drain(..));
        }
        (out_m, out_c, out_t)
    }

    pub fn client_command_names(&self) -> Vec<String> {
        let mut out = Vec::new();
        for inst in &self.instances {
            if !inst.active { continue; }
            for c in &inst.store.data().client_commands {
                if !out.contains(c) { out.push(c.clone()); }
            }
        }
        out
    }

    pub fn dispatch_world_events(&mut self) {
        let block_ev: Vec<_> = DMOD_BLOCK_CHANGES
            .get()
            .and_then(|m| m.lock().ok().map(|mut g| g.drain(..).collect()))
            .unwrap_or_default();
        let fluid_ev: Vec<_> = DMOD_FLUID_CHANGES
            .get()
            .and_then(|m| m.lock().ok().map(|mut g| g.drain(..).collect()))
            .unwrap_or_default();
        if block_ev.is_empty() && fluid_ev.is_empty() { return; }
        let load_errors = &mut self.load_errors;
        for inst in &mut self.instances {
            if !inst.active { continue; }
            if !block_ev.is_empty() {
                if let Ok(func) = inst.instance.get_typed_func::<(i32, i32, i32, i32, i32), ()>(&inst.store, "dmod_on_block_changed") {
                    for &(pos, old_id, new_id) in &block_ev {
                        if !inst.active { break; }
                        refill_fuel(&mut inst.store);
                        if let Err(err) = func.call(&mut inst.store, (pos[0], pos[1], pos[2], old_id as i32, new_id as i32)) {
                            record_trap(inst, load_errors, "dmod_on_block_changed", err);
                        }
                    }
                }
            }
            if !inst.active { continue; }
            if !fluid_ev.is_empty() {
                if let Ok(func) = inst.instance.get_typed_func::<(i32, i32, i32, i32, i32), ()>(&inst.store, "dmod_on_fluid_changed") {
                    for &(pos, from_l, to_l) in &fluid_ev {
                        if !inst.active { break; }
                        refill_fuel(&mut inst.store);
                        if let Err(err) = func.call(&mut inst.store, (pos[0], pos[1], pos[2], from_l, to_l)) {
                            record_trap(inst, load_errors, "dmod_on_fluid_changed", err);
                        }
                    }
                }
            }
        }
    }

    pub fn on_block_place(&mut self, x: i32, y: i32, z: i32) -> bool {
        let mut cancelled = false;
        let order = self.ordered_active_indices(7);
        let load_errors = &mut self.load_errors;
        for idx in order {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            inst.store.data_mut().event_cancelled = false;
            if let Ok(func) = inst.instance.get_typed_func::<(i32, i32, i32), i32>(&inst.store, "dmod_on_block_place") {
                refill_fuel(&mut inst.store);
                match func.call(&mut inst.store, (x, y, z)) {
                    Ok(res) => {
                        if res != 0 || inst.store.data().event_cancelled {
                            cancelled = true;
                            break;
                        }
                    }
                    Err(err) => record_trap(inst, load_errors, "dmod_on_block_place", err),
                }
            }
        }
        cancelled
    }

    pub fn update_world_probes(
        &mut self,
        blocks: HashMap<(i32, i32, i32), String>,
        entity_count: i32,
        nearest: Option<(i32, [f64; 3], f32)>,
    ) {
        for inst in &mut self.instances {
            let d = inst.store.data_mut();
            d.local_blocks = blocks.clone();
            d.nearby_entity_count = entity_count;
            d.nearest_entity = nearest;
            super::dmod_parity::sync_parity_entities_from_host(d);
        }
    }

    pub fn update_parity_entities(&mut self, snapshots: &[super::dmod_parity::ParityEntitySnapshot]) {
        for inst in &mut self.instances {
            let map = &mut inst.store.data_mut().parity.entities;
            map.clear();
            for snap in snapshots {
                map.insert(snap.entity_id, snap.clone());
            }
        }
    }

    pub fn screen_buttons(&self) -> Vec<DmodScreenButton> {
        let mut out = Vec::new();
        for inst in &self.instances {
            if !inst.active { continue; }
            out.extend(inst.store.data().screen_buttons.iter().cloned());
        }
        out
    }

    pub fn click_screen_button(&mut self, mx: f32, my: f32) -> bool {
        let load_errors = &mut self.load_errors;
        for inst in &mut self.instances {
            if !inst.active { continue; }
            let hit = inst.store.data().screen_buttons.iter()
                .find(|b| mx >= b.x && mx <= b.x + b.w && my >= b.y && my <= b.y + b.h)
                .map(|b| b.id);
            if let Some(id) = hit {
                if let Ok(func) = inst.instance.get_typed_func::<i32, ()>(&inst.store, "dmod_on_screen_button") {
                    refill_fuel(&mut inst.store);
                    if let Err(err) = func.call(&mut inst.store, id) {
                        record_trap(inst, load_errors, "dmod_on_screen_button", err);
                    }
                }
                return true;
            }
        }
        false
    }

    pub fn drain_world_commands(&mut self) -> Vec<String> {
        let mut out = Vec::new();
        for inst in &mut self.instances {
            if !inst.active { continue; }
            out.extend(inst.store.data_mut().pending_world_commands.drain(..));
        }
        out
    }

    pub fn drain_world_sounds(&mut self) -> Vec<(String, [f64; 3], f32, f32)> {
        let mut out = Vec::new();
        for inst in &mut self.instances {
            if !inst.active { continue; }
            out.extend(inst.store.data_mut().pending_world_sounds.drain(..));
        }
        out
    }

    pub fn update_food_snapshot(
        &mut self,
        saturation: f32,
        exhaustion: f32,
        absorption: f32,
        tick_count: i64,
        hardcore: bool,
        status_mask: i32,
        armor: i32,
        mounted_health: bool,
        main_food: DmodFoodInfo,
        off_food: DmodFoodInfo,
    ) {
        for inst in &mut self.instances {
            let d = inst.store.data_mut();
            d.player_saturation = saturation;
            d.player_exhaustion = exhaustion;
            d.player_absorption = absorption;
            d.tick_count = tick_count;
            d.is_hardcore = hardcore;
            d.player_status_mask = status_mask;
            d.player_armor = armor;
            d.mounted_with_health = mounted_health;
            d.held_food = [main_food, off_food];
        }
    }

    pub fn tooltip_size(&mut self, food: DmodFoodInfo) -> [f32; 2] {
        if !food.is_food {
            return [0.0, 0.0];
        }
        let mut total_w: f32 = 0.0;
        let mut total_h: f32 = 0.0;
        let load_errors = &mut self.load_errors;
        for inst in &mut self.instances {
            if !inst.active {
                continue;
            }
            if let Ok(func) = inst.instance.get_typed_func::<(i32, f32, i32, i32, f32), i64>(&inst.store, "dmod_on_tooltip_size") {
                refill_fuel(&mut inst.store);
                match func.call(&mut inst.store, (
                    food.nutrition as i32,
                    food.saturation,
                    i32::from(food.can_always_eat),
                    i32::from(food.is_rotten),
                    food.regen_hp,
                )) {
                    Ok(packed) => {
                        let w = ((packed >> 16) & 0xFFFF) as f32;
                        let h = (packed & 0xFFFF) as f32;
                        total_w = total_w.max(w);
                        total_h += h;
                    }
                    Err(err) => record_trap(inst, load_errors, "dmod_on_tooltip_size", err),
                }
            }
        }
        [total_w, total_h]
    }

    pub fn tooltip_draw(&mut self, food: DmodFoodInfo, x: f32, y: f32) -> (Vec<DmodHudRect>, Vec<DmodHudSprite>, Vec<DmodHudText>) {
        let mut all_rects = Vec::new();
        let mut all_sprites = Vec::new();
        let mut all_texts = Vec::new();
        if !food.is_food {
            return (all_rects, all_sprites, all_texts);
        }
        let load_errors = &mut self.load_errors;
        for inst in &mut self.instances {
            if !inst.active {
                continue;
            }
            inst.store.data_mut().hud_rects.clear();
            inst.store.data_mut().hud_sprites.clear();
            inst.store.data_mut().hud_texts.clear();
            if let Ok(func) = inst.instance.get_typed_func::<(f32, f32, i32, f32, i32, i32, f32), ()>(&inst.store, "dmod_on_tooltip_draw") {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, (
                    x,
                    y,
                    food.nutrition as i32,
                    food.saturation,
                    i32::from(food.can_always_eat),
                    i32::from(food.is_rotten),
                    food.regen_hp,
                )) {
                    record_trap(inst, load_errors, "dmod_on_tooltip_draw", err);
                }
            }
            let d = inst.store.data_mut();
            all_rects.extend(d.hud_rects.drain(..));
            all_sprites.extend(d.hud_sprites.drain(..));
            all_texts.extend(d.hud_texts.drain(..));
        }
        (all_rects, all_sprites, all_texts)
    }

    pub fn cached_debug_lines(&self) -> &[String] {
        &self.cached_debug_lines
    }

    pub fn debug_lines(&mut self) -> Vec<String> {
        let mut out = Vec::new();
        let load_errors = &mut self.load_errors;
        for inst in &mut self.instances {
            if !inst.active {
                continue;
            }
            inst.store.data_mut().debug_lines.clear();
            if let Ok(func) = inst.instance.get_typed_func::<(), ()>(&inst.store, "dmod_on_debug_lines") {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, ()) {
                    record_trap(inst, load_errors, "dmod_on_debug_lines", err);
                }
            }
            out.extend(inst.store.data_mut().debug_lines.drain(..));
        }
        out
    }

    pub fn input(&mut self, key_or_btn: i32, action: i32) -> bool {
        let mut consumed = false;
        let load_errors = &mut self.load_errors;
        for inst in &mut self.instances {
            if !inst.active {
                continue;
            }
            if let Ok(func) = inst
                .instance
                .get_typed_func::<(i32, i32), i32>(&inst.store, "dmod_input")
            {
                refill_fuel(&mut inst.store);
                match func.call(&mut inst.store, (key_or_btn, action)) {
                    Ok(ret) => {
                        if ret != 0 {
                            consumed = true;
                        }
                    }
                    Err(err) => record_trap(inst, load_errors, "dmod_input", err),
                }
            }
            if inst.active {
                let hook = if key_or_btn < 16 { "dmod_on_mouse" } else { "dmod_on_key" };
                if let Ok(func) = inst.instance.get_typed_func::<(i32, i32), i32>(&inst.store, hook) {
                    refill_fuel(&mut inst.store);
                    match func.call(&mut inst.store, (key_or_btn, action)) {
                        Ok(ret) => {
                            if ret != 0 {
                                consumed = true;
                            }
                        }
                        Err(err) => record_trap(inst, load_errors, hook, err),
                    }
                } else if let Ok(func) = inst.instance.get_typed_func::<(i32, i32), ()>(&inst.store, hook) {
                    refill_fuel(&mut inst.store);
                    if let Err(err) = func.call(&mut inst.store, (key_or_btn, action)) {
                        record_trap(inst, load_errors, hook, err);
                    }
                }
            }
        }
        consumed
    }

    pub fn settings_click(&mut self, btn_id: i32) {
        let load_errors = &mut self.load_errors;
        for inst in &mut self.instances {
            if let Ok(func) = inst
                .instance
                .get_typed_func::<(i32,), ()>(&inst.store, "dmod_settings_click")
            {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, (btn_id,)) {
                    record_trap(inst, load_errors, "dmod_settings_click", err);
                }
            } else if let Ok(func) = inst
                .instance
                .get_typed_func::<(i32,), ()>(&inst.store, "dmod_on_setting_click")
            {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, (btn_id,)) {
                    record_trap(inst, load_errors, "dmod_on_setting_click", err);
                }
            } else if let Ok(func) = inst
                .instance
                .get_typed_func::<(i32,), ()>(&inst.store, "dmod_on_setting_button")
            {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, (btn_id,)) {
                    record_trap(inst, load_errors, "dmod_on_setting_button", err);
                }
            }
        }
    }

    fn parse_saved_bool(val: &serde_json::Value) -> Option<bool> {
        if let Some(b) = val.as_bool() {
            return Some(b);
        }
        if let Some(n) = val.as_i64() {
            return Some(n != 0);
        }
        if let Some(s) = val.as_str() {
            let t = s.trim();
            if t.eq_ignore_ascii_case("true") || t == "1" || t.eq_ignore_ascii_case("on") {
                return Some(true);
            }
            if t.eq_ignore_ascii_case("false") || t == "0" || t.eq_ignore_ascii_case("off") {
                return Some(false);
            }
        }
        None
    }

    fn parse_saved_f32(val: &serde_json::Value) -> Option<f32> {
        if let Some(f) = val.as_f64() {
            return Some(f as f32);
        }
        if let Some(s) = val.as_str() {
            return s.trim().parse::<f32>().ok();
        }
        None
    }

    fn parse_saved_color(val: &serde_json::Value) -> Option<u32> {
        if let Some(u) = val.as_u64() {
            return Some(u as u32);
        }
        if let Some(i) = val.as_i64() {
            return Some(i as u32);
        }
        if let Some(s) = val.as_str() {
            let trimmed = s.trim().trim_start_matches('#').trim_start_matches("0x").trim_start_matches("0X");
            if trimmed.len() == 6 {
                if let Ok(rgb) = u32::from_str_radix(trimmed, 16) {
                    return Some(0xFF00_0000 | rgb);
                }
            } else if trimmed.len() == 8 {
                if let Ok(argb) = u32::from_str_radix(trimmed, 16) {
                    return Some(argb);
                }
            }
        }
        None
    }

    fn parse_saved_dropdown_idx(val: &serde_json::Value, options: Option<&[String]>) -> Option<i32> {
        if let Some(i) = val.as_i64() {
            return Some(i as i32);
        }
        if let Some(s) = val.as_str() {
            let trimmed = s.trim();
            if let Ok(i) = trimmed.parse::<i32>() {
                return Some(i);
            }
            if let Some(opts) = options {
                if let Some(pos) = opts.iter().position(|o| o == trimmed) {
                    return Some(pos as i32);
                }
                if let Some(pos) = opts.iter().position(|o| o.eq_ignore_ascii_case(trimmed)) {
                    return Some(pos as i32);
                }
            }
        }
        None
    }

    fn reapply_saved_settings_for(
        game_dir: &std::path::Path,
        mod_id: &str,
        instance: &wasmi::Instance,
        store: &mut wasmi::Store<DmodHostState>,
    ) {
        let (_, per_mod_map) = load_and_migrate_mod_config(game_dir, mod_id);

        if !per_mod_map.is_empty() {
            let fields = store.data().parity.runtime_settings.clone();
            for field in fields {
                let namespaced_key = format!("{}.{}", mod_id, field.key);
                let setting_id_key = format!("setting_{}", field.id);
                let raw_id_key = field.id.to_string();
                let matched_val = per_mod_map
                    .get(&field.key)
                    .or_else(|| per_mod_map.get(&namespaced_key))
                    .or_else(|| per_mod_map.get(&setting_id_key))
                    .or_else(|| per_mod_map.get(&raw_id_key));
                let Some(val) = matched_val else {
                    continue;
                };
                match field.field_type.as_str() {
                    "toggle" => {
                        if let Some(b) = Self::parse_saved_bool(val) {
                            if let Some(entry) = store.data_mut().parity.setting_toggles.get_mut(&field.id) {
                                entry.1 = b;
                            }
                            if let Ok(func) = instance.get_typed_func::<(i32, i32), ()>(&*store, "dmod_on_setting_change_i32") {
                                refill_fuel(store);
                                let _ = func.call(&mut *store, (field.id, if b { 1 } else { 0 }));
                            }
                        }
                    }
                    "slider" => {
                        if let Some(f) = Self::parse_saved_f32(val) {
                            if let Some(entry) = store.data_mut().parity.setting_sliders.get_mut(&field.id) {
                                entry.4 = f;
                            }
                            if let Ok(func) = instance.get_typed_func::<(i32, f32), ()>(&*store, "dmod_on_setting_change_f32") {
                                refill_fuel(store);
                                let _ = func.call(&mut *store, (field.id, f));
                            } else if let Ok(func_i) = instance.get_typed_func::<(i32, i32), ()>(&*store, "dmod_on_setting_change_i32") {
                                refill_fuel(store);
                                let _ = func_i.call(&mut *store, (field.id, f.round() as i32));
                            }
                        }
                    }
                    "dropdown" => {
                        if let Some(idx) = Self::parse_saved_dropdown_idx(val, field.options.as_deref()) {
                            if let Some(entry) = store.data_mut().parity.setting_dropdowns.get_mut(&field.id) {
                                entry.2 = idx;
                            }
                            if let Ok(func) = instance.get_typed_func::<(i32, i32), ()>(&*store, "dmod_on_setting_change_i32") {
                                refill_fuel(store);
                                let _ = func.call(&mut *store, (field.id, idx));
                            }
                        }
                    }
                    "color" => {
                        if let Some(argb) = Self::parse_saved_color(val) {
                            if let Some(entry) = store.data_mut().parity.setting_colors.get_mut(&field.id) {
                                entry.1 = argb;
                            }
                            if let Ok(func) = instance.get_typed_func::<(i32, i32), ()>(&*store, "dmod_on_setting_change_i32") {
                                refill_fuel(store);
                                let _ = func.call(&mut *store, (field.id, argb as i32));
                            }
                        }
                    }
                    "text" => {
                        let text_val = val
                            .as_str()
                            .map(|s| s.to_string())
                            .unwrap_or_else(|| val.to_string());
                        if let Some(entry) = store.data_mut().parity.setting_texts.get_mut(&field.id) {
                            entry.1 = text_val.clone();
                        }
                        if let Ok(func) = instance.get_typed_func::<(i32, i32, i32), ()>(&*store, "dmod_on_setting_change_str") {
                            let mut scope = GuestAllocScope::new(instance, store);
                            if let Ok(ptr) = scope.alloc_bytes(text_val.as_bytes()) {
                                refill_fuel(scope.store_mut());
                                let _ = func.call(scope.store_mut(), (field.id, ptr, text_val.len() as i32));
                            }
                        }
                    }
                    _ => {}
                }
            }
        }

        let legacy_json = std::fs::read_to_string(game_dir.join("diamond-mod-settings.json"))
            .ok()
            .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok());
        let buttons = store.data().setting_buttons.clone();
        for b in buttons {
            let namespaced_key = format!("{}.{}", mod_id, b.key);
            let wanted_opt = per_mod_map
                .get(&b.key)
                .or_else(|| per_mod_map.get(&namespaced_key))
                .and_then(Self::parse_saved_bool)
                .or_else(|| {
                    legacy_json.as_ref().and_then(|json| {
                        json.get(&namespaced_key)
                            .and_then(Self::parse_saved_bool)
                            .or_else(|| json.get(&b.key).and_then(Self::parse_saved_bool))
                    })
                });
            if let Some(wanted) = wanted_opt {
                let label_up = b.label.to_uppercase();
                let currently_on = label_up.contains(": ON") || label_up.contains(": ENABLED");
                let currently_off = label_up.contains(": OFF") || label_up.contains(": DISABLED");
                if (wanted && currently_off) || (!wanted && currently_on) {
                    if let Ok(click_fn) = instance.get_typed_func::<i32, ()>(&*store, "dmod_settings_click") {
                        refill_fuel(store);
                        let _ = click_fn.call(&mut *store, b.id);
                    } else if let Ok(click_fn2) = instance.get_typed_func::<i32, ()>(&*store, "dmod_on_setting_button") {
                        refill_fuel(store);
                        let _ = click_fn2.call(&mut *store, b.id);
                    } else if let Ok(click_fn3) = instance.get_typed_func::<i32, ()>(&*store, "dmod_on_setting_click") {
                        refill_fuel(store);
                        let _ = click_fn3.call(&mut *store, b.id);
                    }
                }
            }
        }
    }

    fn persist_button_states_to_disk(game_dir: &std::path::Path, buttons: &[DmodSettingButton]) {
        let mod_settings_path = game_dir.join("diamond-mod-settings.json");
        let mut root = std::fs::read_to_string(&mod_settings_path)
            .ok()
            .and_then(|t| serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(&t).ok())
            .unwrap_or_default();
        let mut changed = false;
        for b in buttons {
            if b.key.is_empty() {
                continue;
            }
            let up = b.label.to_uppercase();
            let val = if up.contains(": ON") || up.contains(": ENABLED") {
                Some(true)
            } else if up.contains(": OFF") || up.contains(": DISABLED") {
                Some(false)
            } else {
                None
            };
            if let Some(v) = val {
                root.insert(b.key.clone(), serde_json::Value::Bool(v));
                changed = true;
            }
        }
        if changed {
            if let Ok(out) = serde_json::to_string_pretty(&serde_json::Value::Object(root)) {
                let _ = std::fs::write(&mod_settings_path, out);
            }
        }
    }

    pub fn settings_click_for(&mut self, mod_id: &str, button_index: usize) {
        let game_dir = self.game_dir.clone();
        let load_errors = &mut self.load_errors;
        for inst in &mut self.instances {
            if inst.manifest.id != mod_id {
                continue;
            }
            if inst.store.data().setting_buttons.is_empty()
                && button_index < inst.store.data().declarative_settings.len()
            {
                let (key, next_val) = {
                    let data = inst.store.data_mut();
                    let spec = data.declarative_settings[button_index].clone();
                    let cur = data
                        .typed_configs
                        .get(&spec.key)
                        .cloned()
                        .unwrap_or_else(|| spec.default_value.clone());
                    let next = spec.next_value(&cur);
                    data.typed_configs.insert(spec.key.clone(), next.clone());
                    if let Ok(json) = serde_json::to_string_pretty(&data.typed_configs) {
                        if let Some(ref path) = data.config_file {
                            if let Some(parent) = path.parent() {
                                let _ = std::fs::create_dir_all(parent);
                            }
                            let _ = std::fs::write(path, &json);
                        }
                        let unified_path = unified_mod_config_path(&game_dir, &inst.manifest.id);
                        if let Some(parent) = unified_path.parent() {
                            let _ = std::fs::create_dir_all(parent);
                        }
                        let _ = std::fs::write(&unified_path, &json);
                    }
                    (spec.key, next)
                };
                let _ = (&key, &next_val);
                if let Ok(func) = inst
                    .instance
                    .get_typed_func::<(), ()>(&inst.store, "dmod_on_config_change")
                {
                    refill_fuel(&mut inst.store);
                    let _ = func.call(&mut inst.store, ());
                } else if let Ok(func) = inst
                    .instance
                    .get_typed_func::<(), ()>(&inst.store, "dmod_on_config_reload")
                {
                    refill_fuel(&mut inst.store);
                    let _ = func.call(&mut inst.store, ());
                }
                continue;
            }
            let btn_id = inst
                .store
                .data()
                .setting_buttons
                .get(button_index)
                .map(|b| b.id)
                .unwrap_or(button_index as i32);
            if let Ok(func) = inst
                .instance
                .get_typed_func::<(i32,), ()>(&inst.store, "dmod_settings_click")
            {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, (btn_id,)) {
                    record_trap(inst, load_errors, "dmod_settings_click", err);
                }
            } else if let Ok(func) = inst
                .instance
                .get_typed_func::<(i32,), ()>(&inst.store, "dmod_on_setting_click")
            {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, (btn_id,)) {
                    record_trap(inst, load_errors, "dmod_on_setting_click", err);
                }
            } else if let Ok(func) = inst
                .instance
                .get_typed_func::<(i32,), ()>(&inst.store, "dmod_on_setting_button")
            {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, (btn_id,)) {
                    record_trap(inst, load_errors, "dmod_on_setting_button", err);
                }
            }
            Self::persist_button_states_to_disk(&game_dir, &inst.store.data().setting_buttons);
        }
    }

    pub fn setting_buttons_for(&self, mod_id: &str) -> Vec<String> {
        for inst in &self.instances {
            if inst.manifest.id == mod_id {
                let data = inst.store.data();
                if !data.setting_buttons.is_empty() {
                    return data
                        .setting_buttons
                        .iter()
                        .map(|b| b.label.clone())
                        .collect();
                }
                if !data.declarative_settings.is_empty() {
                    return data
                        .declarative_settings
                        .iter()
                        .map(|spec| {
                            let cur = data
                                .typed_configs
                                .get(&spec.key)
                                .map(|s| s.as_str())
                                .unwrap_or(spec.default_value.as_str());
                            spec.format_button_label(cur)
                        })
                        .collect();
                }
            }
        }
        Vec::new()
    }

    pub fn has_mod(&self, mod_id: &str) -> bool {
        self.instances.iter().any(|i| i.manifest.id == mod_id)
    }

    pub fn drain_chat_messages(&mut self) -> Vec<String> {
        let mut messages = Vec::new();
        for inst in &mut self.instances {
            messages.extend(inst.store.data_mut().chat_messages.drain(..));
        }
        messages
    }

    pub fn drain_world_lines(&mut self) -> Vec<DmodWorldLine> {
        let mut out = Vec::new();
        for inst in &mut self.instances {
            if inst.active {
                out.extend(inst.store.data_mut().world_lines.drain(..));
            } else {
                inst.store.data_mut().world_lines.clear();
            }
        }
        out
    }

    pub fn take_sound_clicks(&mut self) -> u32 {
        let mut clicks = 0;
        for inst in &mut self.instances {
            clicks += std::mem::take(&mut inst.store.data_mut().sound_clicks);
        }
        clicks
    }

    pub fn update_snapshot(
        &mut self,
        fps: i32,
        w: i32,
        h: i32,
        in_world: bool,
        screen_id: i32,
        world_time: i64,
        player_flags: i32,
        hp: f32,
        max_hp: f32,
        pos: [f64; 3],
        vel: [f64; 3],
        rot: [f32; 2],
        delta: [f32; 2],
        hunger: i32,
        air: i32,
        gamemode: i32,
        selected_slot: i32,
        dimension: i32,
        is_multiplayer: bool,
    ) {
        for inst in &mut self.instances {
            let data = inst.store.data_mut();
            data.fps = fps;
            data.window_width = w;
            data.window_height = h;
            let prev_screen = data.screen_id;
            data.in_world = in_world;
            data.screen_id = screen_id;
            data.world_time = world_time;
            data.player_flags = player_flags;
            data.player_hp = hp;
            data.player_max_hp = max_hp;
            data.player_pos = pos;
            data.player_vel = vel;
            data.player_rot = rot;
            data.mouse_delta = delta;
            data.player_hunger = hunger;
            data.player_air = air;
            data.player_gamemode = gamemode;
            data.selected_slot = selected_slot;
            let prev_dim = data.dimension;
            data.dimension = dimension;
            data.is_multiplayer = is_multiplayer;
            let was_in = data.world_was_in;
            data.world_was_in = in_world;
            if inst.active && was_in && in_world && prev_dim != dimension {
                if let Ok(func) = inst.instance.get_typed_func::<(i32, i32), ()>(&inst.store, "dmod_on_dimension_change") {
                    refill_fuel(&mut inst.store);
                    if let Err(err) = func.call(&mut inst.store, (prev_dim, dimension)) {
                        record_trap(inst, &mut self.load_errors, "dmod_on_dimension_change", err);
                    }
                }
            }
            if inst.active && prev_screen != screen_id {
                if prev_screen != 0 {
                    if let Ok(func) = inst.instance.get_typed_func::<i32, ()>(&inst.store, "dmod_on_screen_close") {
                        refill_fuel(&mut inst.store);
                        if let Err(err) = func.call(&mut inst.store, prev_screen) {
                            record_trap(inst, &mut self.load_errors, "dmod_on_screen_close", err);
                        }
                    } else if let Ok(func) = inst.instance.get_typed_func::<(), ()>(&inst.store, "dmod_on_screen_close") {
                        refill_fuel(&mut inst.store);
                        if let Err(err) = func.call(&mut inst.store, ()) {
                            record_trap(inst, &mut self.load_errors, "dmod_on_screen_close", err);
                        }
                    }
                }
                if inst.active && screen_id != 0 {
                    if let Ok(func) = inst.instance.get_typed_func::<i32, ()>(&inst.store, "dmod_on_screen_open") {
                        refill_fuel(&mut inst.store);
                        if let Err(err) = func.call(&mut inst.store, screen_id) {
                            record_trap(inst, &mut self.load_errors, "dmod_on_screen_open", err);
                        }
                    } else if let Ok(func) = inst.instance.get_typed_func::<(), ()>(&inst.store, "dmod_on_screen_open") {
                        refill_fuel(&mut inst.store);
                        if let Err(err) = func.call(&mut inst.store, ()) {
                            record_trap(inst, &mut self.load_errors, "dmod_on_screen_open", err);
                        }
                    }
                }
            }
            if inst.active && !was_in && in_world {
                if let Ok(func) = inst.instance.get_typed_func::<(), ()>(&inst.store, "dmod_on_world_join") {
                    refill_fuel(&mut inst.store);
                    if let Err(err) = func.call(&mut inst.store, ()) {
                        record_trap(inst, &mut self.load_errors, "dmod_on_world_join", err);
                    }
                } else if let Ok(func) = inst.instance.get_typed_func::<(), ()>(&inst.store, "dmod_on_world_load") {
                    refill_fuel(&mut inst.store);
                    if let Err(err) = func.call(&mut inst.store, ()) {
                        record_trap(inst, &mut self.load_errors, "dmod_on_world_load", err);
                    }
                }
                if inst.active {
                    if let Ok(func) = inst.instance.get_typed_func::<(), ()>(&inst.store, "dmod_on_player_join") {
                        refill_fuel(&mut inst.store);
                        if let Err(err) = func.call(&mut inst.store, ()) {
                            record_trap(inst, &mut self.load_errors, "dmod_on_player_join", err);
                        }
                    }
                }
                if inst.active {
                    Self::reapply_saved_settings_for(&self.game_dir, &inst.manifest.id, &inst.instance, &mut inst.store);
                }
            } else if inst.active && was_in && !in_world {
                if let Ok(func) = inst.instance.get_typed_func::<(), ()>(&inst.store, "dmod_on_world_leave") {
                    refill_fuel(&mut inst.store);
                    if let Err(err) = func.call(&mut inst.store, ()) {
                        record_trap(inst, &mut self.load_errors, "dmod_on_world_leave", err);
                    }
                } else if let Ok(func) = inst.instance.get_typed_func::<(), ()>(&inst.store, "dmod_on_world_unload") {
                    refill_fuel(&mut inst.store);
                    if let Err(err) = func.call(&mut inst.store, ()) {
                        record_trap(inst, &mut self.load_errors, "dmod_on_world_unload", err);
                    }
                }
                if inst.active {
                    if let Ok(func) = inst.instance.get_typed_func::<(), ()>(&inst.store, "dmod_on_player_leave") {
                        refill_fuel(&mut inst.store);
                        if let Err(err) = func.call(&mut inst.store, ()) {
                            record_trap(inst, &mut self.load_errors, "dmod_on_player_leave", err);
                        }
                    }
                }
            }
        }
    }

    pub fn set_light_level(&mut self, light: i32) {
        for inst in &mut self.instances {
            inst.store.data_mut().light_level = light.clamp(0, 15);
        }
    }

    pub fn set_key_held(&mut self, key: i32, held: bool) {
        for inst in &mut self.instances {
            let data = inst.store.data_mut();
            if held {
                data.keys_held.insert(key);
            } else {
                data.keys_held.remove(&key);
            }
        }
    }

    pub fn winit_to_glfw_key(code: winit::keyboard::KeyCode) -> Option<i32> {
        use winit::keyboard::KeyCode as K;
        Some(match code {
            K::KeyA => 65, K::KeyB => 66, K::KeyC => 67, K::KeyD => 68, K::KeyE => 69,
            K::KeyF => 70, K::KeyG => 71, K::KeyH => 72, K::KeyI => 73, K::KeyJ => 74,
            K::KeyK => 75, K::KeyL => 76, K::KeyM => 77, K::KeyN => 78, K::KeyO => 79,
            K::KeyP => 80, K::KeyQ => 81, K::KeyR => 82, K::KeyS => 83, K::KeyT => 84,
            K::KeyU => 85, K::KeyV => 86, K::KeyW => 87, K::KeyX => 88, K::KeyY => 89,
            K::KeyZ => 90,
            K::Digit0 => 48, K::Digit1 => 49, K::Digit2 => 50, K::Digit3 => 51, K::Digit4 => 52,
            K::Digit5 => 53, K::Digit6 => 54, K::Digit7 => 55, K::Digit8 => 56, K::Digit9 => 57,
            K::Space => 32, K::Escape => 256, K::Enter => 257, K::Tab => 258, K::Backspace => 259,
            K::Insert => 260, K::Delete => 261,
            K::ArrowRight => 262, K::ArrowLeft => 263, K::ArrowDown => 264, K::ArrowUp => 265,
            K::ShiftLeft => 340, K::ControlLeft => 341, K::AltLeft => 342, K::SuperLeft => 343,
            K::ShiftRight => 344, K::ControlRight => 345, K::AltRight => 346, K::SuperRight => 347,
            K::F1 => 290, K::F2 => 291, K::F3 => 292, K::F4 => 293, K::F5 => 294, K::F6 => 295,
            K::F7 => 296, K::F8 => 297, K::F9 => 298, K::F10 => 299, K::F11 => 300, K::F12 => 301,
            _ => return None,
        })
    }

    pub fn set_key_held_code(&mut self, code: winit::keyboard::KeyCode, held: bool) {
        self.set_key_held(code as i32, held);
        if let Some(glfw) = Self::winit_to_glfw_key(code) {
            self.set_key_held(glfw, held);
        }
    }

    pub fn dispatch_keybind_code(&mut self, code: winit::keyboard::KeyCode) -> bool {
        let mut handled = self.dispatch_keybind(code as i32);
        if let Some(glfw) = Self::winit_to_glfw_key(code) {
            if self.dispatch_keybind(glfw) {
                handled = true;
            }
        }
        handled
    }

    pub fn set_mouse_button_held(&mut self, btn: i32, held: bool) {
        for inst in &mut self.instances {
            let data = inst.store.data_mut();
            if held {
                data.mouse_buttons_held.insert(btn);
            } else {
                data.mouse_buttons_held.remove(&btn);
            }
        }
    }

    pub fn camera_yaw_offset(&self) -> f32 {
        self.camera_yaw_offset
    }

    pub fn camera_pitch_offset(&self) -> f32 {
        self.camera_pitch_offset
    }

    pub fn camera_roll_deg(&self) -> f32 {
        self.camera_roll_deg
    }

    pub fn camera_pos_offset(&self) -> [f32; 3] {
        self.camera_pos_offset
    }

    pub fn fov_scale(&self) -> f32 {
        self.fov_scale
    }

    pub fn fog_density(&self) -> f32 {
        self.fog_density
    }

    pub fn fog_color(&self) -> [f32; 4] {
        self.fog_color
    }

    pub fn sky_override(&self) -> Option<[f32; 3]> {
        self.sky_override
    }

    pub fn vignette(&self) -> [f32; 4] {
        self.vignette
    }

    pub fn fullbright_override(&self) -> bool {
        self.fullbright_override
    }

    pub fn gamma_override(&self) -> Option<f32> {
        self.gamma_override
    }

    pub fn hand_visuals(&self) -> DmodHandVisuals {
        self.hand_visuals
    }

    #[allow(clippy::too_many_arguments)]
    pub fn update_hand_snapshot(
        &mut self,
        offhand_item_name: String,
        offhand_item_count: i32,
        attack_held: bool,
        use_held: bool,
        using_item: bool,
        use_item_ticks: i32,
        use_item_remaining_ticks: i32,
        used_hand: i32,
        blocking: bool,
        swing_progress: [f32; 2],
        attack_strength: f32,
        crossbow_charged: [bool; 2],
        fishing_rod_cast: bool,
        main_hand_left: bool,
    ) {
        for inst in &mut self.instances {
            let d = inst.store.data_mut();
            d.offhand_item_name = offhand_item_name.clone();
            d.offhand_item_count = offhand_item_count;
            d.attack_held = attack_held;
            d.use_held = use_held;
            d.using_item = using_item;
            d.use_item_ticks = use_item_ticks;
            d.use_item_remaining_ticks = use_item_remaining_ticks;
            d.used_hand = used_hand;
            d.blocking = blocking;
            d.swing_progress = swing_progress;
            d.attack_strength = attack_strength;
            d.crossbow_charged = crossbow_charged;
            d.fishing_rod_cast = fishing_rod_cast;
            d.main_hand_left = main_hand_left;
        }
    }

    pub fn installed_mods(&self) -> &[DmodManifest] {
        &self.installed_manifests
    }

    pub fn all_setting_buttons(&self) -> Vec<DmodSettingButton> {
        let mut out = Vec::new();
        for inst in &self.instances {
            out.extend(inst.store.data().setting_buttons.clone());
        }
        out
    }

    pub fn update_container_cursor_fast(
        &mut self,
        content_hash: u64,
        container_type: i32,
        hovered_slot: i32,
        cursor: (f32, f32),
        shift: bool,
        ctrl: bool,
        alt: bool,
    ) -> (bool, bool) {
        if container_type <= 0 {
            self.last_container_hash = 0;
            for inst in &mut self.instances {
                let d = inst.store.data_mut();
                d.container_type = 0;
                d.hovered_slot = -1;
                d.cursor_x = cursor.0;
                d.cursor_y = cursor.1;
                d.shift_down = shift;
                d.ctrl_down = ctrl;
                d.alt_down = alt;
            }
            return (true, false);
        }
        if self.last_container_hash != content_hash || content_hash == 0 {
            return (false, true);
        }
        let mut hovered_changed = false;
        for inst in &mut self.instances {
            let d = inst.store.data_mut();
            if d.hovered_slot != hovered_slot {
                hovered_changed = true;
            }
            d.container_type = container_type;
            d.hovered_slot = hovered_slot;
            d.cursor_x = cursor.0;
            d.cursor_y = cursor.1;
            d.shift_down = shift;
            d.ctrl_down = ctrl;
            d.alt_down = alt;
        }
        (true, hovered_changed)
    }

    pub fn update_container_state_with_hash(
        &mut self,
        content_hash: u64,
        container_type: i32,
        hovered_slot: i32,
        cursor: (f32, f32),
        shift: bool,
        ctrl: bool,
        alt: bool,
        carried: (i32, i32, i32, String),
        slots: Vec<DmodSlotState>,
    ) {
        self.last_container_hash = content_hash;
        self.update_container_state(
            container_type,
            hovered_slot,
            cursor,
            shift,
            ctrl,
            alt,
            carried,
            slots,
        );
    }

    pub fn update_container_state(
        &mut self,
        container_type: i32,
        hovered_slot: i32,
        cursor: (f32, f32),
        shift: bool,
        ctrl: bool,
        alt: bool,
        carried: (i32, i32, i32, String),
        slots: Vec<DmodSlotState>,
    ) {
        let slot_count = slots.len() as i32;
        for inst in &mut self.instances {
            let d = inst.store.data_mut();
            d.container_type = container_type;
            d.container_slot_count = slot_count;
            d.hovered_slot = hovered_slot;
            d.cursor_x = cursor.0;
            d.cursor_y = cursor.1;
            d.shift_down = shift;
            d.ctrl_down = ctrl;
            d.alt_down = alt;
            d.carried_item_id = carried.0;
            d.carried_item_count = carried.1;
            d.carried_max_stack = carried.2;
            d.carried_item_name = carried.3.clone();
            d.slots = slots.clone();
        }
    }

    pub fn drain_hud_items(&mut self) -> Vec<super::dmod_parity::ParityHudItem> {
        let mut out = Vec::new();
        for inst in &mut self.instances {
            if inst.active {
                out.append(&mut inst.store.data_mut().parity.hud_items);
            } else {
                inst.store.data_mut().parity.hud_items.clear();
            }
        }
        out
    }

    pub fn update_world_target(
        &mut self,
        targeted_block: [i32; 5],
        targeted_face: i32,
        targeted_block_name: String,
        targeted_block_state: String,
        targeted_entity_id: i32,
        targeted_entity_health: f32,
        targeted_entity_max_health: f32,
        targeted_entity_name: String,
        targeted_entity_custom_name: String,
        targeted_fluid: [i32; 4],
        targeted_fluid_name: String,
        targeted_fluid_state: String,
        held_item_name: String,
        held_item_count: i32,
        biome_name: String,
        sky_light: i32,
        block_light: i32,
    ) {
        for inst in &mut self.instances {
            let d = inst.store.data_mut();
            d.targeted_block = targeted_block;
            d.targeted_face = targeted_face;
            d.targeted_block_name = targeted_block_name.clone();
            d.targeted_block_state = targeted_block_state.clone();
            d.targeted_entity_id = targeted_entity_id;
            d.targeted_entity_health = targeted_entity_health;
            d.targeted_entity_max_health = targeted_entity_max_health;
            d.targeted_entity_name = targeted_entity_name.clone();
            d.targeted_entity_custom_name = targeted_entity_custom_name.clone();
            d.targeted_fluid = targeted_fluid;
            d.targeted_fluid_name = targeted_fluid_name.clone();
            d.targeted_fluid_state = targeted_fluid_state.clone();
            d.held_item_name = held_item_name.clone();
            d.held_item_count = held_item_count;
            d.biome_name = biome_name.clone();
            d.sky_light = sky_light;
            d.block_light = block_light;
            super::dmod_parity::sync_parity_entities_from_host(d);
        }
    }

    pub fn container_tick(&mut self, mouse_mask: i32) {
        let load_errors = &mut self.load_errors;
        for inst in &mut self.instances {
            if !inst.active {
                continue;
            }
            let (ct, sc, hs) = {
                let d = inst.store.data();
                (d.container_type, d.container_slot_count, d.hovered_slot)
            };
            if let Ok(func) = inst
                .instance
                .get_typed_func::<(i32, i32, i32, i32), ()>(&inst.store, "dmod_container_tick")
            {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, (ct, sc, hs, mouse_mask)) {
                    record_trap(inst, load_errors, "dmod_container_tick", err);
                }
            }
        }
    }

    pub fn container_drag(&mut self, hovered_slot: i32, button: i32, shift_down: bool) -> bool {
        let mut handled = false;
        let shift_i = i32::from(shift_down);
        let load_errors = &mut self.load_errors;
        for inst in &mut self.instances {
            if !inst.active {
                continue;
            }
            inst.store.data_mut().hovered_slot = hovered_slot;
            inst.store.data_mut().shift_down = shift_down;
            if let Ok(func) = inst
                .instance
                .get_typed_func::<(i32, i32, i32), i32>(&inst.store, "dmod_container_drag")
            {
                refill_fuel(&mut inst.store);
                match func.call(&mut inst.store, (hovered_slot, button, shift_i)) {
                    Ok(ret) => {
                        if ret != 0 {
                            handled = true;
                        }
                    }
                    Err(err) => record_trap(inst, load_errors, "dmod_container_drag", err),
                }
            }
        }
        handled
    }

    pub fn container_scroll(&mut self, hovered_slot: i32, delta: f32) -> bool {
        let mut handled = false;
        let load_errors = &mut self.load_errors;
        for inst in &mut self.instances {
            if !inst.active {
                continue;
            }
            inst.store.data_mut().hovered_slot = hovered_slot;
            if let Ok(func) = inst
                .instance
                .get_typed_func::<(i32, f32), i32>(&inst.store, "dmod_container_scroll")
            {
                refill_fuel(&mut inst.store);
                match func.call(&mut inst.store, (hovered_slot, delta)) {
                    Ok(ret) => {
                        if ret != 0 {
                            handled = true;
                        }
                    }
                    Err(err) => record_trap(inst, load_errors, "dmod_container_scroll", err),
                }
            }
        }
        handled
    }

    pub fn drain_container_ops(&mut self) -> Vec<DmodContainerOp> {
        let mut out = Vec::new();
        for inst in &mut self.instances {
            if inst.active {
                out.extend(inst.store.data_mut().pending_container_ops.drain(..));
            } else {
                inst.store.data_mut().pending_container_ops.clear();
            }
        }
        out
    }

    pub fn drain_player_actions(
        &mut self,
    ) -> (
        Vec<String>,
        Option<[f32; 3]>,
        Option<[f32; 2]>,
        Option<i32>,
        bool,
    ) {
        let mut chats = Vec::new();
        let mut vel = None;
        let mut angles = None;
        let mut slot = None;
        let mut swing = false;
        for inst in &mut self.instances {
            if !inst.active {
                continue;
            }
            let d = inst.store.data_mut();
            chats.extend(d.pending_chat_sends.drain(..));
            if let Some(v) = d.pending_velocity_add.take() {
                let p = vel.unwrap_or([0.0; 3]);
                vel = Some([p[0] + v[0], p[1] + v[1], p[2] + v[2]]);
            }
            if let Some(a) = d.pending_player_angles.take() {
                angles = Some(a);
            }
            if let Some(s) = d.pending_hotbar_slot.take() {
                slot = Some(s);
            }
            if d.pending_swing_arm {
                d.pending_swing_arm = false;
                swing = true;
            }
        }
        (chats, vel, angles, slot, swing)
    }

    pub fn mouse_tweaks_enabled(&self) -> bool {
        self.instances.iter().any(|i| {
            i.active && ((i.store.data().mouse_tweaks_flags & 7) != 0 || (i.store.data().container_input_policy & 7) != 0)
        })
    }

    pub fn mouse_tweaks_wheel_enabled(&self) -> bool {
        self.instances.iter().any(|i| {
            i.active && ((i.store.data().mouse_tweaks_flags & 8) != 0 || (i.store.data().container_input_policy & 8) != 0)
        })
    }

    pub fn subvoxel_world_lines(&mut self) -> Vec<DmodWorldLine> {
        let mut out = Vec::new();
        for inst in &mut self.instances {
            if !inst.active { continue; }
            let d = inst.store.data_mut();
            for (&(bx, by, bz), grid) in &mut d.subvoxel_grids {
                if grid.dirty {
                    grid.rebuild_mesh();
                }
                let ox = f64::from(bx);
                let oy = f64::from(by);
                let oz = f64::from(bz);
                for b in &grid.cached_boxes {
                    let x0 = ox + f64::from(b.min[0]); let y0 = oy + f64::from(b.min[1]); let z0 = oz + f64::from(b.min[2]);
                    let x1 = ox + f64::from(b.max[0]); let y1 = oy + f64::from(b.max[1]); let z1 = oz + f64::from(b.max[2]);
                    let a = ((b.argb >> 24) & 0xFF) as f32 / 255.0;
                    let r = ((b.argb >> 16) & 0xFF) as f32 / 255.0;
                    let g = ((b.argb >> 8) & 0xFF) as f32 / 255.0;
                    let bl = (b.argb & 0xFF) as f32 / 255.0;
                    let rgba = [r, g, bl, a.max(0.85)];
                    let edges = [
                        ([x0, y0, z0], [x1, y0, z0]), ([x1, y0, z0], [x1, y0, z1]),
                        ([x1, y0, z1], [x0, y0, z1]), ([x0, y0, z1], [x0, y0, z0]),
                        ([x0, y1, z0], [x1, y1, z0]), ([x1, y1, z0], [x1, y1, z1]),
                        ([x1, y1, z1], [x0, y1, z1]), ([x0, y1, z1], [x0, y1, z0]),
                        ([x0, y0, z0], [x0, y1, z0]), ([x1, y0, z0], [x1, y1, z0]),
                        ([x1, y0, z1], [x1, y1, z1]), ([x0, y0, z1], [x0, y1, z1]),
                    ];
                    for (pa, pb) in edges {
                        out.push(DmodWorldLine { a: pa, b: pb, rgba });
                    }
                }
            }
        }
        out
    }

    pub fn tick_block_entities(&mut self) {
        let load_errors = &mut self.load_errors;
        for inst in &mut self.instances {
            if !inst.active { continue; }
            if let Ok(func) = inst.instance.get_typed_func::<(i32, i32, i32), ()>(&inst.store, "dmod_on_block_entity_tick") {
                let coords: Vec<(i32, i32, i32)> = inst.store.data().block_entities.keys().copied().collect();
                for (x, y, z) in coords {
                    if !inst.active { break; }
                    refill_fuel(&mut inst.store);
                    if let Err(err) = func.call(&mut inst.store, (x, y, z)) {
                        record_trap(inst, load_errors, "dmod_on_block_entity_tick", err);
                    }
                }
            }
        }
    }

    pub fn active_custom_menu(&self) -> Option<DmodCustomMenu> {
        self.instances.iter().find_map(|i| {
            if i.active { i.store.data().active_custom_menu.clone() } else { None }
        })
    }

    pub fn click_custom_menu(&mut self, cx: f32, cy: f32, sw: f32, sh: f32, button: i32, shift: bool) -> bool {
        let load_errors = &mut self.load_errors;
        for inst in &mut self.instances {
            if !inst.active { continue; }
            let Some(menu) = inst.store.data().active_custom_menu.clone() else { continue; };
            let cols = menu.cols.max(1);
            let rows = (menu.slots.len() + cols - 1) / cols;
            let cell = 20.0f32;
            let pad = 10.0f32;
            let w = (cols as f32) * cell + pad * 2.0;
            let h = (rows as f32) * cell + pad * 2.0 + 20.0;
            let ox = (sw - w) * 0.5;
            let oy = (sh - h) * 0.5;
            if cx >= ox + w - 16.0 && cx <= ox + w - 4.0 && cy >= oy + 4.0 && cy <= oy + 16.0 {
                inst.store.data_mut().active_custom_menu = None;
                return true;
            }
            if cx >= ox && cx <= ox + w && cy >= oy && cy <= oy + h {
                let gx = cx - (ox + pad);
                let gy = cy - (oy + 20.0 + pad * 0.5);
                if gx >= 0.0 && gy >= 0.0 {
                    let col = (gx / cell) as usize;
                    let row = (gy / cell) as usize;
                    let idx = row * cols + col;
                    if col < cols && idx < menu.slots.len() {
                        if let Ok(func) = inst.instance.get_typed_func::<(i32, i32, i32), ()>(&inst.store, "dmod_on_custom_menu_click") {
                            refill_fuel(&mut inst.store);
                            if let Err(err) = func.call(&mut inst.store, (idx as i32, button, i32::from(shift))) {
                                record_trap(inst, load_errors, "dmod_on_custom_menu_click", err);
                            }
                        }
                    }
                }
                return true;
            }
        }
        false
    }

    pub fn on_compute_fov(&mut self, partial: f32, degrees: &mut f32) {
        let mut ctx = super::dmod_events::HookContext::new(
            super::dmod_events::EventId::COMPUTE_FOV,
            super::dmod_events::HookContract::Replace,
        );
        ctx.f32_params[0] = *degrees;
        ctx.f32_params[1] = partial;
        for idx in self.ordered_active_indices(super::dmod_events::EventId::COMPUTE_FOV) {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            inst.store.data_mut().active_hook = Some(ctx.clone());
            if let Ok(func) = inst.instance.get_typed_func::<(f32, f32), f32>(&inst.store, "dmod_modify_fov") {
                refill_fuel(&mut inst.store);
                match func.call(&mut inst.store, (ctx.f32_params[0], partial)) {
                    Ok(next_fov) if next_fov.is_finite() && (1.0..=179.0).contains(&next_fov) => {
                        if let Some(mut updated) = inst.store.data_mut().active_hook.take() {
                            updated.f32_params[0] = next_fov;
                            ctx = updated;
                        } else {
                            ctx.f32_params[0] = next_fov;
                        }
                    }
                    Ok(_) => {
                        if let Some(updated) = inst.store.data_mut().active_hook.take() {
                            ctx = updated;
                        }
                    }
                    Err(err) => {
                        inst.store.data_mut().active_hook = None;
                        record_trap(inst, &mut self.load_errors, "dmod_modify_fov", err);
                    }
                }
            } else {
                inst.store.data_mut().active_hook = None;
            }
        }
        *degrees = ctx.f32_params[0];
    }

    pub fn on_entity_death(&mut self, entity_id: i32, damage_type: i32, attacker: i32) -> bool {
        let mut ctx = super::dmod_events::HookContext::new(
            super::dmod_events::EventId::ENTITY_DEATH,
            super::dmod_events::HookContract::Cancel,
        );
        ctx.i32_params[0] = entity_id;
        ctx.i32_params[1] = damage_type;
        ctx.i32_params[2] = attacker;
        for idx in self.ordered_active_indices(super::dmod_events::EventId::ENTITY_DEATH) {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            let recv_canceled = inst
                .store
                .data()
                .event_subscriptions
                .get(&super::dmod_events::EventId::ENTITY_DEATH)
                .is_some_and(|(_, rc, _)| *rc);
            if ctx.cancelled && !recv_canceled {
                continue;
            }
            inst.store.data_mut().event_cancelled = ctx.cancelled;
            inst.store.data_mut().active_hook = Some(ctx.clone());
            if let Ok(func) = inst.instance.get_typed_func::<(i32, i32, i32), i32>(&inst.store, "dmod_on_entity_death") {
                refill_fuel(&mut inst.store);
                match func.call(&mut inst.store, (entity_id, damage_type, attacker)) {
                    Ok(res) => {
                        let d = inst.store.data_mut();
                        if let Some(updated) = d.active_hook.take() {
                            ctx = updated;
                        }
                        if res != 0 || d.event_cancelled {
                            ctx.cancelled = true;
                        }
                    }
                    Err(err) => {
                        inst.store.data_mut().active_hook = None;
                        record_trap(inst, &mut self.load_errors, "dmod_on_entity_death", err);
                    }
                }
            } else {
                inst.store.data_mut().active_hook = None;
            }
        }
        ctx.cancelled
    }

    pub fn on_entity_damage(&mut self, entity_id: i32, amount: &mut f32) -> bool {
        let mut ctx = super::dmod_events::HookContext::new(
            super::dmod_events::EventId::ENTITY_DAMAGE,
            super::dmod_events::HookContract::Replace,
        );
        ctx.i32_params[0] = entity_id;
        ctx.f32_params[0] = *amount;
        for idx in self.ordered_active_indices(super::dmod_events::EventId::ENTITY_DAMAGE) {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            let recv_canceled = inst
                .store
                .data()
                .event_subscriptions
                .get(&super::dmod_events::EventId::ENTITY_DAMAGE)
                .is_some_and(|(_, rc, _)| *rc);
            if ctx.cancelled && !recv_canceled {
                continue;
            }
            inst.store.data_mut().event_cancelled = ctx.cancelled;
            inst.store.data_mut().active_hook = Some(ctx.clone());
            if let Ok(func) = inst.instance.get_typed_func::<(i32, f32), f32>(&inst.store, "dmod_on_entity_damage") {
                refill_fuel(&mut inst.store);
                match func.call(&mut inst.store, (entity_id, ctx.f32_params[0])) {
                    Ok(new_amt) => {
                        let d = inst.store.data_mut();
                        if let Some(updated) = d.active_hook.take() {
                            ctx = updated;
                        }
                        if new_amt < 0.0 || d.event_cancelled {
                            ctx.cancelled = true;
                        } else if new_amt.is_finite() {
                            ctx.f32_params[0] = new_amt;
                        }
                    }
                    Err(err) => {
                        inst.store.data_mut().active_hook = None;
                        record_trap(inst, &mut self.load_errors, "dmod_on_entity_damage", err);
                    }
                }
            } else {
                inst.store.data_mut().active_hook = None;
            }
        }
        *amount = ctx.f32_params[0];
        ctx.cancelled
    }

    pub fn dispatch_chunk_unload(&mut self, chunk_x: i32, chunk_z: i32) {
        for idx in self.ordered_active_indices(super::dmod_events::EventId::CHUNK_UNLOAD) {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            if let Ok(func) = inst.instance.get_typed_func::<(i32, i32), ()>(&inst.store, "dmod_on_chunk_unload") {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, (chunk_x, chunk_z)) {
                    record_trap(inst, &mut self.load_errors, "dmod_on_chunk_unload", err);
                }
            }
        }
    }

    pub fn dispatch_dimension_change(&mut self, from_dim: i32, to_dim: i32) {
        for idx in self.ordered_active_indices(super::dmod_events::EventId::DIMENSION_CHANGE) {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            if let Ok(func) = inst.instance.get_typed_func::<(i32, i32), ()>(&inst.store, "dmod_on_dimension_change") {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, (from_dim, to_dim)) {
                    record_trap(inst, &mut self.load_errors, "dmod_on_dimension_change", err);
                }
            }
        }
    }

    pub fn dispatch_freeze_tick(&mut self, freeze_ticks: i32) {
        let clamped = freeze_ticks.clamp(0, 140);
        for inst in &mut self.instances {
            inst.store.data_mut().player_freeze_ticks = clamped;
            if !inst.active { continue; }
            if let Ok(func) = inst.instance.get_typed_func::<i32, ()>(&inst.store, "dmod_on_freeze_tick") {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, clamped) {
                    record_trap(inst, &mut self.load_errors, "dmod_on_freeze_tick", err);
                }
            }
        }
    }

    pub fn dispatch_biome_change(&mut self, biome_id: i32, temperature: f32) {
        for inst in &mut self.instances {
            inst.store.data_mut().biome_temperature = temperature;
            if !inst.active { continue; }
            if let Ok(func) = inst.instance.get_typed_func::<(i32, f32), ()>(&inst.store, "dmod_on_biome_change") {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, (biome_id, temperature)) {
                    record_trap(inst, &mut self.load_errors, "dmod_on_biome_change", err);
                }
            }
        }
    }

    pub fn sync_freeze_and_biome(&mut self, freeze_ticks: i32, biome_id: i32, temperature: f32) {
        let clamped = freeze_ticks.clamp(0, 140);
        for inst in &mut self.instances {
            let prev_freeze = inst.store.data().player_freeze_ticks;
            let prev_temp = inst.store.data().biome_temperature;
            inst.store.data_mut().player_freeze_ticks = clamped;
            inst.store.data_mut().biome_temperature = temperature;
            if !inst.active { continue; }
            if clamped > 0 || prev_freeze != clamped {
                if let Ok(func) = inst.instance.get_typed_func::<i32, ()>(&inst.store, "dmod_on_freeze_tick") {
                    refill_fuel(&mut inst.store);
                    if let Err(err) = func.call(&mut inst.store, clamped) {
                        record_trap(inst, &mut self.load_errors, "dmod_on_freeze_tick", err);
                    }
                }
            }
            if (prev_temp - temperature).abs() > 0.001 && inst.active {
                if let Ok(func) = inst.instance.get_typed_func::<(i32, f32), ()>(&inst.store, "dmod_on_biome_change") {
                    refill_fuel(&mut inst.store);
                    if let Err(err) = func.call(&mut inst.store, (biome_id, temperature)) {
                        record_trap(inst, &mut self.load_errors, "dmod_on_biome_change", err);
                    }
                }
            }
        }
    }

    pub fn dispatch_instance_load(&mut self) {
        for inst in &mut self.instances {
            if !inst.active { continue; }
            if let Ok(func) = inst.instance.get_typed_func::<(), ()>(&inst.store, "dmod_on_instance_load") {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, ()) {
                    record_trap(inst, &mut self.load_errors, "dmod_on_instance_load", err);
                }
            }
        }
    }

    pub fn dispatch_server_lifecycle(&mut self, started: bool) {
        let hook_name = if started { "dmod_on_server_start" } else { "dmod_on_server_stop" };
        let event_id = if started {
            super::dmod_events::EventId::SERVER_START
        } else {
            super::dmod_events::EventId::SERVER_STOP
        };
        for idx in self.ordered_active_indices(event_id) {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            if let Ok(func) = inst.instance.get_typed_func::<(), ()>(&inst.store, hook_name) {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, ()) {
                    record_trap(inst, &mut self.load_errors, hook_name, err);
                }
            }
        }
    }

    fn ordered_active_indices_by_name(&self, event_name: &str) -> Vec<usize> {
        let mut indices: Vec<usize> = self
            .instances
            .iter()
            .enumerate()
            .filter_map(|(i, inst)| if inst.active { Some(i) } else { None })
            .collect();
        indices.sort_by(|&a, &b| {
            let pa = self.instances[a]
                .store
                .data()
                .parity
                .named_event_priorities
                .get(event_name)
                .copied()
                .unwrap_or(0);
            let pb = self.instances[b]
                .store
                .data()
                .parity
                .named_event_priorities
                .get(event_name)
                .copied()
                .unwrap_or(0);
            pb.cmp(&pa).then_with(|| self.instances[a].manifest.id.cmp(&self.instances[b].manifest.id))
        });
        indices
    }

    fn dispatch_unit_hook(&mut self, hook_name: &str) {
        for idx in self.ordered_active_indices_by_name(hook_name) {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            if let Ok(func) = inst.instance.get_typed_func::<(), ()>(&inst.store, hook_name) {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, ()) {
                    record_trap(inst, &mut self.load_errors, hook_name, err);
                }
            }
        }
    }

    pub fn dispatch_load_complete(&mut self) {
        self.dispatch_unit_hook("dmod_on_load_complete");
    }

    pub fn dispatch_server_starting(&mut self) {
        self.dispatch_unit_hook("dmod_on_server_starting");
    }

    pub fn dispatch_server_started(&mut self) {
        self.dispatch_unit_hook("dmod_on_server_started");
    }

    pub fn dispatch_server_stopping(&mut self) {
        self.dispatch_unit_hook("dmod_on_server_stopping");
    }

    pub fn dispatch_server_tick(&mut self, tick: i32) {
        for idx in self.ordered_active_indices_by_name("dmod_server_tick") {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            if let Ok(func) = inst.instance.get_typed_func::<i32, ()>(&inst.store, "dmod_server_tick") {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, tick) {
                    record_trap(inst, &mut self.load_errors, "dmod_server_tick", err);
                }
            }
        }
    }

    pub fn dispatch_resource_reload(&mut self) {
        self.dispatch_unit_hook("dmod_on_resource_reload");
        self.dispatch_shader_pack_changed();
    }

    pub fn dispatch_shader_pack_changed(&mut self) {
        self.dispatch_unit_hook("dmod_on_shader_pack_changed");
    }

    pub fn on_sound_play(&mut self, sound_id: &str, volume: f32, pitch: f32) -> bool {
        let mut cancelled = false;
        let bytes = sound_id.as_bytes();
        let n = bytes.len().min(256);
        let load_errors = &mut self.load_errors;
        for inst in &mut self.instances {
            if !inst.active { continue; }
            inst.store.data_mut().event_cancelled = false;
            if let Ok(func) = inst.instance.get_typed_func::<(i32, i32, f32, f32), i32>(&inst.store, "dmod_on_sound_play") {
                let call_res = {
                    let mut scope = GuestAllocScope::new(&inst.instance, &mut inst.store);
                    if let Ok(ptr) = scope.alloc_bytes(&bytes[..n]) {
                        refill_fuel(scope.store_mut());
                        Some(func.call(scope.store_mut(), (ptr, n as i32, volume, pitch)))
                    } else {
                        None
                    }
                };
                if let Some(res) = call_res {
                    match res {
                        Ok(r) => {
                            if r != 0 || inst.store.data().event_cancelled {
                                cancelled = true;
                                break;
                            }
                        }
                        Err(err) => record_trap(inst, load_errors, "dmod_on_sound_play", err),
                    }
                }
            }
        }
        cancelled
    }

    pub fn dispatch_datapack_reload(&mut self) {
        self.dispatch_unit_hook("dmod_on_datapack_reload");
    }

    pub fn dispatch_tags_loaded(&mut self) {
        self.dispatch_unit_hook("dmod_on_tags_loaded");
    }

    pub fn dispatch_gametest_run(&mut self, test_name: &str) -> i32 {
        let mut last_res = 0;
        for idx in self.ordered_active_indices_by_name("dmod_gametest_run") {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            if let Ok(func) = inst.instance.get_typed_func::<(i32, i32), i32>(&inst.store, "dmod_gametest_run") {
                let call_res = {
                    let mut scope = GuestAllocScope::new(&inst.instance, &mut inst.store);
                    if let Ok(ptr) = scope.alloc_bytes(test_name.as_bytes()) {
                        refill_fuel(scope.store_mut());
                        Some(func.call(scope.store_mut(), (ptr, test_name.len() as i32)))
                    } else {
                        None
                    }
                };
                if let Some(res) = call_res {
                    match res {
                        Ok(r) => {
                            if r != 0 {
                                last_res = r;
                            }
                        }
                        Err(err) => record_trap(inst, &mut self.load_errors, "dmod_gametest_run", err),
                    }
                }
            }
        }
        last_res
    }

    pub fn dispatch_custom_entity_tick(&mut self, entity_id: i32) {
        for idx in self.ordered_active_indices_by_name("dmod_custom_entity_tick") {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            if let Ok(func) = inst.instance.get_typed_func::<i32, ()>(&inst.store, "dmod_custom_entity_tick") {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, entity_id) {
                    record_trap(inst, &mut self.load_errors, "dmod_custom_entity_tick", err);
                }
            }
        }
    }

    pub fn dispatch_entity_spawn(&mut self, entity_id: i32, spawn_reason: i32) {
        for idx in self.ordered_active_indices_by_name("dmod_on_entity_spawn") {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            if let Ok(func) = inst.instance.get_typed_func::<(i32, i32), ()>(&inst.store, "dmod_on_entity_spawn") {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, (entity_id, spawn_reason)) {
                    record_trap(inst, &mut self.load_errors, "dmod_on_entity_spawn", err);
                }
            }
        }
    }

    pub fn dispatch_entity_despawn(&mut self, entity_id: i32) {
        for idx in self.ordered_active_indices_by_name("dmod_on_entity_despawn") {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            if let Ok(func) = inst.instance.get_typed_func::<i32, ()>(&inst.store, "dmod_on_entity_despawn") {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, entity_id) {
                    record_trap(inst, &mut self.load_errors, "dmod_on_entity_despawn", err);
                }
            }
        }
    }

    pub fn dispatch_attack_entity(&mut self, entity_id: i32) -> i32 {
        let mut outcome = 0;
        for idx in self.ordered_active_indices_by_name("dmod_on_attack_entity") {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            if let Ok(func) = inst.instance.get_typed_func::<i32, i32>(&inst.store, "dmod_on_attack_entity") {
                refill_fuel(&mut inst.store);
                match func.call(&mut inst.store, entity_id) {
                    Ok(1) => return 1,
                    Ok(2) => outcome = 2,
                    Ok(_) => {}
                    Err(err) => record_trap(inst, &mut self.load_errors, "dmod_on_attack_entity", err),
                }
            }
        }
        outcome
    }

    pub fn dispatch_entity_heal(&mut self, entity_id: i32, amount: f32) -> i32 {
        let mut outcome = 0;
        for idx in self.ordered_active_indices_by_name("dmod_on_entity_heal") {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            if let Ok(func) = inst.instance.get_typed_func::<(i32, f32), i32>(&inst.store, "dmod_on_entity_heal") {
                refill_fuel(&mut inst.store);
                match func.call(&mut inst.store, (entity_id, amount)) {
                    Ok(1) => return 1,
                    Ok(2) => outcome = 2,
                    Ok(_) => {}
                    Err(err) => record_trap(inst, &mut self.load_errors, "dmod_on_entity_heal", err),
                }
            }
        }
        outcome
    }

    pub fn dispatch_player_respawn(&mut self, is_end_conquered: bool) {
        let flag = if is_end_conquered { 1 } else { 0 };
        for idx in self.ordered_active_indices_by_name("dmod_on_player_respawn") {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            if let Ok(func) = inst.instance.get_typed_func::<i32, ()>(&inst.store, "dmod_on_player_respawn") {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, flag) {
                    record_trap(inst, &mut self.load_errors, "dmod_on_player_respawn", err);
                }
            }
        }
    }

    pub fn dispatch_allow_elytra_flight(&mut self, entity_id: i32) -> i32 {
        let mut outcome = 0;
        for idx in self.ordered_active_indices_by_name("dmod_on_allow_elytra_flight") {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            if let Ok(func) = inst.instance.get_typed_func::<i32, i32>(&inst.store, "dmod_on_allow_elytra_flight") {
                refill_fuel(&mut inst.store);
                match func.call(&mut inst.store, entity_id) {
                    Ok(1) => return 1,
                    Ok(2) => outcome = 2,
                    Ok(_) => {}
                    Err(err) => record_trap(inst, &mut self.load_errors, "dmod_on_allow_elytra_flight", err),
                }
            }
        }
        outcome
    }

    pub fn dispatch_allow_sleep(&mut self, x: i32, y: i32, z: i32) -> i32 {
        let mut outcome = 0;
        for idx in self.ordered_active_indices_by_name("dmod_on_allow_sleep") {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            if let Ok(func) = inst.instance.get_typed_func::<(i32, i32, i32), i32>(&inst.store, "dmod_on_allow_sleep") {
                refill_fuel(&mut inst.store);
                match func.call(&mut inst.store, (x, y, z)) {
                    Ok(1) => return 1,
                    Ok(2) => outcome = 2,
                    Ok(_) => {}
                    Err(err) => record_trap(inst, &mut self.load_errors, "dmod_on_allow_sleep", err),
                }
            }
        }
        outcome
    }

    pub fn dispatch_title_receive(&mut self, kind: i32, text: &str) -> i32 {
        let mut outcome = 0;
        for idx in self.ordered_active_indices_by_name("dmod_on_title_receive") {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            if let Ok(func) = inst.instance.get_typed_func::<(i32, i32, i32), i32>(&inst.store, "dmod_on_title_receive") {
                let call_res = {
                    let mut scope = GuestAllocScope::new(&inst.instance, &mut inst.store);
                    if let Ok(ptr) = scope.alloc_bytes(text.as_bytes()) {
                        refill_fuel(scope.store_mut());
                        Some(func.call(scope.store_mut(), (kind, ptr, text.len() as i32)))
                    } else {
                        None
                    }
                };
                if let Some(res) = call_res {
                    match res {
                        Ok(1) => return 1,
                        Ok(2) => outcome = 2,
                        Ok(_) => {}
                        Err(err) => record_trap(inst, &mut self.load_errors, "dmod_on_title_receive", err),
                    }
                }
            }
        }
        outcome
    }

    pub fn dispatch_be_tick(&mut self, be_type: &str, x: i32, y: i32, z: i32, is_server: bool) {
        let srv = if is_server { 1 } else { 0 };
        for idx in self.ordered_active_indices_by_name("dmod_be_tick") {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            if let Ok(func) = inst.instance.get_typed_func::<(i32, i32, i32, i32, i32, i32), ()>(&inst.store, "dmod_be_tick") {
                let call_res = {
                    let mut scope = GuestAllocScope::new(&inst.instance, &mut inst.store);
                    if let Ok(ptr) = scope.alloc_bytes(be_type.as_bytes()) {
                        refill_fuel(scope.store_mut());
                        Some(func.call(scope.store_mut(), (ptr, be_type.len() as i32, x, y, z, srv)))
                    } else {
                        None
                    }
                };
                if let Some(Err(err)) = call_res {
                    record_trap(inst, &mut self.load_errors, "dmod_be_tick", err);
                }
            }
        }
    }

    pub fn dispatch_be_interact(&mut self, be_type: &str, x: i32, y: i32, z: i32, hand: i32) -> i32 {
        let mut outcome = 0;
        for idx in self.ordered_active_indices_by_name("dmod_be_interact") {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            if let Ok(func) = inst.instance.get_typed_func::<(i32, i32, i32, i32, i32, i32), i32>(&inst.store, "dmod_be_interact") {
                let call_res = {
                    let mut scope = GuestAllocScope::new(&inst.instance, &mut inst.store);
                    if let Ok(ptr) = scope.alloc_bytes(be_type.as_bytes()) {
                        refill_fuel(scope.store_mut());
                        Some(func.call(scope.store_mut(), (ptr, be_type.len() as i32, x, y, z, hand)))
                    } else {
                        None
                    }
                };
                if let Some(res) = call_res {
                    match res {
                        Ok(1) => return 1,
                        Ok(2) => outcome = 2,
                        Ok(_) => {}
                        Err(err) => record_trap(inst, &mut self.load_errors, "dmod_be_interact", err),
                    }
                }
            }
        }
        outcome
    }

    pub fn dispatch_block_random_tick(&mut self, x: i32, y: i32, z: i32) {
        for idx in self.ordered_active_indices_by_name("dmod_on_block_random_tick") {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            if let Ok(func) = inst.instance.get_typed_func::<(i32, i32, i32), ()>(&inst.store, "dmod_on_block_random_tick") {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, (x, y, z)) {
                    record_trap(inst, &mut self.load_errors, "dmod_on_block_random_tick", err);
                }
            }
        }
    }

    pub fn dispatch_block_neighbor_changed(&mut self, x: i32, y: i32, z: i32, from_x: i32, from_y: i32, from_z: i32) {
        for idx in self.ordered_active_indices_by_name("dmod_on_block_neighbor_changed") {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            if let Ok(func) = inst.instance.get_typed_func::<(i32, i32, i32, i32, i32, i32), ()>(&inst.store, "dmod_on_block_neighbor_changed") {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, (x, y, z, from_x, from_y, from_z)) {
                    record_trap(inst, &mut self.load_errors, "dmod_on_block_neighbor_changed", err);
                }
            }
        }
    }

    pub fn dispatch_get_block_redstone_power(&mut self, x: i32, y: i32, z: i32, face: i32) -> i32 {
        let mut power = 0;
        for idx in self.ordered_active_indices_by_name("dmod_get_block_redstone_power") {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            if let Ok(func) = inst.instance.get_typed_func::<(i32, i32, i32, i32), i32>(&inst.store, "dmod_get_block_redstone_power") {
                refill_fuel(&mut inst.store);
                match func.call(&mut inst.store, (x, y, z, face)) {
                    Ok(p) => power = power.max(p.clamp(0, 15)),
                    Err(err) => record_trap(inst, &mut self.load_errors, "dmod_get_block_redstone_power", err),
                }
            }
        }
        power
    }

    pub fn dispatch_item_finish_use(&mut self, item_id: &str, hand: i32) {
        for idx in self.ordered_active_indices_by_name("dmod_on_item_finish_use") {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            if let Ok(func) = inst.instance.get_typed_func::<(i32, i32, i32), ()>(&inst.store, "dmod_on_item_finish_use") {
                let call_res = {
                    let mut scope = GuestAllocScope::new(&inst.instance, &mut inst.store);
                    if let Ok(ptr) = scope.alloc_bytes(item_id.as_bytes()) {
                        refill_fuel(scope.store_mut());
                        Some(func.call(scope.store_mut(), (ptr, item_id.len() as i32, hand)))
                    } else {
                        None
                    }
                };
                if let Some(Err(err)) = call_res {
                    record_trap(inst, &mut self.load_errors, "dmod_on_item_finish_use", err);
                }
            }
        }
    }

    pub fn dispatch_item_inventory_tick(&mut self, slot: i32, item_id: &str, selected: bool) {
        let sel = if selected { 1 } else { 0 };
        for idx in self.ordered_active_indices_by_name("dmod_on_item_inventory_tick") {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            if let Ok(func) = inst.instance.get_typed_func::<(i32, i32, i32, i32), ()>(&inst.store, "dmod_on_item_inventory_tick") {
                let call_res = {
                    let mut scope = GuestAllocScope::new(&inst.instance, &mut inst.store);
                    if let Ok(ptr) = scope.alloc_bytes(item_id.as_bytes()) {
                        refill_fuel(scope.store_mut());
                        Some(func.call(scope.store_mut(), (slot, ptr, item_id.len() as i32, sel)))
                    } else {
                        None
                    }
                };
                if let Some(Err(err)) = call_res {
                    record_trap(inst, &mut self.load_errors, "dmod_on_item_inventory_tick", err);
                }
            }
        }
    }

    pub fn dispatch_item_damage(&mut self, slot: i32, item_id: &str, damage_delta: i32) -> i32 {
        let mut delta = damage_delta;
        for idx in self.ordered_active_indices_by_name("dmod_on_item_damage") {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            if let Ok(func) = inst.instance.get_typed_func::<(i32, i32, i32, i32), i32>(&inst.store, "dmod_on_item_damage") {
                let call_res = {
                    let mut scope = GuestAllocScope::new(&inst.instance, &mut inst.store);
                    if let Ok(ptr) = scope.alloc_bytes(item_id.as_bytes()) {
                        refill_fuel(scope.store_mut());
                        Some(func.call(scope.store_mut(), (slot, ptr, item_id.len() as i32, delta)))
                    } else {
                        None
                    }
                };
                if let Some(res) = call_res {
                    match res {
                        Ok(new_delta) => delta = new_delta.max(0),
                        Err(err) => record_trap(inst, &mut self.load_errors, "dmod_on_item_damage", err),
                    }
                }
            }
        }
        delta
    }

    pub fn dispatch_anvil_update(&mut self, left_slot: i32, right_slot: i32) -> i32 {
        let mut outcome = 0;
        for idx in self.ordered_active_indices_by_name("dmod_on_anvil_update") {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            if let Ok(func) = inst.instance.get_typed_func::<(i32, i32), i32>(&inst.store, "dmod_on_anvil_update") {
                refill_fuel(&mut inst.store);
                match func.call(&mut inst.store, (left_slot, right_slot)) {
                    Ok(1) => return 1,
                    Ok(2) => outcome = 2,
                    Ok(_) => {}
                    Err(err) => record_trap(inst, &mut self.load_errors, "dmod_on_anvil_update", err),
                }
            }
        }
        outcome
    }

    pub fn dispatch_item_tooltip_v2(&mut self, slot: i32, item_id: &str, count: i32, flags: u32) -> Vec<(String, u32)> {
        let mut out = Vec::new();
        for idx in self.ordered_active_indices_by_name("dmod_on_item_tooltip_v2") {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            inst.store.data_mut().tooltip_extra_lines.clear();
            if let Ok(func) = inst.instance.get_typed_func::<(i32, i32, i32, i32, i32), ()>(&inst.store, "dmod_on_item_tooltip_v2") {
                let call_res = {
                    let mut scope = GuestAllocScope::new(&inst.instance, &mut inst.store);
                    if let Ok(ptr) = scope.alloc_bytes(item_id.as_bytes()) {
                        refill_fuel(scope.store_mut());
                        Some(func.call(scope.store_mut(), (slot, ptr, item_id.len() as i32, count, flags as i32)))
                    } else {
                        None
                    }
                };
                if let Some(res) = call_res {
                    if let Err(err) = res {
                        record_trap(inst, &mut self.load_errors, "dmod_on_item_tooltip_v2", err);
                    } else {
                        out.extend(inst.store.data_mut().tooltip_extra_lines.drain(..));
                    }
                }
            }
        }
        out
    }

    pub fn dispatch_match_custom_ingredient(&mut self, ingredient_id: &str, item_json: &str) -> bool {
        for idx in self.ordered_active_indices_by_name("dmod_match_custom_ingredient") {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            if let Ok(func) = inst.instance.get_typed_func::<(i32, i32, i32, i32), i32>(&inst.store, "dmod_match_custom_ingredient") {
                let call_res = {
                    let mut scope = GuestAllocScope::new(&inst.instance, &mut inst.store);
                    match (scope.alloc_bytes(ingredient_id.as_bytes()), scope.alloc_bytes(item_json.as_bytes())) {
                        (Ok(ing_ptr), Ok(item_ptr)) => {
                            refill_fuel(scope.store_mut());
                            Some(func.call(scope.store_mut(), (ing_ptr, ingredient_id.len() as i32, item_ptr, item_json.len() as i32)))
                        }
                        _ => None,
                    }
                };
                if let Some(res) = call_res {
                    match res {
                        Ok(v) if v != 0 => return true,
                        Ok(_) => {}
                        Err(err) => record_trap(inst, &mut self.load_errors, "dmod_match_custom_ingredient", err),
                    }
                }
            }
        }
        false
    }

    pub fn dispatch_loot_table_roll(&mut self, table_id: &str, context_json: &str) -> Vec<String> {
        let mut drops = Vec::new();
        for idx in self.ordered_active_indices_by_name("dmod_on_loot_table_roll") {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            inst.store.data_mut().parity.pending_loot_drops.clear();
            if let Ok(func) = inst.instance.get_typed_func::<(i32, i32, i32, i32), ()>(&inst.store, "dmod_on_loot_table_roll") {
                let call_res = {
                    let mut scope = GuestAllocScope::new(&inst.instance, &mut inst.store);
                    match (scope.alloc_bytes(table_id.as_bytes()), scope.alloc_bytes(context_json.as_bytes())) {
                        (Ok(t_ptr), Ok(c_ptr)) => {
                            refill_fuel(scope.store_mut());
                            Some(func.call(scope.store_mut(), (t_ptr, table_id.len() as i32, c_ptr, context_json.len() as i32)))
                        }
                        _ => None,
                    }
                };
                if let Some(res) = call_res {
                    if let Err(err) = res {
                        record_trap(inst, &mut self.load_errors, "dmod_on_loot_table_roll", err);
                    } else {
                        drops.extend(inst.store.data_mut().parity.pending_loot_drops.drain(..));
                    }
                }
            }
        }
        drops
    }

    pub fn dispatch_advancement_grant(&mut self, player_id: i32, advancement_id: &str) {
        for idx in self.ordered_active_indices_by_name("dmod_on_advancement_grant") {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            if let Ok(func) = inst.instance.get_typed_func::<(i32, i32, i32), ()>(&inst.store, "dmod_on_advancement_grant") {
                let call_res = {
                    let mut scope = GuestAllocScope::new(&inst.instance, &mut inst.store);
                    if let Ok(ptr) = scope.alloc_bytes(advancement_id.as_bytes()) {
                        refill_fuel(scope.store_mut());
                        Some(func.call(scope.store_mut(), (player_id, ptr, advancement_id.len() as i32)))
                    } else {
                        None
                    }
                };
                if let Some(Err(err)) = call_res {
                    record_trap(inst, &mut self.load_errors, "dmod_on_advancement_grant", err);
                }
            }
        }
    }

    pub fn dispatch_hud_layer(&mut self, layer_handle: i32, width: f32, height: f32, partial_tick: f32) {
        for idx in self.ordered_active_indices_by_name("dmod_hud_layer") {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            if let Ok(func) = inst.instance.get_typed_func::<(i32, f32, f32, f32), ()>(&inst.store, "dmod_hud_layer") {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, (layer_handle, width, height, partial_tick)) {
                    record_trap(inst, &mut self.load_errors, "dmod_hud_layer", err);
                }
            }
        }
    }

    pub fn dispatch_entity_render(&mut self, entity_id: i32, partial_tick: f32) {
        for idx in self.ordered_active_indices_by_name("dmod_on_entity_render") {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            super::dmod_parity::sync_parity_entities_from_host(inst.store.data_mut());
            if let Ok(func) = inst.instance.get_typed_func::<(i32, f32), ()>(&inst.store, "dmod_on_entity_render") {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, (entity_id, partial_tick)) {
                    record_trap(inst, &mut self.load_errors, "dmod_on_entity_render", err);
                }
            }
        }
    }

    pub fn dispatch_be_render(&mut self, be_type: &str, x: i32, y: i32, z: i32, partial_tick: f32) {
        for idx in self.ordered_active_indices_by_name("dmod_on_be_render") {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            if let Ok(func) = inst.instance.get_typed_func::<(i32, i32, i32, i32, i32, f32), ()>(&inst.store, "dmod_on_be_render") {
                let call_res = {
                    let mut scope = GuestAllocScope::new(&inst.instance, &mut inst.store);
                    if let Ok(ptr) = scope.alloc_bytes(be_type.as_bytes()) {
                        refill_fuel(scope.store_mut());
                        Some(func.call(scope.store_mut(), (ptr, be_type.len() as i32, x, y, z, partial_tick)))
                    } else {
                        None
                    }
                };
                if let Some(Err(err)) = call_res {
                    record_trap(inst, &mut self.load_errors, "dmod_on_be_render", err);
                }
            }
        }
    }

    pub fn dispatch_screen_init(&mut self, screen_id: i32, w: f32, h: f32) {
        for idx in self.ordered_active_indices_by_name("dmod_on_screen_init") {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            if let Ok(func) = inst.instance.get_typed_func::<(i32, f32, f32), ()>(&inst.store, "dmod_on_screen_init") {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, (screen_id, w, h)) {
                    record_trap(inst, &mut self.load_errors, "dmod_on_screen_init", err);
                }
            }
        }
    }

    pub fn dispatch_screen_click(&mut self, screen_id: i32, mx: f32, my: f32, button: i32, pressed: bool) -> i32 {
        let p = if pressed { 1 } else { 0 };
        let mut outcome = 0;
        for idx in self.ordered_active_indices_by_name("dmod_on_screen_click") {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            if let Ok(func) = inst.instance.get_typed_func::<(i32, f32, f32, i32, i32), i32>(&inst.store, "dmod_on_screen_click") {
                refill_fuel(&mut inst.store);
                match func.call(&mut inst.store, (screen_id, mx, my, button, p)) {
                    Ok(1) => return 1,
                    Ok(2) => outcome = 2,
                    Ok(_) => {}
                    Err(err) => record_trap(inst, &mut self.load_errors, "dmod_on_screen_click", err),
                }
            }
        }
        outcome
    }

    pub fn dispatch_screen_scroll(&mut self, screen_id: i32, mx: f32, my: f32, dy: f32) -> i32 {
        let mut outcome = 0;
        for idx in self.ordered_active_indices_by_name("dmod_on_screen_scroll") {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            if let Ok(func) = inst.instance.get_typed_func::<(i32, f32, f32, f32), i32>(&inst.store, "dmod_on_screen_scroll") {
                refill_fuel(&mut inst.store);
                match func.call(&mut inst.store, (screen_id, mx, my, dy)) {
                    Ok(1) => return 1,
                    Ok(2) => outcome = 2,
                    Ok(_) => {}
                    Err(err) => record_trap(inst, &mut self.load_errors, "dmod_on_screen_scroll", err),
                }
            } else if let Ok(func) = inst.instance.get_typed_func::<f32, i32>(&inst.store, "dmod_on_scroll") {
                refill_fuel(&mut inst.store);
                match func.call(&mut inst.store, dy) {
                    Ok(1) => return 1,
                    Ok(2) => outcome = 2,
                    Ok(_) => {}
                    Err(err) => record_trap(inst, &mut self.load_errors, "dmod_on_scroll", err),
                }
            }
        }
        outcome
    }

    pub fn dispatch_char_typed(&mut self, codepoint: u32) -> i32 {
        let mut outcome = 0;
        for idx in self.ordered_active_indices_by_name("dmod_on_char_typed") {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            if let Ok(func) = inst.instance.get_typed_func::<i32, i32>(&inst.store, "dmod_on_char_typed") {
                refill_fuel(&mut inst.store);
                match func.call(&mut inst.store, codepoint as i32) {
                    Ok(1) => return 1,
                    Ok(2) => outcome = 2,
                    Ok(_) => {}
                    Err(err) => record_trap(inst, &mut self.load_errors, "dmod_on_char_typed", err),
                }
            }
        }
        outcome
    }

    fn persist_and_notify_runtime_setting(
        game_dir: &Path,
        inst: &mut DmodInstance,
        load_errors: &mut HashMap<String, String>,
        id: i32,
        value_str: &str,
    ) {
        let key_opt = inst
            .store
            .data()
            .parity
            .runtime_settings
            .iter()
            .find(|f| f.id == id)
            .map(|f| f.key.clone());
        let Some(key) = key_opt else {
            return;
        };
        {
            let state = inst.store.data_mut();
            state.typed_configs.insert(key.clone(), value_str.to_string());
            if let Ok(json) = serde_json::to_string_pretty(&state.typed_configs) {
                let unified_path = unified_mod_config_path(game_dir, &inst.manifest.id);
                if let Some(parent) = unified_path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                let tmp = unified_path.with_extension("json.tmp");
                if std::fs::write(&tmp, &json).is_ok() {
                    let _ = std::fs::rename(&tmp, &unified_path);
                }
            }
        }
        if let Ok(func) = inst
            .instance
            .get_typed_func::<(i32, i32, i32, i32), ()>(&inst.store, "dmod_on_config_changed")
        {
            let k_bytes = key.as_bytes();
            let v_bytes = value_str.as_bytes();
            let call_res = {
                let mut scope = GuestAllocScope::new(&inst.instance, &mut inst.store);
                match (scope.alloc_bytes(k_bytes), scope.alloc_bytes(v_bytes)) {
                    (Ok(k_ptr), Ok(v_ptr)) => {
                        refill_fuel(scope.store_mut());
                        Some(func.call(
                            scope.store_mut(),
                            (k_ptr, k_bytes.len() as i32, v_ptr, v_bytes.len() as i32),
                        ))
                    }
                    _ => None,
                }
            };
            if let Some(Err(err)) = call_res {
                record_trap(inst, load_errors, "dmod_on_config_changed", err);
            }
        } else if let Ok(func) = inst
            .instance
            .get_typed_func::<(), ()>(&inst.store, "dmod_on_config_changed")
        {
            refill_fuel(&mut inst.store);
            if let Err(err) = func.call(&mut inst.store, ()) {
                record_trap(inst, load_errors, "dmod_on_config_changed", err);
            }
        }
    }

    pub fn dispatch_setting_change_f32(&mut self, id: i32, val: f32) {
        let game_dir = self.game_dir.clone();
        let val_str = val.to_string();
        for idx in self.ordered_active_indices_by_name("dmod_on_setting_change_f32") {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            if let Some(entry) = inst.store.data_mut().parity.setting_sliders.get_mut(&id) {
                entry.4 = val;
            }
            if let Ok(func) = inst.instance.get_typed_func::<(i32, f32), ()>(&inst.store, "dmod_on_setting_change_f32") {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, (id, val)) {
                    record_trap(inst, &mut self.load_errors, "dmod_on_setting_change_f32", err);
                }
            }
            if inst.active {
                Self::persist_and_notify_runtime_setting(&game_dir, inst, &mut self.load_errors, id, &val_str);
            }
        }
    }

    pub fn dispatch_setting_change_i32(&mut self, id: i32, val: i32) {
        let game_dir = self.game_dir.clone();
        let val_str = val.to_string();
        for idx in self.ordered_active_indices_by_name("dmod_on_setting_change_i32") {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            if let Some(entry) = inst.store.data_mut().parity.setting_toggles.get_mut(&id) {
                entry.1 = val != 0;
            }
            if let Some(entry) = inst.store.data_mut().parity.setting_dropdowns.get_mut(&id) {
                entry.2 = val;
            }
            if let Some(entry) = inst.store.data_mut().parity.setting_colors.get_mut(&id) {
                entry.1 = val as u32;
            }
            if let Ok(func) = inst.instance.get_typed_func::<(i32, i32), ()>(&inst.store, "dmod_on_setting_change_i32") {
                refill_fuel(&mut inst.store);
                if let Err(err) = func.call(&mut inst.store, (id, val)) {
                    record_trap(inst, &mut self.load_errors, "dmod_on_setting_change_i32", err);
                }
            }
            if inst.active {
                Self::persist_and_notify_runtime_setting(&game_dir, inst, &mut self.load_errors, id, &val_str);
            }
        }
    }

    pub fn dispatch_setting_change_str(&mut self, id: i32, val: &str) {
        let game_dir = self.game_dir.clone();
        for idx in self.ordered_active_indices_by_name("dmod_on_setting_change_str") {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            if let Some(entry) = inst.store.data_mut().parity.setting_texts.get_mut(&id) {
                entry.1 = val.to_string();
            }
            if let Ok(func) = inst.instance.get_typed_func::<(i32, i32, i32), ()>(&inst.store, "dmod_on_setting_change_str") {
                let call_res = {
                    let mut scope = GuestAllocScope::new(&inst.instance, &mut inst.store);
                    if let Ok(ptr) = scope.alloc_bytes(val.as_bytes()) {
                        refill_fuel(scope.store_mut());
                        Some(func.call(scope.store_mut(), (id, ptr, val.len() as i32)))
                    } else {
                        None
                    }
                };
                if let Some(Err(err)) = call_res {
                    record_trap(inst, &mut self.load_errors, "dmod_on_setting_change_str", err);
                }
            }
            if inst.active {
                Self::persist_and_notify_runtime_setting(&game_dir, inst, &mut self.load_errors, id, val);
            }
        }
    }

    pub fn dispatch_command_suggest(&mut self, cmd: &str, partial: &str) -> Vec<String> {
        let mut suggestions = Vec::new();
        for idx in self.ordered_active_indices_by_name("dmod_on_command_suggest") {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            inst.store.data_mut().parity.command_suggestions.clear();
            if let Ok(func) = inst.instance.get_typed_func::<(i32, i32, i32, i32), ()>(&inst.store, "dmod_on_command_suggest") {
                let call_res = {
                    let mut scope = GuestAllocScope::new(&inst.instance, &mut inst.store);
                    match (scope.alloc_bytes(cmd.as_bytes()), scope.alloc_bytes(partial.as_bytes())) {
                        (Ok(c_ptr), Ok(p_ptr)) => {
                            refill_fuel(scope.store_mut());
                            Some(func.call(scope.store_mut(), (c_ptr, cmd.len() as i32, p_ptr, partial.len() as i32)))
                        }
                        _ => None,
                    }
                };
                if let Some(res) = call_res {
                    if let Err(err) = res {
                        record_trap(inst, &mut self.load_errors, "dmod_on_command_suggest", err);
                    } else {
                        suggestions.extend(inst.store.data_mut().parity.command_suggestions.drain(..));
                    }
                }
            }
        }
        suggestions
    }

    pub fn dispatch_pick_block(&mut self, x: i32, y: i32, z: i32) -> i32 {
        let mut outcome = 0;
        for idx in self.ordered_active_indices_by_name("dmod_on_pick_block") {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            if let Ok(func) = inst.instance.get_typed_func::<(i32, i32, i32), i32>(&inst.store, "dmod_on_pick_block") {
                refill_fuel(&mut inst.store);
                match func.call(&mut inst.store, (x, y, z)) {
                    Ok(1) => return 1,
                    Ok(2) => outcome = 2,
                    Ok(_) => {}
                    Err(err) => record_trap(inst, &mut self.load_errors, "dmod_on_pick_block", err),
                }
            }
        }
        outcome
    }

    pub fn dispatch_use_block_empty(&mut self, x: i32, y: i32, z: i32, face: i32, hand: i32) -> i32 {
        let mut outcome = 0;
        for idx in self.ordered_active_indices_by_name("dmod_on_use_block_empty") {
            let inst = &mut self.instances[idx];
            if !inst.active { continue; }
            if let Ok(func) = inst.instance.get_typed_func::<(i32, i32, i32, i32, i32), i32>(&inst.store, "dmod_on_use_block_empty")
                .or_else(|_| inst.instance.get_typed_func::<(i32, i32, i32, i32, i32), i32>(&inst.store, "dmod_on_block_use"))
            {
                refill_fuel(&mut inst.store);
                match func.call(&mut inst.store, (x, y, z, face, hand)) {
                    Ok(1) => return 1,
                    Ok(2) => outcome = 2,
                    Ok(_) => {}
                    Err(err) => record_trap(inst, &mut self.load_errors, "dmod_on_block_use", err),
                }
            } else if let Ok(func) = inst.instance.get_typed_func::<(i32, i32, i32, i32), i32>(&inst.store, "dmod_on_block_use") {
                refill_fuel(&mut inst.store);
                match func.call(&mut inst.store, (x, y, z, face)) {
                    Ok(1) => return 1,
                    Ok(2) => outcome = 2,
                    Ok(_) => {}
                    Err(err) => record_trap(inst, &mut self.load_errors, "dmod_on_block_use", err),
                }
            }
        }
        outcome
    }
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unsafe_zip_slip_entry_paths() {
        assert!(is_safe_relative_entry_path("mod.wasm"));
        assert!(is_safe_relative_entry_path("wasm/horror.wasm"));
        assert!(!is_safe_relative_entry_path("../evil.wasm"));
        assert!(!is_safe_relative_entry_path("/etc/passwd"));
        assert!(!is_safe_relative_entry_path(r"\\server\share\mod.wasm"));
    }

    #[test]
    fn resolves_mods_topologically_via_dmod_loader() {
        let m_addon = diamond_dmod_core::parse_manifest_json(
            r#"{"id":"addon_mod","name":"Addon","version":"1.0.0","depends":{"core_lib":">=1.0.0"}}"#,
        )
        .expect("addon manifest");
        let m_core = diamond_dmod_core::parse_manifest_json(
            r#"{"id":"core_lib","name":"Core","version":"1.0.0"}"#,
        )
        .expect("core manifest");
        let order = diamond_dmod_core::resolve_manifests(&[m_addon, m_core]).expect("resolved");
        assert_eq!(order, vec!["core_lib".to_string(), "addon_mod".to_string()]);
    }
}
