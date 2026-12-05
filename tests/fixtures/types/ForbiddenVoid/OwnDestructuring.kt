package p.destr

data class P(val a: Int, val b: Int)
fun f(l: List<P>) {
    l.forEach { (a: Void, b) -> }
    for ((a: Void, b) in l) {}
    val (c: Void, d) = l[0]
}
