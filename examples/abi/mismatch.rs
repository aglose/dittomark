//! A plugin built for another interface version than this greenlight's. greenlight must refuse it,
//! naming both versions, and call nothing of it but `greenlight_plugin_v1`, which says the version:
//! everything else aborts. `tests/plugin.rs` loads it.

#[allow(dead_code)] // each plugin of `examples/abi/` uses part of it
#[path = "common.rs"]
mod common;

use common::*;
use greenlight::plugin::{PluginExtV1, PluginV1};

static API: PluginV1 = never_called(OTHER_ABI);

#[no_mangle]
pub extern "C" fn greenlight_plugin_v1() -> *const PluginV1 {
    &API
}

#[no_mangle]
pub extern "C" fn greenlight_plugin_v1_ext() -> *const PluginExtV1 {
    never("greenlight_plugin_v1_ext")
}
