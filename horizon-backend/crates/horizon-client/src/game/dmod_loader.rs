use serde::{Deserialize, Serialize};
use std::cmp::{Ordering, Reverse};
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashSet, VecDeque};
use std::fmt;
use std::hash::{Hash, Hasher};
use std::io::{Cursor, Read};
use std::path::{Component, Path};

pub const MAX_NESTED_JAR_DEPTH: usize = 4;
pub const MAX_WASM_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_NESTED_ARCHIVE_BYTES: usize = 64 * 1024 * 1024;

#[derive(Clone, Debug)]
pub struct SemVer {
    pub components: Vec<u64>,
    pub prerelease: Option<String>,
    pub build: Option<String>,
}

impl SemVer {
    pub fn parse(raw: &str) -> Result<Self, String> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err("empty version string".to_string());
        }
        let normalized = if (trimmed.starts_with('v') || trimmed.starts_with('V'))
            && trimmed.as_bytes().get(1).is_some_and(u8::is_ascii_digit)
        {
            &trimmed[1..]
        } else {
            trimmed
        };
        let (before_build, build) = match normalized.split_once('+') {
            Some((left, right)) => {
                if right.is_empty() {
                    return Err(format!("empty build metadata in '{}'", raw));
                }
                (left, Some(right.to_string()))
            }
            None => (normalized, None),
        };
        let (core_str, prerelease) = match before_build.split_once('-') {
            Some((left, right)) => {
                if right.is_empty() {
                    return Err(format!("empty prerelease tag in '{}'", raw));
                }
                (left, Some(right.to_string()))
            }
            None => (before_build, None),
        };
        if core_str.is_empty() {
            return Err(format!("missing numeric core in '{}'", raw));
        }
        let mut components = Vec::new();
        for part in core_str.split('.') {
            if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
                return Err(format!("invalid numeric component '{}' in '{}'", part, raw));
            }
            let val = part
                .parse::<u64>()
                .map_err(|e| format!("numeric overflow in '{}': {}", raw, e))?;
            components.push(val);
        }
        Ok(Self {
            components,
            prerelease,
            build,
        })
    }

    pub fn major(&self) -> u64 {
        self.components.first().copied().unwrap_or(0)
    }

    pub fn minor(&self) -> u64 {
        self.components.get(1).copied().unwrap_or(0)
    }

    pub fn patch(&self) -> u64 {
        self.components.get(2).copied().unwrap_or(0)
    }

    pub fn component(&self, idx: usize) -> u64 {
        self.components.get(idx).copied().unwrap_or(0)
    }

    pub fn is_prerelease(&self) -> bool {
        self.prerelease.is_some()
    }

    pub fn cmp_core(&self, other: &Self) -> Ordering {
        let len = self.components.len().max(other.components.len());
        for i in 0..len {
            let a = self.component(i);
            let b = other.component(i);
            match a.cmp(&b) {
                Ordering::Equal => {}
                ord => return ord,
            }
        }
        Ordering::Equal
    }

    fn cmp_core_slice(&self, target: &[u64]) -> Ordering {
        let len = self.components.len().max(target.len());
        for i in 0..len {
            let a = self.component(i);
            let b = target.get(i).copied().unwrap_or(0);
            match a.cmp(&b) {
                Ordering::Equal => {}
                ord => return ord,
            }
        }
        Ordering::Equal
    }

    fn trimmed_core(&self) -> &[u64] {
        let mut end = self.components.len();
        while end > 1 && self.components[end - 1] == 0 {
            end -= 1;
        }
        &self.components[..end]
    }
}

fn cmp_prerelease(a: &str, b: &str) -> Ordering {
    let mut parts_a = a.split('.');
    let mut parts_b = b.split('.');
    loop {
        match (parts_a.next(), parts_b.next()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(sa), Some(sb)) => {
                let na = if !sa.is_empty() && sa.bytes().all(|c| c.is_ascii_digit()) {
                    sa.parse::<u64>().ok()
                } else {
                    None
                };
                let nb = if !sb.is_empty() && sb.bytes().all(|c| c.is_ascii_digit()) {
                    sb.parse::<u64>().ok()
                } else {
                    None
                };
                let ord = match (na, nb) {
                    (Some(va), Some(vb)) => va.cmp(&vb),
                    (Some(_), None) => Ordering::Less,
                    (None, Some(_)) => Ordering::Greater,
                    (None, None) => sa.cmp(sb),
                };
                if ord != Ordering::Equal {
                    return ord;
                }
            }
        }
    }
}

impl PartialEq for SemVer {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for SemVer {}

impl Hash for SemVer {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.trimmed_core().hash(state);
        self.prerelease.hash(state);
    }
}

