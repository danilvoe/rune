//! Pure state machine mapping Rune IME/window state to Maliit's input-context protocol.
//!
//! D-Bus transport lives in `client.rs`; this module has no I/O so every transition can be
//! unit-tested on the host. Coordinates are surface-local logical pixels; on Aurora the full
//! screen window starts at `(0, 0)`, so they match the Maliit server's screen space.

use rune_dbus::{Value, VarDict};

use crate::event::{ElementState, Ime, KeyEvent, WindowEvent};
use crate::keyboard::{Key, KeyCode, KeyLocation, NamedKey, NativeKeyCode, PhysicalKey, SmolStr};
use crate::window::{ImePurpose, WindowId};

use super::super::WAYLAND_DEVICE_ID;

/// Latest IME state of the focused Rune window.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct MaliitTarget {
    pub(crate) window_id: WindowId,
    pub(crate) purpose: ImePurpose,
    pub(crate) cursor: Option<(i32, i32, i32, i32)>,
    /// `set_ime_allowed(false)` then `true` before the next sync: reset Maliit composition.
    pub(crate) reset: bool,
}

/// Main-thread to worker command.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum MaliitCommand {
    /// `None` deactivates focus/keyboard; `Some` targets the focused text field window.
    Sync(Option<MaliitTarget>),
}

/// Worker to main-thread event with its destination window.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum MaliitEvent {
    Window { window_id: WindowId, event: WindowEvent },
    KeyboardArea { window_id: WindowId, area: Option<(i32, i32, i32, i32)> },
}

