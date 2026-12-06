//! Prevents Discord Phoenix's background hardware ladder probe from
//! repeatedly switching Go Live back from `libvpx/VP8` to `vulkan-vaapi` when
//! running with `LIBVA_DRIVER_NAME=i965` (whose `i965_drv_video.so` fails
//! `cros_codecs` stateless H.264 encode with `invalid parameter` and causes
//! Go Live to abort with `No video encoder available` after ~1-2 minutes).
//!
//! Patches the `test reg, reg; je <cleanup>` guard inside
//! `probe_hardware_ladder` to `xor reg, reg`, preserving the original
//! candidate-drop and reference-release epilogue before returning `None`.
//!
//! Enabled automatically when `LIBVA_DRIVER_NAME=i965` or when
//! `SUNBIRD_DISABLE_HW_LADDER=1`.

use std::env;

use phoenix_hook::image::Image;
use phoenix_sigs::locate::vaapi;

const ENV_VAR: &str = "SUNBIRD_DISABLE_HW_LADDER";

fn should_enable() -> bool {
   if let Ok(raw) = env::var(ENV_VAR) {
      let trimmed = raw.trim();
      if trimmed == "1"
         || trimmed.eq_ignore_ascii_case("true")
         || trimmed.eq_ignore_ascii_case("on")
      {
         return true;
      }
      if trimmed == "0"
         || trimmed.eq_ignore_ascii_case("false")
         || trimmed.eq_ignore_ascii_case("off")
      {
         return false;
      }
   }
   env::var("LIBVA_DRIVER_NAME").is_ok_and(|v| v.trim().eq_ignore_ascii_case("i965"))
}

/// Installs the `hardware_ladder_probe` patch when `LIBVA_DRIVER_NAME=i965` or
/// `SUNBIRD_DISABLE_HW_LADDER=1`.
pub fn install(image: &Image<'static>, ix: &crate::located::LazyIndex<'_>) {
   if !should_enable() {
      return;
   }
   let patch = match vaapi::hardware_ladder_probe(ix) {
      Ok(patch) => patch,
      Err(err) => {
         log::warn!("vaapi_fix: {err}");
         return;
      },
   };
   if image.read(patch.site, patch.len) != Some(&patch.shipped[..patch.len]) {
      log::warn!("vaapi_fix: probe guard bytes changed, leaving the probe untouched");
      return;
   }
   // SAFETY: `patch.site` is the 1-byte `test` opcode (`0x85` -> `0x31` `xor`)
   // in `probe_hardware_ladder`'s `test reg, reg; je <cleanup>` guard, located
   // by `sigs::locate::vaapi::hardware_ladder_probe` and patched during startup
   // before Discord's media threads spawn.
   match unsafe { image.write_code(patch.site, &patch.patched[..patch.len]) } {
      Ok(()) => log::info!(
         "vaapi_fix: disabled background hardware ladder probe @ {:#x}",
         patch.site
      ),
      Err(err) => log::warn!("vaapi_fix: failed to patch {:#x}: {err}", patch.site),
   }
}
