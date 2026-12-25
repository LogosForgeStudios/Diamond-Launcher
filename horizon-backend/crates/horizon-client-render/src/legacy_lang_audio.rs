//! Legacy Minecraft (`1.8.9` / `1.12.2`) language files, pre-1.13 sound event
//! aliasing, and per-version title panorama face discovery.
//!
//! Verified against vanilla JAR layouts:
//! - `1.8.9`: `assets/minecraft/lang/en_US.lang`, `panorama_0..5.png`
//! - `1.12.2`: `assets/minecraft/lang/en_us.lang`, `panorama_0..5.png`
//! - `1.16.5`–`26.4`: `assets/minecraft/lang/en_us.json`, `panorama_0..5.png` (+ `panorama_overlay.png`)

use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};

/// Relative path to the modern JSON US-English translation table (`1.13+`).
const MODERN_LANG_JSON: &str = "assets/minecraft/lang/en_us.json";
/// Relative path to the `1.11`–`1.12.2` lowercase `.lang` translation table.
const LEGACY_LANG_LOWER: &str = "assets/minecraft/lang/en_us.lang";
/// Relative path to the `1.8.9` mixed-case `.lang` translation table.
const LEGACY_LANG_UPPER: &str = "assets/minecraft/lang/en_US.lang";
/// Relative directory holding the six title-screen panorama cubemap faces.
const PANORAMA_DIR: &str = "assets/minecraft/textures/gui/title/background";
/// Number of faces in a Minecraft title panorama cubemap (`panorama_0..5.png`).
const PANORAMA_FACE_COUNT: usize = 6;

/// Parses a legacy Java `.lang` (`en_US.lang` / `en_us.lang`) file into a
/// translation map.
///
/// Blank lines and `#` comment lines are ignored. Every `key=value` entry is
/// stored under its original key, and pre-Flattening block, item, and entity
/// keys also emit their modern Flattening equivalents:
/// - `tile.<name>.name` -> `block.minecraft.<name>`
/// - `item.<name>.name` -> `item.minecraft.<name>`
/// - `entity.<name>.name` -> `entity.minecraft.<name>`
///
/// When `<name>` uses legacy camelCase or PascalCase (e.g., `entity.Zombie.name`
/// or `item.ironPickaxe.name`), an additional lowercase `snake_case` modern key
/// is also inserted if not already present.
pub fn parse_legacy_lang_file(content: &str) -> HashMap<String, String> {
    let mut translations = HashMap::new();
    let mut legacy_aliases: Vec<(String, String)> = Vec::new();

    for (line_idx, raw_line) in content.lines().enumerate() {
        let line = if line_idx == 0 {
            raw_line.strip_prefix('\u{feff}').unwrap_or(raw_line)
        } else {
            raw_line
        };

        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }

        let Some((raw_key, raw_value)) = line.split_once('=') else {
            continue;
        };

        let key = raw_key.trim();
        if key.is_empty() {
            continue;
        }

        let value = raw_value.to_string();
        translations.insert(key.to_string(), value.clone());

        if let Some(modern_prefix) = modern_flattening_prefix(key)
            && let Some(name) = extract_legacy_name(key)
        {
            let direct_modern = format!("{modern_prefix}{name}");
            legacy_aliases.push((direct_modern, value.clone()));

            if name.bytes().any(|b| b.is_ascii_uppercase()) {
                let snake = camel_to_snake(name);
                let snake_modern = format!("{modern_prefix}{snake}");
                legacy_aliases.push((snake_modern, value));
            }
        }
    }

    for (modern_key, value) in legacy_aliases {
        translations.entry(modern_key).or_insert(value);
    }

    translations
}

/// Loads US-English translations from `resources_root`, preferring modern
/// `assets/minecraft/lang/en_us.json` and falling back to legacy
/// `assets/minecraft/lang/en_us.lang` (`1.12.2`) and
/// `assets/minecraft/lang/en_US.lang` (`1.8.9`).
///
/// Returns an empty map if no readable translation file is found.
pub fn load_lang_with_legacy_fallback(resources_root: &Path) -> HashMap<String, String> {
    let json_path = resources_root.join(MODERN_LANG_JSON);
    if json_path.is_file()
        && let Ok(raw) = fs::read_to_string(&json_path)
        && let Some(parsed) = parse_modern_lang_json(&raw)
    {
        return parsed;
    }

    for legacy_rel in [LEGACY_LANG_LOWER, LEGACY_LANG_UPPER] {
        let legacy_path = resources_root.join(legacy_rel);
        if legacy_path.is_file()
            && let Ok(bytes) = fs::read(&legacy_path)
        {
            let text = String::from_utf8_lossy(&bytes);
            return parse_legacy_lang_file(&text);
        }
    }

    HashMap::new()
}

