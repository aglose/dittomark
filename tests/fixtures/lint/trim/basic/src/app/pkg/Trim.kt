package app.pkg

fun trims(s: String, cs: CharSequence, n: String?) {
    val a1 = s.trim { it <= ' ' }
    val a2 = s.trim() { it <= ' ' }
    val a3 = s.trim({ it <= ' ' })
    val a4 = s.trim(predicate = { it <= ' ' })
    val a5 = cs.trim { it <= ' ' }
    val a6 = n?.trim { it <= ' ' }
    val a7 = s.trim { c -> c <= ' ' }
    val a8 = s.trim { it.isWhitespace() }
    val a9 = s.trim { c -> c.isWhitespace() }
    val b1 = s.trim { (it <= ' ') }
    val b2 = s.trim { (it).isWhitespace() }
    val b3 = s.trim { it < ' ' }
    val b4 = s.trim { it <= 'a' }
    val b5 = s.trim { ' ' >= it }
    val b6 = s.trim { it?.isWhitespace() == true }
    val b7 = s.trim { it.isWhitespace(); }
    val b8 = s.trim { println(); it <= ' ' }
    val c1 = s.trim { Character.isWhitespace(it) }
    val c2 = s.trim(fun(c: Char) = c <= ' ')
    val c3 = s.trim()
    val c4 = s.trim('a')
    val c5 = s.trim { it.isLetter() }
    val c6 = s.trim { (it) <= ' ' }
    val c7 = s.trim { it <= (' ') }
    val c8 = s.trim { it <= '\u0020' }
    val c9 = s.trim { it <= ' ' }.length
    val d1 = s.trimStart { it <= ' ' }
    val d2 = s.trim { c -> (c) <= ' ' }
    val d4 = with(s) { trim { it <= ' ' } }
    val d5 = s.trim l@{ it <= ' ' }
    val d6 = s.trim { a -> it <= ' ' }
    val d7 = "x".map { c -> s.trim { _ -> c <= ' ' } }
    val d8 = s.trim { it.isWhitespace<Char>() }
    val d9 = s.trim { it <= ' ' == true }
    val e1 = s.trim { it.isWhitespace() || false }
    val e3 = s.trim { it.isWhitespace() }
    val e2 = s.trim { it.code <= 32 }
}

fun String.ext() = trim { it <= ' ' }
