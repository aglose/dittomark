package c62

fun f(m: MutableMap<String, Int>?, l: List<Int>?, x: Map<String, Int>) {
    m?.put("a", 1)
    l?.get(0)
    m!!.put("a", 1)
    l!!.get(0)
    (m).put("a", 1)
    x.get("a")?.plus(1)
    x.get("a").toString()
    val y = x.get("a")
    val z = x.get("a") ?: 0
    println(x.get("a"))
    return Unit.let { x.get("b") }.let { }
}
