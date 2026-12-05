package c68

fun MutableMap<String, Int>.put(k: Int, v: Int) {}
fun Map<String, Int>.get(k: Int): Int = 1
operator fun Map<String, String>.get(k: Int): String = ""
operator fun MutableList<String>.set(k: String, v: String) {}

fun f(m: MutableMap<String, Int>, ms: Map<String, String>, l: MutableList<String>, m2: Map<String, Int>) {
    m.put(1, 2)
    m.put("a", 2)
    m2.get(1)
    m2.get("a")
    ms.get(1)
    ms.get("a")
    l.set("a", "b")
    l.set(0, "b")
}