/// Input-context callbacks queued by the D-Bus object-server thread.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum InputEvent {
    Sync(Option<MaliitTarget>),
    Commit(String),
    Preedit(String, Option<(usize, usize)>),
    Key(KeyEvent),
    Area { x: i32, y: i32, width: i32, height: i32 },
    Hide,
    ActivationLost,
    Disconnected,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ServerCall {
    Activate,
    Show,
    Hide,
    Reset,
    UpdateWidget { info: VarDict, focus_changed: bool },
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Effect {
    Event(WindowId, WindowEvent),
    KeyboardArea { window_id: WindowId, area: Option<(i32, i32, i32, i32)> },
    Call(ServerCall),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PreeditState {
    Empty,
    Composing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PanelState {
    Hidden,
    Shown,
}

#[derive(Debug)]
struct Active {
    target: MaliitTarget,
    preedit: PreeditState,
    panel: PanelState,
    keyboard_area: Option<(i32, i32, i32, i32)>,
}

#[derive(Debug, Default)]
enum State {
    #[default]
    Inactive,
    Active(Active),
}

/// Pure IME lifecycle state machine.
#[derive(Debug, Default)]
pub(crate) struct MaliitMachine {
    state: State,
}

impl MaliitMachine {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn is_active(&self) -> bool {
        matches!(self.state, State::Active(_))
    }

    pub(crate) fn step(&mut self, event: InputEvent) -> Vec<Effect> {
        let mut out = Vec::new();
        match event {
            InputEvent::Sync(target) => self.sync(target, &mut out),
            InputEvent::Disconnected | InputEvent::ActivationLost => {
                if let State::Active(active) = std::mem::take(&mut self.state) {
                    self.push_disabled(active, &mut out);
                }
            }
            InputEvent::Hide => {
                if let State::Active(active) = &mut self.state {
                    if active.preedit == PreeditState::Composing {
                        active.preedit = PreeditState::Empty;
                        push_event(&mut out, active.target.window_id, Ime::Preedit(String::new(), None));
                    }
                    if active.panel == PanelState::Shown {
                        active.panel = PanelState::Hidden;
                        push_event(&mut out, active.target.window_id, Ime::Disabled);
                    }
                    reset_keyboard_area(active, &mut out);
                }
            }
            InputEvent::Commit(text) => {
                if let State::Active(active) = &mut self.state {
                    if active.preedit == PreeditState::Composing {
                        active.preedit = PreeditState::Empty;
                        push_event(&mut out, active.target.window_id, Ime::Preedit(String::new(), None));
                    }
                    if !text.is_empty() {
                        push_event(&mut out, active.target.window_id, Ime::Commit(text));
                    }
                }
            }
            InputEvent::Preedit(text, cursor) => {
                if let State::Active(active) = &mut self.state {
                    active.preedit = if text.is_empty() {
                        PreeditState::Empty
                    } else {
                        PreeditState::Composing
                    };
                    push_event(&mut out, active.target.window_id, Ime::Preedit(text, cursor));
                }
            }
            InputEvent::Key(event) => {
                if let State::Active(active) = &self.state {
                    out.push(Effect::Event(
                        active.target.window_id,
                        WindowEvent::KeyboardInput {
                            device_id: WAYLAND_DEVICE_ID,
                            event,
                            is_synthetic: false,
                        },
                    ));
                }
            }
            InputEvent::Area { x, y, width, height } => {
                if let State::Active(active) = &mut self.state
                    && active.panel == PanelState::Shown
                {
                    let area = (x, y, width, height);
                    if active.keyboard_area != Some(area) {
                        active.keyboard_area = Some(area);
                        out.push(Effect::KeyboardArea {
                            window_id: active.target.window_id,
                            area: Some(area),
                        });
                    }
                }
            }
        }
        out
    }

    fn sync(&mut self, target: Option<MaliitTarget>, out: &mut Vec<Effect>) {
        let Some(mut target) = target else {
            if let State::Active(active) = std::mem::take(&mut self.state) {
                self.deactivate(active, out);
            }
            return;
        };
        let reset = std::mem::take(&mut target.reset);
        match &mut self.state {
            State::Active(active) if active.target.window_id == target.window_id => {
                let purpose_changed = active.target.purpose != target.purpose;
                let cursor_changed = active.target.cursor != target.cursor;
                active.target = target;
                if reset || purpose_changed {
                    if active.preedit == PreeditState::Composing {
                        active.preedit = PreeditState::Empty;
                        push_event(out, active.target.window_id, Ime::Preedit(String::new(), None));
                    }
                    push_call(out, ServerCall::Reset);
                    push_call(
                        out,
                        ServerCall::UpdateWidget {
                            info: state_information(&active.target),
                            focus_changed: true,
                        },
                    );
                    // Only an explicit reset or purpose change re-shows a panel hidden by the
                    // server; routine cursor/state syncs must not resurrect it.
                    if active.panel == PanelState::Hidden {
                        push_call(out, ServerCall::Show);
                        push_event(out, active.target.window_id, Ime::Enabled);
                        active.panel = PanelState::Shown;
                    }
                } else if cursor_changed {
                    push_call(
                        out,
                        ServerCall::UpdateWidget {
                            info: state_information(&active.target),
                            focus_changed: false,
                        },
                    );
                }
            }
            _ => {
                if let State::Active(old) = std::mem::take(&mut self.state) {
                    self.deactivate(old, out);
                }
                let window_id = target.window_id;
                let info = state_information(&target);
                self.state = State::Active(Active {
                    target,
                    preedit: PreeditState::Empty,
                    panel: PanelState::Shown,
                    keyboard_area: None,
                });
                push_call(out, ServerCall::Activate);
                push_call(out, ServerCall::UpdateWidget { info, focus_changed: true });
                push_call(out, ServerCall::Show);
                push_event(out, window_id, Ime::Enabled);
            }
        }
    }

    fn deactivate(&self, mut active: Active, out: &mut Vec<Effect>) {
        if active.preedit == PreeditState::Composing {
            active.preedit = PreeditState::Empty;
            push_event(out, active.target.window_id, Ime::Preedit(String::new(), None));
            push_call(out, ServerCall::Reset);
        }
        if active.panel == PanelState::Shown {
            push_event(out, active.target.window_id, Ime::Disabled);
        }
        reset_keyboard_area(&mut active, out);
        push_call(out, ServerCall::Hide);
        push_call(
            out,
            ServerCall::UpdateWidget { info: focus_state(false), focus_changed: true },
        );
    }

    fn push_disabled(&self, mut active: Active, out: &mut Vec<Effect>) {
        if active.preedit == PreeditState::Composing {
            active.preedit = PreeditState::Empty;
            push_event(out, active.target.window_id, Ime::Preedit(String::new(), None));
        }
        if active.panel == PanelState::Shown {
            push_event(out, active.target.window_id, Ime::Disabled);
        }
        reset_keyboard_area(&mut active, out);
    }
}

fn reset_keyboard_area(active: &mut Active, out: &mut Vec<Effect>) {
    if active.keyboard_area.take().is_some() {
        out.push(Effect::KeyboardArea {
            window_id: active.target.window_id,
            area: None,
        });
    }
}

fn push_event(out: &mut Vec<Effect>, window_id: WindowId, event: Ime) {
    out.push(Effect::Event(window_id, WindowEvent::Ime(event)));
}

fn push_call(out: &mut Vec<Effect>, call: ServerCall) {
    out.push(Effect::Call(call));
}

fn focus_state(focus: bool) -> VarDict {
    let mut info = VarDict::new();
    info.insert("focusState".into(), Value::Bool(focus));
    info
}

/// Builds the `com.meego.inputmethod.uiserver1.updateWidgetInformation` state map.
pub(crate) fn state_information(target: &MaliitTarget) -> VarDict {
    let password = target.purpose == ImePurpose::Password;
    let interactive = target.purpose == ImePurpose::Normal;
    let mut info = focus_state(true);
    // Password targets never publish cursor geometry (including a stale area from the
    // previously focused field); the keyboard still shows via Show.
    if !password && let Some((x, y, w, h)) = target.cursor {
        info.insert(
            "cursorRectangle".into(),
            Value::Struct(vec![
                Value::I32(x),
                Value::I32(y),
                Value::I32(w.max(1)),
                Value::I32(h.max(1)),
            ]),
        );
    }
    info.insert("contentType".into(), Value::I32(0));
    info.insert("hiddenText".into(), Value::Bool(password));
    info.insert("predictionEnabled".into(), Value::Bool(interactive));
    info.insert("autocapitalizationEnabled".into(), Value::Bool(interactive));
    info.insert("correctionEnabled".into(), Value::Bool(interactive));
    let hints = if password {
        0x1 | 0x2 | 0x4 | 0x40
    } else if target.purpose == ImePurpose::Terminal {
        0x4 | 0x40
    } else {
        0
    };
    info.insert("maliit-inputmethod-hints".into(), Value::I32(hints));
    info.insert("enterKeyType".into(), Value::I32(0));
    info.insert("winId".into(), Value::U64(0));
    info.insert("toolbarId".into(), Value::I32(0));
    info
}

/// Whether a dirty IME pass must reach the Maliit worker. An empty target is always sent even
/// when the cached target is already `None`: after a server hide the worker stays
/// `Active/Hidden`, and losing focus must still deactivate it before a later re-focus.
pub(crate) fn maliit_sync_needed(
    reset: bool,
    next: Option<&MaliitTarget>,
    last: Option<&MaliitTarget>,
) -> bool {
    reset || next.is_none() || next != last
}

/// Converts Maliit/Qt `updatePreedit` cursor position (UTF-16 code units) to a UTF-8 byte range.
pub(crate) fn utf16_cursor_range(text: &str, cursor_pos: i32) -> Option<(usize, usize)> {
    if cursor_pos < 0 || text.is_empty() {
        return None;
    }
    let target = cursor_pos as usize;
    let mut units = 0usize;
    let mut byte = 0usize;
    for ch in text.chars() {
        let len = ch.len_utf16();
        if units + len > target {
            break;
        }
        units += len;
        byte += ch.len_utf8();
        if units == target {
            break;
        }
    }
    Some((byte, byte))
}

/// Converts a Qt `keyEvent` callback into a Rune [`KeyEvent`].
pub(crate) fn qt_key_event(
    key_type: i32,
    key: i32,
    text: &str,
    auto_repeat: bool,
) -> Option<KeyEvent> {
    // QEvent::KeyPress = 6, QEvent::KeyRelease = 7.
    let state = match key_type {
        6 => ElementState::Pressed,
        7 => ElementState::Released,
        _ => return None,
    };
    let (physical_key, logical) = if let Some((code, named)) = qt_named_key(key) {
        (PhysicalKey::Code(code), Key::Named(named))
    } else if !text.is_empty() {
        let character = SmolStr::new(text);
        (
            PhysicalKey::Unidentified(NativeKeyCode::Unidentified),
            Key::Character(character),
        )
    } else {
        return None;
    };
    let text = (!text.is_empty()).then(|| SmolStr::new(text));
    Some(KeyEvent {
        physical_key,
        logical_key: logical.clone(),
        text: text.clone(),
        location: KeyLocation::Standard,
        state,
        repeat: auto_repeat,
        text_with_all_modifiers: text,
        key_without_modifiers: logical,
    })
}

fn qt_named_key(key: i32) -> Option<(KeyCode, NamedKey)> {
    Some(match key {
        0x01_000000 => (KeyCode::Escape, NamedKey::Escape),
        0x01_000001 | 0x01_000002 => (KeyCode::Tab, NamedKey::Tab),
        0x01_000003 => (KeyCode::Backspace, NamedKey::Backspace),
        0x01_000004 => (KeyCode::Enter, NamedKey::Enter),
        0x01_000005 => (KeyCode::NumpadEnter, NamedKey::Enter),
        0x01_000006 => (KeyCode::Insert, NamedKey::Insert),
        0x01_000007 => (KeyCode::Delete, NamedKey::Delete),
        0x01_000010 => (KeyCode::Home, NamedKey::Home),
        0x01_000011 => (KeyCode::End, NamedKey::End),
        0x01_000012 => (KeyCode::ArrowLeft, NamedKey::ArrowLeft),
        0x01_000013 => (KeyCode::ArrowUp, NamedKey::ArrowUp),
        0x01_000014 => (KeyCode::ArrowRight, NamedKey::ArrowRight),
        0x01_000015 => (KeyCode::ArrowDown, NamedKey::ArrowDown),
        0x01_000016 => (KeyCode::PageUp, NamedKey::PageUp),
        0x01_000017 => (KeyCode::PageDown, NamedKey::PageDown),
        0x20 => (KeyCode::Space, NamedKey::Space),
        _ => return None,
    })
}

