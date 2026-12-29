//! winit's `ApplicationHandler` for the game window: window and device events, shutting down,
//! and the idle step (`about_to_wait`).
use super::*;

static LAST_ANDROID_ESCAPE_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn allow_android_escape_press() -> bool {
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64);
    let prev = LAST_ANDROID_ESCAPE_MS.load(std::sync::atomic::Ordering::Relaxed);
    if now_ms.saturating_sub(prev) < 180 {
        return false;
    }
    LAST_ANDROID_ESCAPE_MS.store(now_ms, std::sync::atomic::Ordering::Relaxed);
    true
}

impl Game<'_> {
    /// A run that a person's stray key, click or mouse move would spoil: a screenshot sequence, a
    /// `HORIZON_TICK_SCRIPT` scenario or a `record-replay`. While one runs, the keyboard, mouse
    /// and pad at this computer don't reach the game (`locks_out`, `poll_pads`), the window's
    /// focus stays as the run found it (`held_focus`) and its pointer grab stays inside the game
    /// (`internal_grab`).
    pub(super) fn scripted_run(&self) -> bool {
        self.screenshot_sequence.is_some() || self.tick_script.playing() || self.repro.replaying()
    }
}

/// A key, a modifier, a click, the wheel, the pointer or the input method. Resize and close are
/// not, so a person can still close the window. A modifier change counts: `reconcile` would
/// release a Shift or Ctrl the run holds.
fn is_input(event: &WindowEvent) -> bool {
    matches!(
        event,
        WindowEvent::KeyboardInput { .. }
            | WindowEvent::ModifiersChanged(_)
            | WindowEvent::MouseInput { .. }
            | WindowEvent::MouseWheel { .. }
            | WindowEvent::CursorMoved { .. }
            | WindowEvent::Ime(_)
    )
}

/// A person's input during a scripted run is dropped. What the run itself sends (the control
/// socket, a replay, the game's own) still plays.
fn locks_out(origin: input_trace::InputOrigin, scripted: bool, event: &WindowEvent) -> bool {
    scripted && origin == input_trace::InputOrigin::User && is_input(event)
}

/// A person clicking into the window or away from it during a scripted run. A replay's look and
/// clicks act by the focus and the pointer grab, which that would change mid-run: the run keeps
/// the focus it started with, and the last change applies once it ends (`settle_after_run`).
fn held_focus(
    origin: input_trace::InputOrigin,
    scripted: bool,
    event: &WindowEvent,
) -> Option<bool> {
    match event {
        WindowEvent::Focused(focused) if scripted && origin == input_trace::InputOrigin::User => {
            Some(*focused)
        }
        _ => None,
    }
}

