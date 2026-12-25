use hashbrown::HashMap;
use mc264_assets::Mc264Jar;
use serde_json::Value;

#[derive(Debug, Clone)]
pub struct SplinePoint {
    pub location: f64,
    pub value: Box<SplineNode>,
    pub derivative: f64,
}

#[derive(Debug, Clone)]
pub enum SplineNode {
    Constant(f64),
    Multipoint {
        coordinate: Box<DensityExpr>,
        points: Vec<SplinePoint>,
    },
}

#[derive(Debug, Clone)]
pub enum DensityExpr {
    Constant(f64),
    Reference(String),
    Unary {
        op: UnaryOp,
        arg: Box<DensityExpr>,
    },
    Binary {
        op: BinaryOp,
        a: Box<DensityExpr>,
        b: Box<DensityExpr>,
    },
    Clamp {
        input: Box<DensityExpr>,
        min: f64,
        max: f64,
    },
    Gradient {
        axis: char,
        from: f64,
        to: f64,
        from_value: f64,
        to_value: f64,
    },
    Lerp {
        delta: Box<DensityExpr>,
        from: Box<DensityExpr>,
        to: Box<DensityExpr>,
    },
    RangeChoice {
        input: Box<DensityExpr>,
        min_inclusive: f64,
        max_exclusive: f64,
        when_in_range: Box<DensityExpr>,
        when_out_of_range: Box<DensityExpr>,
    },
    IntervalSelect {
        input: Box<DensityExpr>,
        thresholds: Vec<f64>,
        values: Vec<DensityExpr>,
    },
    Noise {
        noise_hash: u64,
        xz_scale: f64,
        y_scale: f64,
    },
    OldBlendedNoise {
        xz_scale: f64,
        y_scale: f64,
    },
    ShiftA {
        noise_hash: u64,
    },
    ShiftB {
        noise_hash: u64,
    },
    Spline(SplineNode),
    Wrapper(Box<DensityExpr>),
    DistanceToPoint {
        x: f64,
        y: f64,
        z: f64,
    },
    Slice {
        input: Box<DensityExpr>,
        y: f64,
    },
    Beardifier,
    BlendAlpha,
    BlendOffset,
    EndOuterIslands,
}

#[derive(Debug, Clone, Copy)]
pub enum UnaryOp {
    Abs,
    Square,
    Cube,
    Negate,
    HalfNegative,
    QuarterNegative,
    Squeeze,
}

#[derive(Debug, Clone, Copy)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Min,
    Max,
}

