package c31

fun f(a: Int) {
    val x = if (a > 0) 1 else throw IllegalArgumentException("expr")
    val y = a.let { if (it > 0) throw IllegalArgumentException("in lambda") }
}
