package sample

fun f(x: String) {
    // The last or first entry must be literal text.
    val g = "one two$x" +
        "three"
    val h = "one two ${x}" +
        "three"
    val h2 = "one two" +
        "${x}three"
    val h3 = "one two" +
        "three$x four"
    // Raw strings: each line, and each backslash, is its own entry.
    val i = """one two
        |three four""" +
        "five"
    val i2 = """one two
        |three four
""" +
        "five"
    val j = "one two" +
        """six
seven"""
    val j2 = "one two" +
        """
        o p"""
    val j3 = "one two" +
        """f\g h"""
    val j4 = """one t\wo""" +
        "three"
    val j5 = """one\ two""" +
        "three"
    val j6 = "one two" +
        """c"d e"""
    val j7 = "one two" +
        """k$ l"""
    val j8 = "one two" +
        "a$1 b"
    // Escapes are entries of their own.
    val e = "one two" +
        "m\tn"
    val e2 = "one two\n" +
        "three"
    val e3 = "one\ntwo" +
        "three"
    // Inside one template: neighbouring entries.
    val k = "abc def${
        "ghi"}"
    val k2 = "abc def ${
        "ghi"}"
    val k3 = "${"abc def"
    }ghi"
    val k4 = "${"abc def"}${
    "ghi"}"
    val k5 = """abc def${
        "ghi"}"""
    val k6 = "abc def${ // c
        "ghi"}"
    val k7 = "abc def${(
        "ghi")}"
    val k8 = "abc def${"x y" +
        "ghi"}"
}
