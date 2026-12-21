//! Maliit private peer-to-peer D-Bus worker.
//!
//! Runs on a dedicated thread so blocking D-Bus calls never stall the Wayland frame loop. The
//! main thread sends [`MaliitCommand`] updates and receives [`MaliitEvent`] wakeups.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use rune_core::time::now;
use rune_dbus::{
    CallContext, Connection, DbusDecode, Decoder, EncodedBody, Error, Interface, MethodError,
    PollSource, TryRecv, Value, VarDict, WakeReceiver, WakeSender, fdo, poll_until,
};

use super::machine::{
    Effect, InputEvent, MaliitCommand, MaliitEvent, MaliitMachine, MaliitTarget, ServerCall,
    qt_key_event, utf16_cursor_range,
};

const SERVER_DEST: &str = "org.maliit.server";
const SERVER_OBJ: &str = "/org/maliit/server/address";
const SERVER_IFACE: &str = "org.maliit.Server.Address";
const SERVER_PROPERTY: &str = "address";
const MALIIT_PATH: &str = "/com/meego/inputmethod/uiserver1";
const MALIIT_IFACE: &str = "com.meego.inputmethod.uiserver1";
const CONTEXT_PATH: &str = "/com/meego/inputmethod/inputcontext";
const CONTEXT_IFACE: &str = "com.meego.inputmethod.inputcontext1";

const CONNECT_TIMEOUT: Duration = Duration::from_millis(800);
const RPC_TIMEOUT: Duration = Duration::from_secs(2);
const CONNECT_RETRY: Duration = Duration::from_millis(500);

/// Spawns the Maliit worker thread; returns `(command sender, event receiver)`.
pub(crate) fn spawn() -> Option<(WakeSender<MaliitCommand>, WakeReceiver<MaliitEvent>)> {
    let (cmd_tx, cmd_rx) = rune_dbus::wake_channel().ok()?;
    let (evt_tx, evt_rx) = rune_dbus::wake_channel().ok()?;
    std::thread::Builder::new()
        .name("rune-maliit-ime".into())
        .spawn(move || run(cmd_rx, evt_tx))
        .ok()?;
    Some((cmd_tx, evt_rx))
}

enum Link {
    Disconnected { retry_at: Option<rune_core::time::Instant> },
    Connected(Connection),
}

struct Worker {
    machine: MaliitMachine,
    incoming: Arc<Mutex<VecDeque<InputEvent>>>,
    evt_tx: WakeSender<MaliitEvent>,
    desired: Option<MaliitTarget>,
    link: Link,
}

impl Worker {
    fn new(evt_tx: WakeSender<MaliitEvent>) -> Self {
        Self {
            machine: MaliitMachine::new(),
            incoming: Arc::new(Mutex::new(VecDeque::new())),
            evt_tx,
            desired: None,
            link: Link::Disconnected { retry_at: None },
        }
    }

    fn resume_deadline(&self) -> Option<rune_core::time::Instant> {
        let Link::Disconnected { retry_at } = &self.link else { return None };
        self.desired.as_ref()?;
        let current = now();
        Some(retry_at.filter(|at| *at > current).unwrap_or(current))
    }

    fn maybe_connect(&mut self) {
        let Link::Disconnected { retry_at } = &self.link else { return };
        if self.desired.is_none() || retry_at.is_some_and(|at| at > now()) {
            return;
        }
        if let Some(conn) = connect_maliit() {
            conn.serve_at(CONTEXT_PATH, InputContext::new(Arc::clone(&self.incoming)));
            self.link = Link::Connected(conn);
            self.apply_desired();
        } else {
            self.link = Link::Disconnected { retry_at: now().checked_add(CONNECT_RETRY) };
        }
    }

    fn apply_desired(&mut self) {
        if !matches!(self.link, Link::Connected(_)) {
            return;
        }
        let effects = self.machine.step(InputEvent::Sync(self.desired.clone()));
        self.apply_effects(effects);
    }

    fn drain_incoming(&mut self) {
        loop {
            let next = { self.incoming.lock().unwrap().pop_front() };
            let Some(event) = next else { break };
            let effects = self.machine.step(event);
            self.apply_effects(effects);
            if !matches!(self.link, Link::Connected(_)) {
                break;
            }
        }
    }

    fn apply_effects(&mut self, effects: Vec<Effect>) {
        let mut failed = false;
        for effect in effects {
            match effect {
                Effect::Event(window_id, event) => {
                    if self.evt_tx.send(MaliitEvent::Window { window_id, event }).is_err() {
                        // Main event loop already exited.
                    }
                }
                Effect::KeyboardArea { window_id, area } => {
                    if self.evt_tx.send(MaliitEvent::KeyboardArea { window_id, area }).is_err() {
                        // Main event loop already exited.
                    }
                }
                Effect::Call(call) => {
                    if failed {
                        continue;
                    }
                    if let Link::Connected(conn) = &self.link
                        && execute_call(conn, &call).is_err()
                    {
                        failed = true;
                    }
                }
            }
        }
        if failed {
            self.drop_link();
        }
    }

