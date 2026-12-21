//! Wayland window handle (`wl_surface` + either `xdg_surface`/`xdg_toplevel` or the additive
//! `wl_shell_surface` fallback for compositors without `xdg_wm_base`) and [`PlatformWindow`].


#[cfg(feature = "wayland-full")]
use std::sync::{Arc, Mutex};

#[cfg(feature = "wayland-full")]
use rune_core::FxHashMap;
use rune_wayland::backend::ObjectId;
use rune_wayland::protocol::wl_callback::WlCallback;
use rune_wayland::protocol::wl_compositor::WlCompositor;
use rune_wayland::protocol::wl_output::WlOutput;
use rune_wayland::protocol::wl_pointer::WlPointer;
use rune_wayland::protocol::wl_seat::WlSeat;
#[cfg(feature = "wayland-full")]
use rune_wayland::protocol::wl_shm::WlShm;
use rune_wayland::protocol::wl_shell_surface::WlShellSurface;
use rune_wayland::protocol::wl_surface::WlSurface;
#[cfg(feature = "wayland-full")]
use rune_wayland::qt::surface_extension::client::qt_extended_surface::QtExtendedSurface;
use rune_wayland::{Connection, Proxy, QueueHandle};
use rune_wayland::wp::fractional_scale::v1::client::wp_fractional_scale_v1::WpFractionalScaleV1;
#[cfg(feature = "wayland-full")]
use rune_wayland::wp::pointer_constraints::zv1::client::zwp_confined_pointer_v1::ZwpConfinedPointerV1;
#[cfg(feature = "wayland-full")]
use rune_wayland::wp::pointer_constraints::zv1::client::zwp_locked_pointer_v1::ZwpLockedPointerV1;
#[cfg(feature = "wayland-full")]
use rune_wayland::wp::pointer_constraints::zv1::client::zwp_pointer_constraints_v1::ZwpPointerConstraintsV1;
#[cfg(feature = "wayland-full")]
use rune_wayland::wp::pointer_warp::v1::client::wp_pointer_warp_v1::WpPointerWarpV1;
use rune_wayland::wp::viewporter::client::wp_viewport::WpViewport;
use rune_wayland::xdg::activation::v1::client::xdg_activation_v1::XdgActivationV1;
use rune_wayland::xdg::decoration::zv1::client::zxdg_toplevel_decoration_v1::ZxdgToplevelDecorationV1;
use rune_wayland::xdg::shell::client::xdg_surface::XdgSurface;
use rune_wayland::xdg::shell::client::xdg_toplevel::XdgToplevel;
#[cfg(feature = "wayland-full")]
use rune_wayland::xdg::toplevel_icon::v1::client::xdg_toplevel_icon_manager_v1::XdgToplevelIconManagerV1;

use crate::cursor::Cursor;
use crate::dpi::{LogicalPosition, LogicalSize};
#[cfg(feature = "wayland-full")]
use crate::icon::Icon;
#[cfg(feature = "wayland-full")]
use crate::window::{CursorGrabMode, ImePurpose};
use crate::window::{Theme, WindowButtons, WindowId};

#[cfg(feature = "wayland-full")]
use super::super::icon::ToplevelIcon;
use super::super::state::WaylandState;

use super::configure::{
    ActiveTouches, ConfigureOutcome, ConfirmedConfigure, PendingConfigure, XdgDecorationMode,
    XdgSizeConstraintOp, XdgSizeConstraints, clamp_u32_to_xdg_i32, clamp_xdg_extent,
    commit_pending_configure, opaque_region_rects, plan_xdg_size_constraint_ops,
    resolve_resize_bounds, resolve_xdg_size_constraints, xdg_window_geometry,
};

