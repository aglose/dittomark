package c64

fun g(m: MutableMap<String, Int>): Int? {
    m.put("a", 1)
    return m.put("a", 1)
}

fun h(m: MutableMap<String, Int>): Int? = m.put("a", 1)

fun i(m: MutableMap<String, Int>) {
    m.put("a", 1)
}

fun j(m: MutableMap<String, Int>): Unit = m.put("a", 1).let { }

val top = mutableMapOf<String, Int>()

class K(val m: MutableMap<String, Int>) {
    init { m.put("init", 1) }
    val p: Int? get() { m.put("a", 1); return null }
    fun q() { m.put("a", 1) }
    constructor() : this(mutableMapOf()) { m.put("c", 1) }
}
