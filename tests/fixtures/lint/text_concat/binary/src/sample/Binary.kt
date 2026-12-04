package sample

class Binary {
    // Reports: a word after a space, a letter on the next line.
    val a = "This is the first" +
        "line of text"
    // Same line: no.
    val b = "This is the first" + "line of text"
    // Chains: each `+` on its own.
    val c = "one two" +
        "three" +
        "four five" +
        "six"
    // Parentheses are looked through.
    val d = ("one two") +
        ("three")
    val d2 = ("one two" +
        "x y") +
        ("three")
    // A comment between, then a line break.
    val e = "one two" + // comment
        "three"
    val e2 = "one two" + /* a
        block */ "three"
    val e3 = "one two" /* a
        block */ + "three"
    // No space before the last word, or not a letter at either end.
    val g = "onetwo" +
        "three"
    val h = "one two." +
        "three"
    val i = "one two " +
        "three"
    val j = "one two" +
        " three"
    val k = "one two" +
        "3 three"
    val k2 = "one 2a" +
        "three"
    val k3 = "one a2" +
        "three"
    val k4 = "one twé" +
        "three"
    // Unicode letters.
    val l = "one deuxé" +
        "trois"
    val l2 = "un deuxé" +
        "étrois quatre"
    val l3 = "un deux" +
        "日本 語"
    // Not `+`.
    val m = "one two" plus
        "three"
    var n = "one two"
    fun f(x: String, y: Int) {
        n += "three"
        n = n +
            "three"
        val o = x +
            "three"
        val p = "one two" +
            x
        val q = "one two" +
            y + "three"
        val r = "one two" -
            "three"
    }
    // Empty strings.
    val s = "" +
        "three"
    val t = "one two" +
        ""
    // Words split only by spaces.
    val u = "one\ttwo" +
        "three"
    val v = "one  two" +
        "three  four"
    val w = "  two" +
        "three"
}

operator fun String.minus(o: String) = this
