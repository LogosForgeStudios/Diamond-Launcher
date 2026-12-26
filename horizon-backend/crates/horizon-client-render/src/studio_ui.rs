//! Replay Studio Browser & Saved Recordings UI
//!
//! Provides an in-game graphical browser to inspect saved `.mcpr` recordings,
//! view recording metadata (duration, packet count, timestamp, server),
//! and open the recordings directory.

use crate::{
    graphics_style as style,
    hud::{HudAtlas, HudBatch},
    lang,
    text::Text,
    ui,
};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    io::Read,
    path::{Path, PathBuf},
};

/// High-level session metadata read from `metaData.json` inside `.mcpr`.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordingMetadata {
    #[serde(default)]
    pub server_name: String,
    #[serde(default)]
    pub custom_server_name: Option<String>,
    #[serde(default)]
    pub singleplayer: bool,
    #[serde(default)]
    pub duration: u32,
    #[serde(default)]
    pub date: u64,
    #[serde(default)]
    pub mcversion: String,
    #[serde(default)]
    pub file_format: String,
    #[serde(default)]
    pub file_format_version: u32,
    #[serde(default)]
    pub generator: String,
    #[serde(default)]
    pub players: Vec<String>,
}

/// A saved replay item displayed in the Studio Browser list.
#[derive(Clone, Debug, PartialEq)]
pub struct SavedRecordingItem {
    pub path: PathBuf,
    pub filename: String,
    pub title: String,
    pub duration_ms: u32,
    pub date: u64,
    pub file_size: u64,
    pub server_name: String,
    pub singleplayer: bool,
}

impl SavedRecordingItem {
    /// Formatted duration string `MM:SS` or `HH:MM:SS`.
    pub fn formatted_duration(&self) -> String {
        let total_secs = self.duration_ms / 1000;
        let hours = total_secs / 3600;
        let mins = (total_secs % 3600) / 60;
        let secs = total_secs % 60;
        if hours > 0 {
            format!("{hours:02}:{mins:02}:{secs:02}")
        } else {
            format!("{mins:02}:{secs:02}")
        }
    }

    /// Formatted file size string (KB or MB).
    pub fn formatted_size(&self) -> String {
        let bytes = self.file_size;
        if bytes >= 1024 * 1024 {
            let mb = bytes as f64 / (1024.0 * 1024.0);
            format!("{mb:.1} MB")
        } else {
            let kb = bytes.div_ceil(1024);
            format!("{kb} KB")
        }
    }
}

/// User actions triggered by the Studio Browser UI.
#[derive(Clone, Debug, PartialEq)]
pub enum StudioAction {
    None,
    OpenReplay(PathBuf),
    DeleteReplay(PathBuf),
    ToggleRecording,
    OpenFolder,
    Refresh,
    Back,
}

/// The Studio Replay Browser screen state and renderer.
#[derive(Clone, Debug)]
pub struct StudioUi {
    pub recordings: Vec<SavedRecordingItem>,
    pub selected: Option<usize>,
    pub scroll: f32,
    pub search: String,
    pub record_dir: PathBuf,
    pub recording_active: bool,
    pub recording_status: Option<String>,
}

/// A recording's row and the gap under it, in GUI pixels.
const ROW_STEP: f32 = 40.0;
const ROW_GAP: f32 = 4.0;
/// The panel's margins above and below its rows.
const LIST_MARGINS: f32 = 10.0;

impl Default for StudioUi {
    fn default() -> Self {
        let dir = PathBuf::from("recordings");
        let mut ui = Self {
            recordings: Vec::new(),
            selected: None,
            scroll: 0.0,
            search: String::new(),
            record_dir: dir.clone(),
            recording_active: false,
            recording_status: None,
        };
        ui.scan(&dir);
        ui
    }
}

/// Non-overlapping bottom button bar rectangles for `StudioUi`.
#[derive(Clone, Copy, Debug)]
struct BottomBarLayout {
    folder: [f32; 4],
    refresh: [f32; 4],
    delete: [f32; 4],
    play: [f32; 4],
    done: [f32; 4],
}