impl PartialOrd for SemVer {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for SemVer {
    fn cmp(&self, other: &Self) -> Ordering {
        match self.cmp_core(other) {
            Ordering::Equal => match (&self.prerelease, &other.prerelease) {
                (None, None) => Ordering::Equal,
                (None, Some(_)) => Ordering::Greater,
                (Some(_), None) => Ordering::Less,
                (Some(pa), Some(pb)) => cmp_prerelease(pa, pb),
            },
            ord => ord,
        }
    }
}

impl fmt::Display for SemVer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (idx, part) in self.components.iter().enumerate() {
            if idx > 0 {
                f.write_str(".")?;
            }
            write!(f, "{}", part)?;
        }
        if let Some(pre) = &self.prerelease {
            write!(f, "-{}", pre)?;
        }
        if let Some(b) = &self.build {
            write!(f, "+{}", b)?;
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum PredicateClause {
    Any,
    Exact(SemVer),
    Greater(SemVer),
    GreaterEq(SemVer),
    Less(SemVer),
    LessEq(SemVer),
    Tilde { lower: SemVer, upper_core: Vec<u64> },
    Caret { lower: SemVer, upper_core: Vec<u64> },
    WildcardPrefix(Vec<u64>),
}

impl PredicateClause {
    fn matches(&self, version: &SemVer) -> bool {
        match self {
            Self::Any => true,
            Self::Exact(target) => version == target,
            Self::Greater(target) => version > target,
            Self::GreaterEq(target) => version >= target,
            Self::Less(target) => version < target,
            Self::LessEq(target) => version <= target,
            Self::Tilde { lower, upper_core } | Self::Caret { lower, upper_core } => {
                version >= lower && version.cmp_core_slice(upper_core) == Ordering::Less
            }
            Self::WildcardPrefix(prefix) => {
                for (idx, val) in prefix.iter().enumerate() {
                    if version.component(idx) != *val {
                        return false;
                    }
                }
                true
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VersionPredicate {
    raw: String,
    clauses: Vec<PredicateClause>,
}

impl VersionPredicate {
    pub fn parse(raw: &str) -> Result<Self, String> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err("empty version predicate".to_string());
        }
        let tokens = tokenize_predicate(trimmed)?;
        let mut clauses = Vec::with_capacity(tokens.len());
        for token in tokens {
            clauses.push(parse_single_clause(&token)?);
        }
        Ok(Self {
            raw: trimmed.to_string(),
            clauses,
        })
    }

    pub fn matches(&self, version: &SemVer) -> bool {
        self.clauses.iter().all(|c| c.matches(version))
    }

    pub fn as_str(&self) -> &str {
        &self.raw
    }
}

fn is_standalone_operator(tok: &str) -> bool {
    matches!(tok, "=" | ">" | ">=" | "<" | "<=" | "~" | "^")
}

fn tokenize_predicate(input: &str) -> Result<Vec<String>, String> {
    let raw_parts: Vec<&str> = input
        .split(|c: char| c.is_ascii_whitespace() || c == ',')
        .filter(|s| !s.is_empty())
        .collect();
    if raw_parts.is_empty() {
        return Err("empty version predicate".to_string());
    }
    let mut out = Vec::new();
    let mut i = 0;
    while i < raw_parts.len() {
        let part = raw_parts[i];
        if is_standalone_operator(part) {
            if i + 1 >= raw_parts.len() {
                return Err(format!("dangling operator '{}' in '{}'", part, input));
            }
            out.push(format!("{}{}", part, raw_parts[i + 1]));
            i += 2;
        } else {
            out.push(part.to_string());
            i += 1;
        }
    }
    Ok(out)
}

fn is_wildcard_segment(seg: &str) -> bool {
    matches!(seg, "*" | "x" | "X")
}

fn parse_wildcard_prefix(spec: &str) -> Result<Option<PredicateClause>, String> {
    if is_wildcard_segment(spec) {
        return Ok(Some(PredicateClause::Any));
    }
    let has_wildcard = spec.split('.').any(is_wildcard_segment);
    if !has_wildcard {
        return Ok(None);
    }
    if spec.contains('-') || spec.contains('+') {
        return Err(format!("wildcard predicate cannot have prerelease or build: '{}'", spec));
    }
    let mut prefix = Vec::new();
    let mut saw_wildcard = false;
    for seg in spec.split('.') {
        if is_wildcard_segment(seg) {
            saw_wildcard = true;
        } else if saw_wildcard {
            return Err(format!("numeric segment '{}' after wildcard in '{}'", seg, spec));
        } else if seg.is_empty() || !seg.bytes().all(|b| b.is_ascii_digit()) {
            return Err(format!("invalid wildcard segment '{}' in '{}'", seg, spec));
        } else {
            let v = seg
                .parse::<u64>()
                .map_err(|e| format!("overflow in wildcard '{}': {}", spec, e))?;
            prefix.push(v);
        }
    }
    if prefix.is_empty() {
        Ok(Some(PredicateClause::Any))
    } else {
        Ok(Some(PredicateClause::WildcardPrefix(prefix)))
    }
}

fn parse_single_clause(token: &str) -> Result<PredicateClause, String> {
    if is_wildcard_segment(token) {
        return Ok(PredicateClause::Any);
    }
    if let Some(rest) = token.strip_prefix(">=") {
        return Ok(PredicateClause::GreaterEq(SemVer::parse(rest)?));
    }
    if let Some(rest) = token.strip_prefix("<=") {
        return Ok(PredicateClause::LessEq(SemVer::parse(rest)?));
    }
    if let Some(rest) = token.strip_prefix('>') {
        return Ok(PredicateClause::Greater(SemVer::parse(rest)?));
    }
    if let Some(rest) = token.strip_prefix('<') {
        return Ok(PredicateClause::Less(SemVer::parse(rest)?));
    }
    if let Some(rest) = token.strip_prefix('=') {
        if let Some(wc) = parse_wildcard_prefix(rest)? {
            return Ok(wc);
        }
        return Ok(PredicateClause::Exact(SemVer::parse(rest)?));
    }
    if let Some(rest) = token.strip_prefix('~') {
        let lower = SemVer::parse(rest)?;
        let upper_core = if lower.components.len() <= 1 {
            vec![lower.major().saturating_add(1), 0, 0]
        } else {
            vec![lower.major(), lower.minor().saturating_add(1), 0]
        };
        return Ok(PredicateClause::Tilde { lower, upper_core });
    }
    if let Some(rest) = token.strip_prefix('^') {
        let lower = SemVer::parse(rest)?;
        let upper_core = if lower.major() > 0 {
            vec![lower.major().saturating_add(1), 0, 0]
        } else if lower.components.len() == 1 {
            vec![1, 0, 0]
        } else if lower.minor() > 0 {
            vec![0, lower.minor().saturating_add(1), 0]
        } else if lower.components.len() == 2 {
            vec![0, 1, 0]
        } else {
            vec![0, 0, lower.patch().saturating_add(1)]
        };
        return Ok(PredicateClause::Caret { lower, upper_core });
    }
    if let Some(wc) = parse_wildcard_prefix(token)? {
        return Ok(wc);
    }
    Ok(PredicateClause::Exact(SemVer::parse(token)?))
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(untagged)]
pub enum DepRange {
    Single(String),
    AnyOf(Vec<String>),
}

impl DepRange {
    pub fn parse_predicates(&self) -> Result<Vec<VersionPredicate>, String> {
        match self {
            Self::Single(s) => Ok(vec![VersionPredicate::parse(s)?]),
            Self::AnyOf(list) => {
                let mut preds = Vec::with_capacity(list.len());
                for item in list {
                    preds.push(VersionPredicate::parse(item)?);
                }
                Ok(preds)
            }
        }
    }

    pub fn matches(&self, version: &SemVer) -> Result<bool, String> {
        let preds = self.parse_predicates()?;
        Ok(preds.iter().any(|p| p.matches(version)))
    }

    pub fn describe(&self) -> String {
        match self {
            Self::Single(s) => s.clone(),
            Self::AnyOf(list) => list.join(" || "),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum LoaderSide {
    Client,
    DedicatedServer,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct NestedJarEntry {
    pub file: String,
}

fn default_schema_version() -> u32 {
    1
}

fn default_version() -> String {
    "0.0.0".to_string()
}

fn default_entry() -> String {
    "mod.wasm".to_string()
}

pub fn deserialize_opt_api_version<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let val: Option<serde_json::Value> = serde::Deserialize::deserialize(deserializer)?;
    Ok(match val {
        Some(serde_json::Value::String(s)) if !s.trim().is_empty() => Some(s.trim().to_string()),
        Some(serde_json::Value::Number(n)) => Some(n.to_string()),
        _ => None,
    })
}

fn deserialize_authors<'de, D>(deserializer: D) -> Result<Vec<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let val: Option<serde_json::Value> = serde::Deserialize::deserialize(deserializer)?;
    let mut out = Vec::new();
    if let Some(serde_json::Value::Array(arr)) = val {
        for item in arr {
            if let Some(s) = item.as_str() {
                let t = s.trim();
                if !t.is_empty() {
                    out.push(t.to_string());
                }
            } else if let Some(n) = item.get("name").and_then(|v| v.as_str()) {
                let t = n.trim();
                if !t.is_empty() {
                    out.push(t.to_string());
                }
            }
        }
    }
    Ok(out)
}

fn deserialize_license<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let val: Option<serde_json::Value> = serde::Deserialize::deserialize(deserializer)?;
    Ok(match val {
        Some(serde_json::Value::String(s)) if !s.trim().is_empty() => Some(s.trim().to_string()),
        Some(serde_json::Value::Array(arr)) => {
            let joined = arr
                .iter()
                .filter_map(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" OR ");
            if joined.is_empty() { None } else { Some(joined) }
        }
        _ => None,
    })
}

fn deserialize_entrypoints<'de, D>(deserializer: D) -> Result<BTreeMap<String, Vec<String>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let val: Option<serde_json::Value> = serde::Deserialize::deserialize(deserializer)?;
    let mut out = BTreeMap::new();
    if let Some(serde_json::Value::Object(map)) = val {
        for (k, v) in map {
            let list = match v {
                serde_json::Value::String(s) if !s.trim().is_empty() => vec![s.trim().to_string()],
                serde_json::Value::Array(arr) => arr
                    .iter()
                    .filter_map(|item| {
                        item.as_str()
                            .map(|s| s.trim().to_string())
                            .or_else(|| {
                                item.get("value")
                                    .and_then(|x| x.as_str())
                                    .map(|s| s.trim().to_string())
                            })
                    })
                    .filter(|s| !s.is_empty())
                    .collect(),
                _ => Vec::new(),
            };
            if !list.is_empty() {
                out.insert(k, list);
            }
        }
    }
    Ok(out)
}

fn deserialize_mixins<'de, D>(deserializer: D) -> Result<Vec<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let val: Option<serde_json::Value> = serde::Deserialize::deserialize(deserializer)?;
    let mut out = Vec::new();
    match val {
        Some(serde_json::Value::Array(arr)) => {
            for item in arr {
                if let Some(s) = item.as_str() {
                    let t = s.trim();
                    if !t.is_empty() {
                        out.push(t.to_string());
                    }
                } else if let Some(c) = item.get("config").and_then(|v| v.as_str()) {
                    let t = c.trim();
                    if !t.is_empty() {
                        out.push(t.to_string());
                    }
                }
            }
        }
        Some(serde_json::Value::String(s)) if !s.trim().is_empty() => {
            out.push(s.trim().to_string());
        }
        _ => {}
    }
    Ok(out)
}


fn default_environment() -> String {
    "*".to_string()
}

pub fn normalize_rel_path(path: &str) -> String {
    let mut s = path.trim();
    while let Some(stripped) = s.strip_prefix("./") {
        s = stripped;
    }
    s.to_string()
}

pub fn virtual_container_versions() -> BTreeMap<String, SemVer> {
    let mut map = BTreeMap::new();
    let active_mc = crate::entry::active_game_version().version_name();
    let semver_str = if active_mc.matches('.').count() == 1 {
        format!("{active_mc}.0")
    } else {
        active_mc.to_string()
    };
    if let Ok(v) = SemVer::parse(&semver_str) {
        map.insert("minecraft".to_string(), v);
    }
    if let Ok(v) = SemVer::parse(diamond_dmod_core::TARGET_HORIZON_VERSION) {
        map.insert("horizon".to_string(), v);
    }
    if let Ok(v) = SemVer::parse(diamond_dmod_core::CURRENT_API_VERSION_STR) {
        for virtual_id in [
            "diamondloader",
            "diamondapi",
            "dmod-loader",
            "diamond-api",
            "fabricloader",
            "fabric-api",
            "fabric",
        ] {
            map.insert(virtual_id.to_string(), v.clone());
        }
    }
    map
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ExtendedDmodManifest {
    #[serde(default = "default_schema_version", alias = "schemaVersion")]
    pub schema_version: u32,
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default = "default_version")]
    pub version: String,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default, deserialize_with = "deserialize_authors")]
    pub authors: Vec<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default, deserialize_with = "deserialize_license")]
    pub license: Option<String>,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default = "default_entry", alias = "wasm", alias = "entrypoint")]
    pub entry: String,
    #[serde(default, alias = "apiVersion", deserialize_with = "deserialize_opt_api_version")]
    pub api_version: Option<String>,
    #[serde(default = "default_environment")]
    pub environment: String,
    #[serde(default)]
    pub provides: Vec<String>,
    #[serde(default, alias = "dependencies")]
    pub depends: BTreeMap<String, DepRange>,
    #[serde(default, alias = "dependsOn")]
    pub depends_on: Vec<String>,
    #[serde(default)]
    pub recommends: BTreeMap<String, DepRange>,
    #[serde(default)]
    pub suggests: BTreeMap<String, DepRange>,
    #[serde(default)]
    pub breaks: BTreeMap<String, DepRange>,
    #[serde(default)]
    pub conflicts: BTreeMap<String, DepRange>,
    #[serde(default, alias = "loadAfter")]
    pub load_after: Vec<String>,
    #[serde(default, alias = "loadBefore")]
    pub load_before: Vec<String>,
    #[serde(default, deserialize_with = "deserialize_entrypoints")]
    pub entrypoints: BTreeMap<String, Vec<String>>,
    #[serde(default, deserialize_with = "deserialize_mixins")]
    pub mixins: Vec<String>,
    #[serde(default, alias = "accessWidener")]
    pub access_widener: Option<String>,
    #[serde(default)]
    pub hooks: Vec<diamond_dmod_core::HookDeclaration>,
    #[serde(default)]
    pub jars: Vec<NestedJarEntry>,
    #[serde(default)]
    pub custom: serde_json::Value,
}

