package c2
fun f(l: List<Int>, s: Set<Int>, m: Map<String, Int>) {
    if (l is MutableList<*>) {}
    if (l is ArrayList<*>) {}
    if (s is HashSet<*>) {}
    if (s is LinkedHashSet<*>) {}
    if (m is HashMap<*, *>) {}
    if (m is LinkedHashMap<*, *>) {}
}