/// Maps a modern (`1.9+` / `1.13+`) Minecraft sound event identifier to its
/// `1.8.9` `sounds.json` event name so legacy versions can play audio directly
/// from their own asset index.
///
/// Accepts identifiers both with and without a `minecraft:` namespace prefix
/// (e.g., `"block.stone.break"` and `"minecraft:block.stone.break"`).
pub fn map_legacy_sound_event(modern_event: &str) -> Option<&'static str> {
    let event = modern_event
        .strip_prefix("minecraft:")
        .unwrap_or(modern_event);

    match event {
        // Block breaking & placement
        "block.stone.break"
        | "block.stone.place"
        | "block.metal.break"
        | "block.metal.place"
        | "block.anvil.place" => Some("dig.stone"),
        "block.grass.break" | "block.grass.place" => Some("dig.grass"),
        "block.gravel.break"
        | "block.gravel.place"
        | "block.dirt.break"
        | "block.dirt.place" => Some("dig.gravel"),
        "block.sand.break" | "block.sand.place" => Some("dig.sand"),
        "block.snow.break" | "block.snow.place" => Some("dig.snow"),
        "block.wood.break" | "block.wood.place" => Some("dig.wood"),
        "block.wool.break" | "block.wool.place" => Some("dig.cloth"),
        "block.glass.break" => Some("dig.glass"),

        // Block footsteps, hits, and falls
        "block.stone.step"
        | "block.stone.hit"
        | "block.stone.fall"
        | "block.metal.step"
        | "block.metal.hit"
        | "block.metal.fall"
        | "block.glass.place"
        | "block.glass.step"
        | "block.glass.hit"
        | "block.glass.fall" => Some("step.stone"),
        "block.grass.step" | "block.grass.hit" | "block.grass.fall" => Some("step.grass"),
        "block.gravel.step"
        | "block.gravel.hit"
        | "block.gravel.fall"
        | "block.dirt.step"
        | "block.dirt.hit"
        | "block.dirt.fall" => Some("step.gravel"),
        "block.sand.step" | "block.sand.hit" | "block.sand.fall" => Some("step.sand"),
        "block.snow.step" | "block.snow.hit" | "block.snow.fall" => Some("step.snow"),
        "block.wood.step" | "block.wood.hit" | "block.wood.fall" => Some("step.wood"),
        "block.wool.step" | "block.wool.hit" | "block.wool.fall" => Some("step.cloth"),
        "block.ladder.step" => Some("step.ladder"),

        // UI & interactive blocks
        "ui.button.click"
        | "block.lever.click"
        | "block.stone_button.click_on"
        | "block.stone_button.click_off"
        | "block.wooden_button.click_on"
        | "block.wooden_button.click_off"
        | "block.comparator.click"
        | "block.dispenser.fail"
        | "block.dispenser.dispense" => Some("random.click"),
        "block.chest.open" => Some("random.chestopen"),
        "block.chest.close" => Some("random.chestclosed"),
        "block.wooden_door.open"
        | "block.iron_door.open"
        | "block.wooden_trapdoor.open"
        | "block.iron_trapdoor.open"
        | "block.fence_gate.open" => Some("random.door_open"),
        "block.wooden_door.close"
        | "block.iron_door.close"
        | "block.wooden_trapdoor.close"
        | "block.iron_trapdoor.close"
        | "block.fence_gate.close" => Some("random.door_close"),
        "block.anvil.land" => Some("random.anvil_land"),
        "block.anvil.use" => Some("random.anvil_use"),
        "block.anvil.destroy" | "block.anvil.break" => Some("random.anvil_break"),
        "block.piston.extend" => Some("tile.piston.out"),
        "block.piston.contract" => Some("tile.piston.in"),
        "block.fire.ambient" => Some("fire.fire"),
        "block.fire.extinguish" | "block.lava.extinguish" => Some("random.fizz"),
        "block.lava.ambient" => Some("liquid.lava"),
        "block.lava.pop" => Some("liquid.lavapop"),
        "block.water.ambient" => Some("liquid.water"),
        "block.portal.ambient" => Some("portal.portal"),
        "block.portal.travel" => Some("portal.travel"),
        "block.portal.trigger" => Some("portal.trigger"),

        // Note blocks
        "block.note_block.harp" => Some("note.harp"),
        "block.note_block.bass" => Some("note.bass"),
        "block.note_block.basedrum" => Some("note.bd"),
        "block.note_block.snare" => Some("note.snare"),
        "block.note_block.hat" => Some("note.hat"),
        "block.note_block.pling" => Some("note.pling"),

        // Player & generic entity events
        "entity.player.hurt"
        | "entity.player.hurt_on_fire"
        | "entity.player.hurt_drown" => Some("game.player.hurt"),
        "entity.player.death" => Some("game.player.die"),
        "entity.player.big_fall" => Some("game.player.hurt.fall.big"),
        "entity.player.small_fall" => Some("game.player.hurt.fall.small"),
        "entity.player.swim" => Some("game.player.swim"),
        "entity.player.splash" | "entity.player.splash.high_speed" => {
            Some("game.player.swim.splash")
        }
        "entity.player.burp" => Some("random.burp"),
        "entity.player.levelup" => Some("random.levelup"),
        "entity.generic.eat" => Some("random.eat"),
        "entity.generic.drink" => Some("random.drink"),
        "entity.generic.explode" => Some("random.explode"),
        "entity.generic.swim" => Some("game.neutral.swim"),
        "entity.generic.splash" => Some("game.neutral.swim.splash"),
        "entity.item.pickup" => Some("random.pop"),
        "entity.item.break" => Some("random.break"),
        "entity.experience_orb.pickup" => Some("random.orb"),
        "entity.arrow.shoot"
        | "entity.skeleton.shoot"
        | "entity.snowball.throw"
        | "entity.egg.throw"
        | "entity.ender_pearl.throw"
        | "entity.splash_potion.throw" => Some("random.bow"),
        "entity.arrow.hit" | "entity.arrow.hit_player" => Some("random.bowhit"),
        "entity.tnt.primed" | "entity.creeper.primed" => Some("creeper.primed"),
        "item.flintandsteel.use" => Some("fire.ignite"),

        // Fireworks
        "entity.firework_rocket.launch" => Some("fireworks.launch"),
        "entity.firework_rocket.blast" => Some("fireworks.blast"),
        "entity.firework_rocket.large_blast" => Some("fireworks.largeBlast"),
        "entity.firework_rocket.twinkle" => Some("fireworks.twinkle"),

        // Hostile & passive mobs
        "entity.zombie.ambient" => Some("mob.zombie.say"),
        "entity.zombie.hurt" => Some("mob.zombie.hurt"),
        "entity.zombie.death" => Some("mob.zombie.death"),
        "entity.zombie.step" => Some("mob.zombie.step"),
        "entity.zombie.attack_wooden_door" => Some("mob.zombie.wood"),
        "entity.zombie.break_wooden_door" => Some("mob.zombie.woodbreak"),
        "entity.skeleton.ambient" => Some("mob.skeleton.say"),
        "entity.skeleton.hurt" => Some("mob.skeleton.hurt"),
        "entity.skeleton.death" => Some("mob.skeleton.death"),
        "entity.skeleton.step" => Some("mob.skeleton.step"),
        "entity.creeper.hurt" => Some("mob.creeper.say"),
        "entity.creeper.death" => Some("mob.creeper.death"),
        "entity.spider.ambient" | "entity.spider.hurt" => Some("mob.spider.say"),
        "entity.spider.death" => Some("mob.spider.death"),
        "entity.spider.step" => Some("mob.spider.step"),
        "entity.enderman.ambient" => Some("mob.endermen.idle"),
        "entity.enderman.hurt" => Some("mob.endermen.hit"),
        "entity.enderman.death" => Some("mob.endermen.death"),
        "entity.enderman.scream" => Some("mob.endermen.scream"),
        "entity.enderman.stare" => Some("mob.endermen.stare"),
        "entity.enderman.teleport" => Some("mob.endermen.portal"),
        "entity.cow.ambient" => Some("mob.cow.say"),
        "entity.cow.hurt" | "entity.cow.death" => Some("mob.cow.hurt"),
        "entity.cow.step" => Some("mob.cow.step"),
        "entity.pig.ambient" | "entity.pig.hurt" => Some("mob.pig.say"),
        "entity.pig.death" => Some("mob.pig.death"),
        "entity.pig.step" => Some("mob.pig.step"),
        "entity.sheep.ambient" | "entity.sheep.hurt" | "entity.sheep.death" => {
            Some("mob.sheep.say")
        }
        "entity.sheep.shear" => Some("mob.sheep.shear"),
        "entity.sheep.step" => Some("mob.sheep.step"),
        "entity.chicken.ambient" => Some("mob.chicken.say"),
        "entity.chicken.hurt" | "entity.chicken.death" => Some("mob.chicken.hurt"),
        "entity.chicken.egg" => Some("mob.chicken.plop"),
        "entity.chicken.step" => Some("mob.chicken.step"),
        "entity.wolf.ambient" => Some("mob.wolf.bark"),
        "entity.wolf.hurt" => Some("mob.wolf.hurt"),
        "entity.wolf.death" => Some("mob.wolf.death"),
        "entity.wolf.growl" => Some("mob.wolf.growl"),
        "entity.wolf.whine" => Some("mob.wolf.whine"),
        "entity.wolf.step" => Some("mob.wolf.step"),
        "entity.villager.ambient" => Some("mob.villager.idle"),
        "entity.villager.hurt" => Some("mob.villager.hit"),
        "entity.villager.death" => Some("mob.villager.death"),
        "entity.villager.yes" => Some("mob.villager.yes"),
        "entity.villager.no" => Some("mob.villager.no"),
        "entity.villager.trade" => Some("mob.villager.haggle"),
        "entity.ghast.ambient" => Some("mob.ghast.moan"),
        "entity.ghast.hurt" => Some("mob.ghast.scream"),
        "entity.ghast.death" => Some("mob.ghast.death"),
        "entity.ghast.shoot" => Some("mob.ghast.fireball"),
        "entity.blaze.ambient" => Some("mob.blaze.breathe"),
        "entity.blaze.hurt" => Some("mob.blaze.hit"),
        "entity.blaze.death" => Some("mob.blaze.death"),
        "entity.slime.squish" | "entity.slime.jump" => Some("mob.slime.big"),
        "entity.slime.squish_small" => Some("mob.slime.small"),
        "entity.slime.attack" => Some("mob.slime.attack"),
        "entity.iron_golem.hurt" => Some("mob.irongolem.hit"),
        "entity.iron_golem.death" => Some("mob.irongolem.death"),
        "entity.iron_golem.attack" => Some("mob.irongolem.throw"),
        "entity.iron_golem.step" => Some("mob.irongolem.walk"),
        "entity.ender_dragon.ambient" => Some("mob.enderdragon.growl"),
        "entity.ender_dragon.hurt" => Some("mob.enderdragon.hit"),
        "entity.ender_dragon.death" => Some("mob.enderdragon.end"),
        "entity.ender_dragon.flap" => Some("mob.enderdragon.wings"),
        "entity.wither.ambient" => Some("mob.wither.idle"),
        "entity.wither.hurt" => Some("mob.wither.hurt"),
        "entity.wither.death" => Some("mob.wither.death"),
        "entity.wither.spawn" => Some("mob.wither.spawn"),
        "entity.wither.shoot" => Some("mob.wither.shoot"),

        // Ambient, weather & music
        "ambient.weather.rain" | "weather.rain" | "weather.rain.above" => {
            Some("ambient.weather.rain")
        }
        "entity.lightning_bolt.thunder" | "ambient.weather.thunder" => {
            Some("ambient.weather.thunder")
        }
        "ambient.cave" => Some("ambient.cave.cave"),
        "music.menu" => Some("music.menu"),
        "music.game" => Some("music.game"),
        "music.creative" => Some("music.game.creative"),
        "music.nether.nether_wastes" => Some("music.game.nether"),
        "music.end" => Some("music.game.end"),
        "music.dragon" => Some("music.game.end.dragon"),
        "music.credits" => Some("music.game.end.credits"),

        _ => None,
    }
}

