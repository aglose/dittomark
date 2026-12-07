//! A plugin built for another interface version than this dittomark's. dittomark must refuse it,
//! naming both versions, and call nothing of it but `dittomark_plugin_v1`, which says the version:
//! everything else aborts. `tests/plugin.rs` loads it.

#[allow(dead_code)] // each plugin of `examples/abi/` uses part of it
#[path = "common.rs"]
mod common;

use common::*;
use dittomark::plugin::{PluginExtV1, PluginV1};

static API: PluginV1 = never_called(OTHER_ABI);

#[no_mangle]
pub extern "C" fn dittomark_plugin_v1() -> *const PluginV1 {
    &API
}

#[no_mangle]
pub extern "C" fn dittomark_plugin_v1_ext() -> *const PluginExtV1 {
    never("dittomark_plugin_v1_ext")
}
