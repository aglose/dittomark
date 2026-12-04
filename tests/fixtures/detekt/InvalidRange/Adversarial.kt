package p

fun f() {
    for (i in 2..1) {}
    for (i in 2 .. 1) {}
    for (i in 2..<1) {}
    for (i in 2 ..< 1) {}
    for (i in 1..<1) {}
    for (i in 1 until 1) {}
    for (i in 1 downTo 2) {}
    for (i in 1 `downTo` 2) {}
    for (i in 1 `until` 0) {}
    for (i in 2..1 step 1) {}
    for (i in (2..1).reversed()) {}
    val r = 3..2
    val s = 2147483647..0
    val t = 2147483648..0
    val u = 0x2..1
    val v = 2_0..1
    val w = 20L..1
    val x = 'b'..'a'
    val y = 2.0..1.0
    val z = 010..9
    val a = 0..-1
    val b = -1..-2
    when (1) { in 5..1 -> {} }
    if (1 in 5..1) {}
    val c = 5..1 == 3..1
    val d = 5../*c*/1
    val e = 5
        ..1
    val g = 5..
        1
    val h = listOf(3..2, 3 downTo 4)
    val i = { 5 until 4 }
    val j = 0..0
    val k = 1 downTo 1
    val l = 00..0
    val m = 1u..0u
    val n = 2 rangeTo 1
    val o = 2 .rangeTo(1)
    val p = true..false
    val q = null..null
    val r2 = 99999999999999999999..1
}

class Q(val r: IntRange = 9..1) {
    val s get() = 4..3
}

@Ann(x = 2..1)
fun g() = 2..1
