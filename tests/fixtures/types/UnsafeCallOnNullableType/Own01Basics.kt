package p1

fun f1(): Int {
    return 1
    println("a")
    println("b")
}

fun f2(x: Int): Int {
    throw IllegalStateException()
    val y = x + 1
    return y
}

fun f3() {
    for (i in 1..3) {
        break
        println(i)
    }
    for (i in 1..3) {
        continue
        println(i)
    }
    println("after")
}

fun f4(s: String?) {
    val a = s ?: return
    println(a)
    val b = a ?: return
    println(b)
}

fun f5(): Int {
    error("x")
    return 1
}

fun f6(): Int {
    TODO()
    val z = 1
    return z
}

fun f7(c: Boolean): Int {
    if (c) return 1 else return 2
    println()
}

fun f8(c: Boolean): Int {
    val x = if (c) return 1 else 2
    return x
}

fun f9(): Int {
    println(return 1)
}

fun f10(): Int {
    val x = (return 1) + 2
    return x
}

fun f11(a: String?) {
    a!!.length
    a?.length
    a!!
    val b: String = ""
    b?.length
    b!!
    val c: String? = a
    c!!
}

fun f12(s: String) {
    s as Int
    s as? Int
    s as Any
    s as CharSequence
}
