package app.pkg

import java.util.Locale

val top = Locale.getDefault()
var topVar = Locale.getDefault()
val topChain = Locale.getDefault().language
val topGetter get() = Locale.getDefault()
val topLazy by lazy { Locale.getDefault() }
private val topPriv = Locale.getDefault()
val topRun = run { Locale.getDefault() }
val topIf = if (top == null) Locale.getDefault() else null

object Obj {
    val o = Locale.getDefault()
    val q = java.util.Locale.getDefault()
    @JvmStatic val s = Locale.getDefault()
    val cat = Locale.getDefault(Locale.Category.FORMAT)
    var v = Locale.getDefault()
    fun f() = Locale.getDefault()
}

class Cls {
    val member = Locale.getDefault()
    companion object {
        val comp = Locale.getDefault()
        var compVar = Locale.getDefault()
        private val compPriv: Locale = Locale.getDefault()
    }
    fun f() {
        val local = Locale.getDefault()
    }
    init {
        val inInit = Locale.getDefault()
    }
    val obj = object {
        init {
            println(Locale.getDefault())
        }
    }
}

val objInit = object {
    init {
        println(Locale.getDefault())
    }
}