    fn drop_link(&mut self) {
        if !matches!(self.link, Link::Connected(_)) {
            return;
        }
        self.link = Link::Disconnected { retry_at: now().checked_add(CONNECT_RETRY) };
        self.incoming.lock().unwrap().clear();
        let effects = self.machine.step(InputEvent::Disconnected);
        self.apply_effects(effects);
    }
}

fn run(cmd_rx: WakeReceiver<MaliitCommand>, evt_tx: WakeSender<MaliitEvent>) {
    let mut worker = Worker::new(evt_tx);
    loop {
        cmd_rx.clear_wakeup();
        let mut closed = false;
        let mut processed = 0usize;
        for _ in 0..64 {
            match cmd_rx.try_recv() {
                TryRecv::Item(MaliitCommand::Sync(target)) => {
                    processed += 1;
                    worker.desired = target;
                    worker.apply_desired();
                }
                TryRecv::Empty => break,
                TryRecv::Closed => {
                    closed = true;
                    break;
                }
            }
        }
        if processed == 64 {
            cmd_rx.rearm_wakeup();
        }
        if closed {
            break;
        }
        worker.maybe_connect();
        worker.drain_incoming();

        let deadline = worker.resume_deadline();
        let mut conn_readable = false;
        let mut wake = false;
        let poll_result = match &worker.link {
            Link::Connected(conn) => {
                let mut sources =
                    [PollSource::read(conn.as_fd()), PollSource::read(cmd_rx.as_fd())];
                match poll_until(&mut sources, deadline) {
                    Ok(ready) => {
                        conn_readable = ready && sources[0].is_readable();
                        wake = ready && sources[1].is_readable();
                        Ok(())
                    }
                    Err(err) => Err(err),
                }
            }
            Link::Disconnected { .. } => {
                let mut sources = [PollSource::read(cmd_rx.as_fd())];
                match poll_until(&mut sources, deadline) {
                    Ok(ready) => {
                        wake = ready && sources[0].is_readable();
                        Ok(())
                    }
                    Err(err) => Err(err),
                }
            }
        };
        if poll_result.is_err() {
            break;
        }
        if wake {
            cmd_rx.clear_wakeup();
        }
        if conn_readable {
            let failed = match &worker.link {
                Link::Connected(conn) => conn.pump_incoming().is_err(),
                Link::Disconnected { .. } => false,
            };
            if failed {
                worker.drop_link();
            } else {
                worker.drain_incoming();
            }
        }
    }
    let was_active = worker.machine.is_active();
    let effects = worker.machine.step(InputEvent::Disconnected);
    worker.apply_effects(effects);
    let old_link = std::mem::replace(
        &mut worker.link,
        Link::Disconnected { retry_at: None },
    );
    if let Link::Connected(conn) = old_link
        && was_active
        && execute_call(&conn, &ServerCall::Hide).is_err()
    {
        // Best-effort hide while shutting down.
    }
}

fn connect_maliit() -> Option<Connection> {
    if let Ok(bus) = Connection::session_timeout(CONNECT_TIMEOUT) {
        if let Ok(address) = bus.get_property::<String>(
            SERVER_DEST,
            SERVER_OBJ,
            SERVER_IFACE,
            SERVER_PROPERTY,
            CONNECT_TIMEOUT,
        ) {
            if !address.is_empty() {
                if let Ok(conn) = Connection::connect_peer_address(&address, CONNECT_TIMEOUT) {
                    return Some(conn);
                }
            }
        }
    }
    // Sandboxes may hide org.maliit.server behind a filtered session bus; the private socket
    // path under the runtime directory is stable and accessible directly when running as the
    // same user as maliit-server.
    let runtime = rune_core::env::var("XDG_RUNTIME_DIR").filter(|dir| !dir.is_empty())?;
    let address = format!("unix:path={}/maliit-server/dbus-socket", runtime.trim_end_matches('/'));
    Connection::connect_peer_address(&address, CONNECT_TIMEOUT).ok()
}

fn execute_call(conn: &Connection, call: &ServerCall) -> Result<(), Error> {
    let dest = None;
    let iface = Some(MALIIT_IFACE);
    match call {
        ServerCall::Activate => {
            conn.call::<_, ()>(dest, MALIIT_PATH, iface, "activateContext", &(), RPC_TIMEOUT)
        }
        ServerCall::Show => {
            conn.call::<_, ()>(dest, MALIIT_PATH, iface, "showInputMethod", &(), RPC_TIMEOUT)
        }
        ServerCall::Hide => {
            conn.call::<_, ()>(dest, MALIIT_PATH, iface, "hideInputMethod", &(), RPC_TIMEOUT)
        }
        ServerCall::Reset => {
            conn.call::<_, ()>(dest, MALIIT_PATH, iface, "reset", &(), RPC_TIMEOUT)
        }
        ServerCall::UpdateWidget { info, focus_changed } => conn.call::<_, ()>(
            dest,
            MALIIT_PATH,
            iface,
            "updateWidgetInformation",
            &(info.clone(), *focus_changed),
            RPC_TIMEOUT,
        ),
    }
}

