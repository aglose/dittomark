package app.pkg

import java.util.Locale
import java.util.Locale.getDefault
import kotlin.properties.ReadOnlyProperty

enum class E(val l: Locale) {
    A(Locale.getDefault()),
    B(Locale.ROOT);
    val inEnum = Locale.getDefault()
}

interface I {
    companion object {
        val ic = Locale.getDefault()
    }
}

class C(val p: Locale = Locale.getDefault()) {
    @JvmField val jf = Locale.getDefault()
    val x: Locale
    init {
        x = Locale.getDefault()
    }
    object Nested {
        val n = Locale.getDefault()
    }
    val anon = object {
        val inner = Locale.getDefault()
    }
}

fun <T> d(v: T) = ReadOnlyProperty<Any?, T> { _, _ -> v }
val delegated by d(Locale.getDefault())
val unq = getDefault()
val paren = (Locale.getDefault())
val withField = Locale.getDefault()
    get() = field
val inList = listOf(Locale.getDefault())
val anonFun = fun() = Locale.getDefault()