/// Snapshot of an entered pointer's identity, logical position, and latest serials.
#[derive(Debug, Clone)]
pub(crate) struct WindowPointerRef {
    pub(crate) pointer: WlPointer,
    pub(crate) seat: WlSeat,
    pub(crate) position: LogicalPosition<f64>,
    /// Set when keyboard focus leaves so the next stationary press emits `CursorMoved` before
    /// `MouseInput` in FIFO order (preserving coordinates across same-batch `motion`/`leave`).
    pub(crate) needs_cursor_resync: bool,
    #[cfg(feature = "wayland-full")]
    pub(crate) latest_enter_serial: Option<u32>,
    pub(crate) latest_button_serial: u32,
}

/// Per-window `wl_surface.frame` pacing state.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FrameCallbackState {
    /// No frame callback is in flight and the window may redraw immediately when dirty.
    #[default]
    None,
    /// A `wl_surface.frame` callback with monotonic per-window `id` is awaiting `wl_callback.done`.
    Requested { id: u64 },
    /// The latest in-flight `wl_surface.frame` callback completed; the next redraw consumes it.
    Received,
}

impl FrameCallbackState {
    /// Returns whether a configured window may emit `RedrawRequested` in this state.
    #[inline]
    pub(crate) const fn can_redraw(self, initial_configure_done: bool) -> bool {
        initial_configure_done && !matches!(self, Self::Requested { .. })
    }

    /// Transitions to [`Self::Requested`] with the next monotonic non-zero callback ID when
    /// `initial_configure_done` is set and no callback is currently in flight.
    #[inline]
    pub(crate) fn begin_request(
        &mut self,
        initial_configure_done: bool,
        next_id: &mut u64,
    ) -> Option<u64> {
        if !initial_configure_done || matches!(self, Self::Requested { .. }) {
            return None;
        }
        let mut id = next_id.wrapping_add(1);
        if id == 0 {
            id = 1;
        }
        *next_id = id;
        *self = Self::Requested { id };
        Some(id)
    }

    /// Marks the active callback complete when `callback_id` matches the in-flight request.
    #[inline]
    pub(crate) fn on_done(&mut self, callback_id: u64) -> bool {
        if matches!(*self, Self::Requested { id } if id == callback_id) {
            *self = Self::Received;
            true
        } else {
            false
        }
    }

    /// Consumes a [`Self::Received`] latch and returns `true` when the window may redraw.
    #[inline]
    pub(crate) fn take_redraw_ready(&mut self, initial_configure_done: bool) -> bool {
        if !self.can_redraw(initial_configure_done) {
            return false;
        }
        if matches!(self, Self::Received) {
            *self = Self::None;
        }
        true
    }

    /// Clears any in-flight or received frame-callback latch.
    #[inline]
    pub(crate) fn cancel(&mut self) {
        *self = Self::None;
    }
}

/// User data attached to each per-window `wl_surface.frame` [`WlCallback`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct FrameCallbackData {
    pub(crate) window_id: WindowId,
    pub(crate) callback_id: u64,
}

/// Converts a Maliit input-method area to a logical keyboard inset from the bottom edge of a
/// full-screen Aurora window.
///
/// Maliit reports the keyboard either as a window-space rectangle whose `y` is the keyboard's
/// top edge (for example `(0, 1129, 720, 471)` at 1600 px tall) or, on Aurora 5.2.2, as a
/// height-only `(0, 0, width, height)` rectangle anchored at the bottom. An empty rectangle
/// (`width <= 0` or `height <= 0`, including the `(0, 0, 0, 0)` hide notification) means no
/// inset.
#[cfg_attr(not(feature = "wayland-full"), allow(dead_code))]
pub(crate) fn keyboard_inset_from_area(
    window_height_logical: u32,
    area: Option<(i32, i32, i32, i32)>,
) -> f32 {
    let Some((_x, y, width, height)) = area else { return 0.0 };
    if width <= 0 || height <= 0 || window_height_logical == 0 {
        return 0.0;
    }
    let window_height = window_height_logical as f32;
    if y == 0 {
        return (height as f32).clamp(0.0, window_height);
    }
    if y < 0 || i64::from(y) >= i64::from(window_height_logical) {
        return 0.0;
    }
    (window_height - y as f32).clamp(0.0, window_height)
}

