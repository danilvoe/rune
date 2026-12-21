//! Aurora OS display-cutout safe area: reads `/desktop/sailfish/silica/cutout_area/*` from dconf
//! once per process on Aurora (`running_on_aurora()`) and forwards the top inset to
//! `RuntimeCore` in logical window points. Ordinary Linux desktops and other platforms do
//! nothing.

#![allow(unsafe_code)]

use crate::runtime::RuntimeCore;

#[cfg(target_os = "linux")]
use std::ffi::{CStr, c_char, c_int, c_void};
#[cfg(target_os = "linux")]
use std::sync::OnceLock;

/// Display-cutout rectangle (`height`, `width`, `x`, `y` in physical pixels) from dconf.
#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cutout {
    pub height: i32,
    pub width: i32,
    pub x: i32,
    pub y: i32,
}

/// Builds a [`Cutout`] from the four dconf key values. `height` is required; absent `width`,
/// `x` or `y` keys count as `0`.
#[doc(hidden)]
pub fn cutout_from_keys(
    height: Option<i32>,
    width: Option<i32>,
    x: Option<i32>,
    y: Option<i32>,
) -> Option<Cutout> {
    Some(Cutout {
        height: height?,
        width: width.unwrap_or(0),
        x: x.unwrap_or(0),
        y: y.unwrap_or(0),
    })
}

/// Converts the cutout's top extent into the `[top, right, bottom, left]` safe area in logical
/// window points for `window_scale` (non-finite or non-positive scales fall back to `1.0`).
/// Physical screen pixels divided here match Rune's logical window coordinates (on TrustPhone
/// T1 with `wl_output` scale 1 and `height=80` this yields `top=80.0`; apps divide by their own
/// zoom).
#[doc(hidden)]
pub fn resolve_safe_area(height: i32, y: i32, window_scale: f32) -> [f32; 4] {
    let scale = sanitize_scale(window_scale);
    let top = (i64::from(height) + i64::from(y)).max(0) as f32 / scale;
    [top, 0.0, 0.0, 0.0]
}

fn sanitize_scale(window_scale: f32) -> f32 {
    if window_scale.is_finite() && window_scale > 0.0 { window_scale } else { 1.0 }
}

#[cfg(target_os = "linux")]
type Ptr = *mut c_void;

/// Resolved GLib/dconf function pointers for reading one key from a live `DConfClient`.
#[cfg(target_os = "linux")]
#[derive(Clone, Copy)]
struct DconfApi {
    read: unsafe extern "C" fn(Ptr, *const c_char) -> Ptr,
    is_int32: unsafe extern "C" fn(Ptr, *const c_char) -> c_int,
    get_int32: unsafe extern "C" fn(Ptr) -> i32,
    variant_unref: unsafe extern "C" fn(Ptr),
}

/// Reads one int32 dconf key, returning `None` when the key is unset.
#[cfg(target_os = "linux")]
unsafe fn read_dconf_int(client: Ptr, api: DconfApi, key: &CStr) -> Result<Option<i32>, String> {
    // SAFETY: `client` is the live DConfClient from `dconf_client_new`, `api` holds symbols from
    // libraries kept open by the caller through this call, and any non-null `GVariant` is
    // released exactly once before returning.
    unsafe {
        let value = (api.read)(client, key.as_ptr());
        if value.is_null() {
            return Ok(None);
        }
        if (api.is_int32)(value, c"i".as_ptr()) == 0 {
            (api.variant_unref)(value);
            return Err(format!("{} is not int32", key.to_string_lossy()));
        }
        let n = (api.get_int32)(value);
        (api.variant_unref)(value);
        Ok(Some(n))
    }
}

#[cfg(target_os = "linux")]
struct DconfLibs {
    dconf: rune_unix::Library,
    glib: rune_unix::Library,
    gobject: rune_unix::Library,
}

