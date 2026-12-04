fun f(n: Int) {
    val a = 1..2
    val b = 1 ..2
    val c = 1.. 2
    val d = 1 .. 2
    val e = 1..<2
    val g = 1 ..<2
    val h = 1..< 2
    val i = 1 ..< 2
    val k = 1..
        2
    val l = 1 /* c */..2
    val m = 1../* c */ 2
    val o = "1 .. 2"
    for (x in 0 until n) {}
    for (x in 0 .. n) {}
    if (n in 1 .. 3) {}
    when (n) {
        in 1 ..3 -> {}
        else -> {}
    }
    val p = 'a'	..'z'
    val q = (1)..(2)
}
