use crate::abi::{DMOD_CORE_VERSION, TARGET_HORIZON_VERSION, TARGET_MC_VERSION};
use crate::errors::{DiagnosticItem, DmodError};
use crate::manifest::{extract_nested_dmod_bytes, DmodManifest};
use crate::semver::{SemVer, VersionPredicate};
use crate::verifier::{verify_dmod_bytes, verify_dmod_file, VerificationReport, VerificationStatus};
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveredMod {
    pub file_name: String,
    pub path: String,
    pub enabled: bool,
    pub report: VerificationReport,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResolutionResult {
    pub load_order: Vec<String>,
    pub diagnostics: Vec<DiagnosticItem>,
    pub mods: Vec<DiscoveredMod>,
    pub ok: bool,
}

pub fn builtin_virtual_versions() -> BTreeMap<String, SemVer> {
    let mut map = BTreeMap::new();
    if let Ok(v) = SemVer::parse(TARGET_MC_VERSION) {
        map.insert("minecraft".to_string(), v);
    }
    if let Ok(v) = SemVer::parse(TARGET_HORIZON_VERSION) {
        map.insert("horizon".to_string(), v);
    }
    if let Ok(v) = SemVer::parse(DMOD_CORE_VERSION) {
        for virtual_id in [
            "dmod-loader",
            "diamond-api",
            "diamondloader",
            "diamondapi",
            "fabricloader",
            "fabric-api",
            "fabric",
        ] {
            map.insert(virtual_id.to_string(), v.clone());
        }
    }
    map
}

pub fn discover_mods_dir(mods_dir: &Path) -> Result<Vec<DiscoveredMod>, DmodError> {
    if !mods_dir.exists() {
        return Ok(Vec::new());
    }
    let mut entries: Vec<PathBuf> = std::fs::read_dir(mods_dir)?
        .filter_map(|e| e.ok().map(|x| x.path()))
        .filter(|p| p.is_file())
        .filter(|p| {
            let name = p
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            name.ends_with(".dmod") || name.ends_with(".dmod.disabled")
        })
        .collect();
    entries.sort();

    let mut discovered = Vec::with_capacity(entries.len());
    for path in entries {
        let file_name = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();
        let enabled = !file_name.to_ascii_lowercase().ends_with(".disabled");
        let report = verify_dmod_file(&path);
        let has_jars = enabled
            && report
                .manifest
                .as_ref()
                .is_some_and(|m| !m.jars.is_empty());
        let parent_path_str = path.to_string_lossy().to_string();
        discovered.push(DiscoveredMod {
            file_name: file_name.clone(),
            path: parent_path_str.clone(),
            enabled,
            report,
        });
        if has_jars {
            match std::fs::read(&path).map_err(DmodError::from).and_then(|bytes| extract_nested_dmod_bytes(&bytes, 0)) {
                Ok(nested_list) => {
                    for (rel, nested_bytes) in nested_list {
                        let nested_report = verify_dmod_bytes(&nested_bytes);
                        discovered.push(DiscoveredMod {
                            file_name: format!("{file_name}!{rel}"),
                            path: format!("{parent_path_str}!{rel}"),
                            enabled: true,
                            report: nested_report,
                        });
                    }
                }
                Err(err) => {
                    if let Some(parent_entry) = discovered.last_mut() {
                        parent_entry.report.errors.push(format!("nested jar extraction failed: {err}"));
                        parent_entry.report.status = VerificationStatus::Error;
                    }
                }
            }
        }
    }
    Ok(discovered)
}

pub fn resolve_manifests(manifests: &[DmodManifest]) -> Result<Vec<String>, Vec<DiagnosticItem>> {
    let mut diagnostics = Vec::new();
    let virtuals = builtin_virtual_versions();

    let mut by_id: BTreeMap<String, (&DmodManifest, SemVer)> = BTreeMap::new();
    let mut provides_map: BTreeMap<String, (String, SemVer)> = BTreeMap::new();

    for m in manifests {
        let ver = match SemVer::parse(&m.version) {
            Ok(v) => v,
            Err(e) => {
                diagnostics.push(
                    DiagnosticItem::error("INVALID_SEMVER", e.to_string()).with_mod_id(&m.id),
                );
                continue;
            }
        };
        if by_id.contains_key(&m.id) {
            diagnostics.push(
                DiagnosticItem::error(
                    "DUPLICATE_MOD_ID",
                    format!("duplicate mod id '{}'", m.id),
                )
                .with_mod_id(&m.id),
            );
            continue;
        }
        for alias in &m.provides {
            provides_map.insert(alias.clone(), (m.id.clone(), ver.clone()));
        }
        by_id.insert(m.id.clone(), (m, ver));
    }

    let mut indegree: BTreeMap<String, usize> = BTreeMap::new();
    let mut adj: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for id in by_id.keys() {
        indegree.insert(id.clone(), 0);
        adj.insert(id.clone(), BTreeSet::new());
    }

    let lookup_ver = |target: &str| -> Option<(Option<String>, SemVer)> {
        if let Some((_, v)) = by_id.get(target) {
            return Some((Some(target.to_string()), v.clone()));
        }
        if let Some((owner, v)) = provides_map.get(target) {
            return Some((Some(owner.clone()), v.clone()));
        }
        if let Some(v) = virtuals.get(target) {
            return Some((None, v.clone()));
        }
        None
    };

    for (id, (m, _)) in &by_id {
        for (dep_id, pred_str) in &m.depends {
            let pred = match VersionPredicate::parse(pred_str) {
                Ok(p) => p,
                Err(e) => {
                    diagnostics.push(
                        DiagnosticItem::error("INVALID_PREDICATE", e.to_string()).with_mod_id(id),
                    );
                    continue;
                }
            };
            match lookup_ver(dep_id) {
                None => {
                    diagnostics.push(
                        DiagnosticItem::error(
                            "MISSING_DEPENDENCY",
                            format!("mod '{id}' requires '{dep_id}' ({pred_str}), which is not installed"),
                        )
                        .with_mod_id(id),
                    );
                }
                Some((owner_opt, found_ver)) => {
                    if !pred.matches(&found_ver) {
                        diagnostics.push(
                            DiagnosticItem::error(
                                "VERSION_MISMATCH",
                                format!(
                                    "mod '{id}' requires '{dep_id}' ({pred_str}), found {found_ver}"
                                ),
                            )
                            .with_mod_id(id),
                        );
                    } else if let Some(owner) = owner_opt {
                        if owner != *id && adj.get_mut(&owner).is_some_and(|s| s.insert(id.clone()))
                        {
                            *indegree.entry(id.clone()).or_insert(0) += 1;
                        }
                    }
                }
            }
        }

        for (other_id, pred_str) in &m.breaks {
            let pred = match VersionPredicate::parse(pred_str) {
                Ok(p) => p,
                Err(err) => {
                    diagnostics.push(
                        DiagnosticItem::error(
                            "INVALID_PREDICATE",
                            format!("mod '{id}' has invalid breaks predicate for '{other_id}': '{pred_str}' ({err})"),
                        )
                        .with_mod_id(id),
                    );
                    continue;
                }
            };
            if let Some((_, found_ver)) = lookup_ver(other_id) {
                if pred.matches(&found_ver) {
                    diagnostics.push(
                        DiagnosticItem::error(
                            "MOD_BREAKS",
                            format!(
                                "mod '{id}' breaks '{other_id}' ({found_ver} matches {pred_str})"
                            ),
                        )
                        .with_mod_id(id),
                    );
                }
            }
        }

        for (other_id, pred_str) in &m.conflicts {
            let pred = match VersionPredicate::parse(pred_str) {
                Ok(p) => p,
                Err(err) => {
                    diagnostics.push(
                        DiagnosticItem::error(
                            "INVALID_PREDICATE",
                            format!("mod '{id}' has invalid conflicts predicate for '{other_id}': '{pred_str}' ({err})"),
                        )
                        .with_mod_id(id),
                    );
                    continue;
                }
            };
            if let Some((_, found_ver)) = lookup_ver(other_id) {
                if pred.matches(&found_ver) {
                    diagnostics.push(
                        DiagnosticItem::error(
                            "MOD_CONFLICT",
                            format!(
                                "mod '{id}' conflicts with '{other_id}' ({found_ver} matches {pred_str})"
                            ),
                        )
                        .with_mod_id(id),
                    );
                }
            }
        }

        for (rec_id, pred_str) in &m.recommends {
            match lookup_ver(rec_id) {
                None => {
                    diagnostics.push(
                        DiagnosticItem::warning(
                            "MISSING_RECOMMENDED",
                            format!("mod '{id}' recommends '{rec_id}' ({pred_str})"),
                        )
                        .with_mod_id(id),
                    );
                }
                Some((_, found_ver)) => {
                    if let Ok(pred) = VersionPredicate::parse(pred_str) {
                        if !pred.matches(&found_ver) {
                            diagnostics.push(
                                DiagnosticItem::warning(
                                    "RECOMMENDED_VERSION_MISMATCH",
                                    format!(
                                        "mod '{id}' recommends '{rec_id}' ({pred_str}), found {found_ver}"
                                    ),
                                )
                                .with_mod_id(id),
                            );
                        }
                    }
                }
            }
        }
    }

    let mut heap: BinaryHeap<Reverse<String>> = BinaryHeap::new();
    for (id, &deg) in &indegree {
        if deg == 0 {
            heap.push(Reverse(id.clone()));
        }
    }

    let mut order = Vec::with_capacity(by_id.len());
    while let Some(Reverse(curr)) = heap.pop() {
        order.push(curr.clone());
        if let Some(neighbors) = adj.get(&curr) {
            for next in neighbors {
                if let Some(deg) = indegree.get_mut(next) {
                    *deg -= 1;
                    if *deg == 0 {
                        heap.push(Reverse(next.clone()));
                    }
                }
            }
        }
    }

    if order.len() != by_id.len() {
        let stuck: Vec<String> = indegree
            .iter()
            .filter(|&(_, &deg)| deg > 0)
            .map(|(k, _)| k.clone())
            .collect();
        diagnostics.push(DiagnosticItem::error(
            "CYCLIC_DEPENDENCY",
            format!("cyclic dependency involving: {}", stuck.join(", ")),
        ));
    }

    let has_errors = diagnostics
        .iter()
        .any(|d| d.severity == crate::errors::DiagnosticSeverity::Error);
    if has_errors {
        Err(diagnostics)
    } else {
        Ok(order)
    }
}

pub fn scan_and_resolve_mods_dir(mods_dir: &Path) -> Result<ResolutionResult, DmodError> {
    let mods = discover_mods_dir(mods_dir)?;
    let mut diagnostics = Vec::new();
    let mut active_manifests = Vec::new();

    for m in &mods {
        if !m.enabled {
            continue;
        }
        if m.report.status == VerificationStatus::Error {
            for err in &m.report.errors {
                diagnostics.push(
                    DiagnosticItem::error("VERIFICATION_FAILED", err.clone())
                        .with_mod_id(if m.report.mod_id.is_empty() {
                            m.file_name.clone()
                        } else {
                            m.report.mod_id.clone()
                        }),
                );
            }
            continue;
        }
        if let Some(manifest) = &m.report.manifest {
            active_manifests.push(manifest.clone());
        }
    }

    let (load_order, ok) = match resolve_manifests(&active_manifests) {
        Ok(order) => (order, diagnostics.is_empty()),
        Err(res_diags) => {
            diagnostics.extend(res_diags);
            (Vec::new(), false)
        }
    };

    Ok(ResolutionResult {
        load_order,
        diagnostics,
        mods,
        ok,
    })
}
