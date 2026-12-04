package p

import android.annotation.SuppressLint
import android.util.Log
import timber.log.Timber
import timber.log.Timber.DebugTree
import timber.log.Timber.Tree as T

class C {
    @SuppressLint("LogNotTimber")
    fun suppressed() {
        Log.d("TAG", "msg")
    }

    fun smartCast(x: Any, tree: T, n: Long?) {
        tree.d("%s", x)
        tree.d("%c", n)
        if (n != null) tree.d("%c", n)
    }

    fun aliasAndCtor(e: Exception) {
        val dt = DebugTree()
        dt.d("%d", "s")
        DebugTree().d("%d", "s")
        Timber.DebugTree().d(e, "%d", "s")
        timber.log.Timber.DebugTree().d("%d", "s")
        Timber.Forest.tag("x").d("%d", "s")
        Timber.tag("x")?.d("%d", "s")
        (Timber.tag("x") as Timber.Tree).d("%d", "s")
        var re = Timber.tag("a")
        re = Timber.asTree()
        re.d("%d", "s")
        var fmt = "%d"
        fmt = "%s"
        Timber.tag("x").d(fmt, "s")
        Timber.tag("x").v("%d", "s")
        Timber.tag("x").i("%d", "s")
        Timber.tag("x").w("%d", "s")
        Timber.tag("x").e("%d", "s")
        Timber.tag("x").wtf("%d", "s")
        Timber.tag("x").log(3, "%d", "s")
        Timber.tag("x").d("%s")
        Timber.tag("x").d("%s %s")
        Timber.tag("x").d("%1\$d %1\$s %2\$c", 1, 'c')
        Timber.tag("x").d("%d %c", 1)
        Timber.tag("x").d("%s %d", "a")
        Timber.tag("x").d(e)
        Timber.tag("x").d(e, "")
        Timber.tag("x").d(e, " ")
        Timber.tag("x").e(e.message)
        Timber.tag("x").e(e.message, e)
        val notAnException = "x"
        Timber.tag("x").d(notAnException, e)
        Timber.tag("x").d("" + 1, e)
        Timber.tag("x").d("a" + e)
    }

    fun inLambda(e: Exception) {
        listOf(1).forEach { Timber.tag("x").d("x", e) }
        fun local() { Timber.tag("x").d(String.format("%s", 1)) }
        val r = Runnable { Timber.tag("x").d("%s".format(1)) }
        val o = object {
            fun m() = Timber.tag("x").d("x" + e)
        }
    }

    fun logForms(e: Exception) {
        Log.v("T", "m")
        Log.i("T", "m")
        Log.w("T", "m")
        Log.wtf("T", "m")
        Log.wtf("T", e)
        Log.e("T", "m", e)
        Log.d(tag = "T", msg = "m")
        android.util.Log.d("T", "m")
    }
}