impl ExtendedDmodManifest {
    pub fn parse_json(raw: &str) -> Result<Self, String> {
        let mut val: serde_json::Value =
            serde_json::from_str(raw).map_err(|e| format!("invalid manifest json: {}", e))?;
        if let Some(obj) = val.as_object_mut() {
            let mut extra_depends_on: Vec<String> = Vec::new();
            let mut extra_depends_map: serde_json::Map<String, serde_json::Value> =
                serde_json::Map::new();
            if let Some(deps_val) = obj.get("dependencies").cloned() {
                if let Some(arr) = deps_val.as_array() {
                    for item in arr {
                        if let Some(s) = item.as_str() {
                            extra_depends_on.push(s.to_string());
                        }
                    }
                    obj.remove("dependencies");
                } else if let Some(map) = deps_val.as_object() {
                    if obj.contains_key("depends") {
                        for (k, v) in map {
                            extra_depends_map.insert(k.clone(), v.clone());
                        }
                        obj.remove("dependencies");
                    }
                }
            }
            if let Some(do_val) = obj.get("depends_on").cloned() {
                if let Some(map) = do_val.as_object() {
                    for (k, v) in map {
                        extra_depends_map.insert(k.clone(), v.clone());
                    }
                    obj.remove("depends_on");
                }
            }
            if !extra_depends_map.is_empty() {
                let target = obj
                    .entry("depends".to_string())
                    .or_insert_with(|| serde_json::Value::Object(serde_json::Map::new()));
                if let Some(tmap) = target.as_object_mut() {
                    for (k, v) in extra_depends_map {
                        tmap.entry(k).or_insert(v);
                    }
                }
            }
            if !extra_depends_on.is_empty() {
                let target = obj
                    .entry("depends_on".to_string())
                    .or_insert_with(|| serde_json::Value::Array(Vec::new()));
                if let Some(tarr) = target.as_array_mut() {
                    for s in extra_depends_on {
                        tarr.push(serde_json::Value::String(s));
                    }
                }
            }
        }
        let mut manifest: Self =
            serde_json::from_value(val).map_err(|e| format!("invalid manifest json: {}", e))?;
        if manifest.name.trim().is_empty() {
            manifest.name = manifest.id.clone();
        }
        manifest.entry = normalize_rel_path(&manifest.entry);
        if let Some(ref icon) = manifest.icon {
            let norm = normalize_rel_path(icon);
            manifest.icon = if norm.is_empty() { None } else { Some(norm) };
        }
        for jar in &mut manifest.jars {
            jar.file = normalize_rel_path(&jar.file);
        }
        Ok(manifest)
    }