impl Game<'_> {
    /// winit's `window_event`. The control socket and the pad menu call it too, with the
    /// input they make up.
    pub(super) fn handle_window_event(
        &mut self,
        event_loop: &dyn EventLoopCtl,
        id: WindowId,
        mut event: WindowEvent,
        origin: input_trace::InputOrigin,
    ) {
        // A headless game has no window: its events (the frame, the control socket's input)
        // carry `WindowId::dummy()`.
        let ours = match &self.window {
            Some(w) => w.id() == id,
            None => self.options.headless,
        };
        if !ours {
            return;
        }
        if cfg!(target_os = "android") && matches!(event, WindowEvent::Focused(false)) {
            return;
        }
        if locks_out(origin, self.scripted_run(), &event) {
            return;
        }
        if let Some(focused) = held_focus(origin, self.scripted_run(), &event) {
            self.focus_after_run = Some(focused);
            return;
        }
        follow_keymap(&mut event);
        if cfg!(target_os = "android")
            && let WindowEvent::KeyboardInput { event: kev, .. } = &event
            && kev.physical_key == PhysicalKey::Code(KeyCode::Escape)
        {
            return;
        }
        // MacosUtil.setCtrlClickEmulatesRightClick: Control + left click is a right click.
        if let WindowEvent::MouseInput { state, button, .. } = &mut event
            && *button == MouseButton::Left
            && self.right_click_emulation.is_right_click(
                *state == ElementState::Pressed,
                self.modifiers.control_key(),
                cfg!(target_os = "macos") && self.settings.ctrl_click_emulates_right_click,
            )
        {
            *button = MouseButton::Right;
        }
        // Who caused it, before the event is handled: the trace wants the
        // window's own keys, never the ones the socket made up.
        self.trace_window_event(origin, &event);
        if let WindowEvent::KeyboardInput { event, .. } = &event
            && let PhysicalKey::Code(key) = event.physical_key
        {
            if event.state == ElementState::Pressed {
                self.physical_keys.insert(key);
                horizon_client::keybinds::learn_layout(event);
            } else {
                self.physical_keys.remove(&key);
            }
        }
        if matches!(
            &event,
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                ..
            }
        ) && !self.input_made_pointer_event()
        {
            self.input_keyboard_used();
        }
        // A key or a mouse button pressed while the pad holds the radial menu open closes it,
        // and goes on to do what it does. Moving the mouse does neither (`device_event`).
        let pressed = match &event {
            WindowEvent::KeyboardInput { event, .. } => {
                event.state == ElementState::Pressed && !event.repeat
            }
            WindowEvent::MouseInput { state, .. } => *state == ElementState::Pressed,
            _ => false,
        };
        if pressed && !self.pad.menu.synthetic {
            self.pad_radial_cancel();
        }
        if let WindowEvent::MouseInput { state, button, .. } = &event {
            if *state == ElementState::Pressed {
                self.physical_buttons.insert(*button);
            } else {
                self.physical_buttons.remove(button);
            }
        }
        let mouse = if !self.pad_synthetic_input()
            && let WindowEvent::MouseInput { state, button, .. } = &event
        {
            Some((
                glfw_button(*button),
                *state == ElementState::Pressed,
                glfw_modifiers(self.modifiers),
            ))
        } else {
            None
        };
        if let Some((button, pressed, modifiers)) = mouse {
            let mut canceled = false;
            self.native_mouse_button_pre(button, pressed, modifiers, &mut canceled);
            if canceled {
                return;
            }
        }
        self.handle_window_event_inner(event_loop, event);
        if let Some((button, pressed, modifiers)) = mouse {
            self.native_mouse_button_post(button, pressed, modifiers);
        }
    }

    /// The loop ended: close the pads' output, save the world, write the perf report.
    pub(super) fn poll_android_inputs(&mut self, event_loop: &dyn EventLoopCtl) {
        let events = crate::entry::drain_android_inputs();
        if events.is_empty() {
            return;
        }
        let win_id = self
            .window
            .as_ref()
            .map_or_else(WindowId::dummy, |w| w.id());
        for ev in events {
            match ev {
                crate::entry::AndroidInputEvent::Key { key, pressed } => {
                    let Some(code) = super::control::touch_key_code(&key) else {
                        continue;
                    };
                    self.focused = true;
                    self.last_input = Instant::now();
                    if pressed {
                        self.input_keyboard_used();
                        self.pad_radial_cancel();
                        if self.screenshot_shortcut(code, false) || (code == KeyCode::F2 && self.screenshot_action()) {
                            continue;
                        }
                    }
                    self.press_modifier_key(code, pressed);
                    if pressed {
                        self.physical_keys.insert(code);
                    } else {
                        self.physical_keys.remove(&code);
                    }
                    self.dmod.set_key_held_code(code, pressed);
                    if pressed && self.screen == Screen::Playing && !self.text_field_focused() {
                        let _ = self.dmod.dispatch_keybind_code(code);
                    }
                    let dbg_action = if pressed {
                        horizon_client::debug_keys::KeyAction::Press
                    } else {
                        horizon_client::debug_keys::KeyAction::Release
                    };
                    if self.debug_key(code, dbg_action) {
                        continue;
                    }
                    if self.pending_entry.is_some() && pressed && code == KeyCode::Escape {
                        self.pending_entry = None;
                        self.perf.cancel_world_opening();
                        continue;
                    }
                    if self.command_prompt.is_some() {
                        if pressed {
                            self.command_prompt_key(code);
                        }
                        continue;
                    }
                    if self.dialog_open() {
                        if pressed {
                            let _ = self.dialog_key(code, None, None);
                        }
                        continue;
                    }
                    if self.title_input_active() {
                        if pressed {
                            let (w, h) = self.gui_size();
                            match code {
                                KeyCode::Escape => {
                                    if self.screen == Screen::Options {
                                        let _ = self.options_key(KeyCode::Escape, None);
                                    } else if let Some(t) = self.title.as_mut() {
                                        t.escape();
                                        let _ = self.reopen_data_packs(event_loop);
                                        self.save_title_options();
                                    }
                                }
                                KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Space => {
                                    let (action, sound) = self
                                        .title
                                        .as_mut()
                                        .map_or((Action::None, false), |t| t.confirm_key_size((w, h)));
                                    self.save_title_options();
                                    if sound {
                                        self.audio.play_button_click();
                                    }
                                    let _ = self.title_action(event_loop, action);
                                }
                                KeyCode::Tab => {
                                    let shift = self.has_shift_down();
                                    if let Some(t) = self.title.as_mut() {
                                        t.tab_dir(shift, (w, h));
                                    }
                                }
                                KeyCode::Backspace
                                | KeyCode::Delete
                                | KeyCode::Home
                                | KeyCode::End => {
                                    let ctrl = self.modifiers.control_key();
                                    let shift = self.has_shift_down();
                                    if let Some(t) = self.title.as_mut()
                                        && t.has_caret_field()
                                    {
                                        t.field_key(code, ctrl, shift);
                                    } else if code == KeyCode::Backspace {
                                        self.title_edit(None, true);
                                    }
                                }
                                KeyCode::ArrowLeft
                                | KeyCode::ArrowRight
                                | KeyCode::ArrowUp
                                | KeyCode::ArrowDown => {
                                    let ctrl = self.modifiers.control_key();
                                    let shift = self.has_shift_down();
                                    if let Some(t) = self.title.as_mut() {
                                        if t.has_caret_field()
                                            && matches!(code, KeyCode::ArrowLeft | KeyCode::ArrowRight)
                                        {
                                            t.field_key(code, ctrl, shift);
                                        } else {
                                            t.arrow_key(code, (w, h), shift);
                                        }
                                    }
                                }
                                KeyCode::F5 => {
                                    if let Some(t) = self.title.as_mut() {
                                        t.refresh_servers();
                                    }
                                }
                                _ => {}
                            }
                        }
                        continue;
                    }
                    if pressed && self.screen_key_pressed(code, false) {
                        continue;
                    }
                    if !pressed && self.screen_key_released(code) {
                        self.keys.remove(&code);
                        let _ = self.mapped_key_event(code, false, false);
                        continue;
                    }
                    self.native_key_event(code, pressed, false);
                    if self.screen == Screen::Chat && self.title.is_none() {
                        if pressed {
                            self.keys.insert(code);
                            self.chat_key_code(code, None);
                        } else {
                            self.keys.remove(&code);
                        }
                        continue;
                    }
                    if self.sign_edit.is_some() {
                        if pressed {
                            self.sign_input(Some(code), None);
                        }
                        continue;
                    }
                    if self.book.is_some() {
                        if pressed {
                            self.book_input(Some(code), None);
                        }
                        continue;
                    }
                    if self.screen == Screen::Creative
                        && self.creative_screen.tab().search
                        && !self.mod_browser_typing()
                        && pressed
                        && code != KeyCode::Escape
                    {
                        if !self.search_tab_hotbar_key(code) {
                            let before = self.creative_screen.search.value.clone();
                            let (ctrl, shift) = (self.has_control_down(), self.has_shift_down());
                            if self.creative_screen.search.key(code, ctrl, shift)
                                && self.creative_screen.search.value != before
                            {
                                self.creative_screen.scroll = 0.0;
                            }
                        }
                        continue;
                    }
                    if self.recipe_search_focused() && pressed && code != KeyCode::Escape {
                        let (ctrl, shift) = (self.has_control_down(), self.has_shift_down());
                        if let Some(search) = self.recipe_ui.search.as_mut() {
                            search.key(code, ctrl, shift);
                            search.reset_blink();
                        }
                        continue;
                    }
                    if self.mod_browser_typing() && pressed && code != KeyCode::Escape {
                        let (ctrl, shift) = (self.has_control_down(), self.has_shift_down());
                        let mut changed = false;
                        if let Some(search) = self.panel.search.as_mut() {
                            let before = search.value.clone();
                            search.key(code, ctrl, shift);
                            search.reset_blink();
                            changed = search.value != before;
                        }
                        if changed {
                            self.mod_browser_text(Some(""), false);
                        } else if code == KeyCode::Backspace {
                            self.mod_browser_text(None, true);
                        }
                        continue;
                    }
                    if self.station_typing() && pressed && code != KeyCode::Escape {
                        if !self.station_key(code) && code == KeyCode::Backspace {
                            self.station_text(None, true);
                        }
                        continue;
                    }
                    if self.screen == Screen::WorldOptions && code != KeyCode::Escape {
                        if pressed && code == KeyCode::Backspace {
                            self.world_options_text(None);
                        }
                        continue;
                    }
                    if self.screen == Screen::CommandBlock {
                        if pressed {
                            self.command_block_key_code(code, None, None);
                        } else {
                            let _ = self.mapped_key_event(code, false, false);
                        }
                        continue;
                    }
                    if self.screen == Screen::BlockEditor {
                        if pressed {
                            self.block_editor_key_code(code, None, None);
                        } else {
                            let _ = self.mapped_key_event(code, false, false);
                        }
                        continue;
                    }
                    if self.screen == Screen::Social {
                        if pressed {
                            if code == KeyCode::Escape {
                                self.close_social();
                            } else {
                                let (ctrl, shift) = (self.has_control_down(), self.has_shift_down());
                                self.social.search.key(code, ctrl, shift);
                                self.social.scroll = 0.0;
                            }
                        } else {
                            let _ = self.mapped_key_event(code, false, false);
                        }
                        continue;
                    }
                    if self.screen == Screen::DebugOptions {
                        if pressed {
                            if code == KeyCode::Escape {
                                self.close_debug_options();
                            } else {
                                let ctrl = self.has_control_down_with_quirk();
                                let shift = self.has_shift_down();
                                if let Some(s) = &mut self.debug_options
                                    && s.search.focused
                                {
                                    s.search.key(code, ctrl, shift);
                                }
                            }
                        } else {
                            let _ = self.mapped_key_event(code, false, false);
                        }
                        continue;
                    }
                    if self.screen == Screen::Options {
                        if pressed {
                            let _ = self.options_key(code, None);
                        } else {
                            let _ = self.mapped_key_event(code, false, false);
                        }
                        continue;
                    }
                    if self.screen == Screen::Paused
                        && pressed
                        && self.pause_menu
                        && code != KeyCode::Escape
                    {
                        let _ = self.pause_key(code);
                        continue;
                    }
                    if pressed
                        && self.screen == Screen::Inventory
                        && (self.merchant_key(code) || self.recipe_book_key(code))
                    {
                        continue;
                    }
                    let _ = self.mapped_key_event(code, pressed, false);
                }
                crate::entry::AndroidInputEvent::MouseButton { button, pressed } => {
                    self.focused = true;
                    self.focus_lost = None;
                    self.keyboard_mouse = true;
                    let mb = match button {
                        0 => MouseButton::Left,
                        1 => MouseButton::Right,
                        2 => MouseButton::Middle,
                        3 => MouseButton::Back,
                        _ => MouseButton::Forward,
                    };
                    let in_gameplay = self.pending_save.is_none()
                        && !self.scripted_run()
                        && self.screen == Screen::Playing
                        && self.title.is_none()
                        && self.sign_edit.is_none()
                        && self.book.is_none()
                        && !self.dialog_open()
                        && !self.prompt_open();
                    if in_gameplay && !self.captured && !self.studio_up() {
                        self.capture(true);
                    }
                    let prev_screen = self.screen;
                    let prev_dialog = self.dialog_open();
                    let prev_focused = !in_gameplay && self.text_field_focused();
                    self.handle_window_event(
                        event_loop,
                        win_id,
                        WindowEvent::MouseInput {
                            device_id: DeviceId::dummy(),
                            state: if pressed {
                                ElementState::Pressed
                            } else {
                                ElementState::Released
                            },
                            button: mb,
                        },
                        input_trace::InputOrigin::User,
                    );
                    if !in_gameplay && button == 0 && !pressed {
                        let scale = self.gui_scale().map_or(1.0, |b| b.scale.max(1.0));
                        let px = self.cursor.0 * scale;
                        let py = self.cursor.1 * scale;
                        self.maybe_request_ime_after_tap(
                            prev_screen,
                            prev_dialog,
                            prev_focused,
                            px,
                            py,
                        );
                    }
                }
                crate::entry::AndroidInputEvent::CursorDelta { dx, dy } => {
                    self.focused = true;
                    self.focus_lost = None;
                    let in_gameplay = self.pending_save.is_none()
                        && !self.scripted_run()
                        && self.screen == Screen::Playing
                        && self.title.is_none()
                        && self.sign_edit.is_none()
                        && self.book.is_none()
                        && !self.dialog_open()
                        && !self.prompt_open();
                    if in_gameplay {
                        if !self.captured {
                            self.capture(true);
                        }
                        self.keyboard_mouse = true;
                        if dx.is_finite() && dy.is_finite() && (dx != 0.0 || dy != 0.0) {
                            self.pad_yield_input(event_loop);
                            self.mouse.add_motion(f64::from(dx), f64::from(dy));
                        }
                        self.last_input = Instant::now();
                    } else if (crate::entry::is_android_virtual_mouse() || crate::entry::is_android_hardware_mouse()) && (dx != 0.0 || dy != 0.0) {
                        let (max_w, max_h, gui_scale) = if let Some(b) = self.gui_scale() {
                            (b.width, b.height, b.scale.max(1.0))
                        } else if let Some(r) = &self.renderer {
                            (r.config.width as f32, r.config.height as f32, 1.0)
                        } else {
                            (640.0, 360.0, 1.0)
                        };
                        let nx = (self.cursor.0 + dx / gui_scale).clamp(0.0, max_w);
                        let ny = (self.cursor.1 + dy / gui_scale).clamp(0.0, max_h);
                        self.cursor = (nx, ny);
                        let phys_x = f64::from(nx * gui_scale);
                        let phys_y = f64::from(ny * gui_scale);
                        self.handle_window_event(
                            event_loop,
                            win_id,
                            WindowEvent::CursorMoved {
                                device_id: DeviceId::dummy(),
                                position: winit::dpi::PhysicalPosition::new(phys_x, phys_y),
                            },
                            input_trace::InputOrigin::User,
                        );
                        self.last_input = Instant::now();
                    }
                }
                crate::entry::AndroidInputEvent::CursorPos { x, y } => {
                    let (x, y) = if let Some(r) = &self.renderer {
                        horizon_client_render::gfx::map_screen_to_hud_pos(
                            x,
                            y,
                            r.config.width,
                            r.config.height,
                        )
                    } else {
                        (x, y)
                    };
                    self.focused = true;
                    self.focus_lost = None;
                    let in_gameplay = self.pending_save.is_none()
                        && !self.scripted_run()
                        && self.screen == Screen::Playing
                        && self.title.is_none()
                        && self.sign_edit.is_none()
                        && self.book.is_none()
                        && !self.dialog_open()
                        && !self.prompt_open();
                    if !in_gameplay || self.studio_up() {
                        self.handle_window_event(
                            event_loop,
                            win_id,
                            WindowEvent::CursorMoved {
                                device_id: DeviceId::dummy(),
                                position: winit::dpi::PhysicalPosition::new(f64::from(x), f64::from(y)),
                            },
                            input_trace::InputOrigin::User,
                        );
                    }
                }
                crate::entry::AndroidInputEvent::Scroll { dx, dy } => {
                    self.focused = true;
                    self.focus_lost = None;
                    self.handle_window_event(
                        event_loop,
                        win_id,
                        WindowEvent::MouseWheel {
                            device_id: DeviceId::dummy(),
                            delta: MouseScrollDelta::LineDelta(dx, dy),
                            phase: winit::event::TouchPhase::Moved,
                        },
                        input_trace::InputOrigin::User,
                    );
                }
                crate::entry::AndroidInputEvent::Touch {
                    action,
                    x,
                    y,
                    dx,
                    dy,
                } => {
                    let (x, y) = if let Some(r) = &self.renderer {
                        horizon_client_render::gfx::map_screen_to_hud_pos(
                            x,
                            y,
                            r.config.width,
                            r.config.height,
                        )
                    } else {
                        (x, y)
                    };
                    self.focused = true;
                    self.focus_lost = None;
                    let in_gameplay = self.pending_save.is_none()
                        && !self.scripted_run()
                        && self.screen == Screen::Playing
                        && self.title.is_none()
                        && self.sign_edit.is_none()
                        && self.book.is_none()
                        && !self.dialog_open()
                        && !self.prompt_open();
                    if in_gameplay && self.studio_up() {
                        self.keyboard_mouse = true;
                        let touches_studio_ui = self.studio.timeline.dragging_playhead
                            || self.studio.timeline.dragging_keyframe.is_some()
                            || self.studio.topbar.open_menu.is_some()
                            || self.renderer.as_ref().is_some_and(|r| {
                                let b = HudBatch::new([r.config.width, r.config.height]);
                                let gy = y / b.scale;
                                gy <= self.studio.topbar.height
                                    || (self.studio.timeline.visible
                                        && gy >= b.height - self.studio.timeline.height())
                            });
                        if touches_studio_ui {
                            self.handle_window_event(
                                event_loop,
                                win_id,
                                WindowEvent::CursorMoved {
                                    device_id: DeviceId::dummy(),
                                    position: winit::dpi::PhysicalPosition::new(
                                        f64::from(x),
                                        f64::from(y),
                                    ),
                                },
                                input_trace::InputOrigin::User,
                            );
                            if action == 0 {
                                self.handle_window_event(
                                    event_loop,
                                    win_id,
                                    WindowEvent::MouseInput {
                                        device_id: DeviceId::dummy(),
                                        state: ElementState::Pressed,
                                        button: MouseButton::Left,
                                    },
                                    input_trace::InputOrigin::User,
                                );
                            } else if action == 2 || action == 3 {
                                self.handle_window_event(
                                    event_loop,
                                    win_id,
                                    WindowEvent::MouseInput {
                                        device_id: DeviceId::dummy(),
                                        state: ElementState::Released,
                                        button: MouseButton::Left,
                                    },
                                    input_trace::InputOrigin::User,
                                );
                            }
                        } else if self.studio.flying() && action == 1 && (dx != 0.0 || dy != 0.0) {
                            self.pad_yield_input(event_loop);
                            self.mouse.add_motion(f64::from(dx), f64::from(dy));
                            self.last_input = Instant::now();
                        }
                    } else if in_gameplay {
                        if !self.captured {
                            self.capture(true);
                        }
                        self.keyboard_mouse = true;
                        if action == 0 {
                            if let Some(r) = &self.renderer {
                                let b = HudBatch::new([r.config.width, r.config.height]);
                                let gx = x / b.scale;
                                let gy = y / b.scale;
                                let hx0 = (b.width / 2.0).floor() - 91.0;
                                let hx1 = hx0 + 182.0;
                                let hy0 = b.height - 26.0;
                                if gx >= hx0 && gx < hx1 && gy >= hy0 && gy <= b.height {
                                    let slot = (((gx - hx0) / 20.0).floor() as usize).min(8);
                                    self.selected = slot;
                                    self.hotbar_presses.push(slot);
                                }
                            }
                        } else if action == 1 && (dx != 0.0 || dy != 0.0) {
                            self.pad_yield_input(event_loop);
                            self.mouse.add_motion(f64::from(dx), f64::from(dy));
                            self.last_input = Instant::now();
                        }
                    } else {
                        self.handle_window_event(
                            event_loop,
                            win_id,
                            WindowEvent::CursorMoved {
                                device_id: DeviceId::dummy(),
                                position: winit::dpi::PhysicalPosition::new(
                                    f64::from(x),
                                    f64::from(y),
                                ),
                            },
                            input_trace::InputOrigin::User,
                        );
                        let prev_screen = self.screen;
                        let prev_dialog = self.dialog_open();
                        let prev_focused = self.text_field_focused();
                            let in_inv_screen = matches!(self.screen, Screen::Inventory | Screen::Creative);
                        let shift_active = !in_inv_screen
                            && (self.has_shift_down()
                                || self.player.as_ref().is_some_and(|p| p.shift_key_down));
                        if self.screen == Screen::Chat && action == 1 && dy.abs() > 0.5 {
                            self.chat_scroll(-dy / 24.0);
                        } else if action == 0 && !shift_active {
                            self.handle_window_event(
                                event_loop,
                                win_id,
                                WindowEvent::MouseInput {
                                    device_id: DeviceId::dummy(),
                                    state: ElementState::Pressed,
                                    button: MouseButton::Left,
                                },
                                input_trace::InputOrigin::User,
                            );
                        } else if action == 2 || action == 3 {
                            if shift_active {
                                self.handle_window_event(
                                    event_loop,
                                    win_id,
                                    WindowEvent::MouseInput {
                                        device_id: DeviceId::dummy(),
                                        state: ElementState::Pressed,
                                        button: MouseButton::Left,
                                    },
                                    input_trace::InputOrigin::User,
                                );
                            }
                            self.handle_window_event(
                                event_loop,
                                win_id,
                                WindowEvent::MouseInput {
                                    device_id: DeviceId::dummy(),
                                    state: ElementState::Released,
                                    button: MouseButton::Left,
                                },
                                input_trace::InputOrigin::User,
                            );
                        }
                        if action == 0 || action == 2 {
                            self.maybe_request_ime_after_tap(
                                prev_screen,
                                prev_dialog,
                                prev_focused,
                                    x,
                                y,
                            );
                        }
                    }
                }
                crate::entry::AndroidInputEvent::TextCommit { text } => {
                    self.focused = true;
                    self.focus_lost = None;
                    self.last_input = Instant::now();
                    self.ime_commit(&text);
                    self.sync_android_ime_snapshot();
                }
                crate::entry::AndroidInputEvent::ImeSetComposing {
                    text,
                    new_cursor_position,
                } => {
                    self.focused = true;
                    self.focus_lost = None;
                    self.last_input = Instant::now();
                    self.android_ime_set_composing(&text, new_cursor_position);
                }
                crate::entry::AndroidInputEvent::ImeSetComposingRegion {
                    start_utf16,
                    end_utf16,
                } => {
                    self.focused = true;
                    self.focus_lost = None;
                    self.last_input = Instant::now();
                    self.android_ime_set_composing_region(start_utf16, end_utf16);
                }
                crate::entry::AndroidInputEvent::ImeFinishComposing => {
                    self.focused = true;
                    self.focus_lost = None;
                    self.last_input = Instant::now();
                    self.android_ime_finish_composing();
                }
                crate::entry::AndroidInputEvent::ImeCommitText {
                    text,
                    new_cursor_position,
                } => {
                    self.focused = true;
                    self.focus_lost = None;
                    self.last_input = Instant::now();
                    self.android_ime_commit_text(&text, new_cursor_position);
                }
                crate::entry::AndroidInputEvent::ImeDeleteSurrounding {
                    before_utf16,
                    after_utf16,
                } => {
                    self.focused = true;
                    self.focus_lost = None;
                    self.last_input = Instant::now();
                    self.android_ime_delete_surrounding(before_utf16, after_utf16);
                }
                crate::entry::AndroidInputEvent::ImeSetSelection {
                    start_utf16,
                    end_utf16,
                } => {
                    self.focused = true;
                    self.focus_lost = None;
                    self.last_input = Instant::now();
                    self.android_ime_set_selection(start_utf16, end_utf16);
                }
                crate::entry::AndroidInputEvent::ImeContextMenuAction { action_id } => {
                    self.focused = true;
                    self.focus_lost = None;
                    self.last_input = Instant::now();
                    self.android_ime_context_menu_action(action_id);
                }
                crate::entry::AndroidInputEvent::DismissIme => {
                    self.dismiss_android_ime();
                }
            }
        }
        if cfg!(target_os = "android") {
            crate::entry::set_android_boot_drawn(true);
            crate::entry::set_android_game_loaded(true);
            self.sync_ime();
        }
    }

    pub(super) fn dismiss_android_ime(&mut self) {
        self.ui.options.clear_text_focus();
        if let Some(t) = self.title.as_mut() {
            t.blur_field();
        }
        if self.screen == Screen::Chat && self.title.is_none() {
            self.chat_key_code(KeyCode::Escape, None);
        }
        if self.sign_edit.is_some() {
            self.close_sign_editor();
        }
        self.creative_screen.search.focused = false;
        if let Some(s) = self.station.as_mut() {
            s.rename.focused = false;
        }
        self.social.search.focused = false;
        crate::entry::dismiss_android_ime();
    }

    fn point_in_ime_area(&self, px: f32, py: f32) -> bool {
        let Some([ax, ay, aw, ah]) = self.ime_area else {
            return false;
        };
        let pad_x = 28.0_f32;
        let pad_y = 22.0_f32;
        let x0 = ax as f32 - pad_x;
        let y0 = ay as f32 - pad_y;
        let x1 = (ax + aw.max(120)) as f32 + pad_x;
        let y1 = (ay + ah.max(24)) as f32 + pad_y;
        px >= x0 && px <= x1 && py >= y0 && py <= y1
    }

    fn maybe_request_ime_after_tap(
        &mut self,
        prev_screen: Screen,
        prev_dialog: bool,
        prev_focused: bool,
        px: f32,
        py: f32,
    ) {
        let now_focused = self.text_field_focused();
        crate::entry::set_android_ime_wanted(now_focused);
        if !now_focused {
            return;
        }
        let same_context = self.screen == prev_screen && self.dialog_open() == prev_dialog;
        let hit_box = self.point_in_ime_area(px, py);
        let newly_focused_same_screen = same_context && !prev_focused;
        if hit_box || newly_focused_same_screen {
            crate::entry::request_android_ime_from_user_tap();
        }
    }

    pub(super) fn shut_down(&mut self) {
        // Closing without an error before HDR output showed a frame (the window minimized, say)
        // isn't HDR output taking the game down: the next start mustn't hold it back.
        if self.error.is_none()
            && let Some(renderer) = &mut self.renderer
        {
            renderer.drop_hdr_marker();
        }
        self.end_screenshot_sequence(Err("cancelled: the game is closing".into()));
        self.pad_close_output();
        if let Err(e) = self.save_for_exit() {
            log::warn!("Horizon: failed to save the world on exit: {e}");
        }
        self.finish_profile();
        self.finish_perf();
    }
    /// winit's `about_to_wait`: what happens between frames (stop requests, the closing
    /// save, world entry, the control socket, pads), then the next frame.
    pub(super) fn idle(&mut self, event_loop: &dyn EventLoopCtl) {
        // A splitscreen player's game has nothing to save: P1's shuts the process down.
        if horizon_threads::stop_requests() > 0
            && !self.options.split_guest
            && self.pending_save.as_ref().is_none_or(|save| !save.quit)
        {
            // SIGTERM, SIGINT or SIGHUP: the shutdown hook's server halt, as a window close.
            if let Err(error) = self.begin_closing_save(true) {
                self.error = Some(error);
                event_loop.exit();
                return;
            }
        }
        if self.pending_save.is_some() {
            match self.poll_closing_save() {
                Ok(true) => event_loop.exit(),
                Ok(false) => {
                    if let Some(window) = &self.window {
                        window.request_redraw();
                    }
                    // Yield between polls even when disk I/O is slow.
                    let poll_ms = if cfg!(target_os = "android") { 16 } else { 4 };
                    event_loop.set_control_flow(ControlFlow::WaitUntil(
                        Instant::now() + Duration::from_millis(poll_ms),
                    ));
                }
                Err(error) => {
                    self.error = Some(error);
                    self.exit_on_error(event_loop);
                }
            }
            return;
        }
        if let Err(error) = horizon_client::spans::time("world_entry", || self.resume_world_entry())
        {
            self.error = Some(error);
            self.exit_on_error(event_loop);
            return;
        }
        // The world a backup made before its upgrade opens (EditWorldScreen's callback).
        if let Some(folder) = self.title.as_mut().and_then(|t| t.take_open_request())
            && let Err(error) = self.open_world(&folder, None, None, false, None)
        {
            self.error = Some(error);
            event_loop.exit();
            return;
        }
        // A Realm's address came back (GetServerDetailsTask hands over to ConnectScreen).
        if let Some(action) = self.title.as_mut().and_then(|t| t.take_connect_request())
            && let Err(error) = self.title_action(event_loop, action)
        {
            self.error = Some(error);
            event_loop.exit();
            return;
        }
        horizon_client::spans::time("server_packs", || self.tick_server_packs());
        horizon_client::spans::time("control", || self.poll_control(event_loop));
        if self.pending_save.is_some() {
            return;
        }
        horizon_client::spans::time("pads", || self.poll_pads(event_loop));
        let suspended = self.renderer.as_ref().is_some_and(|r| r.suspended);
        if cfg!(target_os = "android") && suspended {
            event_loop.set_control_flow(event_loop::redraw_flow(
                &mut self.frame_drawn,
                self.options.offscreen,
                true,
                Instant::now(),
            ));
            return;
        }
        if cfg!(target_os = "android") {
            self.focused = true;
            self.focus_lost = None;
            let in_gameplay = self.pending_save.is_none()
                && !self.scripted_run()
                && self.screen == Screen::Playing
                && self.title.is_none()
                && self.sign_edit.is_none()
                && self.book.is_none()
                && !self.dialog_open()
                && !self.prompt_open();
            if in_gameplay && !self.captured {
                self.capture(true);
            }
            crate::entry::set_android_cursor_captured(in_gameplay && self.captured);
        }
        self.poll_android_inputs(event_loop);
        self.settle_after_run(event_loop);
        self.pause_if_inactive();
        if let Some(limit) = self.options.time_limit()
            && self.started.elapsed() > limit
        {
            self.error = Some(format!("run timed out after {} s", limit.as_secs()).into());
            event_loop.exit();
            return;
        }
        if let Some(w) = &self.window {
            if self.options.offscreen {
                // Offscreen frames don't wait for the window to be drawn: an
                // occluded window (a locked macOS session) gets no redraws.
                let id = w.id();
                self.handle_window_event(
                    event_loop,
                    id,
                    WindowEvent::RedrawRequested,
                    input_trace::InputOrigin::Game,
                );
            } else if !suspended {
                w.request_redraw();
            }
        } else if self.options.headless {
            // The headless loop paces the frames itself (`run_headless`).
            self.handle_window_event(
                event_loop,
                WindowId::dummy(),
                WindowEvent::RedrawRequested,
                input_trace::InputOrigin::Game,
            );
            return;
        }
        // Consume the last frame's result: a hidden compositor may stop sending
        // redraws altogether, leaving a successful result stale indefinitely.
        event_loop.set_control_flow(event_loop::redraw_flow(
            &mut self.frame_drawn,
            self.options.offscreen,
            suspended && !self.options.offscreen && self.control.is_none(),
            Instant::now(),
        ));
    }
}