#[cfg(target_os = "linux")]
fn open_dconf_libs() -> Result<DconfLibs, String> {
    // SAFETY: loading `libdconf`, `libglib` and `libgobject` runs their constructors. The
    // handles live in a process-wide `OnceLock` and are never closed: GLib/GObject cannot be
    // safely unloaded while types or callbacks they registered may still be referenced, and
    // dconf registers its client GType when first used.
    unsafe {
        let dconf = rune_unix::Library::open_cstr(c"libdconf.so.1")
            .map_err(|e| format!("dlopen libdconf.so.1: {e}"))?;
        let glib = rune_unix::Library::open_cstr(c"libglib-2.0.so.0")
            .map_err(|e| format!("dlopen libglib-2.0.so.0: {e}"))?;
        let gobject = rune_unix::Library::open_cstr(c"libgobject-2.0.so.0")
            .map_err(|e| format!("dlopen libgobject-2.0.so.0: {e}"))?;
        Ok(DconfLibs { dconf, glib, gobject })
    }
}

/// Makes the real user dconf database visible when the app redirected `XDG_CONFIG_HOME`
/// (OpenCode on Aurora points it at its own config directory, while libdconf looks for the
/// `user-db:user` database at `$XDG_CONFIG_HOME/dconf/user`). A read-through symlink leaves the
/// original database untouched and keeps later dconf changes visible.
#[cfg(target_os = "linux")]
fn ensure_dconf_user_db() {
    use std::os::unix::fs::symlink;
    use std::path::PathBuf;

    let Some(home) = std::env::var_os("HOME").filter(|value| !value.is_empty()) else {
        return;
    };
    let home = PathBuf::from(home);
    if !home.is_absolute() {
        return;
    }
    let home_config = home.join(".config");
    let xdg_config = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| home_config.clone());
    if xdg_config == home_config {
        return;
    }
    let real = home_config.join("dconf/user");
    if !real.is_file() {
        return;
    }
    let link = xdg_config.join("dconf/user");
    match std::fs::symlink_metadata(&link) {
        Ok(meta) => {
            let dangling = std::fs::metadata(&link).is_err();
            if !meta.file_type().is_symlink() || !dangling || std::fs::remove_file(&link).is_err() {
                return;
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(_) => return,
    }
    let Some(parent) = link.parent() else {
        return;
    };
    if std::fs::create_dir_all(parent).is_err() {
        return;
    }
    let _ = symlink(&real, &link);
}

#[cfg(target_os = "linux")]
fn read_cutout_dconf(libs: &DconfLibs) -> Result<Cutout, String> {
    ensure_dconf_user_db();
    // SAFETY: the libraries stay loaded for the process lifetime, every resolved symbol has the
    // public dconf/GLib/GObject C ABI, and every non-null client and variant is released before
    // this function returns.
    unsafe {
        let client_new = libs.dconf
            .get::<unsafe extern "C" fn() -> Ptr>(c"dconf_client_new")
            .map_err(|e| format!("dconf_client_new: {e}"))?;
        let client_read = libs.dconf
            .get::<unsafe extern "C" fn(Ptr, *const c_char) -> Ptr>(c"dconf_client_read")
            .map_err(|e| format!("dconf_client_read: {e}"))?;
        let variant_is_of_type = libs.glib
            .get::<unsafe extern "C" fn(Ptr, *const c_char) -> c_int>(c"g_variant_is_of_type")
            .map_err(|e| format!("g_variant_is_of_type: {e}"))?;
        let variant_get_int32 = libs.glib
            .get::<unsafe extern "C" fn(Ptr) -> i32>(c"g_variant_get_int32")
            .map_err(|e| format!("g_variant_get_int32: {e}"))?;
        let variant_unref = libs.glib
            .get::<unsafe extern "C" fn(Ptr)>(c"g_variant_unref")
            .map_err(|e| format!("g_variant_unref: {e}"))?;
        let object_unref = libs.gobject
            .get::<unsafe extern "C" fn(Ptr)>(c"g_object_unref")
            .map_err(|e| format!("g_object_unref: {e}"))?;

        let client = client_new();
        if client.is_null() {
            return Err("dconf_client_new returned null".to_owned());
        }
        let api = DconfApi {
            read: *client_read,
            is_int32: *variant_is_of_type,
            get_int32: *variant_get_int32,
            variant_unref: *variant_unref,
        };
        let values = (
            read_dconf_int(client, api, c"/desktop/sailfish/silica/cutout_area/height"),
            read_dconf_int(client, api, c"/desktop/sailfish/silica/cutout_area/width"),
            read_dconf_int(client, api, c"/desktop/sailfish/silica/cutout_area/x"),
            read_dconf_int(client, api, c"/desktop/sailfish/silica/cutout_area/y"),
        );
        object_unref(client);
        let (height, width, x, y) = values;
        cutout_from_keys(height?, width?, x?, y?)
            .ok_or_else(|| "cutout_area/height unset".to_owned())
    }
}

/// Caches the dconf libraries for the process lifetime and the one-time read result.
#[cfg(target_os = "linux")]
fn cached_cutout() -> &'static Result<Cutout, String> {
    static LIBS: OnceLock<Result<DconfLibs, String>> = OnceLock::new();
    static CUTOUT: OnceLock<Result<Cutout, String>> = OnceLock::new();
    CUTOUT.get_or_init(|| {
        let libs = LIBS.get_or_init(open_dconf_libs);
        match libs {
            Ok(libs) => read_cutout_dconf(libs),
            Err(error) => Err(error.clone()),
        }
    })
}

