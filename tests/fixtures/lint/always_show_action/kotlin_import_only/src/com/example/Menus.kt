package com.example

import android.view.MenuItem.SHOW_AS_ACTION_IF_ROOM
import android.view.MenuItem

class Menus {
    fun f(item: MenuItem) {
        item.setShowAsAction(MenuItem.SHOW_AS_ACTION_ALWAYS)
    }
}
