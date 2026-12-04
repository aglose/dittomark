package test.pkg

import android.content.Context
import android.content.pm.ShortcutInfo
import android.content.pm.ShortcutManager

class Shortcuts(private val context: Context) {
    private val manager: ShortcutManager = context.getSystemService(ShortcutManager::class.java)

    fun set(list: List<ShortcutInfo>) {
        manager.setDynamicShortcuts(list)
    }

    inner class Inner(private val manager: Holder) {
        // `manager` here is the parameter, a Holder.
        fun set(list: List<ShortcutInfo>) {
            manager.setDynamicShortcuts(list)
        }
    }
}

class Holder {
    fun setDynamicShortcuts(list: List<ShortcutInfo>) = list.size
}
