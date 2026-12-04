package app.pkg

class Box(val v: String) {
    fun trim(f: (Char) -> Boolean): Box = this
}

fun Char.isBlankish(): Boolean = isWhitespace()

fun shadow(b: Box, s: String) {
    val a = b.trim { it <= ' ' }
    val c = s.trim { it.isBlankish() }
}