    pub fn display_name(&self) -> &str {
        if self.name.trim().is_empty() {
            &self.id
        } else {
            &self.name
        }
    }

    pub fn parsed_version(&self) -> Result<SemVer, String> {
        SemVer::parse(&self.version)
    }

    pub fn matches_side(&self, side: LoaderSide) -> bool {
        match self.environment.trim().to_ascii_lowercase().as_str() {
            "client" => side == LoaderSide::Client,
            "server" | "dedicated_server" => side == LoaderSide::DedicatedServer,
            _ => true,
        }
    }
}

pub fn is_valid_mod_id(id: &str) -> bool {
    let bytes = id.as_bytes();
    if bytes.len() < 2 || bytes.len() > 64 {
        return false;
    }
    if !bytes[0].is_ascii_lowercase() {
        return false;
    }
    bytes
        .iter()
        .all(|&b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
}

pub fn is_legacy_usable_mod_id(id: &str) -> bool {
    if id.is_empty() || id.len() > 128 {
        return false;
    }
    if id.trim() != id {
        return false;
    }
    if id.contains("..") || id.contains('/') || id.contains('\\') {
        return false;
    }
    !id.bytes().any(|b| b == 0 || b < 0x20 || b == 0x7f)
}

pub fn is_safe_rel_path(path: &str) -> bool {
    if path.is_empty() || path.len() > 512 {
        return false;
    }
    if path.starts_with('/') || path.starts_with('\\') || path.contains('\\') {
        return false;
    }
    if path.bytes().any(|b| b == 0 || b < 0x20 || b == 0x7f) {
        return false;
    }
    let bytes = path.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return false;
    }
    for seg in path.split('/') {
        if seg.is_empty() || seg == "." || seg == ".." {
            return false;
        }
    }
    let p = Path::new(path);
    let mut has_component = false;
    for comp in p.components() {
        match comp {
            Component::Normal(_) => has_component = true,
            _ => return false,
        }
    }
    has_component
}

#[derive(Clone, Debug)]
pub struct DiscoveredMod {
    pub manifest: ExtendedDmodManifest,
    pub wasm_bytes: Vec<u8>,
    pub source_label: String,
    pub is_nested: bool,
}

#[derive(Clone, Debug, Default)]
pub struct ResolutionReport {
    pub accepted: Vec<DiscoveredMod>,
    pub skipped_side: Vec<String>,
    pub skipped_disabled: Vec<String>,
    pub warnings: Vec<String>,
    pub errors: Vec<(String, String)>,
}

pub fn read_manifest_from_archive(
    archive: &mut zip::ZipArchive<Cursor<&[u8]>>,
) -> Result<ExtendedDmodManifest, String> {
    let manifest_name = if archive.by_name("dmod.json").is_ok() {
        "dmod.json"
    } else if archive.by_name("diamond.mod.json").is_ok() {
        "diamond.mod.json"
    } else if archive.by_name("fabric.mod.json").is_ok() {
        "fabric.mod.json"
    } else if archive.by_name("mod.json").is_ok() {
        "mod.json"
    } else {
        return Err("archive missing dmod.json, diamond.mod.json, fabric.mod.json, and mod.json".to_string());
    };
    let entry = archive
        .by_name(manifest_name)
        .map_err(|e| format!("failed to open {}: {}", manifest_name, e))?;
    let mut raw = String::new();
    entry
        .take((1024 * 1024 + 1) as u64)
        .read_to_string(&mut raw)
        .map_err(|e| format!("failed to read {}: {}", manifest_name, e))?;
    if raw.len() > 1024 * 1024 {
        return Err(format!("{} exceeds 1 MiB limit", manifest_name));
    }
    ExtendedDmodManifest::parse_json(&raw)
}

fn read_bounded_entry(
    archive: &mut zip::ZipArchive<Cursor<&[u8]>>,
    entry_name: &str,
    max_bytes: usize,
) -> Result<Vec<u8>, String> {
    let file = archive
        .by_name(entry_name)
        .map_err(|e| format!("missing entry '{}': {}", entry_name, e))?;
    let mut buf = Vec::new();
    file.take((max_bytes + 1) as u64)
        .read_to_end(&mut buf)
        .map_err(|e| format!("failed to read '{}': {}", entry_name, e))?;
    if buf.len() > max_bytes {
        return Err(format!(
            "entry '{}' exceeds {} byte limit",
            entry_name, max_bytes
        ));
    }
    Ok(buf)
}

pub fn extract_nested_jars_from_zip(
    archive_bytes: &[u8],
    parent_label: &str,
    depth: usize,
    out: &mut Vec<DiscoveredMod>,
    errors: &mut Vec<(String, String)>,
) {
    if depth >= MAX_NESTED_JAR_DEPTH {
        errors.push((
            parent_label.to_string(),
            format!(
                "nested archive depth limit ({}) exceeded",
                MAX_NESTED_JAR_DEPTH
            ),
        ));
        return;
    }
    let mut archive = match zip::ZipArchive::new(Cursor::new(archive_bytes)) {
        Ok(a) => a,
        Err(e) => {
            errors.push((
                parent_label.to_string(),
                format!("failed to open archive: {}", e),
            ));
            return;
        }
    };
    let manifest = match read_manifest_from_archive(&mut archive) {
        Ok(m) => m,
        Err(e) => {
            errors.push((parent_label.to_string(), e));
            return;
        }
    };
    for jar in &manifest.jars {
        let nested_label = format!("{}!{}", parent_label, jar.file);
        if !is_safe_rel_path(&jar.file) {
            errors.push((
                nested_label,
                format!("unsafe nested jar path '{}'", jar.file),
            ));
            continue;
        }
        let nested_bytes =
            match read_bounded_entry(&mut archive, &jar.file, MAX_NESTED_ARCHIVE_BYTES) {
                Ok(b) => b,
                Err(e) => {
                    errors.push((nested_label, e));
                    continue;
                }
            };
        let mut nested_archive = match zip::ZipArchive::new(Cursor::new(nested_bytes.as_slice())) {
            Ok(a) => a,
            Err(e) => {
                errors.push((
                    nested_label,
                    format!("invalid nested zip archive: {}", e),
                ));
                continue;
            }
        };
        let nested_manifest = match read_manifest_from_archive(&mut nested_archive) {
            Ok(m) => m,
            Err(e) => {
                errors.push((nested_label, e));
                continue;
            }
        };
        if !is_safe_rel_path(&nested_manifest.entry) {
            errors.push((
                nested_label,
                format!("unsafe wasm entry path '{}'", nested_manifest.entry),
            ));
            continue;
        }
        let wasm_bytes =
            match read_bounded_entry(&mut nested_archive, &nested_manifest.entry, MAX_WASM_BYTES) {
                Ok(b) => b,
                Err(e) => {
                    errors.push((nested_label, e));
                    continue;
                }
            };
        let has_children = !nested_manifest.jars.is_empty();
        out.push(DiscoveredMod {
            manifest: nested_manifest,
            wasm_bytes,
            source_label: nested_label.clone(),
            is_nested: true,
        });
        if has_children {
            extract_nested_jars_from_zip(
                &nested_bytes,
                &nested_label,
                depth + 1,
                out,
                errors,
            );
        }
    }
}

