//! Unit tests for Aurora OS `wl_shell` window helpers (monitor size selection, mode decision,
//! initial size, and `qt_extended_surface` QVariant payload bytes).

use crate::dpi::LogicalSize;
use crate::platform::wayland::WaylandOutputSnapshot;

use super::aurora::{
    STATUSBAR_VISIBLE_VALUE, WlShellMode, largest_output_size, output_logical_size,
    qvariant_bool_payload, wl_shell_initial_size, wl_shell_mode,
};

fn snapshot(
    global_name: u32,
    physical_size: (i32, i32),
    logical_size: Option<(i32, i32)>,
    scale_factor: i32,
    transform: u8,
) -> WaylandOutputSnapshot {
    WaylandOutputSnapshot {
        global_name,
        physical_position: (0, 0),
        physical_size,
        logical_position: None,
        logical_size,
        scale_factor,
        transform,
        refresh_millihertz: 60_000,
    }
}

#[test]
fn output_logical_size_applies_transform_and_scale_with_logical_fallback() {
    // Reference emulator output: 720x1600 at scale 1, transform 0.
    let aurora = snapshot(1, (720, 1600), None, 1, 0);
    assert_eq!(output_logical_size(&aurora), Some(LogicalSize::new(720, 1600)));

    // 90°/270° transforms (1, 3, 5, 7) swap physical axes; 180° transforms (2, 4, 6) do not.
    assert_eq!(
        output_logical_size(&snapshot(1, (1600, 720), None, 1, 1)),
        Some(LogicalSize::new(720, 1600))
    );
    assert_eq!(
        output_logical_size(&snapshot(1, (1600, 720), None, 1, 2)),
        Some(LogicalSize::new(1600, 720))
    );
    assert_eq!(
        output_logical_size(&snapshot(1, (1600, 720), None, 1, 3)),
        Some(LogicalSize::new(720, 1600))
    );
    assert_eq!(
        output_logical_size(&snapshot(1, (1600, 720), None, 1, 5)),
        Some(LogicalSize::new(720, 1600))
    );
    assert_eq!(
        output_logical_size(&snapshot(1, (1600, 720), None, 1, 6)),
        Some(LogicalSize::new(1600, 720))
    );
    assert_eq!(
        output_logical_size(&snapshot(1, (1600, 720), None, 1, 7)),
        Some(LogicalSize::new(720, 1600))
    );

    // Logical size is physical mode / scale (after transform).
    assert_eq!(
        output_logical_size(&snapshot(1, (1440, 3200), None, 2, 0)),
        Some(LogicalSize::new(720, 1600))
    );
    assert_eq!(
        output_logical_size(&snapshot(1, (3200, 1440), None, 2, 1)),
        Some(LogicalSize::new(720, 1600))
    );

    // Missing/invalid physical mode falls back to zxdg_output_v1 logical_size.
    assert_eq!(
        output_logical_size(&snapshot(1, (0, 0), Some((720, 1600)), 1, 0)),
        Some(LogicalSize::new(720, 1600))
    );
    assert_eq!(
        output_logical_size(&snapshot(1, (0, 0), Some((0, 1600)), 1, 0)),
        None
    );
    assert_eq!(output_logical_size(&snapshot(1, (0, 0), None, 1, 0)), None);
    assert_eq!(output_logical_size(&snapshot(1, (-10, 100), None, 1, 0)), None);
    // Non-positive scale is treated as scale 1.
    assert_eq!(
        output_logical_size(&snapshot(1, (720, 1600), None, 0, 0)),
        Some(LogicalSize::new(720, 1600))
    );
}

#[test]
fn largest_output_size_picks_largest_valid_output() {
    assert_eq!(largest_output_size(std::iter::empty()), None);

    let small = snapshot(1, (800, 600), None, 1, 0);
    let phone = snapshot(2, (720, 1600), None, 1, 0);
    assert_eq!(
        largest_output_size([small, phone]),
        Some(LogicalSize::new(720, 1600))
    );
    assert_eq!(
        largest_output_size([phone, small]),
        Some(LogicalSize::new(720, 1600))
    );

    // Invalid outputs are ignored; valid output wins even if invalid ones are larger.
    let invalid = snapshot(3, (0, 0), Some((0, 0)), 1, 0);
    let valid = snapshot(4, (720, 1600), None, 1, 0);
    assert_eq!(
        largest_output_size([invalid, valid]),
        Some(LogicalSize::new(720, 1600))
    );
    assert_eq!(
        largest_output_size([snapshot(5, (0, 0), None, 1, 0)]),
        None
    );
}

#[test]
fn wl_shell_mode_prefers_fullscreen_then_maximized_and_keeps_normal_toplevel() {
    assert_eq!(wl_shell_mode(false, false), WlShellMode::Toplevel);
    assert_eq!(wl_shell_mode(false, true), WlShellMode::Maximized);
    assert_eq!(wl_shell_mode(true, false), WlShellMode::Fullscreen);
    assert_eq!(wl_shell_mode(true, true), WlShellMode::Fullscreen);
}

#[test]
fn wl_shell_initial_size_uses_monitor_only_on_aurora_and_falls_back_without_one() {
    let monitor = LogicalSize::new(720, 1600);
    let requested = LogicalSize::new(800, 600);

    // Aurora: normal window opens full-output sized via monitor size (no maximize/fullscreen flag),
    // and fullscreen/maximized windows get the same initial size.
    assert_eq!(
        wl_shell_initial_size(true, Some(monitor), requested),
        monitor
    );
    // Aurora without a monitor size keeps the previous requested size.
    assert_eq!(wl_shell_initial_size(true, None, requested), requested);
    // Non-Aurora keeps the requested size even if a monitor is reported.
    assert_eq!(
        wl_shell_initial_size(false, Some(monitor), requested),
        requested
    );
    // Zero dimensions stay non-zero as before.
    assert_eq!(
        wl_shell_initial_size(true, Some(LogicalSize::new(0, 0)), requested),
        LogicalSize::new(1, 1)
    );
    assert_eq!(
        wl_shell_initial_size(false, None, LogicalSize::new(0, 0)),
        LogicalSize::new(1, 1)
    );
}

#[test]
fn statusbar_visible_false_uses_qvariant_bool_false_bytes() {
    // QVariant(bool) QDataStream payload: big-endian type id 1 (bool), is-null 0, value 0/1.
    assert_eq!(qvariant_bool_payload(false), [0, 0, 0, 1, 0, 0]);
    assert_eq!(qvariant_bool_payload(true), [0, 0, 0, 1, 0, 1]);
    assert_eq!(STATUSBAR_VISIBLE_VALUE, [0, 0, 0, 1, 0, 0]);
}

#[cfg(feature = "wayland-full")]
#[test]
fn portrait_orientation_mask_matches_protocol_value() {
    use rune_wayland::qt::surface_extension::client::qt_extended_surface::Orientation;
    assert_eq!(Orientation::PortraitOrientation as i32, 1);
}
