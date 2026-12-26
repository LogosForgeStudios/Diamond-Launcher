//! Input method (IME) text: committed composition goes to the focused text
//! field through the same sinks the keyboard and `horizon-ctl type` use.
//! The window only asks the OS for an input method while such a field has
//! focus, so movement keys keep arriving as plain key events.
use super::{Game, Screen, books::BookScreen, stations::Kind as StationKind};
use horizon_client::{
    hud::HudBatch,
    preedit::{self, PreeditEvent},
    ui,
};
use std::sync::Mutex;

const ANDROID_ID_SELECT_ALL: i32 = 16_908_319;
const ANDROID_ID_CUT: i32 = 16_908_320;
const ANDROID_ID_COPY: i32 = 16_908_321;
const ANDROID_ID_PASTE: i32 = 16_908_322;

static COMPOSING_RANGE: Mutex<Option<(usize, usize)>> = Mutex::new(None);
static FALLBACK_COMPOSING_CHARS: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(0);
static FALLBACK_CURSOR_POS: std::sync::atomic::AtomicI32 =
    std::sync::atomic::AtomicI32::new(0);

fn get_composing_range() -> Option<(usize, usize)> {
    COMPOSING_RANGE.lock().ok().and_then(|g| *g)
}

fn set_composing_range(range: Option<(usize, usize)>) {
    if let Ok(mut g) = COMPOSING_RANGE.lock() {
        *g = range;
    }
}

fn char_to_utf16(s: &str, char_idx: usize) -> i32 {
    let mut u16_pos = 0usize;
    for (i, c) in s.chars().enumerate() {
        if i >= char_idx {
            break;
        }
        u16_pos += c.len_utf16();
    }
    u16_pos as i32
}

fn utf16_to_char(s: &str, utf16_idx: i32) -> usize {
    if utf16_idx <= 0 {
        return 0;
    }
    let target = utf16_idx as usize;
    let mut u16_pos = 0usize;
    let mut char_pos = 0usize;
    for c in s.chars() {
        let len = c.len_utf16();
        if u16_pos + len > target {
            break;
        }
        u16_pos += len;
        char_pos += 1;
    }
    char_pos
}

fn byte_at_char(s: &str, char_idx: usize) -> usize {
    s.char_indices().nth(char_idx).map_or(s.len(), |(b, _)| b)
}

struct LiveBuffer {
    value: String,
    cursor: usize,
    highlight: usize,
    max_length: usize,
    multiline: bool,
    editable: bool,
}

impl LiveBuffer {
    fn char_len(&self) -> usize {
        self.value.chars().count()
    }

    fn sel_ordered(&self) -> (usize, usize) {
        let len = self.char_len();
        let a = self.cursor.min(self.highlight).min(len);
        let b = self.cursor.max(self.highlight).min(len);
        (a, b)
    }

    fn filter_for_field(&self, raw: &str) -> String {
        if self.multiline {
            raw.chars()
                .filter(|&c| c == '\n' || (c >= ' ' && c != '\u{7f}' && c != '§'))
                .collect()
        } else {
            raw.chars()
                .filter(|&c| c >= ' ' && c != '\u{7f}' && c != '§')
                .collect()
        }
    }

    fn replace_char_range(&mut self, start_char: usize, end_char: usize, raw: &str) -> (usize, usize) {
        if !self.editable {
            return (start_char, 0);
        }
        let len = self.char_len();
        let a = start_char.min(len);
        let b = end_char.min(len).max(a);
        let filtered = self.filter_for_field(raw);
        let removed_u16: usize = self
            .value
            .chars()
            .skip(a)
            .take(b - a)
            .map(char::len_utf16)
            .sum();
        let room = self
            .max_length
            .saturating_sub(ui::utf16_len(&self.value).saturating_sub(removed_u16));
        let insert = ui::utf16_prefix(&filtered, room);
        let inserted_chars = insert.chars().count();
        let ba = byte_at_char(&self.value, a);
        let bb = byte_at_char(&self.value, b);
        self.value.replace_range(ba..bb, &insert);
        (a, inserted_chars)
    }

