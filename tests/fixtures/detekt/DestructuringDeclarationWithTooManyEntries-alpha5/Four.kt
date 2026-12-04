package four

data class Four(val a: Int, val b: Int, val c: Int, val d: Int)
data class Five(val a: Int, val b: Int, val c: Int, val d: Int, val e: Int)

// detekt 2.0.0-alpha.5's default maxDestructuringEntries is 3 (alpha.7's is 5).
fun f(p: Four, q: Five) {
    val (a, b, c) = p
    val (d, e, g, h) = p
    val (i, j, k, l, m) = q
    println(a + b + c + d + e + g + h + i + j + k + l + m)
}
