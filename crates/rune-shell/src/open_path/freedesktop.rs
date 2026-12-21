use std::path::Path;

#[cfg(all(target_os = "linux", feature = "dbus"))]
use super::{file_uri_from_bytes, percent_encode_path_bytes};
use super::{OpenPathError, OpenWithReply, OpenWithRequest, PathAction, PathRequest, resolve_path, reveal_fallback_target, spawn_application, xdg_open_arg};

#[cfg(all(target_os = "linux", feature = "dbus"))]
#[doc(hidden)] pub fn dispatch_native(request: PathRequest) -> Result<(), OpenPathError> {
    crate::platform::portal::spawn(move || run_linux_portal(request))
        .map_err(OpenPathError::Failed)
}

#[cfg(all(target_os = "linux", feature = "dbus"))]
fn run_linux_portal(request: PathRequest) {
    use std::os::unix::ffi::OsStrExt;
    use std::time::Duration;
    use rune_dbus::Connection;

    const RPC_TIMEOUT: Duration = Duration::from_secs(30);
    let verb = request.action.verb();
    let resolved = resolve_path(&request.path);
    let display = resolved.display().to_string();

    if crate::env::running_on_aurora() {
        let result = aurora_uri(&resolved, request.action, resolved.is_dir())
            .ok_or_else(|| "path cannot be encoded as a file URI".to_owned())
            .and_then(|uri| crate::aurora_intent::invoke_open_uri(&uri, RPC_TIMEOUT));
        if let Err(msg) = result {
            eprintln!("rune: {verb}({display}): {msg}");
        }
        return;
    }

    let conn = Connection::session_timeout(RPC_TIMEOUT).ok();

    match request.action {
        PathAction::Open => {
            if let Some(conn) = conn {
                crate::platform::portal::register_app_id(&conn);
                match open_uri_portal(&conn, &resolved, "OpenFile", RPC_TIMEOUT) {
                    PortalStep::Done => { conn.close(); return; }
                    PortalStep::Failed(msg) => {
                        conn.close();
                        eprintln!("rune: {verb}({display}): {msg}");
                        return;
                    }
                    PortalStep::Fallback => { conn.close(); }
                }
            }
            if let Err(e) = spawn_xdg_open(&resolved) {
                eprintln!("rune: {verb}({display}): {e}");
            }
        }
        PathAction::Reveal => {
            if let Some(conn) = conn {
                if let Some(uri) = file_uri_from_bytes(resolved.as_os_str().as_bytes()) {
                    let uris = [uri.as_str()];
                    let showed = conn.call::<_, ()>(
                        Some("org.freedesktop.FileManager1"),
                        "/org/freedesktop/FileManager1",
                        Some("org.freedesktop.FileManager1"),
                        "ShowItems",
                        &(&uris[..], ""),
                        RPC_TIMEOUT,
                    );
                    if showed.is_ok() {
                        conn.close();
                        return;
                    }
                }
                crate::platform::portal::register_app_id(&conn);
                match open_uri_portal(&conn, &resolved, "OpenDirectory", RPC_TIMEOUT) {
                    PortalStep::Done => { conn.close(); return; }
                    PortalStep::Failed(msg) => {
                        conn.close();
                        eprintln!("rune: {verb}({display}): {msg}");
                        return;
                    }
                    PortalStep::Fallback => { conn.close(); }
                }
            }
            let target = reveal_fallback_target(&resolved);
            if let Err(e) = spawn_xdg_open(&target) {
                eprintln!("rune: {verb}({display}): {e}");
            }
        }
    }
}

/// Aurora file manager URI scheme that opens a directory; its QML `OpenURI` handler decodes the
/// percent-encoded absolute path after `?`.
#[cfg(all(target_os = "linux", feature = "dbus"))]
const AURORA_FILEMANAGER_OPEN_DIRECTORY: &str = "aurora-ru.omp.filemanager:openDirectory?";

#[cfg(all(target_os = "linux", feature = "dbus"))]
pub(crate) fn aurora_uri(path: &Path, action: PathAction, is_dir: bool) -> Option<String> {
    use std::os::unix::ffi::OsStrExt;

    let target = match action {
        PathAction::Open => path.to_path_buf(),
        PathAction::Reveal if is_dir => path.to_path_buf(),
        PathAction::Reveal => reveal_fallback_target(path),
    };
    // Reveal of a file targets its parent directory, so both reveal and open of a directory
    // must use the file manager's openDirectory URI; only opening a file stays file://.
    let target_is_dir = is_dir || matches!(action, PathAction::Reveal);
    let bytes = target.as_os_str().as_bytes();
    if target_is_dir {
        if !bytes.starts_with(b"/") || bytes.contains(&0) {
            return None;
        }
        let encoded = percent_encode_path_bytes(bytes);
        let mut out = String::with_capacity(AURORA_FILEMANAGER_OPEN_DIRECTORY.len() + encoded.len());
        out.push_str(AURORA_FILEMANAGER_OPEN_DIRECTORY);
        out.push_str(&encoded);
        return Some(out);
    }
    file_uri_from_bytes(bytes)
}

