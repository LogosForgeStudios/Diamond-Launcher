//! The world seed and version-aware worldgen profile for native server mods
//! (docs/native-mods.md, "Server hooks for plugin ports: world generation"):
//! a generator's preview draws the same terrain and height bounds the chunks
//! will get for the active Minecraft version.
use super::Game;
use horizon_world::version_worldgen::VersionWorldgenProfile;

// Native mods use these; nothing in Horizon does.
#[allow(dead_code)]
impl Game<'_> {
    /// The world's seed, as `/seed` prints it (`WorldOptions.seed`, Bukkit's
    /// `World.getSeed`): every level of the world generates from it, and
    /// `native_chunk_generate` gets the same value. None off a server: a
    /// client only knows a hash of its server's seed. API @API:world_seed@.
    pub(super) fn native_world_seed(&self) -> Option<i64> {
        let seed = self.native_authoritative().then_some(self.level.seed);
        if seed.is_some() {
            let version = horizon_version::active_game_version();
            let profile = VersionWorldgenProfile::for_version(version);
            log::trace!(
                "Horizon: native world seed query (version {}, height {}..{}, deep_freeze={})",
                version,
                profile.min_y,
                profile.max_y,
                profile.generate_ice_caves_26_4,
            );
        }
        seed
    }

    /// Authentic worldgen height limits and feature gates for the active
    /// Minecraft version (`0..256` on `1.8.9`–`1.16.5`, `-64..320` on
    /// `1.20.1+`, with Deep Freeze enabled on `26.4`).
    pub(super) fn native_worldgen_profile(&self) -> VersionWorldgenProfile {
        VersionWorldgenProfile::for_version(horizon_version::active_game_version())
    }

    /// Active Overworld `(min_y, max_y)` height bounds for native worldgen
    /// hooks and previews.
    pub(super) fn native_world_height_bounds(&self) -> (i32, i32) {
        let profile = self.native_worldgen_profile();
        (profile.min_y, profile.max_y)
    }

    /// Active Minecraft version stamp for newly created world metadata.
    pub(super) fn native_world_version_name(&self) -> &'static str {
        horizon_version::active_game_version().version_name()
    }

    /// Whether the `26.4` Deep Freeze worldgen feature set is active.
    pub(super) fn native_world_deep_freeze_enabled(&self) -> bool {
        self.native_worldgen_profile().generate_ice_caves_26_4
    }
}
