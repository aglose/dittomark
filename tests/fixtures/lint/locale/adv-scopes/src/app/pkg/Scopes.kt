package app.pkg

import java.util.Locale
import java.util.Locale.getDefault

class Outer {
    fun getDefault() = 1
    val String = 3

    class Nested {
        fun f() = kotlin.String.format("%d", getDefault())
        fun g() = String.format("%d", 1)
        companion object {
            val n = getDefault()
        }
    }

    inner class Inner {
        fun g() = String.format("%d", 1)
    }

    object Obj {
        val o = getDefault()
    }

    fun h() = object {
        val x = String.format("%d", 1)
    }

    companion object {
        fun String.capitalize(): String = this
    }

    fun k() = "a".capitalize()

    class N2 {
        fun k() = "b".capitalize()
    }
}

class WithCompanionFun {
    companion object {
        fun getDefault() = 1
        val c = getDefault()
    }
    object Inside {
        val d = getDefault()
    }
}

fun localFun(): Any {
    val before = "c".toUpperCase()
    fun String.toUpperCase(): String = this
    val after = "d".toUpperCase()
    return before + after
}

fun localClass(): Any {
    val before = String.format("%d", 1)
    class String { companion object { fun format(s: kotlin.String, vararg a: Any) = s } }
    return before
}

fun param(Locale: Int) = Locale.getDefault()

val lambdaParam = { Locale: Int -> Locale.getDefault() }

class CtorProp(val String: Int, Locale: Int) {
    fun a() = String.format("%d", 1)
    val b = Locale.getDefault()
    class N {
        fun c() = String.format("%d", 1)
    }
}

enum class Kind { String; fun f() = String.format("%d", 1) }

class PlainParam(String: Int) {
    val a = String.format("%d", 1)
    init { String.format("%d", 2) }
    fun b() = String.format("%d", 3)
}
