//! Aurora OS specifics for the additive `wl_shell` window path (no `xdg_wm_base` on
//! Lipstick/QtWayland): full-output initial size, portrait content orientation, and hiding the
//! system status bar overlay. Non-Aurora Linux and the `xdg_wm_base` path are untouched.

use crate::dpi::LogicalSize;
use crate::platform::wayland::WaylandOutputSnapshot;

/// Encodes a `QDataStream` `QVariant(bool)` payload for `qt_extended_surface.update_generic_property`:
/// 4-byte big-endian type id (`1` = bool), 1 byte is-null (`0`), 1 byte value (`0`/`1`).
///
/// Verified on the AuroraOS-5.2.0.180 x86_64 emulator (2026-12-19):
/// `[0, 0, 0, 1, 0, 1]` shows the system status bar overlay and `[0, 0, 0, 1, 0, 0]` hides it so
/// the app fills the whole screen without the system overlay.
#[cfg_attr(not(any(test, feature = "wayland-full")), allow(dead_code))]
pub(crate) const fn qvariant_bool_payload(value: bool) -> [u8; 6] {
    [0, 0, 0, 1, 0, if value { 1 } else { 0 }]
}

/// `STATUSBAR_VISIBLE = false` payload: full-screen app without the system status bar overlay.
#[cfg_attr(not(any(test, feature = "wayland-full")), allow(dead_code))]
pub(crate) const STATUSBAR_VISIBLE_VALUE: [u8; 6] = qvariant_bool_payload(false);

/// `wl_shell_surface` role requested at window creation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WlShellMode {
    Toplevel,
    Maximized,
    Fullscreen,
}

/// Chooses the `wl_shell_surface` role: fullscreen takes precedence over maximized, otherwise the
/// window stays a regular toplevel (on Aurora it is sized to the full output but not flagged as
/// maximized or fullscreen).
pub(crate) const fn wl_shell_mode(fullscreen: bool, maximized: bool) -> WlShellMode {
    if fullscreen {
        WlShellMode::Fullscreen
    } else if maximized {
        WlShellMode::Maximized
    } else {
        WlShellMode::Toplevel
    }
}

/// Converts a committed `wl_output` snapshot into logical output size.
///
/// Uses the physical mode size, applying 90°/270° `wl_output.transform` axis swaps and dividing by
/// the output scale; falls back to `zxdg_output_v1` `logical_size` when no positive physical mode
/// is reported. Returns `None` for invalid/zero sizes.
pub(crate) fn output_logical_size(snapshot: &WaylandOutputSnapshot) -> Option<LogicalSize<u32>> {
    let (mut width, mut height) = snapshot.physical_size;
    if width <= 0 || height <= 0 {
        let (logical_width, logical_height) = snapshot.logical_size?;
        if logical_width <= 0 || logical_height <= 0 {
            return None;
        }
        return Some(LogicalSize::new(
            logical_width as u32,
            logical_height as u32,
        ));
    }
    // Transforms 1/3/5/7 rotate by 90°/270° and swap output axes.
    if snapshot.transform % 2 == 1 {
        std::mem::swap(&mut width, &mut height);
    }
    let scale = f64::from(snapshot.scale_factor.max(1));
    let logical_width = (f64::from(width) / scale).round().max(1.0) as u32;
    let logical_height = (f64::from(height) / scale).round().max(1.0) as u32;
    Some(LogicalSize::new(logical_width, logical_height))
}

/// Picks the largest valid output (by logical area) from committed monitor snapshots, or `None`
/// when no monitor reports a usable size (callers then keep the previous attributes size).
pub(crate) fn largest_output_size(
    snapshots: impl IntoIterator<Item = WaylandOutputSnapshot>,
) -> Option<LogicalSize<u32>> {
    snapshots
        .into_iter()
        .filter_map(|snapshot| output_logical_size(&snapshot))
        .max_by_key(|size| u64::from(size.width) * u64::from(size.height))
}

/// Resolves the initial logical size for a `wl_shell` window.
///
/// On Aurora OS the window starts at the full monitor logical size (regular toplevel, maximized,
/// and fullscreen alike) so the first buffer matches the screen; without an Aurora flag or a
/// monitor size, the requested size is used unchanged (clamped to non-zero).
pub(crate) fn wl_shell_initial_size(
    aurora: bool,
    monitor_size: Option<LogicalSize<u32>>,
    requested_size: LogicalSize<u32>,
) -> LogicalSize<u32> {
    let chosen = monitor_size
        .filter(|_| aurora)
        .unwrap_or(requested_size);
    LogicalSize::new(chosen.width.max(1), chosen.height.max(1))
}

/// Sends Aurora `qt_extended_surface` requests: portrait content orientation and hidden system
/// status bar overlay. Call right after creating the extension object and before the first
/// `wl_surface.commit()`.
#[cfg(feature = "wayland-full")]
pub(crate) fn configure_qt_extended_surface(
    ext: &rune_wayland::qt::surface_extension::client::qt_extended_surface::QtExtendedSurface,
) {
    use rune_wayland::qt::surface_extension::client::qt_extended_surface::Orientation;
    // Portrait content orientation, matching `Orientation=Portrait` in Aurora `.desktop` files.
    ext.set_content_orientation_mask(Orientation::PortraitOrientation as i32);
    ext.update_generic_property(
        "STATUSBAR_VISIBLE".to_owned(),
        STATUSBAR_VISIBLE_VALUE.to_vec(),
    );
}
