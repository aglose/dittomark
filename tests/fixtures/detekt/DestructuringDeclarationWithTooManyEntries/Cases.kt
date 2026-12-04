// Cases from detekt's DestructuringDeclarationWithTooManyEntriesSpec.

// --- case 1
fun testFun() {
    val (x, y) = Pair(3, 4)
    println(x)
    println(y)

    val (a, b, c) = Triple(1, 2, 3)
    println(a)
    println(b)
    println(c)

    data class FiveElements(val a: Int, val b: Int, val c: Int, val d: Int, val e: Int)
    val (d, e, f, g, h) = FiveElements(1, 2, 3, 4, 5)
    println(d)
    println(e)
    println(f)
    println(g)
    println(h)
}

// --- case 2
fun testFun() {
    data class ManyElements(val a: Int, val b: Int, val c: Int, val d: Int, val e: Int, val f: Int)

    val (a, b, c, d, e, f) = ManyElements(1, 2, 3, 4, 5, 6)
    println(a)
    println(b)
    println(c)
    println(d)
    println(e)
    println(f)
}

// --- case 3
fun testFun() {
    val items = listOf(Pair(3, 4))

    items.forEach { (a, b) ->
        println(a)
        println(b)
    }
}

// --- case 4
fun testFun() {
    data class ManyElements(val a: Int, val b: Int, val c: Int, val d: Int, val e: Int, val f: Int)

    val items = listOf(ManyElements(1, 2, 3, 4, 5, 6))
    items.forEach { (a, b, c, d, e, f) ->
        println(a)
        println(b)
        println(c)
        println(d)
        println(e)
        println(f)
    }
}

// --- case 5
fun testFun() {
    val (x, y) = Pair(3, 4)
    println(x)
    println(y)
}

// --- case 6
fun testFun() {
    val (a, b, c) = Triple(1, 2, 3)
    println(a)
    println(b)
    println(c)
}