impl ApplicationHandler for Game<'_> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if let Some(window) = self.window.as_ref() {
            #[cfg(target_os = "android")]
            {
                let sz = window.inner_size();
                let mut resumed_ok = false;
                if let Some(renderer) = self.renderer.as_mut() {
                    if renderer.recreate_surface().is_ok() && sz.width > 0 && sz.height > 0 {
                        renderer.set_suspended(false);
                        renderer.resize(sz.width, sz.height);
                        resumed_ok = true;
                    } else {
                        renderer.set_suspended(true);
                    }
                }
                if resumed_ok {
                    self.focused = true;
                    self.focus_lost = None;
                    self.previous = Instant::now();
                    window.request_redraw();
                } else {
                    event_loop.set_control_flow(ControlFlow::Wait);
                }
            }
            return;
        }
        debug_keys::warm_debug_cpu();
        // The Window constructor: created fullscreen when options.txt or --fullscreen says so.
        let fullscreen = self.settings.fullscreen || self.options.fullscreen;
        let size = self.options.window_size.map(f64::from);
        self.fullscreen = horizon_client::window::FullscreenState::new(fullscreen);
        let attributes =
            horizon_client::window::with_icon(Window::default_attributes().with_title("Horizon"));
        // Wayland names the window by its app id, which the horizon.desktop entry matches.
        #[cfg(target_os = "linux")]
        let attributes = winit::platform::wayland::WindowAttributesExtWayland::with_name(
            attributes, "horizon", "horizon",
        );
        // A game an agent started opens without the focus, as splitscreen's windows do: the
        // person keeps their keyboard and pointer until they click it (`unclaimed_window`).
        // X11 activates it anyway, and says so with a `Focused`.
        let agent_started = self.options.control.is_some();
        self.unclaimed_window = agent_started && !self.options.offscreen;
        // `--offscreen` renders into a texture: its window would only show white.
        let window_step = startup::step("window.create");
        let window = match event_loop.create_window(
            attributes
                .with_inner_size(winit::dpi::LogicalSize::new(size[0], size[1]))
                .with_fullscreen(fullscreen.then_some(winit::window::Fullscreen::Borderless(None)))
                .with_visible(!self.options.offscreen)
                .with_active(!agent_started),
        ) {
            Ok(w) => Arc::new(w),
            Err(e) => {
                self.error = Some(e.into());
                event_loop.exit();
                return;
            }
        };
        horizon_client::window::settle_created_fullscreen(&window, fullscreen);
        #[cfg(target_os = "windows")]
        if let Some(hwnd) = hwnd(&window) {
            horizon_threads::system_menu::suppress(hwnd);
        }
        drop(window_step);
        horizon_client::telemetry::note_display(&window);
        match self.new_renderer(window.clone()) {
            Ok(r) => {
                self.renderer = Some(r);
                self.world_renderer_ready = true;
            }
            Err(e) => {
                self.error = Some(e);
                event_loop.exit();
                return;
            }
        }
        self.window = Some(window);
        self.ime_allowed = false;
        self.ime_area = None;
        self.apply_settings();
        self.previous = Instant::now();
    }
    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let key = if self.window.as_ref().is_some_and(|w| w.id() == id)
            && !self.scripted_run()
            && let WindowEvent::KeyboardInput {
                event,
                is_synthetic: false,
                ..
            } = &event
        {
            Some((event.clone(), glfw_modifiers(self.modifiers)))
        } else {
            None
        };
        self.handle_window_event(event_loop, id, event, input_trace::InputOrigin::User);
        if let Some((event, modifiers)) = key {
            self.native_input_key(&event, modifiers);
        }
    }
    fn device_event(&mut self, event_loop: &ActiveEventLoop, _: DeviceId, event: DeviceEvent) {
        // A composited view renders offscreen but its keyboard/mouse owner still
        // controls a visible native window. A headless offscreen run never does.
        if self.pending_save.is_none()
            && !self.scripted_run()
            && self.captured
            && self.focused
            && self.keyboard_mouse
            && (!self.options.offscreen || self.split_window)
            && self.screen == Screen::Playing
            && let DeviceEvent::MouseMotion { delta: (x, y) } = event
        {
            // While the pad holds the radial menu open the mouse does nothing, as the right stick
            // doesn't turn the view: it neither cancels the menu nor takes control back, nor
            // turns the view. A thumb is on the opener, so the motion is a bumped desk.
            if self.pad_radial_captures() {
                return;
            }
            // Moving the mouse hands control back from the pad.
            if x != 0.0 || y != 0.0 {
                self.pad_yield_input(event_loop);
            }
            // MouseHandler.onMove with the pointer grabbed; applied once per frame.
            self.note_input(
                input_trace::InputOrigin::User,
                input_trace::TraceKind::Motion { x, y },
            );
            self.mouse.on_move(0.0, 0.0, x, y, true, true);
            self.last_input = Instant::now();
        }
    }
    fn suspended(&mut self, event_loop: &ActiveEventLoop) {
        #[cfg(target_os = "android")]
        {
            self.focused = false;
            self.focus_lost = Some(Instant::now());
            self.frame_drawn = false;
            self.keys.clear();
            self.physical_keys.clear();
            self.physical_buttons.clear();
            self.drag_button = None;
            self.update_modifiers(winit::keyboard::ModifiersState::empty());
            self.debug_keys.reset();
            if self.captured {
                self.capture(false);
            }
            crate::entry::set_android_cursor_captured(false);
            if self.title.is_none() && self.remote.is_none() {
                let _ = self.save_game_with(false);
            }
            if self.title.is_none()
                && self.screen == Screen::Playing
                && !self.creative
                && !self.spectator()
            {
                self.screen = Screen::Paused;
                self.pause = self.remote.is_none();
            }
            if let Some(renderer) = self.renderer.as_mut() {
                renderer.set_suspended(true);
            }
            event_loop.set_control_flow(ControlFlow::Wait);
        }
        #[cfg(not(target_os = "android"))]
        {
            let _ = event_loop;
        }
    }
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        self.idle(event_loop);
    }
    /// The application is ending. On macOS, Quit (Cmd+Q) ends it through
    /// applicationWillTerminate without a CloseRequested; vanilla's GLFW
    /// window turns it into a window close, so Minecraft.stop saves the world.
    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        self.shut_down();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use input_trace::InputOrigin;
    use winit::dpi::{PhysicalPosition, PhysicalSize};
    use winit::event::{Ime, Modifiers, TouchPhase};
    use winit::keyboard::ModifiersState;

    // A key's `KeyEvent` can't be made outside winit; these are the person's other inputs.
    fn inputs() -> Vec<WindowEvent> {
        let device_id = DeviceId::dummy();
        vec![
            WindowEvent::MouseInput {
                device_id,
                state: ElementState::Pressed,
                button: MouseButton::Left,
            },
            WindowEvent::MouseWheel {
                device_id,
                delta: MouseScrollDelta::LineDelta(0.0, 1.0),
                phase: TouchPhase::Moved,
            },
            WindowEvent::CursorMoved {
                device_id,
                position: PhysicalPosition::new(10.0, 20.0),
            },
            WindowEvent::ModifiersChanged(Modifiers::from(ModifiersState::empty())),
            WindowEvent::Ime(Ime::Commit("a".into())),
        ]
    }

    #[test]
    fn a_person_is_locked_out_of_a_scripted_run_only() {
        for event in inputs() {
            assert!(locks_out(InputOrigin::User, true, &event), "{event:?}");
            assert!(!locks_out(InputOrigin::User, false, &event), "{event:?}");
        }
    }

    #[test]
    fn what_the_run_sends_still_plays() {
        for event in inputs() {
            assert!(!locks_out(InputOrigin::Agent, true, &event), "{event:?}");
            assert!(!locks_out(InputOrigin::Game, true, &event), "{event:?}");
        }
    }

    #[test]
    fn a_person_can_still_close_the_window() {
        for event in [
            WindowEvent::CloseRequested,
            WindowEvent::Resized(PhysicalSize::new(854, 480)),
        ] {
            assert!(!locks_out(InputOrigin::User, true, &event), "{event:?}");
            assert_eq!(
                held_focus(InputOrigin::User, true, &event),
                None,
                "{event:?}"
            );
        }
    }

    #[test]
    fn a_persons_focus_change_waits_for_the_run_to_end() {
        for focused in [true, false] {
            let event = WindowEvent::Focused(focused);
            assert_eq!(held_focus(InputOrigin::User, true, &event), Some(focused));
            assert_eq!(held_focus(InputOrigin::User, false, &event), None);
            assert!(!locks_out(InputOrigin::User, true, &event));
        }
    }
}
