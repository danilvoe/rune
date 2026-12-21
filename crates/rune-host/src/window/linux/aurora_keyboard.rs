//! Aurora OS (Maliit) on-screen keyboard inset sync for [`Host`].
//!
//! `rune-window` reports the live Maliit keyboard overlap in logical window points
//! (`Window::ime_keyboard_inset`). On Aurora the host mirrors it into
//! `RuntimeCore::keyboard_inset` with a short ease-out transition; ordinary Linux desktops
//! never call this.

use crate::window::host::Host;

/// Duration of the keyboard inset transition on Aurora, in seconds. `<= 0.0` snaps immediately
/// inside `RuntimeCore::animate_keyboard_inset`.
const AURORA_KB_ANIM_SECS: f32 = 0.18;

/// Upper bound for a reported keyboard inset in logical window points; malformed values above
/// this clamp down.
const AURORA_KB_MAX_INSET_PTS: f32 = 4096.0;

/// Threshold below which an inset change is ignored as noise.
const AURORA_KB_INSET_EPSILON: f32 = 0.01;

/// Sanitizes a keyboard inset reported in logical window points: non-finite or non-positive
/// values become `0.0`, and absurd values clamp to [`AURORA_KB_MAX_INSET_PTS`].
fn sanitize_inset(points: f32) -> f32 {
    if points.is_finite() && points > 0.0 {
        points.min(AURORA_KB_MAX_INSET_PTS)
    } else {
        0.0
    }
}

impl Host {
    /// Mirrors the Maliit on-screen keyboard inset reported by `rune-window` into
    /// `RuntimeCore::keyboard_inset` on Aurora through `RuntimeCore::animate_keyboard_inset`
    /// over [`AURORA_KB_ANIM_SECS`] with `KeyboardCurve::EaseOut`; the runtime dirty-marks the
    /// view, follows the caret and snaps immediately when Reduce Motion is active or the
    /// duration is `<= 0.0`.
    ///
    /// Returns whether the target inset changed (or a windowless reset cleared a non-zero
    /// inset), so the caller can request a redraw.
    #[doc(hidden)]
    pub fn sync_aurora_keyboard_inset(&mut self) -> bool {
        let Some(inset) = self
            .win
            .as_ref()
            .map(|l| sanitize_inset(l.window.ime_keyboard_inset()))
        else {
            // The window is gone: clear any inset carried over from it, including an in-flight
            // animation toward a positive target. A zero duration snaps and marks the runtime
            // dirty.
            let rt = self.app.rt_mut();
            if rt.keyboard_inset() <= 0.0 && rt.keyboard_inset_target() <= 0.0 {
                return false;
            }
            rt.animate_keyboard_inset(0.0, 0.0, crate::KeyboardCurve::EaseOut);
            return true;
        };
        let rt = self.app.rt_mut();
        let settled = if AURORA_KB_ANIM_SECS > 0.0 {
            rt.keyboard_inset_target()
        } else {
            rt.keyboard_inset()
        };
        if (settled - inset).abs() < AURORA_KB_INSET_EPSILON {
            return false;
        }
        rt.animate_keyboard_inset(
            inset,
            AURORA_KB_ANIM_SECS.max(0.0),
            crate::KeyboardCurve::EaseOut,
        );
        true
    }
}
