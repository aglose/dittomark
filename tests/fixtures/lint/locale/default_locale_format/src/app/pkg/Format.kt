package app.pkg

import android.util.Log
import android.util.Log.d
import java.util.Locale

object Timber { fun d(s: String) {} }
fun e(s: String) {}
fun log(s: String) {}
enum class Fmt(val s: String) { A(String.format("%d", 1)) }

fun f(x: Int) {
    String.format("%d", 1)
    String.format("%s", "x")
    String.format(Locale.US, "%d", 1)
    "%d".format(1)
    "%d".format(Locale.US, 1)
    kotlin.String.format("%d", 1)
    String.Companion.format("%d", 1)
    java.lang.String.format("%d", 1)
    Log.d("t", String.format("%d", 1))
    android.util.Log.d("t", String.format("%d", 1))
    d("t", String.format("%d", 1))
    Timber.d(String.format("%d", 1))
    e(String.format("%d", 1))
    log(String.format("%d", 1))
    Log.d("t", listOf(1).joinToString { String.format("%d", it) })
    Log.d("t", run { String.format("%d", 1) })
    String.format("%.2f", 1.0)
    String.format("%" + "d", 1)
    String.format("""%d""", 1)
    String.format("%1\$d", 1)
    String.format("\\%d", 1)
    String.format("%tY", 1)
    String.format("%t", 1)
    String.format("%%d", 1)
    String.format("%n%x", 1)
    String.format("%e %E %g %G %T", 1)
    String.format(format = "%d", 1)
    String.format("a" + 1)
    String.format("${"%d"}", 1)
    String.format("$x %d", 1)
    String.format("%d", 1)
    String.format(("%d"), 1)
    String
        .format("%e", 1.0)
    String.format()
}

fun g(): Nothing = throw IllegalStateException(String.format("%d", 1))
fun h() {
    listOf(1).forEach { throw IllegalStateException(String.format("%d", it)) }
}