/// Resolves the ordered title-screen panorama cubemap faces
/// (`assets/minecraft/textures/gui/title/background/panorama_0..5.png`)
/// present under `resources_root`.
///
/// Works identically across `1.8.9`, `1.12.2`, and modern `1.16.5`–`26.4`
/// layouts without requiring `panorama_overlay.png` (which was introduced after
/// `1.12.2`).
pub fn resolve_panorama_faces(resources_root: &Path) -> Vec<PathBuf> {
    let bg_dir = resources_root.join(PANORAMA_DIR);
    let mut faces = Vec::with_capacity(PANORAMA_FACE_COUNT);

    for face_idx in 0..PANORAMA_FACE_COUNT {
        let candidate = bg_dir.join(format!("panorama_{face_idx}.png"));
        if candidate.is_file() {
            faces.push(candidate);
        }
    }

    faces
}

fn parse_modern_lang_json(raw: &str) -> Option<HashMap<String, String>> {
    let value: serde_json::Value = serde_json::from_str(raw).ok()?;
    let obj = value.as_object()?;
    let mut out = HashMap::with_capacity(obj.len());
    for (k, v) in obj {
        if let Some(s) = v.as_str() {
            out.insert(k.clone(), s.to_string());
        }
    }
    Some(out)
}

fn modern_flattening_prefix(key: &str) -> Option<&'static str> {
    if key.starts_with("tile.") && key.ends_with(".name") {
        Some("block.minecraft.")
    } else if key.starts_with("item.") && key.ends_with(".name") {
        Some("item.minecraft.")
    } else if key.starts_with("entity.") && key.ends_with(".name") {
        Some("entity.minecraft.")
    } else {
        None
    }
}