fn build_provider_map(
    active: &BTreeMap<String, (SemVer, DiscoveredMod)>,
) -> BTreeMap<String, Vec<String>> {
    let mut providers: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (id, (_, item)) in active {
        providers.entry(id.clone()).or_default().push(id.clone());
        for alias in &item.manifest.provides {
            if is_legacy_usable_mod_id(alias) {
                let list = providers.entry(alias.clone()).or_default();
                if !list.iter().any(|existing| existing == id) {
                    list.push(id.clone());
                }
            }
        }
    }
    providers
}

fn is_reachable(
    adj: &BTreeMap<String, BTreeSet<String>>,
    start: &str,
    goal: &str,
) -> bool {
    if start == goal {
        return true;
    }
    let mut visited = HashSet::new();
    let mut queue = VecDeque::new();
    visited.insert(start.to_string());
    queue.push_back(start.to_string());
    while let Some(curr) = queue.pop_front() {
        if let Some(neighbors) = adj.get(&curr) {
            for next in neighbors {
                if next == goal {
                    return true;
                }
                if visited.insert(next.clone()) {
                    queue.push_back(next.clone());
                }
            }
        }
    }
    false
}

fn find_cycle_in_subgraph(
    nodes: &BTreeSet<String>,
    depends_edges: &BTreeMap<String, BTreeSet<String>>,
) -> Option<Vec<String>> {
    let mut state: BTreeMap<String, u8> = BTreeMap::new();
    let mut stack: Vec<String> = Vec::new();
    for start in nodes {
        if state.get(start).copied().unwrap_or(0) != 0 {
            continue;
        }
        if let Some(cycle) = dfs_find_cycle(start, nodes, depends_edges, &mut state, &mut stack) {
            return Some(cycle);
        }
    }
    None
}

fn dfs_find_cycle(
    node: &str,
    nodes: &BTreeSet<String>,
    depends_edges: &BTreeMap<String, BTreeSet<String>>,
    state: &mut BTreeMap<String, u8>,
    stack: &mut Vec<String>,
) -> Option<Vec<String>> {
    state.insert(node.to_string(), 1);
    stack.push(node.to_string());
    if let Some(deps) = depends_edges.get(node) {
        for dep in deps {
            if !nodes.contains(dep) {
                continue;
            }
            match state.get(dep).copied().unwrap_or(0) {
                1 => {
                    if let Some(pos) = stack.iter().position(|x| x == dep) {
                        let mut cycle = stack[pos..].to_vec();
                        cycle.push(dep.clone());
                        return Some(cycle);
                    }
                }
                0 => {
                    if let Some(cycle) =
                        dfs_find_cycle(dep, nodes, depends_edges, state, stack)
                    {
                        return Some(cycle);
                    }
                }
                _ => {}
            }
        }
    }
    stack.pop();
    state.insert(node.to_string(), 2);
    None
}