/// Prints one diagnostic `RUNE_AURORA_SAFE_AREA` line on the first call only.
#[cfg(target_os = "linux")]
fn dump_once(cutout: &Result<Cutout, String>, window_scale: f32, safe_area: [f32; 4]) {
    static DUMPED: OnceLock<()> = OnceLock::new();
    if DUMPED.set(()).is_err() {
        return;
    }
    let scale = sanitize_scale(window_scale);
    let area = format!(
        "[{:.2}, {:.2}, {:.2}, {:.2}]",
        safe_area[0], safe_area[1], safe_area[2], safe_area[3]
    );
    match cutout {
        Ok(c) => eprintln!(
            "RUNE_AURORA_SAFE_AREA cutout_height={} width={} x={} y={} window_scale={scale:?} safe_area={area} source=dconf",
            c.height, c.width, c.x, c.y
        ),
        Err(error) => eprintln!(
            "RUNE_AURORA_SAFE_AREA cutout_height=none width=0 x=0 y=0 window_scale={scale:?} safe_area={area} source=none error={error}"
        ),
    }
}

/// Reads and caches Aurora's cutout from dconf before the first frame so [`sync`] does no I/O
/// in the frame path. No-op off Aurora and on non-Linux platforms.
#[doc(hidden)]
pub fn preload() {
    #[cfg(target_os = "linux")]
    if rune_core::env::running_on_aurora() {
        let _ = cached_cutout();
    }
}

/// Applies Aurora's display-cutout top inset to `rt`'s safe area in logical window points.
/// Uses the dconf value cached by [`preload`] (reading once per process if needed) and prints
/// a single diagnostic `RUNE_AURORA_SAFE_AREA` line to stderr. No-op on ordinary Linux desktops
/// and non-Linux platforms.
#[doc(hidden)]
pub fn sync(rt: &mut RuntimeCore, window_scale: f32) {
    #[cfg(target_os = "linux")]
    {
        if !rune_core::env::running_on_aurora() {
            return;
        }
        let cutout = cached_cutout();
        let safe_area = match cutout {
            Ok(c) => resolve_safe_area(c.height, c.y, window_scale),
            Err(_) => [0.0; 4],
        };
        dump_once(cutout, window_scale, safe_area);
        rt.set_safe_area(safe_area);
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (rt, window_scale);
    }
}

#[cfg(test)]
#[path = "aurora_safe_area_tests.rs"]
mod tests;