/// Shared mutable Wayland window state accessed by both protocol dispatch and [`WaylandWindow`].
pub(crate) struct WaylandWindowState {
    pub(crate) conn: Connection,
    pub(crate) qh: QueueHandle<WaylandState>,
    pub(crate) compositor: WlCompositor,
    #[cfg(feature = "wayland-full")]
    pub(crate) shm: Option<WlShm>,
    pub(crate) wl_surface: WlSurface,
    pub(crate) xdg_surface: Option<XdgSurface>,
    pub(crate) xdg_toplevel: Option<XdgToplevel>,
    pub(crate) wl_shell_surface: Option<WlShellSurface>,
    #[cfg(feature = "wayland-full")]
    pub(crate) qt_extended_surface: Option<QtExtendedSurface>,
    pub(crate) qt_visibility: Option<(i32, bool)>,
    pub(crate) wl_maximized: bool,
    pub(crate) wl_fullscreen: bool,
    pub(crate) decoration: Option<ZxdgToplevelDecorationV1>,
    pub(crate) fractional_scale: Option<WpFractionalScaleV1>,
    pub(crate) viewport: Option<WpViewport>,
    #[cfg(feature = "wayland-full")]
    pub(crate) pointer_constraints: Option<ZwpPointerConstraintsV1>,
    #[cfg(feature = "wayland-full")]
    pub(crate) pointer_warp: Option<WpPointerWarpV1>,
    pub(crate) xdg_activation: Option<XdgActivationV1>,
    #[cfg(feature = "wayland-full")]
    pub(crate) icon_manager: Option<XdgToplevelIconManagerV1>,
    #[cfg(feature = "wayland-full")]
    pub(crate) toplevel_icon: Option<ToplevelIcon>,

    pub(crate) size: LogicalSize<u32>,
    pub(crate) floating_size: LogicalSize<u32>,
    pub(crate) min_inner_size: Option<LogicalSize<u32>>,
    pub(crate) max_inner_size: Option<LogicalSize<u32>>,
    /// Last normalized `(min, max)` pair marshalled to `xdg_toplevel`.
    pub(crate) sent_size_constraints: Option<XdgSizeConstraints>,
    pub(crate) scale_factor: f64,
    pub(crate) preferred_buffer_scale: Option<i32>,
    pub(crate) has_fractional_scale: bool,
    pub(crate) entered_outputs: Vec<WlOutput>,

    pub(crate) title: String,
    pub(crate) transparent: bool,
    pub(crate) decorate: bool,
    pub(crate) resizable: bool,
    pub(crate) enabled_buttons: WindowButtons,
    pub(crate) theme: Option<Theme>,
    pub(crate) content_corner_radius: f32,

    pub(crate) initial_configure_done: bool,
    pub(crate) frame_callback_state: FrameCallbackState,
    pub(crate) next_frame_callback_id: u64,
    pub(crate) pending_frame_callback: Option<(u64, WlCallback)>,
    pub(crate) pending_configure: PendingConfigure,
    pub(crate) last_configure: Option<ConfirmedConfigure>,
    pub(crate) configured_resize_size: (Option<u32>, Option<u32>),

    pub(crate) focused_seats: Vec<ObjectId>,
    pub(crate) entered_pointers: Vec<WindowPointerRef>,
    pub(crate) active_touches: ActiveTouches<WlSeat>,

    pub(crate) cursor: Cursor,
    pub(crate) cursor_visible: bool,
    pub(crate) cursor_dirty: bool,
    #[cfg(feature = "wayland-full")]
    pub(crate) cursor_grab_mode: CursorGrabMode,
    #[cfg(feature = "wayland-full")]
    pub(crate) locked_pointer: Option<ZwpLockedPointerV1>,
    #[cfg(feature = "wayland-full")]
    pub(crate) confined_pointer: Option<ZwpConfinedPointerV1>,