struct InputContext {
    incoming: Arc<Mutex<VecDeque<InputEvent>>>,
}

impl InputContext {
    fn new(incoming: Arc<Mutex<VecDeque<InputEvent>>>) -> Self {
        Self { incoming }
    }

    fn push(&self, event: InputEvent) {
        self.incoming.lock().unwrap().push_back(event);
    }
}

impl Interface for InputContext {
    fn name(&self) -> &'static str {
        CONTEXT_IFACE
    }

    fn expected_method_signature(&self, member: &str) -> Option<&'static str> {
        match member {
            "activationLostEvent" | "imInitiatedHide" | "preeditRectangle" | "selection" => {
                Some("")
            }
            "commitString" => Some("siii"),
            "updatePreedit" => Some("sa(iii)iii"),
            "keyEvent" => Some("iiisbiy"),
            "updateInputMethodArea" => Some("iiii"),
            "setGlobalCorrectionEnabled" | "setRedirectKeys" | "setDetectableAutoRepeat" => {
                Some("b")
            }
            "setSelection" => Some("ii"),
            "setLanguage" => Some("s"),
            "notifyExtendedAttributeChanged" => Some("isssv"),
            "pluginSettingsLoaded" => Some("a(sssia(ssibva{sv}))"),
            _ => None,
        }
    }

    fn call(
        &self,
        _ctx: &CallContext<'_>,
        member: &str,
        args: &mut Decoder<'_>,
    ) -> fdo::Result<EncodedBody> {
        match member {
            "activationLostEvent" => {
                self.push(InputEvent::ActivationLost);
                Ok(EncodedBody::empty())
            }
            "imInitiatedHide" => {
                self.push(InputEvent::Hide);
                Ok(EncodedBody::empty())
            }
            "commitString" => {
                // Rune's `Ime::Commit` replaces the selected range only; the software keyboard
                // sends plain commits/backspace key events, so surrogate replacement bounds are
                // intentionally not translated here.
                let (text, _replace_start, _replace_len, _cursor): (String, i32, i32, i32) =
                    DbusDecode::decode(args)?;
                self.push(InputEvent::Commit(text));
                Ok(EncodedBody::empty())
            }
            "updatePreedit" => {
                let (text, _formats, _replace_start, _replace_len, cursor): (
                    String,
                    Vec<(i32, i32, i32)>,
                    i32,
                    i32,
                    i32,
                ) = DbusDecode::decode(args)?;
                let cursor = utf16_cursor_range(&text, cursor);
                self.push(InputEvent::Preedit(text, cursor));
                Ok(EncodedBody::empty())
            }
            "keyEvent" => {
                let (key_type, key, _modifiers, text, auto_repeat, _count, request_type): (
                    i32,
                    i32,
                    i32,
                    String,
                    bool,
                    i32,
                    u8,
                ) = DbusDecode::decode(args)?;
                // Maliit::EventRequestSignalOnly = 1: apps that do not receive QKeyEvent must
                // skip key delivery for that request type.
                if request_type != 1
                    && let Some(event) = qt_key_event(key_type, key, &text, auto_repeat)
                {
                    self.push(InputEvent::Key(event));
                }
                Ok(EncodedBody::empty())
            }
            "updateInputMethodArea" => {
                let (x, y, width, height): (i32, i32, i32, i32) = DbusDecode::decode(args)?;
                self.push(InputEvent::Area { x, y, width, height });
                Ok(EncodedBody::empty())
            }
            "setGlobalCorrectionEnabled" | "setRedirectKeys" | "setDetectableAutoRepeat" => {
                let _: bool = DbusDecode::decode(args)?;
                Ok(EncodedBody::empty())
            }
            "setSelection" => {
                let _: (i32, i32) = DbusDecode::decode(args)?;
                Ok(EncodedBody::empty())
            }
            "setLanguage" => {
                let _: String = DbusDecode::decode(args)?;
                Ok(EncodedBody::empty())
            }
            "notifyExtendedAttributeChanged" => {
                let _: (i32, String, String, String, Value) = DbusDecode::decode(args)?;
                Ok(EncodedBody::empty())
            }
            "preeditRectangle" => {
                Ok(EncodedBody::encode(&(false, 0i32, 0i32, 0i32, 0i32))?)
            }
            "selection" => Ok(EncodedBody::encode(&(false, String::new()))?),
            "pluginSettingsLoaded" => {
                let _: Vec<(
                    String,
                    String,
                    String,
                    i32,
                    Vec<(String, String, i32, bool, Value, VarDict)>,
                )> = DbusDecode::decode(args)?;
                Ok(EncodedBody::empty())
            }
            other => Err(MethodError::unknown_method(other)),
        }
    }
}
