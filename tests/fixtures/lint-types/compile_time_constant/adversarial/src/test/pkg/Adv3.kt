package test.pkg

import com.google.errorprone.annotations.CompileTimeConstant
import test.pkg.lg as aliasLg

object Invoker {
    operator fun invoke(@CompileTimeConstant s: String) {}
}

fun interface Sam {
    fun call(@CompileTimeConstant s: String)
}

class Holder2 {
    fun log(@CompileTimeConstant msg: String) {}
}

open class Over {
    open fun log(@CompileTimeConstant msg: String) {}
}

class Over2 : Over() {
    override fun log(@CompileTimeConstant msg: String) {
        super.log(msg)
    }
    fun other(q: String) {
        super.log(q)
        log(q)
    }
}

enum class EntryBody {
    A {
        @CompileTimeConstant val z = "z"
        override fun f() = lg(name)
    };
    abstract fun f()
}

fun calls3(q: String, n: String?, h: Holder2?, sam: Sam, fn: (String) -> Unit) {
    Invoker(q)
    Invoker.invoke(q)
    sam.call(q)
    aliasLg(q)
    n?.let { lg(it) }
    h?.log(q)
    h!!.log(q)
    val fnRef: (String) -> Unit = ::lg
    fnRef(q)
    fn(q)
    Holder2().apply { log(q) }
    Holder2().run { this.log(q) }
    with(Holder2()) { log(q) }
    listOf(q).map { x -> x }.forEach { y -> lg(y) }
    lg(q.toString())
    lg(q.plus("a"))
    lg(q + "a")
    lg("a" + q + "b")
    lg(q.length.toString() + "a")
    lg(if (n == null) q else "a")
    lg(if (n == null) "a" else if (n.isEmpty()) "b" else q)
    lg(when { true -> q; else -> "a" })
    lg(listOf(q).first())
    lg(arrayOf("a")[0])
    lg(q as String)
    lg(q as? String ?: "")
}

class Init(p: String, @CompileTimeConstant good: String) {
    val a = lg(p)
    val b = lg(good)
    init {
        lg(p)
        lg(good)
    }
    fun m(p: String) {
        lg(p)
    }
}

class ShadowProp(val p: String) {
    fun m() {
        lg(p)
        val p = "local"
        lg(p)
    }
}
