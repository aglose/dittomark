package app.pkg

fun adversarial(s: String, sb: StringBuilder) {
    val a = s.trim { it -> it <= ' ' }
    val b = s.trim { c: Char -> c <= ' ' }
    val c = s.trim { it <= ' ' /* why */ }
    val d = s.trim {
        it <= ' '
    }
    val e = sb.trim { it <= ' ' }
    val f = s.trim { `it` <= ' ' }
    val g = s.trim { c -> `c`.isWhitespace() }
    val h = s.trim { it.isWhitespace() /* c */ }
    val i = s.trim(predicate = fun(c: Char): Boolean { return c <= ' ' })
    val j = s.trim { (((it))) <= ' ' }
    val k = s.trim(({ it <= ' ' }))
    val l = s.trim @Suppress("x") { it <= ' ' }
    val m = s.trim { it <= ' ' && true }
    val o = s.trim { _ -> false }
    val p = s.trim { it <= ' ' }.trim { it <= ' ' }
    val q = listOf(s).map { it.trim { c -> c <= ' ' } }
    val r = s.trim { it.isWhitespace() }.isEmpty()
}

class Holder(val s: String) {
    val x = s.trim { it <= ' ' }
    val y by lazy { s.trim { it.isWhitespace() } }
    init {
        s.trim { it <= ' ' }
    }
}

annotation class A

fun annotated(s: String) {
    val d = s.trim(@A { it <= ' ' })
    val e = s.trim @A { it <= ' ' }
    val g = s.trim(@A lbl@{ it <= ' ' })
    val h = s.`trim` { it <= ' ' }
    val i = s.trim { it.`isWhitespace`() }
}
