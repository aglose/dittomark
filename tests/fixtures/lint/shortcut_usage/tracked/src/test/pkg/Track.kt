package test.pkg

import android.content.Context
import androidx.core.content.pm.ShortcutManagerCompat

fun track(context: Context, id: String) {
    ShortcutManagerCompat.reportShortcutUsed(context, id)
}
