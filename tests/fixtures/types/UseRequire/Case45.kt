package c45

const val MSG = "const"
val top: String get() = "g"

fun f(a: Int) {
    if (a > 0) throw IllegalArgumentException(MSG)
    if (a > 1) throw IllegalArgumentException(top)
    if (a > 2) throw IllegalArgumentException(::f.name)
    if (a > 3) throw IllegalArgumentException(Int::class.java.name)
    if (a > 4) throw IllegalArgumentException(a::class.simpleName)
}
