//! Aurora OS `OpenURI` intent calls through RuntimeManager's D-Bus API.

use std::time::Duration;

use rune_dbus::{Connection, Value, VarDict};

const DESTINATION: &str = "ru.omp.RuntimeManager";
const OBJECT_PATH: &str = "/ru/omp/RuntimeManager/Intents1";
const INTERFACE: &str = "ru.omp.RuntimeManager.Intents1";
const INVOKE_INTENT: &str = "InvokeIntent";
const INTENT_OPEN_URI: &str = "OpenURI";

/// Invokes the Aurora `OpenURI` intent with `uri`. The D-Bus body is `sa{sv}a{sv}`:
/// intent name, hints, and request data (`uri`).
pub(crate) fn invoke_open_uri(uri: &str, timeout: Duration) -> Result<(), String> {
    let conn = Connection::session_timeout(timeout).map_err(|e| e.to_string())?;
    let body = open_uri_call_body(uri);
    let result = conn
        .call_message_with_options(
            Some(DESTINATION),
            OBJECT_PATH,
            Some(INTERFACE),
            INVOKE_INTENT,
            &body,
            timeout,
            None,
            false,
        )
        .map(|_| ())
        .map_err(|e| e.to_string());
    conn.close();
    result
}

pub(crate) fn open_uri_call_body(uri: &str) -> (&'static str, VarDict, VarDict) {
    let hints = VarDict::new();
    let mut request = VarDict::new();
    request.insert("uri".to_owned(), Value::from(uri));
    (INTENT_OPEN_URI, hints, request)
}

#[cfg(test)]
#[path = "aurora_intent_tests.rs"]
mod tests;
