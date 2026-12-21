use super::{cutout_from_keys, resolve_safe_area, Cutout};

#[test]
fn resolve_safe_area_divides_cutout_by_window_scale() {
    assert_eq!(resolve_safe_area(80, 0, 1.0), [80.0, 0.0, 0.0, 0.0]);
    assert_eq!(resolve_safe_area(80, 0, 2.0), [40.0, 0.0, 0.0, 0.0]);
    assert_eq!(resolve_safe_area(0, 0, 1.0), [0.0, 0.0, 0.0, 0.0]);
}

#[test]
fn resolve_safe_area_clamps_negative_and_adds_y_offset() {
    assert_eq!(resolve_safe_area(-10, -5, 1.0), [0.0, 0.0, 0.0, 0.0]);
    assert_eq!(resolve_safe_area(-10, 12, 1.0), [2.0, 0.0, 0.0, 0.0]);
    assert_eq!(resolve_safe_area(80, 12, 1.0), [92.0, 0.0, 0.0, 0.0]);
    assert_eq!(resolve_safe_area(80, -10, 1.0), [70.0, 0.0, 0.0, 0.0]);
    assert_eq!(resolve_safe_area(80, 12, 2.0), [46.0, 0.0, 0.0, 0.0]);
}

#[test]
fn resolve_safe_area_falls_back_to_unit_scale_for_invalid_scale() {
    for scale in [0.0, -1.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert_eq!(resolve_safe_area(80, 0, scale), [80.0, 0.0, 0.0, 0.0], "scale {scale:?}");
    }
}

#[test]
fn cutout_from_keys_requires_height_and_defaults_missing_fields_to_zero() {
    assert_eq!(cutout_from_keys(None, Some(63), Some(31), Some(0)), None);
    assert_eq!(
        cutout_from_keys(Some(80), None, None, None),
        Some(Cutout { height: 80, width: 0, x: 0, y: 0 })
    );
    assert_eq!(
        cutout_from_keys(Some(80), Some(63), Some(31), Some(0)),
        Some(Cutout { height: 80, width: 63, x: 31, y: 0 })
    );
}