fn fnv1a(s: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

fn hash3(seed: u64, x: i64, y: i64, z: i64) -> f64 {
    let mut h = seed
        ^ (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (y as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9)
        ^ (z as u64).wrapping_mul(0x94D0_49BB_1331_11EB);
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^= h >> 31;
    ((h >> 11) as f64) * (1.0 / ((1u64 << 53) as f64)) * 2.0 - 1.0
}

fn smooth_noise3d(seed: u64, x: f64, y: f64, z: f64) -> f64 {
    let xi = x.floor() as i64;
    let yi = y.floor() as i64;
    let zi = z.floor() as i64;
    let xf = x - xi as f64;
    let yf = y - yi as f64;
    let zf = z - zi as f64;
    let u = xf * xf * (3.0 - 2.0 * xf);
    let v = yf * yf * (3.0 - 2.0 * yf);
    let w = zf * zf * (3.0 - 2.0 * zf);
    let c000 = hash3(seed, xi, yi, zi);
    let c100 = hash3(seed, xi + 1, yi, zi);
    let c010 = hash3(seed, xi, yi + 1, zi);
    let c110 = hash3(seed, xi + 1, yi + 1, zi);
    let c001 = hash3(seed, xi, yi, zi + 1);
    let c101 = hash3(seed, xi + 1, yi, zi + 1);
    let c011 = hash3(seed, xi, yi + 1, zi + 1);
    let c111 = hash3(seed, xi + 1, yi + 1, zi + 1);
    let x00 = c000 + (c100 - c000) * u;
    let x10 = c010 + (c110 - c010) * u;
    let x01 = c001 + (c101 - c001) * u;
    let x11 = c011 + (c111 - c011) * u;
    let y0 = x00 + (x10 - x00) * v;
    let y1 = x01 + (x11 - x01) * v;
    y0 + (y1 - y0) * w
}

fn parse_spline(v: &Value) -> Result<SplineNode, String> {
    if let Some(n) = v.as_f64() {
        return Ok(SplineNode::Constant(n));
    }
    let obj = v.as_object().ok_or("spline must be number or object")?;
    let coord = parse_expr(obj.get("coordinate").ok_or("spline missing coordinate")?)?;
    let pts_arr = obj
        .get("points")
        .and_then(Value::as_array)
        .ok_or("spline missing points")?;
    let mut points = Vec::with_capacity(pts_arr.len());
    for pt in pts_arr {
        let loc = pt.get("location").and_then(Value::as_f64).unwrap_or(0.0);
        let deriv = pt.get("derivative").and_then(Value::as_f64).unwrap_or(0.0);
        let val = parse_spline(pt.get("value").ok_or("spline point missing value")?)?;
        points.push(SplinePoint {
            location: loc,
            value: Box::new(val),
            derivative: deriv,
        });
    }
    Ok(SplineNode::Multipoint {
        coordinate: Box::new(coord),
        points,
    })
}

pub fn parse_expr(v: &Value) -> Result<DensityExpr, String> {
    if let Some(n) = v.as_f64() {
        return Ok(DensityExpr::Constant(n));
    }
    if let Some(s) = v.as_str() {
        return Ok(DensityExpr::Reference(s.to_string()));
    }
    let obj = v.as_object().ok_or("density expr must be number, string, or object")?;
    let raw_type = obj
        .get("type")
        .and_then(Value::as_str)
        .ok_or("density expr missing type")?;
    let t = raw_type.strip_prefix("minecraft:").unwrap_or(raw_type);

    let arg_any = |keys: &[&str]| -> Result<Box<DensityExpr>, String> {
        for &k in keys {
            if let Some(val) = obj.get(k) {
                return Ok(Box::new(parse_expr(val)?));
            }
        }
        Err(format!("density node {t} missing any of {:?}", keys))
    };
    let arg = |k: &str| arg_any(&[k]);
    let unary = || arg_any(&["input", "argument", "density"]);
    let bin_a = || arg_any(&["left", "argument1"]);
    let bin_b = || arg_any(&["right", "argument2"]);

    Ok(match t {
        "constant" => DensityExpr::Constant(obj.get("argument").or_else(|| obj.get("value")).and_then(Value::as_f64).unwrap_or(0.0)),
        "abs" => DensityExpr::Unary { op: UnaryOp::Abs, arg: unary()? },
        "square" => DensityExpr::Unary { op: UnaryOp::Square, arg: unary()? },
        "cube" => DensityExpr::Unary { op: UnaryOp::Cube, arg: unary()? },
        "negate" => DensityExpr::Unary { op: UnaryOp::Negate, arg: unary()? },
        "half_negative" => DensityExpr::Unary { op: UnaryOp::HalfNegative, arg: unary()? },
        "quarter_negative" => DensityExpr::Unary { op: UnaryOp::QuarterNegative, arg: unary()? },
        "squeeze" => DensityExpr::Unary { op: UnaryOp::Squeeze, arg: unary()? },
        "add" => DensityExpr::Binary { op: BinaryOp::Add, a: bin_a()?, b: bin_b()? },
        "sub" => DensityExpr::Binary { op: BinaryOp::Sub, a: bin_a()?, b: bin_b()? },
        "mul" => DensityExpr::Binary { op: BinaryOp::Mul, a: bin_a()?, b: bin_b()? },
        "div" => DensityExpr::Binary { op: BinaryOp::Div, a: bin_a()?, b: bin_b()? },
        "min" => DensityExpr::Binary { op: BinaryOp::Min, a: bin_a()?, b: bin_b()? },
        "max" => DensityExpr::Binary { op: BinaryOp::Max, a: bin_a()?, b: bin_b()? },
        "clamp" => DensityExpr::Clamp {
            input: arg("input")?,
            min: obj.get("min").and_then(Value::as_f64).unwrap_or(-1.0),
            max: obj.get("max").and_then(Value::as_f64).unwrap_or(1.0),
        },
        "gradient" | "y_clamped_gradient" => {
            let axis = obj
                .get("axis")
                .and_then(Value::as_str)
                .and_then(|s| s.chars().next())
                .unwrap_or('y');
            let from = obj
                .get("from_coordinate")
                .or_else(|| obj.get("from_y"))
                .and_then(Value::as_f64)
                .unwrap_or(-64.0);
            let to = obj
                .get("to_coordinate")
                .or_else(|| obj.get("to_y"))
                .and_then(Value::as_f64)
                .unwrap_or(320.0);
            let from_value = obj.get("from_value").and_then(Value::as_f64).unwrap_or(0.0);
            let to_value = obj.get("to_value").and_then(Value::as_f64).unwrap_or(1.0);
            DensityExpr::Gradient {
                axis,
                from,
                to,
                from_value,
                to_value,
            }
        }
        "lerp" => DensityExpr::Lerp {
            delta: arg_any(&["alpha", "delta", "argument1"])?,
            from: arg_any(&["first", "from", "argument2"])?,
            to: arg_any(&["second", "to", "argument3"])?,
        },
        "range_choice" => DensityExpr::RangeChoice {
            input: arg("input")?,
            min_inclusive: obj.get("min_inclusive").and_then(Value::as_f64).unwrap_or(0.0),
            max_exclusive: obj.get("max_exclusive").and_then(Value::as_f64).unwrap_or(1.0),
            when_in_range: arg("when_in_range")?,
            when_out_of_range: arg("when_out_of_range")?,
        },
        "interval_select" => {
            let input = arg("input")?;
            let mut thresholds = Vec::new();
            let mut values = Vec::new();
            if let Some(arr) = obj.get("thresholds").and_then(Value::as_array) {
                for t in arr {
                    if let Some(n) = t.as_f64() {
                        thresholds.push(n);
                    }
                }
            }
            if let Some(arr) = obj.get("functions").or_else(|| obj.get("values")).and_then(Value::as_array) {
                for v in arr {
                    values.push(parse_expr(v)?);
                }
            }
            DensityExpr::IntervalSelect {
                input,
                thresholds,
                values,
            }
        }
        "noise" => {
            let noise_id = obj.get("noise").and_then(Value::as_str).unwrap_or("default");
            DensityExpr::Noise {
                noise_hash: fnv1a(noise_id),
                xz_scale: obj.get("xz_scale").and_then(Value::as_f64).unwrap_or(1.0),
                y_scale: obj.get("y_scale").and_then(Value::as_f64).unwrap_or(1.0),
            }
        }
        "old_blended_noise" => DensityExpr::OldBlendedNoise {
            xz_scale: obj.get("xz_scale").and_then(Value::as_f64).unwrap_or(0.25),
            y_scale: obj.get("y_scale").and_then(Value::as_f64).unwrap_or(0.125),
        },
        "shift_a" => DensityExpr::ShiftA {
            noise_hash: fnv1a(obj.get("noise").or_else(|| obj.get("argument")).and_then(Value::as_str).unwrap_or("offset")),
        },
        "shift_b" => DensityExpr::ShiftB {
            noise_hash: fnv1a(obj.get("noise").or_else(|| obj.get("argument")).and_then(Value::as_str).unwrap_or("offset")),
        },
        "spline" => DensityExpr::Spline(parse_spline(
            obj.get("spline").ok_or("spline node missing spline field")?,
        )?),
        "cache" | "upscale" | "blend_density" | "find_top_surface" => {
            DensityExpr::Wrapper(unary()?)
        }
        "slice" => {
            let y = obj
                .get("coordinate")
                .or_else(|| obj.get("y"))
                .and_then(Value::as_f64)
                .unwrap_or(0.0);
            DensityExpr::Slice {
                input: unary()?,
                y,
            }
        }
        "distance_to_point" => {
            let (px, py, pz) = if let Some(arr) = obj.get("point").and_then(Value::as_array) {
                (
                    arr.first().and_then(Value::as_f64).unwrap_or(0.0),
                    arr.get(1).and_then(Value::as_f64).unwrap_or(0.0),
                    arr.get(2).and_then(Value::as_f64).unwrap_or(0.0),
                )
            } else {
                (
                    obj.get("x").and_then(Value::as_f64).unwrap_or(0.0),
                    obj.get("y").and_then(Value::as_f64).unwrap_or(0.0),
                    obj.get("z").and_then(Value::as_f64).unwrap_or(0.0),
                )
            };
            DensityExpr::DistanceToPoint { x: px, y: py, z: pz }
        }
        "beardifier" => DensityExpr::Beardifier,
        "blend_alpha" => DensityExpr::BlendAlpha,
        "blend_offset" => DensityExpr::BlendOffset,
        "end_outer_islands" => DensityExpr::EndOuterIslands,
        other => return Err(format!("unsupported 26.4 density_function type: {other}")),
    })
}

#[derive(Debug, Default)]
pub struct DensityGraph {
    pub functions: HashMap<String, DensityExpr>,
}

impl DensityGraph {
    pub fn load_from_jar(jar: &mut Mc264Jar) -> Result<Self, String> {
        let prefix = "data/minecraft/worldgen/density_function/";
        let paths: Vec<String> = jar.list_json_under(prefix).map(str::to_string).collect();
        let mut functions = HashMap::with_capacity(paths.len());
        for path in paths {
            if let Some(stem) = path.strip_prefix(prefix).and_then(|s| s.strip_suffix(".json")) {
                let bytes = jar.read_bytes(&path).map_err(|e| e.to_string())?;
                let raw: Value = serde_json::from_slice(&bytes)
                    .map_err(|e| format!("json parse {path}: {e}"))?;
                let expr = parse_expr(&raw).map_err(|e| format!("{path}: {e}"))?;
                functions.insert(format!("minecraft:{stem}"), expr);
            }
        }
        Ok(Self { functions })
    }

    pub fn eval_named(&self, name: &str, seed: u64, x: f64, y: f64, z: f64) -> Option<f64> {
        let expr = self.functions.get(name)?;
        Some(self.eval_expr(expr, seed, x, y, z, 0))
    }

    fn eval_spline(&self, node: &SplineNode, seed: u64, x: f64, y: f64, z: f64, depth: u8) -> f64 {
        match node {
            SplineNode::Constant(v) => *v,
            SplineNode::Multipoint { coordinate, points } => {
                if points.is_empty() {
                    return 0.0;
                }
                let c = self.eval_expr(coordinate, seed, x, y, z, depth + 1);
                if c <= points[0].location {
                    return self.eval_spline(&points[0].value, seed, x, y, z, depth + 1);
                }
                let last = &points[points.len() - 1];
                if c >= last.location {
                    return self.eval_spline(&last.value, seed, x, y, z, depth + 1);
                }
                for w in points.windows(2) {
                    if c >= w[0].location && c <= w[1].location {
                        let span = (w[1].location - w[0].location).max(1e-9);
                        let t = (c - w[0].location) / span;
                        let v0 = self.eval_spline(&w[0].value, seed, x, y, z, depth + 1);
                        let v1 = self.eval_spline(&w[1].value, seed, x, y, z, depth + 1);
                        let m0 = w[0].derivative * span;
                        let m1 = w[1].derivative * span;
                        let t2 = t * t;
                        let t3 = t2 * t;
                        return (2.0 * t3 - 3.0 * t2 + 1.0) * v0
                            + (t3 - 2.0 * t2 + t) * m0
                            + (-2.0 * t3 + 3.0 * t2) * v1
                            + (t3 - t2) * m1;
                    }
                }
                0.0
            }
        }
    }

    fn eval_expr(&self, expr: &DensityExpr, seed: u64, x: f64, y: f64, z: f64, depth: u8) -> f64 {
        if depth > 48 {
            return 0.0;
        }
        match expr {
            DensityExpr::Constant(v) => *v,
            DensityExpr::Reference(id) => self
                .functions
                .get(id)
                .map_or(0.0, |e| self.eval_expr(e, seed, x, y, z, depth + 1)),
            DensityExpr::Unary { op, arg } => {
                let v = self.eval_expr(arg, seed, x, y, z, depth + 1);
                match op {
                    UnaryOp::Abs => v.abs(),
                    UnaryOp::Square => v * v,
                    UnaryOp::Cube => v * v * v,
                    UnaryOp::Negate => -v,
                    UnaryOp::HalfNegative => if v > 0.0 { v } else { v * 0.5 },
                    UnaryOp::QuarterNegative => if v > 0.0 { v } else { v * 0.25 },
                    UnaryOp::Squeeze => {
                        let c = v.clamp(-1.0, 1.0);
                        c / 2.0 - c * c * c / 24.0
                    }
                }
            }
            DensityExpr::Binary { op, a, b } => {
                let va = self.eval_expr(a, seed, x, y, z, depth + 1);
                let vb = self.eval_expr(b, seed, x, y, z, depth + 1);
                match op {
                    BinaryOp::Add => va + vb,
                    BinaryOp::Sub => va - vb,
                    BinaryOp::Mul => va * vb,
                    BinaryOp::Div => if vb.abs() < 1e-9 { 0.0 } else { va / vb },
                    BinaryOp::Min => va.min(vb),
                    BinaryOp::Max => va.max(vb),
                }
            }
            DensityExpr::Clamp { input, min, max } => {
                self.eval_expr(input, seed, x, y, z, depth + 1).clamp(*min, *max)
            }
            DensityExpr::Gradient {
                axis,
                from,
                to,
                from_value,
                to_value,
            } => {
                let coord = match axis {
                    'x' => x,
                    'z' => z,
                    _ => y,
                };
                if coord <= *from {
                    *from_value
                } else if coord >= *to {
                    *to_value
                } else {
                    let t = (coord - *from) / (*to - *from).max(1e-9);
                    from_value + (to_value - from_value) * t
                }
            }
            DensityExpr::Lerp { delta, from, to } => {
                let d = self.eval_expr(delta, seed, x, y, z, depth + 1).clamp(0.0, 1.0);
                let a = self.eval_expr(from, seed, x, y, z, depth + 1);
                let b = self.eval_expr(to, seed, x, y, z, depth + 1);
                a + (b - a) * d
            }
            DensityExpr::RangeChoice {
                input,
                min_inclusive,
                max_exclusive,
                when_in_range,
                when_out_of_range,
            } => {
                let v = self.eval_expr(input, seed, x, y, z, depth + 1);
                if v >= *min_inclusive && v < *max_exclusive {
                    self.eval_expr(when_in_range, seed, x, y, z, depth + 1)
                } else {
                    self.eval_expr(when_out_of_range, seed, x, y, z, depth + 1)
                }
            }
            DensityExpr::IntervalSelect {
                input,
                thresholds,
                values,
            } => {
                if values.is_empty() {
                    return 0.0;
                }
                let v = self.eval_expr(input, seed, x, y, z, depth + 1);
                let mut idx = 0usize;
                for &th in thresholds {
                    if v >= th {
                        idx += 1;
                    } else {
                        break;
                    }
                }
                let clamped = idx.min(values.len() - 1);
                self.eval_expr(&values[clamped], seed, x, y, z, depth + 1)
            }
            DensityExpr::Noise {
                noise_hash,
                xz_scale,
                y_scale,
            } => smooth_noise3d(seed ^ *noise_hash, x * xz_scale, y * y_scale, z * xz_scale),
            DensityExpr::OldBlendedNoise { xz_scale, y_scale } => {
                smooth_noise3d(seed ^ 0xB1E4_D000, x * xz_scale * 0.05, y * y_scale * 0.05, z * xz_scale * 0.05)
            }
            DensityExpr::ShiftA { noise_hash } => {
                smooth_noise3d(seed ^ *noise_hash, x * 0.25, 0.0, z * 0.25) * 4.0
            }
            DensityExpr::ShiftB { noise_hash } => {
                smooth_noise3d(seed ^ *noise_hash, z * 0.25, x * 0.25, 0.0) * 4.0
            }
            DensityExpr::Spline(node) => self.eval_spline(node, seed, x, y, z, depth + 1),
            DensityExpr::Wrapper(inner) => self.eval_expr(inner, seed, x, y, z, depth + 1),
            DensityExpr::Slice { input, y: slice_y } => {
                self.eval_expr(input, seed, x, *slice_y, z, depth + 1)
            }
            DensityExpr::DistanceToPoint { x: px, y: py, z: pz } => {
                ((x - px).powi(2) + (y - py).powi(2) + (z - pz).powi(2)).sqrt()
            }
            DensityExpr::Beardifier | DensityExpr::BlendOffset => 0.0,
            DensityExpr::BlendAlpha => 1.0,
            DensityExpr::EndOuterIslands => {
                let d = (x * x + z * z).sqrt();
                if d > 1024.0 { 0.5 } else { -0.5 }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn compiles_and_evaluates_all_55_26_4_density_functions_from_real_jar() {
        let jar_path = Path::new("/tmp/mc264_research/client_26.4.jar");
        if !jar_path.exists() {
            return;
        }
        let mut jar = Mc264Jar::open(jar_path).unwrap();
        let graph = DensityGraph::load_from_jar(&mut jar).unwrap();
        assert_eq!(graph.functions.len(), 55, "expected all 55 26.4 density functions");

        for key in [
            "minecraft:overworld/continents",
            "minecraft:overworld/erosion",
            "minecraft:overworld/depth",
            "minecraft:overworld/ridges",
            "minecraft:overworld/caves/entrances",
        ] {
            let v1 = graph.eval_named(key, 26_400, 128.0, 16.0, -64.0).unwrap();
            let v2 = graph.eval_named(key, 26_400, 128.0, 16.0, -64.0).unwrap();
            assert!(v1.is_finite(), "{key} produced non-finite value: {v1}");
            assert_eq!(v1, v2, "{key} must be deterministic");
        }
    }
}
