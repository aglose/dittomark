package p

import timber.log.Timber
import java.io.IOException

const val CONST_FMT = "%d"
val TOP_FMT = "%d"
val TOP_EMPTY = ""
const val CONST_EMPTY = ""

class B(private val t: Timber.Tree?) {
    val initProp = t!!.d(String.format("%s", "a"))
    init {
        t?.d("x" + 1)
    }

    fun probe(e: Throwable, io: IOException) {
        val tree = Timber.tag("x")
        val fmt = "%d"
        tree.d(fmt, "s")
        tree.d(CONST_FMT, "s")
        tree.d(TOP_FMT, "s")
        var vfmt = "%d"
        tree.d(vfmt, "s")
        val m1 = "abc"
        tree.e(e, m1)
        val m2 = ""
        tree.e(e, m2)
        var m3 = "abc"
        tree.e(e, m3)
        tree.e(e, TOP_EMPTY)
        tree.e(e, CONST_EMPTY)
        tree.e(e, "${""}")
        tree.e(e, "$m1")
        tree.d("x", RuntimeException("x"))
        tree.d("x", io)
        try {
        } catch (ex: IllegalStateException) {
            tree.d("x", ex)
        }
        val tpl = "a$m1"
        tree.d(tpl + "b")
        val other = tree
        other.d("%d", "s")
        tree.d(message = "%d", "s")
        tree.d("%s %s", "a", *arrayOf("s"))
        tree.d("a" + "b" + m1)
        tree.d("%d", ("s"))
        tree.d("%d", -1)
        tree.d("%d", 3000000000)
        tree.d("%d", 0x10)
        tree.d("%x", 1_000)
        tree.d("%d", 1u)
        tree.d("%d", 1.0e3)
        tree.d("%d", 1F)
        tree.d("%d", java.util.Date())
        tree.d("%tc", java.util.Calendar.getInstance())
        tree.d("%d", "a" + 1)
        tree.d("%d", if (m1.isEmpty()) 1 else 2)
        tree.d("%d", e.message)
        tree.d(e)
        tree.d(e, "%d", e.message)
        tree.d("%-5d|%05d|%,d|%+d|%(d|% d|%#x", 1, 2, 3, 4, 5, 6, 7)
        tree.d("%.2f %10.3f %e %g %a", 1.0, 2.0, 3.0, 4.0, 5.0)
        tree.d("%<s %s", "a")
        tree.d("%S %B %C %X %E %G %A %H", "a", true, 'c', 1, 1.0, 1.0, 1.0, "h")
        tree.d("%T", 1)
        tree.d("%tY %TB", 1, java.util.Date())
        tree.d("%q", 1)
        tree.d("%5", 1)
    }
}
