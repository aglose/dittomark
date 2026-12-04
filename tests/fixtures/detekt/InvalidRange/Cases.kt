package cases

fun ok() {
    for (i in 2..2) {}
    for (i in 2 downTo 2) {}
    for (i in 2 until 3) {}
    for (i in 2..<3) {}
    for (i in 2 until 4 step 2) {}
    for (i in (1+1)..3) { }
}

fun bad() {
    for (i in 2..1) { }
    for (i in 1 downTo 2) { }
    for (i in 2 until 2) { }
    for (i in 2..<2) { }
    for (i in 2 until 1 step 2) { }
}

fun nested() {
    for (i in 2..2) {
        for (i in 2..1) { }
    }
}

val r = 2..1
val sum = 1 + 2

fun quirks() {
    val a = 10..9
    val b = 10 .. 9
    val c = 0x10..1
    val d = 1_0..1
    val e = 2L..1L
    val f = 2..1L
    val g = 2u..1u
    val h = 'b'..'a'
    val i = 2.0..1.0
    val j = -1..-2
    val k = 1..-2
    val l = (2)..1
    val m = 2 `downTo` 3
    val n = 1 downTo 3
    val o = 3 until 3
    val p = 3 rangeTo 1
    val q = 2147483647..1
    val r = 2147483648..1
    val s = 99999999999..1
    val t = 2..<2
    val u = 3..<2
    val v = 2 - 1
    val w = 2 > 1
    val x = 2 step 1
    val y = 00..0
    val z = 5 /* c */ .. /* d */ 4
    val aa = 5 downTo 4 downTo 6
    val ab = (5..4).toList()
    foo(5..4, 4 until 4)
    val ac = 5 untiL 5
    val ad = 2
        ..1
    val ae = 2 until
        1
    when (3) { in 5..4 -> {} }
    if (3 in 5..4) {}
    if (3 !in 6..4) {}
    val af = 1..0 step 2
    val ag = 0b11..1
    val ah = 5..4..3
    val ai = 1e1..1
    val aj = 010..9
}

@Suppress("InvalidRange")
fun suppressed() {
    for (i in 2..1) { }
}
