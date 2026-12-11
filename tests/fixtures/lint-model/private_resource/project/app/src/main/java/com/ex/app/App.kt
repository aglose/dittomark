package com.ex.app

fun appRes(): Int =
    androidx.appcompat.R.dimen.abc_action_bar_default_height_material +   // defined in :ds, which the app depends on
        androidx.appcompat.R.bool.abc_action_bar_embed_tabs +               // defined in :feature, which the app depends on
        androidx.appcompat.R.dimen.abc_action_bar_stacked_max_height        // private, defined nowhere
