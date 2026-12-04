package p2

fun g(x: Int, b: Boolean) {
    val o = when (x) { else -> 1; else -> 2 }
    val s = when (x) { else if b -> 2; else -> 3 }
    val r = when (x) { 1 -> 1; else if b -> 2 }
}
