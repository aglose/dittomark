package test.pkg

import android.content.Context
import android.content.pm.ShortcutInfo
import android.content.pm.ShortcutManager
import androidx.core.content.pm.ShortcutInfoCompat
import androidx.core.content.pm.ShortcutManagerCompat

class Shortcuts(private val context: Context) {
    private val manager: ShortcutManager = context.getSystemService(ShortcutManager::class.java)

    fun set(list: List<ShortcutInfo>) {
        manager.setDynamicShortcuts(list)
        context.getSystemService(ShortcutManager::class.java)?.addDynamicShortcuts(list)
        val local = context.getSystemService(Context.SHORTCUT_SERVICE) as ShortcutManager
        local.setDynamicShortcuts(list)
    }

    fun compat(list: List<ShortcutInfoCompat>) {
        ShortcutManagerCompat.setDynamicShortcuts(context, list)
        ShortcutManagerCompat.addDynamicShortcuts(context, list)
    }

    fun other(list: List<ShortcutInfo>) {
        val fake = Fake()
        fake.setDynamicShortcuts(list)
    }
}

class Fake {
    fun setDynamicShortcuts(list: List<ShortcutInfo>) = list.size
}
