package com.ex.app

class A : android.app.Activity() {
    fun f() = com.ex.app.R.layout.app_layout + com.ex.app.R.string.app_name + com.ex.lib.R.layout.lib_layout + com.ex.lib.R.string.lib_name
}