#[cfg(all(target_os = "linux", feature = "dbus"))]
enum PortalStep {
    Done,
    Fallback,
    Failed(String),
}

#[cfg(all(target_os = "linux", feature = "dbus"))]
fn open_uri_portal(
    conn: &rune_dbus::Connection,
    path: &Path,
    method: &str,
    rpc_timeout: std::time::Duration,
) -> PortalStep {
    use std::collections::HashMap;
    use std::os::fd::AsFd;
    use rune_dbus::Value;
    use crate::platform::portal::{self, RequestError, RequestTimeouts};

    let file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return PortalStep::Failed(e.to_string()),
        Err(_) => return PortalStep::Fallback,
    };
    let token = portal::next_token("open_path");
    let options = HashMap::from([("handle_token", Value::from(token.as_str()))]);
    let body = ("", file.as_fd(), options);
    match portal::request(
        conn,
        "org.freedesktop.portal.OpenURI",
        &token,
        method,
        &body,
        RequestTimeouts { rpc: rpc_timeout, response: None },
        None,
    ) {
        // Status 0 = opened, 1 = user cancelled app chooser, 2 = ended otherwise.
        Ok((0..=2, _)) => PortalStep::Done,
        Ok((status, _)) => PortalStep::Failed(format!("OpenURI portal response {status}")),
        Err(RequestError::Unavailable) => PortalStep::Fallback,
        Err(RequestError::Dbus(e)) if portal::is_unavailable(&e) => PortalStep::Fallback,
        Err(RequestError::Dbus(e)) => PortalStep::Failed(e.to_string()),
        Err(RequestError::TimedOut) => PortalStep::Failed("OpenURI portal timed out".into()),
        Err(RequestError::Disconnected) => PortalStep::Failed("OpenURI portal disconnected".into()),
        Err(RequestError::Cancelled) => PortalStep::Done,
    }
}

#[cfg(not(all(target_os = "linux", feature = "dbus")))]
#[doc(hidden)] pub fn dispatch_native(request: PathRequest) -> Result<(), OpenPathError> {
    use std::sync::{OnceLock, mpsc};
    static WORKER: OnceLock<Result<mpsc::Sender<PathRequest>, String>> = OnceLock::new();
    let tx = WORKER
        .get_or_init(|| {
            let (tx, rx) = mpsc::channel::<PathRequest>();
            std::thread::Builder::new()
                .name("rune-open-path".into())
                .spawn(move || {
                    while let Ok(req) = rx.recv() {
                        let verb = req.action.verb();
                        let resolved = resolve_path(&req.path);
                        let target = match req.action {
                            PathAction::Open => resolved.clone(),
                            PathAction::Reveal => reveal_fallback_target(&resolved),
                        };
                        if let Err(e) = spawn_xdg_open(&target) {
                            eprintln!("rune: {verb}({}): {e}", resolved.display());
                        }
                    }
                })
                .map_err(|e| e.to_string())?;
            Ok(tx)
        })
        .as_ref()
        .map_err(|e| OpenPathError::Failed(e.clone()))?;
    tx.send(request).map_err(|_| OpenPathError::Failed("open_path worker stopped".into()))
}

#[doc(hidden)] pub fn dispatch_open_with_native(
    request: OpenWithRequest,
    on_done: Option<OpenWithReply>,
) -> Result<(), OpenPathError> {
    use std::sync::{OnceLock, mpsc};
    type OpenWithJob = (OpenWithRequest, Option<OpenWithReply>);
    static WORKER: OnceLock<Result<mpsc::Sender<OpenWithJob>, String>> = OnceLock::new();
    let tx = WORKER
        .get_or_init(|| {
            let (tx, rx) = mpsc::channel::<OpenWithJob>();
            std::thread::Builder::new()
                .name("rune-open-with".into())
                .spawn(move || {
                    while let Ok((req, on_done)) = rx.recv() {
                        let app = req.application.display().to_string();
                        let res = spawn_application(&req);
                        if let Err(ref e) = res {
                            eprintln!("rune: open_paths_with({app}): {e}");
                        }
                        if let Some(done) = on_done {
                            done.send(res);
                        }
                    }
                })
                .map_err(|e| e.to_string())?;
            Ok(tx)
        })
        .as_ref()
        .map_err(|e| OpenPathError::Failed(e.clone()))?;
    tx.send((request, on_done))
        .map_err(|_| OpenPathError::Failed("open_paths_with worker stopped".into()))
}

fn spawn_xdg_open(path: &Path) -> Result<(), OpenPathError> {
    let arg = xdg_open_arg(path);
    let mut child = std::process::Command::new("xdg-open")
        .arg(arg)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|e| OpenPathError::Failed(e.to_string()))?;
    // Reap the child so it does not linger as a zombie.
    std::thread::spawn(move || { child.wait().ok(); });
    Ok(())
}
