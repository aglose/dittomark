package test.pkg

import android.content.SharedPreferences
import android.net.Uri

fun parse(s: String): Uri = Uri.parse(s)

fun save(prefs: SharedPreferences) {
    val editor = prefs.edit()
    editor.putString("k", "v")
    editor.apply()
}
