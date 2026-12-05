package c57

fun f(l: ArrayList<Int>, h: HashMap<String, Int>, lh: LinkedHashMap<String, Int>, hs: HashSet<Int>) {
    l.get(0)
    h.get("a")
    lh.get("a")
    l.set(0, 1)
    h.put("a", 1)
    lh.put("a", 1)
    val x = h.put("a", 1)
    val y = l.set(0, 1)
}
