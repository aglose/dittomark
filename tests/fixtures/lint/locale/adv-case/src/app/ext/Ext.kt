package app.ext

fun String.toUpperCase(): String = this

class Holder {
    fun String.toLowerCase(): String = this
    fun g() = "a".toLowerCase()
}

fun h() = "b".toUpperCase()

fun local(): String {
    fun String.capitalize(): String = this
    return "c".capitalize()
}
