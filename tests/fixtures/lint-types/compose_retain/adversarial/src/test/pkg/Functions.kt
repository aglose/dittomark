package test.pkg

import android.content.Context
import android.view.View
import androidx.compose.runtime.Composable
import androidx.compose.runtime.RememberObserver
import androidx.compose.runtime.annotation.DoNotRetain
import androidx.compose.runtime.retain.retain

fun takesFun(f: () -> Unit) = f
fun <R> takesGen(f: () -> R) = f

@Composable
fun FunctionBodies(view: View, ctx: Context) {
    fun local() { retain { view } }
    fun localUnit(): Unit { retain { view } }
    fun localTwo() {
        retain { view }
        retain { ctx }
    }
    val anon = fun() {
        retain { view }
        retain { ctx }
    }
    val anonUnit = fun(): Unit { retain { view } }
    val anonAny = fun(): Any { return retain { view } }
    takesFun(fun() { retain { view } })
    takesGen(fun() { retain { view } })
    takesGen { retain { view } }
    takesFun { retain { view } }
    consume(listOf(anon, anonUnit, anonAny))
}

open class Base(c: Context) : View(c)

@Composable
fun AnonymousAndLocal(ctx: Context) {
    retain {
        object : View(ctx), RememberObserver {
            override fun onRemembered() {}
            override fun onForgotten() {}
            override fun onAbandoned() {}
        }
    }
    retain {
        object : RememberObserver {
            override fun onRemembered() {}
            override fun onForgotten() {}
            override fun onAbandoned() {}
        }
    }
    retain {
        @DoNotRetain("local")
        class Marked
        Marked()
    }
    retain {
        class Obs : Base(ctx), RememberObserver {
            override fun onRemembered() {}
            override fun onForgotten() {}
            override fun onAbandoned() {}
        }
        Obs()
    }
    retain {
        class Plain
        Plain()
    }
    val local = object : Base(ctx) {}
    retain(local) { 1 }
    retain { local }
}

open class ObsBase : RememberObserver {
    override fun onRemembered() {}
    override fun onForgotten() {}
    override fun onAbandoned() {}
}

@DoNotRetain("base")
open class MarkedOpen

@Composable
fun MoreBodies(view: View, ctx: Context, flag: Boolean) {
    val e1 = fun() = retain { view }
    val e2 = fun(): View = retain { view }
    takesFun(fun() = retain { view })
    takesGen(fun() = retain { view })
    retain {
        class LocalObs : ObsBase()
        LocalObs()
    }
    retain {
        @DoNotRetain("local")
        class LocalMarked : Base(ctx)
        LocalMarked()
    }
    retain {
        class FromMarked : MarkedOpen()
        FromMarked()
    }
    var u: Unit = Unit
    u = retain { ctx }
    var any: Any = Unit
    any = retain { ctx }
    val (p1, p2) = retain { Pair(view, 1) }
    retain { view } as Any
    retain { view as View? }!!
    consume(listOf(e1, e2, u, any, p1, p2, flag))
}
