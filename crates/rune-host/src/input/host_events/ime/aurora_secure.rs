//! Aurora OS secure-IME policy: allow the system on-screen keyboard (Maliit) for focused
//! editable single-line secure fields while publishing only `ImePurpose::Password` — no
//! cursor area, surrounding text, or preedit — and routing the resulting commit through the
//! existing mobile secure `Key::Text` path.

use crate::runtime::RuntimeCore;

/// Whether `on_aurora` enables the secure-IME policy for a field classified by
/// `secure_single_line`. Other platforms and ordinary/multiline secure fields stay unchanged.
#[doc(hidden)]
pub fn aurora_secure_ime_policy(on_aurora: bool, secure_single_line: bool) -> bool {
    on_aurora && secure_single_line
}

/// Whether `rt`'s focused input qualifies for Aurora's `ImePurpose::Password` path: an
/// editable single-line secure field on Aurora OS. `ime_sync_step_inner` short-circuits on
/// secure focus so ordinary fields never probe the OS policy; commit interception checks
/// `on_aurora` first for the same reason.
pub(crate) fn aurora_secure_ime_enabled(rt: &RuntimeCore, on_aurora: bool) -> bool {
    aurora_secure_ime_policy(
        on_aurora,
        rt.focused_editable_input()
            .is_some_and(|(_, single_line, secure)| secure && single_line),
    )
}

/// On Linux/Aurora, intercepts a non-empty `Ime::Commit` for a focused editable secure
/// single-line field before `TextEdit::ime` (which ignores IME events on secure fields) and
/// commits it through the mobile `Key::Text` + `InputCause::ImeCommit` path. Returns `None`
/// when handled, or `Some(ime)` to continue with the ordinary routing (including reconversion
/// selections, preedit, and empty commits).
#[cfg(target_os = "linux")]
pub(crate) fn intercept_secure_commit(
    rt: &mut RuntimeCore,
    mut ime: crate::edit::Ime,
    on_aurora: bool,
    has_select: bool,
) -> Option<crate::edit::Ime> {
    if has_select || !on_aurora || !aurora_secure_ime_enabled(rt, on_aurora) {
        return Some(ime);
    }
    if let crate::edit::Ime::Commit(text) = &mut ime
        && !text.is_empty()
    {
        let text = std::mem::take(text);
        rt.commit_secure_text(text);
        return None;
    }
    Some(ime)
}
