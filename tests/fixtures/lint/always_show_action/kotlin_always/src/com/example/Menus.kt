package com.example

import android.annotation.SuppressLint
import android.view.MenuItem
import android.view.MenuItem.SHOW_AS_ACTION_ALWAYS
import android.view.MenuItem.SHOW_AS_ACTION_ALWAYS as ALW

object Compat {
    const val SHOW_AS_ACTION_ALWAYS = 2
    const val SHOW_AS_ACTION_IF_ROOM = 1
}

class Menus {
    fun f(item: MenuItem) {
        item.setShowAsAction(MenuItem.SHOW_AS_ACTION_ALWAYS)
        item.setShowAsAction(android.view.MenuItem.SHOW_AS_ACTION_ALWAYS or MenuItem.SHOW_AS_ACTION_WITH_TEXT)
        item.setShowAsAction(SHOW_AS_ACTION_ALWAYS)
        item.setShowAsAction(ALW)
        item.setShowAsAction(Compat.SHOW_AS_ACTION_ALWAYS)
        item.setShowAsAction(Compat.SHOW_AS_ACTION_IF_ROOM)
        @SuppressLint("AlwaysShowAction")
        val s = MenuItem.SHOW_AS_ACTION_ALWAYS
        val g = { SHOW_AS_ACTION_ALWAYS: Int -> SHOW_AS_ACTION_ALWAYS }
        val r = "SHOW_AS_ACTION_ALWAYS"
    }
}