    #[cfg(feature = "wayland-full")]
    pub(crate) ime_allowed: bool,
    #[cfg(feature = "wayland-full")]
    pub(crate) ime_purpose: ImePurpose,
    #[cfg(feature = "wayland-full")]
    pub(crate) ime_cursor_area: Option<(LogicalPosition<i32>, LogicalSize<i32>)>,
    #[cfg(feature = "wayland-full")]
    pub(crate) ime_config_dirty: bool,
    #[cfg(feature = "wayland-full")]
    pub(crate) ime_reset_pending: bool,
    #[cfg(feature = "wayland-full")]
    pub(crate) ime_cursor_dirty: bool,
    #[cfg(feature = "wayland-full")]
    pub(crate) ime_keyboard_area: Option<(i32, i32, i32, i32)>,
}

/// Whether a `MaliitEvent::Window` disabled event may clear the cached Maliit target.
#[cfg_attr(not(feature = "wayland-full"), allow(dead_code))]
pub(crate) fn should_clear_maliit_target(
    disabled: bool,
    event_window: WindowId,
    target: Option<WindowId>,
) -> bool {
    disabled && target == Some(event_window)
}

/// Whether a worker keyboard area may be applied: `None` resets always pass, while pointer areas
/// require the active Maliit target and window IME focus.
#[cfg_attr(not(feature = "wayland-full"), allow(dead_code))]
pub(crate) fn worker_area_allowed(
    area_is_some: bool,
    target_matches: bool,
    has_focus: bool,
    ime_allowed: bool,
) -> bool {
    !area_is_some || (target_matches && has_focus && ime_allowed)
}

/// Clears the stored Maliit keyboard area on every window, returning whether any changed.
#[cfg(feature = "wayland-full")]
pub(crate) fn clear_ime_keyboard_areas(
    windows: &FxHashMap<WindowId, Arc<Mutex<WaylandWindowState>>>,
) -> bool {
    let mut changed = false;
    for win in windows.values() {
        changed |= win.lock().unwrap().apply_ime_keyboard_area(None);
    }
    changed
}

impl WaylandWindowState {
    pub(crate) fn can_redraw(&self) -> bool {
        self.frame_callback_state.can_redraw(self.initial_configure_done)
    }

    pub(crate) fn request_frame_callback(&mut self, window_id: WindowId) {
        let Some(id) = self
            .frame_callback_state
            .begin_request(self.initial_configure_done, &mut self.next_frame_callback_id)
        else {
            return;
        };
        let cb =
            self.wl_surface.frame(&self.qh, FrameCallbackData { window_id, callback_id: id });
        self.pending_frame_callback = Some((id, cb));
        self.conn.flush().ok();
    }

    pub(crate) fn frame_callback_received(&mut self, callback_id: u64) -> bool {
        if self.frame_callback_state.on_done(callback_id) {
            self.pending_frame_callback = None;
            true
        } else {
            false
        }
    }

    pub(crate) fn take_redraw_ready(&mut self) -> bool {
        self.frame_callback_state.take_redraw_ready(self.initial_configure_done)
    }

    pub(crate) fn cancel_frame_callback(&mut self) {
        if let Some((_, cb)) = self.pending_frame_callback.take() {
            self.conn.backend().destroy_object(&cb.id()).ok();
        }
        self.frame_callback_state.cancel();
    }

    pub(crate) fn has_focus(&self) -> bool {
        !self.focused_seats.is_empty() || self.qt_visibility.is_some_and(|(_, focused)| focused)
    }

    /// Stores the latest Maliit keyboard area, returning whether it changed.
    #[cfg(feature = "wayland-full")]
    pub(crate) fn apply_ime_keyboard_area(
        &mut self,
        area: Option<(i32, i32, i32, i32)>,
    ) -> bool {
        if self.ime_keyboard_area == area {
            return false;
        }
        self.ime_keyboard_area = area;
        true
    }

