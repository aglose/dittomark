package c71

fun f(l: List<List<Int>>, m: Map<String, Map<String, Int>>, a: Array<IntArray>) {
    l.get(0).get(1)
    m.get("a")?.get("b")
    m.get("a")!!.get("b")
    a.get(0).get(1)
    a.get(0).set(1, 2)
    a.set(0, intArrayOf())
    l.first().get(0)
    l[0].get(1)
}
