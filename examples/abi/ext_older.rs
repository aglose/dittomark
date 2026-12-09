//! A plugin built against an older extension than this greenlight's: its `PluginExtV1` ends after
//! `origins`. greenlight must read the fields it has (`AbiProbe` is a lint issue) and take the
//! defaults for the rest (`check` runs; no typed or XML hooks). `tests/plugin.rs` loads it.

#[allow(dead_code)] // each plugin of `examples/abi/` uses part of it
#[path = "common.rs"]
mod common;

use common::*;
use greenlight::plugin::{PluginExtV1, PluginV1, ABI};

/// `PluginExtV1` as it would have been with its first three fields only.
#[repr(C)]
pub struct ExtOlder {
    size: u32,
    rule_count: u32,
    origins: *const u8,
}

// SAFETY: `origins` points at a static that never changes.
unsafe impl Sync for ExtOlder {}

static API: PluginV1 = plugin(ABI);
// `size`: the end of its last field, as `PluginExtV1::SIZE` is of this greenlight's.
static EXT: ExtOlder = ExtOlder { size: (std::mem::offset_of!(ExtOlder, origins) + size_of::<*const u8>()) as u32, rule_count: 1, origins: LINT.as_ptr() };

#[no_mangle]
pub extern "C" fn greenlight_plugin_v1() -> *const PluginV1 {
    &API
}

#[no_mangle]
pub extern "C" fn greenlight_plugin_v1_ext() -> *const PluginExtV1 {
    &EXT as *const ExtOlder as *const PluginExtV1
}