impl BottomBarLayout {
    fn compute(panel_x: f32, panel_w: f32, btn_y: f32, btn_h: f32) -> Self {
        let gap = 4.0;
        let usable = (panel_w - gap * 4.0).max(200.0);
        // Weights: Folder 22%, Refresh 15%, Delete 16%, Play 29%, Done 18%
        let folder_w = (usable * 0.22).floor();
        let refresh_w = (usable * 0.15).floor();
        let delete_w = (usable * 0.16).floor();
        let done_w = (usable * 0.18).floor();
        let play_w = (usable - folder_w - refresh_w - delete_w - done_w).max(52.0);
        let x0 = panel_x;
        let x1 = x0 + folder_w + gap;
        let x2 = x1 + refresh_w + gap;
        let x3 = x2 + delete_w + gap;
        let x4 = x3 + play_w + gap;
        Self {
            folder: [x0, btn_y, folder_w, btn_h],
            refresh: [x1, btn_y, refresh_w, btn_h],
            delete: [x2, btn_y, delete_w, btn_h],
            play: [x3, btn_y, play_w, btn_h],
            done: [x4, btn_y, done_w, btn_h],
        }
    }
}

fn studio_panel_layout(w: f32, h: f32, in_world: bool) -> (f32, f32, f32, f32, Option<[f32; 4]>) {
    let panel_w = (w - 40.0).clamp(280.0, 440.0);
    let panel_x = ((w - panel_w) / 2.0).floor();
    let (panel_y, rec_btn) = if in_world {
        (66.0, Some([panel_x, 40.0, 124.0, 20.0]))
    } else {
        (42.0, None)
    };
    let panel_h = (h - panel_y - 34.0).max(80.0);
    (panel_x, panel_y, panel_w, panel_h, rec_btn)
}

impl StudioUi {
    /// Create a new StudioUi for the given recordings directory.
    pub fn new(record_dir: impl Into<PathBuf>) -> Self {
        let dir = record_dir.into();
        let mut ui = Self {
            recordings: Vec::new(),
            selected: None,
            scroll: 0.0,
            search: String::new(),
            record_dir: dir.clone(),
            recording_active: false,
            recording_status: None,
        };
        ui.scan(&dir);
        ui
    }

    /// Update the recordings directory and rescan if it changed.
    pub fn set_record_dir(&mut self, dir: impl Into<PathBuf>) {
        let dir = dir.into();
        if self.record_dir != dir {
            self.record_dir = dir;
        }
        self.refresh();
    }

    /// Re-scan the recordings folder.
    pub fn refresh(&mut self) {
        self.scan(&self.record_dir.clone());
    }

    /// Read metadata from a `.mcpr` archive without extracting the full packet stream.
    pub fn read_metadata(path: &Path) -> Option<RecordingMetadata> {
        let file = File::open(path).ok()?;
        let mut archive = zip::ZipArchive::new(file).ok()?;
        let mut meta_file = archive.by_name("metaData.json").ok()?;
        let mut meta_bytes = Vec::new();
        meta_file.read_to_end(&mut meta_bytes).ok()?;
        serde_json::from_slice(&meta_bytes).ok()
    }

    /// Scan `dir` for `.mcpr` files and parse their metadata.
    pub fn scan(&mut self, dir: &Path) {
        self.recordings.clear();
        self.selected = None;
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };

        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("mcpr") {
                continue;
            }

