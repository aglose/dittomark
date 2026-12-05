package own01

typealias Alias = Exception

object ViaAlias : Alias()

object ViaJava : java.io.IOException("x")

object ViaQualifiedKotlin : kotlin.Exception()

object ViaJavaLang : java.lang.RuntimeException()

open class Base1 : IllegalStateException()
open class Base2 : Base1()
open class Generic<T> : Exception()

object Deep : Base2()

object ViaGeneric : Generic<String>()

object Unresolved : DoesNotExist()

object Plain

object Cmp : Comparable<String> {
    override fun compareTo(other: String): Int = 0
}

interface Marker

object WithMarker : Marker

object ExcAndMarker : Exception(), Marker

data object DataObj : Exception()

object WithBody : Exception("x") {
    fun f() = 1
}

val literal = object : Exception() {}

fun local() {
    object LocalObj : Exception()
    val x = object : RuntimeException() {}
}

class Outer {
    object Nested : Error()

    companion object Named : Exception()

    inner class Inner {
        object NotAllowed
    }
}

class OuterB {
    companion object : Throwable()
}

/** Documented. */
@Suppress("unused")
private object Documented : Exception()

object `Back Tick` : Exception()

sealed class Sealed : RuntimeException() {
    object A : Sealed()
    class B : Sealed()
}

enum class E {
    X {
        val o = object : Exception() {}
    }
}
