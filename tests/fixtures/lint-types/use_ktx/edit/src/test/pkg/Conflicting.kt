package test.pkg

import android.content.Context

val edit = 1

class Conflicting(context: Context) {
    private val prefs = context.getSharedPreferences("c", 0)

    fun f() {
        prefs.edit().putInt("a", edit).apply()
    }
}
