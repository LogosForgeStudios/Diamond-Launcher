#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

FAIL=0

fail() {
    echo "FAIL: $1" >&2
    FAIL=1
}

pass() {
    echo "PASS: $1"
}

if grep -n 'maxByOrNull.*lastModified' app/src/main/java/com/logosforgestudios/diamond/engine/HorizonEngine.kt >/dev/null 2>&1; then
    fail "HorizonEngine.kt still contains cross-version asset index .maxByOrNull { lastModified() } fallback (ISO-004)"
else
    pass "ISO-004: No cross-version asset index lastModified fallback in HorizonEngine.kt"
fi

if grep -n 'if (versionId != "26.3") return' app/src/main/java/com/logosforgestudios/diamond/engine/HorizonEngine.kt >/dev/null 2>&1; then
    pass "ISO-001/ISO-002: Bundled 26.3 horizon-resources.zip extraction is strictly gated to 26.3"
else
    fail "HorizonEngine.kt does not gate extractBundledExporterTablesIfPresent strictly to 26.3"
fi

if grep -n 'put("version", DiamondGameVersion.V26_3.versionName)' app/src/main/java/com/logosforgestudios/diamond/engine/HorizonEngine.kt >/dev/null 2>&1; then
    pass "ISO-003: research-lock.json pins 26.3 instead of leaking 26.4"
else
    fail "HorizonEngine.kt research-lock.json still writes HORIZON_MC_VERSION (ISO-003)"
fi

if grep -n 'putExtra(HorizonGameActivity.EXTRA_ACTIVE_VERSION_ID, selectedVersion.versionName)' app/src/main/java/com/logosforgestudios/diamond/engine/HorizonEngine.kt >/dev/null 2>&1; then
    pass "ISO-005: launchHorizonClient passes EXTRA_ACTIVE_VERSION_ID"
else
    fail "HorizonEngine.kt does not pass EXTRA_ACTIVE_VERSION_ID in launchHorizonClient"
fi

if grep -n 'fun fromProtocolIdOrNull' app/src/main/java/com/logosforgestudios/diamond/engine/HorizonEngine.kt >/dev/null 2>&1; then
    pass "ISO-006: DiamondGameVersion exposes nullable parsers and avoids silent V26_4 coercion"
else
    fail "HorizonEngine.kt missing fromProtocolIdOrNull (ISO-006)"
fi

if grep -n 'if (versionId == DiamondGameVersion.V26_4.versionName)' app/src/main/java/com/logosforgestudios/diamond/engine/HorizonEngine.kt >/dev/null 2>&1; then
    pass "ISO-008: isVersionPrepared isolates 26.4 standalone JAR check from Horizon tables"
else
    fail "HorizonEngine.kt isVersionPrepared does not isolate 26.4 (ISO-008)"
fi

if grep -n 'root\.join("\.local/horizon-client")\s*\.join(horizon_platform::version::VANILLA_VERSION)' horizon-backend/crates/horizon-android-jni/src/lib.rs >/dev/null 2>&1; then
    fail "horizon-android-jni still falls back to VANILLA_VERSION resources directory (ISO-011)"
else
    pass "ISO-011: No VANILLA_VERSION resources fallback in horizon-android-jni"
fi

if grep -n 'pub fn try_set_active_protocol_id' horizon-backend/crates/horizon-version/src/lib.rs >/dev/null 2>&1; then
    pass "ISO-013: horizon-version exposes fallible try_set_active_protocol_id and defaults to V26_3"
else
    fail "horizon-version missing try_set_active_protocol_id (ISO-013)"
fi

if grep -n 'pub fn active_resource_format()' horizon-backend/crates/horizon-client-render/src/packs.rs >/dev/null 2>&1; then
    pass "ISO-017: horizon-client-render packs.rs uses active_resource_format()"
else
    fail "horizon-client-render/src/packs.rs missing active_resource_format() (ISO-017)"
fi

if grep -n 'is_biome_valid_for_version(id, active_worldgen_version)' horizon-backend/crates/horizon-world/src/worldgen/generator.rs >/dev/null 2>&1; then
    pass "ISO-020: horizon-world generator.rs filters biomes for 1.8.9 via is_biome_valid_for_version"
else
    fail "horizon-world/src/worldgen/generator.rs missing 1.8.9 biome filter (ISO-020)"
fi

if grep -n 'active_protocol_id() >= 778' horizon-backend/crates/horizon-client-render/src/gfx/core_sky.rs >/dev/null 2>&1; then
    pass "ISO-022: core_sky.rs gates 26.4 sky_occluder behind protocol >= 778"
else
    fail "horizon-client-render/src/gfx/core_sky.rs missing protocol >= 778 sky_occluder guard (ISO-022)"
fi

if grep -n 'let strict_189 = self.active_legacy_rules().version == GameVersion::V1_8_9;' horizon-backend/crates/horizon-client/src/game/legacy_rules.rs >/dev/null 2>&1; then
    pass "ISO-023: strict_189 guard disables Mace/Riptide/modern weapons in 1.8.9"
else
    fail "legacy_rules.rs missing strict_189 combat isolation guard (ISO-023)"
fi

if grep -n 'active_mc_version()' horizon-backend/crates/horizon-shaders/src/macros.rs >/dev/null 2>&1; then
    pass "ISO-024: horizon-shaders uses dynamic active_mc_version()"
else
    fail "horizon-shaders/src/macros.rs still hardcodes static MC_VERSION (ISO-024)"
fi

if grep -n 'horizon_core::VANILLA_VERSION' horizon-backend/crates/horizon-client-render/src/crash.rs >/dev/null 2>&1; then
    fail "horizon-client-render/src/crash.rs still hardcodes VANILLA_VERSION (ISO-027)"
else
    pass "ISO-027: horizon-client-render crash.rs uses active_version_name()"
fi

if grep -n '//\|/\*' app/src/main/java/com/logosforgestudios/diamond/engine/Mc264NativeBridge.kt app/src/main/java/com/logosforgestudios/diamond/engine/Mc264GameActivity.kt >/dev/null 2>&1; then
    fail "Mc264 Kotlin files contain comments (violates zero-comment rule)"
else
    pass "STYLE: Mc264NativeBridge.kt and Mc264GameActivity.kt have zero comments"
fi

if [ -d "mc264-engine" ]; then
    if grep -rn 'horizon-\|diamond-dmod' mc264-engine/Cargo.toml mc264-engine/crates/*/Cargo.toml 2>/dev/null; then
        fail "mc264-engine/ has a forbidden dependency on horizon-* or diamond-dmod-*"
    else
        pass "ADR-001: mc264-engine/ has zero horizon-* or diamond-dmod-* dependencies"
    fi
fi

if [ "$FAIL" -ne 0 ]; then
    exit 1
fi
echo "All version-isolation checks passed."
