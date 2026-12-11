package com.ex.feature

import androidx.appcompat.R

fun res(): Int {
    val a = com.ex.ds.R.dimen.abc_action_bar_default_height_material          // :ds's own resource
    val b = androidx.appcompat.R.dimen.abc_action_bar_default_height_material // the library's, also defined in :ds
    val c = androidx.appcompat.R.bool.abc_action_bar_embed_tabs               // private, overridden in this module
    val d = R.bool.abc_action_bar_embed_tabs                                  // the same through the import
    val e = R.dimen.abc_action_bar_default_height_material                    // the import, defined in :ds
    val f = R.dimen.abc_action_bar_stacked_max_height                         // private, defined nowhere
    val g = androidx.appcompat.R.dimen.abc_action_bar_stacked_max_height      // the same, qualified
    return a + b + c + d + e + f + g
}