    /// Applies a worker keyboard area, filtering keyboard-area updates by target/focus while
    /// always allowing resets to clear stale geometry.
    #[cfg(feature = "wayland-full")]
    pub(crate) fn apply_worker_ime_keyboard_area(
        &mut self,
        area: Option<(i32, i32, i32, i32)>,
        target_matches: bool,
    ) -> bool {
        if !worker_area_allowed(
            area.is_some(),
            target_matches,
            self.has_focus(),
            self.ime_allowed,
        ) {
            return false;
        }
        self.apply_ime_keyboard_area(area)
    }

    /// Updates the `qt_extended_surface.onscreen_visibility` state and returns `Some(true)` when
    /// effective focus was gained or `Some(false)` when it was lost (including entered-pointer
    /// cursor resync flagging), or `None` when effective focus did not change.
    #[cfg_attr(not(feature = "wayland-full"), allow(dead_code))]
    pub(crate) fn set_qt_visibility(&mut self, visibility: i32) -> Option<bool> {
        let focused = matches!(visibility, 1 | 2 | 4 | 5);
        let was_focused = self.has_focus();
        self.qt_visibility = Some((visibility, focused));
        let now_focused = self.has_focus();
        #[cfg(feature = "wayland-full")]
        if !now_focused {
            self.ime_keyboard_area = None;
        }
        if was_focused == now_focused {
            return None;
        }
        if !now_focused {
            for p in &mut self.entered_pointers {
                p.needs_cursor_resync = true;
            }
        }
        Some(now_focused)
    }

    /// Applies a `wl_shell_surface.configure` surface-local size. Non-positive dimensions are
    /// ignored; returns whether the logical size changed.
    pub(crate) fn apply_wl_shell_configure(&mut self, size: Option<(u32, u32)>) -> bool {
        let Some((width, height)) = size else {
            return false;
        };
        if width == 0 || height == 0 {
            return false;
        }
        let next = LogicalSize::new(width, height);
        let changed = self.size != next;
        self.size = next;
        self.floating_size = next;
        self.apply_window_geometry();
        self.apply_viewport();
        self.reload_opaque_region();
        changed
    }

    pub(crate) fn add_seat_focus(&mut self, seat: ObjectId) -> bool {
        let was_focused = self.has_focus();
        if !self.focused_seats.contains(&seat) {
            self.focused_seats.push(seat);
        }
        !was_focused
    }

    pub(crate) fn remove_seat_focus(&mut self, seat: &ObjectId) -> bool {
        let was_focused = self.has_focus();
        self.focused_seats.retain(|s| s != seat);
        let lost_focus = was_focused && !self.has_focus();
        if lost_focus {
            #[cfg(feature = "wayland-full")]
            {
                self.ime_keyboard_area = None;
            }
            for p in &mut self.entered_pointers {
                p.needs_cursor_resync = true;
            }
        }
        lost_focus
    }

    pub(crate) fn touch_down(&mut self, id: i32, seat: WlSeat, serial: u32) {
        self.active_touches.down(id, seat, serial);
    }

    pub(crate) fn touch_up(&mut self, id: i32, seat: &WlSeat) {
        self.active_touches.up(id, seat);
    }

    pub(crate) fn clear_touches_for_seat(&mut self, seat: &WlSeat) {
        self.active_touches.clear_seat(seat);
    }

    pub(crate) fn pointer_entered(&mut self, pref: WindowPointerRef) {
        self.entered_pointers.retain(|p| p.pointer != pref.pointer);
        self.entered_pointers.push(pref);
    }

    pub(crate) fn pointer_left(&mut self, pointer: &WlPointer) {
        self.entered_pointers.retain(|p| p.pointer != *pointer);
    }

    pub(crate) fn update_pointer_position(
        &mut self,
        pointer: &WlPointer,
        position: LogicalPosition<f64>,
    ) {
        if let Some(idx) = self.entered_pointers.iter().position(|p| p.pointer == *pointer) {
            let mut pref = self.entered_pointers.remove(idx);
            pref.position = position;
            pref.needs_cursor_resync = false;
            self.entered_pointers.push(pref);
        }
    }

