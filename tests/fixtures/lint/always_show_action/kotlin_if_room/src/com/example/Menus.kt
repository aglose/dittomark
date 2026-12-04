package com.example

import android.view.MenuItem
import android.view.MenuItem.SHOW_AS_ACTION_IF_ROOM as ROOM

class Menus {
    fun f(item: MenuItem) {
        item.setShowAsAction(MenuItem.SHOW_AS_ACTION_ALWAYS)
        item.setShowAsAction(ROOM)
    }
}