            let Ok(meta) = entry.metadata() else {
                continue;
            };
            let file_size = meta.len();
            let filename = path
                .file_name()
                .map(|f| f.to_string_lossy().into_owned())
                .unwrap_or_default();
            let title = path
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| filename.clone());

            let (duration_ms, date, server_name, singleplayer) =
                if let Some(parsed) = Self::read_metadata(&path) {
                    let srv = if parsed.singleplayer {
                        lang::get("menu.singleplayer")
                    } else if !parsed.server_name.is_empty() {
                        parsed.server_name
                    } else {
                        lang::get("menu.multiplayer")
                    };
                    (parsed.duration, parsed.date, srv, parsed.singleplayer)
                } else {
                    let modified = meta
                        .modified()
                        .ok()
                        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                        .map(|d| d.as_millis() as u64)
                        .unwrap_or(0);
                    (
                        0,
                        modified,
                        lang::get("horizon.studio.unknown_server"),
                        true,
                    )
                };

            self.recordings.push(SavedRecordingItem {
                path,
                filename,
                title,
                duration_ms,
                date,
                file_size,
                server_name,
                singleplayer,
            });
        }

        // Sort descending by date (newest recordings first)
        self.recordings.sort_by_key(|a| std::cmp::Reverse(a.date));
        if !self.recordings.is_empty() {
            self.selected = Some(0);
        }
    }

    /// Draw the Studio Browser screen.
    pub fn draw(
        &mut self,
        batch: &mut HudBatch,
        atlas: &HudAtlas,
        cursor: (f32, f32),
        in_world: bool,
    ) {
        let (w, h) = (batch.width, batch.height);
        ui::menu_background(batch, atlas, 0.0, 0.0, w, h, in_world);

        // Header Title: centered at top
        style::title(batch, atlas, &Text::tr("horizon.pages.studio", &[]));

        // Subtitle strip: centered info text
        let subtitle = Text::tr("horizon.studio.saved_recordings", &[]);
        ui::centered_text(batch, atlas, &subtitle, 0.0, 26.0, w, style::GREY);

        // Main content area layout
        let (panel_x, panel_y, panel_w, panel_h, rec_btn) = studio_panel_layout(w, h, in_world);

        // In-world Record / Stop Recording action bar
        if let Some(r_rect) = rec_btn {
            let rec_hover = ui::hovered(cursor, r_rect[0], r_rect[1], r_rect[2], r_rect[3]);
            let rec_label = if self.recording_active {
                Text::literal("Stop Recording")
            } else {
                Text::literal("Start Recording")
            };
            crate::widgets::record(&rec_label.plain(), r_rect, true);
            style::button(
                batch,
                atlas,
                r_rect,
                &rec_label,
                (rec_hover, true, self.recording_active),
            );
            if let Some(status) = self.recording_status.as_deref() {
                let status_text = Text::literal(status);
                batch.text_styled(
                    atlas,
                    &status_text,
                    r_rect[0] + r_rect[2] + 8.0,
                    r_rect[1] + 6.0,
                    if self.recording_active {
                        0xFFFF5555
                    } else {
                        style::GREY
                    },
                    true,
                );
            }
        }

        // Glass panel backdrop for recordings list
        style::panel(batch, atlas, [panel_x, panel_y, panel_w, panel_h]);

        if self.recordings.is_empty() {
            // Empty state
            let empty_text = Text::tr("horizon.studio.empty", &[]);
            let hint_text = Text::tr("horizon.studio.empty_hint", &[]);
            ui::centered_text(
                batch,
                atlas,
                &empty_text,
                panel_x,
                panel_y + panel_h / 2.0 - 16.0,
                panel_w,
                style::WHITE,
            );
            ui::centered_text(
                batch,
                atlas,
                &hint_text,
                panel_x,
                panel_y + panel_h / 2.0,
                panel_w,
                style::GREY,
            );
        } else {
            // Render scrollable cards
            let card_h = ROW_STEP - ROW_GAP;
            let row_step = ROW_STEP;
            // Rows that fit whole between the panel's margins, as the loop below draws them.
            let visible_cards = ((panel_h - LIST_MARGINS + ROW_GAP) / row_step).floor() as usize;
            let max_scroll =
                (self.recordings.len().saturating_sub(visible_cards) as f32 * row_step).max(0.0);
            self.scroll = self.scroll.clamp(0.0, max_scroll);

            let card_w = panel_w - 12.0;
            let card_x = panel_x + 6.0;
            // Whole rows: nothing here clips one that's partly scrolled off.
            let mut y = panel_y + 6.0;
            let start_idx = (self.scroll / row_step).round() as usize;

            for (idx, item) in self.recordings.iter().enumerate().skip(start_idx) {
                if y + card_h > panel_y + panel_h - 4.0 {
                    break;
                }

                let rect = [card_x, y, card_w, card_h];
                crate::widgets::record_as(&item.title, rect, true, crate::widgets::Kind::Row);
                crate::widgets::target_as(rect, crate::widgets::Kind::Row);
                let is_hovered = ui::hovered(cursor, card_x, y, card_w, card_h);
                let is_selected = self.selected == Some(idx);

                // Card background & highlight
                if is_selected {
                    style::fill(batch, atlas, rect, style::open());
                } else if is_hovered {
                    style::fill(batch, atlas, rect, style::hover());
                } else {
                    style::well(batch, atlas, rect);
                }

                let border_color = if is_selected {
                    style::accent()
                } else if is_hovered {
                    style::WHITE
                } else {
                    style::row_rule()
                };
                style::ring(batch, atlas, rect, border_color);

                // Card Line 1: Recording Title (bold white)
                let title_text = Text::literal(&item.title);
                batch.text_styled(
                    atlas,
                    &title_text,
                    card_x + 8.0,
                    y + 6.0,
                    style::WHITE,
                    true,
                );

                // Card Line 2: Duration, Size, Server
                let meta_str = format!(
                    "{} • {} • {}",
                    item.formatted_duration(),
                    item.formatted_size(),
                    item.server_name
                );
                let meta_text = Text::literal(&meta_str);
                batch.text_styled(atlas, &meta_text, card_x + 8.0, y + 20.0, style::GREY, true);

                y += row_step;
            }

            crate::widgets::scroll_area(
                [panel_x, panel_y, panel_w, panel_h],
                self.scroll,
                max_scroll,
            );

            // Scrollbar track & thumb if scrollable
            if max_scroll > 0.0 {
                let track_x = panel_x + panel_w - 4.0;
                let track_y = panel_y + 2.0;
                let track_h = panel_h - 4.0;
                let thumb_h = ((panel_h / (panel_h + max_scroll)) * track_h).max(12.0);
                let thumb_y = track_y + (self.scroll / max_scroll) * (track_h - thumb_h);
                style::scroller(
                    batch,
                    atlas,
                    [track_x, track_y, 2.0, track_h],
                    [track_x, thumb_y, 2.0, thumb_h],
                );
            }
        }

        // Bottom Button Bar (responsive, zero-overlap across narrow and wide screens)
        let btn_y = h - 28.0;
        let btn_h = 20.0;
        let bar = BottomBarLayout::compute(panel_x, panel_w, btn_y, btn_h);
        let has_recording = !self.recordings.is_empty();

        // Button 1: Open Folder
        let f_hover = ui::hovered(cursor, bar.folder[0], bar.folder[1], bar.folder[2], bar.folder[3]);
        let f_label = if bar.folder[2] < 84.0 {
            Text::literal("Folder")
        } else {
            Text::tr("horizon.studio.open_folder", &[])
        };
        crate::widgets::record(&f_label.plain(), bar.folder, true);
        style::button(batch, atlas, bar.folder, &f_label, (f_hover, true, false));

        // Button 2: Refresh
        let r_hover = ui::hovered(cursor, bar.refresh[0], bar.refresh[1], bar.refresh[2], bar.refresh[3]);
        let r_label = Text::tr("horizon.studio.refresh", &[]);
        crate::widgets::record(&r_label.plain(), bar.refresh, true);
        style::button(batch, atlas, bar.refresh, &r_label, (r_hover, true, false));

        // Button 3: Delete selected recording
        let del_hover = ui::hovered(cursor, bar.delete[0], bar.delete[1], bar.delete[2], bar.delete[3]);
        let del_label = Text::tr("selectWorld.delete", &[]);
        crate::widgets::record(&del_label.plain(), bar.delete, has_recording);
        style::button(batch, atlas, bar.delete, &del_label, (del_hover, has_recording, false));

        // Button 4: Open Replay
        let e_hover = ui::hovered(cursor, bar.play[0], bar.play[1], bar.play[2], bar.play[3]);
        let e_label = Text::tr("horizon.studio.open_replay", &[]);
        crate::widgets::record(&e_label.plain(), bar.play, has_recording);
        style::button(batch, atlas, bar.play, &e_label, (e_hover, has_recording, false));

        // Button 5: Done / Back
        let d_hover = ui::hovered(cursor, bar.done[0], bar.done[1], bar.done[2], bar.done[3]);
        let d_label = Text::tr("gui.done", &[]);
        crate::widgets::record(&d_label.plain(), bar.done, true);
        style::button(batch, atlas, bar.done, &d_label, (d_hover, true, false));
        crate::widgets::declare_action(crate::widgets::Action::Done, bar.done, true);
    }

    /// Process mouse click on the Studio Browser screen.
    pub fn click(&mut self, cursor: (f32, f32), size: (f32, f32)) -> StudioAction {
        self.click_in_context(cursor, size, false)
    }

    /// Process mouse click on the Studio Browser screen, aware of whether a world is open.
    pub fn click_in_context(
        &mut self,
        cursor: (f32, f32),
        size: (f32, f32),
        in_world: bool,
    ) -> StudioAction {
        let (w, h) = size;
        let (panel_x, panel_y, panel_w, panel_h, rec_btn) = studio_panel_layout(w, h, in_world);
        let btn_y = h - 28.0;
        let btn_h = 20.0;
        let bar = BottomBarLayout::compute(panel_x, panel_w, btn_y, btn_h);

        // Top action button: Start / Stop Recording (in-world only)
        if let Some(r_rect) = rec_btn
            && ui::hovered(cursor, r_rect[0], r_rect[1], r_rect[2], r_rect[3])
        {
            return StudioAction::ToggleRecording;
        }

        // Button 1: Open Folder
        if ui::hovered(cursor, bar.folder[0], bar.folder[1], bar.folder[2], bar.folder[3]) {
            return StudioAction::OpenFolder;
        }

        // Button 2: Refresh
        if ui::hovered(cursor, bar.refresh[0], bar.refresh[1], bar.refresh[2], bar.refresh[3]) {
            self.refresh();
            return StudioAction::Refresh;
        }

        // Button 3: Delete selected recording
        if ui::hovered(cursor, bar.delete[0], bar.delete[1], bar.delete[2], bar.delete[3]) {
            if let Some(idx) = self.selected
                && let Some(item) = self.recordings.get(idx)
            {
                return StudioAction::DeleteReplay(item.path.clone());
            } else if let Some(item) = self.recordings.first() {
                self.selected = Some(0);
                return StudioAction::DeleteReplay(item.path.clone());
            }
            return StudioAction::None;
        }

        // Button 4: Open Replay
        if ui::hovered(cursor, bar.play[0], bar.play[1], bar.play[2], bar.play[3]) {
            if let Some(idx) = self.selected
                && let Some(item) = self.recordings.get(idx)
            {
                return StudioAction::OpenReplay(item.path.clone());
            } else if let Some(item) = self.recordings.first() {
                self.selected = Some(0);
                return StudioAction::OpenReplay(item.path.clone());
            }
            return StudioAction::None;
        }

        // Button 5: Done
        if ui::hovered(cursor, bar.done[0], bar.done[1], bar.done[2], bar.done[3]) {
            return StudioAction::Back;
        }

        // Card clicks
        let card_h = ROW_STEP - ROW_GAP;
        let row_step = ROW_STEP;
        let card_w = panel_w - 12.0;
        let card_x = panel_x + 6.0;
        let start_idx = (self.scroll / row_step).round() as usize;
        let mut y = panel_y + 6.0;

        for (idx, _) in self.recordings.iter().enumerate().skip(start_idx) {
            if y + card_h > panel_y + panel_h - 4.0 {
                break;
            }

            if ui::hovered(cursor, card_x, y, card_w, card_h) {
                self.selected = Some(idx);
                return StudioAction::None;
            }

            y += row_step;
        }

        StudioAction::None
    }

    /// Scroll list by mouse wheel delta.
    pub fn wheel(&mut self, amount: f32) {
        // A notch is a row, as a focus step needs (`gamepad::list_step`).
        self.scroll = (self.scroll - amount * ROW_STEP).max(0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn formatted_duration_and_size() {
        let item = SavedRecordingItem {
            path: PathBuf::from("recordings/test.mcpr"),
            filename: "test.mcpr".to_string(),
            title: "test".to_string(),
            duration_ms: 125_000,
            date: 1_700_000_000,
            file_size: 4_500_000,
            server_name: "Local World".to_string(),
            singleplayer: true,
        };
        assert_eq!(item.formatted_duration(), "02:05");
        assert_eq!(item.formatted_size(), "4.3 MB");

        let short_item = SavedRecordingItem {
            path: PathBuf::from("recordings/short.mcpr"),
            filename: "short.mcpr".to_string(),
            title: "short".to_string(),
            duration_ms: 45_000,
            date: 1_700_000_000,
            file_size: 512 * 1024,
            server_name: "Hypixel".to_string(),
            singleplayer: false,
        };
        assert_eq!(short_item.formatted_duration(), "00:45");
        assert_eq!(short_item.formatted_size(), "512 KB");
    }

    #[test]
    fn scan_and_select_recordings() {
        let temp_dir = std::env::temp_dir().join(format!("studio_test_{}", std::process::id()));
        let _ = fs::create_dir_all(&temp_dir);

        let rec_path = temp_dir.join("sample.mcpr");
        {
            let file = File::create(&rec_path).unwrap();
            let mut zip = zip::ZipWriter::new(file);
            let options = zip::write::SimpleFileOptions::default();
            zip.start_file("metaData.json", options).unwrap();
            let meta = RecordingMetadata {
                server_name: "Test Server".to_string(),
                duration: 65_000,
                date: 1_700_000_500,
                ..Default::default()
            };
            let json_bytes = serde_json::to_vec(&meta).unwrap();
            zip.write_all(&json_bytes).unwrap();
            zip.finish().unwrap();
        }

        let mut ui = StudioUi::new(&temp_dir);
        assert_eq!(ui.recordings.len(), 1);
        assert_eq!(ui.recordings[0].title, "sample");
        assert_eq!(ui.recordings[0].duration_ms, 65_000);
        assert_eq!(ui.recordings[0].server_name, "Test Server");
        assert_eq!(ui.selected, Some(0));

        // Clicking a card selects it for inspection without opening the editor.
        let action = ui.click((200.0, 60.0), (427.0, 720.0));
        assert_eq!(action, StudioAction::None);
        assert_eq!(ui.selected, Some(0));

        // Click the bottom-bar Open Replay button using the computed layout.
        let (panel_x, _, panel_w, _, _) = studio_panel_layout(427.0, 720.0, false);
        let bar = BottomBarLayout::compute(panel_x, panel_w, 720.0 - 28.0, 20.0);
        let play_cx = bar.play[0] + bar.play[2] * 0.5;
        let play_cy = bar.play[1] + bar.play[3] * 0.5;
        let open_replay_action = ui.click((play_cx, play_cy), (427.0, 720.0));
        assert!(matches!(open_replay_action, StudioAction::OpenReplay(_)));

        // Click Delete button.
        let del_cx = bar.delete[0] + bar.delete[2] * 0.5;
        let del_action = ui.click((del_cx, play_cy), (427.0, 720.0));
        assert!(matches!(del_action, StudioAction::DeleteReplay(_)));

        // In-world Record toggle button works.
        let (_, _, _, _, rec_btn) = studio_panel_layout(427.0, 720.0, true);
        let r = rec_btn.unwrap();
        assert_eq!(
            ui.click_in_context((r[0] + 10.0, r[1] + 10.0), (427.0, 720.0), true),
            StudioAction::ToggleRecording
        );

        // Clean up
        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn bottom_bar_buttons_never_overlap_across_phone_and_desktop_widths() {
        for width in [280.0_f32, 320.0, 360.0, 427.0, 640.0, 1280.0] {
            let (panel_x, _, panel_w, _, _) = studio_panel_layout(width, 360.0, true);
            let bar = BottomBarLayout::compute(panel_x, panel_w, 332.0, 20.0);
            let buttons = [bar.folder, bar.refresh, bar.delete, bar.play, bar.done];
            for pair in buttons.windows(2) {
                assert!(
                    pair[0][0] + pair[0][2] < pair[1][0],
                    "buttons overlapped at width {width}: {:?} vs {:?}",
                    pair[0],
                    pair[1]
                );
            }
            let last = buttons[4];
            assert!(
                last[0] + last[2] <= panel_x + panel_w + 1.0,
                "rightmost button overflowed panel at width {width}"
            );
        }
    }

    #[test]
    fn studio_wheel_scrolling() {
        let mut ui = StudioUi::default();
        ui.wheel(2.0);
        assert_eq!(ui.scroll, 0.0); // clamped at 0
        ui.scroll = 100.0;
        ui.wheel(1.0);
        assert_eq!(ui.scroll, 100.0 - ROW_STEP);
    }
}
