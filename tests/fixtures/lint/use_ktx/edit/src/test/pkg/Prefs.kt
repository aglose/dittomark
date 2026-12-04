package test.pkg

import android.content.Context
import android.content.SharedPreferences
import android.preference.PreferenceManager

class Prefs(context: Context) {
    private val prefs = context.getSharedPreferences("p", Context.MODE_PRIVATE)
    private val defaults = PreferenceManager.getDefaultSharedPreferences(context)
    private val typed: SharedPreferences = context.getSharedPreferences("t", 0)

    fun chained() {
        prefs.edit().putString("a", "b").apply()
    }

    fun committed(): Boolean {
        return defaults.edit().putInt("a", 1).remove("b").commit()
    }

    fun variable() {
        val editor = typed.edit().clear()
        editor.putLong("x", 1L)
        editor.apply()
    }

    fun usedAfter() {
        val editor = prefs.edit()
        editor.apply()
        println(editor)
    }

    fun twice() {
        prefs.edit().putBoolean("first", true).apply()
        prefs.edit().putBoolean("second", true).apply()
    }

    fun scoped(value: String?) {
        prefs.edit().apply { if (value == null) remove("k") else putString("k", value) }.apply()
    }

    fun also() {
        prefs.edit().also { it.putInt("a", 1) }.apply()
    }

    fun parenthesized() {
        (prefs.edit()).apply()
    }

    fun unclosed(): SharedPreferences.Editor {
        return prefs.edit().putInt("a", 2)
    }

    fun closedInIf(flag: Boolean) {
        val editor = prefs.edit()
        if (flag) editor.apply()
    }

    fun closedInTry() {
        val editor = prefs.edit()
        try {
            editor.putInt("a", 3)
        } finally {
            editor.apply()
        }
    }

    fun nestedStart() {
        val editor = prefs.edit()
        defaults.edit().putInt("b", 1).apply()
        editor.apply()
    }

    fun inLambda(items: List<String>) {
        items.forEach { prefs.edit().putString(it, it).apply() }
    }
}