fn extract_legacy_name(key: &str) -> Option<&str> {
    let without_prefix = key
        .strip_prefix("tile.")
        .or_else(|| key.strip_prefix("item."))
        .or_else(|| key.strip_prefix("entity."))?;
    let name = without_prefix.strip_suffix(".name")?;
    if name.is_empty() { None } else { Some(name) }
}

fn camel_to_snake(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 4);
    for (idx, ch) in input.chars().enumerate() {
        if ch.is_ascii_uppercase() {
            if idx > 0 && !out.ends_with('_') && !out.ends_with('.') {
                out.push('_');
            }
            out.push(ch.to_ascii_lowercase());
        } else {
            out.push(ch);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

    struct TempDirGuard(PathBuf);

    impl TempDirGuard {
        fn new(label: &str) -> Self {
            let id = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!(
                "horizon_legacy_lang_audio_{}_{}_{}",
                label,
                std::process::id(),
                id
            ));
            fs::create_dir_all(&dir).expect("create temp test dir");
            Self(dir)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDirGuard {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn parse_legacy_lang_preserves_original_and_emits_modern_keys() {
        let sample = "\u{feff}# Minecraft 1.8.9 en_US.lang\r\n\
            \r\n\
            tile.stone.name=Stone\r\n\
            item.apple.name=Apple\r\n\
            entity.Zombie.name=Zombie\r\n\
            entity.PigZombie.name=Zombie Pigman\r\n\
            gui.done=Done\r\n\
            options.fov=FOV=90\r\n\
            malformed_line_without_equals\r\n\
            =missing_key\r\n";

        let map = parse_legacy_lang_file(sample);

        // Original keys preserved
        assert_eq!(map.get("tile.stone.name").map(String::as_str), Some("Stone"));
        assert_eq!(map.get("item.apple.name").map(String::as_str), Some("Apple"));
        assert_eq!(map.get("entity.Zombie.name").map(String::as_str), Some("Zombie"));
        assert_eq!(map.get("gui.done").map(String::as_str), Some("Done"));
        assert_eq!(map.get("options.fov").map(String::as_str), Some("FOV=90"));

        // Modern Flattening equivalents emitted
        assert_eq!(
            map.get("block.minecraft.stone").map(String::as_str),
            Some("Stone")
        );
        assert_eq!(
            map.get("item.minecraft.apple").map(String::as_str),
            Some("Apple")
        );
        assert_eq!(
            map.get("entity.minecraft.Zombie").map(String::as_str),
            Some("Zombie")
        );
        assert_eq!(
            map.get("entity.minecraft.zombie").map(String::as_str),
            Some("Zombie")
        );
        assert_eq!(
            map.get("entity.minecraft.pig_zombie").map(String::as_str),
            Some("Zombie Pigman")
        );

        assert!(!map.contains_key("malformed_line_without_equals"));
        assert!(!map.contains_key(""));
    }

    #[test]
    fn load_lang_prefers_json_then_lowercase_then_uppercase_lang() {
        // 1. Modern en_us.json takes precedence
        let modern_dir = TempDirGuard::new("modern_json");
        let lang_dir = modern_dir.path().join("assets/minecraft/lang");
        fs::create_dir_all(&lang_dir).unwrap();
        fs::write(
            lang_dir.join("en_us.json"),
            r#"{"block.minecraft.stone": "Modern Stone"}"#,
        )
        .unwrap();
        fs::write(lang_dir.join("en_US.lang"), "tile.stone.name=Legacy Stone\n").unwrap();

        let loaded = load_lang_with_legacy_fallback(modern_dir.path());
        assert_eq!(
            loaded.get("block.minecraft.stone").map(String::as_str),
            Some("Modern Stone")
        );

        // 2. 1.12.2 en_us.lang fallback when en_us.json is absent
        let v112_dir = TempDirGuard::new("legacy_112");
        let lang_dir = v112_dir.path().join("assets/minecraft/lang");
        fs::create_dir_all(&lang_dir).unwrap();
        fs::write(lang_dir.join("en_us.lang"), "tile.dirt.name=Dirt 1.12\n").unwrap();
        fs::write(lang_dir.join("en_US.lang"), "tile.dirt.name=Dirt 1.8.9\n").unwrap();

        let loaded = load_lang_with_legacy_fallback(v112_dir.path());
        assert_eq!(
            loaded.get("block.minecraft.dirt").map(String::as_str),
            Some("Dirt 1.12")
        );

        // 3. 1.8.9 en_US.lang fallback when only uppercase .lang exists
        let v189_dir = TempDirGuard::new("legacy_189");
        let lang_dir = v189_dir.path().join("assets/minecraft/lang");
        fs::create_dir_all(&lang_dir).unwrap();
        fs::write(lang_dir.join("en_US.lang"), "tile.grass.name=Grass Block\n").unwrap();

        let loaded = load_lang_with_legacy_fallback(v189_dir.path());
        assert_eq!(
            loaded.get("block.minecraft.grass").map(String::as_str),
            Some("Grass Block")
        );
        assert_eq!(
            loaded.get("tile.grass.name").map(String::as_str),
            Some("Grass Block")
        );

        // 4. Empty resources root yields empty map
        let empty_dir = TempDirGuard::new("empty_lang");
        assert!(load_lang_with_legacy_fallback(empty_dir.path()).is_empty());
    }

    #[test]
    fn map_legacy_sound_event_covers_core_189_aliases() {
        assert_eq!(map_legacy_sound_event("block.stone.break"), Some("dig.stone"));
        assert_eq!(
            map_legacy_sound_event("minecraft:block.stone.break"),
            Some("dig.stone")
        );
        assert_eq!(map_legacy_sound_event("block.grass.step"), Some("step.grass"));
        assert_eq!(map_legacy_sound_event("ui.button.click"), Some("random.click"));
        assert_eq!(
            map_legacy_sound_event("entity.player.hurt"),
            Some("game.player.hurt")
        );
        assert_eq!(
            map_legacy_sound_event("entity.zombie.ambient"),
            Some("mob.zombie.say")
        );
        assert_eq!(
            map_legacy_sound_event("entity.arrow.shoot"),
            Some("random.bow")
        );
        assert_eq!(
            map_legacy_sound_event("entity.experience_orb.pickup"),
            Some("random.orb")
        );
        assert_eq!(
            map_legacy_sound_event("block.chest.open"),
            Some("random.chestopen")
        );
        assert_eq!(
            map_legacy_sound_event("block.wooden_door.open"),
            Some("random.door_open")
        );
        assert_eq!(
            map_legacy_sound_event("ambient.weather.rain"),
            Some("ambient.weather.rain")
        );
        assert_eq!(map_legacy_sound_event("block.netherite_block.break"), None);
    }

    #[test]
    fn resolve_panorama_faces_finds_ordered_cubemap_faces() {
        let dir = TempDirGuard::new("panorama");
        let bg = dir
            .path()
            .join("assets/minecraft/textures/gui/title/background");
        fs::create_dir_all(&bg).unwrap();

        for i in 0..6 {
            fs::write(bg.join(format!("panorama_{i}.png")), b"png").unwrap();
        }

        let faces = resolve_panorama_faces(dir.path());
        assert_eq!(faces.len(), 6);
        for (i, path) in faces.iter().enumerate() {
            assert_eq!(
                path.file_name().and_then(|n| n.to_str()),
                Some(format!("panorama_{i}.png").as_str())
            );
        }

        // Missing directory returns empty vec cleanly
        let empty = TempDirGuard::new("panorama_empty");
        assert!(resolve_panorama_faces(empty.path()).is_empty());
    }
}
