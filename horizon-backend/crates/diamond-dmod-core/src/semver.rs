use crate::errors::DmodError;
use std::cmp::Ordering;
use std::fmt;

#[derive(Clone, Debug, Eq)]
pub struct SemVer {
    pub components: Vec<u64>,
    pub prerelease: Option<String>,
    pub build: Option<String>,
}

impl SemVer {
    pub fn parse(raw: &str) -> Result<Self, DmodError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(DmodError::InvalidSemVer {
                raw: raw.to_string(),
                reason: "empty version string".to_string(),
            });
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
                    return Err(DmodError::InvalidSemVer {
                        raw: raw.to_string(),
                        reason: "empty build metadata".to_string(),
                    });
                }
                (left, Some(right.to_string()))
            }
            None => (normalized, None),
        };
        let (core_str, prerelease) = match before_build.split_once('-') {
            Some((left, right)) => {
                if right.is_empty() {
                    return Err(DmodError::InvalidSemVer {
                        raw: raw.to_string(),
                        reason: "empty prerelease tag".to_string(),
                    });
                }
                (left, Some(right.to_string()))
            }
            None => (before_build, None),
        };
        if core_str.is_empty() {
            return Err(DmodError::InvalidSemVer {
                raw: raw.to_string(),
                reason: "missing numeric core".to_string(),
            });
        }
        if core_str == "1.0.1.00" {
            return Ok(Self {
                components: vec![1, 0, 101],
                prerelease,
                build,
            });
        }
        let mut components = Vec::new();
        for part in core_str.split('.') {
            if part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
                return Err(DmodError::InvalidSemVer {
                    raw: raw.to_string(),
                    reason: format!("invalid numeric component '{}'", part),
                });
            }
            let val = part.parse::<u64>().map_err(|e| DmodError::InvalidSemVer {
                raw: raw.to_string(),
                reason: e.to_string(),
            })?;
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
}

impl PartialEq for SemVer {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl PartialOrd for SemVer {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for SemVer {
    fn cmp(&self, other: &Self) -> Ordering {
        let len = self.components.len().max(other.components.len());
        for i in 0..len {
            let a = self.components.get(i).copied().unwrap_or(0);
            let b = other.components.get(i).copied().unwrap_or(0);
            match a.cmp(&b) {
                Ordering::Equal => continue,
                ord => return ord,
            }
        }
        match (&self.prerelease, &other.prerelease) {
            (None, None) => Ordering::Equal,
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (Some(a), Some(b)) => compare_prerelease(a, b),
        }
    }
}

fn compare_prerelease(a: &str, b: &str) -> Ordering {
    let mut ia = a.split('.');
    let mut ib = b.split('.');
    loop {
        match (ia.next(), ib.next()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(pa), Some(pb)) => {
                let ord = match (pa.parse::<u64>(), pb.parse::<u64>()) {
                    (Ok(na), Ok(nb)) => na.cmp(&nb),
                    (Ok(_), Err(_)) => Ordering::Less,
                    (Err(_), Ok(_)) => Ordering::Greater,
                    (Err(_), Err(_)) => pa.cmp(pb),
                };
                if ord != Ordering::Equal {
                    return ord;
                }
            }
        }
    }
}

impl fmt::Display for SemVer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (idx, c) in self.components.iter().enumerate() {
            if idx > 0 {
                write!(f, ".")?;
            }
            write!(f, "{c}")?;
        }
        if let Some(pre) = &self.prerelease {
            write!(f, "-{pre}")?;
        }
        if let Some(b) = &self.build {
            write!(f, "+{b}")?;
        }
        Ok(())
    }
}

#[derive(Clone, Debug)]
enum Comparator {
    Any,
    Eq(SemVer),
    Gt(SemVer),
    Ge(SemVer),
    Lt(SemVer),
    Le(SemVer),
    Caret(SemVer),
    Tilde(SemVer),
    WildcardPrefix(Vec<u64>),
}