    pub(crate) fn update_pointer_button_serial(
        &mut self,
        pointer: &WlPointer,
        serial: u32,
        pressed: bool,
    ) -> Option<(LogicalPosition<f64>, f64)> {
        let idx = self.entered_pointers.iter().position(|p| p.pointer == *pointer)?;
        let mut pref = self.entered_pointers.remove(idx);
        pref.latest_button_serial = serial;
        let mut resync = None;
        if pressed && pref.needs_cursor_resync {
            pref.needs_cursor_resync = false;
            if pref.position.x.is_finite() && pref.position.y.is_finite() {
                resync = Some((pref.position, self.scale_factor));
            }
        }
        self.entered_pointers.push(pref);
        resync
    }

    pub(super) fn with_interactive_serial(&self, mut f: impl FnMut(&WlSeat, u32)) {
        if let Some((seat, serial)) = self.active_touches.latest() {
            f(seat, serial);
            return;
        }
        if let Some(p) = self.entered_pointers.last() {
            f(&p.seat, p.latest_button_serial);
        }
    }

    pub(crate) fn effective_corner_radius(&self) -> f32 {
        let floating = self.last_configure.is_none_or(ConfirmedConfigure::is_floating);
        if !floating {
            return 0.0;
        }
        if self.content_corner_radius > 0.0 {
            return self.content_corner_radius;
        }
        if self.decorate
            && self
                .last_configure
                .is_some_and(|c| c.decoration_mode == XdgDecorationMode::Client)
        {
            return 10.0;
        }
        0.0
    }

    pub(crate) fn reload_opaque_region(&self) {
        if self.transparent {
            self.wl_surface.set_opaque_region(None);
            return;
        }
        let region = self.compositor.create_region(&self.qh, ());
        let (rects, count) = opaque_region_rects(
            clamp_u32_to_xdg_i32(self.size.width),
            clamp_u32_to_xdg_i32(self.size.height),
            self.effective_corner_radius(),
        );
        for &(x, y, w, h) in &rects[..count] {
            region.add(x, y, w, h);
        }
        self.wl_surface.set_opaque_region(Some(&region));
        region.destroy();
    }

    pub(crate) fn resolved_size_constraints(&self) -> XdgSizeConstraints {
        resolve_xdg_size_constraints(
            self.resizable,
            self.size,
            self.min_inner_size,
            self.max_inner_size,
        )
    }

    pub(crate) fn apply_size_constraints(&mut self) {
        self.sent_size_constraints = None;
        self.sync_size_constraints();
    }

    pub(crate) fn sync_size_constraints(&mut self) -> bool {
        let (next, changed) = self.apply_size_constraints_from(self.sent_size_constraints);
        self.sent_size_constraints = Some(next);
        changed
    }

    pub(crate) fn apply_size_constraints_from(
        &self,
        prev: Option<XdgSizeConstraints>,
    ) -> (XdgSizeConstraints, bool) {
        let next = self.resolved_size_constraints();
        let Some(toplevel) = self.xdg_toplevel.as_ref() else {
            return (next, false);
        };
        let (ops, count) = plan_xdg_size_constraint_ops(prev, next);
        for &op in &ops[..count] {
            match op {
                XdgSizeConstraintOp::Min(w, h) => toplevel.set_min_size(w, h),
                XdgSizeConstraintOp::Max(w, h) => toplevel.set_max_size(w, h),
            }
        }
        (next, count > 0)
    }

    pub(crate) fn apply_window_geometry(&self) {
        let Some(xdg_surface) = self.xdg_surface.as_ref() else {
            return;
        };
        let w = clamp_u32_to_xdg_i32(self.size.width);
        let h = clamp_u32_to_xdg_i32(self.size.height);
        if let Some((x, y, w, h)) = xdg_window_geometry(self.initial_configure_done, 0, 0, w, h) {
            xdg_surface.set_window_geometry(x, y, w, h);
        }
    }

    pub(crate) fn apply_viewport(&self) {
        if let Some(vp) = self.viewport.as_ref() {
            vp.set_destination(
                clamp_xdg_extent(self.size.width) as i32,
                clamp_xdg_extent(self.size.height) as i32,
            );
        } else if self.wl_surface.version() >= 3 {
            self.wl_surface.set_buffer_scale(self.scale_factor.round().max(1.0) as i32);
        }
    }

