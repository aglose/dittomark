package c55

fun f(l: List<Int>, ml: MutableList<Int>, m: Map<String, Int>, mm: MutableMap<String, Int>, a: Array<String>, ia: IntArray, s: String, cs: CharSequence, sb: StringBuilder) {
    l.get(0)
    ml.get(0)
    m.get("a")
    mm.get("a")
    a.get(0)
    ia.get(0)
    s.get(0)
    cs.get(0)
    sb.get(0)
    ml.set(0, 1)
    mm.set("a", 1)
    a.set(0, "x")
    ia.set(0, 1)
    mm.put("a", 1)
    m.getValue("a")
    ml.removeAt(0)
}
