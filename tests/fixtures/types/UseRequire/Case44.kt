package c44

fun f(a: Int, m: Map<String, String>, l: MutableList<String>) {
    if (a > 0) throw IllegalArgumentException(m["k"])
    if (a > 1) throw IllegalArgumentException(m.getValue("k"))
    if (a > 2) throw IllegalArgumentException(l.removeAt(0))
    if (a > 3) throw IllegalArgumentException(m.get("k"))
}
