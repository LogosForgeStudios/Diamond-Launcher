//! Worlds and the multiplayer server list from the control socket: what the Select World, Edit
//! World and Multiplayer screens do, by world folder. Changing a world needs the title screen
//! (no world open), as those screens do; deleting one needs `--confirm`.
use super::Game;
use horizon_client::{Result, title};
use serde_json::{Value, json};
use std::{
    ffi::OsString,
    path::{Path, PathBuf},
    sync::mpsc::Sender,
    time::UNIX_EPOCH,
};

pub(super) const HELP: &[&str] = &[
    "worlds                         the saved worlds, newest first: folder, name, mode, last played, version",
    "world-rename FOLDER NAME       rename a world (Edit World; its folder stays)",
    "world-backup FOLDER            zip a world into backups/ (Edit World > Make Backup)",
    "world-delete FOLDER --confirm  delete a world for good (Select World > Delete)",
    "servers                        the multiplayer server list (servers.dat): name and address",
];

fn env_game_dir(raw: Option<OsString>) -> Option<PathBuf> {
    raw.filter(|v| !v.is_empty() && !v.to_string_lossy().trim().is_empty())
        .map(PathBuf::from)
}

fn resolve_saves_dir_with(
    env_dir: Option<OsString>,
    fallback_game_dir: Option<&Path>,
    cwd: impl FnOnce() -> std::io::Result<PathBuf>,
) -> Result<PathBuf> {
    let game_dir = if let Some(dir) = env_game_dir(env_dir) {
        dir
    } else if let Some(dir) = fallback_game_dir.filter(|p| !p.as_os_str().is_empty()) {
        dir.to_path_buf()
    } else {
        cwd()?
    };
    let saves_dir = game_dir.join("saves");
    std::fs::create_dir_all(&saves_dir)?;
    Ok(saves_dir)
}

fn saves(fallback_game_dir: Option<&Path>) -> Result<PathBuf> {
    resolve_saves_dir_with(
        std::env::var_os("HORIZON_GAME_DIR"),
        fallback_game_dir,
        std::env::current_dir,
    )
}

impl Game<'_> {
    /// Some(reply) for these commands (Some(None): the reply comes later), None for others.
    pub(super) fn saves_control(
        &mut self,
        words: &[&str],
        line: &str,
        reply: &Sender<String>,
    ) -> Result<Option<Option<Value>>> {
        let fallback_game_dir = self.options.game_dir.as_deref();
        let saves_dir = || saves(fallback_game_dir);
        let folder = || {
            words
                .get(1)
                .copied()
                .ok_or_else(|| format!("{} FOLDER: the folder from worlds", words[0]))
        };
        let on_title = || {
            if self.title.is_some() {
                Ok(())
            } else {
                Err(format!(
                    "{} needs the title screen: save and leave the world first (pause, then Save and Quit to Title)",
                    words[0]
                ))
            }
        };
        let value = match words[0] {
            "worlds" => {
                let worlds: Vec<Value> = title::list_worlds(&saves_dir()?)
                    .iter()
                    .map(|w| {
                        json!({
                            "folder": w.folder,
                            "name": w.name,
                            "mode": if w.game_mode == 1 { "creative" } else { "survival" },
                            "last_played": w.modified.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64),
                            "commands": w.commands,
                            "version": w.version,
                            "corrupted": w.corrupted,
                        })
                    })
                    .collect();
                json!({ "worlds": worlds })
            }
            "world-rename" => {
                on_title()?;
                let folder = folder()?;
                let name = line
                    .trim_start()
                    .strip_prefix("world-rename")
                    .and_then(|rest| rest.trim_start().strip_prefix(folder))
                    .map(str::trim)
                    .filter(|n| !n.is_empty())
                    .ok_or("world-rename FOLDER NAME: missing the new name")?;
                title::world_management::rename(&saves_dir()?, folder, name)?;
                if let Some(title) = self.title.as_mut() {
                    title.worlds_changed();
                }
                json!({ "ok": true, "folder": folder, "name": name })
            }
            "world-delete" => {
                on_title()?;
                let folder = folder()?;
                if !words.contains(&"--confirm") {
                    return Err(format!(
                        "world-delete deletes {folder} for good: ask the player, then add --confirm"
                    )
                    .into());
                }
                title::world_management::delete(&saves_dir()?, folder)?;
                if let Some(title) = self.title.as_mut() {
                    title.worlds_changed();
                }
                json!({ "ok": true, "deleted": folder })
            }
            "world-backup" => {
                on_title()?;
                let folder = folder()?.to_owned();
                let saves = saves_dir()?;
                let backups = title::world_management::backups_path(&saves);
                // A big world takes a while to zip: off the game thread, as Make Backup does.
                let reply = reply.clone();
                std::thread::spawn(move || {
                    let answer = match title::world_management::backup(&saves, &folder) {
                        Ok(bytes) => {
                            json!({ "ok": true, "folder": folder, "backups": backups, "bytes": bytes })
                        }
                        Err(e) => json!({ "error": format!("backup of {folder} failed: {e}") }),
                    };
                    let _ = reply.send(answer.to_string());
                });
                return Ok(Some(None));
            }
            "servers" => {
                let file = horizon_client::multiplayer::servers_file(&saves_dir()?);
                let servers: Vec<Value> = horizon_protocol::servers::load(&file)
                    .iter()
                    .map(|s| json!({ "name": s.name, "address": s.ip }))
                    .collect();
                json!({ "servers": servers })
            }
            _ => return Ok(None),
        };
        Ok(Some(Some(value)))
    }
}

#[cfg(test)]
mod tests {
    use super::resolve_saves_dir_with;
    use std::{ffi::OsString, path::PathBuf};

    fn unique_temp(label: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        std::env::temp_dir().join(format!(
            "horizon-saves-control-{label}-{}-{nanos}",
            std::process::id()
        ))
    }

    #[test]
    fn prefers_horizon_game_dir_and_creates_missing_saves() {
        let env_instance = unique_temp("env-instance").join("instances").join("1.21.4");
        let fallback = unique_temp("fallback");
        let cwd = unique_temp("cwd");

        let resolved = resolve_saves_dir_with(
            Some(OsString::from(&env_instance)),
            Some(&fallback),
            || Ok(cwd.clone()),
        )
        .expect("should resolve and create saves/");

        assert_eq!(resolved, env_instance.join("saves"));
        assert!(resolved.is_dir());
        assert!(!fallback.join("saves").exists());
        assert!(!cwd.join("saves").exists());

        let _ = std::fs::remove_dir_all(env_instance.parent().unwrap().parent().unwrap());
    }

    #[test]
    fn falls_back_to_passed_game_dir_when_env_unset_or_blank() {
        let fallback = unique_temp("fallback-only").join("instances").join("1.20.1");
        let cwd = unique_temp("cwd-unused");

        let resolved = resolve_saves_dir_with(
            Some(OsString::from("   ")),
            Some(&fallback),
            || Ok(cwd.clone()),
        )
        .expect("should fall back to passed game_dir");

        assert_eq!(resolved, fallback.join("saves"));
        assert!(resolved.is_dir());
        assert!(!cwd.join("saves").exists());

        let _ = std::fs::remove_dir_all(fallback.parent().unwrap().parent().unwrap());
    }
}