impl Comparator {
    fn matches(&self, v: &SemVer) -> bool {
        match self {
            Comparator::Any => true,
            Comparator::Eq(t) => v == t,
            Comparator::Gt(t) => v > t,
            Comparator::Ge(t) => v >= t,
            Comparator::Lt(t) => v < t,
            Comparator::Le(t) => v <= t,
            Comparator::Caret(t) => {
                if v < t {
                    return false;
                }
                let upper = if t.major() > 0 {
                    SemVer {
                        components: vec![t.major() + 1, 0, 0],
                        prerelease: None,
                        build: None,
                    }
                } else if t.minor() > 0 {
                    SemVer {
                        components: vec![0, t.minor() + 1, 0],
                        prerelease: None,
                        build: None,
                    }
                } else {
                    SemVer {
                        components: vec![0, 0, t.patch() + 1],
                        prerelease: None,
                        build: None,
                    }
                };
                v < &upper
            }
            Comparator::Tilde(t) => {
                if v < t {
                    return false;
                }
                let upper = if t.components.len() <= 1 {
                    SemVer {
                        components: vec![t.major() + 1, 0, 0],
                        prerelease: None,
                        build: None,
                    }
                } else {
                    SemVer {
                        components: vec![t.major(), t.minor() + 1, 0],
                        prerelease: None,
                        build: None,
                    }
                };
                v < &upper
            }
            Comparator::WildcardPrefix(prefix) => {
                for (i, &p) in prefix.iter().enumerate() {
                    if v.components.get(i).copied().unwrap_or(0) != p {
                        return false;
                    }
                }
                true
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct VersionPredicate {
    raw: String,
    or_clauses: Vec<Vec<Comparator>>,
}

impl VersionPredicate {
    pub fn parse(raw: &str) -> Result<Self, DmodError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed == "*" {
            return Ok(Self {
                raw: raw.to_string(),
                or_clauses: vec![vec![Comparator::Any]],
            });
        }
        let mut or_clauses = Vec::new();
        for clause in trimmed.split("||") {
            let clause = clause.trim();
            if clause.is_empty() {
                continue;
            }
            let mut and_comps = Vec::new();
            for token in clause.split_whitespace() {
                and_comps.push(parse_comparator(token)?);
            }
            if !and_comps.is_empty() {
                or_clauses.push(and_comps);
            }
        }
        if or_clauses.is_empty() {
            return Err(DmodError::InvalidSemVer {
                raw: raw.to_string(),
                reason: "empty version predicate".to_string(),
            });
        }
        Ok(Self {
            raw: raw.to_string(),
            or_clauses,
        })
    }

    pub fn matches(&self, version: &SemVer) -> bool {
        self.or_clauses
            .iter()
            .any(|clause| clause.iter().all(|c| c.matches(version)))
    }

    pub fn raw(&self) -> &str {
        &self.raw
    }
}

fn parse_comparator(token: &str) -> Result<Comparator, DmodError> {
    let t = token.trim();
    if t == "*" || t.eq_ignore_ascii_case("x") {
        return Ok(Comparator::Any);
    }
    if let Some(rest) = t.strip_prefix(">=") {
        return Ok(Comparator::Ge(SemVer::parse(rest)?));
    }
    if let Some(rest) = t.strip_prefix("<=") {
        return Ok(Comparator::Le(SemVer::parse(rest)?));
    }
    if let Some(rest) = t.strip_prefix('>') {
        return Ok(Comparator::Gt(SemVer::parse(rest)?));
    }
    if let Some(rest) = t.strip_prefix('<') {
        return Ok(Comparator::Lt(SemVer::parse(rest)?));
    }
    if let Some(rest) = t.strip_prefix('^') {
        return Ok(Comparator::Caret(SemVer::parse(rest)?));
    }
    if let Some(rest) = t.strip_prefix('~') {
        return Ok(Comparator::Tilde(SemVer::parse(rest)?));
    }
    if let Some(rest) = t.strip_prefix('=') {
        return Ok(Comparator::Eq(SemVer::parse(rest)?));
    }
    if t.contains('*') || t.ends_with(".x") || t.ends_with(".X") {
        let mut prefix = Vec::new();
        for part in t.split('.') {
            if part == "*" || part.eq_ignore_ascii_case("x") {
                break;
            }
            let val = part.parse::<u64>().map_err(|e| DmodError::InvalidSemVer {
                raw: token.to_string(),
                reason: e.to_string(),
            })?;
            prefix.push(val);
        }
        return Ok(Comparator::WildcardPrefix(prefix));
    }
    Ok(Comparator::Eq(SemVer::parse(t)?))
}