    fn position_after_edit(&self, start: usize, inserted_chars: usize, new_cursor_position: i32) -> usize {
        let len = self.char_len();
        let pos = if new_cursor_position > 0 {
            (start + inserted_chars)
                .saturating_add((new_cursor_position - 1) as usize)
        } else {
            (start as isize + new_cursor_position as isize).max(0) as usize
        };
        pos.min(len)
    }
}

#[derive(Clone, Copy)]
enum ActiveFieldKind {
    Sign,
    BookTitle,
    BookPage,
    Chat,
    CommandBlock,
    Anvil,
    CreativeSearch,
    SocialSearch,
}

impl Game<'_> {
    fn detect_active_field(&self) -> Option<ActiveFieldKind> {
        if self.dialog_open() || self.title_input_active() {
            return None;
        }
        if self.sign_edit.is_some() {
            return Some(ActiveFieldKind::Sign);
        }
        if let Some(BookScreen::Edit { signing, .. }) = &self.book {
            return Some(if *signing {
                ActiveFieldKind::BookTitle
            } else {
                ActiveFieldKind::BookPage
            });
        }
        match self.screen {
            Screen::Chat if self.ui.chat_screen.is_some() => Some(ActiveFieldKind::Chat),
            Screen::CommandBlock if self.command_block_screen.is_some() => {
                Some(ActiveFieldKind::CommandBlock)
            }
            Screen::Inventory
                if self.station.as_ref().is_some_and(|s| {
                    s.kind == StationKind::Anvil && s.inputs[0].is_some()
                }) =>
            {
                Some(ActiveFieldKind::Anvil)
            }
            Screen::Creative
                if !self.mod_browser_typing() && self.creative_screen.tab().search =>
            {
                Some(ActiveFieldKind::CreativeSearch)
            }
            Screen::Social => Some(ActiveFieldKind::SocialSearch),
            _ => None,
        }
    }

    fn read_live_buffer(&self, kind: ActiveFieldKind) -> Option<LiveBuffer> {
        match kind {
            ActiveFieldKind::Sign => {
                let s = self.sign_edit.as_ref()?;
                Some(LiveBuffer {
                    value: s.edit.value.clone(),
                    cursor: s.edit.cursor,
                    highlight: s.edit.highlight,
                    max_length: s.edit.max_length,
                    multiline: false,
                    editable: s.edit.editable,
                })
            }
            ActiveFieldKind::BookTitle => {
                let Some(BookScreen::Edit { title_edit, .. }) = &self.book else {
                    return None;
                };
                Some(LiveBuffer {
                    value: title_edit.value.clone(),
                    cursor: title_edit.cursor,
                    highlight: title_edit.highlight,
                    max_length: title_edit.max_length,
                    multiline: false,
                    editable: title_edit.editable,
                })
            }
            ActiveFieldKind::BookPage => {
                let Some(BookScreen::Edit { page_edit, .. }) = &self.book else {
                    return None;
                };
                Some(LiveBuffer {
                    value: page_edit.value.clone(),
                    cursor: page_edit.cursor,
                    highlight: page_edit.highlight,
                    max_length: page_edit.max_length,
                    multiline: true,
                    editable: page_edit.editable,
                })
            }
            ActiveFieldKind::Chat => {
                let c = self.ui.chat_screen.as_ref()?;
                Some(LiveBuffer {
                    value: c.input.value.clone(),
                    cursor: c.input.cursor,
                    highlight: c.input.highlight,
                    max_length: c.input.max_length,
                    multiline: false,
                    editable: true,
                })
            }
            ActiveFieldKind::CommandBlock => {
                let c = self.command_block_screen.as_ref()?;
                Some(LiveBuffer {
                    value: c.command.input.value.clone(),
                    cursor: c.command.input.cursor,
                    highlight: c.command.input.highlight,
                    max_length: c.command.input.max_length,
                    multiline: false,
                    editable: true,
                })
            }
            ActiveFieldKind::Anvil => {
                let s = self.station.as_ref()?;
                Some(LiveBuffer {
                    value: s.rename.value.clone(),
                    cursor: s.rename.cursor,
                    highlight: s.rename.highlight,
                    max_length: s.rename.max_length,
                    multiline: false,
                    editable: s.rename.editable,
                })
            }
            ActiveFieldKind::CreativeSearch => {
                let e = &self.creative_screen.search;
                Some(LiveBuffer {
                    value: e.value.clone(),
                    cursor: e.cursor,
                    highlight: e.highlight,
                    max_length: e.max_length,
                    multiline: false,
                    editable: e.editable,
                })
            }
            ActiveFieldKind::SocialSearch => {
                let e = &self.social.search;
                Some(LiveBuffer {
                    value: e.value.clone(),
                    cursor: e.cursor,
                    highlight: e.highlight,
                    max_length: e.max_length,
                    multiline: false,
                    editable: e.editable,
                })
            }
        }
    }

    fn write_live_buffer(&mut self, kind: ActiveFieldKind, buf: LiveBuffer) {
        match kind {
            ActiveFieldKind::Sign => {
                if let Some(s) = self.sign_edit.as_mut() {
                    s.edit.value = buf.value;
                    s.edit.cursor = buf.cursor;
                    s.edit.highlight = buf.highlight;
                    s.edit.reset_blink();
                }
                self.sign_write();
            }
            ActiveFieldKind::BookTitle => {
                if let Some(BookScreen::Edit {
                    title, title_edit, ..
                }) = &mut self.book
                {
                    title_edit.value = buf.value;
                    title_edit.cursor = buf.cursor;
                    title_edit.highlight = buf.highlight;
                    title_edit.reset_blink();
                    title.clone_from(&title_edit.value);
                }
            }
            ActiveFieldKind::BookPage => {
                if let Some(BookScreen::Edit {
                    pages,
                    page,
                    page_edit,
                    ..
                }) = &mut self.book
                {
                    page_edit.value = buf.value;
                    page_edit.cursor = buf.cursor;
                    page_edit.highlight = buf.highlight;
                    page_edit.reset_blink();
                    if let Some(slot) = pages.get_mut(*page) {
                        slot.clone_from(&page_edit.value);
                    }
                }
            }
            ActiveFieldKind::Chat => {
                let m = horizon_client::screen_draw::Measure(&self.gui.atlas.font);
                let c = horizon_client::chat::Commands {
                    dispatcher: super::chat::chat_tree(&self.remote),
                    registries: &self.ui.registries,
                };
                if let Some(screen) = self.ui.chat_screen.as_mut() {
                    screen.edit_input(&m, &c, |input| {
                        input.value = buf.value;
                        input.cursor = buf.cursor;
                        input.highlight = buf.highlight;
                    });
                }
            }
            ActiveFieldKind::CommandBlock => {
                let m = horizon_client::screen_draw::Measure(&self.gui.atlas.font);
                let c = horizon_client::chat::Commands {
                    dispatcher: super::chat::chat_tree(&self.remote),
                    registries: &self.ui.registries,
                };
                if let Some(screen) = self.command_block_screen.as_mut() {
                    screen.command.edit_input(&m, &c, |input| {
                        input.value = buf.value;
                        input.cursor = buf.cursor;
                        input.highlight = buf.highlight;
                    });
                }
            }
            ActiveFieldKind::Anvil => {
                if let Some(s) = self.station.as_mut() {
                    s.rename.value = buf.value;
                    s.rename.cursor = buf.cursor;
                    s.rename.highlight = buf.highlight;
                    s.rename.reset_blink();
                    s.name.clone_from(&s.rename.value);
                }
                self.station_changed();
                self.remote_anvil_rename();
            }
            ActiveFieldKind::CreativeSearch => {
                let e = &mut self.creative_screen.search;
                e.value = buf.value;
                e.cursor = buf.cursor;
                e.highlight = buf.highlight;
                e.reset_blink();
                self.creative_search_edit(None);
            }
            ActiveFieldKind::SocialSearch => {
                let e = &mut self.social.search;
                e.value = buf.value;
                e.cursor = buf.cursor;
                e.highlight = buf.highlight;
                e.reset_blink();
            }
        }
    }

    pub(super) fn sync_android_ime_snapshot(&self) {
        let Some(kind) = self.detect_active_field() else {
            return;
        };
        let Some(buf) = self.read_live_buffer(kind) else {
            return;
        };
        let len = buf.char_len();
        let sel_start = char_to_utf16(&buf.value, buf.highlight.min(len));
        let sel_end = char_to_utf16(&buf.value, buf.cursor.min(len));
        let (comp_start, comp_end) = match get_composing_range() {
            Some((cs, ce)) if cs <= ce && ce <= len => {
                (char_to_utf16(&buf.value, cs), char_to_utf16(&buf.value, ce))
            }
            _ => (-1, -1),
        };
        crate::entry::update_android_ime_snapshot(
            &buf.value,
            sel_start,
            sel_end,
            comp_start,
            comp_end,
            buf.max_length as i32,
            buf.multiline,
        );
    }

    fn fallback_ime_backspace(&mut self, count: usize) {
        let count = count.min(256);
        if count == 0 {
            return;
        }
        if self.title_input_active() {
            for _ in 0..count {
                self.title_edit(None, true);
            }
        } else {
            for _ in 0..count {
                crate::entry::push_android_input(crate::entry::AndroidInputEvent::Key {
                    key: "backspace".to_string(),
                    pressed: true,
                });
                crate::entry::push_android_input(crate::entry::AndroidInputEvent::Key {
                    key: "backspace".to_string(),
                    pressed: false,
                });
            }
        }
    }

    fn fallback_ime_arrow(&mut self, key: &str, count: usize) {
        for _ in 0..count.min(64) {
            crate::entry::push_android_input(crate::entry::AndroidInputEvent::Key {
                key: key.to_string(),
                pressed: true,
            });
            crate::entry::push_android_input(crate::entry::AndroidInputEvent::Key {
                key: key.to_string(),
                pressed: false,
            });
        }
    }

    pub(super) fn android_ime_set_composing(&mut self, text: &str, new_cursor_position: i32) {
        if let Some(kind) = self.detect_active_field()
            && let Some(mut buf) = self.read_live_buffer(kind)
        {
            FALLBACK_COMPOSING_CHARS.store(0, std::sync::atomic::Ordering::Relaxed);
            let len = buf.char_len();
            let (start, end) = match get_composing_range() {
                Some((cs, ce)) if cs <= ce && ce <= len => (cs, ce),
                _ => buf.sel_ordered(),
            };
            let (ins_start, ins_len) = buf.replace_char_range(start, end, text);
            if ins_len > 0 {
                set_composing_range(Some((ins_start, ins_start + ins_len)));
            } else {
                set_composing_range(None);
            }
            let pos = buf.position_after_edit(ins_start, ins_len, new_cursor_position);
            buf.cursor = pos;
            buf.highlight = pos;
            self.write_live_buffer(kind, buf);
            self.sync_android_ime_snapshot();
            return;
        }
        // Fallback for Title / Server / Dialog / Mod Browser fields without LiveBuffer:
        // erase previous composing text and insert the updated composing text so Gboard
        // autocorrect and glide-typing work seamlessly everywhere.
        let prev_len = FALLBACK_COMPOSING_CHARS.swap(0, std::sync::atomic::Ordering::Relaxed);
        if prev_len > 0 {
            self.fallback_ime_backspace(prev_len);
        }
        let filtered: String = text.chars().filter(|c| !c.is_control()).collect();
        if !filtered.is_empty() {
            let count = filtered.chars().count();
            self.ime_commit(&filtered);
            FALLBACK_COMPOSING_CHARS.store(count, std::sync::atomic::Ordering::Relaxed);
        }
    }

    pub(super) fn android_ime_set_composing_region(&mut self, start_utf16: i32, end_utf16: i32) {
        if let Some(kind) = self.detect_active_field()
            && let Some(buf) = self.read_live_buffer(kind)
        {
            if start_utf16 < 0 || end_utf16 < 0 {
                set_composing_range(None);
            } else {
                let s = utf16_to_char(&buf.value, start_utf16.max(0));
                let e = utf16_to_char(&buf.value, end_utf16.max(0));
                let (a, b) = if s <= e { (s, e) } else { (e, s) };
                if a < b {
                    set_composing_range(Some((a, b)));
                } else {
                    set_composing_range(None);
                }
            }
            self.sync_android_ime_snapshot();
        } else if start_utf16 >= 0 && end_utf16 > start_utf16 {
            FALLBACK_COMPOSING_CHARS.store(
                (end_utf16 - start_utf16) as usize,
                std::sync::atomic::Ordering::Relaxed,
            );
        } else {
            FALLBACK_COMPOSING_CHARS.store(0, std::sync::atomic::Ordering::Relaxed);
        }
    }

    pub(super) fn android_ime_finish_composing(&mut self) {
        set_composing_range(None);
        FALLBACK_COMPOSING_CHARS.store(0, std::sync::atomic::Ordering::Relaxed);
        preedit::set_preedit(None);
        self.sync_android_ime_snapshot();
    }

    pub(super) fn android_ime_commit_text(&mut self, text: &str, new_cursor_position: i32) {
        if let Some(kind) = self.detect_active_field()
            && let Some(mut buf) = self.read_live_buffer(kind)
        {
            FALLBACK_COMPOSING_CHARS.store(0, std::sync::atomic::Ordering::Relaxed);
            let len = buf.char_len();
            let (start, end) = match get_composing_range() {
                Some((cs, ce)) if cs <= ce && ce <= len => (cs, ce),
                _ => buf.sel_ordered(),
            };
            set_composing_range(None);
            preedit::mark_committed();
            let (ins_start, ins_len) = buf.replace_char_range(start, end, text);
            let pos = buf.position_after_edit(ins_start, ins_len, new_cursor_position);
            buf.cursor = pos;
            buf.highlight = pos;
            self.write_live_buffer(kind, buf);
            self.sync_android_ime_snapshot();
            return;
        }
        set_composing_range(None);
        let prev_len = FALLBACK_COMPOSING_CHARS.swap(0, std::sync::atomic::Ordering::Relaxed);
        if prev_len > 0 {
            self.fallback_ime_backspace(prev_len);
        }
        self.ime_commit(text);
    }

    pub(super) fn android_ime_delete_surrounding(&mut self, before_utf16: i32, after_utf16: i32) {
        if let Some(kind) = self.detect_active_field()
            && let Some(mut buf) = self.read_live_buffer(kind)
        {
            FALLBACK_COMPOSING_CHARS.store(0, std::sync::atomic::Ordering::Relaxed);
            if !buf.editable {
                return;
            }
            set_composing_range(None);
            let (sel_a, sel_b) = buf.sel_ordered();
            let a_u16 = char_to_utf16(&buf.value, sel_a);
            let b_u16 = char_to_utf16(&buf.value, sel_b);
            let del_start = utf16_to_char(&buf.value, a_u16.saturating_sub(before_utf16.max(0)));
            let del_after_end = utf16_to_char(&buf.value, b_u16.saturating_add(after_utf16.max(0)));
            if del_after_end > sel_b {
                let ba = byte_at_char(&buf.value, sel_b);
                let bb = byte_at_char(&buf.value, del_after_end);
                buf.value.replace_range(ba..bb, "");
            }
            if sel_a > del_start {
                let ba = byte_at_char(&buf.value, del_start);
                let bb = byte_at_char(&buf.value, sel_a);
                buf.value.replace_range(ba..bb, "");
            }
            let shift = sel_a - del_start;
            buf.highlight = del_start;
            buf.cursor = sel_b.saturating_sub(shift);
            self.write_live_buffer(kind, buf);
            self.sync_android_ime_snapshot();
            return;
        }
        set_composing_range(None);
        FALLBACK_COMPOSING_CHARS.store(0, std::sync::atomic::Ordering::Relaxed);
        if before_utf16 > 0 {
            self.fallback_ime_backspace(before_utf16 as usize);
        }
        if after_utf16 > 0 {
            for _ in 0..(after_utf16 as usize).min(256) {
                crate::entry::push_android_input(crate::entry::AndroidInputEvent::Key {
                    key: "delete".to_string(),
                    pressed: true,
                });
                crate::entry::push_android_input(crate::entry::AndroidInputEvent::Key {
                    key: "delete".to_string(),
                    pressed: false,
                });
            }
        }
    }

    pub(super) fn android_ime_set_selection(&mut self, start_utf16: i32, end_utf16: i32) {
        if let Some(kind) = self.detect_active_field()
            && let Some(mut buf) = self.read_live_buffer(kind)
        {
            let start = utf16_to_char(&buf.value, start_utf16);
            let end = utf16_to_char(&buf.value, end_utf16);
            buf.highlight = start;
            buf.cursor = end;
            self.write_live_buffer(kind, buf);
            self.sync_android_ime_snapshot();
            return;
        }
        let prev = FALLBACK_CURSOR_POS.swap(end_utf16, std::sync::atomic::Ordering::Relaxed);
        let delta = end_utf16 - prev;
        if delta < 0 {
            self.fallback_ime_arrow("left", (-delta) as usize);
        } else if delta > 0 {
            self.fallback_ime_arrow("right", delta as usize);
        }
    }

    pub(super) fn android_ime_context_menu_action(&mut self, action_id: i32) {
        let Some(kind) = self.detect_active_field() else {
            return;
        };
        let Some(mut buf) = self.read_live_buffer(kind) else {
            return;
        };
        match action_id {
            ANDROID_ID_SELECT_ALL => {
                set_composing_range(None);
                buf.highlight = 0;
                buf.cursor = buf.char_len();
                self.write_live_buffer(kind, buf);
            }
            ANDROID_ID_COPY => {
                let (a, b) = buf.sel_ordered();
                let selected: String = if a < b {
                    buf.value.chars().skip(a).take(b - a).collect()
                } else {
                    buf.value.clone()
                };
                if !selected.is_empty() {
                    crate::entry::push_android_clipboard_write(selected);
                }
            }
            ANDROID_ID_CUT => {
                set_composing_range(None);
                let (a, b) = buf.sel_ordered();
                if a < b {
                    let selected: String = buf.value.chars().skip(a).take(b - a).collect();
                    crate::entry::push_android_clipboard_write(selected);
                    if buf.editable {
                        let ba = byte_at_char(&buf.value, a);
                        let bb = byte_at_char(&buf.value, b);
                        buf.value.replace_range(ba..bb, "");
                        buf.cursor = a;
                        buf.highlight = a;
                        self.write_live_buffer(kind, buf);
                    }
                }
            }
            ANDROID_ID_PASTE => {
                set_composing_range(None);
                let clip = crate::entry::get_android_clipboard_read();
                if !clip.is_empty() && buf.editable {
                    let (a, b) = buf.sel_ordered();
                    let (ins_start, ins_len) = buf.replace_char_range(a, b, &clip);
                    let pos = ins_start + ins_len;
                    buf.cursor = pos;
                    buf.highlight = pos;
                    self.write_live_buffer(kind, buf);
                }
            }
            _ => {}
        }
        self.sync_android_ime_snapshot();
    }

    /// Whether a text box has focus right now (the fields `ime_commit` can fill).
    pub(super) fn text_field_focused(&mut self) -> bool {
        if self.dialog_open() {
            return self.dialog_has_text_field();
        }
        if self.title_input_active()
            && let Some(title) = self.title.as_mut()
        {
            // A caret field, an append-only one (`focused_field`), or a game
            // rule's box (`has_caret_field` asks the rules screen itself, and
            // `title_edit` types into it).
            return title.has_caret_field() || title.focused_field().is_some();
        }
        if self.sign_edit.is_some() || matches!(self.book, Some(BookScreen::Edit { .. })) {
            return true;
        }
        match self.screen {
            Screen::Chat => !cfg!(target_os = "android") || self.sleeping.is_none(),
            Screen::CommandBlock => true,
            Screen::Social => {
                if cfg!(target_os = "android") {
                    self.social.search.focused
                } else {
                    true
                }
            }
            Screen::DebugOptions => self
                .debug_options
                .as_ref()
                .is_some_and(|s| s.search_focused()),
            // The language list's search, the settings search and the pack
            // screen's search (OptionsUi::typing).
            Screen::Options => self.ui.options.typing(),
            Screen::WorldOptions => self.world_options_typing(),
            Screen::Creative => {
                if cfg!(target_os = "android") {
                    self.mod_browser_typing()
                        || (self.creative_screen.tab().search && self.creative_screen.search.focused)
                } else {
                    self.mod_browser_typing() || self.creative_screen.tab().search
                }
            }
            Screen::BlockEditor => self.block_editor.as_ref().is_some_and(|s| s.text_focused()),
            Screen::Inventory => {
                self.mod_browser_typing() || self.recipe_search_focused() || self.station_typing()
            }
            _ => false,
        }
    }

    /// Allow the input method only while a text box has focus.
    pub(super) fn sync_ime(&mut self) {
        let want = self.text_field_focused();
        crate::entry::set_android_ime_wanted(want);
        if want {
            self.sync_android_ime_snapshot();
        } else {
            set_composing_range(None);
            crate::entry::clear_android_ime_snapshot();
        }
        if want != self.ime_allowed
            && let Some(window) = &self.window
        {
            if !cfg!(target_os = "android") {
                window.set_ime_allowed(want);
            }
            self.ime_allowed = want;
            // The field lost the focus (or a new one took it): the composition
            // and the candidate window's place belong to the old one.
            self.ime_area = None;
            if !want {
                preedit::reset();
            }
        }
    }

    /// `WindowEvent::Ime(Preedit)`: `KeyboardHandler.textEditing`. The text
    /// still being composed is shown under the focused field's caret.
    pub(super) fn ime_preedit(&mut self, text: &str, cursor: Option<(usize, usize)>) {
        if !self.text_field_focused() {
            preedit::reset();
            return;
        }
        if text.is_empty() {
            preedit::set_preedit(None);
            return;
        }
        preedit::set_preedit(PreeditEvent::from_winit(text, cursor));
    }

    /// With the frame's GUI built: draw the composition over it and move the
    /// input method's candidate window to the caret
    /// (`TextInputManager.setTextInputArea`, in window pixels).
    pub(super) fn flush_ime(&mut self, hud: &mut HudBatch) {
        preedit::draw_overlay(hud, &self.gui.atlas);
        let Some([x0, y0, x1, y1]) = preedit::take_text_input_area() else {
            return;
        };
        let scale = hud.scale;
        let x = (x0 * scale).round() as i32;
        let y = (y0 * scale).round() as i32;
        let width = (((x1 - x0) * scale).round() as i32).max(1);
        let height = (((y1 - y0) * scale).round() as i32).max(1);
        let area = [x, y, width, height];
        if self.ime_area == Some(area) {
            return;
        }
        if let Some(window) = &self.window
            && self.ime_allowed
        {
            window.set_ime_cursor_area(
                winit::dpi::PhysicalPosition::new(x, y),
                winit::dpi::PhysicalSize::new(width as u32, height as u32),
            );
            self.ime_area = Some(area);
        }
    }

    /// Text the input method committed (`WindowEvent::Ime(Commit)`).
    pub(super) fn ime_commit(&mut self, text: &str) {
        preedit::mark_committed();
        if text.is_empty() {
            return;
        }
        // Dialogs have their own fields; the other topmost prompts take no text.
        if self.prompt_open() && !self.dialog_open() {
            return;
        }
        let text: String = text.chars().filter(|c| !c.is_control()).collect();
        if let Some(result) = self.type_text_field_input(&text) {
            if let Err(error) = result {
                log::warn!("Horizon: text input: {error}");
            }
            return;
        }
        // ScreenEvent.CharacterTyped.Pre: the input method's committed text
        // reaches a text box by characters, as a key's own text does, so the
        // open screen hears of each of them first and a cancelled one never
        // reaches the box.
        let Some(text) = self.screen_text_typed(&text) else {
            return;
        };
        if text.is_empty() || !self.text_field_focused() {
            return;
        }
        if self.dialog_type(&text) {
            return;
        }
        if self.title_input_active() {
            self.title_edit(Some(&text), false);
        } else if self.book.is_some() {
            self.book_input(None, Some(&text));
        } else if self.sign_edit.is_some() {
            self.sign_input(None, Some(&text));
        } else {
            match self.screen {
                Screen::Chat => self.chat_type(&text),
                Screen::CommandBlock => self.command_block_type(&text),
                Screen::Social => self.social_type(&text),
                Screen::DebugOptions => self.debug_options_type(&text),
                Screen::Options => self.ui.options.type_text(&self.gui.atlas, &text),
                Screen::WorldOptions => self.world_options_text(Some(&text)),
                Screen::BlockEditor => self.block_editor_type(&text),
                Screen::Inventory | Screen::Creative if self.mod_browser_typing() => {
                    self.mod_browser_text(Some(&text), false)
                }
                Screen::Creative => self.creative_search_edit(Some(&text)),
                Screen::Inventory if self.recipe_search_focused() => {
                    self.recipe_text(Some(&text), false)
                }
                Screen::Inventory => self.station_text(Some(&text), false),
                _ => {}
            }
        }
    }
}