    pub(crate) fn apply_configure(&mut self) -> ConfigureOutcome {
        let Some(toplevel) = self.xdg_toplevel.as_ref() else {
            return ConfigureOutcome {
                resized: false,
                occluded: None,
                resync_size_constraints: false,
            };
        };
        let incoming_size = self.pending_configure.new_size;
        let (next, target_size, outcome) = commit_pending_configure(
            toplevel.version(),
            &mut self.pending_configure,
            self.last_configure,
            self.resizable,
            self.size,
            self.floating_size,
            self.min_inner_size,
            self.max_inner_size,
        );
        self.configured_resize_size =
            resolve_resize_bounds(next.states, incoming_size, self.configured_resize_size);
        self.last_configure = Some(next);
        self.size = target_size;
        if next.is_floating() {
            self.floating_size = target_size;
        }
        if outcome.resync_size_constraints {
            self.sync_size_constraints();
        }
        self.apply_window_geometry();
        self.apply_viewport();
        self.reload_opaque_region();
        outcome
    }

    #[cfg(feature = "wayland-full")]
    pub(crate) fn set_window_icon(&mut self, icon: Option<Icon>) {
        let (Some(manager), Some(shm), Some(toplevel)) = (
            self.icon_manager.as_ref(),
            self.shm.as_ref(),
            self.xdg_toplevel.as_ref(),
        ) else {
            return;
        };
        let (toplevel_icon, xdg_icon) = match icon {
            Some(icon) => match ToplevelIcon::new(&icon, shm, &self.qh) {
                Ok(ti) => {
                    let xdg = manager.create_icon(&self.qh, ());
                    ti.add_buffer(&xdg);
                    (Some(ti), Some(xdg))
                }
                Err(err) => {
                    crate::diag_log!(warn, "Wayland set_window_icon failed: {err}");
                    return;
                }
            },
            None => (None, None),
        };
        manager.set_icon(toplevel, xdg_icon.as_ref());
        self.toplevel_icon = toplevel_icon;
        if let Some(xdg) = xdg_icon {
            xdg.destroy();
        }
    }

    pub(crate) fn destroy_wayland_objects(&mut self) {
        self.cancel_frame_callback();
        #[cfg(feature = "wayland-full")]
        if let Some(locked) = self.locked_pointer.take() {
            locked.destroy();
        }
        #[cfg(feature = "wayland-full")]
        if let Some(confined) = self.confined_pointer.take() {
            confined.destroy();
        }
        if let Some(deco) = self.decoration.take() {
            deco.destroy();
        }
        if let Some(fs) = self.fractional_scale.take() {
            fs.destroy();
        }
        if let Some(vp) = self.viewport.take() {
            vp.destroy();
        }
        #[cfg(feature = "wayland-full")]
        {
            self.toplevel_icon = None;
            if let Some(qt) = self.qt_extended_surface.take() {
                self.conn.backend().destroy_object(&qt.id()).ok();
            }
        }
        if let Some(shell) = self.wl_shell_surface.take() {
            self.conn.backend().destroy_object(&shell.id()).ok();
        }
        if let Some(toplevel) = self.xdg_toplevel.take() {
            toplevel.destroy();
        }
        if let Some(surface) = self.xdg_surface.take() {
            surface.destroy();
        }
        self.wl_surface.destroy();
        self.conn.flush().ok();
    }
}

impl super::WaylandWindow {
    /// Logical height of the Aurora on-screen keyboard currently covering this window from below.
    pub(crate) fn ime_keyboard_inset(&self) -> f32 {
        #[cfg(feature = "wayland-full")]
        {
            let st = self
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            keyboard_inset_from_area(st.size.height, st.ime_keyboard_area)
        }
        #[cfg(not(feature = "wayland-full"))]
        {
            0.0
        }
    }
}
