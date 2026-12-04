package app.pkg.other

fun StringBuilder.trim(n: Int): StringBuilder = this

fun StringBuilder.trim(vararg c: Char): StringBuilder = this

class Holder {
    fun trim(s: String) = s
}