pub fn resolve_mods(
    discovered: Vec<DiscoveredMod>,
    side: LoaderSide,
    disabled_ids: &HashSet<String>,
    max_api_version: &str,
) -> ResolutionReport {
    let mut report = ResolutionReport::default();
    let mut active: BTreeMap<String, (SemVer, DiscoveredMod)> = BTreeMap::new();

    for mut item in discovered {
        if item.manifest.name.trim().is_empty() {
            item.manifest.name = item.manifest.id.clone();
        }
        let id = item.manifest.id.clone();
        if !is_legacy_usable_mod_id(&id) {
            report.errors.push((
                item.source_label.clone(),
                format!("invalid mod id '{}'", id),
            ));
            continue;
        }
        if !is_valid_mod_id(&id) {
            log::warn!(
                "[dmod_loader] legacy mod id '{}' from {}",
                id,
                item.source_label
            );
            report.warnings.push(format!(
                "mod '{}' ({}) uses a legacy mod id format",
                id, item.source_label
            ));
        }
        if disabled_ids.contains(&id) {
            report.skipped_disabled.push(id);
            continue;
        }
        if !item.manifest.matches_side(side) {
            report.skipped_side.push(id);
            continue;
        }
        let ver = match SemVer::parse(&item.manifest.version) {
            Ok(v) => v,
            Err(e) => {
                report.errors.push((
                    id,
                    format!("invalid version '{}': {}", item.manifest.version, e),
                ));
                continue;
            }
        };
        if let Some(ref api_v) = item.manifest.api_version {
            if !diamond_dmod_core::is_supported_api_version(api_v) {
                report.errors.push((
                    id,
                    format!(
                        "requires api_version {} (current supported {})",
                        api_v, max_api_version
                    ),
                ));
                continue;
            }
        }
        match active.get(&id) {
            Some((existing_ver, existing_mod)) => {
                if ver > *existing_ver {
                    report.warnings.push(format!(
                        "duplicate mod '{}': version {} ({}) shadowed older version {} ({})",
                        id, ver, item.source_label, existing_ver, existing_mod.source_label
                    ));
                    active.insert(id, (ver, item));
                } else {
                    report.warnings.push(format!(
                        "duplicate mod '{}': keeping version {} ({}), ignoring {} ({})",
                        id, existing_ver, existing_mod.source_label, ver, item.source_label
                    ));
                }
            }
            None => {
                active.insert(id, (ver, item));
            }
        }
    }

    let virtual_containers = virtual_container_versions();

    loop {
        let providers = build_provider_map(&active);
        let mut rejected: Vec<(String, String)> = Vec::new();
        for (id, (_, item)) in &active {
            let mut rejection_reason: Option<String> = None;

            for (dep_id, dep_range) in &item.manifest.depends {
                let preds = match dep_range.parse_predicates() {
                    Ok(p) => p,
                    Err(e) => {
                        rejection_reason = Some(format!(
                            "invalid dependency predicate for '{}': {}",
                            dep_id, e
                        ));
                        break;
                    }
                };
                if let Some(vver) = virtual_containers.get(dep_id) {
                    if !preds.iter().any(|pr| pr.matches(vver)) {
                        rejection_reason = Some(format!(
                            "dependency '{}' version mismatch: requires {}, found {}",
                            dep_id,
                            dep_range.describe(),
                            vver
                        ));
                        break;
                    }
                    continue;
                }
                match providers.get(dep_id) {
                    None => {
                        if disabled_ids.contains(dep_id) {
                            rejection_reason = Some(format!(
                                "required dependency '{}' ({}) is disabled",
                                dep_id,
                                dep_range.describe()
                            ));
                        } else {
                            rejection_reason = Some(format!(
                                "missing required dependency '{}' ({})",
                                dep_id,
                                dep_range.describe()
                            ));
                        }
                        break;
                    }
                    Some(cand_ids) => {
                        let matched = cand_ids.iter().any(|pid| {
                            active
                                .get(pid)
                                .is_some_and(|(pv, _)| preds.iter().any(|pr| pr.matches(pv)))
                        });
                        if !matched {
                            let found: Vec<String> = cand_ids
                                .iter()
                                .filter_map(|pid| active.get(pid).map(|(pv, _)| pv.to_string()))
                                .collect();
                            rejection_reason = Some(format!(
                                "dependency '{}' version mismatch: requires {}, found {}",
                                dep_id,
                                dep_range.describe(),
                                found.join(", ")
                            ));
                            break;
                        }
                    }
                }
            }

            if rejection_reason.is_none() {
                for dep_id in &item.manifest.depends_on {
                    if virtual_containers.contains_key(dep_id) {
                        continue;
                    }
                    if !providers.contains_key(dep_id) {
                        if disabled_ids.contains(dep_id) {
                            rejection_reason = Some(format!(
                                "required dependency '{}' is disabled",
                                dep_id
                            ));
                        } else {
                            rejection_reason = Some(format!(
                                "missing required dependency '{}'",
                                dep_id
                            ));
                        }
                        break;
                    }
                }
            }

            if rejection_reason.is_none() {
                for (brk_id, brk_range) in &item.manifest.breaks {
                    let preds = match brk_range.parse_predicates() {
                        Ok(p) => p,
                        Err(e) => {
                            rejection_reason = Some(format!(
                                "invalid breaks predicate for '{}': {}",
                                brk_id, e
                            ));
                            break;
                        }
                    };
                    if let Some(vver) = virtual_containers.get(brk_id) {
                        if preds.iter().any(|pr| pr.matches(vver)) {
                            rejection_reason = Some(format!(
                                "breaks '{}' version {} (matched {})",
                                brk_id,
                                vver,
                                brk_range.describe()
                            ));
                            break;
                        }
                    }
                    if let Some(cand_ids) = providers.get(brk_id) {
                        for pid in cand_ids {
                            if pid == id {
                                continue;
                            }
                            if let Some((pv, _)) = active.get(pid) {
                                if preds.iter().any(|pr| pr.matches(pv)) {
                                    rejection_reason = Some(format!(
                                        "breaks '{}' version {} (matched {})",
                                        brk_id,
                                        pv,
                                        brk_range.describe()
                                    ));
                                    break;
                                }
                            }
                        }
                    }
                    if rejection_reason.is_some() {
                        break;
                    }
                }
            }

            if let Some(reason) = rejection_reason {
                rejected.push((id.clone(), reason));
            }
        }

        if rejected.is_empty() {
            break;
        }
        for (id, reason) in rejected {
            active.remove(&id);
            report.errors.push((id, reason));
        }
    }

    let providers = build_provider_map(&active);
    let mut hard_adj: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut hard_deps_of: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut hard_in_deg: BTreeMap<String, usize> = BTreeMap::new();

    for id in active.keys() {
        hard_adj.insert(id.clone(), BTreeSet::new());
        hard_deps_of.insert(id.clone(), BTreeSet::new());
        hard_in_deg.insert(id.clone(), 0);
    }

    for (id, (_, item)) in &active {
        for (dep_id, dep_range) in &item.manifest.depends {
            if let (Ok(preds), Some(cand_ids)) = (dep_range.parse_predicates(), providers.get(dep_id)) {
                for pid in cand_ids {
                    if pid == id {
                        continue;
                    }
                    if let Some((pv, _)) = active.get(pid) {
                        if preds.iter().any(|pr| pr.matches(pv)) {
                            if hard_adj.entry(pid.clone()).or_default().insert(id.clone()) {
                                *hard_in_deg.entry(id.clone()).or_insert(0) += 1;
                                hard_deps_of.entry(id.clone()).or_default().insert(pid.clone());
                            }
                        }
                    }
                }
            }
        }
        for dep_id in &item.manifest.depends_on {
            if let Some(cand_ids) = providers.get(dep_id) {
                for pid in cand_ids {
                    if pid == id {
                        continue;
                    }
                    if hard_adj.entry(pid.clone()).or_default().insert(id.clone()) {
                        *hard_in_deg.entry(id.clone()).or_insert(0) += 1;
                        hard_deps_of.entry(id.clone()).or_default().insert(pid.clone());
                    }
                }
            }
        }
    }

    let mut kahn_heap: BinaryHeap<Reverse<String>> = BinaryHeap::new();
    let mut kahn_in_deg = hard_in_deg.clone();
    for (id, &deg) in &kahn_in_deg {
        if deg == 0 {
            kahn_heap.push(Reverse(id.clone()));
        }
    }
    let mut resolved_hard: BTreeSet<String> = BTreeSet::new();
    while let Some(Reverse(curr)) = kahn_heap.pop() {
        resolved_hard.insert(curr.clone());
        if let Some(dependents) = hard_adj.get(&curr) {
            for next in dependents {
                if let Some(d) = kahn_in_deg.get_mut(next) {
                    *d = d.saturating_sub(1);
                    if *d == 0 {
                        kahn_heap.push(Reverse(next.clone()));
                    }
                }
            }
        }
    }

    let remaining_cyclic: BTreeSet<String> = active
        .keys()
        .filter(|id| !resolved_hard.contains(*id))
        .cloned()
        .collect();
    if !remaining_cyclic.is_empty() {
        let cycle_desc = match find_cycle_in_subgraph(&remaining_cyclic, &hard_deps_of) {
            Some(cycle) => cycle.join(" -> "),
            None => remaining_cyclic
                .iter()
                .cloned()
                .collect::<Vec<_>>()
                .join(", "),
        };
        for id in &remaining_cyclic {
            active.remove(id);
            report.errors.push((
                id.clone(),
                format!("hard dependency cycle detected: {}", cycle_desc),
            ));
        }
    }

    let final_providers = build_provider_map(&active);
    for (id, (_, item)) in &active {
        for (rec_id, rec_range) in &item.manifest.recommends {
            match rec_range.parse_predicates() {
                Ok(preds) => {
                    let satisfied = final_providers.get(rec_id).is_some_and(|cands| {
                        cands.iter().any(|pid| {
                            active
                                .get(pid)
                                .is_some_and(|(pv, _)| preds.iter().any(|pr| pr.matches(pv)))
                        })
                    });
                    if !satisfied {
                        report.warnings.push(format!(
                            "mod '{}' recommends '{}' ({}), which is not satisfied",
                            id,
                            rec_id,
                            rec_range.describe()
                        ));
                    }
                }
                Err(e) => {
                    report.warnings.push(format!(
                        "mod '{}' has invalid recommends predicate for '{}': {}",
                        id, rec_id, e
                    ));
                }
            }
        }
        for (conf_id, conf_range) in &item.manifest.conflicts {
            match conf_range.parse_predicates() {
                Ok(preds) => {
                    if let Some(cands) = final_providers.get(conf_id) {
                        for pid in cands {
                            if pid == id {
                                continue;
                            }
                            if let Some((pv, _)) = active.get(pid) {
                                if preds.iter().any(|pr| pr.matches(pv)) {
                                    report.warnings.push(format!(
                                        "mod '{}' conflicts with '{}' version {} (matched {})",
                                        id,
                                        conf_id,
                                        pv,
                                        conf_range.describe()
                                    ));
                                }
                            }
                        }
                    }
                }
                Err(e) => {
                    report.warnings.push(format!(
                        "mod '{}' has invalid conflicts predicate for '{}': {}",
                        id, conf_id, e
                    ));
                }
            }
        }
    }

    let mut final_adj: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut final_in_deg: BTreeMap<String, usize> = BTreeMap::new();
    for id in active.keys() {
        final_adj.insert(id.clone(), BTreeSet::new());
        final_in_deg.insert(id.clone(), 0);
    }

    for (u, vs) in &hard_adj {
        if !active.contains_key(u) {
            continue;
        }
        for v in vs {
            if active.contains_key(v) {
                if final_adj.entry(u.clone()).or_default().insert(v.clone()) {
                    *final_in_deg.entry(v.clone()).or_insert(0) += 1;
                }
            }
        }
    }

    for (id, (_, item)) in &active {
        for after_id in &item.manifest.load_after {
            if let Some(cands) = final_providers.get(after_id) {
                for pid in cands {
                    if pid == id {
                        continue;
                    }
                    if final_adj.get(pid).is_some_and(|s| s.contains(id)) {
                        continue;
                    }
                    if is_reachable(&final_adj, id, pid) {
                        report.warnings.push(format!(
                            "ignoring load_after '{}' on '{}' because it would create a cycle",
                            after_id, id
                        ));
                    } else if final_adj.entry(pid.clone()).or_default().insert(id.clone()) {
                        *final_in_deg.entry(id.clone()).or_insert(0) += 1;
                    }
                }
            }
        }
        for before_id in &item.manifest.load_before {
            if let Some(cands) = final_providers.get(before_id) {
                for pid in cands {
                    if pid == id {
                        continue;
                    }
                    if final_adj.get(id).is_some_and(|s| s.contains(pid)) {
                        continue;
                    }
                    if is_reachable(&final_adj, pid, id) {
                        report.warnings.push(format!(
                            "ignoring load_before '{}' on '{}' because it would create a cycle",
                            before_id, id
                        ));
                    } else if final_adj.entry(id.clone()).or_default().insert(pid.clone()) {
                        *final_in_deg.entry(pid.clone()).or_insert(0) += 1;
                    }
                }
            }
        }
    }

    let mut topo_heap: BinaryHeap<Reverse<String>> = BinaryHeap::new();
    for (id, &deg) in &final_in_deg {
        if deg == 0 {
            topo_heap.push(Reverse(id.clone()));
        }
    }

    let mut ordered_ids: Vec<String> = Vec::with_capacity(active.len());
    while let Some(Reverse(curr)) = topo_heap.pop() {
        ordered_ids.push(curr.clone());
        if let Some(neighbors) = final_adj.get(&curr) {
            for next in neighbors {
                if let Some(d) = final_in_deg.get_mut(next) {
                    *d = d.saturating_sub(1);
                    if *d == 0 {
                        topo_heap.push(Reverse(next.clone()));
                    }
                }
            }
        }
    }

    for id in ordered_ids {
        if let Some((_, item)) = active.remove(&id) {
            report.accepted.push(item);
        }
    }

    report
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn make_manifest(id: &str, version: &str) -> ExtendedDmodManifest {
        ExtendedDmodManifest::parse_json(&format!(
            r#"{{"id":"{}","version":"{}"}}"#,
            id, version
        ))
        .unwrap()
    }

    fn make_mod(manifest: ExtendedDmodManifest) -> DiscoveredMod {
        let label = format!("{}.dmod", manifest.id);
        DiscoveredMod {
            manifest,
            wasm_bytes: vec![0x00, 0x61, 0x73, 0x6d],
            source_label: label,
            is_nested: false,
        }
    }

    fn build_zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let opts = zip::write::SimpleFileOptions::default();
        for (name, data) in entries {
            writer.start_file(*name, opts).unwrap();
            writer.write_all(data).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }

    #[test]
    fn semver_parsing_padding_and_ordering() {
        let v1 = SemVer::parse("1.2").unwrap();
        let v2 = SemVer::parse("1.2.0").unwrap();
        let v3 = SemVer::parse("1.2.0.0+build.42").unwrap();
        assert_eq!(v1, v2);
        assert_eq!(v2, v3);
        assert_eq!(v3.build.as_deref(), Some("build.42"));

        let ordered = [
            "1.0.0-alpha",
            "1.0.0-alpha.1",
            "1.0.0-alpha.beta",
            "1.0.0-beta",
            "1.0.0-beta.2",
            "1.0.0-beta.11",
            "1.0.0-rc.1",
            "1.0.0",
            "1.0.0.1",
            "1.0.1",
            "2.0.0",
        ];
        for pair in ordered.windows(2) {
            let a = SemVer::parse(pair[0]).unwrap();
            let b = SemVer::parse(pair[1]).unwrap();
            assert!(a < b, "expected {} < {}", a, b);
        }
        assert!(SemVer::parse("").is_err());
        assert!(SemVer::parse("1.a.0").is_err());
        assert!(SemVer::parse("1.0.0-").is_err());
        assert!(SemVer::parse("1.0.0+").is_err());
    }

    #[test]
    fn version_predicates_and_dep_range() {
        let v123 = SemVer::parse("1.2.3").unwrap();
        let v129 = SemVer::parse("1.2.9").unwrap();
        let v130 = SemVer::parse("1.3.0").unwrap();
        let v200 = SemVer::parse("2.0.0").unwrap();
        let v200_alpha = SemVer::parse("2.0.0-alpha.1").unwrap();
        let v023 = SemVer::parse("0.2.3").unwrap();
        let v030 = SemVer::parse("0.3.0").unwrap();
        let v003 = SemVer::parse("0.0.3").unwrap();
        let v004 = SemVer::parse("0.0.4").unwrap();

        assert!(VersionPredicate::parse("*").unwrap().matches(&v123));
        assert!(VersionPredicate::parse("=1.2.3").unwrap().matches(&v123));
        assert!(!VersionPredicate::parse("=1.2.3").unwrap().matches(&v129));
        assert!(VersionPredicate::parse(">1.2.3").unwrap().matches(&v129));
        assert!(!VersionPredicate::parse(">1.2.3").unwrap().matches(&v123));
        assert!(VersionPredicate::parse(">=1.2.3").unwrap().matches(&v123));
        assert!(VersionPredicate::parse("<1.3.0").unwrap().matches(&v129));
        assert!(!VersionPredicate::parse("<1.3.0").unwrap().matches(&v130));
        assert!(VersionPredicate::parse("<=1.3.0").unwrap().matches(&v130));

        let tilde = VersionPredicate::parse("~1.2.3").unwrap();
        assert!(tilde.matches(&v123));
        assert!(tilde.matches(&v129));
        assert!(!tilde.matches(&v130));

        let caret = VersionPredicate::parse("^1.2.3").unwrap();
        assert!(caret.matches(&v123));
        assert!(caret.matches(&v130));
        assert!(!caret.matches(&v200));
        assert!(!caret.matches(&v200_alpha));

        let caret_zero_minor = VersionPredicate::parse("^0.2.3").unwrap();
        assert!(caret_zero_minor.matches(&v023));
        assert!(!caret_zero_minor.matches(&v030));

        let caret_zero_patch = VersionPredicate::parse("^0.0.3").unwrap();
        assert!(caret_zero_patch.matches(&v003));
        assert!(!caret_zero_patch.matches(&v004));

        assert!(VersionPredicate::parse("1.2.x").unwrap().matches(&v129));
        assert!(!VersionPredicate::parse("1.2.X").unwrap().matches(&v130));
        assert!(VersionPredicate::parse("1.*").unwrap().matches(&v130));
        assert!(!VersionPredicate::parse("1.*").unwrap().matches(&v200));

        let and_pred = VersionPredicate::parse(">=1.2.0 <1.3.0").unwrap();
        assert!(and_pred.matches(&v123));
        assert!(!and_pred.matches(&v130));

        let or_range: DepRange = serde_json::from_str(r#"["^1.0.0", ">=2.0.0"]"#).unwrap();
        assert!(or_range.matches(&v123).unwrap());
        assert!(or_range.matches(&v200).unwrap());
        assert!(!or_range.matches(&v023).unwrap());

        let single_range: DepRange = serde_json::from_str(r#""~1.2.0""#).unwrap();
        assert!(single_range.matches(&v123).unwrap());
        assert!(!single_range.matches(&v130).unwrap());
    }

    #[test]
    fn manifest_backward_compatibility_and_validation() {
        let legacy = ExtendedDmodManifest::parse_json(r#"{"id":"my_mod"}"#).unwrap();
        assert_eq!(legacy.schema_version, 1);
        assert_eq!(legacy.name, "my_mod");
        assert_eq!(legacy.version, "0.0.0");
        assert_eq!(legacy.entry, "mod.wasm");
        assert_eq!(legacy.environment, "*");

        assert!(is_valid_mod_id("diamond_api"));
        assert!(is_valid_mod_id("mod-2"));
        assert!(!is_valid_mod_id("a"));
        assert!(!is_valid_mod_id("MyMod"));
        assert!(!is_valid_mod_id("1mod"));
        assert!(is_legacy_usable_mod_id("MyMod.Legacy"));
        assert!(!is_legacy_usable_mod_id("../bad"));

        assert!(is_safe_rel_path("META-INF/jars/lib.dmod"));
        assert!(!is_safe_rel_path("../escape.dmod"));
        assert!(!is_safe_rel_path("/abs/path.dmod"));
        assert!(!is_safe_rel_path("dir\\win.dmod"));
        assert!(!is_safe_rel_path("C:drive.dmod"));
        assert!(!is_safe_rel_path(""));
    }

    #[test]
    fn nested_jar_extraction_and_zip_slip_guard() {
        let inner_bytes = build_zip(&[
            (
                "dmod.json",
                br#"{"id":"inner_lib","version":"1.0.0","entry":"mod.wasm"}"#,
            ),
            ("mod.wasm", b"\x00asm\x01\x00\x00\x00"),
        ]);
        let outer_bytes = build_zip(&[
            (
                "diamond.mod.json",
                br#"{"id":"outer_mod","version":"1.0.0","jars":[{"file":"META-INF/jars/inner.dmod"},{"file":"../evil.dmod"}]}"#,
            ),
            ("mod.wasm", b"\x00asm\x01\x00\x00\x00"),
            ("META-INF/jars/inner.dmod", &inner_bytes),
        ]);
        let mut out = Vec::new();
        let mut errors = Vec::new();
        extract_nested_jars_from_zip(&outer_bytes, "outer.dmod", 0, &mut out, &mut errors);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].manifest.id, "inner_lib");
        assert!(out[0].is_nested);
        assert_eq!(errors.len(), 1);
        assert!(errors[0].1.contains("unsafe nested jar path"));
    }

    #[test]
    fn resolve_provides_depends_breaks_and_warnings() {
        let mut lib = make_manifest("core_lib", "1.4.0");
        lib.provides = vec!["shared_api".to_string()];

        let mut app = make_manifest("cool_app", "1.0.0");
        app.depends
            .insert("shared_api".to_string(), DepRange::Single("^1.2.0".to_string()));
        app.recommends
            .insert("nice_extras".to_string(), DepRange::Single("*".to_string()));
        app.conflicts
            .insert("core_lib".to_string(), DepRange::Single(">=1.0.0".to_string()));

        let mut bad_breaker = make_manifest("breaker_mod", "1.0.0");
        bad_breaker
            .breaks
            .insert("shared_api".to_string(), DepRange::Single("<2.0.0".to_string()));

        let mut missing_dep = make_manifest("orphan_mod", "1.0.0");
        missing_dep
            .depends
            .insert("nonexistent".to_string(), DepRange::Single("*".to_string()));

        let report = resolve_mods(
            vec![
                make_mod(app),
                make_mod(lib),
                make_mod(bad_breaker),
                make_mod(missing_dep),
            ],
            LoaderSide::Client,
            &HashSet::new(),
            diamond_dmod_core::CURRENT_API_VERSION_STR,
        );
        let ids: Vec<&str> = report.accepted.iter().map(|m| m.manifest.id.as_str()).collect();
        assert_eq!(ids, vec!["core_lib", "cool_app"]);
        assert!(report.errors.iter().any(|(id, _)| id == "breaker_mod"));
        assert!(report.errors.iter().any(|(id, _)| id == "orphan_mod"));
        assert!(report.warnings.iter().any(|w| w.contains("recommends 'nice_extras'")));
        assert!(report.warnings.iter().any(|w| w.contains("conflicts with 'core_lib'")));
    }

    #[test]
    fn resolve_cycle_detection_reports_exact_ids() {
        let mut a = make_manifest("mod_a", "1.0.0");
        a.depends_on.push("mod_b".to_string());
        let mut b = make_manifest("mod_b", "1.0.0");
        b.depends_on.push("mod_a".to_string());
        let c = make_manifest("mod_c", "1.0.0");

        let report = resolve_mods(
            vec![make_mod(a), make_mod(b), make_mod(c)],
            LoaderSide::Client,
            &HashSet::new(),
            diamond_dmod_core::CURRENT_API_VERSION_STR,
        );
        let ids: Vec<&str> = report.accepted.iter().map(|m| m.manifest.id.as_str()).collect();
        assert_eq!(ids, vec!["mod_c"]);
        assert!(report.errors.iter().any(|(id, msg)| {
            id == "mod_a" && msg.contains("mod_a") && msg.contains("mod_b")
        }));
        assert!(report.errors.iter().any(|(id, msg)| {
            id == "mod_b" && msg.contains("mod_a") && msg.contains("mod_b")
        }));
    }

    #[test]
    fn resolve_side_filtering_dedup_and_ordering() {
        let mut client_only = make_manifest("hud_mod", "1.0.0");
        client_only.environment = "client".to_string();

        let mut server_only = make_manifest("anti_cheat", "1.0.0");
        server_only.environment = "server".to_string();

        let mut dup_old = make_manifest("shared_mod", "1.0.0");
        dup_old.load_after = vec!["base_mod".to_string()];
        let mut dup_new = make_manifest("shared_mod", "2.1.0");
        dup_new.load_after = vec!["base_mod".to_string()];

        let mut first_mod = make_manifest("first_mod", "1.0.0");
        first_mod.load_before = vec!["base_mod".to_string()];

        let base_mod = make_manifest("base_mod", "1.0.0");

        let report = resolve_mods(
            vec![
                make_mod(client_only),
                make_mod(server_only),
                make_mod(dup_old),
                make_mod(dup_new),
                make_mod(first_mod),
                make_mod(base_mod),
            ],
            LoaderSide::Client,
            &HashSet::new(),
            diamond_dmod_core::CURRENT_API_VERSION_STR,
        );
        let ids: Vec<&str> = report.accepted.iter().map(|m| m.manifest.id.as_str()).collect();
        assert_eq!(ids, vec!["first_mod", "base_mod", "hud_mod", "shared_mod"]);
        let shared = report
            .accepted
            .iter()
            .find(|m| m.manifest.id == "shared_mod")
            .unwrap();
        assert_eq!(shared.manifest.version, "2.1.0");
        assert_eq!(report.skipped_side, vec!["anti_cheat".to_string()]);
        assert!(report.warnings.iter().any(|w| w.contains("shadowed older version")));
    }
}
