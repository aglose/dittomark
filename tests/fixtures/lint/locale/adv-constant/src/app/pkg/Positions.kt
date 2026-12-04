package app.pkg

import java.util.Locale

open class Base(val l: Any?)

val whenSubject = when (val l = Locale.getDefault()) { null -> 1; else -> 2 }
val tryExpr = try { Locale.getDefault() } catch (e: Exception) { null }
val objLit = object : Base(Locale.getDefault()) {}
val elvis = null ?: Locale.getDefault()
val template = "${Locale.getDefault()}"
val cast = Locale.getDefault() as Any
val isCheck = Locale.getDefault() is Any
val ifElse = if (true) { Locale.getDefault() } else { Locale.ROOT }
val notNull = Locale.getDefault()!!
val arr = arrayOf(Locale.getDefault())[0]
val labeled = l@ Locale.getDefault()
val annotated = @Suppress("x") Locale.getDefault()

data object DataObj {
    val d = Locale.getDefault()
}

class AllDefaults(val a: Int = 1) {
    companion object {
        val inCompanion = Locale.getDefault()
    }
}

enum class En(val l: Locale = Locale.getDefault()) {
    A,
    B(Locale.getDefault()) {
        val inBody = Locale.getDefault()
    },
    C(when (val x = Locale.getDefault()) { else -> x });
    companion object {
        val ec = Locale.getDefault()
    }
}

interface Iface {
    val p: Locale get() = Locale.getDefault()
}

object WithAccessor {
    val a: Locale = Locale.getDefault()
        get() = field
    val b: Locale
        get() = Locale.getDefault()
}

class Outer {
    inner class Inner {
        val i = Locale.getDefault()
    }
    object InObj {
        val nested = Locale.getDefault()
        class Deeper { companion object { val deep = Locale.getDefault() } }
    }
}

val Locale.ext: Locale get() = Locale.getDefault()

/** KDoc [Locale.getDefault] */
val withDoc = Locale.getDefault() // trailing
