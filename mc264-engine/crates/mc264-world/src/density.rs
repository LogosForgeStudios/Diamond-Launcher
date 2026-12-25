use hashbrown::HashMap;

#[derive(Debug, Clone)]
pub enum DensityNode {
    Constant(f64),
    YClampedGradient {
        from_y: f64,
        to_y: f64,
        from_value: f64,
        to_value: f64,
    },
    Add(Box<DensityNode>, Box<DensityNode>),
    Mul(Box<DensityNode>, Box<DensityNode>),
    Clamp {
        input: Box<DensityNode>,
        min: f64,
        max: f64,
    },
    Noise2D {
        seed: u64,
        xz_scale: f64,
    },
    DomainWarp {
        input: Box<DensityNode>,
        warp_x: Box<DensityNode>,
        warp_z: Box<DensityNode>,
        amplitude: f64,
    },
}

fn hash2(seed: u64, x: i64, z: i64) -> f64 {
    let mut h = seed
        ^ (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (z as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^= h >> 31;
    ((h >> 11) as f64) * (1.0 / ((1u64 << 53) as f64)) * 2.0 - 1.0
}

fn smooth_noise2d(seed: u64, x: f64, z: f64) -> f64 {
    let xi = x.floor() as i64;
    let zi = z.floor() as i64;
    let xf = x - xi as f64;
    let zf = z - zi as f64;
    let u = xf * xf * (3.0 - 2.0 * xf);
    let v = zf * zf * (3.0 - 2.0 * zf);
    let a = hash2(seed, xi, zi);
    let b = hash2(seed, xi + 1, zi);
    let c = hash2(seed, xi, zi + 1);
    let d = hash2(seed, xi + 1, zi + 1);
    let x1 = a + (b - a) * u;
    let x2 = c + (d - c) * u;
    x1 + (x2 - x1) * v
}

impl DensityNode {
    pub fn sample(&self, x: f64, y: f64, z: f64) -> f64 {
        match self {
            Self::Constant(v) => *v,
            Self::YClampedGradient {
                from_y,
                to_y,
                from_value,
                to_value,
            } => {
                if y <= *from_y {
                    *from_value
                } else if y >= *to_y {
                    *to_value
                } else {
                    let t = (y - *from_y) / (*to_y - *from_y);
                    from_value + (to_value - from_value) * t
                }
            }
            Self::Add(a, b) => a.sample(x, y, z) + b.sample(x, y, z),
            Self::Mul(a, b) => a.sample(x, y, z) * b.sample(x, y, z),
            Self::Clamp { input, min, max } => input.sample(x, y, z).clamp(*min, *max),
            Self::Noise2D { seed, xz_scale } => smooth_noise2d(*seed, x * xz_scale, z * xz_scale),
            Self::DomainWarp {
                input,
                warp_x,
                warp_z,
                amplitude,
            } => {
                let wx = warp_x.sample(x, y, z) * amplitude;
                let wz = warp_z.sample(x, y, z) * amplitude;
                input.sample(x + wx, y, z + wz)
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClimatePoint {
    pub temperature: f32,
    pub humidity: f32,
    pub continentalness: f32,
    pub erosion: f32,
    pub depth: f32,
    pub weirdness: f32,
}

impl ClimatePoint {
    pub fn dist_sq(&self, other: &Self) -> f32 {
        let dt = self.temperature - other.temperature;
        let dh = self.humidity - other.humidity;
        let dc = self.continentalness - other.continentalness;
        let de = self.erosion - other.erosion;
        let dd = self.depth - other.depth;
        let dw = self.weirdness - other.weirdness;
        dt * dt + dh * dh + dc * dc + de * de + dd * dd + dw * dw
    }
}

pub struct CachedChunkBiomeResolver {
    entries: Vec<(String, ClimatePoint)>,
    cache: HashMap<(i32, i32, i32), usize>,
}

impl CachedChunkBiomeResolver {
    pub fn new(entries: Vec<(String, ClimatePoint)>) -> Self {
        Self {
            entries,
            cache: HashMap::new(),
        }
    }

    pub fn overworld_26_4_core() -> Self {
        Self::new(vec![
            ("minecraft:plains".into(), ClimatePoint { temperature: 0.2, humidity: 0.1, continentalness: 0.2, erosion: 0.2, depth: 0.0, weirdness: 0.0 }),
            ("minecraft:snowy_plains".into(), ClimatePoint { temperature: -0.7, humidity: 0.0, continentalness: 0.2, erosion: 0.2, depth: 0.0, weirdness: 0.0 }),
            ("minecraft:ice_caves".into(), ClimatePoint { temperature: -0.8, humidity: -0.1, continentalness: 0.3, erosion: 0.0, depth: 0.65, weirdness: 0.0 }),
            ("minecraft:lush_caves".into(), ClimatePoint { temperature: 0.2, humidity: 0.85, continentalness: 0.2, erosion: 0.0, depth: 0.6, weirdness: 0.0 }),
            ("minecraft:deep_dark".into(), ClimatePoint { temperature: 0.0, humidity: 0.0, continentalness: 0.5, erosion: -0.6, depth: 1.1, weirdness: 0.0 }),
            ("minecraft:ocean".into(), ClimatePoint { temperature: 0.1, humidity: 0.2, continentalness: -0.5, erosion: 0.0, depth: 0.0, weirdness: 0.0 }),
        ])
    }

    pub fn resolve(&mut self, bx: i32, by: i32, bz: i32, sample: ClimatePoint) -> &str {
        let key = (bx, by, bz);
        let idx = *self.cache.entry(key).or_insert_with(|| {
            let mut best_i = 0usize;
            let mut best_d = f32::INFINITY;
            for (i, (_, pt)) in self.entries.iter().enumerate() {
                let d = sample.dist_sq(pt);
                if d < best_d {
                    best_d = d;
                    best_i = i;
                }
            }
            best_i
        });
        &self.entries[idx].0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoonPhase {
    FullMoon = 0,
    WaningGibbous = 1,
    ThirdQuarter = 2,
    WaningCrescent = 3,
    NewMoon = 4,
    WaxingCrescent = 5,
    FirstQuarter = 6,
    WaxingGibbous = 7,
}

pub struct TimelineEvaluator;

impl TimelineEvaluator {
    pub const DAY_PERIOD: u64 = 24_000;
    pub const MOON_PERIOD: u64 = 192_000;
    pub const EARLY_GAME_PERIOD: u64 = 120_000;

    pub fn day_tick(world_time: u64) -> u64 {
        world_time % Self::DAY_PERIOD
    }

    pub fn moon_phase(world_time: u64) -> MoonPhase {
        match ((world_time % Self::MOON_PERIOD) / Self::DAY_PERIOD) as u8 {
            0 => MoonPhase::FullMoon,
            1 => MoonPhase::WaningGibbous,
            2 => MoonPhase::ThirdQuarter,
            3 => MoonPhase::WaningCrescent,
            4 => MoonPhase::NewMoon,
            5 => MoonPhase::WaxingCrescent,
            6 => MoonPhase::FirstQuarter,
            _ => MoonPhase::WaxingGibbous,
        }
    }

    pub fn sun_angle_radians(world_time: u64) -> f32 {
        let frac = (Self::day_tick(world_time) as f32) / (Self::DAY_PERIOD as f32);
        frac * std::f32::consts::TAU
    }

    pub fn is_early_game(world_time: u64) -> bool {
        world_time < Self::EARLY_GAME_PERIOD
    }
}


impl DensityNode {
    pub fn from_json(v: &serde_json::Value) -> Self {
        if let Some(n) = v.as_f64() {
            return Self::Constant(n);
        }
        let Some(obj) = v.as_object() else {
            return Self::Constant(0.0);
        };
        let ty = obj.get("type").and_then(|t| t.as_str()).unwrap_or("");
        match ty {
            "minecraft:constant" => Self::Constant(obj.get("argument").and_then(|a| a.as_f64()).unwrap_or(0.0)),
            "minecraft:add" => Self::Add(
                Box::new(obj.get("argument1").map(Self::from_json).unwrap_or(Self::Constant(0.0))),
                Box::new(obj.get("argument2").map(Self::from_json).unwrap_or(Self::Constant(0.0))),
            ),
            "minecraft:mul" => Self::Mul(
                Box::new(obj.get("argument1").map(Self::from_json).unwrap_or(Self::Constant(1.0))),
                Box::new(obj.get("argument2").map(Self::from_json).unwrap_or(Self::Constant(1.0))),
            ),
            "minecraft:clamp" => Self::Clamp {
                input: Box::new(obj.get("input").map(Self::from_json).unwrap_or(Self::Constant(0.0))),
                min: obj.get("min").and_then(|x| x.as_f64()).unwrap_or(-1.0),
                max: obj.get("max").and_then(|x| x.as_f64()).unwrap_or(1.0),
            },
            "minecraft:y_clamped_gradient" | "minecraft:gradient" => Self::YClampedGradient {
                from_y: obj.get("from_y").and_then(|x| x.as_f64()).unwrap_or(-64.0),
                to_y: obj.get("to_y").and_then(|x| x.as_f64()).unwrap_or(320.0),
                from_value: obj.get("from_value").and_then(|x| x.as_f64()).unwrap_or(1.0),
                to_value: obj.get("to_value").and_then(|x| x.as_f64()).unwrap_or(-1.0),
            },
            "minecraft:noise" => Self::Noise2D {
                seed: 264,
                xz_scale: obj.get("xz_scale").and_then(|x| x.as_f64()).unwrap_or(1.0),
            },
            "minecraft:upscale" | "minecraft:cache" | "minecraft:abs" | "minecraft:squeeze" => {
                obj.get("argument")
                    .or_else(|| obj.get("input"))
                    .map(Self::from_json)
                    .unwrap_or(Self::Constant(0.0))
            }
            "minecraft:domain_warp" => Self::DomainWarp {
                input: Box::new(obj.get("input").or_else(|| obj.get("argument")).map(Self::from_json).unwrap_or(Self::Constant(0.0))),
                warp_x: Box::new(obj.get("warp_x").map(Self::from_json).unwrap_or(Self::Constant(0.0))),
                warp_z: Box::new(obj.get("warp_z").map(Self::from_json).unwrap_or(Self::Constant(0.0))),
                amplitude: obj.get("amplitude").and_then(|x| x.as_f64()).unwrap_or(1.0),
            },
            _ => Self::Constant(0.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn density_function_evaluates_gradient_noise_and_domain_warp() {
        let fn_node = DensityNode::Clamp {
            input: Box::new(DensityNode::Add(
                Box::new(DensityNode::YClampedGradient {
                    from_y: -64.0,
                    to_y: 128.0,
                    from_value: 1.0,
                    to_value: -1.0,
                }),
                Box::new(DensityNode::DomainWarp {
                    input: Box::new(DensityNode::Noise2D {
                        seed: 264,
                        xz_scale: 0.05,
                    }),
                    warp_x: Box::new(DensityNode::Constant(2.0)),
                    warp_z: Box::new(DensityNode::Constant(-2.0)),
                    amplitude: 0.5,
                }),
            )),
            min: -1.0,
            max: 1.0,
        };
        assert!(fn_node.sample(0.0, -64.0, 0.0) >= 0.0);
        assert!(fn_node.sample(0.0, 128.0, 0.0) <= 0.0);
    }

    #[test]
    fn six_dim_climate_resolver_picks_ice_caves_underground_and_timelines_advance() {
        let mut resolver = CachedChunkBiomeResolver::overworld_26_4_core();
        let biome = resolver.resolve(
            4,
            20,
            4,
            ClimatePoint {
                temperature: -0.75,
                humidity: -0.05,
                continentalness: 0.28,
                erosion: 0.05,
                depth: 0.7,
                weirdness: 0.0,
            },
        );
        assert_eq!(biome, "minecraft:ice_caves");
        assert_eq!(TimelineEvaluator::moon_phase(0), MoonPhase::FullMoon);
        assert_eq!(TimelineEvaluator::moon_phase(96_000), MoonPhase::NewMoon);
        assert!(TimelineEvaluator::is_early_game(60_000));
        assert!(!TimelineEvaluator::is_early_game(120_000));
    }
}
